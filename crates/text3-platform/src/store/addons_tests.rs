//! The flow of `addons.rs` with a made-up shelf: no store is contacted and
//! no dialog opens.

use super::*;

const SMALL: &str = "9NSMALL00000";
const LARGE: &str = "9NLARGE00000";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    Products,
    Held,
    Request(String),
    Fulfil(String, u128),
}

#[derive(Default)]
struct Script {
    calls: Vec<Call>,
    products: Listing,
    held: Listing,
    purchase: Option<Purchased>,
    /// Fulfilment reports do not get through.
    offline: bool,
    /// Fulfilment reports are answered by [`Rig::answer_reports`].
    slow: bool,
    pending: Vec<Done<Fulfilled>>,
    /// Tracking ids handed out.
    ids: u128,
}

/// Answers each call at once, as an already completed operation does.
#[derive(Clone, Default)]
struct Fake(Arc<Mutex<Script>>);

impl Fake {
    fn script(&self) -> std::sync::MutexGuard<'_, Script> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Shelf for Fake {
    fn products(&self, done: Done<Listing>) {
        let listing = {
            let mut s = self.script();
            s.calls.push(Call::Products);
            s.products.clone()
        };
        done(listing);
    }
    fn held(&self, done: Done<Listing>) {
        let listing = {
            let mut s = self.script();
            s.calls.push(Call::Held);
            s.held.clone()
        };
        done(listing);
    }
    fn request(&self, store_id: &str, done: Done<Purchased>) {
        let answer = {
            let mut s = self.script();
            s.calls.push(Call::Request(store_id.into()));
            s.purchase
        };
        // None: the dialog is still open.
        if let Some(answer) = answer {
            done(answer);
        }
    }
    fn fulfil(&self, store_id: &str, tracking: u128, done: Done<Fulfilled>) {
        let answer = {
            let mut s = self.script();
            s.calls.push(Call::Fulfil(store_id.into(), tracking));
            if s.slow {
                s.pending.push(done);
                return;
            }
            Fulfilled {
                succeeded: !s.offline,
                error: 0,
            }
        };
        done(answer);
    }
    fn tracking_id(&self) -> Option<u128> {
        let mut s = self.script();
        s.ids += 1;
        Some(s.ids)
    }
}

fn item(token: &str, store_id: &str, price: &str) -> Listed {
    Listed {
        token: token.into(),
        store_id: store_id.into(),
        price: price.into(),
    }
}

fn both() -> Listing {
    Listing {
        items: vec![
            item("text3.support.large", LARGE, "19,99 €"),
            item("another", "9NOTHER00000", "1,00 €"),
            item("text3.support.small", SMALL, "4,99 €"),
        ],
        error: 0,
    }
}

fn prices() -> Event {
    Event::Prices {
        small: "4,99 €".into(),
        large: "19,99 €".into(),
    }
}

struct Rig {
    store: Addons<Fake>,
    shelf: Fake,
    events: Arc<Mutex<Vec<Event>>>,
}

impl Rig {
    fn new() -> Self {
        let shelf = Fake::default();
        shelf.script().products = both();
        let events: Arc<Mutex<Vec<Event>>> = Arc::default();
        let sink = Arc::clone(&events);
        let store = Addons::new(
            shelf.clone(),
            Arc::new(move |e| sink.lock().unwrap_or_else(PoisonError::into_inner).push(e)),
        );
        Self {
            store,
            shelf,
            events,
        }
    }

    /// With the prices in, and nothing left from getting them.
    fn ready() -> Self {
        let mut rig = Self::new();
        rig.store.ask_prices();
        rig.take();
        rig
    }

    fn take(&mut self) -> (Vec<Call>, Vec<Event>) {
        let calls = std::mem::take(&mut self.shelf.script().calls);
        let events =
            std::mem::take(&mut *self.events.lock().unwrap_or_else(PoisonError::into_inner));
        (calls, events)
    }

    fn answer_reports(&mut self, succeeded: bool) -> (Vec<Call>, Vec<Event>) {
        let pending = std::mem::take(&mut self.shelf.script().pending);
        for done in pending {
            done(Fulfilled {
                succeeded,
                error: 0,
            });
        }
        self.take()
    }

