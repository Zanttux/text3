//! What a StoreKit transaction means for the app: plain Rust, apart from
//! the calls (`macos.rs`), so that it is tested on every system.

use super::{Event, Product};

/// The two consumable products as App Store Connect knows them.
const IDS: [(Product, &str); 2] = [
    (Product::Small, "io.github.zanttux.text3.support.small"),
    (Product::Large, "io.github.zanttux.text3.support.large"),
];

/// `SKErrorDomain`, and its `SKErrorPaymentCancelled`.
pub(crate) const ERROR_DOMAIN: &str = "SKErrorDomain";
const CANCELLED: isize = 2;

/// The identifiers to ask the store about.
pub(crate) fn ids() -> [&'static str; 2] {
    IDS.map(|(_, id)| id)
}

pub(crate) fn product(id: &str) -> Option<Product> {
    IDS.iter().find(|(_, i)| *i == id).map(|(p, _)| *p)
}

/// `SKPaymentTransactionState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    Purchasing,
    Purchased,
    Failed,
    Restored,
    Deferred,
    /// One that a later system added.
    Unknown,
}

/// What to do about a transaction: finish it (first), then report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Outcome {
    pub finish: bool,
    pub event: Option<Event>,
}

/// `error` is the transaction's error, as its domain and code.
///
/// A transaction is finished once it has ended. One still being bought or
/// waiting for approval must not be: StoreKit raises an exception. A product
/// Text³ does not sell is finished too, or it would stay in the queue,
/// and nothing is said of it.
pub(crate) fn outcome(state: State, error: Option<(&str, isize)>, id: &str) -> Outcome {
    let finish = matches!(state, State::Purchased | State::Failed | State::Restored);
    let event = product(id).and_then(|product| match state {
        State::Purchased => Some(Event::Bought(product)),
        State::Failed if error == Some((ERROR_DOMAIN, CANCELLED)) => {
            Some(Event::Cancelled(product))
        }
        State::Failed => Some(Event::Failed(product)),
        State::Deferred => Some(Event::Pending(product)),
        State::Purchasing | State::Restored | State::Unknown => None,
    });
    Outcome { finish, event }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "io.github.zanttux.text3.support.small";
    const LARGE: &str = "io.github.zanttux.text3.support.large";

    fn out(finish: bool, event: Option<Event>) -> Outcome {
        Outcome { finish, event }
    }

    #[test]
    fn the_two_products() {
        assert_eq!(ids(), [SMALL, LARGE]);
        assert_eq!(product(SMALL), Some(Product::Small));
        assert_eq!(product(LARGE), Some(Product::Large));
        assert_eq!(product("io.github.zanttux.text3.support"), None);
    }

    #[test]
    fn bought_is_finished_and_told() {
        assert_eq!(
            outcome(State::Purchased, None, LARGE),
            out(true, Some(Event::Bought(Product::Large)))
        );
    }

    #[test]
    fn cancelled_is_apart_from_failed() {
        let cancel = Some((ERROR_DOMAIN, 2));
        assert_eq!(
            outcome(State::Failed, cancel, SMALL),
            out(true, Some(Event::Cancelled(Product::Small)))
        );
        for error in [None, Some((ERROR_DOMAIN, 0)), Some(("NSURLErrorDomain", 2))] {
            assert_eq!(
                outcome(State::Failed, error, SMALL),
                out(true, Some(Event::Failed(Product::Small))),
                "{error:?}"
            );
        }
    }

    #[test]
    fn waiting_for_approval_is_not_finished() {
        assert_eq!(
            outcome(State::Deferred, None, SMALL),
            out(false, Some(Event::Pending(Product::Small)))
        );
    }

    /// Finishing one that is still being bought raises an exception.
    #[test]
    fn nothing_is_done_while_purchasing_or_for_a_new_state() {
        for state in [State::Purchasing, State::Unknown] {
            for id in [SMALL, "other"] {
                assert_eq!(outcome(state, None, id), out(false, None), "{state:?}");
            }
        }
    }

    /// A consumable is never restored; should one be, it is only finished.
    #[test]
    fn restored_is_only_finished() {
        assert_eq!(outcome(State::Restored, None, SMALL), out(true, None));
    }

    #[test]
    fn unknown_products_are_finished_and_ignored() {
        for state in [State::Purchased, State::Failed, State::Restored] {
            assert_eq!(outcome(state, None, "other"), out(true, None), "{state:?}");
        }
        assert_eq!(outcome(State::Deferred, None, "other"), out(false, None));
    }
}
