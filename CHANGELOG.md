# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.2.1] - More is told about what a program does to the machine and the stock

**Checks:** tool changes with the spindle on, cuts below the stock and lines that were not understood are no longer passed over; some exit codes change.

**New:** `--safe-z` and `--max-z`, and more of the limits in the window.

### Added

- **`check` tells what the program leaves unsaid (changes what it gives):** a move before `G20`/`G21` or `G90`/`G91`, a rapid sideways at the height of the surface and `M6` in a program read as GRBL are warnings (exit code 3); a call of a subprogram (`M98`) is an alert, as its moves are not checked.
- `--safe-z` and `--max-z`; the window takes the plunge feed, the end height, the safe height, the highest Z and whether the program must be closed.
- With `--ignore`, `check` says how many notices it left out, in the text and in the JSON report.

### Fixed

- **`steps` and `removal` refuse the limits they do not look at (changes what they accept):** they were read and ignored.
- The estimated time takes no feed above the top speed of the machine, stops the waits at `M2` or `M30`, and in Marlin `S` rules over `P` in a wait.
- The window takes a carriage return alone as the end of a line, as the reader does, dims the findings of older settings and lists at most 500, counting the rest.
- A change of documents only runs the tests that read them.
- The test of the JSON removal report expects the figure of the cuts below the stock at its end.

- **`steps` and `removal` say what the reader did not understand (fix):** they end with code 1 when a line could not be read, instead of listing or carving an incomplete program as if it were whole.
- **`removal` refuses a cell too big for the tool (fix):** with cells wider than half the diameter a thin cutter carved nothing and the job passed.
- The README no longer offers macOS programs, which are not built.
- **A tool change with the spindle on, or with the tool in the material, is an alert (changes what `check` gives):** `M6` passed with no word said.
- **`removal` tells of a cut below the bottom of the stock (changes what it gives):** the height was stopped at the bottom, and a cutter going into the table ended with code 0. It is exit code 1 now; `--through MM` allows a cut through the board.
- **`clamps --save` no longer takes the clamps away with an empty file (fix):** it needs `--clear`.
- **`check --json --to-server` prints JSON only (fix):** the line about the copy kept on the server goes to the error output.
- The window gives the same exit code 3 as the command line for warnings, and its status bar names a wrong setting instead of only saying that something changed.
- `build.bat` ends with an error when the build fails or Rust is not installed.

### Changed

- The workflows build against EH3D-CORE-LIBS 0.2.6, whose reader also tells of another work origin.

## [0.2.0] - Another work origin is no longer clean

### Fixed

- **A program that selects another work origin is no longer clean (changes what `check` and `removal` give):** `G55` to `G59` passed with no word said, although the machine moves from another point. They are now a warning (exit code 3), and an alert (exit code 1) with `--table`, a clamp or the stock of `removal`, which says it on the error output. `G92.1` and `G92.2` are warnings.
- **A cut with the spindle at speed 0 is no longer clean (changes what `check` gives):** only the `M3` or `M4` was looked at, never the speed. Cutting with `S0` written is an alert (exit code 1), and cutting with `M3` or `M4` before any `S` is a warning (exit code 3; 1 with `--strict`), as GRBL leaves the spindle stopped then.

### Changed

- **The shared libraries are pinned again:** the workflows build against EH3D-COMMON v0.5.6 and EH3D-CORE-LIBS v0.2.4, and the check of the third-party notices uses the tool of EH3D-COMMON v0.5.6.

### Added

- **Drilling cycles, when asked:** `--cycles` (a setting in the window) follows `G81`, `G82` and `G83` as the moves they stand for, so a hole that is too deep or passes over a clamp is found. Off by default, as GRBL has no such cycles. With the PlanetCNC dialect they are always followed, on the command line and in the window, with nothing to say or tick.
- **Cutter compensation, with a table of cutters:** `--cutter D,DIAMETER` follows `G41` and `G42` as the path of the centre of the cutter. A compensation that cannot be followed is an alert, and `steps` and `removal` stop with exit code 1.
- **Tool length offset, with a table of lengths:** `--tool-length H,MM` checks `G43` and `G44`, the tool that is loaded, moves in Z after a tool change with no offset and cuts deeper than the tool is long.

