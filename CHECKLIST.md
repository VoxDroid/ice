# Build checklist

Do these in order. **When every box is ticked, Ice 1.0 is finished and ready to use.** Rules for working through it are in [AGENTS.md](AGENTS.md).

**Each item has a task card** with what to read, which files to touch, what to do, what to test and which mistakes to expect. Run `python tools/next_task.py` to see the next one, or open [docs/tasks/](docs/tasks/README.md).

A box may be ticked only when the *definition of done* in [quality.md](docs/implementation/quality.md) holds, which includes 100% line, region, function and branch coverage and an accepted verdict from a fresh reviewer ([acceptance.md](docs/implementation/acceptance.md)). No item needs money, a paid service, an account beyond this repository, or the owner. "Gate" items close a phase: do not start the next phase before they pass.

## Phase 0: Foundation

- [x] 0.1 Design documents, decisions and evidence
- [x] 0.2 Grammar proven LALR(1), with every sample parsed (`tools/check_grammar.py`)
- [x] 0.3 Cargo workspace with `ice_cli`, `ice version` and `ice help`
- [x] 0.4 Coverage gate at 100% for lines, regions, functions and branches (`tools/check_coverage.py`)
- [x] 0.5 One command for all gates (`tools/check_all.py`), and CI that runs it
- [x] 0.6 Acceptance process: reviewer rules, verdict files, and `tools/check_reviews.py` with tests
- [ ] 0.7 `tools/check_deps.py`: fails if a crate depends upward or on something not allowed in compiler.md section 1. Add it to `check_all.py`.
- [ ] 0.8 `tools/check_docs.py`: fails on broken relative links, unknown evidence or decision IDs, and error codes that are not documented. Add it to `check_all.py`.
- [ ] 0.9 Snapshot test runner for `tests/ui`, with an update flag
- [ ] 0.10 **Gate:** `check_all.py` passes on a clean clone

## Phase 1: Syntax

- [ ] 1.1 `ice_base`: file table, spans, line and column lookup, interned names
- [ ] 1.2 `ice_base`: diagnostics with codes, labels, suggestions, plain, coloured and JSON output
- [ ] 1.3 Lexer: every token, escapes, number limits, the newline rule, error tokens
- [ ] 1.4 Parser: types, items and patterns
- [ ] 1.5 Parser: statements and expressions, with the precedence in the grammar
- [ ] 1.6 Agreement test: the parser and `grammar.lark` accept and reject the same programs, on all samples and 10,000 generated ones
- [ ] 1.7 Text interpolation `${...}`
- [ ] 1.8 Error recovery: a file with five separate mistakes reports five errors
- [ ] 1.9 `ice_fmt` and `ice fmt [--check]`: formatting twice changes nothing, comments are kept, and the meaning is the same
- [ ] 1.10 `ice_driver` with `ice check` for syntax only
- [ ] 1.11 Fuzz targets for lexer, parser and formatter
- [ ] 1.12 **Gate:** 10 minutes of fuzzing per target without a crash, and `ice fmt --check` passes on `examples/`

## Phase 2: First program

- [ ] 2.1 `ice_types`: modules, `use`, visibility, import circle error
- [ ] 2.2 Built-in number types, `Bool`, `Char`, `Unit`, tuples, literals and their limits
- [ ] 2.3 Functions, calls, named and default arguments, `let`, `var`, blocks
- [ ] 2.4 Inference inside a body, with clear mismatch errors
- [ ] 2.5 `if`, `while`, `loop`, `for` over ranges, `break`, `continue`, `return`
- [ ] 2.6 `ice_core`: data types, builder, printer and parser that round-trip
- [ ] 2.7 Core IR validator, with a failing test for every rule
- [ ] 2.8 Lower typed bodies to Core IR, with all arithmetic checks explicit
- [ ] 2.9 Core IR interpreter that checks every access and counts executed blocks
- [ ] 2.10 `ice_rt`: start-up, normal exit, panic message with file and line, output
- [ ] 2.11 `ice_clif`: all phase 2 instructions, on x86-64 and AArch64
- [ ] 2.12 Object files and linking on Linux, macOS and Windows
- [ ] 2.13 `ice run`, `ice build` and `ice new`
- [ ] 2.14 `test` blocks, `assert` with both values shown, `ice test` with a name filter
- [ ] 2.15 `const` and `const fn`, with a step limit
- [ ] 2.16 Test runner for `tests/run`, comparing the interpreter with Cranelift
- [ ] 2.17 **Gate:** 100 run tests agree on both engines, including overflow, division by zero and shift panics

