//! **What an edge's image on a spline wall leaves on the record**: a box of
//! walls and one of them record alike, whichever feet each search came to.
//! The feet leave where the image's certificate holds and stand where it, or
//! the search, refuses (`carrier_image::Proposed`, ledger row F100). Whether
//! the wall closes stands beside every image.

test_utils::gated_to!["crates/geom-brep/src/carrier_image.rs"];

use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

use geom::{Curve3, Frame, NurbsCurve3, NurbsSurface, Surface};
use geom_core::k_stats::{Bracket, Mark, Verdict};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Certifies, Decide, Interval, ParamSymbol, Point3, Predicate, Real, Sign, Sym, SymBudget,
    SymRules, Vec3,
};

use super::{ChartClosure, PcurveCertifyError, PlacementRead};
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

/// The wall's foot; up the wall, where a search over the box comes to 10 feet
/// and at one wall to 70; and its far side, which a box's enclosure of the
/// image leaves by a rounding and a member's does not: a height and a half
/// width.
const CERTIFIED: [(f64, f64); 3] = [(0.0, 1e-4), (0.4, 1e-13), (1.0, 1e-14)];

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
    for (v, w) in CERTIFIED {
        assert_alike(v, imaged_over_a_box(w, v, 0.0));
    }
}

/// **A refused image leaves its feet, the open ones among them**, ahead of
/// what its certificate read: an edge off the wall by more than its band's
/// zero and less than its escalation. Red against the mutant
/// `feet-dropped-on-a-refusal`.
#[test]
fn a_refused_image_records_its_feet_over_a_box_and_at_one_wall() {
    let off = 3e-9;
    let (at_one, member) = imaged(0.6, 0.0, off);
    let (over_box, boxed) = imaged_over_a_box(1e-4, 0.0, off);
    for refused in [&at_one, &over_box] {
        assert!(
            matches!(refused, Err(PcurveCertifyError::Incidence(_))),
            "the certificate refuses: {refused:?}"
        );
    }
    assert_eq!(boxed, member);
    let (decided, open) = member.feet();
    assert!(decided > 0 && open > 0, "{decided} feet, {open} open");
    assert_eq!(member.feet(), searched(0.6, 0.0, off), "every foot stands");
    let foot = WallFoot::Image.erased();
    assert_eq!(member.verdicts[0].predicate, foot, "ahead of the rest");
}

