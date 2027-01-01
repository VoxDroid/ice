# Formatting style

What `ice fmt` produces. There are no settings. If this page does not answer something, it is a blocker, not a choice.

**Principle:** the formatter changes only spaces, line breaks, the comma after the last entry of a list, and the order of `use`. It never adds or removes parentheses or words.

## Spaces and lines

- 4 spaces for each level. No tabs, no spaces at the end of a line, `\n` as line break, one `\n` at the end of the file. An empty file stays empty.
- A line has at most 100 characters. Texts and comments are never broken, so they may be longer. A comment at the end of a line does not count.
- One empty line between items. If a comment stands between two items, empty lines stay where they were written, at most one at a place. If there is none, it is added before the comment. Between statements, fields, cases, arms, `use` lines, and between functions without a body and `type` lines in a `trait` or `impl`, empty lines stay as written, but never more than one, and none directly after `{` or before `}`. None between `}` and `else`, and between an attribute and what it belongs to, also around a comment there.
- One statement on each line. A `;` written by hand becomes a line break, except after the last expression of a block, where `;` is kept because it changes the meaning.
- One space around operators of two sides, after `,` and `:`, and before `{`. None around `.`, `..`, `..=` and `?`, after a prefix `-` or `~`, inside `( )` and `[ ]`, and before `,` and `:`. None between a name, `)`, `]` or `?` and a `(` or `[` that belongs to it, as in calls, indexes and type arguments.
- One space inside `{ }` on one line, and always `{ }` if it is empty, also if it stood on two lines. The braces of a `use` have no spaces: `use std.compare.{Order, Ordering}`.

## Blocks

- A block stays on one line if it was on one line, holds at most one statement or expression and no comment, and fits. Otherwise `{` ends its line, the content is indented, and `}` stands alone.
- The blocks of an `if` with `else` are all on one line, or all broken.
- `else` and `otherwise` stand on the line of the `}` or expression before them.
- Fields, cases and match arms: on one line, separated by `, `, if the braces and all of them were on one line, and fit. Otherwise one on each line without commas.
- What stands in the braces of a `trait`, an `impl` or an `extern` is always one on each line.

## Long lists and calls

- What is inside `( )`, `[ ]`, or the braces of a `use` stays on one line if it fits. Otherwise each entry gets its own line, indented one level, with a comma after each entry, and after the last one wherever the grammar allows it. If each entry has its own line, empty lines between entries stay as written, but never more than one. Parentheses around one expression are not a list and are broken only at operators.
- A closure with braces, or a list, as the last argument stays on the line of the call if everything before its content fits: `run(items, |x| {`. A closure without braces stays there only if all of it fits. If its body is a `match`, an `if` or another expression with a block, the rule for a closure with braces holds.
- An expression with operators that does not fit is broken after its operators, the loosest first, and all operators of that level are broken. The next lines are indented one level. Lists and calls inside are broken only if that is not enough. `..`, `..=` and the `|` of patterns count as operators here.
- Only the width of a line breaks operators, calls and chains. Line breaks in the content of a block or closure do not, if the line up to its `{` fits, and the line that starts with its `}` too: `}).join()`.
- If nothing else helps, a line is broken after `=`, `+=` and the like, or `=>`, and the next line is indented one level. This is done also if the next line is still too long, as with a long text.
- If a comment breaks a statement, the rest of the statement is indented one level. A closing bracket that starts a line has the indentation of the line in which it was opened. Only if the head of an `if`, `while`, `for` or `match` takes several lines, its `}` stands under the first of them, and the content is indented one level from there.
- A chain of two or more calls that does not fit is broken before each `.name(`, indented one level.
- Between `)` and `->`, and between a result type and `!`, there is never a line break.

## Order and words

- `use` lines that follow each other without an empty line are sorted by bytes, and so are the names in their braces. Braces around one name are removed. A comment on its own line ends such a group of lines. One at the end of a line moves with its line or name. Braces with a comment in them stay. Empty lines between names in braces are removed.
- Attributes stand on lines of their own before the item or field, in the order written. So a `struct` with an attribute on a field is never on one line.
- Number and text literals stay as written.

## Comments

- A comment on its own line keeps its place between the same two things and gets their indentation. One at the end of a line stays there, two spaces after the code.
- A comment inside a list or call makes that list use one line for each entry.
- If no space follows `//`, one is added, unless the next character is `/` or the comment is empty. More spaces stay. A tab in a comment becomes 4 spaces.
