//! Review probes of PR 12428 (never merged).
#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports)]

use core::f64::consts::{PI, TAU};
use std::collections::HashMap;

use geom::Surface;
use geom_core::{Band, Decide, Point2, Point3, Tol, Vec2, Vec3};
use profile::{ConstructedProfile, PlanarChain, SketchPlane, Start, ValidatedProfile, start};
use sweep::{
    ExtrudeSide, Extrusion, RevolveAxis, ScrewExtent, ScrewSeam, ScrewSection, ScrewSweepError,
    ScrewSwept, screw_sweep,
};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult, SolidContainment};

const R: f64 = 3.0e-3;
const P: f64 = 1.0e-3;
const DEPTH: f64 = 0.541_265_877e-3;

fn tol() -> Tol {
    Tol::witness()
}
fn p2(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}
fn axis(x: f64) -> RevolveAxis<f64> {
    RevolveAxis {
        origin: p2(x, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}
fn outline(at: &[(f64, f64)]) -> PlanarChain<f64> {
    let mut path = start(p2(at[0].0, at[0].1))
        .line_to(p2(at[1].0, at[1].1), tol())
        .unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    path.end(tol()).unwrap().chain
}
fn polygon(at: &[(f64, f64)], plane: SketchPlane<f64>) -> ValidatedProfile<f64> {
    let mut path = start(p2(at[0].0, at[0].1))
        .line_to(p2(at[1].0, at[1].1), tol())
        .unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    ConstructedProfile::new(plane, vec![path.line_to(Start, tol()).unwrap().into()])
        .validate(tol())
        .unwrap()
}

/// A thread's shape: crest radius, root radius, pitch, and the four shares of
/// the pitch (crest, flank down, root, flank up).
#[derive(Clone, Copy, Debug)]
struct Shape {
    crest: f64,
    root: f64,
    pitch: f64,
    /// ends of crest, first flank, root as shares of the pitch
    f: [f64; 3],
}
const M6: Shape = Shape {
    crest: R,
    root: R - DEPTH,
    pitch: P,
    f: [0.125, 0.4375, 0.6875],
};
impl Shape {
    fn pts(self, slide: f64) -> Vec<(f64, f64)> {
        let at = |r: f64, h: f64| (r, (slide + h) * self.pitch);
        vec![
            at(self.crest, 0.0),
            at(self.crest, self.f[0]),
            at(self.root, self.f[1]),
            at(self.root, self.f[2]),
            at(self.crest, 1.0),
        ]
    }
    /// The radius of the profile at the share `f` of a pitch past the crest's start.
    fn rho(self, f: f64) -> f64 {
        let f = f.rem_euclid(1.0);
        let [a, b, c] = self.f;
        if f <= a {
            self.crest
        } else if f <= b {
            self.crest + (self.root - self.crest) * (f - a) / (b - a)
        } else if f <= c {
            self.root
        } else {
            self.root + (self.crest - self.root) * (f - c) / (1.0 - c)
        }
    }
    /// Volume of one pitch inside a bar of radius `cap`: my own integral of pi*min(rho,cap)^2.
    fn within(self, cap: f64) -> f64 {
        let n = 200_000;
        let mut s = 0.0;
        for k in 0..n {
            let f = (f64::from(k) + 0.5) / f64::from(n);
            let r = self.rho(f).min(cap);
            s += PI * r * r;
        }
        s * self.pitch / f64::from(n)
    }
    /// Lateral area of one pitch: crest+root cylinders and the two helicoid flanks (numerical).
    fn wall_area(self) -> f64 {
        let [a, b, c] = self.f;
        let p = self.pitch;
        let cyl = TAU * (self.crest * a + self.root * (c - b)) * p;
        // flank: r from r1 to r2 while z changes by dz: X(s,th) = (r cos th, r sin th, z(s) + p th/2pi)
        let flank = |dz: f64| {
            let n = 100_000;
            let (r1, r2) = (self.crest, self.root);
            let dr = r2 - r1;
            let mut s = 0.0;
            for k in 0..n {
                let t = (f64::from(k) + 0.5) / f64::from(n);
                let r = r1 + dr * t;
                // Xs = (dr, 0, dz) in the local (radial, tangential, axial) frame; Xth = (0, r, p/2pi)
                let h = p / TAU;
                let cx = 0.0 * h - dz * r;
                let cy = dz * 0.0 - dr * h;
                let cz = dr * r;
                s += (cx * cx + cy * cy + cz * cz).sqrt();
            }
            s / f64::from(n) * TAU
        };
        // the falling flank rises dz>0 while r falls; the rising flank rises dz>0 while r grows:
        // with hand they differ in sign of cy only (squared), so equal shape per dz.
        cyl + flank((b - a) * p) + flank((1.0 - c) * p)
    }
}

struct Pose {
    o: Point3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
    w: Vec3<f64>,
}
impl Pose {
    fn upright() -> Self {
        Self {
            o: Point3::origin(),
            u: Vec3::new(1.0, 0.0, 0.0),
            v: Vec3::new(0.0, 1.0, 0.0),
            w: Vec3::new(0.0, 0.0, 1.0),
        }
    }
    fn leaning() -> Self {
        Self {
            o: Point3::new(0.11, -0.07, 0.05),
            u: Vec3::new(2.0, 1.0, -2.0) / 3.0,
            v: Vec3::new(1.0, 2.0, 2.0) / 3.0,
            w: Vec3::new(2.0, -2.0, 1.0) / 3.0,
        }
    }
    /// Far from the origin, leaning another way.
    fn far() -> Self {
        Self {
            o: Point3::new(3.7, -12.3, 8.1),
            u: Vec3::new(3.0, 4.0, 0.0) / 5.0,
            v: Vec3::new(-4.0, 3.0, 0.0) / 5.0,
            w: Vec3::new(0.0, 0.0, 1.0),
        }
    }
    fn at(&self, r: f64, th: f64, h: f64) -> Point3<f64> {
        self.o + self.u * (r * th.cos()) + self.v * (r * th.sin()) + self.w * h
    }
    fn along(&self, h: f64) -> SketchPlane<f64> {
        sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.w, tol())
    }
    fn square(&self, h: f64) -> SketchPlane<f64> {
        sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.v, tol())
    }
    fn swept(
        &self,
        shape: Shape,
        (slide, hand): (f64, f64),
        (from, turns): (f64, f64),
    ) -> Result<ScrewSwept<f64>, ScrewSweepError> {
        let chain = outline(&shape.pts(slide));
        let section = ScrewSection::Around {
            outline: &chain,
            plane: self.along(from),
            axis: axis(0.0),
        };
        screw_sweep(section, hand * shape.pitch, ScrewExtent::Turns(turns), tol())
    }
    fn thread(&self, shape: Shape, start: (f64, f64), span: (f64, f64)) -> AtRestBody<f64> {
        self.swept(shape, start, span)
            .unwrap_or_else(|e| panic!("{e}"))
            .body
    }
    fn lifted(&self, profile: ConstructedProfile<f64>, height: f64) -> AtRestBody<f64> {
        let along = Extrusion::straight(height, ExtrudeSide::Along);
        sweep::extrude(&profile.validate(tol()).unwrap(), along, tol())
            .unwrap()
            .body
    }
    fn plate_at(&self, (cx, cy, a): (f64, f64, f64), (from, to): (f64, f64)) -> AtRestBody<f64> {
        let outline = start(p2(cx - a, cy - a))
            .line_to(p2(cx + a, cy - a), tol())
            .unwrap()
            .line_to(p2(cx + a, cy + a), tol())
            .unwrap()
            .line_to(p2(cx - a, cy + a), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        self.lifted(
            ConstructedProfile::new(self.square(from), vec![outline.into()]),
            to - from,
        )
    }
    fn plate(&self, span: (f64, f64)) -> AtRestBody<f64> {
        self.plate_at((0.0, 0.0, 5.0e-3), span)
    }
    fn bar(&self, radius: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
        let round = profile::circle(p2(0.0, 0.0), radius, tol()).unwrap();
        self.lifted(
            ConstructedProfile::new(self.square(from), vec![round.loop_]),
            to - from,
        )
    }
}

fn bar_volume(radius: f64, height: f64) -> f64 {
    PI * radius * radius * height
}

fn says(body: &AtRestBody<f64>, q: Point3<f64>) -> Result<SolidContainment, String> {
    let solid = body.solids().next().unwrap().0;
    let faces = topo::SolidFaces::of(body, solid).unwrap();
    let band = Band::linear(tol()).unwrap();
    topo::point_in_solid_faces(&faces, q, band, tol()).map_err(|e| format!("{e:?}"))
}

/// Everything I check of a body: tier 3, solids, volume bracket vs `want`, mesh closed and near,
/// a STEP string. Returns (lo, hi, area) or the first complaint.
fn checked(what: &str, body: &AtRestBody<f64>, want: f64, solids: usize) -> Result<(f64, f64, f64), String> {
    topo::validate_geometric(body, tol()).map_err(|e| format!("{what}: tier3 {e:?}"))?;
    if body.solids().count() != solids {
        return Err(format!("{what}: {} solids", body.solids().count()));
    }
    let at = topo::test_support::pinned_resolution(tol());
    let measured = topo::mass_properties(body, tol(), at)
        .map_err(|e| format!("{what}: mass {e}"))?
        .met()
        .map_err(|_| format!("{what}: resolution unmet"))?
        .enclosure();
    let (lo, hi) = measured.volume.ok_or(format!("{what}: no volume"))?.pair();
    if !(lo <= want * (1.0 + 1e-9) && want * (1.0 - 1e-9) <= hi) {
        return Err(format!(
            "{what}: VOLUME bracket [{lo:e}, {hi:e}] misses {want:e} (rel {:e} / {:e})",
            (lo - want) / want,
            (hi - want) / want
        ));
    }
    let mesh = mesh::tessellate(body, 1.0e-4, tol()).map_err(|e| format!("{what}: mesh {e}"))?;
    let mut open: HashMap<(u32, u32), i64> = HashMap::new();
    let mut volume = 0.0;
    for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize] - Point3::origin());
        volume += a.dot(b.cross(c)) / 6.0;
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            *open.entry((t[i], t[j])).or_default() += 1;
            *open.entry((t[j], t[i])).or_default() -= 1;
        }
    }
    if open.is_empty() || !open.values().all(|n| *n == 0) {
        return Err(format!("{what}: mesh open"));
    }
    if (volume - want).abs() > 0.05 * want.abs() {
        return Err(format!("{what}: mesh volume {volume:e} for {want:e}"));
    }
    let step = step_export::step_string(body, &step_export::StepOptions::default(), tol())
        .map_err(|e| format!("{what}: step {e}"))?;
    if !step.contains("MANIFOLD_SOLID_BREP") && !step.contains("CLOSED_SHELL") {
        return Err(format!("{what}: step has no shell"));
    }
    Ok((lo, hi, measured.surface_area))
}

