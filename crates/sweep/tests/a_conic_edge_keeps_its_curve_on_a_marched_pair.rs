//! **A circle or an ellipse of one solid that lies on the other's face
//! keeps its own curve where the pair's section has no closed form.** Such
//! a section is marched, and a box has no march: with the edge's germs on
//! it, the operation refuses over every box, however small
//! (`GermSectionUnbuilt`, `NoLane`), and at a point the exact edge becomes
//! a fitted spline. Where the section has a closed form the germs ride it
//! (`a_germs_foot_is_read_once`), and the pair's pose alone chooses.
//!
//! The scenes: an elbow whose end circle lies on a ball off its axis
//! (torus × sphere), and a cone cut aslant whose ellipse lies on a rod's
//! wall (cone × cylinder).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::k_stats::Bracket;
use geom_core::test_support::{RawEnds as _, rigid};
use geom_core::{
    Affine3, Bounds, Decide, Interval, Mat3, ParamSymbol, Point2, Point3, Real, Sign, Sym,
    SymBudget, Tol, Vec2, Vec3,
};
use profile::{Profile, ProfileLoop, RawLoop as _, Segment, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{
    AtRestBody, AtRestPolicy, BooleanError, BooleanOp, BooleanResult, SweepStrategy,
    boolean_op_with,
};

trait Lane:
    Decide + AtRestPolicy<Finished = AtRestBody<Self>> + geom_brep::ScalarLanes + Bounds
{
}
impl<T: Decide + AtRestPolicy<Finished = AtRestBody<T>> + geom_brep::ScalarLanes + Bounds> Lane
    for T
{
}

const OPS: [BooleanOp; 3] = [BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Intersect];

fn at<T: Real>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

/// The arc about `(0, y)` of radius `r`, by `sweep`.
fn arc<T: Real>(y: T, r: T, sweep: T) -> Segment<T> {
    Segment::Arc(geom_core::Arc2 {
        centre: Point2::new(T::zero(), y),
        radius: r,
        sweep,
    })
}

/// `rim`, drawn in `plane`, revolved about the line through `origin` along
/// `dir` there.
fn turned<T: Lane>(
    plane: SketchPlane<T>,
    rim: ProfileLoop<T>,
    (origin, dir): (Point2<T>, (f64, f64)),
    by: Revolution<T>,
) -> AtRestBody<T> {
    let tol = Tol::witness();
    let profile = Profile::new(plane, vec![rim]).validate(tol).unwrap();
    let dir = Vec2::new(T::from_f64(dir.0), T::from_f64(dir.1));
    let body = revolve(&profile, RevolveAxis { origin, dir }, by, tol)
        .unwrap()
        .body;
    sweep::test_support::taken::<T>(body, tol).unwrap()
}

/// The sketch plane whose `v` is `up`, `lean` off `z` towards `x`, at
/// `origin`.
fn upright<T: Lane>(lean: f64, origin: [f64; 3]) -> SketchPlane<T> {
    let v = |x: f64, y: f64, z: f64| Vec3::new(x, y, z).map(T::from_f64);
    let (sin, cos) = lean.sin_cos();
    let frame = Mat3::from_cols(v(cos, 0.0, -sin), v(sin, 0.0, cos), v(0.0, -1.0, 0.0));
    let origin = v(origin[0], origin[1], origin[2]);
    SketchPlane::from_frame(rigid(&Affine3::from_parts(frame, origin), Tol::witness()))
}

const AXIS: (f64, f64) = (0.0, 1.0);

/// A tube of radius 0.5 bent at radius 2 about a line along `z`, from the
/// plane `y = 0`, where its end circle is about `(by, 0, 0)`, through 1.2.
fn elbow<T: Lane>(by: T) -> AtRestBody<T> {
    let tol = Tol::witness();
    let v = |x: f64, y: f64, z: f64| Vec3::new(x, y, z).map(T::from_f64);
    // `u` along `z`, `v` along `x`, the normal along `y`.
    let frame = Mat3::from_cols(v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
    let plane = SketchPlane::from_frame(rigid(
        &Affine3::from_parts(frame, Vec3::new(by, T::zero(), T::zero())),
        tol,
    ));
    let half = arc(T::zero(), T::from_f64(0.5), T::pi());
    let rim = ProfileLoop::new([(at(0.5, 0.0), half), (at(-0.5, 0.0), half)]);
    let through = Revolution::Partial(T::from_f64(1.2));
    turned(plane, rim, (at(0.0, 2.0), (-1.0, 0.0)), through)
}

/// The whole ball that the elbow's end circle lies on, centred `d` under
/// it.
fn ball<T: Lane>(d: f64, by: T) -> AtRestBody<T> {
    let (c, r) = (T::from_f64(-d), T::from_f64((0.25 + d * d).sqrt()));
    let rim = ProfileLoop::new([
        (Point2::new(T::zero(), c - r), arc(c, r, T::pi())),
        (Point2::new(T::zero(), c + r), Segment::Line),
    ]);
    let plane = SketchPlane::xy_at(Point3::new(by, T::zero(), T::zero()));
    turned(plane, rim, (at(0.0, 0.0), AXIS), Revolution::Full)
}

/// Half the cone's aperture, and its axis's lean.
const CONE: (f64, f64) = (0.5, 0.2);

/// A cone leaning in the plane `y = 0`, cut by `z = 0` in an ellipse about
/// the origin and kept above it, up to `z = 1`; and the rod that the
/// ellipse lies on.
fn aslant<T: Lane>() -> (AtRestBody<T>, AtRestBody<T>) {
    let tol = Tol::witness();
    let ((half, lean), height) = (CONE, 1.5_f64);
    // The ellipse's extent along `x`, seen from the apex, `height` under it.
    let (left, right) = (height * (lean - half).tan(), height * (lean + half).tan());
    let (centre, a) = ((left + right) / 2.0, (right - left) / 2.0);
    // Its half width along `y`: `|p|² cos² = (p · axis)²` at its centre.
    let axial = (centre * lean.sin() + height * lean.cos()) / half.cos();
    let b = (axial * axial - centre * centre - height * height).sqrt();
    let cone = ProfileLoop::new([
        (at(0.0, 0.0), Segment::Line),
        (at(4.0 * half.tan(), 4.0), Segment::Line),
        (at(0.0, 4.0), Segment::Line),
    ]);
    let cone = turned(
        upright::<T>(lean, [-centre, 0.0, -height]),
        cone,
        (at(0.0, 0.0), AXIS),
        Revolution::Full,
    );
    let slab = sweep::test_support::brick::<T>((-9.0, 9.0), (-9.0, 9.0), (0.0, 1.0), tol);
    let slab = topo::finish::<T>(topo::Built::of(slab), tol).ok().unwrap();
    let cut = topo::intersect(&cone, &slab, tol).unwrap();
    let BooleanResult::Body(cut) = cut else {
        panic!("the slab cuts the cone")
    };
    let rod = ProfileLoop::new([
        (at(0.0, -6.0), Segment::Line),
        (at(b, -6.0), Segment::Line),
        (at(b, 6.0), Segment::Line),
        (at(0.0, 6.0), Segment::Line),
    ]);
    let rod = turned(
        upright::<T>((b / a).acos(), [0.0; 3]),
        rod,
        (at(0.0, 0.0), AXIS),
        Revolution::Full,
    );
    (cut.body, rod)
}

/// Every operation of `a` and `b` in both orders builds, passes the
/// structural check, and holds no spline. Each result's volume, the first
/// solid's before the second's.
fn exact_in_every_order<T: Lane>(
    what: &str,
    a: &AtRestBody<T>,
    b: &AtRestBody<T>,
    each: impl FnMut(&str, BooleanOp, bool, &AtRestBody<T>),
) {
    exact_in_both_orders(&OPS, what, (a, b), each);
}

/// [`exact_in_every_order`] of the operations `ops` alone.
fn exact_in_both_orders<T: Lane>(
    ops: &[BooleanOp],
    what: &str,
    (a, b): (&AtRestBody<T>, &AtRestBody<T>),
    mut each: impl FnMut(&str, BooleanOp, bool, &AtRestBody<T>),
) {
    let tol = Tol::witness();
    for (first, x, y) in [(true, a, b), (false, b, a)] {
        for &op in ops {
            let what = format!("{} at {}, {op:?}, a first: {first}", what, T::NAME);
            let result = boolean_op_with(op, x, y, SweepStrategy::Realized, tol)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let BooleanResult::Body(result) = result else {
                panic!("{what}: empty")
            };
            for (edge, _) in result.body.edges() {
                let curve = result.body.edge(edge).unwrap().certified().unwrap();
                assert!(
                    curve.carrier().as_line().is_some() || curve.carrier().conic().is_some(),
                    "{what}: an edge is fitted"
                );
            }
            // A wall cut along an ellipse has no volume without quadrature,
            // which this check does not run.
            let unsound = topo::validate_geometric_structural(&result.body, tol)
                .err()
                .unwrap_or_default();
            assert!(
                unsound
                    .iter()
                    .all(|e| matches!(e, topo::ValidationError::VolumeUncomputable { .. })),
                "{what}: {unsound:?}"
            );
            each(&what, op, first, &result.body);
        }
    }
}

fn boxed<R>(half: f64, run: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let run = || {
        let by = Interval::from_bounds(-half, half);
        run(Sym::param_over(ParamSymbol::new(1), by, -half, half))
    };
    geom_core::sym::with_session(budget, run).0
}

/// The half width of the box here: ±1e-10, or ±0.1ε where that is less. A
/// wider one refuses before the germs are asked, at the circle's crossings
/// with the ball.
fn half() -> f64 {
    (0.1 * Tol::witness().eps()).min(1e-10)
}

fn volume(body: &AtRestBody<f64>) -> [f64; 2] {
    let tol = Tol::witness();
    let measured =
        topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    let v = measured.met().unwrap().volume_bracket();
    [v.lo(), v.hi()]
}

/// How deep the ball's centre is under the elbow's end circle.
const DEPTHS: [f64; 2] = [0.25, 1.0];

/// *Breaks if* the end circle's germs ride the marched section: the circle
/// comes out a spline.
#[test]
fn an_elbows_end_on_a_ball_stays_a_circle() {
    for d in DEPTHS {
        let r = (0.25 + d * d).sqrt();
        // The ball's cap over the circle lies in the elbow, and the rest of
        // it does not meet the elbow.
        let high = r - d;
        let cap = PI * high * high * (3.0 * r - high) / 3.0;
        let (tube, sphere) = (PI * 0.25 * 2.0 * 1.2, 4.0 / 3.0 * PI * r * r * r);
        exact_in_every_order(
            &format!("d {d}"),
            &elbow(0.0),
            &ball(d, 0.0),
            |what, op, first, body| {
                let want = match (op, first) {
                    (BooleanOp::Union, _) => tube + sphere - cap,
                    (BooleanOp::Intersect, _) => cap,
                    (BooleanOp::Subtract, true) => tube - cap,
                    (BooleanOp::Subtract, false) => sphere - cap,
                };
                let [lo, hi] = volume(body);
                assert!(
                    lo - 1e-5 <= want && want <= hi + 1e-5,
                    "{what}: [{lo}, {hi}] against {want}"
                );
            },
        );
    }
}

/// *Breaks if* the end circle's germs ride the marched section: an
/// enclosure has no march (`NoLane`).
#[test]
fn an_elbows_end_on_a_ball_joins_at_an_enclosure() {
    let zero = Interval::from_f64(0.0);
    for d in DEPTHS {
        let (elbow, ball) = (elbow(zero), ball(d, zero));
        exact_in_every_order(&format!("d {d}"), &elbow, &ball, |_, _, _, _| {});
    }
}

/// The same with both solids moved by one parameter over a box: their
/// unions.
#[test]
fn an_elbows_end_on_a_ball_joins_over_a_box() {
    boxed(half(), |by| {
        let (elbow, ball) = (elbow(by), ball(DEPTHS[0], by));
        exact_in_both_orders(
            &[BooleanOp::Union],
            "moved",
            (&elbow, &ball),
            |_, _, _, _| {},
        );
    });
}

/// The four volumes of two solids agree with each other: what the union
/// and the intersection hold is what the two hold, and each difference is
/// its solid less the intersection.
#[test]
fn a_cone_cut_aslant_on_a_rod_keeps_its_ellipse() {
    let (cone, rod) = aslant::<f64>();
    let mut found = Vec::new();
    exact_in_every_order("aslant", &cone, &rod, |_, op, first, body| {
        found.push((op, first, volume(body)));
    });
    let (cone, rod) = (volume(&cone), volume(&rod));
    let of = |op, first| found.iter().find(|f| (f.0, f.1) == (op, first)).unwrap().2;
    let mid = |v: [f64; 2]| 0.5 * (v[0] + v[1]);
    for first in [true, false] {
        let (own, common) = (
            if first { cone } else { rod },
            of(BooleanOp::Intersect, first),
        );
        let sums = [
            mid(of(BooleanOp::Union, first)) + mid(common) - mid(cone) - mid(rod),
            mid(of(BooleanOp::Subtract, first)) + mid(common) - mid(own),
        ];
        for off in sums {
            assert!(off.abs() < 1e-4, "cone first {first}: off by {off:e}");
        }
    }
}

#[test]
fn a_cone_cut_aslant_on_a_rod_joins_at_an_enclosure() {
    let (cone, rod) = aslant::<Interval>();
    exact_in_every_order("aslant", &cone, &rod, |_, _, _, _| {});
}

/// The bead of a ring about `y`, its lower rim the circle of radius 0.5
/// about the origin, and the ball under that rim, its axis `off` along
/// `x`.
fn bead_on_a_ball<T: Lane>(off: T) -> (AtRestBody<T>, AtRestBody<T>) {
    let f = T::from_f64;
    let (r, from, to) = (0.2_f64, 0.5_f64, 1.4_f64);
    let c = (0.5 - r * from.cos(), -r * from.sin());
    let top = (c.0 + r * to.cos(), c.1 + r * to.sin());
    let side = Segment::Arc(geom_core::Arc2 {
        centre: at(c.0, c.1),
        radius: f(r),
        sweep: f(to - from),
    });
    let bead = ProfileLoop::new([
        (at(0.0, 0.0), Segment::Line),
        (at(0.5, 0.0), side),
        (at(top.0, top.1), Segment::Line),
        (at(0.0, top.1), Segment::Line),
    ]);
    let axis = |x: T| (Point2::new(x, T::zero()), AXIS);
    let bead = turned(
        SketchPlane::<T>::xy(),
        bead,
        axis(T::zero()),
        Revolution::Full,
    );
    let (d, r) = (f(-0.25), f((0.25_f64 + 0.0625).sqrt()));
    let round = Segment::Arc(geom_core::Arc2 {
        centre: Point2::new(off, d),
        radius: r,
        sweep: T::pi(),
    });
    let ball = ProfileLoop::new([
        (Point2::new(off, d - r), round),
        (Point2::new(off, d + r), Segment::Line),
    ]);
    let ball = turned(SketchPlane::<T>::xy(), ball, axis(off), Revolution::Full);
    (bead, ball)
}

/// The union's outcome with the ball's axis `off`, and how the pose was
/// read: whether the two axes are one, each time it was asked.
fn at_the_turn<T: Lane>(off: T) -> (Result<(), BooleanError>, Vec<Sign>) {
    let (bead, ball) = bead_on_a_ball(off);
    let record = Bracket::open();
    let united = topo::union(&bead, &ball, Tol::witness());
    let coaxial = geom_brep::TorusPairRead::SphereCoaxial.erased();
    let verdicts = record.finish().verdicts;
    let read = verdicts.iter().filter(|v| v.predicate == coaxial);
    (united.map(|_| ()), read.map(|v| v.sign).collect())
}

/// **Where a pair turns from a closed form to a marched one, no box takes
/// one side of it for the other**: a ring and a ball on one axis meet in
/// circles, and a hair off it their section has no closed form. The pose
/// decides which, so a box within the band of the axis reads it as each of
/// its members does, and one that reaches past the band leaves it open, as
/// a member past it does.
///
/// The rest of the two records is not compared: on the way to its germs the
/// box keeps the steps of a walk that its members drop
/// (`work/boxwidth/a-box-about-a-ball-on-a-rings-rim-keeps-a-walks-steps-that-its-members-drop.md`).
#[test]
fn a_box_over_the_turn_to_a_marched_pair_is_undecided() {
    let eps = Tol::witness().eps();
    let (near, far) = (0.2 * eps, 4.0 * eps);
    let (out, read) = boxed(near, at_the_turn);
    out.unwrap_or_else(|e| panic!("within the band: {e:?}"));
    assert!(
        !read.is_empty() && read.iter().all(|s| *s == Sign::Zero),
        "within the band: {read:?}"
    );
    for member in [-near, 0.0, 0.31 * near, near] {
        let (built, own) = at_the_turn(member);
        built.unwrap_or_else(|e| panic!("at {member:e}: {e:?}"));
        assert_eq!(read, own, "at {member:e}");
    }
    for (what, (out, read)) in [
        ("the box", boxed(far, at_the_turn)),
        ("its end", at_the_turn(far)),
    ] {
        let refused = out.expect_err(what);
        assert!(
            matches!(refused, BooleanError::Escalated(_)),
            "{what}: {refused:?}"
        );
        assert!(read.is_empty(), "{what} reads the pose: {read:?}");
    }
}
