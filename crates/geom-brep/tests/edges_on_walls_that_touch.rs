//! **Pairs of edges on walls that touch, against samples**: plane cuts of
//! two shafts or balls that touch at the point, at any heading, any lean of
//! the cut's plane off the walls' normal and any radius, stated as conics or
//! as the splines that are them, their starts up to `0.9ε` apart.
//!
//! The truth is each edge's own points: the foot on the other by a dense
//! search, and how far the point stands to its foot's left on the first
//! wall. A side is wrong where the edges first stand `Kε` beside each other
//! the other way, and "together" where a point stands past `ε`. "Over" is
//! no claim about where they run farther on, and is not judged.

#![allow(clippy::unwrap_used)]

use std::f64::consts::{PI, TAU};
use std::sync::Arc;

use geom::{Curve3, Surface};
use geom_brep::claim::corner::{Holds, corner_holds};
use geom_brep::claim::edge::{EdgeRun, EdgeSide, FaceAt, edge_side};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, NonzeroSign, Point3, Size, Tol, UnitVec3, Vec3};
use test_utils::fuzz;

type Edge = EdgeRun<f64>;

/// `C + cos t·U + sin t·V` over `[0, sweep]`, as its own kind or a spline.
fn conic(
    c: Point3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
    from: f64,
    sweep: f64,
    spline: bool,
) -> Option<Edge> {
    let eval = |t: f64| c + u * t.cos() + v * t.sin();
    if spline {
        let h = 0.5 * sweep;
        if h > 1.3 {
            return None;
        }
        let m = from + h;
        let p1 = c + (u * m.cos() + v * m.sin()) * (1.0 / h.cos());
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let net = geom::NurbsCurve3::new(
            knots,
            vec![eval(from), p1, eval(from + sweep)],
            vec![1.0, h.cos(), 1.0],
        )
        .unwrap();
        return Some(EdgeRun {
            carrier: Curve3::Nurbs(Arc::new(net)),
            params: (0.0, 1.0),
            from: SpanEnd::Start,
        });
    }
    // Principal axes.
    let mut t0 = 0.5 * (2.0 * u.dot(v)).atan2(u.dot(u) - v.dot(v));
    if (u * t0.cos() + v * t0.sin()).norm() < (v * t0.cos() - u * t0.sin()).norm() {
        t0 += 0.5 * PI;
    }
    let (a, b) = (u * t0.cos() + v * t0.sin(), v * t0.cos() - u * t0.sin());
    let axis = a.cross(b).normalize();
    let (ra, rb) = (a.norm(), b.norm());
    let carrier = if (ra - rb).abs() < 1e-14 * ra {
        Curve3::circle(c, axis, Size::fixture(ra), a * (1.0 / ra))
    } else {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, axis, a * (1.0 / ra)),
            Size::fixture(ra),
            Size::fixture(rb),
        ))
    };
    Some(EdgeRun {
        carrier,
        params: (from - t0, from - t0 + sweep),
        from: SpanEnd::Start,
    })
}

/// The wall of signed radius `r` (outward normal `+x` at the origin, its
/// axis at `-r`), its axis turned `psi` about the normal; a ball where
/// `None`.
#[derive(Clone, Copy, Debug)]
struct Wall {
    r: f64,
    axis: Option<f64>,
}

