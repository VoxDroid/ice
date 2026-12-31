# Standard library

The exact names and signatures for 1.0. **If a function is not listed, it does not exist.** Do not add one.

## How to read this

- The blocks are real Ice and are parsed in CI. To save space, each type's functions are written as if it were a `trait`. In the library they are ordinary functions of the type. Only these are real traits: `Equal`, `Order`, `Hash`, `Clone`, `Default`, `From`, `Show`, `FromText`, `Add` to `Neg`, `Json`, `Job`, `Handler` and `TaskResult`.
- A second block for the same type with a bound, such as `trait List[T: Order]`, lists functions that exist only if the bound holds.
- `Self` is the type itself. A function without `self` is called on the type: `List[Int].new()`.
- **Panics** are named after `//`. A function without such a note never panics, except for lack of memory and for a panic inside a closure it was given.
- Unless noted, a function that fails changes nothing.
- Names: `new` makes an empty value, `with_...` one with settings, `is_...` answers with `Bool`, `to_...` makes a new value, `try_...` gives `None` or fails where the plain name panics.

Everything in the next section can be used without `use`. The other headings name the module, so `List` is `std.collections.List`.

## Always available

```ice
enum Option[T] { None, Some(T) }
enum Result[T, E] { Ok(T), Err(E) }

trait Option[T] {
    fn is_some(self) -> Bool
    fn is_none(self) -> Bool
    fn or_value(take self, take other: T) -> T
    fn or_else(take self, mut f: fn() -> T) -> T
    fn or_fail[E](take self, take error: E) -> T ! E
    fn map[U](take self, mut f: fn(take T) -> U) -> Option[U]
    fn and_then[U](take self, mut f: fn(take T) -> Option[U]) -> Option[U]
    fn take_out(mut self) -> Option[T]                       // leaves None
}

trait Result[T, E] {
    fn is_ok(self) -> Bool
    fn is_error(self) -> Bool
    fn ok(take self) -> Option[T]
    fn error(take self) -> Option[E]
    fn or_value(take self, take other: T) -> T
    fn map[U](take self, mut f: fn(take T) -> U) -> Result[U, E]
    fn map_error[F](take self, mut f: fn(take E) -> F) -> Result[T, F]
}

trait Error {                                                // any error, as text with a history
    fn new(take message: Str) -> Error
    fn message(self) -> view Str from self
    fn context(take self, take message: Str) -> Error        // a new error whose cause is self
    fn cause(self) -> maybe view Error from self
}

trait Box[T] {                                               // reads and writes like a T
    fn new(take value: T) -> Box[T]
    fn into(take self) -> T
}

fn swap[T](mut a: T, mut b: T) { swap(mut a, mut b) }
fn replace[T](mut place: T, take value: T) -> T { replace(mut place, take value) }   // the old value
fn assert(condition: Bool) { }                               // panics if it is false
fn panic(message: Str) -> Never { panic(message) }
fn debug(message: Str) { }
```

`debug` writes a line to the error output. `ice build --release` rejects it (`E0220`), so finished programs cannot reach the outside world without a capability. `Error` implements `From[E]` for every `E: Show`: the message is its text. An `Error` prints as its message, then `: ` and its cause, and so on.

### Numbers

`Integer` stands for each integer type and `Float` for `F32` and `F64`. These two names exist only in this document. Every integer type also has the constants `MIN` and `MAX`, written `Int.MAX`. Every float type has `INFINITY`, `NAN` and `EPSILON`, the gap between 1.0 and the next number.

