# Blockers

Questions that only the owner can answer, and problems that three attempts did not solve. The format is in [hard-wall.md](implementation/hard-wall.md). Answered entries are removed in the commit that applies the answer.

## 1.9 Two more points about long lines in `ice fmt`

Question: which answer is right for each of the two points below?
Searched: all of style.md; words: closure, fits, `=`, helps, 100.
Options:

1. A value that is too long in every place, such as a long text after `let text =`. A, recommended and built: the line is broken after `=` whenever the value then starts further left. B: only if the line then fits.
2. A closure without braces as the last argument, as in `filter(goods, |p| p.stock > 0 and p.price < limit)`, if the line is too long. A, recommended: the whole closure must fit in the line of the call. Otherwise the list is broken, and the closure gets its own line. Only a closure with braces stays on the line of its call. B, built: the closure stays on the line of the call, and its content is broken at an operator.

Works without it: all other layout.
Status: waiting for the owner
