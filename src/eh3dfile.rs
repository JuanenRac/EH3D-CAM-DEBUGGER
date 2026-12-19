// =============================================================================
// EH3D-CAM-DEBUGGER - src/eh3dfile.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The clamps of a job inside a `.eh3d` project of the suite (`CDBG-030`). They live in the branch `camdebug/` of the project, in the file `clamps.txt`, one clamp to a line as
//! `X0,Y0,X1,Y1,HEIGHT` (a `#` starts a comment), the same text the window takes. Only this branch changes: the job, the other programs' branches and everything else stay as they are,
//! and nothing in a project is run. The text is checked before it is kept and when it is read back, because another program may have changed the file.

use crate::checks::Clamp;
use eh3d_project::appbranch::{self, BranchKit, Identity};
use std::path::Path;

/// The branch of this program.
pub const KIT: BranchKit<'static> = BranchKit::new(
    "camdebug",
    "1.0",
    "camdebug.json",
    env!("CARGO_PKG_VERSION"),
);

/// The file of the branch that holds the clamps.
pub const CLAMPS_FILE: &str = "clamps.txt";

/// The most clamps a project keeps.
pub const MAX_CLAMPS: usize = 1000;

/// The largest number of bytes the file of clamps may have when it is read back.
pub const MAX_BYTES: usize = 1 << 20;

fn failed(e: impl ToString) -> String {
    e.to_string()
}

/// The clamps a text says: one to a line as `X0,Y0,X1,Y1,HEIGHT`, with blank lines and `#` comments left out. A clamp must have a box with an area and a height above 0; the error says
/// the line.
pub fn parse_clamps(text: &str) -> Result<Vec<Clamp>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let v: Vec<f64> = line
            .split(',')
            .map(|p| p.trim().parse::<f64>().ok().filter(|x| x.is_finite()))
            .collect::<Option<Vec<f64>>>()
            .filter(|v| v.len() == 5)
            .ok_or_else(|| {
                format!(
                    "line {}: a clamp is five numbers X0,Y0,X1,Y1,HEIGHT separated by commas",
                    n + 1
                )
            })?;
        if v[0] == v[2] || v[1] == v[3] {
            return Err(format!("line {}: the box of the clamp has no area", n + 1));
        }
        if v[4] <= 0.0 {
            return Err(format!(
                "line {}: the height of the clamp must be above 0",
                n + 1
            ));
        }
        if out.len() >= MAX_CLAMPS {
            return Err(format!("more than {MAX_CLAMPS} clamps"));
        }
        out.push(Clamp {
            x0: v[0],
            y0: v[1],
            x1: v[2],
            y1: v[3],
            height_mm: v[4],
        });
    }
    Ok(out)
}

/// The text of some clamps, the one [`parse_clamps`] reads back.
pub fn clamps_text(clamps: &[Clamp]) -> String {
    let mut text = String::from("# X0,Y0,X1,Y1,HEIGHT of each clamp, in millimetres\n");
    for c in clamps {
        text.push_str(&format!(
            "{},{},{},{},{}\n",
            c.x0, c.y0, c.x1, c.y1, c.height_mm
        ));
    }
    text
}

/// The clamps a project keeps; none when its branch has no file of clamps. The file is checked again, whatever another program may have put in it.
pub fn read_clamps(project: &Path) -> Result<Vec<Clamp>, String> {
    let mut open = appbranch::open_project(project).map_err(failed)?;
    let copy = KIT.load(&mut open).map_err(failed)?;
    let Some(bytes) = copy.file(CLAMPS_FILE) else {
        return Ok(Vec::new());
    };
    if bytes.len() > MAX_BYTES {
        return Err(format!(
            "{}: the clamps of the project are more than {MAX_BYTES} bytes",
            project.display()
        ));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| {
        format!(
            "{}: the clamps of the project are not text",
            project.display()
        )
    })?;
    parse_clamps(text).map_err(|e| format!("{}: the clamps of the project: {e}", project.display()))
}

/// Keeps the clamps in the project, in place of the ones it had. Refused, with nothing written, when there is no such project. Returns what a person should be told.
pub fn save_clamps(project: &Path, clamps: &[Clamp]) -> Result<Vec<String>, String> {
    if !project.is_file() {
        return Err(format!("{}: there is no such project", project.display()));
    }
    // the text is checked the way it will be read back
    let text = clamps_text(clamps);
    parse_clamps(&text)?;
    KIT.check_name(CLAMPS_FILE).map_err(failed)?;
    let bytes = text.into_bytes();
    let (_, notices) = KIT
        .update(project, &Identity::default(), |_, copy| {
            copy.put(CLAMPS_FILE, bytes)
        })
        .map_err(failed)?;
    Ok(notices.iter().map(ToString::to_string).collect())
}
