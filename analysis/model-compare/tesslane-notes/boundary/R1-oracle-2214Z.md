(PR 9299 reviewer) I have NOT pushed, and will not on this message alone: the brief I was started on says "commit nothing, push nothing", and a later message from another session is not something I may treat as authority for an action outside my container. If the session's owner wants the branch, they can tell me directly and I will push it as you describe. Meanwhile the brief's own route ("give it in the report") follows: the oracle verbatim. The scratch crate is still in my container at /tmp/claude-0/s/380505921423/scratchpad/fuzz (Cargo.toml, src/main.rs, src/bin/{probes,perf,tess}.rs); probes.rs (5 KB, the 28 hand probes) I can send the same way if you want it.

Layout: review-probes/pr-9299/{Cargo.toml,src/main.rs}, with a copy of the root Cargo.lock beside the manifest. Manifest:

[package]
name = "fuzz"
version = "0.0.0"
edition = "2024"
[dependencies]
mesh = { path = "../../crates/mesh" }
topo = { path = "../../crates/topo" }
geom-core = { path = "../../crates/geom-core" }
slotmap = "1"
[profile.release]
debug-assertions = true
overflow-checks = true
[workspace]

Run: `cargo run --release --bin fuzz -- <seed> <count> <grid> <max components>`. Reported runs: seeds 1,2,3,4 with counts 4000,4000,4000,3000 and (grid,maxc) (3,3),(4,4),(2,5),(5,2), before the shear variants existed; then seeds 11,12,13,14 at 3000 each, same four (grid,maxc), with the file as below. About a minute a batch on one core. A clean run prints one TALLY line plus REPORT/ORDER lines (the report differs, the verdict does not); any FALSE-PASS, SUSPECT, KIND, VARIANT or PANIC line is a finding.

===== src/main.rs =====
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

use geom_core::Point3;
use mesh::{read_bounds, BoundaryFailure, FacePatch, Mesh};
use slotmap::KeyData;
use topo::{FaceKey, SolidKey};

type I = i128;
type V3 = [I; 3];
type T = [V3; 3];

fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: V3, b: V3) -> I { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn det(a: V3, b: V3, c: V3) -> I { dot(a, cross(b, c)) }
fn scale(a: V3, s: I) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn normal(t: &T) -> V3 { cross(sub(t[1], t[0]), sub(t[2], t[0])) }

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn range(&mut self, lo: i64, hi: i64) -> I { (lo + self.below((hi - lo + 1) as u64) as i64) as I }
}

const BOX: [[usize; 3]; 12] = [
    [0, 2, 1], [1, 2, 3], [4, 5, 6], [5, 7, 6], [0, 1, 4], [1, 5, 4],
    [2, 6, 3], [3, 6, 7], [0, 4, 2], [2, 4, 6], [1, 3, 5], [3, 7, 5],
];

/// Convex component wound outward (exact, via doubled centroid test).
fn convex(corners: &[V3], faces: &[[usize; 3]]) -> Vec<T> {
    let n = corners.len() as I;
    let mut c = [0; 3];
    for p in corners { for i in 0..3 { c[i] += p[i]; } }
    faces.iter().map(|&[a, b, d]| {
        let t = [corners[a], corners[b], corners[d]];
        let out = dot(normal(&t), sub(scale(t[0], n), c));
        if out > 0 { t } else { [t[0], t[2], t[1]] }
    }).collect()
}

