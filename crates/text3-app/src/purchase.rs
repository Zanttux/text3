//! The state of the support window's purchases (#1262): what the person
//! asked and what the store said, free of UI. The store's events may come
//! late, repeated or out of order.

use text3_platform::store::{Event, Product};

/// The window's one status line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Loading,
    Unreachable,
    Disabled,
    Working,
    Pending,
    Failed,
    Bought,
}

impl Status {
    /// The localization message of the line.
    #[must_use]
    pub fn message_id(self) -> &'static str {
        match self {
            Self::Loading => "support-loading",
            Self::Unreachable => "support-unreachable",
            Self::Disabled => "support-disabled",
            Self::Working => "support-working",
            Self::Pending => "support-pending",
            Self::Failed => "support-failed",
            Self::Bought => "support-bought",
        }
    }
}

#[derive(Debug, Default)]
enum Prices {
    #[default]
    Loading,
    Ready {
        small: String,
        large: String,
    },
    Unreachable,
    Disabled,
}

/// How the last purchase to end went, until it has been seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Bought,
    Failed,
}

/// What is known of one amount's purchases.
#[derive(Debug, Default, Clone, Copy)]
struct Amount {
    /// One waits for approval.
    waiting: bool,
    /// The last one ended: a late "waiting" is not believed.
    over: bool,
}

/// One for the life of the program, so what the store says while the
/// window is closed is not lost.
#[derive(Debug, Default)]
pub struct Purchase {
    prices: Prices,
    /// Asked of the store and not yet answered.
    working: Option<Product>,
    end: Option<End>,
    /// Indexed by [`Product`].
    amounts: [Amount; 2],
}

impl Purchase {
    /// The window opened: the prices are to be asked for. A purchase in
    /// progress stays one, and an end not yet seen is shown.
    pub fn open(&mut self) {
        self.prices = Prices::Loading;
    }

    /// The window closed: what its line said has been seen.
    pub fn close(&mut self) {
        if matches!(self.status(), Some(Status::Failed | Status::Bought)) {
            self.end = None;
        }
    }

    /// Try again. True when the prices are to be asked for.
    pub fn retry(&mut self) -> bool {
        if self.status() != Some(Status::Unreachable) {
            return false;
        }
        self.prices = Prices::Loading;
        true
    }

    /// An amount was chosen. True when the store is to be asked to buy.
    pub fn buy(&mut self, product: Product) -> bool {
        let buy = self.can_buy(product);
        if buy {
            self.working = Some(product);
            self.end = None;
            self.amounts[product as usize].over = false;
        }
        buy
    }

    pub fn event(&mut self, event: Event) {
        match event {
            Event::Prices { small, large } => self.prices = Prices::Ready { small, large },
            // Late or repeated after the prices came: they still stand.
            Event::Unreachable => {
                if !matches!(self.prices, Prices::Ready { .. }) {
                    self.prices = Prices::Unreachable;
                }
            }
            Event::Disabled => {
                self.prices = Prices::Disabled;
                self.working = None;
            }
            Event::Pending(product) => {
                if !self.amounts[product as usize].over {
                    self.answered(product);
                    self.amounts[product as usize].waiting = true;
                }
            }
            Event::Cancelled(product) => self.over(product),
            Event::Failed(product) => {
                let asked = self.working == Some(product) || self.amounts[product as usize].waiting;
                if asked {
                    self.end = Some(End::Failed);
                }
                self.over(product);
            }
            // Also one never asked for here: approved since the last run.
            Event::Bought(product) => {
                self.end = Some(End::Bought);
                self.over(product);
            }
        }
    }

    /// The store said something about `product`: it is not being asked for
    /// any more. The other amount's purchase goes on.
    fn answered(&mut self, product: Product) {
        if self.working == Some(product) {
            self.working = None;
        }
    }

    fn over(&mut self, product: Product) {
        self.answered(product);
        self.amounts[product as usize] = Amount {
            waiting: false,
            over: true,
        };
    }

