//! Reviewer probes for PR 10724 (never merged).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused_imports)]

use core::f64::consts::PI;

use geom::surfaces::screw::general_routes_of;
use geom::{Frame, Surface};
use geom_brep::screw_stand::{ScrewStand, screw_rows_near, screw_stand};
use geom_core::{Point3, Vec3};
use sweep::{ScrewSection, screw_sweep};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult};

use super::screw_walls_cut_square::{Pose, bar_volume, holds, made, stands, tapped};
use super::sections_swept_along_a_screw::{
    DEPTH, P, R, axis, m6, m6_climb, meshed, p2, rounded_root, spring, tol,
};

/// A small deterministic generator.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.next() * xs.len() as f64) as usize % xs.len()]
    }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0));
            let n = v.norm();
            if n > 0.2 && n < 1.0 {
                return v / n;
            }
        }
    }
}

fn far_pose() -> Pose {
    Pose {
        o: Point3::new(512.3, -633.7, 407.1),
        ..Pose::leaning()
    }
}

fn walls_of(body: &AtRestBody<f64>) -> Vec<Surface<f64>> {
    (body.faces())
        .map(|(f, _)| body.face_surface(f).unwrap().clone())
        .filter(|s| s.screw().is_some())
        .collect()
}

struct Sampled {
    name: String,
    wall: Surface<f64>,
    pts: Vec<Point3<f64>>,
    rmin: f64,
    rmax: f64,
    hmin: f64,
    hmax: f64,
}

fn sampled(name: &str, wall: Surface<f64>) -> Sampled {
    let s = wall.screw().unwrap().clone();
    let fit = wall.spline_chart().unwrap();
    let (u0, u1) = fit.knot_values_u().domain();
    let (v0, v1) = fit.knot_values_v().domain();
    let turns = (s.rise / s.screw.climb).abs();
    let nv = ((turns * 72.0).ceil() as usize).max(8);
    let nu = 24;
    let (o, a) = (s.screw.frame.origin(), s.screw.frame.axis());
    let mut pts = Vec::new();
    let (mut rmin, mut rmax, mut hmin, mut hmax) =
        (f64::INFINITY, 0.0_f64, f64::INFINITY, f64::NEG_INFINITY);
    for i in 0..=nu {
        for j in 0..=nv {
            let p = fit.eval(
                u0 + (u1 - u0) * i as f64 / nu as f64,
                v0 + (v1 - v0) * j as f64 / nv as f64,
            );
            let r = (p - o).cross(a).norm();
            let h = (p - o).dot(a);
            rmin = rmin.min(r);
            rmax = rmax.max(r);
            hmin = hmin.min(h);
            hmax = hmax.max(h);
            pts.push(p);
        }
    }
    Sampled { name: name.to_string(), wall, pts, rmin, rmax, hmin, hmax }
}

fn all_walls() -> Vec<Sampled> {
    let mut out = Vec::new();
    for (name, pose, hand, turns) in [
        ("upright+ 2.37", Pose::upright(), 1.0, 2.37),
        ("leaning- 3", Pose::leaning(), -1.0, 3.0),
        ("far+ 1.61", far_pose(), 1.0, 1.61),
        ("far- 0.3", far_pose(), -1.0, 0.3),
    ] {
        let body = pose.thread((0.37 * P, hand), (0.0, turns * P));
        for (k, w) in walls_of(&body).into_iter().enumerate() {
            out.push(sampled(&format!("{name} wall {k}"), w));
        }
    }
    // A root of arcs, and a spring of square wire.
    let chain = rounded_root();
    let section = ScrewSection::Around {
        outline: &chain,
        plane: profile::SketchPlane::zx(),
        axis: axis(0.0),
    };
    let arcs = screw_sweep(section, P, 1.7, tol()).unwrap().body;
    for (k, w) in walls_of(&arcs).into_iter().enumerate() {
        out.push(sampled(&format!("arcs wall {k}"), w));
    }
    let sp = spring::<f64>(1.25).unwrap().body;
    for (k, w) in walls_of(&sp).into_iter().enumerate() {
        out.push(sampled(&format!("spring wall {k}"), w));
    }
    out
}

