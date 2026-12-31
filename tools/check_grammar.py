"""Check that docs/spec/grammar.lark is LALR(1) and parses every Ice sample.

Usage: python tools/check_grammar.py      (needs: pip install lark)
Samples: examples/*.icy, plus every ```ice block in docs/ and README.md.
Blocks fenced ```ice-part hold statements. Blocks fenced ```ice-bad must be REJECTED by the parser. This checks syntax only.
"""
import io
import logging
import pathlib
import re
import sys

from lark import Lark, logger
from lark.exceptions import LarkError

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r'(?P<ws>[ \t\r]+)|(?P<nl>\n)|(?P<comment>//[^\n]*)|(?P<str>"(?:\\.|[^"\\\n])*")'
    r"|(?P<char>'(?:\\.[^']*|[^'\\\n])')|(?P<word>[A-Za-z0-9_]+)|(?P<op>.)"
)
# Words that cannot end a statement, so a newline after them is ignored.
CONTINUES = {"and", "or", "not", "in", "let", "var", "fn", "use", "else", "otherwise", "freeze", "thaw", "view",
             "mut", "take", "from", "ice", "pub", "match", "maybe", "each", "yield", "if", "while", "for", "impl"}


def insert_separators(source: str) -> str:
    """Apply the newline rule of docs/spec/language.md section 2.3."""
    tokens = [(m.lastgroup, m.group()) for m in TOKEN.finditer(source)]
    out, stack, previous = [], [], None
    for index, (kind, text) in enumerate(tokens):
        if kind == "nl":
            following = next((t for k, t in tokens[index + 1:] if k not in ("ws", "nl", "comment")), None)
            ends = previous is not None and (
                previous[0] in ("str", "char")
                or (previous[0] == "word" and previous[1] not in CONTINUES)
                or previous[1] in (")", "]", "}", "?")
            )
            inside = bool(stack) and stack[-1] in "(["
            if ends and not inside and following not in (None, ".", "else", "otherwise"):
                out.append(";")
                previous = ("op", ";")
            out.append("\n")
            continue
        if kind == "comment":  # dropped, or it would swallow an inserted ";"
            continue
        out.append(text)
        if kind == "ws":
            continue
        if kind == "op" and text in "([{":
            stack.append(text)
        elif kind == "op" and text in ")]}" and stack:
            stack.pop()
        previous = (kind, text)
    return "".join(out)


def samples():
    for path in sorted((ROOT / "examples").glob("*.icy")):
        yield path.relative_to(ROOT).as_posix(), path.read_text(encoding="utf-8"), True
    for path in [ROOT / "README.md", *sorted((ROOT / "docs").rglob("*.md"))]:
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"^```(ice|ice-part|ice-bad)\n(.*?)^```", text, re.S | re.M):
            line = text.count("\n", 0, match.start()) + 1
            kind, source = match.group(1), match.group(2)
            if kind == "ice-part":  # statements shown without their function
                source = f"fn sample() {{\n{source}}}\n"
            yield f"{path.relative_to(ROOT).as_posix()}:{line}", source, kind != "ice-bad"


def main() -> int:
    grammar = (ROOT / "docs/spec/grammar.lark").read_text(encoding="utf-8")
    # Lark raises on reduce/reduce conflicts but only logs shift/reduce ones, so read the log.
    log = io.StringIO()
    logger.addHandler(logging.StreamHandler(log))
    logger.setLevel(logging.DEBUG)
    parser = Lark(grammar, parser="lalr", lexer="basic", debug=True)
    conflicts = [line for line in log.getvalue().splitlines() if "conflict" in line.lower()]
    if conflicts:
        print("\n".join(["the grammar has shift/reduce conflicts:", *conflicts]))
        return 1
    failures = total = 0
    for name, source, should_parse in samples():
        total += 1
        try:
            parser.parse(insert_separators(source))
            error = None
        except LarkError as exc:
            error = str(exc).splitlines()[0]
        if (error is None) != should_parse:
            failures += 1
            print(f"FAIL {name}: {error or 'parsed, but should be rejected'}")
    print(f"grammar is LALR(1); {total - failures}/{total} samples as expected")
    return 1 if failures or not total else 0


if __name__ == "__main__":
    sys.exit(main())
