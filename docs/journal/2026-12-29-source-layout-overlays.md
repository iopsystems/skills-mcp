---
status: open
opened: 2026-12-29
updated: 2026-12-29
---

# One source-layout skill with language overlays

Lifecycle: intent-first. This revision is the plan. Nothing in it is built yet.

## Goal

`rust-source-layout` mixes rules that hold in any language with rules about
Rust. Replace it with `source-layout`: a base that is usable alone, and one
overlay per language, starting with Rust and TypeScript. An agent must get the
overlay from the plugin and from the MCP server.

Out of scope: other overlays, this repository's own source layout, and other
skills.

## Decision Criteria

- Every rule of `rust-source-layout` is in the base or the Rust overlay, or is
  listed below as dropped with a reason.
- Each overlay reaches an MCP client byte for byte. Every other skill's tool
  schema and response are unchanged.
- The decision rules in the
  [evaluation protocol](../evals/fixtures/source-layout-overlays-v1.json) hold.
  The first one is that the existing cross-target check does not get worse.

## Plan

### Files

```text
skills/repository/source-layout/
  SKILL.md                    the base
  languages/rust.md           overlay
  languages/typescript.md     overlay
  evals/trigger-evals.json    one corpus for the base and both overlays
```

`skills/repository/rust-source-layout/` and its plugin link go away.
`plugins/iop/skills/source-layout` replaces the link.

### The points a language fills in

The base has a section with one row per point, each written as a question. An
agent with no overlay answers the questions from the language's documentation
and the repository before it moves code. An overlay has one `##` heading per
point, with the same name, and may add other headings.

The brief listed six points. Writing out both languages changed the list twice:

- "What depends on order or on the build target" became two points. Rust has
  little load order and many targets; TypeScript has both, with different checks.
- "Shared state" is new. The base says to turn a closure's shared variables into
  an object first. Both languages have a way to get that wrong that compiles or
  fails late, and it differs.

| Point | Question in the base | Rust | TypeScript |
| --- | --- | --- | --- |
| Entry point | Which file is a module's public face, and how does it name its parts? | `foo.rs` or `foo/mod.rs`, whichever the repository uses, never both, which the compiler rejects. It holds `mod` lines, selected re-exports and wiring. | Keep the file callers already import, `foo.ts` or `foo/index.ts`, and put the parts in `foo/`. Do not turn `foo.ts` into `foo/index.ts`: `nodenext` ESM does not resolve a directory to its index. Do not add the other form as a second entry point during a split. If both exist, they are distinct modules: keep each path that callers use, and check both imports against the build. |
| Public paths | How does an old import path keep working after a move? | Explicit `pub use` in the facade, so `crate::foo::Item` still compiles and is the same type. No duplicated definitions. | Named re-exports, `export type` for types. No `export *`: it publishes whatever a part exports later. In a package, the `exports` map decides which paths are public; without one, every file is. |
| Visibility | How does an item stay usable by its sibling files without becoming public? | Private child modules and the narrowest of private, `pub(super)` and `pub(crate)`. No `pub` or glob to silence a privacy error. | `export` is the only level between files, so the entry point's re-exports and the `exports` map are the boundary. `@internal` with `stripInternal` changes only declarations. Do not drop a class's `private` to move a method out. |
| Shared state | How do functions that shared local variables reach them after a move? | A struct the functions borrow. `&mut self` borrows all of it, so pass the fields or split the struct when two parts are used at once. Struct fields drop in declaration order and locals in reverse, so check guards and handles. | One object passed by reference. Copying or destructuring a reassigned `let` freezes its value. |
| Tests | Where do a file's tests go, and how do they reach internals? | `#[cfg(test)] mod tests;` in `tests.rs` or `tests/` under the module. Crate-level `tests/` is for the public API. | The runner's pattern, beside the file. Compare the test count before and after, since a moved test can fall outside the include pattern. Snapshots move with their test. A mock of the entry point's path does not intercept imports between parts. |
| Order and position | What depends on declaration order, load order or a file's location? | Observable table order, `macro_rules!` textual scope, relative `include!` and `include_str!` paths, rustdoc links. | Modules run on first import, dependencies first. Parts import each other directly, never the entry point: a cycle can read a `const` or `class` before it is set. Also side-effect imports, `import.meta.url`, `__dirname` and worker paths. |
| Build targets | Which code does this machine's build skip? | Feature and platform gates, on definitions and re-exports. | Each `tsconfig` project, conditional `exports`, and server code that a shared entry point pulls into a browser bundle. |
| Checks | Which commands prove the move, for the code and its users? | Format, clippy and tests for affected crates and features, then the cross-target check with the full current text of its rule, then dependents. | `tsc --noEmit` for each project, because Vitest, esbuild and swc do not check types. Then the linter, tests, the package build, a comparison of emitted declarations for a published package, and an import of the built entry, since `tsc` does not find an evaluation-order cycle. |

