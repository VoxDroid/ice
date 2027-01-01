# Exact reference

Look here before you invent a name, number or format. If it is not here, not in `docs/spec/` and not in the code, it is **undecided**: follow [no-guessing.md](no-guessing.md).

## 1. Limits

| Thing | Limit | When exceeded |
|---|---|---|
| Source file | 16 MiB | `E0009` |
| Depth of a token: how many of these stand around it: `( )`, `[ ]`, `{ }`, a prefix operator, a closure, and the part between `if` or `match` and its `{`. In a chain such as `a + b + c`, `a.b.c` or `if … else if …`, each operator, step or `else` after it counts too, so `a` has depth 2. | 256 | `E0110` |
| Parameters of a function, fields of a struct or tuple | 255 | `E0111` |
| Cases of an enum | 65,535 | `E0111` |
| Steps of one constant evaluation | 10,000,000 | `E0502` |
| Depth of generic specialisation | 128 | `E0408` |
| Errors and warnings shown in one run | 50 together, then a line `and N more`. With `--json`, all of them. | |
| Stack of the main thread, of a thread from `spawn_thread`, and of a task until 8.6 | 8 MiB, set when linking on Windows | Stack overflow message, exit 101 |
| Calls inside each other in the interpreter | 100,000 | Same message |
| Size of one value or allocation | 2^63 - 1 bytes, checked before multiplying | Panic |

## 2. Error codes

`E00xx` text, `E01xx` syntax, `E02xx` names and types, `E03xx` ownership ([memory.md](../spec/memory.md) section 11), `E04xx` generics and traits, `E05xx` constants, `E06xx` unsafe and packages, `E07xx` tools and system, `W0xxx` warnings. A released code is never reused. The table, together with `E0301` to `E0314` in memory.md section 11, is complete for 1.0.

| Code | Message (`{}` is filled in) |
|---|---|
| `E0001` | unexpected character `{}` |
| `E0002` | text is not closed |
| `E0003` | unknown escape `\{}` |
| `E0004` | character literal must hold exactly one character |
| `E0005` | number has no digits after its prefix |
| `E0006` | unknown number ending `{}` |
| `E0007` | `{}` is not valid UTF-8 |
| `E0008` | hidden text-direction character is not allowed |
| `E0009` | `{}` is larger than 16 MiB |
| `E0101` | expected {}, found {} |
| `E0102` | `{}` is not closed |
| `E0103` | `{}` is a reserved word |
| `E0104` | comparisons cannot be chained |
| `E0105` | cannot assign to this expression |
| `E0106` | bad `${}` in text |
| `E0110` | nesting is deeper than 256 |
| `E0111` | too many {} |
| `E0112` | {} is not allowed here |
| `E0201` | cannot find `{}` |
| `E0202` | `{}` is private |
| `E0203` | `{}` is defined twice |
| `E0204` | modules import each other: {} |
| `E0205` | expected type {}, found {} |
| `E0206` | the type of `{}` is not known here |
| `E0207` | number {} does not fit in {} |
| `E0208` | wrong arguments: {} |
| `E0209` | no field `{}` on {} |
| `E0210` | no method `{}` on {} |
| `E0211` | `match` does not cover {} |
| `E0212` | this case can never match |
| `E0213` | condition must be `Bool`, found {} |
| `E0214` | result that can fail is not used |
| `E0215` | type `{}` contains itself, use `Box` |
| `E0216` | `{}` can only be used inside {} |
| `E0217` | this path does not return a value |
| `E0218` | module file names differ only in letter case: {} |
| `E0219` | the `otherwise` block must leave the scope |
| `E0220` | `debug` is not allowed in a release build |
| `E0401` | {} does not implement {} |
| `E0402` | two `impl` blocks overlap |
| `E0403` | this package owns neither the trait nor the type |
| `E0404` | this `impl` does not match the trait: {} |
| `E0405` | method `{}` is found in several traits |
| `E0406` | cannot work out type argument `{}` |
| `E0407` | wrong number of type arguments: expected {}, found {} |
| `E0408` | generic code repeats without end |
| `E0409` | cannot derive {}: {} |
| `E0410` | `?` cannot turn {} into {} |
| `E0501` | this cannot run at compile time |
| `E0502` | compile-time code ran too long |
| `E0503` | compile-time code stopped: {} |
| `E0504` | derive rule `{}` made invalid code: {} |
| `E0601` | this needs `unsafe` |
| `E0602` | `unsafe` needs a `// SAFETY:` comment |
| `E0603` | package `{}` does not allow `unsafe` |
| `E0604` | `ice.toml`: {} |
| `E0605` | `ice.lock` does not match: {} |
| `E0606` | no version of `{}` fits: {} |
| `E0607` | `static` cannot hold {} |
| `E0608` | target {} does not support {} |
| `E0701` | cannot read `{}`: {} |
| `E0702` | cannot write `{}`: {} |
| `E0703` | no linker found. {} |
| `E0704` | clang 23 is needed for release builds. {} |
| `E0705` | linking failed |
| `E0706` | no `fn main` found |
| `W0001` | `{}` is never used |
| `W0002` | this code can never run |
| `W0003` | this `Lock` can contain itself and leak |
| `W0004` | `unsafe` is not needed |

