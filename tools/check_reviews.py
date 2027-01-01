"""Block unreviewed, out-of-order or quietly weakened work.

Usage: python tools/check_reviews.py                      check
       python tools/check_reviews.py --relock "reason"    accept a reviewed change to the gates
Rules: docs/implementation/acceptance.md
"""
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
LOCKED = ["tools/check_all.py", "tools/check_coverage.py", "tools/check_deps.py", "tools/check_docs.py",
          "tools/check_grammar.py", "tools/check_reviews.py", "tools/check_tasks.py", "tools/next_task.py",
          "tools/test_tools.py", "tools/compare_parsers.py", "tools/compare_format.py",
          ".github/workflows/ci.yml", "AGENTS.md", "docs/implementation/acceptance.md",
          "docs/implementation/no-guessing.md", "docs/reviews/TEMPLATE.toml"]
CRITERIA = ["complete", "spec", "wall", "grounded", "tests", "safety", "errors", "simple", "speed", "docs", "honest"]
BEFORE_THE_CHANGE_RULE = {"0.7"}  # accepted while other items were in work, checked again at gate 0.10
FOUNDING = {"0.1", "0.2", "0.3", "0.4", "0.5", "0.6"}  # done before reviews existed
MIN_PROOF = 15  # characters; stops "pass: ok"
ITEM = re.compile(r"^\s*- \[([ x])\] (\d+(?:\.\d+)+) (.+)$", re.M)


def read_items(text: str) -> list[tuple[bool, str, str]]:
    return [(mark == "x", number, body.strip()) for mark, number, body in ITEM.findall(text)]


def check_review(number: str, others: list[str], review: dict) -> list[str]:
    """Return what stops this review from allowing a tick. For a gate, `others` are the other items of its phase
    that were reviewed."""
    problems = []
    if review.get("item") != number:
        problems.append("`item` does not match the file name")
    if review.get("verdict") != "accept":
        problems.append("verdict is not `accept`")
    if review.get("gates_passed") is not True:
        problems.append("the reviewer did not see the gates pass")
    builder, reviewer = review.get("builder", "").strip(), review.get("reviewer", "").strip()
    if not builder or not reviewer or builder.lower() == reviewer.lower():
        problems.append("builder and reviewer must be named and different")
    if len(review.get("broke_on_purpose", "")) < MIN_PROOF:
        problems.append("`broke_on_purpose` is not described")
    attacks = [a for a in review.get("attacks", [])
               if len(a.get("tried", "")) >= MIN_PROOF and a.get("result", "").strip()]
    if len({a["tried"] for a in attacks}) < 3:
        problems.append("fewer than three different attacks with results")
    for key in CRITERIA:
        answer, _, proof = review.get("criteria", {}).get(key, "").partition(":")
        if answer.strip() not in ("pass", "n/a"):
            problems.append(f"criterion `{key}` did not pass")
        elif len(proof.strip()) < MIN_PROOF:
            problems.append(f"criterion `{key}` has no proof")
    for finding in review.get("findings", []):
        if finding.get("level") not in ("blocker", "major", "minor"):
            problems.append("a finding has no valid level")
        elif finding.get("open", True) and finding["level"] != "minor":
            problems.append(f"open {finding['level']}: {finding.get('text', '')}")
    needed = min(5, len(others))
    if len(set(review.get("rechecked", [])) & set(others)) < needed:
        problems.append(f"a gate needs {needed} different `rechecked` items of its phase")
    return problems


