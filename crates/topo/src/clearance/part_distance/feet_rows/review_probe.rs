//! Review probes: main's two readings and this head's one, side by side.
use std::f64::consts::TAU;
use std::time::Instant;

use geom_brep::{NearRun, RunFrom};
use geom_core::{Point3, RigidMotion, Vec3};

use super::super::rows::on_body;
use super::super::{
    PartAt, RUN_CUTS, Read, Regions, by_feet, distance_to_face, distance_to_trim, lo, past_the_band,
};
use super::{Part, PosedPart, band, poses, tol};
use crate::cell_region::probe_mode::{FIRST, MODE, PIECES, RUNS, TWO};
use crate::test_support_fixtures as fixtures;
use crate::{Body, FaceKey};

fn name(r: Option<&Read>) -> String {
    r.map_or("none".into(), |r| format!("{r:?}").chars().take(60).collect())
}

/// One part by each form: [feet, pieces, runs, ms], and the ask whole.
#[derive(Debug, Clone)]
struct Form {
    feet: String,
    pieces: u32,
    runs: u32,
    ms: f64,
    whole: String,
    whole_ms: f64,
}

fn both(body: &Body<f64>, face: FaceKey, part: &Part, pose: &RigidMotion<f64>, whole: bool) -> (f64, [Form; 2]) {
    let moved = crate::transform_rigid(body, pose).unwrap();
    let placed = part.at(pose);
    let (at, from) = match &placed {
        PosedPart::Point(p) => (PartAt::Point(*p), RunFrom::Point(*p)),
        PosedPart::Edge(edge) => (PartAt::Edge(edge), RunFrom::Edge(edge)),
    };
    let mut trim = 0.0;
    let forms = [true, false].map(|two| {
        TWO.set(two);
        let got = on_body(&moved, face, None, band(), |w, keyed, regions| {
            let targets = keyed.all_parts();
            let mut all = NearRun::of(from, &targets).unwrap();
            while all.cuts() < RUN_CUTS / 4 && !past_the_band(lo(all.low()), band()) && all.step() {}
            trim = distance_to_trim(from, keyed, all, band()).unwrap();
            RUNS.set(0);
            PIECES.set(0);
            let t0 = Instant::now();
            let feet = by_feet(&at, w, trim, &mut Regions { read: &mut *regions.read }, band());
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            let (pieces, runs) = (PIECES.get(), RUNS.get());
            let t0 = Instant::now();
            let whole = if whole {
                name(Some(&distance_to_face(&at, w, keyed, regions, band())))
            } else {
                String::new()
            };
            Form { feet: name(feet.as_ref()), pieces, runs, ms, whole, whole_ms: t0.elapsed().as_secs_f64() * 1e3 }
        });
        assert_eq!(MODE.get(), 0);
        got
    });
    TWO.set(false);
    (trim, forms)
}

fn say(what: &str, trim: f64, f: &[Form; 2]) {
    let differs = if f[0].feet == f[1].feet { "" } else { "  <<<< DIFFERS" };
    println!("{what} trim_low={:.3} bands{differs}", trim / band().escalate());
    for (n, f) in ["two", "one"].iter().zip(f) {
        println!("    {n}: feet {} pieces {} runs {} {:.1} ms | whole {} {:.1} ms", f.feet, f.pieces, f.runs, f.ms, f.whole, f.whole_ms);
    }
}

fn scales() -> Vec<f64> {
    vec![1e-3, 1.0, 100.0]
}

