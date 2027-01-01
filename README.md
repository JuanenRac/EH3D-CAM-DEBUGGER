<!-- =============================================================================
EH3D-CAM-DEBUGGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-CAM-DEBUGGER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-CAM-DEBUGGER
<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### The last look at a G-code program before it reaches a machine: time and alerts

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line program (`eh3d-camdebug`) with 298 tests that run on a computer: works out the time of a G-code program and finds rapid moves into the material, moves outside the table, cuts with the spindle off and heads over clamps. It has a window (built with `--features gui`) that opens a G-code program, draws its path in 2D, goes through the moves step by step with a table of the lines and shows the alerts and warnings, but the window has not been looked at on a screen yet; it has not been tried on a machine and it has not been checked against a collection of real files.

---

> **Safety and security status:** this program does not control any machine and is not a safety system. What it produces must be checked by a person before anything is run on a machine; nothing here has run on real hardware.


## 📋 At a glance

| | |
|---|---|
| Version | `0.2.0` |
| Maturity | Functional |
| Tests | 298 |
| Stack | Rust |
| On real hardware | Not tried: nothing here has run on a machine |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Structure](#-repository-structure) · [Related](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Core | 🟡 | works out the time of a G-code program and finds rapid moves into the material, moves outside the table, cuts with the spindle off and heads over clamps; tested on a computer with normal and damaged input, not with a collection of real files. |
| Command line | 🟡 | `eh3d-camdebug` runs the same functions as the library and prints the result; every error comes back as a message and a non-zero exit code. |
| Tests | 🟡 | 298 tests pass (`cargo test`), with normal cases, edge cases and damaged input. They include a seeded simulation of a machine that runs the program and is held against the debugger with injected faults and recovery. |
| Security | 🟡 | Plain safe Rust (`forbid(unsafe_code)`): nothing panics on the files it is given and a bad value is an error with its reason; no independent review. |
| Window | 🟠 | Written (egui, `--features gui`): open or drop a program, see its path in 2D, go through the moves step by step or play them, a table of the moves, the alerts and warnings, the settings of the machine and the limits, the diameter of the cutter and the clamps of a project; its logic is tested, but it has not been looked at on a screen yet. |
| Real hardware | 🔴 | Not tried: nothing here has been run on a machine. |
| Documentation | 🟡 | README in eight languages, the changelog and the two pictures drawn from `docs/`. |

## 🎯 Overview

* **The time** (`src/timeline.rs`): every move is a trapezoid of speed from rest to rest with the acceleration and the rapid speed of the machine; the arcs are measured along the arc, a cut with no feed uses a default one, and the total is split in cutting and rapid. It is an upper bound for the moves: a real controller does not stop between moves. The waits of `G4` (`P` in seconds, or in milliseconds in Marlin with `S` in seconds) are not moves and are added apart.
* **The removal of material** (`src/removal.rs`): the stock is a grid of cells that each hold the height of the material left, and every cutting move of the program carves it with the flat, ball or V shape of the cutter (a model of two dimensions and a half: no undercut and no shank). The result is compared with a part on the same grid and tells what is left to cut and what was cut too deep. The grid, the points of the paths and the work are bounded, and a program that needs more is refused. It has no 3D view yet (the window does not show it) and it has not been compared with a real cut. The command `removal` works it out for a flat part, and the clamps of a job can be kept in a project (`src/job.rs`, `src/eh3dfile.rs`).
* **The alerts** (`src/checks.rs`): a rapid move (G0) into the material or sideways below the surface, a move outside the table, a Z below the lowest one of the machine, and a head that passes over a clamp below its height are alerts (exit code 1); a cut with the spindle off, a cut with no feed and a feed above a limit are warnings. A straight move is tested exactly against each clamp, so a clamp thinner than any step is still found. A program with no move gives the checks nothing to look at: it is not `no findings` but a warning that the check is inconclusive (exit code 3; 1 with `--strict`). `inconclusive_exit_zero = yes` in the file of `--config` ends such a check with 0, and the output still says it. A cut with `M3` or `M4` in force and the speed written as 0 (`S0`) is an alert too; with no `S` given yet it is a warning, as GRBL leaves the spindle stopped then.
* **A spindle or a laser left on:** a program that ends with it on and no `M5`, `M2` or `M30` is a warning (an alert with `--laser`); with `--laser`, a wait (`G4`) or a pause (`M0`, `M1`) at constant power (`M3`) is an alert.
* **What the reader could not understand** (cutter compensation, canned cycles, a damaged line) comes up as an alert with its line, so a program that was misread is never reported as clean.
* **Arcs, `--strict` and the codes that move the origin:** the table limits and the clamps are tested along the arc of a G2 or G3, not along its chord; `--strict` makes every warning an alert (exit code 1), for a flow that uses the exit code as the barrier before the machine; a program with G92, G92.1, G92.2, G53, G28, G30 or G10 is reported instead of passing as clean, and so is one that selects another work origin (G55 to G59), which is an alert when there is a table, a clamp or a stock to compare it with.
* **Reading and notices by code:** the program is read from its bytes (`--max-bytes N` refuses a file over the limit, 256 MiB by default; text that is not UTF-8 is read as Latin-1 and reported with the code `input-not-utf8`); every finding of the reader shows its stable code, and `--ignore CODE[,CODE]` leaves out the notices of those codes. What a controller would read otherwise is not passed as clean: `realtime-character` (a comment with a character that GRBL obeys at once), `feed-mode-unsupported` (`G93`, `G95`) and `word-repeated` (a word twice or two codes of one group). A program for a Marlin printer read with the default GRBL dialect (an `E` word or a temperature code) names `--dialect marlin` in its first finding about it. With no dialect chosen, a program that is surely for a 3D printer (a temperature code with its value and a move with an `E` word, and no `M3`, `M4` or `M6`) is read as Marlin and that is said, in the output and in the window; `--dialect grbl` or the choice in the window always rules, and in doubt it is read as GRBL.

## 🧩 Role in EH3D

EH3D-CAM-DEBUGGER is one program of the EH3D Fabrication Suite. It works as a library and a command line and, built with `--features gui`, as a window in the look the other programs of the suite share. It reads and writes plain files, so it can be used on its own or between the other programs.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-CAM-DEBUGGER architecture: who uses it, what it holds and what it depends on" width="100%">
</p>


How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/cam-debugger-01-window.png" alt="The window with the example program" width="100%">
</p>

<p align="center"><em>The window with the example program: the path of the moves coloured by kind, the alert marked on the path, the step and the list of the moves at the right, and the findings at the left.</em></p>

## ✨ Features

* **A library and a command line:** every command of `eh3d-camdebug` is a function of the library, so another program of the suite can call it without starting a process.
* **Tests with damaged input:** the tests also feed empty files, garbage, huge numbers and cut files, and none of them may panic.
* **No guessing:** a value that does not make sense is an error that says which value and why, never a result that only looks right.
* **No unsafe code:** `#![forbid(unsafe_code)]` in the library and the program.
* **A missing feed is told once, and the laser mode is read:** each move without a feed gives one finding (`--ignore feed-missing` silences it), and `--laser` reads `M3` or `M4` with `S0` as the laser being off.
* **A plunge feed limit, how the program ends, a summary and `--json`:** `--max-plunge MM_MIN` warns of a plunge (a cutting move that goes down at least as far as it goes along) faster than the limit, `--end-z Z` warns when the program ends with the tool below Z (on its last move) and `--require-end` warns when it does not end with `M2` or `M30`; none of them is checked unless it is asked for. `check` also prints the extent of everything that moved, how many rapid moves, straight cuts and arcs there are, the tools the program selects and the range of its cutting feeds, and `check --json` prints all of it, the times and every finding as one JSON object for other programs, with the same exit code. The window takes these three limits too. `check` also warns of a move before `G20`/`G21` or `G90`/`G91`, of a rapid sideways at the height of the surface or below `--safe-z Z`, and of `M6` in a program read as GRBL; a move above `--max-z Z` and a call of a subprogram (`M98`) are alerts. `removal --through MM` says how far below the stock a cut may go, and `--ignore` says how many notices it left out. Tested on a computer only.
* **The diameter of the cutter, for the clamps:** `--tool-diameter MM` (0 by default, 0 to 1000) widens every clamp by the radius of the cutter on every side before a move is tested against it, so a cutter that grazes a clamp beside its axis is found; with 0 only the axis of the tool is tested, as before. The corners are widened too, so a cutter that passes a corner a little farther than its radius may be reported. The window has it as a setting, draws the widened zone around each clamp, and a `.eh3d` project opened or dropped on it adds the clamps it keeps. Tested on a computer only.
* **Collisions with the clamps, and the report of a removal:** every clamp a move hits is reported, not only the first (at most 8 for one move). `removal` tests the clamps of `--clamp` and `--project` with the cutter of `--tool` (or `--tool-diameter`): each move that hits one is listed, as a cut or a rapid, and the exit code is 1; `removal --json` prints the material, the comparison and the collisions as one JSON object, `--strict` makes material left an alert and `--to-server` keeps the report. Tested on a computer only.
* **Drilling cycles, cutter compensation and tool lengths, when your controller has them:** nothing of this is on unless you say it, because GRBL has none of the three; without the options those lines come up as alerts, as before. `--cycles` follows `G81`, `G82` and `G83` as the moves they stand for (`G73` and `G84` to `G89` are still reported; the dwell of `G82` is not in the time). The one exception: with `--dialect planetcnc`, or that dialect chosen in the window, those cycles are always followed and `--cycles` is not needed. `--cutter D,DIAMETER` follows `G41` and `G42` as the path of the centre of the cutter; a compensation that cannot be followed as a whole is an alert, and `steps` and `removal` stop instead of using the programmed path (cycles are not followed in such a program). `--tool-length H,MM` is the table of `G43`: a `G43` with no `H`, with a tool that is not in the table or with `G44` is an alert, the length of another tool than the loaded one is a warning, a move in Z after a tool change with no `G43` is an alert, and so is a cut deeper than the tool is long. The window has the three as settings. Tested on a computer only.

## 🔒 Security & Safety

| Threat | Defense |
|---|---|
| A damaged, truncated or empty file | no panic: the tests cut valid input at every position and feed garbage |
| A number that makes no sense (negative, not finite, absurdly large) | refused with an error that names the value; nothing is rounded into something plausible |
| Unsafe memory use | plain safe Rust with `forbid(unsafe_code)` |

**What is not defended:** a result that was produced cleanly is not a verified result. Nothing here knows the limits of a machine, and the program has had no independent review. Report a vulnerability privately (see [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

The library is `eh3d_cam_debugger` (`use eh3d_cam_debugger::...`); the command line is `eh3d-camdebug`. The commands are these; each prints its result on the standard output and reports an error on the standard error with a non-zero exit code. Nothing goes over the network unless the server mode is asked for (see Configuration).

```text
eh3d-camdebug check FILE.nc [options]     the time, the findings; exit code 1 when there is an alert, 3 when there are only warnings (a program with no move is one: nothing was checked), 2 for a wrong option
eh3d-camdebug steps FILE.nc [options]     every move with its line, length and time
eh3d-camdebug removal FILE.nc --stock X0,Y0,WIDTH,DEPTH,TOP,BOTTOM --tool DIAMETER [options]   the material the program removes, as a heightfield; with --part-z, what is left to cut and what was cut too deep
eh3d-camdebug clamps PROJECT.eh3d [--save FILE.txt]   the clamps the project keeps for the job, or with --save the ones of that file kept in the project
eh3d-camdebug server [status] [--config FILE]   the link to the EH3D server and what it answers
eh3d-camdebug [gui] [FILE.nc]             the window (a build with --features gui); with no arguments it opens
eh3d-camdebug gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window
options: --accel MM_S2 (500)  --rapid MM_MIN (3000)  --feed MM_MIN (300)  --dialect grbl|marlin|planetcnc  --table WIDTH,DEPTH  --surface Z (0)  --min-z Z  --max-feed MM_MIN  --max-plunge MM_MIN  --end-z Z  --safe-z Z  --max-z Z
         --laser  --clamp X0,Y0,X1,Y1,HEIGHT  --project PROJECT.eh3d  --strict  --ignore CODE[,CODE]  --max-bytes N  --require-end  --tool-diameter MM  --json  --config FILE  --to-server
         --cycles  --cutter D,DIAMETER  --tool-length H,MM
removal: --cell MM (0.5)  --shape flat|ball|vee:ANGLE (flat)  --rapids  --part-z Z  --tolerance MM (0.01)  --through MM (0)  --clamp  --project  --tool-diameter MM  --json  --strict
```

## ⚙️ Configuration

What a person chooses is given as arguments of the command line (see Interfaces); the only file of settings is the one of `--config FILE` (the link to the server and `inconclusive_exit_zero`) and every default is written in the help of the command (`eh3d-camdebug help`). The fixed limits live in the code as named constants and are covered by tests.

**Server mode.** `check --to-server` keeps the JSON report of the check (the findings, the time and the counts) on the EH3D server as an artifact, whether the text or the JSON is printed, and `steps --to-server` keeps the list of moves, so the other programs of the suite find them there. The link is the one client of the suite (`eh3d-serverclient` of EH3D-COMMON) and its keys go in the settings file: `server_address` (`host:port`; empty means off), `server_token` (write-only, never shown), `server_machine`, `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default), `server_mdns` (`off` by default) and `server_max_answer_mib` (1 to 256, 8 by default). The refusals of the server are told by their code in the language of the system. `eh3d-camdebug server status --config FILE` shows the settings (the token as `***`) and what the server answers. Nothing is sent without an address and the local work never depends on the server.

## 🚀 Quick start

You need a stable Rust toolchain (1.88 or newer).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/sample.nc --table 100,80 --clamp 20,-5,30,5,6
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

To take a picture of the window without opening it by hand, run it with `--shot FILE.png` (also `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): it opens at that size, saves the PNG, keeps no settings and closes by itself (exit code 0 when the file was written, 1 when it was not, 2 for wrong arguments).

## 🧪 Testing

The suite has 298 tests (`cargo test`, run on Windows and Linux in the CI). They check the normal cases, the edge cases and damaged input: empty files, garbage and cut files never panic. The CI also runs `cargo fmt --check`, `cargo clippy` with warnings as errors and `python -I tools/ci_validate.py`.

## 🏗️ Build & Release

The version lives in `Cargo.toml` and in `eh3d.project.json`; each version has its entry in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` build the program, `test.bat` / `test.sh` run the tests and `run.bat` / `run.sh` run it with a sample. Releases are published on GitHub.

**Downloads:** Ready-made programs for every system are published with each release of this repository: Windows (64 and 32 bits) and Linux (64 bits). Each package, `cam-debugger-<version>-<system>.zip` or `.tar.gz`, holds the program, the licence, this README, the changelog, the icon and the example files, and comes with its `.sha256` file; the release also lists every file with its SHA-256 in `eh3d-release.json`. Each release also has a `SHA256SUMS` file with the SHA-256 of all its files (`sha256sum -c --ignore-missing SHA256SUMS`); releases published before this file was added do not have it.

**Signed and checked:** the packages of a release are signed with the release key of EH3D, and the `.sig` file of each package is published next to it (an OpenSSH signature, namespace `eh3d-release`). Check a download before running it: compare its SHA-256 (`sha256sum -c cam-debugger-<version>-<system>.tar.gz.sha256`, or `Get-FileHash` on Windows) and verify the signature with `ssh-keygen -Y verify -f allowed_signers -I eh3d-release -n eh3d-release -s <package>.sig < <package>`, where `allowed_signers` holds the line `eh3d-release <key type> <public key of the releases of EH3D>`.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-CAM-DEBUGGER" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-CAM-DEBUGGER/
├── src/
│   ├── checks.rs                                a part of the logic
│   ├── eh3dfile.rs                              the clamps of a job kept in a project of the suite
│   ├── lib.rs                                   the library: what every command uses
│   ├── main.rs                                  the command line
│   ├── removal.rs                               the removal of material as a heightfield, compared with a part
│   ├── timeline.rs                              a part of the logic
│   ├── gui.rs                                   the window (egui, with the gui feature): draws the state and passes on what the person does
│   ├── job.rs                                   the removal of material as a command
│   ├── lang.rs                                  the words of the window in the eight languages
│   ├── shot.rs                                  the picture mode of the window (--shot): its arguments, read and checked without a screen
│   ├── window.rs                                the state of the window without a screen: program, settings, moves and steps
│   ├── words.rs                                 the findings told in the eight languages
│   └── server.rs                                the server mode: the result of the program kept on the EH3D server as an artifact
├── tests/
│   ├── debugger.rs                              tests of the library and the command line
│   ├── reading.rs                               tests of reading files: the size limit, text that is not UTF-8, notices by code
│   ├── readme.rs                                tests that run what the README and the run scripts promise
│   ├── window_cli.rs                            tests that a build without the gui feature stays a command line
│   ├── reqs.rs                                  tests of the register of requirements
│   ├── behaviour.rs                             tests of the debugger at the exact edge of each rule: findings, arcs, times
│   ├── machine_twin.rs                          tests against a twin of the machine that runs the program like a controller
│   ├── more.rs                                  more tests: the times of the moves, the machine that is refused and the arcs
│   ├── program_checks.rs                        tests of the plunge feed, how a program ends, the summary and `check --json`
│   └── removal_job.rs                           tests of `removal` and of the clamps kept in a `.eh3d` project
├── examples/
│   └── sample.nc                                a sample to try the program with
├── docs/
│   ├── architecture.json                        data of the Architecture picture
│   ├── NOT_YET.md                               good ideas that are left out of this version, with why and when
│   ├── REQUIREMENTS.md                          the register of requirements: state, evidence and the test of each
│   ├── SCOPE.md                                 what the program is for, what it will not do and what it never decides
│   ├── STATUS.md                                what exists, what is missing and what is still open
│   ├── THREAT_MODEL.md                          the threat model: what is protected, what is not trusted
│   ├── structure.json                           data of the Repository Structure picture
│   └── THIRD_PARTY_NOTICES                      the third-party notices: the crates the program is built with and their licences
├── tools/                                       CI check, README check and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and release workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── Cargo.toml Cargo.lock                        the workspace and its locked dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── CHANGELOG.md                                 what changed in each version
├── AGENTS.md                                    the rules for anyone who changes the repository
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* The window has not been looked at on a screen yet; it shows the path from above (no 3D view). The window tells the findings in its language; the command line and the report keep them in English.
* It has not been tried on a machine nor with a collection of real files, and it has had no independent review.
* There is no 3D simulation yet (the removal of material is a heightfield, with no view), and the clamps are boxes you describe by hand.

**Next**

* Simulate the removal of material in 3D and compare the result with the part, with the window of the suite.
* Look at the window on a screen and finish it.
* Try it with real files and with the other programs of the suite.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): the readers of Gerber, Excellon and G-code
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): isolation milling of copper
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): the contour milling program
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): the height map and the correction of G-code
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): the machine control program

## 📚 Documentation

* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Threat model](docs/THREAT_MODEL.md): what the program protects, what it does not trust and what stays open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.
* [Architecture and structure data](docs/architecture.json): the data the two pictures are drawn from.
* [Third-party notices](docs/THIRD_PARTY_NOTICES): the crates the program is built with, their licences and their copyright notices.

## 🤝 Contributing & Community

* Before a pull request run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `python -I tools/ci_validate.py`: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
