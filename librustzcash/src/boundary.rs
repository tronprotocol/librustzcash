//! Panic containment for the Sapling/ZIP32 C ABI. No Rust unwind crosses C/JNI.
#[cfg(panic = "abort")]
compile_error!("librustzcash FFI panic containment requires panic=unwind");

use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    static LAST_ERROR: Cell<u32> = Cell::new(0);
}

pub(crate) fn invalid_argument() {
    LAST_ERROR.with(|error| error.set(2));
}

pub(crate) fn resource_config_error() {
    LAST_ERROR.with(|error| error.set(3));
}

/// Read and clear the calling thread's status before making another FFI call.
#[no_mangle]
pub extern "system" fn librustzcash_take_last_error() -> u32 {
    LAST_ERROR.with(|error| error.replace(0))
}

pub(crate) fn run<T, F: FnOnce() -> T>(fallback: T, action: F) -> T {
    LAST_ERROR.with(|error| error.set(0));
    // Outputs and mutable contexts belong to this invocation until commit.
    // Parameter publication is atomic; a poisoned loader remains unavailable.
    match catch_unwind(AssertUnwindSafe(|| {
        checkpoint(1);
        checkpoint(3);
        checkpoint(4);
        checkpoint(5);
        action()
    })) {
        Ok(value) => value,
        Err(payload) => {
            LAST_ERROR.with(|error| error.set(1));
            // Dropping a custom panic payload can itself panic. Contain that
            // separately; only a second payload with an unknown Drop is leaked.
            if let Err(secondary) = catch_unwind(AssertUnwindSafe(|| drop(payload))) {
                std::mem::forget(secondary);
            }
            fallback
        }
    }
}

pub(crate) fn before_commit() {
    checkpoint(2);
}

#[cfg(not(any(test, feature = "ffi-panic-test")))]
pub(crate) fn checkpoint(_: u32) {}

#[cfg(any(test, feature = "ffi-panic-test"))]
thread_local! {
    static INJECT: Cell<u32> = Cell::new(0);
}

/// Test artifact only. No environment-controlled hooks exist in production.
#[cfg(any(test, feature = "ffi-panic-test"))]
#[no_mangle]
pub extern "system" fn librustzcash_test_inject_panic(point: u32) {
    INJECT.with(|p| p.set(point));
}

#[cfg(any(test, feature = "ffi-panic-test"))]
pub(crate) fn checkpoint(point: u32) {
    if !INJECT.with(|p| {
        if p.get() == point {
            p.set(0);
            true
        } else {
            false
        }
    }) {
        return;
    }
    #[cfg(feature = "ffi-panic-test")]
    if point == 3 || point == 4 {
        bellman::multicore::test_worker_panic(point == 4);
        return;
    }
    if point == 5 {
        struct PanickingDrop;
        impl Drop for PanickingDrop {
            fn drop(&mut self) {
                panic!("test panic payload destructor");
            }
        }
        std::panic::panic_any(PanickingDrop);
    }
    panic!("injected FFI panic at checkpoint {}", point);
}