fn short(e: &impl core::fmt::Display) -> String {
    let s = e.to_string();
    s.chars().take(700).collect()
}

fn op(r: Result<BooleanResult<f64>, BooleanError>) -> Result<BooleanBody<f64>, String> {
    match r {
        Ok(BooleanResult::Body(b)) => Ok(b),
        Ok(BooleanResult::Empty) => Err("EMPTY".into()),
        Err(e) => Err(format!("refused: {}", short(&e))),
    }
}

/// Which walls are cylinders: (radius, ALONG?) per wall.
fn cylinders(swept: &ScrewSwept<f64>) -> Vec<Option<f64>> {
    (swept.walls.iter().flatten().flatten())
        .map(|&face| match swept.body.face_surface(face).unwrap() {
            Surface::Cylinder { radius, .. } => Some(radius.get()),
            _ => None,
        })
        .collect()
}

// ------------------------------------------------------------------ claim 3

/// Points near the crest's and root's cylinders of a bare thread, against the closed form.
#[test]
fn p3_points_near_a_threads_cylinders() {
    let eps = tol().eps();
    let mut wrong = Vec::new();
    let mut tally: HashMap<String, u32> = HashMap::new();
    for (pose, hand, turns, slide) in [
        (Pose::upright(), 1.0, 3.3, 0.1),
        (Pose::leaning(), -1.0, 2.6, 0.7),
        (Pose::far(), 1.0, 6.2, 0.37),
    ] {
        let body = pose.thread(M6, (slide, hand), (0.0, turns));
        // Which way the section turns: try both, by deep points.
        let share = |s: f64, th: f64, h: f64| (h / P - slide - s * hand * th / TAU).rem_euclid(1.0);
        let mut sign = None;
        for s in [1.0, -1.0] {
            let mut ok = true;
            for k in 0..60 {
                let th = 0.37 + 1.618 * f64::from(k);
                let h = (0.31 + 0.035 * f64::from(k)) * P;
                let r = R - 0.5 * DEPTH;
                let rho = M6.rho(share(s, th, h));
                if (rho - r).abs() < 0.05 * DEPTH {
                    continue;
                }
                let got = says(&body, pose.at(r, th, h));
                let want = if r < rho { SolidContainment::In } else { SolidContainment::Out };
                ok &= got == Ok(want);
            }
            if ok {
                assert!(sign.is_none());
                sign = Some(s);
            }
        }
        let s = sign.expect("one way of turning fits the deep points");
        let mut n = 0u32;
        for k in 0..260u32 {
            let th = 0.11 + 2.399_963 * f64::from(k);
            let h = (0.07 + (turns - 0.14) * (f64::from(k) * 0.618_034).fract()) * P;
            let f = share(s, th, h);
            let rho = M6.rho(f);
            let [a, b, c] = M6.f;
            // margin from the faces' boundaries, as a share of the pitch
            let m = 0.01;
            let on_crest = f > m && f < a - m;
            let off_crest = f > a + m && f < 1.0 - m;
            let on_root = f > b + m && f < c - m;
            let off_root = f < b - m || f > c + m;
            for (base, on, off, name) in [(R, on_crest, off_crest, "crest"), (R - DEPTH, on_root, off_root, "root")] {
                for kk in [-300.0, -30.0, -8.0, -4.0, -1.5, -0.4, 0.0, 0.4, 1.5, 4.0, 8.0, 30.0, 300.0] {
                    let r = base + kk * eps;
                    let got = says(&body, pose.at(r, th, h));
                    n += 1;
                    let key;
                    if on {
                        // true distance to the boundary is |kk| eps
                        let truth = if kk < 0.0 { SolidContainment::In } else { SolidContainment::Out };
                        let bad = match &got {
                            Ok(SolidContainment::OnBoundary) => kk.abs() > 10.5,
                            Ok(g) => *g != truth || kk.abs() < 0.9,
                            Err(_) => kk.abs() > 10.5 || kk == 0.0,
                        };
                        key = format!("{name} on k={kk} -> {}", got.as_ref().map(|g| format!("{g:?}")).unwrap_or("Err".into()));
                        if bad {
                            wrong.push(format!("ON {name} hand {hand} th {th:.3} h/P {:.4} k {kk}: {got:?}", h / P));
                        }
                    } else if off {
                        // the face is not here: the profile is at rho
                        if (rho - r).abs() < 20.0 * eps + 1e-9 {
                            continue;
                        }
                        let truth = if r < rho { SolidContainment::In } else { SolidContainment::Out };
                        key = format!("{name} off k={kk} -> {}", match &got { Ok(g) if *g == truth => "right".to_string(), Ok(g) => format!("WRONG {g:?}"), Err(_) => "Err".into() });
                        if matches!(&got, Ok(g) if *g != truth) {
                            wrong.push(format!("OFF {name} hand {hand} th {th:.3} h/P {:.4} k {kk}: {got:?} for {truth:?}", h / P));
                        }
                    } else {
                        continue;
                    }
                    *tally.entry(key).or_default() += 1;
                }
            }
        }
        eprintln!("pose done, {n} points");
    }
    let mut keys: Vec<_> = tally.into_iter().collect();
    keys.sort();
    for (k, v) in keys {
        eprintln!("{v:5}  {k}");
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong[..wrong.len().min(40)].join("\n"));
}