/// Tube circles just past an elbow's side, by scale and gap.
#[test]
fn probe_tube_circles() {
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let only: Option<f64> = std::env::var("PROBE_SCALE").ok().map(|s| s.parse().unwrap());
    for k in scales() {
        if only.is_some_and(|o| o != k) { continue; }
        for ratio in [0.25, 0.01] {
            let (long, thin) = (2.0 * k, 2.0 * k * ratio);
            let (body, face) = crate::boxes::tests::torus_wall(Point3::origin(), z, x, long, thin, (0.3, 1.8), (-1.0, 1.0));
            // the gap as a share of the tube's radius
            for share in [4e-7, 1e-6, 4e-6, 8e-6, 1.6e-5, 3.2e-5, 6.4e-5, 1.3e-4, 5e-4, 2e-3] {
                let gap = share * thin;
                if gap < 1.05 * band().escalate() { continue; }
                let u = 1.8 + gap / (long + 0.5 * thin);
                let out = Vec3::new(u.cos(), u.sin(), 0.0);
                for (s, span) in [("whole", (0.3, 0.3 + TAU)), ("beside", (-0.9, 0.9))] {
                    let part = Part::Arc(Point3::origin() + out * long, out.cross(z), out, thin, span);
                    let (trim, f) = both(&body, face, &part, &poses()[1].1, true);
                    say(&format!("k={k} r/R={ratio} share={share:.1e} gap={gap:.2e} {s}"), trim, &f);
                }
            }
        }
    }
}

fn rng(seed: &mut u64) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 11) as f64 / (1u64 << 53) as f64
}

/// The least distance from `q` to the unit-ish square's plate `[0,k]²` at `z = h`.
fn to_square(q: Point3<f64>, k: f64, h: f64) -> f64 {
    let dx = (-q.x).max(q.x - k).max(0.0);
    let dy = (-q.y).max(q.y - k).max(0.0);
    (dx * dx + dy * dy + (q.z - h).powi(2)).sqrt()
}

/// Segments at random beside a cube's top, near its trim: both forms, against
/// the distance sampled in closed form.
#[test]
fn probe_segments_beside_a_plane() {
    let b = band().escalate();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let (mut n, mut lost, mut won, mut wrong) = (0u32, 0u32, 0u32, 0u32);
    let mut lost_near = [0u32; 2];
    let t0 = Instant::now();
    'all: for round in 0.. {
        for k in scales() {
            let cube = fixtures::prism::<f64>(&[(0.0, 0.0), (k, 0.0), (k, k), (0.0, k)], k, tol());
            let face = cube.top_face;
            for _ in 0..4 {
                if t0.elapsed().as_secs() >= 45 { break 'all; }
                // Ends off the side y = 0 or its corner by bands or by shares of the size.
                let off = |s: &mut u64| {
                    let m = if rng(s) < 0.6 { b * (0.8 + 3.0 * rng(s)) } else { k * 10f64.powf(-6.0 * rng(s)) };
                    m
                };
                let end = |s: &mut u64| {
                    let y = -off(s) * if rng(s) < 0.15 { -1.0 } else { 1.0 };
                    let h = off(s) * if rng(s) < 0.2 { 0.0 } else { 1.0 };
                    Point3::new(k * (-0.2 + 1.4 * rng(s)), y, k + h)
                };
                let (p0, p1) = (end(&mut seed), end(&mut seed));
                let truth = (0..=4000).map(|i| to_square(p0 + (p1 - p0) * (f64::from(i) / 4000.0), k, k)).fold(f64::INFINITY, f64::min);
                let part = Part::Line(p0, p1);
                for (pi, (pose, motion)) in poses().iter().enumerate() {
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| both(&cube.body, face, &part, motion, false)));
                    let Ok((trim, f)) = r else { continue };
                    n += 1;
                    let had = f[0].feet != "none";
                    let has = f[1].feet != "none";
                    if had && !has { lost += 1; lost_near[pi] += 1; if lost < 12 { say(&format!("LOST k={k} {pose} truth {:.4} bands {p0:?} {p1:?}", truth / b), trim, &f); } }
                    if !had && has { won += 1; }
                    if had && has && f[0].feet[..4] != f[1].feet[..4] { say("CHANGED", trim, &f); }
                    if f[1].feet == "Clear" && truth <= b * (1.0 - 1e-3) { wrong += 1; say(&format!("WRONG CLEAR k={k} {pose} truth {:.4}", truth / b), trim, &f); }
                }
            }
        }
        let _ = round;
    }
    println!("read {n}: lost {lost} {lost_near:?}, won {won}, wrong clears {wrong}");
}

