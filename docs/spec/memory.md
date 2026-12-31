# Ice memory model

Version 0.1. This file defines what "memory safe" means in Ice and how the compiler checks it. It is the most important file in the project. **Any change to it needs an entry in [decisions.md](../decisions.md) and a second reviewer.**

## 1. Words

| Word | Meaning |
|---|---|
| Place | A variable, or a path into one: `a`, `a.b`, `a[i]`, `a.b[i].c` |
| Root | The variable a place starts from |
| Owner | The variable, field or element that holds a value |
| View | A temporary window onto a place, for reading (`view`) or writing (`mut view`) |
| Liquid | Any ordinary value |
| Frozen | A value inside `ice T` |

## 2. M1: one owner

- Every value has one owner. Using a non-`copy` value where a value is needed **moves** it, and the old place becomes empty.
- Explicit moves in arguments are written `take x`. `return x`, `let y = x` and the last expression of a block also move.
- Reading an empty place is an error. Assigning to an empty `var` fills it again.
- A field can be moved out of a local variable. The whole variable is then unusable until the field is filled.
- Nothing can be moved out of `a[i]`, a view or a frozen value. Use `swap`, `replace` or `remove`.
- If a place is empty on one path into a point and full on another, it counts as empty there, and a hidden flag decides whether to drop it.
- Values are dropped at the end of their scope, newest first. Temporaries are dropped at the end of the statement.

## 3. M2: no overlap during a call

For each call, take every argument place. If one is passed `mut` or `take`, no other argument of that call may overlap it.

Two places **overlap** unless they are provably separate:

| Places | Overlap |
|---|---|
| Different roots | No |
| `a.x` and `a.y` | No |
| `a` and `a.x` | Yes |
| `a[i]` and `a[j]` | Yes, always, except for two different literals |
| Parts of different enum cases | Yes |

Receivers count as arguments. So does everything a plain closure uses: a place it only reads counts as a read argument, and a place it changes counts as a `mut` argument. Passing `mut x` together with a closure that uses `x` is therefore `E0302`.

All argument values are worked out first, from left to right. Only then are places borrowed. So `v.push(v.len())` is accepted, because `v.len()` is already a finished `Int`. For two elements of one list, use `swap(i, j)` or `split_at(i)`.

## 4. M3: views don't escape

Views come from arguments, `let v = view place`, `let m = mut view place`, `for`, `match`, and calls that return `view T from ...`, `maybe view T from ...` or `each view T from ...`.

A view must not be stored in a struct field, enum, tuple, collection, `take` closure, `ice` value or task. It can be returned only if every place it may point to is a parameter named after `from`. **`view T` is therefore not a type.** It appears only in `let` and return position, and this is why Ice has no lifetime parameters.

Store positions instead: `Span(start, end)`, an index, or a `Key[T]`.

## 5. M4: views block their source

Each view has a set of **sources**, worked out inside one function:

- `view p` has the source `p`.
- A call returning `view T from a, b` has the sources of the arguments passed for `a` and `b`.
- A call to an each function borrows **all** of its arguments, in their modes, until the loop ends, because the function is paused and still using them. This also holds for `each T` without a `from` list.
- A view chosen by `if` or `match` has the sources of every branch.

From its creation to its last use:

| Kind | Sources may be read | Sources may be changed, moved or dropped |
|---|---|---|
| `view` | Yes | No |
| `mut view` | No | No, except through this view |

"Last use" follows control flow, not braces. A type whose drop runs code counts as used at the end of its scope.

## 6. M5: freezing

- `freeze e` takes a liquid `T` and gives an `ice T`. It takes constant time, except that a value stored in place is first moved to the heap.
- `h.share()` gives another handle and adds one to an atomic counter. The counter belongs to the whole structure.
- Dropping the last handle drops the value.
- A handle can be read like a `T`: fields, elements, methods and arguments that only read. Its views have the handle as their source.
- `thaw h` gives back a liquid `T`. If `h` is the only handle, nothing is copied. Otherwise it makes a deep copy, so `T` must implement `Clone`.

