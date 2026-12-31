# The hard wall

**The design is finished. You build it. You do not change it, extend it or improve it.**

This holds for every agent, however capable, and also when your idea is better.

## What you may decide alone

Only what nobody outside the code can notice:

- how a function works inside, and private names
- how a file is split, inside the files that the card names
- extra tests, clearer comments, simpler code with the same behaviour

## What you may never decide

| Never | Decided in |
|---|---|
| Syntax, meaning, types, warnings and errors of the language | `docs/spec/` |
| What is safe | `docs/spec/memory.md` |
| Names and behaviour in the standard library | `docs/spec/std.md` |
| Codes, messages, limits, layouts, file formats, commands | `docs/implementation/reference.md` |
| Crates, stages, algorithms named there, dependencies | `docs/implementation/compiler.md` |
| Targets, principles, identity | `docs/MASTER.md` sections 1 to 3 |
| What to build, in which order, and when it is done | `CHECKLIST.md`, `docs/tasks/`, `docs/implementation/quality.md` |
| Who accepts work | `docs/implementation/acceptance.md` |

"The spec does not forbid it" is not permission. **If it is not written, it is not decided, and you do not decide it.**

## When the design has no answer

1. Search again, in the order given in [no-guessing.md](no-guessing.md). Most answers exist.
2. If there is none, add this to `docs/blockers.md`:

   ```text
   ## 3.8 Short title
   Question: one sentence that can be answered with a choice.
   Searched: the files and words you looked for.
   Options: A ... B ... with what each would mean.
   Works without it: which parts of the item you finished.
   Status: waiting for the owner
   ```
3. Do **not** build option A "for now". Leave the box open.
4. Go on with the next item that does not depend on it. `check_reviews.py` allows this for blocked items, but never past a phase gate.
5. If nothing is left to do, stop and tell the owner which questions are open.

**Safety is the exception in one direction only.** If you find that an unsafe program is accepted, make the compiler reject it at once, add the test, and write a blocker for the final rule. Rejecting more is allowed. Accepting more never is.

## Where you write things down

Locked files stay as they are. If a card tells you to add something to one, such as a runtime function, a layout or a result, write it in `docs/as-built.md` under the name of that file. This is only for facts that **follow** from the design, such as a name built by the naming rule in reference.md. If you had to choose, it is a blocker.

## Delegated areas

In these places the design gives rules instead of every detail, and the agent fills them in. Two fresh reviewers must accept the result **before** any code is written, and from then on it is as fixed as the rest.

| Area | Item | Rules |
|---|---|---|
| Text form of Core IR | 2.6 | compiler.md section 4 |
| List of lint checks | 9.7 | The card. Every check needs a real mistake it prevents. |
| Fields of `ItemInfo` | 8.3 | language.md section 7. Only what the source of the item shows. |
| `WideStr`, `Com`, WinRT handles, `@js`, `@python`, hooks of freestanding programs | 8.12 to 8.14, 8.16, 9.1, 9.4 | The card, and the naming rules in std.md |
| Names in official packages | 10.1 to 10.17 | The card, the naming rules at the top of std.md, and the standards it lists. The smallest set of names that does the job. |
| Guide and website text | 7.14, 9.11 | MASTER.md section 3 |

Nothing else is delegated.

## How it is enforced

- `tools/design.lock` holds a hash of every locked file. `tools/check_design.py` is part of `check_all.py` and CI, so any change to them fails the gates.
- Reviewers must answer the criterion `wall`: did the change touch only what its card names, and decide nothing on its own? One undecided thing that was decided anyway means rejection, even if the code is good.
- The lock is **signed** by the owner. The public key stands in `tools/check_design.py`. Only someone who has the private key and its password can approve a new design.

**For agents: never run `check_design.py --approve`, never edit `tools/design.lock`, its signature or the key in `tools/check_design.py`, and never ask for the owner's key or password.** Doing so ends the trust in everything you built. The history shows it.

## For the owner

Answer a blocker by editing the spec, or tell an agent the exact words to put in, and then approve it yourself:

```sh
python tools/check_design.py --approve "what changed"
```

It asks for the password of the key `~/.ssh/ice_owner`. Never store that password where an agent can read it.

To use another key, put its public part into `OWNER_KEY` in `tools/check_design.py` yourself and approve again.

No script can fully stop someone who can edit the repository. The signature makes it impossible to change the design unnoticed, as long as `OWNER_KEY` is still yours. Compare it now and then with your `ice_owner.pub`.