```ice
trait Integer {
    fn abs(self) -> Self                                     // panics for MIN of a signed type
    fn pow(self, exponent: Int) -> Self                      // panics on overflow or a negative exponent
    fn min(self, other: Self) -> Self
    fn max(self, other: Self) -> Self
    fn clamp(self, low: Self, high: Self) -> Self            // panics if low > high
    fn checked_add(self, other: Self) -> Option[Self]
    fn checked_sub(self, other: Self) -> Option[Self]
    fn checked_mul(self, other: Self) -> Option[Self]
    fn checked_div(self, other: Self) -> Option[Self]        // None for 0, and for MIN by -1
    fn count_ones(self) -> Int
    fn leading_zeros(self) -> Int
    fn trailing_zeros(self) -> Int
    fn rotate_left(self, by: Int) -> Self                    // by counts modulo the bit width
    fn rotate_right(self, by: Int) -> Self
    fn to[U](self) -> U                                      // panics if it does not fit
    fn try_to[U](self) -> Option[U]
    fn wrap_to[U](self) -> U                                 // keeps the low bits
}

trait Float {
    fn abs(self) -> Self
    fn floor(self) -> Self
    fn ceil(self) -> Self
    fn round(self) -> Self                                   // halves go away from zero
    fn trunc(self) -> Self
    fn sqrt(self) -> Self
    fn sin(self) -> Self
    fn cos(self) -> Self
    fn tan(self) -> Self
    fn atan2(self, x: Self) -> Self                          // self is y
    fn exp(self) -> Self
    fn ln(self) -> Self
    fn log2(self) -> Self
    fn log10(self) -> Self
    fn pow(self, exponent: Self) -> Self
    fn mul_add(self, factor: Self, add: Self) -> Self        // rounds once
    fn min(self, other: Self) -> Self                        // ignores one NaN
    fn max(self, other: Self) -> Self
    fn is_nan(self) -> Bool
    fn is_finite(self) -> Bool
    fn to_bits(self) -> U64                                  // U32 for F32
    fn from_bits(bits: U64) -> Self                          // U32 for F32
    fn total_compare(self, other: Self) -> Ordering          // the total order of IEEE 754
    fn to[U](self) -> U                                      // to an integer: cuts the fraction, panics for NaN or if it does not fit
    fn try_to[U](self) -> Option[U]
}

trait Char {
    fn is_digit(self) -> Bool                                // 0 to 9
    fn is_letter(self) -> Bool                               // Unicode property Alphabetic
    fn is_space(self) -> Bool                                // Unicode property White_Space
    fn to_upper(self) -> Str                                 // may be several characters
    fn to_lower(self) -> Str
    fn to_u32(self) -> U32
    fn from_u32(number: U32) -> Option[Char]
}
```

`to`, `try_to` and `wrap_to` work between all number types that this table allows: any integer to any integer, any integer to any float (rounding to the nearest), any float to any float, and any float to any integer (not `wrap_to`). `Bool` has `to[U]` to integers, giving 0 or 1.

### Text

```ice
trait Str {
    fn new() -> Str
    fn from_utf8(take bytes: List[U8]) -> Str ! Utf8Error
    fn len(self) -> Int                                      // bytes
    fn is_empty(self) -> Bool
    fn byte(self, at: Int) -> U8                             // panics out of bounds
    fn bytes(self) -> view [U8] from self
    fn chars(self) -> each Char
    fn push(mut self, char: Char)
    fn append(mut self, text: Str)
    fn clear(mut self)
    fn clone(self) -> Str
    fn contains(self, text: Str) -> Bool                     // every text contains ""
    fn starts_with(self, text: Str) -> Bool
    fn ends_with(self, text: Str) -> Bool
    fn find(self, text: Str) -> Option[Int]                  // the first byte
    fn split(self, at: Char) -> each view Str from self      // "a,,b" gives "a", "", "b", and "" gives ""
    fn split_text(self, at: Str) -> each view Str from self  // panics if at is empty
    fn split_once(self, at: Str) -> Option[(Span, Span)]
    fn lines(self) -> each view Str from self                // ends at \n or \r\n, no empty last line
    fn trim(self) -> view Str from self                      // removes characters with is_space
    fn trim_start(self) -> view Str from self
    fn trim_end(self) -> view Str from self
    fn slice(self, span: Span) -> view Str from self         // panics like s[a..b]
    fn replace(self, old: Str, new: Str) -> Str              // panics if old is empty
    fn to_upper(self) -> Str
    fn to_lower(self) -> Str
    fn repeat(self, count: Int) -> Str                       // panics if count is negative
    fn parse[T: FromText](self) -> T ! ParseError
}

trait FromText { fn from_text(text: Str) -> Self ! ParseError }   // all number types, Bool, Char, Str
@derive(Show, Equal) struct Utf8Error { pub at: Int }
@derive(Show, Equal) enum ParseError { Empty, Unexpected(at: Int), TooLarge }
```

