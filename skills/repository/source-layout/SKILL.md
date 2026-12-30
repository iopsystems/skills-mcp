---
name: source-layout
description: >-
  Organize source code, in any language, so that a change touches few files and
  each file has one subject. Has added rules for Rust and TypeScript. Use when
  adding substantial code to a file that is already large or mixed, when
  reviewing such a change, when asked to split a big file or a giant function
  without breaking its callers, or when asked where the code of a repository
  needs reorganizing. Do not start a cleanup during a small unrelated edit,
  split by line count alone, or cut up generated code.
---

# Source layout

A reader should find the code for a behavior, understand it, and review its
tests without wading through unrelated work. Two people changing different
behaviors should rarely edit the same file. Choose boundaries by what the code
is responsible for. Use size only to notice where to look.

## Add the language's rules

This text holds in any language. An overlay adds what one language needs:

- Rust: `languages/rust.md`
- TypeScript, and JavaScript without the type rules: `languages/typescript.md`

Before you split or move code in one of these languages, read its overlay: the
file beside this one, or, if this text came from the `source-layout` MCP tool,
the result of calling that tool again with `language` set to `rust` or
`typescript`. That result repeats this text and then gives the overlay. If the
overlay already follows this text, you have it.

For a change in several languages, use this text once and each overlay the
change needs. For any other language, use this text alone and answer the
questions in "What the language decides" yourself.

## While writing or reviewing a change

1. Read the repository's instructions, the file you will change, and its
   neighbors. An explicit project rule wins over this skill.
2. Before substantial growth, look at the file's size, with tables and tests
   counted apart. About 500 lines of handwritten production code, or a function
   over 100, is a reason to look, not a limit. A short file can mix subjects, and
   a long table can be clear.
3. Put new code where its subject lives before appending it to a file that is
   already mixed. If no such place exists, a new file named for the subject is
   better than one more section in the big one.
4. Keep a small fix small. Record a larger layout problem separately, unless the
   requested work needs it solved.
5. In a review, name the concrete cost and propose a boundary: what a reader
   could not find, which unrelated changes collide, which tests must run for
   nothing. A line count is not a finding.

## When asked what needs reorganizing: measure first

Parse the code with the language's own parser where one is at hand. Text
matching miscounts functions. Collect, for each file:

- lines, with declarative tables, generated code, and tests counted apart;
- the number of functions, and their typical, 90th-percentile, and largest size;
- how often it changed: its share of the recent merged changes to the source;
- which files change together, and how many files import it.

**Code inside another file**, such as a large script in an HTML page or a
template, is code. Take it out and measure it like the rest: a parser for the
outer file does not count its functions. Find out how the pieces are put
together. They may share one scope and run in the order they are joined, with no
module system, so a piece can depend on every piece before it.

**The window.** Count each merged change once. A squash merge, a merge commit,
and a plain commit are different units, so if the repository switched from one to
another, count one period, or each period by itself. Take enough changes that one
or two do not decide the order, and leave out bulk edits such as a reformat.
Report the window you used.

**Open work.** Check the unmerged branches for changes to the same files. A file
that others are changing may have to wait until their work lands.

**How much to read.** To rank files, read the outline and the largest functions
of the ones near the top, and a few of their recent changes. Boundaries proposed
from that are provisional. Read in full, as "Choose the boundary" asks, only the
file you are about to move code out of.

Then read the numbers together:

| What you see | What it usually means |
| --- | --- |
| Large and changed often | Look here first: it slows reviews, collides, and widens every test run |
| Large and seldom changed | Leave it, unless readers get lost in it |
| Many small functions in a large file | Several subjects: move whole groups, little rewriting |
| One function holds much of the file | A dispatcher, a setup routine, or a closure over shared state: see below |
| Two files that always change together | One subject split in two, or a contract to make explicit |
| Most changes to a large file touch several of its sections | The sections may not be the real boundaries: see below |
| Few functions, many lines | Often a table or schema, and may be fine as it is |

When most changes touch several sections, read a few of those changes. They may
follow another boundary than the sections do. If they follow none, a split would
not make changes smaller. That alone does not settle it: weigh what the file
costs its readers against what the split would cost, and say which way you
decided and why.

Report the files in the order you would take them. For each, say why it comes
there, and what in the file causes the cost, such as one function or a mix of
subjects. Name the large ones you would leave alone.

## Choose the boundary

Before you move code, read the whole file, its parts, its callers, and its tests. List
what it holds: public interface, schema, tables, policy, I/O, algorithms, test
data. Note which items share an invariant.

