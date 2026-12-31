# Task cards

One card for every item in [CHECKLIST.md](../../CHECKLIST.md). `python tools/next_task.py` prints the next one.

Each card has:

- **Read** the spec parts that decide the behaviour. Read them first, even if you think you know them.
- **Files** where the work goes. Create them if they do not exist. A file not listed here usually should not change.
- **Do** what must exist afterwards. All of it.
- **Test** the least that must be tested, besides what 100% coverage needs.
- **Traps** the mistakes most likely here.

Every card also includes, without repeating it: [no-guessing.md](../implementation/no-guessing.md), the definition of done in [quality.md](../implementation/quality.md), and a review as in [acceptance.md](../implementation/acceptance.md).

If a card conflicts with the spec, the spec wins, and you log the conflict. Where a card says to add something to a locked file, use `docs/as-built.md`: see [hard-wall.md](../implementation/hard-wall.md).