/// Costs: a straight part beside a plate with holes; a far part.
#[test]
fn probe_cost_of_holes() {
    let tol = tol();
    let centres: Vec<f64> = (0..40).map(|i| 1.0 + 1.5 * f64::from(i)).collect();
    let block = fixtures::holed_block::<f64>(62.0, &centres, tol);
    let b = band().escalate();
    for (fk, face) in block.faces() {
        let (_, _) = (fk, face);
    }
    let top = block.faces().map(|(k, _)| k).max_by_key(|&k| block.loops().filter(|(_, l)| l.face == k).count()).unwrap();
    for (what, part) in [
        ("on the plane outside by 0.1", Part::Line(Point3::new(0.0, -0.1, 0.0), Point3::new(62.0, -0.1, 0.0))),
        ("on the plane outside by 1e-5", Part::Line(Point3::new(0.0, -1e-5, 0.0), Point3::new(62.0, -1e-5, 0.0))),
        ("slanting over the holes", Part::Line(Point3::new(0.6, 1.0, -2.0 * b), Point3::new(1.4, 1.0, -0.4))),
        ("over a hole, short", Part::Line(Point3::new(0.6, 1.0, 0.0), Point3::new(1.4, 1.0, 0.0))),
        ("over all holes' middles, 0.3 off", Part::Line(Point3::new(0.6, 1.0, 0.0), Point3::new(61.0, 1.0, -0.3))),
        ("far 50", Part::Line(Point3::new(0.0, -50.0, 0.0), Point3::new(62.0, -50.0, 0.0))),
    ] {
        for (pose, motion) in &poses() {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| both(&block, top, &part, motion, false)));
            if let Ok((trim, f)) = r { say(&format!("{what} {pose}"), trim, &f); }
        }
    }
}

/// A patch of a torus and a strip `gap` wide on the same torus past its side,
/// two faces of one body that share the side.
fn patch_and_strip(k: f64, gap: f64) -> (Body<f64>, FaceKey, FaceKey) {
    use crate::construction::{FaceSurface, MefSite, MevSite};
    use geom::Curve3;
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
    let (long, thin) = (2.0 * k, 0.5 * k);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let (u1, u2) = (1.8, 1.8 + gap / (long + 0.5 * thin));
    let e = |u: f64| Vec3::new(u.cos(), u.sin(), 0.0);
    let on = |u: f64, v: f64| Point3::origin() + e(u) * (long + thin * v.cos()) + z * (thin * v.sin());
    let (mut body, patch) = crate::boxes::tests::torus_wall(Point3::origin(), z, e(0.0), long, thin, (0.3, u1), (-1.0, 1.0));
    let rest = body.faces().map(|(f, _)| f).find(|&f| f != patch).unwrap();
    let torus = body.get_face(patch).unwrap().surface;
    let at = |body: &Body<f64>, q: Point3<f64>| {
        body.vertex_points().find(|(_, v)| (*v - q).norm() < 1e-3 * gap.min(k)).map(|(k, _)| k).unwrap()
    };
    let (a, b) = (at(&body, on(u1, -1.0)), at(&body, on(u1, 1.0)));
    let others: Vec<_> = body.vertices().map(|(k, _)| k).collect();
    let starting = |body: &Body<f64>, v| others.iter().find_map(|&w| body.find_half_edge(rest, v, w)).unwrap();
    let parallel = |v: f64, back: bool| {
        let c = Point3::origin() + z * (thin * v.sin());
        let r = geom_core::Size::fixture(long + thin * v.cos());
        let (axis, from) = if back { (-z, e(u2)) } else { (z, e(u1)) };
        EdgeCurveSpec { description: EdgeDescriptionSpec::chart(torus), carrier: Curve3::circle(c, axis, r, from), param_start: 0.0, param_end: u2 - u1 }
    };
    let he = starting(&body, a);
    let bottom = body.mev(MevSite::Fan { he1: he, he2: he }, on(u2, -1.0), parallel(-1.0, false), tol()).unwrap();
    let side = EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart(torus),
        carrier: Curve3::circle(Point3::origin() + e(u2) * long, e(u2).cross(z), geom_core::Size::fixture(thin), e(u2)),
        param_start: -1.0,
        param_end: 1.0,
    };
    let far = body.mev(MevSite::Fan { he1: bottom.he_minus, he2: bottom.he_minus }, on(u2, 1.0), side, tol()).unwrap();
    let to = starting(&body, b);
    let made = body.mef(MefSite::Chords { he1: far.he_minus, he2: to }, parallel(1.0, true),
        FaceSurface::Shared { key: torus, sense: geom_brep::FaceSense::of_same_sense(false) }, tol()).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    let strip = [made.face, rest].into_iter().min_by_key(|&f| {
        let loops: Vec<_> = body.loops().filter(|(_, l)| l.face == f).map(|(k, _)| k).collect();
        // the strip's one loop has four edges, the rest's more
        loops.iter().map(|&l| body.loop_halves(l).unwrap().len()).sum::<usize>()
    }).unwrap();
    (body, patch, strip)
}

