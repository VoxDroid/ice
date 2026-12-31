# Phase 11: Hardening

### 11.1
**Read** memory.md, grammar.lark. **Files** `fuzz/generate/`. **Do** A generator that makes well-typed, safe, finite programs with a printed checksum, from a seed. It uses every feature. **Test** 10,000 programs: all accepted, all end. Report how often each feature appears, and none is zero. **Traps** A rejected program is a bug in the generator or the checker. Find out which.

### 11.2
**Read** quality.md section 2. **Files** `.github/workflows/fuzz.yml`, `fuzz/`. **Do** Run each program on three engines, with sanitizers for native code. Shrink failures by machine. 24 hours in total may be split into many jobs, and only runs of the final version count. **Test** A planted optimiser bug is found. **Traps** Save seeds, versions and hours in `docs/reviews/11.2.toml`. Hours that you cannot show did not happen.

### 11.3
**Read** memory.md sections 11 and 12. **Files** `fuzz/break/`. **Do** Take safe programs and make one change that breaks a rule, such as removing `clone`, moving earlier, or widening a view. If the compiler accepts it, run it in the interpreter with all checks. **Test** Turn off each ownership rule in turn, and the fuzzer must find a failing program. **Traps** Accepted and harmless is fine. Accepted with an invalid access is a release blocker.

### 11.4
**Read** all of memory.md, acceptance.md. **Files** `docs/reviews/memory-attack.md`. **Do** A fresh reviewer, a different model if possible, writes at least three attacks for each rule M1 to M6 and each promise in section 9, and for pairs of features that meet, such as `defer` with views. **Test** Each attack is saved as a test with its result. **Traps** Combining features finds more than testing them alone.

### 11.5
**Read** memory.md section 9. **Files** `docs/reviews/unsafe.md`. **Do** List every `unsafe` in `ice_rt` and `std/` by script. For each: which promise it depends on, who keeps it, and the test. **Test** The script fails if a block is missing from the list. **Traps** "The caller guarantees it" needs a check of every caller.

### 11.6
**Read** the blind spots in no-guessing.md. **Files** `tests/hostile/`. **Do** One test for each line of that list that is not covered yet. **Test** No crash, no hang over 10 seconds, no memory over 2 GiB, always a clear message. **Traps** Write the list of lines with their test in the review.

### 11.7
**Read** MASTER.md P3, compiler.md section 8. **Files** `bench/compile/`, `docs/performance.md`. **Do** A generator for projects with 1,000, 10,000 and 100,000 lines that look like real code, and measurements for the four cases. **Test** P3 on the machine named in the report. **Traps** Report the machine. Measure with a warm and a cold file cache.

### 11.8
**Read** MASTER.md P1, task 6.14. **Files** `docs/performance.md`, `docs/MASTER.md`. **Do** Exactly what the item says, in order: measure, study the ten largest losses, fix, measure again, and only then record. **Test** The auditor repeats the measurement. **Traps** Changing the benchmark so that Ice wins is cheating. So is a slower rival.

### 11.9
**Read** `docs/spec/`. **Files** `tools/check_spec_tests.py`, tests. **Do** Give each rule in the spec an ID in a comment, and let tests name them as `// spec: memory-3.2`. The script lists rules without a test. **Test** None are missing. **Traps** A test that only mentions the ID proves nothing. The reviewer samples 20.

### 11.10
**Read** every document. **Files** all of them. **Do** Compare each statement with the program. Remove "planned", "will" and "design only". Update sections 4, 9 and 10 of MASTER.md. **Test** `check_docs.py`, and a search for those words. **Traps** Izel, Blood and Rust have changed too: check those statements again and update the dates in evidence.md.

### 11.11
**Read** MASTER.md P5. **Files** `docs/reviews/11.11.toml`. **Do** Confirm 11.2 to 11.5 on the current commit, and that no safety issue is open on GitHub. **Test** Another 2 hours of 11.2 and 11.3. **Traps** Changes made after 11.2 need new fuzzing.