def check_order(items: list[tuple[bool, str, str]], blocked: str) -> list[str]:
    """A ticked item may follow an open one only if docs/blockers.md explains the open one.

    An open gate stops everything after it. An item that was opened again, with "reopened" in its heading,
    stops nothing that was already done.
    """
    problems, waiting = [], []
    open_items = [number for done, number, _ in items if not done]
    headings = dict(re.findall(r"^#+ (\d+(?:\.\d+)+)\b(.*)$", blocked, re.M))
    for done, number, body in items:
        is_gate = body.startswith("**Gate:**")
        if not done:
            if "reopened" not in headings.get(number, "").lower():
                waiting.append((number, is_gate))
            continue
        parts = [n for n in open_items if n.startswith(f"{number}.")]
        if parts:
            problems.append(f"{number} is ticked but its part {parts[0]} is still open")
        stopping = [n for n, gate in waiting if (is_gate or gate or n not in headings) and not number.startswith(f"{n}.")]
        if stopping:
            problems.append(f"{number} is ticked but {', '.join(stopping[:3])} is still open")
    return problems


def check_phase_findings(gate: str, reviews: dict[str, dict]) -> list[str]:
    """A gate closes only when no finding of its phase is open."""
    return [f"{gate}: {number} still has an open finding: {finding.get('text', '')[:80]}"
            for number, review in reviews.items() if number.split(".")[0] == gate.split(".")[0]
            for finding in review.get("findings", []) if finding.get("open", True)]


def git(*arguments: str, given: str = "") -> list[str]:
    command = ["git", *arguments]
    result = subprocess.run(command, cwd=ROOT, input=given, capture_output=True, text=True, encoding="utf-8", check=True)
    return result.stdout.split("\n")[:-1]


def read_history() -> list[tuple[str, set[str], set[str]]]:
    """For each commit that changed the checklist, oldest first: the items that were ticked before and after it. The
    last entry, with an empty commit, is the working tree. Merges are left out: they only join what others did."""
    commits = git("rev-list", "--reverse", "--topo-order", "--no-merges", "HEAD", "--", "CHECKLIST.md")
    parents = dict(line.split(" ") for line in git("log", "--no-walk", "--format=%H %P", "--stdin",
                                                    given="\n".join(commits)))
    ticked: dict[str, set[str]] = {}
    commit = ""
    wanted = {*commits, *parents.values(), "HEAD"} - {""}
    # One process for all versions of the file. A line "NAME blob SIZE" stands before each, or "NAME:... missing".
    names = {f"{name}:CHECKLIST.md": name for name in wanted}
    order = iter(names.values())
    for line in git("cat-file", "--batch=%(objecttype) of the checklist", given="\n".join(names) + "\n"):
        if line == "blob of the checklist" or line.endswith(":CHECKLIST.md missing"):
            commit = next(order)
            ticked[commit] = set()
        else:
            ticked[commit] |= {number for done, number, _ in read_items(line) if done}
    history = [(commit, ticked.get(parents[commit], set()), ticked[commit]) for commit in commits]
    now = {number for done, number, _ in read_items((ROOT / "CHECKLIST.md").read_text(encoding="utf-8")) if done}
    return [*history, ("", ticked["HEAD"], now)]


def last_change(history: list[tuple[str, set[str], set[str]]], number: str, ticked: bool) -> int | None:
    """The place in the history where the box was last ticked, or last opened again."""
    changes = [place for place, (_, before, after) in enumerate(history)
               if (number in before) != ticked and (number in after) == ticked]
    return changes[-1] if changes else None


def check_reopened(items: list[tuple[bool, str, str]], history: list[tuple[str, set[str], set[str]]]) -> list[str]:
    """A gate may stay ticked over an open item only if the item was opened again after the gate was closed."""
    problems = []
    for position, (done, gate, body) in enumerate(items):
        if not done or not body.startswith("**Gate:**"):
            continue
        for is_done, number, _ in items[:position]:
            opened = last_change(history, number, ticked=False)
            if not is_done and (opened is None or opened <= last_change(history, gate, ticked=True)):
                problems.append(f"{gate} is ticked but {number} is not accepted")
    return problems


