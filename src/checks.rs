// =============================================================================
// EH3D-CAM-DEBUGGER - src/checks.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What would hurt: each finding has the line of the program, how serious it is and what it is.

use crate::words::Fact;
use eh3d_parser_gcode::{
    codes, interpret_compensated, interpret_with, interpret_with_cycles, parse_bytes_with,
    CycleOptions, Dialect, InputError, InputLimits, InterpretOptions, Motion, Program, Segment,
    Severity, ToolTable, Trace,
};
use std::borrow::Cow;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Probably wrong or wasteful, but it does not break anything.
    Warning,
    /// It would break the tool, the board or the machine: do not run the program.
    Alert,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub line: usize,
    pub level: Level,
    pub message: String,
    /// What the message says, as values, so that the window can tell it in another language.
    pub fact: Option<Fact>,
}

/// A clamp (or any fixture) that the head must not pass over below `height_mm`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clamp {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub height_mm: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Limits {
    /// The table: X from 0 to `width_mm` and Y from 0 to `depth_mm`; `None` does not check it.
    pub table: Option<(f64, f64)>,
    /// The top of the material: below it the tool is in the board.
    pub surface_z: f64,
    /// The lowest Z the machine can reach (a negative number); `None` does not check it.
    pub min_z: Option<f64>,
    /// The fastest cutting feed that makes sense, in mm/min; `None` does not check it.
    pub max_feed_mm_min: Option<f64>,
    /// The fastest feed of a plunge (a cutting move that goes down at least as far as it goes along), in mm/min; `None` does not check it.
    pub max_plunge_mm_min: Option<f64>,
    /// The lowest Z the program may end at; ending below it (the tool still in the material or too near to it) is a warning; `None` does not check it.
    pub end_z: Option<f64>,
    /// A program that does not end with M2 or M30 is a warning.
    pub require_end: bool,
    /// A rapid move sideways below this height is a warning; `None` does not check it.
    pub safe_z: Option<f64>,
    /// The highest Z the machine can reach; a move above it is an alert; `None` does not check it.
    pub max_z: Option<f64>,
    pub clamps: Vec<Clamp>,
    /// The diameter of the cutter in mm: a clamp is widened by its radius on every side before a move is tested against it, so a cutter that grazes a clamp beside its axis is found. 0 (the default) tests the axis of the tool alone, as before.
    pub tool_diameter_mm: f64,
    /// The codes of the notices of the reader that are not reported (see the codes of `eh3d_parser_gcode`).
    pub ignore_codes: Vec<String>,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            table: None,
            surface_z: 0.0,
            min_z: None,
            max_feed_mm_min: None,
            max_plunge_mm_min: None,
            end_z: None,
            require_end: false,
            safe_z: None,
            max_z: None,
            clamps: Vec::new(),
            tool_diameter_mm: 0.0,
            ignore_codes: Vec::new(),
        }
    }
}

const SAMPLE_MM: f64 = 0.5;
/// The most clamps one move is reported to hit, so that a long program over a list of boxes on top of each other keeps a report that can be read.
pub const MAX_HITS_PER_MOVE: usize = 8;
const EPS: f64 = 1e-9;

/// Where (x, y) the straight piece from `a` to `b` (x, y, z) enters the clamp below its height, if it does: an exact test of the
/// segment against the box (no sampling), so a clamp thinner than any step is still found.
fn segment_over_clamp(c: &Clamp, a: (f64, f64, f64), b: (f64, f64, f64)) -> Option<(f64, f64)> {
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p0, p1, lo, hi) in [
        (a.0, b.0, c.x0.min(c.x1), c.x0.max(c.x1)),
        (a.1, b.1, c.y0.min(c.y1), c.y0.max(c.y1)),
    ] {
        let d = p1 - p0;
        if d.abs() < 1e-15 {
            if p0 < lo || p0 > hi {
                return None;
            }
        } else {
            let (ta, tb) = ((lo - p0) / d, (hi - p0) / d);
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
            if t0 > t1 {
                return None;
            }
        }
    }
    // z is linear along the piece: its lowest point inside the box is at one end of the part that is inside
    let z_at = |t: f64| a.2 + (b.2 - a.2) * t;
    (z_at(t0).min(z_at(t1)) < c.height_mm)
        .then_some((a.0 + (b.0 - a.0) * t0, a.1 + (b.1 - a.1) * t0))
}

/// The clamp widened by the radius of the cutter on every side (the corners too, so a cutter that passes a corner at a distance a little over its radius may be reported: the test errs on the side of the clamp). A diameter of 0 leaves it as it is.
pub fn widened(c: &Clamp, tool_diameter_mm: f64) -> Clamp {
    let r = (tool_diameter_mm / 2.0).max(0.0);
    Clamp {
        x0: c.x0.min(c.x1) - r,
        y0: c.y0.min(c.y1) - r,
        x1: c.x0.max(c.x1) + r,
        y1: c.y0.max(c.y1) + r,
        height_mm: c.height_mm,
    }
}

/// A move that enters the zone of a clamp (the box widened by the radius of the cutter) below the height of the clamp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Collision {
    /// The line of the program.
    pub line: usize,
    /// The number of the clamp, from 1, in the order the clamps were given.
    pub clamp: usize,
    /// Where the axis of the tool first enters the zone below the height.
    pub x: f64,
    pub y: f64,
    /// The height of the clamp.
    pub height_mm: f64,
    /// Whether the move is a rapid (`G0`).
    pub rapid: bool,
}

