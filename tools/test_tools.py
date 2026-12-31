"""Tests for the gate scripts. Run: python -m unittest discover tools -p "test_*.py" """
import copy
import pathlib
import re
import shutil
import subprocess
import tempfile
import unittest

import check_deps
import check_design
import check_docs
import check_reviews as reviews
import check_tasks
import next_task

GOOD = {
    "item": "1.3", "commit": "0" * 40, "builder": "model a, session 1", "reviewer": "model b, session 2",
    "verdict": "accept", "gates_passed": True, "broke_on_purpose": "removed the limit check, test_limits failed",
    "attacks": [{"tried": f"attack number {n} on the lexer", "result": "clear error"} for n in range(3)],
    "criteria": {key: "pass: ran the tests and read the code" for key in reviews.CRITERIA},
}


class ReviewTests(unittest.TestCase):
    def problems(self, gate=False, **changes):
        return reviews.check_review("1.3", gate, {**copy.deepcopy(GOOD), **changes})

    def test_a_complete_review_is_accepted(self):
        self.assertEqual(self.problems(), [])
        self.assertEqual(self.problems(gate=True, rechecked=["1.1"]), [])

    def test_every_shortcut_is_rejected(self):
        shortcuts = [
            {"item": "1.4"}, {"verdict": "reject"}, {"gates_passed": False}, {"reviewer": "Model A, session 1"},
            {"builder": ""}, {"broke_on_purpose": "yes"}, {"attacks": GOOD["attacks"][:2]},
            {"attacks": [GOOD["attacks"][0]] * 3},
            {"criteria": {**GOOD["criteria"], "safety": "fail: accepts a use after move"}},
            {"criteria": {**GOOD["criteria"], "tests": "pass: ok"}}, {"criteria": {}},
            {"findings": [{"level": "major", "text": "slow", "open": True}]}, {"findings": [{"level": "blocker"}]},
            {"findings": [{"text": "no level"}]},
        ]
        for change in shortcuts:
            with self.subTest(change=change):
                self.assertTrue(self.problems(**change))
        self.assertTrue(self.problems(gate=True))

    def test_closed_and_minor_findings_do_not_block(self):
        findings = [{"level": "major", "text": "fixed", "open": False}, {"level": "minor", "text": "name", "open": True}]
        self.assertEqual(self.problems(findings=findings), [])

    def test_items_are_done_in_order(self):
        items = reviews.read_items("- [x] 1.1 A\n- [ ] 1.2 B\n- [x] 1.3 C\n")
        self.assertEqual(len(reviews.check_order(items, "")), 1)
        self.assertEqual(reviews.check_order(items, "## 1.2 waiting for a fix\n"), [])
        gate = reviews.read_items("- [ ] 1.2 B\n- [x] 1.3 **Gate:** C\n")
        self.assertEqual(len(reviews.check_order(gate, "## 1.2 waiting\n")), 1)

    def test_a_made_up_commit_is_rejected(self):
        for commit in ("", "HEAD", "0" * 40):
            self.assertFalse(reviews.commit_is_known(commit))


class CardTests(unittest.TestCase):
    CARD = "**Read** a **Files** b **Do** c **Test** d **Traps** e"

    def test_cards_are_split_by_number(self):
        cards = next_task.read_cards(f"# Phase\n\n### 1.1\n{self.CARD}\n\n### 1.10\nshort\n")
        self.assertEqual(cards, {"1.1": self.CARD, "1.10": "short"})

    def test_missing_incomplete_and_leftover_cards_are_found(self):
        self.assertEqual(check_tasks.find_problems(["1.1", "1.1.1"], {"1.1": self.CARD}), [])
        self.assertEqual(len(check_tasks.find_problems(["1.1", "1.2"], {"1.1": "**Read** a", "1.3": self.CARD})), 3)


