//! The store's side of the optional support purchase (#1262): what the
//! Mac App Store (StoreKit) and the Microsoft Store
//! (Windows.Services.Store) implementations have to do. There is none yet:
//! [`present`] is false and [`connect`] gives nothing, so no build shows
//! the purchase.
//!
//! The rules for an implementation:
//!
//! - [`connect`] and the [`Store`] methods are called on the UI thread and
//!   return at once; the work happens in the store's own callbacks or on a
//!   thread of the implementation.
//! - Results go to the [`Events`] sink, from any thread and at any time,
//!   also long after the window closed (a purchase approved later).
//!   Repeating an event does no harm.
//! - The two products are consumable: finish every transaction with the
//!   store, or it cannot be bought again.
//! - Prices are the store's own localized price text.
//! - No network use before the first call.

use std::sync::Arc;

/// The two support purchases. Neither unlocks anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Product {
    /// "Small support purchase", about 4.99 EUR.
    Small,
    /// "Large support purchase", about 19.99 EUR.
    Large,
}

/// What the store reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The answer to [`Store::ask_prices`].
    Prices { small: String, large: String },
    /// The store could not be reached for the prices.
    Unreachable,
    /// Purchases are turned off on this device.
    Disabled,
    /// A purchase that waited for approval is being handled.
    Working,
    /// The purchase waits for approval (Ask to Buy).
    Pending,
    /// The person cancelled the purchase.
    Cancelled,
    /// The purchase did not go through.
    Failed,
    /// Bought, and the transaction is finished.
    Bought,
}

/// Where an implementation sends its events. Calling it wakes the window.
pub type Events = Arc<dyn Fn(Event) + Send + Sync>;

/// A connected store.
pub trait Store {
    /// Ask for both prices: [`Event::Prices`], [`Event::Unreachable`] or
    /// [`Event::Disabled`] follows.
    fn ask_prices(&mut self);
    /// Start buying `product`. Ends in [`Event::Bought`],
    /// [`Event::Cancelled`], [`Event::Failed`], [`Event::Pending`] or
    /// [`Event::Disabled`].
    fn buy(&mut self, product: Product);
}

/// Whether this build can reach a store. Only a store build asks.
#[must_use]
pub const fn present() -> bool {
    false
}

/// Connect to the store, which sends what it reports to `events`.
#[must_use]
pub fn connect(events: Events) -> Option<Box<dyn Store>> {
    drop(events);
    None
}
