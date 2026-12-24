//! **A leg's section side of a searched crossing is read for every point
//! within its reach** ([`OnSurface::meet`]).
//!
//! Most rows put a spline edge across a cylinder generator's plane
//! shallowly beside the cylinder's axis, the bound of the generator's
//! half-plane. On a cylinder the axis is never near an edge on the
//! surface, so that edge is a straight segment in the plane `z = 0.3`,
//! off the surface: the reader asks the edge nothing of the cylinder,
//! only the leg's plane and its half-plane, which is all these rows pin.
//! One row puts the edge on the surface where the bound is reachable: a
//! sphere's great-circle arc passing its pole, across a meridian's plane.
//!
//! A crossing's `f64` bracket is two adjacent scalars where it is steep
//! and the band's where it is shallow, `2Kε ÷ sine` long; its reach is
//! the edge's length over it, and the section side is decided at both
//! bounds of the reach ([`geom_core::solved::decide_reaching_signed`]):
//! where they disagree the meeting is the straddle
//! ([`Unreached::Straddle`]).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, NurbsCurve3};
use geom_core::solved::Unreached;
use geom_core::spline::KnotVector;
use geom_core::{Band, Dual64, Interval, Point2, Point3, Sign, Vec3};

use super::on_surface::{
    Charted, CoMeeting, CoSurface, MeetRefusal, MeetSide, Met, OnEdge, OnSurface, SurfaceCurve,
};
use crate::curve_face::{Door, Each, Place};
use crate::keys::SurfaceKey;

pub(super) fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// What these rows' side readings are decided under.
pub(super) const ROW: geom_core::test_support::StandIn = geom_core::test_support::StandIn::Reading;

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
/// plane `y = 0` at `at + 0.35`, at `x = x0`, at a slope of `s`
/// ([`STEEP`], [`SHALLOW`]).
fn edge(at: f64, x0: f64, s: f64) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(vec![at, at, at + 1.0, at + 1.0], 1).unwrap();
    let ends = vec![
        Point3::new(x0 - 0.7, -0.7 * s, 0.3),
        Point3::new(x0 + 1.3, 1.3 * s, 0.3),
    ];
    NurbsCurve3::new(kv, ends, vec![1.0; 2]).unwrap()
}

/// A crossing at 45°: its `f64` bracket is two adjacent scalars.
const STEEP: f64 = 1.0;

/// A crossing at a sine of `10⁻³`: its `f64` bracket is the band's,
/// `2Kε ÷ sine` long.
const SHALLOW: f64 = 1e-3;

/// [`OnSurface::meet`] of the edge with the generator at azimuth `0`,
/// whose half-plane is `x > 0`, the model's data lifted by `lift`.
pub(super) fn met<T: crate::ScalarLanes>(
    net: &NurbsCurve3<f64>,
    at: f64,
    lift: impl Fn(f64) -> T + Copy,
) -> Result<Met<T>, MeetRefusal<T>> {
    met_on(&cylinder(), net, at, lift, |on, lift| {
        SurfaceCurve::ruling(on, Point2::new(lift(0.0), lift(0.5)), true, true).unwrap()
    })
}

/// [`OnSurface::meet`] of the edge with the leg `leg` builds on
/// `surface`, the model's data lifted by `lift`.
fn met_on<T: crate::ScalarLanes, L: Fn(f64) -> T + Copy>(
    surface: &geom::Surface<f64>,
    net: &NurbsCurve3<f64>,
    at: f64,
    lift: L,
    leg: impl Fn(&Charted<T>, L) -> SurfaceCurve<T>,
) -> Result<Met<T>, MeetRefusal<T>> {
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net.fixture_at(lift)));
    let surface = surface.fixture_at(geom_core::lift::Stated(&lift));
    let on = Charted::record(key(), &surface);
    OnSurface::edge(key(), &carrier, (lift(at), lift(at + 1.0))).meet(
        &leg(&on, lift),
        || panic!("the edge is read across the leg's plane"),
        ROW,
        band(),
    )
}

pub(super) fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// A dual whose every datum carries a tangent of its own: a reading
/// that let one into a decision would answer apart from its base.
fn dual(x: f64) -> Dual64 {
    Dual64::new(x, (7.0 * x).sin())
}

