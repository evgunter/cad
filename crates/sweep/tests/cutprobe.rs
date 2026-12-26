//! Reviewer's probes of PR 10724. Never merged.
#![allow(clippy::all, clippy::pedantic, dead_code, unused)]
#[path = "screw_walls_cut_square.rs"]
mod screw_walls_cut_square;
#[path = "sections_swept_along_a_screw.rs"]
mod sections_swept_along_a_screw;

use core::f64::consts::{PI, TAU};
use geom::surfaces::screw::general_routes_of;
use geom::{Frame, Surface};
use geom_brep::screw_stand::{ScrewStand, screw_rows_near, screw_stand};
use geom_core::{Band, Point3, Vec3};
use profile::{ConstructedProfile, Open, SketchPlane, Start};
use sections_swept_along_a_screw::{DEPTH, P, R, axis, m6, m6_climb, p2, tol};
use std::time::Instant;
use sweep::{ExtrudeSide, Extrusion, ScrewSection, screw_sweep};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v / n; }
        }
    }
}

#[derive(Clone, Copy)]
struct Pose { o: Point3<f64>, u: Vec3<f64>, v: Vec3<f64>, w: Vec3<f64> }
fn up() -> Pose { Pose { o: Point3::origin(), u: Vec3::new(1.,0.,0.), v: Vec3::new(0.,1.,0.), w: Vec3::new(0.,0.,1.) } }
fn posed(o: Point3<f64>, w: Vec3<f64>) -> Pose {
    let t = if w.x.abs() < 0.8 { Vec3::new(1.,0.,0.) } else { Vec3::new(0.,1.,0.) };
    let u = t.cross(w).normalize();
    Pose { o, u, v: w.cross(u), w }
}
impl Pose {
    fn along(&self, h: f64) -> SketchPlane<f64> { sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.w, tol()) }
    fn square(&self, h: f64) -> SketchPlane<f64> { sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.v, tol()) }
    fn thread(&self, (slide, hand): (f64, f64), (from, to): (f64, f64)) -> AtRestBody<f64> {
        let section = ScrewSection::Around { outline: &m6(slide), plane: self.along(from), axis: axis(0.0) };
        screw_sweep(section, P * hand, (to - from) / P, tol()).unwrap_or_else(|e| panic!("thread {e}")).body
    }
    fn lifted(&self, profile: ConstructedProfile<f64>, height: f64) -> AtRestBody<f64> {
        sweep::extrude(&profile.validate(tol()).unwrap(), Extrusion::Distance { depth: height, side: ExtrudeSide::Along }, tol()).unwrap().body
    }
    fn plate_at(&self, a: f64, (cx, cy): (f64, f64), (from, to): (f64, f64)) -> AtRestBody<f64> {
        let o = Open.at(p2(cx - a, cy - a)).line_to(p2(cx + a, cy - a), tol()).unwrap()
            .line_to(p2(cx + a, cy + a), tol()).unwrap().line_to(p2(cx - a, cy + a), tol()).unwrap().line_to(Start, tol()).unwrap();
        self.lifted(ConstructedProfile::new(self.square(from), vec![o.into()]), to - from)
    }
    fn plate(&self, z: (f64, f64)) -> AtRestBody<f64> { self.plate_at(5.0e-3, (0., 0.), z) }
    fn bar(&self, radius: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
        let round = profile::circle(p2(0.0, 0.0), radius, tol()).unwrap();
        self.lifted(ConstructedProfile::new(self.square(from), vec![round.loop_]), to - from)
    }
    fn local(&self, q: Point3<f64>) -> (f64, f64, f64) { let d = q - self.o; (d.dot(self.u), d.dot(self.v), d.dot(self.w)) }
}
/// The outline's radius at a height, my own.
fn rho(h: f64) -> f64 {
    let t = (h / P).rem_euclid(1.0);
    let lo = R - DEPTH;
    if t <= 0.125 { R } else if t <= 0.4375 { R - DEPTH * (t - 0.125) / 0.3125 } else if t <= 0.6875 { lo } else { lo + DEPTH * (t - 0.6875) / 0.3125 }
}
/// Within the thread that stands on `from`: how far inside its flank, by height or radius.
fn thread_depth(l: (f64, f64, f64), (slide, hand): (f64, f64), from: f64) -> f64 {
    let (r, th) = (l.0.hypot(l.1), l.1.atan2(l.0));
    rho(l.2 - from - slide - hand * P * th / TAU) - r
}
type Mesh = (Vec<[f64; 3]>, Vec<[usize; 3]>);
fn mesh_of(body: &AtRestBody<f64>, d: f64) -> Result<(Mesh, f64, bool), String> {
    let m = mesh::tessellate(body, d, tol()).map_err(|e| format!("mesh: {e}"))?;
    let v: Vec<[f64; 3]> = m.positions.iter().map(|p| [p.x, p.y, p.z]).collect();
    let mut t = vec![]; let mut vol = 0.0;
    let mut open = std::collections::HashMap::<(usize, usize), i64>::new();
    let o = m.positions[0];
    for tri in m.patches.iter().flat_map(|p| &p.triangles) {
        let i = tri.map(|i| i as usize);
        let [a, b, c] = i.map(|i| m.positions[i] - o);
        vol += a.dot(b.cross(c)) / 6.0;
        for (x, y) in [(0, 1), (1, 2), (2, 0)] { *open.entry((i[x], i[y])).or_default() += 1; *open.entry((i[y], i[x])).or_default() -= 1; }
        t.push(i);
    }
    Ok(((v, t), vol, open.values().all(|n| *n == 0)))
}
/// Winding number by solid angles: no kernel code.
fn winding((v, t): &Mesh, q: [f64; 3]) -> f64 {
    let mut s = 0.0;
    for i in t {
        let [a, b, c] = i.map(|k| [v[k][0] - q[0], v[k][1] - q[1], v[k][2] - q[2]]);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (la, lb, lc) = (dot(a, a).sqrt(), dot(b, b).sqrt(), dot(c, c).sqrt());
        let n = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
        s += 2.0 * n.atan2(la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb);
    }
    s / (4.0 * PI)
}
fn screws(b: &topo::Body<f64>) -> usize { b.faces().filter(|&(f, _)| b.face_surface(f).unwrap().screw().is_some()).count() }
/// Everything read of a result, as a line; "BAD" where any of it is wrong.
fn judge(what: &str, r: Result<BooleanResult<f64>, BooleanError>, want: f64, general: &[&'static str]) -> Option<BooleanBody<f64>> {
    match r {
        Err(e) => { println!("{what}: REFUSED {} :: {}", format!("{e:?}").chars().take(90).collect::<String>(), e); None }
        Ok(BooleanResult::Empty) => { println!("{what}: EMPTY want {want:e}"); None }
        Ok(BooleanResult::Body(b)) => {
            let v = topo::validate_geometric(&b.body, tol()).err().map(|e| format!("BAD {e:?}"));
            let p = topo::validate_pseudomanifold(&b.body, b.contacts(), tol()).err().map(|e| format!("BAD {e:?}"));
            let m = topo::mass_properties(&b.body, tol(), topo::test_support::pinned_resolution(tol()));
            let vol = m.map(|m| m.enclosure.volume).map_err(|e| format!("BAD {e}"));
            let mv = mesh_of(&b.body, 2.0e-5).map(|(_, v, c)| (v, c));
            let ok = v.is_none() && p.is_none() && vol.as_ref().is_ok_and(|v| (v - want).abs() <= 4.0 * tol().eps() * 1.0e-3 + 1e-7 * want.abs()) && mv.as_ref().is_ok_and(|(v, c)| *c && (v - want).abs() <= 0.02 * want.abs());
            println!("{what}: {} faces {} screws {} vol {vol:?} want {want:e} mesh {mv:?} {} {} general {general:?}", if ok { "ok" } else { "BAD" }, b.body.faces().count(), screws(&b.body), v.unwrap_or_default().chars().take(300).collect::<String>(), p.unwrap_or_default().chars().take(300).collect::<String>());
            Some(b)
        }
    }
}
fn run(what: &str, want: f64, op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>) -> Option<BooleanBody<f64>> {
    let t = Instant::now();
    let (r, g) = general_routes_of(|| std::panic::catch_unwind(std::panic::AssertUnwindSafe(op)));
    let dt = t.elapsed().as_secs_f64();
    match r { Ok(r) => judge(&format!("{what} [{dt:.2}s]"), r, want, &g), Err(_) => { println!("{what}: BAD PANIC"); None } }
}
fn band() -> Band { Band::new(tol().eps(), 10.0 * tol().eps()).unwrap() }

/// Claim 1: a false "clear" or a wrong row, against sampled points of the stored wall and its description.
#[test]
fn p1_stand_fuzz() {
    let eps = tol().eps();
    let mut rng = Rng(7);
    let mut n = [0usize; 4]; let mut bad = 0;
    for case in 0..40 {
        let far = [0.0, 0.01, 1.0, 50.0][case % 4];
        let pose = posed(Point3::new(rng.range(-far, far), rng.range(-far, far), rng.range(-far, far)), rng.dir());
        let hand = if case % 2 == 0 { 1.0 } else { -1.0 };
        let turns = [0.07, 0.6, 1.0, 2.3][(case / 4) % 4];
        // three kinds of section: a thread, a square wire beside, a twisted off-centre bar
        let body = match case % 3 {
            0 => { let section = ScrewSection::Around { outline: &m6(0.3 * P), plane: pose.along(0.0), axis: axis(0.0) }; screw_sweep(section, P * hand, turns, tol()).map(|s| s.body) }
            1 => {
                let c = profile::circle(p2(5.0e-3, 0.0), 0.4e-3, tol()).unwrap();
                let pr = ConstructedProfile::new(pose.along(0.0), vec![c.loop_]).validate(tol()).unwrap();
                screw_sweep(ScrewSection::Beside { profile: &pr, axis: axis(0.0) }, 2.0 * P * hand, turns, tol()).map(|s| s.body)
            }
            _ => {
                let a = 3.0e-3;
                let o = Open.at(p2(-a, -a)).line_to(p2(a, -a), tol()).unwrap().line_to(p2(a, a), tol()).unwrap().line_to(p2(-a, a), tol()).unwrap().line_to(Start, tol()).unwrap();
                let pr = ConstructedProfile::new(pose.square(0.0), vec![o.into()]).validate(tol()).unwrap();
                screw_sweep(ScrewSection::Across { profile: &pr, at: p2(1.0e-3, 0.4e-3) }, 0.02 * hand, turns.min(1.0), tol()).map(|s| s.body)
            }
        };
        let body = match body { Ok(b) => b, Err(e) => { println!("case {case}: sweep refused {}", format!("{e}").chars().take(120).collect::<String>()); continue } };
        for (f, _) in body.faces() {
            let wall = body.face_surface(f).unwrap();
            let Some(sw) = wall.screw() else { continue };
            let rise = sw.rise;
            let fit = wall.spline_chart().unwrap();
            let end = fit.knot_values_v().domain().1;
            let mut pts = vec![];
            for i in 0..=40 { for j in 0..=60 {
                pts.push(sw.at(i as f64 / 40.0, j as f64 / 60.0 * rise));
                pts.push(fit.eval(i as f64 / 40.0, j as f64 / 60.0 * end));
            } }
            let axis_off = |q: Point3<f64>| (q - pose.o).cross(pose.w).norm();
            let (near, reach) = pts.iter().fold((f64::INFINITY, 0.0f64), |(a, b), p| (a.min(axis_off(*p)), b.max(axis_off(*p))));
            for k in 0..60 {
                let hair = eps * [0.0, 0.5, 2.0, 5.0, 9.0, 11.0, 20.0, 200.0][rng.range(0.0, 8.0) as usize] * if rng.next() < 0.5 { 1.0 } else { -1.0 };
                let other = if k % 2 == 0 {
                    let lean = [0.0, 0.3 * eps / reach, 3.0 * eps / reach, 12.0 * eps / reach, 1e-4, 0.1, 1.5][rng.range(0.0, 7.0) as usize];
                    let w = (pose.w + rng.dir().cross(pose.w) * lean).normalize() * if rng.next() < 0.5 { 1.0 } else { -1.0 };
                    let base = [0.0, rise, rng.range(-0.1, 1.1) * rise][rng.range(0.0, 3.0) as usize];
                    // shift by the lean's own reach so that the crossing is skimmed
                    let shift = [0.0, 1.0, -1.0][rng.range(0.0, 3.0) as usize] * lean * reach;
                    let t = posed(pose.o, w);
                    Surface::Plane { frame: Frame::new(pose.o + pose.w * (base + hair + shift) + t.u * rng.range(-far, far), w, t.u) }
                } else {
                    let lean = [0.0, 0.0, 0.3 * eps / reach, 3.0 * eps / reach, 1e-4, 0.05, 1.5][rng.range(0.0, 7.0) as usize];
                    let side = rng.dir().cross(pose.w);
                    let w = (pose.w + side * lean).normalize();
                    let t = posed(pose.o, w);
                    let off = [0.0, eps, 1e-4, 4.0e-3, 0.02][rng.range(0.0, 5.0) as usize];
                    let radius = ([near, reach, near - off, reach + off, (off - reach).abs(), (off + reach).abs()][rng.range(0.0, 6.0) as usize] + hair).abs().max(1e-5);
                    Surface::Cylinder { frame: Frame::new(pose.o + pose.w * (rise * rng.range(0.0, 1.0)) + t.u * off + w * rng.range(-far, far), w, t.u), radius: geom::Radius::fixture(radius, tol()) }
                };
                let sd = |p: Point3<f64>| match &other {
                    Surface::Plane { frame } => (p - frame.origin()).dot(frame.axis()),
                    Surface::Cylinder { frame, radius } => (p - frame.origin()).cross(frame.axis()).norm() - radius.get(),
                    _ => unreachable!(),
                };
                let (lo, hi) = pts.iter().map(|p| sd(*p)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)));
                match screw_stand(wall, &other, band()).unwrap() {
                    Ok(ScrewStand::Clear) => { n[0] += 1; if lo <= eps && hi >= -eps { bad += 1; println!("BAD clear case {case} {k}: {lo:e} {hi:e}"); } }
                    Ok(ScrewStand::Row { v, end: e }) => {
                        n[1] += 1;
                        for i in 0..=20 { let d = sd(fit.eval(i as f64 / 20.0, v)).abs(); if d > 2.0 * eps + 1e-15 * (far + 1.0) { bad += 1; println!("BAD row case {case} {k}: off {d:e}"); break; } }
                        // every other row is off it by its own height
                        if let Surface::Plane { frame } = &other { for j in 0..=60 { let vv = j as f64 / 60.0 * end; let dh = (vv - v).abs() / end * rise; let d = sd(fit.eval(0.37, vv)).abs(); if (d - dh).abs() > 3.0 * eps + 1e-14 * (far + 1.0) { bad += 1; println!("BAD other row {case} {k} {d:e} {dh:e}"); break; } } }
                    }
                    Ok(ScrewStand::Crosses) => { n[2] += 1; }
                    Err(_) => n[3] += 1,
                }
            }
            // point rows
            for _ in 0..40 {
                let (u, v) = (rng.next(), rng.next() * end);
                let p = fit.eval(u, v) + rng.dir() * (9.9 * eps * rng.next());
                let (a, b) = screw_rows_near(wall, p, band()).unwrap();
                if !(a <= v && v <= b) { bad += 1; println!("BAD rows near {case}: {v} in {a} {b}"); }
            }
        }
    }
    println!("clear {} row {} crosses {} undecided {}; bad {bad}", n[0], n[1], n[2], n[3]);
    assert_eq!(bad, 0);
}