/// The engine's own asks of the patch and the strip, both forms.
#[test]
fn probe_asks_of_a_strip() {
    use crate::clearance::AsksOf as _;
    for (k, gap) in [(1e-3, 2.5e-7), (1e-3, 6.5e-8), (1.0, 4e-6)] {
        let (body, patch, strip) = patch_and_strip(k, gap);
        let body = crate::transform_rigid(&body, &poses()[1].1).unwrap();
        for two in [true, false] {
            TWO.set(two);
            let t0 = Instant::now();
            let got = body.asks_of([patch, strip], band());
            let got: String = format!("{got:?}").chars().take(420).collect();
            println!("k={k} gap={gap:e} two={two} {:.1} s: {got}", t0.elapsed().as_secs_f64());
        }
        TWO.set(false);
    }
}

/// Arcs and cubics beside a disc's rim, in its plane or a little off it.
#[test]
fn probe_curves_beside_a_disc() {
    let b = band().escalate();
    let k: f64 = std::env::var("PROBE_SCALE").ok().map_or(1.0, |s| s.parse().unwrap());
    let drum = fixtures::seamed_drum::<f64>(k, k, tol());
    let face = drum.faces().map(|(f, _)| f).find(|&f| match drum.face(f).unwrap().surface().unwrap() {
        geom::Surface::Plane { frame } => (frame.origin().z - k).abs() < 1e-6 * k,
        _ => false,
    }).unwrap();
    let mut seed = 0xdead_beef_1234_5678u64 ^ k.to_bits();
    let t0 = Instant::now();
    let (mut n, mut lost, mut won, mut wrong, mut most, mut past) = (0, 0, 0, 0, 0, 0);
    let mut slow = [0.0f64; 2];
    while t0.elapsed().as_secs() < 50 {
        let gap = b * 10f64.powf(0.03 + rng(&mut seed) * (k / b * 1e-2).log10());
        let up = match (rng(&mut seed) * 3.0) as u32 { 0 => 0.0, 1 => b * rng(&mut seed), _ => gap * rng(&mut seed) };
        let half = 0.1 + 1.2 * rng(&mut seed);
        // An arc of another centre whose nearest point is `gap` off the rim.
        let r = k * (1.0 + 10f64.powf(-5.0 * rng(&mut seed)));
        let (part, truth) = if rng(&mut seed) < 0.5 {
            let c = Point3::new(k + gap - r, 0.0, k + up);
            (Part::Arc(c, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0), r, (-half, half)), {
                (0..=2000).map(|i| { let t = half * (f64::from(i) / 1000.0 - 1.0); let q = c + Vec3::new(t.cos(), t.sin(), 0.0) * r; ((q.x.hypot(q.y) - k).max(0.0)).hypot(up) }).fold(f64::INFINITY, f64::min)
            })
        } else {
            let h = half * 0.6;
            let q = k + gap;
            let arm = 4.0 / 3.0 * (h / 2.0).tan() * q;
            let at = |t: f64, s: f64| Point3::new(q * t.cos() - s * t.sin(), q * t.sin() + s * t.cos(), k + up);
            let c = [at(-h, 0.0), at(-h, arm), at(h, -arm), at(h, 0.0)];
            let truth = (0..=2000).map(|i| { let t = f64::from(i) / 2000.0; let w = [(1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t.powi(3)];
                let (x, y) = (0..4).fold((0.0, 0.0), |(x, y), i| (x + w[i] * c[i].x, y + w[i] * c[i].y)); (x.hypot(y) - k).max(0.0).hypot(up) }).fold(f64::INFINITY, f64::min);
            (Part::Cubic(c), truth)
        };
        let kind = if matches!(part, Part::Arc(..)) { "arc" } else { "cubic" };
        let pose = &poses()[(rng(&mut seed) * 2.0) as usize];
        let Ok((trim, f)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| both(&drum, face, &part, &pose.1, false))) else { continue };
        n += 1;
        slow[0] += f[0].ms; slow[1] += f[1].ms;
        let (had, has) = (f[0].feet != "none", f[1].feet != "none");
        if has { most = most.max(f[1].pieces); }
        if had && f[0].pieces > 256 { past += 1; }
        if had && !has {
            lost += 1;
            if lost <= 4 { let again = both(&drum, face, &part, &pose.1, true); say(&format!("LOST {kind} k={k} {} gap {:.1} bands ({:.1e} of k) up {:.2} r/k-1 {:.1e} half {half:.2}", pose.0, gap / b, gap / k, up / b, r / k - 1.0), trim, &again.1); }
        }
        if !had && has { won += 1; }
        if f[1].feet == "Clear" && truth <= b * (1.0 - 1e-3) { wrong += 1; say(&format!("WRONG CLEAR {kind} truth {:.4}", truth / b), trim, &f); }
    }
    println!("disc k={k}: read {n}, main past 256 pieces {past}, lost {lost}, won {won}, wrong {wrong}, most pieces of the one {most}, ms two/one {:.0}/{:.0}", slow[0], slow[1]);
}

