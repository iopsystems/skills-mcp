# Source layout: TypeScript overlay

These rules add to the base. A heading that matches a point in the base's "What
the language decides" answers it. For JavaScript, skip the rules about types.

## Entry point

Keep the file callers already import, `foo.ts` or `foo/index.ts`, and put the
parts in `foo/`. The entry point holds re-exports and wiring.

Do not turn `foo.ts` into `foo/index.ts`. ES modules under `node16` or `nodenext`
resolution do not resolve a directory to its index, so `./foo.js` stops
resolving. Do not add the other form as a second entry point.

If both files already exist, they are two modules and callers may use either.
Keep each path that is used, and check both imports against the build.

## Public paths

Re-export by name, and mark types: `export { open } from "./foo/open.js"` and
`export type { Options } from "./foo/options.js"`. Under `isolatedModules`, a
type re-exported without `type` is an error. Avoid `export *`: it publishes
whatever a part exports later.

In a package, the `exports` map in `package.json` decides which paths outsiders
can import. Without that map they can import every published file, so each file's
path is public.

## Visibility

There is no level between "this file" and "exported". An item exported for a
sibling is internal as long as the entry point does not re-export it and the
`exports` map does not reach it. Use the repository's import rule, if it has one,
to stop other code from importing a part directly.

- `@internal` with `stripInternal` removes the declaration, not the export.
- A function outside a class cannot read its `private` members. Pass it the values
  it needs, or leave the method in the class. Do not drop `private` to move it.

## Shared state

Put the shared `let` variables in one object and pass that object. Read a
reassigned value through it each time (`state.retries`). Destructuring it, or
passing the value alone, copies the value at that moment, and later changes are
not seen. This compiles.

A variable that is never reassigned can be passed as an ordinary argument.

A module's own `let` variables need the same care. Another file can import one
and sees its current value, but must not assign to it. `tsc` reports an error.
In native ES modules the assignment throws, but code compiled to CommonJS can
change the variable silently, so a build that does not check types may hide the
mistake. Before moving a function that assigns such a variable, put the
variables in one exported `const` object, or export a setter from the module
that declares them.

## Tests

- Name and place test files as the runner's `include` pattern expects. A file
  that does not match is skipped without an error, so compare the number of tests
  before and after.
- Move snapshot files with their test.
- A test of an internal function imports the part. Do not re-export the function
  for it.
- `vi.mock` and `jest.mock` replace a module by path. After a split, mocking the
  entry point does not affect parts that import each other. Mock the part.

## Order and position

- A module runs once, on first import, after the modules it imports. Moving a
  top-level statement can change when it runs.
- Parts import each other directly, never through the entry point. That import
  makes a cycle, and a top-level read of a `const` or `class` can then throw
  `Cannot access 'x' before initialization`. `tsc` does not report it.
- Use `import type` for an import that needs only types. With
  `verbatimModuleSyntax`, `import { type T }` still loads the module.
- Write an import needed for its side effect as `import "./register.js"`. An
  import used only for types can be removed from the output.
- `import.meta.url`, `__dirname`, worker URLs, and dynamic `import()` paths are
  relative to the file.

## Build targets

Each `tsconfig` can cover different files: browser, server, tests. List the ones
that include the moved code. Check conditional `exports` as well. An entry point
that re-exports both server and browser code can pull server code into a browser
bundle.

## Checks

1. Run `tsc --noEmit` for each `tsconfig` found above, or `tsc --build` with
   project references. Vitest, esbuild, and swc remove types without checking
   them, so passing tests do not show that the types are right.
2. Run the linter, the tests, and the build.
3. Import the built entry point and run it, to find an evaluation-order cycle.
4. For a published package, compare the emitted `.d.ts` files before and after,
   and type-check the packages in the workspace that import it.
