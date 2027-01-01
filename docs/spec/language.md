# Ice language reference

Version 0.1. Syntax is defined by [grammar.lark](grammar.lark), which wins if this text disagrees with it. Memory rules are in [memory.md](memory.md). "Must" marks a rule that needs a test.

## 1. Programs

A **package** is a folder with an `ice.toml` and a `src/` folder. Each `.icy` file is a module named by its path: `src/net/http.icy` is `net.http`. A program starts at `fn main` in `src/main.icy`. It takes `mut sys: System` or nothing. A library starts at `src/lib.icy`.

- `use a.b.C` brings a name in. `use a.b.{C, D}` brings in several. There are no wildcard imports. The last part may be a module: after `use std.json`, write `json.parse(text)`. A path in code must start with a name that is in scope.
- `use` looks first in the package itself, then for a package with the name of the first part: `std`, or one from `ice.toml`. `pub use` also makes the name available to others under this module.
- Everything is private to its module unless marked `pub`. `pub` before `impl`, `test` or an `extern` block is `E0112`. A field without `pub` can be read, written and named in `Point(x: ...)` or a pattern only inside its module.
- Modules must not import each other in a circle. The compiler reports the whole circle.
- These can be used without `use`: the types `Bool`, `Char`, `Unit`, `Never`, `Str`, `Array`, all number types, and what stands under "Always available" and "`std.compare`" in [std.md](std.md). `List` and the other collections need `use std.collections...`. A definition or `use` of the same name hides them.

## 2. Text

### 2.1 Characters

Source is UTF-8. Names use ASCII letters, digits and `_`, and cannot start with a digit. Tabs are allowed and the formatter turns them into four spaces.

### 2.2 Literals

| Kind | Examples | Default type |
|---|---|---|
| Integer | `42`, `1_000`, `0xFF`, `0b1010`, `7u8`, `0xFFu8` | `Int`, unless the context fixes another integer type |
| Float | `1.5`, `2.0e-3`, `1.5f32` | `F64`, unless the context fixes `F32` |
| Text | `"hi ${name}\n"` | `Str`. A plain literal does not allocate, its bytes are part of the program, and changing it copies them first. With `${...}` it builds a new `Str`. |
| Character | `'a'`, `'\u{2744}'` | `Char` |

The edge cases:

| Written | Result |
|---|---|
| `0x`, `0b`, `0x_`, `0xG` | `E0005`: no digit follows the prefix |
| `12abc`, `0b12`, `1e5`, `1f32`, `1.5x` | `E0006`: whatever letters, digits and `_` follow the number and are not a known ending are named as the ending. A float always has a `.` with digits on both sides. |
| `1_000_`, `1__0` | Allowed. `_` means nothing. |
| `\x80` and above, `\u{}`, `\u{110000}`, `\u{D800}` | `E0003`: `\x` takes two digits up to `7F`, and `\u{...}` one to six digits that name a character |
| `''`, `'ab'` | `E0004` |
| A quote without its partner on the same line | `E0002`, for text and for characters |
| `$` without `{` | A plain `$` |

Escapes are `\n \r \t \0 \\ \" \' \$ \x7F \u{...}`. A literal that does not fit its type is a compile error. `-128i8` is checked as one value. Text inside `${...}` is an expression without quotes or braces. The compiler parses it separately, since the grammar sees one string token. In a pattern, in the name of a `test` and after `extern`, `${` is the error `E0106`, and `\${` gives the plain characters. Write `(t.0).1` for nested tuples, because `0.1` is a float.

### 2.3 Newlines

A newline ends a statement when **all** of these hold:

1. The innermost open bracket is not `(` or `[`.
2. The last token is a name, `_`, a literal, `true`, `false`, `self`, `return`, `break`, `continue`, `)`, `]`, `}` or `?`.
3. The next token does not begin with `.` and is not `else` or `otherwise`. Comments and empty lines are skipped to find it.

So a line can end with an operator or start with `.`. A `;` can also be written by hand.

```ice-part
let total = first +
    second
let name = user
    .profile()
    .name()
```

## 3. Types

