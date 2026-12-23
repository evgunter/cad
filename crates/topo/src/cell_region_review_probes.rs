//! Reviewer probes of PR 9890 (the derived trim bound). Printing probes:
//! run with `--nocapture`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use geom_core::scalar_map::Reads;
use geom_core::{Band, Bounds as _, Interval, Point3, Size, Tol, Vec3};

use super::{BoundaryStop, CellRegion, StopError, cell_region, lift_boundary};
use crate::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}
fn iv(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}
fn lift_c(c: &geom::Curve3<f64>) -> geom::Curve3<Interval> {
    Reads::read_brackets(c)
}
fn lift_s(s: &geom::Surface<f64>) -> geom::Surface<Interval> {
    Reads::read_brackets(s)
}
fn plane(o: [f64; 3], n: [f64; 3], u: [f64; 3]) -> geom::Surface<f64> {
    geom::Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(o[0], o[1], o[2]),
            Vec3::new(n[0], n[1], n[2]),
            Vec3::new(u[0], u[1], u[2]),
        ),
    }
}
fn cyl(r: f64, t: Tol) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, t),
    }
}
fn line(o: [f64; 3], d: [f64; 3]) -> geom::Curve3<f64> {
    geom::Curve3::line(
        Point3::new(o[0], o[1], o[2]),
        geom_core::UnitVec3::squared(Vec3::new(d[0], d[1], d[2])),
    )
}
fn circle(c: [f64; 3], n: [f64; 3], r: f64, u: [f64; 3]) -> geom::Curve3<f64> {
    geom::Curve3::circle(
        Point3::new(c[0], c[1], c[2]),
        Vec3::new(n[0], n[1], n[2]),
        Size::fixture(r),
        Vec3::new(u[0], u[1], u[2]),
    )
}
fn derived(c: &geom::Curve3<f64>, (t0, t1): (f64, f64), s: &geom::Surface<f64>) -> Option<f64> {
    StopError::derived(&lift_c(c), (iv(t0), iv(t1)), &lift_s(s), band())
}