/// Claims 2, 5: awkward heights, by an oracle of my own: winding number of the mesh against the true thread.
fn awkward(quarter: usize) {
    let eps = tol().eps();
    let mut rng = Rng(99 + quarter as u64);
    // heights where a corner of the thread's end passes: slide + corner heights
    let corners = [0.0, 0.125, 0.4375, 0.6875];
    let mut i = 0;
    for (hand, pose) in [(1.0, up()), (-1.0, posed(Point3::new(0.3, -0.2, 0.7), Vec3::new(2., -2., 1.) / 3.0))] {
        for slide in [0.0, 0.1 * P, 0.37 * P] {
            for (k, h) in [0.0, eps, 5.0 * eps, 11.0 * eps, 30.0 * eps, 1.0e-3 * P, 0.02 * P, 0.125 * P, 0.4375 * P, P, P + 11.0 * eps].into_iter().enumerate() {
                for (m, thick) in [0.02 * P, 30.0 * eps, 0.5 * P].into_iter().enumerate() {
                    i += 1;
                    if i % 4 != quarter { continue; }
                    // the tap starts h below the plate and ends k-ish above
                    let above = [0.0, 0.6 * P, 30.0 * eps][(k + m) % 3];
                    let what = format!("hand {hand} slide {:.3} below {h:.3e} thick {thick:.3e} above {above:.3e}", slide / P);
                    let tap = pose.thread((slide, hand), (-h, thick + above));
                    let plate = pose.plate((0.0, thick));
                    let want = 1.0e-4 * thick - thick / P * m6_climb();
                    let Some(b) = run(&what, want, || topo::subtract(&plate, &tap, tol())) else { continue };
                    let Ok((mesh, _, _)) = mesh_of(&b.body, 4.0e-6) else { continue };
                    let mut wrong = 0;
                    for _ in 0..60 {
                        let l = (rng.range(-3.3e-3, 3.3e-3), rng.range(-3.3e-3, 3.3e-3), thick * rng.range(0.1, 0.9));
                        let d = thread_depth(l, (slide, hand), -h);
                        if d.abs() < 3.0e-5 { continue; }
                        let q = pose.o + pose.u * l.0 + pose.v * l.1 + pose.w * l.2;
                        let inside = winding(&mesh, [q.x, q.y, q.z]) > 0.5;
                        if inside != (d < 0.0) { wrong += 1; }
                    }
                    if wrong > 0 { println!("BAD {what}: {wrong} points on the wrong side"); }
                }
            }
        }
    }
}
#[test] fn p2_awkward_0() { awkward(0) }
#[test] fn p2_awkward_1() { awkward(1) }
#[test] fn p2_awkward_2() { awkward(2) }
#[test] fn p2_awkward_3() { awkward(3) }