/// Points beside the boundary of a crest: within a few tolerances of its edge, on the cylinder
/// and in band of it. Prints what is said; fails only on a decided answer that is wrong by more
/// than the band.
#[test]
fn p3_points_beside_a_crests_edge() {
    let eps = tol().eps();
    let pose = Pose::upright();
    let (slide, turns) = (0.1, 3.3);
    let body = pose.thread(M6, (slide, 1.0), (0.0, turns));
    // find the sign as above with one deep probe
    let mut tally: HashMap<String, u32> = HashMap::new();
    for s in [1.0, -1.0] {
        // crest's upper edge is at share a = 0.125: h = (slide + a + s th/TAU) P
        let probe = pose.at(R - 0.5 * DEPTH, 1.0, (slide + 0.06 + s * 1.0 / TAU + 1.0) * P);
        if says(&body, probe) != Ok(SolidContainment::In) {
            continue;
        }
        for k in 0..40u32 {
            let th = 0.2 + 0.77 * f64::from(k);
            let turn = 1.0 + f64::from(k % 2);
            for along in [-30.0, -3.0, -0.5, 0.0, 0.5, 3.0, 30.0] {
                // along > 0: past the crest's edge, onto the flank side (foot outside the face)
                let h = (slide + 0.125 + s * th.rem_euclid(TAU) / TAU + turn) * P + along * eps;
                if h > (turns - 0.02) * P {
                    continue;
                }
                for kk in [-3.0, 0.0, 3.0] {
                    let got = says(&body, pose.at(R + kk * eps, th, h));
                    let g = got.as_ref().map(|g| format!("{g:?}")).unwrap_or("Err".into());
                    *tally.entry(format!("along {along:6} off {kk:4}: {g}")).or_default() += 1;
                }
            }
        }
    }
    let mut keys: Vec<_> = tally.into_iter().collect();
    keys.sort();
    for (k, v) in keys {
        eprintln!("{v:5}  {k}");
    }
}

