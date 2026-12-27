//! **What an edge's image on a spline wall leaves on the record**: a box of
//! walls and one of them record alike, whichever feet each search came to.
//! The feet leave where the image's certificate holds. Where it, or the
//! search, refuses, they stand at one wall (`carrier_image::Proposed`), and
//! over a box they never do (`carrier_image::Boxed`, ledger row F100). Whether
//! the wall closes stands beside every image.

test_utils::gated_to!["crates/geom-brep/src/carrier_image.rs"];

use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

use geom::{Curve3, Frame, NurbsCurve3, NurbsSurface, Surface};
use geom_core::k_stats::{Bracket, Mark, Verdict};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Bounds, CertifiedEnclosure, Certifies, Decide, Interval, ParamSymbol, Point3, Predicate,
    Real, RigidMotion, Size, Sym, SymBudget, SymRules, UnitVec3, Vec3,
};

use super::{ChartClosure, IncidenceRead, PcurveCertifyError};
use crate::FittedLane;
use crate::carrier_image::{WallFoot, WallImageStop, carrier_image};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// A run's record: its verdicts whole, its marks, and what it left open.
#[derive(Clone, Debug, PartialEq)]
struct Record {
    verdicts: Vec<Verdict>,
    marks: Vec<Mark>,
    open: Vec<Predicate>,
}

impl Record {
    /// `run`'s answer and what it records.
    fn of<R>(run: impl FnOnce() -> R) -> (R, Self) {
        let bracket = Bracket::open();
        let out = run();
        let log = bracket.finish();
        let open = log.escalations.iter().map(|e| e.predicate()).collect();
        let (verdicts, marks) = (log.verdicts, log.marks);
        let record = Self {
            verdicts,
            marks,
            open,
        };
        (out, record)
    }

    /// The feet read on the wall for the image: decided, and left open.
    fn feet(&self) -> (usize, usize) {
        self.reads(WallFoot::Image.erased())
    }

    /// What it holds beside the readings a search makes: the feet, and
    /// whether the wall closes, which a member's asks only at a side.
    fn certificate(&self) -> Self {
        let own = [
            WallFoot::Image.erased(),
            ChartClosure::UClosed.erased(),
            ChartClosure::VClosed.erased(),
        ];
        let mut left = self.clone();
        left.verdicts.retain(|v| !own.contains(&v.predicate));
        left.open.retain(|p| !own.contains(p));
        left
    }

    /// Whether it is that the wall closes, asked once of each channel and
    /// decided, and nothing more.
    fn is_the_closure_alone(&self) -> bool {
        self.verdicts.iter().map(|v| v.predicate).eq([
            ChartClosure::UClosed.erased(),
            ChartClosure::VClosed.erased(),
        ]) && self.marks.is_empty()
            && self.open.is_empty()
    }

    /// The readings under `name`: decided, and left open.
    fn reads(&self, name: Predicate) -> (usize, usize) {
        (
            self.verdicts.iter().filter(|v| v.predicate == name).count(),
            self.open.iter().filter(|&&p| p == name).count(),
        )
    }
}

/// The wall from the side `[−1, 1]` of a square at height 0 to the side
/// `[−h, h]`, turned by 0.3, at height 1, and the segment that stands off its
/// ruling at height `v` by `off`: along the plane of the foot, and below it
/// too where `v` is the foot's.
fn wall_and_edge<T: Decide<Value = T>>(h: T, v: f64, off: f64) -> (NurbsSurface<T>, Curve3<T>) {
    let (zero, one, at) = (T::zero(), T::one(), T::from_f64);
    let (sin, cos) = (at(0.3f64.sin()), at(0.3f64.cos()));
    let [a, b] = [-one, one].map(|x| Point3::new(x, -one, zero));
    let [p, q] = [-h, h].map(|x| Point3::new(x * cos + h * sin, x * sin - h * cos, one));
    let knots = || Knots::from(KnotVector::bezier(1, (0.0, 1.0)).unwrap()).fixture_at(T::from_f64);
    let wall = NurbsSurface::new(knots(), knots(), vec![a, p, b, q], vec![one; 4]).unwrap();
    let below = if v == 0.0 { at(-off) } else { zero };
    let out = Vec3::new(zero, at(-off), below);
    let ends = [(a, p), (b, q)].map(|(low, high)| low + (high - low) * at(v) + out);
    let edge = NurbsCurve3::new(knots(), ends.to_vec(), vec![one; 2]).unwrap();
    (wall, Curve3::Nurbs(Arc::new(edge)))
}