/// Claim 4: what is done next to a cut wall.
#[test]
fn p4_after() {
    let c = m6_climb() / P;
    for (hand, pose) in [(1.0, up()), (-1.0, posed(Point3::new(0.11, -0.07, 0.05), Vec3::new(2., -2., 1.) / 3.0))] {
        let t = 2.0 * P;
        let tap = pose.thread((0.1 * P, hand), (-0.6 * P, t + 0.6 * P));
        let plate = pose.plate((0.0, t));
        let Some(b) = run("tap", 1.0e-4 * t - c * t, || topo::subtract(&plate, &tap, tol())) else { continue };
        // cut again: above, and at a slot through half its height
        let lid = pose.plate_at(6.0e-3, (0., 0.), (1.3 * P, 3.0 * P));
        let two = run("second cut", (1.0e-4 - c) * 1.3 * P, || topo::subtract(&b.body, &lid, tol()));
        run("second cut, flush with the first", (1.0e-4 - c) * t, || topo::subtract(&b.body, &pose.plate_at(6.0e-3, (0., 0.), (t, 3.0 * P)), tol()));
        // a plane past the cut and in the band of the wall's uncut end
        run("block just past, in band of the uncut end", (1.0e-4 - c) * t, || topo::subtract(&b.body, &pose.plate_at(6.0e-3, (0., 0.), (t + 0.6 * P + 5.0 * tol().eps(), 5.0 * P)), tol()));
        run("block beyond the cut inside the uncut wall", (1.0e-4 - c) * t, || topo::subtract(&b.body, &pose.plate_at(6.0e-3, (0., 0.), (t + 0.3 * P, 5.0 * P)), tol()));
        // the halves joined again
        if let Some(two) = &two {
            let top = run("top half", (1.0e-4 - c) * 0.7 * P, || topo::intersect(&b.body, &lid, tol()));
            if let Some(top) = top { run("halves joined", (1.0e-4 - c) * t, || topo::union(&two.body, &top.body, tol())); }
        }
        run("slot through", 0.0, || topo::subtract(&b.body, &pose.plate_at(1.0e-3, (3.0e-3, 0.0), (0.5 * P, 1.5 * P)), tol()));
        run("the same tap again", (1.0e-4 - c) * t, || topo::subtract(&b.body, &tap, tol()));
        // moved
        let m = geom_core::Affine3::rotation_about_axis(Point3::new(0.1, 0.2, 0.3), Vec3::new(1., 2., 2.) / 3.0, 0.7);
        let iso = topo::Isometry::Proper(geom_core::test_support::rigid(&m, tol()));
        match topo::FinishedBody::moved_by(&b.body, &iso, tol()) {
            Ok(mv) => { let v = topo::validate_geometric(&mv, tol()).is_ok(); println!("moved: valid {v} screws {} mesh {:?}", screws(&mv), mesh_of(&mv, 2e-5).map(|x| (x.1, x.2))); }
            Err(e) => println!("moved: REFUSED {e:?}"),
        }
        let refl = topo::Reflection::across(Point3::new(0.1, -0.2, 0.4), Vec3::new(1.0, 2.0, 3.0), tol()).unwrap();
        match topo::FinishedBody::moved_by(&b.body, &topo::Isometry::Improper(refl), tol()) {
            Ok(mv) => {
                let v = topo::validate_geometric(&mv, tol()).is_ok();
                let cl: Vec<f64> = mv.faces().filter_map(|(f, _)| mv.face_surface(f).unwrap().screw().map(|s| s.screw.climb)).collect();
                println!("mirrored: valid {v} climbs {cl:?} mesh {:?}", mesh_of(&mv, 2e-5).map(|x| (x.1, x.2)));
                // cut the mirror image square to its own axis
                let f = mv.faces().find_map(|(f, _)| mv.face_surface(f).unwrap().screw().map(|s| s.screw.frame)).unwrap();
                let q = Pose { o: f.origin(), u: f.u_ref(), v: f.axis().cross(f.u_ref()), w: f.axis() };
                run("mirror cut", (1.0e-4 - c) * 0.7 * P, || topo::subtract(&mv, &q.plate_at(8.0e-3, (0., 0.), (0.6 * P + 0.7 * P, 5.0 * P)), tol()));
            }
            Err(e) => println!("mirrored: REFUSED {e:?}"),
        }
        match step_export::step_string(&b.body, &step_export::StepOptions::default(), tol()) {
            Ok(s) => {
                println!("step: {} spline walls, header says {}", s.matches("B_SPLINE_SURFACE_WITH_KNOTS").count(), s.contains("screw walls approximated to"));
                match step_import::import_step(&s, &step_import::ImportOptions::default(), tol()) { Ok(i) => println!("step back: ok {}", format!("{i:?}").len()), Err(e) => println!("step back: {}", format!("{e}").chars().take(300).collect::<String>()) }
            }
            Err(e) => println!("step: REFUSED {e}"),
        }
    }
}