/// Tube circles over the patch, `h` bands off it, beside its side: both forms.
/// `PROBE_SCALE` is the size, `PROBE_SEED` the draw.
#[test]
fn probe_over_the_patch() {
    let b = band().escalate();
    let k: f64 = std::env::var("PROBE_SCALE").ok().map_or(1.0, |s| s.parse().unwrap());
    let mut seed = 0x1234_5678_9abc_def1u64 ^ k.to_bits();
    let (long, thin) = (2.0 * k, 0.5 * k);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let (body, face) = crate::boxes::tests::torus_wall(Point3::origin(), z, Vec3::new(1.0, 0.0, 0.0), long, thin, (0.3, 1.8), (-1.0, 1.0));
    let t0 = Instant::now();
    let (mut n, mut lost, mut won, mut dearer, mut wrong) = (0, 0, 0, 0, 0);
    let mut worst = (0.0f64, String::new());
    let mut most = (0.0f64, String::new());
    while t0.elapsed().as_secs() < 50 {
        let gap = k * 10f64.powf(-3.0 - 3.5 * rng(&mut seed));
        if gap < 2.0 * b { continue; }
        let inside = rng(&mut seed) < 0.75;
        let h = if rng(&mut seed) < 0.6 { 1.0 + 10f64.powf(-3.0 + 3.0 * rng(&mut seed)) } else { 0.0 };
        if inside && h == 0.0 { continue; }
        let side = if inside { -1.0 } else { 1.0 };
        let half = 0.02 + 0.93 * rng(&mut seed);
        // A tilt lifts one end off the carrier.
        let u = 1.8 + side * gap / (long + 0.5 * thin);
        let out = Vec3::new(u.cos(), u.sin(), 0.0);
        let lift = if rng(&mut seed) < 0.5 { 0.0 } else { b * 4.0 * rng(&mut seed) };
        let r = thin + h * b + lift;
        let c = Point3::origin() + out * (long - lift);
        let part = Part::Arc(c, out.cross(z), out, r, (-half, half));
        let (trim, f) = both(&body, face, &part, &poses()[1].1, false);
        n += 1;
        let what = format!("k={k} gap {gap:.2e} inside {inside} h {h:.4} lift {:.2} half {half:.2}", lift / b);
        let (had, has) = (f[0].feet != "none", f[1].feet != "none");
        if had && !has { lost += 1; if lost <= 6 { let again = both(&body, face, &part, &poses()[1].1, true); say(&format!("LOST {what}"), trim, &again.1); } }
        if !had && has { won += 1; }
        if had && has {
            if f[0].runs == 0 && f[1].pieces > f[0].pieces { dearer += 1; if dearer <= 3 { say(&format!("SPENT MORE {what}"), trim, &f); } }
            let ratio = f[1].ms / f[0].ms.max(1.0);
            if ratio > worst.0 { worst = (ratio, format!("{what}: {:.0} ms against {:.0}", f[1].ms, f[0].ms)); }
        }
        if f[1].ms > most.0 { most = (f[1].ms, format!("{what}: {} against {:.0}, {}", f[1].feet, f[0].ms, f[0].feet)); }
        // Over the face its distance is `h` bands where nothing lifts it.
        if inside && lift == 0.0 && h > 1.0 && f[1].feet.starts_with("InBand") { wrong += 1; }
    }
    println!("over k={k}: read {n}, lost {lost}, won {won}, spent more than main's first {dearer}, refused past the band {wrong}\n  worst ratio {:.1}: {}\n  dearest {:.0} ms: {}", worst.0, worst.1, most.0, most.1);
}