/// Cylinder faces that are no thread's: a half cylinder, a boss on a block, a blind bore, a
/// through bore. Points in band of the cylinder where the face is not.
#[test]
fn p3_points_near_other_cylinders() {
    let eps = tol().eps();
    let pose = Pose::leaning();
    let r = 2.0e-3;
    let mut wrong = Vec::new();
    let mut tally: HashMap<String, u32> = HashMap::new();
    let mut ask = |name: &str, body: &AtRestBody<f64>, q: Point3<f64>, truth: Option<SolidContainment>, tally: &mut HashMap<String, u32>, wrong: &mut Vec<String>| {
        let got = says(body, q);
        let g = got.as_ref().map(|g| format!("{g:?}")).unwrap_or("Err".into());
        *tally.entry(format!("{name}: {g} (truth {truth:?})")).or_default() += 1;
        if let (Ok(g), Some(t)) = (&got, truth) {
            if *g != t {
                wrong.push(format!("{name}: {q:?} said {g:?} for {t:?}"));
            }
        }
    };
    // 1. half cylinder: bar ∩ plate covering x in [0, 5mm]
    let bar = pose.bar(r, (0.0, 4.0e-3));
    let half = op(topo::intersect(&bar, &pose.plate_at((5.0e-3, 0.0, 5.0e-3), (-1.0e-3, 5.0e-3)), tol())).unwrap().body;
    // 2. boss on a block: plate ∪ bar standing on it
    let boss = op(topo::union(&pose.plate((-2.0e-3, 0.0)), &bar, tol())).unwrap().body;
    // 3. blind bore: plate [0, 6mm] less bar [2mm, 8mm]
    let blind = op(topo::subtract(&pose.plate((0.0, 6.0e-3)), &pose.bar(r, (2.0e-3, 8.0e-3)), tol())).unwrap().body;
    // 4. through bore
    let bore = op(topo::subtract(&pose.plate((0.0, 3.0e-3)), &pose.bar(r, (-1.0e-3, 4.0e-3)), tol())).unwrap().body;
    for kk in [-8.0, -4.0, -1.5, 0.0, 1.5, 4.0, 8.0] {
        let rr = r + kk * eps;
        for j in 0..24 {
            let th = 0.13 + TAU * f64::from(j) / 24.0;
            let x = th.cos();
            let band = kk.abs() < 10.5;
            let decided = |inside: bool| if inside { SolidContainment::In } else { SolidContainment::Out };
            // half: face where x > 0. Where x < 0 (clear by 0.2) the point is outside.
            if x < -0.2 {
                ask("half, off the face", &half, pose.at(rr, th, 2.0e-3), Some(SolidContainment::Out), &mut tally, &mut wrong);
            } else if x > 0.2 {
                let t = if kk == 0.0 { Some(SolidContainment::OnBoundary) } else { None };
                ask(&format!("half, on the face k={kk}"), &half, pose.at(rr, th, 2.0e-3), t, &mut tally, &mut wrong);
            }
            // boss: below the plate's top (h in (-2mm, 0)) the cylinder goes on inside the plate: In.
            ask("boss, cylinder inside the block", &boss, pose.at(rr, th, -1.0e-3), Some(SolidContainment::In), &mut tally, &mut wrong);
            // boss: above the bar's top: Out.
            ask("boss, cylinder past the top", &boss, pose.at(rr, th, 5.0e-3), Some(SolidContainment::Out), &mut tally, &mut wrong);
            // blind: below the bore's floor (h = 1mm): In. 
            ask("blind, cylinder below the floor", &blind, pose.at(rr, th, 1.0e-3), Some(SolidContainment::In), &mut tally, &mut wrong);
            // blind: above the plate's top: Out
            ask("blind, cylinder above the plate", &blind, pose.at(rr, th, 7.0e-3), Some(SolidContainment::Out), &mut tally, &mut wrong);
            // bore: inside the plate on the wall
            let t = if kk == 0.0 { Some(SolidContainment::OnBoundary) } else { None };
            ask(&format!("bore, on the wall k={kk}"), &bore, pose.at(rr, th, 1.5e-3), t, &mut tally, &mut wrong);
            let _ = (band, decided);
            // blind: near the floor's rim: a few eps below the floor, on the cylinder
            for dz in [-30.0, -3.0, 3.0, 30.0] {
                let t = if dz < -10.5 { Some(SolidContainment::In) } else { None };
                ask(&format!("blind, rim dz={dz} k={kk}"), &blind, pose.at(rr, th, 2.0e-3 + dz * eps), t, &mut tally, &mut wrong);
            }
        }
    }
    let mut keys: Vec<_> = tally.into_iter().collect();
    keys.sort();
    for (k, v) in keys {
        eprintln!("{v:5}  {k}");
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong[..wrong.len().min(40)].join("\n"));
}

// ------------------------------------------------------------------ claim 2

fn try_section(what: &str, plane: SketchPlane<f64>, ax: RevolveAxis<f64>, pts: &[(f64, f64)], climb: f64, turns: f64) -> String {
    let pts2 = pts.to_vec();
    let Ok(chain) = std::panic::catch_unwind(move || outline(&pts2)) else {
        return format!("{what}: the outline itself is refused by the sketch");
    };
    let section = ScrewSection::Around { outline: &chain, plane, axis: ax };
    match screw_sweep(section, climb, ScrewExtent::Turns(turns), tol()) {
        Ok(swept) => {
            let c = cylinders(&swept);
            let seams: Vec<usize> = swept.seams.iter().flatten().map(|s| s.edges().len()).collect();
            let v = topo::validate_geometric(&swept.body, tol()).map(|_| "tier3 ok".to_string()).unwrap_or_else(|e| format!("TIER3 {}", short(&format!("{e:?}"))));
            format!("{what}: cylinders {c:?} seams {seams:?} {v}")
        }
        Err(e) => format!("{what}: refused: {}", short(&e)),
    }
}

