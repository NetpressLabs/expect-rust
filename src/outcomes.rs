use std::fmt::Debug;

use crate::Matcher;

pub struct BeOk;

pub fn be_ok() -> BeOk {
    BeOk
}

pub fn succeed() -> BeOk {
    BeOk
}

impl<T: Debug, E: Debug> Matcher<Result<T, E>> for BeOk {
    fn matches(&self, actual: &Result<T, E>) -> bool {
        actual.is_ok()
    }

    fn describe(&self) -> String {
        "be Ok".into()
    }

    fn show(&self, actual: &Result<T, E>) -> String {
        format!("{actual:?}")
    }
}

pub struct BeErr;

pub fn be_err() -> BeErr {
    BeErr
}

impl<T: Debug, E: Debug> Matcher<Result<T, E>> for BeErr {
    fn matches(&self, actual: &Result<T, E>) -> bool {
        actual.is_err()
    }

    fn describe(&self) -> String {
        "be Err".into()
    }

    fn show(&self, actual: &Result<T, E>) -> String {
        format!("{actual:?}")
    }
}

pub struct BeSome;

pub fn be_some() -> BeSome {
    BeSome
}

impl<T: Debug> Matcher<Option<T>> for BeSome {
    fn matches(&self, actual: &Option<T>) -> bool {
        actual.is_some()
    }

    fn describe(&self) -> String {
        "be Some".into()
    }

    fn show(&self, actual: &Option<T>) -> String {
        format!("{actual:?}")
    }
}

pub struct BeNone;

pub fn be_none() -> BeNone {
    BeNone
}

impl<T: Debug> Matcher<Option<T>> for BeNone {
    fn matches(&self, actual: &Option<T>) -> bool {
        actual.is_none()
    }

    fn describe(&self) -> String {
        "be None".into()
    }

    fn show(&self, actual: &Option<T>) -> String {
        format!("{actual:?}")
    }
}
