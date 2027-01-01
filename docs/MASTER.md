# Ice: master document

Version 0.1, 2026-12-31. Status: **design only, no compiler exists yet**.

This is the whole project in one file: what Ice is, why it should exist, how it works and how to build it. The other files go deeper on one part each. Codes like (E9) point to a source in [evidence.md](evidence.md). Codes like D4 point to a decision in [decisions.md](decisions.md).

| To | Read |
|---|---|
| Build Ice (AI agents start here) | [AGENTS.md](../AGENTS.md), then [CHECKLIST.md](../CHECKLIST.md) |
| Know what to do next | `python tools/next_task.py`, or [tasks/](tasks/README.md) |
| Know what agents may not decide | [implementation/hard-wall.md](implementation/hard-wall.md) |
| Avoid guessing | [implementation/no-guessing.md](implementation/no-guessing.md), [implementation/reference.md](implementation/reference.md) |
| Look up a library name | [spec/std.md](spec/std.md) |
| See what Ice must be able to do | [capabilities.md](capabilities.md) |
| Learn the language | [spec/language.md](spec/language.md), [spec/grammar.lark](spec/grammar.lark) |
| Understand memory safety | [spec/memory.md](spec/memory.md) |
| Write the compiler | [implementation/compiler.md](implementation/compiler.md) |
| Test and measure it | [implementation/quality.md](implementation/quality.md) |
| Decide what gets accepted | [implementation/acceptance.md](implementation/acceptance.md) |

## 1. The idea

> **Liquid while you build it. Frozen when you share it.**

Every value in Ice starts **liquid**: it has one owner, who can change it in place. When it is finished you `freeze` it, and from then on it is **ice**: nobody can change it, so any number of threads can read it without locks or copies.

```ice-part
let index: ice Index = freeze build(text)   // was liquid, now frozen
let shared = index.share()                  // cheap handle, same data, any thread
```

That one distinction does three jobs:

1. **Safety.** Bugs from shared mutable memory need sharing and mutation at the same time. In safe Ice a value has one or the other, never both.
2. **Speed.** The compiler knows that liquid data has no other names and that frozen data never changes. These are the facts an optimiser usually has to guess.
3. **Simplicity.** There are no lifetime parameters, no garbage collector and no reference types to store.

## 2. What "better and faster than everything" can honestly mean

The goal is to beat Izel, Blood, Rust and every other language. This section turns it into something that can be tested, because a design cannot prove it.

**No language can be fastest at everything.** Ice's release builds will use LLVM, as Rust, Clang, Izel and Blood do. When two languages give LLVM the same loop, they get the same machine code. In the Benchmarks Game, C and Rust trade wins depending on the program (E11). So a promise to beat C or Rust on every program would be false.

**Ice can win where a language's design decides the outcome:**

| Where | Why Ice can win | Evidence |
|---|---|---|
| Data layout | Changing `List[T]` to `Columns[T]` changes the memory layout without rewriting the loop. | Layout alone gave 6x to 60x in a best-case loop (E9). |
| Safety checks | A failed check ends the program, so the optimiser may move and merge checks freely. | Overflow checks cost Rust 3.5% (E7). Bounds checks cost Google 0.30% (E6). |
| Aliasing facts | Every `mut` argument is known to have no other name. | LLVM can use this through `noalias` (E12). |
| Sharing between threads | One counter for a whole frozen structure, not one per node. | Design argument. Must be measured. |
| Rebuild time | Bodies are checked separately, and development builds skip LLVM. | 55% of surveyed Rust users wait over ten seconds (E13). Cranelift compiles about ten times faster than LLVM (E14). |

Rust can reach most of the same machine code by hand. Ice's claim is that the fast version should be the ordinary one.

### Targets

These are **goals, not results**. Each has a gate in the checklist. [quality.md](implementation/quality.md) says how each is measured.

| ID | Target for 1.0 | Compared with |
|---|---|---|
| P1 | Geometric mean run time no slower than Rust's on the core suite | Rust, same LLVM optimisation level, same CPU target, overflow checks on in both |
| P2 | At least 1.5x faster than row layout on the layout suite, with the hand-written Rust column version also reported | Idiomatic Rust, and hand-tuned Rust |
| P3 | One-line change in a 100,000-line project: checked in under 100 ms, rebuilt and linked in under 1 s | Itself, and Rust on an equivalent project |
| P4 | Overflow and bounds checks cost at most 2% geometric mean | Ice with checks removed (an internal test build) |
| P5 | Zero known programs that pass the ownership checker and break memory safety | Itself |

**If a target fails, the docs say so with the number.** Nobody may write "fastest" anywhere in this repository unless a current benchmark report supports that exact sentence.

## 3. Identity