Every factual claim in an overlay is checked on a scratch crate or package
before it ships, and the entry records which were. A claim that fails is
corrected or cut.

An overlay that replaces a base rule says so in the form "Replaces the base's
`<rule>`: `<reason>`". Neither overlay needs that so far. The TypeScript overlay
also serves JavaScript, minus its type rules; the base's list says so. That
adds no overlay.

### Where each current rule goes

The draft is an unpublished first version of the base, written before the
overlay design. "Base (draft)" means it already states the rule. "Base (added)"
means it does not, and the rule is added.

| # | Rule in `rust-source-layout` | Destination |
| --- | --- | --- |
| 1 | A reader finds a declaration, its behavior and its tests without unrelated work | Base (draft) |
| 2 | Choose boundaries by responsibility and dependency direction; size only prompts a look | Base (draft) |
| 3 | Read the repository instructions and neighboring modules | Base (draft) |
| 4 | Inspect the whole touched file, child modules, callers and tests | Base (added) |
| 5 | Inspect feature gates | Rust, Build targets |
| 6 | Map responsibilities (API, schema, data, policy, I/O, algorithms, fixtures) and which items share an invariant or change together | Base (added); "change together" is in the draft |
| 7 | Measure production code, tables and tests separately | Base (draft) |
| 8 | About 500 production lines prompts a look; not a cap | Base (draft) |
| 9 | A short file can mix subjects; a long table can be fine | Base (draft) |
| 10 | Follow an explicit project limit | Base (draft), as "an explicit project rule wins" |
| 11 | Put new work in its natural home, not the mixed file | Base (draft) |
| 12 | In review, cite the concrete problem and propose a boundary; a line count is no defect | Base (draft); "propose a boundary" added |
| 13 | Keep a small fix scoped; record the larger concern separately | Base (draft) |
| 14 | Entry point reads as API and wiring; implementation in named children | Base (draft); file forms in Rust, Entry point |
| 15 | Keep registries and configuration tables declarative; move schema, discovery, validation and policy out | Base (added) |
| 16 | Keep a small table-specific lookup beside its table | Base (added) |
| 17 | Group code by a concept it owns; no `helpers`, `utils`, `constants` | Base (draft) |
| 18 | A schema shared across concepts can have its own module | Base (draft), as "shared definitions sit below their users" |
| 19 | Large unit-test body in `tests.rs` or `tests/` behind `#[cfg(test)] mod tests;` | Rust, Tests |
| 20 | Small local tests may stay inline | Rust, Tests |
| 21 | Bulky fixtures and test support live under the test module | Rust, Tests; the base says test data stays out of production files |
| 22 | Crate-level `tests/` for the public API; do not expose internals to move a test | Rust, Tests; "do not widen what is public" is in the draft |
| 23 | Keep an algorithm, ownership protocol or unsafe invariant whole | Base (draft); ownership and `unsafe` named in an added Rust section, "Unsafe code" |
| 24 | Split that code's adapters or test data first | Base (added) |
| 25 | No file per type, numbered chunks, or modules made for a size | Base (draft) |
| 26 | Generated or vendored files: find the owner and generator; change the generator only when authorized; never hand-edit output | Base (added); the draft only mentions generated code in its description |
| 27 | The `streams` example tree | Rust, Entry point, shortened |
| 28 | The tree is an example, not a template | Rust, Entry point |
| 29 | `mod.rs` form if the repository uses it; never both | Rust, Entry point |
| 30 | Keep public paths with explicit facade re-exports | Principle in base (draft); mechanism in Rust, Public paths |
| 31 | Private implementation modules, narrowest visibility | Principle in base (draft); Rust, Visibility |
| 32 | No blanket `pub`, duplicated types, or glob re-exports to silence errors | Rust, Public paths and Visibility |
| 33 | Preserve declaration order where observable, values, error behavior, and synchronization or initialization order | Base (added); the draft has initialization order and values |
| 34 | Preserve feature and platform gates | Rust, Build targets |
| 35 | Check `include!` paths, macro scope and rustdoc links | Rust, Order and position |
| 36 | Shared definitions below users; no circular ownership hidden by cross-imports | Base (draft) |
| 37 | Keep behavior changes separate from moves | Base (draft), stricter: move-only commits |
| 38 | Run the repository's format and check commands and affected tests | Base (draft); features in Rust, Checks |
| 39 | Host runs do not check code gated to another target | Rust, Checks; the general form is a base question |
| 40 | Require the target's CI job or `cargo clippy --target <triple> --all-targets -- --cap-lints warn`, with why each flag is there | Rust, Checks, text unchanged |
| 41 | Compare with the base commit in a worktree, by lint name and item; fix new warnings, report old ones | Rust, Checks, text unchanged |
| 42 | `rustup target add`; report unverified when neither ran or the cross build cannot run; report the target's tests as not run | Rust, Checks, text unchanged; "say what was not checked" is in the draft |
| 43 | Check downstream users of preserved paths; a passing unit test does not cover them | Base (draft) |
| 44 | Use existing table-order or fixture assertions for declarative moves | Base (added) |
| 45 | Add a test only for an uncovered contract at risk, not for filenames or line counts | Base (draft); "not for filenames or line counts" added |
| 46 | Inspect the final diff for changed values, widened visibility, lost attributes, duplicates | Base (draft); the last three added |
| 47 | Report what moved, paths kept, validation, and large sections left whole with the reason | Base (draft) |
| 48 | Reconsider the boundary if the new modules need many cross-imports or a long explanation | Base (draft) for imports; "or a long explanation" added |

