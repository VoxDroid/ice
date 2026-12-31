# Compiler design

How to build `ice`. Names and shapes here are the plan. If the code cannot follow it, log a blocker.

## 1. Crates

Dependencies go only downward in this table. CI checks that.

| Crate | Job | Added in phase |
|---|---|---|
| `ice_cli` | The `ice` command. Parses arguments and prints. No logic. | 0 |
| `ice_lsp` | Editor server | 7 |
| `ice_bench` | Benchmark runner, in `bench/runner/`. Not shipped. | 6 |
| `ice_driver` | Runs the stages, the cache, threads and linking | 1 |
| `ice_pack` | `ice.toml`, `ice.lock`, fetching packages | 7 |
| `ice_lint` | Checks for `ice lint` and `ice fix` | 9 |
| `ice_llvm` | Core IR to LLVM text | 6 |
| `ice_clif` | Core IR to Cranelift | 2 |
| `ice_opt` | Core IR optimiser | 6 |
| `ice_own` | Ownership checker | 3 |
| `ice_core` | Core IR: data types, builder, printer, parser, validator, interpreter | 2 |
| `ice_types` | Names, types, traits. When it needs the value of a constant, it asks through a trait, `ConstantSource`, that `ice_driver` implements with the interpreter in `ice_core`. | 2 |
| `ice_fmt` | Formatter | 1 |
| `ice_syntax` | Lexer, parser, syntax tree | 1 |
| `ice_base` | Files, spans, interned names, diagnostics | 1 |
| `ice_rt` | Runtime linked into programs: memory, panic, tasks, system calls. Exposes a C ABI. | 2 |

The standard library is written in Ice, in `std/`.

**Allowed dependencies:** `cranelift-*`, `object`, `rayon`, `toml_edit`, `lsp-types`, `serde_json`, `sha2` and, for tests, `proptest` and `insta`. Anything else needs a decision entry. `serde_json` is only for `ice_lsp`. `ice_rt` depends only on the platform. Only `ice_rt` may contain `unsafe`.

## 2. Stages

| Stage | Input to output | Notes |
|---|---|---|
| Lex | Text to tokens | One pass. Applies the newline rule. Never fails: bad input becomes an error token. |
| Parse | Tokens to tree | Hand-written recursive descent, at most two tokens of lookahead. Must accept what `grammar.lark` accepts, apart from the errors that task 1.6 names. Recovers at `;`, `}` and item keywords. |
| Names | Tree to item table | Finds import circles. |
| Signatures | Item table to typed signatures | Everything other modules may depend on. |
| Bodies | One body to a typed body | In parallel. Bidirectional inference inside one body only. |
| Lower | Typed body to Core IR | Makes moves, drops, checks and `defer` explicit. |
| Own | Core IR to Core IR and errors | In parallel. See section 5. Turns uncertain drops into `drop_if`. |
| Specialise | Generic Core IR to concrete Core IR | Only what the program reaches. |
| Optimise | Core IR to Core IR | Release only, except section 6 step 1. |
| Emit | Core IR to object files | Cranelift or LLVM |
| Link | Object files to program | System linker |

**Data layout in the compiler:** trees and IR are flat arrays with 32-bit indexes, one arena per file or function. No `Rc`, no boxes per node. Names are interned `u32`.

## 3. Bracket ambiguity

`f[a](b)` may be a generic call or an index followed by a call. The parser builds one `Bracket` node for both. Name lookup decides: if the left side names a generic function or type, the contents are types, otherwise they are values.

## 4. Core IR

A control-flow graph of basic blocks for each function. Locals are numbered places. It is typed, printable and parseable, so each stage can be tested from text files.

```text
fn sum(xs: read [Int]) -> Int {
  bb0:
    acc: Int = const 0
    i: Int = const 0
    n: Int = len xs
    goto bb1
  bb1:
    if lt(i, n) then bb2 else bb3
  bb2:
    check_index i, n
    acc = add_checked(acc, copy xs[i])
    i = add_checked(i, const 1)
    goto bb1
  bb3:
    return acc
}
```

| Group | Instructions |
|---|---|
| Values | `const`, `copy P`, `move P`, `make T(..)`, `tag P`, `len P` |
| Views | `view P`, `mut_view P`, `end_view V` |
| Arithmetic | `add_checked`, `add_wrap`, `add_sat`, and so on. Compare and convert. |
| Checks | `check_index`, `check_div`, `check_shift`, `check_convert` |
| Ownership | `drop P`, `drop_if F P`, `freeze P`, `share P`, `thaw P` |
| Control | `goto`, `if`, `switch`, `call`, `return`, `panic`, `unreachable` |
| Memory areas | `arena_begin`, `arena_end` |

