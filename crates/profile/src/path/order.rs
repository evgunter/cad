//! **The refusals a chain's step order earns at every value**: each is
//! a predicate over a structural fact (a fillet left open, a first leg
//! drawn, the first segment's kind, a written count), asked by the
//! replay where it holds the fact and by [`super::shape::chain_shape`]
//! where it tracks the same fact with values erased. One predicate per
//! refusal, so the two cannot disagree on its condition or its words.

use super::PathError;
use crate::{PathErrorKind, Real};

/// **A refusal the step order alone earns**: the replay's own
/// [`PathError`], read off structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderFault {
    /// An arc leg authored from a fillet's open arrival
    /// ([`PathError::ArcLegOnOpenFillet`]).
    ArcLegOnOpenFillet {
        /// What was reached, and what binds it instead.
        site: &'static str,
    },
    /// An arc leg authored from a point a binder pair put on a
    /// fillet's straight arrival
    /// ([`PathError::ArcLegOnBoundArrival`]).
    ArcLegOnBoundArrival,
    /// A far-end anchor with no fillet open
    /// ([`PathError::FarEndAnchorWithoutFillet`]).
    FarEndAnchorWithoutFillet,
    /// A seam fillet over a chain whose first side is not straight
    /// ([`PathError::SeamRetrimsArcFirstSide`]).
    SeamRetrimsArcFirstSide,
    /// A `circle_split` count outside `2..=u32::MAX`
    /// ([`PathError::CircleSplitCount`]).
    CircleSplitCount {
        /// The written count.
        n: usize,
    },
    /// A seam classified on a chain whose closing leg is its first
    /// ([`PathError::ClosesWithNothingDrawn`]).
    NoFirstLeg,
    /// A curved leg closing at the start from the entry itself, no leg
    /// drawn before it: its chord is the zero one, said in the words of
    /// its own curve ([`PathError::DegenerateArcChord`],
    /// [`PathError::DegenerateEllipseChord`]).
    ClosesOnItsEntry(Closer),
}

/// Which curve closes a chain at its start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Closer {
    /// A circle's arc.
    Arc,
    /// An ellipse's.
    Ellipse,
}

/// The sites [`OrderFault::ArcLegOnOpenFillet`] names.
pub(crate) mod site {
    /// `arc_to` from the arrival anchor to a point.
    pub(crate) const ARC_TO: &str = "an arc arrival is authored with the fillet that trims it, \
        by \"fillet corner onto arc\" (`fillet_arc`) or \"arc, fillet corner, arc\" \
        (`arc_fillet_arc`), and not by an arc from an already-positioned arrival point";
    /// `arc_to` from the arrival anchor to the start.
    pub(crate) const ARC_TO_START: &str = "an arc arrival that closes is authored with the \
        fillet that trims it, by \"fillet corner onto arc\" (`fillet_arc`) with the arc by \
        its centre and ending at Start, and not by an arc from an already-positioned arrival point";
    /// `ellipse_to` from the arrival anchor.
    pub(crate) const ELLIPSE_TO: &str = "an ellipse leg cannot leave a fillet's arrival anchor: \
        a fillet arrives along a line or a circle, and no fillet takes an ellipse. Recourse: end \
        the straight arrival at the point, by \"head at angle\" (`angle`) and then \"end fillet \
        side at\" (`to`), then draw the ellipse leg";
    /// A fused verb's incoming arc from the arrival anchor.
    pub(crate) const ARC_FILLET: &str = "an arc incoming to a second fillet from a fillet's \
        arrival anchor would claim that arrival a second time — author the first fillet's \
        arrival arc with it, by \"fillet corner onto arc\" (`fillet_arc`) or \"arc, fillet \
        corner, arc\" (`arc_fillet_arc`), or end its straight arrival at the point, by \"head at \
        angle\" (`angle`) and then \"end fillet side at\" (`to`), and continue smoothly (`tangent`) before the next \
        fillet";
    /// `arc_onto` from the arrival anchor.
    pub(crate) const ARC_ONTO: &str = "an arc that arrives along a direction from a fillet's \
        arrival anchor is the fillet's own arc arrival, by \"fillet corner onto arc\" \
        (`fillet_arc`) or \"arc, fillet corner, arc\" (`arc_fillet_arc`), and not an \"arc onto\" (`arc_onto`) from an \
        already-positioned arrival point";
}