**Freezable types.** `T` must not contain a `Files`, socket, task group, raw pointer or arena value. `Lock[T]` and `Atomic[T]` can be frozen. They are the only frozen things that change.

**No cycles.** A frozen value can only contain handles that existed before it was frozen, and it never changes. So handles cannot form a circle, and counting frees everything. The exception is a `Lock` that is given a handle to its own structure: this leaks, but it is still memory safe. The compiler warns when a type allows it.

## 7. M6: tasks

```ice-part
tasks group {
    group.spawn(take || work(part))
}
```

- The `tasks` block does not end until every task has ended. Tasks cannot outlive it.
- A `take` closure sent to a task may hold only copies, moved values and `ice` handles, never views.
- If a task fails, the group asks the others to cancel, waits for them, and then fails with the first error.
- `par for x in mut xs { ... }` gives each thread separate elements. The body can change `x`, can read places outside that nobody changes, and cannot write anything else.
- `Lock[T]` is used with a closure: `lock.with(|mut value| ...)`. The value cannot leave the closure because of M3.
- Atomics use sequentially consistent order in 1.0.

## 8. Arenas and pools

`arena a { }` opens a memory area that is freed at once when the block ends. Collections take it as a last type argument: `List[Node, a].new()`.

- The name `a` is part of the type, and it does not exist outside the block. So no value whose type mentions `a` can leave, and nothing outside can hold one.
- A function that works with any memory area is generic over it: `fn build[A: Memory](mut out: List[Node, A])`.
- Arena values must not need a drop, or must own only memory from the same arena. So ending an arena never runs per-object code.

`Pool[T]` stores values and gives out a `Key[T]`. A key is an index plus a generation number. Using a key after its value was removed gives `None`, never another value's data. A slot is retired when its generation number runs out.

## 9. Unsafe code

`unsafe` code must keep these promises. Breaking one is undefined behaviour.

1. Never read memory that is freed, out of bounds, misaligned or not initialised.
2. While a `mut` argument or `mut view` is live, reach its memory only through it.
3. Never change frozen memory outside `Lock` and `Atomic`.
4. Never create a value its type does not allow, such as a `Bool` that is 2 or a `Str` that is not UTF-8.
5. Never let two threads reach the same memory at once if one writes, unless both use atomics.

The list is meant to be complete. Rust has not finalised its aliasing rules (E3), so Ice settles this early, while it is cheap.

## 10. Why this should be sound

This is an argument, not a proof. Fuzzing tests it. A mechanised proof is welcome after 1.0.

1. *No use after free.* Memory is freed when its owner is dropped or moved into something that drops it. Views are the only other way to reach it. M4 stops the owner from being dropped while a view is in use, and M3 stops a view from lasting where M4 cannot see it.
2. *No bad aliasing.* Two names for one place come only from views and arguments. M2 covers arguments and M4 covers views.
3. *No data races.* A task holds only copies, values it owns, and frozen handles (M6). Frozen memory changes only through `Lock` and `Atomic` (M5).
4. *Local checking is enough.* A signature states everything a caller must know: the mode of each parameter and the `from` list. The callee is checked against the same signature.

**Weakest points, to test hardest:** moves in loops, conditional drops, views chosen by branches, views returned by generic methods, closures that borrow, `par for` disjointness, and evaluation order of receivers.

## 11. Required errors

Each has a stable code, and the test suite must show each one firing and a similar valid program passing.

| Code | Meaning |
|---|---|
| `E0301` | Used after it was moved |
| `E0302` | `mut` or `take` argument overlaps another argument |
| `E0303` | Changed while a view is in use |
| `E0304` | Moved while a view is in use |
| `E0305` | View stored or captured where it can escape |
| `E0306` | Returned view is not covered by `from` |
| `E0307` | Moved out of an element, a view or a frozen value |
| `E0308` | Changed a frozen value |
| `E0309` | Type cannot be frozen |
| `E0310` | Value cannot be sent to a task |
| `E0311` | Value leaves its arena |
| `E0312` | Missing `mut` or `take` at the call |
| `E0313` | Changed something that is not `var` or `mut` |
