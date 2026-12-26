//! Random booleans of a screw's sweep and a cylinder about its axis, against
//! closed forms of the flat section, by polygon clipping.
use core::f64::consts::{PI, TAU};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use geom_core::{Point3, Vec3};
use profile::{ConstructedProfile, Open, PlanarChain, SketchPlane, Start, ValidatedProfile};
use sweep::{ExtrudeSide, Extrusion, ScrewSection, screw_sweep};
use topo::{AtRestBody, BooleanError, BooleanResult};

use super::sections_swept_along_a_screw::{axis, outline, p2, tol};

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn of(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    pub fn pick(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub o: Point3<f64>,
    pub u: Vec3<f64>,
    pub v: Vec3<f64>,
    pub w: Vec3<f64>,
}
impl Frame {
    pub fn random(r: &mut Rng, kind: usize) -> Self {
        let ex = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        if kind == 0 {
            return Self { o: Point3::origin(), u: ex.0, v: ex.1, w: ex.2 };
        }
        let (a, b, c) = (r.of(0.0, TAU), r.of(0.0, PI), r.of(0.0, TAU));
        let rot = |p: Vec3<f64>| {
            let (s, k) = a.sin_cos();
            let p = Vec3::new(k * p.x - s * p.y, s * p.x + k * p.y, p.z);
            let (s, k) = b.sin_cos();
            let p = Vec3::new(p.x, k * p.y - s * p.z, s * p.y + k * p.z);
            let (s, k) = c.sin_cos();
            Vec3::new(k * p.x - s * p.y, s * p.x + k * p.y, p.z)
        };
        let far = [0.0, 0.1, 1.0, 20.0][kind];
        Self {
            o: Point3::new(r.of(-far, far), r.of(-far, far), r.of(-far, far)),
            u: rot(ex.0),
            v: rot(ex.1),
            w: rot(ex.2),
        }
    }
    pub fn along(&self, h: f64) -> SketchPlane<f64> {
        sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.w, tol())
    }
    pub fn square(&self, h: f64) -> SketchPlane<f64> {
        sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.v, tol())
    }
    pub fn bar(&self, radius: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
        let round = profile::circle(p2(0.0, 0.0), radius, tol()).unwrap();
        let depth = Extrusion::Distance { depth: to - from, side: ExtrudeSide::Along };
        sweep::extrude(&ConstructedProfile::new(self.square(from), vec![round.loop_]).validate(tol()).unwrap(), depth, tol())
            .unwrap()
            .body
    }
}

/// The section, as corners of a polygon in the plane it is drawn in.
#[derive(Clone, Debug)]
pub enum Sec {
    Around(Vec<(f64, f64)>),
    Beside(Vec<(f64, f64)>),
    Across(Vec<(f64, f64)>),
}

fn closed(at: &[(f64, f64)], plane: SketchPlane<f64>) -> ValidatedProfile<f64> {
    let mut path = Open.at(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    ConstructedProfile::new(plane, vec![path.line_to(Start, tol()).unwrap().into()])
        .validate(tol())
        .unwrap()
}

/// `∬ρ dρ dh` over the polygon where `ρ < r`.
fn moment_within(poly: &[(f64, f64)], r: f64) -> f64 {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for k in 0..poly.len() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        let (ia, ib) = (a.0 <= r, b.0 <= r);
        if ia {
            out.push(a);
        }
        if ia != ib {
            let t = (r - a.0) / (b.0 - a.0);
            out.push((r, a.1 + t * (b.1 - a.1)));
        }
    }
    let n = out.len();
    (0..n)
        .map(|k| {
            let (a, b) = (out[k], out[(k + 1) % n]);
            (a.0 * b.1 - b.0 * a.1) * (a.0 + b.0) / 6.0
        })
        .sum::<f64>()
        .abs()
}

