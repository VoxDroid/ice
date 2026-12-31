# Standard library

The exact names and signatures for 1.0. **If a function is not listed, it does not exist.** Do not add one. `T?` below is short for `Option[T]` in this table only.

Naming: `new` makes an empty value, `with_*` makes one with settings, `is_*` returns `Bool`, `to_*` makes a new value, `try_*` returns an `Option` or can fail where the plain name panics.

## Always available

| Type | Members |
|---|---|
| `Option[T]` | `is_some`, `is_none`, `or(take T) -> T`, `or_else(fn() -> T) -> T`, `or_fail(take E) -> T ! E`, `map(fn(take T) -> U) -> U?`, `and_then(fn(take T) -> U?) -> U?`, `take_out(mut self) -> T?` |
| `Result[T, E]` | `is_ok`, `is_error`, `ok -> T?`, `error -> E?`, `map`, `map_error`, `or(take T) -> T` |
| `Error` | `message -> Str`, `context(take Str) -> Error`, `cause -> maybe view Error` |
| `Box[T]` | `new(take T)`, `into(take self) -> T`. Reads and writes like a `T`. |
| Integers | `abs`, `pow(Int)`, `min`, `max`, `clamp`, `checked_add/sub/mul/div`, `count_ones`, `leading_zeros`, `trailing_zeros`, `rotate_left/right`, `to[U]`, `try_to[U]`, `wrap_to[U]`, constants `MIN`, `MAX` |
| Floats | `abs`, `floor`, `ceil`, `round` (half away from zero), `trunc`, `sqrt`, `sin`, `cos`, `tan`, `atan2`, `exp`, `ln`, `log2`, `log10`, `pow`, `mul_add`, `min`, `max`, `is_nan`, `is_finite`, `to_bits`, `from_bits`, `total_compare`, constants `INFINITY`, `NAN`, `EPSILON` |
| `Char` | `is_digit`, `is_letter`, `is_space`, `to_upper`, `to_lower`, `to_u32`, `from_u32 -> Char?` |
| Functions | `assert(Bool)`, `panic(Str) -> Never`, `debug(Str)`, which writes to the error output and is rejected by `ice build --release` (`E0216`), so finished programs cannot reach the outside world without a capability |

## `Str`

`len -> Int` (bytes), `is_empty`, `byte(Int) -> U8`, `bytes -> view [U8]`, `chars -> each Char`, `push(Char)`, `append(Str)`, `clear`, `contains(Str)`, `starts_with`, `ends_with`, `find(Str) -> Int?`, `split(Char) -> each view Str`, `split_text(Str) -> each view Str`, `split_once(Str) -> (Span, Span)?`, `lines -> each view Str` (accepts `\n` and `\r\n`, no empty last line), `trim`, `trim_start`, `trim_end` (each `-> view Str`), `replace(Str, Str) -> Str`, `to_upper`, `to_lower`, `repeat(Int)`, `parse[T] -> T ! ParseNumberError`, `slice(Span) -> view Str`, `from_utf8(take List[U8]) -> Str ! Utf8Error`.

`s[a..b]` slices by bytes and panics if a cut is not between characters. `s[i]` on text is an error: use `byte` or `chars`.

## `std.collections`

| Type | Members |
|---|---|
| `List[T]` | `new`, `with_capacity(Int)`, `len`, `is_empty`, `capacity`, `push(take T)`, `pop -> T?`, `first`, `last`, `get(Int)` (each `-> maybe view T`), `get_mut(Int) -> maybe mut view T`, `insert(Int, take T)`, `remove(Int) -> T`, `swap_remove(Int) -> T`, `replace(Int, take T) -> T`, `swap(Int, Int)`, `split_at(Int, mut f: fn(mut [T], mut [T]))`, `clear`, `truncate(Int)`, `reserve(Int)`, `append(take List[T])`, `extend([T])` for `T: Clone`, `sort`, `sort_by(fn(T, T) -> Ordering)` (both stable), `binary_search(T) -> Int?`, `contains(T)`, `reverse`, `each`, `each_mut`, `chunks(Int) -> each view [T]`, `drain -> each T` |
| `Map[K, V]` | `new`, `with_capacity`, `len`, `is_empty`, `get(K) -> maybe view V`, `get_mut(K) -> maybe mut view V`, `contains(K)`, `insert(take K, take V) -> V?`, `at_or_default(take K) -> mut view V`, `remove(K) -> V?`, `clear`, `each -> each view (K, V)`, `keys`, `values`, `values_mut` |
| `Set[T]` | `new`, `len`, `is_empty`, `insert(take T) -> Bool`, `contains(T)`, `remove(T) -> Bool`, `each`, `clear` |
| `Columns[T]` | `new`, `with_capacity`, `len`, `push(take T)`, `pop`, `swap`, `clear`, `get(Int) -> T` for `copy` types, `column.NAME -> view [F]`, `column_mut.NAME -> mut view [F]`, and `c[i].NAME` |
| `Pool[T]` | `new`, `len`, `add(take T) -> Key[T]`, `get(Key[T]) -> maybe view T`, `get_mut(Key[T]) -> maybe mut view T`, `remove(Key[T]) -> T?`, `each -> each view T`, `keys -> each Key[T]` |
| `Queue[T]` | `new`, `len`, `is_empty`, `push_back`, `push_front`, `pop_back`, `pop_front`, `front`, `back`, `each` |
| `Heap[T]` | `new`, `len`, `is_empty`, `push`, `pop` (largest first), `peek` |
| `OrderedMap[K, V]` | Same as `Map`, sorted by key, plus `range(K, K) -> each view (K, V)` |