/// The clamps one move hits, each one once, in the order of the clamps and at most [`MAX_HITS_PER_MOVE`].
fn hits(s: &Segment, clamps: &[Clamp], tool_diameter_mm: f64) -> Vec<Collision> {
    if clamps.is_empty() {
        return Vec::new();
    }
    // a straight move is tested whole; an arc as chords no longer than the step of the sampling
    let n = if arc_of(s).is_some() {
        ((plan_length(s) / SAMPLE_MM).ceil() as usize).clamp(1, 20_000)
    } else {
        1
    };
    let mut out = Vec::new();
    for (i, c) in clamps.iter().enumerate() {
        let zone = widened(c, tool_diameter_mm);
        let first = (0..n).find_map(|k| {
            let a = point_at(s, k as f64 / n as f64);
            let b = point_at(s, (k + 1) as f64 / n as f64);
            segment_over_clamp(&zone, a, b)
        });
        if let Some((x, y)) = first {
            out.push(Collision {
                line: s.line,
                clamp: i + 1,
                x,
                y,
                height_mm: c.height_mm,
                rapid: matches!(s.motion, Motion::Rapid),
            });
            if out.len() >= MAX_HITS_PER_MOVE {
                break;
            }
        }
    }
    out
}

/// Every move of the program that hits a clamp, in the order of the moves; rapids, cuts and moves with the spindle off alike.
pub fn collisions(trace: &Trace, clamps: &[Clamp], tool_diameter_mm: f64) -> Vec<Collision> {
    trace
        .segments
        .iter()
        .flat_map(|s| hits(s, clamps, tool_diameter_mm))
        .collect()
}

/// The sweep of an arc: its centre, its radius and the angle it starts and ends at (negative sweep for G2). `None` for a straight move or a degenerate arc.
fn arc_of(s: &Segment) -> Option<((f64, f64), f64, f64, f64)> {
    let (center, cw) = match s.motion {
        Motion::ArcCw { center } => (center, true),
        Motion::ArcCcw { center } => (center, false),
        _ => return None,
    };
    let r = ((s.from.x - center.0).powi(2) + (s.from.y - center.1).powi(2)).sqrt();
    if r < 1e-9 {
        return None;
    }
    let a0 = (s.from.y - center.1).atan2(s.from.x - center.0);
    let mut a1 = (s.to.y - center.1).atan2(s.to.x - center.0);
    if cw {
        while a1 >= a0 - 1e-12 {
            a1 -= 2.0 * std::f64::consts::PI;
        }
    } else {
        while a1 <= a0 + 1e-12 {
            a1 += 2.0 * std::f64::consts::PI;
        }
    }
    Some((center, r, a0, a1))
}

/// The rightmost, highest, leftmost and lowest points of the circle that an arc passes: where it reaches farthest, which points sampled along it can miss. Empty for a
/// straight move.
fn arc_extremes(s: &Segment) -> Vec<(f64, f64)> {
    use std::f64::consts::{FRAC_PI_2, TAU};
    let Some((center, r, a0, a1)) = arc_of(s) else {
        return Vec::new();
    };
    let sweep = a1 - a0;
    (0..4)
        .map(|k| f64::from(k) * FRAC_PI_2)
        .filter(|angle| {
            let gone = if sweep > 0.0 {
                (angle - a0).rem_euclid(TAU)
            } else {
                (a0 - angle).rem_euclid(TAU)
            };
            gone <= sweep.abs()
        })
        .map(|angle| (center.0 + r * angle.cos(), center.1 + r * angle.sin()))
        .collect()
}

/// The point of a move at `t` (0 at the start, 1 at the end): on the arc for G2 and G3, on the straight line for the rest.
pub fn point_at(s: &Segment, t: f64) -> (f64, f64, f64) {
    let z = s.from.z + (s.to.z - s.from.z) * t;
    match arc_of(s) {
        Some((center, r, a0, a1)) => {
            let a = a0 + (a1 - a0) * t;
            (center.0 + r * a.cos(), center.1 + r * a.sin(), z)
        }
        None => (
            s.from.x + (s.to.x - s.from.x) * t,
            s.from.y + (s.to.y - s.from.y) * t,
            z,
        ),
    }
}

/// How far the move goes in the XY plane (along the arc for G2 and G3).
fn plan_length(s: &Segment) -> f64 {
    match arc_of(s) {
        Some((_, r, a0, a1)) => r * (a1 - a0).abs(),
        None => ((s.to.x - s.from.x).powi(2) + (s.to.y - s.from.y).powi(2)).sqrt(),
    }
}

/// Makes every warning an alert: for a flow that uses the exit code as the barrier before the machine.
pub fn strict(findings: &mut [Finding]) {
    for f in findings.iter_mut() {
        f.level = Level::Alert;
    }
}