/// One tube circle over the patch near its side, longer and longer, until the
/// budget of either form is spent. `PROBE_OVER` is `k,gap,h,lift`, `PROBE_HALVES`
/// the half spans.
#[test]
fn probe_to_the_budget() {
    let nums = |key: &str, or: &str| -> Vec<f64> {
        std::env::var(key).unwrap_or(or.into()).split(',').map(|s| s.parse().unwrap()).collect()
    };
    let v = nums("PROBE_OVER", "0.001,2e-8,1.0154,2.08");
    let (k, gap, h, lift) = (v[0], v[1], v[2], v[3]);
    let b = band().escalate();
    let (long, thin) = (2.0 * k, 0.5 * k);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let (body, face) = crate::boxes::tests::torus_wall(Point3::origin(), z, Vec3::new(1.0, 0.0, 0.0), long, thin, (0.3, 1.8), (-1.0, 1.0));
    let u = 1.8 - gap / (long + 0.5 * thin);
    let out = Vec3::new(u.cos(), u.sin(), 0.0);
    for half in nums("PROBE_HALVES", "0.17,0.18,0.19,0.2,0.21,0.22") {
        let c = Point3::origin() + out * (long - lift * b);
        let part = Part::Arc(c, out.cross(z), out, thin + (h + lift) * b, (-half, half));
        let (trim, f) = both(&body, face, &part, &poses()[1].1, true);
        say(&format!("half {half}"), trim, &f);
    }
}

