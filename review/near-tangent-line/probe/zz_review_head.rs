//! Reviewer's scratch probe (head only): not for commit.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code)]
use std::io::Write;

use geom_core::{Band, Point3, Tol};

use super::carrier_distance::distance;
use super::line_quadric::{sphere_approach, wall_approach};
use super::zz_review_probe::{Rng, draw};

fn hex(xs: &[f64]) -> String {
    xs.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(",")
}

#[test]
fn zz_review_approach() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (eps, k) = (band.zero(), band.escalate() / band.zero());
    let path = std::env::var("REVIEW_OUT").unwrap();
    let mut out = std::fs::File::create(format!("{path}/approach.txt")).unwrap();
    writeln!(out, "# eps {} k {}", hex(&[eps]), hex(&[k])).unwrap();
    let mut rng = Rng(0x243f6a8885a308d3);
    for i in 0..60000 {
        let c = draw(&mut rng, eps, k);
        let frame = c.surface.frame().unwrap();
        let line = c.curve.as_line().unwrap();
        let run = if c.root < c.end { (c.root, c.end) } else { (c.end, c.root) };
        let a = if c.kind == 0 {
            let axis = geom::Line { origin: frame.origin(), dir: frame.axis_unit() };
            wall_approach(line, axis, run)
        } else {
            sphere_approach(line, frame.origin(), run)
        };
        let (de, ..) = distance(&c.surface, c.curve.eval(c.end)).unwrap();
        let (dr, ..) = distance(&c.surface, c.curve.eval(c.root)).unwrap();
        let v = |v: geom_core::Vec3<f64>| [v.x, v.y, v.z];
        writeln!(
            out,
            "{i} {} {} {} {} {} {} {} {} | {} {} {} | x",
            c.kind,
            hex(&v(frame.origin() - Point3::origin())),
            hex(&v(frame.axis_unit().get())),
            hex(&[c.r]),
            hex(&v(line.origin - Point3::origin())),
            hex(&v(line.dir.get())),
            hex(&[c.root, c.end]),
            hex(&[c.slope, c.delta]),
            hex(&[a.least - c.r]),
            hex(&[a.free]),
            hex(&[dr, de]),
        )
        .unwrap();
    }
}

mod boxes {
    use geom::{Curve3, Frame, Surface};
    use geom_core::{Band, Bounds, Interval, Point3, Tol, UnitVec3, Vec3};

    use super::super::carrier_distance::{Between, Run, RunReading, between, distance, run_on, run_reading};
    use super::super::line_quadric::{sphere_approach, wall_approach};
    use super::super::zz_review_probe::Rng;

    fn iv(x: f64, w: f64) -> Interval {
        Interval::from_bounds(x - w, x + w)
    }
    fn member(rng: &mut Rng, x: f64, w: f64) -> f64 {
        match rng.next() % 4 {
            0 => x - w,
            1 => x + w,
            _ => x + w * rng.sym(),
        }
    }

    struct Geo {
        kind: u8,
        o: [f64; 3],
        n: [f64; 3],
        u: [f64; 3],
        r: f64,
        q: [f64; 3],
        d: [f64; 3],
    }
    impl Geo {
        fn at_f64(&self, rng: &mut Rng, w: &Widths) -> (Surface<f64>, Curve3<f64>) {
            let m = |rng: &mut Rng, v: [f64; 3], w: f64| Vec3::new(member(rng, v[0], w), member(rng, v[1], w), member(rng, v[2], w));
            let frame = Frame::new(Point3::origin() + m(rng, self.o, w.frame), m(rng, self.n, w.axis), Vec3::new(self.u[0], self.u[1], self.u[2]));
            let radius = geom::Radius::fixture(member(rng, self.r, w.radius), Tol::witness());
            let surface = if self.kind == 0 { Surface::Cylinder { frame, radius } } else { Surface::Sphere { frame, radius } };
            let curve = Curve3::line(Point3::origin() + m(rng, self.q, w.line), UnitVec3::squared(m(rng, self.d, w.dir)));
            (surface, curve)
        }
        fn at_box(&self, w: &Widths) -> (Surface<Interval>, Curve3<Interval>) {
            let m = |v: [f64; 3], w: f64| Vec3::new(iv(v[0], w), iv(v[1], w), iv(v[2], w));
            let frame = Frame::new(Point3::origin() + m(self.o, w.frame), m(self.n, w.axis), m(self.u, 0.0));
            let radius = geom::Radius::fixture(iv(self.r, w.radius), Tol::witness());
            let surface = if self.kind == 0 { Surface::Cylinder { frame, radius } } else { Surface::Sphere { frame, radius } };
            let curve = Curve3::line(Point3::origin() + m(self.q, w.line), UnitVec3::squared(m(self.d, w.dir)));
            (surface, curve)
        }
    }
    struct Widths {
        frame: f64,
        axis: f64,
        radius: f64,
        line: f64,
        dir: f64,
    }

