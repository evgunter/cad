//! **A leg's section side of a searched crossing is read at every
//! candidate** ([`OnSurface::meet`]): a spline edge crosses a cylinder
//! generator's plane shallowly beside the cylinder's axis, the bound of
//! the generator's half-plane. The reader asks the edge nothing of the
//! cylinder, only the leg's plane and its half-plane, so the edge is a
//! straight segment in the plane `z = 0.3`, not on the surface.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Dual64, Interval, Point2, Point3, Sign, Vec3};

use super::on_surface::{Charted, CoSurface, MeetRefusal, Met, OnEdge, OnSurface, SurfaceCurve};
use crate::curve_face::{Door, Each, Place};
use crate::keys::SurfaceKey;

pub(super) fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

pub(super) const ROW: &str = "test_section_side";

pub(super) fn key() -> SurfaceKey {
    let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
    keys.insert(())
}

fn cylinder() -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
    }
}

/// The straight edge over `[at, at + 1]` that crosses the generator's
/// plane `y = 0` at `at + 0.35`, at `x = x0`, at a sine of `10⁻³`. Two
/// metres long, its point moves `2·ulp(at)` per scalar of its parameter:
/// at `at = 10⁹` that is `2.4e-7`, past the band's escalation, so two
/// adjacent scalars can stand on the two sides of the axis.
fn edge(at: f64, x0: f64) -> NurbsCurve3<f64> {
    let s = 1e-3;
    let kv = KnotVector::clamped(vec![at, at, at + 1.0, at + 1.0], 1).unwrap();
    let ends = vec![
        Point3::new(x0 - 0.7, -0.7 * s, 0.3),
        Point3::new(x0 + 1.3, 1.3 * s, 0.3),
    ];
    NurbsCurve3::new(kv, ends, vec![1.0; 2]).unwrap()
}

/// [`OnSurface::meet`] of the edge with the generator at azimuth `0`,
/// whose half-plane is `x > 0`, the model's data lifted by `lift`.
pub(super) fn met<T: crate::ScalarLanes>(
    net: &NurbsCurve3<f64>,
    at: f64,
    lift: impl Fn(f64) -> T + Copy,
) -> Result<Met<T>, MeetRefusal<T>> {
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net.map_scalar(lift)));
    let surface = cylinder().map_scalar(geom_core::lift::Stated(&lift));
    let on = Charted::record(key(), &surface);
    let generator =
        SurfaceCurve::ruling(&on, Point2::new(lift(0.0), lift(0.5)), true, true).unwrap();
    OnSurface::edge(key(), &carrier, (lift(at), lift(at + 1.0))).meet(
        &generator,
        || panic!("the edge is read across the generator's plane"),
        ROW,
        band(),
    )
}

pub(super) fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

pub(super) fn dual(x: f64) -> Dual64 {
    Dual64::new(x, 0.0)
}

/// The f64 crossing's readings of the generator's section side: at the
/// candidate alone, and at every scalar of its bracket.
fn sides(net: &NurbsCurve3<f64>, at: f64) -> (Sign, Each<Sign>) {
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let surface = cylinder();
    let generator = SurfaceCurve::ruling(
        &Charted::record(key(), &surface),
        Point2::new(0.0, 0.5),
        true,
        true,
    )
    .unwrap();
    let Ok(CoSurface::Roots(roots)) =
        OnSurface::edge(key(), &carrier, (at, at + 1.0)).across(&generator, band())
    else {
        panic!("the edge crosses the generator's plane");
    };
    let [m] = &roots[..] else {
        panic!("one crossing: {roots:?}");
    };
    assert!(
        matches!(m.place, Place::Proposed(found) if found.door() == Door::SplineComposite),
        "the ring composite proposes the crossing: {:?}",
        m.place
    );
    let read = |p| generator.section_of(p, ROW, band()).unwrap();
    let each = match m
        .place
        .decide_each(|t| generator.section_of(carrier.eval(t), ROW, band()))
    {
        Each::One(side) => Each::One(side.unwrap()),
        Each::Every(sides) => Each::Every(sides.into_iter().map(Result::unwrap).collect()),
        Each::Stretch => Each::Stretch,
    };
    (m.place.decide(|_, p| read(p)), each)
}

/// The door a reading refused on the reach with, if it did.
fn door<T: geom_core::Real>(got: Result<Met<T>, MeetRefusal<T>>) -> Option<Door> {
    match got {
        Err(MeetRefusal::Reach { door }) => Some(door),
        _ => None,
    }
}

