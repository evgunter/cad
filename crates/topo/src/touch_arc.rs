//! **What a touch of two edges says of two faces on one carrier**
//! (`crates/geom-brep/README.md`, C5, "A touch is an arc and not a point").
//!
//! Two edges that touch stay in the band over an arc. The meeting gives one
//! point of it, which is arbitrary, and the angle of the two tangents at any
//! point of it says nothing of the faces. **So a point within the arc
//! answers as the touch does** ([`about`]): the faces share material as the
//! sides that the two edges run on say ([`shares`]), and no tangent is read.
//!
//! **An end that lies within the arc hides it.** Where one of the two edges
//! stops there, the touch is the two curves' and no meeting of the edges. So
//! a point is asked of the two carriers, past the edges' ends ([`about`]),
//! wherever the edges' own meetings give no touch that holds it.
//!
//! The overlap door's pieces ([`crate::boolean::region_meeting`]) ask
//! [`reads`]: the touches that their pass found, which saves meeting the edges
//! again, then the carriers unless the pass read a run of the two, and the
//! corners at the point only where it is within no touch's arc. The census's
//! corners ask [`about`] of each two edges that leave the point. The two faces
//! may be of two bodies.

use geom_brep::curve_face::{OneCurve, WithEdge};
use geom_brep::curve_pair::{Flank, Meeting, MeetingKind, Parting, Span};
use geom_core::k_stats::{decide, proved};
use geom_core::period::Period;
use geom_core::{Band, Decide, Indeterminate, Margin, NonzeroSign, Point3, Real, Sign, Vec3};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey};
use crate::ray_order::{Leave, Pairs};

geom_core::decisions! {
    /// What a touch of two edges says of their faces.
    pub enum TouchArcRead {
        /// A point of an edge is within the arc of a touch.
        InArc,
        /// A face faces the way the plane of a touch on it is read about.
        Normal,
        /// An edge that leaves a point in the arc of a touch stops in it.
        StopsInArc,
        /// Two edges that leave a point in the arc of a touch part while both
        /// run.
        Parts,
        /// Two edges bend slowly enough that none turns far within the band.
        BendsSlowly,
    }
}

/// **How two faces on one carrier face each other**: the second's outward
/// normal against the first's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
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

/// **A curve as it runs by a corner's point**: its carrier over its span, and
/// the point's parameter on it. The span is a spline's whole extent; any other
/// carrier is read past it ([`about`]).
pub(crate) struct Course<T: Real> {
    pub(crate) curve: geom::Curve3<T>,
    pub(crate) span: (T, T),
    pub(crate) at: T,
    /// Whether it stops at the span's ends, as an edge does. A line that two
    /// faces touch along does not.
    pub(crate) stops: bool,
}

impl<T: geom::StoresFoot> Course<T> {
    /// The edge `e` by the point `q`, which is on it, read as
    /// [`crate::straight_edge::carrier_read`] hands it. `None` for an edge with
    /// no certified curve.
    pub(crate) fn of_edge(body: &Body<T>, e: EdgeKey, q: Point3<T>, band: Band) -> Option<Self> {
        let curve = body.edge(e)?.certified()?;
        let read = crate::straight_edge::carrier_read(body, e, curve);
        let near = geom::mid_param(read.params.0, read.params.1);
        #[expect(
            clippy::disallowed_methods,
            reason = "a foot's seed taken as the parameter of a corner that is on the edge, which no reading certifies (work/atrest/a-touchs-arc-is-read-from-feet-that-nothing-certifies.md)"
        )]
        let at = read.span().foot(q, near, band).seed();
        Some(Self {
            curve: read.curve,
            span: read.params,
            at,
            stops: true,
        })
    }
}

impl<T: Decide> Course<T> {
    /// Its carrier's direction at the point, and round it.
    fn round(&self) -> (T, Option<Period<T>>) {
        (self.at, self.curve.period())
    }

    /// The parameter where it ends, going the way its parameter rises
    /// (`ahead`) or the other.
    fn end(&self, ahead: bool) -> T {
        if ahead { self.span.1 } else { self.span.0 }
    }

