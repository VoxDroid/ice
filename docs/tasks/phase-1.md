# Phase 1: Syntax

### 1.1
**Read** compiler.md section 2, reference.md sections 1 and 3. **Files** `crates/ice_base/src/{lib,file,span,name}.rs`.
**Do** `FileId(u32)`, `Span { file, start: u32, end: u32 }` in bytes, a file table that loads text and finds the line and column of a byte, and `Name(u32)` with an interner. Reject files over 16 MiB (`E0009`) and invalid UTF-8 (`E0007`) with an error type. 1.2 turns it into messages. Remove a byte order mark at the start.
**Test** Columns with 1, 2, 3 and 4-byte characters, `\r\n`, empty file, last line without a newline, position at the end of the file, 100,000 names. **Traps** Columns count characters, spans count bytes. `\r` is not part of the line's text.

### 1.2
**Read** reference.md sections 2 and 3, compiler.md section 9. **Files** `crates/ice_base/src/{diagnostic,render}.rs`.
**Do** A `Code` enum with every code in the table, each with its number and level. The turning of file errors into messages. `Diagnostic` with message, primary span, labels and help. A sink that sorts, removes exact duplicates and stops showing after 50. Three writers: plain, coloured, JSON.
**Test** Exact output for one label, several on one line, several lines, a span over many lines, tabs, wide characters, empty span at the end of the file. JSON is read back and compared. A test reads the tables in reference.md section 2 and memory.md section 11 and checks that the enum agrees with both. **Traps** Write to `&mut dyn Write`, never straight to the terminal. No colour codes in JSON.

### 1.3
**Read** language.md section 2, the terminals in grammar.lark, `insert_separators` in check_grammar.py. **Files** `crates/ice_syntax/src/{token,lexer}.rs`.
**Do** `Token { kind, span }`, one kind for each keyword and symbol in the grammar. Literals keep only their span, and their value is worked out on request. Spaces, line breaks, comments and `///` comments are tokens too, which the parser skips, so that all tokens together are the whole text. The `;` that a newline makes is an empty token. Apply the newline rule in the lexer. Longest match wins, so `..=` comes before `..`, and `+%` before `+`. Report `E0001` to `E0006` and `E0008`, and make an error token.
**Test** Every token alone and beside every other symbol. Every escape. `1..2`, `1.5`, `1.max`, `0x`, `1__0`, `'ab'`, an open string at a line end and at the file end. The newline rule: each condition true and false, comments at the end of a line, blank lines, closures inside parentheses. **Traps** `t.0.1`, see language.md section 2.2. The hidden characters are U+202A to U+202E and U+2066 to U+2069, and they are errors in comments and strings too.

### 1.4
**Read** grammar.lark from the top to "statements", compiler.md sections 2 and 3. **Files** `crates/ice_syntax/src/{tree,parser,items,types,patterns}.rs`.
**Do** A flat tree: one array of nodes for each file with 32-bit indexes, and a span for each node. One Rust enum each for items, types and patterns. One parse function for each grammar rule, with the same name. A depth counter gives `E0110`, and the limits give `E0111`. `E0102` for a bracket that is never closed, `E0103` for a reserved word where a name must stand, `E0101` otherwise. Until 1.5, a block, a constant's value and a default are skipped up to the matching bracket or the end of the entry, and stored as one node.
**Test** One snapshot for each grammar alternative, and one error for each place where a token is required. **Traps** Trailing commas are allowed exactly where the grammar has `","?`. No `unreachable!()` after a match on tokens: return an "expected" error.

### 1.5
**Read** grammar.lark, "statements" and "expressions". **Files** `crates/ice_syntax/src/{statements,expressions}.rs`.
**Do** Replace the skipped parts of 1.4. Precedence climbing with one table of operators that matches the grammar. One `Bracket` node for index, slice and type arguments. Report `E0104` for `a < b < c` and `E0105` for a bad left side of `=`.
**Test** For every pair of neighbouring precedence levels, print the tree with full parentheses and compare. `-a.b`, `not a == b`, `freeze f(x)?`, `take |x| x + 1`, `a..b + 1`, `if` inside `if`, `match take x`. **Traps** `take |x| ...` is a taking closure, while `take x` in an argument is a mode. A lambda body takes as much as it can.