    #[test]
    fn zz_review_boxes() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (eps, kk) = (band.zero(), band.escalate() / band.zero());
        let mut rng = Rng(0x13198a2e03707344);
        let v = |v: Vec3<f64>| [v.x, v.y, v.z];
        let n_cases: usize = std::env::var("REVIEW_N").map(|n| n.parse().unwrap()).unwrap_or(4000);
        let mut counts = std::collections::BTreeMap::<String, usize>::new();
        let mut bad = Vec::new();
        for case in 0..n_cases {
            let kind = rng.pick(&[0u8, 0, 0, 1]);
            let n = rng.dir();
            let u0 = n.cross(rng.dir()).normalize();
            let far = rng.pick(&[0.0, 1.0, 30.0]);
            let o = Vec3::new(rng.sym() * far, rng.sym() * far, rng.sym() * far);
            let r = rng.pick(&[0.01, 1.0, 13.0, 100.0]);
            let across = n.cross(u0);
            let dmul = rng.pick(&[0.0, 0.0, 0.5, -0.5, 0.9, -0.9, 1.1, -1.1, 5.0, -5.0, -1.1 * kk, -3.0 * kk, -100.0 * kk, -1e4]);
            let delta = dmul * eps;
            let slope = if kind == 0 { rng.pick(&[0.0, 1e-6, 1e-4, 1e-3, 1.75e-2, 0.1, 0.7]) } else { 1.0 };
            let d = if kind == 0 { across * slope + n * (1.0 - slope * slope).sqrt() } else { across };
            let tau0 = rng.sym() * rng.pick(&[0.0, 1.0, 50.0]);
            let p = o + u0 * (r + delta);
            let geo = Geo { kind, o: v(o), n: v(n), u: v(u0), r, q: v(p + d * tau0), d: v(d) };
            let s_eff = if slope > 0.0 { slope } else { 1.0 };
            let reach = |h: f64| {
                let x = (h - delta) * (2.0 * r + h + delta);
                if x > 0.0 { x.sqrt() / s_eff } else { 0.0 }
            };
            let heights = [0.0, 0.0, 0.0, 0.3, 0.9, 0.99, 1.01, 1.1, 5.0, 1.1 * kk];
            let sign = rng.pick(&[1.0, -1.0]);
            let root0 = reach(0.0) * sign - tau0;
            let end0 = reach(rng.pick(&heights) * eps) * rng.pick(&[sign, sign, -sign]) - tau0;
            let scale = reach(eps).max(1e-9);
            let rw = scale * rng.pick(&[0.0, 1e-6, 1e-3, 0.1, 0.5, 1.0, 3.0]);
            let ew = scale * rng.pick(&[0.0, 0.0, 1e-6, 1e-3]);
            let w = Widths {
                frame: eps * rng.pick(&[0.0, 0.0, 0.05, 0.3]),
                axis: rng.pick(&[0.0, 0.0, 1e-12, 1e-9, 1e-6]),
                radius: eps * rng.pick(&[0.0, 0.0, 0.05, 0.3]),
                line: eps * rng.pick(&[0.0, 0.0, 0.05, 0.3]),
                dir: rng.pick(&[0.0, 0.0, 1e-12, 1e-9, 1e-6, 1e-3]),
            };
            let (surface, curve) = geo.at_box(&w);
            let run = Run { root: iv(root0, rw), end: iv(end0, ew) };
            let reading = run_reading(&surface, &curve, run, band);
            let both = run_on(&surface, &curve, run, band);
            let stays = between(&surface, &curve, (run.root, run.end), band);
            let key = format!("{:?}/{both}/{}", core::mem::discriminant(&reading), match stays { Between::Stays => "Stays", Between::Leaves => "Leaves", Between::Undecided(_) => "Und" });
            let tagged = match reading { RunReading::On => "On", RunReading::Off => "Off", RunReading::Uncertified(_) => "Unc", RunReading::Unread => "Unread" };
            *counts.entry(format!("{tagged}/{both}/{}", key.rsplit('/').next().unwrap())).or_default() += 1;
            // Members.
            let slack = 2e-12_f64.max(2e-3 * eps);
            for _ in 0..24 {
                let (ms, mc) = geo.at_f64(&mut rng, &w);
                let line = *match &mc { Curve3::Line(l) => l, _ => unreachable!() };
                let frame = ms.frame().unwrap();
                let end = member(&mut rng, end0, ew);
                for step in 0..=32 {
                    let root = root0 - rw + 2.0 * rw * f64::from(step) / 32.0;
                    let (dr, ..) = distance(&ms, mc.eval(root)).unwrap();
                    let (de, ..) = distance(&ms, mc.eval(end)).unwrap();
                    let asc = if root < end { (root, end) } else { (end, root) };
                    let least = if kind == 0 {
                        wall_approach(line, geom::Line { origin: frame.origin(), dir: frame.axis_unit() }, asc).least
                    } else {
                        sphere_approach(line, frame.origin(), asc).least
                    };
                    let dm = if least.is_finite() { least - ms_radius(&ms) } else { de };
                    let mx = dr.abs().max(de.abs()).max(dm.abs());
                    let root_on = dr.abs() <= eps;
                    let mut flag = |what: &str| bad.push(format!("{what}: case {case} kind {kind} r {r} slope {slope} delta/eps {dmul} rw {rw:e} ew {ew:e} widths f{:e} a{:e} r{:e} l{:e} d{:e} member d/eps root {:.4} end {:.4} min {:.4} -> {tagged}/{both}/{stays:?}", w.frame, w.axis, w.radius, w.line, w.dir, dr / eps, de / eps, dm / eps));
                    if both && mx > eps + slack { flag("run_on true, a member leaves the zero"); }
                    if root_on && reading == RunReading::On && mx > eps + slack { flag("reading On, a member with its root on leaves the zero"); }
                    if root_on && matches!(stays, Between::Stays) && mx > eps + slack { flag("between Stays, a member with its root on leaves the zero"); }
                    if root_on && matches!(stays, Between::Leaves) && de.abs().max(dm.abs()) < kk * eps - slack { flag("between Leaves, a member with its root on never passes K eps"); }
                }
            }
        }
        println!("{counts:?}");
        let mut kinds = std::collections::BTreeMap::<String, usize>::new();
        for b in &bad { *kinds.entry(b.split(':').next().unwrap().to_string()).or_default() += 1; }
        println!("FLAGS {kinds:?}");
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for b in &bad {
            let c = seen.entry(b.split(':').next().unwrap().to_string()).or_default();
            *c += 1;
            if *c <= 6 { println!("{b}"); }
        }
    }

    fn ms_radius(s: &Surface<f64>) -> f64 {
        match s { Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => radius.get(), _ => unreachable!() }
    }
}