def changed_after_review(commit: str, number: str, history: list[tuple[str, set[str], set[str]]]) -> list[str]:
    """What changed between the reviewed commit and the tick that counts now, which is the last one."""
    place = last_change(history, number, ticked=True)
    if place is None:
        return ["the box was ticked in a merge commit. Tick it in a commit of its own"]
    tick = history[place][0]
    # Without --no-renames, a file moved to docs/reviews/ would hide that it is gone from its old place.
    names = git("diff", "--name-only", "--no-renames", commit, *([tick] if tick else []))
    names += [] if tick else git("ls-files", "--others", "--exclude-standard")
    changed = [f"{name} changed after the review" for name in names
               if name not in ("CHECKLIST.md", "docs/blockers.md") and not name.startswith("docs/reviews/")]
    opened = last_change(history, number, ticked=False)
    if opened is not None and not git("diff", "--name-only", history[opened][0], "--", f"docs/reviews/{number}.toml"):
        changed.append("it was opened again, so it needs a new review")
    return changed


def commit_is_known(commit: str) -> bool:
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        return False
    command = ["git", "merge-base", "--is-ancestor", commit, "HEAD"]
    return subprocess.run(command, cwd=ROOT, capture_output=True).returncode == 0


def current_lock(items: list[tuple[bool, str, str]]) -> dict:
    def digest(data: bytes) -> str:
        return hashlib.sha256(data.replace(b"\r\n", b"\n")).hexdigest()
    return {"files": {name: digest((ROOT / name).read_bytes()) for name in LOCKED},
            "items": {number: digest(body.encode()) for _, number, body in items}}


def main(arguments: list[str]) -> int:
    items = read_items((ROOT / "CHECKLIST.md").read_text(encoding="utf-8"))
    lock_path = ROOT / "tools/gates.lock"
    now = current_lock(items)
    if arguments[:1] == ["--relock"]:
        if len(arguments) != 2 or len(arguments[1]) < MIN_PROOF:
            print("give a real reason: --relock \"reason\"")
            return 2
        reasons = json.loads(lock_path.read_text(encoding="utf-8"))["reasons"] if lock_path.exists() else []
        text = json.dumps({**now, "reasons": [*reasons, arguments[1]]}, indent=1) + "\n"
        lock_path.write_text(text, encoding="utf-8", newline="\n")
        print("gates.lock updated")
        return 0

    problems = []
    if len({number for _, number, _ in items}) != len(items):
        problems.append("two checklist items share a number")
    lock = json.loads(lock_path.read_text(encoding="utf-8"))
    for part in ("files", "items"):
        for name in sorted({**lock[part], **now[part]}):
            if lock[part].get(name) != now[part].get(name):
                problems.append(f"{name} changed, but tools/gates.lock was not updated")
    blockers = ROOT / "docs/blockers.md"
    problems += check_order(items, blockers.read_text(encoding="utf-8") if blockers.exists() else "")
    history = read_history()
    problems += check_reopened(items, history)
    reviews = {}
    for done, number, body in items:
        if not done or number in FOUNDING:
            continue
        path = ROOT / f"docs/reviews/{number}.toml"
        if not path.exists():
            problems.append(f"{number} is ticked without {path.relative_to(ROOT).as_posix()}")
            continue
        try:
            review = reviews[number] = tomllib.loads(path.read_text(encoding="utf-8"))
        except tomllib.TOMLDecodeError as error:
            problems.append(f"{number}: {error}")
            continue
        phase = [n for d, n, _ in items if d and n not in FOUNDING and n != number and n.split(".")[0] == number.split(".")[0]]
        found = check_review(number, phase if body.startswith("**Gate:**") else [], review)
        if not commit_is_known(review.get("commit", "")):
            found.append("`commit` is not a full hash in this branch's history")
        elif number not in BEFORE_THE_CHANGE_RULE:
            found += changed_after_review(review["commit"], number, history)
        if body.startswith("**Gate:**"):
            problems += check_phase_findings(number, reviews)
        problems += [f"{number}: {text}" for text in found]
    print("\n".join(problems) or f"{sum(d for d, _, _ in items)}/{len(items)} items done, {len(reviews)} reviews valid")
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
