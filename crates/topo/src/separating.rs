//! **The narrow phase behind a world-box overlap**: whether a face or
//! an edge of one operand and a face of the other are apart along a
//! direction that turns with the operands.
//!
//! Two padded world boxes that overlap separate their loci along `x̂`,
//! `ŷ` and `ẑ` only, and the world box of a turned face widens by how
//! it is turned. So an overlap read alone
//! makes "may these two meet" a fact about the pose. Two disjoint
//! convex hulls have a separating direction, and [`apart`] proposes
//! directions fixed to the pair rather than to the world:
//!
//! - the axis between the two items' anchors (the mean of each item's
//!   boundary vertices, which move with its body);
//! - every planar face's outward normal on either operand
//!   ([`OperandAxes`]) — a planar partner's normal, and the turned
//!   operand's own axes.
//!
//! and reads both items' supports either way along each, off their
//! covers ([`crate::cover::face_cover`], [`crate::cover::edge_cover`]),
//! so the gap between two of them does not depend on how the pair is
//! turned. Where nothing fixed to the pair's faces parts it, the supports
//! propose a direction themselves ([`parted_between`]).
//!
//! The one reading of two faces behind a box overlap,
//! `census::faces_apart`, starts with [`apart`] and reads on past it
//! with [`parted_by`]; it lives beside the census's depth and in-plane
//! readers, which it also reads, so this module reads no census.
//!
//! **Soundness.** Every cover holds its item's locus, so a gap decided
//! positive after both items' pads proves the loci disjoint: the same
//! certificate a non-overlap of the two padded world boxes gives, read
//! along another direction. An item with no cover, an anchor offset the
//! band cannot orient, or a gap in the band answers "not apart", which
//! keeps the caller's conservative verdict.

use geom::cover::{Cover, CoverSpan};
use geom_core::k_stats::{
    AttemptEnd, CandidateRead, Ended, Unanswered, Wanting, answered, check_unlogged, read_behind,
    read_in_turn, unlogged, unlogged_but_escalations,
};
use geom_core::{Band, Decide, DistanceFloor, Margin, Point3, Real, Sign, UnitVec3, Vec3};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::live::BoundaryMember;
use crate::nearest_points::{Step, nearest_to_origin};
use crate::validate::{decide, shown_apart};

geom_core::decisions! {
    /// Whether a direction holds two items apart.
    pub enum SeparatingRead {
        /// The two anchors stand apart.
        Axis,
        /// A face's normal has a length.
        Normal,
        /// The two stand apart along the direction.
        Gap,
        /// Some direction holds the two apart ([`parted_by`]'s answer).
        Apart,
        /// Some direction holds one no lower than the other ends
        /// ([`part_no_deeper`]'s answer).
        NoDeeper,
        /// Two candidate axes are one direction.
        ///
        /// How far two candidate axes part two points of the faces they
        /// were read off (metres): the sine between them at those faces'
        /// reach.
        SameAxis,
    }
}

/// One item a reach is read for: a face, an edge (the sweep's piercing
/// side), or a full circle or ball no body holds (the extent scan's
/// section of a sphere by a face's carrier plane, and the ball whose
/// escape it asks after).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Item<T: Real> {
    /// A face of its body.
    Face(FaceKey),
    /// An edge of its body.
    Edge(EdgeKey),
    /// A full circle; its body is not read.
    Circle(Circle<T>),
    /// The whole solid ball about `center` of radius `radius`, whatever
    /// part of its sphere a body's faces keep; its body is not read.
    Ball {
        /// The centre.
        center: Point3<T>,
        /// The radius.
        radius: T,
    },
}

/// The full circle of radius `radius` about its frame's origin, in the
/// plane square to its frame's axis.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Circle<T: Real> {
    /// The circle's frame: its centre, and the plane it lies in as the
    /// face it was read on holds it.
    pub(crate) frame: geom::Frame<T>,
    /// The radius.
    pub(crate) radius: T,
}

impl<T: Real> Circle<T> {
    /// The whole circle's cover. `None` for a datum that is not a finite
    /// number.
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic restated on a frame the caller holds, or a point read about a centre an arc-held ellipse derives: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    pub(crate) fn cover(&self) -> Option<Cover<T>> {
        Cover::arc(&self.frame, (self.radius, self.radius), CoverSpan::Whole)
    }
}

/// **The candidate axes `faces` give**: each planar face's outward
/// normal ([`planar_axis`]), one axis per direction. One the band cannot
/// read, or a face with no certified boundary edge, is left out, which
/// only drops a candidate.
///
/// **Two normals are one direction where the sine between them, levered
/// at the diameter of a ball about the faces given ([`reach`]), reads
/// Zero.** The sine is blind to sign, and so is a gap: along `−n` it is
/// the gap along `n`. The earlier normal is kept, and each later one is
/// read against the kept ones alone, so no chain of near pairs merges
/// two axes that are not themselves near. Undecided keeps both.
///
/// **What a merge can move.** The gap of two items along an axis is
/// `(q − p)·n` for a point of each, so for two items in the ball it
/// moves by at most ε (to second order in the angle) between the axis
/// dropped and the one kept. A pair parted by less than that past the
/// band can read "not apart", and never the other way: a gap decided
/// along any axis is the certificate, so the merge is taken off the log
/// (ledger row F61).
///
/// **Where the set is the same at every scalar**: over a nominal
/// (zero-width) box, but for a sine on the band's own edge. Over a wide
/// box it is the witness's where the symbolic tier proves the merged
/// normals one direction. Where it proves nothing (a plain enclosure, a
/// spent budget, a true tilt under ε), the leaf keeps axes its witness
/// merges.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F61): an undecided sine keeps both axes, each sound to read"
)]
pub(crate) fn face_axes<'b, T: Decide + 'b>(
    faces: impl IntoIterator<Item = (&'b Body<T>, FaceKey)>,
    band: Band,
) -> Vec<UnitVec3<T>> {
    let (planar, faces): (Vec<_>, Vec<_>) = faces
        .into_iter()
        .map(|(body, face)| (planar_axis(body, face, band), (body, face)))
        .unzip();
    let normals: Vec<UnitVec3<T>> = planar.into_iter().flatten().collect();
    if normals.len() < 2 {
        return normals;
    }
    let Some(lever) = reach(&faces) else {
        return normals;
    };
    let one_direction = |n: UnitVec3<T>, k: UnitVec3<T>| {
        let parted = Margin::levered(n.get().cross(k.get()).norm(), lever);
        matches!(
            check_unlogged(SeparatingRead::SameAxis, parted.value(), band, "F61"),
            Ok(Sign::Zero)
        )
    };
    unlogged("F61", || {
        let mut kept: Vec<UnitVec3<T>> = Vec::new();
        for n in normals {
            if !kept.iter().any(|&k| one_direction(n, k)) {
                kept.push(n);
            }
        }
        kept
    })
}

/// The diameter of a ball about `faces`: it holds the region of each
/// one that its carrier and boundary bound
/// ([`crate::cover::face_ball_unproven`]), a sphere's face with its
/// whole ball. A face they do not bound is left out. The ball need not
/// hold the cover of a spline edge between two curved faces, whose net
/// may reach past both, so what a merge moves there is ε scaled by how
/// far past it reaches. `None` where no face is bounded.
fn reach<T: Decide>(faces: &[(&Body<T>, FaceKey)]) -> Option<geom_core::Lever<T>> {
    let balls: Vec<_> = faces
        .iter()
        // cover-reader: refuses — the lever two candidate axes are read as one direction at: a looser cover levers the sine longer and merges fewer axes, so more are read
        .filter_map(|&(body, face)| crate::cover::face_ball_unproven(body, face))
        .collect();
    Some(geom_brep::ExtentBall::enclosing(&balls)?.diameter())
}

/// The world's axes, the directions a world box reads.
pub(crate) fn world_axes<T: Decide>() -> [UnitVec3<T>; 3] {
    [
        UnitVec3::exact_x(),
        UnitVec3::exact_y(),
        UnitVec3::exact_z(),
    ]
}

/// A planar face's outward normal as a unit direction, levered by how
/// far apart two of the face's points stand at least
/// ([`crate::cover::face_extent_below`]), the length it is consumed
/// over: the normal is a direction only where that reads definitely
/// positive, so the length is read from below. `None` for a face that is
/// not planar, one with no certified boundary edge, or a normal the band
/// cannot read.
pub(crate) fn planar_axis<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Option<UnitVec3<T>> {
    let n = crate::face_normal::face_outward_normal(body, face)?;
    // cover-reader: refuses — the face's boundary edges' extents from below lever whether its normal has a length, decided positive: a shorter arm only refuses a normal, never admits one the face's full extent would not
    let arm = crate::cover::face_extent_below(body, face)?;
    UnitVec3::levered(n.vec(), SeparatingRead::Normal, band, arm).ok()
}

/// **One operand pair's candidate axes** ([`face_axes`] over every face
/// of both), read on first use and then shared by every item pair the
/// caller asks about, so a stage that reads many pairs walks the
/// operands' faces once. An all-planar operation whose world boxes never
/// overlap reads none.
///
/// Every candidate direction is sound to read (the certificate is the
/// gap along it), so a stage whose bodies are split between two reads
/// keeps the first read's axes: the split faces lie on the carriers
/// that gave them.
///
/// **They leave no verdict**, so that the first pair to ask holds none a
/// later one lacks: they are the directions proposed, and what a pair
/// rests on is the gap decided along one (ledger row F61). A normal the
/// band did not read does leave its escalation: a narrower box may read
/// it, and offer the direction. So they are no
/// [`Kept`](crate::kept_reading::Kept), whose reading a pair does rest on,
/// and which leaves it with the first asker that the record keeps.
pub(crate) struct OperandAxes<T: Real>(std::cell::OnceCell<Vec<UnitVec3<T>>>);

impl<T: Decide> OperandAxes<T> {
    /// Not yet read.
    pub(crate) fn new() -> Self {
        Self(std::cell::OnceCell::new())
    }

    /// The axes of the pair `a`, `b`: read now on the first call, and
    /// the first call's thereafter.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F61): the directions proposed to every pair, read once for all of them"
    )]
    pub(crate) fn of(&self, a: &Body<T>, b: &Body<T>, band: Band) -> &[UnitVec3<T>] {
        self.0.get_or_init(|| {
            let faces = a.faces().map(|(f, _)| (a, f));
            let faces = faces.chain(b.faces().map(|(f, _)| (b, f)));
            unlogged_but_escalations("F61", || face_axes(faces, band), |_| true)
        })
    }
}