| Type | Meaning | Copies by itself |
|---|---|---|
| `Bool`, `Char`, `Unit` | | yes |
| `Int` | 64-bit signed. Used for sizes and indexes. | yes |
| `I8 I16 I32 I64`, `U8 U16 U32 U64` | `Int` and `I64` are the same type | yes |
| `F32`, `F64` | IEEE 754 | yes |
| `Str` | Owned UTF-8 text | no |
| `Array[T, N]` | `N` values stored in place | if `T` does |
| `List[T]`, `Map[K, V]`, `Set[T]` | Growable, owned | no |
| `Columns[T]` | A list stored field by field | no |
| `(A, B)` | Tuple | if all parts do |
| `[T]` | Contiguous sequence. Only as a parameter or behind `view`. | no |
| `ice T` | Frozen `T` | no, use `.share()` |
| `Box[T]` | One owned value on the heap | no |
| `Option[T]`, `Result[T, E]` | | if all parts do |
| `fn(A) -> B` | Function or closure parameter | no |

- Sizes and indexes are `Int`. A negative index fails the same single check as one that is too large.
- There are no silent conversions, except that a `Never` fits every type. `x.to[U8]()` stops the program if the value does not fit. `x.try_to[U8]()` returns an `Option`. `x.wrap_to[U8]()` cuts it.
- **Copy types** are the ones marked "yes" above, `Key[T]`, `Span`, `Ordering`, `Duration`, `Instant`, `DateTime`, `FileInfo`, `Pointer[T]`, `Simd`, `Mask`, C function types, and types declared with `copy`. A `copy` type may not contain a type parameter, and in a generic body a value of type `T` is never a copy type.
- `[T]` and `dyn Trait` are allowed only as the type of a parameter, behind `view`, and `dyn` also in `Box`. Elsewhere they are `E0112`. A type parameter never stands for them, and a parameter of such a type cannot be assigned or swapped as a whole (`E0112`).
- `[a, b, c]` is an `Array[T, 3]` where one is expected, and otherwise a `List[T]`. An empty `[]` needs a type from its surroundings, otherwise `E0206`.
- Number literals take their type from where they are used. If nothing decides it, they are `Int` or `F64`.
- The compiler may reorder struct fields. `@layout(c)` fixes the C order.

## 4. Data

```ice
@derive(Equal, Hash, Show)
pub struct User {
    pub name: Str
    age: U8
}

copy struct Point { x: F64, y: F64 }

enum Shape {
    Circle(center: Point, radius: F64)
    Box(Point, Point)
    Nothing
}
```

- Build a struct like a call, with every field named: `Point(x: 1.0, y: 2.0)`.
- `copy struct` and `copy enum` are copied instead of moved. Every part must be a copy type.
- `@derive` works with `Equal`, `Order`, `Hash`, `Show`, `Default`, `Clone` and `Json`. It is built into the compiler. `Default` cannot be derived for an enum (`E0409`). An unknown attribute, or one in the wrong place, is `E0112`.
- `Option[ice T]` and `Option[List[T]]` must take no more space than the value alone.

## 5. Functions

```ice
fn read_it(x: Str) -> Int { x.len() }
fn change_it(mut x: Str) { x.push('!') }
fn use_it_up(take x: Str) -> Str { x }
fn longer(a: Str, b: Str) -> view Str from a, b { if a.len() >= b.len() { a } else { b } }
```

- The last expression of a block is its value, unless a `;` that was written by hand follows it.
- In a function with `! E`, the body and `return` give a `T`, which becomes `Ok`. Giving a `Result` there is `E0205`: write `f()?`.
- Parameters are read-only unless marked. Callers repeat the mark: `change_it(mut s)`, `use_it_up(take s)`. A method's receiver is the exception: `s.push('!')`. The mark is needed only for places. [memory.md](memory.md) section 2 has the exact rule.
- `self` stands first in a method. `x.f(a)` means `T.f(x, a)`, with the mode that `f` gives to `self`. Positional arguments come before named ones, otherwise `E0112`.
- A `copy` argument is passed by value.
- `-> view T from a` returns a view into `a`. The names after `from` are the only places it may point to.
- `-> maybe view T from a` is for lookups that may find nothing. The body gives `Some(place)`, `None`, or a call that itself returns a `maybe view` into the same sources. The caller can only test it, `match` it, use `otherwise`, or call `.clone()` to get an `Option[T]`.
- `-> mut view T from a` lends a place to change: `counts.at_or_default(take key) += 1`. A library must not return an object that holds a view, such as the "entry" or "iterator" objects of other languages.
- `-> each T` and `-> each view T from a` are **each functions**. They `yield` items to a `for` loop, and can only be called in the head of one.
- Arguments are evaluated left to right, and places are borrowed after that. See [memory.md](memory.md), section 3. Parameters may have constant defaults, and callers may name arguments.
- A `const` holds numbers, `Bool`, `Char`, text, and tuples, arrays, structs and enums made of these. Anything else, and constants that need each other in a circle, are `E0501`.
- `const fn` can run at compile time. It cannot use capabilities, `unsafe` or tasks. It stops with an error after a step limit.

