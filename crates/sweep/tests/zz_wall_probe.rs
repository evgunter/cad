//! Reviewer probes for PR 10001 (`boxes/wall-support`), kept as written:
//! probe quality, not suite quality.
//!
//! - `probe_*`: every sampled point of a curved face of a CSG result is
//!   under some curved face's aimed support (`topo::face_cover_toward`),
//!   along its own normal (so each sample is its own crest) and along a
//!   fixed set of directions. Goes red where the aimed cover is too small.
//! - `poke_*`: a body whose crest along a direction is a point of a curved
//!   face, turned and placed with that crest 1 mm past the box (refused as
//!   past it) and 1 mm short (admitted).
//! - `probe_interval`: the aimed cover's upper end at `Interval` against
//!   the carrier's closed-form extreme.
//!
//! `probe_ring` is slow (minutes per spiric cut); the others take seconds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished};

#[derive(Clone, Copy, Debug)]
struct Carrier {
    major: f64,
    minor: f64,
    half: f64, // |y| limit for sheets; inf for ring
}

impl Carrier {
    fn body(self, tol: Tol) -> topo::Body<f64> {
        let Carrier { major, minor, half } = self;
        let profile = if half.is_infinite() {
            vec![
                (Point2::new(major - minor, 0.0), 1.0),
                (Point2::new(major + minor, 0.0), 1.0),
            ]
        } else {
            // sagitta s with r = (h^2+s^2)/2s, centre x = s - r = major
            let s = major + minor;
            vec![(Point2::new(0.0, -half), s / half), (Point2::new(0.0, half), 0.0)]
        };
        sweep::test_support::try_revolved_about_y_at::<f64>(profile, Revolution::Full, tol)
            .expect("revolves")
    }
    /// Points and normals.
    fn samples(self, n: usize) -> Vec<(Point3<f64>, Vec3<f64>)> {
        let mut out = Vec::new();
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        while out.len() < n {
            let u = rnd() * core::f64::consts::TAU;
            let v = (rnd() * 2.0 - 1.0) * core::f64::consts::PI;
            let rho = self.major + self.minor * v.cos();
            let y = self.minor * v.sin();
            if rho < 0.0 || y.abs() > self.half {
                continue;
            }
            // revolve about y
            let p = Point3::new(rho * u.cos(), y, rho * u.sin());
            let nrm = Vec3::new(v.cos() * u.cos(), v.sin(), v.cos() * u.sin());
            out.push((p, nrm));
        }
        out
    }
}

fn in_brick(q: Point3<f64>, b: [(f64, f64); 3], margin: f64) -> Option<bool> {
    let c = [q.x, q.y, q.z];
    let inside = (0..3).all(|i| c[i] > b[i].0 + margin && c[i] < b[i].1 - margin);
    let outside = (0..3).any(|i| c[i] < b[i].0 - margin || c[i] > b[i].1 + margin);
    if inside {
        Some(true)
    } else if outside {
        Some(false)
    } else {
        None
    }
}

