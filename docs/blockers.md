# Blockers

Questions that only the owner can answer, and problems that three attempts did not solve. The format is in [hard-wall.md](implementation/hard-wall.md). Answered entries are removed in the commit that applies the answer.

## 0.8 Two codes in task cards are only examples
Question: may the cards name codes that are not in the tables?
Searched: reference.md section 2, memory.md section 11, the cards of 0.8 and 9.7.
Options: A keep them as they are, and `check_docs.py` skips exactly these two places. B reword the cards.
Works without it: everything. The card of 0.8 writes an invented code to show what codes look like, and the card of 9.7 names the first number for lint codes. Neither is a real code yet, and both files are locked, so A is in place: `PLACEHOLDERS` in `tools/check_docs.py`.
Status: waiting for the owner, blocks nothing