type Outcome = Result<(), PcurveCertifyError>;

/// The edge's image on the wall through its door at `lane`, and the door's
/// record.
fn imaged_by<T>(lane: FittedLane<T>, h: T, v: f64, off: f64) -> (Outcome, Record)
where
    T: Decide<Value = T> + Certifies,
{
    let (wall, edge) = wall_and_edge(h, v, off);
    let wall = Surface::Nurbs(Arc::new(wall));
    let span = (T::zero(), T::one());
    Record::of(|| lane.general_image(&edge, span, &wall, band()).map(drop))
}

/// [`imaged_by`] at one wall.
fn imaged(h: f64, v: f64, off: f64) -> (Outcome, Record) {
    imaged_by(FittedLane::certified(), h, v, off)
}

/// [`imaged_by`] of the wall whose top is `0.6 ± w`.
fn imaged_over_a_box(w: f64, v: f64, off: f64) -> (Outcome, Record) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (0.6 - w, 0.6 + w);
    with_session_rules(budget, SymRules::shipped(), || {
        let h = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
        imaged_by(FittedLane::certified(), h, v, off)
    })
    .0
}

/// The feet that the search alone comes to, at one wall.
fn searched(h: f64, v: f64, off: f64) -> (usize, usize) {
    let (wall, edge) = wall_and_edge(h, v, off);
    let (_, record) =
        Record::of(|| carrier_image(&edge, (0.0, 1.0), &wall, band()).map(|i| i.uncertified()));
    record.feet()
}

/// The image certified over a box and at one wall, `v` up it, and both
/// record its certificate alone.
fn assert_alike(v: f64, (over_box, boxed): (Outcome, Record)) {
    let (at_one, member) = imaged(0.6, v, 0.0);
    assert!(
        at_one.is_ok() && over_box.is_ok(),
        "v {v}: the image certifies: {at_one:?}, {over_box:?}"
    );
    assert!(searched(0.6, v, 0.0).0 > 0, "v {v}: the search reads feet");
    assert_eq!(boxed, member, "v {v}");
    assert_eq!(member.feet(), (0, 0), "v {v}: what placed it has left");
    assert!(!member.verdicts.is_empty(), "v {v}: its certificate stands");
}

/// The wall's foot; up the wall, at rounding's width and at a tenth of the
/// band's zero; and its far side, which a box's enclosure of the image leaves
/// by a rounding and a member's does not: a height and a half width.
const CERTIFIED: [(f64, f64); 4] = [(0.0, 1e-4), (0.4, 1e-13), (0.4, 1e-10), (1.0, 1e-14)];

/// **A certified image leaves no foot, over a box and at one wall alike**.
/// Red against the mutant `feet-kept-on-a-certificate`.
#[test]
fn a_certified_image_records_alike_over_a_box_and_at_one_wall() {
    for (v, w) in CERTIFIED {
        let h = Interval::from_bounds(0.6 - w, 0.6 + w);
        assert_alike(v, imaged_by(FittedLane::certified(), h, v, 0.0));
    }
}

/// [`a_certified_image_records_alike_over_a_box_and_at_one_wall`] at the
/// symbolic scalar.
#[test]
fn a_certified_image_records_alike_at_the_symbolic_scalar() {
    for (v, w) in [CERTIFIED[0], CERTIFIED[1]] {
        assert_alike(v, imaged_over_a_box(w, v, 0.0));
    }
}

