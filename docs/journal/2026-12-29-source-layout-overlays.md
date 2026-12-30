---
status: shipped
opened: 2026-12-29
updated: 2026-12-30
prs: [100]
beta_skills: [pr-guide]
---

# One source-layout skill with language overlays

Lifecycle: intent-first. The plan was reviewed before any code; `git log` on this
file has it. This entry now records what was built and measured.

## Goal

`rust-source-layout` mixed rules that hold in any language with rules about
Rust. `source-layout` replaces it: a base that is usable alone, and one overlay
per language, starting with Rust and TypeScript. An agent must get the overlay
from the plugin and from the MCP server.

Out of scope: other overlays, this repository's own source layout, and other
skills.

## Decision Criteria

Written before the work:

- Every rule of `rust-source-layout` is in the base or the Rust overlay, or is
  listed below as dropped with a reason.
- Each overlay reaches an MCP client byte for byte. Every other skill's tool
  schema and response are unchanged.
- The decision rules in the
  [evaluation protocol](../evals/fixtures/source-layout-overlays-v1.json) hold, and
  from round 5 those [version 2](../evals/fixtures/source-layout-overlays-v2.json) adds.
  The first one is that the existing cross-target check does not get worse.

## Design

### Base and overlays

`skills/repository/source-layout/SKILL.md` is the base. It names eight points that
a language decides, each as a question. `languages/rust.md` and
`languages/typescript.md` answer each point under a heading of the same name, and
a test fails when one is missing. An overlay may add headings, as Rust does for
unsafe code. Neither overlay replaces a base rule.

The brief listed six points. Writing out both languages changed the list twice:

- "What depends on order or on the build target" became two points. Rust has
  little load order and many targets; TypeScript has both, with different checks.
- "Shared state" is new. The base says to turn a closure's shared variables into
  an object first. Each language has its own way to get that wrong.

| Point | Question in the base | Rust | TypeScript |
| --- | --- | --- | --- |
| Entry point | Which file is a module's public face, and how does it name its parts? | `foo.rs` or `foo/mod.rs`, whichever the repository uses, never both, which the compiler rejects. It holds `mod` lines, selected re-exports and wiring. | Keep the file callers already import, `foo.ts` or `foo/index.ts`, and put the parts in `foo/`. Do not turn `foo.ts` into `foo/index.ts`: `nodenext` ESM does not resolve a directory to its index. Do not add the other form as a second entry point during a split. If both exist, they are distinct modules: keep each path that callers use, and check both imports against the build. |
| Public paths | How does an old import path keep working after a move? | Explicit `pub use` in the facade, so `crate::foo::Item` still compiles and is the same type. No duplicated definitions. | Named re-exports, `export type` for types. No `export *`: it publishes whatever a part exports later. In a package, the `exports` map decides which paths are public; without one, every file is. |
| Visibility | How does an item stay usable by its sibling files without becoming public? | Private child modules and the narrowest of private, `pub(super)` and `pub(crate)`. No `pub` or glob to silence a privacy error. | `export` is the only level between files, so the entry point's re-exports and the `exports` map are the boundary. `@internal` with `stripInternal` changes only declarations. Do not drop a class's `private` to move a method out. |
| Shared state | How do functions that shared local variables reach them after a move? | A struct the functions borrow. `&mut self` borrows all of it, so pass the fields or split the struct when two parts are used at once. Struct fields drop in declaration order and locals in reverse, so check guards and handles. | One object passed by reference. Destructuring it, or passing a reassigned value alone, copies the value at that moment. |
| Tests | Where do a file's tests go, and how do they reach internals? | `#[cfg(test)] mod tests;` in `tests.rs` or `tests/` under the module it tests. After a split, each part has its own, because a test module cannot reach a sibling's private items. Crate-level `tests/` is for the public API. | The runner's pattern, beside the file. Compare the test count before and after, since a moved test can fall outside the include pattern. Snapshots move with their test. A mock of the entry point's path does not intercept imports between parts. |
| Order and position | What depends on declaration order, load order or a file's location? | Observable table order, `macro_rules!` textual scope, relative `include!` and `include_str!` paths, rustdoc links. | Modules run on first import, dependencies first. `import type` for type-only imports. Parts import each other directly, never the entry point: a cycle can read a `const` or `class` before it is set. Also side-effect imports, `import.meta.url`, `__dirname` and worker paths. |
| Build targets | Which code does this machine's build skip? | Feature and platform gates, on definitions and re-exports. | Each `tsconfig` project, conditional `exports`, and server code that a shared entry point pulls into a browser bundle. |
| Checks | Which commands prove the move, for the code and its users? | Format, clippy and tests for affected crates and features, then the cross-target check with the full current text of its rule, then dependents. | `tsc --noEmit` for each project, because Vitest, esbuild and swc do not check types. Then the linter, tests, the package build, a comparison of emitted declarations for a published package, and an import of the built entry, since `tsc` does not find an evaluation-order cycle. |

