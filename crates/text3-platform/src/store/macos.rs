//! The Mac App Store: StoreKit's original API, `SKProductsRequest` and the
//! `SKPaymentQueue` observer (docs/APP_STORE.md says why not StoreKit 2,
//! which only Swift can call). What a transaction means is decided in
//! `transaction.rs`; this file makes the calls.
//!
//! One Objective-C object is the delegate of the price request and the
//! observer of the payment queue. StoreKit holds neither reference, so
//! [`Connected`] owns the object and the request and unhooks both when
//! dropped. The callbacks may come on any thread, and no panic leaves them.

// Apple deprecated the whole of this API (macOS 15); it is the one Rust can
// call.
#![allow(deprecated)]

use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, PoisonError};

use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AllocAnyThread, DefinedClass, MainThreadMarker, define_class, msg_send};
use objc2_foundation::{
    NSArray, NSDecimalNumber, NSError, NSLocale, NSNumberFormatter, NSNumberFormatterStyle, NSSet,
    NSString,
};
use objc2_store_kit::{
    SKPayment, SKPaymentQueue, SKPaymentTransaction, SKPaymentTransactionObserver,
    SKPaymentTransactionState, SKProduct, SKProductsRequest, SKProductsRequestDelegate,
    SKProductsResponse, SKRequest, SKRequestDelegate,
};

use super::transaction::{self, State};
use super::{Event, Events, Product, Store};

/// The store's own text for `price`: its currency and its locale's way of
/// writing an amount.
fn price_text(price: &NSDecimalNumber, locale: &NSLocale) -> Option<String> {
    let formatter = NSNumberFormatter::new();
    formatter.setNumberStyle(NSNumberFormatterStyle::CurrencyStyle);
    formatter.setLocale(Some(locale));
    formatter.stringFromNumber(price).map(|s| s.to_string())
}

struct Ivars {
    events: Events,
    /// The products of the last answer, which a payment is made from.
    products: Mutex<Vec<(Product, Retained<SKProduct>)>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and the class does
    // not implement Drop. StoreKit may call from any thread: `Events` is
    // Send and Sync, the products are behind a lock and `SKProduct` does
    // not change.
    #[unsafe(super(NSObject))]
    #[name = "Text3StoreObserver"]
    #[ivars = Ivars]
    struct Observer;

    // SAFETY: NSObjectProtocol asks nothing more of an NSObject subclass.
    unsafe impl NSObjectProtocol for Observer {}

    // SAFETY: the signatures are the protocol's.
    unsafe impl SKRequestDelegate for Observer {
        // SAFETY: as in the protocol.
        #[unsafe(method(request:didFailWithError:))]
        fn failed(&self, _request: &SKRequest, error: &NSError) {
            guarded(|| {
                note(error);
                self.send(Event::Unreachable);
            });
        }
    }

    // SAFETY: the signatures are the protocol's.
    unsafe impl SKProductsRequestDelegate for Observer {
        // SAFETY: as in the protocol.
        #[unsafe(method(productsRequest:didReceiveResponse:))]
        fn answered(&self, _request: &SKProductsRequest, response: &SKProductsResponse) {
            guarded(|| self.take_prices(response));
        }
    }

    // SAFETY: the signatures are the protocol's.
    unsafe impl SKPaymentTransactionObserver for Observer {
        // SAFETY: as in the protocol. Also called for what an earlier run
        // left unfinished, once the observer is added.
        #[unsafe(method(paymentQueue:updatedTransactions:))]
        fn updated(&self, queue: &SKPaymentQueue, transactions: &NSArray<SKPaymentTransaction>) {
            for item in transactions.iter() {
                guarded(|| self.take_transaction(queue, &item));
            }
        }
    }
);

/// What the store said went wrong, as its domain and code only (no
/// description or user info, which may name the person), on stderr as the
/// app's other notes. A write that fails is ignored.
fn note(error: &NSError) {
    let _ = writeln!(
        std::io::stderr(),
        "text3: store error {} {}",
        error.domain(),
        error.code()
    );
}

/// A panic must not unwind into Objective-C.
fn guarded(work: impl FnOnce()) {
    let _ = catch_unwind(AssertUnwindSafe(work));
}

