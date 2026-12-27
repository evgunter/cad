//! **The cone poses the section value reads elsewhere, through the
//! Boolean**: a ball sunk into a countersink (a sphere centred on a
//! cone's axis) and a torus coaxial with a cone build every operation in
//! either order, their section the circles about the common axis that
//! the pair's door lists on the value (`geom_brep::ClosedDoor::on_the_value`)
//! and the section table holds, so the join orders their germs by foot on
//! the carried circles. Before the door listed them, every run refused
//! `GermFrameUnsupported`. Two cones of one aperture on parallel axes build
//! where their walls meet in an ellipse, and refuse where they meet in a
//! hyperbola, which no curve kind holds.
//!
//! **The oracle reads no kernel code.** Every pair is about one axis, so
//! each operand's cross-section at a station along it is a disc or an
//! annulus in closed form, and each op's volume is the integral of the
//! overlap's area along the axis ([`axial`]: Gauss–Legendre over the
//! pieces between the stations where a radius crosses another, each
//! piece in the angle that smooths its square roots), the ops' volumes by
//! inclusion–exclusion. Each body that builds passes tier 3, measures
//! within its pad and `1e-9` of the oracle, and answers `point_in_solid`
//! as the operands' depths do over a `6³` grid and at named points in each
//! part ([`crate::common::solid_truth::assert_body_is`]). Each pose is
//! read in place and moved off every frame (turned `0.9` about
//! `(1, 0.4, −0.7)`, moved by `(0.3, −0.2, 0.5)`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_y, brick, finished, revolved_about_y};
use topo::{AtRestBody, Body};

use crate::common::solid_truth::{MARGIN, assert_body_is, grid};

/// The placements: in place, and off every frame.
fn placements() -> [(&'static str, Affine3<f64>); 2] {
    [
        ("in place", Affine3::identity()),
        (
            "moved",
            Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
                * Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(1.0, 0.4, -0.7).normalize(),
                    0.9,
                ),
        ),
    ]
}

/// `body` moved by `pose`, finished.
fn placed(what: &str, body: &Body<f64>, pose: Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    finished(
        what,
        topo::transform_rigid(body, &geom_core::test_support::rigid(&pose, tol)).unwrap(),
        tol,
    )
}

/// A cone about `y` with its apex at station `apex`, opening up at 45°
/// to station `top`, moved across by `x`: the countersink tool.
fn tool(apex: f64, top: f64, x: f64, tol: Tol) -> Body<f64> {
    let body = revolved_about_y(
        vec![
            (Point2::new(0.0, apex), 0.0),
            (Point2::new(top - apex, top), 0.0),
            (Point2::new(0.0, top), 0.0),
        ],
        sweep::Revolution::Full,
        tol,
    );
    topo::transform_rigid(
        &body,
        &geom_core::test_support::rigid(&Affine3::translation(Vec3::new(x, 0.0, 0.0)), tol),
    )
    .unwrap()
}

/// The plate `[−2, 2] × [−1, ½] × [−2, 2]`.
const PLATE: [(f64, f64); 3] = [(-2.0, 2.0), (-1.0, 0.5), (-2.0, 2.0)];
/// The countersink's apex and its tool's top, along `y`.
const SINK: (f64, f64) = (-0.5, 1.0);

/// The plate's floor under a conical through hole: the tool's wall
/// runs from radius `0.3` at the floor to `1` at the top.
const HOLE_FLOOR: f64 = -0.2;

/// The plate, its floor at station `lo`, less the countersink tool: a 45°
/// countersink of radius `1` at the plate's top, its apex `½` under it
/// (`PLATE`'s floor), or a conical through hole, its apex in the air under
/// the plate ([`HOLE_FLOOR`]).
fn countersunk(lo: f64, tol: Tol) -> Body<f64> {
    let plate = finished(
        "the plate",
        brick::<f64>(PLATE[0], (lo, PLATE[1].1), PLATE[2], tol),
        tol,
    );
    let sink = finished("the tool", tool(SINK.0, SINK.1, 0.0, tol), tol);
    let got = topo::subtract(&plate, &sink, tol).expect("the countersink builds");
    Body::clone(&got.body().expect("material").body)
}