/// The area of a polygon within the disc of `r` about the origin.
fn disc_within(poly: &[(f64, f64)], r: f64) -> f64 {
    let n = poly.len();
    let mut sum = 0.0;
    for k in 0..n {
        let (a, b) = (poly[k], poly[(k + 1) % n]);
        let d = (b.0 - a.0, b.1 - a.1);
        let (qa, qb, qc) = (d.0 * d.0 + d.1 * d.1, a.0 * d.0 + a.1 * d.1, a.0 * a.0 + a.1 * a.1 - r * r);
        let disc = qb * qb - qa * qc;
        let mut ts = vec![0.0];
        if disc > 0.0 {
            for t in [(-qb - disc.sqrt()) / qa, (-qb + disc.sqrt()) / qa] {
                if t > 0.0 && t < 1.0 {
                    ts.push(t);
                }
            }
        }
        ts.push(1.0);
        for w in ts.windows(2) {
            let at = |t: f64| (a.0 + t * d.0, a.1 + t * d.1);
            let (p, q, m) = (at(w[0]), at(w[1]), at(0.5 * (w[0] + w[1])));
            let cross = p.0 * q.1 - p.1 * q.0;
            if m.0.hypot(m.1) <= r {
                sum += 0.5 * cross;
            } else {
                sum += 0.5 * r * r * cross.atan2(p.0 * q.0 + p.1 * q.1);
            }
        }
    }
    sum.abs()
}

