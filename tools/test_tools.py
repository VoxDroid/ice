"""Tests for the gate scripts. Run: python -m unittest discover tools -p "test_*.py" """
import copy
import pathlib
import shutil
import subprocess
import tempfile
import unittest

import check_design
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


if __name__ == "__main__":
    unittest.main()