```ice
fn evens(items: [Int]) -> each view Int from items {
    for i in 0..items.len() {
        if items[i] % 2 == 0 { yield items[i] }
    }
}
```

**Closures** are `|x| x + 1`. A plain closure borrows what it uses, so it can only be written as an argument and called or passed on by the function that receives it. `mut |x| ...` is one that changes what it uses. `take || ...` takes what it uses, so it can be stored or sent to a task. [memory.md](memory.md) section 4 has the exact rules. A function type that can fail is written with `Result`: `fn() -> Result[Int, Error]`.

## 6. Statements and expressions

```ice-part
if let Some(user) = find(id) { greet(user) }

let Some(first) = items.first() otherwise { return 0 }

let size = match shape {
    Circle(radius: r) if r > 100.0 => "big"
    Circle(radius: _) | Box(_, _) => "small"
    Nothing => "none"
}

let name = match take user {
    Member(name: n, since: _) => n
    Guest => "guest"
}

for item in items { show(item) }
for mut item in mut items { item.count += 1 }
for i in 0..10 { step(i) }
```

- `for x in e` calls `e.items()`, and `for mut x in mut e` calls `e.items_mut()`, unless `e` is a range or itself a call to an each function.
- A range is not a value. `a..b` stops before `b` and `a..=b` includes it. Both are allowed only after `in` and inside `[ ]`, otherwise `E0112`. If `a` is larger than `b`, a loop does nothing and a slice panics.
- What can stand left of `=` and `+=`: a name, a field, an element, or a call that returns a `mut view`. For `=` also a tuple of these. Everything else is `E0105`. The loop body is compiled into the each function as a borrowed closure, so no iterator object exists and nothing has to store a view. `break`, `return` and `fail` in the body end the each function and drop its variables.
- `match` must cover every case. A missing case is an error that lists it.
- Matching on a variable views its parts. `match take x` moves them out, and `match mut x` lets the arms change them. The same words work after `if let P =` and before `otherwise`.
- In a pattern, a name alone that is a case of the matched enum means that case. Any other name is new and holds the value. In expressions, a case is written with its type, `Shape.Nothing`, except `Some`, `None`, `Ok` and `Err`.
- A pattern may leave out fields of a struct or case only by naming the others and ending with `_`: `Point(x: a, _)`.
- `if`, `match`, `loop`, `do`, `arena` and `tasks` are expressions.
- Conditions must be `Bool`.
- `defer { ... }` runs when the scope ends, together with drops, newest first, including after `fail`. `return e` works out `e` before that. It does not run after a panic.
- `par for` runs its body on several threads. See [memory.md](memory.md), section 7.

**Operators**, loosest first: `..`, `or`, `and`, `not`, comparisons, `|`, `^`, `&`, shifts, `+ -`, `* / %`, prefix, postfix. Comparisons do not chain, so this is rejected:

```ice-bad
fn wrong(a: Int, b: Int, c: Int) -> Bool { a < b < c }
```

Every operator once:

```ice-part
let numbers = -a + b - c * d / e % f
let wrapping = a +% b -% c *% d
let saturating = a +| b -| c *| d
let bits = ~a & b | c ^ d << 2 >> 1
let logic = not a == b and c != d or e < f or g <= h or i > j or k >= l
x += 1; x -= 1; x *= 2; x /= 2; x %= 3
x &= 1; x |= 2; x ^= 3; x <<= 1; x >>= 1
```

Both sides have the same type, and a wrong type is `E0205`:

