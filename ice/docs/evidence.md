# Evidence

Every factual claim in these docs points here. All sources were read on 2026-12-31.

**How to use this file.** If a claim has no evidence ID, treat it as a design opinion. If you add a claim, add its source here first. The "Limits" column matters as much as the fact: it says what the source does not prove.

**Read** says how closely the source was checked: *text* means the passage was read at the source, *abstract* means only the abstract, *summary* means a search summary of the source, *measured* means it was run for this project.

## Safety

| ID | Fact | Limits | Read | Source |
|---|---|---|---|---|
| E1 | In Android's 2025 data, memory safety bugs fell below 20% of all vulnerabilities for the first time. Google reports about 1000x lower memory safety vulnerability density in Rust than in its C and C++, a rollback rate about 4x lower for medium and large changes, and about 25% less time in code review. | One organisation. It compares Rust with C and C++, not with other safe languages. | text | [Google Security Blog, Nov 2025](https://security.googleblog.com/2025/11/rust-in-android-move-fast-fix-things.html) |
| E2 | Around 70% of Chromium's high severity security bugs are memory unsafety problems. | One C++ code base. | text | [Chromium](https://www.chromium.org/Home/chromium-security/memory-safety/) |
| E3 | The Rust Reference says of its pointer aliasing rules that "the exact aliasing rules are not determined yet". | It concerns `unsafe` Rust. Safe Rust is not affected. | text | [Rust Reference](https://doc.rust-lang.org/reference/behavior-considered-undefined.html) |
| E4 | Tree Borrows, a proposed Rust aliasing model, rejects 54% fewer test cases than Stacked Borrows on the 30,000 most used crates. | A research proposal. | text | [ETH Zurich, PLDI 2025](https://plf.inf.ethz.ch/research/pldi25-tree-borrows.html) |

## What safety costs at run time

| ID | Fact | Limits | Read | Source |
|---|---|---|---|---|
| E5 | A study that switched off LLVM's use of undefined behaviour found the end-to-end gains from exploiting it "minimal" for the benchmarks and categories evaluated. Losses were often recoverable with link-time optimisation or small compiler changes. | Some programs did slow down, more on ARM than on x86. | text | [Popescu and Lopes, PLDI 2025](https://web.ist.utl.pt/nuno.lopes/pubs/ub-pldi25.pdf), [DOI](https://doi.org/10.1145/3729260) |
| E6 | Bounds checks in hardened libc++ cost Google an average of 0.30% across its services. | A few hot paths still needed exceptions. Service code, not numeric kernels. | text | [Google Security Blog, Nov 2024](https://security.googleblog.com/2024/11/retrofitting-spatial-safety-to-hundreds.html) |
| E7 | Overflow checks cost Rust benchmarks a geometric mean of 3.5%, and C/C++ SPEC CPU 2017 integer programs 14.9% with UBSan. The cause is that LLVM's overflow intrinsics block other optimisations, including vectorisation. | Per-program costs vary widely. | text (first pages) | [Zhang et al., file name says USENIX 2026](https://mktrm.github.io/files/int_overflow_usenix26.pdf) |
| E8 | A bounds-checked C++ vector access cost 0.881% in a NIST case study. | One small benchmark on one desktop PC. The authors ask for more work. | text | [NIST](https://www.nist.gov/node/556276) |

## Performance and measurement

| ID | Fact | Limits | Read | Source |
|---|---|---|---|---|
| E9 | Adding a constant to one field of a 32-byte record was 6.3x to 60x faster in column layout than in row layout (1,000 to 10 million elements, two runs). Raw numbers are below. | **Best case for columns**: the loop touches one field of six. Loops that use every field gain little or can lose. Rust can use columns too, by hand. | measured | [`bench/evidence/layout.rs`](../bench/evidence/layout.rs) |
| E10 | Link order, environment size and code layout change measured speed. Stabilizer was built because one binary is just one sample of the possible layouts. Its authors report that `-O3` over `-O2` was indistinguishable from random noise. | 2013 hardware and LLVM. The `-O3` sentence was read through a search summary of the project page. | text and summary | [Stabilizer](https://github.com/emeryberger/stabilizer), [project page](https://people.cs.umass.edu/~emery/plasma/emery/stabilizer.html), see also [Mytkowicz et al., 2009](https://doi.org/10.1145/1508244.1508275) (title only) |
| E11 | In the Benchmarks Game, neither C (clang) nor Rust always wins. Fastest listed times: n-body, Rust 2.19 s and C 2.20 s. Spectral-norm, C 0.39 s and Rust 0.72 s. Fannkuch-redux, C 2.25 s and Rust 3.81 s. | Tiny programs that depend heavily on who wrote them. | text | [Rust vs C clang](https://benchmarksgame-team.pages.debian.net/benchmarksgame/fastest/rust.html) |
| E12 | LLVM's `noalias` promises that memory modified through one pointer is not reached through another during a call. `captures(none)` promises that a pointer does not escape. | The benefit depends on the program. | text | [LLVM LangRef](https://llvm.org/docs/LangRef.html) |

## Compile speed

| ID | Fact | Limits | Read | Source |
|---|---|---|---|---|
| E13 | In the 2025 Rust compiler performance survey, 55% of respondents wait more than ten seconds for a rebuild. About 45% of those who answered that they no longer use Rust gave compile times as at least one reason. | Self-selected survey. | text | [Rust Blog, Sep 2025](https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results/) |
| E14 | Cranelift compiles about ten times faster than an LLVM-based WebAssembly engine, and its code runs about 14% slower. | From a 2020 paper that the Cranelift README cites. WebAssembly input. | text | [Cranelift README](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md) |
| E15 | TPDE compiles LLVM IR 8 to 24 times faster than LLVM `-O0`, with similar run-time speed to `-O0`, on SPECint 2017. | Research back end. | abstract | [arXiv 2505.22610](https://arxiv.org/abs/2505.22610) |
| E16 | Copy-and-patch generates code about 100 times faster than LLVM `-O0` on TPC-H queries, and that code runs 14% faster than `-O0`. | Query compilation, not a general language. | abstract | [arXiv 2011.13127](https://arxiv.org/abs/2011.13127) |

## Prior art that Ice builds on

| ID | Fact | Read | Source |
|---|---|---|---|
| E17 | Mutable value semantics bans sharing instead of mutation. In its pure form, references are second-class: created only at function boundaries and never stored. The authors show that it compiles to efficient native code. | abstract | [Racordon et al., 2021](https://arxiv.org/abs/2106.12678) |
| E18 | Hylo is a systems language built on value semantics. Its subscripts lend a value to the caller instead of returning a reference. | text | [Hylo](https://hylo-lang.org/) |
| E19 | Pony's type system separates `iso` (isolated, mutable, can be sent) from `val` (immutable, can be shared). | text | [Pony tutorial](https://tutorial.ponylang.io/reference-capabilities/reference-capabilities.html) |
| E20 | Verona is Microsoft's research language for concurrent ownership. | text | [microsoft/verona](https://github.com/microsoft/verona) |

## The two languages Ice is asked to beat

| ID | Fact | Read | Source |
|---|---|---|---|
| E21 | **Izel** (`07e1803`) is implemented in Rust, targets LLVM 17 and WebAssembly, and centres on effect rows, proof witnesses and zone arenas. It uses its own keywords, such as `forge`, `shape`, `given` and `give`. | text | [VoxDroid/izel](https://github.com/VoxDroid/izel) |
| E22 | Izel's published benchmarks are from v0.29.0 and its README says they have not been re-run on v0.109.0. Its notes disclose that Izel was built for the host CPU (AVX-512 and FMA) while C, C++ and Rust used the portable baseline, and that the two zone benchmarks compare an arena with ordinary heap allocation. | text | [benchmarks/RESULTS.md](https://github.com/VoxDroid/izel/blob/main/benchmarks/RESULTS.md) |
| E23 | Naive `fib(32)` makes 7,049,155 calls. Izel's reported 0.77 ms, which includes process start, means about 9.2 calls per nanosecond. No current CPU executes calls that fast, so the compiler must have removed most of them. The result shows a good optimisation, not faster calls. | calculated | [run_benchmarks.py](https://github.com/VoxDroid/izel/blob/main/benchmarks/run_benchmarks.py) |
| E24 | **Blood** (`19901bf`) is Anomaly's language: ownership checked at compile time, no garbage collector, no lifetime parameters, services as effects, structured tasks, LLVM and WebAssembly output, and an optional `@derive(std.SoA)`. Its call sites also mark `mut` and `move`. | text | [anomalyco/blood](https://github.com/anomalyco/blood) |
| E25 | Blood calls itself "early pre-alpha" and says its ownership checker "still accepts some unsafe programs". | text | [Blood security policy](https://github.com/anomalyco/blood/blob/dev/.github/SECURITY.md) |
| E26 | Blood reports that checking a one-line change to a compiler function took about 0.2 seconds in its 3.6 million lines. Its site reports wins over ripgrep, jq, simdjson and others. | text, vendor's own numbers | [README](https://github.com/anomalyco/blood), [blood-lang.org](https://blood-lang.org) |
| E27 | Blood keeps overflow checks in release builds and recommends comparing against Rust with overflow checks on and the same target CPU. | text | [Blood performance guide](https://github.com/anomalyco/blood/blob/dev/docs/guide/perf.md) |

## Versions, names and costs

| ID | Fact | Read | Source |
|---|---|---|---|
| E28 | Rust 1.101.0 was released on 2026-12-24. The latest LLVM release is 23.1.8. The latest `cranelift-object` is 0.139.1. | text | [Rust releases](https://blog.rust-lang.org/releases/), [LLVM](https://github.com/llvm/llvm-project/releases/latest), [docs.rs](https://docs.rs/cranelift-object/latest/cranelift_object/) |
| E29 | "Ice" is already the name of ZeroC's RPC framework, an active commercial product. | text | [ZeroC Ice](https://zeroc.com/ice) |
| E30 | GitHub Linguist already gives `.ice` to two languages, Slice and JSON. `.icy` is not used by any. | text | [languages.yml](https://github.com/github-linguist/linguist/blob/main/lib/linguist/languages.yml) |
| E31 | The crate name `ice` is taken on crates.io. | text | [crates.io](https://crates.io/crates/ice) |
| E32 | Standard GitHub-hosted runners are free for public repositories. Private repositories have an included allowance, and without a payment method, usage stops when it runs out. | text | [GitHub billing docs](https://docs.github.com/en/billing/concepts/product-billing/github-actions) |

## The final project

| ID | Fact | Read | Source |
|---|---|---|---|
| E33 | **Suave** (`8ba124f`, version 0.9.0) has 91,469 lines of Rust and 920 tests. A text search finds 64 `extern "system"` functions, 5 COM classes, 60 interface casts, 42 thread starts, 101 `static` or `thread_local` lines and 18 uses of system hooks. It uses Direct2D, DirectWrite, DirectComposition, WASAPI, WinHTTP and WinRT. Its licence is GPL-3.0-only. | counted | [VoxDroid/Suave](https://github.com/VoxDroid/Suave) |
| E34 | Suave's own measurements: 3.3 MB program, 4 MB memory at rest, about 0.1% of one core when idle, 1 to 3 ms of work for a picture at 180 Hz. Its docs warn that they come from one computer and several versions. | text | [performance.md](https://github.com/VoxDroid/Suave/blob/main/docs/performance.md) |
| E35 | Microsoft publishes machine-readable descriptions of the Windows API as the NuGet packages `Microsoft.Windows.SDK.Win32Metadata` and `Microsoft.Windows.SDK.Contracts`. | package list read | [win32metadata](https://github.com/microsoft/win32metadata) |

## Raw numbers for E9

AMD Ryzen 5 5600G, Windows 11, `rustc 1.100.0 -C opt-level=3 -C target-cpu=native`, median of 31 samples. The machine was not isolated, so treat small differences as noise.

| Elements | Rows, ns per element (run 1 / 2) | Columns, ns per element (run 1 / 2) | Ratio (run 1 / 2) |
|---:|---:|---:|---:|
| 1,000 | 0.2290 / 0.2301 | 0.0345 / 0.0293 | 6.6x / 7.9x |
| 10,000 | 0.2755 / 0.2715 | 0.0336 / 0.0349 | 8.2x / 7.8x |
| 100,000 | 0.3369 / 0.3371 | 0.0536 / 0.0528 | 6.3x / 6.4x |
| 1,000,000 | 2.4862 / 2.5678 | 0.0415 / 0.0428 | 59.9x / 60.0x |
| 10,000,000 | 3.3835 / 3.5672 | 0.3328 / 0.3984 | 10.2x / 9.0x |

At one million elements the rows take 32 MB and the columns 4 MB. The columns fit in this CPU's cache and the rows do not, which is the likely reason for the 60x step.