/// The f64 crossing's readings of the generator's section side: at the
/// candidate alone, and at every scalar of its bracket.
fn sides(net: &NurbsCurve3<f64>, at: f64) -> (Sign, Each<Sign>) {
    sides_on(&cylinder(), net, at, |on| {
        SurfaceCurve::ruling(on, Point2::new(0.0, 0.5), true, true).unwrap()
    })
}

/// [`sides`] against the leg `leg` builds on `surface`.
fn sides_on(
    surface: &geom::Surface<f64>,
    net: &NurbsCurve3<f64>,
    at: f64,
    leg: impl Fn(&Charted<f64>) -> SurfaceCurve<f64>,
) -> (Sign, Each<Sign>) {
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let generator = leg(&Charted::record(key(), surface));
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
    let read = |p| generator.section_of(p, None, ROW, band()).unwrap();
    let each = match m
        .place
        .decide_each(|t| generator.section_of(carrier.eval(t), None, ROW, band()))
    {
        Each::One(side) => Each::One(side.unwrap()),
        Each::Every(sides) => Each::Every(sides.into_iter().map(Result::unwrap).collect()),
        Each::Stretch => Each::Stretch,
    };
    (m.place.decide(|_, p| read(p)), each)
}

/// Whether a reading straddled its meeting's reach.
pub(super) fn straddled<T: geom_core::Real>(got: &Result<Met<T>, MeetRefusal<T>>) -> bool {
    let Ok(Met::Meets(m)) = got else {
        return false;
    };
    matches!(
        &m[..],
        [CoMeeting { side: MeetSide::Unread(Unreached::Straddle(d)), .. }]
            if d.predicate == Some(ROW.erased())
    )
}

/// Whether a kept meeting is on the generator's own half; one whose
/// section was not read is no answer.
fn own<T: geom_core::Real>(label: &str, m: &CoMeeting<T>) -> bool {
    match m.side {
        MeetSide::Own => true,
        MeetSide::Shared => false,
        MeetSide::Unread(why) => panic!("{label}: a side: {why:?}"),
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
                (t - 0.35).abs() < 1e-15 && (one.at.into_parts().0.x - x0).abs() < 1e-15,
                "{label}: at the candidate: {one:?}"
            );
            Some(own(label, one))
        }
        more => panic!("{label}: one meeting: {more:?}"),
    }
}

/// **A shallow crossing's side is decided where its reach clears the
/// bound, and straddles where it does not.** At a sine of `10⁻³` the ring
/// composite holds the crossing in the band's bracket, `2Kε ÷ sine` long,
/// and the reach is the edge's length over it, about `2e-5`: a crossing
/// `3e-7` from the axis reads on the generator's half, or the mirror's,
/// at its candidate alone, and straddles the axis within its reach; one
/// `10⁻⁴` off is kept sided, or dropped. The `f64` bracket is no few
/// scalars ([`Place::decide_each`]'s `Each::Stretch`). A dual reads its
/// base's bracket. Mutant: the section read at the candidate alone keeps
/// or drops the near crossings.
#[test]
fn a_shallow_crossing_is_decided_where_its_reach_clears_the_bound() {
    let at = 0.0;
    for (x0, alone_reads) in [(3e-7, Sign::Positive), (-3e-7, Sign::Negative)] {
        let net = edge(at, x0, SHALLOW);
        let (alone, each) = sides(&net, at);
        assert_eq!(alone, alone_reads, "x0 {x0:e}: the candidate alone");
        assert!(
            matches!(each, Each::Stretch),
            "x0 {x0:e}: the band's bracket is no few scalars: {each:?}"
        );
        assert!(straddled(&met(&net, at, |x| x)), "x0 {x0:e}, f64");
        assert!(straddled(&met(&net, at, dual)), "x0 {x0:e}, Dual64");
    }
    for (x0, want) in [(1e-4, Some(true)), (-1e-4, None)] {
        let net = edge(at, x0, SHALLOW);
        assert_eq!(one("clear, f64", &met(&net, at, |x| x)), want, "x0 {x0:e}");
        assert_eq!(
            one("clear, Dual64", &met(&net, at, dual)),
            want,
            "x0 {x0:e}"
        );
    }
}

