//! The StoreKit side without the store: made-up Objective-C objects stand
//! for the queue, the transactions and the products. Nothing here asks the
//! real queue or starts a request.

#![allow(unsafe_code, clippy::undocumented_unsafe_blocks)]

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use objc2::rc::{Weak, autoreleasepool};
use objc2::{AnyThread, Message, sel};

use super::*;
use crate::store::transaction::ERROR_DOMAIN;

const SMALL: &str = "io.github.zanttux.text3.support.small";
const LARGE: &str = "io.github.zanttux.text3.support.large";

/// What was done to the queue.
#[derive(Default)]
struct Log(RefCell<Vec<&'static str>>);

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "Text3TestQueue"]
    #[ivars = Log]
    struct FakeQueue;

    impl FakeQueue {
        #[unsafe(method(addTransactionObserver:))]
        fn add(&self, _observer: &NSObject) {
            self.ivars().0.borrow_mut().push("add");
        }
        #[unsafe(method(removeTransactionObserver:))]
        fn remove(&self, _observer: &NSObject) {
            self.ivars().0.borrow_mut().push("remove");
        }
        #[unsafe(method(finishTransaction:))]
        fn finish(&self, _transaction: &NSObject) {
            self.ivars().0.borrow_mut().push("finish");
        }
    }
);

struct Bought {
    state: Cell<isize>,
    id: &'static str,
    error: Option<isize>,
}

define_class!(
    /// A transaction that is also its own payment.
    #[unsafe(super(NSObject))]
    #[name = "Text3TestTransaction"]
    #[ivars = Bought]
    struct FakeTransaction;

    impl FakeTransaction {
        #[unsafe(method(transactionState))]
        fn state(&self) -> SKPaymentTransactionState {
            SKPaymentTransactionState(self.ivars().state.get())
        }
        #[unsafe(method_id(payment))]
        fn payment(&self) -> Retained<Self> {
            self.retain()
        }
        #[unsafe(method_id(productIdentifier))]
        fn id(&self) -> Retained<NSString> {
            NSString::from_str(self.ivars().id)
        }
        #[unsafe(method_id(error))]
        fn error(&self) -> Option<Retained<NSError>> {
            let domain = NSString::from_str(ERROR_DOMAIN);
            self.ivars()
                .error
                .map(|code| unsafe { NSError::errorWithDomain_code_userInfo(&domain, code, None) })
        }
    }
);

struct Priced {
    id: &'static str,
    price: &'static str,
    locale: &'static str,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "Text3TestProduct"]
    #[ivars = Priced]
    struct FakeProduct;

    impl FakeProduct {
        #[unsafe(method_id(productIdentifier))]
        fn id(&self) -> Retained<NSString> {
            NSString::from_str(self.ivars().id)
        }
        #[unsafe(method_id(price))]
        fn price(&self) -> Retained<NSDecimalNumber> {
            number(self.ivars().price)
        }
        #[unsafe(method_id(priceLocale))]
        fn locale(&self) -> Retained<NSLocale> {
            locale(self.ivars().locale)
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "Text3TestResponse"]
    #[ivars = Retained<NSArray<FakeProduct>>]
    struct FakeResponse;