### 1.6
**Read** check_grammar.py. **Files** `tools/compare_parsers.py`, `crates/ice_cli` (a hidden `ice dump-tree` command), `tools/check_all.py`.
**Do** Generate 10,000 programs from the Lark grammar with a fixed seed, and 10,000 more with one token removed, doubled or swapped. Both parsers must agree on accept or reject. Print the smallest disagreement.
**Test** The tool finds a disagreement when one is planted. **Traps** The grammar cannot express some rules. A program whose only errors are `E0001` to `E0009`, `E0105`, `E0106`, or `E0110` to `E0112` counts as accepted here. Send many programs to one process, because starting `ice` 20,000 times is slow.

### 1.7
**Read** language.md section 2.2. **Files** `crates/ice_syntax/src/{interpolate,expressions}.rs`.
**Do** Split `"a ${x + 1} b"` into text and expression parts. Parse each expression with the normal parser and spans in the original file. Errors give `E0106`.
**Test** `"${a}${b}"`, `"\${a}"`, `"${}"`, `"${a"`, `"$"`, `"$a"`, method calls, a multi-byte character before the `$`. **Traps** Quotes and braces inside `${}` are not allowed: say so in the help text.

### 1.8
**Read** compiler.md sections 2 and 9. **Files** the parser files, `tests/ui/recovery/`.
**Do** After an error, skip to the next `;`, matching `}`, or word that starts an item. Make an error node, on which later stages stay silent.
**Test** One file with five separate mistakes gives exactly five errors. A missing `}` in the first function still finds an error in the third. **Traps** Recovery must always move forward by one token, or it never ends.

### 1.9
**Read** [style.md](../spec/style.md). **Files** `crates/ice_fmt/src/lib.rs`, `ice_cli`.
**Do** Everything in style.md, one rule after the other. If the file has a syntax error, change nothing and report it.
**Test** On all samples and the generated programs from 1.6: formatting twice equals once, and the tree without places is the same before and after, apart from the order of neighbouring `use` lines and of names in their braces. Comments in every possible place. **Traps** Write to a temporary file and rename it, so a crash cannot destroy the user's code.

### 1.10
**Read** reference.md sections 3 and 8. **Files** `crates/ice_driver/src/lib.rs`, `ice_cli`.
**Do** Find `ice.toml` upward or take a single file. Find all `.icy` files in `src/`, sorted. Report `E0701` for what cannot be read. Parse in parallel, on threads with 8 MiB of stack because of the 256 levels, collect errors, print them in order, and return the exit code. File access goes through a trait with a real and an in-memory version.
**Test** No project, empty `src/`, unreadable file, 100 files with errors in a fixed order. **Traps** Output must not depend on the thread count: run the test with 1 and 8 threads.

### 1.11
**Read** quality.md section 2. **Files** `fuzz/`, `.github/workflows/fuzz.yml`.
**Do** `cargo fuzz` targets `lexer`, `parser` and `format`. Properties: no panic, spans inside the file and on character borders, tokens cover the whole text, formatting is stable. A manual workflow runs each for 10 minutes. Every crash becomes a normal test.
**Test** The same properties run as `proptest` in the normal test suite, so they count for coverage and work on Windows. **Traps** `cargo fuzz` needs the nightly toolchain and works best on Linux. Keep `fuzz/` out of the workspace members.

### 1.12
**Read** acceptance.md, "Phase audit". **Do** Run each fuzz target for 10 minutes and save the last lines of output in the review. Run `ice fmt --check examples`. **Files** `docs/reviews/1.12.toml`. **Test** Everything in this phase again from a clean clone. **Traps** "No crash" counts only if the run count is above zero and coverage grew. Copy both numbers.