/// Claim 1: what `Within` bounds, by carrier and surface.
#[test]
fn p1_reader_level_bounds() {
    let eps = band().zero();
    let tau = core::f64::consts::TAU;
    println!("--- line x plane z=0, line at height h (in eps)");
    for h in [0.0, 0.3, 0.99, 0.999999, 1.000001, 1.01, 1.5, 9.0, 11.0] {
        let l = line([0.0, 0.0, h * eps], [1.0, 0.0, 0.0]);
        let s = plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        println!("h={h}: {:?}", derived(&l, (0.0, 1.0), &s));
    }
    println!("--- line x plane, tilted: ends at (a, b) eps");
    for (a, b) in [(0.9, -0.9), (0.0, 1.5), (0.99, 0.99), (-0.5, 1.01), (0.0, 0.999)] {
        let l = line([0.0, 0.0, a * eps], [1.0, 0.0, (b - a) * eps]);
        let s = plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        println!("ends=({a},{b}): {:?}", derived(&l, (0.0, 1.0), &s));
    }
    println!("--- line x plane, reversed and far params");
    {
        let l = line([0.0, 0.0, 0.0], [1.0, 0.0, 0.5 * eps]);
        let s = plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        println!("(1,0) reversed: {:?}", derived(&l, (1.0, 0.0), &s));
        println!("(0,1.9): {:?}", derived(&l, (0.0, 1.9), &s));
        println!("(0,2.1) [far end 1.05eps]: {:?}", derived(&l, (0.0, 2.1), &s));
        println!("(2.1,0) reversed far: {:?}", derived(&l, (2.1, 0.0), &s));
        println!("(-2.1,0): {:?}", derived(&l, (-2.1, 0.0), &s));
    }
    println!("--- circle r=1 x plane: offset c0, swing a (eps); max height c0+a");
    for (c0, a) in [(0.9, 0.0), (0.6, 0.6), (0.5, 0.49), (0.0, 0.99), (0.0, 1.01), (0.7, 0.7), (1.01, 0.0)] {
        let c = circle([0.0, 0.0, c0 * eps], [a * eps, 0.0, 1.0], 1.0, [1.0, 0.0, 0.0]);
        let s = plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        println!("c0={c0} a={a}: {:?}", derived(&c, (0.0, tau), &s));
    }
    println!("--- circle coaxial inside a cylinder of radius r, d = r - rho (eps)");
    for (r, d) in [
        (1.0, 0.9), (1.0, 1.0000001), (1.0, 1.01),
        (1e-6, 1.0003), (1e-6, 1.0006), (1e-6, 0.999),
        (1e-7, 1.004), (1e-7, 1.006),
        (1e-8, 1.05), (1e-8, 1.06),
        (3e-9, 1.25), (3e-9, 1.3), (3e-9, 2.0),
    ] {
        let Ok(s) = std::panic::catch_unwind(|| cyl(r, tol())) else {
            println!("r={r:e}: no such radius at this tolerance");
            continue;
        };
        let rho = r - d * eps;
        let c = circle([0.0; 3], [0.0, 0.0, 1.0], rho, [1.0, 0.0, 0.0]);
        let f = (rho * rho - r * r) / (2.0 * r) / eps;
        println!("r={r:e} d={d}eps F={f:.6}eps: {:?}", derived(&c, (0.0, tau), &s));
    }
    println!("--- circle coaxial OUTSIDE a cylinder r=1e-7, d = rho - r");
    for d in [0.99, 0.996, 1.0, 1.01] {
        let s = cyl(1e-7, tol());
        let c = circle([0.0; 3], [0.0, 0.0, 1.0], 1e-7 + d * eps, [1.0, 0.0, 0.0]);
        println!("d={d}: {:?}", derived(&c, (0.0, tau), &s));
    }
    println!("--- line (ruling) x cylinder r=1, offset d inside/outside");
    for d in [-0.9, -1.01, 0.9, 1.01, 0.0] {
        let s = cyl(1.0, tol());
        let l = line([1.0 + d * eps, 0.0, 0.0], [0.0, 0.0, 1.0]);
        println!("d={d}: {:?}", derived(&l, (0.0, 1.0), &s));
    }
    println!("--- ellipse (tilted-plane section) x cylinder r=1, and its plane; shifted");
    for shift in [0.0, 0.5, 1.5] {
        let s = cyl(1.0, tol());
        let k = 2.0_f64.sqrt();
        let e = geom::Curve3::ellipse(
            Point3::new(shift * eps, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 1.0),
            Size::fixture(k),
            Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 1.0),
        )
        .unwrap();
        let p = plane([0.0, 0.0, shift * eps * 0.0], [-1.0, 0.0, 1.0], [1.0, 0.0, 1.0]);
        let t = std::time::Instant::now();
        let a = derived(&e, (0.0, tau), &s);
        let ta = t.elapsed();
        let t = std::time::Instant::now();
        let b = derived(&e, (0.3, 2.0), &s);
        let tb = t.elapsed();
        let t = std::time::Instant::now();
        let c = derived(&e, (0.0, tau), &p);
        let tc = t.elapsed();
        println!("shift={shift}: cyl whole {a:?} {ta:?}; cyl arc {b:?} {tb:?}; plane {c:?} {tc:?}");
    }
    println!("--- wide brackets: line x plane, the line's origin z a bracket of width w eps");
    for w in [0.1, 0.9, 1.1, 3.0] {
        let mut l = lift_c(&line([0.0; 3], [1.0, 0.0, 0.0]));
        if let geom::Curve3::Line(ref mut ln) = l {
            ln.origin.z = Interval::from_bounds(0.0, w * eps);
        }
        let s = lift_s(&plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]));
        println!(
            "w={w}: {:?}",
            StopError::derived(&l, (iv(0.0), iv(1.0)), &s, band())
        );
    }
    println!("--- wide params: line tilted 0.5eps per unit, t1 in [1, 3]");
    {
        let l = lift_c(&line([0.0; 3], [1.0, 0.0, 0.5 * eps]));
        let s = lift_s(&plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]));
        let p = (iv(0.0), Interval::from_bounds(1.0, 3.0));
        println!("{:?}", StopError::derived(&l, p, &s, band()));
        let p = (iv(0.0), Interval::from_bounds(1.0, 1.9));
        println!("t1 in [1,1.9]: {:?}", StopError::derived(&l, p, &s, band()));
        let p = (iv(0.0), Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY));
        println!("t1 entire: {:?}", StopError::derived(&l, p, &s, band()));
        let p = (iv(0.0), Interval::from_bounds(f64::NAN, f64::NAN));
        println!("t1 nan: {:?}", StopError::derived(&l, p, &s, band()));
    }
    println!("--- cone: a circle on each nappe of a cone (apex origin, axis z, 45 deg)");
    for z in [1.0, -1.0] {
        let s = geom::Surface::Cone {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4),
        };
        let c = circle([0.0, 0.0, z], [0.0, 0.0, 1.0], 1.0, [1.0, 0.0, 0.0]);
        println!("z={z}: {:?}", derived(&c, (0.0, tau), &s));
    }
    println!("--- sphere r: a small circle inside, d = r - |p|");
    for (r, d) in [(1.0, 0.9), (1e-7, 1.004), (1e-7, 1.006)] {
        let s = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, tol()),
        };
        let c = circle([0.0; 3], [0.0, 0.0, 1.0], r - d * eps, [1.0, 0.0, 0.0]);
        println!("r={r:e} d={d}: {:?}", derived(&c, (0.0, tau), &s));
    }
}