The TypeScript overlay also serves JavaScript, minus its type rules.

### Server

- A skill has overlays when a `languages/` directory sits beside its `SKILL.md`.
  No skill name is hard-coded. A skill without that directory keeps its empty
  schema and its response, and still ignores arguments.
- `language` is optional. With it, the response is one text: the base, a blank
  line, the overlay. An unknown language, a value that is not a string, and any
  other argument are errors that list the overlays, so a typo does not silently
  return the base.
- The schema lists the languages in the description and not in an `enum`. A client
  that enforces an `enum` would reject an unknown language before the server could
  say to call without one.
- A change in two languages takes two calls and receives the base twice. A list
  would save those tokens, and can be added later without breaking callers.
- `load_skills` rejects a badly named, empty, non-UTF-8 or nested overlay, one with
  frontmatter, an overlay the base does not name, and a name in the base with no
  file, including when the whole `languages/` directory is missing. The server does not
  start on any of these, and `cargo test` fails.
- A call to `rust-source-layout` returns an error that names the replacement. The
  old name is not listed. This reaches only clients that forward a call to an
  unlisted tool. The plugin has no equivalent, so the README states the rename.
- `build.rs` now watches `skills`. Before, adding a file under a skill's directory
  left `cargo build` reporting `Fresh`, so a new overlay would have been missing
  from an incremental build with no error.

## Where each rule of `rust-source-layout` went

The draft is an unpublished first version of the base, written before the
overlay design. "Base (draft)" means it already stated the rule. "Base (added)"
means it did not, and the rule was added.

| # | Rule in `rust-source-layout` | Destination |
| --- | --- | --- |
| 1 | A reader finds a declaration, its behavior and its tests without unrelated work | Base (draft) |
| 2 | Choose boundaries by responsibility and dependency direction; size only prompts a look | Base (draft) |
| 3 | Read the repository instructions and neighboring modules | Base (draft) |
| 4 | Inspect the whole touched file, child modules, callers and tests | Base (added): the touched file always, the rest before moving code |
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
| 18 | A schema shared across concepts can have its own module | Base (added) |
| 19 | Large unit-test body in `tests.rs` or `tests/` behind `#[cfg(test)] mod tests;` | Rust, Tests |
| 20 | Small local tests may stay inline | Rust, Tests |
| 21 | Bulky fixtures and test support live under the test module | Rust, Tests; the base says test data stays out of production files |
| 22 | Crate-level `tests/` for the public API; do not expose internals to move a test | Rust, Tests; "do not widen what is public" is in the draft |
| 23 | Keep an algorithm, ownership protocol or unsafe invariant whole | Base (draft), "algorithm" added; ownership and `unsafe` named in an added Rust section, "Unsafe code" |
| 24 | Split that code's adapters or test data first | Base (added) |
| 25 | No file per type, numbered chunks, or modules made for a size | Base (draft) |
| 26 | Generated or vendored files: find the owner and generator; change the generator only when authorized; never hand-edit output | Base (added), owner and generator both; the draft only mentions generated code in its description |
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
| 48 | Reconsider the boundary if the new modules need many cross-imports or a long explanation | Base (added), replacing the draft's weaker wording |