/// Claim 1: `screw_stand` against the sampled fit.
#[test]
fn probe_stand_against_samples() {
    let eps = tol().eps();
    let band = geom_core::Band::new(eps, 10.0 * eps).unwrap();
    let walls = all_walls();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut clear, mut row, mut crosses, mut errs) = (0, 0, 0, 0);
    let mut bad = Vec::new();
    let mut loose = 0;
    for w in &walls {
        let s = w.wall.screw().unwrap().clone();
        let net = w.wall.approx().unwrap().screw_net().unwrap();
        let radii = net.radii().unwrap();
        let slack = net.height_slack();
        println!(
            "{}: r [{:.9e},{:.9e}] in [{:.9e},{:.9e}], h [{:.3e},{:.9e}] rise {:.9e} slack {:.2e} climb {:e}",
            w.name, w.rmin, w.rmax, radii.near, radii.far, w.hmin, w.hmax, s.rise, slack, s.screw.climb
        );
        if !(radii.near <= w.rmin && w.rmax <= radii.far) {
            bad.push(format!("{}: radii do not hold the samples", w.name));
        }
        if !(w.hmin >= -slack - 1e-13 && w.hmax <= s.rise + slack + 1e-13) {
            bad.push(format!("{}: heights leave [0, rise]", w.name));
        }
        let (o, a) = (s.screw.frame.origin(), s.screw.frame.axis());
        let fit = w.wall.spline_chart().unwrap();
        let (v0, v1) = fit.knot_values_v().domain();
        let (u0, u1) = fit.knot_values_u().domain();
        let ks = [0.0, 0.5, 0.9, 1.0, 1.1, 2.0, 5.0, 9.0, 9.9, 10.0, 10.1, 11.0, 20.0, 100.0];
        for case in 0..1500 {
            // A plane.
            let tilt: f64 = rng.pick(&[0.0, 0.0, 1e-12, 1e-9, 1e-8, 3e-7, 1e-6, 3e-6, 1e-5, 1e-4, 1e-2, 0.3, 1.2]);
            let side = rng.dir();
            let perp = (side - a * side.dot(a)).normalize();
            let n = (a * tilt.cos() + perp * tilt.sin()) * rng.pick(&[1.0, -1.0]);
            let h = match case % 4 {
                0 => rng.range(-0.3, 1.3) * s.rise,
                1 => rng.pick(&[1.0, -1.0]) * rng.pick(&ks) * eps,
                2 => s.rise + rng.pick(&[1.0, -1.0]) * rng.pick(&ks) * eps,
                _ => rng.range(0.0, 1.0) * s.rise,
            };
            // The plane's origin anywhere in the plane, near or far.
            let reach = rng.pick(&[0.0, 1e-2, 1.0, 1e3]);
            let across = n.cross(rng.dir()).normalize();
            let at = o + a * h + (across * rng.range(-1.0, 1.0) + n.cross(across) * rng.range(-1.0, 1.0)) * reach;
            // keep the plane through the axis point at height h
            let at = at - n * (at - (o + a * h)).dot(n);
            let plane = Surface::Plane { frame: Frame::new(at, n, across) };
            let d: Vec<f64> = w.pts.iter().map(|p| (*p - at).dot(n)).collect();
            let (lo, hi) = d.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), x| (l.min(*x), h.max(*x)));
            match screw_stand(&w.wall, &plane, band).unwrap() {
                Ok(ScrewStand::Clear) => {
                    clear += 1;
                    if lo <= 0.0 && hi >= 0.0 {
                        bad.push(format!("{}: FALSE CLEAR plane tilt {tilt:e} h {h:e}: d in [{lo:e},{hi:e}]", w.name));
                    }
                }
                Ok(ScrewStand::Row { v, end }) => {
                    row += 1;
                    if !(v0 <= v && v <= v1) {
                        bad.push(format!("{}: row {v} off the chart", w.name));
                    }
                    let mut worst = 0.0_f64;
                    for i in 0..=16 {
                        let p = fit.eval(u0 + (u1 - u0) * f64::from(i) / 16.0, v);
                        worst = worst.max(((p - at).dot(n)).abs());
                    }
                    if worst > 2.2 * eps {
                        bad.push(format!("{}: ROW OFF PLANE by {worst:e} (tilt {tilt:e}, h {h:e}, end {end:?})", w.name));
                    }
                    if worst > 1.01 * eps { loose += 1; }
                }
                Ok(ScrewStand::Crosses) => {
                    crosses += 1;
                    if tilt == 0.0 && (lo > 15.0 * eps || hi < -15.0 * eps) {
                        bad.push(format!("{}: square plane truly clear by [{lo:e},{hi:e}] reads Crosses (h {h:e})", w.name));
                    }
                }
                Err(_) => errs += 1,
            }
            // A cylinder.
            let tilt: f64 = rng.pick(&[0.0, 0.0, 0.0, 1e-9, 1e-6, 1e-3, 0.2]);
            let c = (a * tilt.cos() + perp * tilt.sin()) * rng.pick(&[1.0, -1.0]);
            let off = rng.pick(&[0.0, 0.0, 1e-9, 1e-5, 1e-3, 5e-3, 2e-2]);
            let base = o + a * rng.range(-1.0, 2.0) * s.rise + a.cross(perp) * off + c * rng.pick(&[0.0, 1.0, 500.0]);
            let radius = match case % 5 {
                0 => radii.far + rng.pick(&ks) * eps * rng.pick(&[1.0, -1.0]),
                1 => (radii.near + rng.pick(&ks) * eps * rng.pick(&[1.0, -1.0])).max(1e-6),
                2 => rng.range(1e-5, 2.0 * radii.far),
                3 => (off - radii.far + rng.pick(&ks) * eps * rng.pick(&[1.0, -1.0])).abs().max(1e-6),
                _ => off + radii.far + rng.range(-1e-4, 1e-4),
            };
            let cyl = Surface::Cylinder {
                frame: Frame::new(base, c, c.cross(rng.dir()).normalize()),
                radius: geom::Radius::fixture(radius, tol()),
            };
            let d: Vec<f64> = w.pts.iter().map(|p| (*p - base).cross(c).norm() - radius).collect();
            let (lo, hi) = d.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), x| (l.min(*x), h.max(*x)));
            match screw_stand(&w.wall, &cyl, band).unwrap() {
                Ok(ScrewStand::Clear) => {
                    clear += 1;
                    if lo <= 0.0 && hi >= 0.0 {
                        bad.push(format!("{}: FALSE CLEAR cylinder r {radius:e} off {off:e} tilt {tilt:e}: d in [{lo:e},{hi:e}]", w.name));
                    }
                }
                Ok(ScrewStand::Row { .. }) => bad.push(format!("{}: a cylinder reads a row", w.name)),
                Ok(ScrewStand::Crosses) => crosses += 1,
                Err(_) => errs += 1,
            }
        }
    }
    println!("clear {clear}, row {row} (of them {loose} off by more than eps), crosses {crosses}, undecided {errs}; eps {eps:e}");
    for b in bad.iter().take(60) {
        println!("BAD {b}");
    }
    assert!(bad.is_empty(), "{} bad", bad.len());
}