## [0.1.9] - Stricter reading of .eh3d project files

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

### Security

- **`.eh3d` project files are read more strictly:** this version is built with EH3D-COMMON 0.5.3, so the checks of a project file and the reading of it always apply to the same content. Update to this version.

### Changed

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS.

## [0.1.8] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS.

- The workflows build against the newest released versions of the sibling libraries of the suite.

### Fixed

- **`gui` with a surplus argument or an unknown option is a wrong use (fix, changes behaviour):** it ended with 1; it now says which one it is and ends with 2.
- **`--help` and `-h` after a command show the help and end with 0 (fix).** They were refused as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Japanese says "スピンドル" for the spindle and "機械" for the machine; Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.
- **One word for one thing, as the glossary of translations of the suite says:** a warning is aviso in Spanish.
- **The tests also run as the 32-bit Windows release is built** (CI job `release-32bit`): the release profile with the overflow checks on, for `i686-pc-windows-msvc`, so that an integer that overflows or a size that does not fit in 32 bits fails the build.

## [0.1.7] - Tool diameter in the window and collision report of material removal

### Added

- **The window takes the diameter of the cutter** (a setting of the limits, 0 by default, 0 to 1000 mm, in the eight languages) and draws around each clamp the zone the axis of the tool must stay out of (requirement `CDBG-038`).
- **The clamps of a project in the window:** a `.eh3d` project opened or dropped on the window adds the clamps it keeps to the ones typed, once each, and the open program is checked again.
- **The removal tests the clamps:** `removal` checks the clamps of `--clamp` and `--project` with its own cutter (or `--tool-diameter`), lists every move that hits one and ends with exit code 1 (requirement `CDBG-040`).
- **The report of a removal:** `removal --json` prints the moves, the material removed, the comparison with the part and the collisions as one JSON object.

### Changed

- A move that hits several clamps is reported once for each of them, at most 8, and not only for the first one (requirement `CDBG-039`).

### Fixed

- `removal` no longer ignores `--clamp`, `--project`, `--json`, `--strict` and `--to-server`.

## [0.1.6] - Current shared libraries and checksum list

- The workflows build against EH3D-COMMON v0.5.0 and EH3D-CORE-LIBS v0.2.0, which bring the new limits of the shared readers.
- Releases carry a `SHA256SUMS` file with the SHA-256 of every file; the README files say so.

### Fixed

- The documentation matches the code and the releases: releases are published and list their files in `eh3d-release.json`, the window is built by the release workflow, and the settings file of `--config` is named in the Configuration section.

## [0.1.5] - Cutter diameter in the clamp check and a threat model

### Added

- **A threat model** (`docs/THREAT_MODEL.md`, linked from the README files in the eight languages and listed in the Repository Structure): what the program protects (the honesty of its report, since it only reads), what it does not trust, the entry points (the program with its size limit, a program with nothing to check, the checks, the clamps, the removal of material, the window and the picture mode, the project and the link to the server), the controls that stand and what stays open, among it that a report with no findings is not a safe program and that nothing was compared with a real machine.

- **The diameter of the cutter widens the clamps (`--tool-diameter MM`, 0 by default):** a clamp is widened by the radius of the cutter on every side before a move is tested against it, so a cutter that grazes a clamp beside its axis is an alert; with 0 only the axis of the tool is tested, as before (requirement `CDBG-037`, `checks::widened`, `Limits::tool_diameter_mm`). The corners are widened too, so a pass slightly beyond the radius at a corner may be reported. With 4 tests (a graze found only with the diameter given, a clamp cleared at its height and a far one, the widening and a bad diameter, and the command line with its bad values). The window does not take it yet; no cutter was run against a real clamp.

### Changed

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

- **A clone of a sibling repository is tried again, three times, when the network fails:** the steps of the workflows that clone or fetch a sibling (or the tool of the third-party notices) wait a few seconds and try again before they fail, so that a runner that is slow to reach GitHub does not turn the run red.

