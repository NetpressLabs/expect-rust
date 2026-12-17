# Writing tests: rsspec + `expect`

How we structure Rust specs: nested `describe!`/`context!`/`it!` from
[rsspec](https://crates.io/crates/rsspec), matchers from `expect` (this
crate), and patterns for mocking and stubbing. The
[rsspec README](https://github.com/Farion-ai/rsspec#readme) is the
reference for what each macro and hook does; this doc is about how we use
them. The examples come from real suites:
[humane-rust](https://github.com/NetpressLabs/humane-rust) for the pure
functions and [cujo](https://github.com/NetpressLabs/cujo) for a command
that talks to a server. The same conventions, with each language's own
tools, are in the `docs/FRAMEWORK.md` of
[gorderly](https://github.com/woodie/gorderly) (Go),
[kotidy](https://github.com/woodie/kotidy) (Kotlin) and
[xctidy](https://github.com/woodie/xctidy) (Swift).

## Keep descriptions concise

The `describe!`/`context!`/`it!` strings print as the lines of the spec
tree, so treat them like any other line meant to be read at a glance.
State only what's true, in the fewest words that still read like a
sentence, and leave rationale for a comment or a doc: `"lists it last"`,
not `"lists it last, because sort_by_key puts None first otherwise"`.

## The pieces

- **rsspec** gives you `describe!`/`context!`/`it!`, the lifecycle hooks
  and fixtures, and prints the results as a nested tree. It has no
  matchers of its own.
- **`expect`** gives you `expect(&x).to(equal(y))` and failure messages
  that read as a sentence (`got "1000 KB", want to equal "1 MB"`). It
  needs no framework and works in plain `#[test]` functions too.

Each spec file is its own test target with `harness = false`, so rsspec,
not libtest, runs it and prints the tree:

```toml
[[test]]
name = "distance_in_time"
harness = false
```

Then `make test` (or `cargo test -q --test '*'`) prints every file's tree.
Since rsspec prints the tree itself, Rust needs no separate formatter the
way `go test -v` needs gorderly.

### Why `expect` rather than `assert_eq!` or googletest

The standard `assert_eq!` works, but its failure shows two values with
no sentence, and the argument order (`left`, `right`) is easy to get
backwards. rsspec has an optional `googletest` feature, which brings
`assert_that!(v, not(empty()))` and a large matcher library.

We use `expect` because `expect(&x).to(equal(y))` reads the same as our
Go, Swift and JavaScript specs, so a reader who knows one suite can read
the next. It also has no dependencies.

## One scenario per context

Each `context!` sets up one concrete scenario in a `before_each!`, and
every `it!` beneath it only states what's true once that scenario holds.
A named fixture, `before_each!(name: Type = expr)`, is rebuilt before
every `it!` and read by its bare name:

```rust
describe!("humane::distance_in_time", {
    describe!("with no options", {
        context!("45 seconds ago", {
            before_each!(result: String = with_no_options(ago(45)));

            it!("rounds up to 1 minute ago (past the 30-second cutoff)", {
                expect(result).to(equal("1 minute ago"));
            });
        });

        context!("3 minutes ago", {
            before_each!(result: String = with_no_options(ago(3 * MINUTE)));

            it!("displays 3 minutes ago", {
                expect(result).to(equal("3 minutes ago"));
            });
        });
    });
});
```

An `it!` never builds its own scenario. If an `it!` starts computing a
value only to set up the situation it's checking, that value belongs in
the enclosing context's `before_each!`, and a second `it!` can then check
something else about the same scenario.

**Fixtures are found by type, not by name.** Two fixtures of the same
type in scope at once won't compile, since rsspec couldn't tell them
apart. When a scenario needs two values of one type, wrap one in a small
struct (`struct Folder(PathBuf)`), which also names what it is.

### The act: a named helper in each context, for now

When every context runs the same act on different inputs, put the act in
a small helper with a descriptive name, and call it from each context's
`before_each!`, as above:

```rust
fn with_no_options(at: SystemTime) -> String {
    distance_in_time(Some(at), base(), &TimeOptions::default())
}
```

Each context stays one line, and the helper's name says which act it
runs. This is today's default in place of a `just_before_each!` that
returns a value, which rsspec doesn't have yet (below).

### `just_before_each!`: separate "what varies" from "the act"

`just_before_each!` runs after every `before_each!` at every level, right
before the `it!`. In Ginkgo, Quick and our Go and Kotlin specs, that's
where the act lives: each context sets only its input, and one hook at
the outer level runs the code under test.

**It works today when the act's result lands somewhere a fixture already
points to,** such as a folder. The outer `describe!` makes the folder,
each context adds its files, and the hook acts on whatever is there:

```rust
describe!("remove_logs", {
    before_each!(folder: Folder = fresh_folder());
    just_before_each!(|folder: &Folder| { remove_logs(&folder.0) });
    after_each!(|folder: &Folder| { fs::remove_dir_all(&folder.0).unwrap() });

    context!("with a log and a scan", {
        before_each!({
            fs::write(folder.0.join("a.log"), "x").unwrap();
            fs::write(folder.0.join("b.pdf"), "x").unwrap();
        });

        it!("keeps the scan", {
            expect(&names(&folder.0)).to(equal(vec!["b.pdf"]));
        });
    });
});
```

**It doesn't work yet when the act returns a value.** As of rsspec 0.7.1,
`just_before_each!` can read a fixture but can't return one, so a result
like `distance_in_time`'s string has nowhere to go.
[Farion-ai/rsspec#2](https://github.com/Farion-ai/rsspec/issues/2) asks
for the returning form. Once it lands, the humane-rust example becomes:

```rust
describe!("with no options", {
    just_before_each!(|at: &At| -> String { with_no_options(at.0) });

    context!("45 seconds ago", {
        before_each!(at: At = At(ago(45)));

        it!("rounds up to 1 minute ago", |result: &String| {
            expect(result).to(equal("1 minute ago"))
        });
    });
});
```

Until then, use the named helper above. A returned value can be forced
through today by storing it in a `RefCell` inside the input fixture, but
every `it!` then reads `&*case.result.borrow()`, which is harder to read
than the one-line contexts it would replace.

### `after_each!` for cleanup

Anything a `before_each!` creates outside the process, such as a folder
in the temp directory, gets removed in a matching `after_each!`, which
runs even when the `it!` fails (see the folder example above). For
cleanup that belongs to one `it!` only, rsspec's `defer_cleanup` registers
it inline.

### Skipping and focusing

Prefix a macro with `x` to skip it (`xit!`, `xcontext!`, `xdescribe!`) or
`f` to focus it (`fit!`, `fcontext!`, `fdescribe!`), which runs only the
focused specs. Don't commit a focus: setting `RSSPEC_FAIL_ON_FOCUS=1` in
CI fails the run if one slips through.

## Mocking and stubbing

### Pass the clock in

Anything that depends on the time takes "now" as an argument, rather
than reading the clock itself. Then a spec passes a fixed time, and
nothing global needs stubbing or resetting:

```rust
pub fn age(entry: &Entry, now: SystemTime) -> String
```

The real program passes `SystemTime::now()`; cujo's specs pass a
constant. humane-rust works the same way: `distance_in_time` takes an
explicit `relative_to`, and only `time_ago`, a thin wrapper, reads the
clock.

### Record a real reply as a fixture

For a parser, a reply captured from the real server is better than one
written by hand, because it holds the details nobody thinks to write
down. Save it under `tests/fixtures/` and build it into the spec with
`include_str!`:

```rust
const NGINX_REPLY: &str = include_str!("fixtures/lambada.xml");
```

Hand-built replies then cover each variation, one context each:
missing dates, names that need encoding, a different namespace prefix.

### Give each test its own copy of real state

Some state doesn't need faking, only isolating. cujo saves its server
address under the home folder, so its end-to-end specs run the real
binary with `HOME` (and `USERPROFILE`, for Windows) pointed at a fresh
temporary folder, and a real run never touches your own settings or
`~/Downloads`:

```rust
Command::new(env!("CARGO_BIN_EXE_cujo"))
    .args(args)
    .env("HOME", &home)
    .env("USERPROFILE", &home)
    .stdin(Stdio::null())
    .output()
```

Set environment variables on the child `Command`, never with
`std::env::set_var` in the test process: that's `unsafe` in the 2024
edition, because every thread shares the environment.

### A stand-in server for anything that talks HTTP

Rust's standard library has no `httptest`, but a stand-in is a few
dozen lines: bind a `TcpListener` to port 0 (any free port), answer
requests on a thread, and point the code at that address. cujo's
`tests/end_to_end.rs` answers `PROPFIND`, `GET` and `DELETE` from a
temporary folder, so each spec can check what ended up on the "server"
and in Downloads:

```rust
fn start_server(root: PathBuf) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            answer(stream, &root);
        }
    });
    address
}
```

A server that isn't there is just as easy: bind a port, then don't
answer on it.

A stand-in like this is worth a real comment where it's defined, saying
what it answers and how, since a reader meeting it cold has to know
it's a double, not part of the program.

### Test doubles for a trait

When code depends on something with real behavior to fake, make that
dependency a trait, and give the specs a small hand-written fake. The
fake holds whatever each context sets, so the behavior under test is
described right where it's set up:

```rust
trait Fetch {
    fn fetch(&self, name: &str) -> Result<Vec<u8>, String>;
}

struct FakeFetch {
    reply: Result<Vec<u8>, String>,
}

impl Fetch for FakeFetch {
    fn fetch(&self, _name: &str) -> Result<Vec<u8>, String> {
        self.reply.clone()
    }
}
```

```rust
context!("when the server answers 500", {
    before_each!(fetcher: FakeFetch = FakeFetch { reply: Err("answered 500".into()) });

    it!("reports the status", { /* ... */ });
});
```

The code under test takes `&impl Fetch`, so it never knows whether it got
the real client or the fake. Mocking crates such as `mockall` generate
fakes like this one, but a hand-written fake is short, and anyone can read
it. (This example is generic; cujo's own client is concrete, and its specs
use the stand-in server above.)

### Regression tests double as documentation

When a spec pins down a bug that really happened, say so in a comment at
the setup, not only in the commit message:

```rust
context!("when the reply isn't XML", {
    // Regression: an HTML error page used to parse as an empty listing.
    before_each!(result: Result<Vec<Entry>, String> = parse_listing("<html><body>405 Not Allowed"));

    it!("returns an error", {
        expect(result).to(equal(Err("unreadable listing".to_string())));
    });
});
```

Anyone reading it later knows this isn't a made-up edge case, and that
deleting it could bring a real bug back.

## `expect`'s own tests

`tests/expect.rs` has to check that a failing match really fails, without
that failure ending the run. Its `failure_of` helper runs one `expect`
inside `catch_unwind`, with the panic hook silenced, and returns the
failure message (or an empty string). Each `it!` then checks that message
with `expect` itself:

```rust
it!("fails to when the matcher doesn't match", {
    expect(&failure_of(|| expect(&(2 + 2)).to(equal(5))))
        .to(equal("got 4, want to equal 5"));
});
```
