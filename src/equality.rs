use std::fmt::Debug;

use crate::Matcher;

pub struct Equal<E>(E);

pub fn equal<E>(expected: E) -> Equal<E> {
    Equal(expected)
}

impl<T: ?Sized + PartialEq<E> + Debug, E: Debug> Matcher<T> for Equal<E> {
    fn matches(&self, actual: &T) -> bool {
        actual == &self.0
    }

    fn describe(&self) -> String {
        format!("equal {:?}", self.0)
    }

    fn show(&self, actual: &T) -> String {
        format!("{actual:?}")
    }
}

pub struct BeIdenticalTo<'a, T: ?Sized>(&'a T);

pub fn be_identical_to<T: ?Sized>(expected: &T) -> BeIdenticalTo<'_, T> {
    BeIdenticalTo(expected)
}

impl<T: ?Sized + Debug> Matcher<T> for BeIdenticalTo<'_, T> {
    fn matches(&self, actual: &T) -> bool {
        std::ptr::eq(actual, self.0)
    }

    fn describe(&self) -> String {
        format!("be identical to {:?} at {:p}", self.0, self.0)
    }

    fn show(&self, actual: &T) -> String {
        format!("{actual:?} at {actual:p}")
    }
}

pub struct BeTrue;

pub fn be_true() -> BeTrue {
    BeTrue
}

impl Matcher<bool> for BeTrue {
    fn matches(&self, actual: &bool) -> bool {
        *actual
    }

    fn describe(&self) -> String {
        "be true".into()
    }

    fn show(&self, actual: &bool) -> String {
        actual.to_string()
    }
}

pub struct BeFalse;

pub fn be_false() -> BeFalse {
    BeFalse
}

impl Matcher<bool> for BeFalse {
    fn matches(&self, actual: &bool) -> bool {
        !*actual
    }

    fn describe(&self) -> String {
        "be false".into()
    }

    fn show(&self, actual: &bool) -> String {
        actual.to_string()
    }
}