- **The Rust job says when the tests leave folders in the temporary folder:** a last step on Linux counts the folders named `eh3d*` or `p3dp_cli_*` that remain and writes a warning; it never fails the job.

- **A `release-checked` profile:** the release build with the checks of overflow on (`cargo test --profile release-checked`), so that an integer that overflows is a panic and not a wrap; the profile of the shipped release is unchanged.

- **`build-test.sh` and `build-test.bat`:** a build that is checked and not kept (`cargo build --release --locked` and `cargo test --no-run --locked`); they never change the version, the manifest or the CHANGELOG.

- **The shared checkers carry the e-mail of the author in their header** (`tools/status_lights.py` and `tools/universal_readme_check.py`), as the other tools do; the body of both is unchanged.

- The README now starts with the name and e-mail of the author.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The zoom and pan, the list of files and the languages of the window come from the shared kit:** `browse` and `viewport` are `eh3d-gui-kit` of EH3D-COMMON and the languages of the window are `eh3d_i18n::Lang`; the copies are removed and their 16 tests run in the kit. The picture mode keeps its own file because its default size (1280 by 780) is not the one of the kit. Nothing changes for the person who uses the program.

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS.

- The third-party notices list every dependency of this version again.

- The Interfaces section of the README files lists the `server` and `gui --shot` commands and the options `--project`, `--config`, `--to-server` and those of `removal`, and the README files say that nothing goes over the network unless the server mode is asked for.

- The Repository Structure (text tree and picture) lists the server module, the third-party notices and every test file, and the README files link the third-party notices.

## [0.1.4] - The removal of material is a command that compares with a flat part, and the clamps of a job are kept in a project

- **The exit codes follow the one convention of the suite (changes exit codes):** a wrong option or command now ends with 2, it was 64; a check with only warnings (a program with no move is one) and a removal that leaves material above the part now end with 3, the code of a result that was reached with warnings, it was 2; an alert, a failure of the work and `--strict` keep 1. A script that tests for 2 or 64 must be changed. The help, the README files in the eight languages and the tests say and check the new codes. Checked with the tests of the command line only.

- **A command for the removal of material, and the clamps kept in a project:** `eh3d-camdebug removal FILE.nc --stock X0,Y0,WIDTH,DEPTH,TOP,BOTTOM --tool DIAMETER` carves the block with the program (`--shape flat|ball|vee:ANGLE`, `--cell`, `--rapids`) and prints the moves, the volume removed and the lowest point; with `--part-z Z` (a flat part) it tells what is left to cut and what was cut too deep, and ends with 1 when something was cut below the part and with 2 when material is left above it (`src/job.rs`, requirement `CDBG-036`). `eh3d-camdebug clamps PROJECT.eh3d [--save FILE.txt]` lists the clamps a `.eh3d` project keeps for the job, or keeps those of a text file in the branch `camdebug/` of the project (`src/eh3dfile.rs`), and `--project PROJECT.eh3d` of `check`, `steps` and `removal` adds them to the ones of `--clamp` (`CDBG-030`); the text is checked when it is kept and when it is read back, only the branch of this program changes, and a project with no clamps says so. The window and a 3D view are not here, the job of the suite has no place for its own clamps, and nothing was compared with a real cut. With 10 tests in `tests/removal_job.rs`; `eh3d-project` of EH3D-COMMON is a new path dependency.

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS; the older pinned versions no longer had every crate the code needs.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.1.3] - The removal of material as a heightfield compared with a part

- **The removal of material is worked out as a heightfield and compared with a part (new, not in the window yet):** `src/removal.rs` holds a block of material as a grid of cells with the height left in each one, carves it with every cutting move of a program (not a rapid and with the spindle on; `include_rapids` carves the rapids and the moves with the spindle off too, which is what a head that crosses the material would do) in the flat, ball or V shape of the cutter, and compares it with a part of the same grid: the volume that is left to cut, the volume that was cut too deep, the deepest cut and the cells of each. It is a model of two dimensions and a half (no undercut, no shank). The work is bounded: a grid of more than 2 000 000 cells, a path of more than 5 000 000 points and more than 400 000 000 visits of cells are refused with a message and leave the block as it was; a point that is not a number, a cutter with a bad diameter or angle, a stock with nonsense numbers and a comparison on another grid are refused. Requirement `CDBG-035` (partial: no window and no command use it, and it has not been compared with a real cut). With 12 tests in the module (a slot with the volume worked out by hand, a V-bit and a ball end, rapids and a spindle that is off, the bottom of the stock, a whole circle by an arc, the comparison with a part in the three cases, limits and refusals). Checked with `cargo clippy --all-targets -D warnings`, these tests and the tests of the register and of the README; the whole suite was not run, so the count of the README (12 more tests than before) is the sum of the new ones and not a recount.

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).