/// What an operation gave: the body, or the refusal's text.
fn run(
    op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>,
) -> (Result<BooleanBody<f64>, String>, usize) {
    let (result, general) = general_routes_of(op);
    let r = match result {
        Ok(BooleanResult::Body(b)) => Ok(b),
        Ok(BooleanResult::Empty) => Err("EMPTY".to_string()),
        Err(e) => Err(format!("{}", short(&e))),
    };
    (r, general.len())
}

fn short(e: &BooleanError) -> String {
    let d = format!("{e:?}");
    let head: String = d.chars().take(90).collect();
    format!("{head} :: {e}")
}

/// Checks a body against `want` without panicking the probe: validation,
/// the mass enclosure, the mesh.
fn check(what: &str, body: &BooleanBody<f64>, want: f64, walls: Option<usize>) -> String {
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let b = &body.body;
        topo::validate_geometric(b, tol()).unwrap_or_else(|e| panic!("validate: {e:?}"));
        let at = topo::test_support::pinned_resolution(tol());
        let m = topo::mass_properties(b, tol(), at)
            .unwrap_or_else(|e| panic!("mass: {e}"))
            .met()
            .expect("the resolution is met")
            .enclosure();
        let by = tol().eps() / 3.9 * m.surface_area;
        assert!(
            m.volume_lo - by <= want && want <= m.volume_hi + by,
            "VOLUME: [{:e}, {:e}] for {want:e}",
            m.volume_lo,
            m.volume_hi
        );
        let n = (b.faces())
            .filter(|&(f, _)| b.face_surface(f).unwrap().screw().is_some())
            .count();
        if let Some(w) = walls {
            assert_eq!(n, w, "screw walls");
        }
        topo::validate_pseudomanifold(b, body.contacts(), tol())
            .unwrap_or_else(|e| panic!("pseudomanifold: {e:?}"));
        meshed(what, b, want);
        n
    }));
    match caught {
        Ok(n) => format!("ok ({n} screw walls)"),
        Err(p) => {
            let msg = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_default();
            format!("FAILED {}", msg.chars().take(400).collect::<String>())
        }
    }
}

/// Claim 5: a tap through a plate at awkward heights, both hands and poses.
#[test]
fn probe_awkward_heights() {
    let eps = tol().eps();
    let e = eps / P;
    let mut rows: Vec<(String, f64, (f64, f64))> = Vec::new();
    for k in [0.3, 0.9, 1.0, 1.1, 2.0, 5.0, 9.0, 9.9, 10.1, 12.0, 15.0] {
        rows.push((format!("{k} eps past the low end"), 1.0, (k * e, 0.6)));
        rows.push((format!("{k} eps before the low end"), 1.0, (-k * e, 0.6)));
        rows.push((format!("{k} eps past a whole turn"), 1.0, (1.0 + k * e, 0.6)));
    }
    for t in [0.5 * e, 3.0 * e, 12.0 * e, 30.0 * e, 1e-3, 0.01, 0.999, 1.0, 1.001, 2.5] {
        rows.push((format!("a plate {t:e} turns thick"), t, (0.6, 0.6)));
    }
    rows.push(("tool stops inside at the top".into(), 1.0, (0.6, -0.3)));
    rows.push(("tool stops inside at both".into(), 1.0, (-0.2, -0.3)));
    let mut wrong = 0;
    for (pose_name, hand) in [("upright", 1.0), ("leaning", -1.0)] {
        for (what, turns, (below, above)) in &rows {
            let pose = if pose_name == "upright" { Pose::upright() } else { Pose::leaning() };
            let thick = turns * P;
            let past = (below * P, above * P);
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut left = 0.0;
                let (r, general) = run(|| {
                    let (cut, _) = tapped(&pose, (0.37 * P, hand), thick, past);
                    cut
                });
                // The thread inside the plate, by the heights that it has.
                let lo = (-past.0).max(0.0);
                let hi = (thick + past.1).min(thick);
                left = 1.0e-4 * thick - (hi - lo).max(0.0) / P * m6_climb();
                match r {
                    Ok(b) => format!("{} general {general}", check(what, &b, left, None)),
                    Err(e) => format!("refused general {general}: {e}"),
                }
            }));
            let line = caught.unwrap_or_else(|_| "PANICKED in the operation".into());
            if line.contains("FAILED") || line.contains("PANICKED") || line.contains("EMPTY") {
                wrong += 1;
            }
            println!("[{pose_name}] {what}: {}", line.chars().take(520).collect::<String>());
        }
    }
    println!("wrong or panicked: {wrong}");
}