`s[a..b]` gives a view of bytes `a` to `b` and panics if a cut is out of bounds or inside a character. `s[i]` on text is an error (`E0205`): use `byte` or `chars`. Numbers are parsed as in source, with an optional `-` and without `_` or type endings. Whitespace is not allowed.

### Pointers

Only in `unsafe`, except `of`, `null` and `is_null`.

```ice
trait Pointer[T] {                                           // a copy type, never Sendable
    fn of(items: [T]) -> Pointer[T]                          // the first item. Text for C must end in \\0.
    fn of_mut(mut items: [T]) -> Pointer[T]
    fn null() -> Pointer[T]
    fn is_null(self) -> Bool
    fn read(self) -> T                                       // T must be a copy type
    fn write(self, value: T)
    fn offset(self, items: Int) -> Pointer[T]
    fn from_box(take value: Box[T]) -> Pointer[T]
    fn into_box(self) -> Box[T]                              // exactly once for each from_box
}
```

### Handles

Every `ice T` has `fn share(self) -> ice T`. `thaw` and `freeze` are keywords.

## `std.compare`

```ice
@derive(Show, Equal) copy enum Ordering { Less, Equal, Greater }

trait Ordering {
    fn then(self, other: Ordering) -> Ordering               // other, if self is Equal
    fn reverse(self) -> Ordering
}

trait Equal { fn equals(self, other: Self) -> Bool }
trait Order: Equal { fn compare(self, other: Self) -> Ordering }
trait Hash: Equal { fn hash(self, mut hasher: Hasher) }
trait Hasher { fn write(mut self, bytes: [U8]) }             // a type, not a real trait
trait Clone { fn clone(self) -> Self }
trait Default { fn default() -> Self }
trait From[T] { fn convert(take value: T) -> Self }
```

All number types, `Bool`, `Char`, `Str`, and tuples, `List`, `Array`, `Option`, `Result` and `Box` of such types have `Equal`, `Order`, `Hash` and `Clone`, with two exceptions: floats have neither `Order` nor `Hash`. `Map` and `Set` have `Equal` and `Clone`. `ice T` compares its contents, and its `clone` is `share`. `false` is less than `true`, `None` than `Some`, and `Ok` than `Err`. Defaults are 0, `false`, empty text, empty collections and `None`.

These six traits, `Show`, `Default`, `Clone` and `From` can be used without `use`.

## `std.text`

```ice
trait Show { fn show(self, mut out: Str) }                   // adds the text to out

copy struct Span { pub start: Int, pub end: Int }            // from start up to but not including end
trait Span { fn len(self) -> Int }
```

`"${x}"` needs `Show`. Floats print as the shortest text that reads back as the same number, always with `.0` or an exponent. An exponent is used below `1e-5` and from `1e16` on, as in `1.5e-7`. Not-a-number prints as `NaN`, infinity as `inf` and `-inf`, and negative zero as `-0.0`. `F32` uses the digits that are enough for `F32`. A derived `Show` prints as the value would be written: `Point(x: 1.0, y: 2.0)`, `Circle(radius: 2.0)`, `[1, 2]`, `("a", 1)`. Text inside other values is printed with quotes and escapes, and text alone without.

## `std.collections`

Lengths and positions are `Int`. A negative capacity panics.

