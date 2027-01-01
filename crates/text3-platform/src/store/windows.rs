//! The Microsoft Store: `Windows.Services.Store`, as Microsoft documents it
//! for desktop apps. Only the calls are here; what their answers mean is
//! decided in `addons.rs`.
//!
//! Every call returns at once and answers on a thread of the system's. No
//! panic leaves a callback. Nothing here is called before the window asks
//! for the prices.
//!
//! Outside a Store package (no package identity: the portable build with
//! the `store` feature, or `cargo run`) the store is not asked at all, and
//! the window says it could not reach it.

use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use windows::Services::Store::{
    StoreConsumableStatus, StoreContext, StoreProductQueryResult, StorePurchaseStatus,
};
use windows::Win32::Foundation::{E_FAIL, HWND};
use windows::Win32::UI::Shell::IInitializeWithWindow;
use windows::core::{GUID, HSTRING, Interface, RuntimeType};
use windows_collections::IIterable;
use windows_future::IAsyncOperation;
use windows_sys::Win32::Foundation::APPMODEL_ERROR_NO_PACKAGE;

use super::addons::{Addons, Done, Fulfilled, Listed, Listing, PurchaseStatus, Purchased, Shelf};
use super::{Events, Store};
use crate::NativeWindow;

/// `ProductKind` of a developer-managed consumable.
const KIND: &str = "UnmanagedConsumable";

/// `HRESULT_FROM_WIN32(APPMODEL_ERROR_NO_PACKAGE)`.
const NO_PACKAGE: i32 = (0x8007_0000 | APPMODEL_ERROR_NO_PACKAGE) as i32;

/// What the store said went wrong, as its code only, on stderr as the app's
/// other notes. A write that fails is ignored.
fn note(code: i32) {
    if code != 0 {
        let _ = writeln!(std::io::stderr(), "text3: store error {code:#010x}");
    }
}

struct Context {
    /// The HWND that owns the purchase dialog.
    window: Option<isize>,
    /// Made at the first call.
    context: OnceLock<StoreContext>,
}

impl Context {
    /// The user's store, with the app's window as the dialogs' owner: a
    /// desktop app's calls fail or answer wrongly without one.
    fn get(&self) -> windows::core::Result<&StoreContext> {
        if crate::package_family_name().is_none() {
            return Err(windows::core::HRESULT(NO_PACKAGE).into());
        }
        if let Some(context) = self.context.get() {
            return Ok(context);
        }
        let window = self.window.ok_or(E_FAIL)?;
        let context = StoreContext::GetDefault()?;
        let owner: IInitializeWithWindow = context.cast()?;
        // SAFETY: the HWND of the app's own window, which lives as long as
        // the app that holds this store.
        #[allow(unsafe_code)]
        unsafe {
            owner.Initialize(HWND(window as *mut _))?;
        }
        Ok(self.context.get_or_init(|| context))
    }
}

/// Call `done` with what `read` makes of the operation's end, once, also
/// when the call could not be made.
fn follow<T: RuntimeType + 'static, A: 'static>(
    operation: windows::core::Result<IAsyncOperation<T>>,
    read: fn(windows::core::Result<T>) -> A,
    done: Done<A>,
) {
    let operation = match operation {
        Ok(operation) => operation,
        Err(error) => return done(read(Err(error))),
    };
    let done = Arc::new(Mutex::new(Some(done)));
    let take =
        |done: &Mutex<Option<Done<A>>>| done.lock().unwrap_or_else(PoisonError::into_inner).take();
    let answered = Arc::clone(&done);
    let registered = operation.when(move |result| {
        // A panic must not unwind into the system.
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if let Some(done) = take(&answered) {
                done(read(result));
            }
        }));
    });
    if let Err(error) = registered
        && let Some(done) = take(&done)
    {
        done(read(Err(error)));
    }
}

fn listing(result: windows::core::Result<StoreProductQueryResult>) -> Listing {
    let read = || -> windows::core::Result<Listing> {
        let result = result?;
        let mut items = Vec::new();
        for pair in result.Products()? {
            let product = pair.Value()?;
            items.push(Listed {
                token: product.InAppOfferToken()?.to_string(),
                store_id: product.StoreId()?.to_string(),
                price: product.Price()?.FormattedPrice()?.to_string(),
            });
        }
        Ok(Listing {
            items,
            error: result.ExtendedError()?.0,
        })
    };
    let listing = read().unwrap_or_else(|e| Listing {
        items: Vec::new(),
        error: e.code().0,
    });
    note(listing.error);
    listing
}

