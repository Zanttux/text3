//! The state of the support window's purchases (#1262): what the person
//! asked and what the store said, free of UI. The store's events may come
//! late, repeated or out of order.

use text3_platform::store::Event;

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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Flow {
    #[default]
    Idle,
    Working,
    Pending,
    Failed,
    Bought,
}

/// One for the life of the program, so what the store says while the
/// window is closed is not lost.
#[derive(Debug, Default)]
pub struct Purchase {
    prices: Prices,
    flow: Flow,
}

impl Purchase {
    /// The window opened: the prices are to be asked for. A purchase in
    /// progress stays one, and an end not yet seen is shown.
    pub fn open(&mut self) {
        self.prices = Prices::Loading;
    }

    /// The window closed: a failure or the thanks has been seen.
    pub fn close(&mut self) {
        if matches!(self.flow, Flow::Failed | Flow::Bought) {
            self.flow = Flow::Idle;
        }
    }

    /// Try again. True when the prices are to be asked for.
    pub fn retry(&mut self) -> bool {
        if self.status() != Some(Status::Unreachable) {
            return false;
        }
        self.prices = Prices::Loading;
        if self.flow == Flow::Failed {
            self.flow = Flow::Idle;
        }
        true
    }

    /// An amount was chosen. True when the store is to be asked to buy.
    pub fn buy(&mut self) -> bool {
        let buy = self.can_buy();
        if buy {
            self.flow = Flow::Working;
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
                if self.flow == Flow::Working {
                    self.flow = Flow::Idle;
                }
            }
            // Only for a purchase already waiting: a late one must not
            // lock the buttons.
            Event::Working => self.from(&[Flow::Pending], Flow::Working),
            Event::Pending => self.from(&[Flow::Idle, Flow::Working], Flow::Pending),
            Event::Cancelled => self.from(&[Flow::Working, Flow::Pending], Flow::Idle),
            Event::Failed => self.from(&[Flow::Working, Flow::Pending], Flow::Failed),
            Event::Bought => self.flow = Flow::Bought,
        }
    }

    fn from(&mut self, states: &[Flow], to: Flow) {
        if states.contains(&self.flow) {
            self.flow = to;
        }
    }

    #[must_use]
    pub fn status(&self) -> Option<Status> {
        match (self.flow, &self.prices) {
            (Flow::Working, _) => Some(Status::Working),
            (Flow::Bought, _) => Some(Status::Bought),
            (_, Prices::Loading) => Some(Status::Loading),
            (_, Prices::Unreachable) => Some(Status::Unreachable),
            (_, Prices::Disabled) => Some(Status::Disabled),
            (Flow::Idle, Prices::Ready { .. }) => None,
            (Flow::Pending, Prices::Ready { .. }) => Some(Status::Pending),
            (Flow::Failed, Prices::Ready { .. }) => Some(Status::Failed),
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

    /// Whether an amount can be chosen now. Also while one waits for
    /// approval: a refused request sends no event, so nothing else would
    /// give the buttons back.
    #[must_use]
    pub fn can_buy(&self) -> bool {
        self.flow != Flow::Working && self.prices().is_some()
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

    fn working() -> Purchase {
        let mut p = ready();
        assert!(p.buy());
        p
    }

    #[test]
    fn loads_then_shows_the_prices_and_no_line() {
        let mut p = Purchase::default();
        p.open();
        assert_eq!(p.status(), Some(Status::Loading));
        assert_eq!(p.prices(), None);
        assert!(!p.buy(), "nothing to buy before the prices");
        p.event(prices());
        assert_eq!(p.status(), None);
        assert_eq!(p.prices(), Some(("4,99 €", "19,99 €")));
        assert!(p.can_buy());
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
        assert!(!p.buy());
        assert!(!p.retry());
        p.event(prices());
        assert_eq!(p.status(), None);
        assert!(p.can_buy());
    }

    #[test]
    fn a_second_activation_buys_nothing() {
        let mut p = working();
        assert_eq!(p.status(), Some(Status::Working));
        assert!(!p.can_buy());
        assert!(!p.buy());
    }

    #[test]
    fn each_end_of_a_purchase() {
        for (event, status) in [
            (Event::Bought, Some(Status::Bought)),
            (Event::Failed, Some(Status::Failed)),
            (Event::Pending, Some(Status::Pending)),
            (Event::Cancelled, None),
        ] {
            let mut p = working();
            p.event(event.clone());
            p.event(event.clone());
            assert_eq!(p.status(), status, "{event:?}");
            assert!(p.can_buy(), "{event:?}: it can be bought again");
            assert!(p.buy(), "{event:?}");
            assert_eq!(p.status(), Some(Status::Working));
        }
    }

    #[test]
    fn out_of_order_events_never_stick() {
        // After the thanks, what is late changes nothing.
        let mut p = working();
        p.event(Event::Bought);
        for late in [
            Event::Working,
            Event::Pending,
            Event::Failed,
            Event::Cancelled,
        ] {
            p.event(late.clone());
            assert_eq!(p.status(), Some(Status::Bought), "{late:?}");
            assert!(p.can_buy(), "{late:?}");
        }
        // A "working" nobody asked for does not lock the buttons.
        let mut p = ready();
        p.event(Event::Working);
        assert!(p.can_buy());
        for end in [Event::Failed, Event::Cancelled] {
            p.event(end);
            assert_eq!(p.status(), None);
        }
        let mut p = working();
        p.event(Event::Cancelled);
        p.event(Event::Working);
        assert_eq!(p.status(), None);
    }

    #[test]
    fn approval_comes_later() {
        let mut p = working();
        p.event(Event::Pending);
        p.event(Event::Working);
        assert_eq!(p.status(), Some(Status::Working));
        p.event(Event::Bought);
        assert_eq!(p.status(), Some(Status::Bought));
    }

    #[test]
    fn closed_during_a_purchase() {
        let mut p = working();
        p.close();
        p.open();
        assert_eq!(p.status(), Some(Status::Working), "still in progress");
        p.event(prices());
        assert!(!p.buy());
        p.close();
        p.event(Event::Bought);
        p.open();
        assert_eq!(p.status(), Some(Status::Bought), "told when reopened");
        p.close();
        p.open();
        assert_eq!(p.status(), Some(Status::Loading), "and only once");
    }

    #[test]
    fn approved_while_closed_and_never_asked_here() {
        let mut p = Purchase::default();
        p.event(Event::Bought);
        p.open();
        assert_eq!(p.status(), Some(Status::Bought));
    }

    #[test]
    fn waiting_for_approval_survives_reopening() {
        let mut p = working();
        p.event(Event::Pending);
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
}
