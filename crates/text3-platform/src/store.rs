//! The store's side of the optional support purchase (#1262): what the
//! Mac App Store (StoreKit, `store/macos.rs`) and the Microsoft Store
//! (Windows.Services.Store, `store/windows.rs`) implementations do. In any
//! other build [`present`] is false, [`connect`] gives nothing and nothing
//! shows the purchase.
//!
//! The rules for an implementation:
//!
//! - [`connect`] is called once the first frame is on screen, at every
//!   start of a build with a store, not when the window first opens: a
//!   purchase approved since the last run must be reported and finished.
//!   It is called again only if it gave nothing, when the person opens the
//!   window or tries again.
//! - [`connect`] and the [`Store`] methods are called on the UI thread and
//!   return at once; the work happens in the store's own callbacks or on a
//!   thread of the implementation.
//! - Results go to the [`Events`] sink, from any thread and at any time,
//!   also long after the window closed (a purchase approved later).
//!   Repeating an event does no harm.
//! - Every purchase event names the product it is about.
//! - The two products are consumable: finish every transaction with the
//!   store, or it cannot be bought again.
//! - Prices are the store's own localized price text.
//! - No network use before [`Store::ask_prices`] or [`Store::buy`], apart
//!   from what the system's store service does by itself for an app that
//!   listens to its transactions.
//! - The [`NativeWindow`] given to [`connect`] owns the purchase dialog:
//!   on Windows it holds the HWND that `IInitializeWithWindow` needs (this
//!   module can read it). It may be unknown; then there is no owner.

use std::sync::Arc;

use crate::NativeWindow;

#[cfg(any(test, all(target_os = "macos", feature = "store")))]
mod transaction;

#[cfg(all(target_os = "macos", feature = "store"))]
mod macos;

#[cfg(any(test, all(windows, feature = "store")))]
mod addons;

#[cfg(all(windows, feature = "store"))]
mod windows;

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
    /// The purchase waits for approval (Ask to Buy).
    Pending(Product),
    /// The person cancelled the purchase.
    Cancelled(Product),
    /// The purchase did not go through.
    Failed(Product),
    /// Bought, and the transaction is finished.
    Bought(Product),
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
    cfg!(all(any(target_os = "macos", windows), feature = "store"))
}

/// Connect to the store, which sends what it reports to `events`; `window`
/// is to own its dialogs.
#[must_use]
pub fn connect(window: NativeWindow, events: Events) -> Option<Box<dyn Store>> {
    #[cfg(all(windows, feature = "store"))]
    return windows::connect(window, events);
    #[cfg(all(target_os = "macos", feature = "store"))]
    {
        let _ = window;
        macos::connect(events)
    }
    #[cfg(not(all(any(target_os = "macos", windows), feature = "store")))]
    {
        let _ = window;
        drop(events);
        None
    }
}
