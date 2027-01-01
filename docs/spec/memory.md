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
- In a call, `take` is written exactly when the argument is a place whose type is not a copy type, and `mut` when the parameter is `mut` and the argument is a place (`E0312`). On other arguments `take` and `mut` are allowed and mean nothing. The modes of a closure's own parameters come from the `fn` type it is given to, so they need not be written.
- Explicit moves in arguments are written `take x`. `return x`, `let y = x` and the last expression of a block also move.
- Any use of an empty place is `E0301`, also passing it as `mut` and assigning to a part of it. Only two things fill it again: assigning to the whole variable, and assigning to a field that was itself moved out.
- A field can be moved out of a local variable. The whole variable is then unusable until the field is filled.
- Nothing can be moved out of `a[i]`, a view, a frozen value, a parameter without `take`, a `static`, a `const`, or the name of a `tasks` block (`E0307`). `self` is a parameter like any other. Use the functions `swap(mut a, mut b)` and `replace(mut place, take value)`, or `remove` of a collection.
- If a place is empty on one path into a point and full on another, it counts as empty there, and a hidden flag decides whether to drop it.
- Values are dropped at the end of their scope, newest first. Temporaries are dropped at the end of the statement.

## 3. M2: no overlap during a call

A read argument whose type is a copy type is a **value**, not a place, unless the function names that parameter after `from`. It is copied before the call and never overlaps anything: `f(mut a, a.count)` is accepted.

For each call, take every argument place. If one is passed `mut` or `take`, no other argument of that call may overlap it. Two places that start at the same view are compared by the table below, with the view as root: in a method, `self.text` and `self.out` do not overlap. In all other cases, a place that starts at a view, and an argument that is a returned view, are compared by their **sources** (section 5), so two views of one list overlap.

Two places **overlap** unless they are provably separate:

| Places | Overlap |
|---|---|
| Different roots | No |
| `a.x` and `a.y` | No |
| `a` and `a.x` | Yes |
| `a[i]` and `a[j]` | Yes, always, except for two literals with different values |
| Two fields of the same enum case, as named by one pattern | No |
| Parts of different enum cases, fields of a `@layout(union)` struct | Yes |

Receivers count as arguments. So does the `fn` value that is called: as a read argument, as `mut` if it is a `mut` parameter, and as `take` if it is `once`. So does everything a plain closure uses: a place it only reads counts as a read argument, and a place it changes counts as a `mut` argument. These are always places, also if their type is a copy type, because the closure looks at them later. Passing `mut x` together with a closure that uses `x` is therefore `E0302`.

**Order.** A call has two steps. First, every argument that is a value, and every index inside an argument place, is worked out from left to right. Then the places are bounds-checked, borrowed and moved, from left to right. So `v.push(v.len())` is accepted, and in `f(mut xs[0], wipe(mut xs))` the list is emptied first, after which `xs[0]` panics safely. Assignment works the same way: the right side first, then the place on the left. The places of a tuple on the left are checked like `mut` arguments of one call. An operator on types that are not copy types is a call of its trait method, with the same order and the same checks. For two elements of one list, use `swap(i, j)` or `xs.split_at(i, |mut left, mut right| ...)`. It takes a closure because M3 does not allow returning two views.

## 4. M3: views don't escape

Views come from arguments, `let v = view place`, `let m = mut view place`, `for`, `match`, and calls that return `view T from ...`, `maybe view T from ...` or `each view T from ...`.

A view must not be stored in a struct field, enum, tuple, collection, `take` closure, `ice` value or task. It can be returned or yielded only if every place it may point to is a parameter named after `from`. A `take` parameter can never be named there, because it is dropped when the function ends. For `mut view`, every parameter named there must be `mut` (`E0313`). A parameter named after `from` is always passed as a place, also if its type is a copy type, so the view never points to a copy. **`view T` is therefore not a type.** It appears only in `let` and return position, and this is why Ice has no lifetime parameters.

**Which names are views.** Parameters without `take` are views, and with `mut` they are `mut view`s. `let v = view p`, `let v = f(..)` where `f` returns a view, the names in patterns over places, and loop items hold views too. `var x = <a view>` is `E0305`. Where a view is expected, the last expression of a block, `if` or `match` is a place and is not moved. `let y = v`, where `v` is a view of a value that cannot be copied, is `E0307`: write `let y = view v` or `v.clone()`.

**A plain closure follows the same rule.** It may be written only as an argument for a parameter that is not `take`. It cannot be put in a `let`, returned, stored or passed as `take`. A function that receives one may only call it or pass it on in the same way. So a `take f: fn()` parameter always holds a `take` closure or a named function.

