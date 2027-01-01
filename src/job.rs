// =============================================================================
// EH3D-CAM-DEBUGGER - src/job.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The removal of material as a command (`CDBG-028`): the block of material, the cutter and the part given as numbers of the command line, the program carved into the heightfield of
//! `crate::removal` and the result told as text. The part is a flat one at a given height (the board of a pocket or of a facing), which is what a command line can say; a part of any
//! shape is the work of the window and of the project, not of this module. The 3D view of the window is not here: only the numbers.

use crate::checks::{json_number, Collision};
use crate::removal::{Comparison, Cutter, Shape, Stock, StockSpec};
use eh3d_parser_gcode::{Motion, Trace};

/// The cell of a stock when the command does not say, in millimetres.
pub const DEFAULT_CELL_MM: f64 = 0.5;
/// How close two heights are to be the same, when the command does not say, in millimetres.
pub const DEFAULT_TOLERANCE_MM: f64 = 0.01;

/// What a removal needs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RemovalJob {
    pub spec: StockSpec,
    pub cutter: Cutter,
    /// Whether the rapids and the moves with the spindle off carve too (a head that crosses the material).
    pub rapids: bool,
    /// The height of a flat part to compare with; `None` only works out what was removed.
    pub part_z_mm: Option<f64>,
    pub tolerance_mm: f64,
    /// How far below the bottom of the stock a cut may go (a cut through the board), in millimetres.
    pub through_mm: f64,
}

/// What a removal worked out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RemovalResult {
    pub moves: usize,
    pub samples: u64,
    pub cells: (usize, usize),
    pub removed_mm3: f64,
    pub lowest_mm: f64,
    pub comparison: Option<Comparison>,
    /// How far the deepest cut over the stock goes below its bottom, in millimetres (0 when none goes further than allowed).
    pub below_stock_mm: f64,
}

/// How far below the bottom of the stock the moves that carve go, where they pass over it: the heights of the stock stop at its bottom, and would
/// not show it.
fn below_stock(trace: &Trace, job: &RemovalJob) -> f64 {
    let s = &job.spec;
    let r = job.cutter.diameter_mm / 2.0;
    let mut deepest = 0.0_f64;
    for m in &trace.segments {
        if !job.rapids && (matches!(m.motion, Motion::Rapid) || !m.spindle_on) {
            continue;
        }
        let over = m.from.x.max(m.to.x) + r >= s.x0_mm
            && m.from.x.min(m.to.x) - r <= s.x0_mm + s.width_mm
            && m.from.y.max(m.to.y) + r >= s.y0_mm
            && m.from.y.min(m.to.y) - r <= s.y0_mm + s.depth_mm;
        if over {
            deepest = deepest.max(s.bottom_z_mm - m.from.z.min(m.to.z));
        }
    }
    if deepest > job.through_mm + job.tolerance_mm {
        deepest
    } else {
        0.0
    }
}

fn number(text: &str, what: &str) -> Result<f64, String> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("{what} '{text}' is not a number"))
}

/// A block of material from `X0,Y0,WIDTH,DEPTH,TOP,BOTTOM` and the side of a cell; the numbers are checked by the grid of the removal.
pub fn parse_stock(text: &str, cell_mm: f64) -> Result<StockSpec, String> {
    let v: Vec<f64> = text
        .split(',')
        .map(|p| number(p, "--stock"))
        .collect::<Result<_, _>>()?;
    if v.len() != 6 {
        return Err(
            "--stock needs six numbers separated by commas: X0,Y0,WIDTH,DEPTH,TOP,BOTTOM".into(),
        );
    }
    let spec = StockSpec {
        x0_mm: v[0],
        y0_mm: v[1],
        width_mm: v[2],
        depth_mm: v[3],
        top_z_mm: v[4],
        bottom_z_mm: v[5],
        cell_mm,
    };
    spec.grid()?;
    Ok(spec)
}

/// The end of a cutter: `flat`, `ball` or `vee:ANGLE` (the angle between the two sides of a V-bit, in degrees).
pub fn parse_shape(text: &str) -> Result<Shape, String> {
    let t = text.trim().to_ascii_lowercase();
    match t.as_str() {
        "flat" => Ok(Shape::Flat),
        "ball" => Ok(Shape::Ball),
        _ => match t.strip_prefix("vee:") {
            Some(angle) => Ok(Shape::Vee {
                angle_deg: number(angle, "--shape")?,
            }),
            None => Err(format!(
                "--shape '{text}' is not a shape: use flat, ball or vee:ANGLE"
            )),
        },
    }
}

/// Carves the stock with the program and, with a part, compares the two.
pub fn run(trace: &Trace, job: &RemovalJob) -> Result<RemovalResult, String> {
    job.cutter.validate()?;
    if !job.tolerance_mm.is_finite() || job.tolerance_mm < 0.0 {
        return Err("--tolerance must be 0 or more".into());
    }
    if !job.through_mm.is_finite() || job.through_mm < 0.0 {
        return Err("--through must be 0 or more".into());
    }
    // only the cells whose centre is under the cutter are lowered: with bigger cells a path could pass between the centres and carve nothing
    if job.spec.cell_mm > job.cutter.diameter_mm / 2.0 {
        return Err(format!(
            "--cell {} is too big for a tool of {} mm: use at most {}",
            job.spec.cell_mm,
            job.cutter.diameter_mm,
            job.cutter.diameter_mm / 2.0
        ));
    }
    let mut stock = Stock::new(job.spec)?;
    let carved = stock.carve(trace, &job.cutter, job.rapids)?;
    let comparison = match job.part_z_mm {
        Some(z) => {
            if !z.is_finite() {
                return Err("--part-z is not a number".into());
            }
            let part = Stock::from_fn(job.spec, |_, _| z)?;
            Some(stock.compare(&part, job.tolerance_mm)?)
        }
        None => None,
    };
    Ok(RemovalResult {
        moves: carved.moves,
        samples: carved.samples,
        cells: stock.size(),
        removed_mm3: stock.removed_mm3(),
        lowest_mm: stock.lowest_mm(),
        comparison,
        below_stock_mm: below_stock(trace, job),
    })
}