fn stops_of(body: &Body<f64>, face: FaceKey) -> Vec<BoundaryStop> {
    lift_boundary(body, face, band())
}

/// The greatest distance, from above, of an arc stop's ends from a plane.
fn ends_off_plane(stop: &BoundaryStop, s: &geom::Surface<Interval>) -> Option<f64> {
    let (BoundaryStop::Arc(arc, _), geom::Surface::Plane { frame }) = (stop, s) else {
        return None;
    };
    let n = frame.axis_unit().get();
    let d = |t: Interval| {
        let x = (arc.0.eval(t) - frame.origin()).dot(n);
        x.hi().max(-x.lo())
    };
    Some(d(arc.1.0).max(d(arc.1.1)))
}

/// Claims 2, 3, 7: on a moved cube, every certified stop bounds what it
/// says, at moves whose rounding is under, near and over eps.
#[test]
fn p3_moved_cube_soundness_sweep() {
    let eps = band().zero();
    let mut still = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
    crate::test_support_fixtures::describe_as_intersections(&mut still, tol());
    let faces: Vec<FaceKey> = still.faces().map(|(k, _)| k).collect();
    let mut unsound = Vec::new();
    for angle in [0.0, 0.9, 1e-9, 3e-9] {
        for out in [0.0, 1.0, 1e3, 1e5, 1e6, 3e6, 1e7, 3e7, 1e8] {
            let motion = geom_core::RigidMotion::rotation_about_normalized_axis(
                Point3::origin(),
                Vec3::new(2.0, 3.0, 6.0).normalize(),
                angle,
            )
            .and_then(|m| m.translated(Vec3::new(out, -0.7 * out, 0.3 * out)))
            .unwrap();
            let Ok(moved) = crate::transform_rigid(&still, &motion) else {
                println!("angle {angle} out {out}: transform refused");
                continue;
            };
            let (mut cert, mut bandn, mut worst_true, mut worst_err) = (0, 0, 0.0_f64, 0.0_f64);
            for &f in &faces {
                let s = lift_s(moved.face(f).unwrap().surface().unwrap());
                for stop in stops_of(&moved, f) {
                    let (e, truth) = match &stop {
                        BoundaryStop::Arc(_, e) => (*e, ends_off_plane(&stop, &s)),
                        BoundaryStop::Vertex(p, e) => {
                            let geom::Surface::Plane { frame } = &s else { panic!() };
                            let x = (*p - frame.origin()).dot(frame.axis_unit().get());
                            (*e, Some(x.hi().max(-x.lo())))
                        }
                        BoundaryStop::Unreadable => panic!(),
                    };
                    match e {
                        StopError::Band => bandn += 1,
                        StopError::Certified(m) => {
                            cert += 1;
                            let t = truth.unwrap();
                            worst_true = worst_true.max(t);
                            worst_err = worst_err.max(m);
                            // the interval upper end can overshoot the truth by its own
                            // rounding: flag only where even the midpoint passes.
                            if t > m * 1.5 {
                                unsound.push(format!("angle {angle} out {out}: m={m:e} true<={t:e}"));
                            }
                        }
                    }
                }
            }
            println!(
                "angle {angle} out {out:e}: certified {cert} band {bandn} worst err {:.3}eps worst upper-true {:.3}eps",
                worst_err / eps,
                worst_true / eps
            );
        }
    }
    assert!(unsound.is_empty(), "{unsound:#?}");
}