/// Runs every check on the trace. The findings come in the order of the program; the diagnostics of the reader become findings too.
pub fn check(trace: &Trace, limits: &Limits) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    for d in &trace.diagnostics {
        // another work origin is told by `add_origin_changes`, with what it means for the table and the clamps
        if d.code == codes::ORIGIN_CHANGED
            || limits.ignore_codes.iter().any(|c| c.as_str() == d.code)
        {
            continue;
        }
        match d.severity {
            Severity::Info => {}
            Severity::Warning => out.push(Finding {
                line: d.line,
                level: Level::Warning,
                fact: Some(Fact::Reader {
                    code: d.code,
                    error: false,
                    hint: false,
                }),
                message: format!("the reader says: {} [{}]", d.message, d.code),
            }),
            Severity::Error => out.push(Finding {
                line: d.line,
                level: Level::Alert,
                fact: Some(Fact::Reader {
                    code: d.code,
                    error: true,
                    hint: false,
                }),
                message: format!(
                    "the reader could not understand it: {} [{}]",
                    d.message, d.code
                ),
            }),
        }
    }
    // the reader already says "no feed" for the lines it saw (or the user silenced that code): the check below only adds what the reader did not say
    let feed_told: std::collections::HashSet<usize> = trace
        .diagnostics
        .iter()
        .filter(|d| d.code == codes::FEED_MISSING)
        .map(|d| d.line)
        .collect();
    let feed_ignored = limits
        .ignore_codes
        .iter()
        .any(|c| c.as_str() == codes::FEED_MISSING);
    for s in &trace.segments {
        let rapid = matches!(s.motion, Motion::Rapid);
        let lo = s.from.z.min(s.to.z);
        if rapid
            && lo < limits.surface_z - EPS
            && (s.from.x != s.to.x || s.from.y != s.to.y || s.to.z < s.from.z)
        {
            out.push(Finding { line: s.line, level: Level::Alert, fact: Some(Fact::RapidIntoMaterial { z: format!("{lo:.3}"), surface: format!("{:.3}", limits.surface_z) }), message: format!("a rapid move (G0) goes into the material: Z {:.3} is below the surface ({:.3})", lo, limits.surface_z) });
        }
        if !rapid && !s.spindle_on && lo < limits.surface_z - EPS {
            out.push(Finding {
                line: s.line,
                level: Level::Warning,
                fact: Some(Fact::SpindleOff),
                message: "it cuts with the spindle off".into(),
            });
        }
        if !rapid && s.feed <= 0.0 && !feed_ignored && !feed_told.contains(&s.line) {
            out.push(Finding {
                line: s.line,
                level: Level::Warning,
                fact: Some(Fact::NoFeed),
                message: "a cutting move has no feed in the program (the default feed is used)"
                    .into(),
            });
        }
        if let Some(max) = limits.max_feed_mm_min {
            if !rapid && s.feed > max {
                out.push(Finding {
                    line: s.line,
                    level: Level::Warning,
                    fact: Some(Fact::FeedAbove {
                        feed: format!("{:.0}", s.feed),
                        max: format!("{max:.0}"),
                    }),
                    message: format!(
                        "the feed {:.0} mm/min is above the limit of {:.0}",
                        s.feed, max
                    ),
                });
            }
        }
        if let Some(max) = limits.max_plunge_mm_min {
            let down = s.from.z - s.to.z;
            if !rapid && down > EPS && plan_length(s) <= down && s.feed > max {
                out.push(Finding {
                    line: s.line,
                    level: Level::Warning, fact: Some(Fact::PlungeAbove { down: format!("{down:.3}"), feed: format!("{:.0}", s.feed), max: format!("{max:.0}") }),
                    message: format!(
                        "the plunge of {down:.3} mm goes down at {:.0} mm/min, above the plunge limit of {max:.0}",
                        s.feed
                    ),
                });
            }
        }
        if let Some(min_z) = limits.min_z {
            if lo < min_z - EPS {
                out.push(Finding {
                    line: s.line,
                    level: Level::Alert,
                    fact: Some(Fact::BelowMinZ {
                        z: format!("{lo:.3}"),
                        min: format!("{min_z:.3}"),
                    }),
                    message: format!("Z {lo:.3} is below the lowest Z of the machine ({min_z:.3})"),
                });
            }
        }
        if let Some((w, d)) = limits.table {
            // the ends, and for an arc the points along it and the farthest ones of its circle: an arc can leave the table with both ends inside
            let steps = if arc_of(s).is_some() { 64 } else { 1 };
            let outside = (0..=steps)
                .map(|k| {
                    let (x, y, _) = point_at(s, k as f64 / steps as f64);
                    (x, y)
                })
                .chain(arc_extremes(s))
                .find(|&(x, y)| x < -EPS || y < -EPS || x > w + EPS || y > d + EPS);
            if let Some((x, y)) = outside {
                out.push(Finding {
                    line: s.line,
                    level: Level::Alert,
                    fact: Some(Fact::OutsideTable {
                        x: format!("{x:.3}"),
                        y: format!("{y:.3}"),
                        width: format!("{w}"),
                        depth: format!("{d}"),
                    }),
                    message: format!("({x:.3}, {y:.3}) is outside the table of {w} x {d} mm"),
                });
            }
        }
        for hit in hits(s, &limits.clamps, limits.tool_diameter_mm) {
            let (x, y) = (hit.x, hit.y);
            out.push(Finding { line: s.line, level: Level::Alert, fact: Some(Fact::OverClamp { number: hit.clamp.to_string(), x: format!("{x:.2}"), y: format!("{y:.2}"), height: format!("{:.2}", hit.height_mm) }), message: format!("the head passes over the clamp {} at ({x:.2}, {y:.2}) with Z below its height {:.2}", hit.clamp, hit.height_mm) });
        }
    }
    // how the program ends: where the tool is left and whether the program is closed
    if let Some(last) = trace.segments.last() {
        if let Some(z) = limits.end_z {
            if last.to.z < z - EPS {
                out.push(Finding {
                    line: last.line,
                    level: Level::Warning,
                    fact: Some(Fact::EndsLow {
                        z: format!("{:.3}", last.to.z),
                        end: format!("{z:.3}"),
                    }),
                    message: format!(
                        "the program ends with the tool at Z {:.3}, below the end height of {z:.3}",
                        last.to.z
                    ),
                });
            }
        }
        if limits.require_end && !trace.ended {
            out.push(Finding {
                line: last.line,
                level: Level::Warning,
                fact: Some(Fact::NoEnd),
                message: "the program does not end with M2 or M30".into(),
            });
        }
    }
    // the notices of the reader were collected first: put every finding in the order of the program (a stable sort keeps the order inside a line)
    out.sort_by_key(|f| f.line);
    out.dedup_by(|a, b| a.line == b.line && a.message == b.message);
    out
}

/// Whether a program read with the GRBL dialect is surely one for a 3D printer: it has a temperature code (`M104`, `M109`, `M140` or `M190`) with
/// its `S` or `R` value, a move with an extruder word (`E` on a `G0` to `G3`), and nothing that drives a spindle or changes a tool (`M3`, `M4`,
/// `M6`). One sign alone is not enough: `M104` may be a macro of the user on a CNC controller, and `E` a word of something else.
pub fn is_printer_program(program: &Program) -> bool {
    let (mut temperature, mut extrusion) = (false, false);
    for block in &program.blocks {
        let has = |letter: char, values: &[f64]| {
            block
                .words
                .iter()
                .any(|w| w.letter == letter && values.contains(&w.value))
        };
        if has('M', &[3.0, 4.0, 6.0]) {
            return false;
        }
        temperature |= has('M', &[104.0, 109.0, 140.0, 190.0])
            && (block.get('S').is_some() || block.get('R').is_some());
        extrusion |= has('G', &[0.0, 1.0, 2.0, 3.0]) && block.get('E').is_some();
    }
    temperature && extrusion
}