impl OrderFault {
    /// The refusal's class.
    #[must_use]
    pub fn kind(self) -> PathErrorKind {
        PathError::<f64>::from(self).kind()
    }
}

impl core::fmt::Display for OrderFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        geom_core::Tell::tell(self, geom_core::Notation::CANONICAL, f)
    }
}

impl geom_core::Tell for OrderFault {
    /// The replay's own sentence for it.
    fn tell(
        &self,
        notation: geom_core::Notation,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        PathError::<f64>::from(*self).tell(notation, f)
    }
}

impl<T: Real> From<OrderFault> for PathError<T> {
    fn from(fault: OrderFault) -> Self {
        match fault {
            OrderFault::ArcLegOnOpenFillet { site } => PathError::ArcLegOnOpenFillet { site },
            OrderFault::ArcLegOnBoundArrival => PathError::ArcLegOnBoundArrival,
            OrderFault::FarEndAnchorWithoutFillet => PathError::FarEndAnchorWithoutFillet,
            OrderFault::SeamRetrimsArcFirstSide => PathError::SeamRetrimsArcFirstSide,
            OrderFault::CircleSplitCount { n } => PathError::CircleSplitCount { n },
            OrderFault::NoFirstLeg => PathError::ClosesWithNothingDrawn,
            OrderFault::ClosesOnItsEntry(Closer::Arc) => PathError::DegenerateArcChord {
                chord: super::length(T::zero()),
            },
            OrderFault::ClosesOnItsEntry(Closer::Ellipse) => PathError::DegenerateEllipseChord {
                chord: super::length(T::zero()),
            },
        }
    }
}

/// An arc leg (`arc_to`, `arc_onto`) may not leave a fillet's open
/// arrival: that arrival is authored with the fillet.
pub(crate) fn arc_leg_leaves_no_open_fillet(
    open: bool,
    site: &'static str,
) -> Result<(), OrderFault> {
    if open {
        return Err(OrderFault::ArcLegOnOpenFillet { site });
    }
    Ok(())
}

/// An arc leg (`arc_to`, `ellipse_to`, a fused verb's incoming arc) may
/// not leave a point a binder pair put on a fillet's straight arrival:
/// the chain's head is the fillet's tangent point, and no step draws the
/// straight run from there to the point.
///
/// Interim, retiring when Ev rules on `[ev]` PR 8631
/// (`work/repeat/a-plain-fillet-might-give-way-to-fused-fillet-verbs.md`):
/// if the open corner becomes a lattice state, this order becomes an
/// absent table row and the predicate goes.
pub(crate) fn arc_leg_leaves_no_bound_arrival(bound: bool) -> Result<(), OrderFault> {
    if bound {
        return Err(OrderFault::ArcLegOnBoundArrival);
    }
    Ok(())
}

/// A far-end anchor ends a fillet's arrival side, so one must be open.
pub(crate) fn far_end_ends_an_open_fillet(open: bool) -> Result<(), OrderFault> {
    if !open {
        return Err(OrderFault::FarEndAnchorWithoutFillet);
    }
    Ok(())
}

/// A seam fillet retrims the entry vertex, so the first side must be
/// straight.
pub(crate) fn seam_fillet_retrims_a_straight_side(first_is_line: bool) -> Result<(), OrderFault> {
    if !first_is_line {
        return Err(OrderFault::SeamRetrimsArcFirstSide);
    }
    Ok(())
}

/// A classified seam reads the first leg's arm, so one must be drawn
/// before the closing leg.
pub(crate) fn seam_reads_a_first_leg(drawn: bool) -> Result<(), OrderFault> {
    if !drawn {
        return Err(OrderFault::NoFirstLeg);
    }
    Ok(())
}

/// A curve closing at the start spans a chord from the tip to the
/// entry, so a leg must be drawn before it: with none, the tip is the
/// entry and the chord is the zero one at every value.
pub(crate) fn a_closing_curve_leaves_its_entry(
    closer: Closer,
    drawn: bool,
) -> Result<(), OrderFault> {
    if !drawn {
        return Err(OrderFault::ClosesOnItsEntry(closer));
    }
    Ok(())
}

/// A `circle_split` draws `n` arcs, two at least, each named by a
/// `u32`.
pub(crate) fn circle_split_count(n: usize) -> Result<(), OrderFault> {
    if n < 2 || u32::try_from(n).is_err() {
        return Err(OrderFault::CircleSplitCount { n });
    }
    Ok(())
}