    fn buy(&mut self, status: PurchaseStatus, error: i32) -> (Vec<Call>, Vec<Event>) {
        self.shelf.script().purchase = Some(Purchased { status, error });
        self.store.buy(Product::Small);
        self.take()
    }
}

fn asked() -> Call {
    Call::Request(SMALL.into())
}

/// A report of the small one with the `n`th tracking id of the run.
fn fulfil(n: u128) -> Call {
    Call::Fulfil(SMALL.into(), n)
}

fn held_small() -> Listing {
    Listing {
        items: vec![item("text3.support.small", SMALL, "")],
        error: 0,
    }
}

#[test]
fn nothing_is_called_before_it_is_asked_for() {
    assert_eq!(Rig::new().take(), (vec![], vec![]));
}

#[test]
fn prices_are_the_stores_own_text_matched_by_product_id() {
    let mut rig = Rig::new();
    rig.store.ask_prices();
    assert_eq!(
        rig.take(),
        (vec![Call::Products, Call::Held], vec![prices()])
    );
}

#[test]
fn one_product_or_an_error_is_unreachable() {
    let one = Listing {
        items: vec![item("text3.support.small", SMALL, "4,99 €")],
        error: 0,
    };
    let no_price = Listing {
        items: vec![
            item("text3.support.small", SMALL, "4,99 €"),
            item("text3.support.large", LARGE, ""),
        ],
        error: 0,
    };
    let failed = Listing {
        items: vec![],
        error: 0x803F_6107_u32 as i32,
    };
    for (listing, ours) in [
        (one, true),
        (no_price, true),
        (failed, false),
        (Listing::default(), false),
    ] {
        let mut rig = Rig::new();
        rig.shelf.script().products = listing.clone();
        rig.store.ask_prices();
        // Unfinished ones are looked for when the store knows an add-on.
        let mut calls = vec![Call::Products];
        calls.extend(ours.then_some(Call::Held));
        assert_eq!(rig.take(), (calls, vec![Event::Unreachable]), "{listing:?}");
        // Nothing to buy by, so no dialog.
        rig.store.buy(Product::Small);
        assert_eq!(
            rig.take(),
            (vec![], vec![Event::Failed(Product::Small)]),
            "{listing:?}"
        );
    }
}

#[test]
fn bought_is_thanked_and_reported_fulfilled() {
    let mut rig = Rig::ready();
    assert_eq!(
        rig.buy(PurchaseStatus::Succeeded, 0),
        (
            vec![asked(), fulfil(1)],
            vec![Event::Bought(Product::Small)]
        )
    );
}

#[test]
fn bought_is_thanked_also_when_the_report_does_not_get_through() {
    let mut rig = Rig::ready();
    rig.shelf.script().offline = true;
    assert_eq!(
        rig.buy(PurchaseStatus::Succeeded, 0),
        (
            vec![asked(), fulfil(1)],
            vec![Event::Bought(Product::Small)]
        )
    );
}

#[test]
fn a_cancelled_purchase_is_only_cancelled() {
    for error in [0, 0x8007_04C7_u32 as i32, 0x8000_4004_u32 as i32] {
        let mut rig = Rig::ready();
        assert_eq!(
            rig.buy(PurchaseStatus::NotPurchased, error),
            (vec![asked()], vec![Event::Cancelled(Product::Small)]),
            "{error:#x}"
        );
    }
}

#[test]
fn every_other_answer_failed_and_nothing_is_fulfilled() {
    for (status, error) in [
        (PurchaseStatus::NotPurchased, 0x8007_0525_u32 as i32),
        (PurchaseStatus::NetworkError, 0),
        (PurchaseStatus::ServerError, 0),
        (PurchaseStatus::Unknown, 0),
    ] {
        let mut rig = Rig::ready();
        assert_eq!(
            rig.buy(status, error),
            (vec![asked()], vec![Event::Failed(Product::Small)]),
            "{status:?} {error:#x}"
        );
    }
}

#[test]
fn nothing_is_said_while_the_dialog_is_open() {
    let mut rig = Rig::ready();
    rig.store.buy(Product::Small);
    assert_eq!(rig.take(), (vec![asked()], vec![]));
}