/// Reads a program with the dialect that was chosen. With none chosen it is read as GRBL, unless it is surely a program for a 3D printer
/// ([`is_printer_program`]): then it is read as Marlin and the second value is `true`, so that the person is told.
pub fn parse_program(
    bytes: &[u8],
    chosen: Option<Dialect>,
    limits: &InputLimits,
) -> Result<(Program, bool), InputError> {
    let program = parse_bytes_with(bytes, chosen.unwrap_or(Dialect::Grbl), limits)?;
    if chosen.is_none() && is_printer_program(&program) {
        return Ok((parse_bytes_with(bytes, Dialect::Marlin, limits)?, true));
    }
    Ok((program, false))
}

/// What is added to the first finding of the reader when a program read with the GRBL dialect carries what a program for a Marlin printer does.
const MARLIN_HINT: &str = "; this looks like a program for a Marlin printer: choose the Marlin dialect (--dialect marlin, or the dialect list of the window)";

/// Says how to read a program for a Marlin printer that was read with the GRBL dialect (an extruder word `E` or a temperature code `M104`, `M109`, `M140` or `M190`): the
/// first finding of the reader about such a word or code says which dialect to choose. No finding is added and no level changes, so the exit code is the same.
pub fn add_dialect_hint(findings: &mut [Finding], program: &Program) {
    if program.dialect != Dialect::Grbl {
        return;
    }
    let marlin = program.blocks.iter().any(|b| {
        b.words.iter().any(|w| {
            w.letter == 'E' || (w.letter == 'M' && [104.0, 109.0, 140.0, 190.0].contains(&w.value))
        })
    });
    if !marlin {
        return;
    }
    let tags = [codes::UNKNOWN_WORD, codes::UNKNOWN_M_CODE].map(|c| format!("[{c}]"));
    if let Some(f) = findings
        .iter_mut()
        .find(|f| tags.iter().any(|t| f.message.ends_with(t.as_str())))
    {
        f.message.push_str(MARLIN_HINT);
        if let Some(Fact::Reader { hint, .. }) = &mut f.fact {
            *hint = true;
        }
    }
}

/// Adds what [`check`] cannot tell from the moves alone: a cut with `M3` or `M4` in force and the speed at 0, where the spindle does not turn. It is an alert when the program wrote
/// that speed (`S0`), and a warning when no `S` has been given by that line: GRBL leaves the spindle at 0 then, another controller may keep the speed of an earlier job. In the laser mode
/// `S0` is the laser off, which [`check`] tells as a cut with the spindle off. A tool change with the spindle on, or with the tool below the
/// surface, is told here too ([`add_tool_changes`]).
pub fn add_spindle_speed(
    findings: &mut Vec<Finding>,
    program: &Program,
    trace: &Trace,
    surface_z: f64,
) {
    add_tool_changes(findings, program, trace, surface_z);
    // the first line with a speed the reader takes (a negative one is ignored by it)
    let given = program
        .blocks
        .iter()
        .find(|b| b.get('S').is_some_and(|s| s >= 0.0))
        .map(|b| b.line);
    for s in &trace.segments {
        let cuts = !matches!(s.motion, Motion::Rapid) && s.from.z.min(s.to.z) < surface_z - EPS;
        if !cuts || !s.spindle_on || s.spindle_speed > 0.0 {
            continue;
        }
        let (level, fact, message) = if given.is_some_and(|line| line <= s.line) {
            (
                Level::Alert,
                Fact::SpeedZero,
                "it cuts with the spindle at speed 0 (S0)",
            )
        } else {
            (
                Level::Warning,
                Fact::NoSpeed,
                "it cuts with no spindle speed: M3 or M4 with no S leaves the spindle stopped in GRBL",
            )
        };
        findings.push(Finding {
            line: s.line,
            level,
            fact: Some(fact),
            message: message.into(),
        });
    }
    // in the order of the program; one line that is many moves (a drilling cycle) says it once
    findings.sort_by_key(|f| f.line);
    findings.dedup_by(|a, b| a.line == b.line && a.message == b.message);
}

/// A tool change (`M6`) with the spindle on, or with the tool below the surface: both are alerts. GRBL does not take `M6` at all, which is a warning
/// (told once) for a program read with that dialect.
fn add_tool_changes(findings: &mut Vec<Finding>, program: &Program, trace: &Trace, surface_z: f64) {
    let mut on = false;
    let mut refused_told = false;
    for block in &program.blocks {
        if has_word(block, 'M', 3.0) || has_word(block, 'M', 4.0) {
            on = true;
        }
        if has_word(block, 'M', 5.0) {
            on = false;
        }
        if has_word(block, 'M', 6.0) {
            if program.dialect == Dialect::Grbl && !refused_told {
                refused_told = true;
                findings.push(Finding {
                    line: block.line,
                    level: Level::Warning,
                    fact: Some(Fact::ToolChangeUnsupported),
                    message: "GRBL does not take M6: it stops with an error there, unless the program that sends the file changes the tool itself".into(),
                });
            }
            if on {
                findings.push(Finding {
                    line: block.line,
                    level: Level::Alert,
                    fact: Some(Fact::ToolChange { running: true }),
                    message: "the tool is changed (M6) with the spindle on".into(),
                });
            }
            let before = trace.segments.iter().rev().find(|s| s.line < block.line);
            if before.is_some_and(|s| s.to.z < surface_z - EPS) {
                findings.push(Finding {
                    line: block.line,
                    level: Level::Alert,
                    fact: Some(Fact::ToolChange { running: false }),
                    message: "the tool is changed (M6) while it is below the surface".into(),
                });
            }
        }
        // nothing after the end of the program is run
        if has_word(block, 'M', 2.0) || has_word(block, 'M', 30.0) {
            break;
        }
    }
}

