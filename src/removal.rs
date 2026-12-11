// =============================================================================
// EH3D-CAM-DEBUGGER - src/removal.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The removal of material, worked out as a heightfield: the stock is a grid of cells, each one with the height of the material that is left in it, and every cutting move of the
//! program carves the grid with the shape of the cutter (flat, ball or V). It is a model of two dimensions and a half: it cannot tell an undercut or a cutter that comes in from the side,
//! and the shank of the tool and the flutes are not drawn, only the cutting end. The result is compared with a part given as another heightfield of the same grid, which tells what is
//! left to cut and what was cut too deep. Nothing here has been compared with a real cut. The work is bounded: a grid with more than `MAX_CELLS` cells, a path that needs more than
//! `MAX_SAMPLES` points and a program that needs more than `MAX_WORK` visits of cells are refused with a message.

use crate::checks::point_at;
use crate::timeline::length;
use eh3d_parser_gcode::{Motion, Trace};

/// The most cells of a stock.
pub const MAX_CELLS: usize = 2_000_000;
/// The most points along the paths of a program.
pub const MAX_SAMPLES: u64 = 5_000_000;
/// The most visits of cells (a point of the path times the cells under the cutter).
pub const MAX_WORK: u64 = 400_000_000;
/// The smallest cell, in millimetres.
pub const MIN_CELL_MM: f64 = 0.01;
/// The biggest side of a stock, in millimetres.
pub const MAX_SIDE_MM: f64 = 10_000.0;

/// The block of material: its corner, its size, the height of its top and of its bottom and the side of a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StockSpec {
    pub x0_mm: f64,
    pub y0_mm: f64,
    pub width_mm: f64,
    pub depth_mm: f64,
    /// The height of the top of the material.
    pub top_z_mm: f64,
    /// The height of the bottom: the material is never cut below it (the board that holds it).
    pub bottom_z_mm: f64,
    pub cell_mm: f64,
}

impl StockSpec {
    /// Whether the numbers make sense and the grid is not too big; returns the cells in X and in Y.
    pub fn grid(&self) -> Result<(usize, usize), String> {
        for (name, v) in [
            ("x0_mm", self.x0_mm),
            ("y0_mm", self.y0_mm),
            ("width_mm", self.width_mm),
            ("depth_mm", self.depth_mm),
            ("top_z_mm", self.top_z_mm),
            ("bottom_z_mm", self.bottom_z_mm),
            ("cell_mm", self.cell_mm),
        ] {
            if !v.is_finite() {
                return Err(format!("{name} is not a number"));
            }
        }
        if self.width_mm <= 0.0 || self.width_mm > MAX_SIDE_MM {
            return Err(format!(
                "width_mm is {}: it must be above 0 and at most {MAX_SIDE_MM}",
                self.width_mm
            ));
        }
        if self.depth_mm <= 0.0 || self.depth_mm > MAX_SIDE_MM {
            return Err(format!(
                "depth_mm is {}: it must be above 0 and at most {MAX_SIDE_MM}",
                self.depth_mm
            ));
        }
        if self.cell_mm < MIN_CELL_MM {
            return Err(format!(
                "cell_mm is {}: it must be at least {MIN_CELL_MM}",
                self.cell_mm
            ));
        }
        if self.top_z_mm <= self.bottom_z_mm {
            return Err("the top of the stock must be above its bottom".into());
        }
        let nx = (self.width_mm / self.cell_mm).ceil();
        let ny = (self.depth_mm / self.cell_mm).ceil();
        if nx * ny > MAX_CELLS as f64 {
            return Err(format!(
                "the grid would have {} cells: at most {MAX_CELLS} are worked with; use a bigger cell",
                nx * ny
            ));
        }
        Ok((nx as usize, ny as usize))
    }
}

/// The shape of the cutting end of the tool.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A flat end.
    Flat,
    /// A ball end.
    Ball,
    /// A V-bit with the angle between its two sides, in degrees (above 0 and below 180).
    Vee { angle_deg: f64 },
}

