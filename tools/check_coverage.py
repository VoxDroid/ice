"""Fail unless line, region, function and branch coverage are all exactly 100%.

Usage: python tools/check_coverage.py
Needs: cargo-llvm-cov, and the nightly toolchain with llvm-tools (for branch coverage).
"""
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
KINDS = ("lines", "regions", "functions", "branches")


def main() -> int:
    command = ["cargo", "+nightly", "llvm-cov", "--workspace", "--all-targets", "--branch", "--json"]
    result = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, text=True, encoding="utf-8")
    if result.returncode:
        return result.returncode
    data = json.loads(result.stdout)["data"][0]
    failed = data["totals"]["lines"]["count"] == 0
    for kind in KINDS:
        total = data["totals"][kind]
        # Compare counts, not percentages, so rounding can never hide a gap.
        missing = total["count"] - total["covered"]
        print(f"{kind:<10}{total['covered']}/{total['count']}")
        failed |= missing > 0
    for file in data["files"]:
        gaps = [f"{file['summary'][k]['count'] - file['summary'][k]['covered']} {k}"
                for k in KINDS if file["summary"][k]["count"] > file["summary"][k]["covered"]]
        if gaps:
            print(f"  missing in {file['filename']}: {', '.join(gaps)}")
    if failed:
        print("coverage is below 100%. To see the gaps: cargo +nightly llvm-cov --branch --open")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