/// Whether `x`'s item and `y`'s item are certainly apart: [`parted`],
/// with a reading refused as good as none that parts them.
///
/// # Panics
///
/// As [`parted`].
pub(crate) fn apart<T: geom_brep::ScalarLanes>(
    x: (&Body<T>, Item<T>),
    y: (&Body<T>, Item<T>),
    axes: &[UnitVec3<T>],
    pad: f64,
    band: Band,
) -> bool {
    parted(x, y, axes, pad, band) == Some(true)
}

/// **What a pair that no direction parts holds**, by the reading behind the
/// test ([`NotShownApart::read`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PairHolds {
    /// Nothing. A member that the test parts says so too.
    Clear,
    /// The two items share a point, so the test parts no member.
    SharesAPoint,
    /// Neither is known, or a later question reads the pair again: a member
    /// that the test parts goes another way.
    Unanswered,
}

impl PairHolds {
    /// What a search makes of a pair whose answer is all that it asks.
    pub(crate) const fn read(self) -> CandidateRead {
        match self {
            Self::Clear => CandidateRead::Clear,
            Self::SharesAPoint => CandidateRead::Stands,
            Self::Unanswered => CandidateRead::Unread,
        }
    }
}

/// **The separating test in front of a pair's own reading**, off the record:
/// `None` where `test` shows the pair apart, which clears it with no more
/// read. Otherwise the pair is read whole ([`NotShownApart::read`]).
///
/// The directions of `axes` that `test` is handed are asked for ahead of it,
/// on the record: they are read once, for every pair of `x` and `y`, so a
/// normal that they leave undecided is a direction that each later pair goes
/// without, whatever this one comes to.
pub(crate) fn unparted<T: Decide>(
    axes: &OperandAxes<T>,
    (x, y): (&Body<T>, &Body<T>),
    band: Band,
    test: impl FnOnce(&[UnitVec3<T>]) -> bool,
) -> Option<NotShownApart> {
    let axes = axes.of(x, y, band);
    unparted_by(|| test(axes))
}

/// [`unparted`], its directions in hand.
fn unparted_by(test: impl FnOnce() -> bool) -> Option<NotShownApart> {
    let why = "the pair is read whole, and its answer is the record's";
    let (apart, unread) = Wanting::reading(why, test);
    (!apart).then_some(NotShownApart(unread))
}

/// A pair that a separating test did not show apart, with what the test left
/// undecided ([`unparted`]).
#[must_use = "a pair not shown apart is read whole, and may rest on the test"]
pub(crate) struct NotShownApart(Wanting);

impl NotShownApart {
    /// **The pair's answer, by the reading `read` behind the test**, and `holds`
    /// says which it is. Where it is one, and rests on nothing undecided, the
    /// record holds it and nothing of the test. Anywhere else what the test left
    /// undecided stays, ahead of the pair's own ([`read_behind`]).
    pub(crate) fn read<R>(
        self,
        read: impl FnOnce() -> R,
        holds: impl FnOnce(&R) -> PairHolds,
    ) -> R {
        read_behind(self.0, read, |out, undecided| {
            undecided || holds(out) == PairHolds::Unanswered
        })
    }
}

/// **Whether `x`'s item and `y`'s item are apart**: their reaches,
/// each widened by `pad`, separate along the axis between their anchors
/// or along one of `axes` ([`face_axes`]). An item's cover holds in every
/// frame, so each side's is read once for all the directions. `Some(false)`
/// where each direction was read and none parts the two (a gap whose box
/// reaches the band's far edge leaves its escalation), and `None` where an item has no cover, so that
/// nothing was read.
///
/// # Panics
///
/// As [`crate::cover::face_cover`]: each item is one the caller read
/// out of its body, and a torn hop past it is a kernel bug.
pub(crate) fn parted<T: geom_brep::ScalarLanes>(
    x: (&Body<T>, Item<T>),
    y: (&Body<T>, Item<T>),
    axes: &[UnitVec3<T>],
    pad: f64,
    band: Band,
) -> Option<bool> {
    let held = (std::cell::OnceCell::new(), std::cell::OnceCell::new());
    let of_x = |_| held.0.get_or_init(|| cover(x.0, x.1, band)).clone();
    let of_y = |_| held.1.get_or_init(|| cover(y.0, y.1, band)).clone();
    parted_by(x, y, axes, pad, band, (&of_x, &of_y))
}

/// **Every reading `true`**, read in turn to the first that is not: that
/// one's answer, `None` where it refused.
pub(crate) fn every(readings: impl IntoIterator<Item = Option<bool>>) -> Option<bool> {
    readings
        .into_iter()
        .find(|read| *read != Some(true))
        .unwrap_or(Some(true))
}

/// **Whether one of `proofs` shows a pair apart**, each a proof by itself and
/// so an attempt at one question ([`SeparatingRead::Apart`]): one that shows
/// it leaves nothing that the others left undecided. Where none does, one
/// escalation stands for all of them, or, with nothing undecided and none
/// refused, the answer that nothing parts the two. `None` where none
/// parts them and one refused.
pub(crate) fn any_parts<P>(
    proofs: impl IntoIterator<Item = P>,
    parts: impl FnMut(P) -> Option<bool>,
) -> Option<bool> {
    any_shows(SeparatingRead::Apart, proofs, parts)
}

