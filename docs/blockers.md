# Blockers

Questions that only the owner can answer, and problems that three attempts did not solve. The format is in [hard-wall.md](implementation/hard-wall.md). Answered entries are removed in the commit that applies the answer.

## 1.7 `${...}` in a pattern, in the name of a test or after `extern`

Question: is `"a ${b}"` an error in a pattern, in the name of a `test` and after `extern`, or is it taken as the plain characters?
Searched: language.md sections 2.2, 7 and the rules for patterns, grammar.lark (`STRING`), reference.md (`E0106`), std.md; words: `${`, interpolation, literal, pattern, test.
Options: A, it is `E0106`, and `\${` gives the plain characters. B, the characters are taken as they are written.
Works without it: all of item 1.7, which is about texts in expressions. Until the answer, the parser takes all three without a message, and nothing uses them yet.
Status: waiting for the owner

## 1.9 Style rules that `docs/spec/style.md` does not give

The formatter is built on the branch `build/formatter`. All gates pass there. It uses the answers marked "built", so that it could be tested. It is not merged and not accepted before the owner has answered. Still missing there: `--json`, `--quiet` and `--verbose` (reference.md section 8), and colours in messages.

Question: which answer is right for each of the nine points below?
Searched: all of style.md, reference.md section 8, grammar.lark, the card.
Options:

1. Fields, cases and arms "on one line" (section Blocks). A, recommended and built: the braces and the entries stood on one line, as for blocks. B: only the entries.
2. Braces of `trait`, `impl` and `extern`, and empty braces. A, recommended: with entries always one on each line, and empty braces always `{ }`. B: the same rule as for blocks. Built: as A, but empty braces that stood on two lines stay so, and a head that is too long breaks them.
3. What breaks first in a long `a + f(b, c)`. A, recommended and built: the line after the operator, then the list if it is still too long. B: the list first. "If a line is still too long" in style.md sounds like B, so A needs a changed sentence.
4. A line that is too long after `=`. A, recommended: if nothing else helps, it is broken after `=` or `+=`, indented one level. B, built: it stays too long.
5. Attributes of struct fields. A, recommended and built: on lines of their own, as before items. B: in the line of the field.
6. Comments and sorted `use` lines. A, recommended and built: a comment on its own line ends the sorted group, one at the end of a line moves with its line or name, and braces around one name stay if a comment is in them. B: a comment moves with the line after it.
7. The empty line between items if a comment stands between them. A, recommended and built: where it was written, and otherwise before the comment. B: always exactly one, before the comment.
8. Spaces in comments. A, recommended and built: a missing space after `//` is added, more spaces stay, tabs become 4 spaces, and a comment at the end of a line does not count for the 100 characters. B: always one space, and the comment counts.
9. What `PATHS` of `ice fmt` may be. A, recommended: files and folders, and without a path the whole project, from item 1.10 on. B, built: only files, and without a path it is an error.

Works without it: everything that does not need `ice_fmt`. Go on with 1.10.
Status: waiting for the owner

## 1.10 What `ice check` does without a project, with a file, and with links

`ice check` is built on the branch `build/check`. All gates pass there. It uses the answers marked "built", so that it could be tested. It is not accepted before the owner has answered.

Question: which answer is right for each of the three points below?
Searched: reference.md sections 1, 2, 3 and 8, language.md section 1, compiler.md, the card; words: `ice.toml`, project, link, circle, `E0701`.
Options:

1. No `ice.toml` in the current folder or above it. A, recommended and built: `E0701`, "cannot read `ice.toml`" with the reason, exit code 1, and the help to go to a project or to name a file. B: wrong usage, exit code 2.
2. `ice check FILE`. The card asks for a single file, and reference.md section 8 does not list it. A, recommended and built: one file with any name, checked alone, also inside a project. A folder is `E0701`. Its path is shown as it was typed, with `/`. B: only names that end in `.icy`, and the path is made relative.
3. A link below `src/` that leads back to a folder around it. A, recommended and built: it is skipped without a message, and other links are followed. B: it is an error.

Works without it: everything that does not need `ice_driver`.
Status: waiting for the owner
