"""Show the next checklist item with everything needed to do it.

Usage: python tools/next_task.py             the next open item and its card
       python tools/next_task.py 3.8         one item
       python tools/next_task.py --review    the reviewer prompt for the last commit
"""
import pathlib
import re
import subprocess
import sys

from check_reviews import read_items

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIELDS = ("Read", "Files", "Do", "Test", "Traps")


def read_cards(text: str) -> dict[str, str]:
    """Map item numbers to the text of their cards."""
    parts = re.split(r"^### (\d+(?:\.\d+)+)\n", text, flags=re.M)
    return {number: body.strip() for number, body in zip(parts[1::2], parts[2::2])}


def all_cards() -> dict[str, str]:
    cards = {}
    for path in sorted((ROOT / "docs/tasks").glob("phase-*.md")):
        cards.update(read_cards(path.read_text(encoding="utf-8")))
    return cards


def missing_fields(card: str) -> list[str]:
    return [field for field in FIELDS if f"**{field}**" not in card]


def choose(items: list[tuple[bool, str, str]], wanted: str | None, blocked: str) -> tuple[bool, str, str] | str:
    """The wanted item, or the first open one that is not blocked. Otherwise a sentence for the agent."""
    if wanted:
        return next((item for item in items if item[1] == wanted), f"no item {wanted}")
    headings = re.findall(r"^#+ (\d+(?:\.\d+)+)\b(.*)$", blocked, re.M)
    explained = {number for number, title in headings if "reopened" not in title.lower()}
    skipped = []
    for item in items:
        done, number, body = item
        if done:
            continue
        if number in explained:
            skipped.append(number)
            continue
        if skipped and body.startswith("**Gate:**"):
            break
        if any(other.startswith(f"{number}.") and not is_done for is_done, other, _ in items):
            continue  # its sub-items come first
        return item
    if skipped:
        return f"Only blocked items are left before the next gate: {', '.join(skipped)}. Ask the owner to answer docs/blockers.md."
    return "Every box is ticked. Ice is finished."


def main(arguments: list[str]) -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    items = read_items((ROOT / "CHECKLIST.md").read_text(encoding="utf-8"))
    wanted = [a for a in arguments if not a.startswith("--")]
    blockers = ROOT / "docs/blockers.md"
    blocked = blockers.read_text(encoding="utf-8") if blockers.exists() else ""
    chosen = choose(items, wanted[0] if wanted else None, blocked)
    if isinstance(chosen, str):
        print(chosen)
        return int(bool(wanted))
    _, number, body = chosen
    if "--review" in arguments:
        guide = (ROOT / "docs/implementation/acceptance.md").read_text(encoding="utf-8")
        prompt = re.search(r"### Reviewer prompt\n+```text\n(.*?)```", guide, re.S).group(1)
        head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
        print(prompt.replace("<id and text from CHECKLIST.md>", f"{number} {body}").replace("<hash>", head)
              .replace("<id>", number))
        return 0
    card = all_cards().get(number) or all_cards().get(number.rsplit(".", 1)[0], "no card: write one first")
    print(f"ITEM {number}: {body}\n\n{card}\n\n"
          "ALWAYS: look things up, never guess (docs/implementation/no-guessing.md).\n"
          "THEN:   python tools/check_all.py, commit with the box open, python tools/next_task.py --review")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
