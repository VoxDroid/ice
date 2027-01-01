"""Tests for the gate scripts. Run: python -m unittest discover tools -p "test_*.py" """
import copy
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
import unittest.mock

import check_deps
import check_design
import check_docs
import check_reviews as reviews
import check_tasks
import compare_format
import compare_parsers
import next_task

GOOD = {
    "item": "1.3", "commit": "0" * 40, "builder": "model a, session 1", "reviewer": "model b, session 2",
    "verdict": "accept", "gates_passed": True, "broke_on_purpose": "removed the limit check, test_limits failed",
    "attacks": [{"tried": f"attack number {n} on the lexer", "result": "clear error"} for n in range(3)],
    "criteria": {key: "pass: ran the tests and read the code" for key in reviews.CRITERIA},
}


class ReviewTests(unittest.TestCase):
    def problems(self, others=(), **changes):
        return reviews.check_review("1.3", others, {**copy.deepcopy(GOOD), **changes})

    def test_a_complete_review_is_accepted(self):
        self.assertEqual(self.problems(), [])
        few, many = ["1.1", "1.2"], ["1.1", "1.2", "1.4", "1.5", "1.6", "1.7"]
        self.assertEqual(self.problems(others=few, rechecked=few), [])
        self.assertEqual(self.problems(others=many, rechecked=many[:5]), [])
        for others, rechecked in [(few, ["1.1", "1.1"]), (many, many[:4]), (few, ["a", "b"]), (few, ["1.1", "2.1"])]:
            self.assertTrue(self.problems(others=others, rechecked=rechecked))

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
        self.assertTrue(self.problems(others=["1.1"]))

    def test_closed_and_minor_findings_do_not_block(self):
        findings = [{"level": "major", "text": "fixed", "open": False}, {"level": "minor", "text": "name", "open": True}]
        self.assertEqual(self.problems(findings=findings), [])

    def test_items_are_done_in_order(self):
        items = reviews.read_items("- [x] 1.1 A\n- [ ] 1.2 B\n- [x] 1.3 C\n")
        self.assertEqual(len(reviews.check_order(items, "")), 1)
        self.assertEqual(reviews.check_order(items, "## 1.2 waiting for a fix\n"), [])
        for text, blocked, count in [
            ("- [ ] 1.2 B\n- [x] 1.3 **Gate:** C\n", "## 1.2 waiting\n", 1),
            ("- [ ] 1.3 **Gate:** C\n- [x] 2.1 D\n", "## 1.3 waiting\n", 1),
            ("- [ ] 1.2 B\n- [x] 1.3 **Gate:** C\n- [x] 2.1 D\n", "## 1.2 Reopened after a recheck\n", 0),
            ("- [ ] 1.2 B\n- [x] 1.2.1 Part\n", "", 0),
            ("- [ ] 1.2 B\n- [x] 1.20 Other\n", "", 1),
            ("- [x] 1.2 B\n- [ ] 1.2.1 Part\n", "", 1),
        ]:
            with self.subTest(text=text):
                self.assertEqual(len(reviews.check_order(reviews.read_items(text), blocked)), count)

    def test_a_gate_needs_closed_findings(self):
        found = {"1.1": {"findings": [{"text": "a", "open": True}, {"text": "b", "open": False}]},
                 "2.1": {"findings": [{"text": "c"}]}, "1.2": {}}
        self.assertEqual(reviews.check_phase_findings("1.9", found), ["1.9: 1.1 still has an open finding: a"])

    CODE = "the reviewed code, long enough to be seen as renamed"

    @staticmethod
    def checklist(ticked=(), numbers=("1.1", "1.2", "1.9")):
        lines = [f"- [{'x' if n in ticked else ' '}] {n} {'**Gate:** ' if n == '1.9' else ''}A" for n in numbers]
        return {"CHECKLIST.md": "\n".join(lines) + "\n"}

    def after(self, *steps, check):
        """Commit code, then the steps. Each step is a dict of files, None for a deleted one. The last step is not
        committed. `check` gets the first commit."""
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            def git(*arguments):
                command = ["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *arguments]
                return subprocess.run(command, cwd=root, capture_output=True, text=True, check=True).stdout.strip()
            def write(files):
                for name, text in files.items():
                    (root / name).parent.mkdir(parents=True, exist_ok=True)
                    (root / name).write_text(text) if text is not None else (root / name).unlink()
            git("init", "-q")
            for step in [{"code.py": self.CODE, **self.checklist()}, *steps[:-1]]:
                write(step)
                git("add", "-A")
                git("commit", "-qm", "step", "--allow-empty")
            write(steps[-1])
            with unittest.mock.patch.object(reviews, "ROOT", root):
                return check(git("rev-list", "--reverse", "HEAD").split()[0])

    def test_changes_after_the_review_are_found(self):
        def changed(*steps):
            return self.after(*steps, check=lambda commit: reviews.changed_after_review(
                commit, "1.1", reviews.read_history()))
        verdict, tick = {"docs/reviews/1.1.toml": 'verdict = "accept"\n'}, self.checklist(["1.1"])
        opened, other, second = self.checklist(), {"code.py": "other"}, {"docs/reviews/1.1.toml": "another\n"}
        found, unreviewed = ["code.py changed after the review"], ["it was opened again, so it needs a new review"]
        for expected, steps in [
            ([], [{**verdict, **tick}]), ([], [{**verdict, **tick}, {}]), ([], [{**verdict, **tick}, other]),
            (found, [verdict, other, tick]), (found, [verdict, {**other, **tick}]),
            (["new.py changed after the review"], [{**verdict, **tick, "new.py": ""}]),
            (found, [{"code.py": None, "docs/reviews/code.py": self.CODE}, {**verdict, **tick}]),
            (found + unreviewed, [{**verdict, **tick}, opened, other, tick]),
            (unreviewed, [{**verdict, **tick}, opened, tick, {}]), ([], [{**verdict, **tick}, opened, {**second, **tick}]),
        ]:
            with self.subTest(steps=steps):
                self.assertEqual(changed(*steps), expected)

    def test_a_merge_does_not_hide_the_tick(self):
        def check(first):
            def git(*arguments):
                command = ["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *arguments]
                subprocess.run(command, cwd=reviews.ROOT, capture_output=True, check=True)
            git("branch", "side", first)
            git("add", "-A")
            git("commit", "-qm", "later work")
            git("switch", "-q", "side")
            path = reviews.ROOT / "CHECKLIST.md"
            path.write_text(path.read_text() + "\nSome words.\n")
            git("commit", "-qam", "words")
            git("switch", "-q", "-")
            git("merge", "-q", "--no-ff", "-m", "merge", "side")
            return reviews.changed_after_review(first, "1.1", reviews.read_history())
        tick = {"docs/reviews/1.1.toml": "x", **self.checklist(["1.1"])}
        self.assertEqual(self.after(tick, {"code.py": "the next item"}, check=check), [])

    def test_a_tick_in_a_merge_is_refused(self):
        history = [("a", set(), set()), ("", {"1.1"}, {"1.1"})]
        self.assertEqual(len(reviews.changed_after_review("a", "1.1", history)), 1)

    def test_a_reopened_item_keeps_its_gate_open(self):
        def problems(*steps):
            def check(_):
                items = reviews.read_items((reviews.ROOT / "CHECKLIST.md").read_text())
                return reviews.check_reopened(items, reviews.read_history())
            return len(self.after(*steps, check=check))
        both, one, all_three = self.checklist(["1.1", "1.2"]), self.checklist(["1.1"]), self.checklist(["1.1", "1.2", "1.9"])
        gate_over_open = self.checklist(["1.1", "1.9"])
        self.assertEqual(problems(both, one, gate_over_open), 1)
        self.assertEqual(problems(both, one, gate_over_open, {}), 1)
        self.assertEqual(problems(both, gate_over_open), 1)
        self.assertEqual(problems(both, all_three, gate_over_open), 0)
        self.assertEqual(problems(both, all_three, gate_over_open, {}), 0)
        self.assertEqual(problems(both, all_three), 0)
        self.assertEqual(problems(one, gate_over_open), 1)  # 1.2 was never accepted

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


class NextTaskTests(unittest.TestCase):
    def test_the_right_item_is_chosen(self):
        items = reviews.read_items("- [x] 1.1 A\n- [ ] 1.2 B\n- [x] 1.2.1 P\n- [ ] 1.2.2 Q\n- [ ] 1.3 C\n"
                                   "- [ ] 1.4 **Gate:** D\n- [ ] 2.1 E\n")
        def number(wanted=None, blocked=""):
            return next_task.choose(items, wanted, blocked)[1]
        self.assertEqual(number(), "1.2.2")
        self.assertEqual(number("2.1"), "2.1")
        self.assertEqual(number(blocked="## 1.2 x\n## 1.2.2 y\n"), "1.3")
        self.assertIn("1.3", next_task.choose(items, None, "## 1.2 x\n## 1.2.2 y\n## 1.3 z\n"))
        self.assertEqual(number(blocked="## 1.2.2 Reopened after the audit\n"), "1.2.2")
        self.assertEqual(next_task.choose(items, "9.9", ""), "no item 9.9")
        self.assertIn("finished", next_task.choose(items[:1], None, ""))


class DesignTests(unittest.TestCase):
    def test_changes_and_false_signatures_are_found(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            for path in check_design.locked_files(check_design.ROOT):
                copy_to = root / path.relative_to(check_design.ROOT)
                copy_to.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(path, copy_to)
            keys = {}
            for name in ("owner", "agent"):
                command = ["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "", "-f", str(root / name)]
                subprocess.run(command, check=True)
                keys[name] = (root / f"{name}.pub").read_text(encoding="utf-8").strip()
            run = lambda *arguments: check_design.main(list(arguments), root, keys["owner"])
            self.assertEqual(run("--approve", "first design", str(root / "owner")), 0)
            self.assertEqual(run(), 0)
            master = root / "docs/MASTER.md"
            master.write_text(master.read_text(encoding="utf-8") + "\nmore\n", encoding="utf-8")
            self.assertEqual(run(), 0)  # later sections are open
            spec = root / "docs/spec/memory.md"
            spec.write_text(spec.read_text(encoding="utf-8") + "\nmore\n", encoding="utf-8")
            self.assertEqual(run(), 1)
            self.assertEqual(run("--approve", "signed by someone else", str(root / "agent")), 0)
            self.assertEqual(run(), 1)
            (root / check_design.SIGNATURE).unlink()
            self.assertEqual(run(), 1)
            self.assertEqual(run("--approve", "signed by the owner", str(root / "owner")), 0)
            self.assertEqual(run(), 0)


class DependencyTests(unittest.TestCase):
    def problems(self, crate, *dependencies):
        """Check one workspace crate. A dependency is (name, kind), as cargo metadata reports it."""
        found = [{"name": name, "kind": kind, **self.origin(name), **(more[0] if more else {})}
                 for name, kind, *more in dependencies]
        packages = [{"id": "elsewhere", "name": "rayon", "manifest_path": "/registry/rayon/Cargo.toml",
                     "dependencies": [{"name": "either", "kind": None, "source": check_deps.CRATES_IO}]}]
        for name in {*check_deps.ORDER, crate}:
            packages.append({"id": name, "name": name, "manifest_path": str(self.folder(name) / "Cargo.toml"),
                             "dependencies": found if name == crate else []})
        members = [package["id"] for package in packages[1:]]
        return check_deps.find_problems({"workspace_members": members, "packages": packages})

    @staticmethod
    def folder(name):
        return pathlib.PurePath("/ice/crates") / name

    def origin(self, name):
        if name in check_deps.ORDER:
            return {"source": None, "path": str(self.folder(name))}
        return {"source": check_deps.CRATES_IO}

    def test_allowed_dependencies_pass(self):
        self.assertEqual(self.problems("ice_cli", ("ice_driver", None), ("ice_rt", None)), [])
        self.assertEqual(self.problems("ice_clif", ("cranelift-object", None), ("object", "build")), [])
        self.assertEqual(self.problems("ice_syntax", ("ice_base", None), ("proptest", "dev"), ("rayon", "dev")), [])
        self.assertEqual(self.problems("ice_rt", ("proptest", "dev")), [])
        self.assertEqual(self.problems("ice_lsp", ("serde_json", None)), [])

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
            ("ice_driver", ("serde_json", None), "only for ice_lsp"),
        ]
        for crate, dependency, reason in cases:
            with self.subTest(crate=crate, dependency=dependency):
                found = self.problems(crate, dependency)
                self.assertEqual(len(found), 1)
                self.assertIn(reason, found[0])
                self.assertIn(dependency[0], found[0])

    def test_look_alikes_are_found(self):
        for name, origin, reason in [
            ("ice_rt", {"path": str(pathlib.PurePath("/ice/ven/rt"))}, "not the one in this workspace"),
            ("ice_rt", {"source": check_deps.CRATES_IO, "path": None}, "not the one in this workspace"),
            ("object", {"source": None, "path": "/ice/ven/object"}, "from crates.io"),
            ("object", {"source": "git+https://example.com/object"}, "from crates.io"),
        ]:
            with self.subTest(name=name, origin=origin):
                found = self.problems("ice_cli", (name, None, origin))
                self.assertEqual(len(found), 1)
                self.assertIn(reason, found[0])

    def test_the_result_decides_the_exit_code(self):
        def run(names):
            packages = [{"id": n, "name": n, "manifest_path": f"/{n}/Cargo.toml", "dependencies": []} for n in names]
            text = json.dumps({"workspace_members": names, "packages": packages})
            return check_deps.main((sys.executable, "-c", f"print({text!r})"))
        self.assertEqual(run(["ice_cli"]), 0)
        self.assertEqual(run(["ice_magic"]), 1)
        self.assertEqual(check_deps.main((sys.executable, "-c", "raise SystemExit(3)")), 3)
        self.assertEqual(check_deps.main(("no-such-program-here",)), 1)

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
        "docs/evidence.md": "| E1 | fact |\n", "docs/decisions.md": "| D1 | choice |\n",
        "docs/implementation/reference.md": "## 2. Codes\n| `E0001` | text |\n",
        "docs/spec/memory.md": "# Memory: `mut` & more\n\n## Same\n\n## Same\n\n## Same-1\n\n```\n## Hidden\n```\n\n"
                               "## 11. Errors\n| `E0301` | moved |\n",
        "docs/as-built.md": "| `W0100` | lint |\n", "docs/empty/file.txt": "",
    }

    def problems(self, text, name="docs/page.md"):
        files = {path: content.encode() for path, content in self.FILES.items()}
        return check_docs.find_problems({**files, name: text if isinstance(text, bytes) else text.encode()})

    def test_good_documents_pass(self):
        for text in [
            "[a](spec/memory.md) [b](spec/memory.md#same-1) [c](empty) [d](#here) [e](../docs)\n# Here\n",
            "[a](spec/memory.md#memory-mut--more) [b](spec/memory.md#same-1-1)",
            "[w](https://example.com/wiki/E12#D99) [m](mailto:a@b.c)", '<img src="empty/file.txt" width="9">',
            "`f[a](b)`, ``x ` [a](b)`` and `E99`", "```ice\nf[a](b) // E99 ~~~ `\n```\n", "1. a\n\n   ````\n```\n[a](b)\n   ````\n", "- a\n    - b\n\n        ```\n        [a](b)\n        ```\n",
            "``` sh\n[a](b)\n```\n\n```c++\n[a](b)\n```\n", "- [ ] open\n- [x] done\n\n---\n\n| a |\n|---|\n", "A fact (E1), a choice D1, codes E0001, `E0301` and W0100.",
            "[a](spec/memory.md)\r\n(E1)\r\n", "# Here\r\n[a](#here)\r\n", "text\n```\na\n```\n---\n",
            "# [Text](spec/memory.md) here\n[a](#text-here)\n", "0xE0999, AE0999 and E09990 are no codes",
        ]:
            with self.subTest(text=text):
                self.assertEqual(self.problems(text), [])

    def test_each_mistake_is_found_with_its_line(self):
        links, fence = 'write links as [text](target) or href="target"', "a code fence stands alone on its line"
        for text, reason in [
            ("\n[a](missing.md)", "2: missing.md does not exist"), ("[a](Spec/Memory.md)", "1: Spec/Memory.md does not"),
            ("[a](../../outside.md)", "1: ../../outside.md does not"), ("[a](/docs/spec/memory.md)", "1: /docs/spec/memory.md does"),
            ('<a class="b" href="missing.md">x</a>', "1: missing.md does not exist"), ("[a](a%20b.md)", "1: a%20b.md does not"),
            ("[a](missing.md 'T')", f"1: {links}"), ("[a](<no such.md>)", f"1: {links}"), ("[a](spec\\memory.md)", f"1: {links}"),
            ("[a](f(1).md)", f"1: {links}"), ("[a](\nb.md)", f"1: {links}"), ("<a href='b'>", f"1: {links}"),
            ("<a href=b>", f"1: {links}"), ("<a HREF = \"b\">", f"1: {links}"),
            ("> [r]: missing.md", "1: write links as [text](target), not as"), ("- [^1]: note", "1: write links as [text](target), not"),
            ("a ` tick\n[a](spec/memory.md) ` b", "1: this backtick has no partner"), ("\\` a", "1: do not escape"),
            ("~~~\na\n~~~", "1: write code fences with"), ("```a``` b", None), ("- ```", f"1: {fence}"), ("> ```", f"1: {fence}"),
            ("```a b\nc", f"1: {fence}"), ("text\n```\n[a](b)", "2: this code fence is not closed"), ("```\na\n```b\n", "1: this code fence is not closed"),
            ("# ![x](empty/file.txt) a", "1: a heading starts"), ("<a title=\"`>\" href=\"missing.md\" name=\"`\">", "1: an HTML tag"),
            ("````\n```\n", "1: this code fence is not closed"), ("Title\n---", "2: put an empty line before"),
            ("Title\n===", "2: put an empty line before"), ("## <b>x</b>", "1: a heading starts"), ("## _x_", "1: a heading starts"),
            ("a \\`[x](missing.md) (E99)\\` b", "1: do not escape"), ("[a\\]b]: missing.md", "1: do not escape"),
            ("`c` a \\`[x](missing.md)\\` b", "1: do not escape"), ("_E99_", "1: E99 is not in"), ("[a](spec/memory.md/)", "1: spec/memory.md/ does"),
            ("[a\nb]: missing.md", "1: a [ has its ]"), ("b]: missing.md", "1: write links as [text](target), not"),
            ("[a\nb](spec/memory.md)", "1: a [ has its ]"), ("## Title ##", "1: a heading starts"), ("## A &#169;", "1: a heading"),
            ("## caf\u00e9", "1: a heading starts"), ("`x`\n---", "2: put an empty line"), ("Title\n---\t", "2: put an empty line"),
            ("<!-- a -->", "1: HTML comments"), ('<img srcset="a.svg">', "1: use src instead"),
            ("> ## x", "1: a heading starts at the start"), ("<a title=\"`\" href=\"missing.md\" name=\"`\">", "1: an HTML tag has no"),
            ("##x", "1: a heading starts"), ("  ## x", "1: a heading starts"),
            ("[a](spec#same)", "1: docs/spec has no heading for #same"), ("[a](spec/memory.md#hidden)", "1: docs/spec/memory.md has no"),
            ("# Here\n[a](#there)", "2: docs/page.md has no heading for #there"),
            ("```\ncode\n```\n(E2)", "4: E2 is not in docs/evidence.md"), ("see D12", "1: D12 is not in docs/decisions.md"),
            ("`E0002`", "1: E0002 is not a documented code"), ("W0001_name", "1: W0001 is not a documented code"),
        ]:
            with self.subTest(text=text):
                found = self.problems(text)
                if reason is None:
                    self.assertEqual(found, [])
                    continue
                self.assertTrue(found and found[0].startswith(f"docs/page.md:{reason}"), found)

    def test_a_code_counts_only_in_the_right_section(self):
        text = "## 2. Codes\n| `E0001` | text |\n## 3. Other\n| `E0999` | no |\n"
        name = "docs/implementation/reference.md"
        self.assertEqual(self.problems(text, name), [f"{name}:4: E0999 is not a documented code"])

    def test_only_files_of_the_repository_count(self):
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            for name in ("tracked", "new", "ignored", "gone"):
                (root / name).write_text(name)
            (root / ".gitignore").write_text("ignored\n")
            for command in (["init", "-q"], ["add", "tracked", "gone", ".gitignore"]):
                subprocess.run(["git", *command], cwd=root, check=True)
            (root / "gone").unlink()
            self.assertEqual(set(check_docs.repository_files(root)), {".gitignore", "tracked", "new"})

    def test_documents_everywhere_are_checked(self):
        self.assertEqual(self.problems("[a](missing.md)", "README.md"), ["README.md:1: missing.md does not exist"])

    def test_text_that_is_not_utf_8_is_reported(self):
        self.assertEqual(self.problems(b"\xff\xfe"), ["docs/page.md: is not valid UTF-8"])

    def test_codes_are_checked_in_source_and_tests_only(self):
        for name in ("crates/a/src/lib.rs", "tests/ui/a.stderr"):
            self.assertEqual(self.problems("E0001 E0002", name), [f"{name}:1: E0002 is not a documented code"])
        for name in ("tools/a.py", "docs/reviews/1.1.toml"):
            self.assertEqual(self.problems("E0002", name), [])


class ComparisonTests(unittest.TestCase):
    def test_made_programs_are_good_varied_and_repeatable(self):
        made = [compare_parsers.Generator(compare_parsers.new_parser(), 5) for _ in range(2)]
        count = len(made[0].forms)
        first, second = ([generator.program(number) for number in range(2 * count)] for generator in made)
        self.assertEqual(first, second)
        programs = [" ".join(tokens) for tokens, _ in first]
        self.assertEqual(compare_parsers.grammar_accepts(programs), [True] * len(programs))
        for words in ("match", "else if", "if let", "=> return", "=> break", "=> continue", "=> fail", "extern"):
            self.assertTrue(any(words in program for program in programs), words)

    def test_every_damaged_program_is_different(self):
        generator = compare_parsers.Generator(compare_parsers.new_parser(), 5)
        made = [generator.program(number) for number in range(len(generator.forms))]
        for tokens, places in [*made, ([], []), (["a"], []), (["a", "a"], [0, 1])]:
            for turn in range(4):
                damaged = generator.damaged(tokens, places, turn)
                self.assertNotEqual(damaged, tokens)
                self.assertLessEqual(abs(len(damaged) - len(tokens)), 1)
        every_way = [generator.damaged(["a", "b", "c"], [0, 1], turn) for turn in range(6)]
        self.assertEqual(["".join(tokens) for tokens in every_way], ["bc", "ac", "aabc", "abbc", "bac", "acb"])

    def test_all_kinds_of_programs_are_compared(self):
        makers = [compare_parsers.Generator(compare_parsers.new_parser(), 5) for _ in range(2)]
        count = 2 * len(makers[0].forms)
        programs = compare_parsers.all_programs(makers[0], count)
        made = [makers[1].program(number) for number in range(count)]
        samples = len(programs) - count * 3
        self.assertGreater(samples, 20)
        self.assertEqual(programs[samples:][:count], [" ".join(tokens) for tokens, _ in made])
        damaged = programs[samples + count:][:count]
        for number in (number for number, (_, places) in enumerate(made) if places):
            tokens, places = made[number]
            wanted = makers[1].damaged(tokens, places, number // (count // 2))
            self.assertEqual(damaged[number], " ".join(wanted))
        self.assertTrue(all("\n" in program for program in programs[-count:] if "{" in program))

    def test_a_crash_names_the_program(self):
        def fake_compiler(_command, input, **_):
            crashed = b"boom" in input
            blocks = b"\0".join(b"E0101\n" for _ in input.split(b"\0"))
            return subprocess.CompletedProcess([], int(crashed), b"" if crashed else blocks, b"why")
        with unittest.mock.patch.object(compare_parsers.subprocess, "run", fake_compiler):
            self.assertEqual(compare_parsers.compiler_errors(["a", "b", "c"]), [["E0101"]] * 3)
            with self.assertRaisesRegex(SystemExit, "crashed on this program:\nboom c\nwhy"):
                compare_parsers.compiler_errors(["a", "b", "boom c", "d", "e"])

    def test_differences_are_found(self):
        programs = ["use a", "use", "a longer one", "1 = 2", "b"]
        accepted = [True, False, True, True, False]
        errors = [[], ["E0101"], ["E0101"], ["E0105"], ["E0105"]]
        self.assertEqual(compare_parsers.find_differences(programs, accepted, errors), ["b", "a longer one"])

    def test_the_result_decides_the_exit_code(self):
        def like_the_grammar(programs):
            return [[] if good else ["E0101"] for good in compare_parsers.grammar_accepts(programs)]
        def with_one_mistake(programs):
            right = like_the_grammar(programs)
            return [*right[:-1], [] if right[-1] else ["E0101"]]
        self.assertEqual(compare_parsers.main([], 20, like_the_grammar), 0)
        self.assertEqual(compare_parsers.main([], 20, with_one_mistake), 1)


class FormatComparisonTests(unittest.TestCase):
    TREE = "\n(use a (names c b))\n(use d)\n(fn f {})\n"

    def problem(self, program="fn f() { }", tree=TREE, formatted="ok\nfn f() { }\n", new_tree=None, again=None):
        return compare_format.problem(program, tree, formatted, new_tree or tree, again or formatted)

    def test_a_good_result_has_no_problem(self):
        self.assertIsNone(self.problem())
        self.assertIsNone(self.problem(tree="E0101\n", formatted="error\nwhy"))
        # The order of neighbouring `use` lines and of names, and braces around one name, may change.
        self.assertIsNone(self.problem(new_tree="\n(use d)\n(use a (names b c))\n(fn f {})\n"))
        self.assertEqual(compare_format.normalised("\n(use a (names b))"), ["(use a.b)"])

    def test_every_kind_of_difference_is_found(self):
        found = [
            (self.problem(tree="E0101\n"), "with mistakes"),
            (self.problem(formatted="error\nbug"), "not formatted"),
            (self.problem(new_tree="\n(use d)\n(fn f {})\n(use a (names b c))\n"), "tree changes"),
            (self.problem(again="ok\nfn f() {}\n"), "twice"),
            (self.problem(program="fn f() { } // c"), "comment"),
            (self.problem(formatted="ok\nfn f() { } \n"), "ends with a space"),
            (self.problem(formatted="ok\n\tfn f() { }\n"), "tab"),
            (self.problem(formatted=f"ok\nf({'a' * 100})\n"), "longer"),
        ]
        for what, words in found:
            self.assertIn(words, what)

    def test_only_what_cannot_be_broken_may_be_long(self):
        name = "a" * 100
        for line in (name, f'    "{name}",', f"x  // {name}", f"fn {name}() {{ }}", f"    '{name}' => b", f"    a = {name}"):
            self.assertIsNone(compare_format.bad_line(line), line)
        for line in (f"{name} + b", f"{name}(b)", f"[{name}]", f"{name}.b().c()", f'f("{name}")', f'"{name}" + b', f'let a = "{name}"', f"value += {name}"):
            self.assertIsNotNone(compare_format.bad_line(line), line)

    def test_programs_have_comments_and_lines(self):
        generator = compare_format.Generator(compare_format.new_parser(), 5)
        programs = compare_format.all_programs(generator, 200)[-200:]
        self.assertTrue(any("// c0\n" in program for program in programs[::2]))
        self.assertTrue(all("\n" not in program for program in programs[1::2]))

    def test_the_result_decides_the_exit_code(self):
        def like_the_compiler(command, programs):
            if command == "dump-tree":
                return ["\n"] * len(programs)
            return [f"ok\n{program}" for program in programs]
        trees = []
        def with_a_planted_difference(command, programs):
            results = like_the_compiler(command, programs)
            if command == "dump-tree":
                trees.append(programs)
                if len(trees) == 2:  # the trees of the formatted programs
                    results[0] = "\n(fn other)"
            return results
        with unittest.mock.patch.object(compare_format, "bad_line", return_value=None):
            self.assertEqual(compare_format.main([], 20, like_the_compiler), 0)
            self.assertEqual(compare_format.main([], 20, with_a_planted_difference), 1)

    def test_a_crash_names_the_program(self):
        def fake_compiler(_command, input, **_):
            crashed = b"boom" in input
            return subprocess.CompletedProcess([], int(crashed), b"" if crashed else input, b"why")
        with unittest.mock.patch.object(compare_format.subprocess, "run", fake_compiler):
            self.assertEqual(compare_format.run_compiler("dump-tree", ["a", "b", "c"]), ["a", "b", "c"])
            with self.assertRaisesRegex(SystemExit, "crashed on this program:\nboom c\nwhy"):
                compare_format.run_compiler("dump-tree", ["a", "b", "boom c", "d", "e"])


if __name__ == "__main__":
    unittest.main()
