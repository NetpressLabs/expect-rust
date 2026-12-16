use std::fmt::Debug;

use crate::Matcher;

pub struct BeNumerically<E> {
    op: &'static str,
    expected: E,
}

#[track_caller]
pub fn be_numerically<E>(op: &'static str, expected: E) -> BeNumerically<E> {
    if !["==", "!=", ">", ">=", "<", "<="].contains(&op) {
        std::panic!("expect: unknown be_numerically operator {op:?}");
    }
    BeNumerically { op, expected }
}

impl<T: PartialOrd<E> + Debug, E: Debug> Matcher<T> for BeNumerically<E> {
    fn matches(&self, actual: &T) -> bool {
        match self.op {
            "==" => *actual == self.expected,
            "!=" => *actual != self.expected,
            ">" => *actual > self.expected,
            ">=" => *actual >= self.expected,
            "<" => *actual < self.expected,
            _ => *actual <= self.expected,
        }
    }

    fn describe(&self) -> String {
        format!("be {} {:?}", self.op, self.expected)
    }

    fn show(&self, actual: &T) -> String {
        format!("{actual:?}")
    }
}
