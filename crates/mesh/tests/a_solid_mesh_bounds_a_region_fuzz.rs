//! **A differential search for a false pass**: random soups of
//! tetrahedra, boxes, split-edged tetrahedra and bipyramids on small
//! integer grids, one to several components sharing coordinates, read by
//! `mesh::read_bounds` and by an exact oracle that shares none of its code
//! (`i128`; its own edge balance; the winding by rays just in front of and
//! behind sampled rational points of each triangle, each point's step
//! proved to cross nothing; coplanar overlap). Then seven exact variants
//! of each soup, whose verdict must not move: scales of 2¹²⁰ and 2⁻¹⁴⁹
//! (into the subnormals), a unimodular shear to 24-bit coordinates (every
//! product of three inexact in f64, so the exact arm decides) and the same
//! at 2⁻¹²⁵, a mirror, a shuffle with corners rotated, and a shift; under
//! the scales and the shift the failure named must not move either.
//!
//! A counterexample search (`docs/prompts/implementer-discipline.md` §8):
//! the seed varies and is logged; `CAD_FUZZ_SEED` replays it and
//! `CAD_FUZZ_EFFORT` scales the soups. The oracle samples, so it can only
//! refute: where the read refuses and the oracle finds nothing at its
//! first sampling it samples harder before calling the refusal suspect.
//! The oracle was written by a review of PR 9299.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

test_utils::gated_to!["crates/mesh/src/bounds/", "crates/mesh/src/bounds.rs"];

use std::collections::HashMap;

use geom_core::Point3;
use mesh::{BoundaryFailure, FacePatch, Mesh, read_bounds};
use slotmap::KeyData;
use topo::{FaceKey, SolidKey};

type I = i128;
type V3 = [I; 3];
type T = [V3; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: V3, b: V3) -> I {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn det(a: V3, b: V3, c: V3) -> I {
    dot(a, cross(b, c))
}
fn scale(a: V3, s: I) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn normal(t: &T) -> V3 {
    cross(sub(t[1], t[0]), sub(t[2], t[0]))
}

/// The oracle's draws, over the shared fuzz stream.
struct Rng(test_utils::fuzz::Rng);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0.below(usize::try_from(n).unwrap()) as u64
    }
    fn range(&mut self, lo: i64, hi: i64) -> I {
        (lo + i64::try_from(self.below(u64::try_from(hi - lo + 1).unwrap())).unwrap()) as I
    }
}

const BOX: [[usize; 3]; 12] = [
    [0, 2, 1],
    [1, 2, 3],
    [4, 5, 6],
    [5, 7, 6],
    [0, 1, 4],
    [1, 5, 4],
    [2, 6, 3],
    [3, 6, 7],
    [0, 4, 2],
    [2, 4, 6],
    [1, 3, 5],
    [3, 7, 5],
];