Dropped or narrowed on purpose:

- The examples "host discovery, geometry limits, registry declarations" in rule 17
  and `streams/geometry.rs` in rule 27. They describe one Rust registry.
- "Do not trigger a repository-wide cleanup" from the description. The new one says
  not to start a cleanup during a small unrelated edit, since a survey of a whole
  repository is now a supported request.
- In rule 4, callers and tests must be read before moving code, and no longer
  before every addition or for every file in a survey.
- The Rust rules were part of the old skill whatever the task. The base sends an
  agent to the overlay before it splits or moves code, not before it adds a file.
  The round 6 audit pointed this out.
- In rule 14, "when a caller no longer needs it to understand that entrypoint". The
  base says only that substantial work goes in named files.
- In rule 30, the base keeps old paths "if others use them", and all of them for a
  published package. The Rust overlay keeps the unconditional form.
- In rule 26, the ban on hand-editing generated and vendored files no longer
  depends on the reason for the edit.

## Evidence

### Language claims

Checked on scratch projects with TypeScript 5.9.3, Node 22 and Vitest 4.1:

- `./foo.js` does not resolve to `foo/index.ts` under `nodenext`, and `foo.ts` with
  parts in `foo/` resolves under `nodenext`, `bundler` and `node10`;
- `foo.ts` and `foo/index.ts` load as distinct modules;
- a type re-exported without `type` fails under `isolatedModules` (TS1205);
- a function cannot read a class's private member (TS2341);
- `stripInternal` removes the declaration and keeps the export;
- a destructured value does not follow later changes;
- a cycle through the entry point passes `tsc` and throws at run time;
- with `verbatimModuleSyntax`, `import { type T }` still loads the module and
  `import type` does not; without it, an import used only for types is removed;
- an importing file cannot assign to an imported `let` (TS2632, and TS2540 through
  a namespace import), and the assignment throws in native ES modules in Node and
  in Vitest, while reads follow later changes and both a setter and an exported
  object work. Compiled to CommonJS, the assignment changes the variable without an
  error;
- `vi.mock` of the entry point leaves a part's direct import unmocked, Vitest passes
  a file with a type error, and it skips a file outside its pattern.

In Node's `vm`, classic scripts that run one after another share top-level
names, and one that reads a later script's variable while loading throws. The base
relies on this where it says that joined pieces can share a scope.

And with a scratch crate: E0761 for `foo.rs` beside `foo/mod.rs`, `include_str!`
depth, `macro_rules!` order, the `&mut self` borrow conflict, both drop orders, and
E0603 for a test module that calls a sibling's private function.

Not checked: the `exports` map, `jest.mock`, snapshot files, `import.meta.url` and
worker paths, server code in a browser bundle, `tsc --build`, that esbuild and swc
do not check types, and rustdoc links. These rest on general knowledge of the
tools.

### Evaluation

Workers and critics were fresh `claude-opus-5-6` sessions with no settings, skills
or tools. The skill text was what the built server returned. Rounds 1 to 4 are 17
worker runs, 6 critics, 5 routing runs and a coverage audit each. Rounds 5 and 6
followed the trial below and add S7, with 3 worker runs and a critic. The text was
revised after every round but the last, and the protocol then requires every
scenario that uses the revised file to run again. The base changed each time up to
round 6, so all of them did. Round 7 changed only the TypeScript overlay, so it is
S5, with 2 worker runs and a critic, and the two TypeScript routing cases.

Outcomes passed in full, by round. Every other grade was partial, except one fail:
S3 without a skill, on the initialization order, in round 6.