- **By subject:** what the code knows or decides, such as parsing a config,
  retry policy, or one command group. Not by kind (`helpers`, `types`,
  `constants`, `utils`) when that gathers leftovers from many subjects.
- **Along how it changes:** code that changes for the same reason stays
  together. The history shows this better than names do.
- **Decisions apart from effects:** put pure rules where tests can call them
  without files, processes, or a network.
- **Tables stay declarative:** move substantial schema definitions, environment
  discovery, validation, and policy out of a registry or configuration table.
  Keep a small lookup that serves only the table beside it.
- **One direction:** shared definitions sit below their users. A schema that
  several subjects use can have its own file. If the
  parts need many imports from each other, form a cycle, or take a long
  explanation of where things live, reconsider the boundary instead of adding
  files.
- **An entry point that reads as a table of contents:** what it offers and how
  the parts connect, with substantial work in named files behind it.
- **Keep an invariant whole:** an algorithm, a protocol, a lock order, a state
  machine, or a transaction stays in one place if splitting would hide what makes it correct.
  Move its independent adapters and test data out first.
- **Tests follow the code:** a file's tests should be findable from its name,
  and runnable without the rest of the suite. Bulky test data stays out of
  production files.

Avoid one file per type or function, numbered parts, and files that exist only
to meet a size.

Do not hand-edit generated or vendored files. Find who owns them and what
produces them: the owner of vendored code and the script that imports it can
differ. Change either only when it is useful and you are authorized to.

### Giant functions

- **Dispatcher** (one branch per command, route, or message): a table from name
  to handler, and handlers grouped by subject. Keep shared steps, such as access
  checks and argument errors, in the one place all of them pass.
- **Setup routine:** named steps in order, each returning what the next needs.
- **Closure over shared state:** name the state as an explicit object first,
  then move the functions that use it. Moving them first passes a dozen
  arguments around.
- **Long, straight algorithm:** leave it whole if its steps are only meaningful
  together.

## What the language decides

Answer these before moving code. An overlay answers each one under a heading of
the same name. Without an overlay, take the answer from the language's
documentation, the build configuration, and what the repository already does.

| Point | Question |
| --- | --- |
| **Entry point** | Which file do callers import, and how does it name its parts? |
| **Public paths** | How does an old import path keep working after a move? |
| **Visibility** | How does an item stay usable by its sibling files without becoming public? |
| **Shared state** | How do functions that shared local variables reach them after a move? |
| **Tests** | Where do a file's tests go, and how do they reach internals? |
| **Order and position** | What depends on declaration order, load order, or a file's location? |
| **Build targets** | Which code does this machine's build skip? |
| **Checks** | Which commands prove the move, for this code and for its users? |

## Move without changing behavior

1. Check that tests cover what you move. Where an observable contract at risk has
   none, add that test first, in its own commit. The move needs no other new
   tests, and none that check file names or line counts.
2. Find the tests and checks that read source instead of running it: they scan a
   folder, name a file, or search its text. After a move they can keep passing
   without covering the moved code. A test that a page contains no `innerHTML`
   passes once the page's script is elsewhere, and a scan of the top level of
   `src/` misses a new subfolder. Update them before the move or in the same
   commit, then put a violation in the moved code for a moment to see that each
   one fails.
3. Move code in commits that only move: same names, same text, and only the
   edits the move itself needs, such as imports, visibility, relative paths, and
   the paths that checks read.
   Put renames, cleanups, and fixes in others, so the reviewer can check a move
   as a move.
4. Keep existing import paths working from the old location if others use them. A
   published package has users you cannot see, so keep all of its public paths.
   Do not widen what is public only to make a split compile.
5. Keep values, error behavior, observable declaration order, and the order of
   initialization and synchronization.
6. Watch what depends on position: import side effects, relative paths, build and
   packaging lists, code owners, coverage and test selection rules, and documents
   that cite a file and line.
7. Run the repository's format, lint, and test commands, and those of any package
   that uses the code.
   Passing tests here do not cover those users. If a test already asserts a
   table's order or a fixture's content, use it to check a moved table.
8. Read the diff with moved lines marked (`git diff --color-moved`) for changed
   values, order, or comments, wider visibility, lost attributes or annotations,
   and duplicate definitions.

**Several files:** plan them together, then take one file per change, each built
on the last. Such moves collide with other open work on the same file, so begin
when few changes touch it and merge soon.

## Report

Say what moved and why there, what stayed large and why, which public paths were
kept, what was checked, and what was not. If a later change can show whether it
helped, name the measure: files touched by a typical change, conflicts between
open changes, or tests that a change has to run.
