# No guessing

You may be a small model, a tired one, or one that has never seen this project. That is fine. **You do not need to know things. You need to look them up.** Work that follows this page is good work, even if it is slow.

## The one rule

> Before you write a name, number, format, flag, function or fact, be able to point to the file, command output or web page where you saw it **in this session**.

If you cannot point to it, you are guessing. Stop and use the table.

| You need | Look here, in this order |
|---|---|
| What to do next | `python tools/next_task.py` |
| Ice syntax | `docs/spec/grammar.lark`, then test your sample with `python tools/check_grammar.py` |
| What Ice code means | `docs/spec/language.md`, with small questions in section 12 |
| Whether a program is safe | `docs/spec/memory.md` |
| A standard library name | `docs/spec/std.md` |
| An error code, message, limit, layout, file format, runtime function | `docs/implementation/reference.md` |
| Why something is the way it is | `docs/decisions.md` |
| What our own code offers | `grep -rn "pub fn" crates/NAME/src`, then read the function |
| A Rust standard library function | `rustup doc --std`, or `https://doc.rust-lang.org/std/` |
| A crate's functions | The **exact version in `Cargo.lock`**: its source in `~/.cargo/registry/src/`, or `https://docs.rs/CRATE/VERSION/` |
| A tool's options | `TOOL --help` on this machine |
| LLVM instructions and attributes | `https://releases.llvm.org/23.1.0/docs/LangRef.html`, the pinned major version |
| Cranelift | The `docs.rs` page of the version in `Cargo.lock` |
| Operating system calls | The Linux man pages, Microsoft Learn, or Apple's documentation |

## If the answer is nowhere

1. Search the repository: `grep -rniE "word|other word" docs crates std`.
2. If it is a **small** question (a name, a wording, an order), choose the simplest option that fits the principles in MASTER.md section 3. Add it to the right spec file and one line to `docs/decisions.md`. Now it is decided.
3. If it could change **safety, a public format or a target**, do not choose alone. Write the question and two options in `docs/blockers.md` under `## ITEM-NUMBER`, let a fresh reviewer pick one, then record it as a decision.
4. Never leave a silent assumption in code.

## How to work when you are not sure

- **Small steps.** Change one thing, run the tests, commit. If more than about 200 lines are uncommitted, you are going too far.
- **Read before you write.** Open the whole file you will change and one finished neighbour that does something similar. Copy its style.
- **Let the machine answer.** Do not reason about whether code compiles, a test passes or a number is right. Run it.
- **Quote, don't recall.** In commit messages and reviews, paste the command and the last lines of its output.
- **One failure at a time.** Read the first error fully. Fix it. Run again.
- **Three tries.** After three different failed attempts at one problem, write down what you tried in `docs/blockers.md` and start again from the spec.
- **If a tool call fails,** say so. Never write what it "would have" printed.

## Words that mean you are guessing

"should work", "probably", "typically", "I believe", "as usual", "similar to Rust", "tests would pass", "for brevity", "the rest stays the same". When you notice one, replace it with something you checked.

## Mistakes that models make in this project

| Mistake | Truth |
|---|---|
| Writing Rust inside `.icy` files: `&x`, `&mut`, `impl<T>`, `Vec`, `String`, `println!`, `::`, `let mut`, `'a` | Ice has `mut x`, `take x`, `[T]`, `List`, `Str`, `sys.out.line`, `.`, `var`, and no lifetimes |
| Struct literals with braces | `Point(x: 1.0, y: 2.0)` |
| `&&`, `\|\|`, `!` | `and`, `or`, `not` |
| `let ... else` | `let ... otherwise` |
| Iterator chains such as `.iter().map().collect()` | A `for` loop with an each function |
| Returning a tuple, struct or `Option` with a view inside | Not possible (M3). Use `maybe view`, a closure, or positions. |
| Inventing a crate function, or using one from another version | Read the version in `Cargo.lock` |
| Adding a dependency | Only those in compiler.md section 1 |
| Making a test pass by changing the expected output | Only when the spec proves the old output wrong. Say so in the commit. |
| `todo!()`, `unimplemented!()`, empty functions, "not supported yet" | An item is complete or its box stays open |
| `#[allow(...)]` to silence a warning | Fix the cause |
| Benchmark or fuzz numbers from memory | Only from a file the tool wrote |
| Emitting `nsw`, `nuw`, `inbounds` or `noalias` because it looks faster | Only with the proof that compiler.md section 7 asks for |
| Reporting success for a step that was skipped | Write "not run" and why |

## Worked example

> **Task:** the lexer meets `0x` with no digits.
>
> *Guessing:* "I'll return an error called `InvalidHexLiteral`."
>
> *Looking up:* reference.md section 2 has `E0005`, "number has no digits after its prefix". Section 3 shows the format. compiler.md section 2 says the lexer never fails and makes an error token instead. So: report `E0005` at the prefix, return an error token, continue. The tests are `0x`, `0b`, `0x_`, `0xG` and `0x` at the end of the file.

## Blind spots

Go through this list before you ask for a review. Each line has broken a real compiler, or is specific to this design.

**Text and files**
- Empty file, file without a final newline, `\r\n`, a byte order mark, NUL bytes, invalid UTF-8
- Characters of 2, 3 and 4 bytes in text, comments and error columns. Hidden direction characters (`E0008`).
- Names that differ only by letter case on Windows and macOS (`E0218`). Windows device names such as `con` and `nul`. Paths with spaces, non-ASCII letters or more than 260 characters.
- Files that vanish, are locked, are folders, are links, or change while being read
- Two `ice` processes in one folder. A process killed while writing the cache.

**Numbers**
- Smallest value: `-MIN`, `MIN / -1`, `MIN % -1`, `abs(MIN)`, and the literal for `MIN`
- 0, 1, -1, the maximum, and one past each limit
- Size calculations that overflow before allocation
- `-0.0`, `NaN`, infinity, subnormal numbers, rounding halfway cases. Float text must read back exactly.

**Data and memory**
- Empty, one element, exactly full, one more than full
- Zero-sized types in every collection
- Alignment above 16
- A value dropped twice or never: early `return`, `break`, `fail`, `?`, a loop that runs zero times, a move in only one branch, a partly moved struct
- Dropping a chain of one million boxes
- A panic while another task runs

**Compiler**
- Deep nesting must give `E0110`, never a stack overflow
- Errors inside code that already has errors. No second error for the same cause.
- Unused, recursive and mutually recursive functions. Code after `return`.
- The same result whatever the thread count, file order, hash order, folder or date
- Generic code that is never used is still checked

**Tasks**
- Zero tasks, more tasks than cores, a task that fails first or last, a failure during cancelling
- A test that passes 99 times out of 100 is a failing test. Find the race.

**Systems**
- Run on Linux, Windows and macOS. If you have only one, say which ones were not run and let CI check them.
- No compiler, no linker, no network, no write permission, a full disk, a closed output pipe
- Output that is not a terminal. `NO_COLOR`. A console that is not UTF-8.

**Process**
- Does a doc, example, changelog or `ice explain` page now say something false?
- Did you add a user-visible string, limit, code or format that is not in reference.md?
- Would the test still pass if you deleted the new code? If so, it tests nothing.
