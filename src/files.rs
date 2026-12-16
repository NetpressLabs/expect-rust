use std::fmt::Debug;
use std::path::Path;

use crate::Matcher;

pub struct BeAnExistingFile;

pub fn be_an_existing_file() -> BeAnExistingFile {
    BeAnExistingFile
}

impl<T: ?Sized + AsRef<Path> + Debug> Matcher<T> for BeAnExistingFile {
    fn matches(&self, actual: &T) -> bool {
        actual.as_ref().exists()
    }

    fn describe(&self) -> String {
        "be an existing file".into()
    }

    fn show(&self, actual: &T) -> String {
        format!("{actual:?}")
    }
}

pub struct BeADirectory;

pub fn be_a_directory() -> BeADirectory {
    BeADirectory
}

impl<T: ?Sized + AsRef<Path> + Debug> Matcher<T> for BeADirectory {
    fn matches(&self, actual: &T) -> bool {
        actual.as_ref().is_dir()
    }

    fn describe(&self) -> String {
        "be a directory".into()
    }

    fn show(&self, actual: &T) -> String {
        format!("{actual:?}")
    }
}