/// [`any_parts`]' reading of any `question` that each of `proofs` answers yes
/// by itself.
pub(crate) fn any_shows<P>(
    question: impl geom_core::decision::Names,
    proofs: impl IntoIterator<Item = P>,
    mut shows: impl FnMut(P) -> Option<bool>,
) -> Option<bool> {
    // An attempt that fails reports whether it was refused. A smaller box may
    // read what was (a cover whose points are no numbers over this one), so
    // beside a refusal nothing is final.
    let read = read_in_turn(question, proofs, |proof| {
        let shows = shows(proof);
        let ended = |ending, refused| {
            Err(Ended {
                ending,
                report: refused,
            })
        };
        Ok::<_, core::convert::Infallible>(match shows {
            Some(true) => Ok(Sign::Positive),
            Some(false) => ended(AttemptEnd::Unread, false),
            None => ended(AttemptEnd::Unsettled, true),
        })
    });
    let left = |attempts: Vec<(AttemptEnd, bool)>| {
        let refused = attempts.iter().any(|(_, refused)| *refused);
        (!refused).then_some(false)
    };
    match read {
        Ok(Ok(_)) => Some(true),
        // reader_door: door — the question's own escalation is on the record, and the caller reads the pair on
        Ok(Err(Unanswered::Escalated { attempts, .. })) => left(attempts),
        // reader_door: door — nothing shows it: that answer is recorded here, unless a reading refused, which is no answer
        Ok(Err(Unanswered::Unrecorded { attempts })) => {
            let left = left(attempts);
            if left.is_some() {
                answered(question, Sign::Negative);
            }
            left
        }
        Err(never) => match never {},
    }
}

/// One item's cover, read along an aim: its plain cover ([`cover`]), or
/// for a face one that reads one more constraint off the aim
/// ([`crate::cover::face_cover_toward`]). `None` for an item with none.
pub(crate) type CoverAlong<'r, T> = dyn Fn(UnitVec3<T>) -> Option<Cover<T>> + 'r;

/// [`parted`], with each side's cover along a direction read by its own of
/// `covers`, `x`'s first.
///
/// **One question, its directions tried in turn**: the record holds its
/// answer (`SeparatingRead::Apart`) and none of the directions tried, so a
/// wide box that tries more of them than its members do leaves the record
/// they leave. Where none parts the two and one did not decide, the record
/// holds that escalation instead, and a narrower box may decide it.
///
/// # Panics
///
/// As [`parted`], and as `covers`.
pub(crate) fn parted_by<T: Decide>(
    (x, xi): (&Body<T>, Item<T>),
    (y, yi): (&Body<T>, Item<T>),
    axes: &[UnitVec3<T>],
    pad: f64,
    band: Band,
    covers: (&CoverAlong<'_, T>, &CoverAlong<'_, T>),
) -> Option<bool> {
    // The axis between the two anchors first, then the ones handed in.
    let anchors = (anchor(x, xi), anchor(y, yi));
    // Both items are read from one point beside them.
    let from = anchors.0.or(anchors.1).unwrap_or_else(Point3::origin);
    let directions = core::iter::once(None).chain(axes.iter().copied().map(Some));
    let unparted = || Ended {
        ending: AttemptEnd::Unread,
        report: (),
    };
    // Whether some direction found an item with no cover to read along it.
    let mut uncovered = false;
    let read = read_in_turn(SeparatingRead::Apart, directions, |dir| {
        let dir = match dir {
            Some(dir) => Some(dir),
            None => (anchors.0.zip(anchors.1))
                .and_then(|(p, q)| UnitVec3::new(q - p, SeparatingRead::Axis, band).ok()),
        };
        let parts = dir.map(|dir| apart_along(covers, from, dir, pad, band));
        uncovered |= parts == Some(None);
        Ok::<_, core::convert::Infallible>(if parts == Some(Some(true)) {
            Ok(Sign::Positive)
        } else {
            Err(unparted())
        })
    });
    match read {
        Ok(Ok(_)) => Some(true),
        // reader_door: door — the question's own escalation is on the record, and the caller reads the pair on
        Ok(Err(Unanswered::Escalated { .. })) => (!uncovered).then_some(false),
        // reader_door: door — no direction tried parts the two: that answer is recorded here, and one that had no cover to read is the caller's to name
        Ok(Err(Unanswered::Unrecorded { .. })) => {
            answered(SeparatingRead::Apart, Sign::Negative);
            (!uncovered).then_some(false)
        }
        Err(never) => match never {},
    }
}

/// How many directions [`between`] looks along.
// work-bound: construction — which direction is proposed turns on how many are taken, where no step ends the walk first
const STEPS: usize = 24;

/// **Whether a direction read off the two items' own supports parts them**
/// ([`between`]), for a pair that no direction of theirs parts: `held` is each
/// item's plain cover, which proposes, and `covers` its cover along the
/// direction, as [`parted_by`] reads it. The gap along the direction is the
/// proof, decided as along any other. `None` where a cover has no number to look
/// by or is refused along it; `Some(false)` where nothing is proposed.
///
/// **The direction is a choice** (`[scalars]`): found at `f64` on the two covers'
/// middles ([`Cover::middle`]), and one direction for every member of a box. So a gap along it is
/// decided for each member. That none is there is said of the direction
/// proposed: a member far enough from the middle may find another that parts it.
pub(crate) fn parted_between<T: Decide>(
    (x, xi): (&Body<T>, Item<T>),
    (y, yi): (&Body<T>, Item<T>),
    held: (&Cover<T>, &Cover<T>),
    pad: f64,
    band: Band,
    covers: (&CoverAlong<'_, T>, &CoverAlong<'_, T>),
) -> Option<bool> {
    let anchors = [anchor(x, xi), anchor(y, yi)];
    let [Some(p), Some(q)] = anchors else {
        return Some(false);
    };
    // Both are read from one point, the same whichever of the two is first.
    let from = mean([p, q])?;
    let middles = (held.0.middle()?, held.1.middle()?);
    let Some(d) = between(
        (&middles.0, &middles.1),
        middle(q - p)?,
        middle(from - Point3::origin())?,
    ) else {
        return Some(false);
    };
    let dir = UnitVec3::new(aimed_along(d), SeparatingRead::Axis, band).ok()?;
    apart_along(covers, from, dir, pad, band)
}

/// **The direction from `x` to `y` that parts them farthest, of those that the
/// walk to their nearest points looks along** ([`nearest_to_origin`]), from the
/// vector `start` between a point of each. The two supports along a direction
/// are reached at two points, and the vector between those is the walk's next.
///
/// Nothing a step comes to is a proof, and no tolerance ends the walk: it ends
/// after [`STEPS`], or where no step is left to take. `None` for a start of no length,
/// or one whose first step is no number.
///
/// **The other order is the mirror**: `between((y, x), -start, from)` looks along
/// the same directions turned about, number for number, and finds this one so.
fn between(
    (x, y): (&Cover<f64>, &Cover<f64>),
    start: Vec3<f64>,
    from: Vec3<f64>,
) -> Option<Vec3<f64>> {
    let from = Point3::origin() + from;
    let mut widest: Option<(f64, Vec3<f64>)> = None;
    nearest_to_origin(start, STEPS, Step::Borne, |z| {
        let (d, length) = z.direction_and_length();
        if length == 0.0 {
            return None;
        }
        let across = y.support_point_from(from, -d) - x.support_point_from(from, d);
        let gap = across.dot(d);
        if !gap.is_finite() {
            return None;
        }
        if widest.is_none_or(|(most, _)| gap > most) {
            widest = Some((gap, d));
        }
        // A gap as wide as the vector is long is the widest there is.
        (gap < length).then_some(across)
    });
    widest.map(|(_, d)| d)
}

