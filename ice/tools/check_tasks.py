"""Fail if an open checklist item has no complete task card, or a card has no item."""
import re
import sys

from check_reviews import FOUNDING, ROOT, read_items
from next_task import all_cards, missing_fields


def find_problems(numbers: list[str], cards: dict[str, str]) -> list[str]:
    problems = [f"{n} has no card in docs/tasks/" for n in numbers
                if n not in cards and n.rsplit(".", 1)[0] not in cards]
    problems += [f"card {n} has no checklist item" for n in cards if n not in numbers]
    problems += [f"card {n} lacks {', '.join(missing_fields(c))}" for n, c in cards.items() if missing_fields(c)]
    return problems


def main() -> int:
    items = read_items((ROOT / "CHECKLIST.md").read_text(encoding="utf-8"))
    numbers = [number for _, number, _ in items if number not in FOUNDING]
    problems = find_problems(numbers, all_cards())
    table = (ROOT / "docs/capabilities.md").read_text(encoding="utf-8").split("## Left out")[0]
    named = {n for row in re.findall(r"^\|.*\| ([\d., ]+) \|$", table, re.M) for n in row.split(", ")}
    problems += [f"docs/capabilities.md names {n}, which is not an item" for n in sorted(named - set(numbers))]
    print("\n".join(problems) or f"{len(numbers)} items have complete cards")
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main())