impl Wall {
    fn surface(self) -> Surface<f64> {
        let x = Vec3::unit_x();
        let at = Point3::origin() - x * self.r;
        let radius = geom::Radius::fixture(self.r.abs(), Tol::witness());
        match self.axis {
            Some(psi) => Surface::Cylinder {
                frame: geom::Frame::new(at, tang(psi), x),
                radius,
            },
            None => Surface::Sphere {
                frame: geom::Frame::new(at, Vec3::unit_z(), x),
                radius,
            },
        }
    }
    /// The normal at `q`, `+x` at the origin.
    fn normal(self, q: Point3<f64>) -> Vec3<f64> {
        let d = q - (Point3::origin() - Vec3::unit_x() * self.r);
        let d = self.axis.map_or(d, |psi| d - tang(psi) * d.dot(tang(psi)));
        d.normalize() * self.r.signum()
    }
    /// Its cut by the plane through the origin, the heading `th` and the
    /// normal leant by `phi` to the heading's left.
    fn cut(self, (th, phi): (f64, f64), sweep: f64, spline: bool, by: Vec3<f64>) -> Option<Edge> {
        let (n, d) = (Vec3::unit_x(), tang(th));
        let left = n.cross(d);
        let m = d.cross(n * phi.cos() + left * phi.sin());
        let o = Point3::origin();
        let Some(psi) = self.axis else {
            // A circle: the plane's foot of the centre.
            let c0 = o - n * self.r;
            let c = c0 + m * ((o - c0).dot(m));
            let u = o - c;
            if u.norm() < 0.05 * self.r.abs() {
                return None;
            }
            return conic(c + by, u, d * u.norm(), 0.0, sweep, spline);
        };
        let a = tang(psi);
        if m.dot(a).abs() < 0.08 {
            return None;
        }
        // The wall's points at the angle t: c0 + r(cos t n + sin t b) + z a.
        let b = a.cross(n);
        let k = |w: Vec3<f64>| w - a * (w.dot(m) / m.dot(a));
        let u = k(n * self.r);
        let mut v = k(b * self.r);
        if v.dot(d) < 0.0 {
            v = -v;
        }
        conic(o - u + by, u, v, 0.0, sweep, spline)
    }
}

/// The tangent direction at the angle `a`: `y` toward `z`.
fn tang(a: f64) -> Vec3<f64> {
    Vec3::new(0.0, a.cos(), a.sin())
}

fn at(e: &Edge, w: f64) -> Point3<f64> {
    e.carrier.eval(e.params.0 + (e.params.1 - e.params.0) * w)
}

/// The nearest point of `e` to `q` near the share `w`.
fn foot(e: &Edge, q: Point3<f64>, mut w: f64) -> f64 {
    let l = e.params.1 - e.params.0;
    for _ in 0..12 {
        let t = e.params.0 + l * w;
        let (d, h) = (e.carrier.eval(t) - q, e.carrier.deriv(t) * l);
        w = (w - d.dot(h) / h.dot(h)).clamp(0.0, 1.0);
    }
    w
}

#[derive(Debug, Clone, Copy)]
struct Truth {
    side: Option<bool>,
    most: f64,
}

/// What the samples say of `a` against `b` on `wall`, over the shorter.
fn truth(a: &Edge, b: &Edge, wall: Wall, band: Band) -> Truth {
    let past = band.escalate();
    let len = |e: &Edge| (e.carrier.deriv(e.params.0) * (e.params.1 - e.params.0)).norm();
    let (la, lb) = (len(a), len(b));
    let mut out = Truth {
        side: None,
        most: 0.0,
    };
    let n = 700;
    for k in 0..=n {
        let w = 1e-9_f64.powf(1.0 - f64::from(k) / f64::from(n));
        let q = at(a, w);
        let f = foot(b, q, (w * la / lb).min(1.0));
        if f >= 1.0 {
            break;
        }
        let t = b.params.0 + (b.params.1 - b.params.0) * f;
        let p = b.carrier.eval(t);
        let h = b.carrier.deriv(t).normalize();
        let off = (q - p).dot(wall.normal(p).cross(h));
        let d = (q - p).norm();
        out.most = out.most.max(d);
        if out.side.is_none() && off.abs() > past {
            out.side = Some(off > 0.0);
        }
    }
    out
}

fn band(zero: f64) -> Band {
    Band::new(zero, 10.0 * zero).unwrap()
}