fn run(name: &str, carrier: Carrier, b: [(f64, f64); 3], tilt: (Vec3<f64>, f64), op: u8, pose: (Vec3<f64>, f64, Vec3<f64>)) -> (usize, usize) {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let a = finished("carrier", carrier.body(tol), tol);
    let tilt_aff = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), tilt.0, tilt.1);
    let untilt = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), tilt.0, -tilt.1);
    let bk = brick::<f64>(b[0], b[1], b[2], tol);
    let bk = topo::transform_rigid(&bk, &geom_core::test_support::rigid(&tilt_aff, tol)).unwrap();
    let bk = finished("brick", bk, tol);
    let res = match op {
        0 => topo::intersect(&a, &bk, tol),
        1 => topo::subtract(&a, &bk, tol),
        3 => topo::subtract(&bk, &a, tol),
        _ => topo::union(&a, &bk, tol),
    };
    let res = match res {
        Ok(r) => r,
        Err(e) => {
            let s = format!("{e:?}");
            println!("PROBE {name}: boolean refused: {}", &s[..s.len().min(160)]);
            return (0, 0);
        }
    };
    let Some(bb) = res.body() else {
        println!("PROBE {name}: empty");
        return (0, 0);
    };
    let body = bb.body.clone().into_body();
    let pose_aff = Affine3::translation(pose.2)
        * Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), pose.0, pose.1);
    let body = topo::transform_rigid(&body, &geom_core::test_support::rigid(&pose_aff, tol)).unwrap();
    let curved: Vec<_> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(
                topo::readback::face_carrier_kind(&body, f).unwrap(),
                geom::SurfaceKind::Sphere | geom::SurfaceKind::Torus | geom::SurfaceKind::Spindle
            )
        })
        .collect();
    // samples on the result's boundary
    let want_in = op == 0 || op == 3;
    let pts: Vec<(Point3<f64>, Vec3<f64>)> = carrier
        .samples(260)
        .into_iter()
        .filter(|&(p, _)| in_brick(untilt.transform_point(p), b, 1e-4) == Some(want_in))
        .map(|(p, n)| (pose_aff.transform_point(p), pose_aff.transform_vec(n)))
        .collect();
    let axis = pose_aff.transform_vec(Vec3::new(0.0, 1.0, 0.0));
    let side = pose_aff.transform_vec(Vec3::new(1.0, 0.0, 0.0));
    let mut dirs: Vec<Vec3<f64>> = pts.iter().map(|&(_, n)| n).collect();
    for sgn in [1.0, -1.0] {
        dirs.push(axis * sgn);
        for s in [1e-12, 1e-9, 1e-6, 1e-3, 0.1] {
            let d = axis * sgn * (1.0f64 - s * s).sqrt() + side * s;
            dirs.push(d);
        }
        dirs.push(Vec3::new(sgn, 0.0, 0.0));
        dirs.push(Vec3::new(0.0, sgn, 0.0));
        dirs.push(Vec3::new(0.0, 0.0, sgn));
    }
    let mut bad = 0;
    let mut narrowed = 0;
    for &d in &dirs {
        let aim = geom_core::UnitVec3::new(d, "probe", band).unwrap();
        let d = aim.get();
        let mut bound = f64::NEG_INFINITY;
        let mut plain = f64::NEG_INFINITY;
        for &f in &curved {
            if let Ok(c) = topo::face_cover_toward(&body, f, band, aim) {
                bound = bound.max(c.support(d));
            } else {
                bound = f64::INFINITY;
            }
            if let Ok(c) = topo::face_cover(&body, f, band) {
                plain = plain.max(c.support(d));
            }
        }
        if bound < plain - 1e-9 {
            narrowed += 1;
        }
        let far = pts
            .iter()
            .map(|&(p, _)| (p - Point3::new(0.0, 0.0, 0.0)).dot(d))
            .fold(f64::NEG_INFINITY, f64::max);
        if far > bound + 1e-7 {
            bad += 1;
            println!("PROBE-BAD {name}: along {d:?}: bound {bound}, a face point reaches {far} (plain {plain})");
        }
    }
    println!(
        "PROBE {name}: {} curved faces, {} pts, {} dirs, {} narrowed, {} BAD",
        curved.len(),
        pts.len(),
        dirs.len(),
        narrowed,
        bad
    );
    (dirs.len(), bad)
}

fn carriers() -> Vec<(&'static str, Carrier)> {
    vec![
        ("ball", Carrier { major: 0.0, minor: 30.0, half: 30.0 }),
        ("ring", Carrier { major: 40.0, minor: 12.0, half: f64::INFINITY }),
        ("lemon", Carrier { major: -22.5, minor: 37.5, half: 30.0 }),
        ("apple", Carrier { major: 12.5, minor: 32.5, half: 30.0 }),
    ]
}

