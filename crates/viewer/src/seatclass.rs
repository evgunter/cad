//! **What an operand seat reads its operand as**: every
//! [`OperandSlot`] is one [`SeatClass`].
//!
//! The dividing line is DESIGN's. A construction BUILDS from its
//! material and shape seats (`[operations.operators]`): a body taken
//! whole ([`SeatClass::Material`]), or a profile, section or path
//! ([`SeatClass::Shape`]). Every other seat is read for a position or
//! an observation ([`SeatClass::Reference`], DESIGN `[operations]`,
//! "Observed values"), and may read a whole body to do it, as a
//! measure's and a clearance's references do. The classes are a
//! reading of the document, not a styling choice.
//!
//! The picture's hiding rule reads [`SeatClass::Material`] alone
//! (`crate::world`), and the recipe graph classes its arrows by them
//! (`crate::graph`). They live in the viewer while it is their one
//! client, and move to `editor-core` when a second needs them.
//! (A probe line: it seeds this PR's viewer job, and is taken out again.)
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::OperandSlot;

/// **How a seat reads its operand** ([`class`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SeatClass {
    /// A body taken whole: an operand of an operator, a one-input
    /// operation's input (a split's target, a mirror's body, the body a
    /// blend's or a shell's selection is read in), a placement's
    /// source.
    Material,
    /// A profile, a section or a path the node is built from.
    Shape,
    /// A seat read for a position or an observation: a face, a
    /// frame, an axis, a plane, a placement's side, direction, axis or
    /// target space, a measure's or a clearance's references (a whole
    /// body among them), and a traced face, whose carrier a profile
    /// reads in closed form.
    Reference,
}

/// **Whether what reads a body at `seat` holds some of it**: every
/// [`SeatClass::Material`] seat but a subtraction's cutters, which the
/// result has nothing of.
#[must_use]
pub const fn keeps_matter(seat: OperandSlot) -> bool {
    matches!(class(seat), SeatClass::Material)
        && !matches!(seat, OperandSlot::Cut(_) | OperandSlot::Cuts)
}

/// **The class of `seat`**. Exhaustive with no wildcard arm, so a seat
/// added to [`OperandSlot`] does not compile until it is classed.
/// [`OperandSlot::Input`] and [`OperandSlot::Of`] are no operand row's
/// seat, so no read is classed through them; they are Reference
/// because neither builds.
#[must_use]
pub const fn class(seat: OperandSlot) -> SeatClass {
    match seat {
        OperandSlot::Source
        | OperandSlot::Target
        | OperandSlot::Body
        | OperandSlot::From
        | OperandSlot::Cut(_)
        | OperandSlot::Cuts
        | OperandSlot::Member(_)
        | OperandSlot::Members
        | OperandSlot::Selection
        | OperandSlot::Open
        | OperandSlot::Walls => SeatClass::Material,
        OperandSlot::Profile
        | OperandSlot::Section(_)
        | OperandSlot::Path
        | OperandSlot::Outline => SeatClass::Shape,
        OperandSlot::Axis
        | OperandSlot::AxisLine
        | OperandSlot::Frame
        | OperandSlot::Face
        | OperandSlot::Traced(_)
        | OperandSlot::Side { .. }
        | OperandSlot::Along { .. }
        | OperandSlot::About { .. }
        | OperandSlot::Measured(..)
        | OperandSlot::Cleared(_)
        | OperandSlot::Released
        | OperandSlot::Leaning
        | OperandSlot::Tool
        | OperandSlot::Input
        | OperandSlot::Of
        | OperandSlot::Plane
        | OperandSlot::Neutral
        | OperandSlot::Pull
        | OperandSlot::Space => SeatClass::Reference,
    }
}