```ice
trait List[T] {
    fn new() -> List[T]
    fn with_capacity(capacity: Int) -> List[T]
    fn len(self) -> Int
    fn is_empty(self) -> Bool
    fn capacity(self) -> Int
    fn reserve(mut self, more: Int)
    fn push(mut self, take value: T)
    fn pop(mut self) -> Option[T]
    fn get(self, at: Int) -> maybe view T from self          // None if there is no such item
    fn get_mut(mut self, at: Int) -> maybe mut view T from self
    fn first(self) -> maybe view T from self
    fn last(self) -> maybe view T from self
    fn insert(mut self, at: Int, take value: T)              // panics if at > len
    fn remove(mut self, at: Int) -> T                        // panics out of bounds, keeps the order
    fn swap_remove(mut self, at: Int) -> T                   // panics out of bounds, moves the last item here
    fn replace(mut self, at: Int, take value: T) -> T        // panics out of bounds
    fn swap(mut self, a: Int, b: Int)                        // panics out of bounds
    fn split_at(mut self, at: Int, mut f: fn(mut [T], mut [T]))   // panics if at > len
    fn clear(mut self)
    fn truncate(mut self, len: Int)                          // does nothing if it is shorter
    fn append(mut self, take other: List[T])
    fn reverse(mut self)
    fn sort_by(mut self, mut f: fn(T, T) -> Ordering)        // stable
    fn items(self) -> each view T from self
    fn items_mut(mut self) -> each mut view T from self
    fn chunks(self, size: Int) -> each view [T] from self    // panics if size < 1, the last may be shorter
    fn drain(take self) -> each T
}
trait List[T: Clone] { fn extend(mut self, items: [T]) }
trait List[T: Equal] { fn contains(self, value: T) -> Bool }
trait List[T: Order] {
    fn sort(mut self)                                        // stable
    fn binary_search(self, value: T) -> Option[Int]          // any match, if the list is sorted
}

trait Map[K: Hash, V] {                                      // keeps the order of insertion
    fn new() -> Map[K, V]
    fn with_capacity(capacity: Int) -> Map[K, V]
    fn len(self) -> Int
    fn is_empty(self) -> Bool
    fn contains(self, key: K) -> Bool
    fn get(self, key: K) -> maybe view V from self
    fn get_mut(mut self, key: K) -> maybe mut view V from self
    fn insert(mut self, take key: K, take value: V) -> Option[V]   // the old value, which keeps its place
    fn at_or_insert(mut self, take key: K, take value: V) -> mut view V from self
    fn remove(mut self, key: K) -> Option[V]
    fn clear(mut self)
    fn items(self) -> each view (K, V) from self
    fn keys(self) -> each view K from self
    fn values(self) -> each view V from self
    fn values_mut(mut self) -> each mut view V from self
    fn drain(take self) -> each (K, V)
}
trait Map[K: Hash, V: Default] { fn at_or_default(mut self, take key: K) -> mut view V from self }

trait Set[T: Hash] {                                         // keeps the order of insertion
    fn new() -> Set[T]
    fn len(self) -> Int
    fn is_empty(self) -> Bool
    fn contains(self, value: T) -> Bool
    fn insert(mut self, take value: T) -> Bool               // false if it was there
    fn remove(mut self, value: T) -> Bool                    // true if it was there
    fn clear(mut self)
    fn items(self) -> each view T from self
}

trait Pool[T] {
    fn new() -> Pool[T]
    fn len(self) -> Int
    fn add(mut self, take value: T) -> Key[T]
    fn get(self, key: Key[T]) -> maybe view T from self
    fn get_mut(mut self, key: Key[T]) -> maybe mut view T from self
    fn remove(mut self, key: Key[T]) -> Option[T]
    fn items(self) -> each view T from self                  // by slot, not by age. The same for keys.
    fn keys(self) -> each Key[T]
}

trait Queue[T] {                                             // both ends are fast
    fn new() -> Queue[T]
    fn len(self) -> Int
    fn is_empty(self) -> Bool
    fn push_back(mut self, take value: T)
    fn push_front(mut self, take value: T)
    fn pop_back(mut self) -> Option[T]
    fn pop_front(mut self) -> Option[T]
    fn front(self) -> maybe view T from self
    fn back(self) -> maybe view T from self
    fn items(self) -> each view T from self
}

trait Heap[T: Order] {                                       // the largest comes first
    fn new() -> Heap[T]
    fn len(self) -> Int
    fn is_empty(self) -> Bool
    fn push(mut self, take value: T)
    fn pop(mut self) -> Option[T]
    fn peek(self) -> maybe view T from self
}

trait OrderedMap[K: Order, V] {                              // sorted by key
    fn new() -> OrderedMap[K, V]
    fn len(self) -> Int
    fn is_empty(self) -> Bool
    fn contains(self, key: K) -> Bool
    fn get(self, key: K) -> maybe view V from self
    fn get_mut(mut self, key: K) -> maybe mut view V from self
    fn insert(mut self, take key: K, take value: V) -> Option[V]
    fn remove(mut self, key: K) -> Option[V]
    fn clear(mut self)
    fn items(self) -> each view (K, V) from self
    fn range(self, low: K, high: K) -> each view (K, V) from self   // from low up to but not including high
}

trait Columns[T] {                                           // T is a struct
    fn new() -> Columns[T]
    fn with_capacity(capacity: Int) -> Columns[T]
    fn len(self) -> Int
    fn is_empty(self) -> Bool
    fn push(mut self, take value: T)
    fn pop(mut self) -> Option[T]
    fn swap(mut self, a: Int, b: Int)                        // panics out of bounds
    fn clear(mut self)
}
```

