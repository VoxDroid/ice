# Phase 5: Freeze and tasks

**For every item of this phase:** what is lowered to new Core IR instructions is also added to `core-ir.md`'s list in `docs/as-built.md`, to the validator, to the interpreter (`crates/ice_core/src/interpret/`) and to `crates/ice_clif`, and gets a run test in `tests/run/`. These files are allowed even if the card does not name them.

### 5.1
**Read** memory.md section 6, reference.md section 4 (Counters). **Files** `ice_types/src/freeze.rs`, `ice_core`, `ice_rt/src/share.rs`.
**Do** `ice T`, `freeze`, `share`, `thaw`, the `Freezable` bound, `E0308`, `E0309`. A handle is accepted wherever a read-only `T` is.
**Test** Freeze, read, share, drop in every order. `thaw` with one handle (same address) and with two (a copy). Frozen data inside frozen data. The size of `Option[ice T]` is one pointer. Generic `freeze` with and without the bound. **Traps** Follow the memory orders in reference.md exactly. Views come from the handle, so `thaw h` during a view is `E0304`.

### 5.2
**Read** memory.md section 7, std.md (`std.sync`), reference.md sections 1 and 5. **Files** `ice_rt/src/tasks.rs`, `ice_types/src/tasks.rs`.
**Do** A pool with one thread per core, made at first use. Groups that wait, cancel and return the first error. A waiting thread helps with queued tasks, so nested groups cannot lock up.
**Test** 0, 1 and 10,000 tasks, groups in groups deeper than the core count, errors at each moment, a panic in a task, one core only. **Traps** "First error" means first in time, so a test must not expect a fixed one. A panic ends the whole process, once.

### 5.3
**Read** memory.md section 6 (Bounds) and 7. **Files** `ice_own/src/escape.rs`, `ice_types/src/bounds.rs`.
**Do** The `Sendable` bound and `E0310`, which names the captured value and the part of its type that is not allowed.
**Test** Capture of a view, raw pointer, arena list, group, stored `fn` value, `Box[dyn T]` with and without a demanding trait, each allowed kind, and generic code with and without the bound. **Traps** Look inside types: a struct with a pointer field is not `Sendable`.

### 5.4
**Read** memory.md sections 6 and 7, std.md (`std.sync`). **Files** `ice_rt/src/lock.rs`, `std/sync/*.icy`.
**Do** `Lock` and `Atomic`, a panic when a thread locks twice, warning `W0003`.
**Test** Many threads adding to one number, every atomic operation, `fail` inside `with`, a type that can contain itself through a lock. **Traps** The lock must open again on every way out of the closure, except a panic.

### 5.5
**Read** memory.md section 7. **Files** `ice_types/src/par.rs`, `ice_own`, `ice_rt/src/tasks.rs`.
**Do** `par for` on the four allowed kinds, split into about 4 chunks per core. Outside reads must be `Freezable`. Items must be `Sendable` with `mut` and `Freezable` without.
**Test** Sizes 0, 1, fewer than cores, 1 million. Attacks from memory.md section 12. `fail` in the body. **Traps** Results must be the same with any thread count. Adding to an outside variable is an error, and the help text shows how to do it with chunks.

### 5.6
**Read** memory.md section 8. **Files** `ice_types/src/arena.rs`, `ice_own`, `ice_rt/src/arena.rs`, `std/collections/`.
**Do** `arena`, the `Memory`, `NoDrop` and `NoArena` bounds, the last type argument of collections, `E0311`.
**Test** Every way out: return, `break` value, assignment to an outside variable, capture, task, field, generic function. Memory use stays flat over 1,000 rounds. **Traps** The arena's name is a type that exists only inside the block. Two arenas called `a` are two types.

### 5.7
**Read** memory.md section 8, std.md. **Files** `std/collections/pool.icy`.
**Do** `Pool` and `Key`. A slot with a used-up generation is never used again.
**Test** Old key after removal and reuse, key from another pool, generation limit with a small test limit. **Traps** A key from another pool may find a value of the right type. That is safe but wrong, so say it in the docs.

### 5.8
**Read** reference.md section 4, std.md. **Files** `std/collections/columns.icy`, `ice_types/src/columns.rs`, `ice_core/src/layout.rs`.
**Do** The layout in reference.md. `c[i].x` reads and writes one column. `c.column.x` gives a slice. Any use of `c[i]` that needs a view of a whole element is an error with a fix.
**Test** `columns.icy`, fields of every size, growth keeps all columns, elements that need a drop, the same random operations on `List` and `Columns`. **Traps** Moving columns while growing: go from last to first, or use new memory. For a nested struct, the whole field is one column.

### 5.9
**Read** memory.md section 11. **Files** `tests/own/`. **Do** Five invalid and five valid programs for each of the four codes, and every remaining attack from section 12. **Test** As in 3.13. **Traps** As in 3.13.

### 5.10
**Read** quality.md section 2. **Files** `.github/workflows/sanitize.yml`, `crates/ice_rt/tests/`.
**Do** A Linux job that runs the runtime tests with ThreadSanitizer, then with AddressSanitizer, on nightly.
**Test** Plant a race on a branch and see it fail, then remove it. Put the failing output in the review. **Traps** The Rust standard library must be rebuilt with the sanitizer, or it reports false races. Read the current "sanitizer" page of the Rust unstable book for the flags.

### 5.11
**Read** quality.md section 3, rule 3. **Files** `examples/apps/`.
**Do** The five programs with tests, and Rust versions written as an experienced Rust programmer would, with the standard library only.
**Test** Both versions give the same output for the same input. **Traps** These become the evidence for D1 and D2. A weak Rust version makes that evidence worthless.

### 5.12
**Read** decisions.md D1 and D2. **Files** `docs/as-built.md`, `docs/reviews/5.12.toml`.
**Do** Count lines without comments, and count uses of `Lock`, `Pool` and `.clone()`. Write down each place where M3 forced a detour. Compare with "Reopen if" and record the numbers. If a decision should change, that is a blocker for the owner.
**Test** The counting script is in `tools/`, and its output is in the entry. **Traps** Report the numbers even if they look bad.

### 5.12.1
**Read** task 3.16.1. **Files** `fuzz/ownership/`, `tests/own/found/`.
**Do** Teach the generator generics, traits, `dyn`, all closure kinds, `freeze`, cells, tasks, `par for`, arenas, pools and columns. The interpreter runs tasks in an order chosen from the seed and reports two tasks that touch the same memory when one writes.
**Test** As in 3.16.1, for the rules added since. **Traps** As in 3.16.1.

### 5.13
**Read** acceptance.md. **Files** `docs/reviews/5.13.toml`. **Do** All examples and apps on three systems. The auditor writes a new 200-line program using only the docs, and records each problem. **Test** Each problem is fixed or is an open minor finding. **Traps** Do not copy from the examples.
