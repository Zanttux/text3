//! The Microsoft Store's add-ons for the support purchase: plain Rust over
//! the few calls of [`Shelf`] (`windows.rs` makes them), so that the whole
//! flow is tested on every system.
//!
//! The add-ons are developer-managed consumables: a bought one cannot be
//! bought again until it has been reported fulfilled
//! (`ReportConsumableFulfillmentAsync`, quantity 1). Store-managed ones
//! would not need that, but the Store submission API, which the release
//! workflow uses, refuses an app that has them (docs/RELEASE.md).

use std::sync::{Arc, Mutex, PoisonError};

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
    /// Report one unit fulfilled.
    fn fulfil(&self, store_id: &str, done: Done<Fulfilled>);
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

/// The store over a [`Shelf`]. Makes no call before it is asked to.
pub(crate) struct Addons<S> {
    shelf: Arc<S>,
    events: Events,
    /// The Store IDs of the last answer with both products.
    ids: Ids,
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
        }
    }
}

/// Finish what an interrupted run or a lost connection left unfulfilled, so
/// that it can be bought again. Silent: the purchase was made earlier, and
/// its thanks was said then unless the app ended in between.
fn finish_held<S: Shelf>(shelf: &Arc<S>) {
    let next = Arc::clone(shelf);
    shelf.held(Box::new(move |listing| {
        for item in listing.items {
            if product(&item.token).is_some() {
                // One that fails is tried again the next time.
                next.fulfil(&item.store_id, Box::new(|_| {}));
            }
        }
    }));
}

impl<S: Shelf> Store for Addons<S> {
    fn ask_prices(&mut self) {
        let (shelf, events, ids) = (
            Arc::clone(&self.shelf),
            Arc::clone(&self.events),
            Arc::clone(&self.ids),
        );
        self.shelf.products(Box::new(move |listing| {
            let (found, event) = offer(&listing);
            let reached = !found.is_empty();
            if reached {
                *ids.lock().unwrap_or_else(PoisonError::into_inner) = found;
            }
            events(event);
            if reached {
                finish_held(&shelf);
            }
        }));
    }

    fn buy(&mut self, product: Product) {
        let id = {
            let ids = self.ids.lock().unwrap_or_else(PoisonError::into_inner);
            ids.iter()
                .find(|(p, _)| *p == product)
                .map(|(_, id)| id.clone())
        };
        // The amounts are offered only after the prices, so this is there.
        let Some(id) = id else {
            (self.events)(Event::Failed(product));
            return;
        };
        let (shelf, events) = (Arc::clone(&self.shelf), Arc::clone(&self.events));
        let bought = id.clone();
        self.shelf.request(
            &id,
            Box::new(move |answer| match next(product, answer) {
                Next::Tell(event) => events(event),
                Next::Bought(product) => {
                    // The money has moved: thanks whether or not the report
                    // below gets through.
                    events(Event::Bought(product));
                    shelf.fulfil(&bought, Box::new(|_| {}));
                }
                Next::Earlier(product) => shelf.fulfil(
                    &bought,
                    Box::new(move |answer| {
                        events(if answer.succeeded {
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