Dropped:

- The phrase "such as host discovery, geometry limits, registry declarations"
  in rule 17. The draft's examples replace it, since the old ones describe one
  Rust registry.
- "Do not trigger a repository-wide cleanup" from the description. The new
  description says not to start a cleanup during a small unrelated edit, and a
  survey of a whole repository is now a supported request.

The draft's sentence that sends Rust readers to `rust-source-layout` is replaced
by the list of overlays.

### How the base points to an overlay

One paragraph near the top serves both routes: it lists the overlays, says to
read `languages/<name>.md` beside the file, and says that a reader who got the
text from the MCP tool calls it again with `language`. It also says that a change in several
languages needs the base once and each language's overlay, and that a language
without an overlay uses the base and its questions.

### Server change

Input. `source-layout` gets this schema; `additionalProperties` stays false:

```json
{"language": {"type": "string",
  "description": "Optional. Adds one language's rules to the skill: rust, typescript. Omit it for any other language."}}
```

The names come from the overlay files. They are in the description and not in an
`enum`, because a client that enforces an `enum` would reject an unknown language
before the server could answer it.

Result, for `source-layout`:

| Call | Response |
| --- | --- |
| No arguments, or `language` null | The base, unchanged |
| `language: "rust"`, in any letter case | One text block: the base, a blank line, the overlay |
| `language: "go"` | Tool error: `unknown language "go" for source-layout; it has overlays for: rust, typescript. Call it without language for the rules that hold in any language.` |
| `language` not a string | Tool error naming the argument |
| Any other argument, such as `lang` | Tool error naming it, so a typo does not silently return the base |

`language` takes one name. A change in two languages takes two calls and
receives the base twice. A list would save those tokens but needs a second
schema shape for a rare case; it can be added later without breaking callers.

Recognition. A skill has overlays when a `languages/` directory sits beside its
`SKILL.md`. No name is hard-coded. A skill without that directory keeps its empty
schema, its body as the response, and today's handling of arguments, which
ignores them.

Checks in `load_skills`, which runs at startup and in every unit test that loads
skills, so a bad overlay fails `cargo test`:

- `languages/` is not empty, and holds only files named `[a-z0-9-]+.md`;
- each overlay is UTF-8, is not blank, and has no frontmatter;
- the base names `languages/<name>.md` for every overlay, and names no overlay
  that does not exist.

