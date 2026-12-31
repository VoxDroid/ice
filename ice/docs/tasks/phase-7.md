# Phase 7: Library and tools

For all library items: every function in std.md exists with exactly that signature, has a `///` comment with an example that runs as a test, and is tested with the blind spots in no-guessing.md. The library is written in Ice. `unsafe` needs a reason in the review.

### 7.1
**Read** std.md (`Str`, numbers). **Files** `std/core/str.icy`, `std/text/`. **Do** All text functions, number parsing and printing. **Test** Empty search text, overlapping matches, text at both ends, every invalid UTF-8 pattern. Reading back one million random floats. Upper case that grows, such as `ß`. **Traps** Use a published algorithm for floats and name it. Case tables come from the Unicode data files: note the version and licence.

### 7.2
**Read** std.md (`std.collections`). **Files** `std/collections/`. **Do** Sorting, search and the remaining collections. **Test** Compare with simple versions on random data. Sorted, reversed, equal and nearly sorted input. A comparison function that contradicts itself must not break memory safety. **Traps** Sorting must be stable and never slower than n log n.

### 7.3
**Read** std.md. **Files** `std/math/`, `std/time/`. **Do** Maths, seeded random numbers, durations, UTC dates. **Test** Leap years, 1900, 2000, 1970, dates before 1970. Fixed output for fixed seeds. `below(n)` is even. **Traps** Name the random algorithm in std.md, since the output for a seed is a promise. No time zones and no leap seconds in 1.0: say so in the docs.

### 7.4
**Read** std.md (`std.system`). **Files** `std/system/`, `ice_rt/src/system/`. **Do** The rest of files, input, output and processes. **Test** One suite for the real and the in-memory version. Large files, partial reads, interrupted calls, folders with 10,000 files, arguments with spaces and quotes on Windows. **Traps** Try again when a system call is interrupted. Never start a shell. File names that are not UTF-8 give an error and never a wrong name.

### 7.5
**Read** RFC 9110, RFC 9112, std.md (`std.http`). **Files** `std/net/`, `std/http/`. **Do** TCP, UDP, HTTP/1.1. TLS and HTTP/2 come in 10.7 and 10.8. **Test** Only on this machine, with port 0. Requests in tiny pieces, wrong lengths, both length and chunked, oversized headers, slow clients, line breaks in header values. **Traps** Request smuggling: reject anything unclear. Tests never use the internet.

### 7.6
**Read** RFC 8259, RFC 4180, std.md. **Files** `std/json/`, `std/csv/`, `ice_types/src/derive.rs`. **Do** Parser, writer, `@derive(Json)`. **Test** The public JSONTestSuite cases (check the licence and note the source). Depth 128 and 129, lone surrogates, numbers at every limit, unknown and missing fields. **Traps** Decide unknown fields from std.md. If it does not say, add it there: ignored by default.

### 7.7
**Read** FIPS 180-4. **Files** `std/hash/`. **Do** SHA-256, also in pieces. **Test** The published NIST vectors, lengths 0, 55, 56, 63, 64, 65, and one million bytes. **Traps** Copy constants from the standard and check them by calculation. No other cryptography.

### 7.8
**Read** reference.md section 7, decisions.md D18. **Files** `crates/ice_pack/src/`. **Do** Files, version choice, download with the installed `git`, hashes, `add`, `update`, `tree`. Works without a network when everything is present. **Test** Local Git repositories only. Changed content with the same tag, a circle, two major versions, damaged lock file, no `git`, no network. **Traps** A URL or name that starts with `-` must not become a `git` option. Links inside packages must not lead outside. Never run code from a package while building.

### 7.9
**Read** compiler.md section 8. **Files** `ice_driver/src/cache.rs`, `tests/rebuild/`. **Do** Interface hashes, keys, storage, cleaning by size. **Test** Random edits: a cached build equals a clean build, byte for byte, for 1,000 edits. Damaged entries, two processes, a killed process. **Traps** Everything that can change the output belongs in the key: flags, compiler version, target, environment variables. If unsure, add it.

### 7.10
**Read** reference.md sections 2 and 8, quality.md section 3. **Files** `ice_driver`, `docs/errors/`. **Do** `ice bench`, `ice doc` (static HTML that works from disk), `ice explain` with one page for each code. **Test** Every code has a page whose broken example gives that code and whose fixed one compiles. **Traps** Doc comments can contain HTML: escape it.

### 7.11
**Read** the Language Server Protocol specification, compiler.md section 1. **Files** `crates/ice_lsp/src/`. **Do** The six features in the item, on files that are not saved yet. **Test** Recorded conversations as files. Half-written code at every key press of a sample. Rename over several files. **Traps** Positions count UTF-16 units unless agreed otherwise. The server never ends because of bad code.

### 7.12
**Read** quality.md section 1. **Files** `ice_driver/src/coverage.rs`, `tools/check_std_coverage.py`, `check_all.py`. **Do** Coverage from the block counters of the interpreter, as text and JSON. The gate: 100% of lines and branches in `std/`. **Test** A small program with known coverage. **Traps** Code that runs only on another system: that system's CI job reports it, and the results are joined.

### 7.13
**Read** the TextMate grammar manual, the VS Code extension guide. **Files** `editors/vscode/`, `editors/ice.tmLanguage.json`. **Do** Colours, brackets, comments, and the connection to `ice lsp`. Installable from a local file. **Test** Colour snapshots of all examples. The word list equals the one in the grammar. **Traps** Publishing needs an account, so do not. Few packages, all pinned.

### 7.14
**Read** MASTER.md section 3, all specs. **Files** `docs/guide/01-*.md` to `12-*.md`. **Do** Install, first program, values, functions, data, failure, ownership, views, freezing and tasks, generics, projects and tests, `unsafe`. Include proof types: a type with a private field that only a checking function can make. **Test** Every sample runs in CI with its shown output. **Traps** Write for someone who knows one other language, not Rust. No feature that does not exist.

### 7.15
**Read** acceptance.md. **Files** `docs/reviews/7.15.toml`. **Do** The auditor follows only the guide and builds a small tool with one dependency. **Test** Every step where the guide was wrong or missing is fixed. **Traps** Use an account or container without earlier tools.
