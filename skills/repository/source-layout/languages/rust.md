# Source layout: Rust overlay

These rules add to the base. A heading that matches a point in the base's "What
the language decides" answers it.

## Entry point

Use `foo.rs` with its parts in `foo/`, or `foo/mod.rs`, whichever the repository
uses. The compiler rejects both together. The entry point holds the `mod`
declarations, selected re-exports, and wiring. For example:

```text
streams.rs                 facade: mod declarations, selected re-exports
streams/schema.rs          stream and buffer schema types
streams/hosts.rs           host parsing and environment discovery
streams/registry.rs        declarations and their small lookups
streams/registry/tests.rs  unit tests of the registry's private items
streams/tests.rs           unit tests that span the parts
streams/tests/witness.rs   large test-only reference data
```

This shows separable responsibilities. It is not a required set of files.

## Public paths

Re-export moved public items from the facade by name: with `pub use
schema::StreamSpec;`, callers of `crate::streams::StreamSpec` still compile and
get the same type. Do not define the type a second time, and do not add a glob
re-export to silence a privacy error.

## Visibility

Keep the child modules private (`mod schema;`). Give each item the narrowest
visibility that works: private, then `pub(super)`, then `pub(crate)`. A child
module can already use its parent's private items.

## Shared state

Make the shared locals fields of a struct, and the functions its methods. Two
things change:

- `&mut self` borrows the whole struct. If a loop over one field calls a method
  that changes another, pass the fields it needs or split the struct.
- Locals drop in reverse order of declaration, and struct fields in order of
  declaration. Check lock guards, temporary directories, and handles that must
  close in a certain order.

## Tests

Move a large unit-test body to `tests.rs` or `tests/` under the module it tests,
loaded from that module with `#[cfg(test)] mod tests;`. A test module reaches
the private items of the modules above it, not those of a sibling. After a
split, tests of `limits/bucket.rs` go in `limits/bucket/tests.rs`: from
`limits/tests.rs` they no longer compile without wider visibility. Keep small
tests inline when they remain easy to read. Put bulky fixtures, witness data,
and shared test support under that test module. The crate-level `tests/`
directory is for tests of the public API; do not expose internals to move a unit
test there.

## Order and position

List these before the move, and check them again after it:

- `include!`, `include_str!`, and `include_bytes!` paths are relative to the
  file. A file one directory deeper needs one more `../`.
- A `macro_rules!` macro is in scope only after its definition, in source order,
  so the order of `mod` lines can matter.
- Rustdoc links can break when an item changes module.

## Unsafe code

Unsafe accesses, atomic orderings, and the ownership or lifetime rules they rely
on often form one invariant. Where they do, keep them in one module with the
comments that justify them.

## Build targets

List the feature and platform gates in the file before moving anything. Carry
`#[cfg(...)]` for features and platforms to the moved definitions and to
their re-exports. Check the feature combinations the project supports, not only
the default.

## Checks

Run the tests of the affected crates, and of the crates that use the preserved
paths, with the relevant features.

Code gated to a target the host does not compile, such as Linux-only code on a
macOS host or Windows-only code on Linux, is not checked by host runs. Require
that target's CI job to pass, or
`cargo clippy --target <triple> --all-targets -- --cap-lints warn` to finish
with no errors. `--all-targets` compiles the gated test modules. `--cap-lints
warn` turns every denied lint into a warning, wherever the repository denies it
(`-D warnings`, `RUSTFLAGS`, `[lints]`, `.cargo/config.toml`, `#![deny]`), so a
lint already in the library cannot stop its dependent targets from compiling
and hide their errors. Run the same command in a worktree of the base commit
(`git worktree add --detach <dir> <base>`), and match warnings by lint name and
item, since the move changes their file and line. Fix any warning the move
introduced, and report the ones that were already there without fixing them in
the move. Install the target with `rustup target add <triple>`.

Report the gate as unverified when neither ran, or when the cross check cannot
build on this host for a reason unrelated to the change, such as a build script
that needs a cross C toolchain. When only the cross check ran, report the
target's tests as not run.