/// Claim 6: refusals, and the way through that each names.
#[test]
fn p6_refusals() {
    let pose = up();
    let c = m6_climb() / P;
    let th = pose.thread((0.1 * P, 1.0), (0.0, 2.0 * P));
    let lean = |a: f64| Pose { w: Vec3::new(0.0, -a, 1.0).normalize(), v: Vec3::new(0.0, 1.0, a).normalize(), ..pose };
    run("slanted plane", 0.0, || topo::subtract(&th, &lean(0.1).plate((0.5 * P, 1.5 * P)), tol()));
    run("parallel plane through", 0.0, || topo::subtract(&th, &pose.plate_at(5.0e-3, (6.0e-3, 0.0), (-P, 3.0 * P)), tol()));
    run("parallel plane clear", 2.0 * m6_climb(), || topo::subtract(&th, &pose.plate_at(5.0e-3, (R + 5.0e-3 + 1e-4, 0.0), (-P, 3.0 * P)), tol()));
    run("bore at crest", 0.0, || topo::subtract(&th, &pose.bar(R, (-P, 3.0 * P)), tol()));
    run("bore a little wider than the crest", 0.0, || topo::subtract(&th, &pose.bar(R + 1e-5, (-P, 3.0 * P)), tol()));
    run("bore a little thinner than the root", 2.0 * m6_climb() - 2.0 * P * PI * (R - DEPTH - 1e-5).powi(2), || topo::subtract(&th, &pose.bar(R - DEPTH - 1e-5, (-P, 3.0 * P)), tol()));
    run("shank wider", 2.0 * m6_climb() + PI * (R + 1e-5).powi(2) * P, || topo::union(&th, &pose.bar(R + 1e-5, (2.0 * P, 3.0 * P)), tol()));
    run("shank thinner", 2.0 * m6_climb() + PI * (R - DEPTH - 1e-5).powi(2) * P, || topo::union(&th, &pose.bar(R - DEPTH - 1e-5, (2.0 * P, 3.0 * P)), tol()));
    run("shank wider, overlapping", c * 2.0 * P + (PI * (R + 1e-4).powi(2)) * P - c * 0.5 * P, || topo::union(&th, &pose.bar(R + 1e-4, (1.5 * P, 2.5 * P)), tol()));
    let other = pose.thread((0.4 * P, 1.0), (2.0 * P, 4.0 * P));
    run("two screws end to end", 4.0 * m6_climb(), || topo::union(&th, &other, tol()));
    let far = Pose { o: Point3::new(4.0 * R, 0.0, 0.0), ..pose }.thread((0.4 * P, 1.0), (0.0, 2.0 * P));
    run("two screws apart", 4.0 * m6_climb(), || topo::union(&th, &far, tol()));
    let near = Pose { o: Point3::new(2.0 * R + 1e-4, 0.0, 0.0), ..pose }.thread((0.4 * P, 1.0), (0.0, 2.0 * P));
    run("two screws beside", 4.0 * m6_climb(), || topo::union(&th, &near, tol()));
    // cones: a plate with a countersunk mouth
    let tri = Open.at(p2(0.0, 0.0)).line_to(p2(R + 0.5e-3, 0.0), tol()).unwrap().line_to(p2(0.0, 3.5e-3), tol()).unwrap().line_to(Start, tol()).unwrap();
    let cone = sweep::revolve(&ConstructedProfile::new(pose.along(0.0), vec![tri.into()]).validate(tol()).unwrap(), axis(0.0), sweep::Revolution::Full, tol());
    match cone { Ok(c) => { run("chamfer's cone", 0.0, || topo::subtract(&th, &c.body, tol())); } Err(e) => println!("cone: {e}") }
    let ball = sweep::revolve(&{ let c = Open.at(p2(0.0, 0.0)).line_to(p2(1.0e-3, 0.0), tol()).unwrap().line_to(p2(1.0e-3, 1.0e-3), tol()).unwrap().line_to(p2(0.0, 1.0e-3), tol()).unwrap().line_to(Start, tol()).unwrap(); ConstructedProfile::new(pose.along(0.0), vec![c.into()]).validate(tol()).unwrap() }, axis(0.0), sweep::Revolution::Full, tol());
    println!("cyl by revolve {}", ball.is_ok());
    for k in [0.5, 2.0, 5.0, 9.0, 11.0] { let h = k * tol().eps(); run(&format!("a plane {k} eps past the end"), 2.0 * m6_climb(), || topo::subtract(&th, &pose.plate((2.0 * P + h, 3.0 * P)), tol())); run(&format!("a plane {k} eps inside the end"), 2.0 * m6_climb() - c * h, || topo::subtract(&th, &pose.plate((2.0 * P - h, 3.0 * P)), tol())); }
    // splitting
    run("wide bar joined around", 0.0, || topo::union(&th, &pose.bar(R + 1e-4, (0.5 * P, 1.0 * P)), tol()));
}