/// Claim 4: results taken on.
#[test]
fn probe_results_taken_on() {
    use topo::{Isometry, Reflection};
    let pose = Pose::upright();
    let (len, over) = (1.3 * P, 0.6 * P);
    let tap = pose.thread((0.37 * P, 1.0), (-over, len + over));
    let plate = pose.plate((0.0, len));
    let (tapped_plate, g) = run(|| topo::subtract(&plate, &tap, tol()));
    let tapped_plate = tapped_plate.unwrap();
    let left = 1.0e-4 * len - 1.3 * m6_climb();
    println!("tapped: {} general {g}", check("tapped", &tapped_plate, left, Some(4)));

    // A second cut, square, through the cut walls.
    let slab = pose.plate((0.4 * P, 0.9 * P));
    let (r, g) = run(|| topo::intersect(&tapped_plate.body, &slab, tol()));
    match r {
        Ok(b) => println!("second cut: {} general {g}", check("second", &b, 1.0e-4 * 0.5 * P - 0.5 * m6_climb(), Some(4))),
        Err(e) => println!("second cut refused general {g}: {e}"),
    }
    let (r, g) = run(|| topo::subtract(&tapped_plate.body, &slab, tol()));
    match r {
        Ok(b) => {
            let n = b.body.solids().count();
            println!("second cut, two pieces: a body of {n} solids, general {g}");
            let at = topo::test_support::pinned_resolution(tol());
            let v = topo::mass_properties(&b.body, tol(), at).map(|x| x.enclosure.volume);
            println!("  its volume {v:?} for {:e}", 1.0e-4 * 0.8 * P - 0.8 * m6_climb());
            meshed("second2", &b.body, 1.0e-4 * 0.8 * P - 0.8 * m6_climb());
            println!("  meshed");
            if std::env::var("RVW_SLOW").is_ok() {
                println!("{}", check("second2", &b, 1.0e-4 * 0.8 * P - 0.8 * m6_climb(), None));
            }
        }
        Err(e) => println!("second cut (two pieces) refused general {g}: {e}"),
    }
    // A third cut of the second's result.
    // A join: a thin bar through the hole, touching nothing.
    let thin = pose.bar(R - DEPTH - 0.5e-3, (-P, 3.0 * P));
    let (r, g) = run(|| topo::union(&tapped_plate.body, &thin, tol()));
    match r {
        Ok(b) => println!("join thin bar: {} general {g}", check("join", &b, left + bar_volume(R - DEPTH - 0.5e-3, 4.0 * P), None)),
        Err(e) => println!("join thin bar refused general {g}: {e}"),
    }
    // The tap put back: the plate again.
    let (r, g) = run(|| topo::union(&tapped_plate.body, &tap, tol()));
    match r {
        Ok(b) => println!("tap put back: {} general {g}", check("back", &b, 1.0e-4 * len + 1.2 * m6_climb(), None)),
        Err(e) => println!("tap put back refused general {g}: {e}"),
    }
    // A move, then a cut in the moved pose.
    let shift = Vec3::new(0.4, -0.3, 0.2);
    let moved = tapped_plate
        .body
        .moved_by(&Isometry::Proper(geom_core::RigidMotion::translation(shift).unwrap()), tol());
    match moved {
        Ok(m) => {
            let there = Pose { o: Point3::origin() + shift, ..Pose::upright() };
            let slab = there.plate((0.4 * P, 0.9 * P));
            let (r, g) = run(|| topo::intersect(&m, &slab, tol()));
            match r {
                Ok(b) => println!("moved then cut: {} general {g}", check("moved", &b, 1.0e-4 * 0.5 * P - 0.5 * m6_climb(), Some(4))),
                Err(e) => println!("moved then cut refused general {g}: {e}"),
            }
        }
        Err(e) => println!("move refused: {e:?}"),
    }
    // A mirror across a square plane (the hand flips), then a cut.
    for (name, at, n) in [
        ("mirror across a square plane", Point3::new(0.0, 0.0, 0.3 * P), Vec3::new(0.0, 0.0, 1.0)),
        ("mirror across a plane along the axis", Point3::new(0.02, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
        ("mirror across a generic plane", Point3::new(0.1, -0.2, 0.4), Vec3::new(1.0, 2.0, 3.0)),
    ] {
        let across = Reflection::across(at, n, tol()).unwrap();
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            match tapped_plate.body.moved_by(&Isometry::Improper(across), tol()) {
                Ok(m) => {
                    let walls = walls_of(&m);
                    let s = walls[0].screw().unwrap();
                    println!("  {name}: climb {:e} rise {:e} axis {:?}", s.screw.climb, s.rise, s.screw.frame.axis());
                    let ((), g) = general_routes_of(|| {
                        topo::validate_geometric(&m, tol()).unwrap_or_else(|e| panic!("validate: {e:?}"));
                    });
                    let res = topo::test_support::pinned_resolution(tol());
                    let v = topo::mass_properties(&m, tol(), res).map(|x| x.enclosure.volume);
                    println!("  {name}: validated, general {}, volume {v:?} for {left:e}", g.len());
                    meshed(name, &m, left);
                    // Cut the image by the image of the slab's planes.
                    let n = n.normalize();
                    let image = |p: Point3<f64>| p - n * (2.0 * (p - at).dot(n));
                    let dir = |d: Vec3<f64>| d - n * (2.0 * d.dot(n));
                    let there = Pose { o: image(Point3::origin()), u: dir(pose.u), v: dir(pose.v), w: dir(pose.w) };
                    // The slab between the images of heights 0.4P and 0.9P: built along +w', from the lower.
                    let slab = there.plate((0.4 * P, 0.9 * P));
                    let (r, g) = run(|| topo::intersect(&m, &slab, tol()));
                    match r {
                        Ok(b) => format!("{} general {g}", check(name, &b, 1.0e-4 * 0.5 * P - 0.5 * m6_climb(), Some(4))),
                        Err(e) => format!("cut of the image refused general {g}: {e}"),
                    }
                }
                Err(e) => format!("mirror refused: {e:?}"),
            }
        }));
        println!("{name}: {}", caught.unwrap_or_else(|_| "PANICKED".into()));
    }
    // STEP.
    match step_export::step_string(&tapped_plate.body, &step_export::StepOptions::default(), tol()) {
        Ok(s) => println!("step: {} B-spline surfaces, {} bytes", s.matches("B_SPLINE_SURFACE_WITH_KNOTS").count(), s.len()),
        Err(e) => println!("step refused: {e}"),
    }
}

