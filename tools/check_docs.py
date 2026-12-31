"""Fail on broken links between documents, and on evidence, decision or error codes that do not exist.

Usage: python tools/check_docs.py
Documents use the plain form of Markdown that docs/tasks/phase-0.md item 0.8 describes. Everything else is an error,
so that this script can understand every document without a real Markdown parser.
"""
import pathlib
import posixpath
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FENCE = re.compile(r" *(`{3,}) *[^\s`]*")
INLINE_CODE = re.compile(r"(?<!`)(`+)(?!`).+?(?<!`)\1(?!`)")
LINK = re.compile(r"\]\(([^()\[\]<>\"'\\\s]+)\)|\b(?:href|src)=\"([^()\[\]<>\"'\\\s]+)\"")
# Forms that are not used here, and what to write instead.
REJECTED = [
    (re.compile(r"^ *(?:> *)+#+ "), "a heading starts at the start of a line, not in a quote"),
    (re.compile(r"<!--"), "HTML comments are not used"),
    (re.compile(r"\bsrcset\b", re.I), "use src instead of srcset"),
    (re.compile(r"~~~"), "write code fences with backticks"),
    (re.compile(r"```"), "a code fence stands alone on its line, with at most one word after it"),
    (re.compile(r"`"), "this backtick has no partner on its line"),
    (re.compile(r"\]\(|\b(?:href|src)\s*=", re.I), 'write links as [text](target) or href="target", without spaces or quotes'),
    (re.compile(r"\]:"), "write links as [text](target), not as definitions"),
    (re.compile(r"\[[^\]]*$"), "a [ has its ] on the same line"),
    (re.compile(r"^#+(?![# ])|^ +#+ |^#.*(?:[<\\]|&#?\w+;|(?<!\w)_|[^#\s].*#\s*$|[^\x20-\x7e])"),
     "a heading starts with # and a space, does not end with #, and is plain ASCII without HTML or _emphasis_"),
]
TAG_WITH_BACKTICK = re.compile(r"<[a-z][^<>`]*`[^<>]*\b(?:href|src)\s*=", re.I)
UNDERLINE = re.compile(r"^\s*(=+|-+)\s*$")
ESCAPE = re.compile(r"(?<!\\)(?:\\\\)*\\`")  # an odd number of backslashes before a backtick
ESCAPED_BRACKET = re.compile(r"\\[\[\]]")
CODE = re.compile(r"(?<![0-9A-Za-z])[EW]\d{4}(?![0-9A-Za-z])")
CODE_TABLES = {"docs/implementation/reference.md": r"^## 2\. .*?(?=^## |\Z)", "docs/spec/memory.md": r"^## 11\. .*?(?=^## |\Z)",
               "docs/as-built.md": r".*"}
ID_TABLES = {"E": "docs/evidence.md", "D": "docs/decisions.md"}
CODE_FOLDERS = ("docs/", "crates/", "tests/")


def read_lines(text: str) -> tuple[list[str], list[tuple[int, str]]]:
    """Return the lines without code, and everything that is not written in the plain form."""
    lines, problems, fence, opened, before = [], [], "", 0, ""
    for number, line in enumerate(text.split("\n"), 1):
        found = FENCE.fullmatch(line.rstrip())
        if fence:
            if found and set(line.strip()) == {"`"} and len(found.group(1)) >= len(fence):
                fence = ""
            lines.append("")
            before = ""
            continue
        if found:
            fence, opened = found.group(1), number
            lines.append("")
            continue
        if ESCAPE.search(line) or ESCAPED_BRACKET.search(INLINE_CODE.sub("", line)):
            problems.append((number, "do not escape backticks and brackets, use inline code"))
        if TAG_WITH_BACKTICK.search(line):
            problems.append((number, "an HTML tag has no backticks"))
        shown = INLINE_CODE.sub(lambda match: " " * len(match.group()), line)
        rest = LINK.sub("] ", shown)  # so that [text](target): more is not taken for a definition
        problems += [(number, advice) for pattern, advice in REJECTED if pattern.search(rest)][:1]
        if UNDERLINE.match(line) and before.strip():
            problems.append((number, "put an empty line before a line of = or -"))
        lines.append(shown)
        before = line
    if fence:
        problems.append((opened, "this code fence is not closed"))
    return lines, problems


