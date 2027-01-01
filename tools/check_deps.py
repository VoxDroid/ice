"""Fail if a crate depends upward, or on something that is not allowed.

Usage: python tools/check_deps.py
Rules: docs/implementation/compiler.md section 1. Both lists below are copied from there.
"""
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
# Top to bottom. A crate may use only crates that stand below it.
ORDER = ["ice_cli", "ice_lsp", "ice_bench", "ice_driver", "ice_pack", "ice_lint", "ice_llvm", "ice_clif", "ice_opt",
         "ice_own", "ice_core", "ice_types", "ice_fmt", "ice_syntax", "ice_base", "ice_rt"]
ALLOWED = ["cranelift-*", "object", "rayon", "toml_edit", "lsp-types", "serde_json", "sha2"]
ALLOWED_IN_TESTS = [*ALLOWED, "proptest", "insta"]
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"  # as cargo metadata writes it


def is_allowed(name: str, patterns: list[str]) -> bool:
    return any(name.startswith(p[:-1]) if p.endswith("*") else name == p for p in patterns)


def check_dependency(crate: str, dependency: dict, workspace: set[str]) -> str | None:
    """Return what is wrong with one direct dependency of a crate that is in ORDER.

    `workspace` holds the folders of all workspace crates.
    """
    name, for_tests = dependency["name"], dependency["kind"] == "dev"
    if name in ORDER:
        if ORDER.index(name) <= ORDER.index(crate):
            return f"{crate} must not depend on {name}, which is not below it"
        if dependency.get("path") not in workspace:
            return f"{crate} uses a {name} that is not the one in this workspace"
        return None
    if crate == "ice_rt" and not for_tests:
        return f"ice_rt depends only on the platform, not on {name}"
    if dependency["source"] != CRATES_IO:
        return f"{crate} must take {name} from crates.io"
    if name == "serde_json" and crate != "ice_lsp":
        return f"serde_json is only for ice_lsp, not for {crate}"
    if is_allowed(name, ALLOWED_IN_TESTS if for_tests else ALLOWED):
        return None
    if is_allowed(name, ALLOWED_IN_TESTS):
        return f"{crate} may use {name} only in [dev-dependencies]"
    return f"{crate} depends on {name}, which is not allowed"


def find_problems(metadata: dict) -> list[str]:
    problems = []
    crates = [package for package in metadata["packages"] if package["id"] in metadata["workspace_members"]]
    folders = {str(pathlib.PurePath(crate["manifest_path"]).parent) for crate in crates}
    for package in crates:
        if package["name"] not in ORDER:
            problems.append(f"{package['name']} is not a crate in compiler.md section 1")
            continue
        found = (check_dependency(package["name"], dependency, folders) for dependency in package["dependencies"])
        problems += [problem for problem in found if problem]
    return problems


def main(command: tuple[str, ...] = ("cargo", "metadata", "--format-version", "1", "--locked")) -> int:
    try:
        result = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, text=True, encoding="utf-8")
    except FileNotFoundError:
        print(f"{command[0]} was not found. Install Rust with rustup.")
        return 1
    if result.returncode:
        return result.returncode
    metadata = json.loads(result.stdout)
    problems = find_problems(metadata)
    print("\n".join(problems) or f"{len(metadata['workspace_members'])} crates depend only on what they may")
    return int(bool(problems))


if __name__ == "__main__":
    sys.exit(main())