## [0.1.2] - Files with a byte order mark and absurd options are handled safely

- **A program with no move is not a pass (fix, changes exit codes):** an empty program, or one with nothing but spindle and tool words, said `no findings` and ended with 0 although there was nothing to check. It now has a warning that says the check is inconclusive and ends with 2 (1 with `--strict`), in the text, in `--json` and in the window. New setting `inconclusive_exit_zero` (no) of the file of `--config` gives the exit code 0 back.
- **1 more test** of the Rust code, for the above.
- **Limits that can only be a mistake are refused (fix, changes exit codes):** `--max-bytes` with a negative or fractional number was cut to a whole number in silence, and `--max-feed` or a `--table` of 0 or less flagged every move. They now end with 64 and name the option.
- **A settings file saved with a byte order mark keeps its first key:** `--config` with the mark lost a `server_address` on the first line in silence, so the server mode stayed off.
- **2 more tests** of the Rust code, for the above.

- **The window tells the findings in its language:** every finding of the checks, the notices of the reader of G-code included, is shown in the window in the eight languages of the suite, with the same line and the same numbers. The command line, the exit codes and the report keep the English text, which other programs read.
- **3 more tests** of the Rust code, for the above.

## [0.1.1] - Printer programs are read as Marlin when no dialect is chosen

- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

- **A program for a 3D printer is read as Marlin when no dialect is chosen, and it is said (changes what a run without `--dialect` gives):** only a program that is surely for a printer is taken as one (a temperature code `M104`, `M109`, `M140` or `M190` with its value, a move with an extruder word `E`, and no `M3`, `M4` or `M6`); in doubt it is read as GRBL, with the advice that names the Marlin dialect. `--dialect grbl` and a dialect chosen in the window always rule. `check` says it in its first line in the eight languages, `steps` and `--json` say it on the error output (the JSON report carries `read_as`), and the window shows it above the findings; its dialect list starts at "Automatic". Not tried with real printer files.
- **Accents in a comment are no longer a warning with GRBL:** the program is built against a later commit of the G-code reader of EH3D-CORE-LIBS (not yet a tag), which tells only what GRBL obeys in a comment (`!`, `~`, `?` and the control characters). 3 new tests.

## [0.1.0] - A program that ends with the spindle or the laser on is no longer clean

- **Built against the tag v0.1.4 of EH3D-CORE-LIBS** (it was v0.1.1), also for the binaries of a release (they took its main branch): its G-code reader no longer calls clean what a controller would run differently, and `check` and the window show it with the code: a character that GRBL obeys at once inside a comment (`realtime-character`, a warning), `G93`/`G95` (`feed-mode-unsupported`), a word written twice or two codes of one group (`word-repeated`), a `$` command that is not a question, text after `M2`/`M30`, an unknown code with axis words and, with GRBL, spaces inside a number counted as the controller counts them.
- **A program for a printer read as GRBL says which dialect to choose:** when it has an extruder word `E` or a temperature code, the first finding about it names `--dialect marlin` and the dialect list of the window. The default dialect is still GRBL and the exit code does not change. 2 new tests. Host-tested only.
- **A spindle or a laser left on is told:** a program that ends with it on and no `M5`, `M2` or `M30` was reported as having nothing wrong; it is a warning for a spindle and an alert with `--laser`. With `--laser`, a wait (`G4`) or a pause (`M0`, `M1`) at constant power (`M3`) is an alert. Host-tested only.

## [0.0.9] - Warns of large arcs that leave the table, and more tests