fn cases(which: &str) {
    let inf = 500.0;
    let bricks: Vec<(&str, [(f64, f64); 3], (Vec3<f64>, f64))> = vec![
        ("slab-y", [(-inf, inf), (-inf, 11.0), (-inf, inf)], (Vec3::new(1.0, 0.0, 0.0), 0.0)),
        ("slab-tilt", [(-inf, inf), (-inf, 9.0), (-inf, inf)], (Vec3::new(1.0, 0.0, 0.3), 0.45)),
        ("slab-steep", [(-inf, inf), (-inf, 4.0), (-inf, inf)], (Vec3::new(0.2, 0.0, 1.0), 1.2)),
        ("bar-y", [(-9.0, 13.0), (-inf, inf), (-11.0, 8.0)], (Vec3::new(1.0, 0.0, 0.0), 0.0)),
        ("bar-off", [(5.0, 21.0), (-inf, inf), (-7.0, 9.0)], (Vec3::new(1.0, 0.0, 0.0), 0.0)),
        ("bar-x", [(-inf, inf), (-8.0, 12.0), (-10.0, 7.0)], (Vec3::new(0.0, 1.0, 0.0), 0.0)),
        ("bar-tilt", [(-inf, inf), (-6.0, 10.0), (-9.0, 8.0)], (Vec3::new(0.3, 1.0, 0.2), 0.7)),
        ("corner", [(3.0, inf), (2.0, inf), (-inf, 4.0)], (Vec3::new(1.0, 1.0, 0.0), 0.3)),
        ("box-in", [(-14.0, 16.0), (-13.0, 17.0), (-15.0, 12.0)], (Vec3::new(1.0, 0.5, 0.0), 0.2)),
        ("wedge-top", [(-inf, inf), (18.0, inf), (-inf, inf)], (Vec3::new(1.0, 0.0, 0.0), 0.25)),
    ];
    let poses = [
        (Vec3::new(0.0, 0.0, 1.0), 0.0, Vec3::new(0.0, 0.0, 0.0)),
        (Vec3::new(1.0, 2.0, -0.5), 1.1, Vec3::new(3.0, -2.0, 1.0)),
    ];
    let mut total = (0, 0);
    for (cn, c) in carriers() {
        if cn != which {
            continue;
        }
        for (i, (bn, b, tilt)) in bricks.iter().enumerate() {
            for op in 0..3u8 {
                let pose = poses[(i + op as usize) % 2];
                let name = format!("{cn}/{bn}/op{op}");
                let r = std::panic::catch_unwind(|| run(&name, c, *b, *tilt, op, pose));
                match r {
                    Ok((n, bad)) => {
                        total.0 += n;
                        total.1 += bad;
                    }
                    Err(_) => println!("PROBE {name}: PANICKED"),
                }
            }
        }
    }
    println!("PROBE TOTAL {which}: {} dirs, {} BAD", total.0, total.1);
    assert_eq!(total.1, 0, "a face point past its bound");
}

#[test]
fn probe_ball() {
    cases("ball");
}
#[test]
fn probe_ring() {
    cases("ring");
}
#[test]
fn probe_lemon() {
    cases("lemon");
}
#[test]
fn probe_apple() {
    cases("apple");
}

// ---------------------------------------------------------------------
// Poke probe: a body whose crest along `d` is a point of a curved face is
// turned so `d` is +x and placed with that crest 1 mm past / short of the box.

fn gate(body: &topo::Body<f64>, tol: Tol) -> String {
    match topo::validate_geometric(body, tol) {
        Ok(_) => "Ok".into(),
        Err(errors) => match errors.as_slice() {
            [topo::ValidationError::OutsideSessionBox { .. }] => "Outside".into(),
            [topo::ValidationError::SessionBoxUnshown { .. }] => "Unshown".into(),
            [topo::ValidationError::SessionBoxUncovered { .. }] => "Uncovered".into(),
            other => {
                let s = format!("{other:?}");
                format!("Other({})", &s[..s.len().min(120)])
            }
        },
    }
}

fn to_x(d: Vec3<f64>) -> Affine3<f64> {
    let x = Vec3::new(1.0, 0.0, 0.0);
    let c = d.dot(x);
    let o = Point3::new(0.0, 0.0, 0.0);
    if c > 1.0 - 1e-14 {
        Affine3::translation(Vec3::new(0.0, 0.0, 0.0))
    } else if c < -1.0 + 1e-14 {
        Affine3::rotation_about_axis(o, Vec3::new(0.0, 1.0, 0.0), core::f64::consts::PI)
    } else {
        Affine3::rotation_about_axis(o, d.cross(x), c.acos())
    }
}