The **validator** runs after every stage in tests: types match, every block ends once, every place is assigned before use, and, after the Own stage, every value is moved or dropped exactly once on each path.

The **interpreter** runs Core IR directly and checks every memory access. It defines the correct behaviour. Both back ends are tested against it.

## 5. Ownership checker

One function at a time, using only the signatures of the functions it calls.

1. **Initialised places.** Forward data flow over place paths. Each place is full, empty or maybe. Join of full and empty is maybe. Reports `E0301`, `E0307`, `E0308`, `E0313`. Turns maybe-drops into `drop_if` with a flag.
2. **Liveness.** Backward data flow for each view local, giving its last uses.
3. **Sources.** Forward data flow. Each view maps to a set of places. Join is union. Calls use the `from` list. Repeat until nothing changes.
4. **Conflicts.** First replace a place that starts at a view by the sources of that view. At each write, move, drop, `yield` or new `mut view` of a place, look for a live view whose sources overlap it. At each read or new `view`, look for a live `mut view` that overlaps it. Reports `E0303`, `E0304`.
5. **Calls.** Compare the sources of every `mut` and `take` argument with those of every other argument, including what plain closures use. Reports `E0302`, `E0312`, `E0314`.
6. **Escapes.** Check stores, captures, returns and yields. Reports `E0305`, `E0306`, `E0310`, `E0311`.

Place overlap follows the table in [memory.md](../spec/memory.md) section 3. When unsure, reject.

Every error must show where the value was moved or viewed, where the conflict is, where the view is used later, and one fix that compiles.

## 6. Optimiser

Only passes that LLVM cannot do as well, because they need facts from Ice. Leave the rest to LLVM.

1. **Remove copies and flags.** Turn the last use of a value into a move. Remove constant drop flags. Runs in all builds.
2. **Remove checks.** Track ranges of integers through conditions and loops. In `for i in 0..xs.len()`, `xs[i]` needs no check.
3. **Move checks.** For a loop whose body has no outside effect, check the whole range once before it (D8).
4. **Inline each functions,** so loops become plain loops.
5. **Remove counters.** Drop a `share` and `drop` pair when the original handle outlives it.
6. **Reuse memory.** Build into the final place instead of copying.

## 7. Back ends

**LLVM facts to emit**

| Ice fact | LLVM |
|---|---|
| `mut` argument or `mut view` | `noalias`, `captures(none)` |
| Read argument passed by address | `readonly`, `noalias`, `captures(none)`, unless the type contains a cell (memory.md section 6), a raw pointer, a closure or `dyn` |
| Known size and alignment | `dereferenceable(n)`, `align` |
| Checked arithmetic | `llvm.sadd.with.overflow` and similar, only where step 2 did not remove the check |
| `Bool` and enum tags | `!range` |

Do **not** emit `!invariant.load` for frozen data. `thaw` can reuse the same memory and then change it, which would break that promise.

A view returned from an argument needs `captures(ret: ...)` instead of `captures(none)`. Read the LangRef of the pinned version before writing each one: a wrong attribute is a memory safety bug. Never emit `nsw`, `nuw` or `fast` unless Ice has proved it.

Zhang et al. (E7) found that overflow intrinsics block vectorisation. So removing a check in Ice matters more than its cost alone suggests.

**Cranelift:** no optimisation beyond its default. **Linking:** `cc` on Linux and macOS, `link.exe` or `rust-lld` on Windows.

**Targets for 1.0:** `x86_64` Linux and Windows, `aarch64` macOS and Linux. Release builds use the `x86-64-v2` and generic `aarch64` baselines unless `--cpu native` is given. The compiler always prints the CPU target with `--verbose`.

## 8. Fast rebuilds

- A module's **interface hash** covers its public signatures, types and constants, and the bodies of generic, `const` and each functions that others use.
- A body's **key** is the hash of its tokens, the interface hashes it depends on, the compiler version and the flags.
- Results are stored under `target/ice/cache` by key. Nothing is invalidated: a changed key is a different entry. Old entries are deleted by size.
- Changing a body without changing the interface rechecks one body and relinks.
- A clean build and a cached build must give identical output. CI compares them.

Do not start with a general query engine. Add finer caching only if P3 fails.

## 9. Diagnostics

Every error has a code, a primary place, a reason, and a suggestion when one is certain. `ice explain E0302` prints a page with a broken and a fixed example. `--json` gives the same data for tools. No more than one error per root cause.

## 10. Commands

`ice new`, `check`, `run`, `build [--release] [--cpu]`, `test`, `bench`, `fmt`, `add`, `update`, `tree [--unsafe]`, `doc`, `explain`, `lsp`, `version`.

Exit codes: `0` success, `1` errors in the user's code or failed tests, `2` wrong usage, `101` a running Ice program panicked, `70` compiler bug.