    /// How far its parameter runs from the point to `to`, going `ahead`.
    fn run(&self, to: T, ahead: bool) -> T {
        let (from, to) = if ahead { (self.at, to) } else { (to, self.at) };
        self.curve
            .period()
            .map_or_else(|| to - from, |round| round.run_from(from, to))
    }
}

/// **Whether two curves leave a point of both by directions that tell a touch
/// from a right angle.** Within the arc of a touch the two have turned from each
/// other by at most `√(2κ(z + d))`, `z` their gap at the point, `d` how far they
/// cross at the touch and `κ` how fast the two bend together. Both lengths are
/// in the band's zero, so that is under thirty degrees where `κ` times the zero
/// is under a sixteenth, as it is for two edges that bend no tighter than
/// thirty-two times the zero. A tighter one can turn by a right angle and more within the
/// band, and its direction says nothing until a touch is ruled out.
pub(crate) fn bend_slowly<T: geom::StoresFoot>(a: &Course<T>, b: &Course<T>, band: Band) -> bool {
    use geom::carrier_speed::curvature_hi;
    let turn = (curvature_hi(&a.curve) + curvature_hi(&b.curve)) * band.zero_width().at::<T>();
    proved(
        TouchArcRead::BendsSlowly,
        Margin::sign_of(T::from_f64(0.0625) - turn),
        "the pair is asked for a touch whatever its directions are",
    )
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
    Along,
    /// No reading decided which.
    Undecided,
}

/// **What `a` and `b` do about a point of both**, read past the ends of
/// either: a touch's arc is the carriers', and an edge can stop anywhere in
/// it. So where the two are not proved at an angle
/// ([`geom_brep::curve_pair::at_an_angle`]), the touches that the
/// carriers have by the point are asked whether one's arc holds it
/// ([`holding`]).
///
/// Off the verdict log as the census's meetings are (ledger row F54), its escalations on it where
/// nothing was decided. A question that ended there on no margin goes with the
/// run: the caller that is handed [`About::Undecided`] and rests on the pair
/// refuses, or leaves an open question of its own.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F54): the meeting's route parts the lanes' vectors, so its verdicts stay off; its escalations are the node's cue only where no reading decided the point"
)]
pub(crate) fn about<T: geom::StoresFoot>(a: &Course<T>, b: &Course<T>, band: Band) -> About<T> {
    use geom_brep::curve_pair::{at_an_angle, carriers_meet};
    let (sa, sb) = (Span::new(&a.curve, a.span), Span::new(&b.curve, b.span));
    let read = || {
        if at_an_angle(&sa, &sb, (a.at, b.at), band) {
            return About::Tangents;
        }
        let whole = carriers_meet((&sa, a.at), (&sb, b.at), band);
        let (points, settled) = match &whole {
            Ok(met) => match met.shared {
                Some(_) if met.shares_a_run() => return About::Along,
                _ => (&met.points, met.undecided.is_none()),
            },
            Err(refused) => (&refused.found, false),
        };
        // A spline is met over its span, and an end there may lie in an arc
        // that the walk does not say.
        let ended = |m: &Meeting<T>| matches!(m.kind, MeetingKind::AtEnd);
        let settled = settled && !points.iter().any(ended);
        let at = [a.round(), b.round()];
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

/// **Whether two edges that leave a point the same way, within the arc of the
/// touch `parting`, part by more than the band while both run**. `ways` says which way each leaves its point, by its
/// parameter.
///
/// The touch says which side of each the other runs on. That is all that it
/// says, and an edge can stop before it means anything: what is between two
/// edges that both end in the arc is thinner than the band all along.
///
/// **One distance answers, at the end of the edge that stops first.** The gap
/// between the two, signed, is convex over the arc and no deeper at its least
/// than the band's zero, whether they touch there, stand just short of it or
/// cross a little, and at the point it is in the zero. So along a run it is
/// past the zero only where it grows, and its greatest is in the zero exactly
/// where the gap at the run's end is. Of two ends in the arc the one that comes first has the lesser gap,
/// or both are in the zero, so the lesser gap answers and neither end has to
/// be found first. An end is in the arc where its run from the point is proved
/// shorter than the way out of it ([`Parting::ends`]); the two are clear there.
/// The point is asked to be in it on that curve too, since it can be on the other
/// alone ([`holding`]). From just outside the way to the arc's end goes round.
/// **An edge that runs on past that has parted**, and its own end is not asked:
/// it may come back to the other carrier at their next meeting.
///
/// # Errors
///
/// The distance's escalation, or `None` where nothing says whether an end is in
/// the arc.
fn parts<T: geom::StoresFoot>(
    parting: &Parting<T>,
    [a, b]: [&Course<T>; 2],
    ways: [bool; 2],
    band: Band,
) -> Result<bool, Option<Indeterminate>> {
    let mut gap: Option<T> = None;
    let of_each = [(parting, a, b), (&parting.swapped(), b, a)];
    for ((parting, on, by), ahead) in of_each.into_iter().zip(ways) {
        if !on.stops {
            continue;
        }
        let [(before, _), (after, _)] = parting.ends;
        let out = on.run(if ahead { after } else { before }, ahead);
        let run = on.run(on.end(ahead), ahead);
        let shown = |by: T| {
            proved(
                TouchArcRead::StopsInArc,
                Margin::sign_of(by),
                "the other way is asked",
            )
        };
        if shown(run - out) {
            continue;
        }
        if !shown(out - run) || !shown(parting.inside_first_by(on.at, on.curve.period())) {
            return Err(None);
        }
        let end = on.curve.eval(on.end(ahead));
        let other = Span::new(&by.curve, by.span);
        #[expect(
            clippy::disallowed_methods,
            reason = "a foot's seed taken as the place an edge's end is measured to, which no reading certifies (work/atrest/a-touchs-arc-is-read-from-feet-that-nothing-certifies.md)"
        )]
        let foot = by.curve.eval(other.foot(end, by.at, band).seed());
        let off = (end - foot).norm();
        gap = Some(gap.map_or(off, |least| least.min(off)));
    }
    let Some(gap) = gap else {
        return Ok(true);
    };
    let sign = decide(TouchArcRead::Parts, Margin::of(gap), band);
    Ok(sign.map_err(|why| Some(why.erased()))? == Sign::Positive)
}