/// A reading of one meeting or none, at `0.35` on the edge and at
/// `x = x0`: `None` dropped, else whether it is sided.
fn kept<T: geom_core::Real<Value = f64>>(
    label: &str,
    x0: f64,
    got: &Result<Met<T>, MeetRefusal<T>>,
) -> Option<bool> {
    let Ok(Met::Meets(m)) = got else {
        panic!("{label}: a reading: {got:?}");
    };
    match &m[..] {
        [] => None,
        [one] => {
            let OnEdge::Inside { t } = one.on_edge else {
                panic!("{label}: an inside meeting: {one:?}");
            };
            assert!(
                (t - 0.35).abs() < 1e-15 && (one.point.x - x0).abs() < 1e-15,
                "{label}: at the candidate: {one:?}"
            );
            Some(one.sided)
        }
        more => panic!("{label}: one meeting: {more:?}"),
    }
}

/// **Candidates on two sides of the section's bound refuse**
/// ([`MeetRefusal::Reach`]). The edge's parameter runs over
/// `[10⁹, 10⁹ + 1]`, so its `f64` bracket's two adjacent scalars stand
/// `2.4e-7` apart along it, across the cylinder's axis: the lower one
/// reads the generator's mirror half (`Negative`), the upper one its own
/// (`Positive`). The candidate alone reads the mirror and drops the
/// meeting, as the reader did before; each end alone gives one answer,
/// so a reader of either end alone keeps or drops it and is red here.
///
/// A dual reads its base's bracket and refuses with it. At `Interval`
/// the bracket's ends are two scalars apart, and their middle is an
/// enclosure neither end orders: a stretch, refused.
#[test]
fn candidates_on_two_sides_of_the_generators_bound_refuse() {
    let at = 1e9;
    let net = edge(at, 2.5e-8);
    let (alone, each) = sides(&net, at);
    assert_eq!(
        alone,
        Sign::Negative,
        "the candidate alone reads the mirror half"
    );
    assert!(
        matches!(each, Each::Every(ref s) if s[..] == [Sign::Negative, Sign::Positive]),
        "the two scalars of the bracket stand on the two halves: {each:?}"
    );
    let reach = |label: &str, refused: Option<Door>| {
        assert_eq!(
            refused,
            Some(Door::SplineComposite),
            "{label}: the meeting refuses on the ring composite's reach"
        );
    };
    reach("f64", door(met(&net, at, |x| x)));
    reach("Dual64", door(met(&net, at, dual)));
    reach("Interval", door(met(&net, at, point)));
}

/// **Candidates on one side are kept or dropped as before.** On
/// `[0, 1]` the bracket's scalars stand `4e-16` apart along the edge,
/// and they read alike: a crossing `3e-7` on the generator's own half is
/// kept sided, on the edge at its candidate; one on the mirror half is
/// dropped; one within the zero band of the axis is kept unsided. A
/// dual's answer is its base build's (DL1).
///
/// At `Interval` the bracket holds more scalars than the place reads
/// ([`Place::decide_each`]), so each refuses as a stretch, however far
/// from the bound
/// (`work/scalar/an-interval-crossings-bracket-is-a-stretch-at-every-reader-of-every-candidate.md`).
#[test]
fn candidates_on_one_side_keep_or_drop_as_before() {
    let at = 0.0;
    for (label, x0, want) in [
        ("its own half", 3e-7, Some(true)),
        ("the mirror half", -3e-7, None),
        ("on the axis", 0.5e-9, Some(false)),
    ] {
        let net = edge(at, x0);
        let (alone, each) = sides(&net, at);
        assert!(
            matches!(each, Each::Every(ref s) if s.iter().all(|&side| side == alone)),
            "{label}: every scalar of the bracket reads as the candidate does: {alone:?}, {each:?}"
        );
        assert_eq!(
            kept(label, x0, &met(&net, at, |x| x)),
            want,
            "{label}: at f64"
        );
        assert_eq!(
            kept(label, x0, &met(&net, at, dual)),
            want,
            "{label}: at Dual64, as its base"
        );
        assert!(
            matches!(
                met(&net, at, point),
                Err(MeetRefusal::Reach {
                    door: Door::SplineComposite
                })
            ),
            "{label}: at Interval the bracket is a stretch"
        );
    }
}
