"""Fail on broken links between documents, and on evidence, decision or error codes that do not exist.

Usage: python tools/check_docs.py
Web links are not opened, because this must work offline.
"""
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FENCE = re.compile(r"^(?P<mark>`{3,}|~{3,})[^\n]*\n.*?^(?P=mark)[`~]*[ \t]*$", re.S | re.M)
INLINE_CODE = re.compile(r"(?P<mark>`+)(?!`).+?(?<!`)(?P=mark)(?!`)", re.S)
LINK = re.compile(r"\]\(\s*<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\s*\)")
HEADING = re.compile(r"^#{1,6}[ \t]+(.+?)[ \t]*#*$", re.M)
CODE = re.compile(r"\b[EW]\d{4}\b")
CODE_ROW = re.compile(r"^\| `([EW]\d{4})` \|", re.M)
CODE_TABLES = ["docs/implementation/reference.md", "docs/spec/memory.md"]
CODE_FOLDERS = ("docs/", "crates/", "tests/")
# Task cards that name a code only to show what codes look like, or where a later range starts.
PLACEHOLDERS = {("docs/tasks/phase-0.md", "E0123"), ("docs/tasks/phase-9.md", "W0100")}


def blank(match: re.Match) -> str:
    """Hide text but keep its line breaks, so that line numbers stay right."""
    return re.sub(r"[^\n]", " ", match.group())


def anchors(text: str) -> set[str]:
    """The names GitHub gives to the headings of a document."""
    result, seen = set(), {}
    for title in HEADING.findall(FENCE.sub(blank, text)):
        title = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", title).replace("`", "").replace("*", "")
        name = re.sub(r"[^\w\- ]", "", title.lower()).replace(" ", "-")
        count = seen.get(name, 0)
        seen[name] = count + 1
        result.add(f"{name}-{count}" if count else name)
    return result


def check_links(name: str, text: str, root: pathlib.Path) -> list[str]:
    problems = []
    visible = INLINE_CODE.sub(blank, FENCE.sub(blank, text))
    for match in LINK.finditer(visible):
        link = match.group(1)
        if re.match(r"[a-z][a-z0-9+.-]*:", link, re.I):
            continue
        place = f"{name}:{visible.count(chr(10), 0, match.start()) + 1}"
        path, _, anchor = link.partition("#")
        target = (root / name).parent / path if path else root / name
        if path.startswith("/") or not target.exists():
            problems.append(f"{place}: {link} does not exist")
        elif anchor and target.suffix == ".md" and anchor not in anchors(target.read_text(encoding="utf-8")):
            problems.append(f"{place}: {path or name} has no heading for #{anchor}")
    return problems


def check_ids(name: str, text: str, known: dict[str, set[str]]) -> list[str]:
    """Evidence and decision IDs such as (E9) and D9 must be rows of their tables."""
    visible = INLINE_CODE.sub(blank, FENCE.sub(blank, text))
    return [f"{name}:{visible.count(chr(10), 0, match.start()) + 1}: {match.group()} is not in {where}"
            for match in re.finditer(r"\b[ED][1-9]\d{0,2}\b", visible)
            for where in ["docs/evidence.md" if match.group()[0] == "E" else "docs/decisions.md"]
            if match.group() not in known[where]]


def check_codes(name: str, text: str, known: set[str]) -> list[str]:
    return [f"{name}:{text.count(chr(10), 0, match.start()) + 1}: {match.group()} is not a documented code"
            for match in CODE.finditer(text)
            if match.group() not in known and (name, match.group()) not in PLACEHOLDERS]


def find_problems(root: pathlib.Path, names: list[str]) -> list[str]:
    known = {name: set(re.findall(r"^\| ([ED]\d+) \|", (root / name).read_text(encoding="utf-8"), re.M))
             for name in ("docs/evidence.md", "docs/decisions.md")}
    codes = {code for name in CODE_TABLES for code in CODE_ROW.findall((root / name).read_text(encoding="utf-8"))}
    problems = []
    for name in names:
        text = (root / name).read_bytes().decode("utf-8", errors="replace").replace("\r\n", "\n")
        if name.endswith(".md"):
            problems += check_links(name, text, root) + check_ids(name, text, known)
        if name.startswith(CODE_FOLDERS):
            problems += check_codes(name, text, codes)
    return problems


def main() -> int:
    # Files that Git knows or would add, so that build output is never read.
    command = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"]
    listed = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, check=True).stdout.decode("utf-8")
    names = sorted({name for name in listed.split("\0") if name and (ROOT / name).is_file()})
    problems = find_problems(ROOT, names)
    print("\n".join(problems) or f"links and codes are right in {sum(n.endswith('.md') for n in names)} documents")
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main())