/// Claim 6: what is not served.
#[test]
fn probe_refusals() {
    let pose = Pose::upright();
    let thread = pose.thread((0.37 * P, 1.0), (0.0, 2.0 * P));
    let eps = tol().eps();
    let report = |what: &str, r: (Result<BooleanBody<f64>, String>, usize), want: Option<f64>| match r.0 {
        Ok(b) => println!("{what}: BODY general {} {}", r.1, want.map_or(String::new(), |w| check(what, &b, w, None))),
        Err(e) => println!("{what}: refused general {}: {}", r.1, e.chars().take(700).collect::<String>()),
    };
    // A plane along the axis, through the thread.
    let beside = Pose { o: Point3::new(5.0e-3 + 1.0e-3, 0.0, 0.0), ..Pose::upright() };
    report("a parallel plane through the thread", run(|| topo::subtract(&thread, &beside.plate((0.5 * P, 1.5 * P)), tol())), None);
    // A parallel plane clear of the thread by a little, whose square faces are at mid-height.
    for gap in [1.0e-6, 2.0e-8, 1.2e-8, 5.0e-9] {
        let beside = Pose { o: Point3::new(5.0e-3 + R + gap, 0.0, 0.0), ..Pose::upright() };
        report(&format!("a block beside the thread by {gap:e}"), run(|| topo::subtract(&thread, &beside.plate((0.5 * P, 1.5 * P)), tol())), Some(2.0 * m6_climb()));
    }
    // The way through that the bore's refusal names: a little wider, a little thinner.
    for by in [1.0e-6, 30.0 * eps, 12.0 * eps, 5.0 * eps, 0.0, -5.0 * eps, -12.0 * eps] {
        let bar = pose.bar(R + by, (-P, 3.0 * P));
        report(&format!("thread less a bar of the crest + {by:e}"), run(|| topo::subtract(&thread, &bar, tol())), None);
        let bar = pose.bar(R + by, (-P, 3.0 * P));
        report(&format!("bar of the crest + {by:e} less the thread"), run(|| topo::subtract(&bar, &thread, tol())), Some(bar_volume(R + by, 4.0 * P) - 2.0 * m6_climb()));
        let root = R - DEPTH - by;
        let bar = pose.bar(root, (-P, 3.0 * P));
        report(&format!("thread less a bar of the root - {by:e}"), run(|| topo::subtract(&thread, &bar, tol())), Some(2.0 * m6_climb() - bar_volume(root, 2.0 * P)));
    }
    // Two screws.
    let other = pose.thread((0.1 * P, 1.0), (0.5 * P, 1.5 * P));
    report("two screws on one axis", run(|| topo::intersect(&thread, &other, tol())), None);
    let apart = Pose { o: Point3::new(2.0 * R + 1e-4, 0.0, 0.0), ..Pose::upright() };
    report("two screws side by side, clear", run(|| topo::union(&thread, &apart.thread((0.1 * P, -1.0), (0.0, 2.0 * P)), tol())), Some(4.0 * m6_climb()));
    let same = pose.thread((0.37 * P, 1.0), (0.0, 2.0 * P));
    report("a thread and itself", run(|| topo::intersect(&thread, &same, tol())), Some(2.0 * m6_climb()));
}