/// (support of the carrier along d in its own frame (axis y), a point attaining it)
fn carrier_far(c: Carrier, d: Vec3<f64>) -> (f64, Point3<f64>) {
    let t = d.y;
    let off = Vec3::new(d.x, 0.0, d.z);
    let s = off.norm();
    let eh = if s > 1e-300 { off * (1.0 / s) } else { Vec3::new(1.0, 0.0, 0.0) };
    let vend = if c.half.is_infinite() { core::f64::consts::PI } else { (c.half / c.minor).asin().min(if c.major > 0.0 { core::f64::consts::PI - (c.half / c.minor).asin() } else { 4.0 }) };
    let vend = if c.major > 0.0 && !c.half.is_infinite() { core::f64::consts::PI - (c.half / c.minor).asin() } else { vend };
    let f = |v: f64| s * (c.major + c.minor * v.cos()) + t * c.minor * v.sin();
    let n = 400_000;
    let mut best = (f64::NEG_INFINITY, 0.0);
    for i in 0..=n {
        let v = -vend + 2.0 * vend * i as f64 / n as f64;
        if f(v) > best.0 {
            best = (f(v), v);
        }
    }
    // golden refine
    let h = 2.0 * vend / n as f64;
    let (mut a, mut b) = ((best.1 - h).max(-vend), (best.1 + h).min(vend));
    for _ in 0..80 {
        let (m1, m2) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
        if f(m1) < f(m2) { a = m1 } else { b = m2 }
    }
    let v = 0.5 * (a + b);
    let rho = c.major + c.minor * v.cos();
    (f(v), Point3::new(0.0, c.minor * v.sin(), 0.0) + eh * rho)
}

fn poke(name: &str, carrier: Carrier, cut: Option<([(f64, f64); 3], (Vec3<f64>, f64), u8)>, dirs: &[Vec3<f64>]) -> usize {
    let tol = Tol::witness();
    let mut body = carrier.body(tol);
    let mut keep: Box<dyn Fn(Point3<f64>) -> bool> = Box::new(|_| true);
    if let Some((b, tilt, op)) = cut {
        let a = finished("carrier", body, tol);
        let tilt_aff = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), tilt.0, tilt.1);
        let untilt = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), tilt.0, -tilt.1);
        let bk = brick::<f64>(b[0], b[1], b[2], tol);
        let bk = topo::transform_rigid(&bk, &geom_core::test_support::rigid(&tilt_aff, tol)).unwrap();
        let bk = finished("brick", bk, tol);
        let res = if op == 0 { topo::intersect(&a, &bk, tol) } else { topo::subtract(&a, &bk, tol) };
        let Ok(res) = res else {
            println!("POKE {name}: boolean refused");
            return 0;
        };
        body = res.body().unwrap().body.clone().into_body();
        keep = Box::new(move |p| in_brick(untilt.transform_point(p), b, 0.5) == Some(op == 0));
    }
    let mut bad = 0;
    for &d in dirs {
        let d = d * (1.0 / d.norm());
        let (far, q) = carrier_far(carrier, d);
        if !keep(q) {
            println!("POKE {name} along {d:?}: the crest is cut away, skipped");
            continue;
        }
        let turn = to_x(d);
        for (delta, want) in [(1e-3, "Outside"), (-1e-3, "Ok")] {
            let at = Affine3::translation(Vec3::new(1000.0 + delta - far, 0.0, 0.0)) * turn;
            let image = topo::transform_rigid(&body, &geom_core::test_support::rigid(&at, tol)).unwrap();
            let got = gate(&image, tol);
            let flag = if got == want { "" } else if delta > 0.0 && got == "Ok" { bad += 1; " <<< ADMITTED PAST THE BOX" } else { " (differs)" };
            println!("POKE {name} along {d:?} crest at 1000{delta:+}: {got}{flag}");
        }
    }
    bad
}

