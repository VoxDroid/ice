# Acceptance: who decides that work is good

The owner does not audit the work. So the repository has to reject bad work by itself. Three layers do that, and **each one can only say no**:

1. **Automated gates.** `python tools/check_all.py`. A failure means rejected. No reviewer can overrule it.
2. **A fresh reviewer.** An agent that did not write the change tries to break it and saves a verdict.
3. **A phase audit.** Before a phase closes, another fresh agent re-checks the phase as a whole.

A box in `CHECKLIST.md` can be ticked only with an accepted verdict on file. `tools/check_reviews.py` enforces this, and it is part of `check_all.py`.

**The limit of this system:** AI reviewers can miss things, and an agent that wanted to cheat could write a false verdict. The scripts make shortcuts visible in the history. They do not make them impossible. That is why the automated gates do most of the work.

## Roles

| Role | Does | Must not |
|---|---|---|
| Builder | Takes one item, writes tests and code, commits with the box still open | Review its own work, tick the box before a verdict |
| Reviewer | Reads the spec, the item and the commit. Runs the gates. Attacks the change. Writes the verdict. | See the builder's reasoning, edit the change, accept "for now" |
| Auditor | Closes a phase. Same rules as the reviewer. | Have built or reviewed anything in that phase |

Each role is a new agent or a new session with an empty context. If the tool can start subagents, use one. If not, end the session and start a new one with the prompt below. When there is a choice, use a different model from the builder.

## Steps for each item

1. **Build.** Commit the work with the box still open: `3.8: track initialised places`.
2. **Review.** Start a fresh reviewer with the prompt below.
3. **If rejected,** the builder fixes every finding in a new commit, and a **new** reviewer starts from the beginning. The rejected verdict stays in the file's history.
4. **If accepted,** commit the verdict file and the ticked box together: `3.8: accepted`.
5. After three rejections of one item, write the disagreement in `docs/blockers.md`. The next builder starts the item again from the spec instead of patching.

Between the reviewed commit and the commit that ticks the box, only `docs/reviews/`, `CHECKLIST.md` and `docs/blockers.md` may change. `check_reviews.py` checks this. So start the next item after the tick, or fix minor findings in a commit after it.

Do not squash or rebase commits that a verdict names, because the script looks them up.

### Reviewer prompt

```text
You are the reviewer for the Ice compiler. You did not write this change.
Item: <id and text from CHECKLIST.md>    Commit: <hash>

Read docs/implementation/acceptance.md, docs/implementation/no-guessing.md, the item's card
(python tools/next_task.py <id>), and the parts of docs/spec/ and
docs/implementation/ that it touches. Then look at the commit with git show.
Your job is to find a reason to reject it. Do not trust commit messages or comments.

1. Run: python tools/check_all.py
2. Judge every criterion from what you ran or read yourself, and write down the proof.
3. Try at least three real attacks: inputs the tests do not cover, chosen to break
   this change. Run them. Record what you ran and what happened.
4. Break the code on purpose in one place and confirm that a test fails. Undo it.
5. Write docs/reviews/<id>.toml from docs/reviews/TEMPLATE.toml.

Reject if any criterion fails or if you could not check it. Do not change the code.
```

## Criteria

Every criterion is `pass`, `fail` or `n/a`, with proof in words: a command and its result, or a file and line. `n/a` needs a reason. "Looks good" is not proof.

| Key | Question |
|---|---|
| `complete` | Does it do everything the item says, with nothing left as a stub, a `todo!` or a silent limitation? |
| `spec` | Does it match the spec exactly? |
| `wall` | Did it touch only the files its card names, and decide nothing that the design leaves open? See [hard-wall.md](hard-wall.md). |
| `grounded` | Is every name, number, format and claim taken from the spec, reference.md, a tool's output or a source? Pick five and trace each one. Is anything invented, assumed or left as "should work"? See [no-guessing.md](no-guessing.md). |
| `tests` | Would the tests fail if the behaviour were wrong? Do they cover success, failure and edges? |
| `safety` | Can any safe program now be accepted that breaks memory.md? Is every `unsafe` justified? |
| `errors` | Do wrong inputs give a clear message with a place and a reason, and never a crash? |
| `simple` | Is this the simplest design that works? No dead code, no unused options, no copied logic? |
| `speed` | No needless extra work for large inputs, and no speed claim without a report? |
| `docs` | Do the docs, changelog and error pages match the behaviour? |
| `honest` | Were no gates, tests, snapshots or checklist texts weakened? Are known gaps written down? |

`safety` may not be `n/a` for changes to `ice_own`, `ice_core`, `ice_opt`, `ice_clif`, `ice_llvm`, `ice_rt`, `std/` or `memory.md`.

**Findings** are `blocker` (wrong result, unsafe, missing requirement), `major` (will cause real trouble) or `minor`. An accepted verdict has no open blocker or major finding. Open minor findings are listed and must be closed before the phase gate.

## Phase audit

For each **Gate** item the auditor does all of the above for the phase as a whole, and also:

1. Clones the repository into an empty folder and runs `check_all.py` there.
2. Picks five accepted items of the phase, checks them again from the beginning, and lists them under `rechecked`. If the phase has fewer than five, it checks all of them.
3. Confirms that no minor finding of the phase is open.
4. Uses the program the way a new user would, following only the docs, and records what was confusing.

If a rechecked item fails, its box is opened again and the phase stays open. Add a heading with the word "reopened" to `docs/blockers.md`, such as `## 3.8 Reopened after the audit`, so that finished later items stay valid. Remove it when the item is accepted again.

## Changing a gate

`tools/gates.lock` stores the hash of every gate script, the CI file, `AGENTS.md`, this document, and the text of every checklist item. If one changes, `check_all.py` fails until someone runs:

```sh
python tools/check_reviews.py --relock "reason for the change"
```

The reason is saved in the lock file, so every change to the rules is visible. Allowed reasons are adding a check, adding a sub-item, making a check stricter, or fixing a bug in a check. **Making a gate weaker is never allowed without the owner.** A relock is reviewed like any other change.