#[test]
fn p2_which_sides_are_cylinders() {
    let low = R - DEPTH;
    let pose = Pose::leaning();
    let pl = || pose.along(0.0);
    let m6 = |s: f64| M6.pts(s);
    let mut out = Vec::new();
    out.push(try_section("plain m6", pl(), axis(0.0), &m6(0.1), P, 1.6));
    // the axis moved in the sketch: x = 1mm; section moved with it
    let moved: Vec<_> = m6(0.1).iter().map(|&(x, y)| (x + 1.0e-3, y)).collect();
    out.push(try_section("axis at x=1mm", pl(), axis(1.0e-3), &moved, P, 1.6));
    // axis at x = 0.1 (not representable sums): R + 0.1
    let moved: Vec<_> = m6(0.1).iter().map(|&(x, y)| (x + 0.1, y)).collect();
    out.push(try_section("axis at x=0.1", pl(), axis(0.1), &moved, P, 1.6));
    // the axis direction scaled: (0, 2), (0, 0.3)
    for d in [2.0, 0.3, -1.0] {
        let ax = RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(0.0, d) };
        out.push(try_section(&format!("axis dir (0,{d})"), pl(), ax, &m6(0.1), P, 1.6));
    }
    // the sketch turned by a quarter: axis along x; section (h, -r)?? try both sides
    for side in [1.0, -1.0] {
        let ax = RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(1.0, 0.0) };
        let turned: Vec<_> = m6(0.1).iter().map(|&(r, h)| (h, side * r)).collect();
        out.push(try_section(&format!("axis along x, side {side}"), pl(), ax, &turned, P, 1.6));
    }
    // the sketch turned by 45 degrees exactly: axis (1,1); point (r,h) -> (h + r, h - r) (scaled by sqrt2)
    {
        let ax = RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(1.0, 1.0) };
        let s = 0.5_f64.sqrt();
        let turned: Vec<_> = m6(0.1).iter().map(|&(r, h)| ((h + r) * s, (h - r) * s)).collect();
        out.push(try_section("axis (1,1), rounded coords", pl(), ax, &turned, P, 1.6));
        // exactly representable: coordinates in units where sums are exact (dyadic)
        let d = |x: f64| (x * 1048576.0).round() / 1048576.0;
        let pts = [(d(3.0e-3), d(0.1e-3)), (d(3.0e-3), d(0.225e-3)), (d(2.46e-3), d(0.5375e-3)), (d(2.46e-3), d(0.7875e-3))];
        let mut t: Vec<_> = pts.iter().map(|&(r, h)| (h + r, h - r)).collect();
        t.push((d(0.1e-3) + 1.0e-3 * 0.0 + d(3.0e-3) + 0.0, 0.0)); // placeholder replaced below
        t.pop();
        out.push(format!("(axis (1,1) dyadic: skipped closing point: needs climb along (1,1))"));
        let _ = t;
    }
    // 3-4-5 turned frame: axis (0.6, 0.8): side (0.3,0.4)*t is parallel by the author's numbers, not exactly in f64
    {
        let ax = RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(0.6, 0.8) };
        let turned: Vec<_> = m6(0.1).iter().map(|&(r, h)| (0.6 * h + 0.8 * r, 0.8 * h - 0.6 * r)).collect();
        out.push(try_section("axis (0.6,0.8)", pl(), ax, &turned, P, 1.6));
        let ax = RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(3.0, 4.0) };
        // r, h in exact multiples of 2^-20 m * 5 so that the products are exact
        let q = |x: f64| (x * 1048576.0 / 5.0).round() * 5.0 / 1048576.0;
        let turned: Vec<_> = m6(0.1).iter().map(|&(r, h)| ((3.0 * q(h) + 4.0 * q(r)) / 5.0, (4.0 * q(h) - 3.0 * q(r)) / 5.0)).collect();
        out.push(try_section("axis (3,4), dyadic coords", pl(), ax, &turned, P, 1.6));
    }
    // a side on the axis: outline from the axis out
    out.push(try_section("crest one ulp in", pl(), axis(0.0), &[(R, 0.1 * P), (R.next_down(), 0.225 * P), (low, 0.5375 * P), (low, 0.7875 * P), (R, 1.1 * P)], P, 1.6));
    // two sides in one line
    out.push(try_section("two in a line", pl(), axis(0.0), &[(R, 0.1 * P), (R, 0.16 * P), (R, 0.225 * P), (low, 0.5375 * P), (low, 0.7875 * P), (R, 1.1 * P)], P, 1.6));
    // two sides parted by a tiny step
    for step in [1.0e-12, 1.0e-9, 1.0e-7, 1.0e-5] {
        out.push(try_section(&format!("step {step:e}"), pl(), axis(0.0), &[(R, 0.1 * P), (R, 0.16 * P), (R - step, 0.16 * P), (R - step, 0.225 * P), (low, 0.5375 * P), (low, 0.7875 * P), (R, 1.1 * P)], P, 1.6));
    }
    // three in a line with the middle leaning by an ulp
    out.push(try_section("middle leans", pl(), axis(0.0), &[(R, 0.1 * P), (R, 0.14 * P), (R.next_down(), 0.18 * P), (R.next_down(), 0.225 * P), (low, 0.5375 * P), (low, 0.7875 * P), (R, 1.1 * P)], P, 1.6));
    // a crest that is the whole pitch but for a thin groove: crest 0.9 P
    out.push(try_section("wide crest", pl(), axis(0.0), &[(R, 0.0), (R, 0.9 * P), (low, 0.93 * P), (low, 0.97 * P), (R, P)], P, 2.3));
    // crest and root only, flanks square to the axis (a square thread)
    out.push(try_section("square thread", pl(), axis(0.0), &[(R, 0.0), (R, 0.5 * P), (low, 0.5 * P), (low, P), (R, P)], P, 2.3));
    // left hand, many turns
    out.push(try_section("left 20", pl(), axis(0.0), &m6(0.3), -P, 20.0));
    // a coarse lead: climb 6 mm (lead angle steep), multi-start-like
    let coarse = Shape { crest: R, root: low, pitch: 6.0e-3, f: [0.125, 0.4375, 0.6875] };
    out.push(try_section("lead 6mm", pl(), axis(0.0), &coarse.pts(0.1), 6.0e-3, 1.3));
    // tiny part of a turn
    out.push(try_section("0.05 turn", pl(), axis(0.0), &m6(0.1), P, 0.05));
    for line in &out {
        eprintln!("{line}");
    }
}

// ------------------------------------------------------------------ claim 1, 4