Codes that start with `W01` belong to `ice lint` (item 9.7). They are listed, with their texts, in a table like this one in [as-built.md](../as-built.md).

## 3. Message formats

Compiler errors, on the error output:

```text
error[E0301]: `name` was already moved
  --> src/main.icy:7:10
   |
 6 |     use_it_up(take name)
   |                    ---- moved here
 7 |     show(name)
   |          ^^^^ used here
   |
help: copy it first: `use_it_up(take name.clone())`
```

- Lines and columns start at 1. A column counts characters, not bytes. Paths are relative to the project and use `/` on every system. The path of a file named in the command is shown as it was typed, with `/`.
- Colour is used only when the output is a terminal and `NO_COLOR` is not set.
- **Warnings** look the same with `warning[W0001]`. **No place** (`E0007`, `E0009`, and `E07xx`): only the first line and `help`. The name of a file is then part of the message.
- **Order:** messages without a place come first, sorted by code and then by text. The others follow, sorted by file and place.
- **Blocks:** each block with a place begins and ends with an empty `|` line, also if no `help` follows. One empty line stands between two messages, and before `and N more`.
- **Words for `E0101`:** a symbol or keyword is written as in source, in backticks. Everything else is one of: a name, a number, a text, a character, a type, an expression, a pattern, an item, the end of the line (for a `;` that a newline made), the end of the file. Characters that cannot be seen are written as `\u{...}` in every message.
- **`E0101` names one thing:** what the grammar rule needs next. If only a closing bracket, or a comma or a closing bracket, can come next, it names the closing bracket. If the file ends while a bracket is open, it is `E0102` at the opening bracket.
- **Columns:** an underline has one space or mark for each character, whatever its width on the screen. Line numbers are aligned to the right, as wide as the largest number in the block, with one space before them. `-->` is indented by that width plus one.
- **Several labels:** lines of code in order, each shown once. Under a line, one underline row for each label, from left to right. `^` marks the main place and `-` the others. If shown lines are not neighbours, a line with `...` stands between them.
- **A place over several lines:** show the first line underlined to its end, and the last line underlined up to the place's end, with the message there. If other lines lie between them, `...` stands for those.
- **Other files:** a new `-->` line and block. **Empty place:** one `^`. **Tabs** are shown as four spaces, and characters without a picture of their own (control characters, zero-width characters and marks for the direction of text) in a line of code as the character U+FFFD, so that a program cannot control the terminal.
- **Colours:** the word `error` and `^` use `ESC[1;31m`, `warning` and its `^` use `ESC[1;33m`, `help` uses `ESC[1;36m`, line numbers, `|`, `-->` and `-` use `ESC[34m`. Each is ended with `ESC[0m`. Everything else has no colour.
- In JSON, `level` is `"error"` or `"warning"`. Missing `help`, `file`, `line` and the other places are `null`, and `labels` is `[]`.
- `--json` prints one object per line: `{"code","level","message","file","line","column","end_line","end_column","labels":[{"message","file","line","column"}],"help"}`.
- Errors are sorted by file, then position, whatever order threads finish in.