## Phase 3: Data and ownership

- [ ] 3.1 Structs, `copy struct`, field access, `@layout(c)`, field reordering
- [ ] 3.2 Enums, `match` with exhaustiveness and unreachable-arm errors, `if let`, `otherwise`
- [ ] 3.3 Memory allocation in `ice_rt`, out-of-memory panic, leak counter for tests
- [ ] 3.4 Moves, drops, drop flags and `defer` in Core IR
- [ ] 3.5 Built-in `Str`, `Array`, `List`, `[T]`, slicing, and bounds checks
- [ ] 3.6 `view`, `mut view`, `-> view T from`, `-> maybe view T from`
- [ ] 3.7 Each functions, `yield`, `for` over collections, `for mut`
- [ ] 3.8 `ice_own` step 1: initialised places (`E0301`, `E0307`, `E0313`)
- [ ] 3.9 `ice_own` steps 2 and 3: last uses and sources
- [ ] 3.10 `ice_own` step 4: conflicts (`E0303`, `E0304`)
- [ ] 3.11 `ice_own` step 5: calls (`E0302`, `E0312`)
- [ ] 3.12 `ice_own` step 6: escapes (`E0305`, `E0306`)
- [ ] 3.13 Memory pairs for every code so far, at least five invalid and five valid programs each
- [ ] 3.14 Every ownership error shows the reason and a fix, and a test applies the fix and compiles it
- [ ] 3.15 Tests for each weak point listed in memory.md section 10
- [ ] 3.16 `cargo mutants` on `ice_own` and `ice_core`, with no unexplained survivor
- [ ] 3.17 **Gate:** all run tests end with zero leaks and zero invalid accesses in the interpreter

## Phase 4: Abstraction

- [ ] 4.1 Generic functions and types, checked once from their bounds
- [ ] 4.2 Specialisation, recursion limit, merging of identical code
- [ ] 4.3 Traits, associated types, default methods, method lookup order
- [ ] 4.4 Overlap and package rules for `impl`
- [ ] 4.5 `const` parameters
- [ ] 4.6 Closures that borrow, `take` closures, function types
- [ ] 4.7 `T ! E`, `fail`, `?`, `From` conversion, ignored-result error
- [ ] 4.8 `Option` and `Result` with their methods, and no extra space for `Option[ice T]` and `Option[List[T]]`
- [ ] 4.9 `@derive`: `Equal`, `Order`, `Hash`, `Show`, `Default`, `Clone`
- [ ] 4.10 `unsafe`, `Pointer`, `extern "c"`, `SAFETY` comment rule, package permission
- [ ] 4.11 `Map` and `Set`, with a random seed for each process
- [ ] 4.12 Capabilities: `System`, `Files`, `Clock`, `Random`, `Env`, `Out`, and in-memory fakes
- [ ] 4.13 **Gate:** `errors.icy` and `generics.icy` pass their tests, and a generic error never points inside a library body

## Phase 5: Freeze and tasks

- [ ] 5.1 `freeze`, `ice T`, `share`, `thaw`, one counter for each structure (`E0308`, `E0309`)
- [ ] 5.2 Thread pool in `ice_rt`, `tasks`, `spawn`, cancelling, first error wins
- [ ] 5.3 Task capture rules (`E0310`)
- [ ] 5.4 `Lock`, `Atomic`, and the warning for possible self-containing locks
- [ ] 5.5 `par for`, with proof that writes are separate
- [ ] 5.6 `arena`, the `Memory` bound, the escape rule (`E0311`)
- [ ] 5.7 `Pool` and `Key`, including generation overflow
- [ ] 5.8 `Columns[T]` with the same field syntax as `List[T]`, and a clear error where a whole-element view is needed
- [ ] 5.9 Memory pairs for `E0308` to `E0311`
- [ ] 5.10 `ice_rt` concurrency tests under ThreadSanitizer and AddressSanitizer on Linux
- [ ] 5.11 Five sample programs of 300 lines or more, each beside a Rust version: JSON parser, graph search, LRU cache, parallel word count, particle simulation
- [ ] 5.12 Review D1 and D2 against those samples, and record the result in decisions.md
- [ ] 5.13 **Gate:** all samples in `examples/` build, run and pass their tests

## Phase 6: Release speed