#[test]
fn p1_bolts_against_my_closed_forms() {
    let eps = tol().eps();
    let mut report = Vec::new();
    let shapes = [
        ("M6x1", M6),
        ("M3x0.5", Shape { crest: 1.5e-3, root: 1.5e-3 - 0.5 * DEPTH, pitch: 0.5e-3, f: [0.125, 0.4375, 0.6875] }),
        ("M12x1.75", Shape { crest: 6.0e-3, root: 6.0e-3 - 1.75 * DEPTH, pitch: 1.75e-3, f: [0.125, 0.4375, 0.6875] }),
        ("skew", Shape { crest: 4.0e-3, root: 3.1e-3, pitch: 1.3e-3, f: [0.31, 0.47, 0.53] }),
    ];
    let poses = [("up", Pose::upright()), ("lean", Pose::leaning()), ("far", Pose::far())];
    let mut n = 0;
    for (si, (sname, shape)) in shapes.iter().enumerate() {
        for (pi, (pname, pose)) in poses.iter().enumerate() {
            let hand = if (si + pi) % 2 == 0 { 1.0 } else { -1.0 };
            let turns = [1.0, 2.35, 1.6, 3.0][(si + 2 * pi) % 4];
            let slide = [0.1, 0.0, 0.7, 0.451][(si + pi) % 4];
            let what = format!("{sname} {pname} hand {hand} turns {turns} slide {slide}");
            let thread = pose.thread(*shape, (slide, hand), (0.0, turns));
            let len = turns * shape.pitch;
            let per = shape.within(1.0);
            // bare thread
            n += 1;
            match checked(&format!("{what}: bare"), &thread, turns * per, 1) {
                Ok((lo, hi, area)) => {
                    let wall = turns * shape.wall_area() + 2.0 * per / shape.pitch;
                    report.push(format!("{what}: bare ok, width {:.2e} rel, area {:.6e} vs mine {:.6e} (rel {:.1e})", (hi - lo) / (turns * per), area, wall, (area - wall) / wall));
                }
                Err(e) => report.push(format!("!! {e}")),
            }
            // shank of the crest's own radius on its far end, then a head
            let (foot, top) = (len + 0.7 * shape.crest, len + 1.1 * shape.crest);
            let mut bodies: Vec<(String, Result<BooleanBody<f64>, String>, f64)> = Vec::new();
            let shanked = op(topo::union(&thread, &pose.bar(shape.crest, (len, foot)), tol()));
            let v_sh = turns * per + bar_volume(shape.crest, foot - len);
            if let Ok(b) = &shanked {
                let head = op(topo::union(&b.body, &pose.bar(1.6 * shape.crest, (foot, top)), tol()));
                bodies.push(("head".into(), head, v_sh + bar_volume(1.6 * shape.crest, top - foot)));
            }
            bodies.push(("shank".into(), shanked, v_sh));
            // shank on the near end (below)
            let under = op(topo::union(&pose.bar(shape.crest, (-0.5 * shape.crest, 0.0)), &thread, tol()));
            bodies.push(("shank under".into(), under, turns * per + bar_volume(shape.crest, 0.5 * shape.crest)));
            // shank of the root's radius on the end
            let thin = op(topo::union(&thread, &pose.bar(shape.root, (len, foot)), tol()));
            bodies.push(("root shank".into(), thin, turns * per + bar_volume(shape.root, foot - len)));
            // cylinders a little wider / thinner than the crest, by 2 um and 50 um, on the end
            for d in [2.0e-6, -2.0e-6, 50.0e-6, -50.0e-6] {
                let r = shape.crest + d;
                let j = op(topo::union(&thread, &pose.bar(r, (len, foot)), tol()));
                bodies.push((format!("shank {d:+e}"), j, turns * per + bar_volume(r, foot - len)));
            }
            // cut by a plane at a height away from vertices
            for hcut in [0.3, 0.77] {
                let h = hcut * turns;
                let over = pose.plate((h * shape.pitch, (turns + 0.6) * shape.pitch));
                bodies.push((format!("cut below {hcut}"), op(topo::subtract(&thread, &over, tol())), h * per));
                bodies.push((format!("cut above {hcut}"), op(topo::intersect(&thread, &over, tol())), (turns - h) * per));
            }
            // a nut: a ring less the thread (tap), and a rod turned down by a die-like sleeve
            let wide = shape.crest + 1.0e-3;
            let (a, b) = (0.23 * len, 0.81 * len);
            let ring = pose.bar(wide, (a, b));
            let nut = op(topo::subtract(&ring, &thread, tol()));
            bodies.push(("nut".into(), nut, bar_volume(wide, b - a) - (b - a) / shape.pitch * per));
            // thread ∩ bar thinner than the crest (turned down): within(cap)
            for cap in [shape.crest - 0.3 * (shape.crest - shape.root), shape.crest - 2.0e-6, shape.root + 2.0e-6] {
                let turned = op(topo::intersect(&thread, &pose.bar(cap, (-1.0e-3, len + 1.0e-3)), tol()));
                bodies.push((format!("turned to {:+e} of crest", cap - shape.crest), turned, turns * shape.within(cap)));
            }
            for (name, made, want) in bodies {
                n += 1;
                match made {
                    Ok(b) => match checked(&format!("{what}: {name}"), &b.body, want, 1) {
                        Ok((lo, hi, _)) => report.push(format!("{what}: {name} ok, width {:.2e}", (hi - lo) / want)),
                        Err(e) => report.push(format!("!! {e}")),
                    },
                    Err(e) => report.push(format!("{what}: {name} -- {e}")),
                }
            }
        }
    }
    for line in &report {
        eprintln!("{line}");
    }
    eprintln!("{n} bodies asked, eps {eps:e}");
    let bad: Vec<_> = report.iter().filter(|l| l.starts_with("!!")).collect();
    assert!(bad.is_empty(), "{} wrong bodies", bad.len());
}

// ------------------------------------------------------------------ claim 6

/// The heights of the 2-valent vertices on the thread (in pitches).
fn cut_heights(thread: &AtRestBody<f64>, pose: &Pose, pitch: f64, turns: f64) -> Vec<f64> {
    let mut found: Vec<_> = (thread.vertex_points())
        .map(|(_, p)| (p - pose.o).dot(pose.w) / pitch)
        .filter(|h| (1e-3..turns - 1e-3).contains(h))
        .collect();
    found.sort_by(f64::total_cmp);
    found
}