`Array[T, N]` and `[T]` have `len`, `is_empty`, `get`, `get_mut`, `first`, `last`, `swap`, `split_at`, `reverse`, `sort_by`, `sort`, `contains`, `binary_search`, `items`, `items_mut` and `chunks` of `List`.

For `Columns`, `c[i].name` is a place in one column, and `c.name` is the whole column as a place of type `[F]`, so `view c.name` lends it. If the struct has a field named like a function of `Columns`, `c.name()` is the function and `c.name` the column. `c[i]` alone can be read only if `T` is a copy type, and then gives a copy.

## `std.math`, `std.ops`, `std.simd`

```ice
const PI: F64 = 3.141592653589793
const E: F64 = 2.718281828459045
fn gcd(a: Int, b: Int) -> Int { gcd(a, b) }                  // never negative, panics if the result is 2^63
fn lcm(a: Int, b: Int) -> Int { lcm(a, b) }                  // never negative, panics on overflow
fn sum[T: Add + Default](xs: [T]) -> T { sum(xs) }           // from left to right
fn sum_fast(xs: [F64]) -> F64 { sum_fast(xs) }               // in any order, so the last digits may differ

trait Add { fn add(self, other: Self) -> Self }
trait Sub { fn sub(self, other: Self) -> Self }
trait Mul { fn mul(self, other: Self) -> Self }
trait Div { fn div(self, other: Self) -> Self }
trait Rem { fn rem(self, other: Self) -> Self }
trait Neg { fn neg(self) -> Self }
// All number types have these. Unsigned types have no Neg, floats no Rem. Simd has those of its T, item by item.

trait Simd[T, const N: Int] {                                // N is 2, 4, 8, 16, 32 or 64, T a number type
    fn splat(value: T) -> Simd[T, N]
    fn load(items: [T]) -> Simd[T, N]                        // panics if there are fewer than N
    fn store(self, mut items: [T])                           // panics if there are fewer than N
    fn min(self, other: Self) -> Self
    fn max(self, other: Self) -> Self
    fn equal(self, other: Self) -> Mask[N]
    fn less(self, other: Self) -> Mask[N]
    fn sum(self) -> T                                        // from the first to the last
}

trait Mask[const N: Int] {
    fn any(self) -> Bool
    fn all(self) -> Bool
    fn bits(self) -> U64                                     // the first is the lowest bit
    fn select[T](self, yes: Simd[T, N], no: Simd[T, N]) -> Simd[T, N]
}
```

## `std.sync`

```ice
trait Lock[T] {
    fn new(take value: T) -> Lock[T]
    fn with[R](self, mut f: fn(mut T) -> R) -> R             // waits. Panics if this task holds it already.
    fn try_with[R](self, mut f: fn(mut T) -> R) -> Option[R] // None if anyone holds it
    fn into(take self) -> T
}

trait Atomic[T] {                                            // T is an integer type or Bool
    const fn new(value: T) -> Atomic[T]
    fn load(self) -> T
    fn store(self, value: T)
    fn swap(self, value: T) -> T                             // the old value, as in the next two
    fn add(self, value: T) -> T                              // integers only, wraps
    fn compare_swap(self, old: T, new: T) -> Bool            // true if it was old and is now new
}

trait Once[T] {
    const fn new() -> Once[T]
    fn set(self, take value: T) -> Bool                      // false, and value is dropped, if it was set
    fn get(self) -> maybe view T from self
}

trait Channel[T] {
    const fn new(room: Int) -> Channel[T]                    // 0: each send waits for a receive. Panics if negative.
    fn send(self, take value: T) -> Bool                     // waits for room. false, and value is dropped, if closed
    fn receive(self) -> Option[T]                            // waits. None when closed and empty
    fn receive_for(self, limit: Duration) -> Option[T]       // None also after the time
    fn try_receive(self) -> Option[T]
    fn close(self)
}

trait Group {                                                // the name in: tasks name { }
    fn spawn[R: TaskResult](self, take f: once fn() -> R)
    fn spawn_thread[R: TaskResult](self, take f: once fn() -> R)
    fn cancel(self)
    fn is_cancelled(self) -> Bool
}

trait TaskResult { }                                         // only Unit and Result[Unit, E] where E has Show
fn cancelled() -> Bool { false }                             // true in a task that was cancelled. Ask in long loops.
fn blocking[R](mut f: fn() -> R) -> R { f() }                // other tasks go on during a long C call
fn race[T: Sendable](take jobs: List[Box[dyn Job[T]]]) -> Option[T] { None }
fn timeout[T: Sendable](limit: Duration, take job: Box[dyn Job[T]]) -> Option[T] { None }
trait Job[T]: Sendable + NoArena { fn run(self) -> Option[T] }
```