/// Convex component wound outward (exact, via doubled centroid test).
fn convex(corners: &[V3], faces: &[[usize; 3]]) -> Vec<T> {
    let n = corners.len() as I;
    let mut c = [0; 3];
    for p in corners {
        for i in 0..3 {
            c[i] += p[i];
        }
    }
    faces
        .iter()
        .map(|&[a, b, d]| {
            let t = [corners[a], corners[b], corners[d]];
            let out = dot(normal(&t), sub(scale(t[0], n), c));
            if out > 0 { t } else { [t[0], t[2], t[1]] }
        })
        .collect()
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
                let corners: Vec<V3> = (0..8)
                    .map(|i| {
                        [
                            if i & 1 == 0 { lo[0] } else { hi[0] },
                            if i & 2 == 0 { lo[1] } else { hi[1] },
                            if i & 4 == 0 { lo[2] } else { hi[2] },
                        ]
                    })
                    .collect();
                break convex(&corners, &BOX);
            }
        },
        7..=8 => loop {
            // tetra with edge AB split at integer midpoint M on one face, with or without filler
            let (a, c, d) = (pt(rng), pt(rng), pt(rng));
            let h = [rng.range(-1, 1), rng.range(-1, 1), rng.range(-1, 1)];
            let m = [a[0] + h[0], a[1] + h[1], a[2] + h[2]];
            let b = [a[0] + 2 * h[0], a[1] + 2 * h[1], a[2] + 2 * h[2]];
            if b.iter().any(|&x| x < 0 || x > g as I) || h == [0, 0, 0] {
                continue;
            }
            if det(sub(b, a), sub(c, a), sub(d, a)) == 0 {
                continue;
            }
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
                        0 => {}                   // T-junction: (a) fails
                        1 => out.push([x, y, m]), // collinear filler, balances
                        2 => {
                            out.push([x, y, m]);
                            out.push([m, m, o]);
                        }
                        _ => {
                            out.push([x, y, m]);
                            out.push([x, m, y]);
                            out.push([x, y, m]);
                        }
                    }
                } else {
                    out.push(t);
                }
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
    if rng.below(6) == 0 {
        for t in &mut tris {
            t.swap(1, 2);
        }
    }
    if rng.below(12) == 0 {
        let t = tris[0];
        tris.push([t[0], t[0], t[1]]);
    }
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
            tri[k] = if share {
                *ids.entry(t[k]).or_insert_with(|| mk(&mut positions))
            } else {
                mk(&mut positions)
            };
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
            if a == b {
                continue;
            }
            if a < b {
                *uses.entry((a, b)).or_default() += 1;
            } else {
                *uses.entry((b, a)).or_default() -= 1;
            }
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
        if g == 0 {
            if f == 0 {
                return None;
            }
            continue;
        }
        if f == 0 {
            return None;
        }
        if (f > 0) == (g > 0) {
            continue;
        }
        let sides: Vec<I> = (0..3)
            .map(|i| det(r, sub(scale(w[i], s), q), sub(scale(w[(i + 1) % 3], s), q)))
            .collect();
        if sides.contains(&0) {
            if sides.iter().any(|&x| x > 0) && sides.iter().any(|&x| x < 0) {
                continue;
            }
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
        if r == [0, 0, 0] {
            continue;
        }
        // two independent rays must agree
        if let Some(a) = winding_ray(live, q, s, r) {
            let r2 = [rng.range(-40, 40), rng.range(-40, 40), rng.range(-40, 40)];
            if r2 == [0, 0, 0] {
                continue;
            }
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
    if dot(n, sub(p, scale(w[0], s))) != 0 {
        return false;
    }
    (0..3).all(|i| det(n, sub(scale(w[i], s), p), sub(scale(w[(i + 1) % 3], s), p)) >= 0)
}

/// Does the segment p→q (scaled) certainly miss closed triangle w, p not on w?
fn misses(w: &T, p: V3, q: V3, s: I) -> bool {
    let n = normal(w);
    let (fp, fq) = (
        dot(n, sub(p, scale(w[0], s))),
        dot(n, sub(q, scale(w[0], s))),
    );
    if fq == 0 {
        return false;
    }
    if fp == 0 {
        return true;
    }
    if (fp > 0) == (fq > 0) {
        return true;
    }
    let d = sub(q, p);
    let sides: Vec<I> = (0..3)
        .map(|i| det(d, sub(scale(w[i], s), p), sub(scale(w[(i + 1) % 3], s), p)))
        .collect();
    sides.iter().any(|&x| x > 0) && sides.iter().any(|&x| x < 0)
}

/// Err(description) on a certain violation of (a), (b) or (c).
fn oracle(tris: &[T], samples: usize, rng: &mut Rng) -> Result<(), String> {
    if !balanced(tris) {
        return Err("a".into());
    }
    let live: Vec<T> = tris
        .iter()
        .copied()
        .filter(|t| normal(t) != [0, 0, 0])
        .collect();
    const D: I = 1009;
    const E: I = 1 << 20;
    let s = D * E;
    for (ti, t) in live.iter().enumerate() {
        let n = normal(t);
        for _ in 0..samples {
            let b0 = rng.range(1, 1007);
            let b1 = rng.range(1, (1008 - b0) as i64);
            let b2 = D - b0 - b1;
            if b2 <= 0 {
                continue;
            }
            let pd = [0, 1, 2].map(|i| b0 * t[0][i] + b1 * t[1][i] + b2 * t[2][i]);
            let p = scale(pd, E);
            if live.iter().enumerate().any(|(wi, w)| {
                wi != ti
                    && cross(normal(w), n) == [0, 0, 0]
                    && dot(normal(w), sub(p, scale(w[0], s))) == 0
                    && (0..3).all(|i| {
                        det(
                            normal(w),
                            sub(scale(w[i], s), p),
                            sub(scale(w[(i + 1) % 3], s), p),
                        ) > 0
                    })
            }) {
                return Err(format!("c: coplanar overlap at tri {ti}"));
            }
            if live
                .iter()
                .enumerate()
                .any(|(wi, w)| wi != ti && holds(w, p, s))
            {
                continue;
            }
            let mut ws = [0i64; 2];
            let mut ok = true;
            for (k, sign) in [(0usize, 1), (1usize, -1)] {
                let q = [p[0] + sign * n[0], p[1] + sign * n[1], p[2] + sign * n[2]];
                if !live
                    .iter()
                    .enumerate()
                    .all(|(wi, w)| wi == ti || misses(w, p, q, s))
                {
                    ok = false;
                    break;
                }
                ws[k] = winding(&live, q, s, rng);
            }
            if !ok {
                continue;
            }
            if ws != [0, 1] {
                return Err(format!(
                    "c: tri {ti} {t:?} bary {b0},{b1},{b2}/1009 front {} behind {}",
                    ws[0], ws[1]
                ));
            }
        }
    }
    Ok(())
}

/// The read's verdict, by kind.
fn kind(m: &Mesh) -> String {
    match read_bounds(m).map(|_| ()) {
        Ok(()) => "ok".into(),
        Err(u) => match u.failure {
            BoundaryFailure::Edge { .. } => "edge".into(),
            BoundaryFailure::Winding { winding, .. } => format!("winding {winding}"),
            BoundaryFailure::Side { behind, front, .. } => format!("side {behind}/{front}"),
            other => format!("{other:?}"),
        },
    }
}

#[test]
fn no_soup_passes_that_an_exact_oracle_refutes() {
    let mut rng = Rng(test_utils::fuzz::start("bounds_oracle"));
    let replay = test_utils::fuzz::replay();
    let mut tally: HashMap<&str, usize> = HashMap::new();
    for case in 0..test_utils::fuzz::scaled(8) {
        let (g, maxc) = [(3, 3), (4, 4), (2, 5), (5, 2)][case % 4];
        let mut tris = Vec::new();
        for _ in 0..1 + rng.below(maxc) {
            tris.extend(gen_component(&mut rng, g));
        }
        let got = kind(&to_mesh(&tris, &|v| v as f64, false));
        let want = oracle(&tris, 30, &mut rng);
        match &want {
            Ok(()) if got == "ok" => *tally.entry("pass/pass").or_default() += 1,
            Err(w) => {
                assert_ne!(
                    got, "ok",
                    "case {case}: the read passes what the oracle refutes ({w}): {tris:?}; {replay}"
                );
                assert_eq!(
                    w == "a",
                    got == "edge",
                    "case {case}: read {got}, oracle {w}: {tris:?}; {replay}"
                );
                *tally.entry("fail/fail").or_default() += 1;
            }
            Ok(()) => {
                assert!(
                    oracle(&tris, 3000, &mut rng).is_err(),
                    "case {case}: the read refuses ({got}) what the oracle finds no fault in: {tris:?}; {replay}"
                );
                *tally.entry("fail/fail (sampled harder)").or_default() += 1;
            }
        }
        let mut shuffled = tris.clone();
        for i in (1..shuffled.len()).rev() {
            let j = rng.below(i as u64 + 1) as usize;
            shuffled.swap(i, j);
        }
        for t in &mut shuffled {
            let r = rng.below(3) as usize;
            t.rotate_left(r);
        }
        // (x, y, z) → (z, 7 − x, y) has determinant −1; with the corners
        // swapped it is the same solid.
        let mirrored: Vec<T> = tris
            .iter()
            .map(|t| [t[0], t[2], t[1]].map(|p| [p[2], -p[0] + 7, p[1]]))
            .collect();
        let (a, b, c) = (
            rng.range(-300_000, 300_000),
            rng.range(-300_000, 300_000),
            rng.range(-300_000, 300_000),
        );
        let (d, e, ff) = (rng.range(-1, 1), rng.range(-1, 1), rng.range(-1, 1));
        let sheared: Vec<T> = tris
            .iter()
            .map(|t| {
                t.map(|p| {
                    let x = p[0] + a * p[1] + b * p[2];
                    let y = p[1] + c * p[2];
                    let z = p[2];
                    let y2 = y + d * x;
                    let z2 = z + e * x + ff * y2;
                    [x, y2, z2]
                })
            })
            .collect();
        let (big, tiny) = (2f64.powi(120), 2f64.powi(-149));
        for (name, m) in [
            ("sheared", to_mesh(&sheared, &|v| v as f64, false)),
            (
                "sheared at 2^-125",
                to_mesh(&sheared, &|v| v as f64 * 2f64.powi(-125), false),
            ),
            ("at 2^120", to_mesh(&tris, &|v| v as f64 * big, false)),
            ("at 2^-149", to_mesh(&tris, &|v| v as f64 * tiny, true)),
            ("shuffled", to_mesh(&shuffled, &|v| v as f64, true)),
            ("mirrored", to_mesh(&mirrored, &|v| v as f64 * 3.0, false)),
            (
                "shifted",
                to_mesh(&tris, &|v| (v + 16_000_000) as f64, false),
            ),
        ] {
            let k = kind(&m);
            assert_eq!(
                (k == "ok", k == "edge"),
                (got == "ok", got == "edge"),
                "case {case}: {name} reads {k} where the soup reads {got}: {tris:?}; {replay}"
            );
            // A power of two scales every predicate by a positive power and
            // a shift moves none, so the same choices are made and the same
            // failure is named.
            if ["at 2^120", "at 2^-149", "shifted"].contains(&name) {
                assert_eq!(
                    k, got,
                    "case {case}: {name} names another failure: {tris:?}; {replay}"
                );
            }
        }
    }
    println!("[fuzz] bounds_oracle: {tally:?}");
}
