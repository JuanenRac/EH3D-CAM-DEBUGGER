// =============================================================================
// EH3D-CAM-DEBUGGER - src/job.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The removal of material as a command (`CDBG-028`): the block of material, the cutter and the part given as numbers of the command line, the program carved into the heightfield of
//! `crate::removal` and the result told as text. The part is a flat one at a given height (the board of a pocket or of a facing), which is what a command line can say; a part of any
//! shape is the work of the window and of the project, not of this module. The 3D view of the window is not here: only the numbers.

use crate::removal::{Comparison, Cutter, Shape, Stock, StockSpec};
use eh3d_parser_gcode::Trace;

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
    out
}

/// The exit code of a removal: 1 when something was cut below the part, 3 (a warning) when material is left above it, 0 otherwise (and with no part nothing can be said, so 0).
pub fn exit_code(r: &RemovalResult) -> u8 {
    match &r.comparison {
        Some(c) if c.cells_overcut > 0 => 1,
        Some(c) if c.cells_left > 0 => 3,
        _ => 0,
    }
}