/// Claim 6: how little is "a little wider", and how far apart two threads must stand.
#[test]
fn probe_how_little() {
    let pose = Pose::upright();
    let thread = pose.thread((0.37 * P, 1.0), (0.0, 2.0 * P));
    let walls = walls_of(&thread);
    for w in &walls {
        let r = w.approx().unwrap().screw_net().unwrap().radii().unwrap();
        println!("radii {r:?}, slack {:e}", w.approx().unwrap().screw_net().unwrap().height_slack());
    }
    let say = |what: String, r: (Result<BooleanBody<f64>, String>, usize), want: f64| match r.0 {
        Ok(b) => println!("{what}: BODY general {} {}", r.1, check(&what, &b, want, None)),
        Err(e) => println!("{what}: refused general {}: {}", r.1, e.chars().take(150).collect::<String>()),
    };
    for by in [2.0e-6, 5.0e-6, 1.0e-5, 3.0e-5, 1.0e-4] {
        let bar = pose.bar(R + by, (-P, 3.0 * P));
        say(format!("bar of the crest + {by:e} less the thread"), run(|| topo::subtract(&bar, &thread, tol())), bar_volume(R + by, 4.0 * P) - 2.0 * m6_climb());
        let root = R - DEPTH - by;
        let bar = pose.bar(root, (-P, 3.0 * P));
        say(format!("thread less a bar of the root - {by:e}"), run(|| topo::subtract(&thread, &bar, tol())), 2.0 * m6_climb() - bar_volume(root, 2.0 * P));
    }
    for gap in [1.0e-4, 1.0e-3, 3.0e-3, 1.0e-2] {
        let apart = Pose { o: Point3::new(2.0 * R + gap, 0.0, 0.0), ..Pose::upright() };
        say(format!("two threads {gap:e} apart, joined"), run(|| topo::union(&thread, &apart.thread((0.1 * P, -1.0), (0.0, 2.0 * P)), tol())), 4.0 * m6_climb());
    }
    for gap in [1.0e-5, 1.0e-4, 1.0e-3] {
        let above = pose.thread((0.1 * P, 1.0), (2.0 * P + gap, 3.0 * P + gap));
        say(format!("two threads end to end, {gap:e} apart"), run(|| topo::union(&thread, &above, tol())), 3.0 * m6_climb());
    }
    // One thread stood on the other's end, flush: a thread in two builds.
    let above = pose.thread((0.37 * P, 1.0), (2.0 * P, 3.0 * P));
    say("two threads end to end, flush".into(), run(|| topo::union(&thread, &above, tol())), 3.0 * m6_climb());
    for gap in [1.0e-6, 1.0e-5, 1.0e-4, 1.0e-3] {
        let beside = Pose { o: Point3::new(5.0e-3 + R + gap, 0.0, 0.0), ..Pose::upright() };
        say(format!("a block beside the thread by {gap:e}, joined"), run(|| topo::union(&thread, &beside.plate((0.5 * P, 1.5 * P)), tol())), 2.0 * m6_climb() + 1.0e-4 * P);
    }
}

/// The mesh at a fine chord against the analytic volume: an oracle that
/// shares nothing with the mass reading.
fn fine(what: &str, body: &AtRestBody<f64>, want: f64) {
    let mesh = mesh::tessellate(body, 2.0e-6, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
    let mut volume = 0.0;
    let mut n = 0;
    for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize] - Point3::origin());
        volume += a.dot(b.cross(c)) / 6.0;
        n += 1;
    }
    println!("{what}: {n} triangles, mesh {volume:.6e} for {want:.6e}, off by {:.2e} of it", (volume - want) / want);
}

#[test]
fn probe_fine_mesh() {
    for (pose, hand, name) in [(Pose::upright(), 1.0, "upright"), (Pose::leaning(), -1.0, "leaning")] {
        let (len, over, room) = (2.37 * P, 0.6 * P, 0.3 * P);
        let tap = pose.thread((0.37 * P, hand), (-over, len + over));
        let (r, _) = run(|| topo::subtract(&pose.plate((0.0, len)), &tap, tol()));
        fine(&format!("{name} tap"), &r.unwrap().body, 1.0e-4 * len - len / P * m6_climb());
        let ring = pose.bar(4.0e-3, (-room, len + room));
        let (die, _) = run(|| topo::subtract(&ring, &tap, tol()));
        let die = die.unwrap();
        let high = len + 2.0 * room;
        fine(&format!("{name} die"), &die.body, bar_volume(4.0e-3, high) - high / P * m6_climb());
        let blank = pose.bar(3.3e-3, (0.0, len));
        let (cut, _) = run(|| topo::subtract(&blank, &die.body, tol()));
        fine(&format!("{name} bar less die"), &cut.unwrap().body, 2.37 * m6_climb());
    }
}

/// Claim 4: a move, then a cut. Which moves does the cut survive?
#[test]
fn probe_moved_then_cut() {
    use topo::Isometry;
    let pose = Pose::upright();
    let (len, over) = (1.3 * P, 0.6 * P);
    let tap = pose.thread((0.37 * P, 1.0), (-over, len + over));
    let plate = pose.plate((0.0, len));
    let (tapped_plate, _) = run(|| topo::subtract(&plate, &tap, tol()));
    let tapped_plate = tapped_plate.unwrap();
    let half = 1.0e-4 * 0.5 * P - 0.5 * m6_climb();
    let left = 1.0e-4 * len - 1.3 * m6_climb();
    for shift in [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.25),
        Vec3::new(0.5, 0.0, 0.0),
        Vec3::new(0.4, -0.3, 0.2),
        Vec3::new(1.0e-3, 2.0e-3, 0.0),
        Vec3::new(0.001_234_567, -0.002_345_678, 0.000_456_789),
    ] {
        let iso = Isometry::Proper(geom_core::RigidMotion::translation(shift).unwrap());
        let there = Pose { o: Point3::origin() + shift, ..Pose::upright() };
        // The cut body moved, then cut again.
        match tapped_plate.body.moved_by(&iso, tol()) {
            Ok(m) => {
                let slab = there.plate((0.4 * P, 0.9 * P));
                let (r, g) = run(|| topo::intersect(&m, &slab, tol()));
                match r {
                    Ok(b) => println!("{shift:?}: cut body moved, cut again: {} general {g}", check("moved", &b, half, Some(4))),
                    Err(e) => println!("{shift:?}: cut body moved, cut again: refused general {g}: {}", e.chars().take(260).collect::<String>()),
                }
                // The same cut, built there: the tapped plate made in place, then cut.
                let (native, _) = run(|| topo::subtract(&there.plate((0.0, len)), &there.thread((0.37 * P, 1.0), (-over, len + over)), tol()));
                match native {
                    Ok(n) => {
                        let (r, g) = run(|| topo::intersect(&n.body, &slab, tol()));
                        match r {
                            Ok(b) => println!("{shift:?}: built there, cut twice: {} general {g}", check("native", &b, half, Some(4))),
                            Err(e) => println!("{shift:?}: built there, cut twice: refused general {g}: {}", e.chars().take(260).collect::<String>()),
                        }
                    }
                    Err(e) => println!("{shift:?}: built there, the first cut refused: {}", e.chars().take(260).collect::<String>()),
                }
            }
            Err(e) => println!("{shift:?}: move refused: {e:?}"),
        }
        // The uncut thread moved, then a first cut.
        match tap.moved_by(&iso, tol()) {
            Ok(t) => {
                let (r, g) = run(|| topo::subtract(&there.plate((0.0, len)), &t, tol()));
                match r {
                    Ok(b) => println!("{shift:?}: thread moved, first cut: {} general {g}", check("moved tap", &b, left, Some(4))),
                    Err(e) => println!("{shift:?}: thread moved, first cut: refused general {g}: {}", e.chars().take(260).collect::<String>()),
                }
            }
            Err(e) => println!("{shift:?}: thread move refused: {e:?}"),
        }
    }
}