- [ ] 6.1 `ice_llvm`: write `.ll`, find or explain how to install `clang` 23, `ice build --release`
- [ ] 6.2 All run tests agree on the interpreter, Cranelift and LLVM
- [ ] 6.3 LLVM facts from compiler.md section 7, each with a test that shows it in the output and one where it must be absent
- [ ] 6.4 Optimiser: copy and flag removal
- [ ] 6.5 Optimiser: check removal by ranges
- [ ] 6.6 Optimiser: check moving in loops, with tests that output order never changes
- [ ] 6.7 Optimiser: each-function inlining, counter removal, memory reuse
- [ ] 6.8 Internal build mode without checks, usable only by the benchmark runner
- [ ] 6.9 Debug information for both back ends, tested with a debugger script
- [ ] 6.10 Benchmark runner that follows all seven rules in quality.md
- [ ] 6.11 Core, layout and sharing suites, with Rust and C versions reviewed for fairness
- [ ] 6.12 `cargo mutants` on `ice_opt`, with no unexplained survivor
- [ ] 6.13 First full report in `docs/performance.md`, wins and losses
- [ ] 6.14 **Gate:** P2 and P4 are met, and P1 is within 1.10x of Rust

## Phase 7: Library and tools

- [ ] 7.1 Text: search, split, trim, replace, case, UTF-8 checks, number parsing and formatting
- [ ] 7.2 Collections: sort, stable sort, binary search, `Queue`, `Heap`, `OrderedMap`
- [ ] 7.3 Maths, bits, random numbers, durations, dates in UTC
- [ ] 7.4 Files, folders, paths, buffered reading and writing, processes, arguments
- [ ] 7.5 TCP, UDP, and an HTTP/1.1 client and server without TLS
- [ ] 7.6 JSON with `@derive(Json)`, CSV
- [ ] 7.7 SHA-256, with the published test vectors. No other cryptography in 1.0.
- [ ] 7.8 `ice_pack`: `ice.toml`, Git dependencies, version choice, `ice.lock` with hashes, `add`, `update`, `tree --unsafe`
- [ ] 7.9 Caching from compiler.md section 8, and the clean-equals-cached test
- [ ] 7.10 `ice bench`, `ice doc`, `ice explain` with a page for every error code
- [ ] 7.11 `ice_lsp`: errors, go to definition, hover, completion, rename, format
- [ ] 7.12 `ice test --coverage`, and a gate of 100% lines and branches for `std/`
- [ ] 7.13 TextMate grammar and a VS Code extension folder that installs from a local file
- [ ] 7.14 The Ice Guide in `docs/guide/`: 12 short chapters, every sample run in CI
- [ ] 7.15 **Gate:** a new project with one Git dependency goes from `ice new` to a passing `ice test` using only the guide

## Phase 8: Hardening

- [ ] 8.1 Generator of valid safe Ice programs
- [ ] 8.2 24 hours in total of differential fuzzing on three engines with sanitizers, and no open failure
- [ ] 8.3 Generator of nearly valid programs, to look for accepted unsafe ones
- [ ] 8.4 Written attack on every rule in memory.md by a reviewer that did not write the checker, saved in `docs/reviews/`
- [ ] 8.5 Review of every `unsafe` in `ice_rt` and `std/`, saved in `docs/reviews/`
- [ ] 8.6 Hostile input tests: huge files, deep nesting, bad UTF-8, odd paths, damaged cache and lock files
- [ ] 8.7 Compile suite, and P3 met
- [ ] 8.8 P1 met: no slower than Rust by geometric mean. If it still fails after the ten largest losses have been investigated, record each cause in `docs/performance.md`, change the claim in MASTER.md to the measured number, and continue.
- [ ] 8.9 Spec review: every "must" in the spec has a test that names its section
- [ ] 8.10 All docs match the program. Remove every "planned" and "design only".
- [ ] 8.11 **Gate:** P5 holds: no known accepted program breaks memory safety

## Phase 9: Release

- [ ] 9.1 Release workflow that builds Linux, macOS and Windows archives with SHA-256 sums, using only the built-in token
- [ ] 9.2 `install.sh` and `install.ps1` that check the sums, and uninstall steps
- [ ] 9.3 Builds are reproducible: two runs give the same hashes on Linux
- [ ] 9.4 Third-party licence list, generated and checked in CI
- [ ] 9.5 Stability promise in `docs/stability.md`: what 1.x may and may not change
- [ ] 9.6 Release candidate `v1.0.0-rc.1`, installed on a clean CI machine for each platform, running every example
- [ ] 9.7 README rewritten for users: install, first program, measured numbers, known limits
- [ ] 9.8 `check_all.py` passes and coverage is 100% on the release commit
- [ ] 9.9 **Gate:** `v1.0.0` tagged and published, installed from its public files, and all examples pass. Ice is ready to use.