/// The steep straight edge over `[10⁹, 10⁹ + 1]` whose crossing of the
/// generator's plane `y = 0` stands `3e-10` past a scalar of its
/// parameter, `x_lo` from the axis there: a scalar of the parameter is
/// `2⁻²³`, `2.4e-7` along `x`, so the bracket's two adjacent scalars
/// stand at `x_lo` and `x_lo + 2.4e-7`. The door proposes the lower one,
/// on the plane within the band; with the crossing elsewhere between two
/// scalars neither is, and the door leaves it in a window of its own.
pub(super) fn far_edge(x_lo: f64) -> NurbsCurve3<f64> {
    let (at, step) = (1e9, 1.0 / 8_388_608.0);
    let lo = (0.35f64 / step).floor() * step;
    let root = lo + 3e-10;
    let a = Point3::new(x_lo - 2.0 * lo, -2.0 * STEEP * root, 0.3);
    let b = Point3::new(a.x + 2.0, a.y + 2.0 * STEEP, 0.3);
    let kv = KnotVector::clamped(vec![at, at, at + 1.0, at + 1.0], 1).unwrap();
    NurbsCurve3::new(kv, vec![a, b], vec![1.0; 2]).unwrap()
}

/// **Candidates on two sides of the section's bound straddle it, at
/// `f64` and at a dual**, and so does the bound beside one side. A steep
/// crossing over `[10⁹, 10⁹ + 1]` ([`far_edge`]) is bracketed by two
/// adjacent scalars `2.4e-7` apart along `x`, across the cylinder's
/// axis: the lower one, the candidate, reads the generator's mirror half
/// (`Negative`), the upper one its own (`Positive`), and the reach, the
/// edge's length over the bracket, covers both. The candidate alone
/// drops the meeting, and is red here. With the lower scalar on the axis
/// instead, the reach still reaches the generator's half: a straddle,
/// not a lone `Zero`. A dual reads its base's bracket, its tangents in
/// no decision.
#[test]
fn candidates_on_two_sides_of_the_generators_bound_straddle() {
    let at = 1e9;
    let net = far_edge(-1.19e-7);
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
    let beside = far_edge(0.0);
    let (_, each) = sides(&beside, at);
    assert!(
        matches!(each, Each::Every(ref s) if s[..] == [Sign::Zero, Sign::Positive]),
        "the lower scalar on the axis, the upper on the generator's half: {each:?}"
    );
    for (label, net) in [("two halves", &net), ("beside", &beside)] {
        assert!(straddled(&met(net, at, |x| x)), "{label}, f64");
        assert!(straddled(&met(net, at, dual)), "{label}, Dual64");
    }
}

/// **At `Interval` a composite crossing is read again**: its bracket's
/// ends are point enclosures a few ulps apart, no few scalars
/// ([`Place::decide_each`]), and its reach is the edge's length over
/// them. A steep crossing `3e-7` on the generator's half is kept sided,
/// one on the mirror half dropped, and one within the zero band of the
/// axis, its reach and all, kept unsided, as at `f64`
/// (`work/scalar/an-interval-crossings-bracket-is-a-stretch-at-every-reader-of-every-candidate.md`).
#[test]
fn an_interval_crossing_is_read_by_its_reach() {
    for (x0, want) in [(3e-7, Some(true)), (-3e-7, None), (0.5e-9, Some(false))] {
        assert_eq!(
            one("Interval", &met(&edge(0.0, x0, STEEP), 0.0, point)),
            want,
            "x0 {x0:e}"
        );
    }
}

/// **A steep crossing's candidates read alike and are kept or dropped
/// as before.** On `[0, 1]` its two scalars stand `4e-16` apart along the
/// edge: a crossing `3e-7` on the generator's own half is kept sided, on
/// the edge at its candidate; one on the mirror half is dropped; one
/// within the zero band of the axis is kept unsided. A dual's answer is
/// its base build's (DL1).
#[test]
fn candidates_on_one_side_keep_or_drop_as_before() {
    let at = 0.0;
    for (label, x0, want) in [
        ("its own half", 3e-7, Some(true)),
        ("the mirror half", -3e-7, None),
        ("on the axis", 0.5e-9, Some(false)),
    ] {
        let net = edge(at, x0, STEEP);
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
    }
}