/// **A search over a box takes the knots that it takes at one wall**, at
/// `1e-10` and `1e-9` beside a band of `1e-9`, and the certificate answers
/// for each: it holds at the first, and at the second the wall itself moves
/// past the band's zero, which leaves it open. Read over the box, a miss of
/// `[0, w]` never passes, and the search ends at its cap of knots.
#[test]
fn an_image_over_a_box_is_as_long_as_at_one_wall() {
    fn knots<T>(h: T) -> usize
    where
        T: Decide<Value = T> + Certifies + Bounds + CertifiedEnclosure,
    {
        let (wall, edge) = wall_and_edge(h, 0.4, 0.0);
        let image = carrier_image(&edge, (T::zero(), T::one()), &wall, band());
        image.unwrap().uncertified().control().len()
    }
    for (w, holds) in [(1e-10, true), (1e-9, false)] {
        let h = Interval::from_bounds(0.6 - w, 0.6 + w);
        assert_eq!(knots(h), knots(0.6), "{w}");
        let (image, record) = imaged_by(FittedLane::certified(), h, 0.4, 0.0);
        match image {
            Ok(()) => assert!(holds, "{w}"),
            Err(PcurveCertifyError::Incidence(_)) => assert!(!holds, "{w}"),
            Err(other) => panic!("{w}: {other:?}"),
        }
        assert_eq!(record.feet(), (0, 0), "{w}");
        assert_eq!(record.open.is_empty(), holds, "{w}: {:?}", record.open);
    }
}

/// **A refused image leaves its feet at one wall, the open ones among them**,
/// ahead of what its certificate read, **and over a box the certificate's
/// readings alone**: an edge off the wall by more than its band's zero and
/// less than its escalation. Red against the mutant
/// `feet-dropped-on-a-refusal`.
#[test]
fn a_refused_image_records_its_feet_at_one_wall_and_none_over_a_box() {
    let off = 3e-9;
    let (at_one, member) = imaged(0.6, 0.0, off);
    let (over_box, boxed) = imaged_over_a_box(1e-4, 0.0, off);
    for refused in [&at_one, &over_box] {
        assert!(
            matches!(refused, Err(PcurveCertifyError::Incidence(_))),
            "the certificate refuses: {refused:?}"
        );
    }
    let (decided, open) = member.feet();
    assert!(decided > 0 && open > 0, "{decided} feet, {open} open");
    assert_eq!(member.feet(), searched(0.6, 0.0, off), "every foot stands");
    assert_eq!(boxed.feet(), (0, 0));
    assert_eq!(boxed.certificate(), member.certificate());
}

/// **An edge in the band of its wall over a whole box is refused for good**,
/// 3e-9 off at every wall of it: the certificate reads the box in the band
/// from end to end, so no split follows
/// (`geom_core::Indeterminate::terminal_sliver`), and each wall is refused in
/// the band too. The wall's foot stands still under a wide box; at `0.4` of
/// the height the wall moves.
#[test]
fn an_edge_in_the_band_over_a_whole_box_is_refused_for_good() {
    fn sliver<T>(lane: FittedLane<T>, h: T, v: f64) -> bool
    where
        T: Decide<Value = T> + Certifies,
    {
        let (refused, record) = imaged_by(lane, h, v, 3e-9);
        assert!(!record.open.is_empty(), "left open");
        let refused = refused.unwrap_err();
        let Some(IncidenceRead::Undecided(cause)) = IncidenceRead::of(&refused) else {
            panic!("the certificate reads it in the band: {refused:?}");
        };
        cause.terminal_sliver
    }
    for (v, w) in [(0.0, 1e-4), (0.4, 1e-10)] {
        for h in [0.6 - w, 0.6, 0.6 + w] {
            sliver(FittedLane::certified(), h, v);
        }
        let h = Interval::from_bounds(0.6 - w, 0.6 + w);
        assert!(sliver(FittedLane::certified(), h, v), "{v} {w:e}");
    }
}

/// **What shows a box off its wall is on its record**: an edge 1.5e-8 off, so
/// near that cells of the wall are searched. The box makes that reading once
/// and a wall's own search more than once, so the two records differ, and
/// each decides all of it.
#[test]
fn an_edge_just_past_the_band_leaves_the_reading_that_shows_it() {
    let off = 1.5e-8;
    let over = Interval::from_bounds(0.6 - 1e-10, 0.6 + 1e-10);
    let (refused, boxed) = imaged_by(FittedLane::certified(), over, 0.4, off);
    let (at_one, member) = imaged(0.6, 0.4, off);
    for refused in [refused, at_one] {
        assert!(
            matches!(
                refused,
                Err(PcurveCertifyError::WallImage(WallImageStop::OffWall { .. }))
            ),
            "{refused:?}"
        );
    }
    assert!(boxed.feet().0 > 0 && boxed.open.is_empty(), "{boxed:?}");
    assert!(member.feet().0 > 0 && member.open.is_empty(), "{member:?}");
}