class DesignTests(unittest.TestCase):
    def test_changes_and_false_signatures_are_found(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            for path in check_design.locked_files(check_design.ROOT):
                copy_to = root / path.relative_to(check_design.ROOT)
                copy_to.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(path, copy_to)
            run = lambda *arguments: check_design.main(list(arguments), root)
            self.assertEqual(run("--approve", "first design"), 0)
            self.assertEqual(run(), 0)
            master = root / "docs/MASTER.md"
            master.write_text(master.read_text(encoding="utf-8") + "\nmore\n", encoding="utf-8")
            self.assertEqual(run(), 0)  # later sections are open
            spec = root / "docs/spec/memory.md"
            spec.write_text(spec.read_text(encoding="utf-8") + "\nmore\n", encoding="utf-8")
            self.assertEqual(run(), 1)

            for name in ("owner", "agent"):
                command = ["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", str(root / name)]
                subprocess.run(command, check=True)
            self.assertEqual(run("--trust", str(root / "owner.pub")), 0)
            self.assertEqual(run("--approve", "signed by someone else", str(root / "agent")), 0)
            self.assertEqual(run(), 1)
            self.assertEqual(run("--approve", "signed by the owner", str(root / "owner")), 0)
            self.assertEqual(run(), 0)


class DependencyTests(unittest.TestCase):
    def problems(self, crate, *dependencies):
        """Check one workspace crate. A dependency is (name, kind), as cargo metadata reports it."""
        package = {"id": "here", "name": crate, "dependencies": [{"name": n, "kind": k} for n, k in dependencies]}
        outside = {"id": "elsewhere", "name": "rayon", "dependencies": [{"name": "either", "kind": None}]}
        return check_deps.find_problems({"workspace_members": ["here"], "packages": [package, outside]})

    def test_allowed_dependencies_pass(self):
        self.assertEqual(self.problems("ice_cli", ("ice_driver", None), ("ice_rt", None)), [])
        self.assertEqual(self.problems("ice_clif", ("cranelift-object", None), ("object", "build")), [])
        self.assertEqual(self.problems("ice_syntax", ("ice_base", None), ("proptest", "dev"), ("rayon", "dev")), [])
        self.assertEqual(self.problems("ice_rt", ("proptest", "dev")), [])

    def test_forbidden_dependencies_are_named(self):
        cases = [
            ("ice_base", ("ice_syntax", None), "not below it"),
            ("ice_base", ("ice_syntax", "dev"), "not below it"),
            ("ice_base", ("ice_base", "dev"), "not below it"),
            ("ice_driver", ("serde", None), "is not allowed"),
            ("ice_driver", ("serde", "dev"), "is not allowed"),
            ("ice_clif", ("cranelift", None), "is not allowed"),
            ("ice_driver", ("insta", None), "only in [dev-dependencies]"),
            ("ice_driver", ("proptest", "build"), "only in [dev-dependencies]"),
            ("ice_rt", ("object", None), "only on the platform"),
        ]
        for crate, dependency, reason in cases:
            with self.subTest(crate=crate, dependency=dependency):
                found = self.problems(crate, dependency)
                self.assertEqual(len(found), 1)
                self.assertIn(reason, found[0])
                self.assertIn(dependency[0], found[0])

    def test_a_crate_outside_the_plan_is_found(self):
        self.assertEqual(self.problems("ice_magic"), ["ice_magic is not a crate in compiler.md section 1"])

    def test_the_lists_match_the_design(self):
        text = (check_deps.ROOT / "docs/implementation/compiler.md").read_text(encoding="utf-8")
        section = text.split("## 1. Crates")[1].split("## 2.")[0]
        self.assertEqual(re.findall(r"^\| `(ice_\w+)` \|", section, re.M), check_deps.ORDER)
        normal, tests = re.search(r"\*\*Allowed dependencies:\*\* (.*?) and, for tests, (.*?)\.", section).groups()
        self.assertEqual(re.findall(r"`([^`]+)`", normal), check_deps.ALLOWED)
        self.assertEqual(re.findall(r"`([^`]+)`", normal + tests), check_deps.ALLOWED_IN_TESTS)


class DocumentTests(unittest.TestCase):
    FILES = {
        "docs/evidence.md": "| E1 | fact |\n",
        "docs/decisions.md": "| D1 | choice |\n",
        "docs/implementation/reference.md": "| `E0001` | text |\n",
        "docs/spec/memory.md": "# Memory: `mut` & more\n\n## Same\n\n## Same\n\n| `E0301` | moved |\n",
        "docs/empty/file.txt": "",
    }

    def problems(self, text, name="docs/page.md"):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            for path, content in {**self.FILES, name: text}.items():
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(content, encoding="utf-8")
            return check_docs.find_problems(root, [name])

    def test_good_documents_pass(self):
        for text in [
            "[a](spec/memory.md) [b](spec/memory.md#same-1) [c](empty) [d](#here)\n# Here\n",
            "[a](spec/memory.md#memory-mut--more)", "[web](https://example.com/none) [mail](mailto:a@b.c)",
            "`f[a](b)` and ``x ` [a](b)``\n\n```ice\nf[a](b) // E99\n```\n\n~~~\n[a](b)\n~~~\n",
            "A fact (E1), a choice D1, codes E0001 and `E0301`. `E99` is code.",
        ]:
            with self.subTest(text=text):
                self.assertEqual(self.problems(text), [])

    def test_each_mistake_is_found_with_its_line(self):
        for text, reason in [
            ("\n[a](missing.md)", "docs/page.md:2: missing.md does not exist"),
            ("[a](/docs/spec/memory.md)", "docs/page.md:1: /docs/spec/memory.md does not exist"),
            ("[a](spec/memory.md#same-2)", "docs/page.md:1: spec/memory.md has no heading for #same-2"),
            ("# Here\n[a](#there)", "docs/page.md:2: docs/page.md has no heading for #there"),
            ("```\ncode\n```\n(E2)", "docs/page.md:4: E2 is not in docs/evidence.md"),
            ("see D12", "docs/page.md:1: D12 is not in docs/decisions.md"),
            ("`E0002`", "docs/page.md:1: E0002 is not a documented code"),
            ("W0001", "docs/page.md:1: W0001 is not a documented code"),
        ]:
            with self.subTest(text=text):
                self.assertEqual(self.problems(text), [reason])

    def test_codes_are_checked_in_source_and_tests_only(self):
        for name in ("crates/a/src/lib.rs", "tests/ui/a.stderr"):
            self.assertEqual(self.problems("E0001 E0002", name), [f"{name}:1: E0002 is not a documented code"])
        self.assertEqual(self.problems("E0002", "tools/a.py"), [])


if __name__ == "__main__":
    unittest.main()