/// A cutter: its diameter and the shape of its end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cutter {
    pub diameter_mm: f64,
    pub shape: Shape,
}

impl Cutter {
    pub fn validate(&self) -> Result<(), String> {
        if !self.diameter_mm.is_finite() || self.diameter_mm <= 0.0 || self.diameter_mm > 200.0 {
            return Err(format!(
                "the diameter of the cutter is {}: it must be above 0 and at most 200",
                self.diameter_mm
            ));
        }
        if let Shape::Vee { angle_deg } = self.shape {
            if !angle_deg.is_finite() || angle_deg <= 0.0 || angle_deg >= 180.0 {
                return Err(format!(
                    "the angle of the V-bit is {angle_deg}: it must be above 0 and below 180"
                ));
            }
        }
        Ok(())
    }

    /// How far above the tip the cutting surface is at a distance `r` from the axis.
    fn rise(&self, r: f64) -> f64 {
        match self.shape {
            Shape::Flat => 0.0,
            Shape::Ball => {
                let big = self.diameter_mm / 2.0;
                big - (big * big - r * r).max(0.0).sqrt()
            }
            Shape::Vee { angle_deg } => r / (angle_deg.to_radians() / 2.0).tan(),
        }
    }
}

/// What a carve did.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CarveReport {
    /// The moves that were carved.
    pub moves: usize,
    /// The points of the paths that were used.
    pub samples: u64,
}

/// What a comparison with a part says.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Comparison {
    /// The volume of material that is above the part and was not cut, in cubic millimetres.
    pub left_mm3: f64,
    /// The volume that was cut below the part, in cubic millimetres.
    pub overcut_mm3: f64,
    /// The deepest cut below the part, in millimetres (0 when there is none).
    pub worst_overcut_mm: f64,
    /// The cells with material left above the part, and the cells cut below it.
    pub cells_left: usize,
    pub cells_overcut: usize,
}

/// The material that is left in a block, cell by cell.
#[derive(Debug, Clone, PartialEq)]
pub struct Stock {
    spec: StockSpec,
    nx: usize,
    ny: usize,
    height: Vec<f64>,
}

impl Stock {
    /// A whole block: every cell at the height of the top.
    pub fn new(spec: StockSpec) -> Result<Stock, String> {
        let (nx, ny) = spec.grid()?;
        Ok(Stock {
            spec,
            nx,
            ny,
            height: vec![spec.top_z_mm; nx * ny],
        })
    }

    /// A block whose surface is given by a function of X and Y (a part to compare with): the height is held between the bottom and the top of the block.
    pub fn from_fn(spec: StockSpec, surface: impl Fn(f64, f64) -> f64) -> Result<Stock, String> {
        let mut s = Stock::new(spec)?;
        for iy in 0..s.ny {
            for ix in 0..s.nx {
                let (x, y) = s.center(ix, iy);
                let z = surface(x, y);
                let z = if z.is_finite() { z } else { spec.top_z_mm };
                s.height[iy * s.nx + ix] = z.clamp(spec.bottom_z_mm, spec.top_z_mm);
            }
        }
        Ok(s)
    }

    pub fn spec(&self) -> &StockSpec {
        &self.spec
    }

    /// The cells in X and in Y.
    pub fn size(&self) -> (usize, usize) {
        (self.nx, self.ny)
    }

    fn center(&self, ix: usize, iy: usize) -> (f64, f64) {
        (
            self.spec.x0_mm + (ix as f64 + 0.5) * self.spec.cell_mm,
            self.spec.y0_mm + (iy as f64 + 0.5) * self.spec.cell_mm,
        )
    }

