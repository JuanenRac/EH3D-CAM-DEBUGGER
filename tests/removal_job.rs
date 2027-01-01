// =============================================================================
// EH3D-CAM-DEBUGGER - tests/removal_job.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The removal of material as a command (`removal`) and the clamps kept in a `.eh3d` project (`clamps`, `--project`): every file is made here from invented data.

use eh3d_cam_debugger::eh3dfile::{
    clamps_text, parse_clamps, read_clamps, save_clamps, MAX_CLAMPS,
};
use eh3d_cam_debugger::job::{exit_code, parse_shape, parse_stock, run, text, RemovalJob};
use eh3d_cam_debugger::removal::{Cutter, Shape};
use eh3d_parser_gcode::{interpret, parse, Dialect};
use eh3d_project::{BranchUpdate, NewProject, OpenOptions, Project, SaveOptions, Writer};
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-camdebug");

/// A line of 10 mm cut 1 mm deep with a tool of 2 mm, with the spindle on.
const PROGRAM: &str =
    "G21 G90\nM3 S1000\nG0 Z5\nG0 X10 Y10\nG1 Z-1 F100\nG1 X20 F200\nG0 Z5\nM5\nM2\n";

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("removal_job_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn project(dir: &Path) -> PathBuf {
    let path = dir.join("job.eh3d");
    let new = NewProject {
        id: "test-id".into(),
        name: "Invented job".into(),
        units: "millimetres".into(),
        created: None,
    };
    Project::create(
        &path,
        new,
        &OpenOptions::default(),
        &SaveOptions::default().atomic,
    )
    .unwrap();
    path
}

fn job(part_z: Option<f64>) -> RemovalJob {
    RemovalJob {
        spec: parse_stock("0,0,30,30,0,-5", 0.5).unwrap(),
        cutter: Cutter {
            diameter_mm: 2.0,
            shape: Shape::Flat,
        },
        rapids: false,
        part_z_mm: part_z,
        tolerance_mm: 0.01,
        through_mm: 0.0,
    }
}

#[test]
fn a_cut_below_the_bottom_of_the_stock_is_an_alert_unless_it_is_allowed() {
    let deep = interpret(&parse(
        "G21 G90\nM3 S1000\nG0 Z5\nG0 X10 Y10\nG1 Z-9 F100\nG1 X20 F200\nG0 Z5\nM5\nM2\n",
        Dialect::Grbl,
    ));
    let mut j = job(None);
    let r = run(&deep, &j).unwrap();
    assert!(
        (r.below_stock_mm - 4.0).abs() < 1e-9,
        "{}",
        r.below_stock_mm
    );
    assert_eq!(exit_code(&r), 1);
    assert!(text(&r).contains("below the bottom of the stock"));
    j.through_mm = 4.0;
    let r = run(&deep, &j).unwrap();
    assert_eq!((r.below_stock_mm, exit_code(&r)), (0.0, 0));
}

fn trace() -> eh3d_parser_gcode::Trace {
    interpret(&parse(PROGRAM, Dialect::Grbl))
}