| Event | Exact text on the error output | Exit |
|---|---|---|
| Panic | `panic: {message}` then `  at src/main.icy:12:5` | 101 |
| Overflow | `panic: overflow in {a} + {b} ({type})`, the same with `-`, `*`, `/`, `%`, and `panic: overflow in -{a} ({type})` | 101 |
| Index | `panic: index {i} is out of bounds for length {n}` | 101 |
| Division | `panic: division by zero` | 101 |
| Shift | `panic: shift by {n} is out of range for {type}` | 101 |
| Conversion | `panic: {value} does not fit in {type}` | 101 |
| `assert(a == b)`, also with the other comparisons | `panic: assertion failed: {a} == {b}`, with the operator that was written | 101 |
| Any other `assert` | `panic: assertion failed` | 101 |
| Contract | `panic: @requires({text}) is not met`, or `@ensures` | 101 |
| Memory | `panic: out of memory` | 101 |
| Stack | `panic: stack overflow` | 101 |
| `main` fails | `error: {the error}` | 1 |
| Output cannot be written | `panic: cannot write output` | 101 |
| Compiler bug | `compiler bug: {message}` and a request to report it | 70 |

Every `panic` row is followed by the `  at file:line:column` line. If the place is unknown, that line is left out.

## 4. Memory layout

All targets are 64-bit and little-endian. These layouts may change between versions, but both back ends and the interpreter must use exactly these. **Never link objects from two back ends.** `std` is compiled again by the one in use.

| Type | Layout |
|---|---|
| `Bool` | 1 byte, 0 or 1 |
| `Char` | 4 bytes, a Unicode scalar value |
| `Unit` | 0 bytes |
| `List[T]`, `Str` | 24 bytes: pointer, length, capacity. Capacity 0 means empty or static, and is never freed. The pointer is never null. |
| `[T]`, and a `Str` that is read or viewed | 16 bytes: pointer, length. A `mut` `Str` is a pointer to the 24 bytes. |
| `Box[T]` | Pointer |
| `ice T` | Pointer to: 8-byte atomic counter, then the value at its alignment |
| `Columns[T]` | 24 bytes like `List`. One allocation. Columns follow in field order, and each starts at a multiple of 64 bytes. Column `k` starts at `round_up_64(start(k-1) + capacity * size(k-1))`. |
| Struct, tuple | Fields by falling alignment, then by declared order, with padding at the end. `@layout(c)` keeps declared order. |
| Enum | Tag first, as the smallest unsigned integer that fits, numbered from 0 in declared order. Then the payload at its alignment. |
| `Option[T]` | An enum with `None` 0 and `Some` 1. If `T` starts with a pointer that is never null, `None` is a null pointer and no tag exists. |
| `Result[T, E]` | An enum with `Ok` 0 and `Err` 1 |
| Function or closure value | 16 bytes: code pointer, environment pointer. A `take` closure's environment starts with a pointer to its drop function. |
| `Key[T]` | 8 bytes: 32-bit index, 32-bit generation |
| Zero-sized values | No allocation. Pointers are the alignment as a number. |

**Growth:** capacity goes 0, 4, then doubles. **Map and Set:** a list of `(K, V)` in insertion order, a list of 64-bit hashes, and an open-addressing table of indexes with linear probing, at most 3/4 full. Iteration is in insertion order. Removing marks the entry, and marks are dropped when the table is rebuilt. The hash is SipHash-1-3 with a random key chosen at start-up. In `ice test` and the interpreter the key is zero.

**Counters:** `share` adds 1 with relaxed order. Release subtracts 1 with release order, and the last one does an acquire fence before dropping. `thaw` checks for 1 with acquire order. A counter above 2^62 panics.

**Recursive types** need a `Box`. Dropping a chain of one million boxes must not overflow the stack, so types that reach themselves through `Box` are dropped with a work list.

## 5. Runtime functions

Names in `ice_rt`, C calling convention. `ptr` is a raw pointer, `int` a signed 64-bit number.

