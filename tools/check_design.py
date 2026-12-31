"""Fail if the locked design changed without the owner's approval.

Usage: python tools/check_design.py                     check (agents and CI)
       python tools/check_design.py --trust KEY.pub     owner only: require signatures by this key
       python tools/check_design.py --approve "reason"  owner only: accept the current design
Rules: docs/implementation/hard-wall.md
"""
import hashlib
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LOCK, SIGNATURE, SIGNERS = "tools/design.lock", "tools/design.lock.sig", "tools/owner_signers"
SPACE = "ice-design"  # a signature made for something else does not count


def locked_files(root: pathlib.Path) -> list[pathlib.Path]:
    named = ["docs/capabilities.md", "docs/decisions.md", "docs/implementation/hard-wall.md",
             "docs/implementation/reference.md", "docs/implementation/compiler.md", "docs/implementation/quality.md",
             "docs/implementation/acceptance.md", "docs/implementation/no-guessing.md", "docs/MASTER.md",
             "AGENTS.md", "tools/check_design.py"]
    folders = [*(root / "docs/spec").rglob("*"), *(root / "docs/tasks").rglob("*")]
    return sorted({*(root / name for name in named), *(p for p in folders if p.is_file())})


def fingerprint(root: pathlib.Path) -> dict[str, str]:
    result = {}
    for path in locked_files(root):
        name = path.relative_to(root).as_posix()
        text = path.read_bytes().replace(b"\r\n", b"\n") if path.exists() else b"missing"
        if name == "docs/MASTER.md":  # only the idea, targets and identity are locked
            text = text.split(b"\n## 4.")[0]
        result[name] = hashlib.sha256(text).hexdigest()
    return result


def signature_problem(root: pathlib.Path) -> str | None:
    if not (root / SIGNERS).exists():
        return None
    if not (root / SIGNATURE).exists():
        return "the design lock is not signed by the owner"
    command = ["ssh-keygen", "-Y", "verify", "-f", str(root / SIGNERS), "-I", "owner", "-n", SPACE,
               "-s", str(root / SIGNATURE)]
    content = (root / LOCK).read_bytes().replace(b"\r\n", b"\n")
    if subprocess.run(command, input=content, capture_output=True).returncode:
        return "the signature on the design lock is wrong"
    return None


def find_problems(root: pathlib.Path) -> list[str]:
    old, now = json.loads((root / LOCK).read_text(encoding="utf-8"))["files"], fingerprint(root)
    changed = [name for name in sorted({**old, **now}) if old.get(name) != now.get(name)]
    problems = [f"{name} is locked and was changed. See docs/implementation/hard-wall.md" for name in changed]
    problem = signature_problem(root)
    return problems + ([problem] if problem else [])


def approve(root: pathlib.Path, reason: str, key: str | None) -> int:
    lock = root / LOCK
    reasons = json.loads(lock.read_text(encoding="utf-8"))["reasons"] if lock.exists() else []
    text = json.dumps({"files": fingerprint(root), "reasons": [*reasons, reason]}, indent=1) + "\n"
    lock.write_text(text, encoding="utf-8", newline="\n")
    if not (root / SIGNERS).exists():
        return 0
    (root / SIGNATURE).unlink(missing_ok=True)
    key = key or str(pathlib.Path.home() / ".ssh/ice_owner")
    return subprocess.run(["ssh-keygen", "-Y", "sign", "-f", key, "-n", SPACE, str(lock)]).returncode


def main(arguments: list[str], root: pathlib.Path = ROOT) -> int:
    match arguments:
        case ["--trust", public_key]:
            kind, data = pathlib.Path(public_key).expanduser().read_text(encoding="utf-8").split()[:2]
            line = f'owner namespaces="{SPACE}" {kind} {data}\n'
            (root / SIGNERS).write_text(line, encoding="utf-8", newline="\n")
            print("signatures are now required. Next: --approve \"reason\"")
            return 0
        case ["--approve", reason, *key] if len(reason) >= 10:
            return approve(root, reason, key[0] if key else None)
        case []:
            problems = find_problems(root)
            state = "signed" if (root / SIGNERS).exists() else "not signed, see hard-wall.md"
            print("\n".join(problems) or f"the design is unchanged ({state})")
            return int(bool(problems))
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
