# Phase 2: First program

### 2.1
**Read** language.md section 1. **Files** `crates/ice_types/src/{lib,items,modules}.rs`.
**Do** Map files to module names, build the item table, resolve `use`, check `pub`, and find import circles. A module, a definition and an always-available name are found in the order of language.md section 1. Report `E0201` to `E0204` and `E0218`. Suggest the closest name when at most two letters differ.
**Test** Every form of `use`, private item, double definition, circle of two and of five modules, a name that hides an always-available one. **Traps** Report a circle once, with its full path, always starting from the smallest module name.

### 2.2
**Read** language.md sections 2.2, 3 and 12. **Files** `crates/ice_types/src/{types,literals}.rs`.
**Do** An interned type table where equal types have equal indexes. `Int` and `I64` are one type. Check literal limits (`E0207`).
**Test** Smallest and largest value of every number type, one past each, `-128i8`, `--128i8`, `0xFFu8`, floats that round to infinity. **Traps** `-128i8` is one value, but `-(128i8)` is an error.

### 2.3
**Read** language.md section 5. **Files** `crates/ice_types/src/{signatures,bodies}.rs`.
**Do** Check signatures first, for all modules, then bodies in parallel. Positional arguments come before named ones, `self` stands first, attributes are known and in the right place, and `pub` stands where it may (all `E0112`). Defaults are literals only until 2.15 adds constants. `E0208` says which argument is wrong and why.
**Test** Missing, extra, unknown, double and reordered named arguments, hiding a name, recursion, calling something that is not a function. **Traps** A body must never affect another body's result. Test that the order of functions does not matter.

### 2.4
**Read** compiler.md section 2, language.md section 3. **Files** `crates/ice_types/src/infer.rs`.
**Do** Bidirectional inference with type variables that live only inside one body. Number literals start open and become `Int` or `F64` at the end. Report `E0205` at the smallest expression, with a label that says where the expected type came from. `E0206` if a type stays unknown.
**Test** Both directions, literals fixed by later use, a mismatch in each branch of `if`, `Never` in one branch. **Traps** Never guess a type after an error. Use the error type, which fits everything silently.

### 2.5
**Read** language.md sections 6 and 12. **Files** `crates/ice_types/src/flow.rs`, `bodies.rs`.
**Do** The table of accepted types in language.md section 6. `W0001` for unused names, functions and values. `E0112` for a range that is not after `in` or in `[ ]`. Types of `if`, loops and jumps from the table in section 12. `E0213` for conditions, `E0216` for `break` outside a loop, `E0217` for a path without a value, `W0002` for dead code.
**Test** `if` with and without `else`, `loop` with two `break` values, code after `return`, a range with equal ends, a range that runs backwards (no steps). **Traps** `for i in a..=MAX` must end and must not overflow.

### 2.6
**Read** compiler.md section 4. **Files** `crates/ice_core/src/{ir,build,print,parse}.rs`, `docs/implementation/core-ir.md`.
**Do** Write `core-ir.md` first: every instruction with its fields, types and text form. Then the data types, a builder, a printer and a parser.
**Test** Print, parse, print gives the same text for every instruction. **Traps** This text form is a test format. Change it only together with `core-ir.md`.

### 2.7
**Read** `core-ir.md`. **Files** `crates/ice_core/src/validate.rs`, `tests/core/invalid/`.
**Do** Check the rules in compiler.md section 4: types, one ending for each block, assigned before use, one move or drop on each path. Number the rules in `core-ir.md`.
**Test** One failing file for every rule and one passing file near it. **Traps** The validator must report, not panic, on any IR that parses.

### 2.8
**Read** compiler.md section 4, language.md section 6 (operators), memory.md section 3 (order). **Files** `crates/ice_core/src/lower/`, `crates/ice_core/src/layout.rs` (numbers and tuples, extended in 3.1).
**Do** Turn typed bodies into Core IR. Every check is its own instruction with a source place. `and` and `or` become branches.
**Test** A Core IR snapshot for each kind of expression and statement. The validator runs on every result. **Traps** Work out operands exactly once and in order. For `a[f()] = g()`, `g` runs first.

