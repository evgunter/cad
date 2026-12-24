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
//!   [`Seat::ShelledBody`]).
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
use pncad::quantity::LengthUnit;

use crate::facelist::FaceList;
use crate::seats::{Seat, SeatError};
use crate::session::SessionOp;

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
/// `thickness`, opening the held faces in their order.
///
/// # Errors
///
/// [`SeatError::Empty`] naming [`Seat::ShelledBody`] while no body
/// is held. The body's kind refuses at the session door; a face it
/// no longer has, or a wall it cannot take, at evaluation.
pub fn op(faces: &FaceList, thickness: Formula) -> Result<SessionOp, SeatError> {
    let target = faces.target().ok_or(SeatError::Empty {
        seat: Seat::ShelledBody,
    })?;
    Ok(SessionOp::AddShell {
        target: target.node(),
        thickness,
        open: faces.faces(),
    })
}