| Operators | Accepted types |
|---|---|
| `+ - * /`, prefix `-` | Numbers, but prefix `-` not for unsigned types. Also types with the traits of `std.ops`. |
| `%`, `+%` and `+\|` and the like, `& \| ^ ~`, `<< >>` | Integers. The shift amount is an `Int`. |
| `== !=` | Types with `Equal` |
| `< <= > >=` | Numbers, and types with `Order` |
| `and or not` | `Bool`. The right side is worked out only if it is needed. |

| Operation | Rule |
|---|---|
| `+ - *` | Panics on overflow, in every build |
| `+% -% *%` | Wraps |
| `+\| -\| *\|` | Saturates |
| `/ %` | Rounds toward zero. Panics on zero, and on the smallest value divided by -1. |
| Shifts | Panics if the amount is negative or not below the bit width |
| Float operations | IEEE 754, never reordered. `sum_fast()` allows reordering for one sum. |
| `==` | Needs `Equal`. Floats have `==` but not `Hash`. |

## 7. Generics and traits

```ice
trait Store {
    type Item
    fn get(self, at: Int) -> Option[Item]
    fn is_empty(self) -> Bool { self.get(0).is_none() }
}

struct Wrapper[T: Clone + Show, const N: Int] {
    items: Array[T, N]
}
```

- Bodies are checked once, using only the bounds. An error never appears inside a library because of the caller's type.
- Each used combination of types is compiled separately. Combinations with identical machine code may be merged.
- Inside `trait` and `impl`, `Self` is the type that implements it, and `Item` alone means `Self.Item`. Elsewhere `Self` is `E0201`.
- The type `Item` of a type parameter `S: Store` is written `S.Item`.
- An `impl` of a trait has exactly the functions of the trait, with the same signatures, and may leave out those with a body. Otherwise `E0404`.
- An `impl` must be in the module's package of either the trait or the type. Two that overlap are an error.
- Method lookup order: the type's own methods, then traits in scope. A tie is an error.
- `dyn Shape` stands for any type that implements `Shape`, chosen while the program runs. It is allowed only as a parameter (`x: dyn Shape`) and in a `Box[dyn Shape]`. The trait, and every trait it demands, may not have generic methods, `const` parameters, associated types, functions without `self`, or `Self` anywhere except as the receiver (`E0112`).
- `@derive_rule` marks a `const fn` that receives an `ItemInfo` (names, fields, attributes, types as written) and returns Ice source for new `impl` items. It runs in the interpreter without capabilities, sees nothing outside the item, and its result is cached. `ice expand` shows it. This is the only form of user-written code generation.

## 8. Failure

There are two kinds, and they never mix.

| | Expected failure | Bug |
|---|---|---|
| Written as | `-> T ! E`, `fail e`, `?` | `panic("...")`, failed check |
| Example | File missing, bad input | Index out of range, overflow |
| Effect | Normal return value | Message, stack trace, the process ends |
| Can be caught | Yes, it is a `Result[T, E]` | No |

- `?` works on a `Result` and on a call that can fail. It gives the value, or leaves the nearest function or `take` closure with the error. If that function has no `! E` and returns no `Result`, it is `E0410`.
- `fail e` and `?` convert the error if the function's error type implements `From` for it. `Error` accepts any error that has `Show`.
- Ignoring a `T ! E` result is a compile error.
- **A panic ends the process.** Nothing in the program can observe memory afterwards. So the optimiser may run a check early, provided no output, input, `Lock` or `unsafe` action between the two points is skipped or added (D8).

## 9. Capabilities

`main` receives `sys: System`, which holds `files`, `net`, `clock`, `random`, `env`, `args`, `out`, `err`, `input` and `processes`. A function can use one only if it is passed in.

```ice
fn load(files: Files, path: Str) -> Config ! Error {
    parse(files.read_text(path)?)
}
```

Tests pass in fakes such as `Files.in_memory()`. No library can reach the outside world behind the caller's back, except through `unsafe`.

## 10. Unsafe and C

```ice
extern "c" {
    fn strlen(text: Pointer[U8]) -> U64
}
```

- `unsafe { }` allows raw pointers, `extern` calls and `get_unchecked`. It does not turn off any other check.
- Every `unsafe` block needs a `// SAFETY:` comment, or the compiler reports an error.
- A package must set `unsafe = true` in `ice.toml` to contain `unsafe`. `ice tree --unsafe` lists such packages.
- The rules that unsafe code must keep are in [memory.md](memory.md), section 9.