impl Sec {
    /// The area that the flat section has inside `r`.
    pub fn within(&self, r: f64, climb: f64) -> f64 {
        match self {
            Sec::Around(at) => {
                let mut poly = at.clone();
                poly.push((0.0, at[at.len() - 1].1));
                poly.push((0.0, at[0].1));
                TAU * moment_within(&poly, r) / climb.abs()
            }
            Sec::Beside(at) => TAU * moment_within(at, r) / climb.abs(),
            Sec::Across(at) => disc_within(at, r),
        }
    }
    pub fn reach(&self) -> (f64, f64) {
        match self {
            Sec::Around(at) | Sec::Beside(at) => (
                at.iter().map(|p| p.0).fold(f64::INFINITY, f64::min),
                at.iter().map(|p| p.0).fold(0.0, f64::max),
            ),
            Sec::Across(at) => {
                let n = at.len();
                let near = (0..n)
                    .map(|k| {
                        let (a, b) = (at[k], at[(k + 1) % n]);
                        let d = (b.0 - a.0, b.1 - a.1);
                        let t = (-(a.0 * d.0 + a.1 * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
                        (a.0 + t * d.0).hypot(a.1 + t * d.1)
                    })
                    .fold(f64::INFINITY, f64::min);
                (near, at.iter().map(|p| p.0.hypot(p.1)).fold(0.0, f64::max))
            }
        }
    }
    /// The radii at which the section has a corner.
    pub fn corners(&self) -> Vec<f64> {
        match self {
            Sec::Around(at) | Sec::Beside(at) => at.iter().map(|p| p.0).collect(),
            Sec::Across(at) => at.iter().map(|p| p.0.hypot(p.1)).collect(),
        }
    }
    pub fn body(&self, f: &Frame, climb: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
        let turns = (to - from) / climb.abs();
        let chain: PlanarChain<f64>;
        let prof;
        let section = match self {
            // Slid so that sections of any two starts are one screw's.
            Sec::Around(at) => {
                chain = outline(at);
                ScrewSection::Around { outline: &chain, plane: f.along(from), axis: axis(0.0) }
            }
            Sec::Beside(at) => {
                prof = closed(at, f.along(from));
                ScrewSection::Beside { profile: &prof, axis: axis(0.0) }
            }
            Sec::Across(at) => {
                prof = closed(at, f.square(from));
                ScrewSection::Across { profile: &prof, at: p2(0.0, 0.0) }
            }
        };
        screw_sweep(section, climb, turns, tol()).unwrap_or_else(|e| panic!("sweep: {e}")).body
    }
}

pub fn random_section(r: &mut Rng, stance: usize) -> (Sec, f64) {
    let hand = if r.next() < 0.5 { 1.0 } else { -1.0 };
    let p = 1.0e-3 * r.of(0.7, 1.6);
    match stance {
        0 => {
            let (major, depth) = (1.0e-3 * r.of(2.0, 6.0), p * r.of(0.2, 0.6));
            let s = r.of(0.0, p);
            // Crest, flank, root, flank, with flats and slants that vary.
            let c = r.of(0.08, 0.2);
            let f1 = r.of(0.2, 0.35);
            let g = r.of(0.1, 0.25);
            let at = |x: f64, h: f64| (x, s + h * p);
            (
                Sec::Around(vec![
                    at(major, 0.0),
                    at(major, c),
                    at(major - depth, c + f1),
                    at(major - depth, c + f1 + g),
                    at(major, 1.0),
                ]),
                hand * p,
            )
        }
        1 => {
            let x = 1.0e-3 * r.of(3.0, 6.0);
            let (w, h) = (1.0e-3 * r.of(0.3, 1.2), p * r.of(0.2, 0.4));
            let y = r.of(-p, p);
            let poly = match r.pick(3) {
                0 => vec![(x - w, y - h), (x + w, y - h), (x + w, y + h), (x - w, y + h)],
                1 => vec![(x - w, y), (x, y - h), (x + w, y), (x, y + h)],
                _ => vec![(x - w, y - h), (x + w, y - 0.3 * h), (x + 0.4 * w, y + h)],
            };
            (Sec::Beside(poly), hand * p)
        }
        _ => {
            let n = 3 + r.pick(4);
            let big = 1.0e-3 * r.of(2.0, 6.0);
            let a = r.of(0.0, TAU);
            let off = if r.next() < 0.5 { 0.0 } else { 0.3 * big };
            let poly = (0..n)
                .map(|k| {
                    let t = a + TAU * k as f64 / n as f64;
                    (off + big * t.cos(), big * t.sin())
                })
                .collect();
            (Sec::Across(poly), hand * 1.0e-3 * r.of(10.0, 40.0))
        }
    }
}

pub struct Seen {
    pub volume: (f64, f64),
    pub solids: usize,
    pub walls: usize,
    pub faces: usize,
    pub euler: i64,
}

/// Tier 3, the measure, the census, and with `deep` a mesh and a file.
pub fn look(what: &str, made: &topo::BooleanBody<f64>, deep: bool) -> Result<Seen, String> {
    let body = &made.body;
    topo::validate_geometric(body, tol()).map_err(|e| format!("TIER3 {e:?}"))?;
    let at = topo::test_support::pinned_resolution(tol());
    let m = topo::mass_properties(body, tol(), at)
        .map_err(|e| format!("MEASURE {e}"))?
        .met()
        .map_err(|_| "MEASURE unmet".to_string())?
        .enclosure();
    let by = tol().eps() / 3.9 * m.surface_area;
    let seen = Seen {
        volume: (m.volume_lo - by, m.volume_hi + by),
        solids: body.solids().count(),
        walls: body.faces().filter(|&(f, _)| body.face_surface(f).unwrap().screw().is_some()).count(),
        faces: body.faces().count(),
        euler: body.vertices().count() as i64 - body.edges().count() as i64,
    };
    if deep {
        topo::validate_pseudomanifold(body, made.contacts(), tol()).map_err(|e| format!("CENSUS {e:?}"))?;
        let mesh = mesh::tessellate(body, 2.0e-5, tol()).map_err(|e| format!("MESH {e}"))?;
        let mut open: HashMap<(u32, u32), i64> = HashMap::new();
        let mut volume = 0.0f64;
        for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
            let [p, q, r] = t.map(|i| mesh.positions[i as usize] - Point3::origin());
            volume += p.dot(q.cross(r)) / 6.0;
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *open.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
        }
        if open.values().any(|n| *n != 0) || open.is_empty() {
            return Err("MESH open".into());
        }
        let mid = 0.5 * (m.volume_lo + m.volume_hi);
        if (volume - mid).abs() > 3.0e-5 * m.surface_area {
            return Err(format!("MESH holds {volume:e} for {mid:e} [{what}]"));
        }
        let file = step_export::step_string(body, &step_export::StepOptions::default(), tol())
            .map_err(|e| format!("STEP {e}"))?;
        let faces = file.matches("ADVANCED_FACE(").count();
        if faces < seen.faces {
            return Err(format!("STEP {faces} faces for {}", seen.faces));
        }
    }
    Ok(seen)
}

pub fn word(p: Box<dyn std::any::Any + Send>) -> String {
    p.downcast_ref::<String>()
        .cloned()
        .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_else(|| "?".into())
}

/// One boolean against what it should hold. `want` is nothing where the
/// result should be empty.
pub fn ask(
    what: &str,
    op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>,
    want: f64,
    solids: Option<usize>,
    deep: bool,
) -> &'static str {
    let from = Instant::now();
    let got = catch_unwind(AssertUnwindSafe(|| {
        let (made, general) = geom::surfaces::screw::general_routes_of(op);
        match made {
            Err(e) => Err(format!("refused {:?}: {e}", e.kind())),
            Ok(made) => match made.body() {
                None if want.abs() < 1e-18 => Ok(None),
                None => Err(format!("WRONG empty for {want:e}")),
                Some(b) => look(what, b, deep).map(|s| Some((s, general.len()))),
            },
        }
    }));
    let t = from.elapsed().as_secs_f32();
    let (tag, note) = match got {
        Err(p) => ("PANIC", word(p)),
        Ok(Err(e)) if e.starts_with("refused") => ("refused", e),
        Ok(Err(e)) => ("BAD", e),
        Ok(Ok(None)) => ("ok", "empty".into()),
        Ok(Ok(Some((s, general)))) => {
            let right = s.volume.0 <= want && want <= s.volume.1;
            let counted = solids.is_none_or(|n| n == s.solids);
            let tight = s.volume.1 - s.volume.0 <= 1e-4 * want;
            let note = format!(
                "{:e}..{:e} want {want:e} solids {} walls {} faces {} general {general}",
                s.volume.0, s.volume.1, s.solids, s.walls, s.faces
            );
            match (right, counted, tight) {
                (true, true, true) => ("ok", note),
                (true, true, false) => ("LOOSE", note),
                (false, ..) => ("WRONG", note),
                (_, false, _) => ("COUNT", note),
            }
        }
    };
    println!("{tag:8} {t:6.1}s {what} | {note}");
    tag
}

