# Phase 13: The final test, Suave in Ice

Source: [VoxDroid/Suave](https://github.com/VoxDroid/Suave), first studied at commit `8ba124f` (E33). It has 91,469 lines of Rust, so this phase is large. Split items into sub-items by module.

**Rules for the whole phase**

- **Never change, push to or delete anything in the Suave repository.** Read a fresh clone.
- **The computer belongs to someone.** Never run `--install` or `--uninstall`, never hide the real taskbar, and never end a running Suave on the owner's desktop. Use the tour, a virtual machine or Windows Sandbox. If only the owner's desktop exists, write the step in `docs/blockers.md`.
- Suave's rule 1 is also yours: Windows can always be had back. What is taken is written down first.
- Tour pictures can show private things: installed apps, wallpapers, names. Never commit or upload pictures of the real desktop. Use the made-up data that the tour has.
- `apps/suave/` is GPL-3.0-only. Copy nothing from it into the MIT parts (D30).
- Write good Ice, not translated Rust. The behaviour must match, not the code.
- Coverage is 100% from tests and tour together, measured with 9.6.

### 13.1
**Read** Suave's `docs/`, `README.md`, `CHANGELOG.md` and all of `src/`. **Files** `apps/suave/PLAN.md`, `apps/suave/LICENSE`. **Do** Pin the newest release's commit. Make a table with a row for each feature, setting, shortcut, command-line option, file format, module, test and Windows function, each with the item that covers it. **Test** A script lists every `#[test]`, setting name and Windows import, and fails if one is not in the table. **Traps** Features live in details: read the change log for behaviour that was fixed after complaints.

### 13.2
**Read** Suave's `src/{settings,prefs}.rs`, `docs/settings.md`. **Files** `apps/suave/{ice.toml,src/settings/}`. **Do** Project, icon, manifest, and reading and writing the same files. **Test** Files written by the original load here and the reverse, unknown and damaged entries, older versions. **Traps** Use a separate settings folder by default, so that the owner's settings stay untouched.

### 13.3
**Read** Suave's `src/base/` (about 14,000 lines, no Windows). **Files** `apps/suave/src/base/`. **Do** All modules with all tests. **Test** Run both versions on the same random input and compare. **Traps** Phrases, dates and repeating events have many small rules: take them from the tests, not from memory.

### 13.4
**Read** Suave's `src/{main,win,shell}.rs`, `docs/DESIGN.md` on the two windows and the guard. **Files** `apps/suave/src/{app,window,guard}/`. **Do** Window classes, message loop, state in `Lock` with `try_with`, scale changes, one copy at a time, the guard. **Test** Messages sent by the test, a killed main process, a second start. **Traps** Windows calls the window function again while it runs. A panic must still let the guard do its work.

### 13.5
**Read** Suave's `src/{gfx,sys,sheet}.rs`, `src/base/{damage,flat}.rs`. **Files** `apps/suave/src/draw/`. **Do** Direct2D, DirectWrite, compositor, the list of what to paint and comparing it with the last one. **Test** The tour round `exact`: parts equal the whole. Lost device. **Traps** The drawing thread never waits for a disk or another program.

### 13.6
**Read** Suave's `src/{glass,liquid,theme,motion}.rs`, `src/tour/shapes.rs`. **Files** `apps/suave/src/look/`. **Do** All shapes on all sides, both materials, themes from the wallpaper, springs. **Test** The rounds `shapes`, `islands`, `mixed`, `ends`, `upright`, `motion`. **Traps** Springs never overshoot, also after a long pause between two pictures.

### 13.7
**Read** Suave's `src/view/bar.rs`, `src/os/{battery,net,sound,vitals,gauges}.rs`. **Files** `apps/suave/src/{bar,os}/`. **Do** The bar and its sources of information. **Test** Made-up sources, the rounds `panels`, `sky`, `vitals`, `power`. **Traps** Ask rarely, and only while something is visible: see Suave's `docs/performance.md`.

### 13.8
**Read** Suave's `src/os/{keys,apps}.rs`, `src/base/{find,phrase,shortcuts,sum}.rs`, `docs/shortcuts.md`. **Files** `apps/suave/src/{keys,search}/`. **Do** Hooks, every shortcut, search with sums and units. **Test** The rounds `keys`, `hands`, `sheet`. **Traps** A keyboard hook that is slow is removed by Windows without a word. Hand the key on and work elsewhere. Never log keys.

### 13.9
**Read** Suave's `src/shell/dock.rs`, `src/os/{taskbar,tray,window,jump}.rs`. **Files** `apps/suave/src/{dock,windows,tray}/`. **Do** The dock, window list, switcher and notification area. **Test** The rounds `dock`, `whole`. Windows that hang or disappear while being asked. **Traps** Another program's window may never answer: always use a time limit.

### 13.10
**Read** Suave's `src/{desk,tiles}.rs`, `src/tile/`, `src/shell/overview.rs`. **Files** `apps/suave/src/desktops/`. **Do** Desktops, overview, tiling. **Test** The rounds `overview`, `together`, and layouts as pure functions. **Traps** Parts of this use interfaces that Windows does not document and that change between versions. Check first, and switch the feature off politely if they are missing.

### 13.11
**Read** Suave's `src/os/{toast,power,light,night}.rs`, `src/view/quick.rs`. **Files** `apps/suave/src/{quick,notices}/`. **Do** Quick settings, notifications, radios. **Test** The rounds `pages`, `whole`. **Traps** Asking for permission belongs to the user. Tests never switch real radios off.

### 13.12
**Read** Suave's `src/{ear,beads}.rs`, `src/os/media.rs`, `src/base/{music,field}.rs`. **Files** `apps/suave/src/music/`. **Do** Media control, sound capture, all eight visualizers. **Test** The rounds `music`, `hum`, with made-up sound. **Traps** Listen only while a visualizer is visible. Sound is never stored.

### 13.13
**Read** Suave's `src/{agenda,planner,whole}.rs`, `src/view/`, `src/base/{ical,recur,weather}.rs`, `PRIVACY.md`. **Files** `apps/suave/src/panels/`. **Do** Every remaining row of `PLAN.md` that is a panel. **Test** The rounds `home`, `settings`, `update`. **Traps** Keep every promise of `PRIVACY.md`: nothing goes to the network unless the user turned it on.

### 13.14
**Read** Suave's `src/setup.rs`, `src/os/update.rs`, `install.ps1`, `docs/install.md`. **Files** `apps/suave/src/setup/`. **Do** Install, uninstall, recovery, taking over from another version, updates. **Test** In a virtual machine: stop the process at every step and check that Windows can be used. **Traps** Updates check their hash before anything is replaced. See the rules at the top.

### 13.15
**Read** Suave's `src/tour.rs`, `src/tour/`. **Files** `apps/suave/src/tour/`, `apps/suave/tools/compare.icy`. **Do** All rounds, and a tool that compares pictures from both programs made with the same made-up data. **Test** Each difference is under the limit or explained in `PLAN.md`. **Traps** Make both sets on the same computer, scale and theme.

### 13.16
**Read** evidence.md E34, quality.md section 3. **Files** `apps/suave/PERFORMANCE.md`. **Do** Measure both programs in one session: size, memory at rest and in use, processor when idle and with music, time for each picture. Write down the method. **Test** The goal is to be no worse on every line. Study each loss. **Traps** The numbers in E34 come from several versions, so measure the original again.

### 13.17
**Read** the notes from 13.1 to 13.16. **Files** `docs/suave-lessons.md`, Ice itself. **Do** For every place where Ice was in the way: a bug fix, a library addition, or a decision that explains why not. Release them as 1.x. **Test** Each fix has a test in Ice that does not need Suave. **Traps** `docs/stability.md` applies now.

### 13.18
**Read** acceptance.md. **Files** `docs/reviews/13.18.toml`. **Do** The auditor goes through `PLAN.md` row by row. **Test** All tour rounds pass, all gates pass, and it runs for 8 hours in a virtual machine without growing memory. **Traps** Trying it as the daily shell is the owner's choice and not part of this item.