- Fix the check of the table for arcs (safety): a large arc that leaves the table by less than the distance between the points sampled along it (up to about 0.1 mm on a radius of 100 mm) was not reported; the farthest points of its circle are now checked too.
- **Behaviour tests at the exact edge:** `tests/behaviour.rs` adds 67 deterministic tests without changing the behaviour, on traces built by hand so that every expected number is worked out: each rule of the checks on both sides of its limit (rapid moves into the material, cuts with the spindle off, feeds and plunges, lowest Z, the table with its tolerance, arcs that bulge out of the table, clamps and their exact height, the end of the program), the escaped text and the exact shape of the JSON report, the length of arcs and helices, the times of the steps, the zoom of the drawing, the base64 and the request of the server link, the arguments of the window and the eight languages.
- **A picture of the window in the README:** the window with the example program, written by the picture mode (`--shot`) of the published program, with its caption in the eight languages.
- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`CDBG-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.8] - Send reports to the EH3D server and a server status command

- **A server mode over the client of the suite:** `--config FILE` reads the keys `server_address`, `server_token`, `server_machine`, `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default), `server_mdns` (`off` by default) and `server_max_answer_mib` (1 to 256, 8 by default) with `eh3d-serverclient` of EH3D-COMMON and leaves the other lines of the file alone; a value out of its range or a space in the address is a wrong use (64) that says its line; the mode is off until `server_address` is set and the local work never depends on it.
- **`eh3d-camdebug server status`:** shows the link (the token as `***`) and what the server answers at `/health`, with the refusals and the failures of the network told by their code in the language of the system (taken from `LC_ALL`, `LC_MESSAGES` or `LANG`).
- **`check --to-server` keeps the report on the server:** the JSON report of the check is kept on the EH3D server as the artifact `PROGRAM.report.json`, with the program, the dialect and the number of alerts and warnings as its parameters, whether the text or `--json` is printed; the exit code of the check does not change, the option is a wrong use (64) before any work when `--config` has no `server_address` or `server_token`, and a refusal of the server is told after the report was printed.
- **`steps --to-server` keeps the list of moves:** the lines of `steps` are kept as the artifact `PROGRAM.steps.txt` (plain text) with the number of moves as a parameter.
- **The artifact says what it is and how it was made:** its media type is JSON for the report and plain text for the moves, and its parameters carry the command, the program, the dialect and the counts.
- **The CI takes `EH3D-COMMON` at `v0.2.5`:** the sibling that is checked out is the release that has the client of the server, and the manifest lists `EH3D-COMMON` in `depends_on`.

## [0.0.7] - Checks of plunge feed and end height, numbers of the program and JSON output

- **A limit for the feed of a plunge:** `--max-plunge MM_MIN` warns, with its line, depth and feed, of a plunge (a cutting move that goes down at least as far as it goes along in the plane, so a ramp at less than 45 degrees is not one) whose feed is above the limit; a plunge with no feed is left to the check of the missing feed, and nothing is checked unless the option is given.
- **Two checks of how the program ends:** `--end-z Z` warns, on the last move, when the program ends with the tool below Z (still in the material, or too near to it) and `--require-end` warns when a program that moves does not end with `M2` or `M30`; both are off unless asked for and `--strict` makes them alerts like any other warning.
- **`check` prints a summary of the program:** the extent of everything that moved (X, Y and Z), how many rapid moves, straight cuts and arcs there are, the tools the program selects (once each, in order) and the range of the feeds of its cutting moves.
- **`check --json` prints the result as one JSON object:** the moves by kind, the lengths, the times (cutting, rapid, the waits of `G4` apart), the extent, the tools, the range of the feeds, whether the program ended and every finding with its line, its level and its message (the text is escaped; a number that is not finite is `null`); the exit code is the one of the text, and `steps --json` is a wrong use. The window does not take the new limits yet.
- **The CI and the release build take the shared libraries at their newest releases:** the pins of the sibling repositories in the workflows are raised to the releases the program now needs, so that the build and the binaries of a release use them.

## [0.0.6] - Simulation of the machine against the debugger and the maturity said in the README

