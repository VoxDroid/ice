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
# The grammar cannot express these. A program with only such errors counts as accepted.
BEYOND_THE_GRAMMAR = re.compile(r"E000\d|E0105|E0106|E011[0-2]")
WORDS = {"NAME": ["a", "b2", "List", "_x"], "INT": ["0", "42", "0xF", "7u8"], "FLOAT": ["1.5", "2.0e3"],
         "STRING": ['"t"', '""'], "CHAR": ["'c'", r"'\n'"]}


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
        self.forms = [(name, option) for name, options in self.rules.items() for option in options]
        self.steps = {name: self.steps_to(name) for name in self.rules}

    @staticmethod
    def choices(pattern: str) -> list[str]:
        """The texts of a terminal such as "+=" | "-=", which Lark joins to one pattern."""
        return [re.sub(r"\\(.)", r"\1", text) for text in re.findall(r"(?:\\.|[^|()?:\\])+", pattern)]

    def height(self, expansion: list) -> float:
        return 1 + max((self.depth.get(symbol.name, float("inf")) for symbol in expansion), default=0)

    def steps_to(self, goal: str) -> dict[str, int]:
        """How many rules lie between each rule and the goal, for the rules that lead to it."""
        steps, before = {goal: 0}, -1
        while before != len(steps):
            before = len(steps)
            steps.update({name: before for name, options in self.rules.items()
                          if name not in steps and any(s.name in steps for option in options for s in option)})
        return steps

    def program(self, number: int, budget: int = 60, most: int = 80) -> tuple[list[str], list[int]]:
        """The tokens of a program with form `number` of the grammar in it, and the places of that form's own tokens."""
        goal, wanted = self.forms[number % len(self.forms)]
        steps = self.steps[goal]
        tokens: list[str] = []
        places: list[int] = []
        waiting = [("start", budget, True, False)]
        while waiting:
            name, left, seeking, of_form = waiting.pop()
            if name in self.terminals:
                if of_form:
                    places.append(len(tokens))
                tokens.append(self.random.choice(self.terminals[name]))
                continue
            options = self.rules[name]
            to_goal, found = -1, seeking and name == goal
            if found:
                chosen = wanted
            elif seeking:
                closer = [(option, at) for option in options for at, symbol in enumerate(option)
                          if steps.get(symbol.name, len(steps)) < steps[name]]
                chosen, to_goal = self.random.choice(closer)
            else:
                # Mostly the shortest way to the end. Otherwise expressions would grow without a limit.
                full = left <= self.depth[name] or len(tokens) + len(waiting) > most
                if full or self.random.random() < 0.6:
                    lowest = min(map(self.height, options))
                    options = [option for option in options if self.height(option) == lowest]
                chosen = self.random.choice(options)
            # A part that is only one token, such as a separator, counts as a token of the form.
            own = found or of_form and len(chosen) == 1
            parts = [(symbol.name, left - 1, at == to_goal, own) for at, symbol in enumerate(chosen)]
            waiting += reversed(parts)
        return tokens, places

    def damaged(self, tokens: list[str], places: list[int], turn: int) -> list[str]:
        """The same tokens with one removed, doubled, or swapped with its neighbour.

        The turns go through the places: first each is removed, then each doubled, then each swapped.
        """
        if not tokens:
            return ["a"]
        if not places:
            places, turn = range(len(tokens)), self.random.randrange(3 * len(tokens))
        kind, which = divmod(turn % (3 * len(places)), len(places))
        at = places[which]
        if kind == 1:
            return tokens[:at + 1] + tokens[at:]
        if kind == 2 and at + 1 < len(tokens) and tokens[at] != tokens[at + 1]:
            return [*tokens[:at], tokens[at + 1], tokens[at], *tokens[at + 2:]]
        return tokens[:at] + tokens[at + 1:]

    def in_lines(self, tokens: list[str]) -> str:
        """The program with line breaks where people write them, and some elsewhere. The indentation must not matter."""
        spaces = {True: ["\n", "\n", "\n    ", "\n        "], False: [" "] * 15 + ["\n"]}
        return "".join(token + self.random.choice(spaces[token in ("{", "}", ";")]) for token in tokens)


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
    result = subprocess.run(command, cwd=ROOT, input=given, capture_output=True)
    if result.returncode and len(programs) > 1:  # a crash: look for it in each half
        middle = len(programs) // 2
        return compiler_errors(programs[:middle]) + compiler_errors(programs[middle:])
    if result.returncode:
        raise SystemExit(f"the compiler crashed on this program:\n{programs[0]}\n{result.stderr.decode('utf-8')}")
    return [block.split("\n", 1)[0].split() for block in result.stdout.decode("utf-8").split("\0")]


def find_differences(programs: list[str], accepted: list[bool], errors: list[list[str]]) -> list[str]:
    """Programs that only one side accepts, the shortest first."""
    different = [program for program, good, codes in zip(programs, accepted, errors, strict=True)
                 if good != all(map(BEYOND_THE_GRAMMAR.fullmatch, codes))]
    return sorted(different, key=len)


def all_programs(generator: Generator, count: int) -> list[str]:
    """The samples, programs made from the grammar, the same ones damaged, and the same ones in lines."""
    made = [generator.program(number) for number in range(count)]
    damaged = [generator.damaged(*program, number // len(generator.forms)) for number, program in enumerate(made)]
    programs = [" ".join(program) for program in [tokens for tokens, _ in made] + damaged]
    broken = [generator.in_lines(tokens) for tokens, _ in made]
    return [source for _, source, _ in samples()] + programs + broken


def main(arguments: list[str], count: int = COUNT, ask_compiler=compiler_errors) -> int:
    generator = Generator(new_parser(), int(arguments[0]) if arguments else SEED)
    programs = all_programs(generator, count)
    parts = [programs[start::4] for start in range(4)]
    with concurrent.futures.ProcessPoolExecutor(4) as pool:
        judged = list(pool.map(grammar_accepts, parts))
    accepted = [judged[index % 4][index // 4] for index in range(len(programs))]
    different = find_differences(programs, accepted, ask_compiler(programs))
    if different:
        print(f"{len(different)} of {len(programs)} programs are judged differently. The shortest:\n{different[0]}")
        return 1
    print(f"parser and grammar agree on {len(programs)} programs, {sum(accepted)} of them good")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
