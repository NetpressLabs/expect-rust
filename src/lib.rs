mod collections;
mod equality;
mod files;
mod numeric;
mod outcomes;
mod panics;

pub use collections::{
    BeEmpty, Contain, HasLen, HaveLen, be_empty, contain, contain_substring, have_len,
};
pub use equality::{
    BeFalse, BeIdenticalTo, BeTrue, Equal, be_false, be_identical_to, be_true, equal,
};
pub use files::{BeADirectory, BeAnExistingFile, be_a_directory, be_an_existing_file};
pub use numeric::{BeNumerically, be_numerically};
pub use outcomes::{BeErr, BeNone, BeOk, BeSome, be_err, be_none, be_ok, be_some, succeed};
pub use panics::{Panic, panic};

pub trait Matcher<T: ?Sized> {
    fn matches(&self, actual: &T) -> bool;
    fn describe(&self) -> String;
    fn show(&self, actual: &T) -> String;
}

pub struct Expectation<'a, T: ?Sized>(&'a T);

pub fn expect<T: ?Sized>(actual: &T) -> Expectation<'_, T> {
    Expectation(actual)
}

impl<T: ?Sized> Expectation<'_, T> {
    #[track_caller]
    pub fn to(self, matcher: impl Matcher<T>) {
        if !matcher.matches(self.0) {
            std::panic!(
                "got {}, want to {}",
                matcher.show(self.0),
                matcher.describe()
            );
        }
    }

    #[track_caller]
    pub fn not_to(self, matcher: impl Matcher<T>) {
        if matcher.matches(self.0) {
            std::panic!(
                "got {}, want to not {}",
                matcher.show(self.0),
                matcher.describe()
            );
        }
    }

    #[track_caller]
    pub fn to_not(self, matcher: impl Matcher<T>) {
        self.not_to(matcher);
    }
}
