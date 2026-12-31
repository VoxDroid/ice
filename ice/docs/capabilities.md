# What Ice must be able to do

The goal is that nobody needs another language because Ice lacks something. This page lists what each language family is best at, and the checklist item that gives Ice an answer. **Item 10.19 closes only when every row has a passing test.**

The Blood and Izel rows come from their documentation (E21, E24). The other rows are common knowledge about well-known languages and were not researched one by one. Check the details in current documentation when you build an item.

| Family | Known for | Ice's answer | Item |
|---|---|---|---|
| **Systems:** C, C++, Zig | Full control, C libraries, small programs, small devices | C interface, header import, freestanding mode, exact layouts | 8.9, 8.10, 9.4 |
| | Work done at compile time | `const fn`, derive rules | 2.15, 8.3 |
| | Vector instructions | `std.simd` | 8.4 |
| **Rust** | Memory safety without a collector | Ownership without lifetimes | 3.17 |
| | Traits, enums, error values | The same, with `T ! E` | 4.3, 4.7 |
| | Packages, macros, tools | `ice.toml`, derive rules, one command | 7.8, 8.3, 9.7 |
| **Blood** | Replaceable services in tests | Capabilities with in-memory versions | 4.12 |
| | Property tests and model checking | `std.testing` | 8.8 |
| | Structured tasks, `race`, time limits | Task groups | 5.2, 8.7 |
| | Fast incremental checks and tests | Cache by content | 7.9 |
| | Native UI, SQL, HTTP, small WebAssembly | Official packages, WebAssembly | 9.1, 10.8, 10.9, 10.13 |
| **Izel** | Effects in signatures | Capabilities as parameters | 4.12 |
| | Zones | `arena`, checked by type | 5.6 |
| | Proof witnesses | A type that only a checking function can create. The guide shows how. | 7.14 |
| | Contracts | `@requires`, `@ensures` | 8.2 |
| | Online playground | Website | 9.11 |
| **Go, Erlang, Elixir** | Many cheap tasks, channels | Lightweight tasks, `Channel` | 8.5, 8.6 |
| | Supervision and long-running services | `service` package | 10.16 |
| | Simple tools, quick builds, one-file programs | One command, static programs | 7.10, 9.2 |
| **Java, C#, Kotlin** | Large applications, interfaces | Traits, `dyn`, packages | 4.3, 8.1 |
| | Mature profilers and debuggers | `ice profile`, editor debugging | 9.6, 9.9 |
| | Desktop, server and phone | `ui`, `web`, mobile targets | 9.3, 10.8, 10.13 |
| **Swift** | Value semantics, Apple systems | Owned values, iOS and macOS targets | 3.4, 9.3 |
| **Python, Ruby** | Quick scripts, interactive use | `ice run file.icy`, `ice repl` | 2.13, 9.8 |
| | Being the glue for fast libraries | Python modules in Ice | 8.16 |
| **JavaScript, TypeScript** | The browser, JSON, live reload | WebAssembly, `json`, `--watch` | 7.6, 9.1, 9.8 |
| **Haskell, OCaml, F#** | Precise data types, pattern matching | Enums, exhaustive `match` | 3.2 |
| | Data that never changes | `freeze` | 5.1 |
| **Fortran, Julia, R, MATLAB** | Fast arrays and matrices | `Columns`, `numbers`, SIMD, `par for` | 5.5, 5.8, 10.5 |
| **CUDA, shader languages** | The graphics card | `gpu` | 10.14 |
| **SQL** | Asking questions of data | `sql` with checked parameters | 10.9 |
| **Ada, SPARK** | Overflow checks, contracts, small devices | Checks always on, contracts, freestanding | 2.17, 8.2, 9.4 |
| **Shell** | Starting programs and moving files | `Processes`, `Files`, one-file programs | 7.4 |
| **Lisp** | Code that writes code | Derive rules, limited on purpose | 8.3 |
| **Prolog** | Searching for solutions | `testing.explore` for small models. A library can do more. | 8.8 |

## Weaknesses, and how Ice avoids them

| Family | Often criticised for | Ice's answer | Item |
|---|---|---|---|
| C, C++ | Memory bugs, undefined behaviour, no standard package tool | No undefined behaviour in safe code, one tool | 3.17, 7.8 |
| Zig | Memory safety is left to the programmer | Ownership is checked | 3.17 |
| Rust | Lifetimes, long builds (E13), two kinds of function because of `async` | No lifetimes, cached bodies, lightweight tasks | 3.6, 7.9, 8.6 |
| Blood | Checker accepts some unsafe programs (E25), stored views make its rules larger | Fewer rules, attacked before release | 11.3, 11.4 |
| Izel | Unusual keywords, comparisons with different settings (E22) | Familiar words, seven benchmark rules | 1.5, 6.10 |
| Go | Pauses of a collector, `nil`, repeated error checks | Ownership, `Option`, `?` | 4.7, 4.8 |
| Java, C#, Kotlin | Memory use, start-up time, `null` | Native programs, `Option` | 2.12, 4.8 |
| Swift | Hidden counting of references, weaker outside Apple | One visible counter per frozen structure, equal targets | 5.1, 9.12 |
| Python, Ruby | Slow loops, errors only when run, hard to ship | Native code, checked before running, one file | 2.13, 6.1 |
| JavaScript, TypeScript | Surprising conversions, many tools needed | No silent conversions, one tool | 2.2, 7.10 |
| Haskell, OCaml, F# | Hard to predict memory use, steep start | Visible costs, familiar syntax, a guide | 3.4, 7.14 |
| Erlang, Elixir | Slow calculations | Native code with cheap tasks | 8.6 |
| Fortran, Julia, R, MATLAB | General programs are awkward, slow start or licence costs | One language for both, free | 7.4, 10.5 |
| Ada, SPARK | Small community, wordy | Contracts without extra ceremony | 8.2 |
| Shell | Errors go unnoticed, quoting mistakes | Failures must be handled, arguments are lists | 4.7, 7.4 |

## What no language can escape

Ice should be a good choice in every place above. It cannot be the best at everything at once, and saying so protects the project from false claims:

- A language that checks more asks more of the writer than Python does in a ten-line script.
- A young language has fewer libraries than an old one, whatever its design.
- Languages that share a back end draw on simple loops.

## Left out on purpose

No language can hold every feature, because some contradict each other. Ice gives these up:

| Feature | Why not | Use instead |
|---|---|---|
| Garbage collection | Contradicts exact control of memory and time | Ownership, `Pool`, `arena`, `freeze` |
| Stored references and lifetimes | D2 | Positions, keys, closures |
| Unrestricted macros | They break local checking and tools | Derive rules |
| Inheritance | Couples code tightly | Traits and enums |
| Exceptions | Hidden ways out of a function | `T ! E` |
| Loading and changing code while it runs | Contradicts whole-program checks | `--watch` restarts quickly |
| Types that depend on values, higher-kinded types | Slow checking and hard errors | `const` parameters, traits |
| Own cryptography | D28 | The operating system's |
| Hosted package registry | Costs money to run (D22) | Git addresses with hashes |

## Being faster and better, in numbers

"Beats every language" is a goal, and it is measured, not declared:

- **Speed:** targets P1 to P4 in [MASTER.md](MASTER.md), checked in 6.14, 11.7 and 11.8. When two languages use the same compiler back end and the same algorithm, expect a draw.
- **Safety:** target P5, checked in 11.11.
- **Range:** this page, checked in 10.19.
- **In practice:** item 10.18 writes one typical program for each family in both languages, and reports lines, speed, memory and build time, including where the other language is better.