/// Springs, twisted and holed bars, partial cuts where a tool covers part of the row.
#[test]
fn p5_other_shapes() {
    let pose = posed(Point3::new(0.02, 0.01, -0.03), Vec3::new(1., 2., 2.) / 3.0);
    for hand in [1.0, -1.0] {
        let c = profile::circle(p2(5.0e-3, 0.0), 0.5e-3, tol()).unwrap();
        let pr = ConstructedProfile::new(pose.along(0.0), vec![c.loop_]).validate(tol()).unwrap();
        for turns in [0.6, 3.0] {
            let climb = 2.0 * P;
            let spring = match screw_sweep(ScrewSection::Beside { profile: &pr, axis: axis(0.0) }, climb * hand, turns, tol()) { Ok(s) => s.body, Err(e) => { println!("spring {turns}: {e}"); continue } };
            let area = PI * 0.25e-6 * TAU * 5.0e-3 / climb;
            for h in [0.3, 0.25 * turns, 0.5 * turns] {
                run(&format!("spring {hand} {turns} cut at {h}"), area * h * climb, || topo::subtract(&spring, &pose.plate_at(9.0e-3, (0., 0.), (h * climb, 20.0 * P)), tol()));
            }
            run("spring kept between", area * 0.2 * climb, || topo::intersect(&spring, &pose.plate_at(9.0e-3, (0., 0.), (0.2 * climb, 0.4 * climb)), tol()));
            run("spring, half plate over part", 0.0, || topo::subtract(&spring, &pose.plate_at(4.0e-3, (4.5e-3, 0.), (0.2 * climb, 0.4 * climb)), tol()));
            run("spring joined with plate", area * 0.3 * climb + 0.5 * P * 324e-6, || topo::union(&topo_body(topo::intersect(&spring, &pose.plate_at(9.0e-3, (0., 0.), (-P, 0.3 * climb)), tol())), &pose.plate_at(9.0e-3, (0., 0.), (-0.5 * P, 0.0)), tol()));
        }
        let sq = |a: f64| { Open.at(p2(-a, -a)).line_to(p2(a, -a), tol()).unwrap().line_to(p2(a, a), tol()).unwrap().line_to(p2(-a, a), tol()).unwrap().line_to(Start, tol()).unwrap() };
        let pr = ConstructedProfile::new(pose.square(0.0), vec![sq(4.0e-3).into(), sq(1.0e-3).into()]).validate(tol()).unwrap();
        let bar = screw_sweep(ScrewSection::Across { profile: &pr, at: p2(1.0e-3, 0.5e-3) }, 0.08 * hand, 0.25, tol()).unwrap().body;
        let q = Pose { o: pose.o + pose.u * 1.0e-3 + pose.v * 0.5e-3, ..pose };
        let cut = run("holed bar cut", 60.0e-6 * 0.013, || topo::subtract(&bar, &q.plate_at(9.0e-3, (0., 0.), (0.013, 0.03)), tol()));
        run("holed bar, a slab out", 60.0e-6 * 0.018, || topo::subtract(&bar, &q.plate_at(9.0e-3, (0., 0.), (0.01, 0.012)), tol()));
        run("holed bar in a plate", 0.002 * 324e-6 + 60.0e-6 * 0.018, || topo::union(&bar, &q.plate_at(9.0e-3, (0., 0.), (0.01, 0.012)), tol()));
    }
    // a thread whose plate is a slab ending over part of it, and a tap in the edge of a plate
    let p = up();
    let tap = p.thread((0.1 * P, 1.0), (-0.6 * P, 1.6 * P));
    run("a tap in a plate's edge", 0.0, || topo::subtract(&p.plate_at(5.0e-3, (4.0e-3, 0.0), (0.0, P)), &tap, tol()));
    run("tap in a two-solid plate far", 1.0e-4 * P - m6_climb(), || topo::subtract(&p.plate((0.0, P)), &tap, tol()));
}
fn topo_body(r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> { match r { Ok(BooleanResult::Body(b)) => b.body, Ok(_) => panic!("empty"), Err(e) => panic!("{e}") } }

/// Claim 9.
#[test]
fn p9_times() {
    for turns in [1.0, 5.0, 10.0, 20.0, 40.0] {
        let len = turns * P;
        let p = up();
        let t = Instant::now(); let tap = p.thread((0.1 * P, 1.0), (-0.6 * P, len + 0.6 * P)); let sweep = t.elapsed().as_secs_f64();
        let (plate, ring) = (p.plate((0.0, len)), p.bar(4.0e-3, (-0.3 * P, len + 0.3 * P)));
        let time = |what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
            let t = Instant::now(); let r = topo::subtract(a, b, tol()); let cut = t.elapsed().as_secs_f64();
            let r = topo_body(r);
            let t = Instant::now(); let v = topo::validate_geometric(&r, tol()).is_ok(); let val = t.elapsed().as_secs_f64();
            let t = Instant::now(); let m = topo::mass_properties(&r, tol(), topo::test_support::pinned_resolution(tol())).is_ok(); let mass = t.elapsed().as_secs_f64();
            let t = Instant::now(); let k = mesh_of(&r, 1e-4).map(|m| m.0.1.len()); let me = t.elapsed().as_secs_f64();
            println!("{turns} turns {what}: boolean {cut:.3} validate {val:.3} {v} mass {mass:.3} {m} mesh {me:.3} {k:?}");
            r
        };
        println!("{turns} turns sweep {sweep:.3}");
        time("tap", &plate, &tap);
        let die = time("die", &ring, &tap);
        time("bar less die", &p.bar(3.3e-3, (0.0, len)), &die);
    }
}