    #[must_use]
    pub fn status(&self) -> Option<Status> {
        if self.working.is_some() {
            return Some(Status::Working);
        }
        if self.end == Some(End::Bought) {
            return Some(Status::Bought);
        }
        match self.prices {
            Prices::Loading => Some(Status::Loading),
            Prices::Unreachable => Some(Status::Unreachable),
            Prices::Disabled => Some(Status::Disabled),
            Prices::Ready { .. } if self.end == Some(End::Failed) => Some(Status::Failed),
            Prices::Ready { .. } => self
                .amounts
                .iter()
                .any(|a| a.waiting)
                .then_some(Status::Pending),
        }
    }

    /// The small and large price, when the amounts are shown.
    #[must_use]
    pub fn prices(&self) -> Option<(&str, &str)> {
        match &self.prices {
            Prices::Ready { small, large } => Some((small, large)),
            _ => None,
        }
    }

    /// Whether `product` can be chosen now: one purchase is asked for at a
    /// time, and not the amount that waits for approval, so that what the
    /// store says later is about one purchase. A refused request sends no
    /// event: that amount stays unavailable until the next start, the
    /// other one works.
    #[must_use]
    pub fn can_buy(&self, product: Product) -> bool {
        self.working.is_none() && !self.amounts[product as usize].waiting && self.prices().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prices() -> Event {
        Event::Prices {
            small: "4,99 €".into(),
            large: "19,99 €".into(),
        }
    }

    fn ready() -> Purchase {
        let mut p = Purchase::default();
        p.open();
        p.event(prices());
        p
    }

    use Product::{Large, Small};

    fn working() -> Purchase {
        let mut p = ready();
        assert!(p.buy(Small));
        p
    }

    #[test]
    fn loads_then_shows_the_prices_and_no_line() {
        let mut p = Purchase::default();
        p.open();
        assert_eq!(p.status(), Some(Status::Loading));
        assert_eq!(p.prices(), None);
        assert!(!p.buy(Small), "nothing to buy before the prices");
        p.event(prices());
        assert_eq!(p.status(), None);
        assert_eq!(p.prices(), Some(("4,99 €", "19,99 €")));
        assert!(p.can_buy(Small) && p.can_buy(Large));
    }

    #[test]
    fn unreachable_offers_one_retry() {
        let mut p = Purchase::default();
        p.open();
        p.event(Event::Unreachable);
        assert_eq!(p.status(), Some(Status::Unreachable));
        assert_eq!(p.prices(), None);
        assert!(p.retry());
        assert!(!p.retry(), "a second activation asks nothing");
        assert_eq!(p.status(), Some(Status::Loading));
        p.event(prices());
        assert_eq!(p.status(), None);
        p.event(Event::Unreachable);
        assert_eq!(p.status(), None, "late: the prices are here");
        assert!(p.prices().is_some());
    }

    #[test]
    fn turned_off_hides_the_amounts_until_prices_come() {
        let mut p = working();
        p.event(Event::Disabled);
        assert_eq!(p.status(), Some(Status::Disabled));
        assert_eq!(p.prices(), None);
        assert!(!p.buy(Small));
        assert!(!p.retry());
        p.event(prices());
        assert_eq!(p.status(), None);
        assert!(p.can_buy(Small));
    }

    #[test]
    fn a_second_activation_buys_nothing() {
        let mut p = working();
        assert_eq!(p.status(), Some(Status::Working));
        assert!(!p.can_buy(Small) && !p.can_buy(Large));
        assert!(!p.buy(Small) && !p.buy(Large));
    }

    #[test]
    fn each_end_of_a_purchase() {
        for (event, status) in [
            (Event::Bought(Small), Some(Status::Bought)),
            (Event::Failed(Small), Some(Status::Failed)),
            (Event::Cancelled(Small), None),
        ] {
            let mut p = working();
            p.event(event.clone());
            p.event(event.clone());
            assert_eq!(p.status(), status, "{event:?}");
            assert!(p.buy(Small), "{event:?}: it can be bought again");
            assert_eq!(p.status(), Some(Status::Working));
        }
    }

    /// The amount that waits for approval is not asked for twice; the
    /// other one can be bought.
    #[test]
    fn a_second_purchase_runs_while_one_waits_for_approval() {
        let mut p = working();
        p.event(Event::Pending(Small));
        assert_eq!(p.status(), Some(Status::Pending));
        assert!(!p.can_buy(Small));
        assert!(p.buy(Large));
        for (first, then) in [
            (Event::Pending(Small), Status::Working),
            (Event::Cancelled(Small), Status::Working),
            (Event::Failed(Small), Status::Working),
            (Event::Bought(Small), Status::Working),
        ] {
            p.event(first.clone());
            assert_eq!(p.status(), Some(then), "{first:?}");
            assert!(!p.can_buy(Large), "{first:?} is not the second's");
            assert!(!p.can_buy(Small), "{first:?}: one at a time");
        }
        p.event(Event::Bought(Large));
        assert!(p.can_buy(Small) && p.can_buy(Large));
    }

    #[test]
    fn a_failure_of_the_first_is_told_after_the_second() {
        let mut p = working();
        p.event(Event::Pending(Small));
        assert!(p.buy(Large));
        p.event(Event::Failed(Small));
        p.event(Event::Cancelled(Large));
        assert_eq!(p.status(), Some(Status::Failed));
    }

    #[test]
    fn out_of_order_events_never_stick() {
        // After the thanks, what is late changes nothing.
        let mut p = working();
        p.event(Event::Bought(Small));
        for late in [
            Event::Pending(Small),
            Event::Failed(Small),
            Event::Cancelled(Small),
        ] {
            p.event(late.clone());
            assert_eq!(p.status(), Some(Status::Bought), "{late:?}");
            assert!(p.can_buy(Small), "{late:?}");
        }
        // Ends nobody waits for say nothing.
        let mut p = ready();
        for end in [Event::Failed(Large), Event::Cancelled(Large)] {
            p.event(end);
            assert_eq!(p.status(), None);
        }
        p.event(Event::Pending(Large));
        assert_eq!(p.status(), None, "already over");
    }

    #[test]
    fn approval_comes_later() {
        let mut p = working();
        p.event(Event::Pending(Small));
        p.event(Event::Bought(Small));
        assert_eq!(p.status(), Some(Status::Bought));
        assert!(p.can_buy(Small));
    }

    #[test]
    fn closed_during_a_purchase() {
        let mut p = working();
        p.close();
        p.open();
        assert_eq!(p.status(), Some(Status::Working), "still in progress");
        p.event(prices());
        assert!(!p.buy(Large));
        p.close();
        p.event(Event::Bought(Small));
        p.open();
        assert_eq!(p.status(), Some(Status::Bought), "told when reopened");
        p.close();
        p.open();
        assert_eq!(p.status(), Some(Status::Loading), "and only once");
    }

    #[test]
    fn approved_while_closed_and_never_asked_here() {
        let mut p = Purchase::default();
        p.event(Event::Bought(Large));
        p.open();
        assert_eq!(p.status(), Some(Status::Bought));
    }

    #[test]
    fn waiting_for_approval_survives_reopening() {
        let mut p = working();
        p.event(Event::Pending(Small));
        p.close();
        p.open();
        assert_eq!(p.status(), Some(Status::Loading));
        p.event(prices());
        assert_eq!(p.status(), Some(Status::Pending));
        p.close();
        p.open();
        p.event(Event::Unreachable);
        assert_eq!(p.status(), Some(Status::Unreachable));
        assert!(p.retry());
    }

    #[test]
    fn a_failure_is_kept_until_it_has_been_seen() {
        let mut p = working();
        p.close();
        p.event(Event::Failed(Small));
        // Closed again before it could show: loading, then unreachable.
        p.open();
        p.close();
        p.open();
        p.event(Event::Unreachable);
        p.close();
        p.open();
        p.event(Event::Unreachable);
        assert!(p.retry());
        p.event(prices());
        assert_eq!(p.status(), Some(Status::Failed));
        p.close();
        p.open();
        p.event(prices());
        assert_eq!(p.status(), None, "seen");
    }
}