### 2.9
**Read** compiler.md section 4, memory.md. **Files** `crates/ice_core/src/interpret/`.
**Do** An interpreter with simulated memory: each allocation has an identity, size, alignment, and a state for each byte. It stops with a precise report on any access that is out of bounds, freed, not initialised or misaligned. It counts leaks and how often each block ran.
**Test** Every instruction, every panic text from reference.md section 3, and Core IR files that commit each kind of invalid access. **Traps** This defines correct behaviour, so make it simple rather than fast. Use explicit stacks, not Rust recursion, for calls in the program.

### 2.10
**Read** reference.md sections 3 and 5, quality.md section 1. **Files** `crates/ice_rt/src/`.
**Do** Start, exit, panic and write. Static library with a C interface. Output is buffered, flushed at exit and before a panic message. `SAFETY` comment on every `unsafe` block. Allow `unsafe_code` for this crate only.
**Test** Direct Rust tests of each function, and child processes for exit codes. Output to a closed pipe. **Traps** Exit normally so that coverage data is saved. On Linux and macOS, a closed pipe must give an error, not kill the process silently.

### 2.11
**Read** the docs of the Cranelift version in `Cargo.lock`, reference.md section 4. **Files** `crates/ice_clif/src/`.
**Do** Translate every Core IR instruction of this phase. Checked arithmetic branches to a cold block that calls `ice_rt_panic`. Turn on the Cranelift verifier in tests. Stack overflow: turn on stack checks (see the pinned version's settings) and let `ice_rt` catch the signal or exception and print the message.
**Test** The run tests on this machine, and for the other processor type at least that code is produced and verified. **Traps** Read the function list for overflow arithmetic in the pinned version, since the names changed over time. Use the system's calling convention, which on Windows differs.

### 2.12
**Read** compiler.md section 7. **Files** `crates/ice_driver/src/link.rs`.
**Do** Write the object file, find a linker, call it with a list of arguments, and turn failure into `E0703` or `E0705`. The runtime library is found next to the `ice` program, or in `target/` during development. Running commands goes through a trait, so that tests can fake it.
**Test** Faked: linker missing, linker fails, odd paths. Real: one program on each system in CI. **Traps** Paths with spaces. Long paths and argument lists on Windows need a response file. Keep the linker's own message.

### 2.13
**Read** reference.md sections 7 and 8. **Files** `ice_cli`, `ice_driver`.
**Do** `new`, `build` and `run` as in the table, with `E0604` for a bad `ice.toml`, `E0702` for what cannot be written, and `E0706` without `main`. `run` passes arguments, input, output and the exit code through unchanged. Ctrl+C ends both programs. `ice new` writes the text in reference.md section 9.
**Test** `ice new` then `ice run` in a temporary folder, existing folder, bad name, exit code 101. Reading input and other exit codes are tested in 4.12. **Traps** `ice run` prints nothing of its own to the normal output.

### 2.14
**Read** language.md section 11, reference.md section 8. **Files** `crates/ice_driver/src/test_runner.rs`, `ice_types`.
**Do** Collect `test` blocks and run each in its own process, in parallel, with a 60-second limit. `assert(a == b)` shows both sides for numbers, `Bool` and `Char`. Other types follow in 4.9, when `Show` exists.
The output is in reference.md section 8.
**Test** Pass, fail, panic, time limit, filter, no tests, two tests with one name (`E0203`). **Traps** Print results in source order. Exit code 1 if any fail.

### 2.15
**Read** language.md section 5. **Files** `crates/ice_core/src/constant.rs`, `ice_types`, `ice_driver` (which connects them through `ConstantSource`).
**Do** Run `const` values and `const fn` with the interpreter from 2.9. Step limit 10,000,000. `E0501` to `E0503`. A circle of constants is an error.
**Test** Overflow, endless loop, capability use, constants that depend on each other across modules. **Traps** Results must not depend on the machine that compiles.

### 2.16
**Read** quality.md section 2. **Files** `crates/ice_driver/tests/run.rs`, `tests/run/`.
**Do** Run each program on every available engine and compare output, exit code and error output with the `.stdout`, `.stderr` and `.exit` files. Take engines from a list so that LLVM can be added in 6.2.
**Test** The runner reports a planted difference between engines. **Traps** Programs print with `test_print`, see reference.md section 9. `.stdin` files are added in 4.12.

### 2.17
**Read** acceptance.md. **Files** `tests/run/`, `docs/reviews/2.17.toml`.
**Do** Reach 100 run tests. At least 10 each for arithmetic, limits, panics, loops, functions, constants, floats and characters. **Test** All agree on both engines. **Traps** 100 variations of one program do not count. The auditor checks the spread.