fn short(r: &Result<BooleanResult<f64>, BooleanError>) -> String { match r { Ok(BooleanResult::Body(_)) => "ok".into(), Ok(_) => "empty".into(), Err(e) => format!("{e:?}").chars().take(170).collect() } }
/// Planes all along a thread: which heights refuse.
fn scan(hand: f64, pose: Pose, name: &str, slide: f64, turns: f64) {
    let th = pose.thread((slide, hand), (0.0, turns * P));
    let c = m6_climb() / P;
    let (mut n, mut refused, mut wrong) = (0, 0, 0);
    let mut why = std::collections::BTreeMap::<String, Vec<f64>>::new();
    for k in 1..48 {
        let h = turns * P * k as f64 / 48.0;
        for (op, want) in [("cut", c * h), ("collar", c * (turns * P - 0.25 * P) + 0.25 * P * PI * (R + 1e-4f64).powi(2))] {
            if op == "collar" && h + 0.25 * P > turns * P - 1e-6 { continue; }
            n += 1;
            let r = if op == "cut" { topo::subtract(&th, &pose.plate((h, (turns + 1.0) * P)), tol()) } else { topo::union(&th, &pose.bar(R + 1e-4, (h, h + 0.25 * P)), tol()) };
            match &r {
                Ok(BooleanResult::Body(b)) => {
                    let v = topo::mass_properties(&b.body, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume).unwrap_or(f64::NAN);
                    if !((v - want).abs() <= 1e-6 * want) { wrong += 1; println!("BAD {name} {op} at {}: {v:e} for {want:e}", h / P); }
                }
                _ => { refused += 1; why.entry(format!("{op} {}", short(&r))).or_default().push((h / P * 1000.0).round() / 1000.0); }
            }
        }
    }
    println!("scan {name}: {n} asked, {refused} refused, {wrong} wrong");
    for (w, h) in why { println!("   {w} at {h:?}"); }
}
#[test] fn s1_a() { scan(1.0, up(), "right upright 0.1 of 2 turns", 0.1 * P, 2.0) }
#[test] fn s1_b() { scan(-1.0, posed(Point3::new(0.11, -0.07, 0.05), Vec3::new(2., -2., 1.) / 3.0), "left leaning 0.1 of 2 turns", 0.1 * P, 2.0) }
#[test] fn s1_c() { scan(1.0, up(), "right upright 0.4 of 3 turns", 0.4 * P, 3.0) }
#[test] fn s1_d() { scan(1.0, posed(Point3::new(1.0, 2.0, -3.0), Vec3::new(1., 2., 2.) / 3.0), "right leaning, metres off, 0.7 of 1.3 turns", 0.7 * P, 1.3) }