fn search(mut run: fuzz::Rng, zero: f64, cases: usize) {
    let band = band(zero);
    let (mut sides, mut together) = (0, 0);
    for case in 0..cases {
        let wall = |run: &mut fuzz::Rng| Wall {
            r: run.log_uniform(0.01, 1.0) * [1.0, 1.0, -1.0][run.below(3)],
            axis: [Some(0.0), Some(0.0), Some(run.range(0.0, PI)), None][run.below(4)],
        };
        let first = wall(&mut run);
        let second = if run.below(3) == 0 {
            first
        } else {
            wall(&mut run)
        };
        let th = run.range(0.0, TAU);
        let lean = [
            0.0,
            run.log_uniform(1e-4, 1.4),
            run.log_uniform(0.01, 0.4),
            run.range(0.0, 1.45),
        ][run.below(4)]
            * [1.0, -1.0][run.below(2)];
        let (dth, dl) = match run.below(4) {
            0 => (0.0, 0.0),
            1 => (run.log_uniform(1e-9, 1.0), 0.0),
            2 => (0.0, run.log_uniform(1e-9, 0.5)),
            _ => (run.log_uniform(1e-7, 1.0), run.range(-0.5, 0.5)),
        };
        let sp = [run.below(3) == 0, run.below(3) == 0];
        let (sa, sb) = (run.log_uniform(1e-3, 2.4), run.log_uniform(1e-3, 2.4));
        let by = [0.0, run.range(-0.9, 0.9) * zero][run.below(2)];
        let shift = tang(run.range(0.0, TAU)) * by;
        let Some(a) = first.cut((th, lean), sa, sp[0], Vec3::unit_x() * 0.0) else {
            continue;
        };
        let Some(b) = second.cut((th + dth, lean + dl), sb, sp[1], shift) else {
            continue;
        };
        // One of the two is a straight edge now and then, along a ruling or
        // any other tangent of the walls.
        let straight = |e: Edge, turn: f64, by: Vec3<f64>| EdgeRun {
            carrier: Curve3::line(Point3::origin() + by, UnitVec3::squared(tang(th + turn))),
            params: (0.0, e.length()),
            from: SpanEnd::Start,
        };
        let (a, b) = match run.below(8) {
            0 => (straight(a, 0.0, Vec3::unit_x() * 0.0), b),
            1 => (a, straight(b, dth, shift)),
            _ => (a, b),
        };
        let surface = first.surface();
        let face = FaceAt {
            surface: &surface,
            normal: Vec3::unit_x(),
        };
        let said = edge_side(&a, &b, face, band);
        let name = || {
            format!(
                "{} case {case} at {zero:e}: {first:?} {second:?} th {th} lean {lean} \
                 dth {dth:e} dl {dl:e} {sp:?} sweeps {sa} {sb} by {by:e}",
                fuzz::replay()
            )
        };
        match &said {
            Ok(EdgeSide::Clear(clear)) => {
                sides += 1;
                let left = clear.side() == NonzeroSign::Positive;
                let stands = truth(&a, &b, first, band);
                assert_ne!(stands.side, Some(!left), "{}: {stands:?}", name());
            }
            Ok(EdgeSide::Together(_)) => {
                together += 1;
                let stands = truth(&a, &b, first, band);
                assert!(
                    stands.most <= 1.5 * zero + by.abs(),
                    "{}: {stands:?}",
                    name()
                );
            }
            Ok(EdgeSide::Level(_)) => {
                let stands = truth(&a, &b, first, band);
                assert_eq!(stands.side, None, "{}: {stands:?}", name());
            }
            Ok(EdgeSide::Over(_) | EdgeSide::Apart) | Err(_) => {}
        }
    }
    // Enough pairs are read that the search is one of answers.
    assert!(8 * sides > cases, "{sides} sides of {cases}");
    assert!(together > 0, "no pair together of {cases}");
}

#[test]
fn cuts_of_two_walls_that_touch_at_a_nanometre() {
    search(fuzz::start("cuts_nm"), 1e-9, fuzz::scaled(300));
}
#[test]
fn cuts_of_two_walls_that_touch_at_a_micron() {
    search(fuzz::start("cuts_um"), 1e-6, fuzz::scaled(300));
}
#[test]
fn cuts_of_two_walls_that_touch_at_a_picometre() {
    search(fuzz::start("cuts_pm"), 1e-12, fuzz::scaled(300));
}