#[test]
fn poke_all() {
    let inf = 500.0;
    let y = Vec3::new(0.0, 1.0, 0.0);
    let ball = Carrier { major: 0.0, minor: 30.0, half: 30.0 };
    let ring = Carrier { major: 40.0, minor: 12.0, half: f64::INFINITY };
    let lemon = Carrier { major: -22.5, minor: 37.5, half: 30.0 };
    let apple = Carrier { major: 12.5, minor: 32.5, half: 30.0 };
    let spread = [
        Vec3::new(1.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0), y, -y, Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.3, -0.8, 0.5), Vec3::new(-0.6, 0.2, -0.7), Vec3::new(1e-9, 1.0, 0.0), Vec3::new(1e-4, -1.0, 2e-4),
        Vec3::new(0.6, 0.8, 0.0), Vec3::new(0.599, 0.8, 0.0), Vec3::new(0.601, 0.8, 0.0), Vec3::new(0.2, 0.9, 0.1),
    ];
    let mut bad = 0;
    bad += poke("lemon", lemon, None, &spread);
    bad += poke("apple", apple, None, &spread);
    bad += poke("ball/slab-tilt", ball, Some(([(-inf, inf), (-inf, 9.0), (-inf, inf)], (Vec3::new(1.0, 0.0, 0.3), 0.45), 0)), &spread);
    bad += poke("ball-bar-through", ball, Some(([(-9.0, 13.0), (-inf, inf), (-11.0, 8.0)], (Vec3::new(1.0, 0.0, 0.0), 0.0), 1)), &spread);
    bad += poke("ball-corner", ball, Some(([(3.0, inf), (2.0, inf), (-inf, 4.0)], (Vec3::new(1.0, 1.0, 0.0), 0.3), 1)), &spread);
    bad += poke("ring/slab-y", ring, Some(([(-inf, inf), (-inf, 11.0), (-inf, inf)], (Vec3::new(1.0, 0.0, 0.0), 0.0), 1)), &spread);
    bad += poke("ring/bar-off-through", ring, Some(([(5.0, 21.0), (-inf, inf), (-7.0, 9.0)], (Vec3::new(1.0, 0.0, 0.0), 0.0), 1)), &spread);
    bad += poke("ring/slab-tilt", ring, Some(([(-inf, inf), (-inf, 9.0), (-inf, inf)], (Vec3::new(1.0, 0.0, 0.3), 0.45), 0)), &spread);
    assert_eq!(bad, 0);
}

/// A football: an apple sheet (R = 30, r = 50) between two cones.
#[test]
fn poke_football() {
    let tol = Tol::witness();
    let body = sweep::test_support::try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.0, -100.0), 0.0),
            (Point2::new(70.0, -30.0), 1.0 / 3.0),
            (Point2::new(70.0, 30.0), 0.0),
            (Point2::new(0.0, 100.0), 0.0),
        ],
        Revolution::Full,
        tol,
    )
    .expect("the football revolves");
    let mut bad = 0;
    for d in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.9, 0.19f64.sqrt(), 0.0), Vec3::new(0.0, -0.3, -(0.91f64.sqrt()))] {
        let d = d * (1.0 / d.norm());
        let s = (d.x * d.x + d.z * d.z).sqrt();
        let far = s * 30.0 + 50.0; // the sheet's crest, at height 50 t (|.| < 30 for these)
        assert!((50.0 * d.y).abs() < 29.0 && 100.0 * d.y.abs() < far);
        let turn = to_x(d);
        for (delta, want) in [(1e-3, "Outside"), (-1e-3, "Ok")] {
            let at = Affine3::translation(Vec3::new(1000.0 + delta - far, 0.0, 0.0)) * turn;
            let image = topo::transform_rigid(&body, &geom_core::test_support::rigid(&at, tol)).unwrap();
            let got = gate(&image, tol);
            if delta > 0.0 && got == "Ok" {
                bad += 1;
            }
            println!("FOOT s={s:.3} crest at 1000{delta:+}: {got} (want {want})");
        }
    }
    assert_eq!(bad, 0);
}