**What a closure may change.** Running a closure again while it is still running must never let it change data that the first run is viewing. So there are exactly three kinds:

| Written | May change | Parameter that accepts it |
|---|---|---|
| `\|x\| ...` | Nothing it uses from outside | `f: fn(..)` or `mut f: fn(..)` |
| `mut \|x\| ...` | The outside places it uses | `mut f: fn(..)`, and calling `f` counts as a change to `f` |
| `take \|x\| ...` | Nothing it holds. Use `Lock`, `Atomic` or `Channel` inside. | `f: fn(..)`, `take f: fn(..)`, and it can be stored |

A `mut` `fn` parameter may be passed on only to another `mut` `fn` parameter. A `take` closure given straight to a `take f: once fn(..)` parameter may also change and move out what it holds, because calling `f` uses it up. `spawn` takes such a parameter. A breach of this table is `E0314`.

A plain or `mut` closure, and an `fn` parameter without `take`, may be passed only to a parameter whose type is written as `fn(..)`, never to one whose type is a type parameter. An `fn` parameter without `take` cannot be assigned (`E0305`).

No closure may move a value out of what it uses or holds (`E0307`), except a `take` closure written as the argument for a `take f: once fn(..)` parameter. `once fn` is allowed only as the type of a `take` parameter (`E0112`). Calling it moves it, so a second call is `E0301`. It can be passed on only to another `take f: once fn(..)` parameter.

**Patterns.** `match`, `if let` and `let ... otherwise` move out of a value that is not a place, such as a call that returns an owned value. On a place, a view, or a call that returns `view` or `maybe view`, they create views of the parts, with the sources of that place or call. After `mut`, as in `match mut x`, they create `mut view`s, and each name has its own part as source, so the parts of one case do not overlap. `match mut` needs a place that may be changed (`E0313`), or a call that returns `mut view` or `maybe mut view`. Such a call gives `mut view`s only after `mut`, otherwise plain views. Patterns look through `Box`. While an `if` guard of a `match` arm runs, the names in its pattern are only views. Values move out after the guard has said yes. From the start of the `match` until an arm is chosen, a `view` of the whole subject is in use, so a guard cannot change, move or drop any of it (`E0303`). Write `match take x` or `if let Some(y) = take x` to move the parts out of a variable. `take` moves the whole subject, whether or not the pattern fits, and parts without a name are dropped. A plain `let` without `otherwise` always moves.

Store positions instead: `Span(start, end)`, an index, or a `Key[T]`.

## 5. M4: views block their source

Each view has a set of **sources**, worked out inside one function. A parameter is a root of its own and its own source. Reading, assigning, passing or viewing a place that starts at a view counts as doing the same to every source of that view.

- `view p` has the source `p`. If `p` starts at another view, it has that view's sources, so a view of a view still blocks the original owner.
- A plain text literal and `embed` have no source, so a read-only view of them is always valid, also as a result.
- A function whose result is a `view`, `maybe view` or `each` cannot also have `! E` (`E0112`).
- A temporary value is a root of its own, which is dropped at the end of its statement. So `let t = s.to_upper().trim()` is `E0304`: give the text a name first.
- A view made from a `mut view` may read its sources. The `mut view` it came from cannot be used until the new view's last use.
- A call returning `view T from a, b` has the sources of the arguments passed for `a` and `b`.
- A call to an each function borrows **all** of its arguments, in their modes, until the loop ends, because the function is paused and still using them. This also holds for `each T` without a `from` list.
- Inside a function that returns `each mut view`, `yield p` counts as a change to `p`, because the loop body may change it.
- When a loop body leaves early, the each function runs its `defer` blocks and drops while the item may still be in use, for example in `return x`. So inside an each function, every yielded view counts as in use during all of its `defer` blocks and drops.
- Creating a `mut view p`, or passing `mut p`, counts as a change to `p`.
- A view chosen by `if` or `match` has the sources of every branch.

From its creation to its last use:

| Kind | Sources may be read | Sources may be changed, moved or dropped |
|---|---|---|
| `view` | Yes | No |
| `mut view` | No | No, except through this view |

**`defer`.** A `defer` block is checked as if its code were written at every exit it runs at. On `return e`, `e` is worked out first, then `defer` blocks and drops run together in reverse order. A returned view stays in use until they have all finished.

"Last use" follows control flow, not braces. A type whose drop runs code counts as used at the end of its scope.

## 6. M5: freezing