    /// The height that is left in the cell that holds the point; `None` outside the block.
    pub fn height_at(&self, x: f64, y: f64) -> Option<f64> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let fx = ((x - self.spec.x0_mm) / self.spec.cell_mm).floor();
        let fy = ((y - self.spec.y0_mm) / self.spec.cell_mm).floor();
        if fx < 0.0 || fy < 0.0 || fx >= self.nx as f64 || fy >= self.ny as f64 {
            return None;
        }
        Some(self.height[fy as usize * self.nx + fx as usize])
    }

    /// The volume that has been taken away, in cubic millimetres.
    pub fn removed_mm3(&self) -> f64 {
        let cell = self.spec.cell_mm * self.spec.cell_mm;
        self.height
            .iter()
            .map(|h| (self.spec.top_z_mm - h) * cell)
            .sum()
    }

    /// The lowest height in the block.
    pub fn lowest_mm(&self) -> f64 {
        self.height
            .iter()
            .fold(self.spec.top_z_mm, |m, h| m.min(*h))
    }

    /// Carves the block with the cutter at a point; returns the cells it looked at.
    fn carve_at(&mut self, x: f64, y: f64, z: f64, cutter: &Cutter) -> u64 {
        let r = cutter.diameter_mm / 2.0;
        let cell = self.spec.cell_mm;
        let lo_x = ((x - r - self.spec.x0_mm) / cell).floor().max(0.0);
        let hi_x = ((x + r - self.spec.x0_mm) / cell)
            .floor()
            .min(self.nx as f64 - 1.0);
        let lo_y = ((y - r - self.spec.y0_mm) / cell).floor().max(0.0);
        let hi_y = ((y + r - self.spec.y0_mm) / cell)
            .floor()
            .min(self.ny as f64 - 1.0);
        if lo_x > hi_x || lo_y > hi_y {
            return 0;
        }
        let (lo_x, hi_x, lo_y, hi_y) = (lo_x as usize, hi_x as usize, lo_y as usize, hi_y as usize);
        let bottom = self.spec.bottom_z_mm;
        let mut seen = 0_u64;
        for iy in lo_y..=hi_y {
            for ix in lo_x..=hi_x {
                seen += 1;
                let (cx, cy) = self.center(ix, iy);
                let d2 = (cx - x) * (cx - x) + (cy - y) * (cy - y);
                if d2 > r * r {
                    continue;
                }
                let at = (z + cutter.rise(d2.sqrt())).max(bottom);
                let cellh = &mut self.height[iy * self.nx + ix];
                if at < *cellh {
                    *cellh = at;
                }
            }
        }
        seen
    }

    /// Carves the block with every move of the trace that cuts: not a rapid and with the spindle on (`include_rapids` carves the rapids too, and a move with the spindle off,
    /// which is what a head that crosses the material would do). The points of a path are at most half a cell apart. Nothing is carved when the program needs more points
    /// or more visits than the limits allow: the block stays as it was and the error says so.
    pub fn carve(
        &mut self,
        trace: &Trace,
        cutter: &Cutter,
        include_rapids: bool,
    ) -> Result<CarveReport, String> {
        cutter.validate()?;
        let step = (self.spec.cell_mm / 2.0).max(1e-6);
        let per_point = {
            let side = (cutter.diameter_mm / self.spec.cell_mm).ceil() + 2.0;
            (side * side) as u64
        };
        // first count, so that nothing is carved when the program is too big
        let mut samples: u64 = 0;
        let mut moves = 0_usize;
        for s in &trace.segments {
            if !self.cuts(s, include_rapids) {
                continue;
            }
            for v in [s.from.x, s.from.y, s.from.z, s.to.x, s.to.y, s.to.z] {
                if !v.is_finite() {
                    return Err(format!(
                        "line {}: a move has a point that is not a number",
                        s.line
                    ));
                }
            }
            let l = length(s);
            if !l.is_finite() {
                return Err(format!("line {}: a move has no length", s.line));
            }
            let n = (l / step).ceil().max(1.0) as u64 + 1;
            samples = samples.saturating_add(n);
            moves += 1;
            if samples > MAX_SAMPLES {
                return Err(format!(
                    "the program needs more than {MAX_SAMPLES} points along its paths: use a bigger cell"
                ));
            }
            if samples.saturating_mul(per_point) > MAX_WORK {
                return Err("the program needs too much work for this cell and this cutter: use a bigger cell".into());
            }
        }
        for s in &trace.segments {
            if !self.cuts(s, include_rapids) {
                continue;
            }
            let n = ((length(s) / step).ceil().max(1.0)) as u64;
            for i in 0..=n {
                let t = i as f64 / n as f64;
                let (x, y, z) = point_at(s, t);
                self.carve_at(x, y, z, cutter);
            }
        }
        Ok(CarveReport { moves, samples })
    }

    fn cuts(&self, s: &eh3d_parser_gcode::Segment, include_rapids: bool) -> bool {
        include_rapids || (!matches!(s.motion, Motion::Rapid) && s.spindle_on)
    }

    /// What is left to cut and what was cut too deep, with respect to a part of the same grid. Heights closer than `tolerance_mm` count as equal.
    pub fn compare(&self, part: &Stock, tolerance_mm: f64) -> Result<Comparison, String> {
        if self.nx != part.nx
            || self.ny != part.ny
            || self.spec.x0_mm != part.spec.x0_mm
            || self.spec.y0_mm != part.spec.y0_mm
            || self.spec.cell_mm != part.spec.cell_mm
        {
            return Err("the part and the stock are not on the same grid".into());
        }
        if !tolerance_mm.is_finite() || tolerance_mm < 0.0 {
            return Err(format!(
                "the tolerance is {tolerance_mm}: it cannot be negative or not a number"
            ));
        }
        let cell = self.spec.cell_mm * self.spec.cell_mm;
        let mut c = Comparison::default();
        for (h, p) in self.height.iter().zip(&part.height) {
            let d = h - p;
            if d > tolerance_mm {
                c.left_mm3 += d * cell;
                c.cells_left += 1;
            } else if d < -tolerance_mm {
                c.overcut_mm3 += -d * cell;
                c.cells_overcut += 1;
                if -d > c.worst_overcut_mm {
                    c.worst_overcut_mm = -d;
                }
            }
        }
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eh3d_parser_gcode::{interpret, parse, Dialect};

    fn spec(cell: f64) -> StockSpec {
        StockSpec {
            x0_mm: 0.0,
            y0_mm: 0.0,
            width_mm: 20.0,
            depth_mm: 10.0,
            top_z_mm: 0.0,
            bottom_z_mm: -3.0,
            cell_mm: cell,
        }
    }

    fn trace(text: &str) -> Trace {
        interpret(&parse(text, Dialect::Grbl))
    }

    fn flat(d: f64) -> Cutter {
        Cutter {
            diameter_mm: d,
            shape: Shape::Flat,
        }
    }

    #[test]
    fn a_stock_with_nonsense_numbers_or_too_many_cells_is_refused() {
        let mut s = spec(0.5);
        s.width_mm = 0.0;
        assert!(Stock::new(s).is_err());
        let mut s = spec(0.5);
        s.cell_mm = 0.001;
        assert!(Stock::new(s).is_err());
        let mut s = spec(0.5);
        s.top_z_mm = -5.0;
        assert!(Stock::new(s).is_err());
        let mut s = spec(0.5);
        s.depth_mm = f64::NAN;
        assert!(Stock::new(s).is_err());
        let mut s = spec(0.01);
        s.width_mm = 5000.0;
        s.depth_mm = 5000.0;
        assert!(Stock::new(s).is_err());
    }

    #[test]
    fn a_whole_block_has_nothing_removed() {
        let s = Stock::new(spec(0.5)).unwrap();
        assert_eq!(s.removed_mm3(), 0.0);
        assert_eq!(s.lowest_mm(), 0.0);
        assert_eq!(s.height_at(1.0, 1.0), Some(0.0));
        assert_eq!(s.height_at(-1.0, 1.0), None);
        assert_eq!(s.height_at(f64::NAN, 1.0), None);
    }

    #[test]
    fn a_straight_cut_with_a_flat_cutter_removes_the_slot_it_should() {
        let mut s = Stock::new(spec(0.1)).unwrap();
        let t = trace("G21 G90\nM3 S1000\nG0 X2 Y5\nG1 Z-1 F100\nG1 X18 F300\nM5\nM2\n");
        let rep = s.carve(&t, &flat(2.0), false).unwrap();
        assert!(rep.moves >= 2);
        // a slot 16 mm long and 2 mm wide, 1 mm deep, with the round ends: 32 + pi
        let expected = 16.0 * 2.0 * 1.0 + std::f64::consts::PI;
        let got = s.removed_mm3();
        assert!(
            (got - expected).abs() / expected < 0.06,
            "{got} against {expected}"
        );
        assert!((s.lowest_mm() + 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_rapid_does_not_cut_unless_it_is_asked_to() {
        let mut s = Stock::new(spec(0.2)).unwrap();
        let t = trace("G21 G90\nM3 S1000\nG0 X2 Y5 Z-1\nG0 X18\nM2\n");
        s.carve(&t, &flat(2.0), false).unwrap();
        assert_eq!(s.removed_mm3(), 0.0);
        s.carve(&t, &flat(2.0), true).unwrap();
        assert!(s.removed_mm3() > 0.0);
    }

    #[test]
    fn a_move_with_the_spindle_off_does_not_cut() {
        let mut s = Stock::new(spec(0.2)).unwrap();
        let t = trace("G21 G90\nG0 X2 Y5\nG1 Z-1 F100\nG1 X18 F300\nM2\n");
        s.carve(&t, &flat(2.0), false).unwrap();
        assert_eq!(s.removed_mm3(), 0.0);
    }

    #[test]
    fn a_vbit_cuts_a_groove_as_wide_as_its_angle_says() {
        let mut s = Stock::new(spec(0.05)).unwrap();
        let t = trace("G21 G90\nM3 S1000\nG0 X2 Y5\nG1 Z-1 F100\nG1 X18 F300\nM2\n");
        let v = Cutter {
            diameter_mm: 6.0,
            shape: Shape::Vee { angle_deg: 90.0 },
        };
        s.carve(&t, &v, false).unwrap();
        // 90 degrees at a depth of 1: the groove is 2 mm wide at the top, so the cells at 1 mm from the line are at the top and the ones at 0.5 mm are at -0.5
        let mid = s.height_at(10.0, 5.5).unwrap();
        assert!((mid + 0.5).abs() < 0.06, "{mid}");
        let edge = s.height_at(10.0, 6.5).unwrap();
        assert!(edge > -0.05, "{edge}");
    }

    #[test]
    fn a_ball_end_is_round_in_the_bottom_of_the_cut() {
        let mut s = Stock::new(spec(0.05)).unwrap();
        let t = trace("G21 G90\nM3 S1000\nG0 X2 Y5\nG1 Z-1 F100\nG1 X18 F300\nM2\n");
        let b = Cutter {
            diameter_mm: 2.0,
            shape: Shape::Ball,
        };
        s.carve(&t, &b, false).unwrap();
        let centre = s.height_at(10.0, 5.02).unwrap();
        let off = s.height_at(10.0, 5.8).unwrap();
        assert!(centre < off, "{centre} {off}");
    }

    #[test]
    fn nothing_goes_below_the_bottom_of_the_stock() {
        let mut s = Stock::new(spec(0.2)).unwrap();
        let t = trace("G21 G90\nM3 S1000\nG0 X2 Y5\nG1 Z-9 F100\nG1 X18 F300\nM2\n");
        s.carve(&t, &flat(2.0), false).unwrap();
        assert_eq!(s.lowest_mm(), -3.0);
    }

    #[test]
    fn a_program_that_needs_too_much_is_refused_and_the_stock_is_not_touched() {
        let mut s = Stock::new(spec(0.01)).unwrap_or_else(|_| Stock::new(spec(0.05)).unwrap());
        let before = s.clone();
        let t = trace("G21 G90\nM3 S1000\nG0 X0 Y0\nG1 Z-1 F100\nG1 X20 Y10 F300\nM2\n");
        let big = flat(200.0);
        let r = s.carve(&t, &big, false);
        assert!(r.is_err(), "{r:?}");
        assert_eq!(s, before);
        let bad = Cutter {
            diameter_mm: f64::NAN,
            shape: Shape::Flat,
        };
        assert!(s.carve(&t, &bad, false).is_err());
        let bad = Cutter {
            diameter_mm: 1.0,
            shape: Shape::Vee { angle_deg: 180.0 },
        };
        assert!(s.carve(&t, &bad, false).is_err());
    }

    #[test]
    fn an_arc_is_carved_along_the_arc() {
        let mut s = Stock::new(spec(0.1)).unwrap();
        let t = trace("G21 G90\nM3 S1000\nG0 X10 Y8\nG1 Z-1 F100\nG2 X10 Y8 I0 J-3 F300\nM2\n");
        s.carve(&t, &flat(1.0), false).unwrap();
        // the circle of radius 3 about (10, 5): a point on it is cut and the centre is not
        assert!(s.height_at(13.0, 5.0).unwrap() < -0.9);
        assert!(s.height_at(10.0, 5.0).unwrap() > -0.1);
    }

    #[test]
    fn the_comparison_with_the_part_tells_what_is_left_and_what_was_cut_too_deep() {
        let sp = spec(0.1);
        let mut s = Stock::new(sp).unwrap();
        let t = trace("G21 G90\nM3 S1000\nG0 X2 Y5\nG1 Z-1 F100\nG1 X18 F300\nM2\n");
        s.carve(&t, &flat(2.0), false).unwrap();
        // the slot is a stadium: every point at 1 mm or less from the line from (2, 5) to (18, 5)
        let slot = move |depth: f64| {
            move |x: f64, y: f64| {
                let nearest = x.clamp(2.0, 18.0);
                if (x - nearest).hypot(y - 5.0) <= 1.0 {
                    depth
                } else {
                    0.0
                }
            }
        };
        let volume = 16.0 * 2.0 + std::f64::consts::PI;
        // a part that is the same slot 1 mm deep: what is left and what is over are only the cells at the edge
        let same = Stock::from_fn(sp, slot(-1.0)).unwrap();
        let c = s.compare(&same, 0.05).unwrap();
        assert!(c.left_mm3 < 0.08 * volume, "{c:?}");
        assert!(c.overcut_mm3 < 0.08 * volume, "{c:?}");
        // a part that wants the slot 2 mm deep: material is left in it
        let deeper = Stock::from_fn(sp, slot(-2.0)).unwrap();
        let c = s.compare(&deeper, 0.05).unwrap();
        assert!(c.left_mm3 > 0.8 * volume && c.cells_left > 0, "{c:?}");
        assert!(c.overcut_mm3 < 0.08 * volume, "{c:?}");
        // a part that wants the slot only 0.5 mm deep: it was cut too deep, by half a millimetre at the most
        let shallow = Stock::from_fn(sp, slot(-0.5)).unwrap();
        let c = s.compare(&shallow, 0.05).unwrap();
        assert!(c.overcut_mm3 > 0.4 * volume, "{c:?}");
        assert!((c.worst_overcut_mm - 0.5).abs() < 1e-9, "{c:?}");
    }

    #[test]
    fn a_comparison_on_another_grid_or_with_a_bad_tolerance_is_refused() {
        let a = Stock::new(spec(0.5)).unwrap();
        let b = Stock::new(spec(0.25)).unwrap();
        assert!(a.compare(&b, 0.01).is_err());
        assert!(a.compare(&a, -1.0).is_err());
        assert!(a.compare(&a, f64::NAN).is_err());
        assert_eq!(a.compare(&a, 0.0).unwrap(), Comparison::default());
    }
}
