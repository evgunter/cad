//! **What an operand seat reads its operand as**: every
//! [`OperandSlot`] is one [`SeatClass`] — a body taken whole
//! ([`SeatClass::Material`]), a shape the node is built from
//! ([`SeatClass::Shape`]) or a position read off something
//! ([`SeatClass::Reference`]).
//!
//! The classes restate what DESIGN `[operations]` says each seat
//! reads; they are a reading of the document, not a styling choice.
//! The picture's hiding rule reads [`SeatClass::Material`] alone
//! (`crate::world`), and the recipe graph classes its arrows by them
//! (`crate::graph`). They live in the viewer while it is their one
//! client, and move to `editor-core` when a second needs them.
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
    /// A position read off something: a face, a frame, an axis, a
    /// plane, a placement's side, direction, axis or target space, a
    /// measure's or an assertion's references, the copy a pick reads.
    Reference,
}

/// **The class of `seat`**. Exhaustive with no wildcard arm, so a seat
/// added to [`OperandSlot`] does not compile until it is classed.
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
        | OperandSlot::Open => SeatClass::Material,
        OperandSlot::Profile | OperandSlot::Section(_) | OperandSlot::Path => SeatClass::Shape,
        OperandSlot::Axis
        | OperandSlot::Frame
        | OperandSlot::Face
        | OperandSlot::Traced(_)
        | OperandSlot::Side { .. }
        | OperandSlot::Along { .. }
        | OperandSlot::About { .. }
        | OperandSlot::Measured(..)
        | OperandSlot::Cleared(_)
        | OperandSlot::Tool
        | OperandSlot::Input
        | OperandSlot::Of
        | OperandSlot::Plane
        | OperandSlot::Space => SeatClass::Reference,
    }
}