/// Reversed faces: a brick less a ball or a ring leaves concave curved faces.
#[test]
fn probe_cavity() {
    let inf = 500.0;
    let poses = [
        (Vec3::new(0.0, 0.0, 1.0), 0.0, Vec3::new(0.0, 0.0, 0.0)),
        (Vec3::new(1.0, 2.0, -0.5), 1.1, Vec3::new(3.0, -2.0, 1.0)),
    ];
    let mut bad = 0;
    for (cn, c) in carriers().into_iter().take(2) {
        for (i, (bn, b, tilt)) in [
            ("slab-y", [(-inf, inf), (-inf, 11.0), (-inf, inf)], (Vec3::new(1.0, 0.0, 0.0), 0.0)),
            ("slab-tilt", [(-inf, inf), (-inf, 9.0), (-inf, inf)], (Vec3::new(1.0, 0.0, 0.3), 0.45)),
            ("corner", [(3.0, inf), (2.0, inf), (-inf, 4.0)], (Vec3::new(1.0, 1.0, 0.0), 0.3)),
            ("around", [(-100.0, 100.0), (-100.0, 100.0), (-100.0, 100.0)], (Vec3::new(1.0, 1.0, 0.0), 0.3)),
        ]
        .into_iter()
        .enumerate()
        {
            if cn == "ring" && bn != "slab-y" && bn != "around" {
                continue;
            }
            let name = format!("cavity {cn}/{bn}");
            if let Ok((_, n)) = std::panic::catch_unwind(|| run(&name, c, b, tilt, 3, poses[i % 2])) {
                bad += n;
            } else {
                println!("PROBE {name}: PANICKED");
            }
        }
    }
    assert_eq!(bad, 0);
}

/// The aimed cover at `Interval`: whole lemon, apple, ball and ring, each
/// bound's upper end against the carrier's closed-form extreme.
#[test]
fn probe_interval() {
    use geom_core::{Bounds, Interval};
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let iv = |x: f64| Interval::from_bounds(x, x);
    let mut bad = 0;
    for (cn, c) in carriers() {
        let profile: Vec<(Point2<Interval>, Interval)> = if c.half.is_infinite() {
            vec![
                (Point2::new(iv(c.major - c.minor), iv(0.0)), iv(1.0)),
                (Point2::new(iv(c.major + c.minor), iv(0.0)), iv(1.0)),
            ]
        } else {
            let s = c.major + c.minor;
            vec![
                (Point2::new(iv(0.0), iv(-c.half)), iv(s / c.half)),
                (Point2::new(iv(0.0), iv(c.half)), iv(0.0)),
            ]
        };
        let body = match sweep::test_support::try_revolved_about_y_at::<Interval>(profile, Revolution::Full, tol) {
            Ok(b) => b,
            Err(e) => {
                println!("IV {cn}: no revolve at Interval: {e:?}");
                continue;
            }
        };
        for d in [
            Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, -1.0, 0.0), Vec3::new(1e-9, 1.0, 0.0),
            Vec3::new(0.6, 0.8, 0.0), Vec3::new(0.599, 0.8, 0.0), Vec3::new(0.601, 0.8, 0.0), Vec3::new(0.3, -0.8, 0.5), Vec3::new(-0.6, 0.2, -0.7),
        ] {
            let d = d * (1.0 / d.norm());
            let (far, _) = carrier_far(c, d);
            let di = Vec3::new(iv(d.x), iv(d.y), iv(d.z));
            let aim = match geom_core::UnitVec3::new(di, "probe", band) {
                Ok(a) => a,
                Err(_) => continue,
            };
            let mut hi = f64::NEG_INFINITY;
            let mut plain = f64::NEG_INFINITY;
            let mut faces = 0;
            for (f, _) in body.faces() {
                if !matches!(
                    topo::readback::face_carrier_kind(&body, f).unwrap(),
                    geom::SurfaceKind::Sphere | geom::SurfaceKind::Torus | geom::SurfaceKind::Spindle
                ) {
                    continue;
                }
                faces += 1;
                match topo::face_cover_toward(&body, f, band, aim) {
                    Ok(cv) => hi = hi.max(cv.support(aim.get()).hi()),
                    Err(_) => hi = f64::INFINITY,
                }
                if let Ok(cv) = topo::face_cover(&body, f, band) {
                    plain = plain.max(cv.support(aim.get()).hi());
                }
            }
            let flag = if hi < far - 1e-9 { bad += 1; " <<< UNDER" } else { "" };
            println!("IV {cn} ({faces} faces) s-dir {:.4},{:.4},{:.4}: aimed hi {hi:.9}, true {far:.9}, plain hi {plain:.6}{flag}", d.x, d.y, d.z);
        }
    }
    assert_eq!(bad, 0);
}
