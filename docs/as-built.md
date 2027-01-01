# As built

Facts that follow from the design and were fixed while building, grouped by the locked file they belong to. Rules: [hard-wall.md](implementation/hard-wall.md). Nothing here may be a new decision.

## reference.md

## std.md

## compiler.md

- The parser, and every later stage that walks the tree, calls itself up to 256 levels deep, as reference.md section 1 allows. An unoptimised build needs more than the 1 MiB of stack that Windows gives a program by default. So `ice_driver` runs these stages on threads with a stack of 8 MiB (item 1.10). `ice_syntax::dump` is only for tests and for item 1.6. In an unoptimised build it needs up to 16 MiB.
- In a function type, what stands after `->` counts as one level of depth, like the operand of a prefix operator. Otherwise `fn() -> fn() -> ...` could be nested without a limit.
- After a mistake, the brackets of a file may not fit any more. So the parser uses the indentation to find where the bad statement or item ends: lines that are indented more belong to it, and a `}` that starts a line closes the braces of its column. A mistake in the middle of a line ends at the next `;`. An item that starts in the column of the item around it, or before it, shows that a `}` is missing. Without a mistake, the indentation never matters. A bad head of a function or block hides the mistakes in its body until the head is repaired, and a `}` too many or too few can hide the next mistake in the same function.
- The snapshots of item 1.8 are in `crates/ice_syntax/src/parser/recovery/`, because everything in `tests/ui` runs `ice check`, which does not exist yet. Item 1.10 moves them to `tests/ui/recovery/` and deletes the test `recovery_snapshots`.
- `ice fmt` compares the tree of its result with the tree of the source through `ice_syntax::dump` before it writes. So it runs on a thread with a stack of 16 MiB.