| | |
|---|---|
| Name | Ice |
| Tagline | Liquid while you build it. Frozen when you share it. |
| One sentence | Ice is a memory-safe systems language where data is changeable while it has one owner and shareable once frozen. |
| Files | `.icy`, because `.ice` already belongs to two other languages on GitHub (E30) |
| Command | `ice` |
| Project file | `ice.toml` and `ice.lock` |
| Rust crates | `ice_*` inside the repository, never published (the name `ice` is taken, E31) |
| Core words | `freeze`, `thaw`, `ice` |
| Voice | Calm, exact, plain. Numbers with their conditions. No hype. |
| Colours | Deep water `#0B1F33`, glacier `#2F7FB5`, frost `#DCEFF7`, meltwater accent `#19B8A6` |
| Licence | MIT |

**Principles, in order. When two conflict, the earlier one wins.**

1. **Safe code has no undefined behaviour.** There is no speed exception.
2. **The code shows its cost.** Copies, allocation, sharing and freezing are visible in the source.
3. **Fast by default.** The ordinary way to write something is the fast way.
4. **Check locally.** The compiler never needs another function's body to check this one.
5. **One way.** Two spellings for one thing is a defect.
6. **Familiar first.** Use the word programmers already know unless a new idea needs a new word.

**The name carries a risk the owner should know about.** ZeroC sells an RPC framework called Ice (E29). This does not block building, but check trademarks before a commercial launch. In compiler circles "ICE" also means *internal compiler error*, so Ice's own crash message says "compiler bug" instead.

## 4. How Ice differs

| | Ice (planned) | Izel | Blood | Rust |
|---|---|---|---|---|
| Central idea | Liquid and frozen data | Effects, witnesses, zones (E21) | Ownership without lifetimes, services (E24) | Ownership and borrowing |
| Lifetime parameters | None | Not compared | None (E24) | Yes, often inferred |
| Stored references | No | Not compared | Yes, `view T` fields (E24) | Yes |
| Sharing between threads | Frozen structure with one counter | Not compared | `Shared<T>` (E24) | `Arc<T>`, scoped borrows |
| Column layout | A container type with the same syntax | Not found in the README | `@derive(std.SoA)` (E24) | Libraries or by hand |
| Overflow in release | Always stops the program | Not compared | Stops by default (E27) | Wraps by default |
| Side effects in types | No, capabilities are ordinary parameters | Yes (E21) | Yes, `needs` (E24) | No |
| Maturity | Design | v0.109.0, self-hosting | Pre-alpha (E25) | Stable since 2015 |

Blood is the closest rival. It already has checked ownership without lifetimes, structured tasks and a large library. **Ice must not claim those as new.** What Ice does differently:

- **References can never be stored.** Blood allows view fields and its checker has known gaps (E25). Ice gives up that feature to get rules small enough to check completely. The price is real: a zero-copy parser stores positions instead of slices.
- **Frozen is a type**, and a frozen structure has one counter however large it is.
- **Layout is a container choice**, not a derive.
- **No effect system.** A function that needs files takes a `Files` parameter.
- **No `async`.** Tasks are lightweight, so there is only one kind of function (D25).

The parts have ancestors: value semantics from the work behind Hylo (E17, E18), isolated and immutable capabilities from Pony (E19), regions from Verona (E20). The combination is the contribution.

## 5. The language in five minutes

```ice
use std.system.System

struct Account {
    owner: Str
    cents: Int
}

enum MoveError {
    TooLittle(missing: Int)
    NotPositive
}

// "mut" means: this function may change it. The caller must write mut too.
fn move_money(mut a: Account, mut b: Account, cents: Int) ! MoveError {
    if cents <= 0 { fail MoveError.NotPositive }
    if a.cents < cents { fail MoveError.TooLittle(missing: cents - a.cents) }
    a.cents -= cents
    b.cents += cents
}

fn main(mut sys: System) ! Error {
    var ann = Account(owner: "Ann", cents: 500)
    var bob = Account(owner: "Bob", cents: 0)
    move_money(mut ann, mut bob, 200)?
    sys.out.line("Bob has ${bob.cents} cents")?
}
```

- `x: T` reads, `mut x: T` changes, `take x: T` consumes. The caller writes `mut` or `take` as well, so a call shows what it can do.
- `T ! E` returns a `T` or fails with an `E`. `fail` fails. `?` passes a failure up.
- `let` never changes. `var` does.
- `Int` is 64-bit and stops the program on overflow, in every build. `+%` wraps and `+|` saturates when you want that.
- Generics use `[T]`: `List[Int]`, `fn largest[T: Order](xs: [T])`.
- There is no `null`. Use `Option[T]`.
- Nothing can touch files, network or the clock without being given the capability. `main` receives all of them in `sys`.

More samples are in [examples/](../examples). Every sample in this repository is parsed in CI against the real grammar.

## 6. Memory in one page

Full rules: [spec/memory.md](spec/memory.md).

| Rule | Meaning |
|---|---|
| M1 One owner | Every value has exactly one owner, and is dropped when its owner goes away. |
| M2 No overlap | During a call, a `mut` or `take` argument cannot overlap any other argument. |
| M3 Views don't escape | A view is a temporary read or write window. It cannot be stored in a struct, a collection, an escaping closure or a task. |
| M4 Views block | While a view is still used, its source cannot be changed or moved. |
| M5 Frozen is for ever | `ice T` can be read and shared, never written. |
| M6 Tasks get their own | A task can only receive copies, taken values and frozen handles. |

