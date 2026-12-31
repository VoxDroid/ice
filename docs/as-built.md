# As built

Facts that follow from the design and were fixed while building, grouped by the locked file they belong to. Rules: [hard-wall.md](implementation/hard-wall.md). Nothing here may be a new decision.

## reference.md

## std.md

## compiler.md

- The parser, and every later stage that walks the tree, calls itself up to 256 levels deep, as reference.md section 1 allows. An unoptimised build needs more than the 1 MiB of stack that Windows gives a program by default. So `ice_driver` runs these stages on threads with a stack of 8 MiB (item 1.10).