/// **How the edge `b` leaves a point beside the edge `a`** about `axis`, each
/// the way `ways` says by its parameter, the two leaving it alike by the touch
/// `parting`, whose arc holds the point: on the side that the touch says, or
/// along it where the two never part ([`parts`]).
///
/// # Errors
///
/// [`parts`]', and `None` where the touch is out of the plane about `axis`.
pub(crate) fn beside<T: geom::StoresFoot>(
    parting: &Parting<T>,
    courses: [&Course<T>; 2],
    ways: [bool; 2],
    axis: Vec3<T>,
    band: Band,
) -> Result<Leave, Option<Indeterminate>> {
    let along = faces_as(axis, parting.normal).ok_or(None)?;
    if !parts(parting, courses, ways, band)? {
        return Ok(Leave::Along);
    }
    let left = left_of(parting.of_first, ways[0] == along);
    Ok(Leave::Beside(if left {
        NonzeroSign::Positive
    } else {
        NonzeroSign::Negative
    }))
}

/// **Whether two faces share material at a point of an edge of each**:
/// as the touch whose arc holds the point says ([`shares`]), and where none
/// does as `corners` reads the faces' corners at it.
///
/// `met` is what the reader's own pass read of the two edges, the first edge
/// first. A touch that is none of its meetings, as where one edge ends in its
/// arc, is the carriers' to say ([`about`]), and so is a point that the pass
/// left open.
///
/// **A run that the pass read is not asked again past the edges' ends.** Two
/// lines that share one are within the zero of each other all along their
/// overlap, and nothing is claimed past it: a rounding in the direction parts
/// their carriers at a place that neither edge reaches. So where the two share
/// a run and no touch on the list may hold the point, the corners are read, as
/// on two carriers that run along each other ([`About::Along`]). The point lies
/// on both edges, and so on the run; a new kind of curve owes that claim.
///
/// Of two splines on one curve, a meeting beside the run that no reading placed
/// does not stop the corners from being asked: their carriers are met over the
/// edges' spans again, and answer [`About::Along`] whatever is beside the run
/// (`work/leafrecord/a-meeting-left-undecided-beside-a-spline-run-does-not-stop-the-corners.md`).
///
/// # Errors
///
/// `corners`'s and [`shares`]'s, and [`TouchUnsaid::Undecided`] where the
/// carriers do not say either.
pub(crate) fn reads<T: geom::StoresFoot, E: From<TouchUnsaid>>(
    met: &WithEdge<T>,
    sides: [Side<'_, T>; 2],
    courses: [&Course<T>; 2],
    (axis, facing): (Vec3<T>, Facing),
    band: Band,
    corners: impl FnOnce() -> Result<bool, E>,
) -> Result<bool, E> {
    let [a, b] = courses;
    let touch = |parting| Ok(shares(sides, &parting, courses, (axis, facing), band)?);
    let kinds = met.kinds.iter().copied();
    match holding(kinds, met.settled, &[a.round(), b.round()]) {
        Ok(Some(parting)) => return touch(parting),
        Ok(None) if met.curve == OneCurve::Run => return corners(),
        // discard: not-a-search — the carriers are asked the same thing, whole
        Ok(None) | Err(_) => {}
    }
    match about(a, b, band) {
        About::Touch(parting) => touch(parting),
        About::Undecided => Err(TouchUnsaid::Undecided.into()),
        About::Tangents | About::Along => corners(),
    }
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
                for (of, &(t, round)) in of_each.iter().zip(at) {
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

/// **Whether two faces share material about a touch of their edges**, at a
/// point inside both: as the four rays along the two edges order it
/// ([`Pairs::corners_share`]), each two that leave one way beside each other as
/// the touch says ([`beside`]).
///
/// Each face fills one side of its own edge. Two on one side of the edges
/// share, and a kiss does not. Two that would share a crescent either side of
/// the touch do so only where an edge runs on out of the arc, one way or the
/// other: within it the crescent is thinner than the band. A face on both
/// sides of its edge fills the whole plane.
///
/// `axis` is the first face's outward normal, and `facing` turns it to the
/// second's. Each face lies to the left of its half-edges about its own.
///
/// # Errors
///
/// [`TouchUnsaid::Unbuilt`] where the touch is out of the faces' tangent plane,
/// or an edge does not bound its face, and [`TouchUnsaid::Undecided`] where how
/// far the two part is in the band and it matters.
pub(crate) fn shares<T: geom::StoresFoot>(
    [x, y]: [Side<'_, T>; 2],
    parting: &Parting<T>,
    courses: [&Course<T>; 2],
    (axis, facing): (Vec3<T>, Facing),
    band: Band,
) -> Result<bool, TouchUnsaid> {
    let halves = |side| Halves::of(side).ok_or(TouchUnsaid::Unbuilt);
    let (half_x, half_y) = (halves(x)?, halves(y)?);
    if half_x == Halves::Both || half_y == Halves::Both {
        return Ok(true);
    }
    faces_as(axis, parting.normal).ok_or(TouchUnsaid::Unbuilt)?;
    // Each face's sweep starts along its own half-edge, and ends along the
    // edge the other way (`stands::inward`), about the first's normal.
    let from_x = half_x == Halves::Plus;
    let from_y = (half_y == Halves::Plus) == (facing == Facing::Same);
    let ways = [from_x, !from_x, from_y, !from_y];
    Pairs::<4>::of(|i, j| match (i, j) {
        (0, 1) | (2, 3) => Leave::Round(None),
        _ if (ways[i] == ways[j]) == parting.alike() => {
            let leave = beside(parting, courses, [ways[i], ways[j]], axis, band);
            leave.unwrap_or(Leave::Unread)
        }
        _ => Leave::Round(None),
    })
    .corners_share()
    .ok_or(TouchUnsaid::Undecided)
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