/// What a table of arcs came to.
#[derive(Default)]
struct Tally {
    read: u32,
    main: u32,
    first: u32,
    past: u32,
    lost: u32,
    won: u32,
    dearer: u32,
    worst: (f64, String),
    differ: u32,
}

impl Tally {
    /// `part` by both forms, and by the ask whole where one form alone decides.
    fn take(&mut self, what: &str, (body, face): (&Body<f64>, FaceKey), part: &Part) {
        FIRST.set((false, 0));
        let (trim, f) = both(body, face, part, &poses()[1].1, false);
        let (first, main_spent) = FIRST.get();
        let (had, has) = (f[0].feet != "none", f[1].feet != "none");
        self.read += 1;
        self.main += u32::from(had);
        self.first += u32::from(first);
        self.past += u32::from(first && main_spent > 1200);
        if had && has && f[0].feet[..4] != f[1].feet[..4] {
            self.differ += 1;
            say(&format!("OTHERWISE {what}"), trim, &f);
        }
        if had && !has {
            self.lost += 1;
            let (_, again) = both(body, face, part, &poses()[1].1, true);
            say(&format!("LOST {what}, main's first {first} {main_spent}"), trim, &again);
        }
        self.won += u32::from(!had && has);
        if first && has {
            if f[1].pieces > main_spent {
                self.dearer += 1;
                println!("DEARER {what}: {} against {main_spent}", f[1].pieces);
            }
            let share = f64::from(f[1].pieces) / f64::from(main_spent);
            if share > self.worst.0 {
                self.worst = (share, format!("{} against {main_spent}, {what}", f[1].pieces));
            }
        }
        if std::env::var("PROBE_ALL").is_ok() {
            println!("{what}: main {} first {first} {main_spent} {:.0} ms, one {} {} {:.0} ms", f[0].feet, f[0].ms, f[1].feet, f[1].pieces, f[1].ms);
        }
    }

    fn told(&self, what: &str) {
        println!(
            "TABLE {what}: read {}, main decides {} (its first {}, {} past 1200), lost {}, newly {}, dearer {}, otherwise {}; greatest share {:.3}: {}",
            self.read, self.main, self.first, self.past, self.lost, self.won, self.dearer, self.differ, self.worst.0, self.worst.1
        );
    }
}

/// The patch at size `k` and the arc of a tube circle about it: at its middle
/// `gap` past the side (over the face where negative) and `h` bands off the
/// torus, `lift` bands more at a right angle from there, and `shift` along the
/// torus at each radian.
fn arc_about(k: f64, gap: f64, h: f64, lift: f64, shift: f64, span: (f64, f64)) -> Part {
    let b = band().escalate();
    let (long, thin) = (2.0 * k, 0.5 * k);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let u = 1.8 + gap / (long + 0.5 * thin);
    let out = Vec3::new(u.cos(), u.sin(), 0.0);
    let turn = shift / thin;
    let axis = (out.cross(z) + z * -turn).normalize();
    Part::Arc(Point3::origin() + out * (long - lift * b), axis, out, thin + (h + lift) * b, span)
}

fn patch_of(k: f64) -> (Body<f64>, FaceKey) {
    crate::boxes::tests::torus_wall(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0), 2.0 * k, 0.5 * k, (0.3, 1.8), (-1.0, 1.0))
}

