# Formatting style

What `ice fmt` produces. There are no settings. If this page does not answer something, it is a blocker, not a choice.

**Principle:** the formatter changes only spaces, line breaks, the comma after the last entry of a list, and the order of `use`. It never adds or removes parentheses or words.

## Spaces and lines

- 4 spaces for each level. No tabs, no spaces at the end of a line, `\n` as line break, one `\n` at the end of the file. An empty file stays empty.
- A line has at most 100 characters. Texts and comments are never broken, so they may be longer.
- One empty line between items. Between statements, fields, cases, arms, `use` lines and functions without a body, empty lines stay as written, but never more than one, and none directly after `{` or before `}`.
- One statement on each line. A `;` written by hand becomes a line break, except after the last expression of a block, where `;` is kept because it changes the meaning.
- One space around operators of two sides, after `,` and `:`, and before `{`. None around `.`, `..`, `..=` and `?`, after a prefix `-` or `~`, inside `( )` and `[ ]`, and before `,` and `:`. None between a name, `)`, `]` or `?` and a `(` or `[` that belongs to it, as in calls, indexes and type arguments.
- One space inside `{ }` on one line, and `{ }` if it is empty. The braces of a `use` have no spaces: `use std.compare.{Order, Ordering}`.

## Blocks

- A block stays on one line if it was on one line, holds at most one statement or expression and no comment, and fits. Otherwise `{` ends its line, the content is indented, and `}` stands alone.
- `else` and `otherwise` stand on the line of the `}` or expression before them.
- Fields, cases and match arms: on one line, separated by `, `, if they were on one line and fit. Otherwise one on each line without commas.

## Long lists and calls

- What is inside `( )`, `[ ]`, or the braces of a `use` stays on one line if it fits. Otherwise each entry gets its own line, indented one level, with a comma after each entry, and after the last one wherever the grammar allows it. Parentheses around one expression are not a list and are broken only at operators.
- A closure or list as the last argument stays on the line of the call if everything before it fits: `run(items, |x| {`.
- If a line is still too long, it is broken after an operator, the loosest first, and all operators of that level are broken. The next lines are indented one level.
- A chain of two or more calls that does not fit is broken before each `.name(`, indented one level.
- Between `)` and `->`, and between a result type and `!`, there is never a line break.

## Order and words

- `use` lines that follow each other without an empty line are sorted by bytes, and so are the names in their braces. Braces around one name are removed.
- Attributes stand on lines of their own before the item, in the order written.
- Number and text literals stay as written.

## Comments

- A comment on its own line keeps its place between the same two things and gets their indentation. One at the end of a line stays there, two spaces after the code.
- A comment inside a list or call makes that list use one line for each entry.
- `//` is followed by one space, unless the next character is `/` or the comment is empty.