/// Adds what the moves cannot show: the program changes the origin its positions are measured from. A work coordinate system other than
/// `G54` (`G55` to `G59`) is an alert when there is a table or a clamp to compare the positions with, as they are then measured from another
/// point, and a warning otherwise. `G92.1` and `G92.2`, which cancel the offset of `G92`, are warnings. Each is told once, at its first line.
pub fn add_origin_changes(findings: &mut Vec<Finding>, program: &Program, limits: &Limits) {
    let level = if limits.table.is_some() || !limits.clamps.is_empty() {
        Level::Alert
    } else {
        Level::Warning
    };
    let mut told: Vec<f64> = Vec::new();
    for block in &program.blocks {
        for word in &block.words {
            if word.letter != 'G' || told.contains(&word.value) {
                continue;
            }
            let (level, fact, message) = if [55.0, 56.0, 57.0, 58.0, 59.0].contains(&word.value) {
                let system = format!("G{}", word.value);
                let message = format!("it selects the work origin {system}: the positions are checked as written, from another origin than G54");
                (level, Fact::OtherOrigin { system }, message)
            } else if [92.1, 92.2].contains(&word.value) {
                let code = format!("G{}", word.value);
                let message = format!("{code} cancels the offset of G92: the machine may move from another origin than the one checked");
                (Level::Warning, Fact::OffsetCancelled { code }, message)
            } else {
                continue;
            };
            told.push(word.value);
            findings.push(Finding {
                line: block.line,
                level,
                fact: Some(fact),
                message,
            });
        }
        // nothing after the end of the program is run
        if has_word(block, 'M', 2.0) || has_word(block, 'M', 30.0) {
            break;
        }
    }
    findings.sort_by_key(|f| f.line);
}

/// Adds what the moves alone do not show: a spindle or a laser that is on where nothing moves. At the end of a program with no `M5`, `M2` or `M30` it stays on (an alert for a
/// laser, a warning for a spindle). With `laser`, a wait (`G4`) or a pause (`M0`, `M1`) at constant power (`M3` with `S` above 0) burns one spot and is an alert.
pub fn add_left_on(findings: &mut Vec<Finding>, program: &Program, laser: bool) {
    // the spindle: `Some(true)` at constant power (M3), `Some(false)` with M4
    let mut on: Option<bool> = None;
    let mut speed = 0.0_f64;
    let mut last = 0;
    for block in &program.blocks {
        last = block.line;
        let has = |letter: char, value: f64| {
            block
                .words
                .iter()
                .any(|w| w.letter == letter && w.value == value)
        };
        if let Some(s) = block.get('S').filter(|s| *s >= 0.0) {
            speed = s;
        }
        if has('M', 3.0) {
            on = Some(true);
        }
        if has('M', 4.0) {
            on = Some(false);
        }
        if has('M', 5.0) {
            on = None;
        }
        if laser && on == Some(true) && speed > 0.0 {
            let what = if has('G', 4.0) {
                Some("waits (G4)")
            } else if has('M', 0.0) || has('M', 1.0) {
                Some("pauses (M0 or M1)")
            } else {
                None
            };
            if let Some(what) = what {
                findings.push(Finding {
                    line: block.line,
                    level: Level::Alert, fact: Some(Fact::LaserSpot { pause: what.starts_with("pauses") }),
                    message: format!(
                        "the program {what} with the laser on at constant power (M3): it burns one spot"
                    ),
                });
            }
        }
        // the end of the program stops the spindle; what comes after is told by the reader
        if has('M', 2.0) || has('M', 30.0) {
            on = None;
            break;
        }
    }
    if on.is_some() && (!laser || speed > 0.0) {
        let (level, tool) = if laser {
            (Level::Alert, "laser")
        } else {
            (Level::Warning, "spindle")
        };
        findings.push(Finding {
            line: last,
            level,
            fact: Some(Fact::LeftOn { laser }),
            message: format!("the program ends with the {tool} on: no M5, M2 or M30"),
        });
    }
    findings.sort_by_key(|f| f.line);
}

/// The largest number of a cutter (`D`) or of a tool length (`H`), and the largest diameter or length, in millimetres.
pub const MAX_TOOL_NUMBER: u32 = 99_999;
pub const MAX_TOOL_MM: f64 = 1000.0;

/// What the person says the controller that runs the program can do, with its tool tables. Everything is off until it is said: GRBL itself has no
/// drilling cycles, no cutter compensation (`G41`, `G42`) and no tool length offset by number (`G43 H`). The one exception is the drilling cycles
/// of a program read with the PlanetCNC dialect, which are followed with nothing said.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Machining {
    /// Follow the drilling cycles `G81`, `G82` and `G83` as the moves they stand for.
    pub cycles: bool,
    /// The cutters of `G41`/`G42`: the number of the `D` word and the diameter in millimetres.
    pub cutters: Vec<(u32, f64)>,
    /// The tool lengths of `G43`: the number of the `H` word and the length of the tool below its holder in millimetres.
    pub lengths: Vec<(u32, f64)>,
}

impl Machining {
    /// Whether the drilling cycles of a program read with `dialect` are followed: the PlanetCNC controller has them, so there is nothing to say.
    pub fn follows_cycles(&self, dialect: Dialect) -> bool {
        self.cycles || dialect == Dialect::PlanetCnc
    }
}

/// Adds a tool written as `NUMBER,MILLIMETRES` to a table; a number that is there already is refused.
pub fn add_tool(table: &mut Vec<(u32, f64)>, text: &str) -> Result<(), String> {
    let entry = text.split_once(',').and_then(|(n, mm)| {
        let n = n.trim().parse::<u32>().ok()?;
        let mm = mm.trim().parse::<f64>().ok()?;
        (n <= MAX_TOOL_NUMBER && mm > 0.0 && mm <= MAX_TOOL_MM).then_some((n, mm))
    });
    let Some((n, mm)) = entry else {
        return Err(format!(
            "'{text}' is not a tool: write NUMBER,MILLIMETRES with a number from 0 to {MAX_TOOL_NUMBER} and more than 0 up to {MAX_TOOL_MM} mm"
        ));
    };
    if table.iter().any(|t| t.0 == n) {
        return Err(format!("the tool {n} is written twice"));
    }
    table.push((n, mm));
    Ok(())
}

