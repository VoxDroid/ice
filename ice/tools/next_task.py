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


def main(arguments: list[str]) -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    items = read_items((ROOT / "CHECKLIST.md").read_text(encoding="utf-8"))
    wanted = [a for a in arguments if not a.startswith("--")]
    chosen = next((i for i in items if (i[1] == wanted[0] if wanted else not i[0])), None)
    if chosen is None:
        print(f"no item {wanted[0]}" if wanted else "Every box is ticked. Ice is finished.")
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
