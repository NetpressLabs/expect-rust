use std::panic::{self as std_panic, AssertUnwindSafe};

use crate::Matcher;

pub struct Panic;

pub fn panic() -> Panic {
    Panic
}

impl<F: Fn() -> R, R> Matcher<F> for Panic {
    fn matches(&self, actual: &F) -> bool {
        let hook = std_panic::take_hook();
        std_panic::set_hook(Box::new(|_| {}));
        let panicked = std_panic::catch_unwind(AssertUnwindSafe(actual)).is_err();
        std_panic::set_hook(hook);
        panicked
    }

    fn describe(&self) -> String {
        "panic".into()
    }

    fn show(&self, _actual: &F) -> String {
        "a closure that returned normally".into()
    }
}
