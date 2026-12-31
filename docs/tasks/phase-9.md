# Phase 9: Platforms and developer tools

### 9.1
**Read** the WebAssembly specification, LLVM's WebAssembly notes, WASI preview documentation. **Files** `ice_llvm`, `ice_rt/src/wasm/`, `ice_driver`. **Do** `wasm32` output with 64-bit `Int` and 32-bit pointers, `@js` imports and exports, a small JavaScript file that loads it. WASI for programs.
**Test** Run tests in `wasmtime` and in a headless browser. Size of a small module beside Rust and Blood. **Traps** Layouts in reference.md assume 64-bit pointers: add a second column. Tasks run on one thread there.

### 9.2
**Read** reference.md section 4, the Rust list of targets for tool versions. **Files** `ice_driver/src/targets.rs`, CI. **Do** One table of targets with everything that differs. Building the runtime for each. `E0608` for what a target cannot do.
**Test** Linux programs in a container without a C library. RISC-V under QEMU. Windows ARM64 on a free runner, if one is offered at that time. **Traps** Say honestly in the table which targets are tested and which are only built.

### 9.3
**Read** the Android NDK guide, Apple's documentation on static libraries. **Files** `ice_driver/src/targets.rs`, `examples/mobile/`. **Do** Libraries for `aarch64` Android and iOS, plus the simulators, with small host apps in Kotlin and Swift.
**Test** Run tests in the Android emulator and the iOS simulator in CI. **Traps** Running on a real iPhone and publishing need an Apple account, so they are not part of this item.

### 9.4
**Read** language.md section 9, decisions.md D22. **Files** `ice_rt/src/bare/`, `examples/bare/`. **Do** `target = "none"`: no `System`, no threads. The program gives an allocator and a panic function. A list of which `std` parts work.
**Test** A program under QEMU for ARM Cortex-M and for x86-64, output over the serial port. **Traps** 32-bit processors: `Int` stays 64-bit, pointers do not.

### 9.5
**Read** the clang user manual on LTO and PGO. **Files** `ice_driver`. **Do** `--lto` and `--profile-use FILE`, plus collecting a profile. **Test** Same results in all run tests, and the core suite with and without. **Traps** A profile from other code must give a warning, not a crash.

### 9.6
**Read** quality.md section 1, LLVM source-based coverage. **Files** `ice_driver/src/{profile,coverage}.rs`. **Do** Time by function and line, allocations, and what is still allocated at the end. `ice test --coverage --native` for code that calls the system, joined with the interpreter's numbers.
**Test** A program with a known slow function and a known leak. Both kinds of coverage agree on plain code. **Traps** Sampling rights differ: where the system does not allow it, explain how.

### 9.7
**Read** decisions.md, no-guessing.md. **Files** `crates/ice_lint/`. **Do** 30 checks with codes from `W0100`, each with a reason and an example. `ice fix` applies only changes that keep the meaning.
**Test** Each check fires, stays silent on a similar correct program, and its fix compiles and behaves the same. **Traps** One false alarm in `std/` or `examples/` means the check is not ready. Add the crate to compiler.md section 1.

### 9.8
**Read** reference.md section 8. **Files** `crates/ice_cli/src/repl.rs`, `ice_driver/src/watch.rs`. **Do** An interactive session on the interpreter that keeps variables and shows types. Watching files and restarting.
**Test** Recorded sessions with several-line input, errors and Ctrl+C. Ten quick saves cause one restart. **Traps** Editors save in different ways: replace, rename, write in place.

### 9.9
**Read** the Debug Adapter Protocol, 6.9. **Files** `editors/vscode/`, `editors/lldb/`. **Do** Start debugging from the editor with LLDB, and readable views of `Str`, `List`, `Map`, `Option` and `ice`.
**Test** A script stops at a line, steps and reads each type, on Linux and macOS. On Windows, record what works. **Traps** Variables that the optimiser removed must say so, not show nonsense.

### 9.10
**Read** the CycloneDX specification, the OSV format. **Files** `ice_pack/src/{audit,sbom}.rs`. **Do** Compare `ice.lock` with a public advisory file in the Ice repository, which can be downloaded and used offline. Write the list of parts for a build.
**Test** A planted advisory, version ranges at their edges, no network. **Traps** "No problems found" must also say how old the data is.

### 9.11
**Read** MASTER.md section 3, the GitHub Pages documentation. **Files** `site/`, `.github/workflows/site.yml`. **Do** Start page, guide, library reference, error pages, performance report, and a playground that runs the interpreter in the browser. Plain HTML and CSS, colours from section 3.
**Test** Works at phone width, by keyboard and in dark mode. Links are checked. The playground stops an endless program. **Traps** No visitor tracking and nothing loaded from other sites. Pages are free only while the repository is public.

### 9.12
**Read** acceptance.md. **Files** `docs/targets.md`, `docs/reviews/9.12.toml`. **Do** A table of every target: built, tested, how, and by which CI job. **Test** The auditor checks each entry against a CI log. **Traps** "Built" is not "tested".