/// The moves of a program as they were followed, and the line where the cutter compensation could not be followed.
#[derive(Debug, Clone, PartialEq)]
pub struct Followed {
    pub trace: Trace,
    /// `Some` when `G41`/`G42` could not be followed: the moves are then the programmed ones without the lines of the compensation, so
    /// they are not the path of the tool.
    pub refused: Option<usize>,
}

/// A number of a word that is a whole number of a tool.
fn tool_number(v: Option<f64>) -> Option<u32> {
    v.filter(|v| *v >= 0.0 && v.fract() == 0.0 && *v <= f64::from(MAX_TOOL_NUMBER))
        .map(|v| v as u32)
}

fn length_of(table: &[(u32, f64)], n: u32) -> Option<f64> {
    table.iter().find(|t| t.0 == n).map(|t| t.1)
}

fn has_word(block: &eh3d_parser_gcode::Block, letter: char, value: f64) -> bool {
    block
        .words
        .iter()
        .any(|w| w.letter == letter && w.value == value)
}

/// The program without the `G43` of the lines whose `H` is in the table of lengths: with the offset known the heights of the program are the
/// heights of the tip of the tool, so the reader has nothing to say about them.
fn without_known_offsets<'a>(program: &'a Program, lengths: &[(u32, f64)]) -> Cow<'a, Program> {
    let known = |b: &eh3d_parser_gcode::Block| {
        has_word(b, 'G', 43.0)
            && tool_number(b.get('H')).is_some_and(|h| length_of(lengths, h).is_some())
    };
    if !program.blocks.iter().any(known) {
        return Cow::Borrowed(program);
    }
    let mut copy = program.clone();
    for block in &mut copy.blocks {
        if known(block) {
            block
                .words
                .retain(|w| !(w.letter == 'G' && w.value == 43.0));
        }
    }
    Cow::Owned(copy)
}

/// Walks a program with what the person said of the controller. With nothing said it is [`interpret_with`].
pub fn follow(program: &Program, laser: bool, machining: &Machining) -> Followed {
    let options = InterpretOptions { s0_is_off: laser };
    let read = without_known_offsets(program, &machining.lengths);
    let compensates = program
        .blocks
        .iter()
        .any(|b| has_word(b, 'G', 41.0) || has_word(b, 'G', 42.0));
    if compensates && !machining.cutters.is_empty() {
        let mut table = ToolTable::new();
        for &(d, diameter) in &machining.cutters {
            table.set_diameter(d, diameter);
        }
        return match interpret_compensated(&read, &options, &table) {
            Ok(trace) => Followed {
                trace,
                refused: None,
            },
            Err(why) => {
                let mut trace = interpret_with(&read, &options);
                trace
                    .diagnostics
                    .retain(|d| d.code != codes::CUTTER_COMPENSATION_UNSUPPORTED);
                let line = why
                    .iter()
                    .find(|d| d.severity == Severity::Error)
                    .or_else(|| why.first())
                    .map_or(0, |d| d.line);
                for d in why {
                    if !trace.diagnostics.contains(&d) {
                        trace.diagnostics.push(d);
                    }
                }
                Followed {
                    trace,
                    refused: Some(line),
                }
            }
        };
    }
    let trace = if machining.follows_cycles(program.dialect) {
        interpret_with_cycles(&read, &options, &CycleOptions::default())
    } else {
        interpret_with(&read, &options)
    };
    Followed {
        trace,
        refused: None,
    }
}

/// Adds what [`follow`] and the table of tool lengths say: a compensation that could not be followed, and, with lengths, a `G43` that does not
/// agree with the table or with the tool that is loaded, a move in Z after a tool change with no `G43`, and a cut deeper than the tool is long.
pub fn add_machining(
    findings: &mut Vec<Finding>,
    program: &Program,
    followed: &Followed,
    surface_z: f64,
    machining: &Machining,
) {
    if let Some(line) = followed.refused {
        findings.push(Finding {
            line,
            level: Level::Alert,
            fact: Some(Fact::CompensationRefused),
            message: "the cutter compensation cannot be followed, so the path of the tool was not checked".into(),
        });
    }
    if !machining.lengths.is_empty() {
        add_lengths(
            findings,
            program,
            &followed.trace,
            surface_z,
            &machining.lengths,
        );
    }
    findings.sort_by_key(|f| f.line);
}

/// What the moves of one line do in Z.
#[derive(Clone, Copy)]
struct LineMoves {
    /// A cut, or a move that changes Z.
    matters: bool,
    /// The lowest Z of the cuts of the line.
    lowest_cut: f64,
}

