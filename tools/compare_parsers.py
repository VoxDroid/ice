"""Check that the compiler's parser accepts exactly the programs that docs/spec/grammar.lark accepts.

Usage: python tools/compare_parsers.py [SEED]
It compares every sample, 10,000 programs made from the grammar, and 10,000 of those with a token removed, doubled or
swapped. The seed is fixed, so a failure can be repeated. Rules: docs/tasks/phase-1.md item 1.6.
"""
import concurrent.futures
import random
import re
import subprocess
import sys

from lark import Lark
from lark.exceptions import LarkError
from lark.lexer import PatternStr

from check_grammar import GRAMMAR, ROOT, insert_separators, samples

COUNT = 10_000
SEED = 2027
# The grammar cannot express these. After one of them the parser stops, so the rest is not compared.
BEYOND_THE_GRAMMAR = re.compile(r"E000\d|E0105|E0106|E011[0-2]")
WORDS = {"NAME": ["a", "b2", "List", "_x"], "INT": ["0", "42", "0xF", "7u8"], "FLOAT": ["1.5", "2.0e3"],
         "STRING": ['"t"', '""'], "CHAR": ["'c'", r"'\n'"]}
TOKEN = re.compile(r'"(?:\\.|[^"\\\n])*"|\'(?:\\.[^\']*|[^\'\\\n])\'|\w+(?:\.\d\w*)?|[^\w\s]+|\s+')


class Generator:
    """Makes random programs from the rules of a grammar."""

    def __init__(self, parser: Lark, seed: int):
        self.random = random.Random(seed)
        self.rules: dict[str, list[list]] = {}
        for rule in parser.rules:
            self.rules.setdefault(rule.origin.name, []).append(rule.expansion)
        self.terminals = {t.name: [t.pattern.value] if isinstance(t.pattern, PatternStr)
                          else WORDS.get(t.name) or self.choices(t.pattern.value) for t in parser.terminals}
        # How deep each rule goes at least, so that a program can be brought to an end.
        self.depth = {name: 0 for name in self.terminals}
        while len(self.depth) < len(self.terminals) + len(self.rules):
            known = {name: min(self.height(e) for e in options) for name, options in self.rules.items()
                     if name not in self.depth and any(all(s.name in self.depth for s in e) for e in options)}
            self.depth.update(known)

    @staticmethod
    def choices(pattern: str) -> list[str]:
        """The texts of a terminal such as "+=" | "-=", which Lark joins to one pattern."""
        return [re.sub(r"\\(.)", r"\1", text) for text in re.findall(r"(?:\\.|[^|()?:\\])+", pattern)]

    def height(self, expansion: list) -> float:
        return 1 + max((self.depth.get(symbol.name, float("inf")) for symbol in expansion), default=0)

    def program(self, rule: str = "start", budget: int = 24) -> str:
        texts, waiting = [], [(rule, budget)]
        while waiting:
            name, left = waiting.pop()
            if name in self.terminals:
                texts.append(self.random.choice(self.terminals[name]))
                continue
            options = self.rules[name]
            if left <= self.depth[name] or len(texts) > 120:
                options = [min(options, key=self.height)]
            chosen = self.random.choice(options)
            waiting += [(symbol.name, left - 1) for symbol in reversed(chosen)]
        return " ".join(texts)

    def damaged(self, program: str) -> str:
        tokens = TOKEN.findall(program) or ["a"]
        place = self.random.randrange(len(tokens))
        match self.random.choice(["remove", "double", "swap"]):
            case "remove":
                del tokens[place]
            case "double":
                tokens.insert(place, tokens[place] + " ")
            case _:
                other = min(place + 2, len(tokens) - 1)
                tokens[place], tokens[other] = tokens[other], tokens[place]
        return "".join(tokens)


def new_parser() -> Lark:
    return Lark(GRAMMAR, parser="lalr", lexer="basic")


def grammar_accepts(programs: list[str]) -> list[bool]:
    parser = new_parser()

    def accepts(program: str) -> bool:
        try:
            parser.parse(insert_separators(program))
        except LarkError:
            return False
        return True
    return [accepts(program) for program in programs]


def compiler_errors(programs: list[str]) -> list[list[str]]:
    """The error codes for each program, from one run of the compiler."""
    command = ["cargo", "run", "--quiet", "--package", "ice_cli", "--", "dump-tree"]
    given = "\0".join(programs).encode("utf-8")
    result = subprocess.run(command, cwd=ROOT, input=given, stdout=subprocess.PIPE, check=True)
    return [block.split("\n", 1)[0].split() for block in result.stdout.decode("utf-8").split("\0")]


def find_differences(programs: list[str], accepted: list[bool], errors: list[list[str]]) -> list[str]:
    """Programs that only one side accepts, the shortest first."""
    different = [program for program, good, codes in zip(programs, accepted, errors, strict=True)
                 if good != (not codes) and not any(map(BEYOND_THE_GRAMMAR.fullmatch, codes))]
    return sorted(different, key=len)


def main(arguments: list[str]) -> int:
    generator = Generator(new_parser(), int(arguments[0]) if arguments else SEED)
    made = [generator.program() for _ in range(COUNT)]
    programs = [source for _, source, _ in samples()] + made + [generator.damaged(program) for program in made]
    parts = [programs[start::4] for start in range(4)]
    with concurrent.futures.ProcessPoolExecutor(4) as pool:
        judged = list(pool.map(grammar_accepts, parts))
    accepted = [judged[index % 4][index // 4] for index in range(len(programs))]
    different = find_differences(programs, accepted, compiler_errors(programs))
    if different:
        print(f"{len(different)} of {len(programs)} programs are judged differently. The shortest:\n{different[0]}")
        return 1
    print(f"parser and grammar agree on {len(programs)} programs, {sum(accepted)} of them good")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
