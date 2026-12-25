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
//! stops there, the touch is the two curves' and no meeting of the edges. So
//! a point is asked of the two carriers whole ([`about`]) wherever the edges'
//! own meetings give no touch that holds it.
//!
//! The overlap door's pieces ([`crate::boolean::overlap()`]) ask [`reads`]:
//! the touches that their pass found, then the carriers, and the corners at
//! the point only where it is within no touch's arc. The census's corners ask
//! [`about`] of each two edges that leave the point. The two faces may be of
//! two bodies.

use geom_brep::curve_pair::{Flank, Meeting, MeetingKind, Parting, Sense, Span};
use geom_core::k_stats::proved;
use geom_core::period::Period;
use geom_core::{Band, Decide, Margin, Real, Vec3};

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

/// Mutant `n` of review R1 is on (`R1_M`). A probe's switch, not for main.
pub(crate) fn r1(n: u32) -> bool {
    #[cfg(test)]
    {
        static ON: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var("R1_M").map_or(0, |s| s.parse().unwrap_or(0))) == n
    }
    #[cfg(not(test))]
    {
        let _ = n;
        false
    }
}

#[cfg(test)]
pub(crate) static R1_OLD: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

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

/// **A curve as it runs by a corner's point**: its carrier over its span, and
/// the point's parameter on it. The span is a spline's whole extent; any other
/// carrier is read past it ([`about`]).
pub(crate) struct Course<T: Real> {
    pub(crate) curve: geom::Curve3<T>,
    pub(crate) span: (T, T),
    pub(crate) at: T,
}

/// What two curves do about a point of both ([`about`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum About<T: Real> {
    /// No touch's arc holds the point, so the curves' tangents there say
    /// which side of each the other is on.
    Tangents,
    /// It is in the arc of this touch, which says the sides.
    Touch(Parting<T>),
    /// The two run along one curve there.
    Along(Sense),
    /// No reading decided which.
    Undecided,
}

/// **What `a` and `b` do about a point of both**, read past the ends of
/// either: a touch's arc is the carriers', and an edge can stop anywhere in
/// it. So where the two are not proved at an angle
/// ([`geom_brep::curve_pair::at_an_angle`]), the touches of the whole carriers
/// are asked whether one's arc holds the point ([`holding`]).
///
/// Off the verdict log as the census's meetings are (ledger row F54), its escalations on it where
/// nothing was decided.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F54): the meeting's route parts the lanes' vectors, so its verdicts stay off; its escalations are the node's cue only where no reading decided the point"
)]
pub(crate) fn about<T: geom::StoresFoot>(a: &Course<T>, b: &Course<T>, band: Band) -> About<T> {
    use geom_brep::curve_pair::{at_an_angle, carriers_meet};
    let (sa, sb) = (Span::new(&a.curve, a.span), Span::new(&b.curve, b.span));
    let read = || {
        if !r1(17) && at_an_angle(&sa, &sb, (a.at, b.at), band) {
            return About::Tangents;
        }
        let whole = if r1(18) { geom_brep::curve_pair::meet(&sa, &sb, band) } else { carriers_meet((&sa, a.at), (&sb, b.at), band) };
        let (points, settled) = match &whole {
            Ok(met) => match met.shared {
                Some(sense) if met.shares_a_run() => return About::Along(sense),
                _ => (&met.points, met.undecided.is_none()),
            },
            Err(refused) => (&refused.found, false),
        };
        // A spline is met over its span, and an end there may lie in an arc
        // that the walk does not say.
        let ended = |m: &Meeting<T>| matches!(m.kind, MeetingKind::AtEnd);
        let settled = settled && (r1(6) || !points.iter().any(ended));
        let at = [(a.at, a.curve.period()), (b.at, b.curve.period())];
        match holding(points.iter().map(|m| m.kind), settled, &at) {
            Ok(Some(parting)) => About::Touch(parting),
            Ok(None) => About::Tangents,
            Err(_) => About::Undecided,
        }
    };
    geom_core::k_stats::unlogged_but_escalations("F54", read, |read| {
        matches!(read, About::Undecided)
    })
}