`Lock.new` and `Atomic.new` are `const fn`, so that `static` can use them.

`race` runs all jobs, returns the first result that is not `None`, cancels the others and waits for them. It gives `None` if none succeeds. `timeout` runs one job and gives `None` if the time is over. In a cancelled task, `send` gives `false`, `receive` and `receive_for` give `None`, and `sleep` returns at once. Calls of files, processes and the network fail: with an `Error` whose message is `cancelled`, or `FileError.Other(0, "cancelled")`. Everything else goes on as before, so a loop that never waits should ask `cancelled()`.

## `std.time`

```ice
copy struct Duration { nanos: Int }
trait Duration {
    fn seconds(count: Int) -> Duration                       // panics on overflow, as in the next two
    fn millis(count: Int) -> Duration
    fn nanos(count: Int) -> Duration
    fn to_seconds(self) -> F64
    fn to_millis(self) -> Int                                // cuts the rest
}

copy struct Instant { nanos: Int }                           // only for measuring time
trait Instant { fn since(self, earlier: Instant) -> Duration }   // panics if earlier is later

copy struct DateTime { pub year: Int, pub month: Int, pub day: Int, pub hour: Int, pub minute: Int, pub second: Int, pub nano: Int }
trait DateTime {                                             // always UTC, no leap seconds
    fn from_unix(seconds: Int) -> DateTime
    fn to_unix(self) -> Int
    fn parse(text: Str) -> DateTime ! ParseError             // RFC 3339, such as 2026-12-31T23:59:59Z
    fn add(self, time: Duration) -> DateTime
    fn weekday(self) -> Int                                  // 1 is Monday
}
```

`DateTime` shows as in RFC 3339. Instants and durations have `Add` and `Sub` where that makes sense: duration with duration.

## `std.system`

Every capability is a handle to the real system or to an in-memory version for tests. All of them are `Sendable` and none is `Freezable`. `clone` gives a second handle to the same thing.

