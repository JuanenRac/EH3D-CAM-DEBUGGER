# Threat model - EH3D-CAM-DEBUGGER

This note says what the program protects, who or what it does not trust, where an attacker or a mistake could enter, what stops it and what is left open. It is written from the code of the repository. Nothing here has been tried against a real machine or a collection of real programs: the checks run on text, on the files of the repository and on bytes in memory.

The program reads a G-code program and reports; it does not change the program, send it to a machine or decide whether it is safe. Its job in the safety of a machine is to say what it found, and what it could not look at. What it protects is therefore the **honesty of its report**.

## What is protected

* The person who reads the report: a program that would hurt the machine, the part or the table must not come out as "nothing found" because the reader gave up, a file was cut short, or nothing was checked.
* The program that is read: it is never written to.
* The files of the person: the only files the program writes are a picture of the window (`gui --shot`), the clamps kept in a `.eh3d` project (`clamps --save`) and an artifact on the server when asked.
* The memory and the time of the computer: a hostile program or table must not make the program allocate or work without end.

## What is not trusted

* Every G-code program, whoever wrote it. It is read from bytes by the reader of EH3D-CORE-LIBS, with a size limit, and never executed.
* The file of clamps and the clamps kept in a project: data, parsed with errors that name the line.
* The settings file and the options of the command line: values are checked against their range.
* The answers of the EH3D server: a missing or odd answer is a failure.

## Entry points

1. **The program.** Read with `read_file_limited` and a size limit (`--max-bytes`, 268 435 456 bytes by default; `src/main.rs`, `src/window.rs`). Text that is not UTF-8 is read as Latin-1 and reported. Every finding of the reader has a stable code. What the reader could not understand is told as an alert (exit code 1), not dropped. `--ignore CODE` leaves out notices of the reader, and each code is checked against the codes the reader has, so a misspelt code is an error and not a silent ignore.
2. **A program with nothing to check.** A program with no move gives the checks nothing to look at, so the result is a warning "inconclusive: the program has no move, so nothing was checked", not a pass (`add_nothing_checked` in `src/checks.rs`). The setting `inconclusive_exit_zero` (off by default) can give the exit code 0 back to such a result.
3. **The checks** (`src/checks.rs`): a rapid move into the material, a move outside the table, a head that passes over a clamp (tested along the arc of a G2 or G3 and exactly along a straight move, so a clamp thinner than any step is found), the lowest Z, a cut with the spindle off, a plunge feed and a feed above a limit, the height at which the program ends, and the closing `M2` or `M30`. `--strict` makes every warning an alert. Alerts end the command with exit code 1.
4. **Clamps.** One `X0,Y0,X1,Y1,HEIGHT` to a line; every number must be finite, the box must have an area and the height must be above 0; at most 1000 clamps and 1 MiB are kept in a project (`src/eh3dfile.rs`); the file given to `clamps --save` is read with that size limit (`src/main.rs`).
5. **The removal of material** (`removal`). A stock is limited to 2 000 000 cells, 5 000 000 sampled points along the paths, 400 000 000 visits of cells, cells of at least 0.01 mm and sides of at most 10 000 mm (`src/removal.rs`); a program that asks for more is refused with a message.
6. **The window.** At most 300 000 moves are drawn and the playing rate is capped (`src/window.rs`). The picture mode (`--shot FILE.png`) bounds the size (320 to 8192 pixels a side) and the wait (`src/shot.rs`), writes a new file unless `--replace` is given (`create_new`, `src/gui.rs`), keeps no settings, and ends with exit code 1 when the file was not written.
7. **The project (`.eh3d`).** Clamps are read from the branch of the project and saved to it through the project kit of EH3D-COMMON; the project is not changed by the checks.
8. **The link to the EH3D server.** Off until `server_address` is set; it uses the client of EH3D-COMMON (ranges for the timeout, the retries and the size of an answer; a `POST` is never sent twice). The token is never printed. One artifact is at most 8 MiB (`src/server.rs`).

## Controls that stand

* Fail loud: what cannot be read or checked is a finding with a code, an alert or an inconclusive result; no option turns an alert into a pass except `--ignore` for the notices of the reader and `inconclusive_exit_zero` for a program with no move, both set by the person.
* The time of a program is an upper bound, and the report says that it is.
* Tests: the reader and the codes in `tests/reading.rs`, the checks in `tests/program_checks.rs` and `tests/behaviour.rs`, the removal limits in `tests/removal_job.rs`, a twin of a machine, with programs from a seeded generator, held against the findings and the times in `tests/machine_twin.rs`, and the command line and window in `tests/window_cli.rs`.

## What is left open

* **A report with no findings is not a safe program.** The clamps are boxes that a person describes by hand; the limits of the machine come from what the person gives; the tool, the stock and the fixture are not known to the program.
* **No comparison with a real machine.** The times and the findings have not been compared with a collection of real programs or with a machine that ran them.
* **The settings file given with `--config` is read without a size limit** for the one key it is asked for (`exit_zero_from` in `src/main.rs`). It is a file the person names on their own command line.
* **No test with damaged files from a fixed seed in this repository.** The reader of EH3D-CORE-LIBS has its own tests; here the damaged-file cases are those written by hand in `tests/reading.rs`.
* **`--ignore` and `inconclusive_exit_zero`** let a person silence what the program found. A script that uses them can hide a real problem.
* **The reader lives in another repository** (EH3D-CORE-LIBS); a flaw there is not changed from here.
* **Time.** The limits bound memory and the work of the removal, but no clock stops a long job on a very large program.
* **Not reviewed independently:** the whole program has had no review by anybody outside the project. Not reviewed at all: the window as drawn on a screen and the server routes beyond the calls the program makes.

## Not a boundary

The program is a tool on the computer of the person who runs it. It does not defend against someone who already has that account, the settings file or the machine: those people can do what the person can. The protection is against a wrong or damaged file, a wrong number and a wrong click.