**C and other systems**

```ice
@link(name: "user32", kind: "system")
extern "c" {
    fn MessageBeep(kind: U32) -> I32
}

@layout(c)
copy struct Point32 { x: I32, y: I32 }

extern "c" fn on_event(code: I32, data: Pointer[U8]) {
    // C can call this. A panic in it ends the process, as everywhere.
}
```

- `extern "c" fn(I32) -> I32` is the type of a C function pointer. Only named `extern "c"` functions fit it, never closures.
- `@layout(union)` puts all fields at the same place. Every field must have a copy type (`E0112`). Reading, viewing, matching or passing a field as `mut` needs `unsafe`.
- `embed("file")` puts a file's bytes into the program and gives a view of them that is always valid: `let icon = view embed("icon.png")` is a `view [U8]`. The path is a literal, relative to the source file.

**Contracts.** `@requires(n > 0)` and `@ensures(result >= n)` on a function are checked in `ice run` and `ice test`. In release builds they are checked only with `--contracts`. They must not have side effects, and they are not proofs.

```ice
@requires(cents > 0)
@ensures(result > 0)
fn with_fee(cents: Int) -> Int { cents + cents / 100 + 1 }
```

## 11. Tests

`test "name" { }` blocks sit next to the code and run with `ice test`. A `test` block is like a function with `! Error`: `?` and `fail` work in it, and a failure fails the test. `assert(a == b)` shows both values when it fails. Two tests in one module with the same name are `E0203`. A function `@bench fn name(mut bench: Bench)` is a benchmark for `ice bench`, see `std.testing`.

## 12. Small questions, settled

| Question | Answer |
|---|---|
| Can a type contain itself? | Only through `Box[T]`, `List[T]`, `Map` or `Pool`: `enum Tree { Leaf, Node(Box[Tree], Box[Tree]) }`. Otherwise `E0215`. |
| Global variables? | `const` for fixed values. `static` only as described in memory.md section 7. Otherwise pass state in. |
| Can a name be declared again? | Yes, `let x = ...` may hide an earlier `x`, also in the same block. |
| Type aliases? | `type Name = List[Int]`. It is another name for the same type. |
| Can operators be overloaded? | Only `==` and `!=` through `Equal`, and `<` and the like through `Order`. Arithmetic goes through the traits `Add`, `Sub`, `Mul`, `Div`, `Rem` and `Neg` in `std.ops`, for number-like types such as vectors, matrices and decimals. Both sides are read, not taken. |
| What is the type of `return`, `fail`, `panic`, `break`? | `Never`, which fits any type. |
| What does a block without a last expression give? | `Unit` |
| `if` without `else`? | Has type `Unit`. |
| What does `loop` give? | The value of its `break`. `while` and `for` always give `Unit`. |
| Named loops, so `break` can leave two? | No. Put the loops in a function and `return`. |
| How long is a string literal's life? | The whole program. It never allocates. |
| What does `main` return? | `Unit`, or `! Error`. A failure prints `error: ...` and exits with 1. |
| Are tail calls guaranteed? | No. |
| Order of evaluation in struct and list literals? | As written, left to right. |
| Can methods be used as values? | Write a closure: `|x| x.name()`. |
| Comments? | `//` only. `///` before an item is its documentation, in Markdown. No block comments. |
| Conditional compilation? | `@target(os: "windows")` on an item. Values: `linux`, `macos`, `windows`. Also `arch: "x86_64"` or `"aarch64"`. |
| Integer division of negatives? | Toward zero: `-7 / 2` is `-3` and `-7 % 2` is `-1`. |
| Float comparison with `NaN`? | As IEEE 754: `==` is false. Floats have no `Order`. Use `total_compare`. |
| A block that must be `Unit` ends with another value? | In a function without `->`, a loop body, an `if` without `else` and a `test`, that value is dropped as if a statement stood there. |
| Unused results? | Ignoring a value that can fail is an error. Ignoring the value of an expression that is not a call and not `Unit` is `W0001`. The value of a call may be ignored. |
| Which words are reserved? | Every word in quotes in `grammar.lark`. |