```ice
struct System {
    pub files: Files, pub net: Net, pub clock: Clock, pub random: Random, pub env: Env, pub args: List[Str]
    pub out: Out, pub err: Out, pub input: Reader, pub processes: Processes
}

trait Files {
    fn read(self, path: Str) -> List[U8] ! FileError
    fn read_text(self, path: Str) -> Str ! FileError         // NotText if it is not UTF-8
    fn write(self, path: Str, bytes: [U8]) ! FileError       // makes the file or replaces its content
    fn write_text(self, path: Str, text: Str) ! FileError
    fn append(self, path: Str, bytes: [U8]) ! FileError
    fn exists(self, path: Str) -> Bool
    fn info(self, path: Str) -> FileInfo ! FileError
    fn list(self, path: Str) -> List[Str] ! FileError        // names only, sorted by bytes
    fn make_folder(self, path: Str) ! FileError              // with its parents, fine if it exists
    fn remove(self, path: Str) ! FileError                   // a file or an empty folder
    fn remove_all(self, path: Str) ! FileError               // a folder with its content, never follows links
    fn rename(self, old: Str, new: Str) ! FileError          // replaces a file, not a folder
    fn copy_file(self, old: Str, new: Str) ! FileError       // replaces a file
    fn open(self, path: Str) -> Reader ! FileError
    fn create(self, path: Str) -> Writer ! FileError         // empties an existing file
    fn within(self, folder: Str) -> Files ! FileError        // cannot be left through "..", links or full paths
    fn in_memory() -> Files                                  // empty
    fn clone(self) -> Files
}

copy struct FileInfo { pub size: Int, pub is_folder: Bool, pub is_link: Bool, pub changed: DateTime }
@derive(Show, Equal) enum FileError {
    NotFound(path: Str), Denied(path: Str), Exists(path: Str), NotAFolder(path: Str), IsAFolder(path: Str)
    NotText(path: Str), Full, Other(code: Int, message: Str)
}

trait Reader {                                               // reads in blocks, closes when dropped
    fn read(mut self, mut into: [U8]) -> Int ! Error         // how many bytes, 0 at the end
    fn read_line(mut self) -> Option[Str] ! Error            // without its line break, None at the end
    fn read_all(mut self) -> List[U8] ! Error
    fn from_bytes(take bytes: List[U8]) -> Reader
}

trait Writer {                                               // writes in blocks
    fn write(mut self, bytes: [U8]) ! Error
    fn write_text(mut self, text: Str) ! Error
    fn flush(mut self) ! Error
    fn close(take self) ! Error                              // dropping also writes, but hides errors
}

trait Out {
    fn text(self, text: Str) ! Error
    fn line(self, text: Str) ! Error                         // adds \n
    fn flush(self) ! Error                                   // also done at the end of the program
    fn in_memory() -> Out
    fn captured(self) -> Str                                 // everything written so far, only in memory. Panics otherwise.
    fn clone(self) -> Out
}

trait Clock {
    fn now(self) -> Instant                                  // never goes back
    fn date(self) -> DateTime
    fn sleep(self, time: Duration)
    fn fixed(at: DateTime) -> Clock                          // sleep moves it forward at once
    fn clone(self) -> Clock
}

trait Random {
    fn seeded(seed: U64) -> Random                           // SplitMix64, the same numbers in every version
    fn next(mut self) -> U64
    fn below(mut self, limit: Int) -> Int                    // evenly from 0 up to but not including limit. Panics if limit < 1.
    fn float(mut self) -> F64                                // from 0.0 up to but not including 1.0
    fn shuffle[T](mut self, mut items: [T])
    fn bytes(mut self, mut into: [U8])                       // good for secrets, except from seeded
}

trait Env {
    fn get(self, name: Str) -> Option[Str]                   // None also if it is not UTF-8
    fn in_memory(take values: Map[Str, Str]) -> Env
}

trait Processes {
    fn run(self, program: Str, args: [Str]) -> Finished ! Error   // waits. Never uses a shell.
}
struct Finished { pub code: Int, pub out: List[U8], pub err: List[U8] }   // code is -1 if a signal ended it
```

Paths are text with `/` on every system. On Windows, `\\` is accepted as well. A path is relative to the folder in which the program was started.

## `std.net`

```ice
trait Net {
    fn connect(self, host: Str, port: Int) -> Connection ! Error
    fn listen(self, address: Str, port: Int) -> Listener ! Error   // port 0 picks a free one
    fn udp(self, address: Str, port: Int) -> Udp ! Error
    fn resolve(self, host: Str) -> List[Str] ! Error
    fn with_limit(self, time: Duration) -> Net               // for each call. 30 seconds if not set
    fn in_memory() -> Net                                    // connects only to its own listeners
    fn clone(self) -> Net
}
trait Listener {
    fn accept(self) -> Connection ! Error                    // waits without a limit
    fn port(self) -> Int
}
trait Connection {                                           // closes when dropped
    fn read(mut self, mut into: [U8]) -> Int ! Error         // 0 at the end
    fn write(mut self, bytes: [U8]) ! Error                  // all of them
    fn peer(self) -> Str                                     // "192.0.2.1:80" or "[2001:db8::1]:80"
    fn close_writing(mut self) ! Error
}
trait Udp {
    fn send(self, address: Str, bytes: [U8]) ! Error
    fn receive(self, mut into: [U8]) -> (Int, Str) ! Error   // size and sender
    fn port(self) -> Int
}
```