    impl FakeResponse {
        #[unsafe(method_id(products))]
        fn products(&self) -> Retained<NSArray<FakeProduct>> {
            self.ivars().clone()
        }
    }
);

fn number(text: &str) -> Retained<NSDecimalNumber> {
    NSDecimalNumber::decimalNumberWithString(Some(&NSString::from_str(text)))
}

fn locale(name: &str) -> Retained<NSLocale> {
    NSLocale::initWithLocaleIdentifier(NSLocale::alloc(), &NSString::from_str(name))
}

fn queue() -> Retained<FakeQueue> {
    let this = FakeQueue::alloc().set_ivars(Log::default());
    unsafe { msg_send![super(this), init] }
}

fn transaction(state: isize, id: &'static str, error: Option<isize>) -> Retained<FakeTransaction> {
    let this = FakeTransaction::alloc().set_ivars(Bought {
        state: Cell::new(state),
        id,
        error,
    });
    unsafe { msg_send![super(this), init] }
}

fn response(products: &[(&'static str, &'static str)]) -> Retained<FakeResponse> {
    let products: Vec<_> = products
        .iter()
        .map(|&(id, price)| {
            let this = FakeProduct::alloc().set_ivars(Priced {
                id,
                price,
                locale: "en_US",
            });
            let product: Retained<FakeProduct> = unsafe { msg_send![super(this), init] };
            product
        })
        .collect();
    let this = FakeResponse::alloc().set_ivars(NSArray::from_retained_slice(&products));
    unsafe { msg_send![super(this), init] }
}

struct Rig {
    queue: Retained<FakeQueue>,
    store: Connected,
    events: Arc<Mutex<Vec<Event>>>,
}

fn rig(may_pay: fn() -> bool) -> Rig {
    let queue = queue();
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let store = Connected::new(
        // The store only sends the queue messages that the stand-in has.
        unsafe { Retained::cast_unchecked::<SKPaymentQueue>(queue.clone()) },
        Arc::new(move |event| {
            sink.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(event)
        }),
        may_pay,
    );
    Rig {
        queue,
        store,
        events,
    }
}

impl Rig {
    fn events(&self) -> Vec<Event> {
        std::mem::take(&mut self.events.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn calls(&self) -> Vec<&'static str> {
        self.queue.ivars().0.take()
    }

    /// As StoreKit would, through the protocol's selector.
    fn updated(&self, transactions: &[Retained<FakeTransaction>]) {
        let array = NSArray::from_retained_slice(transactions);
        let _: () = unsafe {
            msg_send![
                &*self.store.observer,
                paymentQueue: &*self.store.queue,
                updatedTransactions: array.cast_unchecked::<SKPaymentTransaction>()
            ]
        };
    }

    fn answer(&self, response: &FakeResponse) {
        let request = NSObject::new();
        let request = Retained::as_ptr(&request).cast::<SKProductsRequest>();
        let response = std::ptr::from_ref(response).cast::<SKProductsResponse>();
        let _: () = unsafe {
            msg_send![
                &*self.store.observer,
                productsRequest: &*request,
                didReceiveResponse: &*response
            ]
        };
    }
}

#[test]
fn the_constants_are_storekits() {
    assert_eq!(
        unsafe { objc2_store_kit::SKErrorDomain }.to_string(),
        ERROR_DOMAIN
    );
    assert_eq!(objc2_store_kit::SKErrorCode::PaymentCancelled.0, 2);
}

#[test]
fn the_observer_answers_the_protocols_and_goes_away() {
    autoreleasepool(|_| {
        let rig = rig(|| true);
        assert_eq!(rig.calls(), ["add"], "observing from the start");
        let observer = &rig.store.observer;
        for selector in [
            sel!(paymentQueue:updatedTransactions:),
            sel!(productsRequest:didReceiveResponse:),
            sel!(request:didFailWithError:),
        ] {
            assert!(observer.respondsToSelector(selector), "{selector:?}");
        }
        let weak = Weak::from_retained(observer);
        let queue = rig.queue.clone();
        autoreleasepool(|_| drop(rig.store));
        assert_eq!(queue.ivars().0.take(), ["remove"]);
        assert!(weak.load().is_none(), "the observer is not kept");
    });
}

#[test]
fn transactions_are_finished_once_and_told() {
    autoreleasepool(|_| {
        let rig = rig(|| true);
        rig.calls();
        // Purchasing, purchased, cancelled, failed, deferred, unknown id.
        rig.updated(&[
            transaction(0, SMALL, None),
            transaction(1, SMALL, None),
            transaction(2, LARGE, Some(2)),
            transaction(2, LARGE, Some(0)),
            transaction(4, SMALL, None),
            transaction(1, "other", None),
        ]);
        assert_eq!(rig.calls(), ["finish"; 4]);
        assert_eq!(
            rig.events(),
            [
                Event::Bought(Product::Small),
                Event::Cancelled(Product::Large),
                Event::Failed(Product::Large),
                Event::Pending(Product::Small),
            ]
        );
    });
}

#[test]
fn both_prices_or_unreachable() {
    autoreleasepool(|_| {
        let rig = rig(|| true);
        rig.answer(&response(&[(LARGE, "19.99"), (SMALL, "4.99")]));
        assert_eq!(
            rig.events(),
            [Event::Prices {
                small: "$4.99".into(),
                large: "$19.99".into()
            }]
        );
        assert!(rig.store.observer.product(Product::Large).is_some());
        for part in [&[(SMALL, "4.99")][..], &[], &[("other", "1")]] {
            rig.answer(&response(part));
            assert_eq!(rig.events(), [Event::Unreachable], "{part:?}");
        }
    });
}

#[test]
fn a_failed_request_is_unreachable() {
    autoreleasepool(|_| {
        let rig = rig(|| true);
        let request = NSObject::new();
        let error = unsafe {
            NSError::errorWithDomain_code_userInfo(&NSString::from_str(ERROR_DOMAIN), 0, None)
        };
        let _: () = unsafe {
            msg_send![
                &*rig.store.observer,
                request: &*Retained::as_ptr(&request).cast::<SKRequest>(),
                didFailWithError: &*error
            ]
        };
        assert_eq!(rig.events(), [Event::Unreachable]);
    });
}

#[test]
fn payments_turned_off() {
    autoreleasepool(|_| {
        let mut rig = rig(|| false);
        rig.calls();
        rig.store.ask_prices();
        rig.store.buy(Product::Small);
        assert_eq!(rig.events(), [Event::Disabled, Event::Disabled]);
        assert!(rig.store.request.is_none(), "nothing was asked");
        assert_eq!(rig.calls(), [""; 0], "nothing was bought");
    });
}

#[test]
fn a_purchase_without_a_price_fails() {
    autoreleasepool(|_| {
        let mut rig = rig(|| true);
        rig.calls();
        rig.store.buy(Product::Large);
        assert_eq!(rig.events(), [Event::Failed(Product::Large)]);
        assert_eq!(rig.calls(), [""; 0]);
    });
}

#[test]
fn a_panic_does_not_leave_a_callback() {
    autoreleasepool(|_| {
        let store = Connected::new(
            unsafe { Retained::cast_unchecked::<SKPaymentQueue>(queue()) },
            Arc::new(|_| panic!("the sink")),
            || true,
        );
        let array = NSArray::from_retained_slice(&[transaction(1, SMALL, None)]);
        let _: () = unsafe {
            msg_send![
                &*store.observer,
                paymentQueue: &*store.queue,
                updatedTransactions: array.cast_unchecked::<SKPaymentTransaction>()
            ]
        };
    });
}

#[test]
fn prices_are_written_as_the_stores_locale_does() {
    let nbsp = '\u{a0}';
    for (name, price, text) in [
        ("en_US", "4.99", "$4.99".to_owned()),
        ("fi_FI", "19.99", format!("19,99{nbsp}€")),
        ("ja_JP@currency=JPY", "800", "¥800".to_owned()),
    ] {
        assert_eq!(
            price_text(&number(price), &locale(name)),
            Some(text),
            "{name}"
        );
    }
}
