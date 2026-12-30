//! **Shell authoring**: the modal layer-3 tool that turns a body and an
//! ORDERED list of its face picks ([`FaceList`]) into exactly one
//! committed [`SessionOp::AddShell`].
//!
//! Two things differ from the blend tool, and both are the node's:
//!
//! - **The faces are a LIST, not a set.** `Node::Shell` opens its faces
//!   in designation order (a chart's rim is its first designated face),
//!   so the pick order is that order, as the loft tool's pick order is
//!   its skin order.
//! - **No face is a shell too**: the sealed hollow. So the body can be
//!   held with no face, picked in the graph ([`FaceList::pick_body`]),
//!   and un-picking the last face keeps it. What the commit waits for
//!   is the body alone ([`SeatError::Empty`] naming
//!   [`crate::seats::Seat::ShelledBody`]).
//!
//! # How the walls end
//!
//! A shell that opens faces says how its walls end beside them
//! (`topo::OpeningMode`), and one that opens none says nothing. The tool
//! holds the mode beside the faces ([`ShellTool`]), starting at
//! [`STARTS_AT`], and the panel offers it only while a face is held. A
//! shell's re-pick holds the same, starting at the mode the shell has.
//!
//! # The selection freezes (#217)
//!
//! As a fillet's edges do: the stored faces are a commitment that no
//! upstream edit extends, so the panel says so before the commit, in a
//! fold ([`FREEZE_NOTE`]).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{DimensionError, Formula};
use pncad::prelude::StableName;
use pncad::quantity::LengthUnit;

use pncad::topo::{OpenFaces, Opening, OpeningMode};

use crate::facelist::FaceList;
use crate::seats::{Seat, SeatError};
use crate::session::SessionOp;

/// **How the walls end beside a face opened here**, until a person picks
/// another: the mode that has a place to end at any edge of an opening, a
/// smooth one too, and is flat where the walls stand upright.
pub const STARTS_AT: OpeningMode = OpeningMode::SquareToWall;

/// **What the shell tool holds**: the body, the faces it opens, and how
/// the walls end beside them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellTool {
    /// The body and the faces opened, in pick order.
    pub faces: FaceList,
    /// How the walls end beside the faces, where there are any.
    pub mode: OpeningMode,
}

impl ShellTool {
    /// The tool as it opens, holding nothing.
    pub const fn new() -> Self {
        Self {
            faces: FaceList::new(Seat::ShelledBody),
            mode: STARTS_AT,
        }
    }

    /// **What it opens**: the held faces in their order, and the mode;
    /// `None`, a closed shell, where no face is held.
    pub fn opens(&self) -> Option<Opening<OpenFaces<StableName>>> {
        Opening::of_list(self.faces.faces(), self.mode)
    }
}

impl Default for ShellTool {
    fn default() -> Self {
        Self::new()
    }
}

/// **What the mode does to the walls**, said on its choice's hover.
pub const fn mode_says(mode: OpeningMode) -> &'static str {
    match mode {
        OpeningMode::Flat => "every rim lies flat in the face that was opened",
        OpeningMode::SquareToWall => "each wall ends straight in from its edge, square to itself",
        OpeningMode::Mitred => "each wall ends on a slope, like a corner of a picture frame",
    }
}

/// **What the tool's panel says about the freeze** (#217), while the
/// faces are being chosen.
pub const FREEZE_NOTE: &str = "the picked faces freeze at commit: an upstream edit that adds a face does not open it, \
     and one that removes a picked face refuses on the node rather than closing it \
     (only a deliberate rebind rewrites a stored selection)";

/// **The wall a shell is inserted at**: a tenth of the shortest edge of
/// the body it hollows (`shortest`, metres), at one figure of `unit`
/// rounded down; a millimetre where no edge is to hand. Thinner than a
/// blend's size ([`crate::blend::default_size`]), since a wall is taken
/// off every face, and a bore can leave a web much thinner than any
/// edge is long. An edge says nothing of such a web, nor of a thin
/// wedge or a tight curve: a wall the body cannot take is the node's
/// refusal, on its badge, and the row is where it is changed.
///
/// # Errors
///
/// A wall whose figure is not finite in `unit`.
pub fn default_thickness(
    unit: LengthUnit,
    shortest: Option<f64>,
) -> Result<Formula, DimensionError> {
    const WALL_SHARE: f64 = 0.1;
    crate::blend::share_of_edge(WALL_SHARE, unit, shortest)
}

/// **The one committed edit**: the shell of the held body at
/// `thickness`, opening the held faces in their order and the held mode,
/// or closed where none is held.
///
/// # Errors
///
/// [`SeatError::Empty`] naming [`crate::seats::Seat::ShelledBody`] while no body
/// is held. The body's kind refuses at the session door; a face it
/// no longer has, or a wall it cannot take, at evaluation.
pub fn op(tool: &ShellTool, thickness: Formula) -> Result<SessionOp, SeatError> {
    let target = tool.faces.require_target()?;
    Ok(SessionOp::AddShell {
        target: target.node(),
        thickness,
        open: tool.opens(),
    })
}