#[test]
fn p6_a_plane_near_a_vertex_and_the_move_that_is_told() {
    let eps = tol().eps();
    let turns = 2.0;
    let mut lines = Vec::new();
    let mut wrong = 0;
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let thread = pose.thread(M6, (0.1, hand), (0.0, turns));
        let cuts = cut_heights(&thread, &pose, P, turns);
        lines.push(format!("vertices at {cuts:?}"));
        let per = M6.within(1.0);
        for &c in &[cuts[0], cuts[cuts.len() / 2]] {
            for off in [0.0, 0.3, 1.0, 2.0, 5.0, 9.0, 10.0, 10.4, 10.6, 11.0, 12.0] {
                for side in [-1.0, 1.0] {
                    let try_at = |h: f64| {
                        let over = pose.plate((h * P, (turns + 0.6) * P));
                        [
                            (op(topo::subtract(&thread, &over, tol())), h * per),
                            (op(topo::intersect(&thread, &over, tol())), (turns - h) * per),
                        ]
                    };
                    let h = c + side * off * eps / P;
                    for (i, (made, want)) in try_at(h).into_iter().enumerate() {
                        match made {
                            Ok(b) => match checked("cut", &b.body, want, 1) {
                                Ok(_) => lines.push(format!("hand {hand} v {c:.4} off {:+} [{i}]: built ok", side * off)),
                                Err(e) => {
                                    wrong += 1;
                                    lines.push(format!("!! hand {hand} v {c:.4} off {:+} [{i}]: {e}", side * off));
                                }
                            },
                            Err(e) => {
                                let thread_vertex = e.contains("a thread's edge has a vertex");
                                // the band's larger number, as the message gives it?
                                lines.push(format!("hand {hand} v {c:.4} off {:+} [{i}]: {} {}", side * off, if thread_vertex { "THREAD-VERTEX" } else { "OTHER" }, e));
                                // Move by three times the larger number of the band: the band is
                                // (zero*rise, 1.05*escalate); try 3 * 1.05 * 10 eps, both ways.
                                for dir in [-1.0, 1.0] {
                                    let moved = h + dir * 3.0 * 1.05 * 10.0 * eps / P;
                                    let (m, w) = try_at(moved).into_iter().nth(i).unwrap();
                                    match m {
                                        Ok(b) => match checked("moved", &b.body, w, 1) {
                                            Ok(_) => lines.push(format!("    moved {dir:+}: built ok")),
                                            Err(e) => {
                                                wrong += 1;
                                                lines.push(format!("!!  moved {dir:+}: {e}"));
                                            }
                                        },
                                        Err(e) => lines.push(format!("    MOVED {dir:+} STILL REFUSED: {e}")),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for l in &lines {
        eprintln!("{l}");
    }
    assert_eq!(wrong, 0);
}

/// A block that stands clear of the thread, beside it, with a face at the height of a vertex;
/// and one that touches nothing of the vertex though its plane passes through it.
#[test]
fn p6_a_face_whose_plane_passes_a_vertex_far_from_it() {
    let eps = tol().eps();
    let turns = 2.0;
    let pose = Pose::upright();
    let thread = pose.thread(M6, (0.1, 1.0), (0.0, turns));
    let cuts = cut_heights(&thread, &pose, P, turns);
    let c = cuts[0];
    let mut lines = Vec::new();
    for off in [0.0, 3.0, 50.0] {
        let h = (c * P) + off * eps;
        // a block 20 mm away, its top at the vertex's height
        let away = pose.plate_at((20.0e-3, 0.0, 2.0e-3), (h - 1.0e-3, h));
        lines.push(format!("off {off}: union with a block 20mm away: {}", op(topo::union(&thread, &away, tol())).map(|b| format!("built, {} solids", b.body.solids().count())).unwrap_or_else(|e| e)));
        lines.push(format!("off {off}: subtract a block 20mm away: {}", op(topo::subtract(&thread, &away, tol())).map(|b| format!("built, {} solids", b.body.solids().count())).unwrap_or_else(|e| e)));
        // a plate cut from the other end: its far face is at the vertex's height but it is the
        // near face that cuts? No: a plate whose BOTTOM is far below and whose top is at h cuts there.
        // A lengthwise plane: a plate square to u through the axis? (not square to the axis: refused anyway)
    }
    // A plate whose two faces are both clear but whose SIDE plane passes through a vertex: find a vertex point.
    let vp: Vec<_> = thread.vertex_points().map(|(_, p)| p).filter(|p| { let h = p.z / P; (1e-3..turns - 1e-3).contains(&h) }).collect();
    let v = vp[0];
    lines.push(format!("a vertex at {v:?}"));
    // plate square to the axis, cutting at 0.8 turns (clear of vertices by height), whose side plane x = v.x + d
    for d in [0.0, 3.0 * eps, 50.0 * eps] {
        // a square of half-width a centred so that its -x side is at v.x + d: cx - a = v.x + d
        let a = 6.0e-3;
        let over = pose.plate_at((v.x + d + a, 0.0, a), (0.8 * P, 2.6 * P));
        lines.push(format!("side plane {d:e} from a vertex (a half-cut, not square: expect some refusal): {}", op(topo::subtract(&thread, &over, tol())).map(|_| "built".to_string()).unwrap_or_else(|e| e)));
    }
    for l in &lines {
        eprintln!("{l}");
    }
}

// ------------------------------------------------------------------ claim 4/8

#[test]
fn p4_the_brackets_of_bare_threads() {
    let eps = tol().eps();
    let pose = Pose::upright();
    let mut bad = 0;
    for (name, shape) in [
        ("M6", M6),
        ("M3", Shape { crest: 1.5e-3, root: 1.5e-3 - 0.5 * DEPTH, pitch: 0.5e-3, f: [0.125, 0.4375, 0.6875] }),
        ("M12", Shape { crest: 6.0e-3, root: 6.0e-3 - 1.75 * DEPTH, pitch: 1.75e-3, f: [0.125, 0.4375, 0.6875] }),
        ("square-ish", Shape { crest: 5.0e-3, root: 4.0e-3, pitch: 2.0e-3, f: [0.4, 0.5, 0.9] }),
    ] {
        for (turns, hand) in [(1.0, 1.0), (2.7, -1.0), (7.3, 1.0), (20.0, -1.0)] {
            if eps < 1e-10 && turns > 8.0 {
                continue;
            }
            let swept = match pose.swept(shape, (0.1, hand), (0.0, turns)) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("{name} {turns}: sweep refused {}", short(&e));
                    continue;
                }
            };
            let at = topo::test_support::pinned_resolution(tol());
            let m = match topo::mass_properties(&swept.body, tol(), at) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("{name} {turns}: mass refused {}", short(&e));
                    continue;
                }
            };
            let Ok(met) = m.met() else {
                eprintln!("{name} {turns}: unmet");
                continue;
            };
            let enc = met.enclosure();
            let want = turns * shape.within(1.0);
            let (lo, hi) = enc.volume.unwrap().pair();
            let area_true = turns * shape.wall_area() + 2.0 * shape.within(1.0) / shape.pitch;
            let inside = lo <= want * (1.0 + 2e-10) && want * (1.0 - 2e-10) <= hi;
            if !inside {
                bad += 1;
            }
            eprintln!(
                "{name} turns {turns}: vol {} width/V {:.2e} (true-lo)/V {:.2e} (hi-true)/V {:.2e}; width/(eps*A) {:.3}; area {:.8e} true {:.8e} rel {:.2e}",
                if inside { "in" } else { "!!OUT" },
                (hi - lo) / want,
                (want - lo) / want,
                (hi - want) / want,
                (hi - lo) / (eps * enc.surface_area),
                enc.surface_area,
                area_true,
                (enc.surface_area - area_true) / area_true,
            );
        }
    }
    assert_eq!(bad, 0);
}

// ------------------------------------------------------------------ claim 5

/// The unit's bound, word for word (`topo/src/props/quad_lane.rs`, `carrier_metric_length`,
/// the `Curve3::Nurbs` arm), at f64.
fn unit_bound(c: &geom::NurbsCurve3<f64>, t0: f64, t1: f64) -> f64 {
    let knots = c.knot_values();
    let met = (knots.locate(t0)).zip(knots.locate(t1));
    let controls = met.map_or(c.control(), |(a, b)| {
        let first = a.0.span().index().min(b.0.span().index());
        let last = a.1.span().index().max(b.1.span().index());
        &c.control()[first - knots.degree()..=last]
    });
    controls.windows(2).map(|w| w[0].distance(w[1])).sum()
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

#[test]
fn p5_the_length_bound_over_random_splines() {
    let mut rng = Lcg(0x5eed_1234);
    let mut worst = 0.0_f64; // walked / bound, must stay <= 1
    let mut breaks = Vec::new();
    let mut cases = 0;
    for trial in 0..400 {
        let degree = 1 + (rng.next() * 5.0) as usize;
        let spans = 1 + (rng.next() * 12.0) as usize;
        // interior breakpoints with random multiplicity
        let mut knots: Vec<f64> = vec![0.0; degree + 1];
        let mut x = 0.0;
        let mut breakpoints = vec![0.0];
        for _ in 1..spans {
            x += 0.1 + rng.next();
            let m = 1 + (rng.next() * rng.next() * (degree as f64)) as usize;
            for _ in 0..m.min(degree) {
                knots.push(x);
            }
            breakpoints.push(x);
        }
        x += 0.1 + rng.next();
        breakpoints.push(x);
        knots.extend(core::iter::repeat_n(x, degree + 1));
        let Ok(kv) = geom_core::spline::KnotVector::clamped(knots.clone(), degree) else {
            continue;
        };
        let n = kv.control_count();
        let rational = trial % 2 == 1;
        let control: Vec<Point3<f64>> = (0..n)
            .map(|_| Point3::new(rng.next() * 4.0 - 2.0, rng.next() * 4.0 - 2.0, rng.next() * 4.0 - 2.0))
            .collect();
        let weights: Vec<f64> = (0..n).map(|_| if rational { 0.05 + 8.0 * rng.next() * rng.next() } else { 1.0 }).collect();
        let Ok(c) = geom::NurbsCurve3::new(kv, control, weights) else {
            continue;
        };
        let (d0, d1) = (breakpoints[0], *breakpoints.last().unwrap());
        let mut ends: Vec<(f64, f64)> = Vec::new();
        for _ in 0..6 {
            ends.push((d0 + (d1 - d0) * rng.next(), d0 + (d1 - d0) * rng.next()));
        }
        // on knots, on repeated knots, the domain's ends
        for w in breakpoints.windows(2) {
            ends.push((w[0], w[1]));
            ends.push((w[1], w[0]));
            ends.push((w[0], w[0] + 0.3 * (w[1] - w[0])));
            ends.push((w[0] + 0.6 * (w[1] - w[0]), w[1]));
            ends.push((w[1], w[0] + 0.6 * (w[1] - w[0])));
            ends.push((w[1].next_down(), w[0].next_up()));
        }
        if breakpoints.len() > 3 {
            ends.push((breakpoints[1], breakpoints[3]));
            ends.push((breakpoints[3], breakpoints[1]));
        }
        ends.push((d0, d1));
        for (a, b) in ends {
            let steps = 3000;
            let walked: f64 = (0..steps)
                .map(|k| {
                    let t = |k: i32| a + (b - a) * f64::from(k) / f64::from(steps);
                    c.eval(t(k)).distance(c.eval(t(k + 1)))
                })
                .sum();
            let bound = unit_bound(&c, a, b);
            cases += 1;
            if bound > 0.0 {
                worst = worst.max(walked / bound);
            }
            if walked > bound * (1.0 + 1e-12) {
                breaks.push(format!("deg {degree} rational {rational} [{a}, {b}] of [{d0}, {d1}]: walked {walked} > bound {bound}; knots {knots:?}"));
            }
        }
    }
    eprintln!("{cases} stretches, worst walked/bound {worst}");
    // Past the knots: what the bound says of a stretch that leaves the domain.
    {
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0], 3).unwrap();
        let control: Vec<Point3<f64>> = (0..6).map(|i| Point3::new(f64::from(i), f64::from(i * i) * 0.3, 0.0)).collect();
        let c = geom::NurbsCurve3::new(kv, control, vec![1.0; 6]).unwrap();
        for (a, b) in [(2.5, 3.5), (2.9, 6.0), (-1.0, 0.2), (3.2, 3.6)] {
            let walked = std::panic::catch_unwind(|| {
                (0..1000).map(|k| {
                    let t = |k: i32| a + (b - a) * f64::from(k) / 1000.0;
                    c.eval(t(k)).distance(c.eval(t(k + 1)))
                }).sum::<f64>()
            });
            eprintln!("past the knots [{a}, {b}]: bound {} whole {} walked {:?}", unit_bound(&c, a, b), unit_bound(&c, 0.0, 3.0), walked.ok());
        }
    }
    assert!(breaks.is_empty(), "{} breaks:\n{}", breaks.len(), breaks[..breaks.len().min(10)].join("\n"));
}

/// A washer with a clearance hole about the thread, its top face at a vertex's height: the
/// face's plane passes the vertex, and the face is a millimetre from it.
#[test]
fn p6_a_clearance_washer_at_a_vertexs_height() {
    let eps = tol().eps();
    let turns = 2.0;
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let thread = pose.thread(M6, (0.1, hand), (0.0, turns));
        let c = 0.451_213_7;
        for off in [0.0, 3.0, -7.0, 50.0] {
            let h = c * P + off * eps;
            let plate = pose.plate((h - 0.4e-3, h));
            let washer = op(topo::subtract(&plate, &pose.bar(R + 1.0e-3, (h - 1.0e-3, h + 1.0e-3)), tol())).unwrap().body;
            for (name, r) in [
                ("union thread, washer", topo::union(&thread, &washer, tol())),
                ("union washer, thread", topo::union(&washer, &thread, tol())),
                ("subtract washer from thread", topo::subtract(&thread, &washer, tol())),
                ("intersect", topo::intersect(&thread, &washer, tol())),
            ] {
                let said = match r {
                    Ok(BooleanResult::Body(b)) => format!("built, {} solids", b.body.solids().count()),
                    Ok(BooleanResult::Empty) => "empty".into(),
                    Err(e) => format!("REFUSED: {}", short(&e)),
                };
                eprintln!("hand {hand} off {off}: {name}: {said}");
            }
        }
    }
}

/// A shank of the crest's radius on either end, in either order of the operands.
#[test]
fn p1_a_shank_on_either_end_in_either_order() {
    for (pname, pose, hand) in [("up", Pose::upright(), 1.0), ("lean", Pose::leaning(), -1.0)] {
        for (turns, slide) in [(2.0, 0.1), (1.3, 0.55)] {
            let thread = pose.thread(M6, (slide, hand), (0.0, turns));
            let len = turns * P;
            let per = M6.within(1.0);
            let far = pose.bar(R, (len, len + 2.0e-3));
            let near = pose.bar(R, (-2.0e-3, 0.0));
            let want = turns * per + bar_volume(R, 2.0e-3);
            for (name, r) in [
                ("far, thread first", topo::union(&thread, &far, tol())),
                ("far, bar first", topo::union(&far, &thread, tol())),
                ("near, thread first", topo::union(&thread, &near, tol())),
                ("near, bar first", topo::union(&near, &thread, tol())),
            ] {
                let said = match op(r) {
                    Ok(b) => match checked(name, &b.body, want, 1) {
                        Ok(_) => "built ok".to_string(),
                        Err(e) => format!("!! {e}"),
                    },
                    Err(e) => e.chars().take(600).collect(),
                };
                eprintln!("{pname} turns {turns} slide {slide}: {name}: {said}");
            }
            // both ends: a stud with a shank on each end
            let both = op(topo::union(&thread, &far, tol())).and_then(|b| op(topo::union(&b.body, &near, tol())));
            eprintln!("{pname} turns {turns}: both ends: {}", both.map(|_| "built".to_string()).unwrap_or_else(|e| e.chars().take(200).collect()));
        }
    }
}
