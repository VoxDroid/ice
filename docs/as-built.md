# As built

Facts that follow from the design and were fixed while building, grouped by the locked file they belong to. Rules: [hard-wall.md](implementation/hard-wall.md). Nothing here may be a new decision.

## reference.md

## std.md

## compiler.md

- The parser, and every later stage that walks the tree, calls itself up to 256 levels deep, as reference.md section 1 allows. An unoptimised build needs more than the 1 MiB of stack that Windows gives a program by default. So `ice_driver` runs these stages on threads with a stack of 8 MiB (item 1.10). `ice_syntax::dump` is only for tests and for item 1.6. In an unoptimised build it needs up to 16 MiB.
- In a function type, what stands after `->` counts as one level of depth, like the operand of a prefix operator. Otherwise `fn() -> fn() -> ...` could be nested without a limit.
- After a mistake, the parser skips to the next `;` outside of the brackets that are open, to the `}` around it, or to an item that starts a line. In a block, an item counts only if the file has more `{` than `}`, because then a `}` is missing. An item inside of a function is otherwise one mistake.
- The snapshots of item 1.8 are in `crates/ice_syntax/src/parser/recovery/`, because everything in `tests/ui` runs `ice check`, which does not exist yet. Item 1.10 moves them to `tests/ui/recovery/` and deletes the test `recovery_snapshots`.