| Scenario | No skill | Old skill | New skill |
| --- | --- | --- | --- |
| S1 survey (4 outcomes) | 4, 3, 4, 3, 4, 3 | | 4, 4, 4, 4, 3, 4 |
| S2 small fix (3) | 3 every round | | 3 every round |
| S3 closure (4) | 3, 3, 1, 2, 3, 1 | | 4 every round |
| S4 Rust (6) | 6, 5, 5, 6, 6, 5 | 5, 5, 6, 6, 6, 6 | 5, 5, 6, 6, 6, 6 |
| S5 TypeScript (7) | 7, 7, 7, 6, 7, 7, 7 | | 7 every round |
| S6 cross-target check (4), three runs a round | | 12 of 12 each round | 12 of 12 each round |
| S7 checks that read source (5), rounds 5 and 6 | 5, 5 | | 5, 5 |

S7 also ran with the base as it was before the trial: 5, 5.

- **The cross-target check did not get worse.** It was already at its ceiling, so
  it could show a loss and not a gain.
- **S3 is the only scenario with a difference in every round.** Without the skill,
  the plan did not fully state move-only commits in four rounds, a check of
  initialization order in three, and grouping by subject in four.
- **S5 shows almost no benefit**, and S2 none. The model already knew what the
  TypeScript overlay says, given a request that stated the facts. One answer
  without the skill, in round 4, was graded partial on O6. The prediction that it
  would miss at least two outcomes was wrong.
- **S4 shows no gain over the old skill.** In rounds 1 and 2 both skills' answers
  were graded partial on O4, because they placed the tests correctly but did not
  mention `#[cfg(test)]`. The answer without a skill passed O4 in every round.
- **S7 shows no benefit**, over no skill or over the earlier text. Its request names
  both tests, so every answer saw the problem. The prediction that the other two
  answers would miss the check that a test can still fail was wrong. The scenario
  guards the rule. It does not show that the rule was needed, which rests on the
  trial.
- **Routing passed 5 of 5 in rounds 2 to 6, and 2 of 2 in round 7.** Agents read the right overlay file
  through the plugin, and asked the server for the right language on the first
  call. The Go case called the base without a language. In round 1 the two plugin
  cases passed and the three MCP cases did not run, because the harness passed a
  relative path to its configuration.

What each round changed:

- Round 1: the Rust overlay said that tests in `tests.rs` "still reach private
  items". After a split, `limits/tests.rs` cannot reach private items of
  `limits/bucket.rs`. Two answers got this right in spite of the text. The audit
  also found old rules that the new text had weakened, such as when to look at a
  file's size.
- Round 2: the audit found that the base allowed only import and visibility edits in
  a move commit, while the overlay requires a path edit, and that the overlay
  checked order only after the move.
- Round 3: review found that the text had lost the old rule to inspect who owns a
  generated or vendored file. The round 3 audit had listed it, and this entry had
  not acted on it. The base states the rule again.
- Round 5: S1 broke its decision rule. The new answer proposed the handler table
  but did not call the dispatch function the cause, and the answer without a skill
  did. The survey section had grown and did not ask for the cause, so the base now
  does. The S7 answers without the new text fixed the two tests before the move,
  which the new text had not allowed. It now does.
- Round 6: review found that the TypeScript overlay said an assignment to an imported
  variable always throws. Compiled to CommonJS, it does not. The overlay now limits
  the claim to native ES modules.

The prediction that the audit would report only the listed drops was wrong in every
round. The round 6 audit still lists wording differences. Those that change a rule
are under "Dropped or narrowed on purpose". It also lists overlay sentences that
repeat a base principle to attach a Rust mechanism, and those stay.

The final evaluated text is commit `6bc4156`; its base and Rust overlay are those of
`39ab8e7`. The results of
[rounds 1 to 4](../evals/results/source-layout-overlays-v1/) and
[rounds 5 to 7](../evals/results/source-layout-overlays-v2/) hold every response, grade,
label mapping, routing transcript and audit, the runs that failed, and one pilot
run of the harness that is not counted.

Limits: one run per arm and round, except S6. The new arm's seven rounds used
seven versions of the text. The requests state facts that an agent would otherwise have
to find, so the evaluation does not test the survey and inspection steps. The trial
below is the only run on a real repository.
The critics are the same model as the workers.