/// The rim of the wall of signed radius `r` cut by `z = gx·x + gy·y`, one
/// way round from the origin or the other.
fn rim(r: f64, (gx, gy): (f64, f64), back: bool, sweep: f64) -> Edge {
    let d = if back {
        -tang(gy.atan())
    } else {
        tang(gy.atan())
    };
    let m = Vec3::new(-gx, -gy, 1.0);
    let left = Vec3::unit_x().cross(d);
    let phi = (-m.dot(Vec3::unit_x())).atan2(m.dot(left));
    let wall = Wall {
        r,
        axis: Some(0.5 * PI),
    };
    wall.cut(
        (gy.atan() + if back { PI } else { 0.0 }, phi),
        sweep,
        false,
        Vec3::unit_x() * 0.0,
    )
    .unwrap()
}

/// **A corner between a shaft's rim and its ruling answers for the rim of a
/// shaft that touches it** by where that rim runs: 0.2059 m within 0.7957 m,
/// cut at slopes 0.25 and 0.2604, both rising by 0.5 across.
#[test]
fn a_corner_at_a_touching_shafts_rim() {
    let zero = Tol::witness().eps();
    let (r1, r2, g1, g2) = (
        0.2058891604233344,
        0.7957092230804522,
        (0.25, 0.5),
        (0.2603692908332507, 0.5),
    );
    for back in [false, true] {
        for swap in [false, true] {
            let ((r1, g1), (r2, g2)) = if swap {
                ((r2, g2), (r1, g1))
            } else {
                ((r1, g1), (r2, g2))
            };
            let (own, other) = (rim(r1, g1, back, PI), rim(r2, g2, back, PI));
            let wall = Wall {
                r: r1,
                axis: Some(0.5 * PI),
            };
            let down = EdgeRun {
                carrier: Curve3::line(Point3::origin(), UnitVec3::squared(-Vec3::unit_z())),
                params: (0.0, 1.0),
                from: SpanEnd::Start,
            };
            // The material is under the rim: counterclockwise about +x, from
            // the ruling to a rim along +y, or from one along −y to it.
            let bounds = if back { [&own, &down] } else { [&down, &own] };
            let s = wall.surface();
            let face = FaceAt {
                surface: &s,
                normal: Vec3::unit_x(),
            };
            let said = corner_holds(&other, bounds, face, band(zero));
            let side = truth(&other, &own, wall, band(zero)).side;
            // Left of a rim along +y is up, out of the corner.
            let want = if side.unwrap() == back {
                Holds::In
            } else {
                Holds::Out
            };
            assert_eq!(said, Ok(want), "{zero:e} back {back} swap {swap}");
        }
    }
}

/// Reads `a` against `b` both ways round on `wall`, and holds each answer to
/// the samples.
fn read_both_ways(a: &Edge, b: &Edge, wall: Wall, band: Band) -> [EdgeSide<f64>; 2] {
    let surface = wall.surface();
    let face = FaceAt {
        surface: &surface,
        normal: Vec3::unit_x(),
    };
    [(a, b), (b, a)].map(|(a, b)| {
        let said = edge_side(a, b, face, band).unwrap();
        let stands = truth(a, b, wall, band);
        match &said {
            EdgeSide::Clear(clear) => {
                let left = clear.side() == NonzeroSign::Positive;
                assert_eq!(stands.side, Some(left), "{stands:?}");
            }
            EdgeSide::Together(_) => assert!(stands.most <= band.zero(), "{stands:?}"),
            EdgeSide::Level(_) => assert_eq!(stands.side, None, "{stands:?}"),
            EdgeSide::Over(_) | EdgeSide::Apart => {}
        }
        said
    })
}