/// The unit sphere about the origin, its axis `z`.
fn sphere() -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// A great-circle arc of [`sphere`] over `[at, at + 1]`, as a rational
/// quadratic: through `(x0, 0, √(1 − x0²))`, beside the north pole, at
/// `φ = 0`, from `φ = −0.3` to `φ = 0.5`, heading along the meridian
/// toward `+x` tilted out of the meridian's plane `y = 0` by `tilt`. It
/// crosses that plane once, at `x0`, with `x` rising along the arc there.
fn polar_arc(at: f64, x0: f64, tilt: f64) -> NurbsCurve3<f64> {
    let c = Vec3::new(x0, 0.0, (1.0 - x0 * x0).sqrt());
    let along = Vec3::new((1.0 - x0 * x0).sqrt(), 0.0, -x0);
    let u = along * tilt.cos() + Vec3::new(0.0, 1.0, 0.0) * tilt.sin();
    let on = |phi: f64| c * phi.cos() + u * phi.sin();
    let (from, to) = (-0.3f64, 0.5f64);
    let half = 0.5 * (to - from);
    let w = half.cos();
    let control = vec![
        Point3::origin() + on(from),
        Point3::origin() + on(0.5 * (from + to)) * (1.0 / w),
        Point3::origin() + on(to),
    ];
    let kv = KnotVector::clamped(vec![at, at, at, at + 1.0, at + 1.0, at + 1.0], 2).unwrap();
    NurbsCurve3::new(kv, control, vec![1.0, w, 1.0]).unwrap()
}

/// **On the surface, beside a sphere's pole**: a great-circle arc on the
/// sphere crosses the plane of the meridian at azimuth `0` (its
/// half-plane `x > 0`, bounded by the axis through the poles) beside the
/// pole. Tilted `0.7` out of the meridian's plane, its candidates read
/// alike: a crossing `3e-7` on the meridian's half is kept, one on the
/// mirror half dropped, at `f64` and a dual. Tilted `10⁻³`, its `f64`
/// bracket is the band's, and its reach straddles the pole.
#[test]
fn a_great_circle_beside_a_spheres_pole_reads_every_candidate() {
    for (x0, sided) in [(3e-7, Some(true)), (-3e-7, None)] {
        let arc = polar_arc(0.0, x0, 0.7);
        let label = format!("x0 {x0:e}");
        assert_eq!(
            one(&label, &polar_met(&arc, 0.0, |x| x)),
            sided,
            "f64, {label}"
        );
        assert_eq!(
            one(&label, &polar_met(&arc, 0.0, dual)),
            sided,
            "Dual64, {label}"
        );
    }
    let arc = polar_arc(0.0, 3e-7, 1e-3);
    let (_, each) = sides_on(&sphere(), &arc, 0.0, |on| {
        SurfaceCurve::meridian(on, Point2::new(0.0, 0.5), true).unwrap()
    });
    assert!(
        matches!(each, Each::Stretch),
        "shallow: no few scalars: {each:?}"
    );
    assert!(
        straddled(&polar_met(&arc, 0.0, |x| x)),
        "shallow: the reach straddles the pole"
    );
}

/// [`OnSurface::meet`] of `arc` with [`sphere`]'s meridian at azimuth `0`.
fn polar_met<T: crate::ScalarLanes>(
    arc: &NurbsCurve3<f64>,
    at: f64,
    lift: impl Fn(f64) -> T + Copy,
) -> Result<Met<T>, MeetRefusal<T>> {
    met_on(&sphere(), arc, at, lift, |on, lift| {
        SurfaceCurve::meridian(on, Point2::new(lift(0.0), lift(0.5)), true).unwrap()
    })
}

/// A reading of one meeting or none: `None` dropped, else whether it is
/// sided.
fn one<T: geom_core::Real>(label: &str, got: &Result<Met<T>, MeetRefusal<T>>) -> Option<bool> {
    match got {
        Ok(Met::Meets(m)) => match &m[..] {
            [] => None,
            [one] => Some(own(label, one)),
            more => panic!("{label}: one meeting: {more:?}"),
        },
        other => panic!("{label}: a reading: {other:?}"),
    }
}