/// The middle of `v`'s box ([`geom_core::SpanLocate::middle`]); `None` for no number.
fn middle<T: Decide>(v: Vec3<T>) -> Option<Vec3<f64>> {
    Some(Vec3::new(v.x.middle()?, v.y.middle()?, v.z.middle()?))
}

/// **A direction the code chose to look along, at the lane's scalar**: a place
/// ([`Real::from_place`]), one direction for every member of a box.
fn aimed_along<T: Real>(d: Vec3<f64>) -> Vec3<T> {
    d.map(|x| T::from_place(x))
}

/// [`parted_by`] along one direction, each item read from `from`: `None`
/// where one has no cover.
fn apart_along<T: Decide>(
    (x, y): (&CoverAlong<'_, T>, &CoverAlong<'_, T>),
    from: Point3<T>,
    dir: UnitVec3<T>,
    pad: f64,
    band: Band,
) -> Option<bool> {
    let along = |cover: &CoverAlong<'_, T>| Some(cover(dir)?.range_along(from, dir.get()));
    Some(ranges_apart(along(x)?, along(y)?, pad, band))
}

/// Whether two items' ranges along one direction, read from one point
/// ([`Cover::range_along`]) and each widened by `pad`, are apart.
pub(crate) fn ranges_apart<T: Decide>(
    (xl, xh): (T, T),
    (yl, yh): (T, T),
    pad: f64,
    band: Band,
) -> bool {
    // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a band, or a knob's
    //   override, held as f64: the band's sweep pad, a tolerance
    let pads = T::from_f64(2.0 * pad);
    let gap = DistanceFloor::of((yl - xh).max(xl - yh)).less(pads);
    shown_apart(SeparatingRead::Gap, gap, band)
}

/// Whether the gap between two items' supports along one direction is decided
/// zero or positive. One that is not decided parts nothing there.
fn no_deeper<T: Decide>(gap: T, band: Band) -> bool {
    let gap = Margin::of(gap).zero_as_read();
    matches!(
        decide(SeparatingRead::Gap, gap, band),
        Ok(Sign::Zero | Sign::Positive)
    )
}

/// **Whether one of `x`'s and `y`'s items lies no higher than the other
/// begins along one of `axes`**: the gap between their supports there is
/// decided zero or positive, so the two share no point past the band, however
/// they touch. What an item bounds has its supports, so two solids whose
/// every face is an item hold no material in common.
///
/// Where [`apart`] widens each item by the sweep's pad and asks for a gap
/// past it, this asks of the covers themselves: a touch is what it is for.
pub(crate) fn part_no_deeper<T: geom_brep::ScalarLanes>(
    (x, xs): (&Body<T>, &[Item<T>]),
    (y, ys): (&Body<T>, &[Item<T>]),
    axes: &[UnitVec3<T>],
    from: Point3<T>,
    band: Band,
) -> bool {
    let directions = axes.iter().copied();
    let read = read_in_turn(SeparatingRead::NoDeeper, directions, |dir| {
        let of =
            |body, items: &[Item<T>]| support_along(body, items.iter().copied(), from, dir, band);
        let gap = of(x, xs)
            .zip(of(y, ys))
            .map(|((xl, xh), (yl, yh))| (yl - xh).max(xl - yh));
        Ok::<_, core::convert::Infallible>(if gap.is_some_and(|gap| no_deeper(gap, band)) {
            Ok(Sign::Positive)
        } else {
            Err(Ended {
                ending: AttemptEnd::Unread,
                report: (),
            })
        })
    });
    match read {
        Ok(Ok(_)) => true,
        // reader_door: door — the question's own escalation is on the record, and the caller reads the pair on
        Ok(Err(Unanswered::Escalated { .. })) => false,
        // reader_door: door — no direction read parts the two: that answer is recorded here, and the caller reads the pair on
        Ok(Err(Unanswered::Unrecorded { .. })) => {
            answered(SeparatingRead::NoDeeper, Sign::Negative);
            false
        }
        Err(never) => match never {},
    }
}

/// **The directions two curved carriers touch along**, by their placements
/// `x` and `y` ([`geom::Surface::frame`]): from one to the other, the same
/// square to either's axis, and the common perpendicular of the two axes. Two
/// spheres touch along the first, a sphere and a cylinder or two parallel
/// cylinders along the second, two crossed cylinders along the last. One the
/// band cannot orient is left out, which only drops a candidate.
pub(crate) fn touching_axes<T: Decide>(
    x: geom::Frame<T>,
    y: geom::Frame<T>,
    band: Band,
) -> Vec<UnitVec3<T>> {
    let d = y.origin() - x.origin();
    let square = |v: Vec3<T>, axis: Vec3<T>| v - axis * v.dot(axis);
    let (u, w) = (x.axis(), y.axis());
    [d, square(d, u), square(d, w), u.cross(w)]
        .into_iter()
        .filter_map(|v| UnitVec3::new(v, SeparatingRead::Axis, band).ok())
        .collect()
}

/// The span of `items` along `dir`, read from `from`: the ends of their
/// covers' ranges there ([`Cover::range_along`]). `None` where an item has no
/// cover, or there is no item.
pub(crate) fn support_along<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    items: impl IntoIterator<Item = Item<T>>,
    from: Point3<T>,
    dir: UnitVec3<T>,
    band: Band,
) -> Option<(T, T)> {
    let d = dir.get();
    let mut span: Option<(T, T)> = None;
    for item in items {
        let (lo, hi) = cover(body, item, band)?.range_along(from, d);
        span = Some(span.map_or((lo, hi), |(l, h)| (l.min(lo), h.max(hi))));
    }
    span
}

/// An item's cover; a ball's is its tube with no spine.
fn cover<T: geom_brep::ScalarLanes>(body: &Body<T>, item: Item<T>, band: Band) -> Option<Cover<T>> {
    match item {
        // cover-reader: refuses — an item's cover, face or edge, that the narrow phase reads its supports off: looser closes a gap that parts the pair
        Item::Face(f) => crate::cover::face_cover(body, f, band).ok(),
        // cover-reader: refuses — an item's cover, face or edge, that the narrow phase reads its supports off: looser closes a gap that parts the pair
        Item::Edge(e) => crate::cover::edge_cover(body, e).ok(),
        Item::Circle(circle) => circle.cover(),
        Item::Ball { center, radius } => Cover::tube(
            &geom::Frame::of_motion(&geom_core::RigidMotion::identity().with_origin(center)),
            T::zero(),
            radius,
        ),
    }
}

/// The mean of an item's boundary vertices, or a circle's or ball's
/// centre — a point that moves with its body. `None` for a face whose
/// boundary has no vertex.
pub(crate) fn anchor<T: Decide>(body: &Body<T>, item: Item<T>) -> Option<Point3<T>> {
    use crate::cover::edge_end_point;
    let mut points = Vec::new();
    match item {
        Item::Edge(ek) => {
            let e = crate::live::proven(&body.edges, ek, crate::entity::EntityId::Edge);
            points.push(edge_end_point(body, ek, e.he_plus, "he_plus"));
            points.push(edge_end_point(body, ek, e.he_minus, "he_minus"));
        }
        Item::Face(f) => {
            let face = body.proven_face(f);
            for member in face.boundary() {
                points.push(match member {
                    BoundaryMember::Isolated { point, .. } => point,
                    BoundaryMember::Edge { edge, .. } => {
                        let ek = edge.key();
                        edge_end_point(body, ek, edge.record().he_plus, "he_plus")
                    }
                });
            }
        }
        Item::Circle(Circle { frame, .. }) => return Some(frame.origin()),
        Item::Ball { center, .. } => return Some(center),
    }
    mean(points)
}