| Function | Job |
|---|---|
| `ice_rt_start(main) -> i32` | Set up, run `main`, flush, return the exit code |
| `ice_rt_alloc(size int, align int) -> ptr` | Never returns null. Panics when out of memory. |
| `ice_rt_grow(ptr, old int, new int, align int) -> ptr` | Resize |
| `ice_rt_free(ptr, size int, align int)` | Free |
| `ice_rt_panic(text ptr, len int, place ptr)` | Print and exit 101. Never returns. `place` is null or points to a constant `{ file ptr, file_len int, line u32, column u32 }`. |
| `ice_rt_panic_overflow(op u8, type u8, a u64, b u64, place ptr)` | `op`: 0 `+`, 1 `-`, 2 `*`, 3 `/`, 4 `%`, 5 negation. `type`: 0 to 7 for `I8 I16 I32 Int U8 U16 U32 U64`. Values are widened to 64 bits, with sign for signed types. |
| `ice_rt_panic_index(index int, length int, place ptr)` | Index and slice errors |
| `ice_rt_panic_shift(amount int, type u8, place ptr)` | Shift errors |
| `ice_rt_panic_convert(from u8, value u64, to u8, place ptr)` | Conversion errors. `from` 8 is `F64` and 9 is `F32`, given as their bits. |
| `ice_rt_test_print(kind u8, value u64)` | Section 9 only |
| `ice_rt_share(ptr)`, `ice_rt_release(ptr) -> u8` | Counter. `release` returns 1 if this was the last handle. |
| `ice_rt_write(stream u8, ptr, len int) -> i32` | 1 output, 2 error output. Returns 0 or a system error. |
| `ice_rt_group_new() -> ptr`, `_spawn(group, code, env)`, `_wait(group) -> i32` | Task groups |
| `ice_rt_lock_new`, `_lock`, `_unlock`, `_free` | Locks |

Files, clock, random numbers, network and processes get functions named `ice_rt_<area>_<verb>` when their item is built. List each one in `docs/as-built.md`.

## 6. Symbol names

| Item | Symbol |
|---|---|
| Function | `ice.PACKAGE.MODULE.NAME` |
| Method in `impl T` | `ice.PACKAGE.MODULE.<T>.NAME` |
| Method in `impl Trait for T` | `ice.PACKAGE.MODULE.<T:Trait>.NAME` |
| Closure number N in a function, counted from 0 in source order | the function's symbol + `.{N}` |
| `test` block number N in a module | `ice.PACKAGE.MODULE.{test N}` |
| Any of these with type arguments | the symbol + `.` + hash |

`T` and `Trait` are written as in source without spaces, with full module paths and with the type arguments as in the head of the `impl`. The hash is the first 8 bytes of the SHA-256 of the type arguments, as 16 lowercase hex digits. The hashed text is each argument written with full paths, such as `std.collections.List[Int]`, joined with `,`, in UTF-8. Example: `ice.app.net.http.get`. The program entry is `main`, which calls `ice_rt_start`.

## 7. Files

```toml
# ice.toml
[package]
name = "app"            # lowercase letters, digits, "_", starts with a letter
version = "0.1.0"       # semantic version
ice = "1.0"             # lowest language version
license = "MIT"         # optional
unsafe = false          # optional, default false

[build]                 # optional
kind = "program"        # program, c-static or c-shared
size = false            # true: prefer a small program over a fast one

[windows]               # optional
console = true          # false: no console window
icon = "app.ico"
manifest = "app.manifest"

[dependencies]
json = { git = "https://github.com/user/json", tag = "v1.2.0" }
local = { path = "../local" }
```

```toml
# ice.lock, written by the tool, sorted by name
version = 1

[[package]]
name = "json"
version = "1.2.0"
source = "git+https://github.com/user/json"
commit = "40 hex digits"
sha256 = "64 hex digits"
```

- A dependency has `git` with exactly one of `tag` or `commit`, or it has `path`. Unknown keys are an error.
- `sha256` covers every file of the package: for each file in byte order of its path, hash `path`, a zero byte, the length as 8 little-endian bytes, then the content.
- One version of a package per major version. The newest version that any `ice.toml` asks for within that major version wins.

| Folder | Holds |
|---|---|
| `target/ice/debug/`, `target/ice/release/` | Built programs |
| `target/ice/cache/` | Cached results, named by key. Written to a temporary name, then renamed. |
| `~/.ice/packages/` | Downloaded packages. `ICE_HOME` changes `~/.ice`. |

