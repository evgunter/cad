//! **What a touch of two edges says of two faces on one carrier**
//! (`crates/geom-brep/README.md`, C5, "A touch is an arc and not a point").
//!
//! Two edges that touch stay in the band over an arc. The meeting gives one
//! point of it, which is arbitrary, and the angle of the two tangents at any
//! point of it says nothing of the faces. **So a point within the arc
//! answers as the touch does** ([`says`]): the faces share material as the
//! sides that the two edges run on say ([`shares`]), and no tangent is read.
//!
//! **An end that lies within the arc hides it.** Where one of the two edges
//! stops there, the meeting is one at an end ([`MeetingKind::AtEnd`]). It
//! gives no arc, and does not say whether the two are tangent. The tangents
//! are as arbitrary at a point beside it, and two faces that kiss then read
//! as sharing material. So beside such a meeting [`reads`] takes no corner's
//! "yes".
//!
//! A reader that asks a point of one face's edge whether the other face
//! shares material there reads the touches first, and the corners at the
//! point only where it is within no touch's arc. The overlap door's pieces
//! ([`crate::boolean::region_meeting`]) ask [`reads`], which does both. The
//! census's probes ask [`says`] and read their own corners. *Not yet*: their
//! list of meetings leaves out those at an end, so a middle beside one is
//! still read by its tangents
//! (`work/atrest/an-edge-that-stops-inside-a-kisss-arc-reads-shared-material.md`).
//! The two faces may be of two bodies.

use geom_brep::curve_pair::{Flank, MeetingKind, Parting};
use geom_core::k_stats::proved;
use geom_core::period::Period;
use geom_core::{Decide, Margin, Real, Vec3};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey};

geom_core::decisions! {
    /// What a touch of two edges says of their faces.
    pub enum TouchArcRead {
        /// A point of an edge is within the arc of a touch.
        InArc,
        /// A face faces the way the plane of a touch on it is read about.
        Normal,
    }
}

/// **How two faces on one carrier face each other**: the second's outward
/// normal against the first's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Facing {
    /// The same way (an overlap of two solids, a flush pair).
    Same,
    /// Opposite ways (a rest, or two faces of one solid on one record).
    Opposite,
}

/// A face and an edge of its boundary.
pub(crate) type Side<'b, T> = (&'b Body<T>, FaceKey, EdgeKey);

/// Which halves of an edge bound a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Halves {
    /// The plus one alone.
    Plus,
    /// The minus one alone.
    Minus,
    /// Both: a seam or a strut, with the face on both sides of it.
    Both,
}

impl Halves {
    /// The halves of `e` that bound `f`; `None` where neither does.
    pub(crate) fn of<T: Real>((body, f, e): Side<'_, T>) -> Option<Self> {
        let bounds = |he: HalfEdgeKey| body.face_of_half_edge(he) == Some(f);
        let edge = body.get_edge(e)?;
        match (bounds(edge.he_plus), bounds(edge.he_minus)) {
            (true, true) => Some(Self::Both),
            (true, false) => Some(Self::Plus),
            (false, true) => Some(Self::Minus),
            (false, false) => None,
        }
    }
}

/// Why a touch says nothing of a point that it may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TouchUnsaid {
    /// No arc is decided to hold the point, and one may.
    Undecided,
    /// The plane of the touch is not the faces' tangent plane, as two
    /// sections of a curved carrier by one plane across it, or an edge does
    /// not bound its face.
    Unbuilt,
}