fn env(name: &str, or: f64) -> f64 {
    std::env::var(name).ok().and_then(|x| x.parse().ok()).unwrap_or(or)
}

#[test]
#[ignore]
fn random() {
    std::panic::set_hook(Box::new(|_| {}));
    let (seed, n, turns) = (env("SEED", 1.0) as u64, env("N", 10.0) as usize, env("TURNS", 2.5));
    let (stance_only, deep) = (env("STANCE", -1.0), env("DEEP", 1.0) > 0.0);
    let mut tally: HashMap<&str, usize> = HashMap::new();
    for k in 0..n {
        let mut r = Rng(seed.wrapping_mul(1_000_003).wrapping_add(k as u64 * 7919));
        let stance = if stance_only < 0.0 { r.pick(3) } else { stance_only as usize };
        let f = Frame::random(&mut r, k % 4);
        let (sec, climb) = random_section(&mut r, stance);
        let p = climb.abs();
        let len = p * match stance {
            2 => r.of(0.2, 0.9),
            _ => r.of(0.4, turns),
        };
        let (near, far) = sec.reach();
        let edges = sec.corners();
        let radius = match r.pick(5) {
            0..=2 => near + (far - near) * r.of(0.03, 0.97),
            3 => edges[r.pick(edges.len())] + 2.0e-6 * if r.next() < 0.5 { 1.0 } else { -1.0 },
            _ => edges[r.pick(edges.len())] + 1.0e-7 * r.of(-1.0, 1.0),
        };
        if radius < 1.0e-4 {
            continue;
        }
        // Below, at, within and past the thread's ends.
        let ends = [-0.4 * p, 0.0, r.of(0.05, 0.45) * len, r.of(0.55, 0.95) * len, len, len + 0.4 * p];
        let (i, j) = match r.pick(9) {
            0 => (0, 5),
            1 => (1, 4),
            2 => (0, 3),
            3 => (2, 5),
            4 => (2, 3),
            5 => (1, 3),
            6 => (2, 4),
            7 => (4, 5),
            _ => (0, 1),
        };
        let (a, b) = (ends[i], ends[j]);
        let what = format!(
            "s{seed} k{k} st{stance} fr{} climb {climb:e} len/p {:.3} r {radius:e} ({near:e},{far:e}) cyl {i}-{j}",
            k % 4,
            len / p
        );
        let Ok(thread) = catch_unwind(AssertUnwindSafe(|| sec.body(&f, climb, (0.0, len)))) else {
            println!("nosweep  {what} {sec:?}");
            continue;
        };
        let bar = f.bar(radius, (a, b));
        let over = (b.min(len) - a.max(0.0)).max(0.0);
        let (all, cut) = (sec.within(1.0, climb) * len, sec.within(radius, climb) * over);
        let round = PI * radius * radius * (b - a);
        let one = if stance == 2 { None } else { Some(1) };
        let clear = radius <= near && stance == 1;
        let ones = if clear { None } else { one };
        let t = tol();
        let mut note = |x: &'static str| *tally.entry(x).or_default() += 1;
        note(ask(&format!("{what} T&C"), || topo::intersect(&thread, &bar, t), cut, None, deep));
        note(ask(&format!("{what} C&T"), || topo::intersect(&bar, &thread, t), cut, None, false));
        note(ask(&format!("{what} T-C"), || topo::subtract(&thread, &bar, t), all - cut, None, deep));
        note(ask(&format!("{what} C-T"), || topo::subtract(&bar, &thread, t), round - cut, None, deep));
        note(ask(&format!("{what} T+C"), || topo::union(&thread, &bar, t), all + round - cut, ones, deep));
        note(ask(&format!("{what} C+T"), || topo::union(&bar, &thread, t), all + round - cut, ones, false));
    }
    println!("TALLY {tally:?}");
}