## `std.http`

HTTP/1.1 without TLS. An `https` address gives `NoTls`. The package `web` has the rest.

```ice
struct Request { pub method: Str, pub url: Str, pub headers: List[(Str, Str)], pub body: List[U8] }
struct Response { pub status: Int, pub headers: List[(Str, Str)], pub body: List[U8] }
struct Limits { pub headers: Int, pub body: Int }            // 65536 and 16777216 bytes if not set
@derive(Show) enum HttpError { NoTls, BadUrl, BadResponse(why: Str), TooLarge, Failed(why: Str) }

fn get(net: Net, url: Str) -> Response ! HttpError { get(net, url)? }
fn send(net: Net, take request: Request, limits: Limits) -> Response ! HttpError { send(net, take request, limits)? }
fn serve(take listener: Listener, limits: Limits, take handler: Box[dyn Handler]) ! Error { serve(take listener, limits, take handler)? }

trait Handler: Sendable + Freezable + NoArena { fn answer(self, request: Request) -> Response }
```

`serve` answers several requests at once and ends when its task is cancelled. Redirects are not followed. Names of headers are compared without regard to case. A bad request is answered with 400, 413 or 431 and never reaches the handler.

## `std.json`, `std.csv`, `std.hash`

```ice
@derive(Show, Equal, Clone) enum Value {
    Null, Bool(Bool), Int(Int), Float(F64), Text(Str), List(List[Value]), Object(Map[Str, Value])
}
@derive(Show, Equal) struct JsonError { pub at: Int, pub message: Str }

fn parse(text: Str) -> Value ! JsonError { parse(text)? }    // RFC 8259, depth at most 128
fn write(value: Value) -> Str { write(value) }               // no spaces, keys in their order
fn write_pretty(value: Value) -> Str { write(value) }        // two spaces for each level
fn decode[T: Json](text: Str) -> T ! JsonError { decode(text)? }
fn encode[T: Json](value: T) -> Str { encode(value) }
trait Json {
    fn to_json(self) -> Value
    fn from_json(value: Value) -> Self ! JsonError
}
```

A number without `.` or exponent that fits 64 bits is `Int`, everything else `Float`. Writing `NaN` or infinity gives `null`. The same key twice is an error. A derived `Json` writes a struct as an object, an enum case without data as text, and one with data as an object with one key. When reading, unknown keys are ignored, and a missing key is an error unless the field is an `Option`.

```ice
fn read(text: Str) -> each List[Str] { yield [text.clone()] }   // RFC 4180. A quote that is never closed ends with the text
fn write_rows(rows: [List[Str]]) -> Str { "" }
fn sha256(bytes: [U8]) -> Array[U8, 32] { sha256(bytes) }
```

## `std.testing`

```ice
trait Bench { fn run[R](mut self, mut f: fn() -> R) }        // measures f, called once in each @bench function
trait Tape {                                                 // random input that can be made simpler
    fn int(mut self, low: Int, high: Int) -> Int             // both ends included
    fn float(mut self) -> F64                                // any float, also NaN and infinity
    fn bool(mut self) -> Bool
    fn text(mut self, longest: Int) -> Str                   // characters
    fn pick[T](mut self, items: [T]) -> view T from items    // panics if it is empty
}
fn check(mut f: fn(mut Tape)) { }                            // 100 inputs. Each runs in a process of its own
fn check_many(count: Int, mut f: fn(mut Tape)) { }
fn explore[S: Hash + Clone + Show](take start: List[S], mut next: fn(S) -> List[S], mut holds: fn(S) -> Bool, most: Int) { }
```

`check` looks for an input with which `f` panics, makes it as simple as it can, and panics with it. `explore` visits every state that can be reached from `start`, in order of distance, and panics with the shortest path to a state where `holds` is false, or if there are more than `most` states.

## Official packages

These live in `packages/`, are versioned with Ice, and are added in `ice.toml` like any other. Each one's exact names are written in its `README.md` **before** its code, as the first step of its task card.

`log`, `args`, `regex`, `encoding`, `timezone`, `numbers`, `compress`, `tls`, `web`, `sql`, `media`, `window`, `draw`, `ui`, `gpu`, `terminal`, `service`, `python`, `windows`.