/// **An edge off its wall is refused by the search**, at one wall on the
/// feet that show it, which are its whole record, and over a box on the one
/// place read there, whose every cell is too far to hold a foot: that the wall
/// does not close is its whole record.
#[test]
fn an_edge_off_its_wall_is_refused_over_a_box_and_at_each_of_its_walls() {
    let off = |refused: &Outcome| {
        assert!(
            matches!(
                refused,
                Err(PcurveCertifyError::WallImage(WallImageStop::OffWall { .. }))
            ),
            "no image: {refused:?}"
        );
    };
    let w = 1e-4;
    for h in [0.6 - w, 0.6, 0.6 + w] {
        let (refused, member) = imaged(h, 0.0, 1e-3);
        off(&refused);
        let (decided, open) = member.feet();
        assert!(decided > 0, "the search reads feet");
        assert_eq!((decided, open), (member.verdicts.len(), member.open.len()));
    }
    let (refused, boxed) = imaged_over_a_box(w, 0.0, 1e-3);
    off(&refused);
    assert!(boxed.is_the_closure_alone(), "{boxed:?}");
}

/// A quarter of a cylinder of radius `1/2` and the arc on it at `0.4` of its
/// height, both turned by `0.7 + d` about the axis and then by `0.3 + d`
/// about `x`.
fn arc_turned_twice<T: Decide<Value = T>>(d: T) -> (NurbsSurface<T>, Curve3<T>) {
    let (zero, one, at) = (T::zero(), T::one(), T::from_f64);
    let turn = |axis, by: f64| RigidMotion::rotation(axis, at(by) + d).unwrap();
    let motion = turn(UnitVec3::exact_x(), 0.3)
        .compose(turn(UnitVec3::exact_z(), 0.7))
        .unwrap();
    let on = |x: f64, y: f64, z: f64| motion.transform_point(Point3::new(at(x), at(y), at(z)));
    let knots = |p| Knots::from(KnotVector::bezier(p, (0.0, 1.0)).unwrap()).fixture_at(T::from_f64);
    let net = [(0.5, 0.0), (0.5, 0.5), (0.0, 0.5)]
        .into_iter()
        .flat_map(|(x, y)| [on(x, y, 0.0), on(x, y, 1.0)])
        .collect();
    let s = at(0.5f64.sqrt());
    let wall = NurbsSurface::new(knots(2), knots(1), net, vec![one, one, s, s, one, one]).unwrap();
    let edge = Curve3::circle(
        motion.transform_point(Point3::new(zero, zero, at(0.4))),
        motion.turn(UnitVec3::exact_z()).get(),
        Size::fixture(at(0.5)),
        motion.turn(UnitVec3::exact_x()).get(),
    );
    (wall, edge)
}

/// **A box whose middles part is not refused as off its wall.** The arc is on
/// its wall at every member, and `1e-3` of turn puts the middles of the two
/// farther apart than the band. The box is open there, not refused, and
/// records only whether the wall closes. Red against the mutant `middles-refuse-the-box`.
#[test]
fn a_box_whose_middles_part_is_not_refused_as_off_its_wall() {
    fn imaged<T: Decide<Value = T> + Certifies>(lane: FittedLane<T>, d: T) -> (Outcome, Record) {
        let (wall, edge) = arc_turned_twice(d);
        let wall = Surface::Nurbs(Arc::new(wall));
        let span = (T::zero(), T::from_f64(core::f64::consts::FRAC_PI_2));
        Record::of(|| lane.general_image(&edge, span, &wall, band()).map(drop))
    }
    let w = 1e-3;
    for d in [-w, 0.0, w] {
        let (at_one, _) = imaged(FittedLane::certified(), d);
        assert!(at_one.is_ok(), "{d}: {at_one:?}");
    }
    let (over_box, boxed) = imaged(FittedLane::certified(), Interval::from_bounds(-w, w));
    let Err(PcurveCertifyError::FittedCertificate { what, .. }) = &over_box else {
        panic!("the foot path is not followed: {over_box:?}");
    };
    assert!(what.contains("foot path"), "{what}");
    assert!(boxed.is_the_closure_alone(), "{boxed:?}");
}