/// Claim 6 and 7: a face re-charted under its edges, lifted and tilted.
#[test]
fn p4_recharted_faces() {
    let eps = band().zero();
    let build = |lift: f64, tilt: f64| {
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
        crate::test_support_fixtures::describe_as_intersections(&mut body, tol());
        let face = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| match body.face(k).unwrap().surface().unwrap() {
                geom::Surface::Plane { frame } => {
                    frame.axis_unit().get().z.abs() > 0.9 && (frame.origin().z - 1.0).abs() < 1e-12
                }
                _ => false,
            })
            .unwrap();
        let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
            unreachable!()
        };
        let s = frame.axis().z.signum();
        // tilt about the x axis through y = 0: z rises `tilt` per unit y.
        let lifted = geom::Frame::new(
            Point3::new(frame.origin().x, 0.0, 1.0 + lift * eps),
            Vec3::new(0.0, -tilt * eps * s, s),
            Vec3::new(1.0, 0.0, 0.0),
        );
        body.set_face_surface_unvouched_for_tests(
            face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Plane { frame: lifted },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("re-charted");
        (body, face)
    };
    for (lift, tilt) in [(0.3, 0.0), (0.9, 0.0), (0.999, 0.0), (1.001, 0.0), (0.0, 0.9), (0.0, 1.5), (0.5, 0.8), (-0.9, 1.8)] {
        let (body, face) = build(lift, tilt);
        let stops = stops_of(&body, face);
        let errs: Vec<String> = stops
            .iter()
            .map(|s| match s {
                BoundaryStop::Arc(a, e) => {
                    let p = a.0.eval(a.1.0);
                    let q = a.0.eval(a.1.1);
                    format!(
                        "A[({:.1},{:.1})-({:.1},{:.1})]{}",
                        p.x.hi(), p.y.hi(), q.x.hi(), q.y.hi(),
                        match e { StopError::Band => "B".into(), StopError::Certified(m) => format!("{:.3}", m / eps) }
                    )
                }
                BoundaryStop::Vertex(_, e) => format!(
                    "V{}",
                    match e { StopError::Band => "B".into(), StopError::Certified(m) => format!("{:.3}", m / eps) }
                ),
                BoundaryStop::Unreadable => "U".into(),
            })
            .collect();
        println!("lift {lift} tilt {tilt}: {}", errs.join(" "));
        let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
            unreachable!()
        };
        let mut row = String::new();
        for y in [-3.0, -1.5, -0.5, -0.1, 0.0, 0.1, 0.5, 1.5, 3.0] {
            // the point of the re-charted plane over (0.5, y eps)
            let p = Point3::new(0.5, y * eps, 1.0 + lift * eps + tilt * eps * (y * eps)) - frame.origin();
            let (u, v) = (p.dot(frame.u_ref()), p.dot(frame.v_ref()));
            let h = 5e-14;
            let r = cell_region(&body, face, (u - h, u + h), (v - h, v + h), band());
            row += &format!(
                " y={y}:{}",
                match r { CellRegion::Inside => "In", CellRegion::Outside => "Out", CellRegion::Undecided => "?" }
            );
        }
        println!("   front edge cells:{row}");
    }
}