/// `n`-point Gauss–Legendre nodes and weights on `[−1, 1]`, by Newton on
/// the Legendre recurrence.
fn gauss(n: usize) -> Vec<(f64, f64)> {
    (1..=n)
        .map(|i| {
            let mut x = (PI * (i as f64 - 0.25) / (n as f64 + 0.5)).cos();
            for _ in 0..100 {
                let (mut p0, mut p1) = (1.0, x);
                for k in 2..=n {
                    let k = k as f64;
                    (p0, p1) = (p1, ((2.0 * k - 1.0) * x * p1 - (k - 1.0) * p0) / k);
                }
                let dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
                let step = p1 / dp;
                x -= step;
                if step.abs() < 1e-16 {
                    break;
                }
            }
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n {
                let k = k as f64;
                (p0, p1) = (p1, ((2.0 * k - 1.0) * x * p1 - (k - 1.0) * p0) / k);
            }
            let dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            (x, 2.0 / ((1.0 - x * x) * dp * dp))
        })
        .collect()
}

/// **`∫ area` over the station `y = c + r·sin θ`, `θ ∈ [−π/2, π/2]`**,
/// `area(y, w)` the overlap's area at station `y` with `w = r·cos θ`
/// (the half-chord a ball or a tube has there), in pieces split at each
/// angle in `breaks`, each piece by 48-point Gauss–Legendre over 64
/// cells: the substitution leaves each piece smooth between its breaks.
fn axial((c, r): (f64, f64), breaks: &[f64], area: impl Fn(f64, f64) -> f64) -> f64 {
    let rule = gauss(48);
    let mut cuts: Vec<f64> = breaks
        .iter()
        .copied()
        .filter(|t| t.abs() < PI / 2.0)
        .chain([-PI / 2.0, PI / 2.0])
        .collect();
    cuts.sort_by(f64::total_cmp);
    let mut sum = 0.0;
    for w in cuts.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        let cells = 64;
        let h = (hi - lo) / f64::from(cells);
        for k in 0..cells {
            let mid = lo + (f64::from(k) + 0.5) * h;
            for &(x, wt) in &rule {
                let t = mid + 0.5 * h * x;
                sum += 0.5 * h * wt * area(c + r * t.sin(), r * t.cos()) * r * t.cos();
            }
        }
    }
    sum
}

/// The angles `θ` at which `y = c + r·sin θ` reaches each station in
/// `stations`.
fn at_stations((c, r): (f64, f64), stations: &[f64]) -> Vec<f64> {
    stations
        .iter()
        .filter_map(|&y| {
            let s = (y - c) / r;
            (s.abs() <= 1.0).then(|| s.asin())
        })
        .collect()
}

/// The stations along an axis at which a circle of radius `w(y)` about
/// it (a ball's) meets a cone of radius `y − apex`: where
/// `r² − (y − c)² = (y − apex)²`.
fn ball_meets_cone((c, r): (f64, f64), apex: f64) -> Vec<f64> {
    // 2y² − 2(c + apex)y + c² + apex² − r² = 0.
    let (a, b, k) = (2.0, -2.0 * (c + apex), c * c + apex * apex - r * r);
    let disc = b * b - 4.0 * a * k;
    if disc < 0.0 {
        return vec![];
    }
    vec![
        (-b - disc.sqrt()) / (2.0 * a),
        (-b + disc.sqrt()) / (2.0 * a),
    ]
}

/// A box's low and high corners.
type Corners = (Point3<f64>, Point3<f64>);

/// A run's checks: its op, the truth's volume, and the truth's depth.
type Truth<'t> = (&'static str, f64, Box<dyn Fn(Point3<f64>) -> f64 + 't>);

