"""Fail on broken links between documents, and on evidence, decision or error codes that do not exist.

Usage: python tools/check_docs.py
Web links are not opened, because this must work offline.
"""
import html
import pathlib
import posixpath
import re
import subprocess
import sys
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parent.parent
FENCE = re.compile(r"[ >]*(`{3,}(?!.*`)|~{3,})")
# In this order: an escaped character, inline code, an HTML comment.
HIDDEN = re.compile(r"\\[^\n]|(?<!`)(`+)(?!`)(?:(?!\n[ \t]*\n).)+?(?<!`)\1(?!`)|<!--.*?-->", re.S)
TARGET = r"(?:<([^<>\n]*)>|((?:[^\s()<]|\((?:[^\s()]|\([^\s()]*\))*\))(?:[^\s()]|\((?:[^\s()]|\([^\s()]*\))*\))*))"
LINKS = [
    re.compile(r"\]\(\s*" + TARGET + r"(?:\s+(?:\"[^\"]*\"|'[^']*'|\([^()]*\)))?\s*\)"),
    re.compile(r"^ {0,3}\[[^\]\n]+\]:[ \t]*\n?[ \t]*" + TARGET, re.M),
    re.compile(r"<[a-z][^<>]*?\s(?:href|src)\s*=\s*(?:\"([^\"]*)\"|'([^']*)')", re.I),
]
HEADING = re.compile(r"^[ >]*#{1,6}[ \t]+(.+?)[ \t]*#*[ \t]*$|^ {0,3}(\S.*)\n {0,3}(?:=+|-+)[ \t]*$", re.M)
CUSTOM_ANCHOR = re.compile(r"<[a-z][^<>]*?\s(?:id|name)\s*=\s*[\"']([^\"']+)[\"']", re.I)
CODE = re.compile(r"\b[EW]\d{4}\b")
CODE_TABLES = {"docs/implementation/reference.md": "2", "docs/spec/memory.md": "11"}
ID_TABLES = {"E": "docs/evidence.md", "D": "docs/decisions.md"}
CODE_FOLDERS = ("docs/", "crates/", "tests/")


def blank(text: str) -> str:
    """Hide text but keep its line breaks, so that line numbers stay right."""
    return re.sub(r"[^\n]", " ", text)


def hide_fences(text: str) -> tuple[str, int | None]:
    """Blank out fenced code. The number is the line of a fence that is never closed."""
    lines, mark, start = text.split("\n"), "", None
    for index, line in enumerate(lines):
        found = FENCE.match(line)
        if mark:
            closes = found and found.group(1).startswith(mark) and not line[found.end():].strip(mark[0] + " \t")
            mark = "" if closes else mark
        elif found:
            mark, start = found.group(1), index + 1
        else:
            continue
        lines[index] = blank(line)
    return "\n".join(lines), start if mark else None


def visible(text: str) -> str:
    return HIDDEN.sub(lambda match: blank(match.group()), hide_fences(text)[0])


def anchors(text: str) -> set[str]:
    """The names GitHub gives to the headings of a document, and those set by hand."""
    shown, seen = visible(text), {}
    result = set(CUSTOM_ANCHOR.findall(shown))
    code_kept = hide_fences(re.sub(r"<!--.*?-->", lambda match: blank(match.group()), text, flags=re.S))[0]
    for match in HEADING.finditer(code_kept):
        title = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", match.group(1) or match.group(2))
        title = re.sub(r"(?<![\w`])_([^_]+)_(?![\w`])", r"\1", html.unescape(title))
        name = re.sub(r"[^\w\- ]", "", title.lower()).replace(" ", "-")
        count = seen.get(name, 0)
        seen[name] = count + 1
        result.add(f"{name}-{count}" if count else name)
    return result


def check_links(name: str, texts: dict[str, str], known: set[str]) -> list[str]:
    problems, shown = [], visible(texts[name])
    for match in sorted((m for pattern in LINKS for m in pattern.finditer(shown)), key=re.Match.start):
        link = next(group for group in match.groups() if group is not None)
        if re.match(r"[a-z][a-z0-9+.-]*:|//", link, re.I):
            continue
        place = f"{name}:{shown.count(chr(10), 0, match.start()) + 1}"
        path, _, anchor = html.unescape(link).partition("#")
        path = urllib.parse.unquote(path.partition("?")[0])
        target = posixpath.normpath(posixpath.join(posixpath.dirname(name), path)) if path else name
        if path.startswith("/") or target not in known:
            problems.append(f"{place}: {link} does not exist")
        elif anchor and urllib.parse.unquote(anchor) not in anchors(texts.get(target, "")):
            problems.append(f"{place}: {target} has no heading for #{anchor}")
    return problems


def check_ids(name: str, text: str, tables: dict[str, set[str]]) -> list[str]:
    """Evidence and decision IDs such as (E9) and D9 must be rows of their tables."""
    shown = visible(text)
    return [f"{name}:{shown.count(chr(10), 0, match.start()) + 1}: {match.group()} is not in {ID_TABLES[match[0][0]]}"
            for match in re.finditer(r"\b[ED][1-9]\d{0,2}\b", shown) if match.group() not in tables[match[0][0]]]


def check_codes(name: str, text: str, known: set[str]) -> list[str]:
    return [f"{name}:{text.count(chr(10), 0, match.start()) + 1}: {match.group()} is not a documented code"
            for match in CODE.finditer(text) if match.group() not in known]


def section(text: str, number: str) -> str:
    found = re.search(rf"^## {number}\. .*?(?=^## |\Z)", text, re.S | re.M)
    return found.group() if found else ""


def find_problems(files: dict[str, bytes]) -> list[str]:
    """Check a repository, given as its file names and contents."""
    problems, texts = [], {}
    for name, content in files.items():
        if name.endswith(".md") or name.startswith(CODE_FOLDERS):
            texts[name] = content.decode("utf-8", errors="replace").replace("\r\n", "\n")
            if name.endswith(".md") and "\N{REPLACEMENT CHARACTER}" in texts[name]:
                problems.append(f"{name}: is not valid UTF-8")
    folders = {str(parent) for name in files for parent in pathlib.PurePosixPath(name).parents}
    ids = {letter: set(re.findall(rf"^\| ({letter}\d+) \|", texts[table], re.M)) for letter, table in ID_TABLES.items()}
    codes = {code for table, number in CODE_TABLES.items()
             for code in re.findall(r"^\| `([EW]\d{4})` \|", section(texts[table], number), re.M)}
    for name, text in sorted(texts.items()):
        if name.endswith(".md"):
            unclosed = hide_fences(text)[1]
            if unclosed:
                problems.append(f"{name}:{unclosed}: this code fence is not closed")
            problems += check_links(name, texts, files.keys() | folders) + check_ids(name, text, ids)
        if name.startswith(CODE_FOLDERS):
            problems += check_codes(name, text, codes)
    return problems


def main() -> int:
    # Files that Git knows or would add, so that build output is never read.
    command = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"]
    listed = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, check=True).stdout.decode("utf-8")
    files = {name: (ROOT / name).read_bytes() for name in listed.split("\0") if name and (ROOT / name).is_file()}
    problems = find_problems(files)
    print("\n".join(problems) or f"links and codes are right in {sum(n.endswith('.md') for n in files)} documents")
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main())