/// A 60-degree ISO thread's outline, one climb.
pub fn iso(d: f64, p: f64, s: f64) -> Vec<(f64, f64)> {
    let (r, depth) = (0.5 * d, 0.541_265_877 * p);
    let at = |x: f64, h: f64| (x, s + h * p);
    vec![at(r, 0.0), at(r, 0.125), at(r - depth, 0.4375), at(r - depth, 0.6875), at(r, 1.0)]
}

pub const SIZES: [(&str, f64, f64); 14] = [
    ("M2x0.4", 2.0, 0.4), ("M3x0.5", 3.0, 0.5), ("M4x0.7", 4.0, 0.7), ("M5x0.8", 5.0, 0.8),
    ("M6x1", 6.0, 1.0), ("M8x1.25", 8.0, 1.25), ("M8x1", 8.0, 1.0), ("M10x1.5", 10.0, 1.5),
    ("M12x1.75", 12.0, 1.75), ("M16x2", 16.0, 2.0), ("M20x2.5", 20.0, 2.5), ("M20x1.5", 20.0, 1.5),
    ("M24x3", 24.0, 3.0), ("M30x3.5", 30.0, 3.5),
];

/// Standard sizes: a square cut and a turning, two turns, upright.
#[test]
#[ignore]
fn standard() {
    std::panic::set_hook(Box::new(|_| {}));
    let t = tol();
    let kind = env("FRAME", 0.0) as usize;
    let part = (env("PART", 0.0) as usize, env("PARTS", 1.0) as usize);
    for (k, (name, d, p)) in SIZES.into_iter().enumerate() {
        if k % part.1 != part.0 {
            continue;
        }
        let (d, p) = (d * 1e-3, p * 1e-3);
        for hand in [1.0, -1.0] {
            let f = Frame::random(&mut Rng(k as u64), kind);
            let sec = Sec::Around(iso(d, p, 0.1 * p));
            let climb = hand * p;
            let len = 2.0 * p;
            let thread = sec.body(&f, climb, (0.0, len));
            for share in [0.25, 0.5, 0.75] {
                let r = 0.5 * d - share * 0.541_265_877 * p;
                let bar = f.bar(r, (-p, len + p));
                let what = format!("{name} hand {hand} depth {share}");
                let cut = sec.within(r, climb) * len;
                ask(&format!("{what} T&C"), || topo::intersect(&thread, &bar, t), cut, Some(1), false);
                if share == 0.5 {
                    match topo::intersect(&thread, &bar, t) {
                        Err(e) => println!("   DIAG {e:?}"),
                        Ok(_) => {}
                    }
                }
            }
            let wide = f.bar(0.6 * d, (0.3 * p, 1.4 * p));
            ask(&format!("{name} hand {hand} SQUARE"), || topo::intersect(&thread, &wide, t), sec.within(1.0, climb) * 1.1 * p, Some(1), false);
        }
    }
}
