# Picking up expect-rust in a new Cowork session

Cross-project conventions (pushing, tagging, comments, code style, test
structure) are in `~/workspace/woodie/docs/COWORK.md`.

## What this is

Gomega-style matchers for Rust tests, `expect(&x).to(equal(y))`, with no
dependencies. It's the Rust counterpart of the Go `expect` module
(`woodie/expect`), so Rust specs read like the Go, Swift and JavaScript
ones. Created 2026-12-16 in the NetpressLabs org, alongside humane-rust,
which was its first user. cujo uses it too, both as dev-dependencies.

## The name: `expect-rust` on crates.io, `expect` in code

The plain `expect` crate name was taken (a 2025 crate for comparing test
output), so the package is `expect-rust`. Since 0.2.0 (PR #1), the
library itself is named `expect` (`[lib] name = "expect"` in
`Cargo.toml`), so code writes `use expect::*;`, not `use expect_rust::*;`.
Woodie found `expect_rust` an eyesore in every spec file. humane-rust did
the same in its own 0.2.0.

The spec target is also named `expect` (`tests/expect.rs`). Cargo accepts
a test target with the same name as the library, with no warning, so it
was left alone.

## Design decisions

- **`expect` takes a reference,** so a value is never moved into an
  assertion. A string literal therefore compares as `&"text"`, which the
  README explains.
- **Failure messages are one sentence,** `got X, want to <describe>`,
  built from each matcher's `describe` and `show`. A custom matcher
  implements those three methods of `Matcher<T>` and nothing else.
- **`to_not` is an alias of `not_to`,** as in Gomega, for whichever reads
  better.
- **The `panic()` matcher silences the panic hook while it runs** the
  closure, so an expected panic prints nothing. The hook is global, so a
  test failing on another thread at that moment can lose its message
  (never its failure). The README says so.

## Specs

`tests/expect.rs` has to check that a failing match really fails without
ending the run. Its `failure_of` helper runs one `expect` inside
`catch_unwind`, with the panic hook silenced, and returns the message.
Every matcher has passing and failing cases checked that way.

## docs/FRAMEWORK.md lives here

The other languages keep their "how we write tests" doc in the matching
output formatter's repo (gorderly, kotidy and xctidy; rutidy has none
yet), because those tools format the test output. rsspec prints its own tree, so Rust has no such
tool, and the doc lives in this repo instead (Woodie, 2026-12-17). It
covers our conventions only; rsspec's README is the reference for the API.

Keep its `just_before_each!` section current. rsspec 0.7.1 can't return a
value from `just_before_each!`, so the doc tells people to put the act in
a named helper for now. Woodie asked for the returning form in
Farion-ai/rsspec#2 (no reply as of 2026-12-17). He chose not to fork
rsspec to get it sooner. When rsspec ships it, update the doc and move
humane-rust's specs to it.

## Releasing

A `v*` tag publishes: `ci.yml`'s `publish` job checks the tag against
`Cargo.toml`'s version, skips a version already on crates.io, and runs
`cargo publish` with crates.io trusted publishing (no token stored
anywhere). So a release is:

1. Bump `version` in `Cargo.toml` on a branch, with the change, and merge
   the PR.
2. Run `make check` on main, tag `vX.Y.Z` on the merge commit, and push
   the tag (Woodie says yes first).
3. Watch the run, then check crates.io shows the new version.

While the version is 0.x, a change that breaks existing code bumps the
minor version, as the rename did (0.1.0 to 0.2.0).

A new version reaches its users in order, since each can only lock a
version that's already published: expect-rust first, then humane-rust,
then cujo. Before publishing, test a user against the local copy without
touching its `Cargo.toml`:

```
cargo test --config 'patch.crates-io.expect-rust.path="../expect-rust"'
```

After publishing, run `cargo update -p expect-rust` in each user and
commit the `Cargo.lock` change.
