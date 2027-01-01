# Phase 8: Full language and other systems

### 8.1
**Read** language.md sections 7 and 12, std.md (`std.ops`). **Files** `ice_types/src/{alias,ops,dynamic}.rs`, `std/ops.icy`, `ice_core/src/lower/dynamic.rs`.
**Do** Aliases with parameters. Arithmetic operators through traits. `dyn Trait` as a parameter and in `Box`: 16 bytes, data pointer and table pointer. The table holds drop, size, alignment, then methods in declared order. Add it to reference.md section 4.
**Test** An arena value turned into `Box[dyn T]` (`E0311`), alias circles, an operator on a type without the trait, each trait that cannot be `dyn` and why, drop through `Box[dyn T]`, `dyn` across packages. **Traps** An alias shows the real type in errors. `Sendable` and `Freezable` are unknown behind `dyn`, so they are false unless the trait requires them.

### 8.2
**Read** language.md section 10 (contracts). **Files** `ice_types/src/contracts.rs`, `ice_core/src/lower/functions.rs`.
**Do** Check `@requires` at entry and `@ensures` before each return, where `result` is the value. Failing panics with the condition's text. A condition may call only `const fn`.
**Test** Each kind of exit, `T ! E` (checked only on success), generic functions, builds with and without `--contracts`. **Traps** The optimiser must not assume an unchecked contract. That would be undefined behaviour.

### 8.3
**Read** language.md section 7 (derive rules), decisions.md D24. **Files** `ice_types/src/rules.rs`, `std/compiler/item.icy`, `ice_cli`.
**Do** `ItemInfo`, running the rule in the interpreter, parsing the result as `impl` items, caching by the hash of rule and item, `ice expand`, `E0504` with the made code in the message.
**Test** Rewrite `Show` as a rule and compare it with the built-in one. Endless rule, wrong code, a rule that adds something other than an `impl`, generic items. **Traps** Errors must point at the `@derive` line and show the made code. Results may not depend on order or time.

### 8.4
**Read** std.md (`std.simd`), LangRef on vector types, Cranelift docs on vector types. **Files** `std/simd/`, `ice_core`, both back ends.
**Do** `Simd[T, N]` as a built-in type with alignment equal to its size up to 64. Split into pieces where the processor is narrower.
**Test** Every operation, type and `N` compared with a plain loop, including `NaN`, overflow and unaligned slices. **Traps** Integer vector `+` still panics on overflow. `sum` goes from the first to the last, as std.md says.

### 8.5
**Read** memory.md section 7, std.md (`std.sync`), reference.md `E0607`. **Files** `ice_types/src/statics.rs`, `std/sync/`, `ice_rt/src/{channel,thread}.rs`.
**Do** Everything in the item. A `static` starts from a constant, so no code runs before `main`.
**Test** `Channel` with sizes 0, 1 and 100, many senders and receivers, closing at every moment, dropping with values inside. `try_with` inside `with`. A `static` in a package without `unsafe`. **Traps** `send` on a closed channel gives `false` and drops the value. Size 0 means both sides meet.

### 8.6
**Read** decisions.md D25, memory.md section 7. The processor calling conventions: System V AMD64, Windows x64, AAPCS64. **Files** `ice_rt/src/{switch,scheduler}.rs`, `ice_rt/src/poll/{linux,macos,windows}.rs`.
**Do** Small stacks: 256 KiB of address space with a guard page, memory used only when touched. Switching in assembly for each convention. Waiting through epoll, kqueue and I/O completion ports. Files on a small thread pool. `blocking`. Task code that needs more stack panics cleanly.
**Test** 100,000 waiting tasks, with memory measured. Tasks that never wait beside ones that do. Timers in order. Stack overflow in a task. The benchmark against Go for D25. **Traps** Saving too few registers breaks code rarely and strangely: list them from the official document. Windows also keeps stack limits in the thread block. The sanitizers must be told about each switch.

### 8.7
**Read** std.md (`std.sync`), quality.md. **Files** `std/sync/groups.icy`, `ice_rt/src/scheduler.rs`, `ice_driver/src/test_runner.rs`.
**Do** `cancelled()`. `race` keeps the first success, cancels the others and waits for them. `timeout`. Restarting a failed task with growing pauses. In `--schedules N`, one thread chooses the next task from a seed, time jumps instead of passing, and a failure prints its seed.
**Test** A planted race that a normal run rarely shows is found within 1,000 schedules and repeats with its seed. **Traps** Cancelling is only noticed when a task waits. Write that in the docs.

### 8.8
**Read** std.md (`std.testing`). **Files** `std/testing/`. **Do** Random inputs recorded as a list of numbers, shrinking by making that list simpler, saved failures in `tests/failures/`. State exploration breadth first with a limit.
**Test** Known wrong functions shrink to the smallest example. Exploration finds the shortest path. **Traps** `find nothing` and `ran nothing` look the same: report the number of cases.

