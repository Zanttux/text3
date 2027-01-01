//! The Microsoft Store's add-ons for the support purchase: plain Rust over
//! the few calls of [`Shelf`] (`windows.rs` makes them), so that the whole
//! flow is tested on every system.
//!
//! The add-ons are developer-managed consumables: a bought one cannot be
//! bought again until it has been reported fulfilled
//! (`ReportConsumableFulfillmentAsync`, quantity 1). Store-managed ones
//! would not need that, but the Store submission API, which the release
//! workflow uses, refuses an app that has them (docs/RELEASE.md).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{Event, Events, Product, Store};

/// The add-ons' product ids as the owner types them in Partner Center
/// (`StoreProduct.InAppOfferToken`). The Store IDs, which the calls take,
/// are Partner Center's own and are read from the store's answer.
const TOKENS: [(Product, &str); 2] = [
    (Product::Small, "text3.support.small"),
    (Product::Large, "text3.support.large"),
];

/// `HRESULT_FROM_WIN32(ERROR_CANCELLED)` and `E_ABORT`.
const CANCELLED: [i32; 2] = [0x8007_04C7_u32 as i32, 0x8000_4004_u32 as i32];

fn product(token: &str) -> Option<Product> {
    TOKENS.iter().find(|(_, t)| *t == token).map(|(p, _)| *p)
}

/// One add-on as the store describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Listed {
    pub token: String,
    pub store_id: String,
    /// `StorePrice.FormattedPrice`.
    pub price: String,
}

/// The answer to a product query.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Listing {
    pub items: Vec<Listed>,
    /// `ExtendedError`, or why the call failed; 0 is none.
    pub error: i32,
}

/// `StorePurchaseStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PurchaseStatus {
    Succeeded,
    AlreadyPurchased,
    NotPurchased,
    NetworkError,
    ServerError,
    /// One that a later system added, or no answer at all.
    Unknown,
}

/// The answer to a purchase request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Purchased {
    pub status: PurchaseStatus,
    pub error: i32,
}

/// The answer to a fulfilment report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fulfilled {
    /// `StoreConsumableStatus.Succeeded`.
    pub succeeded: bool,
    pub error: i32,
}

/// Called once with a call's answer, from any thread.
pub(crate) type Done<T> = Box<dyn FnOnce(T) + Send>;

/// The store's calls. Each returns at once and always answers, also when it
/// could not be made.
pub(crate) trait Shelf: Send + Sync + 'static {
    /// The developer-managed add-ons on sale.
    fn products(&self, done: Done<Listing>);
    /// The ones the person has bought (`GetUserCollectionAsync`).
    fn held(&self, done: Done<Listing>);
    /// Shows the purchase dialog: on the UI thread only.
    fn request(&self, store_id: &str, done: Done<Purchased>);
    /// Report one unit fulfilled. The store takes reports with one
    /// `tracking` id for one and the same.
    fn fulfil(&self, store_id: &str, tracking: u128, done: Done<Fulfilled>);
    /// A new tracking id.
    fn tracking_id(&self) -> Option<u128>;
}

/// What follows a purchase request's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Next {
    Tell(Event),
    /// Tell of the purchase and report it fulfilled.
    Bought(Product),
    /// An earlier purchase was never reported fulfilled: report it, and
    /// only then thank for it. Nothing is charged.
    Earlier(Product),
}

fn next(product: Product, answer: Purchased) -> Next {
    match answer.status {
        PurchaseStatus::Succeeded => Next::Bought(product),
        PurchaseStatus::AlreadyPurchased => Next::Earlier(product),
        PurchaseStatus::NotPurchased if answer.error == 0 || CANCELLED.contains(&answer.error) => {
            Next::Tell(Event::Cancelled(product))
        }
        PurchaseStatus::NotPurchased
        | PurchaseStatus::NetworkError
        | PurchaseStatus::ServerError
        | PurchaseStatus::Unknown => Next::Tell(Event::Failed(product)),
    }
}

/// Both prices or none: the window offers both amounts. With them, the Store
/// IDs to buy by.
fn offer(listing: &Listing) -> (Vec<(Product, String)>, Event) {
    let find = |wanted| {
        listing
            .items
            .iter()
            .find(|l| product(&l.token) == Some(wanted) && !l.price.is_empty())
    };
    match (find(Product::Small), find(Product::Large)) {
        (Some(small), Some(large)) => (
            vec![
                (Product::Small, small.store_id.clone()),
                (Product::Large, large.store_id.clone()),
            ],
            Event::Prices {
                small: small.price.clone(),
                large: large.price.clone(),
            },
        ),
        _ => (Vec::new(), Event::Unreachable),
    }
}

type Ids = Arc<Mutex<Vec<(Product, String)>>>;

