// =============================================================================
// EH3D-CAM-DEBUGGER - tests/program_checks.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The checks of the plunge feed and of how a program ends, the summary of a program and `check --json`.

use eh3d_cam_debugger::checks::{
    add_machining, add_move_doubts, add_origin_changes, add_spindle_speed, add_tool, check,
    check_json, follow, json_string, omitted, summary, Clamp, Finding, Level, Limits, Machining,
};
use eh3d_cam_debugger::lang::Lang;
use eh3d_cam_debugger::timeline::{dwell_s, timeline, Machine};
use eh3d_cam_debugger::window::Window;
use eh3d_parser_gcode::{interpret, parse, Dialect, Trace};
use std::fs;
use std::process::Command;

fn trace(text: &str) -> Trace {
    interpret(&parse(text, Dialect::Grbl))
}

fn warnings(text: &str, limits: &Limits) -> Vec<(usize, String)> {
    check(&trace(text), limits)
        .into_iter()
        .filter(|f| f.level == Level::Warning)
        .map(|f| (f.line, f.message))
        .collect()
}

fn plunge_limit(mm_min: f64) -> Limits {
    Limits {
        max_plunge_mm_min: Some(mm_min),
        ..Limits::default()
    }
}

// ---- a tool change ----

#[test]
fn a_tool_change_with_the_spindle_on_or_the_tool_in_the_material_is_an_alert() {
    let told = |text: &str| {
        let program = parse(text, Dialect::Grbl);
        let moves = interpret(&program);
        let mut found = Vec::new();
        add_spindle_speed(&mut found, &program, &moves, 0.0);
        found
            .into_iter()
            // the notice that GRBL does not take M6 has its own test
            .filter(|f| f.level == Level::Alert)
            .map(|f| (f.line, f.level, f.message))
            .collect::<Vec<_>>()
    };
    let running = told("G21 G90\nM3 S10000\nM6 T2\nM5\nM2\n");
    assert_eq!(running.len(), 1, "{running:?}");
    assert_eq!((running[0].0, running[0].1), (3, Level::Alert));
    let inside = told("G21 G90\nG1 Z-1 F100\nM6 T2\nM2\n");
    assert_eq!(inside.len(), 1, "{inside:?}");
    assert!(inside[0].2.contains("below the surface"), "{inside:?}");
    assert!(told("G21 G90\nM3 S10000\nG0 Z5\nM5\nM6 T2\nM2\n").is_empty());
}

#[test]
fn a_tool_change_is_told_as_not_taken_by_grbl() {
    let told = |dialect: Dialect| {
        let program = parse("G21 G90\nM6 T2\nM6 T3\nM2\n", dialect);
        let mut found = Vec::new();
        add_spindle_speed(&mut found, &program, &interpret(&program), 0.0);
        found
            .into_iter()
            .filter(|f| f.message.contains("GRBL does not take M6"))
            .map(|f| (f.line, f.level))
            .collect::<Vec<_>>()
    };
    assert_eq!(told(Dialect::Grbl), vec![(2, Level::Warning)]);
    assert!(told(Dialect::PlanetCnc).is_empty());
}

// ---- what the program leaves unsaid ----

/// The findings of `add_move_doubts` alone.
fn doubts(text: &str, limits: &Limits) -> Vec<(usize, Level, String)> {
    let program = parse(text, Dialect::Grbl);
    let mut found = Vec::new();
    add_move_doubts(&mut found, &program, &interpret(&program), limits);
    found
        .into_iter()
        .map(|f| (f.line, f.level, f.message))
        .collect()
}

