# Blockers

Questions that only the owner can answer, and problems that three attempts did not solve. The format is in [hard-wall.md](implementation/hard-wall.md). Answered entries are removed in the commit that applies the answer.

## AGENTS.md: steps that were unclear to a new builder

Question: may these words be added to AGENTS.md?
Searched: the auditor of phase 0 followed AGENTS.md from a clean clone. Nothing stopped them.
Options: A add the five notes below. B leave AGENTS.md as it is.
Works without it: everything. Until then, know that:

- Before `.venv` is active, Debian and Ubuntu have only `python3`, and Windows has only `python`.
- On Windows, the C linker comes with the MSVC build tools of Visual Studio.
- Pushing needs a Git name and email address. Opening a pull request needs `gh` or the website.
- A new branch starts from the newest work. If a pull request of the builder is open, that is its branch, not `main`.
- A new crate also needs its `Cargo.toml` and changes `Cargo.lock`, even if the card does not name them.

Status: waiting for the owner, blocks nothing
