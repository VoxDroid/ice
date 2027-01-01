"""Run every quality gate. This must pass before each commit, and CI runs the same thing."""
import os
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
GATES = [
    ("grammar and samples", [sys.executable, "tools/check_grammar.py"]),
    ("design lock", [sys.executable, "tools/check_design.py"]),
    ("reviews and gate lock", [sys.executable, "tools/check_reviews.py"]),
    ("task cards", [sys.executable, "tools/check_tasks.py"]),
    ("documents", [sys.executable, "tools/check_docs.py"]),
    ("dependencies", [sys.executable, "tools/check_deps.py"]),
    ("gate script tests", [sys.executable, "-m", "unittest", "discover", "-q", "-s", "tools", "-p", "test_*.py"]),
    ("formatting", ["cargo", "fmt", "--all", "--check"]),
    ("lints", ["cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"]),
    ("tests", ["cargo", "test", "--workspace", "--locked", "--quiet"]),
    ("parser and grammar", [sys.executable, "tools/compare_parsers.py"]),
    ("formatter keeps programs", [sys.executable, "tools/compare_format.py"]),
    ("coverage", [sys.executable, "tools/check_coverage.py"]),
]


def main() -> int:
    if "ICE_UPDATE" in os.environ:  # it would rewrite the expected files, so no test could fail
        print("ICE_UPDATE is set. Remove it before running the gates.")
        return 2
    failed = []
    for name, command in GATES:
        print(f"== {name}", flush=True)
        if subprocess.run(command, cwd=ROOT).returncode:
            failed.append(name)
    print(f"\nFAILED: {', '.join(failed)}" if failed else "\nAll gates passed.")
    return int(bool(failed))


if __name__ == "__main__":
    sys.exit(main())
