"""Check that `ice fmt` changes only the layout of a program.

Usage: python tools/compare_format.py [SEED]
It formats every sample and 10,000 programs made from the grammar, half of them in lines and with comments. For each it
checks that the tree is the same apart from the order of `use`, that formatting twice changes nothing, that every
comment is there once, and that no line is too long or ends in a space or holds a tab. The seed is fixed, so a failure
can be repeated. Rules: docs/spec/style.md and docs/tasks/phase-1.md item 1.9.
"""
import itertools
import re
import subprocess
import sys

from check_grammar import ROOT, samples
from compare_parsers import SEED, Generator, new_parser

COUNT = 10_000
WIDTH = 100
# Texts and comments are never broken, so a line may be longer if there is nothing else at which it could be.
TEXT_OR_COMMENT = re.compile(r"""("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')|\s*//.*""")
# What is in brackets, an operator of two sides, `..` or `..=` between two sides, or a second call of a chain.
BREAKABLE = re.compile(r"""[(\[](?![)\]])|(?<![=<>!+\-*/%&|^]) (?:or|and|==|!=|<=|>=|<<|>>|[<>+\-*/%&^|]|\+[%|]|-[%|]|\*[%|]) """
                       r"""|[\w)\]?"']\.\.=?[\w(\["'\-~]|\.\w+\(.*\.\w+\(""")
# `=`, `+=` and the like, after which a line can be broken if the next line starts further left.
ASSIGNMENT = re.compile(r" (?:[+\-*/%&|^]|<<|>>)?= ")


def with_comments(generator: Generator, program: str) -> str:
    """The program with comments, each at an end of a line."""
    numbers = itertools.count()
    return re.sub("\n", lambda _: f" // c{next(numbers)}\n" if generator.random.random() < 0.2 else "\n", program)


def all_programs(generator: Generator, count: int) -> list[str]:
    programs = [source for _, source, _ in samples()]
    for number in range(count):
        tokens, _ = generator.program(number)
        programs.append(" ".join(tokens) if number % 2 else with_comments(generator, generator.in_lines(tokens)))
    return programs


def run_compiler(command: str, programs: list[str]) -> list[str]:
    """What a hidden command says about each program, from one run of the compiler."""
    arguments = ["cargo", "run", "--quiet", "--package", "ice_cli", "--", command]
    given = "\0".join(programs).encode("utf-8")
    result = subprocess.run(arguments, cwd=ROOT, input=given, capture_output=True)
    if result.returncode and len(programs) > 1:  # a crash: look for it in each half
        middle = len(programs) // 2
        return run_compiler(command, programs[:middle]) + run_compiler(command, programs[middle:])
    if result.returncode:
        raise SystemExit(f"the compiler crashed on this program:\n{programs[0]}\n{result.stderr.decode('utf-8')}")
    return result.stdout.decode("utf-8").split("\0")


def use_line(line: str) -> str:
    """A `use` of a dumped tree with its names in order, and without braces around one name."""
    parts = re.fullmatch(r"(\(use .*?) \(names ([^()]*)\)\)", line)
    if not parts:
        return line
    names = sorted(parts[2].split())
    return f"{parts[1]}.{names[0]})" if len(names) == 1 else f"{parts[1]} (names {' '.join(names)}))"


def normalised(dumped: str) -> list[str]:
    """The lines of a dumped tree, with neighbouring `use` lines in order."""
    result = []
    for is_use, run in itertools.groupby(dumped.split("\n")[1:], lambda line: line.startswith("(use ")):
        result += sorted(map(use_line, run)) if is_use else run
    return result


def bad_line(line: str) -> str | None:
    if line.endswith(" "):
        return "a line ends with a space"
    if "\t" in line:
        return "a line has a tab"
    code = TEXT_OR_COMMENT.sub(lambda found: found[1] or "", line)
    symbols = TEXT_OR_COMMENT.sub(lambda found: '""' if found[1] else "", line)
    indent = len(line) - len(line.lstrip())
    assigned = any(found.end() > indent + 4 for found in ASSIGNMENT.finditer(symbols))
    # A line is broken after `=>` as after `=`, but here only counts if that makes the first part short enough.
    arrow = " => " in symbols and line.find(" => ") <= WIDTH - len(" =>")
    if len(code) > WIDTH and (assigned or arrow or BREAKABLE.search(symbols.strip())):
        return f"a line is longer than {WIDTH} characters"
    return None


def problem(program: str, tree: str, formatted: str, new_tree: str, again: str) -> str | None:
    """What is wrong with the result for one program, whose tree is `tree`."""
    errors = tree.split("\n", 1)[0].split()
    if errors:
        return None if formatted.startswith("error\n") else "a program with mistakes is formatted"
    if not formatted.startswith("ok\n"):
        return f"it is not formatted: {formatted}"
    text = formatted.removeprefix("ok\n")
    if normalised(tree) != normalised(new_tree):
        return f"the tree changes:\n{text}"
    if again != formatted:
        return f"formatting twice changes it:\n{text}\nthen:\n{again.removeprefix('ok' + chr(10))}"
    comments = r"//.*?(?=\r?\n|$)"
    if len(re.findall(comments, program)) != len(re.findall(comments, text)):
        return f"a comment is lost or doubled:\n{text}"
    return next((f"{found}:\n{text}" for found in map(bad_line, text.split("\n")) if found), None)


def find_problems(programs: list[str], ask_compiler) -> list[tuple[str, str]]:
    """The programs with a wrong result and what is wrong, the shortest first."""
    trees = ask_compiler("dump-tree", programs)
    formatted = ask_compiler("fmt-programs", programs)
    texts = [result.removeprefix("ok\n") for result in formatted]
    new_trees = ask_compiler("dump-tree", texts)
    again = ask_compiler("fmt-programs", texts)
    found = [(program, problem(program, *results)) for program, *results
             in zip(programs, trees, formatted, new_trees, again, strict=True)]
    return sorted(((program, what) for program, what in found if what), key=lambda pair: len(pair[0]))


def main(arguments: list[str], count: int = COUNT, ask_compiler=run_compiler) -> int:
    generator = Generator(new_parser(), int(arguments[0]) if arguments else SEED)
    programs = all_programs(generator, count)
    problems = find_problems(programs, ask_compiler)
    if problems:
        program, what = problems[0]
        print(f"{len(problems)} of {len(programs)} programs are formatted wrongly. The shortest:\n{program}\n{what}")
        return 1
    print(f"formatting keeps the meaning of {len(programs)} programs and is stable")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