/// **A straight edge that leaves the ball is read along it.** It leaves the
/// point to the one side of a leaning cut, too little for the cut's own plane
/// to tell from the ball bending away under it, and the cut bends over to
/// that side of it first.
#[test]
fn a_tangent_line_beside_a_leaning_cut_is_on_the_side_the_cut_bends_from() {
    let zero = Tol::witness().eps();
    let ball = Wall { r: 0.5, axis: None };
    for (lean, turn) in [(0.5, 1.0), (0.5, -1.0), (-0.5, 1.0), (-0.5, -1.0)] {
        let cut = ball
            .cut((0.3, lean), 1.0, false, Vec3::unit_x() * 0.0)
            .unwrap();
        let heading = tang(0.3 + turn * 0.3 * zero.sqrt());
        let line = EdgeRun {
            carrier: Curve3::line(Point3::origin(), UnitVec3::squared(heading)),
            params: (0.0, 0.1),
            from: SpanEnd::Start,
        };
        for said in read_both_ways(&line, &cut, ball, band(zero)) {
            assert!(
                matches!(said, EdgeSide::Clear(_)),
                "{lean} {turn}: {said:?}"
            );
        }
    }
}

/// **Two cuts of one shaft a few hundred zeros apart in lean have a side**: on one face it shows off a wall however slowly they part.
#[test]
fn two_cuts_of_one_shaft_that_part_slowly_have_a_side() {
    let zero = Tol::witness().eps();
    let shaft = Wall {
        r: 0.5,
        axis: Some(0.5 * PI),
    };
    let cut = |lean: f64| {
        shaft
            .cut((0.3, lean), 1.0, false, Vec3::unit_x() * 0.0)
            .unwrap()
    };
    for turn in [300.0 * zero, -300.0 * zero] {
        for said in read_both_ways(&cut(0.8), &cut(0.8 + turn), shaft, band(zero)) {
            assert!(matches!(said, EdgeSide::Clear(_)), "{turn:e}: {said:?}");
        }
    }
}

/// **Two cuts within the zero of each other along the whole of the shorter
/// are together**, a circle and an ellipse on two shafts of nearly one radius.
#[test]
fn two_cuts_of_two_shafts_of_nearly_one_radius_run_together() {
    let zero = Tol::witness().eps();
    let shaft = |r| Wall {
        r,
        axis: Some(0.5 * PI),
    };
    let cut = |r: f64, by: f64, sweep: f64| {
        shaft(r)
            .cut((by, by), sweep, false, Vec3::unit_x() * 0.0)
            .unwrap()
    };
    let a = cut(0.5, 0.0, 0.05);
    let b = cut(0.5 + 10.0 * zero, 3.0 * zero, 0.08);
    for said in read_both_ways(&a, &b, shaft(0.5), band(zero)) {
        assert!(matches!(said, EdgeSide::Together(_)), "{said:?}");
    }
}

/// **On a plane an edge is over another as far as the two run, and on a wall
/// where they first stand clear**: one leans out from over the other, within
/// the zero beside it where they first stand clear, and past it farther on.
#[test]
fn an_edge_is_over_another_on_a_plane_as_far_as_the_two_run() {
    let zero = Tol::witness().eps();
    let shaft = |r| Wall {
        r,
        axis: Some(0.5 * PI),
    };
    let cut = |r: f64, lean: f64, sweep: f64| {
        shaft(r)
            .cut((0.0, lean), sweep, false, Vec3::unit_x() * 0.0)
            .unwrap()
    };
    let held = cut(0.1, 0.0, 1.5);
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), tang(0.0)),
    };
    // The far end is 0.0098 m off the plane.
    for (lean, whole) in [(60.0, true), (-60.0, true), (150.0, false), (-150.0, false)] {
        let leans = cut(1.0, lean * zero, 0.14);
        for (surface, over) in [(&plane, whole), (&shaft(0.1).surface(), true)] {
            let face = FaceAt {
                surface,
                normal: Vec3::unit_x(),
            };
            for (a, b) in [(&held, &leans), (&leans, &held)] {
                let said = edge_side(a, b, face, band(zero));
                let is = matches!(said, Ok(EdgeSide::Over(_)));
                assert_eq!(is, over, "{lean} on {surface:?}: {said:?}");
            }
        }
    }
}