#[test]
fn a_move_before_the_units_or_the_distance_mode_is_told() {
    let found = doubts("G0 X1\nM2\n", &Limits::default());
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|f| f.0 == 1 && f.1 == Level::Warning));
    assert!(
        found.iter().any(|f| f.2.contains("G20 or G21")),
        "{found:?}"
    );
    assert!(
        found.iter().any(|f| f.2.contains("G90 or G91")),
        "{found:?}"
    );
    assert!(doubts("G21\nG91\nG0 X1\nM2\n", &Limits::default()).is_empty());
    let (dir, f) = program("units", "M3 S1000\nG1 X10 F100\nM2\n");
    let (code, out, _) = run(&["check", &f]);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("millimetres are assumed"), "{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_rapid_at_the_surface_or_below_the_safe_height_is_told() {
    let head = "G21 G90\n";
    let at = doubts(&format!("{head}G0 Z0\nG0 X50\nM2\n"), &Limits::default());
    assert_eq!(at.len(), 1, "{at:?}");
    assert!(
        at[0].0 == 3 && at[0].2.contains("height of the surface"),
        "{at:?}"
    );
    // before the first Z word the height is not known
    assert!(doubts(&format!("{head}G0 X50\nM2\n"), &Limits::default()).is_empty());
    let limits = Limits {
        safe_z: Some(5.0),
        max_z: Some(20.0),
        ..Limits::default()
    };
    let low = doubts(&format!("{head}G0 Z2\nG0 X50\nG0 Z30\nM2\n"), &limits);
    assert_eq!(low.len(), 2, "{low:?}");
    assert!(low[0].0 == 3 && low[0].2.contains("safe height"), "{low:?}");
    assert!(low[1].0 == 4 && low[1].1 == Level::Alert, "{low:?}");
    let (dir, f) = program("safez", "G21 G90\nG0 Z2\nG0 X50\nM2\n");
    assert_eq!(run(&["check", &f]).0, Some(0));
    let (code, out, _) = run(&["check", &f, "--safe-z", "5"]);
    assert_eq!(code, Some(3), "{out}");
    let (code, out, _) = run(&["check", &f, "--max-z", "1"]);
    assert_eq!(code, Some(1), "{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_call_of_a_subprogram_is_an_alert() {
    let found = doubts("G21 G90\nM98 P100\nM2\n", &Limits::default());
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].0, found[0].1), (2, Level::Alert));
}