/// Claim 4: how often a second square cut of a cut wall refuses, over the
/// heights of the scene and of the cut.
#[test]
fn probe_second_cut_prevalence() {
    let (len, over) = (1.3 * P, 0.6 * P);
    let mut rng = Rng(0xD1B5_4A32_D192_ED03);
    let (mut ok, mut refused, mut wrong) = (0, 0, 0);
    let mut cases: Vec<(Point3<f64>, f64, (f64, f64), bool)> = vec![
        (Point3::new(0.0, 0.0, 0.25), 0.37, (0.4, 0.9), false),
        (Point3::new(0.0, 0.0, 0.0), 0.37, (0.4, 0.9), false),
        (Point3::new(0.0, 0.0, 0.25), 0.37, (0.41, 0.9), false),
        (Point3::new(0.0, 0.0, 0.25), 0.37, (0.4, 0.91), false),
        (Point3::new(0.0, 0.0, 0.25), 0.1, (0.4, 0.9), false),
    ];
    for _ in 0..14 {
        let o = Point3::new(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3), rng.range(-0.3, 0.3));
        let a = rng.range(0.05, 0.6);
        cases.push((o, rng.range(0.0, 1.0), (a, a + rng.range(0.1, 0.6)), false));
    }
    for _ in 0..6 {
        let a = rng.range(0.05, 0.6);
        cases.push((Pose::leaning().o, rng.range(0.0, 1.0), (a, a + rng.range(0.1, 0.6)), true));
    }
    for (o, slide, (a, b), lean) in cases {
        let pose = if lean { Pose::leaning() } else { Pose { o, ..Pose::upright() } };
        let hand = if lean { -1.0 } else { 1.0 };
        let (first, _) = run(|| topo::subtract(&pose.plate((0.0, len)), &pose.thread((slide * P, hand), (-over, len + over)), tol()));
        let Ok(first) = first else {
            println!("{o:?} slide {slide:.3}: the first cut refused");
            continue;
        };
        let slab = pose.plate((a * P, b * P));
        let want = 1.0e-4 * (b - a) * P - (b - a) * m6_climb();
        let (r, g) = run(|| topo::intersect(&first.body, &slab, tol()));
        match r {
            Ok(body) => {
                let c = check("second", &body, want, Some(4));
                if c.starts_with("ok") { ok += 1 } else { wrong += 1 }
                println!("{o:?} lean {lean} slide {slide:.3} slab [{a:.3},{b:.3}]P: {c} general {g}");
            }
            Err(e) => {
                refused += 1;
                println!("{o:?} lean {lean} slide {slide:.3} slab [{a:.3},{b:.3}]P: refused general {g}: {}", e.chars().take(330).collect::<String>());
                // Which edge is it?
                if let Some(at) = e.find("EdgeKey(") {
                    let key: String = e[at..].chars().take_while(|c| *c != ')').collect();
                    for edge in first.body.edge_views() {
                        if format!("{:?}", edge.key()).starts_with(&key) {
                            let c = edge.certified().unwrap();
                            let d: String = format!("{:?}", c.description()).chars().take(200).collect();
                            println!("    the edge: carrier {:?}, {d}", c.carrier().kind());
                        }
                    }
                }
            }
        }
    }
    println!("second cuts: {ok} right, {refused} refused, {wrong} wrong");
}