mod keep {
    //! Rows the fix pass can lift into `line_run_rows.rs` (its `band`,
    //! `wall`, `ball` and `passing` are restated here).
    use geom::{Curve3, Frame, Surface};
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

    use super::super::carrier_distance::{Between, Run, RunReading, between, run_on, run_on_plane, run_reading};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }
    fn frame() -> Frame<f64> {
        let n = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
        let u = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
        Frame::new(Point3::new(3.0, -2.0, 5.0), n, u)
    }
    fn wall(r: f64) -> Surface<f64> {
        Surface::Cylinder { frame: frame(), radius: geom::Radius::fixture(r, Tol::witness()) }
    }
    fn ball(r: f64) -> Surface<f64> {
        Surface::Sphere { frame: frame(), radius: geom::Radius::fixture(r, Tol::witness()) }
    }
    fn passing(off: f64, s: f64) -> Curve3<f64> {
        let (n, u) = (frame().axis(), frame().u_ref());
        let across = n.cross(u);
        Curve3::line(frame().origin() + u * off, UnitVec3::squared(across * s + n * (1.0 - s * s).sqrt()))
    }

    /// **`run_on` reads both ends of a line's run, and `run_reading` and
    /// `between` the end alone**: a line touching a wall and a sphere, one
    /// parameter `0.5ε` off the surface and the other `5ε` or `30Kε` off.
    #[test]
    fn a_lines_run_is_read_at_its_root_by_run_on_alone() {
        let eps = band().zero();
        let k = band().escalate() / eps;
        for (surface, s) in [(wall(1.0), 1e-3), (wall(1.0), 0.3), (ball(1.0), 1.0)] {
            let c = passing(1.0, s);
            let at = |h: f64| (h * eps * (2.0 + h * eps)).sqrt() / s;
            for far in [5.0, 30.0 * k] {
                let label = format!("{:?}, slope {s}, {far}ε off", surface.kind());
                let held_far = Run { root: at(far), end: at(0.5) };
                let asked_far = Run { root: at(0.5), end: at(far) };
                // The root is the reader's to hold: neither reads it.
                assert_eq!(run_reading(&surface, &c, held_far, band()), RunReading::On, "{label}");
                assert!(matches!(between(&surface, &c, (held_far.root, held_far.end), band()), Between::Stays), "{label}");
                // `run_on` holds nothing.
                assert!(!run_on(&surface, &c, held_far, band()), "{label}");
                assert!(!run_on(&surface, &c, asked_far, band()), "{label}");
                // The end asked about is read by all three.
                assert_ne!(run_reading(&surface, &c, asked_far, band()), RunReading::On, "{label}");
                let stays = between(&surface, &c, (asked_far.root, asked_far.end), band());
                if far < k {
                    assert!(matches!(stays, Between::Undecided(Some(_))), "{label}: {stays:?}");
                } else {
                    assert!(matches!(stays, Between::Leaves), "{label}: {stays:?}");
                }
            }
        }
    }

    /// **`run_on_plane` reads both ends of a line's run**: a line on a
    /// plane at one parameter and `30Kε` off it at the other, told either
    /// way round.
    #[test]
    fn a_lines_run_on_a_plane_is_off_at_either_end() {
        let eps = band().zero();
        let rise = 30.0 * band().escalate();
        let c = Curve3::line(Point3::origin(), UnitVec3::squared(Vec3::new((1.0f64 - rise * rise).sqrt(), 0.0, rise)));
        let plane = (Point3::origin(), Vec3::unit_z());
        for (root, end) in [(0.0, 1.0), (1.0, 0.0)] {
            assert!(!run_on_plane(plane, &c, Run { root, end }, band()), "root {root}");
        }
        assert!(run_on_plane(plane, &c, Run { root: 0.0, end: 0.5 * eps / rise }, band()));
    }
}