/// **Every op in both orders of `a` and `b`, each built and held to its
/// truth** (module docs): `truths` are ∪, ∩, `a ∖ b`, `b ∖ a`, each with
/// its volume and depth in the base frame, read at `pose` through its
/// inverse; `named` holds base-frame points in each part.
fn every_op(
    what: &str,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    truths: &[Truth<'_>; 4],
    (named, box_): (&[Point3<f64>], Corners),
    pose: Affine3<f64>,
    tol: Tol,
) {
    let back = pose.inverse();
    let named: Vec<Point3<f64>> = named.iter().map(|&p| pose.transform_point(p)).collect();
    let points: Vec<Point3<f64>> = grid(box_.0, box_.1, 6)
        .into_iter()
        .map(|p| pose.transform_point(p))
        .collect();
    let [union, inter, a_less, b_less] = truths;
    for (order, x, y) in [("first", a, b), ("second", b, a)] {
        for (op, run, (_, v, depth)) in [
            ("∪", topo::union(x, y, tol), union),
            ("∩", topo::intersect(x, y, tol), inter),
            (
                "∖",
                topo::subtract(x, y, tol),
                if order == "first" { a_less } else { b_less },
            ),
        ] {
            let label = format!("{what}, the countersunk or cone side {order}, {op}");
            let res = run.unwrap_or_else(|e| panic!("{label}: refused {e:?}"));
            let body = &res
                .body()
                .unwrap_or_else(|| panic!("{label}: no material"))
                .body;
            let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
                .unwrap_or_else(|e| panic!("{label}: does not measure: {e:?}"))
                .enclosure;
            println!(
                "[oracle] {label}: V = {} ± {:e}, the oracle {v}",
                m.volume, m.volume_pad
            );
            let truth = |p: Point3<f64>| depth(back.transform_point(p));
            for &p in &named {
                assert!(
                    truth(p).abs() > MARGIN,
                    "{label}: a named point on the boundary"
                );
            }
            assert_body_is(
                &label,
                body,
                (*v, m.volume_pad + 1e-9 * v.max(1.0)),
                &truth,
                &named,
                &points,
            );
        }
    }
}

/// The depth of the ball about `(0, c, 0)` of radius `r`.
fn ball_depth((c, r): (f64, f64)) -> impl Fn(Point3<f64>) -> f64 {
    move |p| r - (p - Point3::new(0.0, c, 0.0)).norm()
}

/// The depth of the cone about `y` with its apex at `apex`, opening up
/// at 45° to station `top`.
fn cone_depth((apex, top): (f64, f64)) -> impl Fn(Point3<f64>) -> f64 {
    move |p| {
        let rho = p.x.hypot(p.z);
        ((p.y - apex - rho) / 2.0_f64.sqrt())
            .min(top - p.y)
            .min(p.y - apex)
    }
}

/// The depth of the plate, its floor at station `lo`, less the
/// countersink tool.
fn countersunk_depth(lo: f64) -> impl Fn(Point3<f64>) -> f64 {
    move |p| {
        let c = [p.x, p.y, p.z];
        let bounds = [PLATE[0], (lo, PLATE[1].1), PLATE[2]];
        let brick = (0..3)
            .map(|i| (c[i] - bounds[i].0).min(bounds[i].1 - c[i]))
            .fold(f64::INFINITY, f64::min);
        brick.min(-cone_depth(SINK)(p))
    }
}

/// **A ball sunk into a countersink builds every op in either order**,
/// held to the oracle (module docs): the ball of radius `¾` about
/// `(0, 0.4, 0)` sinks into the 45° countersink and through its wall
/// between two circles about the axis (stations `−0.331` and `0.231`), and
/// the ball of radius `0.6` about the origin, which holds the
/// countersink's apex, crosses its wall in one circle (the other root
/// lies on the cone's other nappe, past the apex); neither reaches the
/// plate's top face around the hole. In place and moved. Was
/// `GermFrameUnsupported` in every run: the value read the pair
/// elsewhere, and the join had no frame for it.
#[test]
fn a_ball_sunk_into_a_countersink_builds_every_op_in_either_order() {
    let tol = Tol::witness();
    println!("[eps] {}", tol.eps());
    // One point in each part: in both (the wall the ball sinks into,
    // or the plate under the apex), in the ball alone (the hole), in
    // the plate alone, and in neither (above both).
    balls_in_the_plate(
        PLATE[1].0,
        &[
            (
                (0.4, 0.75),
                [
                    Point3::new(0.57, 0.0, 0.0),
                    Point3::new(0.0, 0.4, 0.0),
                    Point3::new(1.8, -0.9, 1.8),
                    Point3::new(0.0, 1.3, 0.0),
                ],
            ),
            (
                (0.0, 0.6),
                [
                    Point3::new(0.0, -0.55, 0.0),
                    Point3::new(0.0, 0.3, 0.0),
                    Point3::new(1.8, -0.9, 1.8),
                    Point3::new(0.0, 0.9, 0.0),
                ],
            ),
        ],
        tol,
    );
}

/// **A ball holding a conical through hole's whole wall builds every op
/// in either order**, held to the oracle (module docs): the plate's floor
/// at [`HOLE_FLOOR`], so the tool's apex stands in the air under it, and
/// a ball about `(0, 0.8, 0)` holds the hole's whole wall. Neither place
/// where its sphere meets the double cone is on the cone face, so no germ
/// of the pair reaches the join and the interior-loop guard alone reads the
/// pair (`ops::pair_verdict`):
///
/// - radius `1.4`: two circles about the axis, at stations `0.897` (over
///   the plate's top) and `−0.597` (on the nappe past the apex). They are
///   the circles that the pair's door lists and the section table holds,
///   and their winding about the cone clears them;
/// - radius `1.3`: a circle at station `0.8` and the apex itself, which the
///   sphere passes through. The section refuses the apex touch, and the two
///   faces' own reading clears the pair (`faces_first::clears`).
///
/// Each ball crosses the plate's top and floor. In place and moved.
#[test]
fn a_ball_holding_a_conical_holes_whole_wall_builds_every_op_in_either_order() {
    let tol = Tol::witness();
    println!("[eps] {}", tol.eps());
    // In both (the plate round the hole, in the ball), in the ball alone
    // (the hole, and under the plate), in the plate alone, in neither.
    let named = [
        Point3::new(1.1, 0.2, 0.0),
        Point3::new(0.0, 0.2, 0.0),
        Point3::new(1.8, 0.0, 1.8),
        Point3::new(1.8, 1.0, 1.8),
    ];
    balls_in_the_plate(HOLE_FLOOR, &[((0.8, 1.4), named), ((0.8, 1.3), named)], tol);
}

/// A ball on the axis, `(c, r)`, and its four named points.
type AxialBall = ((f64, f64), [Point3<f64>; 4]);

/// **Each ball `((c, r), named)` on the axis against the plate whose floor
/// is at station `lo`, less the countersink tool**, every op in both
/// orders, in place and moved, held to the oracle: `named` holds a point
/// in both, in the ball alone, in the plate alone and in neither.
fn balls_in_the_plate(lo: f64, balls: &[AxialBall], tol: Tol) {
    let sunk = countersunk(lo, tol);
    let plate = countersunk_depth(lo);
    for &((c, r), named) in balls {
        let ball_v = 4.0 / 3.0 * PI * r * r * r;
        let (apex, top) = (SINK.0, PLATE[1].1);
        // The plate less the tool's frustum between its floor and top.
        let plate_v = 4.0 * (top - lo) * 4.0
            - PI / 3.0 * ((top - apex).powi(3) - (lo - apex).max(0.0).powi(3));
        // The ball's part of the countersunk plate, along `y`: the ball's
        // disc, less the countersink's where the station is inside the
        // plate, nothing over the plate's top or under its floor.
        let area = |y: f64, w: f64| {
            if y > top || y < lo {
                return 0.0;
            }
            let rc = (y - apex).max(0.0);
            PI * (w * w - rc.min(w).powi(2))
        };
        let mut stations = ball_meets_cone((c, r), apex);
        stations.extend([top, apex, lo]);
        let inter = axial((c, r), &at_stations((c, r), &stations), area);
        let ball = ball_depth((c, r));
        let truths: [Truth<'_>; 4] = [
            (
                "∪",
                plate_v + ball_v - inter,
                Box::new(|p| plate(p).max(ball(p))),
            ),
            ("∩", inter, Box::new(|p| plate(p).min(ball(p)))),
            ("∖", plate_v - inter, Box::new(|p| plate(p).min(-ball(p)))),
            ("∖", ball_v - inter, Box::new(|p| ball(p).min(-plate(p)))),
        ];
        for (where_, pose) in placements() {
            let what = format!("the ball of radius {r} about (0, {c}, 0), {where_}");
            let a = placed("the countersunk plate", &sunk, pose, tol);
            let b = placed(
                "the ball",
                &ball_poled_y(r, Vec3::new(0.0, c, 0.0), tol),
                pose,
                tol,
            );
            every_op(
                &what,
                (&a, &b),
                &truths,
                (
                    &named,
                    (
                        Point3::new(-2.0, lo.min(c - r) - 0.1, -2.0),
                        Point3::new(2.0, (c + r).max(1.4), 2.0),
                    ),
                ),
                pose,
                tol,
            );
        }
    }
}

/// The depth of the ring torus about `y` centred at `(0, c, 0)`, radii
/// `(big, small)`.
fn torus_depth((c, (big, small)): (f64, (f64, f64))) -> impl Fn(Point3<f64>) -> f64 {
    move |p| small - (p.x.hypot(p.z) - big).hypot(p.y - c)
}

/// **A torus coaxial with a cone builds every op in either order**, held
/// to the oracle (module docs): the cone about `y`, its apex at the
/// origin, opening up at 45° to station `2`; the torus about `y` at
/// station `c`, radii `(1, 0.3)`, its tube crossed by the cone's wall in
/// two circles (at `c = 1` the wall runs through the tube's core circle,
/// at `c = 1.2` off it). In place and moved. Was `GermFrameUnsupported`
/// in every run.
#[test]
fn a_torus_coaxial_with_a_cone_builds_every_op_in_either_order() {
    let tol = Tol::witness();
    println!("[eps] {}", tol.eps());
    let (big, small) = (1.0, 0.3);
    let cone = tool(0.0, 2.0, 0.0, tol);
    let cone_v = PI / 3.0 * 8.0;
    let torus_v = 2.0 * PI * PI * big * small * small;
    for c in [1.0, 1.2] {
        let torus = revolved_about_y(
            vec![
                (Point2::new(big - small, c), 1.0),
                (Point2::new(big + small, c), 1.0),
            ],
            sweep::Revolution::Full,
            tol,
        );
        // The torus's annulus `[big − w, big + w]` at station `y` within
        // the cone's disc of radius `y`.
        let area = |y: f64, w: f64| {
            let (lo, hi) = (big - w, big + w);
            let rc = y.clamp(0.0, 2.0);
            if rc <= lo {
                0.0
            } else {
                PI * (rc.min(hi).powi(2) - lo * lo)
            }
        };
        // Where the cone's radius `y` meets `big ± w`: `(y − big)² +
        // (y − c)² = small²`.
        let (a, b, k) = (2.0, -2.0 * (big + c), big * big + c * c - small * small);
        let disc = b * b - 4.0 * a * k;
        let stations = [
            (-b - disc.sqrt()) / (2.0 * a),
            (-b + disc.sqrt()) / (2.0 * a),
        ];
        let inter = axial((c, small), &at_stations((c, small), &stations), area);
        let k = cone_depth((0.0, 2.0));
        let t = torus_depth((c, (big, small)));
        let truths: [Truth<'_>; 4] = [
            ("∪", cone_v + torus_v - inter, Box::new(|p| k(p).max(t(p)))),
            ("∩", inter, Box::new(|p| k(p).min(t(p)))),
            ("∖", cone_v - inter, Box::new(|p| k(p).min(-t(p)))),
            ("∖", torus_v - inter, Box::new(|p| t(p).min(-k(p)))),
        ];
        // In the tube inside the cone, in the tube outside it, in the
        // cone clear of the tube, and outside both.
        let named = [
            Point3::new(c - 0.1, c, 0.0),
            Point3::new(big + 0.25, c, 0.0),
            Point3::new(0.0, 1.5, 0.0),
            Point3::new(1.8, 0.2, 0.0),
        ];
        for (where_, pose) in placements() {
            let what = format!("the torus at station {c}, {where_}");
            let a = placed("the cone", &cone, pose, tol);
            let b = placed("the torus", &torus, pose, tol);
            every_op(
                &what,
                (&a, &b),
                &truths,
                (
                    &named,
                    (Point3::new(-2.1, -0.1, -2.1), Point3::new(2.1, 2.1, 2.1)),
                ),
                pose,
                tol,
            );
        }
    }
}

/// **Two facing cones of one aperture on parallel axes build every op in either
/// order**, one's apex inside the other: their walls meet in an ellipse, which
/// the door lists on the value, and each one's seam runs parallel to a generator
/// of the other and crosses it once. In place and moved.
#[test]
fn two_facing_cones_on_parallel_axes_build_every_op_in_either_order() {
    let tol = Tol::witness();
    let (top, by, apart) = (2.5, 0.3, 2.0);
    let facing = revolved_about_y(
        vec![
            (Point2::new(0.0, apart - top), 0.0),
            (Point2::new(top, apart - top), 0.0),
            (Point2::new(0.0, apart), 0.0),
        ],
        sweep::Revolution::Full,
        tol,
    );
    let across =
        geom_core::test_support::rigid(&Affine3::translation(Vec3::new(by, 0.0, 0.0)), tol);
    let facing = topo::transform_rigid(&facing, &across).unwrap();
    let up = cone_depth((0.0, top));
    let down = |p: Point3<f64>| up(Point3::new(p.x - by, apart - p.y, p.z));
    // The discs' common area at a station: the lesser disc where it is inside
    // the other, off the middle by half the axes' distance or more, and a lens
    // between, read in the angle that smooths its ends.
    let lens = |y: f64| {
        let (r, s) = (y, apart - y);
        let part = |r: f64, s: f64| {
            let x = (by * by + r * r - s * s) / (2.0 * by);
            r * r * (x / r).acos() - x * (r * r - x * x).max(0.0).sqrt()
        };
        part(r, s) + part(s, r)
    };
    let n = 2000;
    let step = PI / f64::from(n);
    let middle: f64 = (0..n)
        .map(|k| {
            let turn = (f64::from(k) + 0.5) * step;
            lens(1.0 - 0.5 * by * turn.cos()) * 0.5 * by * turn.sin() * step
        })
        .sum();
    let whole = PI * top.powi(3) / 3.0;
    let both = 2.0 * PI * (1.0 - 0.5 * by).powi(3) / 3.0 + middle;
    let truths: [Truth<'_>; 4] = [
        ("∪", 2.0 * whole - both, Box::new(|p| up(p).max(down(p)))),
        ("∩", both, Box::new(|p| up(p).min(down(p)))),
        ("a ∖ b", whole - both, Box::new(|p| up(p).min(-down(p)))),
        ("b ∖ a", whole - both, Box::new(|p| down(p).min(-up(p)))),
    ];
    let named = [
        Point3::new(0.15, 1.0, 0.0),
        Point3::new(0.0, 2.3, 0.0),
        Point3::new(by, -0.3, 0.0),
        Point3::new(0.0, 3.0, 0.0),
    ];
    for (where_, pose) in placements() {
        every_op(
            &format!("two facing cones, {where_}"),
            (
                &placed("the cone", &tool(0.0, top, 0.0, tol), pose, tol),
                &placed("the facing cone", &facing, pose, tol),
            ),
            &truths,
            (
                &named,
                (Point3::new(-2.6, -0.7, -2.6), Point3::new(2.9, 2.7, 2.7)),
            ),
            pose,
            tol,
        );
    }
}

/// **Two countersinks of one tool side by side refuse, typed, in every op and
/// order**: their walls meet in a hyperbola, which no curve kind holds, so the
/// door lists it with no carrier and the join refuses `GermSectionOpenConic`
/// (`work/sectcone/two-cones-of-one-aperture-meet-in-an-open-conic-that-carries-nothing.md`).
/// In place and moved. A desync, a broken invariant or a body is red.
#[test]
fn two_countersinks_side_by_side_refuse_at_their_hyperbola() {
    let tol = Tol::witness();
    let sunk = countersunk(PLATE[1].0, tol);
    for (where_, pose) in placements() {
        let a = placed("the countersunk plate", &sunk, pose, tol);
        let b = placed(
            "the second tool",
            &tool(SINK.0, SINK.1, 1.2, tol),
            pose,
            tol,
        );
        for (order, x, y) in [("first", &a, &b), ("second", &b, &a)] {
            for (op, run) in [
                ("∪", topo::union(x, y, tol)),
                ("∩", topo::intersect(x, y, tol)),
                ("∖", topo::subtract(x, y, tol)),
            ] {
                assert!(
                    matches!(run, Err(topo::BooleanError::GermSectionOpenConic { .. })),
                    "{where_}, {order}, {op}: {run:?}"
                );
            }
        }
    }
}

/// **A ball through a conical hole's apex in the air and across its wall
/// refuses typed, in every op and order**: the plate's floor at
/// [`HOLE_FLOOR`], the tool's apex at `(0, −½, 0)` under it, on no face. The
/// ball of radius `0.7` about `(0, 0.2, 0)` passes through that apex and
/// crosses the hole's wall in its circle at station `0.2`: the door lists
/// the circle and the apex touch (`kos_apex_station`), and the carry refuses
/// the touch, `GermSectionUnbuilt { why: Carry(Unminted(ApexTouch)) }`,
/// though it lies on no face: a stop, filed
/// (`work/sectcone/a-coaxial-ball-through-a-cones-apex-carries-neither-its-circle-nor-its-touch.md`).
/// A ball through the apex that holds the whole wall has no germ to carry,
/// and builds
/// ([`a_ball_holding_a_conical_holes_whole_wall_builds_every_op_in_either_order`]).
/// In place and moved. A desync, a broken invariant or a body is red.
#[test]
fn a_ball_through_a_conical_holes_apex_in_the_air_refuses_typed() {
    let tol = Tol::witness();
    let holed = countersunk(HOLE_FLOOR, tol);
    let (c, r) = (0.2, 0.7);
    for (where_, pose) in placements() {
        let a = placed("the plate with a conical hole", &holed, pose, tol);
        let b = placed(
            "the ball",
            &ball_poled_y(r, Vec3::new(0.0, c, 0.0), tol),
            pose,
            tol,
        );
        for (order, x, y) in [("first", &a, &b), ("second", &b, &a)] {
            for (op, run) in [
                ("∪", topo::union(x, y, tol)),
                ("∩", topo::intersect(x, y, tol)),
                ("∖", topo::subtract(x, y, tol)),
            ] {
                assert!(
                    matches!(
                        run,
                        Err(topo::BooleanError::GermSectionUnbuilt {
                            why: topo::SectionUnbuilt::Carry(geom_brep::CarryRefusal::Unminted(
                                geom_brep::NoCarrier::ApexTouch
                            )),
                            ..
                        })
                    ),
                    "the ball of radius {r} about (0, {c}, 0), {where_}, {order}, {op}: refuses \
                     at its carry, got {run:?}"
                );
            }
        }
    }
}
