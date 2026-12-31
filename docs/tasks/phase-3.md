# Phase 3: Data and ownership

This phase decides whether Ice is safe. Read all of [memory.md](../spec/memory.md) before every item, and use the strongest model you have for 3.8 to 3.15.

**For every item of this phase:** what is lowered to new Core IR instructions is also added to `core-ir.md`'s list in `docs/as-built.md`, to the validator, to the interpreter (`crates/ice_core/src/interpret/`) and to `crates/ice_clif`, and gets a run test in `tests/run/`. These files are allowed even if the card does not name them.

### 3.1
**Read** language.md section 4, reference.md section 4. **Files** `ice_types/src/data.rs`, `ice_core/src/layout.rs`.
**Do** `impl T { }` blocks with `self`, `mut self` and `take self`, called as `x.name()` and `T.name()`, and `E0210`. Structs, `copy struct`, building with named fields, field access, layouts. `E0209`, `E0215`. A `copy struct` with a part that is not a copy type is `E0205`.
**Test** Layout tables for 20 structs with offsets worked out by hand, zero-sized fields, `@layout(c)` compared with a C-layout Rust struct. **Traps** Put layout in one place. Both back ends and the interpreter ask it.

### 3.2
**Read** language.md section 6, memory.md section 4 (patterns). **Files** `ice_types/src/patterns.rs`, `ice_core/src/lower/patterns.rs`.
**Do** Enums and all pattern forms. The rule for names in patterns, `match take` and `match mut`. `E0219`. A usefulness check for `E0211`, which names a missing case, and `E0212`. Lower to `switch`.
**Test** Nested enums, tuples, literals, `|` with the same names on both sides, guards (a guard never counts as covering, and its names are views until it succeeds), numbers need `_`, single-case enums. **Traps** The algorithm is Maranget's "Warnings for pattern matching". Read a description before coding it. Limit the work for huge matches.

### 3.3
**Read** reference.md section 5. **Files** `ice_rt/src/memory.rs`.
**Do** `alloc`, `grow`, `free`. A counting version for tests that reports leaks and wrong sizes.
**Test** Size 0, large alignment, growing, out of memory through a fake allocator. **Traps** Check `size` for overflow before calling the system. Never allocate for size 0.

### 3.4
**Read** memory.md section 2 and "`defer`" in section 5. **Files** `ice_core/src/lower/{scope,drop}.rs`.
**Do** Moves, drops in reverse order, `defer`, temporaries. Lowering writes a plain `drop` wherever a value may still be there, and 3.8 turns uncertain ones into `drop_if`. `Box[T]` with `new` and `into` as a type that is built into the compiler. Types that contain themselves through `Box` drop with a work list.
**Test** Log the drop order for: normal end, `return`, `break`, `continue`, assignment over an old value, loop that runs zero times, `defer` between two variables. One million boxes. Moves in one branch and moved fields are tested in 3.8, and `fail` in 4.7. **Traps** On assignment, the old value is dropped after the right side is worked out and before the new one is stored.

### 3.5
**Read** std.md, reference.md section 4. **Files** `ice_types/src/builtin.rs`, `ice_core/src/lower/builtin.rs`, `ice_driver`, `std/`.
**Do** Find `std/` beside the `ice` program, or in the repository during development, and compile it as the package `std`. Its first content is the free functions `swap` and `replace`, which the compiler knows. `Str`, `Array`, `List`, `[T]`, list literals, `+=` through `ps[i].x`, slices and the bounds checks, built into the compiler and calling `ice_rt`. Exactly these members: for `List` `new`, `with_capacity`, `len`, `is_empty`, `capacity`, `push`, `clear`, `truncate`, `swap`, indexing and slicing. For `Str` `new`, `len`, `is_empty`, `push`, `clear`, `byte`, `append`, `clone` and slicing. For `Array` and `[T]` `len`, `is_empty`, `swap`, indexing and slicing. All others in std.md come in 4.8, written in Ice.
**Test** Every member with empty, one and many elements. Slices at both ends, reversed, out of range, in the middle of a character. Growth over each capacity step. **Traps** Capacity 0 is static memory: copy before changing. `i + 1` in a bounds check can overflow.

### 3.6
**Read** memory.md sections 4 and 5, language.md section 5. **Files** `ice_types/src/views.rs`, `ice_core/src/lower/views.rs`.
**Do** View locals, returned views and `maybe view`. Core IR carries the `from` list. Reject `view` anywhere else with a message that explains why.
**Test** Each allowed place and each forbidden one: field, tuple, list. `Option` is tested in 4.8 and closure results in 4.6. Functions with `maybe view` are written by hand in the tests. **Traps** `maybe view` is not an `Option`. It allows only testing, matching, `otherwise` and `.clone()`.

### 3.7
**Read** language.md sections 5 and 6. **Files** `ice_types/src/each.rs`, `ice_core/src/lower/each.rs`.
**Do** Each functions, `yield` and `for`. The body becomes an internal function that shares the frame of its surroundings and returns a signal: go on, stop, or leave. This needs no closures from 4.6. `return` in the body carries its value out.
**Test** `break`, `continue` and `return` in the body (`fail` and `?` follow in 4.7), nested loops, `defer` in the each function when the body breaks, an each function that yields nothing. **Traps** After a stop signal the each function must run its drops and may not yield again.