mod axis {
    use geom::{Curve3, Frame, Surface};
    use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};

    use super::super::carrier_distance::{Run, between, run_on, run_reading};

    #[test]
    fn zz_review_axis() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let n = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
        let u = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
        let frame = Frame::new(Point3::new(3.0, -2.0, 5.0), n, u);
        let radius = geom::Radius::fixture(1.0, Tol::witness());
        let point = |x: f64| Interval::from_bounds(x, x);
        for (name, surface) in [("wall", Surface::Cylinder { frame, radius }), ("ball", Surface::Sphere { frame, radius })] {
            let lifted = surface.fixture_at(geom_core::lift::Stated(&point));
            for s in [1.0, 0.6, 1e-3] {
                // Through the axis (the centre), along `u` tilted to the axis.
                let d = UnitVec3::squared(frame.u_ref() * s + frame.axis() * (1.0f64 - s * s).sqrt());
                let c = Curve3::line(frame.origin() - d.get() * 7.0, d);
                let cb = c.fixture_at(geom_core::lift::Stated(&point));
                let hit = |sign: f64| 7.0 + sign / if name == "wall" { s } else { 1.0 };
                for (what, root, end) in [
                    ("across", hit(-1.0), hit(1.0)),
                    ("across back", hit(1.0), hit(-1.0)),
                    ("no length", hit(1.0), hit(1.0)),
                    ("outward", hit(1.0), hit(1.0) + 0.5 * eps),
                    ("inward to the axis", hit(1.0), 7.0),
                    ("from the axis", 7.0, hit(1.0)),
                    ("wide root about a hit", hit(1.0), hit(1.0) + 0.5 * eps),
                ] {
                    let run = Run { root, end };
                    let w = if what.starts_with("wide") { 0.4 * eps } else { 0.0 };
                    let runb = Run { root: Interval::from_bounds(root - w, root + w), end: point(end) };
                    println!(
                        "AXIS {name} s {s} {what}: f64 {:?} {} {:?} | box {:?} {} {:?}",
                        core::mem::discriminant(&run_reading(&surface, &c, run, band)) == core::mem::discriminant(&super::super::carrier_distance::RunReading::On),
                        run_on(&surface, &c, run, band),
                        between(&surface, &c, (root, end), band),
                        run_reading(&lifted, &cb, runb, band),
                        run_on(&lifted, &cb, runb, band),
                        between(&lifted, &cb, (runb.root, runb.end), band),
                    );
                }
            }
        }
    }
}