fn purchased(
    result: windows::core::Result<windows::Services::Store::StorePurchaseResult>,
) -> Purchased {
    let read = || -> windows::core::Result<Purchased> {
        let result = result?;
        let status = match result.Status()? {
            StorePurchaseStatus::Succeeded => PurchaseStatus::Succeeded,
            StorePurchaseStatus::AlreadyPurchased => PurchaseStatus::AlreadyPurchased,
            StorePurchaseStatus::NotPurchased => PurchaseStatus::NotPurchased,
            StorePurchaseStatus::NetworkError => PurchaseStatus::NetworkError,
            StorePurchaseStatus::ServerError => PurchaseStatus::ServerError,
            _ => PurchaseStatus::Unknown,
        };
        // The status stands even if the error cannot be read.
        Ok(Purchased {
            status,
            error: result.ExtendedError().map_or(0, |e| e.0),
        })
    };
    let answer = read().unwrap_or_else(|e| Purchased {
        status: PurchaseStatus::Unknown,
        error: e.code().0,
    });
    note(answer.error);
    answer
}

fn fulfilled(
    result: windows::core::Result<windows::Services::Store::StoreConsumableResult>,
) -> Fulfilled {
    let read = || -> windows::core::Result<Fulfilled> {
        let result = result?;
        Ok(Fulfilled {
            succeeded: result.Status()? == StoreConsumableStatus::Succeeded,
            error: result.ExtendedError().map_or(0, |e| e.0),
        })
    };
    let answer = read().unwrap_or_else(|e| Fulfilled {
        succeeded: false,
        error: e.code().0,
    });
    note(answer.error);
    answer
}

fn kinds() -> IIterable<HSTRING> {
    IIterable::from(vec![HSTRING::from(KIND)])
}

impl Shelf for Context {
    fn products(&self, done: Done<Listing>) {
        let call = self
            .get()
            .and_then(|c| c.GetAssociatedStoreProductsAsync(&kinds()));
        follow(call, listing, done);
    }

    fn held(&self, done: Done<Listing>) {
        let call = self.get().and_then(|c| c.GetUserCollectionAsync(&kinds()));
        follow(call, listing, done);
    }

    fn request(&self, store_id: &str, done: Done<Purchased>) {
        let call = self
            .get()
            .and_then(|c| c.RequestPurchaseAsync(&HSTRING::from(store_id)));
        follow(call, purchased, done);
    }

    fn fulfil(&self, store_id: &str, tracking: u128, done: Done<Fulfilled>) {
        let call = self.get().and_then(|c| {
            c.ReportConsumableFulfillmentAsync(
                &HSTRING::from(store_id),
                1,
                GUID::from_u128(tracking),
            )
        });
        follow(call, fulfilled, done);
    }

    fn tracking_id(&self) -> Option<u128> {
        GUID::new().ok().map(|id| id.to_u128())
    }
}

/// The Microsoft Store, its dialogs owned by `window`. No call is made here.
pub(super) fn connect(window: NativeWindow, events: Events) -> Option<Box<dyn Store>> {
    let context = Context {
        window: window.hwnd(),
        context: OnceLock::new(),
    };
    Some(Box::new(Addons::new(context, events)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Event;

    /// A test run has no package identity, so the store is not asked; and
    /// without a window there is nothing a dialog could belong to.
    #[test]
    fn outside_a_package_the_store_is_unreachable() {
        assert_eq!(crate::package_family_name(), None);
        let events: Arc<Mutex<Vec<Event>>> = Arc::default();
        let sink = Arc::clone(&events);
        let Some(mut store) = connect(
            NativeWindow::default(),
            Arc::new(move |e| sink.lock().unwrap_or_else(PoisonError::into_inner).push(e)),
        ) else {
            panic!("a store build connects");
        };
        store.ask_prices();
        assert_eq!(
            *events.lock().unwrap_or_else(PoisonError::into_inner),
            [Event::Unreachable]
        );
    }
}