fn cli(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(BIN)
        .args(args)
        .output()
        .expect("the program runs");
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn the_block_and_the_shape_are_read_and_checked() {
    let s = parse_stock("1,2,30,40,0,-5", 0.5).unwrap();
    assert_eq!((s.x0_mm, s.depth_mm, s.bottom_z_mm), (1.0, 40.0, -5.0));
    assert!(parse_stock("1,2,30,40,0", 0.5).is_err());
    assert!(parse_stock("1,2,30,x,0,-5", 0.5).is_err());
    assert!(parse_stock("0,0,-30,30,0,-5", 0.5).is_err());
    assert!(parse_stock("0,0,30,30,0,-5", 0.0).is_err());
    assert_eq!(parse_shape("flat").unwrap(), Shape::Flat);
    assert_eq!(parse_shape("BALL").unwrap(), Shape::Ball);
    assert_eq!(
        parse_shape("vee:90").unwrap(),
        Shape::Vee { angle_deg: 90.0 }
    );
    assert!(parse_shape("round").is_err() && parse_shape("vee:").is_err());
}

#[test]
fn without_a_part_the_volume_is_told_and_nothing_is_compared() {
    let r = run(&trace(), &job(None)).unwrap();
    assert!(r.moves >= 1 && r.comparison.is_none());
    // 10 mm long and 2 mm wide, 1 mm deep, with the round ends of a flat cutter in the grid: about 20 mm3 and more
    assert!(
        r.removed_mm3 > 15.0 && r.removed_mm3 < 40.0,
        "{}",
        r.removed_mm3
    );
    assert!((r.lowest_mm + 1.0).abs() < 1e-9, "{}", r.lowest_mm);
    assert_eq!(exit_code(&r), 0);
    assert!(text(&r).contains("nothing was compared"));
}

#[test]
fn a_cut_below_a_part_is_overcut_and_what_is_above_it_is_left() {
    // a part at the top of the block: the line is cut too deep
    let over = run(&trace(), &job(Some(0.0))).unwrap();
    let c = over.comparison.unwrap();
    assert!(c.cells_overcut > 0 && c.overcut_mm3 > 0.0);
    assert!(
        (c.worst_overcut_mm - 1.0).abs() < 0.02,
        "{}",
        c.worst_overcut_mm
    );
    assert_eq!(exit_code(&over), 1);
    // a part 1 mm down: the line is right and everything else is left to cut
    let left = run(&trace(), &job(Some(-1.0))).unwrap();
    let c = left.comparison.unwrap();
    assert_eq!(c.cells_overcut, 0);
    assert!(c.cells_left > 0 && c.left_mm3 > 0.0);
    assert_eq!(exit_code(&left), 3);
    assert!(text(&left).contains("left to cut"));
}

#[test]
fn a_cutter_or_a_tolerance_that_makes_no_sense_is_refused() {
    let mut bad = job(None);
    bad.cutter.diameter_mm = 0.0;
    assert!(run(&trace(), &bad).is_err());
    let mut bad = job(Some(0.0));
    bad.tolerance_mm = f64::NAN;
    assert!(run(&trace(), &bad).is_err());
    let mut bad = job(Some(f64::INFINITY));
    bad.tolerance_mm = 0.01;
    assert!(run(&trace(), &bad).is_err());
}

#[test]
fn a_cell_too_big_for_the_tool_is_refused_instead_of_carving_nothing() {
    let mut thin = job(Some(0.0));
    thin.cutter.diameter_mm = 0.2;
    assert!(run(&trace(), &thin).unwrap_err().contains("--cell"));
    thin.spec = parse_stock("0,0,30,30,0,-5", 0.1).unwrap();
    assert!(
        run(&trace(), &thin)
            .unwrap()
            .comparison
            .unwrap()
            .cells_overcut
            > 0
    );
}

#[test]
fn steps_and_removal_do_not_end_well_over_a_line_the_reader_could_not_read() {
    let dir = scratch("unread");
    let file = dir.join("damaged.nc");
    std::fs::write(&file, format!("{PROGRAM}G1 X#\n")).unwrap();
    let f = file.to_str().unwrap();
    for args in [
        vec!["steps", f],
        vec!["removal", f, "--stock", "0,0,30,30,0,-5", "--tool", "2"],
    ] {
        let (code, _, err) = cli(&args);
        assert_eq!(code, Some(1), "{args:?} {err}");
        assert!(err.contains("ALERT"), "{err}");
    }
}

#[test]
fn the_command_prints_the_numbers_and_ends_with_the_code_of_the_comparison() {
    let dir = scratch("cli");
    let file = dir.join("pocket.nc");
    std::fs::write(&file, PROGRAM).unwrap();
    let f = file.to_str().unwrap();
    let stock = "0,0,30,30,0,-5";
    let (code, out, err) = cli(&["removal", f, "--stock", stock, "--tool", "2"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("mm3 of material removed"), "{out}");
    let (code, out, _) = cli(&[
        "removal", f, "--stock", stock, "--tool", "2", "--part-z", "0",
    ]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("cut too deep"), "{out}");
    let (code, _, _) = cli(&[
        "removal", f, "--stock", stock, "--tool", "2", "--part-z", "-1", "--shape", "ball",
    ]);
    assert!(matches!(code, Some(1) | Some(3)), "{code:?}");
    // wrong use is 64 and says what is missing
    let (code, _, err) = cli(&["removal", f, "--tool", "2"]);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("--stock"), "{err}");
    let (code, _, err) = cli(&["removal", f, "--stock", stock]);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("--tool"), "{err}");
    let (code, _, _) = cli(&["removal", f, "--stock", stock, "--tool", "2", "--cell"]);
    assert_eq!(code, Some(2));
    let (code, _, _) = cli(&["removal", f, "--stock", "1,2,3", "--tool", "2"]);
    assert_eq!(code, Some(2));
    let (code, _, _) = cli(&["check", f, "--stock", stock]);
    assert_eq!(code, Some(2), "an option of removal is not one of check");
}

// ---- the clamps of a project ----