/// The app ended, or the connection dropped, between the purchase and the
/// report: the next look at the window finishes it, without a dialog.
#[test]
fn an_unfinished_purchase_is_finished_with_the_prices() {
    let mut rig = Rig::new();
    rig.shelf.script().held = Listing {
        items: vec![
            item("text3.support.small", SMALL, ""),
            item("another", "9NOTHER00000", ""),
        ],
        error: 0,
    };
    rig.store.ask_prices();
    assert_eq!(
        rig.take(),
        (vec![Call::Products, Call::Held, fulfil(1)], vec![prices()])
    );
}

#[test]
fn already_bought_is_finished_and_thanked_without_a_second_charge() {
    let mut rig = Rig::ready();
    assert_eq!(
        rig.buy(PurchaseStatus::AlreadyPurchased, 0),
        (
            vec![asked(), fulfil(1)],
            vec![Event::Bought(Product::Small)]
        )
    );
}

#[test]
fn already_bought_that_cannot_be_finished_failed() {
    let mut rig = Rig::ready();
    rig.shelf.script().offline = true;
    assert_eq!(
        rig.buy(PurchaseStatus::AlreadyPurchased, 0),
        (
            vec![asked(), fulfil(1)],
            vec![Event::Failed(Product::Small)]
        )
    );
}

/// The Store IDs of an earlier answer still stand.
#[test]
fn a_later_unreachable_keeps_what_was_found() {
    let mut rig = Rig::ready();
    rig.shelf.script().products = Listing::default();
    rig.store.ask_prices();
    rig.take();
    assert_eq!(
        rig.buy(PurchaseStatus::Succeeded, 0),
        (
            vec![asked(), fulfil(1)],
            vec![Event::Bought(Product::Small)]
        )
    );
}

#[test]
fn an_unfinished_purchase_is_finished_also_with_one_price() {
    let mut rig = Rig::new();
    rig.shelf.script().products.items = vec![item("text3.support.small", SMALL, "4,99 €")];
    rig.shelf.script().held = held_small();
    rig.store.ask_prices();
    assert_eq!(
        rig.take(),
        (
            vec![Call::Products, Call::Held, fulfil(1)],
            vec![Event::Unreachable]
        )
    );
}

/// A press while the unfinished one is being reported: one report, and its
/// end answers the press.
#[test]
fn a_press_during_the_report_shares_it() {
    for (succeeded, event) in [
        (true, Event::Bought(Product::Small)),
        (false, Event::Failed(Product::Small)),
    ] {
        let mut rig = Rig::new();
        rig.shelf.script().held = held_small();
        rig.shelf.script().slow = true;
        rig.store.ask_prices();
        rig.take();
        assert_eq!(
            rig.buy(PurchaseStatus::AlreadyPurchased, 0),
            (vec![asked()], vec![])
        );
        assert_eq!(rig.answer_reports(succeeded), (vec![], vec![event]));
    }
}

/// A repeat, after a failure or after a success the press did not see, is
/// the same report to the store.
#[test]
fn a_repeated_report_has_the_same_tracking_id() {
    for offline in [true, false] {
        let mut rig = Rig::new();
        rig.shelf.script().held = held_small();
        rig.shelf.script().offline = offline;
        rig.store.ask_prices();
        rig.take();
        rig.shelf.script().offline = false;
        assert_eq!(
            rig.buy(PurchaseStatus::AlreadyPurchased, 0),
            (
                vec![asked(), fulfil(1)],
                vec![Event::Bought(Product::Small)]
            ),
            "{offline}"
        );
    }
}

#[test]
fn each_purchase_has_its_own_tracking_id() {
    let mut rig = Rig::ready();
    rig.shelf.script().slow = true;
    for n in [1, 2] {
        // The second is bought while the first report is unanswered: it is
        // not taken for the first.
        assert_eq!(
            rig.buy(PurchaseStatus::Succeeded, 0),
            (
                vec![asked(), fulfil(n)],
                vec![Event::Bought(Product::Small)]
            )
        );
    }
    assert_eq!(rig.answer_reports(true), (vec![], vec![]));
}