#[test]
fn the_findings_left_out_by_ignore_are_counted_in_the_report() {
    let limits = Limits {
        ignore_codes: vec!["unknown-g-code".to_string()],
        ..Limits::default()
    };
    assert_eq!(omitted(&trace("G21 G90\nG123\nM2\n"), &limits), 1);
    let (dir, f) = program("omitted", "G21 G90\nG123\nG1 X5 F100\nM3 S1\nM2\n");
    let (_, out, _) = run(&["check", &f, "--ignore", "unknown-g-code"]);
    assert!(out.contains("1 notice(s) of the reader left out"), "{out}");
    let (_, out, _) = run(&["check", &f, "--ignore", "unknown-g-code", "--json"]);
    assert!(out.contains("\"omitted\":1,\"findings\":["), "{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn steps_and_removal_refuse_the_limits_they_would_not_look_at() {
    let (dir, f) = program("unused", "G21 G90\nM2\n");
    for args in [
        vec!["steps", &f, "--min-z", "-1"],
        vec!["steps", &f, "--strict"],
        vec![
            "removal",
            &f,
            "--stock",
            "0,0,10,10,0,-2",
            "--tool",
            "2",
            "--table",
            "10,10",
        ],
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(2), "{args:?} {err}");
        assert!(err.contains("is not used by"), "{err}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_time_does_not_go_faster_than_the_machine_and_stops_at_the_end() {
    let machine = Machine::default();
    let fast = timeline(&trace("G1 X100 F100000\n"), &machine).unwrap();
    let top = timeline(&trace("G1 X100 F3000\n"), &machine).unwrap();
    assert_eq!(fast.total_s, top.total_s);
    assert_eq!(dwell_s(&parse("G4 P1\nM2\nG4 P5\n", Dialect::Grbl)), 1.0);
    assert_eq!(dwell_s(&parse("G4 P500 S2\n", Dialect::Marlin)), 2.0);
}

// ---- another work origin ----

#[test]
fn another_work_origin_is_told_once_although_the_reader_tells_it_too() {
    let text = "G21\nG90\nG55\nG0 X1 Y1\nG92.1\nM2\n";
    let limits = Limits::default();
    let mut found = check(&trace(text), &limits);
    add_origin_changes(&mut found, &parse(text, Dialect::Grbl), &limits);
    let lines: Vec<usize> = found
        .iter()
        .filter(|f| f.message.contains("origin"))
        .map(|f| f.line)
        .collect();
    assert_eq!(lines, [3, 5]);
}

// ---- the plunge ----

#[test]
fn a_straight_plunge_faster_than_the_limit_is_a_warning_with_its_line_depth_and_feed() {
    let w = warnings(
        "G21 G90\nM3 S1000\nG0 Z5\nG1 Z-1 F200\nM2\n",
        &plunge_limit(100.0),
    );
    let plunges: Vec<_> = w.iter().filter(|(_, m)| m.contains("plunge")).collect();
    assert_eq!(plunges.len(), 1, "{w:?}");
    assert_eq!(plunges[0].0, 4);
    assert_eq!(
        plunges[0].1,
        "the plunge of 6.000 mm goes down at 200 mm/min, above the plunge limit of 100"
    );
}

#[test]
fn a_plunge_at_the_limit_or_slower_is_clear_and_no_limit_checks_nothing() {
    let program = "G21 G90\nM3 S1000\nG0 Z5\nG1 Z-1 F100\nM2\n";
    assert!(warnings(program, &plunge_limit(100.0)).is_empty());
    assert!(warnings(program, &plunge_limit(100.0001)).is_empty());
    assert_eq!(warnings(program, &plunge_limit(99.9)).len(), 1);
    assert!(warnings(program, &Limits::default()).is_empty());
}

#[test]
fn only_a_move_that_goes_down_at_least_as_far_as_it_goes_along_is_a_plunge() {
    // down 2 mm along 2 mm (45 degrees) is one; down 1 mm along 10 mm is a ramp, a cut
    let limits = plunge_limit(50.0);
    let steep = warnings(
        "G21 G90\nM3 S1000\nG0 X0 Y0 Z1\nG1 X2 Z-1 F300\nM2\n",
        &limits,
    );
    assert_eq!(steep.len(), 1, "{steep:?}");
    let ramp = warnings(
        "G21 G90\nM3 S1000\nG0 X0 Y0 Z1\nG1 X10 Z0 F300\nM2\n",
        &limits,
    );
    assert!(ramp.is_empty(), "{ramp:?}");
    // a move along the plane or going up is never a plunge, and neither is a rapid one
    assert!(warnings(
        "G21 G90\nM3 S1000\nG1 X10 F900\nG1 Z2 F900\nG0 Z-1\nM2\n",
        &limits
    )
    .iter()
    .all(|(_, m)| !m.contains("plunge")));
}

#[test]
fn a_plunge_with_no_feed_is_left_to_the_check_of_the_missing_feed() {
    let w = warnings("G21 G90\nM3 S1000\nG1 Z-1\nM2\n", &plunge_limit(50.0));
    assert!(w.iter().all(|(_, m)| !m.contains("plunge")), "{w:?}");
    assert!(w.iter().any(|(_, m)| m.contains("no feed")), "{w:?}");
}

// ---- how a program ends ----

fn end_z(z: f64) -> Limits {
    Limits {
        end_z: Some(z),
        ..Limits::default()
    }
}

#[test]
fn a_program_that_ends_with_the_tool_below_the_end_height_is_a_warning_on_its_last_move() {
    let w = warnings(
        "G21 G90\nM3 S1000\nG0 Z5\nG1 Z-1 F100\nM5\nM2\n",
        &end_z(2.0),
    );
    assert_eq!(w.len(), 1, "{w:?}");
    assert_eq!(w[0].0, 4);
    assert_eq!(
        w[0].1,
        "the program ends with the tool at Z -1.000, below the end height of 2.000"
    );
}

#[test]
fn ending_at_the_end_height_or_above_it_is_clear_and_so_is_a_program_that_never_moves() {
    assert!(warnings("G21 G90\nG0 Z5\nG0 Z2\nM2\n", &end_z(2.0)).is_empty());
    assert!(warnings("G21 G90\nG0 Z5\nM2\n", &end_z(2.0)).is_empty());
    assert!(warnings("G21 G90\nM2\n", &end_z(2.0)).is_empty());
    assert!(warnings("", &end_z(2.0)).is_empty());
}

#[test]
fn a_program_that_does_not_end_with_m2_or_m30_is_a_warning_only_when_asked() {
    let open = "G21 G90\nG0 Z5\nG0 X10\n";
    let asked = Limits {
        require_end: true,
        ..Limits::default()
    };
    let w = warnings(open, &asked);
    assert_eq!(
        w,
        vec![(3, "the program does not end with M2 or M30".to_string())]
    );
    assert!(warnings(open, &Limits::default()).is_empty());
    for end in ["M2", "M30"] {
        assert!(
            warnings(&format!("{open}{end}\n"), &asked).is_empty(),
            "{end}"
        );
    }
    assert!(
        warnings("G21 G90\n", &asked).is_empty(),
        "no move, nothing to say"
    );
}

// ---- the summary ----

#[test]
fn the_summary_counts_the_kinds_of_move_and_gives_the_extent_and_the_feeds() {
    let t = trace(
        "G21 G90\nM3 S1000\nG0 X-2 Y1 Z5\nG1 Z-1 F120\nG1 X10 F300\nG2 X14 Y5 I0 J4\nG0 Z5\nM2\n",
    );
    let s = summary(&t);
    assert_eq!((s.rapid_moves, s.straight_cuts, s.arcs), (2, 2, 1));
    let (lo, hi) = s.extent.unwrap();
    assert_eq!((lo.0, lo.2), (-2.0, -1.0));
    assert!(hi.2 == 5.0 && hi.0 >= 14.0 - 1e-9);
    assert_eq!(s.feed_range, Some((120.0, 300.0)));
}

#[test]
fn the_summary_of_an_empty_program_has_nothing_and_the_tools_are_listed_once_in_order() {
    let s = summary(&trace(""));
    assert_eq!((s.rapid_moves, s.straight_cuts, s.arcs), (0, 0, 0));
    assert_eq!((s.extent, s.feed_range), (None, None));
    assert!(s.tools.is_empty());
    let t = trace("G21 G90\nT3 M6\nG1 X1 F100\nT1 M6\nG1 X2\nT3 M6\nG1 X3\nM2\n");
    assert_eq!(summary(&t).tools, vec![1, 3]);
}

// ---- the JSON ----

#[test]
fn a_text_is_written_as_a_json_string() {
    assert_eq!(json_string("x"), "\"x\"");
    assert_eq!(json_string("a\"b\\c\n\t"), "\"a\\\"b\\\\c\\n\\t\"");
    assert_eq!(json_string("\u{2}"), "\"\\u0002\"");
    assert_eq!(json_string("línea ✓"), "\"línea ✓\"");
}

#[test]
fn the_json_of_a_check_has_the_numbers_the_extent_and_every_finding() {
    let t = trace("G21 G90\nM3 S1000\nG0 Z5\nG1 Z-1 F200\nG0 Z5\nM2\n");
    let findings = vec![
        Finding {
            line: 4,
            level: Level::Warning,
            message: "it says \"hello\"".into(),
            fact: None,
        },
        Finding {
            line: 5,
            level: Level::Alert,
            message: "stop".into(),
            fact: None,
        },
    ];
    let j = check_json(&t, 12.5, 10.0, 2.5, 1.0, &findings);
    for part in [
        "\"moves\":3,\"rapid_moves\":2,\"straight_cuts\":1,\"arcs\":0",
        "\"total_s\":12.5,\"cutting_s\":10,\"rapid_s\":2.5,\"waits_s\":1",
        "\"extent\":{\"min\":[0,0,-1],\"max\":[0,0,5]}",
        "\"feed_range\":[200,200]",
        "\"ended\":true",
        "{\"line\":4,\"level\":\"warning\",\"message\":\"it says \\\"hello\\\"\"}",
        "{\"line\":5,\"level\":\"alert\",\"message\":\"stop\"}",
    ] {
        assert!(j.contains(part), "{part} in {j}");
    }
    assert!(!j.contains('\n') && j.starts_with('{') && j.ends_with("]}"));
}

#[test]
fn the_json_of_an_empty_program_has_null_extent_and_feeds_and_no_findings() {
    let j = check_json(&trace(""), 0.0, 0.0, 0.0, 0.0, &[]);
    assert!(
        j.contains("\"extent\":null") && j.contains("\"feed_range\":null"),
        "{j}"
    );
    assert!(
        j.contains("\"tools\":[]") && j.ends_with("\"findings\":[]}"),
        "{j}"
    );
    // a time that is not a number is null, never a word JSON does not know
    let nan = check_json(&trace(""), f64::NAN, 0.0, f64::INFINITY, 0.0, &[]);
    assert!(
        nan.contains("\"total_s\":null") && nan.contains("\"rapid_s\":null"),
        "{nan}"
    );
}

// ---- the command line ----

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_eh3d-camdebug"))
        .args(args)
        .output()
        .expect("the program runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn program(name: &str, text: &str) -> (std::path::PathBuf, String) {
    let dir = std::env::temp_dir().join(format!(
        "eh3d_camdebug_checks_{}_{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.nc");
    fs::write(&file, text).unwrap();
    let s = file.to_str().unwrap().to_string();
    (dir, s)
}

#[test]
fn check_prints_the_extent_the_kinds_of_move_the_tools_and_the_feeds() {
    let (dir, f) = program(
        "summary",
        "G21 G90\nT2 M6\nM3 S1000\nG0 X0 Y0 Z5\nG1 Z-0.5 F150\nG1 X20 Y10 F400\nG0 Z5\nM5\nM2\n",
    );
    // a controller that changes tools: GRBL has no M6
    let (code, out, err) = run(&["check", &f, "--dialect", "planetcnc"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        out.contains("extent: X 0.000 to 20.000, Y 0.000 to 10.000, Z -0.500 to 5.000 mm"),
        "{out}"
    );
    assert!(
        out.contains("2 rapid moves, 2 straight cuts, 0 arcs"),
        "{out}"
    );
    assert!(out.contains("tools: T2"), "{out}");
    assert!(out.contains("cutting feeds: 150 to 400 mm/min"), "{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_new_options_check_a_plunge_the_end_height_and_the_closing_of_the_program() {
    let (dir, f) = program(
        "options",
        "G21 G90\nM3 S1000\nG0 Z5\nG1 Z-1 F200\nG1 X5 F200\n",
    );
    let (code, out, _) = run(&[
        "check",
        &f,
        "--max-plunge",
        "100",
        "--end-z",
        "1",
        "--require-end",
    ]);
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("warning line 4: the plunge of 6.000 mm goes down at 200 mm/min"),
        "{out}"
    );
    assert!(out.contains("warning line 5: the program ends with the tool at Z -1.000, below the end height of 1.000"), "{out}");
    assert!(
        out.contains("warning line 5: the program does not end with M2 or M30"),
        "{out}"
    );
    // the strict mode makes them alerts
    let (code, _, _) = run(&["check", &f, "--max-plunge", "100", "--strict"]);
    assert_eq!(code, Some(1));
    // without the options nothing of this is said
    let (_, out, _) = run(&["check", &f]);
    assert!(
        !out.contains("plunge")
            && !out.contains("ends with the tool")
            && !out.contains("does not end"),
        "{out}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_plunge_limit_that_is_not_more_than_zero_or_not_a_number_is_a_wrong_use() {
    let (dir, f) = program("wrong", "G21 G90\nM2\n");
    for (value, what) in [
        ("0", "more than 0"),
        ("-5", "more than 0"),
        ("x", "not a number"),
    ] {
        let (code, _, err) = run(&["check", &f, "--max-plunge", value]);
        assert_eq!(code, Some(2), "{value}");
        assert!(err.contains(what), "{value}: {err}");
    }
    let (code, _, err) = run(&["check", &f, "--end-z", "up"]);
    assert_eq!(code, Some(2));
    assert!(err.contains("--end-z"), "{err}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_json_is_one_object_with_the_same_exit_code_and_steps_does_not_take_it() {
    let (dir, f) = program("json", "G21 G90\nM3 S1000\nG0 Z5\nG1 Z-1 F200\nG0 Z5\nM2\n");
    let (code, out, err) = run(&["check", &f, "--json"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(
        out.starts_with("{\"moves\":3,") && out.ends_with("\"findings\":[]}\n"),
        "{out}"
    );
    let (code, out, _) = run(&["check", &f, "--json", "--max-plunge", "100"]);
    assert_eq!(code, Some(3));
    assert!(
        out.contains("\"level\":\"warning\"") && out.contains("the plunge of 6.000 mm"),
        "{out}"
    );
    let (code, out, _) = run(&["check", &f, "--json", "--min-z", "-0.5"]);
    assert_eq!(code, Some(1));
    assert!(out.contains("\"level\":\"alert\""), "{out}");
    let (code, _, err) = run(&["steps", &f, "--json"]);
    assert_eq!(code, Some(2));
    assert!(err.contains("--json is an option of check"), "{err}");
    let _ = fs::remove_dir_all(&dir);
}

/// The exit code and what was printed for `check` of `program` with the options given.
fn check_file(name: &str, program: &str, options: &[&str]) -> (Option<i32>, String) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("left_on");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}.nc"));
    std::fs::write(&file, program).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_eh3d-camdebug"))
        .arg("check")
        .arg(&file)
        .args(options)
        .env("LANG", "en")
        .output()
        .expect("the program runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn a_laser_left_on_at_the_end_is_an_alert_and_a_spindle_a_warning() {
    let program = "G21 G90\nM3 S100\nG1 X5 F100\n";
    let (code, out) = check_file("end_laser", program, &["--laser"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("ends with the laser on"), "{out}");
    let (code, out) = check_file("end_spindle", program, &[]);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("ends with the spindle on"), "{out}");
    // off, ended or at no power: nothing to say
    for (name, program) in [
        ("off", "G21 G90\nM3 S100\nG1 X5 F100\nM5\n"),
        ("ended", "G21 G90\nM3 S100\nG1 X5 F100\nM2\n"),
        ("no_power", "G21 G90\nM3 S100\nG1 X5 F100\nS0\n"),
    ] {
        let (code, out) = check_file(name, program, &["--laser"]);
        assert_eq!(code, Some(0), "{name}: {out}");
    }
}

#[test]
fn constant_laser_power_in_a_wait_or_a_pause_is_an_alert() {
    for (name, line, word) in [
        ("dwell", "G4 P2", "waits (G4)"),
        ("m0", "M0", "pauses"),
        ("m1", "M1", "pauses"),
    ] {
        let program = format!("G21 G90\nM3 S100\nG1 X5 F100\n{line}\nM5\nM2\n");
        let (code, out) = check_file(name, &program, &["--laser"]);
        assert_eq!(code, Some(1), "{line}: {out}");
        assert!(out.contains(word), "{line}: {out}");
        // a mill waits with its spindle on all the time
        let (code, out) = check_file(&format!("mill_{name}"), &program, &[]);
        assert_eq!(code, Some(0), "{line}: {out}");
        // M4 follows the movement: the beam is out while nothing moves
        let (code, out) = check_file(
            &format!("dynamic_{name}"),
            &program.replace("M3", "M4"),
            &["--laser"],
        );
        assert_eq!(code, Some(0), "{line}: {out}");
    }
}

#[test]
fn a_program_with_no_move_is_inconclusive_and_not_a_pass() {
    let (dir, f) = program("nomove", "G21 G90\nM3 S1000\nM5\nM2\n");
    let (code, out, err) = run(&["check", &f]);
    assert_eq!(code, Some(3), "{out}{err}");
    assert!(
        out.contains("inconclusive: the program has no move") && !out.contains("no findings"),
        "{out}"
    );
    let (code, out, _) = run(&["check", &f, "--json"]);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("the program has no move"), "{out}");
    assert_eq!(run(&["check", &f, "--strict"]).0, Some(1));
    // the setting of the file gives the exit code 0 back; the output still says it
    let cfg = format!("{f}.cfg");
    fs::write(&cfg, "inconclusive_exit_zero = yes\n").unwrap();
    let (code, out, err) = run(&["check", &f, "--config", &cfg]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("the program has no move"), "{out}");
    fs::write(&cfg, "inconclusive_exit_zero = perhaps\n").unwrap();
    let (code, _, err) = run(&["check", &f, "--config", &cfg]);
    assert_eq!(code, Some(2), "{err}");
    let _ = fs::remove_dir_all(&dir);
}

// ---- drilling cycles, cutter compensation and tool lengths: errors sown on purpose ----

/// The check of a program followed with what is said of the controller.
fn followed(text: &str, limits: &Limits, machining: &Machining) -> Vec<Finding> {
    let program = parse(text, Dialect::Grbl);
    let followed = follow(&program, false, machining);
    let mut findings = check(&followed.trace, limits);
    add_machining(
        &mut findings,
        &program,
        &followed,
        limits.surface_z,
        machining,
    );
    findings
}

fn tells(findings: &[Finding], what: &str) -> bool {
    findings.iter().any(|f| f.message.contains(what))
}

#[test]
fn a_hole_too_deep_inside_a_drilling_cycle_is_found_only_when_the_cycles_are_followed() {
    let program = "G21 G90\nM3 S1000\nG0 Z5\nG98 G81 X10 Y10 Z-2 R1 F100\nX20\nG80\nM5\nM2\n";
    let limits = Limits {
        min_z: Some(-1.0),
        ..Limits::default()
    };
    let without = followed(program, &limits, &Machining::default());
    assert!(tells(&without, "could not understand"), "{without:?}");
    assert!(!tells(&without, "below the lowest Z"), "{without:?}");
    let cycles = Machining {
        cycles: true,
        ..Machining::default()
    };
    let with = followed(program, &limits, &cycles);
    assert!(!tells(&with, "could not understand"), "{with:?}");
    for line in [4, 5] {
        assert!(
            with.iter()
                .any(|f| f.line == line && f.message.contains("below the lowest Z")),
            "{line}: {with:?}"
        );
    }
    // a hole that is not too deep leaves nothing to say
    let clean = followed(program, &Limits::default(), &cycles);
    assert!(clean.is_empty(), "{clean:?}");
}

#[test]
fn the_planetcnc_dialect_follows_the_drilling_cycles_without_being_told() {
    let text = "G21 G90\nM3 S1000\nG0 Z5\nG98 G81 X10 Y10 Z-2 R1 F100\nX20\nG80\nM5\nM2\n";
    let limits = Limits {
        min_z: Some(-1.0),
        ..Limits::default()
    };
    for dialect in [Dialect::PlanetCnc, Dialect::Grbl, Dialect::Marlin] {
        let read = parse(text, dialect);
        let walked = follow(&read, false, &Machining::default());
        let findings = check(&walked.trace, &limits);
        let followed = dialect == Dialect::PlanetCnc;
        assert_eq!(
            tells(&findings, "below the lowest Z"),
            followed,
            "{dialect:?}: {findings:?}"
        );
        assert_eq!(
            tells(&findings, "could not understand"),
            !followed,
            "{dialect:?}: {findings:?}"
        );
    }
    let (dir, f) = program("planetcnc_cycles", text);
    let (code, out, err) = run(&["check", &f, "--dialect", "planetcnc", "--min-z", "-1"]);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(out.contains("below the lowest Z"), "{out}");
    let (_, out, _) = run(&["check", &f, "--min-z", "-1"]);
    assert!(!out.contains("below the lowest Z"), "{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_window_follows_the_cycles_of_planetcnc_and_keeps_what_was_said_for_the_others() {
    let mut window = Window::new(Lang::En);
    assert!(!window.cycles_followed());
    window.set_dialect(Dialect::PlanetCnc);
    assert!(window.cycles_followed() && !window.cycles);
    window.set_dialect(Dialect::Grbl);
    assert!(!window.cycles_followed());
    window.set_cycles(true);
    window.set_dialect(Dialect::PlanetCnc);
    window.set_dialect(None);
    assert!(window.cycles_followed() && window.cycles);
}

/// The cutter of 6 mm goes 3 mm to the left of the programmed line y = 0.
const COMPENSATED: &str = "G21 G90\nM3 S1000\nG0 X0 Y-10 Z5\nG1 Z-1 F100\nG41 D1 G1 X0 Y0 F200\nG1 X20 Y0\nG40\nG1 X20 Y-10\nM5\nM2\n";

fn cutter(d: u32) -> Machining {
    Machining {
        cutters: vec![(d, 6.0)],
        ..Machining::default()
    }
}

#[test]
fn a_clamp_in_the_compensated_path_is_found_and_the_programmed_path_alone_misses_it() {
    let limits = Limits {
        clamps: vec![Clamp {
            x0: 8.0,
            y0: 2.0,
            x1: 12.0,
            y1: 4.0,
            height_mm: 5.0,
        }],
        ..Limits::default()
    };
    let without = followed(COMPENSATED, &limits, &Machining::default());
    assert!(tells(&without, "could not understand"), "{without:?}");
    assert!(!tells(&without, "over the clamp"), "{without:?}");
    let with = followed(COMPENSATED, &limits, &cutter(1));
    assert!(tells(&with, "over the clamp 1"), "{with:?}");
    assert!(!tells(&with, "could not understand"), "{with:?}");
    let clean = followed(COMPENSATED, &Limits::default(), &cutter(1));
    assert!(clean.is_empty(), "{clean:?}");
}

#[test]
fn a_compensation_that_cannot_be_followed_is_an_alert() {
    let program = parse(COMPENSATED, Dialect::Grbl);
    assert_eq!(follow(&program, false, &cutter(2)).refused, Some(5));
    let f = followed(COMPENSATED, &Limits::default(), &cutter(2));
    assert!(
        f.iter()
            .any(|f| f.level == Level::Alert && f.message.contains("cannot be followed")),
        "{f:?}"
    );
}

fn lengths(table: &[(u32, f64)]) -> Machining {
    Machining {
        lengths: table.to_vec(),
        ..Machining::default()
    }
}

#[test]
fn the_length_offset_of_a_tool_in_the_table_is_followed_and_the_errors_sown_are_found() {
    let good = "G21 G90\nT1 M6\nG0 G43 H1 Z5\nM3 S1000\nG1 Z-2 F100\nG0 Z5\nM5\nM2\n";
    let table = lengths(&[(1, 30.0), (2, 30.0)]);
    let clean = followed(good, &Limits::default(), &table);
    assert!(clean.is_empty(), "{clean:?}");
    // with no table the offset is not known
    let unknown = followed(good, &Limits::default(), &Machining::default());
    assert!(tells(&unknown, "not tracked"), "{unknown:?}");
    for (from, to, what) in [
        ("H1", "H3", "has no tool 3"),
        ("H1", "H2", "another tool"),
        ("G43 H1 ", "G43 ", "no H word"),
        ("G43 H1 ", "", "no G43"),
        ("G43", "G44", "G44"),
    ] {
        let bad = good.replace(from, to);
        let f = followed(&bad, &Limits::default(), &table);
        assert!(tells(&f, what), "{what}: {f:?}");
    }
    let short = followed(good, &Limits::default(), &lengths(&[(1, 1.5)]));
    assert!(tells(&short, "more than the 1.500 mm"), "{short:?}");
    let enough = followed(good, &Limits::default(), &lengths(&[(1, 2.0)]));
    assert!(enough.is_empty(), "{enough:?}");
}

#[test]
fn a_length_offset_before_a_compensation_does_not_stop_the_path_from_being_followed() {
    let program = COMPENSATED.replace("G0 X0 Y-10 Z5", "G0 G43 H1 X0 Y-10 Z5");
    let mut machining = cutter(1);
    machining.lengths.push((1, 30.0));
    let f = followed(&program, &Limits::default(), &machining);
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn a_tool_of_a_table_is_a_number_and_millimetres_and_is_written_once() {
    let mut table = Vec::new();
    add_tool(&mut table, " 1 , 6 ").unwrap();
    assert_eq!(table, vec![(1, 6.0)]);
    for bad in [
        "1", "1,0", "1,-2", "1,1001", "x,2", "-1,2", "2,nan", "1,6,7", "100000,1",
    ] {
        assert!(add_tool(&mut table, bad).is_err(), "{bad}");
    }
    assert!(add_tool(&mut table, "1,3").unwrap_err().contains("twice"));
    assert_eq!(table.len(), 1);
}

#[test]
fn the_command_line_takes_the_cycles_the_cutters_and_the_lengths() {
    let (dir, f) = program("machining", COMPENSATED);
    let (code, out, _) = run(&["check", &f]);
    assert_eq!(code, Some(1), "{out}");
    let (code, out, err) = run(&["check", &f, "--cutter", "1,6", "--cycles"]);
    assert_eq!(code, Some(0), "{out}{err}");
    let (code, out, _) = run(&["check", &f, "--cutter", "2,6"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("cannot be followed"), "{out}");
    // the commands with no findings do not give the programmed path for the path of the tool
    let (code, _, err) = run(&["steps", &f, "--cutter", "2,6"]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("cannot be followed"), "{err}");
    let (code, _, err) = run(&["check", &f, "--tool-length", "1,30", "--cutter", "1,6"]);
    assert_eq!(code, Some(0), "{err}");
    for option in ["--cutter", "--tool-length"] {
        let (code, _, err) = run(&["check", &f, option, "one"]);
        assert_eq!(code, Some(2), "{err}");
        assert!(err.contains(option), "{err}");
    }
    let _ = fs::remove_dir_all(&dir);
}