What this rules out in safe code: use after free, double free, data races, iterator invalidation, null access and reads of uninitialised memory. What it does not rule out: deadlocks, logic errors, running out of memory, and leaks through a `Lock` that ends up containing itself.

For the cases plain ownership handles badly:

| You need | You use |
|---|---|
| A graph, or nodes that point at each other | `Pool[T]` with `Key[T]` |
| Thousands of short-lived objects | `arena a { ... }`, freed all at once |
| Read-only data on many threads | `freeze` |
| Changing shared state | `ice Lock[T]` |
| A loop that uses few fields of many records | `Columns[T]` |

## 7. How the compiler works

Full design: [implementation/compiler.md](implementation/compiler.md).

```text
source -> tokens -> tree -> names and types -> Core IR -> ownership check -> optimise -> Cranelift (ice run, ice test)
                                                                                     \-> LLVM (ice build --release)
```

- **Written in Rust** (D10). It is memory-safe and has Cranelift as a library, and the owner already has the toolchain.
- **Two back ends** (D11). Cranelift for fast development builds, LLVM for fast programs. Both read the same Core IR and must give the same results on every test.
- **Fast by structure, not by cleverness** (D12). Signatures are always fully written, modules cannot import in circles, and there are no user macros. So every function body can be checked alone, in parallel, and cached by a hash of what it depends on.
- **The ownership check runs on Core IR**, looks at one function at a time and uses only the signatures of the functions it calls.

## 8. Plan

The complete, ordered task list is [CHECKLIST.md](../CHECKLIST.md). When every box is ticked, Ice 1.0 is finished.

| Phase | Result |
|---|---|
| 0 Foundation | Workspace, CI, coverage gate |
| 1 Syntax | Parser and formatter |
| 2 First program | Types, Core IR and Cranelift: `ice run` works |
| 3 Data and ownership | Structs, enums, strings, lists, and the memory rules M1 to M4 |
| 4 Abstraction | Generics, traits, closures, errors |
| 5 Freeze and tasks | `ice T`, tasks, arenas, pools, columns |
| 6 Release speed | LLVM back end, check removal, benchmarks |
| 7 Library and tools | Standard library, packages, editor support, documentation |
| 8 Full language and other systems | C, Windows, COM, WinRT, lightweight tasks, SIMD, derive rules |
| 9 Platforms and tools | WebAssembly, mobile, small devices, profiler, linter, playground |
| 10 Official packages | Web, databases, encryption, windows, drawing, UI, graphics card |
| 11 Hardening | Fuzzing, soundness campaign, performance targets |
| 12 Release | 1.0 built and published by CI |
| 13 The final test | [Suave](https://github.com/VoxDroid/Suave), a 91,000-line desktop shell (E33), rebuilt in Ice |

[capabilities.md](capabilities.md) compares Ice with every language family and names the item that covers each strength. It also lists the few things Ice leaves out on purpose, and why.

## 9. Risks

| Risk | Early sign | Response |
|---|---|---|
| Unstorable references are too limiting | A phase 5 sample program is over 30% longer than its Rust version because of M3 | Add stored views only if the checker stays local. Otherwise document the limit. |
| No speed advantage | P1 or P2 fails in phase 6 | Publish the numbers, find the cause per benchmark, and change the claims to match. |
| The ownership checker has a hole | A fuzzed safe program fails under a sanitizer | Stop feature work until it is fixed and has a regression test. |
| The two back ends disagree | A differential test fails | Release blocker. |
| Blood moves faster | It has a company, many users and a lead | Compete on completeness of safety and on clarity, not on library size. |
| The scope is very large | Phases 8 to 10 start to slip | Phases 0 to 7 already give a usable language. Release them as 0.x, and keep the order. |
| New ideas arrive | A task has no checklist item | It waits until after 1.0. |
| Nobody audits the AI's work | Quick approvals with thin proof | Fixed criteria, a fresh reviewer who must attack the change, phase audits and locked gates. See [acceptance.md](implementation/acceptance.md). |
| Coverage becomes the goal | Tests that run code but check nothing | Mutation testing, see [quality.md](implementation/quality.md). |

## 10. What is not known yet

Said plainly, so nobody mistakes the design for proof:

- No part of Ice has been compiled or run. Only the grammar has been tested.
- The memory rules have an informal argument, not a machine-checked proof. Hostile reviews and a line-by-line audit found 41 holes in the first rules, and the author found several more. The known ones are fixed. **Expect that more exist**: item 11.4 attacks the rules again before 1.0.
- All of P1 to P5 are untested.
- `Columns[T]` was measured as a layout in Rust (E9), not as an Ice feature.
- Izel and Blood were compared from their documentation. Neither was run for this comparison.
