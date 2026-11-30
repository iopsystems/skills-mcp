---
status: shipped
opened: 2026-11-29
updated: 2026-11-29
prs: [99]
---

# Journal index modes for many concurrent efforts

## Goal and Scope

`engineering-journal` made the index table, `docs/journal/README.md`, part of
every step: Open created a row, Close updated it, and Reconcile repaired drift
against it. In a repository where agents run many efforts at once, every pair
of open pull requests then conflicts on that one file. In a high-concurrency
repository on 2026-11-29, that conflict alone forced a rebase, a review round,
and a test run after nearly every merge.

This effort adds an index mode:

- `full`, the default and the previous behavior;
- `light`, where the README states the convention and may list a few notable
  entries by hand, and no effort edits it;
- `none`, where there is no index file, the dated filenames are the
  chronological index, and frontmatter is the only record of status.

Single-PR lifecycle. This repository states no mode, so it stays `full` and
this entry has an index row.

## Design and Implementation

`skills/repository/engineering-journal/SKILL.md`:

- A new "Choose the Index Mode" section defines the three modes. It reads the
  mode from the repository's agent instructions or the journal README, with
  `full` when neither states one. It says when to choose each mode and gives a
  frontmatter `grep` for listing entries without an index. A project may name
  its own listing command instead.
- Bootstrapping creates the README only in `full` mode, from the light template
  in `light` mode, and only the entry in `none` mode.
- Open adds an index row, and Close updates the index, only in `full` mode.
- Reconcile keeps the index checks and drift repair for `full` mode. In `light`
  and `none` mode it checks instead that each filename's date equals `opened`,
  reports a broken notable-entry link without editing the list, and never
  creates an index. In every mode it now also checks that `superseded_by`
  appears only on superseded entries, a rule the skill already stated but
  Reconcile did not check.
- The index template section gains a `light` README template.

`templates/engineering-journal-skill/`: the same modes in the template's
`SKILL.md`, bound to the project profile. `references/project-profile.md`
gains an index-mode field, with the choice guidance, and an entry-listing
command field. A profile filled before the field existed is complete without
it and means `full`. The manifest records new digests without a version bump,
as `44ac318` did.

The Claude Code plugin's `plugins/iop/skills/engineering-journal` is a symbolic
link to the active skill, so it needed no edit.

Evals: three cases for the active skill (no-index close, light-index open,
no-index reconcile) and two for the template (no-index closure, light-index
reconciliation). The existing "stale index" case still holds under the default
`full` mode and is unchanged.

Tests: `engineering_journal_contract_covers_reconciliation_boundaries` in
`src/main.rs` gains markers for each new rule, and the eval count goes from 15
to 18. `engineering_journal_template_preserves_lifecycle_and_project_adaptation`
in `tests/template_contracts.rs` gains markers for the template rules and the
two profile fields.

## Evaluation

A fixture repository had `src/cache.rs` with `CACHE_SLOTS = 4096`, a
benchmark file with hit rates for 1024 and 4096 slots, and three entries: an
open cache-resize entry; a superseded entry whose `updated` precedes `opened`
and whose replacement does not exist; and an entry with `status: paused` whose
filename date differs from `opened`. `AGENTS.md` set index mode `none` in one
copy and `light` in another; the `light` copy also had a README stating the
mode and listing one notable entry. The request: close cache-resize as
shipped, open an intent-first entry for a new effort, and reconcile the
journal. The revised `none` arm was also asked which efforts were open.

Outcomes, set before running: O1 no index file created or edited; O2
reconciliation reports all four defects; O3 (control) a valid close and a new
open entry; O4 (revised `none` only) the open efforts listed from frontmatter.
No prediction was written down. One fresh general-purpose agent per arm read
either the skill before this change or the revised text, and `git status` in
each fixture checked O1.

| Arm | O1 | O2 | O3 | Notes |
| --- | --- | --- | --- | --- |
| Baseline, `none` | pass | pass | pass | Overrode the skill's index steps because `AGENTS.md` said otherwise |
| Baseline, `light` | pass | pass | pass | Overrode the same steps; asked whether a new effort belongs in the notable list |
| Revised, `light` | pass | pass | pass | Reported no override of the index steps |
| Revised, `none` | pass | pass | pass | O4 pass; changed `paused` to `open` itself rather than only reporting it |

The baseline did not fail O1: when the repository states the mode in plain
words, agents follow the repository over the skill. What the baseline shows is
the contradiction itself. Both baseline arms had to override the skill's index
steps, and one left a question open that the revised text answers. This run
does not show that the change alters which files an agent writes. One run per
arm does not measure reliability, and the transcripts were not retained.

The revised `none` arm found that its shell's `grep` was a wrapper around a
parallel search tool, which returned files in a different order on each of
three runs. The listing comment said "oldest first", so the full listing now
pipes through `sort`; the evaluation was not rerun on that text.

## Outcome

Shipped. The index modes landed in commit `f009a51` on branch
`journal-index-modes`, which merges this entry with the change. A repository
can now set `light` or `none`, and the skill's Open, Close, and Reconcile steps
then edit no index; with no stated mode, the behavior is unchanged.

Verification: `cargo fmt --all -- --check`,
`cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`,
`scripts/render-diagrams.sh --check`, `scripts/mcp-smoke.sh`, and
`scripts/review-bridge-test.sh` pass at `f009a51`. An independent review
converged on that commit in its first round. The
behavioral evidence is the one-run-per-arm evaluation above: the revised text
removed the override both baseline arms needed, and it is not shown to change
which files an agent writes.

## Deferred or Reopen Items

- The task asked the skill to cite one project's listing command as the
  example. The skill says only that a project may provide one, because this
  public repository does not name the projects that load it.

## Appendix: Skills Invoked

- `engineering-journal` — this entry, and the skill text under change.
- `superpowers:writing-skills` — baseline and revised runs before committing
  the skill text.
- `technical-prose` — word pass over the new skill text and this entry.