- `freeze e` takes a liquid `T` and gives an `ice T`. It takes constant time, except that a value stored in place is first moved to the heap.
- `h.share()` gives another handle and adds one to an atomic counter. The counter belongs to the whole structure.
- Dropping the last handle drops the value.
- A handle can be read like a `T`: fields, elements, methods and arguments that only read. Its views have the handle as their source.
- `thaw h` gives back a liquid `T`. If `h` is the only handle, nothing is copied. Otherwise it makes a deep copy, so `T` must implement `Clone`.

**Freezable types.** `T` must not contain a `Files`, socket, task group, raw pointer, arena value or closure. `Lock[T]`, `Atomic[T]` and `Channel[T]` can be frozen if `T` is `Sendable`. `Once[T]` can be frozen if `T` is `Sendable` and `Freezable`, because many tasks read it at the same time. These four are called **cells**, and they are the only frozen things that change. A cell in a `static` needs the same.

**Bounds for generic code.** Bodies are checked once from their bounds, so these properties are bounds as well. The compiler works them out for every type, and nobody can implement them by hand outside `unsafe`.

| Bound | Holds for | Needed by |
|---|---|---|
| `Freezable` | The types described above | `freeze`, everything read from outside inside `par for`, and the items of a `par for` without `mut` |
| `Sendable` | Everything except raw pointers, arena values, task groups, `fn` values and types that contain them | Captures of a task closure, `Channel`, `Lock`, and the items of a `par for` with `mut` |
| `NoArena` | Types that do not mention an arena | Everything a `take` closure holds, and everything put into a `Box[dyn Trait]` |
| `NoDrop` | Types whose drop does nothing, and collections in the same arena | Elements of an arena collection |

`fn freeze_any[T](take x: T) -> ice T` is an error until it says `[T: Freezable]`. In the same way, a generic function that puts a `T` into a `take` closure or a `Box[dyn Trait]` must say `[T: NoArena]`.

**Hidden contents.** An `fn` value and a `dyn Trait` do not show what is inside. So an `fn` value is never `Sendable` or `Freezable`. `dyn Trait` has a property only if the trait demands it, as in `trait Job: Sendable + NoArena`, and then every type that implements the trait must have it. Send a `Box[dyn Job]` where another language would send a function.

**No cycles.** A frozen value can only contain handles that existed before it was frozen, and it never changes. So handles cannot form a circle, and counting frees everything. The exception is a cell that is given a handle to its own structure: this leaks, but it is still memory safe. The compiler warns when a type allows it.

## 7. M6: tasks

```ice-part
tasks group {
    group.spawn(take || work(part))
}
```

- The `tasks` block does not end until every task has ended. Tasks cannot outlive it.
- `yield` is allowed only in the body of an each function itself, not in a closure, `par for` or `defer` inside it (`E0216`).
- A `take` closure sent to a task may hold only `Sendable` values: copies, moved values and `ice` handles, never views (`E0310`).
- The argument of `spawn` and `spawn_thread` is a `take` closure written there, or a named function. An `fn` value is `E0310`, because what it holds is not known.
- A `tasks` block has the type of its last expression. If a closure given to `spawn` can fail, the block can fail too and needs `?`. All such closures in one block have the same error type. A closure that uses `?` or `fail` gives a `Result[Unit, E]`, where `E` is the error type of the function around it, and its body gives `Unit`.
- If a task fails, the group asks the others to cancel, waits for them, and then fails with the first error.
- `par for mut x in mut xs { ... }` gives each thread separate elements. It works only on `[T]`, `List`, `Array` and integer ranges, and so on one column of a `Columns`, as in `par for mut x in mut c.name`, never on each functions, because only the built-in types guarantee that no element comes twice. The body can change `x`, can read outside places that are `Freezable` and that nobody changes, and cannot write anything else (`E0313`). `break`, `return` and `yield` in the body, and an each function after `in`, are `E0216`. `fail` and `?` stop the other threads after their current item and then fail with the first error. A loop has `mut` on both the item and the collection, or on neither.
- `Lock[T]` is used with a closure: `lock.with(|mut value| ...)`. The value cannot leave the closure because of M3.
- `group.spawn` runs a lightweight task that may move between threads. `group.spawn_thread` starts a thread of its own, for work that blocks or must stay on one thread.
- `Channel[T]` moves `Sendable` values between tasks. Sending takes the value.
- `static NAME: T = ...` allows only `Once[T]`, `Lock[T]`, `Atomic[T]` and `Channel[T]`, is never dropped, assigned or passed as `mut`, and is allowed only in packages with `unsafe = true`, because system callbacks need it. Everyone else passes state in.
- Atomics use sequentially consistent order in 1.0.

