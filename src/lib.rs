// =============================================================================
// EH3D-CAM-DEBUGGER - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-CAM-DEBUGGER - checks a G-code program before it reaches a machine.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]
//! Reads a G-code program with the interpreter of EH3D-CORE-LIBS, works out how long it takes with the acceleration of the machine and looks for what would hurt:
//! a rapid move into the material, a move outside the table, a cut with the spindle off, a feed that is too fast or a head that passes over a clamp.

// the zoom and pan of a drawing, the list of files and the command line of the window: one copy in EH3D-COMMON
pub use eh3d_gui_kit::{browse, viewport};
pub mod checks;
pub mod eh3dfile;
#[cfg(feature = "gui")]
pub mod gui;
pub mod job;
pub mod lang;
pub mod removal;
pub mod server;
pub mod shot;
pub mod timeline;
pub mod window;
pub mod words;
