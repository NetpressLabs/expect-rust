use std::collections::HashMap;
use std::panic::{self as std_panic, AssertUnwindSafe};

use expect_rust::*;
use rsspec::*;

fn failure_of(f: impl FnOnce()) -> String {
    let hook = std_panic::take_hook();
    std_panic::set_hook(Box::new(|_| {}));
    let outcome = std_panic::catch_unwind(AssertUnwindSafe(f));
    std_panic::set_hook(hook);
    match outcome {
        Ok(()) => String::new(),
        Err(payload) => payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default(),
    }
}

fn main() {
    rsspec::run(|_| {
        describe!("expect", {
            describe!("to, not_to and to_not", {
                it!("passes to when the matcher matches", {
                    expect(&failure_of(|| expect(&(2 + 2)).to(equal(4)))).to(be_empty());
                });

                it!("fails to when the matcher doesn't match", {
                    expect(&failure_of(|| expect(&(2 + 2)).to(equal(5))))
                        .to(equal("got 4, want to equal 5"));
                });

                it!("passes not_to when the matcher doesn't match", {
                    expect(&failure_of(|| expect(&(2 + 2)).not_to(equal(5)))).to(be_empty());
                });

                it!("fails not_to when the matcher matches", {
                    expect(&failure_of(|| expect(&(2 + 2)).not_to(equal(4))))
                        .to(equal("got 4, want to not equal 4"));
                });

                it!("to_not behaves exactly like not_to", {
                    expect(&failure_of(|| expect(&(2 + 2)).to_not(equal(5)))).to(be_empty());
                    expect(&failure_of(|| expect(&(2 + 2)).to_not(equal(4))))
                        .to(equal("got 4, want to not equal 4"));
                });
            });

            describe!("equal", {
                it!("matches equal values", {
                    expect(&equal(5).matches(&5)).to(be_true());
                });

                it!("doesn't match different values", {
                    expect(&equal(5).matches(&6)).to(be_false());
                });

                it!("compares a String with a &str", {
                    expect(&String::from("1 MB")).to(equal("1 MB"));
                });

                it!("compares vectors and structs by value", {
                    expect(&vec![1, 2, 3]).to(equal(vec![1, 2, 3]));
                    expect(&Some((1, "a"))).to(equal(Some((1, "a"))));
                });

                it!("quotes strings in the failure message", {
                    expect(&failure_of(|| {
                        expect(&"3 minutes ago").to(equal("4 minutes ago"))
                    }))
                    .to(equal(
                        "got \"3 minutes ago\", want to equal \"4 minutes ago\"",
                    ));
                });
            });

            describe!("be_identical_to", {
                it!("matches the very same value", {
                    let value = String::from("same");
                    expect(&be_identical_to(&value).matches(&value)).to(be_true());
                });

                it!("doesn't match an equal copy", {
                    let value = String::from("same");
                    let copy = value.clone();
                    expect(&be_identical_to(&value).matches(&copy)).to(be_false());
                });
            });

            describe!("be_true and be_false", {
                it!("be_true matches only true", {
                    expect(&be_true().matches(&true)).to(be_true());
                    expect(&be_true().matches(&false)).to(be_false());
                });

                it!("be_false matches only false", {
                    expect(&be_false().matches(&false)).to(be_true());
                    expect(&be_false().matches(&true)).to(be_false());
                });
            });

            describe!("be_ok, succeed and be_err", {
                it!("be_ok matches an Ok result", {
                    expect(&be_ok().matches(&Ok::<i32, String>(1))).to(be_true());
                    expect(&be_ok().matches(&Err::<i32, String>("no".into()))).to(be_false());
                });

                it!("succeed is an alias for be_ok", {
                    expect(&Ok::<(), String>(())).to(succeed());
                });

                it!("be_err matches an Err result", {
                    expect(&be_err().matches(&Err::<i32, String>("no".into()))).to(be_true());
                    expect(&be_err().matches(&Ok::<i32, String>(1))).to(be_false());
                });

                it!("shows the result in the failure message", {
                    expect(&failure_of(|| {
                        expect(&Err::<i32, &str>("disk full")).to(be_ok())
                    }))
                    .to(equal("got Err(\"disk full\"), want to be Ok"));
                });
            });

            describe!("be_some and be_none", {
                it!("be_some matches Some", {
                    expect(&be_some().matches(&Some(1))).to(be_true());
                    expect(&be_some().matches(&None::<i32>)).to(be_false());
                });

                it!("be_none matches None", {
                    expect(&be_none().matches(&None::<i32>)).to(be_true());
                    expect(&be_none().matches(&Some(1))).to(be_false());
                });
            });

            describe!("be_an_existing_file", {
                it!("matches a path that exists", {
                    expect("Cargo.toml").to(be_an_existing_file());
                });

                it!("doesn't match a missing path", {
                    expect("no-such-file.txt").not_to(be_an_existing_file());
                });
            });

            describe!("be_a_directory", {
                it!("matches a directory", {
                    expect("src").to(be_a_directory());
                });

                it!("doesn't match a file", {
                    expect("Cargo.toml").not_to(be_a_directory());
                });
            });

            describe!("contain and contain_substring", {
                it!("matches a substring", {
                    expect("about 3 hours ago").to(contain("3 hours"));
                    expect(&String::from("about 3 hours ago")).to(contain_substring("about"));
                });

                it!("doesn't match a missing substring", {
                    expect(&contain("days").matches("about 3 hours ago")).to(be_false());
                });

                it!("matches an element of a vector or slice", {
                    expect(&vec![1, 2, 3]).to(contain(2));
                    expect(&[1, 2, 3][..]).not_to(contain(4));
                });
            });

            describe!("be_empty", {
                it!("matches an empty string, vector or map", {
                    expect("").to(be_empty());
                    expect(&Vec::<i32>::new()).to(be_empty());
                    expect(&HashMap::<String, i32>::new()).to(be_empty());
                });

                it!("doesn't match a non-empty one", {
                    expect(&be_empty().matches("x")).to(be_false());
                    expect(&be_empty().matches(&vec![1])).to(be_false());
                });
            });

            describe!("have_len", {
                it!("matches the length", {
                    expect(&vec![1, 2, 3]).to(have_len(3));
                    expect("four").to(have_len(4));
                });

                it!("shows the actual length in the failure message", {
                    expect(&failure_of(|| expect(&vec![1, 2]).to(have_len(3))))
                        .to(equal("got [1, 2] (length 2), want to have length 3"));
                });
            });

            describe!("be_numerically", {
                it!("compares with each operator", {
                    expect(&5).to(be_numerically("==", 5));
                    expect(&5).to(be_numerically("!=", 4));
                    expect(&5).to(be_numerically(">", 4));
                    expect(&5).to(be_numerically(">=", 5));
                    expect(&5).to(be_numerically("<", 6));
                    expect(&5.0).to(be_numerically("<=", 5.0));
                });

                it!("doesn't match when the comparison is false", {
                    expect(&be_numerically(">", 5).matches(&5)).to(be_false());
                });

                it!("panics on an unknown operator", {
                    expect(&failure_of(|| {
                        be_numerically("=~", 5);
                    }))
                    .to(equal("expect: unknown be_numerically operator \"=~\""));
                });
            });

            describe!("panic", {
                it!("matches a closure that panics", {
                    expect(&|| std::panic!("boom")).to(panic());
                });

                it!("doesn't match a closure that returns", {
                    expect(&|| {}).not_to(panic());
                });
            });
        });
    });
}