impl Observer {
    fn new(events: Events) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Ivars {
            events,
            products: Mutex::new(Vec::new()),
        });
        // SAFETY: NSObject's designated initializer, on a fresh allocation.
        #[allow(unsafe_code)]
        unsafe {
            msg_send![super(this), init]
        }
    }

    fn send(&self, event: Event) {
        (self.ivars().events)(event);
    }

    fn product(&self, product: Product) -> Option<Retained<SKProduct>> {
        let products = self.ivars().products.lock();
        let products = products.unwrap_or_else(PoisonError::into_inner);
        let found = products.iter().find(|(p, _)| *p == product);
        found.map(|(_, sk)| sk.clone())
    }

    /// Both prices or none: the window offers both amounts.
    fn take_prices(&self, response: &SKProductsResponse) {
        let mut products = Vec::new();
        let (mut small, mut large) = (None, None);
        // SAFETY: plain getters on the response StoreKit passed in and on
        // its products.
        #[allow(unsafe_code)]
        for sk in unsafe { response.products() }.iter() {
            // SAFETY: as above.
            #[allow(unsafe_code)]
            let (id, price, locale) =
                unsafe { (sk.productIdentifier(), sk.price(), sk.priceLocale()) };
            let Some(product) = transaction::product(&id.to_string()) else {
                continue;
            };
            let text = price_text(&price, &locale);
            match product {
                Product::Small => small = text,
                Product::Large => large = text,
            }
            products.push((product, sk));
        }
        *self
            .ivars()
            .products
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = products;
        self.send(match (small, large) {
            (Some(small), Some(large)) => Event::Prices { small, large },
            _ => Event::Unreachable,
        });
    }

    fn take_transaction(&self, queue: &SKPaymentQueue, item: &SKPaymentTransaction) {
        // SAFETY: plain getters on a transaction StoreKit passed in.
        #[allow(unsafe_code)]
        let (state, id, error) = unsafe {
            (
                item.transactionState(),
                item.payment().productIdentifier(),
                item.error(),
            )
        };
        let state = match state {
            SKPaymentTransactionState::Purchasing => State::Purchasing,
            SKPaymentTransactionState::Purchased => State::Purchased,
            SKPaymentTransactionState::Failed => State::Failed,
            SKPaymentTransactionState::Restored => State::Restored,
            SKPaymentTransactionState::Deferred => State::Deferred,
            _ => State::Unknown,
        };
        // A closed purchase sheet arrives as one too.
        if state == State::Failed
            && let Some(error) = &error
        {
            note(error);
        }
        let error = error.map(|e| (e.domain().to_string(), e.code()));
        let error = error
            .as_ref()
            .map(|(domain, code)| (domain.as_str(), *code));
        let outcome = transaction::outcome(state, error, &id.to_string());
        if outcome.finish {
            // SAFETY: the transaction has ended (`outcome`), on the queue
            // that reported it.
            #[allow(unsafe_code)]
            unsafe {
                queue.finishTransaction(item);
            }
        }
        if let Some(event) = outcome.event {
            self.send(event);
        }
    }
}

/// The store, while connected.
struct Connected {
    observer: Retained<Observer>,
    queue: Retained<SKPaymentQueue>,
    /// The price request, kept while it may still answer.
    request: Option<Retained<SKProductsRequest>>,
    /// `canMakePayments`.
    may_pay: fn() -> bool,
}

impl std::fmt::Debug for Connected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connected").finish_non_exhaustive()
    }
}

impl Connected {
    /// Listens to `queue` from here on, which also brings what an earlier
    /// run left unfinished.
    fn new(queue: Retained<SKPaymentQueue>, events: Events, may_pay: fn() -> bool) -> Self {
        let observer = Observer::new(events);
        // SAFETY: the observer implements the protocol, and it is removed
        // before it is released (`Drop`).
        #[allow(unsafe_code)]
        unsafe {
            queue.addTransactionObserver(ProtocolObject::from_ref(&*observer));
        }
        Self {
            observer,
            queue,
            request: None,
            may_pay,
        }
    }

    /// Unhook the request before it or its delegate goes away.
    fn end_request(&mut self) {
        if let Some(request) = self.request.take() {
            // SAFETY: no delegate, then cancel: nothing more is called.
            #[allow(unsafe_code)]
            unsafe {
                request.setDelegate(None);
                request.cancel();
            }
        }
    }
}

impl Store for Connected {
    fn ask_prices(&mut self) {
        if !(self.may_pay)() {
            self.observer.send(Event::Disabled);
            return;
        }
        self.end_request();
        let ids = transaction::ids().map(NSString::from_str);
        let ids = NSSet::from_retained_slice(&ids);
        // SAFETY: a set of strings, as asked; the delegate implements the
        // protocol and outlives the request (`end_request`).
        #[allow(unsafe_code)]
        let request = unsafe {
            let request =
                SKProductsRequest::initWithProductIdentifiers(SKProductsRequest::alloc(), &ids);
            request.setDelegate(Some(ProtocolObject::from_ref(&*self.observer)));
            request.start();
            request
        };
        self.request = Some(request);
    }

    fn buy(&mut self, product: Product) {
        if !(self.may_pay)() {
            self.observer.send(Event::Disabled);
            return;
        }
        // The amounts are offered only after the prices, so this is there.
        let Some(sk) = self.observer.product(product) else {
            self.observer.send(Event::Failed(product));
            return;
        };
        // SAFETY: a payment for a product StoreKit gave.
        #[allow(unsafe_code)]
        unsafe {
            self.queue.addPayment(&SKPayment::paymentWithProduct(&sk));
        }
    }
}

impl Drop for Connected {
    fn drop(&mut self) {
        self.end_request();
        // SAFETY: the observer added in `new`.
        #[allow(unsafe_code)]
        unsafe {
            self.queue
                .removeTransactionObserver(ProtocolObject::from_ref(&*self.observer));
        }
    }
}

/// The App Store's payment queue. Its purchase sheet belongs to the system,
/// so no window is taken. Nothing is given off the main thread.
pub(super) fn connect(events: Events) -> Option<Box<dyn Store>> {
    MainThreadMarker::new()?;
    // SAFETY: the shared queue, on the main thread.
    #[allow(unsafe_code)]
    let queue = unsafe { SKPaymentQueue::defaultQueue() };
    Some(Box::new(Connected::new(queue, events, may_pay)))
}

fn may_pay() -> bool {
    // SAFETY: a class method without arguments.
    #[allow(unsafe_code)]
    unsafe {
        SKPaymentQueue::canMakePayments()
    }
}

#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;