- **The README says the maturity of the manifest:** the badge and the Maturity row of the eight READMEs read functional, as the manifest does, and the check of the status lights now fails when they differ.
- **Simulation of the machine against the debugger:** add `tests/machine_twin.rs`, a twin of the machine that reads the program on its own (it does not use the reader of the suite), moves with an acceleration, and notes what it hits: a rapid move into the material, a point off the table, a Z below the lowest and a cut with the spindle off. Programs from a seeded generator (some of them wrong) are run on it and the debugger must report the same lines and the same kinds of mistake, and the time it gives must be the time the twin takes to move; four mistakes and their repair show that the program put right is clean. Three tests cover them. Nothing has run on a real machine.

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.

## [0.0.5] - The window that plays a toolpath move by move, the shared reader versions and the Windows icon

- **Ready-made programs for every system:** the `Release binaries` workflow, started by hand by the owner from main, builds the window version for Windows (64 and 32 bits), Linux and macOS (Apple silicon and Intel), packs each with the licence, the README, the icon and the examples, writes the SHA-256 of every package, `SHA256SUMS` and a build manifest, attests their provenance, checks the result as a stranger would and, only when the dry run is switched off and the owner approves, prepares a draft release; the README has a Downloads section that tells how the signed packages are checked.
- **The dependencies on the shared readers name the version that has what is used:** the G-code crate (and for ISOCAM the Excellon one) is required from 0.0.7, the version that brought the way of writing a number, the header of a program and the units given by the caller.
- **A window:** built with `--features gui`, `eh3d-camdebug` with no arguments (or with one program, or `gui [FILE]`) opens a window in the look of the other programs of the suite (amber on charcoal, the icon of the program). A G-code program is opened from the list of files of the window or dropped on it and checked at once with the same functions as the command line; its path is drawn from above (the moves made are bright, the ones to come are dim, the table and the clamps are drawn, the alerts and warnings are marked where the move ends) with zoom (wheel) and pan (drag); the moves are gone through one by one, with buttons, a slider, a table of all the moves (line, kind, length, time) or by playing them at a speed; a click on a finding or on a line of the table goes to that move; and the acceleration, the speeds, the dialect, the laser mode, the strict mode, the table, the surface, the lowest Z, the highest feed, the clamps and the notices left out can be edited. The command line works as before, and a build without the feature is only a command line.
- **The window speaks the eight languages:** English, Spanish, German, French, Italian, Japanese, Chinese and Portuguese of Portugal, chosen from the system and changeable in the window.
- **The logic of the window needs no screen:** `window` (program, settings, analysis, pieces of the path, steps, playing, status), `viewport` (zoom and pan), `browse` (the list of files) and `lang` (the words) are plain code with their own tests; `gui` only draws them. `checks::point_at` is public for the drawing of the arcs.
- **The Rust version needed is 1.88,** the one the window needs.
- **The exit codes follow the convention of the suite:** 0 when there is nothing to say, 1 for an alert or a failure (a file that cannot be read, a limit), 2 when there are only warnings and 64 for a wrong option or command; `--strict` turns the warnings into 1.
- **A missing feed is told once for each move:** the check no longer repeats what the reader says, and `--ignore feed-missing` silences it.
- **The laser mode is read:** `--laser` reads `M3` or `M4` with `S0` as the laser being off, so a cut with the laser off is told.
- **The application icon and the logos of the program:** `images/brand/` holds the icon (SVG, PNG sizes, `.ico` and `.icns`), the horizontal and vertical logos in a light and a dark version and the social preview image.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **Unknown commands first:** an unknown command is refused before the file is read.
- **Limited reading:** the program is refused by its size before it is read into memory, with the message in the eight languages.
- **Waits are counted:** the dwells of `G4` are added apart from the moves in the time report, so a program with a wait at every hole no longer understates its time.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.
- **More tests:** the times of the moves and how they are written, the machine that is refused, the length of arcs and helices, and the findings that become alerts.
- **A picture mode for the window:** `--shot FILE.png` (built with `--features gui`) opens the window at the size of `--size WxH` (320 to 8192, 1280x780 by default), with `--theme forge|dark|light`, `--lang CODE` and the files of `--open FILE`, waits `--wait N` frames (0 to 3600, 6 by default), saves what it drew as a PNG file and closes by itself. An existing file is never replaced unless `--replace` is given, the window keeps no settings in this mode, the exit code is 0 when the file was written, 1 when it was not (also when the picture does not come back within 600 frames) and 2 for wrong arguments, and a build without the window says so. The arguments are read by plain code with its tests.