/// The mean of `points`; `None` for none.
pub(crate) fn mean<T: Real>(points: impl IntoIterator<Item = Point3<T>>) -> Option<Point3<T>> {
    let mut sum = Vec3::new(T::zero(), T::zero(), T::zero());
    let mut n = 0u32;
    for p in points {
        sum = sum + Vec3::new(p.x, p.y, p.z);
        n += 1;
    }
    (n > 0).then(|| {
        let k = T::one() / T::integer(n);
        Point3::new(sum.x * k, sum.y * k, sum.z * k)
    })
}

#[cfg(test)]
mod wall_pairs_fuzz;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom::Surface;
    use geom_core::k_stats::{Bracket, CandidateRead, SearchSite, read_candidate};
    use geom_core::sym::with_session;
    use geom_core::{Interval, ParamSymbol, RigidMotion, Sym, SymBudget, Tol};

    use super::*;
    use crate::test_support_fixtures::{
        CylFrame, brick, cyl_wall_sheet, geometric_cube, mapped_cube,
    };

    /// The axes read off every face of `a` and of `b`.
    fn axes_of<T: geom_brep::ScalarLanes>(a: &Body<T>, b: &Body<T>, band: Band) -> usize {
        OperandAxes::new().of(a, b, band).len()
    }

    /// A turn by `angle` about `axis`.
    fn turn<T: Decide>(axis: (f64, f64, f64), angle: T, band: Band) -> RigidMotion<T> {
        let axis = Vec3::new(axis.0, axis.1, axis.2).map(T::from_f64);
        let axis = UnitVec3::new(axis, SeparatingRead::Axis, band).unwrap();
        RigidMotion::rotation(axis, angle).unwrap()
    }

    /// The axes of a unit cube turned by `angle` and of its copy turned
    /// there in two steps, so the two round apart, and then by `apart`
    /// about another axis.
    fn two_turned_cubes<T: crate::props::AtRestPolicy>(angle: T, apart: f64) -> usize {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let cube = geometric_cube::<T>(tol).body;
        let turned = |body: &Body<T>, axis: (f64, f64, f64), by: T| {
            crate::transform::transform_rigid(body, &turn(axis, by, band)).unwrap()
        };
        let (about, step) = ((1.0, 2.0, 3.0), T::from_f64(0.3));
        let copy = turned(&turned(&cube, about, step), about, angle - step);
        let copy = turned(&copy, (3.0, -1.0, 2.0), T::from_f64(apart));
        axes_of(&turned(&cube, about, angle), &copy, band)
    }

    /// `read` at the scalar a drive's leaves run at, over a wide box.
    fn leaf<R>(read: impl FnOnce(Sym<Interval>) -> R) -> R {
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let (lo, hi) = (0.7, 0.701);
        let symbol = ParamSymbol::new(test_utils::symbol_id("driven"));
        let over = Interval::from_bounds(lo, hi);
        with_session(budget, || read(Sym::param_over(symbol, over, lo, hi))).0
    }

    /// The search the pairs below are candidates of.
    const SEARCH: SearchSite = SearchSite::new("screened_pair", "the test's one pair");

    /// What a pair's reading behind the test comes to.
    #[derive(Clone, Copy, Debug)]
    enum Behind {
        /// With nothing left open.
        Holds(PairHolds),
        /// Clear, over a reading left in the band.
        ClearOverAnOpenOne,
        /// Clear, over a search's candidate left unread, with no margin to say
        /// so.
        ClearOverAnUnreadOne,
    }

    /// The names a record holds: its verdicts', and what it leaves open.
    type Names = (Vec<String>, Vec<String>);

    fn unit_brick<T: crate::props::AtRestPolicy>(tol: Tol) -> Body<T> {
        brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol)
    }

    /// The unit brick's face whose outward normal is `side` along `x`: the same
    /// key at every scalar.
    fn brick_face(side: f64) -> FaceKey {
        let tol = Tol::witness();
        let (body, band) = (unit_brick::<f64>(tol), Band::linear(tol).unwrap());
        let normal = |f| planar_axis(&body, f, band).unwrap().get().x;
        let found = body.faces().map(|(f, _)| f).find(|&f| normal(f) == side);
        found.unwrap()
    }

    /// Two unit bricks, the second moved along `x` to stand `gap` clear of the
    /// first past both pads, as a search's one candidate: what its record
    /// holds.
    fn candidate<T: crate::props::AtRestPolicy>(gap: T, behind: Behind) -> Names {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let pad = crate::boxes::sweep_pad(band);
        let brick = unit_brick::<T>(tol);
        let by = gap + T::from_f64(1.0 + 2.0 * pad);
        let by = RigidMotion::translation(Vec3::new(by, T::zero(), T::zero())).unwrap();
        let other = crate::transform::transform_rigid(&brick, &by).unwrap();
        let (x, y) = (brick_face(1.0), brick_face(-1.0));
        let bracket = Bracket::open();
        read_candidate(SEARCH, [0, 0], || {
            let test = || {
                apart(
                    (&brick, Item::Face(x)),
                    (&other, Item::Face(y)),
                    &world_axes(),
                    pad,
                    band,
                )
            };
            let Some(pair) = unparted_by(test) else {
                return (CandidateRead::Clear, ());
            };
            let read = || match behind {
                Behind::Holds(holds) => holds,
                Behind::ClearOverAnOpenOne => {
                    let in_band = Margin::of(3.0 * band.zero());
                    let _ = decide(SeparatingRead::Normal, in_band, band);
                    PairHolds::Clear
                }
                Behind::ClearOverAnUnreadOne => {
                    read_candidate(SEARCH, [0, 0], || (CandidateRead::Unread, ()));
                    PairHolds::Clear
                }
            };
            (pair.read(read, |holds| *holds).read(), ())
        });
        let record = bracket.finish();
        (
            record
                .verdicts
                .iter()
                .map(|v| v.predicate.to_string())
                .collect(),
            record
                .escalations
                .iter()
                .map(|e| e.predicate().to_string())
                .collect(),
        )
    }

    /// `candidate` over the box of `gap` from `lo` to `hi`, as a leaf reads it.
    fn over(lo: f64, hi: f64, behind: Behind) -> Names {
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let symbol = ParamSymbol::new(test_utils::symbol_id("gap"));
        let gap = Interval::from_bounds(lo, hi);
        with_session(budget, || {
            candidate(Sym::param_over(symbol, gap, lo, hi), behind)
        })
        .0
    }

    /// **A gap whose sign turns inside the box leaves nothing where the pair is
    /// read clear**: the member that the test parts, the one that it does not
    /// and the box hold one record, and it is empty. Red where the test's own
    /// reading stays on the record, decided or not.
    #[test]
    fn a_pair_read_clear_holds_its_members_record() {
        let nothing = (Vec::new(), Vec::new());
        for gap in [1e-3, -1e-3, 0.0] {
            assert_eq!(
                candidate(gap, Behind::Holds(PairHolds::Clear)),
                nothing,
                "a member at {gap}"
            );
        }
        assert_eq!(
            over(-1e-3, 1e-3, Behind::Holds(PairHolds::Clear)),
            nothing,
            "the box"
        );
    }

    /// **A pair that shares a point holds nothing of the test**, over a box
    /// whose width leaves the gap undecided. Red where the test's reading stays.
    #[test]
    fn a_pair_that_shares_a_point_holds_nothing_of_the_test() {
        let nothing = (Vec::new(), Vec::new());
        assert_eq!(
            candidate(-1e-3, Behind::Holds(PairHolds::SharesAPoint)),
            nothing,
            "a member"
        );
        assert_eq!(
            over(-1e-3, 1e-3, Behind::Holds(PairHolds::SharesAPoint)),
            nothing,
            "the box"
        );
    }

    /// **A pair with no answer rests on the test**: where the reading behind it
    /// does not answer, or rests on something undecided itself, a member that the
    /// test parts goes another way, so the gap that turns inside the box is left
    /// open. A member's gap is decided and leaves nothing. Red where the test is
    /// dropped whatever the reading came to.
    #[test]
    fn a_pair_with_no_answer_leaves_the_turning_gap_open() {
        let apart = "topo::SeparatingRead::Apart".to_owned();
        for behind in [
            Behind::Holds(PairHolds::Unanswered),
            Behind::ClearOverAnOpenOne,
            Behind::ClearOverAnUnreadOne,
        ] {
            let (_, open) = over(-1e-3, 1e-3, behind);
            assert!(open.contains(&apart), "the box, {behind:?}: {open:?}");
            let (_, open) = candidate(-1e-3, behind);
            assert!(!open.contains(&apart), "a member, {behind:?}: {open:?}");
        }
    }

    /// **A test that stays stands ahead of the reading behind it**, as it was
    /// asked: a drive goes by the first undecided reading alone, and refuses the
    /// leaf where that one lies in the band at every member. Red where the test
    /// is left after the pair's own.
    #[test]
    fn a_test_that_stays_stands_ahead_of_the_reading_behind_it() {
        let (_, open) = over(-1e-3, 1e-3, Behind::ClearOverAnOpenOne);
        let asked = [
            "topo::SeparatingRead::Apart",
            "topo::SeparatingRead::Normal",
        ];
        assert_eq!(open, asked);
    }

    /// **A reading that two pairs share is left once**, though each pair reads
    /// it behind a test of its own. Red where the reading behind a test
    /// runs in a frame of its own, which leaves a copy for each pair.
    #[test]
    fn a_reading_two_unparted_pairs_share_is_left_once() {
        let band = Band::linear(Tol::witness()).unwrap();
        let shared = crate::kept_reading::Kept::new();
        let derive = || decide(SeparatingRead::Normal, Margin::of(1.0), band).unwrap();
        let bracket = Bracket::open();
        for at in 0..2 {
            read_candidate(SEARCH, [0, at], || {
                let read = || {
                    shared.get(derive);
                    PairHolds::SharesAPoint
                };
                let pair = unparted_by(|| false).unwrap();
                (pair.read(read, |holds| *holds).read(), ())
            });
        }
        assert_eq!(bracket.finish().verdicts.len(), 1);
    }

    /// **Each pair that rests on a shared open reading keeps its own test's**,
    /// though the record holds the shared one once, with the first to ask: one
    /// pair read clear over it and one that shares a point, in either order.
    /// Red where a pair is asked what its reading added to the record, and not
    /// what it rests on: the second keeps nothing then.
    #[test]
    fn pairs_that_share_an_open_reading_each_keep_their_own_test() {
        let band = Band::linear(Tol::witness()).unwrap();
        let undecided = |of| decide(of, Margin::of(3.0 * band.zero()), band).is_ok();
        for order in [
            [PairHolds::Clear, PairHolds::SharesAPoint],
            [PairHolds::SharesAPoint, PairHolds::Clear],
        ] {
            let shared = crate::kept_reading::Kept::new();
            let bracket = Bracket::open();
            for (at, came_to) in order.into_iter().enumerate() {
                read_candidate(SEARCH, [0, at], || {
                    let read = || {
                        shared.get(|| undecided(SeparatingRead::Normal));
                        came_to
                    };
                    let pair = unparted_by(|| undecided(SeparatingRead::Gap)).unwrap();
                    (pair.read(read, |holds| *holds).read(), ())
                });
            }
            let left = bracket.finish().escalations;
            let left = |of: SeparatingRead| {
                let of = of.erased();
                left.iter().filter(|e| e.predicate() == of).count()
            };
            let counts = (left(SeparatingRead::Normal), left(SeparatingRead::Gap));
            assert_eq!(counts, (1, 2), "the shared one and each test's: {order:?}");
        }
    }

    /// **A direction left undecided stays on the record**, whatever the pair
    /// that first asked for it came to: shown apart, or read clear. The brick is
    /// turned by so wide a box that no normal of it is decided. Red where the
    /// directions are asked for inside the first pair's test, which drops what
    /// they left open with that pair's own.
    #[test]
    fn an_axis_left_undecided_outlives_the_pair_that_asked_first() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let brick = unit_brick::<Interval>(tol);
        let by = turn((0.0, 0.0, 1.0), Interval::from_bounds(0.0, 2.0), band);
        let turned = crate::transform::transform_rigid(&brick, &by).unwrap();
        let left_by = |read: &dyn Fn()| {
            let bracket = Bracket::open();
            read();
            let left = bracket.finish().escalations;
            left.iter().map(|e| e.predicate()).collect::<Vec<_>>()
        };
        let alone = left_by(&|| {
            OperandAxes::new().of(&brick, &turned, band);
        });
        assert!(!alone.is_empty(), "the turned normals are undecided");
        for apart in [true, false] {
            let left = left_by(&|| {
                let axes = OperandAxes::new();
                for at in 0..2 {
                    read_candidate(SEARCH, [0, at], || {
                        let pair = unparted(&axes, (&brick, &turned), band, |_| apart);
                        let clear = pair.map_or(PairHolds::Clear, |pair| {
                            pair.read(|| PairHolds::Clear, |holds| *holds)
                        });
                        (clear.read(), ())
                    });
                }
            });
            assert_eq!(left, alone, "the first pair shown apart: {apart}");
        }
    }

    /// **A pair shown apart is read no further.** Red where the reading behind
    /// the test runs for it.
    #[test]
    fn a_pair_shown_apart_is_read_no_further() {
        assert!(unparted_by(|| true).is_none());
        let open = candidate(1e-3, Behind::ClearOverAnOpenOne).1;
        assert_eq!(open, Vec::<String>::new());
    }

    /// **The axis set is the same at every scalar over a nominal box**:
    /// two cubes turned alike read three directions, and six where one is
    /// turned further by far more than the band, at `f64` and at a
    /// zero-width enclosure. Red where two normals are compared by what
    /// the scalar's rounding made of them.
    #[test]
    fn the_axes_of_a_turned_pair_are_the_same_at_every_scalar() {
        let eps = Band::linear(Tol::witness()).unwrap().zero();
        for (apart, axes) in [(0.0, 3), (eps * 1e-2, 3), (eps * 1e3, 6)] {
            let point = two_turned_cubes::<f64>(0.7, apart);
            assert_eq!(point, axes, "f64, {apart:e} apart");
            let enclosed = two_turned_cubes(Interval::from_bounds(0.7, 0.7), apart);
            assert_eq!(enclosed, axes, "a zero-width enclosure, {apart:e} apart");
        }
    }

    /// **A leaf over a wide box merges what is one direction all over
    /// it**: the same two cubes over a box of turns, at the scalar a
    /// drive's leaves run at, read the three directions the witness does.
    /// Red where the merge reads the normals' enclosures apart, which are
    /// a box wide.
    #[test]
    fn a_leafs_box_of_turns_reads_the_axes_its_witness_does() {
        assert_eq!(leaf(|t| two_turned_cubes(t, 0.0)), 3);
    }

    /// **What the merge tells apart**, each case five axes: bricks that
    /// share the axis they are tilted about, and no other.
    ///
    /// - A tilt under ε a metre is read at the bricks' reach. Red where
    ///   the lever is dropped.
    /// - A tilt the band does not decide keeps both. Red where it merges.
    /// - Three normals in a row, each within ε of the next at the reach:
    ///   the second goes into the first and the third stays. Red where a
    ///   normal is read against one already dropped.
    #[test]
    fn the_merge_reads_the_tilt_at_the_reach_against_the_kept_axes() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let eps = band.zero();
        let tilted = |half: f64, tilt: f64| {
            let span = (-half, half);
            let cube = brick::<f64>(span, span, span, tol);
            crate::transform::transform_rigid(&cube, &turn((0.0, 1.0, 0.0), tilt, band)).unwrap()
        };
        let faces = |bodies: &[Body<f64>]| -> usize {
            let faces = bodies
                .iter()
                .flat_map(|b| b.faces().map(move |(f, _)| (b, f)));
            face_axes(faces, band).len()
        };
        let level = tilted(0.5, 0.0);
        let level_faces: Vec<_> = level.faces().map(|(f, _)| (&level, f)).collect();
        let at = eps / reach(&level_faces).unwrap().length();
        for (what, half, tilts) in [
            ("ε/2 a metre over 100 m", 50.0, &[0.0, 0.5 * eps][..]),
            ("3ε at the reach, in band", 0.5, &[0.0, 3.0 * at]),
            ("0.8ε, then 0.8ε", 0.5, &[0.0, 0.8 * at, 1.6 * at]),
        ] {
            let bodies: Vec<_> = tilts.iter().map(|&t| tilted(half, t)).collect();
            assert_eq!(faces(&bodies), 5, "{what}");
        }
    }

    /// **A limit, not a rule: over a wide box a leaf may keep axes its
    /// witness merges.** Each pair reads three axes at `f64`. The
    /// symbolic tier proves equal normals one direction, not a true tilt
    /// under ε, whether the two turn with the variable or stand still
    /// while it drives their size; a plain enclosure proves nothing. A
    /// count here that falls to three is the limit lifting.
    #[test]
    fn a_wide_box_keeps_axes_its_witness_merges() {
        fn sized<T: crate::props::AtRestPolicy>(size: T, tilt: f64) -> usize {
            let tol = Tol::witness();
            let cube = |angle: f64| {
                let (sin, cos) = T::from_f64(angle).sin_cos();
                let at = move |x: f64, y: f64, z: f64| {
                    let p = Point3::new(x, y, z).map(T::from_f64);
                    let (x, y) = (p.x * cos - p.y * sin, p.x * sin + p.y * cos);
                    Point3::new(x * size, y * size, p.z * size)
                };
                mapped_cube::<T>(at, tol)
            };
            axes_of(&cube(0.3), &cube(0.3 + tilt), Band::linear(tol).unwrap())
        }
        let tilt = Band::linear(Tol::witness()).unwrap().zero() * 1e-2;
        assert_eq!(two_turned_cubes(0.7, tilt), 3, "turning, at the witness");
        assert_eq!(sized(0.7, tilt), 3, "sized, at the witness");
        assert_eq!(leaf(|t| two_turned_cubes(t, tilt)), 6, "turning, at a leaf");
        assert_eq!(leaf(|t| sized(t, tilt)), 5, "sized, at a leaf");
        let plain = two_turned_cubes(Interval::from_bounds(0.7, 0.701), 0.0);
        assert_eq!(plain, 12, "turning with no tilt, at a plain enclosure");
    }

    /// **Two nearly parallel axes are both read where only one of them
    /// parts a pair.** A small brick stands over the low side of a wide
    /// plate tilted by a hundred escalation widths a metre, clear of its
    /// top by ten. Along the brick's own normal the plate's high side
    /// reaches past the brick; along the plate's normal the pair is
    /// parted. Red where the merge reads a coarser tilt than ε over the
    /// pair's reach as one direction.
    #[test]
    fn a_pair_only_one_of_two_nearly_parallel_axes_parts_is_parted() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (step, pad) = (band.escalate(), crate::boxes::sweep_pad(band));
        let plate = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-0.1, 0.0), tol);
        let small = brick::<f64>(
            (-0.51, -0.49),
            (-0.1, 0.1),
            (10.0 * step + 2.0 * pad, 0.1),
            tol,
        );
        let tilt = turn((0.0, 1.0, 0.0), -100.0 * step, band);
        // At the brick, half way down the low side, the top falls by fifty
        // escalation widths, and the level brick is lowered with it.
        let plate = crate::transform::transform_rigid(&plate, &tilt).unwrap();
        let lift = RigidMotion::translation(Vec3::new(0.0, 0.0, -50.0 * step)).unwrap();
        let small = crate::transform::transform_rigid(&small, &lift).unwrap();
        let face = |body: &Body<f64>, up: f64| {
            body.faces()
                .map(|(k, _)| k)
                .find(|&k| planar_axis(body, k, band).unwrap().get().z * up > 0.5)
                .unwrap()
        };
        let (top, foot) = (face(&plate, 1.0), face(&small, -1.0));
        let parted_by = |axes: &[UnitVec3<f64>]| {
            apart(
                (&small, Item::Face(foot)),
                (&plate, Item::Face(top)),
                axes,
                pad,
                band,
            )
        };
        let only = |body, f| [planar_axis(body, f, band).unwrap()];
        assert!(
            !parted_by(&only(&small, foot)),
            "the brick's own normal does not part the pair"
        );
        assert!(
            parted_by(&only(&plate, top)),
            "the plate's normal parts the pair"
        );
        assert!(
            parted_by(OperandAxes::new().of(&small, &plate, band)),
            "the pair's axes hold the one that parts it, read after its near twin"
        );
    }

    /// What stands on a plate's top in the rows below: a wall of radius 0.25
    /// lying along it, or one lying across the top of another.
    #[derive(Clone, Copy, Debug)]
    enum Lies {
        OnAPlate,
        AcrossAWall,
    }

    /// Two faces that touch at `gap` zero, along a ruling or at a point, and
    /// stand `gap` apart above it; both then turned by `angle` and moved `far`.
    fn touching<T: crate::props::AtRestPolicy>(
        lies: Lies,
        gap: T,
        angle: T,
        far: f64,
    ) -> [(Body<T>, FaceKey); 2] {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        // The wall's lowest ruling is at height zero, or its highest.
        let wall = |axis: Vec3<f64>, up: f64| {
            let mut body = Body::<T>::new();
            let frame = CylFrame {
                origin: Point3::origin() + axis * -0.35 + Vec3::unit_z() * (0.25 * up),
                axis,
                radius: 0.25,
                u_ref: Vec3::unit_z() * -up,
            };
            let face = cyl_wall_sheet(&mut body, frame, (-1.2, 1.1), (0.0, 1.2), tol);
            (body, face)
        };
        let (sin, cos) = 0.4f64.sin_cos();
        let above = wall(Vec3::new(cos, sin, 0.0), 1.0);
        let below = match lies {
            Lies::OnAPlate => {
                let plate = brick::<T>((-1.0, 1.0), (-0.8, 0.7), (-0.2, 0.0), tol);
                let up = |f| planar_axis(&plate, f, band).unwrap().get().z;
                let z = |f| up(f).middle().unwrap();
                let top = plate.faces().map(|(f, _)| f).find(|&f| z(f) > 0.5);
                let top = top.unwrap();
                (plate, top)
            }
            Lies::AcrossAWall => wall(Vec3::new(-sin, cos, 0.0), -1.0),
        };
        let k = T::from_f64;
        let lift = RigidMotion::translation(Vec3::new(k(0.0), k(0.0), gap)).unwrap();
        let away = Vec3::new(k(far), k(-0.7 * far), k(0.4 * far));
        let away = RigidMotion::translation(away).unwrap();
        let round = turn((1.0, 2.0, 3.0), angle, band);
        let placed = |(body, face): (Body<T>, FaceKey), by: &[&RigidMotion<T>]| {
            let moved = by.iter().fold(body, |body, by| {
                crate::transform::transform_rigid(&body, by).unwrap()
            });
            (moved, face)
        };
        [
            placed(below, &[&round, &away]),
            placed(above, &[&lift, &round, &away]),
        ]
    }

    /// Whether the direction found between the two parts them ([`parted_between`]).
    pub(super) fn found_apart<T: geom_brep::ScalarLanes>(
        [x, y]: &[(Body<T>, FaceKey); 2],
    ) -> Option<bool> {
        let band = Band::linear(Tol::witness()).unwrap();
        let (x, y) = ((&x.0, Item::Face(x.1)), (&y.0, Item::Face(y.1)));
        let of = |(body, item)| cover(body, item, band).unwrap();
        let (cx, cy) = (of(x), of(y));
        let along: (&CoverAlong<'_, T>, &CoverAlong<'_, T>) =
            (&|_| Some(cx.clone()), &|_| Some(cy.clone()));
        let pad = crate::boxes::sweep_pad(band);
        parted_between(x, y, (&cx, &cy), pad, band, along)
    }

    /// **Two faces that touch are never parted, and no pose turns that**: at
    /// the touch, a zero of the band either side of it and in the band's
    /// sliver, turned and moved off, in either order. A tenth of a millimetre
    /// clear they are. Red where the gap that the iteration reads for itself
    /// stands for the one decided, and, for the clear pairs, where the vectors
    /// that hold the shortest are not kept.
    #[test]
    fn a_direction_found_parts_no_touching_pair_at_any_pose() {
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        for lies in [Lies::OnAPlate, Lies::AcrossAWall] {
            for (angle, far) in [(0.0, 0.0), (0.7, 0.0), (2.1, 30.0), (4.4, 100.0)] {
                for (gap, apart) in [
                    (0.0, false),
                    (-zero, false),
                    (zero, false),
                    (5.0 * zero, false),
                    (1e-4, true),
                ] {
                    let what = format!("{lies:?}, {gap:e} apart, turned {angle}, {far} away");
                    let [x, y] = touching::<f64>(lies, gap, angle, far);
                    assert_eq!(found_apart(&[x.clone(), y.clone()]), Some(apart), "{what}");
                    assert_eq!(found_apart(&[y, x]), Some(apart), "{what}, the other first");
                }
            }
        }
    }

    /// **One direction serves a whole box**: two faces 5 mm apart, turned together
    /// through a box of a thousandth of a radian, are parted at every member, and
    /// the record holds nothing open. Two that touch are not parted, nor two that
    /// overlap. Red where the iteration reads a cover only where its numbers are
    /// no wider than points.
    #[test]
    fn a_direction_found_over_a_box_parts_every_member() {
        for lies in [Lies::OnAPlate, Lies::AcrossAWall] {
            for (gap, apart) in [(5e-3, true), (0.0, false), (-5e-3, false)] {
                let (answer, open) = leaf(|angle| {
                    let pair = touching(lies, Sym::<Interval>::from_f64(gap), angle, 0.0);
                    let bracket = Bracket::open();
                    let answer = found_apart(&pair);
                    (answer, bracket.finish().escalations)
                });
                assert_eq!(answer, Some(apart), "{lies:?}, {gap:e} apart");
                assert!(open.is_empty() || !apart, "{lies:?}, {gap:e}: {open:?}");
            }
        }
    }

    /// **Like walls crossed square, a micrometre past the pads and the band, part
    /// whichever way they are turned.** Their corners lie as far to one side as to
    /// the other, so a step that turns the direction can bring the vector nearer by
    /// less than rounding shows. Red where the walk stops at one that reads no
    /// nearer, at the two tolerances whose pads are under a micrometre.
    #[test]
    fn a_direction_is_found_between_like_walls_however_they_are_turned() {
        let band = Band::linear(Tol::witness()).unwrap();
        let gap = 1e-6 + 2.0 * crate::boxes::sweep_pad(band) + 2.0 * band.escalate();
        for turned in 0..24 {
            let pair = touching::<f64>(Lies::AcrossAWall, gap, 0.26 * f64::from(turned), 0.0);
            assert_eq!(found_apart(&pair), Some(true), "turn {turned}");
        }
    }

    /// **The other order looks along the same directions turned about, number for
    /// number**, so which of two faces is first never turns the answer. Red
    /// where each support is read from its own face's anchor.
    #[test]
    fn a_direction_found_in_the_other_order_is_its_mirror() {
        let band = Band::linear(Tol::witness()).unwrap();
        for lies in [Lies::OnAPlate, Lies::AcrossAWall] {
            for angle in [0.0, 0.7, 2.1, 4.4] {
                let [x, y] = touching::<f64>(lies, 1e-3, angle, 30.0)
                    .map(|(body, f)| {
                        (
                            anchor(&body, Item::Face(f)),
                            cover(&body, Item::Face(f), band),
                        )
                    })
                    .map(|(p, cover)| (p.unwrap(), cover.unwrap()));
                let from = |p, q| mean([p, q]).unwrap() - Point3::origin();
                let one = between((&x.1, &y.1), y.0 - x.0, from(x.0, y.0)).unwrap();
                let other = between((&y.1, &x.1), x.0 - y.0, from(y.0, x.0)).unwrap();
                let back = -other;
                assert_eq!(
                    [one.x, one.y, one.z],
                    [back.x, back.y, back.z],
                    "{lies:?}, turned {angle}"
                );
            }
        }
    }

    /// **Whether two items are apart leaves its answer and no direction
    /// tried**: a unit brick's face and one of a brick beside it, read with
    /// the parting axis first and with it last, leave one record, the one
    /// answer; two that nothing parts leave theirs. Red where each
    /// direction's gap is on the record.
    #[test]
    fn whether_two_items_are_apart_leaves_one_answer_whichever_direction_parts_them() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let unit = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        // Apart along x alone, and off the line between the two middles.
        let beside = brick::<f64>((1.5, 9.0), (-4.0, 1.0), (0.0, 1.0), tol);
        let through = brick::<f64>((0.5, 9.0), (-4.0, 1.0), (0.0, 1.0), tol);
        let top = |body: &Body<f64>| {
            body.faces()
                .map(|(k, _)| k)
                .find(|&k| planar_axis(body, k, band).unwrap().get().z > 0.5)
                .unwrap()
        };
        let [x, y, z] = world_axes::<f64>();
        let read = |other: &Body<f64>, axes: &[UnitVec3<f64>]| {
            let (on_unit, on_other) = (top(&unit), top(other));
            let bracket = geom_core::k_stats::Bracket::open();
            let apart = apart(
                (&unit, Item::Face(on_unit)),
                (other, Item::Face(on_other)),
                axes,
                0.0,
                band,
            );
            let signs = |v: &geom_core::k_stats::Verdict| (v.predicate, v.sign);
            let record = bracket.finish();
            assert!(record.escalations.is_empty(), "{:?}", record.escalations);
            (apart, record.verdicts.iter().map(signs).collect::<Vec<_>>())
        };
        let says = |sign| vec![(SeparatingRead::Apart.erased(), sign)];
        for axes in [[x, y, z], [z, y, x]] {
            assert_eq!(read(&beside, &axes), (true, says(Sign::Positive)));
            assert_eq!(read(&through, &axes), (false, says(Sign::Negative)));
        }
    }

    /// **A planar face's normal is levered at the face's extent from
    /// below**, its longest certified boundary edge's extent. The unit
    /// cube's top: its edges are 1 long and its points stand up to `√2`
    /// apart, so the arm is 1, not the face's diameter, and not less.
    ///
    /// The arm cannot turn a built face's verdict: a plane's normal is
    /// unit by construction, and an edge shorter than the band's
    /// escalation does not certify, so `|n|·arm` clears the band on every
    /// face there is. The row pins the arm.
    #[test]
    fn a_planar_faces_normal_is_levered_at_its_extent_from_below() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body = geometric_cube::<f64>(tol).body;
        let top = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| {
                matches!(body.proven_face(k).surface(),
                    Ok(Surface::Plane { frame }) if frame.axis().z > 0.5)
            })
            .unwrap();
        let arm = crate::cover::face_extent_below(&body, top)
            .unwrap()
            .length();
        assert!(
            (arm - 1.0).abs() < 1e-12,
            "the top's arm is its edges' extent, 1, got {arm}"
        );
        assert!(
            planar_axis(&body, top, band).is_some(),
            "the top reads its normal"
        );
    }
}