/// **An edge off its wall is refused by the search, on the feet that show
/// it**: they are the whole record.
#[test]
fn an_edge_off_its_wall_records_the_feet_that_show_it() {
    let (at_one, member) = imaged(0.6, 0.0, 1e-3);
    let (over_box, boxed) = imaged_over_a_box(1e-4, 0.0, 1e-3);
    for refused in [&at_one, &over_box] {
        assert!(
            matches!(
                refused,
                Err(PcurveCertifyError::WallImage(WallImageStop::OffWall { .. }))
            ),
            "no image: {refused:?}"
        );
    }
    assert_eq!(boxed, member);
    let (decided, open) = member.feet();
    assert!(decided > 0, "the search reads feet");
    assert_eq!((decided, open), (member.verdicts.len(), member.open.len()));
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

/// The knots around [`RING`].
const AROUND: [f64; 12] = [
    0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
];

/// [`tube_to`] a top of 0.6.
fn tube<T: Decide<Value = T>>(by: T, gap: T) -> (NurbsSurface<T>, Rulings<T>) {
    tube_to(T::from_f64(0.6), by, gap)
}

/// A tube from [`RING`] at height 0 to `width` of it, turned by 0.3, at height
/// one: the wall, and its rulings. The top is moved by `by` but at the seam,
/// and its sides are apart by `gap` there.
fn tube_to<T: Decide<Value = T>>(width: T, by: T, gap: T) -> (NurbsSurface<T>, Rulings<T>) {
    let (zero, one, at) = (T::zero(), T::one(), T::from_f64);
    let (sin, cos) = at(0.3).sin_cos();
    let row = |&(x, y): &(f64, f64)| {
        let (x, y) = (at(x), at(y));
        let top = Point3::new(x * cos - y * sin, x * sin + y * cos, one);
        let top = Point3::new(width * top.x, width * top.y, one);
        (Point3::new(x, y, zero), top)
    };
    let mut rows: Vec<_> = RING.iter().map(row).collect();
    for (_, top) in &mut rows[1..8] {
        *top = *top + Vec3::new(by, zero, zero);
    }
    rows[8].1 = rows[8].1 + Vec3::new(gap, zero, zero);
    let net = rows.iter().flat_map(|&(foot, top)| [foot, top]).collect();
    let up = [0.0, 0.0, 1.0, 1.0];
    let wall = NurbsSurface::new(spline(&AROUND, 2), spline(&up, 1), net, vec![one; 18]).unwrap();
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

/// **A foot left open over a box leaves with a certificate that holds**: the
/// certificate reads the image whole at every member, and no member's own
/// image was placed any worse. Red against `feet-kept-on-a-certificate`.
#[test]
fn an_open_foot_goes_with_its_images_certificate() {
    let (wall, edge) = beside_the_foot(Interval::from_bounds(-1e-5, 1e-5));
    let carrier = Curve3::Nurbs(Arc::new(edge.clone()));
    let span = (<Interval as Real>::zero(), <Interval as Real>::one());
    let (_, searched) =
        Record::of(|| carrier_image(&carrier, span, &wall, band()).map(|i| i.uncertified()));
    assert!(searched.feet().1 > 0, "a foot is open");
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

/// A tube closed both ways, 0.6 and `width` wide at its two waists, and the
/// rows of its net.
fn torus<T: Decide<Value = T>>(width: T) -> (NurbsSurface<T>, Vec<[Point3<T>; 4]>) {
    let (zero, one, at) = (T::zero(), T::one(), T::from_f64);
    let row = |&(x, y): &(f64, f64)| {
        let ring = |scale: T, z: T| Point3::new(at(x) * scale, at(y) * scale, z);
        let foot = ring(one, zero);
        [foot, ring(width, one), ring(at(1.7), at(0.5)), foot]
    };
    let rows: Vec<_> = RING.iter().map(row).collect();
    let up = [0.0, 0.0, 0.3, 0.6, 1.0, 1.0];
    let net = rows.iter().flatten().copied().collect();
    let wall = NurbsSurface::new(spline(&AROUND, 2), spline(&up, 1), net, vec![one; 36]).unwrap();
    (wall, rows)
}

/// An edge along a seam line of a wall whose top is `width` wide.
#[derive(Clone, Copy, Debug)]
enum OnASeam {
    /// The ruling along a tube's seam, moved around it by this length.
    Ruling(f64),
    /// The first ruling of [`torus`], on a line of `u`.
    TorusU,
    /// Two arcs of the foot of [`torus`], on a line of `v`.
    TorusV,
}

/// The mint of the edge's image, the image's middle, and the record.
fn on_a_seam<T>(lane: FittedLane<T>, edge: OnASeam, width: T) -> ([f64; 2], Record)
where
    T: Decide<Value = T> + Certifies,
{
    let line = |ends| NurbsCurve3::new(spline(&[0.0, 0.0, 1.0, 1.0], 1), ends, vec![T::one(); 2]);
    let (wall, edge) = match edge {
        OnASeam::Ruling(by) => {
            let (wall, rows) = tube_to(width, T::zero(), T::zero());
            let by = Vec3::new(T::zero(), T::from_f64(by), T::zero());
            (wall, line(vec![rows[0].0 + by, rows[0].1 + by]))
        }
        OnASeam::TorusU => {
            let (wall, rows) = torus(width);
            (wall, line(vec![rows[0][0], rows[0][1]]))
        }
        OnASeam::TorusV => {
            let (wall, rows) = torus(width);
            let points = rows[2..7].iter().map(|row| row[0]).collect();
            let knots = spline(&[0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2);
            (wall, NurbsCurve3::new(knots, points, vec![T::one(); 5]))
        }
    };
    let (wall, edge) = (
        Surface::Nurbs(Arc::new(wall)),
        Curve3::Nurbs(Arc::new(edge.unwrap())),
    );
    let (minted, record) =
        Record::of(|| lane.general_image(&edge, (T::zero(), T::one()), &wall, band()));
    let middle = minted.unwrap().pcurve().eval(T::from_f64(0.5));
    let at = [middle.x, middle.y].map(|x| x.middle().unwrap());
    (at, record)
}

/// **A box and a member whose images are a lap apart do not record alike**,
/// though each certifies and neither leaves a reading open: a wall holds two
/// images of an edge along its seam, and a rounding picks one. Which end of a
/// closed channel an image stands at is on the record, in each channel. Red
/// where it is not said (`NetClosure::stand`), in either channel.
#[test]
fn images_a_lap_apart_do_not_record_alike() {
    let mut apart = 0;
    for edge in [
        OnASeam::Ruling(0.0),
        OnASeam::Ruling(5e-10),
        OnASeam::Ruling(-5e-10),
        OnASeam::TorusU,
        OnASeam::TorusV,
    ] {
        for w in [1e-14, 1e-11] {
            let over = Interval::from_bounds(0.6 - w, 0.6 + w);
            let (image, boxed) = on_a_seam(FittedLane::certified(), edge, over);
            assert!(boxed.open.is_empty(), "{edge:?} ±{w:e}");
            for width in [0.6 - w, 0.6, 0.6 + w] {
                let (one, member) = on_a_seam(FittedLane::certified(), edge, width);
                let lap = (0..2).any(|k| (image[k] - one[k]).abs() > 0.5);
                assert!(!(lap && member == boxed), "{edge:?} ±{w:e}, {width}");
                // Off the line no turn of a coordinate is read either.
                if matches!(edge, OnASeam::Ruling(by) if by != 0.0) {
                    assert!(lap || member == boxed, "{edge:?} ±{w:e}, {width}");
                }
                apart += usize::from(lap);
            }
        }
    }
    assert!(apart > 0, "no pose has its images a lap apart");
}

/// **Both channels of a wall are asked, each with where the image stands**:
/// a wall closed both ways records two closings and two ends, and a wall
/// closed in `u` alone that its `v` is open.
#[test]
fn both_channels_stand_beside_an_image() {
    let read = |record: &Record, name: Predicate| {
        let of = |v: &&Verdict| v.predicate == name;
        let signs: Vec<_> = record.verdicts.iter().filter(of).map(|v| v.sign).collect();
        signs
    };
    let (_, both) = on_a_seam(FittedLane::certified(), OnASeam::TorusV, 0.6);
    for closed in [ChartClosure::UClosed, ChartClosure::VClosed] {
        let signs = read(&both, closed.erased());
        assert!(!signs.is_empty() && signs.iter().all(|&s| s == Sign::Zero));
    }
    assert_eq!(read(&both, PlacementRead::ImageAtU.erased()), [Sign::Zero]);
    assert_eq!(read(&both, PlacementRead::ImageAtV.erased()).len(), 1);
    let (_, tube) = on_a_seam(FittedLane::certified(), OnASeam::Ruling(0.0), 0.6);
    assert_eq!(
        read(&tube, ChartClosure::VClosed.erased()),
        [Sign::Positive]
    );
    assert_eq!(read(&tube, PlacementRead::ImageAtU.erased()).len(), 1);
    assert_eq!(read(&tube, PlacementRead::ImageAtV.erased()), []);
}

/// **A held certificate says again which end its image stands at**, as the
/// run that minted it did: the reading is the certificate's own, so replaying
/// it needs no search.
#[test]
fn a_held_certificate_says_its_images_end_again() {
    let (wall, rows) = tube(0.0, 0.0);
    let knots = spline(&[0.0, 0.0, 1.0, 1.0], 1);
    let edge = NurbsCurve3::new(knots, vec![rows[0].0, rows[0].1], vec![1.0; 2]).unwrap();
    let (wall, edge) = (
        Surface::Nurbs(Arc::new(wall)),
        Curve3::Nurbs(Arc::new(edge)),
    );
    let (lane, span) = (FittedLane::certified(), (0.0, 1.0));
    let (minted, first) = Record::of(|| lane.general_image(&edge, span, &wall, band()));
    let held = minted.unwrap();
    let (again, second) = Record::of(|| held.recertify(&edge, span, &wall, band(), Some(lane)));
    again.unwrap();
    let ends = |record: &Record| {
        let at = |v: &&Verdict| v.predicate == PlacementRead::ImageAtU.erased();
        let signs: Vec<_> = record.verdicts.iter().filter(at).map(|v| v.sign).collect();
        signs
    };
    assert_eq!(ends(&first).len(), 1);
    assert_eq!(ends(&second), ends(&first));
}