/// Claims 3, 8, 10: a drum (closed circle edges, a cylinder wall), still
/// and moved: read against derived, and the cost of a lift.
#[test]
fn p5_drum_read_against_derived() {
    let eps = band().zero();
    let still: Body<f64> = crate::test_support_fixtures::seamless_drum(1.0, 1.0, tol());
    let show = |what: &str, body: &Body<f64>| {
        for (f, _) in body.faces() {
            let kind = body.face(f).unwrap().surface().unwrap().kind();
            let t = std::time::Instant::now();
            let stops = stops_of(body, f);
            let dt = t.elapsed();
            let errs: Vec<String> = stops
                .iter()
                .map(|s| match s {
                    BoundaryStop::Arc(_, StopError::Certified(m)) => format!("A{:.4}", m / eps),
                    BoundaryStop::Vertex(_, StopError::Certified(m)) => format!("V{:.4}", m / eps),
                    BoundaryStop::Arc(_, StopError::Band) => "A-band".into(),
                    BoundaryStop::Vertex(_, StopError::Band) => "V-band".into(),
                    BoundaryStop::Unreadable => "U".into(),
                })
                .collect();
            println!("{what} {kind:?}: {} ({dt:?})", errs.join(" "));
        }
        // every edge against every face it bounds, derived whatever the gate says
        for (e, _) in body.edges() {
            let curve = body.edge(e).and_then(|e| e.certified()).unwrap().clone();
            for (f, _) in body.faces() {
                let s = body.face(f).unwrap().surface().unwrap();
                let (t0, t1) = curve.params();
                let d = derived(curve.carrier(), (t0, t1), s);
                println!("   {what} edge {e:?} x {:?}: derived {d:?}", s.kind());
            }
        }
    };
    show("still", &still);
    for out in [0.0, 1e2, 1e5, 1e7] {
        let motion = geom_core::RigidMotion::rotation_about_normalized_axis(
            Point3::origin(),
            Vec3::new(2.0, 3.0, 6.0).normalize(),
            0.9,
        )
        .and_then(|m| m.translated(Vec3::new(out, -out, out)))
        .unwrap();
        let moved = crate::transform_rigid(&still, &motion).unwrap();
        show(&format!("moved {out:e}"), &moved);
    }
}

/// Claim 10: what one reading costs, by outcome.
#[test]
fn p6_cost_by_outcome() {
    let eps = band().zero();
    let tau = core::f64::consts::TAU;
    let time = |what: &str, c: &geom::Curve3<f64>, p: (f64, f64), s: &geom::Surface<f64>| {
        let (c, s) = (lift_c(c), lift_s(s));
        let n = 20;
        let t = std::time::Instant::now();
        let mut got = None;
        for _ in 0..n {
            got = StopError::derived(&c, (iv(p.0), iv(p.1)), &s, band());
        }
        println!("{what}: {got:?} {:?} each", t.elapsed() / n);
    };
    let pl = plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    for h in [0.0, 1.5, 30.0] {
        time(&format!("line x plane h={h}"), &line([0.0, 0.0, h * eps], [1.0, 0.0, 0.0]), (0.0, 1.0), &pl);
        time(&format!("circle x plane h={h}"), &circle([0.0, 0.0, h * eps], [0.0, 0.0, 1.0], 1.0, [1.0, 0.0, 0.0]), (0.0, tau), &pl);
        time(&format!("circle x cyl d={h}"), &circle([0.0; 3], [0.0, 0.0, 1.0], 1.0 + h * eps, [1.0, 0.0, 0.0]), (0.0, tau), &cyl(1.0, tol()));
        time(&format!("circle x cyl off-axis {h}"), &circle([h * eps, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0, [1.0, 0.0, 0.0]), (0.0, tau), &cyl(1.0, tol()));
        let e = geom::Curve3::ellipse(
            Point3::new(h * eps, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 1.0),
            Size::fixture(2.0_f64.sqrt()),
            Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 1.0),
        )
        .unwrap();
        time(&format!("ellipse x cyl shift={h}"), &e, (0.0, tau), &cyl(1.0, tol()));
        time(&format!("ellipse x cyl arc shift={h}"), &e, (0.3, 2.0), &cyl(1.0, tol()));
        time(&format!("ellipse x plane shift={h}"), &e, (0.0, tau), &plane([0.0; 3], [-1.0, 0.0, 1.0], [1.0, 0.0, 1.0]));
    }
}