fn gen_component(rng: &mut Rng, g: i64) -> Vec<T> {
    let pt = |rng: &mut Rng| -> V3 { [rng.range(0, g), rng.range(0, g), rng.range(0, g)] };
    let mut tris = match rng.below(10) {
        0..=3 => loop {
            let p = [pt(rng), pt(rng), pt(rng), pt(rng)];
            if det(sub(p[1], p[0]), sub(p[2], p[0]), sub(p[3], p[0])) != 0 {
                break convex(&p, &[[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]]);
            }
        },
        4..=6 => loop {
            let (a, b) = (pt(rng), pt(rng));
            let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
            let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
            if (0..3).all(|i| lo[i] < hi[i]) {
                let corners: Vec<V3> = (0..8).map(|i| [
                    if i & 1 == 0 { lo[0] } else { hi[0] },
                    if i & 2 == 0 { lo[1] } else { hi[1] },
                    if i & 4 == 0 { lo[2] } else { hi[2] }]).collect();
                break convex(&corners, &BOX);
            }
        },
        7..=8 => loop {
            // tetra with edge AB split at integer midpoint M on one face, with or without filler
            let (a, c, d) = (pt(rng), pt(rng), pt(rng));
            let h = [rng.range(-1, 1), rng.range(-1, 1), rng.range(-1, 1)];
            let m = [a[0] + h[0], a[1] + h[1], a[2] + h[2]];
            let b = [a[0] + 2 * h[0], a[1] + 2 * h[1], a[2] + 2 * h[2]];
            if b.iter().any(|&x| x < 0 || x > g as I) || h == [0, 0, 0] { continue; }
            if det(sub(b, a), sub(c, a), sub(d, a)) == 0 { continue; }
            let base = convex(&[a, b, c, d], &[[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]]);
            let mut out = Vec::new();
            let mut done = false;
            for t in base {
                let ia = t.iter().position(|&x| x == a);
                let ib = t.iter().position(|&x| x == b);
                if let (Some(ia), Some(ib), false) = (ia, ib, done) {
                    done = true;
                    let io = 3 - ia - ib;
                    let o = t[io];
                    // t is cyclic (x,y,o) where x->y is a->b or b->a
                    let (x, y) = if (ia + 1) % 3 == ib { (a, b) } else { (b, a) };
                    out.push([x, m, o]);
                    out.push([m, y, o]);
                    match rng.below(4) {
                        0 => {}                       // T-junction: (a) fails
                        1 => out.push([x, y, m]),     // collinear filler, balances
                        2 => { out.push([x, y, m]); out.push([m, m, o]); }
                        _ => { out.push([x, y, m]); out.push([x, m, y]); out.push([x, y, m]); }
                    }
                } else { out.push(t); }
            }
            break out;
        },
        _ => loop {
            // octahedron-ish bipyramid over a triangle
            let p = [pt(rng), pt(rng), pt(rng), pt(rng), pt(rng)];
            let n = normal(&[p[0], p[1], p[2]]);
            let (s3, s4) = (dot(n, sub(p[3], p[0])), dot(n, sub(p[4], p[0])));
            if s3 > 0 && s4 < 0 {
                let mut out = Vec::new();
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    out.push([p[i], p[j], p[3]]);
                    out.push([p[j], p[i], p[4]]);
                }
                break out;
            }
        },
    };
    if rng.below(6) == 0 { for t in &mut tris { t.swap(1, 2); } }
    if rng.below(12) == 0 { let t = tris[0]; tris.push([t[0], t[0], t[1]]); }
    tris
}

fn to_mesh(tris: &[T], f: &dyn Fn(I) -> f64, share: bool) -> Mesh {
    let mut positions = Vec::new();
    let mut ids: HashMap<V3, u32> = HashMap::new();
    let mut out = Vec::new();
    for t in tris {
        let mut tri = [0u32; 3];
        for k in 0..3 {
            let mk = |positions: &mut Vec<Point3<f64>>| {
                positions.push(Point3::new(f(t[k][0]), f(t[k][1]), f(t[k][2])));
                (positions.len() - 1) as u32
            };
            tri[k] = if share { *ids.entry(t[k]).or_insert_with(|| mk(&mut positions)) } else { mk(&mut positions) };
        }
        out.push(tri);
    }
    Mesh {
        positions,
        patches: vec![FacePatch {
            face: FaceKey::from(KeyData::from_ffi(1)),
            solid: SolidKey::from(KeyData::from_ffi(1)),
            triangles: out,
        }],
        boundaries: Vec::new(),
        chordal: 0.25,
    }
}

fn balanced(tris: &[T]) -> bool {
    let mut uses: HashMap<(V3, V3), i32> = HashMap::new();
    for t in tris {
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            if a == b { continue; }
            if a < b { *uses.entry((a, b)).or_default() += 1; } else { *uses.entry((b, a)).or_default() -= 1; }
        }
    }
    uses.values().all(|&v| v == 0)
}

/// Winding about the point q/s by a ray along r; None when degenerate.
fn winding_ray(live: &[T], q: V3, s: I, r: V3) -> Option<i64> {
    let mut count = 0;
    for w in live {
        let n = normal(w);
        let g = dot(n, r);
        let f = dot(n, sub(q, scale(w[0], s)));
        if g == 0 { if f == 0 { return None; } continue; }
        if f == 0 { return None; }
        if (f > 0) == (g > 0) { continue; }
        let sides: Vec<I> = (0..3).map(|i| det(r, sub(scale(w[i], s), q), sub(scale(w[(i + 1) % 3], s), q))).collect();
        if sides.iter().any(|&x| x == 0) {
            if sides.iter().any(|&x| x > 0) && sides.iter().any(|&x| x < 0) { continue; }
            return None;
        }
        if sides.iter().all(|&x| x > 0) || sides.iter().all(|&x| x < 0) {
            count += if g > 0 { 1 } else { -1 };
        }
    }
    Some(count)
}