#[test]
fn clamps_are_five_numbers_a_line_and_a_bad_line_says_which() {
    let text = "# my clamps\n10,10,20,20,5\n\n 30 , 0 , 25 , 5 , 3 \n";
    let c = parse_clamps(text).unwrap();
    assert_eq!(c.len(), 2);
    assert_eq!((c[1].x0, c[1].x1, c[1].height_mm), (30.0, 25.0, 3.0));
    for (bad, line) in [
        ("1,2,3\n", "line 1"),
        ("10,10,20,20,5\n1,2,3,4,x\n", "line 2"),
        ("1,1,1,5,3\n", "no area"),
        ("1,1,5,5,0\n", "above 0"),
        ("1,1,5,5,-2\n", "above 0"),
        ("1,1,5,5,inf\n", "five numbers"),
    ] {
        let why = parse_clamps(bad).unwrap_err();
        assert!(why.contains(line), "{bad:?}: {why}");
    }
    let many = "1,1,5,5,3\n".repeat(MAX_CLAMPS + 1);
    assert!(parse_clamps(&many).is_err());
    // the text that is written is the text that is read back
    assert_eq!(parse_clamps(&clamps_text(&c)).unwrap(), c);
}

#[test]
fn the_clamps_are_kept_in_the_branch_of_the_program_and_come_back() {
    let dir = scratch("keep");
    let path = project(&dir);
    assert!(read_clamps(&path).unwrap().is_empty());
    let clamps = parse_clamps("10,10,20,20,5\n30,0,25,5,3\n").unwrap();
    save_clamps(&path, &clamps).unwrap();
    assert_eq!(read_clamps(&path).unwrap(), clamps);
    // a second save replaces the first
    save_clamps(&path, &clamps[..1]).unwrap();
    assert_eq!(read_clamps(&path).unwrap().len(), 1);
    let mut open = Project::open(&path, &OpenOptions::default()).unwrap();
    assert!(open.branch("camdebug").is_some());
    let bytes = open.read_entry("camdebug", "clamps.txt").unwrap();
    assert!(String::from_utf8(bytes).unwrap().contains("10,10,20,20,5"));
}

#[test]
fn another_branch_of_the_project_is_not_touched() {
    let dir = scratch("other");
    let path = project(&dir);
    let mut update = BranchUpdate::new("pcb", "1.0", "0.1.0");
    update
        .entries
        .insert("board.json".to_string(), b"{\"invented\":true}".to_vec());
    Project::open(&path, &OpenOptions::default())
        .unwrap()
        .save_branch(&Writer::for_app("pcb"), update, &SaveOptions::default())
        .unwrap();
    save_clamps(&path, &parse_clamps("1,1,5,5,3\n").unwrap()).unwrap();
    let mut open = Project::open(&path, &OpenOptions::default()).unwrap();
    assert_eq!(
        open.read_entry("pcb", "board.json").unwrap(),
        b"{\"invented\":true}"
    );
}

#[test]
fn a_project_that_is_not_there_or_a_file_that_is_not_a_project_is_an_error() {
    let dir = scratch("missing");
    let none = dir.join("none.eh3d");
    assert!(save_clamps(&none, &[]).is_err());
    assert!(read_clamps(&none).is_err());
    let fake = dir.join("fake.eh3d");
    std::fs::write(&fake, b"not a project").unwrap();
    assert!(read_clamps(&fake).is_err());
}

#[test]
fn the_clamps_of_the_project_join_the_check_and_the_commands_keep_them() {
    let dir = scratch("cli_clamps");
    let path = project(&dir);
    let p = path.to_str().unwrap();
    let list = dir.join("clamps.txt");
    std::fs::write(&list, "# the vice\n10,10,20,20,5\n").unwrap();
    let (code, out, err) = cli(&["clamps", p, "--save", list.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("1 clamp(s) kept"), "{out}");
    // an empty list takes nothing away unless that is asked for
    let empty = dir.join("empty.txt");
    std::fs::write(&empty, "# nothing\n").unwrap();
    let (code, _, err) = cli(&["clamps", p, "--save", empty.to_str().unwrap()]);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("--clear"), "{err}");
    let (code, out, _) = cli(&["clamps", p]);
    assert_eq!(code, Some(0));
    assert!(out.contains("10,10,20,20,5"), "{out}");
    // a head that crosses the clamp at Z 2
    let program = dir.join("over.nc");
    std::fs::write(
        &program,
        "G21 G90\nM3 S1000\nG0 Z2\nG0 X0 Y15\nG1 X30 F200\nG0 Z5\nM5\nM2\n",
    )
    .unwrap();
    let f = program.to_str().unwrap();
    let (code, _, _) = cli(&["check", f]);
    assert_ne!(code, Some(1), "no clamp, no alert");
    let (code, out, _) = cli(&["check", f, "--project", p]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("clamp 1"), "{out}");
    // the same project in the removal and in steps
    let (code, _, err) = cli(&["steps", f, "--project", p]);
    assert_eq!(code, Some(0), "{err}");
    // a project with no clamps says so, and a missing project is refused
    let empty = project(&scratch("cli_empty"));
    let (code, out, _) = cli(&["clamps", empty.to_str().unwrap()]);
    assert_eq!(code, Some(0));
    assert!(out.contains("keeps no clamps"), "{out}");
    let (code, _, _) = cli(&["clamps", dir.join("none.eh3d").to_str().unwrap()]);
    assert_eq!(code, Some(1));
    let (code, _, _) = cli(&[
        "check",
        f,
        "--project",
        dir.join("none.eh3d").to_str().unwrap(),
    ]);
    assert_eq!(code, Some(2));
    let (code, _, _) = cli(&["clamps"]);
    assert_eq!(code, Some(2));
    // a bad file of clamps keeps nothing
    let bad = dir.join("bad.txt");
    std::fs::write(&bad, "1,2,3\n").unwrap();
    let (code, _, err) = cli(&["clamps", p, "--save", bad.to_str().unwrap()]);
    assert_eq!(code, Some(2), "{err}");
    let (_, out, _) = cli(&["clamps", p]);
    assert!(out.contains("10,10,20,20,5"), "{out}");
}