/// The nine points of a closed ring of four parabolic arcs.
const RING: [(f64, f64); 9] = [
    (1.0, 0.0),
    (1.1, 0.6),
    (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    (0.2, 1.3),
    (-1.0, 0.1),
    (-1.0, -0.6),
    (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    (0.4, -1.2),
    (1.0, 0.0),
];

fn spline<T: Decide<Value = T>>(knots: &[f64], degree: usize) -> Knots<T> {
    let knots = KnotVector::clamped(knots.to_vec(), degree).unwrap();
    Knots::from(knots).fixture_at(T::from_f64)
}

/// The ends of a tube's rulings at its control points, foot first.
type Rulings<T> = Vec<(Point3<T>, Point3<T>)>;

/// A tube from [`RING`] at height 0 to 0.6 of it, turned by 0.3, at height 1.
/// Its top is moved by `by` but at the seam, and its sides are apart by `gap`
/// there: the wall, and its rulings.
fn tube<T: Decide<Value = T>>(by: T, gap: T) -> (NurbsSurface<T>, Rulings<T>) {
    let (zero, one, at) = (T::zero(), T::one(), T::from_f64);
    let (sin, cos) = at(0.3).sin_cos();
    let row = |&(x, y): &(f64, f64)| {
        let (x, y) = (at(x), at(y));
        let top = Point3::new(x * cos - y * sin, x * sin + y * cos, one);
        let top = Point3::new(at(0.6) * top.x, at(0.6) * top.y, one);
        (Point3::new(x, y, zero), top)
    };
    let mut rows: Vec<_> = RING.iter().map(row).collect();
    for (_, top) in &mut rows[1..8] {
        *top = *top + Vec3::new(by, zero, zero);
    }
    rows[8].1 = rows[8].1 + Vec3::new(gap, zero, zero);
    let net = rows.iter().flat_map(|&(foot, top)| [foot, top]).collect();
    let around = [
        0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
    ];
    let up = [0.0, 0.0, 1.0, 1.0];
    let wall = NurbsSurface::new(spline(&around, 2), spline(&up, 1), net, vec![one; 18]).unwrap();
    (wall, rows)
}

/// The mint of the image of `edge` on `wall`, and its record.
fn minted<T>(lane: FittedLane<T>, wall: NurbsSurface<T>, edge: NurbsCurve3<T>) -> (Outcome, Record)
where
    T: Decide<Value = T> + Certifies,
{
    let (wall, edge) = (
        Surface::Nurbs(Arc::new(wall)),
        Curve3::Nurbs(Arc::new(edge)),
    );
    Record::of(|| {
        lane.general_image(&edge, (T::zero(), T::one()), &wall, band())
            .map(drop)
    })
}

/// The ruling along the seam of a tube whose sides part by `gap` at its top.
fn along_the_seam<T>(lane: FittedLane<T>, gap: T) -> (Outcome, Record)
where
    T: Decide<Value = T> + Certifies,
{
    let (wall, rows) = tube(T::zero(), gap);
    let ends = vec![rows[0].0, rows[0].1];
    let edge = NurbsCurve3::new(spline(&[0.0, 0.0, 1.0, 1.0], 1), ends, vec![T::one(); 2]);
    minted(lane, wall, edge.unwrap())
}

/// **Whether the wall closes stands on the record beside its image**: it
/// decides on which lap the image lies. Over a box whose sides part by a
/// length that is zero at some members and in the band at others the reading
/// is open, though the image certifies, and no member that decides it is
/// alike. Red where the search's reading leaves with the feet and nothing
/// asks it again.
#[test]
fn whether_the_wall_closes_stands_beside_a_certified_image() {
    let closed = |record: &Record| record.reads(ChartClosure::UClosed.erased());
    for (gap, half) in [(1.2e-9, 9e-10), (1.8e-9, 3e-10)] {
        let over = Interval::from_bounds(gap - half, gap + half);
        let (certified, boxed) = along_the_seam(FittedLane::certified(), over);
        assert_eq!(certified, Ok(()), "{gap:e}");
        assert!(closed(&boxed).1 > 0, "{gap:e}: open over the box");
    }
    for gap in [0.0, 3e-10, 5e-10] {
        let (certified, member) = along_the_seam(FittedLane::certified(), gap);
        assert_eq!((certified, closed(&member)), (Ok(()), (2, 0)), "{gap:e}");
    }
}

/// A closed tube whose top is moved by `by` away from its seam, and two arcs
/// of its foot, just within the band of it.
fn beside_the_foot<T: Decide<Value = T>>(by: T) -> (NurbsSurface<T>, NurbsCurve3<T>) {
    let (wall, rows) = tube(by, T::zero());
    let off = Vec3::new(T::zero(), T::from_f64(-9.9e-10), T::zero());
    let points = rows[4..9].iter().map(|&(foot, _)| foot + off).collect();
    let knots = spline(&[0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2);
    let edge = NurbsCurve3::new(knots, points, vec![T::one(); 5]).unwrap();
    (wall, edge)
}

/// **An edge at the band's edge certifies over a box as at its members, and
/// no foot is left open beside it**: a foot read over the box is open here, and
/// the search reads none there.
#[test]
fn an_open_foot_goes_with_its_images_certificate() {
    let (wall, edge) = beside_the_foot(Interval::from_bounds(-1e-5, 1e-5));
    let carrier = Curve3::Nurbs(Arc::new(edge.clone()));
    let span = (<Interval as Real>::zero(), <Interval as Real>::one());
    let (_, searched) =
        Record::of(|| carrier_image(&carrier, span, &wall, band()).map(|i| i.uncertified()));
    assert_eq!(searched.feet(), (0, 0), "none stands for the box");
    let (certified, boxed) = minted(FittedLane::certified(), wall, edge);
    assert_eq!((certified, boxed.feet()), (Ok(()), (0, 0)));
    for by in [-1e-5, 0.0, 1e-5] {
        let (wall, edge) = beside_the_foot(by);
        let member = minted(FittedLane::certified(), wall, edge);
        assert_eq!(member, (Ok(()), boxed.clone()), "moved by {by:e}");
    }
}

/// The edge at 0.4 up the wall between it and the level plane there, read by
/// the two doors that certify it beside a plane: incidence alone, and the
/// three limbs.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a row's generic caller of plane_nurbs_limbs and
// plane_nurbs_incidence, at their bound; it reads no bracket
fn at_rest<T: Decide<Value = T> + geom_core::CertifiedBounds>(
    h: T,
) -> [(Result<(), String>, Record); 2] {
    let (wall, edge) = wall_and_edge(h, 0.4, 0.0);
    let span = (T::zero(), T::one());
    let level = Surface::Plane {
        frame: Frame::new(
            Point3::new(T::zero(), T::zero(), T::from_f64(0.4)),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
    };
    let word = |refused| format!("{refused:?}");
    let extent = geom_core::test_support::fixture_lever(T::from_f64(4.0));
    let limbs = Record::of(|| {
        crate::edge_nurbs::plane_nurbs_limbs(&edge, span, &level, &wall, extent, band())
            .map_or_else(|e| Err(word(e)), |_| Ok(()))
    });
    let wall = Surface::Nurbs(Arc::new(wall));
    let incidence = Record::of(|| {
        crate::plane_nurbs_incidence(&edge, span, &level, &wall, None, band())
            .map_or_else(|e| Err(word(e)), |_| Ok(()))
    });
    [incidence, limbs]
}

/// **An edge certified at rest leaves no foot, over a box and at its members
/// alike**, by each door. Red where a door hands its image on without
/// settling it (`Proposed::uncertified`).
#[test]
fn an_edge_at_rest_records_alike_over_a_box_and_at_its_members() {
    let w = 1e-13;
    let boxed = at_rest(Interval::from_bounds(0.6 - w, 0.6 + w));
    for (certified, record) in &boxed {
        assert_eq!((certified, record.feet()), (&Ok(()), (0, 0)));
        assert!(!record.verdicts.is_empty(), "its certificate stands");
    }
    for h in [0.6 - w, 0.6, 0.6 + w] {
        assert_eq!(at_rest(h), boxed, "{h}");
    }
}
