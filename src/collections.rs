use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt::Debug;

use crate::Matcher;

pub trait HasLen {
    fn length(&self) -> usize;
}

impl HasLen for str {
    fn length(&self) -> usize {
        self.len()
    }
}

impl HasLen for String {
    fn length(&self) -> usize {
        self.len()
    }
}

impl<T> HasLen for [T] {
    fn length(&self) -> usize {
        self.len()
    }
}

impl<T, const N: usize> HasLen for [T; N] {
    fn length(&self) -> usize {
        N
    }
}

impl<T> HasLen for Vec<T> {
    fn length(&self) -> usize {
        self.len()
    }
}

impl<T> HasLen for VecDeque<T> {
    fn length(&self) -> usize {
        self.len()
    }
}

impl<K, V, S> HasLen for HashMap<K, V, S> {
    fn length(&self) -> usize {
        self.len()
    }
}

impl<T, S> HasLen for HashSet<T, S> {
    fn length(&self) -> usize {
        self.len()
    }
}

impl<K, V> HasLen for BTreeMap<K, V> {
    fn length(&self) -> usize {
        self.len()
    }
}

impl<T> HasLen for BTreeSet<T> {
    fn length(&self) -> usize {
        self.len()
    }
}

pub struct BeEmpty;

pub fn be_empty() -> BeEmpty {
    BeEmpty
}

impl<T: ?Sized + HasLen + Debug> Matcher<T> for BeEmpty {
    fn matches(&self, actual: &T) -> bool {
        actual.length() == 0
    }

    fn describe(&self) -> String {
        "be empty".into()
    }

    fn show(&self, actual: &T) -> String {
        format!("{actual:?}")
    }
}

pub struct HaveLen(usize);

pub fn have_len(n: usize) -> HaveLen {
    HaveLen(n)
}

impl<T: ?Sized + HasLen + Debug> Matcher<T> for HaveLen {
    fn matches(&self, actual: &T) -> bool {
        actual.length() == self.0
    }

    fn describe(&self) -> String {
        format!("have length {}", self.0)
    }

    fn show(&self, actual: &T) -> String {
        format!("{actual:?} (length {})", actual.length())
    }
}

pub struct Contain<E>(E);

pub fn contain<E>(expected: E) -> Contain<E> {
    Contain(expected)
}

pub fn contain_substring<E: AsRef<str>>(expected: E) -> Contain<E> {
    Contain(expected)
}

impl<E: AsRef<str> + Debug> Matcher<str> for Contain<E> {
    fn matches(&self, actual: &str) -> bool {
        actual.contains(self.0.as_ref())
    }

    fn describe(&self) -> String {
        format!("contain {:?}", self.0)
    }

    fn show(&self, actual: &str) -> String {
        format!("{actual:?}")
    }
}

impl<E: AsRef<str> + Debug> Matcher<String> for Contain<E> {
    fn matches(&self, actual: &String) -> bool {
        actual.contains(self.0.as_ref())
    }

    fn describe(&self) -> String {
        format!("contain {:?}", self.0)
    }

    fn show(&self, actual: &String) -> String {
        format!("{actual:?}")
    }
}

impl<T: PartialEq + Debug> Matcher<[T]> for Contain<T> {
    fn matches(&self, actual: &[T]) -> bool {
        actual.contains(&self.0)
    }

    fn describe(&self) -> String {
        format!("contain {:?}", self.0)
    }

    fn show(&self, actual: &[T]) -> String {
        format!("{actual:?}")
    }
}

impl<T: PartialEq + Debug> Matcher<Vec<T>> for Contain<T> {
    fn matches(&self, actual: &Vec<T>) -> bool {
        actual.contains(&self.0)
    }

    fn describe(&self) -> String {
        format!("contain {:?}", self.0)
    }

    fn show(&self, actual: &Vec<T>) -> String {
        format!("{actual:?}")
    }
}