fn spring_of(pose: Pose, round: bool, hand: f64, turns: f64) -> AtRestBody<f64> {
    let l = if round { profile::circle(p2(5.0e-3, 0.0), 0.5e-3, tol()).unwrap().loop_ } else {
        let a = 0.5e-3; let x = 5.0e-3;
        Open.at(p2(x - a, -a)).line_to(p2(x + a, -a), tol()).unwrap().line_to(p2(x + a, a), tol()).unwrap().line_to(p2(x - a, a), tol()).unwrap().line_to(Start, tol()).unwrap().into() };
    let pr = ConstructedProfile::new(pose.along(0.0), vec![l]).validate(tol()).unwrap();
    screw_sweep(ScrewSection::Beside { profile: &pr, axis: axis(0.0) }, 2.0 * P * hand, turns, tol()).unwrap().body
}
fn springs(round: bool, turns: f64) {
    let area = if round { PI * 0.25e-6 } else { 1.0e-6 } * TAU * 5.0e-3 / (2.0 * P);
    for (n, pose) in [("upright", up()), ("leaning", posed(Point3::new(0.02, 0.01, -0.03), Vec3::new(1., 2., 2.) / 3.0))] {
        let s = spring_of(pose, round, 1.0, turns);
        for f in [0.31, 0.5, 0.77] {
            let h = f * turns * 2.0 * P;
            run(&format!("spring round {round} {n} {turns} turns cut at {f}"), area * h, || topo::subtract(&s, &pose.plate_at(9.0e-3, (0., 0.), (h, 20.0 * P)), tol()));
        }
    }
}
#[test] fn s2_round_1() { springs(true, 1.0) }
#[test] fn s2_round_3() { springs(true, 3.0) }
#[test] fn s2_square_1() { springs(false, 1.0) }
#[test] fn s2_square_3() { springs(false, 3.0) }

#[test]
fn s3_step() {
    let back = |what: &str, b: &topo::AtRestBody<f64>| {
        let s = step_export::step_string(b, &step_export::StepOptions::default(), tol()).unwrap();
        match step_import::import_step(&s, &step_import::ImportOptions::default(), tol()) { Ok(_) => println!("{what}: read back"), Err(e) => println!("{what}: NOT READ BACK {}", format!("{e}").chars().take(300).collect::<String>()) }
    };
    let p = up();
    let th = p.thread((0.1 * P, 1.0), (0.0, 2.0 * P));
    back("thread, uncut", &th);
    back("spring, uncut", &spring_of(p, false, 1.0, 1.0));
    back("thread cut at 1.3", &topo_body(topo::subtract(&th, &p.plate((1.3 * P, 3.0 * P)), tol())));
    back("plate tapped", &topo_body(topo::subtract(&p.plate((0.0, P)), &p.thread((0.1 * P, 1.0), (-0.6 * P, 1.6 * P)), tol())));
}

fn tap_of(pts: &[(f64, f64)], what: &str, area: f64) {
    for (n, pose) in [("upright", up()), ("leaning", posed(Point3::new(0.02, 0.01, -0.03), Vec3::new(1., 2., 2.) / 3.0))] {
        for hand in [1.0, -1.0] {
            let mut path = Open.at(p2(pts[0].0, pts[0].1)).line_to(p2(pts[1].0, pts[1].1), tol()).unwrap();
            for &(x, y) in &pts[2..] { path = path.line_to(p2(x, y), tol()).unwrap(); }
            let o = path.end(tol()).unwrap().chain;
            let tap = match screw_sweep(ScrewSection::Around { outline: &o, plane: pose.along(-0.6 * P), axis: axis(0.0) }, P * hand, 2.2, tol()) { Ok(s) => s.body, Err(e) => { println!("{what}: sweep refused {e}"); return } };
            run(&format!("{what} {n} {hand}"), (1.0e-4 - area) * P, || topo::subtract(&pose.plate((0.0, P)), &tap, tol()));
        }
    }
}
#[test]
fn s5_shapes() {
    let r = R - 0.4e-3;
    tap_of(&[(R, 0.0), (R, 0.5 * P), (r, 0.5 * P), (r, P), (R, P)], "square thread", PI * 0.5 * (R * R + r * r));
    tap_of(&[(R, 0.0), (r, 0.9 * P), (R, P)], "buttress", PI * (R * R + R * r + r * r) / 3.0);
}

