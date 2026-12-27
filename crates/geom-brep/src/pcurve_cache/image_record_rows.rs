//! **What an edge's image on a spline wall leaves on the record**: a box of
//! walls and one of them record alike, whichever feet each search came to.
//! The feet leave where the image's certificate holds. Where it, or the
//! search, refuses, they stand at one wall (`carrier_image::Proposed`), and
//! over a box they never do (`carrier_image::Boxed`, ledger row F100).

test_utils::gated_to!["crates/geom-brep/src/carrier_image.rs"];

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::k_stats::{Bracket, Verdict};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Bounds, CertifiedEnclosure, Certifies, Decide, Interval, ParamSymbol, Point3, Predicate,
    RigidMotion, Size, Sym, SymBudget, SymRules, UnitVec3, Vec3,
};

use super::PcurveCertifyError;
use crate::FittedLane;
use crate::carrier_image::{WallFoot, WallImageStop, carrier_image};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// A run's verdicts whole, and what it left open.
#[derive(Debug, PartialEq)]
struct Record {
    verdicts: Vec<Verdict>,
    open: Vec<Predicate>,
}

impl Record {
    /// `run`'s answer and what it records.
    fn of<R>(run: impl FnOnce() -> R) -> (R, Self) {
        let bracket = Bracket::open();
        let out = run();
        let log = bracket.finish();
        let open = log.escalations.iter().map(|e| e.predicate()).collect();
        let verdicts = log.verdicts;
        (out, Self { verdicts, open })
    }

    /// The feet read on the wall for the image: decided, and left open.
    fn feet(&self) -> (usize, usize) {
        let foot = WallFoot::Image.erased();
        (
            self.verdicts.iter().filter(|v| v.predicate == foot).count(),
            self.open.iter().filter(|&&p| p == foot).count(),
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

/// The wall's foot, and up the wall, at rounding's width and at a tenth of
/// the band's zero: a height and a half width.
const CERTIFIED: [(f64, f64); 3] = [(0.0, 1e-4), (0.4, 1e-13), (0.4, 1e-10)];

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
    let foot = WallFoot::Image.erased();
    let without_feet = Record {
        verdicts: (member.verdicts.into_iter())
            .filter(|v| v.predicate != foot)
            .collect(),
        open: member.open.into_iter().filter(|&p| p != foot).collect(),
    };
    assert_eq!(boxed, without_feet);
}

/// **An edge off its wall is refused by the search**, at one wall on the
/// feet that show it, which are its whole record, and over a box on the one
/// place read there, whose every cell is too far to hold a foot.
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
    assert_eq!(
        (boxed.verdicts.len(), boxed.open.len()),
        (0, 0),
        "{boxed:?}"
    );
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
/// records nothing. Red against the mutant `middles-refuse-the-box`.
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
    assert_eq!(
        (boxed.verdicts.len(), boxed.open.len()),
        (0, 0),
        "{boxed:?}"
    );
}

/// **An open foot leaves with a certificate that holds, and stands beside
/// one that refuses**, whatever the certificate read: the search is real and
/// its feet are open, and the certificate is the row's own.
#[test]
fn an_open_foot_goes_with_its_images_certificate() {
    let (wall, edge) = wall_and_edge(0.6, 0.0, 3e-9);
    let settled = |certificate: Result<(), ()>| {
        Record::of(|| {
            let proposed = carrier_image(&edge, (0.0, 1.0), &wall, band()).unwrap();
            proposed.settle(|_| certificate).map(drop)
        })
    };
    let (held, record) = settled(Ok(()));
    assert_eq!(held, Ok(()));
    assert_eq!((record.verdicts.len(), record.open.len()), (0, 0));
    let (refused, record) = settled(Err(()));
    assert_eq!(refused, Err(()));
    let (decided, open) = record.feet();
    assert!(decided > 0 && open > 0, "{decided} feet, {open} open");
}