fn add_lengths(
    findings: &mut Vec<Finding>,
    program: &Program,
    trace: &Trace,
    surface_z: f64,
    lengths: &[(u32, f64)],
) {
    let mut moves: HashMap<usize, LineMoves> = HashMap::new();
    for s in &trace.segments {
        let cut = !matches!(s.motion, Motion::Rapid);
        let m = moves.entry(s.line).or_insert(LineMoves {
            matters: false,
            lowest_cut: f64::INFINITY,
        });
        m.matters |= cut || s.from.z != s.to.z;
        if cut {
            m.lowest_cut = m.lowest_cut.min(s.from.z.min(s.to.z));
        }
    }
    let mut tell = |line: usize, level: Level, fact: Fact, message: String| {
        findings.push(Finding {
            line,
            level,
            fact: Some(fact),
            message,
        });
    };
    let (mut selected, mut loaded, mut active) = (None, None, None);
    // a tool was changed and no offset was given yet
    let mut pending = false;
    for block in &program.blocks {
        let line = block.line;
        if let Some(t) = tool_number(block.get('T')) {
            selected = Some(t);
        }
        if has_word(block, 'M', 6.0) {
            loaded = selected;
            active = None;
            pending = true;
        }
        if has_word(block, 'G', 49.0) {
            active = None;
        }
        if has_word(block, 'G', 43.1) {
            active = None;
            pending = false;
        }
        if has_word(block, 'G', 44.0) {
            active = None;
            pending = false;
            tell(line, Level::Alert, Fact::LengthNegative, "G44 applies the tool length offset the other way round: the tool would be off by twice its length".into());
        }
        if has_word(block, 'G', 43.0) {
            pending = false;
            active = None;
            match tool_number(block.get('H')) {
                None => tell(
                    line,
                    Level::Alert,
                    Fact::LengthNoH,
                    "G43 has no H word: the controller does not know which length to apply".into(),
                ),
                Some(h) => {
                    match length_of(lengths, h) {
                        None => tell(
                            line,
                            Level::Alert,
                            Fact::LengthUnknown { h: h.to_string() },
                            format!("G43 H{h}: the table of tool lengths has no tool {h}"),
                        ),
                        Some(_) => {
                            active = Some(h);
                            if let Some(t) = loaded.filter(|t| *t != h) {
                                tell(
                                line,
                                Level::Warning,
                                Fact::LengthOtherTool {
                                    h: h.to_string(),
                                    tool: t.to_string(),
                                },
                                format!("G43 H{h} applies the length of another tool: T{t} is loaded"),
                            );
                            }
                        }
                    }
                }
            }
        }
        let Some(m) = moves.get(&line) else {
            continue;
        };
        if pending && m.matters {
            pending = false;
            tell(
                line,
                Level::Alert,
                Fact::NoLengthAfterChange,
                "the program moves in Z or cuts after a tool change with no G43: the heights belong to the tool before".into(),
            );
        }
        let depth = surface_z - m.lowest_cut;
        let length = active
            .or(loaded)
            .or(selected)
            .and_then(|n| length_of(lengths, n));
        if let Some(length) = length {
            if depth > length + EPS {
                tell(
                    line,
                    Level::Alert,
                    Fact::DeeperThanTool {
                        depth: format!("{depth:.3}"),
                        length: format!("{length:.3}"),
                    },
                    format!("the cut goes {depth:.3} mm below the surface, more than the {length:.3} mm of the tool: its holder would go into the material"),
                );
            }
        }
    }
}

/// How many notices of the reader were left out because their code is in `ignore_codes`.
pub fn omitted(trace: &Trace, limits: &Limits) -> usize {
    trace
        .diagnostics
        .iter()
        .filter(|d| d.severity != Severity::Info && d.code != codes::ORIGIN_CHANGED)
        .filter(|d| limits.ignore_codes.iter().any(|c| c.as_str() == d.code))
        .count()
}

/// What the program leaves unsaid or does that its moves alone do not show: a move before the units (`G20`, `G21`) or the distance mode (`G90`,
/// `G91`) are written, a rapid sideways at the height of the surface or below the safe height, a move above the highest Z of the machine and a call
/// of a subprogram (`M98`), whose moves are not checked.
pub fn add_move_doubts(
    findings: &mut Vec<Finding>,
    program: &Program,
    trace: &Trace,
    limits: &Limits,
) {
    let mut tell = |line: usize, level: Level, fact: Fact, message: String| {
        findings.push(Finding {
            line,
            level,
            fact: Some(fact),
            message,
        });
    };
    if let Some(first) = trace.segments.first() {
        let said = |values: [f64; 2]| {
            program
                .blocks
                .iter()
                .filter(|b| b.line <= first.line)
                .any(|b| values.iter().any(|v| has_word(b, 'G', *v)))
        };
        if !said([20.0, 21.0]) {
            tell(first.line, Level::Warning, Fact::NoUnits, "the program moves before it says its units (G20 or G21): millimetres are assumed, the machine uses what was left active".into());
        }
        if !said([90.0, 91.0]) {
            tell(first.line, Level::Warning, Fact::NoDistanceMode, "the program moves before it says G90 or G91: absolute positions from X0 Y0 Z0 are assumed, the machine uses what was left active".into());
        }
    }
    // until a Z word of an earlier line the height the tool starts from is not known
    let z_given = program
        .blocks
        .iter()
        .find(|b| b.get('Z').is_some())
        .map(|b| b.line);
    for s in &trace.segments {
        let lo = s.from.z.min(s.to.z);
        let hi = s.from.z.max(s.to.z);
        if let Some(max) = limits.max_z {
            if hi > max + EPS {
                let message = format!("Z {hi:.3} is above the highest Z of the machine ({max:.3})");
                let fact = Fact::AboveMaxZ {
                    z: format!("{hi:.3}"),
                    max: format!("{max:.3}"),
                };
                tell(s.line, Level::Alert, fact, message);
            }
        }
        let sideways = s.from.x != s.to.x || s.from.y != s.to.y;
        if !matches!(s.motion, Motion::Rapid)
            || !sideways
            || !z_given.is_some_and(|line| line < s.line)
            || lo < limits.surface_z - EPS
        {
            // below the surface is already an alert of `check`
            continue;
        }
        if lo <= limits.surface_z + EPS {
            let message = format!("a rapid move (G0) runs sideways at the height of the surface (Z {lo:.3}): it touches the material");
            let fact = Fact::RapidAtSurface {
                z: format!("{lo:.3}"),
            };
            tell(s.line, Level::Warning, fact, message);
        } else if let Some(safe) = limits.safe_z.filter(|safe| lo < safe - EPS) {
            let message = format!(
                "a rapid move (G0) runs sideways at Z {lo:.3}, below the safe height of {safe:.3}"
            );
            let fact = Fact::BelowSafeZ {
                z: format!("{lo:.3}"),
                safe: format!("{safe:.3}"),
            };
            tell(s.line, Level::Warning, fact, message);
        }
    }
    for block in &program.blocks {
        if has_word(block, 'M', 98.0) {
            tell(
                block.line,
                Level::Alert,
                Fact::SubprogramNotChecked,
                "M98 calls a subprogram that is not followed: its moves were not checked".into(),
            );
        }
        if has_word(block, 'M', 2.0) || has_word(block, 'M', 30.0) {
            break;
        }
    }
    findings.sort_by_key(|f| f.line);
    findings.dedup_by(|a, b| a.line == b.line && a.message == b.message);
}

