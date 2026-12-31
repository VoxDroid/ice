# Decisions

Each entry is settled. To change one, add a new entry that names the old one and gives new evidence. Codes like (E9) are in [evidence.md](evidence.md).

| ID | Decision | Why | Given up | Reopen if |
|---|---|---|---|---|
| D1 | Data is liquid (one owner, changeable) or frozen (shared, never changes). | One idea covers safety, sharing and optimisation. Pony and Verona show related ideas work (E19, E20). | Freely shared mutable objects | The phase 5 samples need `Lock` or `Pool` in most functions |
| D2 | References are never stored and `view T` is not a type. | Removes lifetime parameters and keeps checking local. Value semantics compiles to efficient code (E17). | Structs that hold slices | A phase 5 sample is over 30% longer than its Rust version because of this |
| D3 | `mut` and `take` are written at the call as well. | A reader sees what a call can do. Blood does the same (E24). | A few characters | Never |
| D4 | One atomic counter per frozen structure. | Cost does not grow with the structure. | Freeing part of a frozen structure early | P1 shows counter traffic is a bottleneck |
| D5 | Overflow and bounds checks are on in every build. | A wrong number is worse than a stop. Measured costs are small and shrinking (E6, E7, E8). | Up to a few percent | Never for safety. Improve the optimiser instead. |
| D6 | No undefined behaviour in safe code, for any reason. | Exploiting it gains very little (E5). | A few optimisations | Never |
| D7 | Column layout is a container, `Columns[T]`, with the syntax of `List[T]`. | Layout can matter more than any compiler pass (E9). | `Columns[T]` cannot hand out a whole element as one view | P2 fails |
| D8 | A panic ends the process, with no unwinding. | Smaller code, simpler safety rules, and checks can move. | Catching bugs inside a process. Servers need a supervisor. | A major user need appears after 1.0 |
| D9 | No effect system. Capabilities are ordinary parameters. | Same testing benefits with nothing new to learn or infer. | Proof that a function has no effects | After 1.0 |
| D10 | The compiler is written in Rust and stays so for 1.0. | Memory-safe, has Cranelift, toolchain already installed. | The prestige of self-hosting | After 1.0 |
| D11 | Cranelift for development builds, LLVM for release builds. | About ten times faster compiling against about 14% slower code (E14). | Two back ends to keep equal | One back end can do both jobs |
| D12 | Full signatures, no import circles, no user macros. | Each body can be checked alone, in parallel, and cached. Slow rebuilds drive people away from Rust (E13). | Some convenience | Never for signatures |
| D13 | LLVM is used by writing `.ll` text and running a pinned `clang`, major version 23 (E28). | No LLVM libraries to build or link. Simple to inspect. | Some compile time in release builds | Text output takes over 10% of release build time |
| D14 | The file extension is `.icy`. | `.ice` belongs to Slice and JSON on GitHub (E30). | The obvious extension | Never |
| D15 | The syntax uses familiar words and braces. | Izel already explores a new vocabulary (E21). Ice's new idea is freezing, so only that gets new words. | A striking look | Never |
| D16 | `Int` is signed 64-bit and is used for sizes. | Subtracting sizes is a common source of bugs with unsigned types. The bounds check is still one comparison. | Lists over 2^63 elements | Never |
| D17 | No async in 1.0. Tasks are threads from a pool. | Structured tasks cover parallel work. Async would double the size of the runtime. | Very large numbers of idle connections | First work after 1.0 |
| D18 | Packages come from Git URLs with hashes in `ice.lock`. There is no hosted registry. | Costs nothing to run. | Easy discovery | After 1.0 |
| D19 | Loops use each functions, not iterator objects. | An iterator over borrowed data would have to store a view (D2). | Long lazy chains such as `.map().filter()`. Write a loop. | Users ask for chains often |
| D20 | The grammar is LALR(1) with no conflicts, checked in CI. | Proof that no program parses two ways, and simpler tools. | `let ... else` became `let ... otherwise` | Never |
| D21 | Coverage must be 100% for lines, branches, regions and functions, with no exclusions. | Owner's requirement. | Time, and some defensive code | Owner only |
| D22 | Everything needed to build, test and release is free. | Owner's requirement. | Code signing certificates, hosted services, custom domains | Owner only |
| D23 | Freezing, sending and arena storage are compiler-derived bounds: `Freezable`, `Sendable`, `NoDrop`. Plain closures obey the view rules. | An independent attack on the first draft showed that ten rules were missing or too weak. See memory.md section 12. | A few more words in generic signatures | A mechanised proof shows a rule is not needed |
| D24 | User-written derive rules exist, as `const fn` that turn one item into source text. Changes D12, which allowed no user code generation. | Every rival has some form of it. A rule sees only the item it is on, so checking stays local and cacheable. | Rules cannot look up other types | Build time grows by over 10% in real projects |
| D25 | Tasks are lightweight, with their own small stacks, and blocking library calls let other tasks run. There is no `async` keyword. Replaces D17. | Large numbers of connections without two kinds of function. | Hand-written stack switching for each processor. Long C calls must be marked with `blocking`. | Task switching costs more than twice what Go's does, by our own benchmark |
| D26 | A changing closure is written `mut`, a one-time one has the type `once fn`, and stored closures cannot change what they hold. | Without this, a closure that starts itself again could change data it is viewing. Found while studying how Suave uses callbacks (E33). | Counters inside stored closures need `Atomic` | Never for safety |
| D27 | `static` exists, only for `Once`, `Lock`, `Atomic` and `Channel`, and only in packages that allow `unsafe`. | Windows keyboard and window hooks pass no user data to their callback, so state must be reachable without it (E33). | A little purity | Never |
| D28 | Encryption and TLS come from the operating system (Schannel, Apple's Security framework, OpenSSL on Linux). | Home-made cryptography is dangerous and would need a paid audit. Blood warns that its own is unaudited (E25). | Identical behaviour on every system | An audited implementation becomes available for free |
| D29 | 1.0 covers every row of [capabilities.md](capabilities.md). Suave is the last test, not the scope. | Owner's requirement. | A quick 1.0 | Owner only |
| D30 | Suave is recreated in `apps/suave/` under its own licence, GPL-3.0-only. Nothing from there may be copied into the MIT parts. | One repository keeps one set of gates and costs nothing. | A repository with one licence | Owner only |
| D31 | `fn` values are never `Sendable` or `Freezable`, `NoArena` is a bound, and `dyn` has such properties only if its trait demands them. | A second hostile review showed that anything which hides a type could smuggle pointers, files or arena values out. See memory.md section 12. | Sending plain functions through channels | A mechanised proof shows a rule is not needed |
