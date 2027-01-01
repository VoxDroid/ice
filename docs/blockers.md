# Blockers

Questions that only the owner can answer, and problems that three attempts did not solve. The format is in [hard-wall.md](implementation/hard-wall.md). Answered entries are removed in the commit that applies the answer.

## 1.7 `${...}` in a pattern, in the name of a test or after `extern`

Question: is `"a ${b}"` an error in a pattern, in the name of a `test` and after `extern`, or is it taken as the plain characters?
Searched: language.md sections 2.2, 7 and the rules for patterns, grammar.lark (`STRING`), reference.md (`E0106`), std.md; words: `${`, interpolation, literal, pattern, test.
Options: A, it is `E0106`, and `\${` gives the plain characters. B, the characters are taken as they are written.
Works without it: all of item 1.7, which is about texts in expressions. Until the answer, the parser takes all three without a message, and nothing uses them yet.
Status: waiting for the owner