### 3.8
**Read** compiler.md section 5, step 1. **Files** `crates/ice_own/src/{places,init}.rs`.
**Do** A tree of places for each function, and forward data flow with full, empty and maybe. Report `E0301`, `E0307`, `E0313`. Turn uncertain drops into `drop_if` with a flag, and run the full validator afterwards.
**Test** The drop log for a move in one branch and for a moved field. Moves in one branch, in a loop, in a condition, of a field, then filling again. A match that moves in one arm. **Traps** A move inside a loop is an error on the second round, so the analysis must repeat until nothing changes. Test this first.

### 3.9
**Read** compiler.md section 5, steps 2 and 3, memory.md section 5. **Files** `crates/ice_own/src/{live,sources}.rs`.
**Do** Last uses going backward and sources going forward. A view of a view gets the original sources. A call gets its sources from the `from` list.
**Test** Print both results for small Core IR files and compare with results worked out by hand. **Traps** Views that change in a loop. A drop that runs code counts as a use.

### 3.10
**Read** compiler.md section 5, step 4, memory.md sections 3 and 5. **Files** `crates/ice_own/src/conflict.rs`.
**Do** One function `overlap(a, b)` that follows the table in memory.md exactly, and says yes when unsure. Report `E0303` and `E0304`.
**Test** Every row of the table in both directions. Read, write, move, drop, new view and new `mut view`, each against a live `view` and a live `mut view`: 12 cases. **Traps** `a[0]` and `a[1]` are separate, but `a[i]` and `a[0]` are not.

### 3.11
**Read** memory.md section 3. **Files** `crates/ice_own/src/calls.rs`.
**Do** Compare the sources of all arguments, receivers included. `E0302`, `E0312`. The two-step order of a call.
**Test** `swap(mut a, mut a)`, `f(mut a.x, a.y)`, `f(mut a, a.x)`, `v.push(v.len())`, `v.push(v[0])` for copy and other types, a returned view beside its source. **Traps** What plain closures use counts too. That part is finished in 4.6, so leave a failing test marked for it, not a gap.

### 3.12
**Read** memory.md section 4. **Files** `crates/ice_own/src/escape.rs`.
**Do** `E0305` and `E0306`: views in stores, captures, returns and yields, and views of locals and temporary values.
**Test** Return a view of a local, of a parameter missing in `from`, of a `take` parameter, and of a part of a static text. **Traps** A static text has no source, so its view can always be returned.

### 3.13
**Read** memory.md section 11, quality.md section 2. **Files** `tests/own/`.
**Do** For each code from this phase, five invalid and five valid programs. The valid ones are as close as possible to the invalid ones.
**Test** The invalid ones give exactly that code at the marked line. The valid ones run without a leak. **Traps** Write them from the spec, not from what the checker does. If they disagree, find out which is wrong.

### 3.14
**Read** compiler.md section 5, last paragraph. **Files** `ice_own`, `tests/own/`.
**Do** Each error shows where it was moved or viewed, the conflict, the later use, and a fix as an exact text change.
**Test** Apply the suggested change by machine and compile the result. **Traps** If no fix is certain, give none. A wrong suggestion is worse.

### 3.15
**Read** memory.md sections 10 and 12. **Files** `tests/own/attacks/`.
**Do** One test or more for each weak point, and each attack program whose features exist. Mark the others with the item that must add them.
**Test** Each gives the code that memory.md names. **Traps** Do not weaken an attack so that it fits. If one is accepted, stop feature work and fix the rule.

### 3.16
**Read** quality.md section 1. **Files** `tests/mutants.md`.
**Do** `cargo mutants -p ice_own -p ice_core`. Add tests until every mutant is caught or explained. **Test** Save the summary line in the review. **Traps** Long run: use `--shard` to split it. "Timeout" counts as caught, "unviable" does not count at all.

### 3.16.1
**Read** memory.md, compiler.md sections 4 and 5. **Files** `fuzz/ownership/`, `tests/own/found/`.
**Do** A generator that writes small well-typed programs from a seed, with every feature of this phase: moves, views of views, `mut view`, patterns, loops, each functions, `defer`, boxes, lists. Half of them it leaves safe, and in the other half it makes one change that breaks a rule, such as moving earlier, clearing during a view or leaving out a `clone`. Each program that the checker accepts runs in the interpreter, which checks every access. 100,000 programs from a fixed seed run in the normal gates if they take under a minute, otherwise as many as fit.
**Test** Switch off each rule of `ice_own` in turn: the fuzzer must then find an accepted program with an invalid access. This shows that it can find the holes that people miss. **Traps** An accepted program with an invalid access stops all other work: make the checker reject it, save it in `tests/own/found/`, and log a blocker with the rule that is missing. A safe program that is rejected is logged too.

### 3.17
**Read** acceptance.md. **Files** `docs/reviews/3.17.toml`.
**Do** Run all run tests in the interpreter with leak checks. The auditor also writes 20 new programs that try to break ownership. **Test** Zero leaks, zero invalid accesses, no wrong acceptance. **Traps** The 20 programs must not be variations of existing tests.
