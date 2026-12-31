# Phase 9: Release

### 9.1
**Read** reference.md section 7, the GitHub Actions docs on release permissions. **Files** `.github/workflows/release.yml`. **Do** On a `v*` tag: run all gates, build the four targets, pack `ice`, `std/`, the runtime, licences and the guide, write `SHA256SUMS`, and make a release. `contents: write` only for the last job. **Test** Run it by hand without publishing. **Traps** Pin actions to a full commit hash. Never put text from a pull request into a shell command.

### 9.2
**Read** the archive layout from 9.1. **Files** `install.sh`, `install.ps1`, `docs/guide/01-*.md`. **Do** Find the system, download, check the sum, unpack into `~/.ice/bin`, say how to change `PATH`. An uninstall section. **Test** In CI on three systems: fresh, upgrade, wrong sum, no network, unsupported system. **Traps** Put everything in a function that is called on the last line, so half a download runs nothing. No administrator rights.

### 9.3
**Read** the Reproducible Builds documentation on paths and dates. **Files** `release.yml`, `tools/check_reproducible.py`. **Do** Build twice in different folders and compare. **Test** Equal hashes on Linux. **Traps** Folder names, dates, file order in archives, and the owner of files.

### 9.4
**Read** each dependency's licence file. **Files** `THIRD_PARTY.md`, `tools/check_licences.py`. **Do** Make the list from `cargo metadata`, plus Unicode data and test suites. Fail on a licence that is not on an allow-list of permissive ones. **Test** A planted unknown licence fails. **Traps** `clang` is not shipped, so it is not listed.

### 9.5
**Read** the spec, reference.md. **Files** `docs/stability.md`. **Do** What stays the same in 1.x (the language, `std`, `ice.toml`, exit codes, JSON fields, error codes) and what may change (layouts, symbol names, Core IR, message texts, speed). When a safety fix may break code. **Test** A reviewer finds an unanswered question or reports none. **Traps** Promise little.

### 9.6
**Read** 9.1 and 9.2. **Files** `CHANGELOG.md`, `Cargo.toml`. **Do** Set the version, tag `v1.0.0-rc.1`, publish as a pre-release, install it in CI on each system, run every example. **Test** As described. **Traps** Never move a published tag. A problem means `rc.2`.

### 9.7
**Read** `docs/performance.md`, the current README. **Files** `README.md`, `CHANGELOG.md`. **Do** What the item lists. **Test** A reviewer follows it on a clean system. Every number links to the report. **Traps** The word "fastest" only with a report that proves that exact sentence.

### 9.8
**Read** acceptance.md. **Files** `docs/reviews/9.8.toml`. **Do** All gates on the exact commit that will be tagged, on three systems. **Test** CI links in the review. **Traps** Any later change means doing this again.

### 9.9
**Read** acceptance.md, "Phase audit". **Files** `docs/reviews/9.9.toml`. **Do** Commit the version change, tag `v1.0.0`, wait for the release, install from the public files on three systems, and run every example. Check that no box is open and no minor finding remains. Tick the box in a commit after the tag. **Test** As described. **Traps** The tag comes before the tick, because the box says that it was published.