#[test]
fn s6_far_and_plain() {
    for far in [1.0, 100.0] {
        let pose = posed(Point3::new(far, -0.7 * far, 0.3 * far), Vec3::new(1., 2., 2.) / 3.0);
        let r = std::panic::catch_unwind(|| {
            let tap = pose.thread((0.1 * P, 1.0), (-0.6 * P, 3.6 * P));
            run(&format!("tap {far} m off"), 3.0 * (1.0e-4 * P - m6_climb()), || topo::subtract(&pose.plate((0.0, 3.0 * P)), &tap, tol()));
        });
        if r.is_err() { println!("{far}: the scene itself refused"); }
    }
    let thin = up().plate((0.0, 30.0 * tol().eps()));
    println!("a plain plate 30 eps thick: {:?}", topo::mass_properties(&thin, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume).map_err(|e| e.to_string()));
    let holed = topo_body(topo::subtract(&thin, &up().bar(R, (-P, P)), tol()));
    println!("the same with a plain bore: {:?}", topo::mass_properties(&holed, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume).map_err(|e| e.to_string()));
}

/// Is the thread itself sound at this tolerance, before any cut?
#[test]
fn s7_bare_thread() {
    let say = |what: String, b: &AtRestBody<f64>| {
        let v = topo::validate_geometric(b, tol()).err().map(|e| (e.len(), format!("{:?}", e[0]).chars().take(230).collect::<String>()));
        let p = topo::validate_pseudomanifold(b, &topo::ContactRecords::default(), tol()).err().map(|e| e.len());
        println!("{what}: geometric {v:?} census {p:?}");
    };
    for (n, pose) in [("upright", up()), ("leaning", posed(Point3::new(0.11, -0.07, 0.05), Vec3::new(2., -2., 1.) / 3.0))] {
        for slide in [0.0, 0.1, 0.7] { for turns in [1.0, 1.4, 2.2] { for hand in [1.0, -1.0] {
            say(format!("eps {:e} bare {n} slide {slide} {turns} turns hand {hand}", tol().eps()), &pose.thread((slide * P, hand), (0.0, turns * P)));
        } } }
        let th = pose.thread((0.1 * P, 1.0), (0.0, 2.0 * P));
        for h in [0.6, 1.0, 1.3] {
            match topo::subtract(&th, &pose.plate((h * P, 3.0 * P)), tol()) { Ok(BooleanResult::Body(b)) => say(format!("cut {n} at {h}"), &b.body), r => println!("cut {n} at {h}: {}", short(&r)) }
        }
        match topo::subtract(&pose.plate((0.0, P)), &pose.thread((0.1 * P, 1.0), (-0.6 * P, 1.6 * P)), tol()) { Ok(BooleanResult::Body(b)) => say(format!("tapped {n}"), &b.body), r => println!("tapped {n}: {}", short(&r)) }
    }
}

/// Heights at a knot of the wall, a hair off one, and anywhere.
#[test]
fn s8_knots() {
    let mut rng = Rng(5);
    for (n, pose, hand) in [("right upright", up(), 1.0), ("left leaning", posed(Point3::new(0.11, -0.07, 0.05), Vec3::new(2., -2., 1.) / 3.0), -1.0), ("left upright", up(), -1.0), ("right leaning", posed(Point3::new(0.11, -0.07, 0.05), Vec3::new(2., -2., 1.) / 3.0), 1.0)] {
        let turns = 2.0;
        let th = pose.thread((0.1 * P, hand), (0.0, turns * P));
        let wall = th.faces().map(|(f, _)| th.face_surface(f).unwrap()).find(|s| s.screw().is_some()).unwrap();
        let kv = wall.spline_chart().unwrap().knot_values_v();
        let (end, mut ks) = (kv.domain().1, kv.values().to_vec());
        ks.dedup();
        let hs: Vec<f64> = ks[1..ks.len() - 1].iter().map(|k| k / end * turns * P).collect();
        println!("{n}: {} spans in {turns} turns, first heights {:?} of a climb", ks.len() - 1, hs.iter().take(4).map(|h| h / P).collect::<Vec<_>>());
        let mut ask = |what: &str, hs: Vec<f64>| {
            let (mut no, mut m) = (0, 0);
            for h in &hs { m += 1; if topo::subtract(&th, &pose.plate((*h, 3.0 * P)), tol()).is_err() { no += 1; } }
            println!("   {what}: {no} of {m} refused");
        };
        ask("at a knot", hs.iter().copied().step_by(2).take(16).collect());
        for by in [1.0, 10.0, 100.0, 1000.0] { ask(&format!("{by} eps past a knot"), hs.iter().step_by(2).take(16).map(|h| h + by * tol().eps()).collect()); }
        ask("between two knots, midway", hs.windows(2).step_by(2).take(16).map(|w| 0.5 * (w[0] + w[1])).collect());
        ask("anywhere", (0..24).map(|_| rng.range(0.05, 1.95) * P).collect());
    }
}
#[test]
fn s9_step_spring() {
    let p = up();
    let s = spring_of(p, false, 1.0, 1.0);
    let c = topo_body(topo::subtract(&s, &p.plate_at(9.0e-3, (0., 0.), (0.62 * P, 20.0 * P)), tol()));
    for (n, b) in [("spring uncut", &s), ("spring cut", &c)] {
        let t = step_export::step_string(b, &step_export::StepOptions::default(), tol()).unwrap();
        match step_import::import_step(&t, &step_import::ImportOptions::default(), tol()) { Ok(_) => println!("{n}: read back"), Err(e) => println!("{n}: NOT READ BACK {}", format!("{e}").chars().take(300).collect::<String>()) }
    }
}
/// Which way through a strut's moved statement is ever taken.
#[test]
fn s10_first_stage_split() {
    let p = up();
    let tap = p.thread((0.1 * P, 1.0), (-0.6 * P, 1.6 * P));
    let r = topo::subtract(&p.plate((0.0, P)), &tap, tol());
    println!("{}", short(&r));
}
