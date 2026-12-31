# Phase 6: Release speed

### 6.1
**Read** decisions.md D13, compiler.md section 7. **Files** `crates/ice_llvm/src/{lib,types,write}.rs`, `ice_driver/src/clang.rs`.
**Do** Core IR to LLVM text for everything so far. Find `clang` through `ICE_CLANG`, then `clang-23`, then `clang`, and check the major version. If missing, `E0704` with the install steps for this system. Compile with `-O3` and the CPU baseline from compiler.md.
**Test** Wrong version, missing program, compile error. Read the text back with `clang`. **Traps** LLVM text changes between major versions: use the LangRef of version 23. Float constants need exact hexadecimal form.

### 6.2
**Read** quality.md section 2. **Files** `crates/ice_driver/tests/run.rs`, CI.
**Do** Add LLVM to the engine list. CI installs clang 23 from the official packages.
**Test** All run tests on three engines. **Traps** A difference is a bug in one of them. The interpreter is right unless the spec says otherwise.

### 6.3
**Read** compiler.md section 7, and the LangRef entry for every attribute used. **Files** `ice_llvm/src/facts.rs`, `tests/llvm/`, `docs/implementation/llvm-facts.md`.
**Do** Emit the table. For each fact, write in `llvm-facts.md`: the exact LangRef sentence, the Ice rule that guarantees it, and the case where it must not be used.
**Test** Two files for each fact: present, and absent. **Traps** The most dangerous item in the project. A cell, raw pointer, closure or `dyn` inside a type cancels most facts. If the reason needs more than three sentences, leave the fact out.

### 6.4
**Read** compiler.md section 6, step 1. **Files** `crates/ice_opt/src/{lib,moves}.rs`.
**Do** Copy and flag removal, in all builds. **Test** Core IR before and after, and the validator after each. The drop log is unchanged. **Traps** Never change the order of drops that a program can observe.

### 6.5
**Read** compiler.md section 6, step 2. **Files** `ice_opt/src/ranges.rs`.
**Do** Ranges for integers from constants, conditions and loops, including `i < xs.len()`. Remove index and overflow checks that can never fail.
**Test** Loop over a list needs zero checks. Changing the list in the loop keeps them. Limits at `MIN` and `MAX`. Random programs with and without the pass give the same result. **Traps** The length of a list is a fact only while nothing can change it.

### 6.6
**Read** decisions.md D8, language.md section 8. **Files** `ice_opt/src/hoist.rs`.
**Do** Move checks in front of a loop if its body has no outside effect.
**Test** Output before a failing index still appears. A loop that never ends or runs zero times must not panic. **Traps** A check may move only if it would certainly be reached. If a loop can leave early, it is not certain.

### 6.7
**Read** compiler.md section 6, steps 4 to 6. **Files** `ice_opt/src/{inline,counters,reuse}.rs`.
**Do** Three separate passes, one commit each. **Test** Before and after for each. `for x in list` becomes a plain loop. **Traps** Keep the source places of checks after inlining, or panics name the wrong line.

### 6.8
**Read** MASTER.md, P4. **Files** `ice_driver`, `ice_cli`.
**Do** An environment variable that only a compiler built with the Cargo feature `measure` understands. **Test** A normal build ignores it. **Traps** It must be impossible to turn checks off in a released compiler.

### 6.9
**Read** the LLVM source-level debugging page, the DWARF support of the pinned Cranelift. **Files** `ice_llvm/src/debug.rs`, `ice_clif/src/debug.rs`, `tests/debug/`.
**Do** Lines for all functions, and local variables where possible. **Test** A script sets a breakpoint, stops at the right line and prints an `Int`, on Linux. **Traps** Use paths relative to the project, for reproducible builds. Windows uses another format: record what does not work.

### 6.10
**Read** quality.md section 3, evidence.md E10, E22, E23. **Files** `bench/runner/`, a workspace crate.
**Do** Build all versions, check checksums, run in alternating order, vary the environment size, calculate median and interval by bootstrap, write JSON with raw times, versions, flags and CPU, and make the report from it.
**Test** The statistics on fixed numbers. Two copies of one program give "no difference" in at least 95 of 100 tries. A 10% slower one is found. **Traps** Measure run time inside the program for short work, so process start does not count.

### 6.11
**Read** quality.md section 3. **Files** `bench/{core,layout,sharing}/`.
**Do** All programs in the table, each in Ice, Rust and C, with a short note on sources and licence. **Test** Checksums for three input sizes. A fresh reviewer tries to make each Rust and C version faster, and those improvements are kept. **Traps** Copy no code without a licence. Use the same algorithm everywhere.

### 6.12
**Read** as 3.16, for `ice_opt`. **Files** `tests/mutants.md`. **Do** Every mutant caught or explained. **Test** Save the summary line. **Traps** A mutant that only makes code slower survives: add a before-and-after test.

### 6.13
**Read** quality.md section 3, rule 7. **Files** `docs/performance.md`, `bench/results/`.
**Do** Run on a quiet machine, plugged in, and make the report with the tool. Write a cause for each result that is over 10% slower than Rust. **Test** Making the report again from the stored data gives the same file. **Traps** Do not edit numbers by hand. Do not leave out a benchmark.

### 6.14
**Read** MASTER.md section 2. **Files** `docs/reviews/6.14.toml`.
**Do** Compare the report with P1, P2 and P4. If one fails, take the largest loss, find its cause with a profiler, fix it and measure again.
**Test** The auditor runs the benchmarks again. **Traps** If a target cannot be reached after the ten largest losses were studied, write that in `docs/performance.md` and `docs/decisions.md` with the numbers. Only then may the gate pass with the measured value.
