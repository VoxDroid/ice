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
          ".github/workflows/ci.yml", "AGENTS.md", "docs/implementation/acceptance.md",
          "docs/implementation/no-guessing.md", "docs/reviews/TEMPLATE.toml"]
CRITERIA = ["complete", "spec", "wall", "grounded", "tests", "safety", "errors", "simple", "speed", "docs", "honest"]
FOUNDING = {"0.1", "0.2", "0.3", "0.4", "0.5", "0.6"}  # done before reviews existed
MIN_PROOF = 15  # characters; stops "pass: ok"
ITEM = re.compile(r"^\s*- \[([ x])\] (\d+(?:\.\d+)+) (.+)$", re.M)


def read_items(text: str) -> list[tuple[bool, str, str]]:
    return [(mark == "x", number, body.strip()) for mark, number, body in ITEM.findall(text)]


def check_review(number: str, is_gate: bool, review: dict) -> list[str]:
    """Return what stops this review from allowing a tick."""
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
    if is_gate and not review.get("rechecked"):
        problems.append("a gate needs `rechecked` items")
    return problems


def check_order(items: list[tuple[bool, str, str]], blocked: str) -> list[str]:
    """A ticked item may follow an open one only if the open one is in docs/blockers.md, and never past a gate."""
    problems, waiting = [], []
    for done, number, body in items:
        if not done:
            waiting.append(number)
        elif waiting:
            is_gate = body.startswith("**Gate:**")
            unexplained = [n for n in waiting if is_gate or not re.search(rf"^#+ {re.escape(n)}\b", blocked, re.M)]
            if unexplained:
                problems.append(f"{number} is ticked but {', '.join(unexplained[:3])} is still open")
    return problems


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
    reviewed = 0
    for done, number, body in items:
        if not done or number in FOUNDING:
            continue
        path = ROOT / f"docs/reviews/{number}.toml"
        if not path.exists():
            problems.append(f"{number} is ticked without {path.relative_to(ROOT).as_posix()}")
            continue
        reviewed += 1
        try:
            review = tomllib.loads(path.read_text(encoding="utf-8"))
        except tomllib.TOMLDecodeError as error:
            problems.append(f"{number}: {error}")
            continue
        found = check_review(number, body.startswith("**Gate:**"), review)
        if not commit_is_known(review.get("commit", "")):
            found.append("`commit` is not a full hash in this branch's history")
        problems += [f"{number}: {text}" for text in found]
    print("\n".join(problems) or f"{sum(d for d, _, _ in items)}/{len(items)} items done, {reviewed} reviews valid")
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