/// Claim 5: a first cut whose plane stands a whole part of a turn above the
/// thread's start, in scenes whose heights are not exact.
#[test]
fn probe_cut_at_a_knot() {
    let t = Pose::upright().thread((0.37 * P, 1.0), (0.0, 3.0 * P));
    let w = &walls_of(&t)[0];
    let fit = w.spline_chart().unwrap();
    let kv = fit.knot_values_v();
    let vals: Vec<f64> = kv.values().to_vec();
    println!("v knots of a wall of 3 turns: degree {}, {:?}", kv.degree(), vals);
    let (mut ok, mut refused, mut wrong) = (0, 0, 0);
    for o in [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 0.0, 0.25),
        Point3::new(0.0, 0.0, 0.1),
        Point3::new(0.013, -0.021, -0.3),
        Point3::new(0.0, 0.0, 1.0e-3),
    ] {
        for below in [1.0, 2.0, 0.5, 0.25, 0.125, 0.75, 1.0 / 3.0, 0.6, 0.123_456] {
            let pose = Pose { o, ..Pose::upright() };
            let thick = 1.0 * P;
            let past = (below * P, 0.33 * P);
            let (r, g) = run(|| tapped(&pose, (0.37 * P, 1.0), thick, past).0);
            let want = 1.0e-4 * thick - m6_climb();
            match r {
                Ok(b) => {
                    let c = check("knot", &b, want, Some(4));
                    if c.starts_with("ok") { ok += 1 } else { wrong += 1 }
                    println!("z {} plane {below:.4} turns up: {c} general {g}", o.z);
                }
                Err(e) => {
                    refused += 1;
                    println!("z {} plane {below:.4} turns up: refused general {g}: {}", o.z, e.chars().take(300).collect::<String>());
                }
            }
        }
    }
    println!("first cuts: {ok} right, {refused} refused, {wrong} wrong");
}

/// Claim 4: the second cut's refusal, on a grid.
#[test]
fn probe_second_cut_grid() {
    let (len, over) = (1.3 * P, 0.6 * P);
    for o in [Point3::new(0.0, 0.0, 0.25), Pose::leaning().o] {
        for slide in [0.37] {
            let pose = if o.x == 0.0 { Pose { o, ..Pose::upright() } } else { Pose::leaning() };
            let (first, _) = run(|| topo::subtract(&pose.plate((0.0, len)), &pose.thread((slide * P, 1.0), (-over, len + over)), tol()));
            let first = first.unwrap();
            for (a, b) in [(0.4, 0.9), (0.525, 0.65), (0.4625, 0.43125 + 0.3), (0.3, 0.6), (0.9 + 1.0e-8, 1.2)] {
                let slab = pose.plate((a * P, b * P));
                let want = 1.0e-4 * (b - a) * P - (b - a) * m6_climb();
                let (r, g) = run(|| topo::intersect(&first.body, &slab, tol()));
                match r {
                    Ok(body) => println!("z {} slide {slide} slab [{a},{b}]: {} general {g}", o.z, check("second", &body, want, Some(4))),
                    Err(e) => {
                        println!("z {} slide {slide} slab [{a},{b}]: refused general {g}: {}", o.z, e.chars().take(120).collect::<String>());
                        if let Some(at) = e.find("EdgeKey(") {
                            let key: String = e[at + 8..].chars().take_while(|c| *c != ')').collect();
                            if a == 0.4 && slide == 0.37 {
                                println!("    keys look like {:?}; sought {key}", first.body.edge_views().next().map(|e| e.key()));
                            }
                            for edge in first.body.edge_views() {
                                if format!("{:?}", edge.key()).contains(&key) {
                                    let c = edge.certified().unwrap();
                                    let d: String = format!("{:?}", c.description()).chars().take(260).collect();
                                    let (t0, t1) = c.params();
                                    let (p0, p1) = (c.carrier().eval(t0), c.carrier().eval(t1));
                                    println!("    the edge: carrier {:?} from height {:.6} to {:.6} turns over the plate's foot; {d}", c.carrier().kind(), (p0 - o).z / P, (p1 - o).z / P);
                                }
                            }
                        }
                        if let Some(at) = e.find("face: FaceKey(") {
                            let key: String = e[at + 14..].chars().take_while(|c| *c != ')').collect();
                            for (f, _) in slab.faces() {
                                if format!("{f:?}").contains(&key) {
                                    println!("    the face: {:?}", slab.face_surface(f).unwrap());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Claim 5: the unit's own bar less a die, where the thread starts a round
/// part of a turn below the bar's end.
#[test]
fn probe_bar_less_die_round() {
    for (name, pose, hand) in [
        ("upright at z 0.25", Pose { o: Point3::new(0.0, 0.0, 0.25), ..Pose::upright() }, 1.0),
        ("leaning", Pose::leaning(), -1.0),
        ("upright at the origin", Pose::upright(), 1.0),
    ] {
        for over in [1.0, 0.5, 0.25, 0.125, 0.6, 0.3] {
            let (len, room) = (2.0 * P, 0.3 * P);
            let tap = pose.thread((0.37 * P, hand), (-over * P, len + over * P));
            let ring = pose.bar(4.0e-3, (-room, len + room));
            let (die, _) = run(|| topo::subtract(&ring, &tap, tol()));
            let die = match die {
                Ok(d) => d,
                Err(e) => {
                    println!("{name}, thread from {over} turns below: the die refused: {}", e.chars().take(200).collect::<String>());
                    continue;
                }
            };
            let blank = pose.bar(3.3e-3, (0.0, len));
            let (r, g) = run(|| topo::subtract(&blank, &die.body, tol()));
            match r {
                Ok(b) => println!("{name}, thread from {over} turns below: bar less die {} general {g}", check("bar", &b, 2.0 * m6_climb(), Some(4))),
                Err(e) => println!("{name}, thread from {over} turns below: bar less die refused general {g}: {}", e.chars().take(200).collect::<String>()),
            }
        }
    }
}