/// Who waits for a report's end; `None` while none is on its way.
type Waiting = Arc<Mutex<Option<Vec<Done<bool>>>>>;

/// The report of one purchase of an add-on.
struct Report {
    /// The same for every try.
    tracking: u128,
    waiting: Waiting,
}

/// By Store ID, for this run.
type Reports = Arc<Mutex<HashMap<String, Report>>>;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Report `store_id` fulfilled and tell `then` whether it got through. While
/// a report of the purchase is on its way no second one is made: `then`
/// hears how that one ends.
fn report<S: Shelf>(shelf: &Arc<S>, reports: &Reports, store_id: &str, then: Done<bool>) {
    let (tracking, waiting) = {
        let mut reports = lock(reports);
        if !reports.contains_key(store_id) {
            let Some(tracking) = shelf.tracking_id() else {
                drop(reports);
                return then(false);
            };
            let waiting = Waiting::default();
            reports.insert(store_id.to_owned(), Report { tracking, waiting });
        }
        let report = &reports[store_id];
        (report.tracking, Arc::clone(&report.waiting))
    };
    {
        let mut waiting = lock(&waiting);
        if let Some(others) = waiting.as_mut() {
            return others.push(then);
        }
        *waiting = Some(vec![then]);
    }
    // No lock is held: the answer may come at once.
    shelf.fulfil(
        store_id,
        tracking,
        Box::new(move |answer| {
            let waiting = lock(&waiting).take();
            for then in waiting.into_iter().flatten() {
                then(answer.succeeded);
            }
        }),
    );
}

/// The store over a [`Shelf`]. Makes no call before it is asked to.
pub(crate) struct Addons<S> {
    shelf: Arc<S>,
    events: Events,
    /// The Store IDs of the last answer with both products.
    ids: Ids,
    reports: Reports,
}

impl<S> std::fmt::Debug for Addons<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Addons").finish_non_exhaustive()
    }
}

impl<S: Shelf> Addons<S> {
    pub(crate) fn new(shelf: S, events: Events) -> Self {
        Self {
            shelf: Arc::new(shelf),
            events,
            ids: Ids::default(),
            reports: Reports::default(),
        }
    }
}

/// Finish what an interrupted run or a lost connection left unfulfilled, so
/// that it can be bought again. Silent: the purchase was made earlier, and
/// its thanks was said then unless the app ended in between.
fn finish_held<S: Shelf>(shelf: &Arc<S>, reports: &Reports) {
    let (next, reports) = (Arc::clone(shelf), Arc::clone(reports));
    shelf.held(Box::new(move |listing| {
        for item in listing.items {
            if product(&item.token).is_some() {
                // One that fails is tried again the next time.
                report(&next, &reports, &item.store_id, Box::new(|_| {}));
            }
        }
    }));
}

impl<S: Shelf> Store for Addons<S> {
    fn ask_prices(&mut self) {
        let (shelf, events, ids, reports) = (
            Arc::clone(&self.shelf),
            Arc::clone(&self.events),
            Arc::clone(&self.ids),
            Arc::clone(&self.reports),
        );
        self.shelf.products(Box::new(move |listing| {
            let (found, event) = offer(&listing);
            if !found.is_empty() {
                *lock(&ids) = found;
            }
            events(event);
            // Also when only one of the two is on sale.
            if listing.items.iter().any(|l| product(&l.token).is_some()) {
                finish_held(&shelf, &reports);
            }
        }));
    }

    fn buy(&mut self, product: Product) {
        let id = lock(&self.ids)
            .iter()
            .find(|(p, _)| *p == product)
            .map(|(_, id)| id.clone());
        // The amounts are offered only after the prices, so this is there.
        let Some(id) = id else {
            (self.events)(Event::Failed(product));
            return;
        };
        let (shelf, events, reports) = (
            Arc::clone(&self.shelf),
            Arc::clone(&self.events),
            Arc::clone(&self.reports),
        );
        let bought = id.clone();
        self.shelf.request(
            &id,
            Box::new(move |answer| match next(product, answer) {
                Next::Tell(event) => events(event),
                Next::Bought(product) => {
                    // The money has moved: thanks whether or not the report
                    // below gets through.
                    events(Event::Bought(product));
                    // A new purchase, so a report of its own.
                    lock(&reports).remove(&bought);
                    report(&shelf, &reports, &bought, Box::new(|_| {}));
                }
                Next::Earlier(product) => report(
                    &shelf,
                    &reports,
                    &bought,
                    Box::new(move |succeeded| {
                        events(if succeeded {
                            Event::Bought(product)
                        } else {
                            Event::Failed(product)
                        });
                    }),
                ),
            }),
        );
    }
}

#[cfg(test)]
#[path = "addons_tests.rs"]
mod tests;