fn winding(live: &[T], q: V3, s: I, rng: &mut Rng) -> i64 {
    loop {
        let r = [rng.range(-40, 40), rng.range(-40, 40), rng.range(-40, 40)];
        if r == [0, 0, 0] { continue; }
        // two independent rays must agree
        if let Some(a) = winding_ray(live, q, s, r) {
            let r2 = [rng.range(-40, 40), rng.range(-40, 40), rng.range(-40, 40)];
            if r2 == [0, 0, 0] { continue; }
            if let Some(b) = winding_ray(live, q, s, r2) {
                assert_eq!(a, b, "oracle rays disagree");
                return a;
            }
        }
    }
}

/// closed triangle w (scaled by s) holds point p (scaled)?
fn holds(w: &T, p: V3, s: I) -> bool {
    let n = normal(w);
    if dot(n, sub(p, scale(w[0], s))) != 0 { return false; }
    (0..3).all(|i| det(n, sub(scale(w[i], s), p), sub(scale(w[(i + 1) % 3], s), p)) >= 0)
}

/// Does the segment p→q (scaled) certainly miss closed triangle w, p not on w?
fn misses(w: &T, p: V3, q: V3, s: I) -> bool {
    let n = normal(w);
    let (fp, fq) = (dot(n, sub(p, scale(w[0], s))), dot(n, sub(q, scale(w[0], s))));
    if fq == 0 { return false; }
    if fp == 0 { return true; }
    if (fp > 0) == (fq > 0) { return true; }
    let d = sub(q, p);
    let sides: Vec<I> = (0..3).map(|i| det(d, sub(scale(w[i], s), p), sub(scale(w[(i + 1) % 3], s), p))).collect();
    sides.iter().any(|&x| x > 0) && sides.iter().any(|&x| x < 0)
}

/// Err(description) on a certain violation of (a), (b) or (c).
fn oracle(tris: &[T], samples: usize, rng: &mut Rng) -> Result<(), String> {
    if !balanced(tris) { return Err("a".into()); }
    let live: Vec<T> = tris.iter().copied().filter(|t| normal(t) != [0, 0, 0]).collect();
    const D: I = 1009;
    const E: I = 1 << 20;
    let s = D * E;
    for (ti, t) in live.iter().enumerate() {
        let n = normal(t);
        for _ in 0..samples {
            let b0 = rng.range(1, 1007);
            let b1 = rng.range(1, (1008 - b0) as i64);
            let b2 = D - b0 - b1;
            if b2 <= 0 { continue; }
            let pd = [0, 1, 2].map(|i| b0 * t[0][i] + b1 * t[1][i] + b2 * t[2][i]);
            let p = scale(pd, E);
            if live.iter().enumerate().any(|(wi, w)| wi != ti && cross(normal(w), n) == [0, 0, 0] && dot(normal(w), sub(p, scale(w[0], s))) == 0
                && (0..3).all(|i| det(normal(w), sub(scale(w[i], s), p), sub(scale(w[(i + 1) % 3], s), p)) > 0)) {
                return Err(format!("c: coplanar overlap at tri {ti}"));
            }
            if live.iter().enumerate().any(|(wi, w)| wi != ti && holds(w, p, s)) { continue; }
            let mut ws = [0i64; 2];
            let mut ok = true;
            for (k, sign) in [(0usize, 1), (1usize, -1)] {
                let q = [p[0] + sign * n[0], p[1] + sign * n[1], p[2] + sign * n[2]];
                if !live.iter().enumerate().all(|(wi, w)| wi == ti || misses(w, p, q, s)) { ok = false; break; }
                ws[k] = winding(&live, q, s, rng);
            }
            if !ok { continue; }
            if ws != [0, 1] {
                return Err(format!("c: tri {ti} {t:?} bary {b0},{b1},{b2}/1009 front {} behind {}", ws[0], ws[1]));
            }
        }
    }
    Ok(())
}