/// A program with no move gives the checks nothing to look at: finding nothing in it is not a pass. Added only when nothing else was found.
pub fn add_nothing_checked(findings: &mut Vec<Finding>, trace: &Trace) {
    if trace.segments.is_empty() && findings.is_empty() {
        findings.push(Finding {
            line: 0,
            level: Level::Warning,
            fact: Some(Fact::NoMove),
            message: "inconclusive: the program has no move, so nothing was checked".into(),
        });
    }
}

/// Whether the only thing there is to say is that there was nothing to check.
pub fn only_nothing_checked(findings: &[Finding]) -> bool {
    matches!(findings, [f] if f.fact == Some(Fact::NoMove))
}

/// `inconclusive_exit_zero` in the text of a settings file: yes gives the exit code 0 back to a check that is only inconclusive. Off when the file does not say it; the other
/// lines of the file are left alone, and a value that is not yes or no is an error that names its line.
pub fn inconclusive_exit_zero(text: &str) -> Result<bool, String> {
    let mut set = false;
    for (n, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "inconclusive_exit_zero" {
            set = match value.trim().to_ascii_lowercase().as_str() {
                "yes" | "true" | "on" | "1" => true,
                "no" | "false" | "off" | "0" => false,
                other => {
                    return Err(format!(
                        "line {}: inconclusive_exit_zero '{other}' must be yes or no",
                        n + 1
                    ))
                }
            };
        }
    }
    Ok(set)
}

pub fn has_alerts(findings: &[Finding]) -> bool {
    findings.iter().any(|f| f.level == Level::Alert)
}

/// The smallest and the largest corner of a box, each as X, Y and Z.
pub type Corners = ((f64, f64, f64), (f64, f64, f64));

/// What a program is made of, in numbers: how many moves of each kind, the box that everything that moved fits in, the tools it selects and the range of the cutting feeds.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub rapid_moves: usize,
    pub straight_cuts: usize,
    pub arcs: usize,
    /// The smallest and the largest corner of everything that moved (`None` when nothing moved).
    pub extent: Option<Corners>,
    /// The numbers of the tools the program selects, from the smallest, once each.
    pub tools: Vec<u32>,
    /// The slowest and the fastest feed of the cutting moves that have one (`None` when none has).
    pub feed_range: Option<(f64, f64)>,
}

/// The summary of a trace.
pub fn summary(trace: &Trace) -> Summary {
    let mut s = Summary {
        rapid_moves: 0,
        straight_cuts: 0,
        arcs: 0,
        extent: None,
        tools: Vec::new(),
        feed_range: None,
    };
    for seg in &trace.segments {
        match seg.motion {
            Motion::Rapid => s.rapid_moves += 1,
            Motion::Linear => s.straight_cuts += 1,
            Motion::ArcCw { .. } | Motion::ArcCcw { .. } => s.arcs += 1,
        }
        if let Some(t) = seg.tool {
            if !s.tools.contains(&t) {
                s.tools.push(t);
            }
        }
        if !matches!(seg.motion, Motion::Rapid) && seg.feed > 0.0 {
            s.feed_range = Some(match s.feed_range {
                Some((lo, hi)) => (lo.min(seg.feed), hi.max(seg.feed)),
                None => (seg.feed, seg.feed),
            });
        }
    }
    s.tools.sort_unstable();
    if !trace.segments.is_empty() {
        s.extent = Some((
            (trace.min.x, trace.min.y, trace.min.z),
            (trace.max.x, trace.max.y, trace.max.z),
        ));
    }
    s
}

/// A text as a JSON string, with its quotes.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub(crate) fn json_number(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".into()
    }
}

/// What `check --json` prints: one JSON object with the moves, the lengths, the times, the extent, the tools, the range of the feeds and the findings (line, level and message
/// of each). The times are in seconds; `waits_s` is the time of the `G4` waits, which is not in `total_s`.
pub fn check_json(
    trace: &Trace,
    total_s: f64,
    cutting_s: f64,
    rapid_s: f64,
    waits_s: f64,
    findings: &[Finding],
) -> String {
    let s = summary(trace);
    let extent = match s.extent {
        Some((lo, hi)) => format!(
            "{{\"min\":[{},{},{}],\"max\":[{},{},{}]}}",
            json_number(lo.0),
            json_number(lo.1),
            json_number(lo.2),
            json_number(hi.0),
            json_number(hi.1),
            json_number(hi.2)
        ),
        None => "null".into(),
    };
    let feeds = match s.feed_range {
        Some((lo, hi)) => format!("[{},{}]", json_number(lo), json_number(hi)),
        None => "null".into(),
    };
    let tools: Vec<String> = s.tools.iter().map(|t| t.to_string()).collect();
    let items: Vec<String> = findings
        .iter()
        .map(|f| {
            format!(
                "{{\"line\":{},\"level\":{},\"message\":{}}}",
                f.line,
                json_string(if f.level == Level::Alert {
                    "alert"
                } else {
                    "warning"
                }),
                json_string(&f.message)
            )
        })
        .collect();
    format!(
        "{{\"moves\":{},\"rapid_moves\":{},\"straight_cuts\":{},\"arcs\":{},\"cutting_mm\":{},\"rapid_mm\":{},\"total_s\":{},\"cutting_s\":{},\"rapid_s\":{},\"waits_s\":{},\"extent\":{},\"tools\":[{}],\"feed_range\":{},\"ended\":{},\"findings\":[{}]}}",
        trace.segments.len(),
        s.rapid_moves,
        s.straight_cuts,
        s.arcs,
        json_number(trace.cutting_length_mm),
        json_number(trace.rapid_length_mm),
        json_number(total_s),
        json_number(cutting_s),
        json_number(rapid_s),
        json_number(waits_s),
        extent,
        tools.join(","),
        feeds,
        trace.ended,
        items.join(",")
    )
}
