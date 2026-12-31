# Phase 0: Foundation

### 0.7
**Read** compiler.md section 1. **Files** `tools/check_deps.py`, `tools/test_tools.py`, `tools/check_all.py`.
**Do** Run `cargo metadata --format-version 1 --locked`. Keep the crate order and the allowed external crates as two lists in the script, copied from compiler.md. Fail if a crate uses one that is above it, or a direct dependency that is not allowed. Development dependencies are checked against the test list. Add the script to `check_all.py` and to `LOCKED`, then relock with a reason.
**Test** Pure functions that take the parsed metadata: valid, upward use, unknown external crate, test-only crate used in normal code.
**Traps** Indirect dependencies are not checked, only direct ones. `cranelift-*` is a prefix.

### 0.8
**Read** no-guessing.md. **Files** `tools/check_docs.py`, `tools/test_tools.py`, `tools/check_all.py`.
**Do** For every `.md` file: relative links lead to a file that Git knows, with the same upper and lower case, and `#anchors` to a heading. This covers inline links, link definitions, and `href` and `src` in HTML. `(E9)`-style evidence IDs exist in evidence.md, and `D9`-style IDs in decisions.md. Every code made of `E` or `W` and four digits in `docs/`, `crates/` and `tests/` is in the tables of reference.md section 2 or memory.md section 11, without exceptions. Text in code fences, inline code and HTML comments is not checked for links and IDs. Code blocks written only by indenting are not used in this repository, so their text is checked like any other. A fence that is never closed is an error. Every checklist item has a card, which `check_tasks.py` already does, so do not repeat that. Do not open web links, because CI must work offline.
**Test** One good and one bad sample for each rule. **Traps** Skip fenced code when looking for links: `f[a](b)` is not a link. `E9` is evidence, `E0301` is an error code.

### 0.9
**Read** quality.md section 2. **Files** `crates/ice_cli/tests/ui.rs`, `tests/ui/`, `docs/implementation/quality.md`.
**Do** For each `tests/ui/NAME.icy`, run the real `ice check` on it and compare the error output with `NAME.stderr`. With `ICE_UPDATE=1`, write the file instead. Turn `\r\n` into `\n`, and the temporary folder into `$DIR`. A `.stderr` without an `.icy` is an error. Until `ice check` exists, start with `tests/ui/cli/NAME.args`, which holds command-line arguments, and test `ice melt`.
**Test** The runner itself: match, difference, missing file, leftover file. **Traps** Updating must never happen in CI: fail if both `CI` and `ICE_UPDATE` are set.

### 0.10
**Read** acceptance.md, "Phase audit". **Files** `docs/reviews/0.10.toml`.
**Do** Clone into an empty folder with a short path, follow only AGENTS.md to install the tools, and run `check_all.py`. Fix every unclear step in AGENTS.md. **Test** The clone passes on this machine and CI is green. **Traps** Tools you installed earlier can hide a missing step. List what was already installed.