### 8.9
**Read** language.md section 10, memory.md section 9. **Files** `ice_types/src/foreign.rs`, both back ends, `ice_driver/src/link.rs`.
**Do** Everything in the item. Structures passed by value follow the C rules of each system. A panic in a callback ends the process and never runs through C code.
**Test** A C test library, built by CI, with every size from 1 to 64 bytes, mixed floats and integers, callbacks with user data, and unions. **Traps** The rules for structures by value differ on all three systems. Compare with what `clang` makes, not with memory. Variable arguments (`printf`) need special handling on Apple ARM.

### 8.10
**Read** the clang manual on dumping the syntax tree as JSON. **Files** `ice_driver/src/bind_c/`. **Do** Run `clang` on the header, read its JSON, and write Ice for functions, structures, enums, simple macros and function pointer types. What cannot be translated becomes a comment with the reason.
**Test** Headers of SQLite and zlib (note the licences). Sizes and offsets compared with a small C program. **Traps** Types depend on the system, so the output says which one it is for. Bit fields are not supported: skip the structure with a reason.

### 8.11
**Read** reference.md section 7 (`build.kind`). **Files** `ice_driver/src/header.rs`, `ice_rt`. **Do** Static and shared libraries, a C header, and start and stop functions for the runtime.
**Test** A C program that calls Ice from two threads, and starts and stops twice. **Traps** Only `extern "c"` functions are visible from outside. Memory made in Ice must be freed in Ice.

### 8.12
**Read** ECMA-335 part II on metadata, evidence.md E35, the package licences. **Files** `ice_driver/src/bind_windows/`. **Do** Download the pinned package once, check its hash, read the tables, and write Ice for the requested names and everything they need, with the right DLL.
**Test** Compare 200 structure sizes and 50 constants with a C program. `MessageBeep`, `CreateFileW`, a nested structure, a union. **Traps** Metadata describes some types differently by processor. Text is UTF-16, so `packages/windows` has a `WideStr` (a delegated area, see hard-wall.md). Success and failure rules differ by function: metadata names them.

### 8.13
**Read** Microsoft Learn on COM: reference counting rules, threading, `IUnknown`. **Files** `packages/windows/com.icy`, `ice_types/src/com.rs`, `bind_windows`. **Do** `Com[I]` owns one count: dropping releases, `share` adds, `cast[J]` asks. Bindings make methods with results as `T ! ComError`. `@com_class(I, J)` on a structure makes an object that Windows can call.
**Test** An Ice object used from C, all counts back to zero, several interfaces on one object, calls after the last release (must be impossible). The five kinds of class Suave implements (`#[implement]` in its source). **Traps** `Com[I]` is not `Sendable` unless the interface is documented as free-threaded. Windows can call a method again while it runs, so methods get a read-only `self`, and state lives in `Lock` with `try_with`.

### 8.14
**Read** Microsoft Learn on the Windows Runtime type system and interface identifiers. **Files** `packages/windows/winrt.icy`, `bind_windows`. **Do** Text handles, factories, properties, events with a handler that ends when it is dropped, collections, waiting for asynchronous work inside a task.
**Test** Read the network state, subscribe and unsubscribe an event, a collection from Ice, failure of asynchronous work. **Traps** Identifiers of generic interfaces are calculated, by a rule in the documentation: check against ten known ones. Each thread must enter an apartment first.

### 8.15
**Read** reference.md section 7 (`[build]`, `[windows]`). **Files** `ice_driver/src/{resources,link}.rs`. **Do** Write the resource object for icon, version and manifest directly. Subsystem, static C runtime, `size = true` (optimise for size, drop unused code and symbols).
**Test** Read the resources back. A program without a console. A hello program: record its size in `docs/performance.md` beside Rust and C with similar settings. **Traps** Without a console, output has nowhere to go: writing must not fail.

### 8.16
**Read** the Python stable ABI documentation, the WebAssembly JavaScript interface. **Files** `packages/python/`, `ice_driver/src/python.rs`. **Do** `@python` on functions makes a module for the stable ABI, with number, text, list and error conversion. The JavaScript part gets its shape here and is finished in 9.1.
**Test** `import` on three systems, wrong argument types, a panic (ends Python: say so), a NumPy array without copying if NumPy is present. **Traps** Release Python's lock during long work, and never touch Python objects without it.

### 8.17
**Read** evidence.md E33, Suave's `src/os/`. **Files** `examples/windows/`, `docs/reviews/8.17.toml`. **Do** Ten programs: a window with its message loop, a keyboard hook, window events, a Direct2D and DirectWrite picture, a compositor visual, sound capture, a media session, a drop target, the registry, a download through WinHTTP.
**Test** Each has an automatic check that runs on Windows 11. **Traps** CI uses Windows Server, where some of these do not exist. List which ones ran only locally. A keyboard hook must be removed even when the program panics.
