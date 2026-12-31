# Tests, coverage and benchmarks

One command runs every gate: `python tools/check_all.py`. It must pass before every commit. CI runs the same command.

## 1. Coverage: 100%, no exclusions

`python tools/check_coverage.py` measures the Rust workspace with `cargo llvm-cov` on the nightly toolchain, because branch coverage needs it. It fails unless **lines, regions, functions and branches are all exactly 100%**. The Ice standard library has its own gate (checklist 7.12), measured by the Core IR interpreter.

How to reach 100% honestly:

- **No `#[coverage(off)]`, no ignored files, no lowered numbers.** Changing the gate needs the owner (D21).
- **Make impossible states impossible in the types.** An `unreachable!()` arm can never be covered, so change the data type until the arm is not needed.
- **Pass in what can fail.** Disk errors, a missing linker and a full pipe are tested with a fake writer, file system or command runner.
- **Keep `main` to one line** that calls a tested function.
- **Exit normally.** A process that aborts loses its coverage data. The runtime's panic path prints and then calls the platform's normal exit with code 101.
- **Avoid needless generics** in compiler code. Each instance has its own regions.
- **Delete code that no test can reach.** It is dead.

**Coverage shows that a line ran, not that it is right.** A test without a meaningful assertion does not count. From phase 3 on, `cargo mutants` runs on `ice_own`, `ice_core` and `ice_opt`. Every surviving mutant needs a new test, or a note in `tests/mutants.md` that says why it changes nothing.

## 2. Kinds of test

| Kind | Where | What it proves |
|---|---|---|
| Unit | Beside the code | Each function |
| Snapshot | `tests/ui/*.icy` with `.stderr` | Exact error messages |
| Core IR | `tests/core/*.core` | Each stage alone |
| Run | `tests/run/*.icy` with `.stdout` | Behaviour. Runs on the interpreter, Cranelift and LLVM. All must agree. |
| Memory pairs | `tests/own/E03xx_*.icy` | Each error fires, and a similar valid program passes |
| Grammar | `tools/check_grammar.py` | Samples parse. From 1.6, the real parser and the Lark grammar must agree on every sample and on generated programs. |
| Fuzz | `fuzz/` | No crash on any input. Generated safe programs run the same everywhere, with no sanitizer report. |
| Rebuild | `tests/rebuild/` | Cached and clean builds are identical |

**Every bug fix starts with a failing test.** Never delete, skip or weaken a test to make a change pass. If a test is wrong, say why in the commit message.

## 3. Benchmarks

Speed claims are easy to get wrong. Changing only code layout can change the result (E10), and different compiler flags can decide a comparison (E22). So:

1. **Same work.** Every version prints a checksum. If they differ, the result is thrown away.
2. **Same rules.** Same machine, same run, same CPU target, comparable optimisation level. Rust runs twice: with its defaults, and with `-C overflow-checks=yes`.
3. **Fair rivals.** Write the version an expert would write. If Ice uses an arena or columns, the rival gets a second version that does too.
4. **No vanished work.** Inputs come from arguments, and results are printed. If a result implies more than one call per CPU cycle or so, inspect the machine code before publishing (E23).
5. **Enough samples.** At least 30 runs of each, in alternating order, with a varied environment size and link order. Report the median and a 95% interval.
6. **No winner inside the noise.** If the intervals overlap, the result is "no difference".
7. **Publish losses.** Every benchmark in the suite appears in the report, with versions, flags, CPU and raw data.

| Suite | Contents | Target |
|---|---|---|
| Core | n-body, spectral-norm, fannkuch, mandelbrot, binary trees, sorting, hash map, JSON parse, text search, matrix multiply, SHA-256, LRU cache | P1, P4 |
| Layout | One, two and all fields read, at four sizes, in rows and columns | P2 |
| Sharing | 1 to N threads reading one large map: `freeze` against `Arc` | Reported |
| Compile | 1,000, 10,000 and 100,000 generated lines: clean, no change, body change, signature change | P3 |

Rivals are C (clang), Rust, Go, Izel and Blood, each if it can be installed for free on the machine. A missing rival is listed as missing. Benchmarks run locally, because shared CI machines are too noisy. The result goes in `bench/results/`, and `docs/performance.md` is generated from it.

## 4. Definition of done for any task

1. The behaviour matches the spec, or the spec is updated in the same commit.
2. Tests cover success, failure and edges.
3. `python tools/check_all.py` passes.
4. `CHANGELOG.md` is updated if a user could notice.
5. A fresh reviewer has accepted it, as described in [acceptance.md](acceptance.md). Only then is the box ticked.