/// **Whether two faces share material at a point of an edge of each**:
/// as a touch of the two edges says, where the point is within its arc
/// ([`says`], whose arguments these are), and otherwise as `corners` reads
/// the faces' corners at the point. A touch that is none of the edges'
/// meetings, as where one of them ends in its arc, is the carriers' to say:
/// `whole` is what they do about the point ([`about`]).
///
/// # Errors
///
/// [`says`]'s and `corners`'s, and [`TouchUnsaid::Undecided`] where the
/// carriers do not say.
pub(crate) fn reads<T: Decide, E: From<TouchUnsaid>>(
    met: &[MeetingKind<T>],
    settled: bool,
    at: (T, Option<Period<T>>),
    sides: [Side<'_, T>; 2],
    (axis, facing): (Vec3<T>, Facing),
    whole: impl FnOnce() -> About<T>,
    corners: impl FnOnce() -> Result<bool, E>,
) -> Result<bool, E> {
    if let Some(share) = says(met.iter().copied(), settled, at, sides, (axis, facing))? {
        return Ok(share);
    }
    #[cfg(test)]
    if r1(12) || R1_OLD.load(core::sync::atomic::Ordering::Relaxed) {
        let meet = corners()?;
        if meet && met.iter().any(|kind| matches!(kind, MeetingKind::AtEnd)) {
            return Err(TouchUnsaid::Undecided.into());
        }
        return Ok(meet);
    }
    match whole() {
        About::Touch(parting) => Ok(shares(sides, &parting, axis, facing)?),
        About::Undecided => Err(TouchUnsaid::Undecided.into()),
        About::Tangents | About::Along(_) => corners(),
    }
}

/// **What the touches of two edges say of a point of the first**, a point
/// read to lie on the second too, `at` its parameter on the first's carrier
/// and that carrier's period: whether the two faces share material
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
    at: (T, Option<Period<T>>),
    sides: [Side<'_, T>; 2],
    (axis, facing): (Vec3<T>, Facing),
) -> Result<Option<bool>, TouchUnsaid> {
    holding(met, settled, &[at])?
        .map(|parting| shares(sides, &parting, axis, facing))
        .transpose()
}

/// **The touch whose arc holds a point of two edges**, `at` its parameter on
/// the first's carrier with that carrier's period, and on the second's where
/// the reader has it. `None` where the point is decided out of every touch's
/// arc. A meeting at an end gives none, and may lie in one ([`about`]).
///
/// It is within where one of its parameters is between that curve's ends of
/// the arc, and out where all are out.
///
/// The place is a sign and claims no length (`TouchArcRead::InArc`): the arc
/// ends where the edges stand past the band's escalation, so a point read on
/// both edges is well within it or well out.
///
/// # Errors
///
/// [`TouchUnsaid::Undecided`] where no arc is decided to hold it and one
/// may: the list is cut short, a meeting is undecided, which gives no arc to
/// place the point by, or a box of a parameter lies over an arc's end.
pub(crate) fn holding<T: Decide>(
    met: impl IntoIterator<Item = MeetingKind<T>>,
    settled: bool,
    at: &[(T, Option<Period<T>>)],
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
                let of_each = [parting, parting.swapped()];
                let mut out = true;
                for (of, &(t, round)) in of_each.iter().zip(at).take(if r1(11) { 1 } else { 2 }) {
                    let inside = of.inside_first_by(t, round);
                    if shown(inside) {
                        return Ok(Some(parting));
                    }
                    out &= shown(-inside);
                }
                unread |= !out;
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
/// second's. Each face lies to the left of its half-edges about its own. On a flat
/// carrier it is the normal of the plane that the touch is read about, one way
/// or the other ([`faces_as`]).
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
    let x_along = faces_as(axis, parting.normal).ok_or(TouchUnsaid::Unbuilt)?;
    let y_along = x_along == (facing == Facing::Same);
    // A face lies to the left of its half-edge about its own normal
    // (`stands::inward`), and the plus half runs as the carrier does.
    Ok(
        left_of(parting.of_first, x_along == (half_x == Halves::Plus))
            || left_of(parting.of_second, y_along == (half_y == Halves::Plus)),
    )
}

/// Whether a flank of a curve is to the left of a ray along it, `with`
/// whether the ray and the normal the flank is about are both the curve's and
/// the reader's own, or both the other way.
pub(crate) fn left_of(flank: Flank, with: bool) -> bool {
    (flank == Flank::Left) == with
}

/// Whether `axis` is `normal`, or its opposite (`false`): the one sign of a
/// number that is `±1` where the two are normals of one plane
/// (`TouchArcRead::Normal`), proved past `½`. `None` where they are not.
pub(crate) fn faces_as<T: Decide>(axis: Vec3<T>, normal: Vec3<T>) -> Option<bool> {
    let cosine = axis.normalize().dot(normal);
    let past = |cosine: T| {
        let excess = Margin::sign_of(cosine - T::from_f64(0.5));
        proved(TouchArcRead::Normal, excess, "the other way is asked")
    };
    if past(cosine) {
        Some(true)
    } else {
        past(-cosine).then_some(false)
    }
}