def anchors(text: str) -> set[str]:
    """The names GitHub gives to the headings of a document."""
    used: dict[str, int] = {}
    for shown, line in zip(read_lines(text)[0], text.split("\n")):
        if not re.match(r"#{1,6} ", shown):
            continue
        title = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", line.lstrip("#").strip())
        base = name = re.sub(r"[^\w\- ]", "", title.lower()).replace(" ", "-")
        while name in used:
            used[base] += 1
            name = f"{base}-{used[base]}"
        used[name] = 0
    return set(used)


def check_document(name: str, texts: dict[str, str], known: set[str], ids: dict[str, set[str]]) -> list[str]:
    lines, problems = read_lines(texts[name])
    for number, line in enumerate(lines, 1):
        for match in LINK.finditer(line):
            link = match.group(1) or match.group(2)
            if re.match(r"[a-z][a-z0-9+.-]*:", link, re.I):
                continue
            path, _, anchor = link.partition("#")
            target = posixpath.normpath(posixpath.join(posixpath.dirname(name), path)) if path else name
            if target not in known or path.startswith("/") or path.endswith("/") and target in texts:
                problems.append((number, f"{link} does not exist"))
            elif anchor and anchor not in anchors(texts.get(target, "")):
                problems.append((number, f"{target} has no heading for #{anchor}"))
        for found in re.findall(r"(?<![0-9A-Za-z])([ED])([1-9]\d{0,2})(?![0-9A-Za-z])", LINK.sub("", line)):
            if "".join(found) not in ids[found[0]]:
                problems.append((number, f"{''.join(found)} is not in {ID_TABLES[found[0]]}"))
    return [f"{name}:{number}: {text}" for number, text in sorted(problems)]


def find_problems(files: dict[str, bytes]) -> list[str]:
    """Check a repository, given as its file names and contents."""
    problems, texts = [], {}
    for name, content in sorted(files.items()):
        if name.endswith(".md") or name.startswith(CODE_FOLDERS):
            texts[name] = content.decode("utf-8", errors="replace").replace("\r\n", "\n")
            if name.endswith(".md") and "\N{REPLACEMENT CHARACTER}" in texts[name]:
                problems.append(f"{name}: is not valid UTF-8")
    known = files.keys() | {str(parent) for name in files for parent in pathlib.PurePosixPath(name).parents}
    ids = {letter: set(re.findall(rf"^\| ({letter}\d+) \|", texts[table], re.M)) for letter, table in ID_TABLES.items()}
    codes = {code for table, part in CODE_TABLES.items() for section in re.findall(part, texts[table], re.S | re.M)
             for code in re.findall(r"^\| `([EW]\d{4})` \|", section, re.M)}
    for name, text in texts.items():
        if name.endswith(".md"):
            problems += check_document(name, texts, known, ids)
        if name.startswith(CODE_FOLDERS) and not name.startswith("docs/reviews/"):
            problems += [f"{name}:{text.count(chr(10), 0, match.start()) + 1}: {match.group()} is not a documented code"
                         for match in CODE.finditer(text) if match.group() not in codes]
    return problems


def repository_files(root: pathlib.Path) -> dict[str, bytes]:
    """Files that are tracked, or new and not ignored."""
    command = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"]
    listed = subprocess.run(command, cwd=root, stdout=subprocess.PIPE, check=True).stdout.decode("utf-8")
    return {name: (root / name).read_bytes() for name in listed.split("\0") if name and (root / name).is_file()}


def main() -> int:
    sys.stdout.reconfigure(errors="backslashreplace")  # the console may not know every character of a file name
    files = repository_files(ROOT)
    problems = find_problems(files)
    print("\n".join(problems) or f"links and codes are right in {sum(n.endswith('.md') for n in files)} documents")
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main())