## [0.0.4] - CI hardening and shared validator

- **Faster, bounded CI:** the Cargo build is cached, a run that a newer push supersedes is cancelled, every job has a time limit, and the Rust jobs live in their own workflow that is skipped when only documents or images change.
- **A fixed Rust toolchain:** `rust-toolchain.toml` names the compiler version (with rustfmt and clippy) that the CI installs, so a new stable release cannot turn the lints red without a change here.
- **Monthly dependency updates:** Dependabot opens one grouped pull request a month for the GitHub Actions.
- **A line for every change:** a pull request that changes code must add a line under `[Unreleased]` of this file (`tools/changelog_pr_check.py`; the label `no-changelog` skips it).
- **Shared checks updated:** the validator of the suite checks the text of the banner against the manifest and reads the files that git tracks.
- **A thin clamp is no longer stepped over:** a straight move is tested against the box of each clamp exactly (segment against box, with the height at the point of entry) instead of every half millimetre, so a clamp thinner than the step is found by a long move; arcs are tested chord by chord.
- **More tests:** the checks are tried at the exact limits of the table, the lowest Z, the feed and the height of a clamp; the time of a move at the point where the ramp and the triangle meet; arcs, helices and the exit codes of every command of the command line. The findings now come in the order of the program (the notices of the reader came first), and a time just under a minute is no longer written as 60.0 s.

## [0.0.3] - Reading from bytes and notices by code
- **The CI builds against the tag of each sibling:** the sibling repositories are read from `depends_on` of the manifest (the ones they need in turn included) and checked out at the tag the repository is built from, so a build does not move when a sibling changes; a separate job, `Siblings at main`, builds against the main branch of every sibling to show a break before the sibling is tagged and does not hold a merge.

- **The program is read from its bytes:** `--max-bytes N` refuses a file over the limit (256 MiB by default), and text that is not UTF-8 is read as Latin-1 with a finding that carries the code `input-not-utf8`.
- **The findings of the reader carry their stable code** (`[unknown-g-code]`), and `--ignore CODE[,CODE]` (or `ignore_codes` in the limits) leaves out the notices of those codes; a misspelt code is an error.
- **Tests that run what the README and the scripts promise:** the sample of `run.sh`, `run.bat` and the README is the same command, and it is run on the files of `examples/`.
- **The banner of the README** shows the role and the technologies of this program (it showed the text of the shared library).

## [0.0.2] - Arcs checked along the arc, a strict mode and a report of the codes that move the origin

- **Each dependency on a sibling repository by path says the version it needs** (`version = ">=0.0.1", path = "../EH3D-..."`), so Cargo stops at once when the sibling next to this one is older than the program expects.
- **Arcs are checked along the arc:** the table limits and the clamps are tested on the points of a G2 or G3, not on its chord, so an arc that leaves the table or passes over a clamp with both ends inside is found.
- **`--strict`:** every warning counts as an alert (exit code 1), for a flow that uses the exit code as the barrier before the machine (a cut with the spindle off, for one).
- A program with G92, G53, G28, G30 or G10 is reported (the reader of G-code says it did not follow them) instead of 'no findings'.

## [0.0.1] - The time of a G-code program and the alerts that stop a bad one

- **The time:** a trapezoid of speed per move with the acceleration and the rapid speed of the machine, arcs measured along the arc, split in cutting and rapid.
- **The alerts:** rapid moves into the material, moves outside the table or below the lowest Z and heads over a clamp; **the warnings:** cuts with the spindle off or with no feed and a feed above a limit.
- **The reader's diagnostics** are alerts with their line, so a misread program is never clean.
- **The command line** `eh3d-camdebug` with `check` (exit code 1 on an alert) and `steps`, and a sample program.
- **13 tests** run on a computer, with damaged input.
