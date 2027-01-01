# Phase 0: Foundation

### 0.7
**Read** compiler.md section 1. **Files** `tools/check_deps.py`, `tools/test_tools.py`, `tools/check_all.py`.
**Do** Run `cargo metadata --format-version 1 --locked`. Keep the crate order and the allowed external crates as two lists in the script, copied from compiler.md. Fail if a crate uses one that is above it, or a direct dependency that is not allowed. Development dependencies are checked against the test list. Add the script to `check_all.py` and to `LOCKED`, then relock with a reason.
**Test** Pure functions that take the parsed metadata: valid, upward use, unknown external crate, test-only crate used in normal code.
**Traps** Indirect dependencies are not checked, only direct ones. `cranelift-*` is a prefix.

### 0.8
**Read** no-guessing.md. **Files** `tools/check_docs.py`, `tools/test_tools.py`, `tools/check_all.py`, `tools/check_reviews.py` (its `LOCKED` list).
**Do** Documents use a plain form of Markdown, and the script rejects everything else with a message that says what to write. So it needs no real Markdown parser:

- A code fence is a line with only spaces, three or more backticks, and at most one word after them. It is closed by a line with only as many or more backticks. No `~~~`.
- Inline code begins and ends on one line. A backtick without a partner on its line is an error.
- A heading is `#` to `######` at the start of a line. It has no HTML and no `_emphasis_`. A line of only `=` or `-` directly under text is an error.
- A link is `[text](target)` on one line. The target has no spaces, quotes, backslashes, brackets or `<`. In HTML, `href` and `src` are written `href="target"`. Link definitions such as `[name]: target` are errors.

Then it checks, outside code fences and inline code: each relative target, without its `#anchor`, is a file or folder that is in the repository (tracked, or new and not ignored), with the same upper and lower case. Each `#anchor` is the name GitHub gives to a heading of that file. Evidence IDs such as (E9) are rows of evidence.md, and decision IDs such as D9 rows of decisions.md. Link targets are not searched for IDs. Web links are not opened, because CI must work offline.

It also checks every file in `docs/`, `crates/` and `tests/`, code included: each error code, which is `E` or `W` and four digits that no letter or digit touches, is in the table of reference.md section 2, memory.md section 11 or as-built.md. Verdicts in `docs/reviews/` are not searched for codes, because they quote attacks.
**Test** One good and one bad sample for each rule above. **Traps** `f[a](b)` in a code fence is not a link. `E9` is evidence, `E0301` is an error code.

### 0.9
**Read** quality.md section 2. **Files** `crates/ice_cli/tests/ui.rs`, `tests/ui/`.
**Do** For each `tests/ui/NAME.icy`, run the real `ice check` on it and compare the error output with `NAME.stderr`. With `ICE_UPDATE=1`, write the file instead. Turn `\r\n` into `\n`, and the temporary folder into `$DIR`. A `.stderr` without an `.icy` is an error. Until `ice check` exists, start with `tests/ui/cli/NAME.args`, which holds command-line arguments, and test `ice melt`.
**Test** The runner itself: match, difference, missing file, leftover file. **Traps** Updating must never happen in CI: fail if both `CI` and `ICE_UPDATE` are set.

### 0.10
**Read** acceptance.md, "Phase audit". **Files** `docs/reviews/0.10.toml`.
**Do** Clone into an empty folder with a short path, follow only AGENTS.md to install the tools, and run `check_all.py`. Write every unclear step in AGENTS.md into `docs/blockers.md`. **Test** The clone passes on this machine and CI is green. **Traps** Tools you installed earlier can hide a missing step. List what was already installed.