/// The arcs of the second look, by shard.
#[test]
fn counted_table() {
    let shard: usize = std::env::var("PROBE_SEED").ok().map_or(0, |s| s.parse().unwrap());
    // At a finer band the pieces are shorter by its root.
    let fine = (band().escalate() / 1e-8).sqrt();
    let near = band().escalate() / 1e-8;
    let (body, face) = patch_of(1e-3);
    let mut tally = Tally::default();
    let t0 = Instant::now();
    let mut rows = Vec::new();
    for (gap, h, lift, halves) in [
        (2e-8, 1.0154, 2.08, vec![0.16, 0.17, 0.18, 0.19, 0.2, 0.21, 0.22, 0.24]),
        (2.7e-8, 1.144, 0.91, vec![0.35, 0.39, 0.42, 0.45]),
        (2.08e-7, 1.5791, 0.0, vec![0.8, 0.88, 0.9, 0.92]),
        (2e-8, 1.03, 2.08, vec![0.22, 0.26, 0.3]),
        (2e-8, 1.0154, 0.5, vec![0.12, 0.15, 0.18]),
        (3e-8, 1.08, 1.0, vec![0.3, 0.36, 0.4]),
        (6e-8, 1.3, 0.3, vec![0.5, 0.6, 0.7]),
    ] {
        for half in halves { rows.push((gap, h, lift, half)); }
    }
    for (i, (gap, h, lift, half)) in rows.into_iter().enumerate() {
        if i % 4 != shard || t0.elapsed().as_secs() > 75 { continue; }
        let half = half * fine;
        let part = arc_about(1e-3, -gap * near, h, lift, 0.0, (-half, half));
        tally.take(&format!("gap {gap:.2e} h {h} lift {lift} half {half:.4}"), (&body, face), &part);
    }
    tally.told("the arcs of before and beside them");
}

/// Random arcs, over the face all along or for part of their length.
/// `PROBE_KIND` is `over`, `tilted` or `past`; `PROBE_SEED` the draw.
#[test]
fn counted_draws() {
    let kind = std::env::var("PROBE_KIND").unwrap_or("over".into());
    let mut seed = std::env::var("PROBE_SEED").ok().map_or(7u64, |s| s.parse().unwrap()).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let b = band().escalate();
    let k: f64 = std::env::var("PROBE_SCALE").ok().map_or(1e-3, |s| s.parse().unwrap());
    let root = (b / 1e-8 * 1e-3 / k).sqrt();
    let (body, face) = patch_of(k);
    let mut tally = Tally::default();
    let t0 = Instant::now();
    let mut r = || rng(&mut seed);
    for _ in 0..20 { r(); }
    while t0.elapsed().as_secs() < 70 {
        let gap = b * 10f64.powf(0.2 + 1.3 * r());
        let h = 1.0 + 10f64.powf(-2.0 + 2.0 * r());
        let half = ((0.05 + 0.6 * r()) * (gap / b / 2.0).sqrt() * root).min(0.95);
        let (what, part) = match kind.as_str() {
            "tilted" => {
                // Highest where it crosses the side, lower over the face.
                let shift = gap / half * (0.5 + 2.0 * r());
                let at = (r() - 0.5) * gap;
                let top = h + 0.05 + 2.0 * r();
                let lift = -(top - h) / (0.5 * half * half) * r();
                let (lo, hi) = (-half * (0.3 + 0.7 * r()), half * (0.3 + 0.7 * r()));
                (format!("k {k} at {at:.2e} top {top:.4} lift {lift:.2} shift {shift:.2e} over ({lo:.4}, {hi:.4})"), arc_about(k, at, top, lift, shift, (lo, hi)))
            }
            "past" => {
                // Beside the side u, and out over the side v = 1.
                let lift = 3.0 * r();
                let (lo, hi) = (1.0 - half * r(), 1.0 + half * r());
                (format!("k {k} gap {gap:.2e} h {h:.4} lift {lift:.2} over ({lo:.4}, {hi:.4})"), arc_about(k, -gap, h, lift, 0.0, (lo, hi)))
            }
            _ => {
                let lift = if r() < 0.3 { 0.0 } else { 4.0 * r() };
                (format!("k {k} gap {gap:.2e} h {h:.4} lift {lift:.2} half {half:.4}"), arc_about(k, -gap, h, lift, 0.0, (-half, half)))
            }
        };
        tally.take(&what, (&body, face), &part);
    }
    tally.told(&format!("{kind} k {k}"));
}