/// **Whether two faces share material at a point of an edge of each**:
/// as a touch of the two edges says, where the point is within its arc
/// ([`says`], whose arguments these are), and otherwise as `corners` reads
/// the faces' corners at the point.
///
/// Corners that meet beside a meeting at an end are not read
/// (module docs). Corners that do not meet are: within an arc the tangents
/// of a kiss read as meeting, or, over a reach too short to show their angle,
/// as one line, which the edges' bends then part as the touch would.
///
/// # Errors
///
/// [`says`]'s and `corners`'s, and [`TouchUnsaid::Undecided`] beside an end.
pub(crate) fn reads<T: Decide, E: From<TouchUnsaid>>(
    met: &[MeetingKind<T>],
    settled: bool,
    at: (T, Option<Period<T>>),
    sides: [Side<'_, T>; 2],
    about: (Vec3<T>, Facing),
    corners: impl FnOnce() -> Result<bool, E>,
) -> Result<bool, E> {
    if let Some(share) = says(met.iter().copied(), settled, at, sides, about)? {
        return Ok(share);
    }
    let meet = corners()?;
    if meet && met.iter().any(|kind| matches!(kind, MeetingKind::AtEnd)) {
        return Err(TouchUnsaid::Undecided.into());
    }
    Ok(meet)
}

/// **What the touches of two edges say of a point of the first**, a point
/// read to lie on the second too, at the parameter `t` of the first's
/// carrier, whose period is `round`: whether the two faces share material
/// there. `None` where it is within no touch's arc, and the faces' corners at
/// it can be read.
///
/// `met` is the two edges' meetings, the first edge first, and `settled`
/// says that they are all of them. `axis` and `facing` are [`shares`]'s.
///
/// # Errors
///
/// [`holding`]'s and [`shares`]'s.
pub(crate) fn says<T: Decide>(
    met: impl IntoIterator<Item = MeetingKind<T>>,
    settled: bool,
    (t, round): (T, Option<Period<T>>),
    sides: [Side<'_, T>; 2],
    (axis, facing): (Vec3<T>, Facing),
) -> Result<Option<bool>, TouchUnsaid> {
    holding(met, settled, (t, round))?
        .map(|parting| shares(sides, &parting, axis, facing))
        .transpose()
}

/// **The touch whose arc holds the first edge's parameter `t`** ([`says`]).
/// `None` where `t` is decided out of every touch's arc. A meeting at an end
/// gives none, and may lie in one ([`reads`]).
///
/// The place is a sign and claims no length (`TouchArcRead::InArc`): the arc
/// ends where the edges stand past the band's escalation, so a point read on
/// both edges is well within it or well out.
///
/// # Errors
///
/// [`TouchUnsaid::Undecided`] where no arc is decided to hold `t` and one
/// may: the list is cut short, a meeting is undecided, which gives no arc to
/// place the point by, or a box of `t` lies over an arc's end.
pub(crate) fn holding<T: Decide>(
    met: impl IntoIterator<Item = MeetingKind<T>>,
    settled: bool,
    (t, round): (T, Option<Period<T>>),
) -> Result<Option<Parting<T>>, TouchUnsaid> {
    let shown = |by: T| {
        proved(
            TouchArcRead::InArc,
            Margin::sign_of(by),
            "the other side is asked",
        )
    };
    let mut unread = !settled;
    for kind in met {
        match kind {
            MeetingKind::Touch { parting } => {
                let inside = parting.inside_first_by(t, round);
                if shown(inside) {
                    return Ok(Some(parting));
                }
                unread |= !shown(-inside);
            }
            MeetingKind::Undecided => unread = true,
            MeetingKind::Crossing | MeetingKind::Along | MeetingKind::AtEnd => {}
        }
    }
    if unread {
        Err(TouchUnsaid::Undecided)
    } else {
        Ok(None)
    }
}

/// **Whether two faces share material about a touch of their edges**, read
/// off which side of each edge the other runs on (`parting`), which the
/// meeting decided. No length is measured and no point of the touch is
/// read, so the answer is one at every size of the edges and wherever in
/// its arc the touch was reported.
///
/// Each face fills one side of its own edge. The faces share material
/// exactly where one edge runs in the other's face: the second on the first
/// face's side of the first edge, or the first on the second face's side of
/// the second. Two faces on one side of the edges are the one or the other,
/// a kiss is neither, and two that overlap in a crescent either side of the
/// touch are both. A face on both sides of its edge fills the whole plane.
///
/// `axis` is the first face's outward normal, and `facing` turns it to the
/// second's. Each face lies to the left of its half-edges about its own. On a flat carrier it is the normal of
/// the plane that the touch is read about, one way or the other. That is one
/// sign of a number that is `±1` there (`TouchArcRead::Normal`), proved past
/// `½`.
///
/// # Errors
///
/// [`TouchUnsaid::Unbuilt`], as it says.
pub(crate) fn shares<T: Decide>(
    [x, y]: [Side<'_, T>; 2],
    parting: &Parting<T>,
    axis: Vec3<T>,
    facing: Facing,
) -> Result<bool, TouchUnsaid> {
    let halves = |side| Halves::of(side).ok_or(TouchUnsaid::Unbuilt);
    let (half_x, half_y) = (halves(x)?, halves(y)?);
    if half_x == Halves::Both || half_y == Halves::Both {
        return Ok(true);
    }
    let cosine = axis.normalize().dot(parting.normal);
    let past = |cosine: T| {
        let excess = Margin::sign_of(cosine - T::from_f64(0.5));
        proved(TouchArcRead::Normal, excess, "the other way is asked")
    };
    let x_along = if past(cosine) {
        true
    } else if past(-cosine) {
        false
    } else {
        return Err(TouchUnsaid::Unbuilt);
    };
    let y_along = x_along == (facing == Facing::Same);
    // A face lies to the left of its half-edge about its own normal
    // (`stands::inward`), and the plus half runs as the carrier does.
    let filled = |along: bool, half: Halves| {
        if along == (half == Halves::Plus) {
            Flank::Left
        } else {
            Flank::Right
        }
    };
    Ok(filled(x_along, half_x) == parting.of_first || filled(y_along, half_y) == parting.of_second)
}