A repository test, separate from the loader, checks that every point in the
`source-layout` base has a heading in every overlay.

Build. `build.rs` watches `templates` and not `skills`. At `7c005f9`, adding a
file under a skill's directory left `cargo build` reporting `Fresh`, so a new
overlay would be missing from an incremental build with no error. `build.rs` will
also print `cargo:rerun-if-changed=skills`.

### Someone who calls the old name

Recommendation: do not list `rust-source-layout`, and answer a call to it with a
tool error: `rust-source-layout is now source-layout; call source-layout with
language "rust".` It is one table of renamed skills in `src/main.rs`, checked
at load so an old name cannot collide with a live tool.

- A plain `unknown tool` costs nothing, but does not help a project whose agent
  instructions still name the old skill.
- Serving the Rust text under the old name would work without a retry, but keeps
  a second way in that nobody has a reason to stop using.

This reaches only clients that forward a call to an unlisted tool. The plugin has
no equivalent: `iop:rust-source-layout` is unknown after an update. The new
description names Rust, so an agent looking for the old name can find the new
skill, and the README states the rename.

### Tests, written first

Through the built binary over JSON-RPC, the client's view:

1. `source-layout` without a language returns the base file's body.
2. For each file in `languages/`, the call returns the base and then that file,
   byte for byte. `tools/list` names each overlay in the schema.
3. An unknown language is an error that lists every overlay. The same for a
   non-string value and an unexpected argument.
4. Every other skill still has the empty schema and returns its body.
5. The old name returns the rename message and is not listed.

As unit tests on small in-memory directories: each load check rejects its bad
input, and a skill without `languages/` loads as before. In
`tests/plugin_layout.rs`: each overlay is readable through the plugin link.

### Other files that change

- README: inventory map, purpose line, the rename, and how to add an overlay in
  the contribution section. The count stays at twenty-five active skills.
- `scripts/mcp-smoke.sh`: one call with a language.
- Evals: the draft's eight scenarios and the eight from `rust-source-layout`
  merge into one corpus. The table, small-fix, invariant and generated-code cases
  exist in both and keep the union of their expectations. TypeScript, mixed-language
  and no-overlay cases are new. One TypeScript case has a package whose callers use
  both `./foo.js` and `./foo/index.js`; both paths must survive. The draft's "Rust uses both skills" is replaced.
- The journal index. Past entries, fixtures and results stay as they are, including
  the open status of the
  [2026-10-14 entry](2026-10-14-rust-source-layout.md).

No version bump: a release is separate work, and it should mention the rename.

### Evaluation

The [protocol](../evals/fixtures/source-layout-overlays-v1.json) holds the
requests, outcomes, predictions and decision rules, committed before any run.

| Scenario | Arms and runs |
| --- | --- |
| S1 survey, S2 small fix, S3 closure | no skill × 1, base alone × 1 |
| S4 Rust | no skill × 1, old skill × 1, base and overlay × 1 |
| S5 TypeScript | no skill × 1, base and overlay × 1 |
| S6 existing cross-target check, unchanged | old skill × 3, base and overlay × 3 |
| R1 to R5 routing, on both routes | × 1 each |

That is 17 worker runs, 5 routing runs, 6 critics and one coverage audit that
looks for rules lost from the old skill. The skill text given to a worker is what
the built server returned. S6 gets three runs because it decides whether the change
regresses; its recorded run had both arms passing every outcome, so it can show a
loss and not a gain.

### Order of work

1. Server tests, then the server change, on in-memory skills.
2. Base, overlays and evals; remove the old skill; README, plugin link, smoke test.
3. Scratch checks of the overlays' claims.
4. Evaluation, with any revision and rerun recorded.
5. Full local checks, and this entry rewritten to hold the outcome, not the plan.

## Outcome

Open. No code or skill text has changed.

## Deferred or Reopen Items

- Whether 500 lines, or 100 for a function, is a useful prompt has not been
  measured. The number 500 comes from `rust-source-layout`, 100 from the draft.

## Appendix: Skills Invoked

- `engineering-journal` — structure and lifecycle of this entry.
- `technical-prose` — wording of this entry.