/// A cut at Z -1 along X 10 to 20 at Y 10, a clamp that it crosses and one 1.5 mm beside it.
const CROSSED: &str = "14,9,16,11,5";
const BESIDE: &str = "14,11.5,16,13,5";

#[test]
fn the_removal_tests_the_clamps_with_its_own_cutter() {
    let dir = scratch("clamp_report");
    let program = dir.join("line.nc");
    std::fs::write(&program, PROGRAM).unwrap();
    let f = program.to_str().unwrap();
    let base = ["removal", f, "--stock", "0,0,30,30,0,-5"];
    let run_with = |more: &[&str]| cli(&[&base[..], more].concat());
    // with no clamp the report says nothing about them
    let (code, out, _) = run_with(&["--tool", "2"]);
    assert_eq!(code, Some(0));
    assert!(!out.contains("clamp"), "{out}");
    let (code, out, _) = run_with(&["--tool", "2", "--clamp", CROSSED]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("1 collision(s)"), "{out}");
    assert!(out.contains("line 6: the cut hits the clamp 1"), "{out}");
    // a cutter of 2 mm clears the clamp beside it and one of 4 mm does not
    let (code, out, _) = run_with(&["--tool", "2", "--clamp", BESIDE]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("0 collision(s)"), "{out}");
    let (code, out, _) = run_with(&["--tool", "4", "--clamp", BESIDE]);
    assert_eq!(code, Some(1), "{out}");
    // --tool-diameter says another cutter for the clamps
    let (code, out, _) = run_with(&["--tool", "2", "--clamp", BESIDE, "--tool-diameter", "4"]);
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn the_removal_report_is_one_json_object_with_the_collisions() {
    let dir = scratch("json_report");
    let program = dir.join("line.nc");
    std::fs::write(&program, PROGRAM).unwrap();
    let f = program.to_str().unwrap();
    let base = [
        "removal",
        f,
        "--stock",
        "0,0,30,30,0,-5",
        "--tool",
        "2",
        "--json",
    ];
    let (code, out, _) = cli(&base);
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(out.starts_with("{\"moves\":"), "{out}");
    assert!(out.contains("\"comparison\":null,\"clamps\":0"), "{out}");
    assert!(
        out.trim_end()
            .ends_with("\"collisions\":[],\"below_stock_mm\":0}"),
        "{out}"
    );
    let more = ["--part-z", "-1", "--clamp", CROSSED];
    let (code, out, _) = cli(&[&base[..], &more[..]].concat());
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("\"comparison\":{\"left_mm3\":"), "{out}");
    assert!(
        out.contains("\"collisions\":[{\"line\":6,\"clamp\":1,"),
        "{out}"
    );
    assert!(out.contains("\"rapid\":false}"), "{out}");
}

#[test]
fn strict_makes_material_left_an_alert_of_the_removal() {
    let dir = scratch("strict_removal");
    let program = dir.join("line.nc");
    std::fs::write(&program, PROGRAM).unwrap();
    let f = program.to_str().unwrap();
    // a part 2 mm deep: the cut of 1 mm leaves material and cuts nothing below it
    let base = [
        "removal",
        f,
        "--stock",
        "0,0,30,30,0,-5",
        "--tool",
        "2",
        "--part-z",
        "-2",
    ];
    let (code, out, _) = cli(&base);
    assert_eq!(code, Some(3), "{out}");
    let (code, out, _) = cli(&[&base[..], &["--strict"][..]].concat());
    assert_eq!(code, Some(1), "{out}");
}