## 8. Arenas and pools

`arena a { }` opens a memory area that is freed at once when the block ends. Collections take it as a last type argument: `List[Node, a].new()`.

- Each `arena` block makes a new type. Two blocks with the same name are two types, and an inner one hides the outer name. The body of a `take` closure or a `par for` cannot name an arena, or an `A: Memory`, from outside it, not even as a type argument, and a function whose type arguments mention an arena cannot be used as a value (`E0311`).
- The name `a` is part of the type, and it does not exist outside the block. So no value whose type mentions `a` can leave, and nothing outside can hold one.
- A `take` closure's type does not show what it holds. So it cannot capture a value whose type mentions an arena, or a generic `A: Memory` (`E0311`). For the same reason such a value cannot become a `Box[dyn Trait]`. Passing it as a `dyn Trait` argument is fine, because that ends with the call.
- A function that works with any memory area is generic over it: `fn build[A: Memory](mut out: List[Node, A])`.
- Elements must be `NoDrop`. So ending an arena never runs per-object code.

`Pool[T]` stores values and gives out a `Key[T]`. A key is an index plus a generation number. Using a key after its value was removed gives `None`, never another value's data. A slot is retired when its generation number runs out.

## 9. Unsafe code

`unsafe` code must keep these promises. Breaking one is undefined behaviour.

1. Never read memory that is freed, out of bounds, misaligned or not initialised.
2. While a `mut` argument or `mut view` is live, reach its memory only through it.
3. Never change frozen memory outside cells.
4. Never create a value its type does not allow, such as a `Bool` that is 2 or a `Str` that is not UTF-8.
5. Never let a C function keep a pointer from a `mut` or read argument after the call. Give it a `Box` turned into a pointer, and turn it back exactly once.
6. Never let two threads reach the same memory at once if one writes, unless both use atomics.

The list is meant to be complete. Rust has not finalised its aliasing rules (E3), so Ice settles this early, while it is cheap.

## 10. Why this should be sound

This is an argument, not a proof. Fuzzing tests it. A mechanised proof is welcome after 1.0.

1. *No use after free.* Memory is freed when its owner is dropped or moved into something that drops it. Views are the only other way to reach it. M4 stops the owner from being dropped while a view is in use, and M3 stops a view from lasting where M4 cannot see it.
2. *No bad aliasing.* Two names for one place come only from views and arguments. M2 covers arguments and M4 covers views.
3. *No data races.* A task holds only copies, values it owns, and frozen handles (M6). Frozen memory changes only through cells (M5), which allow one writer at a time and hold only `Sendable` values.
4. *Local checking is enough.* A signature states everything a caller must know: the mode of each parameter and the `from` list. The callee is checked against the same signature.

**Weakest points, to test hardest:** moves in loops, conditional drops, views chosen by branches, views returned by generic methods, closures that borrow, `par for` disjointness, evaluation order of receivers, and every program in section 12.

## 11. Required errors

Each has a stable code, and the test suite must show each one firing and a similar valid program passing.

| Code | Message (`{}` is filled in) | Meaning |
|---|---|---|
| `E0301` | `{}` was already moved | Used after it was moved |
| `E0302` | `{}` is used twice in this call | `mut` or `take` argument overlaps another argument |
| `E0303` | cannot change `{}` while it is viewed, or: cannot read `{}` while a `mut view` of it is in use | Changed while a view is in use, or read while a `mut view` is in use |
| `E0304` | cannot move `{}` while it is viewed | Moved while a view is in use |
| `E0305` | a view cannot be stored here | View stored or captured where it can escape |
| `E0306` | the returned view may point to `{}`, which `from` does not name | Returned view is not covered by `from` |
| `E0307` | cannot move out of `{}` | Moved out of an element, a view or a frozen value |
| `E0308` | cannot change `{}`, because it is frozen | Changed a frozen value |
| `E0309` | {} cannot be frozen | Type cannot be frozen |
| `E0310` | {} cannot be sent to a task | Value cannot be sent to a task |
| `E0311` | `{}` cannot leave the arena `{}` | Value leaves its arena |
| `E0312` | write `{}` before this argument | Missing `mut` or `take` at the call |
| `E0313` | cannot change `{}`, because it is not `var` or `mut` | Changed something that is not `var` or `mut` |
| `E0314` | this closure cannot change `{}` | Closure changes something its kind does not allow |

