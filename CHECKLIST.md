# Build checklist

Do these in order. **When phase 12 is ticked, Ice 1.0 is finished and ready to use. Phase 13 is the final test: Suave rebuilt in Ice.** Rules for working through it are in [AGENTS.md](AGENTS.md).

**Each item has a task card** with what to read, which files to touch, what to do, what to test and which mistakes to expect. Run `python tools/next_task.py` to see the next one, or open [docs/tasks/](docs/tasks/README.md).

A box may be ticked only when the *definition of done* in [quality.md](docs/implementation/quality.md) holds, which includes 100% line, region, function and branch coverage and an accepted verdict from a fresh reviewer ([acceptance.md](docs/implementation/acceptance.md)). No item needs money, a paid service, an account beyond this repository, or the owner. "Gate" items close a phase: do not start the next phase before they pass.

## Phase 0: Foundation

- [x] 0.1 Design documents, decisions and evidence
- [x] 0.2 Grammar proven LALR(1), with every sample parsed (`tools/check_grammar.py`)
- [x] 0.3 Cargo workspace with `ice_cli`, `ice version` and `ice help`
- [x] 0.4 Coverage gate at 100% for lines, regions, functions and branches (`tools/check_coverage.py`)
- [x] 0.5 One command for all gates (`tools/check_all.py`), and CI that runs it
- [x] 0.6 Acceptance process: reviewer rules, verdict files, and `tools/check_reviews.py` with tests
- [x] 0.7 `tools/check_deps.py`: fails if a crate depends upward or on something not allowed in compiler.md section 1. Add it to `check_all.py`.
- [x] 0.8 `tools/check_docs.py`: fails on broken relative links, unknown evidence or decision IDs, and error codes that are not documented. Add it to `check_all.py`.
- [x] 0.9 Snapshot test runner for `tests/ui`, with an update flag
- [x] 0.10 **Gate:** `check_all.py` passes on a clean clone

## Phase 1: Syntax

- [x] 1.1 `ice_base`: file table, spans, line and column lookup, interned names
- [x] 1.2 `ice_base`: diagnostics with codes, labels, suggestions, plain, coloured and JSON output
- [x] 1.3 Lexer: every token, escapes, number limits, the newline rule, error tokens
- [x] 1.4 Parser: types, items and patterns
- [x] 1.5 Parser: statements and expressions, with the precedence in the grammar
- [x] 1.6 Agreement test: the parser and `grammar.lark` accept and reject the same programs, on all samples and 10,000 generated ones
- [x] 1.7 Text interpolation `${...}`
- [x] 1.8 Error recovery: a file with five separate mistakes reports five errors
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
- [ ] 3.16.1 Early safety fuzzing: generated ownership programs, safe and nearly safe, checked against the interpreter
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
- [ ] 5.12 Review D1 and D2 against those samples, and record the result in `docs/as-built.md`
- [ ] 5.12.1 The same fuzzing with everything from phases 4 and 5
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

## Phase 8: Full language and other systems

- [ ] 8.1 Type aliases, `std.ops` traits for arithmetic, `dyn` traits
- [ ] 8.2 `@requires` and `@ensures`
- [ ] 8.3 User-written derive rules and `ice expand`
- [ ] 8.4 `std.simd` on x86-64 and AArch64, with a plain version elsewhere
- [ ] 8.5 `static`, `Once`, `Channel`, `spawn_thread`, `try_with`
- [ ] 8.6 Lightweight tasks, with files, network and timers that let other tasks run
- [ ] 8.7 `race`, `timeout`, supervised tasks, and `ice test --schedules` for repeatable task order
- [ ] 8.8 `std.testing`: random inputs with shrinking, and state exploration
- [ ] 8.9 C interface: `@link`, `@layout(union)`, C function pointers, `extern "c" fn`, `embed`
- [ ] 8.10 `ice bind c`: Ice declarations from C headers
- [ ] 8.11 C libraries written in Ice, with a generated header
- [ ] 8.12 `ice bind windows`: functions, structures and constants from Windows metadata
- [ ] 8.13 COM: using interfaces and implementing them
- [ ] 8.14 WinRT: classes, events, collections and asynchronous calls
- [ ] 8.15 Program settings: no console, icon, manifest, small size, static C runtime
- [ ] 8.16 Python modules written in Ice, and JavaScript calls from WebAssembly
- [ ] 8.17 **Gate:** ten small programs, each using one system feature that Suave needs, pass on Windows 11

## Phase 9: Platforms and developer tools

- [ ] 9.1 WebAssembly for browsers and WASI
- [ ] 9.2 Windows on ARM64, static Linux programs, RISC-V Linux, and `--target` cross-building
- [ ] 9.3 Android and iOS libraries
- [ ] 9.4 Freestanding mode without an operating system
- [ ] 9.5 Link-time and profile-guided optimisation
- [ ] 9.6 `ice profile`, and native coverage for code the interpreter cannot run
- [ ] 9.7 `ice lint` and `ice fix`
- [ ] 9.8 `ice repl` and `ice run --watch`
- [ ] 9.9 Debugging from the editor
- [ ] 9.10 `ice audit` and a list of parts (SBOM) for each build
- [ ] 9.11 Project website with the guide and an online playground, on GitHub Pages
- [ ] 9.12 **Gate:** all run tests pass on every target that has a free way to run them