## `std.compare`, `std.text`, `std.math`

`Equal: equals(Self) -> Bool`. `Order: compare(Self) -> Ordering`. `Ordering`: `Less`, `Equal`, `Greater`, with `then` and `reverse`. `Hash: hash(mut Hasher)`. `Clone: clone -> Self`. `Default: default -> Self`. `Show: show(mut Str)`. `From[T]: from(take T) -> Self`. `Span(start: Int, end: Int)`.

Floats print as the shortest text that reads back as the same number, always with `.0` or an exponent. Not-a-number prints as `NaN`, infinity as `inf`.

`std.math`: `gcd`, `lcm`, `PI`, `E`, `sum`, `sum_fast`.

## `std.sync`

`Lock[T]`: `new(take T)`, `with(mut f: fn(mut T) -> R) -> R`, and `try_with(mut f: ...) -> R?`, which gives `None` if it is locked. Locking it again inside `with` in the same task panics. `Once[T]`: `new`, `set(take T) -> Bool`, `get -> maybe view T`. `Channel[T]`: `new(Int)` with room for that many, `send(take T) -> Bool`, `receive -> T?` (`None` when closed and empty), `receive_for(Duration) -> T?`, `try_receive -> T?`, `close`. `Atomic[T]` for integers and `Bool`: `new`, `load`, `store`, `add`, `swap`, `compare_swap(old, new) -> Bool`. Task groups: `spawn(take f: once fn() -> R)`, `spawn_thread(take f: once fn() -> R)`, `cancel`, `is_cancelled`, where `R` is `Unit` or a `Result[Unit, E]`. Functions cannot be sent through a `Channel`: use a `Box[dyn Trait]` whose trait demands `Sendable`. `blocking(mut f: fn() -> R) -> R` marks a long C call, so other tasks keep running. `race`, `timeout(Duration, ...)`.

## `std.system`

Every capability has an in-memory version for tests.

| Type | Members |
|---|---|
| `System` | `files`, `net`, `clock`, `random`, `env`, `args`, `out`, `err`, `input`, `processes` |
| `Files` | `read(Str) -> List[U8]`, `read_text`, `write(Str, [U8])`, `write_text`, `append`, `exists`, `info(Str) -> FileInfo`, `list(Str) -> List[Str]` (sorted), `make_folder` (with parents), `remove`, `remove_folder(Str, all: Bool)`, `rename`, `copy`, `open(Str) -> Reader`, `create(Str) -> Writer`, `in_memory()`, `within(Str) -> Files`. All can fail with `FileError`. |
| `Out` | `text(Str) ! Error`, `line(Str) ! Error`, `flush() ! Error`, `in_memory()`, `captured -> Str` |
| `Clock` | `now -> Instant` (never goes back), `date -> DateTime` (UTC), `sleep(Duration)`, `fixed(DateTime)` |
| `Random` | `seeded(U64)`, `next -> U64`, `below(Int) -> Int`, `float -> F64`, `shuffle(mut [T])`, `bytes(mut [U8])`. Not for secrets, except `bytes` from the real system. |
| `Env` | `get(Str) -> Str?`, `each`, `in_memory()` |
| `Processes` | `run(Str, [Str]) -> Finished ! Error` with `code`, `out`, `err`. Never uses a shell. |
| `Net` | `connect(Str, Int) -> Connection`, `listen(Str, Int) -> Listener`, `udp`, `resolve`. Every call has a time limit, 30 seconds by default. |

## `std.http`, `std.json`, `std.csv`, `std.hash`

- `http.get(net, url) -> Response ! HttpError`, `http.send(net, take Request)`, `http.serve(net, address, take fn(Request) -> Response)`. HTTP/1.1 only and no TLS, so an `https` address gives `HttpError.NoTls`. Limits: 64 KiB of headers, 16 MiB of body, both changeable.
- `json.parse(Str) -> Value ! JsonError`, `json.write(Value) -> Str`, `json.decode[T]`, `json.encode`. Follows RFC 8259. Depth limit 128. Duplicate keys: error. Integers up to 64 bits stay exact.
- `csv.read(Str) -> each List[Str]`, `csv.write`. Follows RFC 4180.
- `hash.sha256([U8]) -> Array[U8, 32]`.

## `std.ops`, `std.simd`, `std.testing`

- `Add`, `Sub`, `Mul`, `Div`, `Rem`, `Neg`: one method each (`add(Self) -> Self` and so on).
- `Simd[T, N]` for `N` of 2, 4, 8, 16, 32 and 64: `splat`, `load([T])`, `store(mut [T])`, arithmetic through `std.ops`, `min`, `max`, `equal`, `less` (each gives a `Mask[N]`), `select`, `sum`, `any`, `all`, `bits`. It works on every target and uses the processor's vector instructions where they exist.
- `testing.check(mut f: fn(mut Tape))`: runs `f` with many random inputs and shrinks a failure to a small one. `Tape`: `int(Int, Int)`, `float`, `text(Int)`, `list(Int, ...)`, `pick([T])`.
- `testing.explore(start, next, holds)`: visits every reachable state of a small model and reports the shortest path to a state where `holds` is false.

## Official packages

These live in `packages/`, are versioned with Ice, and are added in `ice.toml` like any other. Each one's exact names are written in its `README.md` **before** its code, as the first step of its task card.

`log`, `args`, `regex`, `encoding`, `timezone`, `numbers`, `compress`, `tls`, `web`, `sql`, `media`, `window`, `draw`, `ui`, `gpu`, `terminal`, `service`, `windows`.
