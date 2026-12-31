# Phase 10: Official packages

For every package: first write `packages/NAME/README.md` with the exact names, signatures, errors and limits, and have a fresh reviewer accept it. Then the tests, then the code. Written in Ice. 100% coverage as in 7.12 and 9.6. Hostile input never causes a panic, a hang or memory without limit.

### 10.1
**Read** std.md. **Files** `packages/{log,args}/`. **Do** Log levels, fields, text and JSON output, a target given as a capability. Arguments from a structure through a derive rule, with help text. **Test** Every value type, unknown options, close spellings, help at 80 columns. **Traps** Secrets in logs: a `Secret[T]` type prints as `***`.

### 10.2
**Read** the RE2 syntax page. **Files** `packages/regex/`. **Do** Linear-time matching, groups, replace, Unicode classes. No back-references. **Test** Compare with Rust's `regex` on generated patterns. Patterns known to be slow elsewhere. **Traps** Limit the size of a compiled pattern.

### 10.3
**Read** RFC 4648, 3986, 9562 and 8949, the TOML, YAML 1.2, XML 1.0 and MessagePack specifications. **Files** `packages/encoding/`. **Do** Reading and writing for each, one commit per format. **Test** The official test suite of each format where one exists. **Traps** XML: no external entities. YAML: limit aliases, or a tiny file fills the memory.

### 10.4
**Read** the IANA database theory file, RFC 9636. **Files** `packages/timezone/`. **Do** Local times, conversion, calendar arithmetic. Data built into the package, with a script to update it. **Test** Times that happen twice or never, compared with Python's `zoneinfo` for 1,000 random cases. **Traps** Adding one day is not adding 24 hours.

### 10.5
**Read** std.md (`std.ops`, `std.simd`). **Files** `packages/numbers/`. **Do** Big integers, decimals with given rounding, complex numbers, matrices with product, solve and decomposition. **Test** Mathematical laws with random input, comparison with Python's `int` and `decimal`. **Traps** Decimals never go through floats. State the accuracy of each matrix function.

### 10.6
**Read** RFC 1950 to 1952 and 8878, the ZIP application note. **Files** `packages/compress/`. **Do** Packing and unpacking, in pieces. **Test** Files made by the usual tools, and the reverse. Damaged data. **Traps** Small files that unpack to huge ones: the caller sets a limit. ZIP names must not leave the target folder.

### 10.7
**Read** decisions.md D28, the documentation of Schannel, Apple Security and OpenSSL 3. **Files** `packages/tls/`. **Do** Secure connections for client and server, certificate checks always on, plus hashes, HMAC, authenticated encryption, signatures and random bytes from the system. **Test** Local servers with expired, wrong-name, self-signed and revoked certificates: all refused. Published vectors. **Traps** The most sensitive package: two independent reviewers. There is no switch to turn certificate checks off.

### 10.8
**Read** RFC 9110 to 9113, 6455 and 7541. **Files** `packages/web/`. **Do** HTTPS, HTTP/2, WebSocket, routing, cookies, forms, files, JSON routes through a derive rule. **Test** `h2spec` and the Autobahn test suite, slow clients, resets in large numbers. **Traps** Escape by default. Limits on everything a client controls.

### 10.9
**Read** the SQLite C interface, the PostgreSQL protocol documentation. **Files** `packages/sql/`. **Do** SQLite built from its source (public domain), PostgreSQL in Ice, rows into structures by a derive rule, transactions, a pool. **Test** SQLite in memory, PostgreSQL in a CI container. Every type, `NULL`, a lost connection. **Traps** SQL text must be a literal or a checked builder, so that user text never becomes SQL.

### 10.10
**Read** the PNG and WAV specifications, ITU T.81, each system's sound API. **Files** `packages/media/`. **Do** Reading and writing pictures, sound files, playing and recording. **Test** The PngSuite pictures, damaged files, sizes that overflow. A fake sound device in CI. **Traps** The sound callback must never allocate, lock or wait.

### 10.11
**Read** Microsoft Learn on windows and messages, Apple's AppKit documentation, the Wayland and X11 protocols. **Files** `packages/window/`. **Do** Windows, keyboard, text input for all scripts, mouse, touch, clipboard, drag and drop, several screens with different scales. **Test** Made-up events on all systems, a hidden display on Linux CI. **Traps** macOS allows windows only on the main thread. Keys are not text.

### 10.12
**Read** Direct3D 12, Metal and Vulkan basics, the OpenType documentation. **Files** `packages/draw/`. **Do** Paths, rounded boxes, gradients, blur, pictures, text through the system's font engine, clipping, and painting only what changed. A software version for tests. **Test** Pictures compared with a small tolerance, and partial against full painting must be equal. **Traps** Pictures differ by driver: exact comparison only in the software version. The graphics card can disappear at any time.

### 10.13
**Read** MASTER.md section 1, WAI-ARIA patterns, each system's accessibility API. **Files** `packages/ui/`. **Do** A tree of views made from state, layout, about 25 controls, themes, spring animation, keyboard use, screen reader support. **Test** Every control by keyboard, its accessible name and role, pictures in light, dark and large text. A list with 100,000 rows. **Traps** Views read the state, and only event handlers change it. That fits M3, so do not fight it.

### 10.14
**Read** the WGSL specification, 10.12. **Files** `packages/gpu/`, `ice_core/src/gpu/`. **Do** `@gpu` functions from a small part of Ice, checked by the compiler, translated to WGSL and each system's form. Buffers from `Columns` without conversion. **Test** The same function on processor and card gives equal integers, and floats within a stated error. **Traps** Overflow checks are not available there: such functions must use wrapping operators, and the compiler requires it.

### 10.15
**Read** the ECMA-48 control codes, the Windows console documentation. **Files** `packages/terminal/`. **Do** Colours, keys, mouse, layout, full screen, and going back to normal on every exit. **Test** Against a simulated terminal. Wide characters, resizing. **Traps** A panic must also restore the terminal.

### 10.16
**Read** 8.7, the OpenTelemetry protocol. **Files** `packages/service/`. **Do** Restart rules, orderly stop on signals, health checks, metrics and traces. **Test** Repeatable schedules with failures at every moment. **Traps** A restart loop needs a limit.

### 10.17
**Read** 8.12 to 8.14. **Files** `packages/windows/`. **Do** Bindings made by the tool for: windows, input, drawing, compositor, sound, media, shell, registry, network, notifications. Safe wrappers for the ones used in 8.17. **Test** The programs from 8.17 use the package. **Traps** Made code is never edited by hand. The build checks that making it again changes nothing.

### 10.18
**Read** capabilities.md, quality.md section 3. **Files** `examples/families/`, `docs/families.md`. **Do** One typical program per family, in Ice and in its home language, written fairly. Report lines, speed, memory, build time and what was harder. **Test** Same output. A reviewer tries to improve the other version. **Traps** The report must name where the other language is better. If it names nothing, look again.

### 10.19
**Read** acceptance.md. **Files** `docs/capabilities.md`, `docs/reviews/10.19.toml`. **Do** Add a column with the test for each row. **Test** The auditor runs one test for each family. **Traps** A row whose answer turned out weak gets a new checklist item, not a nicer sentence.