/// The result as text, in English like the rest of the command line.
pub fn text(r: &RemovalResult) -> String {
    let mut out = format!(
        "{} moves carved on a grid of {} x {} cells; {:.3} mm3 of material removed, the lowest point at z {:.3}\n",
        r.moves, r.cells.0, r.cells.1, r.removed_mm3, r.lowest_mm
    );
    match &r.comparison {
        None => out.push_str("no part given: nothing was compared\n"),
        Some(c) => {
            out.push_str(&format!(
                "left to cut: {:.3} mm3 in {} cells; cut too deep: {:.3} mm3 in {} cells, the worst {:.3} mm\n",
                c.left_mm3, c.cells_left, c.overcut_mm3, c.cells_overcut, c.worst_overcut_mm
            ));
        }
    }
    if r.below_stock_mm > 0.0 {
        out.push_str(&format!(
            "ALERT   a cut goes {:.3} mm below the bottom of the stock (--through MM allows a cut through it)\n",
            r.below_stock_mm
        ));
    }
    out
}

/// The most collisions the text of a report lists one by one; the count and the JSON report have them all.
pub const MAX_LISTED: usize = 50;

/// What the report says about the clamps: how many there are, how wide the cutter was taken to be and the moves that hit one.
#[derive(Debug, Clone, PartialEq)]
pub struct ClampReport {
    pub clamps: usize,
    pub tool_diameter_mm: f64,
    pub collisions: Vec<Collision>,
}

/// The part of the text about the clamps; empty when no clamp was given.
pub fn clamp_text(c: &ClampReport) -> String {
    if c.clamps == 0 {
        return String::new();
    }
    let mut out = format!(
        "{} clamp(s), tested with a cutter of {} mm: {} collision(s)\n",
        c.clamps,
        c.tool_diameter_mm,
        c.collisions.len()
    );
    for hit in c.collisions.iter().take(MAX_LISTED) {
        out.push_str(&format!(
            "ALERT   line {}: the {} hits the clamp {} at ({:.2}, {:.2}) below its height {:.2}\n",
            hit.line,
            if hit.rapid { "rapid move" } else { "cut" },
            hit.clamp,
            hit.x,
            hit.y,
            hit.height_mm
        ));
    }
    if c.collisions.len() > MAX_LISTED {
        out.push_str(&format!(
            "and {} more (--json lists them all)\n",
            c.collisions.len() - MAX_LISTED
        ));
    }
    out
}

/// The report of a removal as one JSON object; `comparison` is `null` with no part.
pub fn report_json(r: &RemovalResult, c: &ClampReport) -> String {
    let comparison = match &r.comparison {
        None => "null".to_string(),
        Some(p) => format!(
            "{{\"left_mm3\":{},\"cells_left\":{},\"overcut_mm3\":{},\"cells_overcut\":{},\"worst_overcut_mm\":{}}}",
            json_number(p.left_mm3),
            p.cells_left,
            json_number(p.overcut_mm3),
            p.cells_overcut,
            json_number(p.worst_overcut_mm)
        ),
    };
    let hits: Vec<String> = c
        .collisions
        .iter()
        .map(|h| {
            format!(
                "{{\"line\":{},\"clamp\":{},\"x\":{},\"y\":{},\"height_mm\":{},\"rapid\":{}}}",
                h.line,
                h.clamp,
                json_number(h.x),
                json_number(h.y),
                json_number(h.height_mm),
                h.rapid
            )
        })
        .collect();
    format!(
        "{{\"moves\":{},\"cells\":[{},{}],\"removed_mm3\":{},\"lowest_mm\":{},\"comparison\":{},\"clamps\":{},\"tool_diameter_mm\":{},\"collisions\":[{}],\"below_stock_mm\":{}}}",
        r.moves,
        r.cells.0,
        r.cells.1,
        json_number(r.removed_mm3),
        json_number(r.lowest_mm),
        comparison,
        c.clamps,
        json_number(c.tool_diameter_mm),
        hits.join(","),
        json_number(r.below_stock_mm)
    )
}

/// The exit code of a run with its clamps: 1 with a collision, else the one of the comparison; `strict` makes its warning (3) an alert.
pub fn report_exit_code(r: &RemovalResult, c: &ClampReport, strict: bool) -> u8 {
    match exit_code(r) {
        _ if !c.collisions.is_empty() => 1,
        3 if strict => 1,
        code => code,
    }
}

/// The exit code of a removal: 1 when something was cut below the part, 3 (a warning) when material is left above it, 0 otherwise (and with no part nothing can be said, so 0).
pub fn exit_code(r: &RemovalResult) -> u8 {
    match &r.comparison {
        _ if r.below_stock_mm > 0.0 => 1,
        Some(c) if c.cells_overcut > 0 => 1,
        Some(c) if c.cells_left > 0 => 3,
        _ => 0,
    }
}
