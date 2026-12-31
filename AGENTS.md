# Guide for AI agents

You are building Ice, a memory-safe systems language. The design is finished. Your job is to work through [CHECKLIST.md](CHECKLIST.md) from top to bottom until every box is ticked.

## Start of every session

1. Read this file, then [no-guessing.md](docs/implementation/no-guessing.md). It matters more than anything you remember. Then read [hard-wall.md](docs/implementation/hard-wall.md).
2. Run `python tools/next_task.py`. It prints the next item and its card. Read what the card names under **Read**.
3. Run `python tools/check_all.py`. If it fails before you change anything, fix that first.

### First time on a machine

You need Git, Python 3.11 or newer, OpenSSH (for `ssh-keygen`), a C linker (on Windows, the MSVC build tools of Visual Studio), Rust from [rustup](https://rustup.rs), a Git name and email address, and `gh` or the website for pull requests. On Debian or Ubuntu:

```sh
sudo apt-get install -y git build-essential openssh-client python3-venv
```

Then, on every system, in the repository:

```sh
rustup toolchain install stable --component clippy,rustfmt
rustup toolchain install nightly --component llvm-tools
cargo install cargo-llvm-cov --locked
python3 -m venv .venv
.venv/bin/python -m pip install lark==1.3.1
```

Run every script with that Python: `.venv/bin/python tools/check_all.py`, or activate the environment first. Until then, Debian and Ubuntu know only `python3`, and Windows only `python`. On Windows the path is `.venv\Scripts\python`, and the repository must be in a short folder such as `C:\dev\ice`, because the linker fails on very long paths.

### Branches

- One agent works on the repository at a time, on one branch. Two agents would take the same item.
- Work on the branch the owner names. If they name none and a pull request of an earlier builder is open, go on with its branch, because `main` is older. Otherwise use `build/phase-N` from `main`, and open one pull request for it, so that CI runs.
- Merge only with a merge commit, never by squash or rebase, and only if the owner says so or has allowed it for the session.
- Items 2.12, 5.13, 8.17 and phase 13 need Windows or macOS. CI runs those on free machines while the repository is public. Item 8.17 and phase 13 also need a real Windows 11 desktop: if you have none, log a blocker for the owner.

## The loop

1. Take the first unticked item. Do not skip ahead.
2. Write the tests first, from the spec.
3. Write the smallest code that passes.
4. Run `python tools/check_all.py` until it passes.
5. Commit with the box still open. Message: `3.8: track initialised places`.
6. Start a **fresh reviewer** with the prompt that `python tools/next_task.py --review` prints. The rules are in [acceptance.md](docs/implementation/acceptance.md). You may not review your own work.
7. If it rejects, fix every finding, commit, and start a new reviewer.
8. If it accepts, commit `docs/reviews/3.8.toml` together with the ticked box. Message: `3.8: accepted`.
9. Push, and go on to the next item. Do not stop to ask whether to continue.

The owner will not audit your work. The gates and the reviewer decide what is accepted, so treat a rejection as useful and a quick approval as suspicious.

A new crate also needs its `Cargo.toml` and changes `Cargo.lock`, even if the card does not name them.

If an item is too large for one commit, add sub-items below it (`3.8.1`, `3.8.2`). Never delete or reword an item to make it easier.

## Rules that are never broken

- **Stay inside the design.** If it is not written, you do not decide it. See [hard-wall.md](docs/implementation/hard-wall.md).
- **Coverage stays at 100%** for lines, regions, functions and branches, with no exclusions. Never weaken a gate, skip a test or edit a snapshot just to get green.
- **Never tick a box without an accepted verdict.** `tools/check_reviews.py` blocks it. If something is partly done, leave it open and write what is missing under it.
- **Never guess.** Every name, number, format and claim comes from a file, a tool's output or a source you opened in this session.
- **Never invent a number.** Benchmarks come from the runner. Facts come from `docs/evidence.md` with a source.
- **Safety before speed.** If you are unsure whether a program is safe, the compiler rejects it.
- **`unsafe` Rust lives only in `ice_rt`**, and each use has a `// SAFETY:` comment.
- **Spend nothing.** No paid service, no paid API, no new account. If the repository is private, CI minutes are limited, so batch your pushes and rely on local runs.
- **No secrets** in the repository. The release uses only the built-in `GITHUB_TOKEN`.
- **No AI credit** in commits, code, docs or release notes. No co-author lines for AI tools.

## When the design is unclear or wrong

The order of authority is `docs/spec/grammar.lark` for syntax, `docs/spec/memory.md` for safety, `docs/spec/std.md` for library names, `docs/spec/language.md` for everything else about the language, `docs/implementation/reference.md` for formats and codes, then the other files in `docs/implementation/`, the task cards, and `docs/MASTER.md`.

- **The design is a hard wall.** You may not change it, extend it, or fill a gap yourself. [hard-wall.md](docs/implementation/hard-wall.md) says what you may decide, and how to log a question for the owner and go on with other work.
- **Two documents disagree:** follow the higher one in the list above, and log it.
- **A hole in memory safety:** reject the unsafe programs at once, add the test, and log it.
- **Stuck after three real attempts:** write what you tried in `docs/blockers.md`, then take the next item that does not depend on it. Return before the phase gate.

- **Never rewrite history** that a verdict names: no squash, no rebase, no force push.

## Which role are you?

| If you were asked to | You are the | Read |
|---|---|---|
| Continue building | Builder | This file |
| Review a commit | Reviewer | [acceptance.md](docs/implementation/acceptance.md). Do not edit the code. |
| Close a phase | Auditor | [acceptance.md](docs/implementation/acceptance.md), "Phase audit" |

If your tool cannot start another agent, end your session after step 5 and write the ready-made reviewer prompt as your last message.

## If you are a smaller model

You can do good work here. Keep to these limits:

- Do one item, or one part of an item, per session. Split it into sub-items first if the card has more than three separate results.
- Keep changes under about 200 lines before you run the tests and commit.
- Copy the structure of finished code next to yours.
- Do not take 3.8 to 3.15, 5.3 to 5.6, 6.3, 6.6, 8.5, 8.6, 8.13 or 11.3 to 11.5 if a stronger model is available. If none is, take them in smaller steps with two reviewers instead of one.
- When you are lost, stop and run `python tools/next_task.py` again.

## Style

- Rust: `rustfmt` defaults, no Clippy warnings, no `unwrap` outside tests. Functions do one thing.
- Comments say why, not what.
- Docs use short sentences and plain words. No hype words such as "blazing" or "revolutionary".
- Error messages say what is wrong, where, and what to do.

## Only the owner does these

Uploading the social preview image, trademark checks and announcing the release do not block the checklist. Signing design changes, answering `docs/blockers.md`, keeping the repository public, and lending a Windows 11 desktop for 8.17 and phase 13 do.