## 12. Attack programs

A hostile review of the first draft found that its rules accepted these programs. The rules above now reject them, or make them stop safely. **Each one must become a test as soon as its features exist**, and new attacks are added here.

```ice-part
apply(mut xs, mut || xs.clear())            // E0302: the closure changes xs
let f = || xs[0]                        // E0305: a plain closure cannot be stored
let t = s.to_upper().trim()             // E0304: a view of a temporary value
tasks g { g.spawn(stored) }             // E0310: an fn value hides what it holds
for n in lengths(xs) { xs.clear() }     // E0303: xs is borrowed until the loop ends

let first = view xs
let second = view first[0]
xs.clear()                              // E0303: second still has the source xs
use_it(second)

let a = mut view ys
let b = mut view ys                     // E0303: a is still used below
collide(mut a, mut b)

par for mut x in mut twice(mut xs) { x += 1 }   // rejected: twice is an each function
write_into(mut xs[0], wipe(mut xs))     // accepted, and panics safely on xs[0]
```

```ice
struct Button { on_click: fn(mut Button) }
fn click(mut b: Button) { (b.on_click)(mut b) }               // E0302: the running closure is part of b
fn steal(mut f: fn()) -> fn() { replace(mut f, take || nothing()) }   // E0305: f may borrow
fn both(mut xs: List[Int], f: fn() -> Int) -> Int { xs.clear(); f() }
fn use_both(mut xs: List[Int]) { both(mut xs, || xs[0]) }     // E0302: the closure reads xs later
fn guard_changes(mut e: Cell) {
    match e {
        Text(_) if flip(mut e) => nothing()                   // E0303: e is in use until an arm is chosen
        Text(s) => show(s)
        Num(_) => nothing()
    }
}
fn part(take p: Node) {
    var b = Box.new(take p)
    use_up(take b)
    b.n = 2                                                   // E0301: b is empty
}
fn tuple(mut xs: List[Str], take s: Str) {
    (xs, xs[0]) = (List[Str].new(), s)                        // E0302: the two places overlap
}
fn stale(mut p: Pair) {
    let a = mut view p
    let b = mut view a.y
    let c = view b.x
    a = make()                                                // E0303: c still looks into p
    show(c)
}
```

```ice
copy struct P { x: Int }
fn bad(h: List[Int]) -> mut view Int from h { h[0] }          // E0313: h is not mut
fn dup(s: Str) -> Str { s }                                   // E0307: s is only a view
fn keep(take g: fn()) { g() }
fn twice(take f: once fn()) { f(); f() }                      // E0301: f is used up
fn hide_once(take f: once fn()) { keep(take f) }              // E0314: keep may call it again
fn give(s: Str) { run(|| s) }                                 // E0307: a closure cannot give s away
```

```ice
fn local(xs: [Int]) -> each view Int from xs {
    let n = 1
    yield n                                                   // E0306: n is not in xs
}

fn go(f: fn(fn())) { f(|| f(|| nothing())) }
fn pass_on(mut f: fn(fn())) { go(f) }                         // E0314: f may change things

fn hide[T: Run](take x: T) -> fn() { take || x.run() }        // E0311: T may be an arena value

fn items(mut xs: List[Int]) -> each view Int from xs {
    defer { xs.clear() }                // E0303: the item may still be in use
    yield xs[0]
}

fn own(take xs: List[Int]) -> each view Int from xs { yield xs[0] }   // E0306: xs is a take parameter

fn guard(take e: Shape) {
    match take e {
        Named(s) if consume(take s) => done()                 // E0307: s is only a view in the guard
        _ => show(e)
    }
}

fn many(mut xs: List[Files]) {
    par for f in xs { f.exists("a") }   // E0310: Files is not Freezable
}

fn both(take files: Files) -> ice Once[Files] { freeze Once[Files].new() }   // E0309
```

```ice
fn run_twice(mut f: fn(fn())) {
    f(|| f(|| nothing()))               // E0302: f is used again while it runs
}

fn escape() -> fn() -> Int {
    arena a {
        var xs = List[Int, a].new()
        xs.push(42)
        take || xs[0]                   // E0311: captures an arena value
    }
}

fn dangling(mut xs: List[Int]) -> view Int from xs {
    defer { xs.clear() }                // E0303: the returned view is still in use
    return xs[0]
}

fn bad_yield(mut xs: List[List[Int]]) -> each mut view List[Int] from xs {
    let old = view xs[0][0]
    yield xs[0]                         // E0303: the loop body may change xs[0]
    show(old)
}
```