/// Claims 1 and 2 end to end: a small drum whose wall is re-charted on a
/// cylinder `d` wider, so its rims stand `d` inside the wall's carrier.
#[test]
fn p7_small_cylinder_inside_bound() {
    let eps = band().zero();
    for (r, d) in [(1e-7, 0.9), (1e-7, 1.004), (1e-7, 1.006), (1e-8, 1.05), (1e-6, 1.0003), (1e-6, 0.5)] {
        let built = std::panic::catch_unwind(|| {
            crate::test_support_fixtures::seamless_drum::<f64>(r, 1.0, tol())
        });
        let Ok(mut body) = built else {
            println!("r={r:e}: the drum does not build");
            continue;
        };
        let wall = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| matches!(body.face(k).unwrap().surface().unwrap(), geom::Surface::Cylinder { .. }))
            .unwrap();
        let geom::Surface::Cylinder { frame, .. } = *body.face(wall).unwrap().surface().unwrap() else {
            unreachable!()
        };
        let wide = geom::Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(r + d * eps, tol()),
        };
        if body
            .set_face_surface_unvouched_for_tests(
                wall,
                crate::construction::FaceSurface::New {
                    surface: wide,
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .is_err()
        {
            println!("r={r:e} d={d}: re-chart refused");
            continue;
        }
        let stops = stops_of(&body, wall);
        let errs: Vec<String> = stops
            .iter()
            .map(|s| match s {
                BoundaryStop::Arc(_, e) | BoundaryStop::Vertex(_, e) => format!("{e:?}"),
                BoundaryStop::Unreadable => "U".into(),
            })
            .collect();
        println!("r={r:e} d={d}eps: stops {}", errs.join(" "));
        // cells of the wall's chart at the rims v = 0 and v = 1 (straddling the
        // rim's foot), just in, just out, and well in.
        let mut row = String::new();
        for (what, v) in [
            ("on rim0", 0.0),
            ("0.01eps in", 0.01 * eps),
            ("0.01eps out", -0.01 * eps),
            ("0.5eps in", 0.5 * eps),
            ("3eps in", 3.0 * eps),
            ("3eps out", -3.0 * eps),
            ("on rim1", 1.0),
        ] {
            let h = 1e-15;
            let u = 2.0;
            let got = std::panic::catch_unwind(|| {
                cell_region(&body, wall, (u - 1e-6, u + 1e-6), (v - h, v + h), band())
            });
            row += &format!(" [{what}: {}]", match got { Ok(r) => format!("{r:?}"), Err(_) => "PANIC".into() });
        }
        println!("   {row}");
    }
}

/// Claim 10: a hundred distinct ellipses against one cylinder, cold.
#[test]
fn p8_many_ellipses() {
    let eps = band().zero();
    let tau = core::f64::consts::TAU;
    for shift in [0.0, 1.5, 30.0] {
        let s = lift_s(&cyl(1.0, tol()));
        let t = std::time::Instant::now();
        let mut within = 0;
        for i in 0..100 {
            let k = 0.3 + 0.01 * f64::from(i);
            let e = geom::Curve3::ellipse(
                Point3::new(shift * eps, 0.0, f64::from(i)),
                Vec3::new(-k, 0.0, 1.0),
                Size::fixture((1.0 + k * k).sqrt()),
                Size::fixture(1.0),
                Vec3::new(1.0, 0.0, k),
            )
            .unwrap();
            if StopError::derived(&lift_c(&e), (iv(0.0), iv(tau)), &s, band()).is_some() {
                within += 1;
            }
        }
        println!("shift {shift}eps: {within}/100 within, {:?} in all", t.elapsed());
    }
}