## Phase 10: Official packages

- [ ] 10.1 `log` and `args`
- [ ] 10.2 `regex` with guaranteed linear time
- [ ] 10.3 `encoding`: Base64, hex, URL, UUID, TOML, YAML, XML, MessagePack, CBOR
- [ ] 10.4 `timezone` with the IANA database
- [ ] 10.5 `numbers`: big integers, decimals, complex numbers, matrices
- [ ] 10.6 `compress`: gzip, ZIP, Zstandard
- [ ] 10.7 `tls` and encryption through the operating system
- [ ] 10.8 `web`: HTTPS, HTTP/2, WebSocket, routing
- [ ] 10.9 `sql`: SQLite and PostgreSQL
- [ ] 10.10 `media`: PNG, JPEG, WAV, sound input and output
- [ ] 10.11 `window`: windows, input, clipboard and screens on three systems
- [ ] 10.12 `draw`: shapes, text and images on the graphics card
- [ ] 10.13 `ui`: controls, layout, animation and accessibility
- [ ] 10.14 `gpu`: calculations on the graphics card
- [ ] 10.15 `terminal`: full-screen terminal programs
- [ ] 10.16 `service`: supervision, health and metrics for long-running programs
- [ ] 10.17 `windows`: ready-made bindings for common Windows areas
- [ ] 10.18 One program for each language family in capabilities.md, compared with its home language
- [ ] 10.19 **Gate:** every row of capabilities.md has a passing test, and no row is empty

## Phase 11: Hardening

- [ ] 11.1 Generator of valid safe Ice programs
- [ ] 11.2 24 hours in total of differential fuzzing on three engines with sanitizers, and no open failure
- [ ] 11.3 Generator of nearly valid programs, to look for accepted unsafe ones
- [ ] 11.4 Written attack on every rule in memory.md by a reviewer that did not write the checker, saved in `docs/reviews/`
- [ ] 11.5 Review of every `unsafe` in `ice_rt` and `std/`, saved in `docs/reviews/`
- [ ] 11.6 Hostile input tests: huge files, deep nesting, bad UTF-8, odd paths, damaged cache and lock files
- [ ] 11.7 Compile suite, and P3 met
- [ ] 11.8 P1 met: no slower than Rust by geometric mean. If it still fails after the ten largest losses have been investigated, record each cause in `docs/performance.md`, never claim more than the measured number, and continue.
- [ ] 11.9 Spec review: every "must" in the spec has a test that names its section
- [ ] 11.10 All docs match the program. Remove every "planned" and "design only".
- [ ] 11.11 **Gate:** P5 holds: no known accepted program breaks memory safety

## Phase 12: Release

- [ ] 12.1 Release workflow that builds Linux, macOS and Windows archives with SHA-256 sums, using only the built-in token
- [ ] 12.2 `install.sh` and `install.ps1` that check the sums, and uninstall steps
- [ ] 12.3 Builds are reproducible: two runs give the same hashes on Linux
- [ ] 12.4 Third-party licence list, generated and checked in CI
- [ ] 12.5 Stability promise in `docs/stability.md`: what 1.x may and may not change
- [ ] 12.6 Release candidate `v1.0.0-rc.1`, installed on a clean CI machine for each platform, running every example
- [ ] 12.7 README rewritten for users: install, first program, measured numbers, known limits
- [ ] 12.8 `check_all.py` passes and coverage is 100% on the release commit
- [ ] 12.9 **Gate:** `v1.0.0` tagged and published, installed from its public files, and all examples pass. Ice is ready to use.

## Phase 13: The final test, Suave in Ice

This phase starts only after 1.0 is published. It proves Ice on a real program: a complete desktop shell for Windows 11. It needs a Windows 11 computer with a screen.

- [ ] 13.1 Inventory: every feature, setting, file format, test and system call of Suave, in `apps/suave/PLAN.md`
- [ ] 13.2 Project, licence, settings files, and reading the original's own files
- [ ] 13.3 Pure logic of `src/base`, with all of its tests
- [ ] 13.4 Windows, message loop, one running copy, and the guard process
- [ ] 13.5 Drawing: Direct2D, text, compositor, and painting only what changed
- [ ] 13.6 Shapes, glass, themes and movement
- [ ] 13.7 Bar with clock, battery, network, sound and load
- [ ] 13.8 Keys and hooks, search, start and shortcuts
- [ ] 13.9 Dock, window list, switcher and notification area
- [ ] 13.10 Desktops, overview and tiling
- [ ] 13.11 Quick settings, notifications and radios
- [ ] 13.12 Media control, sound capture and visualizers
- [ ] 13.13 Planner, calendar, weather, clipboard and the remaining panels
- [ ] 13.14 Install, uninstall, recovery and updates
- [ ] 13.15 The tour, with pictures compared to the original
- [ ] 13.16 Size, memory, processor use and picture time beside the original
- [ ] 13.17 Every problem found in Ice itself is fixed and released as 1.x
- [ ] 13.18 **Gate:** every row of `PLAN.md` works, and the original's behaviour is matched or each difference is explained