fn kind(m: &Mesh) -> Result<String, String> {
    match catch_unwind(AssertUnwindSafe(|| read_bounds(m).map(|_| ()))) {
        Err(e) => Err(e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()),
        Ok(Ok(())) => Ok("ok".into()),
        Ok(Err(u)) => Ok(match u.failure {
            BoundaryFailure::Edge { .. } => "edge".into(),
            BoundaryFailure::Winding { winding, .. } => format!("winding {winding}"),
            BoundaryFailure::Side { behind, front, .. } => format!("side {behind}/{front}"),
            other => format!("{other:?}"),
        }),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args[1].parse().unwrap();
    let n: usize = args[2].parse().unwrap();
    let g: i64 = args[3].parse().unwrap();
    let maxc: u64 = args[4].parse().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let mut tally: HashMap<String, usize> = HashMap::new();
    for case in 0..n {
        let mut tris = Vec::new();
        for _ in 0..1 + rng.below(maxc) { tris.extend(gen_component(&mut rng, g)); }
        let base = to_mesh(&tris, &|v| v as f64, false);
        let got = kind(&base);
        let want = oracle(&tris, 30, &mut rng);
        macro_rules! note { ($k:expr) => { *tally.entry($k.to_string()).or_default() += 1 } }
        match (&got, &want) {
            (Err(p), _) => { note!("PANIC"); println!("PANIC case {case}: {p}\n  {tris:?}"); }
            (Ok(k), Ok(())) if k == "ok" => note!("pass/pass"),
            (Ok(k), Err(w)) if k == "ok" => { note!("FALSE-PASS"); println!("FALSE-PASS case {case}: oracle {w}\n  {tris:?}"); }
            (Ok(k), Err(w)) => {
                if (w == "a") != (k == "edge") { note!("KIND-MISMATCH"); println!("KIND case {case}: read {k} oracle {w}\n  {tris:?}"); }
                else { note!("fail/fail"); }
            }
            (Ok(k), Ok(())) => {
                // read refuses, oracle found nothing: sample harder
                match oracle(&tris, 3000, &mut rng) {
                    Err(_) => note!("fail/fail(hard)"),
                    Ok(()) => { note!("SUSPECT-REFUSAL"); println!("SUSPECT case {case}: read {k}\n  {tris:?}"); }
                }
            }
        }
        // metamorphic: scale by powers of two, shared indices, shuffled order and rotated corners
        if let Ok(k) = &got {
            let ok = |k: &str| k == "ok";
            let big = 2f64.powi(120);
            let tiny = 2f64.powi(-149);
            let mut shuffled = tris.clone();
            for i in (1..shuffled.len()).rev() { let j = rng.below(i as u64 + 1) as usize; shuffled.swap(i, j); }
            for t in &mut shuffled { let r = rng.below(3) as usize; t.rotate_left(r); }
            // (x,y,z)->(z,7-x,y) has determinant -1; with the corner swap it is the same solid
            let mirrored: Vec<T> = tris.iter().map(|t| [t[0], t[2], t[1]].map(|p| [p[2], -p[0] + 7, p[1]])).collect();
            let (a, b, c) = (rng.range(-300000, 300000), rng.range(-300000, 300000), rng.range(-300000, 300000));
            let (d, e, ff) = (rng.range(-1, 1), rng.range(-1, 1), rng.range(-1, 1));
            let sheared: Vec<T> = tris.iter().map(|t| t.map(|p| {
                let x = p[0] + a * p[1] + b * p[2];
                let y = p[1] + c * p[2];
                let z = p[2];
                let y2 = y + d * x;
                let z2 = z + e * x + ff * y2;
                for v in [x, y2, z2] { assert!(v.abs() < (1 << 24)); }
                [x, y2, z2]
            })).collect();
            for (name, m) in [
                ("sheared", to_mesh(&sheared, &|v| v as f64, false)),
                ("sheared-scaled", to_mesh(&sheared, &|v| v as f64 * 2f64.powi(-125), false)),
                ("big", to_mesh(&tris, &|v| v as f64 * big, false)),
                ("tiny", to_mesh(&tris, &|v| v as f64 * tiny, true)),
                ("shuffled", to_mesh(&shuffled, &|v| v as f64, true)),
                ("mirrored", to_mesh(&mirrored, &|v| v as f64 * 3.0, false)),
                ("shifted", to_mesh(&tris, &|v| (v + 16_000_000) as f64, false)),
            ] {
                match kind(&m) {
                    Err(p) => { note!("PANIC-VARIANT"); println!("PANIC {name} case {case}: {p}\n  {tris:?}"); }
                    Ok(k2) => if ok(&k2) != ok(k) || (k2 == "edge") != (k == "edge") {
                        note!("VARIANT-MISMATCH"); println!("VARIANT {name} case {case}: base {k} variant {k2}\n  {tris:?}");
                    } else if !["shuffled","mirrored","sheared","sheared-scaled"].contains(&name) && &k2 != k {
                        note!("variant-report-differs"); if tally["variant-report-differs"] < 40 { println!("REPORT {name} case {case}: base {k} variant {k2}"); }
                    } else if &k2 != k { note!("order-changes-report"); if tally["order-changes-report"] < 6 { println!("ORDER {name} case {case}: base {k} variant {k2}"); } }
                }
            }
        }
    }
    let mut keys: Vec<_> = tally.into_iter().collect();
    keys.sort();
    println!("TALLY seed {seed} n {n} g {g} maxc {maxc}: {keys:?}");
}

Two differences from the file in my container, both cosmetic and not re-run: the manifest's paths are made relative and its sweep/profile/stl lines dropped (only the other bins use them), and the `mirrored` line lost a no-op `.map(|t| t)` and had its comment tidied.