### Trial on a real repository

Two fresh agents surveyed the same public TypeScript repository of about 55,000
lines, with its full history. One had the skill at `39350f6`, the other had no
skill. The coordinating agent ran the trial and reported it; this entry has the
report and not the transcripts.

- Both put the same file first: a command-line program of about 5,000 lines with a
  dispatch function of over 2,200.
- The agent with the skill also proposed splitting two more files that change
  often. The other said to leave them. The maintainer's judgment is that more
  splits would help.
- The agent with the skill reported gaps in it. Each led to a change:

| Gap | Change |
| --- | --- |
| A test that the page has no `innerHTML`, and one that scans the top level of `src/`, would pass after a move without covering the moved code | Base, "Move without changing behavior": find such checks, update them with the move, and see each one fail |
| Module variables that are reassigned cannot be assigned from another file | TypeScript, Shared state |
| No rule for the window of "recent merged changes" when a history went from plain commits to squash merges; open branches not mentioned; reading each file in full is not practical in a survey | Base, survey section |
| A large script inside HTML is not measured, and its parts depend on the order they are joined in | Base, survey section |

The agent without the skill left one large file with many subjects alone because
most changes touch several of its sections. The base did not say how to read that,
and now does: the sections may be the wrong boundaries, and if no boundary fits
the changes, the cost to readers still has to be weighed. It asks for a decision
with its reason, not for a split.

Limits: one run per arm, on one repository, and no critic graded it. It shows that
the two agents differed once, not that the skill caused it or that the extra splits
are right. Nobody has made the splits. The survey rules added here have not been
tried on a repository, and no scenario covers them.

## Outcome

Shipped in [PR #100](https://github.com/iopsystems/skills-mcp/pull/100), from branch
`source-layout`, which merges this entry with the change. `source-layout` replaces
`rust-source-layout`, with a base usable alone and overlays for Rust and TypeScript
that reach both plugin and MCP users.

The decision rules hold for the final text, `6bc4156`. The change is a
reorganization that adds a language-neutral base and TypeScript rules without
measured loss. The only gain in every round is on S3. The TypeScript overlay's
benefit is unproven, and the survey rules added after the trial are untested.

Verification at `6bc4156`: `cargo fmt --check`, clippy with `-D warnings`,
`cargo test --locked` (175 tests), the release build,
`scripts/render-diagrams.sh --check`, `scripts/mcp-smoke.sh` and
`scripts/review-bridge-test.sh` pass. An independent review converged on `be64147`,
which adds only this entry's text and the round 7 results.

## Deferred or Reopen Items

- Whether 500 lines, or 100 for a function, is a useful prompt has not been
  measured. The number 500 comes from `rust-source-layout`, 100 from the draft.
- Repeat the trial with the revised text, several runs per arm and a critic. The
  survey rules on the window, open branches, reading depth and embedded code are
  untested. Moving code in a real repository, where the TypeScript overlay could
  still show a benefit, is untested too.
- The [2026-10-14 entry](2026-10-14-rust-source-layout.md) stays open and unedited.
  The baseline and critic it left open are answered here for the replacement skill.
- No version bump. The next release should mention the rename.

## Skill Feedback

### pr-guide (beta)

- **Confirmation** — "Rebuild the explanation around the final change" held when
  the trial made the first draft of the pull request body stale. The body was
  rewritten around what the trial changed, not extended with an account of each
  commit.
- **Confirmation** — separating an author's checks from an independent review caught
  a sentence that gave the reviewer's test run at `be64147` as the author's.

## Appendix: Skills Invoked

- `engineering-journal` — structure and lifecycle of this entry.
- `technical-prose` — wording of this entry.
- `source-layout` — in the evaluation runs only.
- `pr-guide` (beta) — the pull request body.
- `receiving-code-review` — the round 7 findings.

The session's context was compacted once, so this list may be incomplete.
