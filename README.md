# expect-rust

[![Rust](https://img.shields.io/badge/Rust-2024_edition-DEA584.svg?logo=rust&logoColor=white)](Cargo.toml)
[![CI](https://github.com/netpresslabs/expect-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/netpresslabs/expect-rust/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/expect-rust.svg)](https://crates.io/crates/expect-rust)
[![License](https://img.shields.io/github/license/netpresslabs/expect-rust.svg)](LICENSE)

Assertions that read like a sentence, with failure messages that say what
went wrong: `expect(&size).to(equal("1 MB"))` fails with `got "1000 KB",
want to equal "1 MB"`, pointing at the line in your test. A small,
dependency-free matcher library in the style of Gomega, Go's matcher library,
that works with plain `#[test]` functions or any test runner built on panics.

```rust
use expect::*;

#[test]
fn greets_the_world() {
    let greeting = format!("Hello, {}!", "world");
    expect(&greeting).to(equal("Hello, world!"));
    expect(&greeting).not_to(contain("Goodbye"));
}
```

## Install

```
cargo add --dev expect-rust
```

The package is `expect-rust` on crates.io, since `expect` was already taken,
but the library is named `expect`: one `use expect::*;` brings in the
`expect` function and every matcher.

## How it works

The `expect` function takes a reference to the value under test, and `to`
checks it against a matcher. When the matcher doesn't match, `to` panics
with a message naming both sides, so the test fails the same way an
`assert_eq!` would, just with a message that reads as a sentence.

- **`to(matcher)`** fails unless the matcher matches.
- **`not_to(matcher)`** fails if it does; **`to_not`** is the same thing,
  for whichever reads better.

Because `expect` takes a reference, compare a string literal by its `&str`:
`expect(&"text").to(equal("text"))`. A `String` or a `&str` variable
compares with a literal directly.

## Matchers

| Matcher | Matches |
|---|---|
| `equal(x)` | A value equal to `x`, by `==`. A `String` compares with a `&str`, and vectors and structs compare by value. |
| `be_identical_to(&x)` | The very same value as `x`, at the same address, not just an equal copy. |
| `be_true()`, `be_false()` | That `bool`. |
| `be_ok()`, `be_err()` | An `Ok` or `Err` result. The `succeed()` matcher is the same as `be_ok()`. |
| `be_some()`, `be_none()` | A `Some` or `None` option. |
| `contain(x)` | A string containing the substring `x`, or a vector or slice containing the element `x`. The `contain_substring(x)` matcher is the string-only spelling. |
| `be_empty()` | An empty string, array, slice, vector, map or set. |
| `have_len(n)` | A string, array, slice, vector, map or set of length `n`. A string's length is in bytes, as `str::len` counts it. |
| `be_numerically(op, x)` | A value compared with `x` by `op`: `"=="`, `"!="`, `">"`, `">="`, `"<"` or `"<="`. |
| `be_an_existing_file()` | A path that exists. |
| `be_a_directory()` | A path to a directory. |
| `panic()` | A closure that panics when called. |

```rust
expect(&parse("42")).to(be_ok());
expect(&vec![1, 2, 3]).to(have_len(3));
expect(&elapsed_ms).to(be_numerically("<", 100));
expect(&|| divide(1, 0)).to(panic());
```

The `panic()` matcher turns off Rust's panic message while it runs the
closure, so an expected panic doesn't print. That setting is shared by the
whole program: if a test on another thread fails at that same moment, it
still fails, but its message may not print.

## Writing a matcher

A matcher is any type that implements `Matcher<T>` for the type it checks:
`matches` says whether it matched, `describe` finishes the sentence "want
to …", and `show` formats the value under test for the failure message.

```rust
use expect::Matcher;

struct BeEven;

fn be_even() -> BeEven {
    BeEven
}

impl Matcher<i32> for BeEven {
    fn matches(&self, actual: &i32) -> bool {
        actual % 2 == 0
    }

    fn describe(&self) -> String {
        "be even".into()
    }

    fn show(&self, actual: &i32) -> String {
        actual.to_string()
    }
}
```

With that, `expect(&3).to(be_even())` fails with `got 3, want to be even`.

## Development

```
make test
make check
```

The `make test` target prints the specs as a nested describe/it tree, from
[rsspec](https://crates.io/crates/rsspec); `make check` runs rustfmt, clippy
and the specs together, quietly unless something fails.

For how we structure specs with `expect` and rsspec, including mocking and
stubbing, see [docs/FRAMEWORK.md](docs/FRAMEWORK.md).
