//! **What a meeting is: a crossing, or a touch and its arc**
//! ([`MeetingKind`]; C5, `crates/geom-brep/README.md`, "Two curves").
//!
//! It is decided once, with the meeting, and mostly by the reading that
//! found it: the candidate's [`Root`] already says a crossing or a contact,
//! and the kind is that. Only a pair whose reading decided no angle
//! ([`Root::Unread`], [`Root::Beside`]) is read here, as the walk's stop
//! would read its window (`walk::crosses`): a crossing where that is proved,
//! and otherwise [`MeetingKind::Undecided`], never a touch.
//!
//! **The tangents at a meeting's point decide no kind.** A touch reports one
//! point of its arc, and which one is arbitrary. The sine there is zero at
//! the extremum and about `√(2zκ)` at the ends of the band's zero, `κ` the
//! relative curvature, which is definite at any lever a reader has. So the
//! crossing reading asks more than a definite sine: that the curves leave
//! the band before they could turn parallel, which no point of a touch's
//! arc satisfies.

use geom_core::{Band, Decide, Real};

use super::{Hit, Root, Span};

/// **What two spans do at a meeting**, decided with it.
///
/// Every reader matches it whole: [`Self::Undecided`] is an answer of its
/// own, and a reader that must tell a crossing from a touch has none there.
#[derive(Clone, Copy, Debug)]
pub enum MeetingKind<T: Real> {
    /// The two curves cross: they stand at an angle all the way out of the
    /// band, either side.
    Crossing,
    /// The two curves touch and do not cross.
    Touch {
        /// Where they part, either side.
        arc: TouchArc<T>,
    },
    /// The meeting is at an end of one of the spans at least. That curve
    /// stops there, so the two neither cross nor touch as whole curves do.
    /// It does not say whether they are also tangent there: an end can lie
    /// within a touch's arc, and its tangents are then as arbitrary as an
    /// off-extremum touch's
    /// (`work/atrest/an-edge-that-stops-inside-a-kisss-arc-reads-shared-material`).
    AtEnd,
    /// A point of a run the two share, which is neither.
    Along,
    /// No reading decided whether they cross.
    Undecided,
}

/// **A touch's arc**: a place on both carriers either side of the touch
/// where the two curves stand decidedly apart, with nothing but the touch
/// between.
///
/// Whatever the arc could straddle is asked here, at both ends. The places
/// are read by evaluating the carriers. They stand about twice the band's
/// escalation apart, less only where the carriers part by no more (the
/// reader's own decision then says so). A place may lie past an end of a
/// span, on its carrier, where a span ends just clear of the other: the
/// curves have no meeting between, so the sides there are the span's.
#[derive(Clone, Copy, Debug)]
pub struct TouchArc<T: Real> {
    /// The parameters on the first carrier and on the second, at the one
    /// end and at the other.
    pub ends: [(T, T); 2],
}

impl<T: Real> TouchArc<T> {
    /// The arc with the two carriers' roles swapped.
    #[must_use]
    pub fn swapped(self) -> Self {
        Self {
            ends: if super::w9_mut() == 4 { self.ends } else { self.ends.map(|(a, b)| (b, a)) }, // 4: not swapped
        }
    }
}

impl<T: Real> MeetingKind<T> {
    /// The kind with the two spans' roles swapped.
    #[must_use]
    pub fn swapped(self) -> Self {
        match self {
            Self::Touch { arc } => Self::Touch { arc: arc.swapped() },
            Self::Crossing | Self::AtEnd | Self::Along | Self::Undecided => self,
        }
    }
}

/// How far apart the curves stand at a touch arc's ends: twice the band's
/// escalation, so that a reader's decision of the gap is clear of its
/// edge.
pub(super) fn arc_level<T: Decide>(band: Band) -> T {
    band.escalate_width().at::<T>() * T::from_f64(if super::w9_mut() == 5 { 0.5 } else { 2.0 }) // 5: an arc ending in the gap
}

/// The kind of the meeting placed `on_a` and `on_b`, a candidate of `root`
/// (module docs).
pub(super) fn of<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    root: Root<T>,
    (on_a, on_b): (Hit<T>, Hit<T>),
    band: Band,
) -> MeetingKind<T> {
    let (Hit::On { t: s, .. }, Hit::On { t, .. }) = (on_a, on_b) else {
        return MeetingKind::AtEnd;
    };
    match root {
        Root::Own => MeetingKind::Along,
        Root::Crossing => MeetingKind::Crossing,
        Root::Contact { arc, .. } => MeetingKind::Touch { arc },
        Root::Unread | Root::Beside => {
            // 6: every undecided pair a crossing; 7: every one undecided
            if super::w9_mut() == 6 || super::w9_mut() != 7 && super::walk::crosses(a, b, (s, t), band) {
                MeetingKind::Crossing
            } else {
                MeetingKind::Undecided
            }
        }
    }
}