## 8. Commands

| Command | Output on success |
|---|---|
| `ice new NAME` | `created NAME`. Writes `ice.toml`, `src/main.icy`, `.gitignore`. Fails if the folder exists and is not empty. |
| `ice check [FILE]` | `ok`. With `FILE`, only this file is checked, whatever its name, also inside a project. |
| `ice run [-- ARGS]` | Only the program's own output |
| `ice build [--release] [--cpu NAME]` | `built target/ice/debug/NAME` |
| `ice test [FILTER] [--coverage]` | See below |
| `ice fmt [--check] [PATHS]` | Nothing. With `--check` it changes nothing, prints the names of files that would change, and exits with 1 if there are any. `PATHS` are files, and folders with all `.icy` files below them. Without a path it is `src/` of the project. |
| `ice bench [FILTER]` | A line for each: `NAME  MEDIAN ns  (LOW to HIGH)`, the 95% interval of at least 30 samples |
| `ice add NAME --git URL [--tag T \| --commit C]`, `ice add NAME --path P` | `added NAME VERSION`. Without tag or commit, the highest version tag. |
| `ice update [NAME]` | A line `NAME OLD -> NEW` for each change, or `nothing to update` |
| `ice tree [--unsafe]` | The packages as an indented list with versions |
| `ice doc` | `wrote target/ice/doc/index.html` |
| `ice explain CODE` | The page for a code |
| `ice lsp` | Speaks the Language Server Protocol over input and output |
| `ice audit`, `ice sbom` | Problems found and the date of the data. `sbom` writes CycloneDX JSON to the output. |
| `ice version` | `ice 1.0.0` |

| `ice expand PATH` | Code made by derive rules |
| `ice lint`, `ice fix` | Warnings, and safe automatic changes |
| `ice repl` | Interactive session |
| `ice profile` | Where time and memory go |
| `ice bind c HEADER`, `ice bind windows NAME...` | Ice declarations for a C header or Windows functions |

`ice run --watch` starts again after each change. `--target NAME` builds for another system.

`ice build` and `ice test` also take `--contracts`, `--lto` and `--profile-use FILE`. `ice test` also takes `--schedules N` and `--coverage --native`.

`ice test` prints, in source order:

```text
ok    json: reads an empty list
FAIL  json: reads a number
      panic: assertion failed: 1 == 2
        at src/json.icy:40:9
FAIL  net: answers (over 60 s)
2 failed, 1 passed
```

The name is the module, `: ` and the text of the test. What a failed test wrote follows, indented by six spaces. A test that fails with an error shows `error: {the error}` instead of the panic. With no failures the last line is `3 passed`. If the filter matches nothing it is `0 passed`, with exit code 1.

All commands accept `--json` (messages as in section 3, one for each line, and nothing else), `--verbose` (also shows each command that is run) and `--quiet` (only errors). Wrong options and a bad name for `ice new` are `error: ...` with exit code 2. A folder that is in the way is `E0702`, and a failed download is `E0701`. They look for `ice.toml` in the current folder, then in its parents. If there is none, it is `E0701` for `ice.toml`, and the help says to go to a folder with one, or to name a file if the command takes one. A folder in the place of `FILE` is `E0701` too. Below `src/`, links are followed, but one that leads back to a folder around it is skipped. Source files are those whose names end in `.icy`, in small letters, with something before it. If `ice` cannot write its own output, the exit code is 1. `ice run FILE.icy` works without a project.

## 9. Help while building

Printing needs `Str` (3.5) and `System` (4.12). Until then:

- `test_print(x)` is a built-in for integers, floats, `Bool` and `Char`. It writes the value and a newline to the normal output. It exists only if the environment variable `ICE_INTERNAL_TESTS` is `1`. Otherwise it is `E0201`. Run tests set the variable. **Item 4.12 moves the tests to `sys.out.line` and removes `test_print` completely.**
- `fn main()` without a parameter is always allowed, also in the finished language.
- `ice new` writes `fn main() { }` until 4.12, and from then on:

```ice
use std.system.System

fn main(mut sys: System) ! Error {
    sys.out.line("Hello from Ice")?
}
```
