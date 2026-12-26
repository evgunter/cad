//! Review probe (PR 10761): one deterministic set of spline walls and lines,
//! read by `read_measured`, each answer written out so that the merge base's
//! and the head's can be laid side by side, and each held to an oracle:
//! Newton's method from a grid, which shares no code with the walk.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use core::num::NonZeroUsize;
use geom::NurbsSurface;
use geom_brep::curve_face::line_patch::{read_measured, Measure, PatchRefusal};
use geom_core::spline::Knots;
use geom_core::{Band, Point3, Sign, UnitVec3, Vec3, WorkAllowance};
use std::io::Write;
use test_utils::fuzz::Rng;

fn knots(rng: &mut Rng, p: usize, cells: usize) -> (Knots<f64>, usize) {
    let end = NonZeroUsize::new(p + 1).unwrap();
    let mut at = vec![0.0];
    for _ in 1..cells {
        let l = *at.last().unwrap();
        at.push(l + rng.log_uniform(0.05, 1.0));
    }
    let l = *at.last().unwrap();
    at.push(l + rng.log_uniform(0.05, 1.0));
    let mut n = p + 1;
    let runs = at.iter().enumerate().map(|(k, x)| {
        if k == 0 || k == cells { (*x, end) } else {
            let m = 1 + rng.below(p);
            n += m;
            (*x, NonZeroUsize::new(m).unwrap())
        }
    }).collect();
    (Knots::new(runs, p).unwrap(), n)
}

pub fn chart(rng: &mut Rng, kind: usize) -> Option<(&'static str, NurbsSurface<f64>)> {
    let (pu, pv) = (1 + rng.below(4), 1 + rng.below(4));
    let (cu, cv) = (1 + rng.below(3), 1 + rng.below(3));
    let (ku, nu) = knots(rng, pu, cu);
    let (kv, nv) = knots(rng, pv, cv);
    let size = rng.log_uniform(1e-2, 1.0);
    let rough = rng.log_uniform(1e-3, 1.5);
    let g = |k: usize, n: usize| k as f64 / (n - 1) as f64;
    Some(match kind {
        // A free net, rational or not, sheared by up to almost flat.
        0 | 1 => {
            let shear = if rng.below(2) == 0 { 1.0 } else { rng.log_uniform(1e-3, 1.0) };
            let mut c = Vec::new();
            for i in 0..nu { for j in 0..nv {
                let (x, y) = (g(i, nu), g(j, nv));
                let mut b = || rough * rng.range(-0.3, 0.3);
                let (p, q, r) = (b(), b(), b());
                c.push(Point3::new(size * (x + y * (1.0 - shear) + p), size * (y * shear + q * shear), size * r));
            } }
            let w = c.iter().map(|_| if kind == 0 { 1.0 } else { rng.log_uniform(0.3, 3.0) }).collect();
            (if kind == 0 { "free" } else { "rational" }, NurbsSurface::new(ku, kv, c, w).ok()?)
        }
        // A meridian spline turned a whole turn: rational, closed, a pole at
        // one end or both, or none.
        2 => {
            let two = NonZeroUsize::new(2).unwrap();
            let three = NonZeroUsize::new(3).unwrap();
            let around = Knots::new(vec![(0.0, three), (0.25, two), (0.5, two), (0.75, two), (1.0, three)], 2).unwrap();
            let h = 0.5_f64.sqrt();
            let ring = [(1.0, 0.0, 1.0), (1.0, 1.0, h), (0.0, 1.0, 1.0), (-1.0, 1.0, h), (-1.0, 0.0, 1.0), (-1.0, -1.0, h), (0.0, -1.0, 1.0), (1.0, -1.0, h), (1.0, 0.0, 1.0)];
            let pole = rng.below(3);
            let (mut c, mut w) = (Vec::new(), Vec::new());
            for i in 0..nu {
                let mut r = size * (0.4 + rough * rng.range(-0.2, 0.2));
                if (i == 0 && pole > 0) || (i == nu - 1 && pole > 1) { r = 0.0; }
                let z = size * (g(i, nu) + 0.1 * rough * rng.range(-1.0, 1.0));
                for (x, y, a) in ring { c.push(Point3::new(r * x, r * y, z)); w.push(a); }
            }
            ("revolved", NurbsSurface::new(ku, around, c, w).ok()?)
        }
        // The fit of a free patch moved off along its normals.
        3 => {
            let e = NonZeroUsize::new(3).unwrap();
            let k = || Knots::new(vec![(0.0, e), (1.0, e)], 2).unwrap();
            let mut c = Vec::new();
            for i in 0..3 { for j in 0..3 {
                c.push(Point3::new(0.5 * i as f64, 0.5 * j as f64, rough.min(0.6) * rng.range(-0.5, 0.5)));
            } }
            let b = NurbsSurface::new(k(), k(), c, vec![1.0; 9]).ok()?;
            let band = Band::new(1e-9, 1e-8).unwrap();
            ("offset", geom_brep::offset_fit::fit_offset_at(&b, rng.range(0.01, 0.05), 1e-6, band, WorkAllowance::ONE).ok()?.0)
        }
        // A canal band: a circle's arc carried along a bent spine, as a
        // fillet's is, its ends run down to nothing.
        _ => {
            let h = core::f64::consts::FRAC_1_SQRT_2;
            let e = NonZeroUsize::new(3).unwrap();
            let arc = Knots::new(vec![(0.0, e), (1.0, e)], 2).unwrap();
            let (mut c, mut w) = (Vec::new(), Vec::new());
            for (x, y, a) in [(1.0, 0.0, 1.0), (1.0, 1.0, h), (0.0, 1.0, 1.0)] {
                for j in 0..nv {
                    let t = g(j, nv);
                    let r = size * 0.2 * if rough < 0.05 { t } else { 1.0 };
                    let bend = 0.3 * size * rough * (t * 6.0).sin();
                    c.push(Point3::new(r * x + bend, r * y - bend * 0.5, size * t)); w.push(a);
                }
            }
            ("canal", NurbsSurface::new(arc, kv, c, w).ok()?)
        }
    })
}

pub fn way(rng: &mut Rng) -> Vec3<f64> {
    let z = rng.range(-1.0, 1.0);
    let a = rng.range(0.0, core::f64::consts::TAU);
    let r = (1.0_f64 - z * z).sqrt();
    Vec3::new(r * a.cos(), r * a.sin(), z)
}

/// Every meeting Newton finds from a grid on each knot cell: `(t, side)`,
/// one for each place of the chart.
pub fn oracle(c: &NurbsSurface<f64>, o: Point3<f64>, d: Vec3<f64>) -> Vec<(f64, f64, f64, f64)> {
    let (bu, bv) = (c.knot_values_u().breakpoint_values().unwrap(), c.knot_values_v().breakpoint_values().unwrap());
    let mut met: Vec<(f64, f64, f64, f64)> = Vec::new();
    const N: usize = 7;
    for (a, b) in (0..bu.len() - 1).flat_map(|a| (0..bv.len() - 1).map(move |b| (a, b))) {
        let (u0, u1, v0, v1) = (bu[a], bu[a + 1], bv[b], bv[b + 1]);
        for k in 0..N * N {
            let f = |k: usize| (k as f64 + 0.5) / N as f64;
            let (mut u, mut v) = (u0 + (u1 - u0) * f(k / N), v0 + (v1 - v0) * f(k % N));
            let mut ok = false;
            for _ in 0..25 {
                let j = c.ders(u, v);
                let det = d.dot(j.du.cross(j.dv));
                let off = o - j.point;
                let (du, dv) = (d.dot(off.cross(j.dv)) / det, d.dot(j.du.cross(off)) / det);
                if !(du.is_finite() && dv.is_finite()) { ok = false; break; }
                let (nu, nv) = ((u + du).clamp(u0, u1), (v + dv).clamp(v0, v1));
                ok = (nu - u).abs() <= 1e-13 * (u1 - u0) && (nv - v).abs() <= 1e-13 * (v1 - v0);
                (u, v) = (nu, nv);
                if ok { break; }
            }
            if !ok { continue; }
            let j = c.ders(u, v);
            let off = j.point - o;
            let t = off.dot(d);
            if (off - d * t).norm() > 1e-13 { continue; }
            if met.iter().all(|m| (m.2 - u).abs() > 1e-7 || (m.3 - v).abs() > 1e-7) {
                met.push((t, d.dot(j.du.cross(j.dv)), u, v));
            }
        }
    }
    met
}

#[test]
fn compare() {
    let n: usize = std::env::var("RV_N").map_or(1200, |x| x.parse().unwrap());
    let seed: u64 = std::env::var("RV_SEED").map_or(1, |x| x.parse().unwrap());
    let mut out = std::fs::File::create(std::env::var("RV_OUT").unwrap()).unwrap();
    let checks = std::env::var("RV_ORACLE").is_ok();
    let (mut wrong, mut spent) = (0, std::collections::BTreeMap::<&str, (f64, usize)>::new());
    for case in 0..n {
        let mut rng = Rng::from_seed(seed.wrapping_mul(1_000_003).wrapping_add(case as u64));
        let kind = rng.below(5);
        if kind == 3 && case % 8 != 0 { continue; }
        let Some((name, c)) = chart(&mut rng, kind) else { continue };
        let ((a, b), (e, f)) = (c.knot_values_u().domain(), c.knot_values_v().domain());
        for l in 0..6 {
            let (u, v) = (rng.range(a, b), rng.range(e, f));
            let j = c.ders(u, v);
            let t = j.du * rng.range(-1.0, 1.0) / j.du.norm().max(1e-30) + j.dv * rng.range(-1.0, 1.0) / j.dv.norm().max(1e-30);
            let d = match rng.below(4) {
                0 => way(&mut rng),
                1 => j.du.cross(j.dv),
                _ => t.normalize() + way(&mut rng) * rng.log_uniform(1e-4, 1.0),
            };
            if !(d.norm() > 1e-12) { continue; }
            let line = geom::Line { origin: j.point + way(&mut rng) * rng.log_uniform(1e-10, 1e-2), dir: UnitVec3::squared(d) };
            let eps = [1e-6, 1e-9, 1e-12][rng.below(3)];
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let span = (-rng.log_uniform(1e-2, 4.0), rng.log_uniform(1e-2, 4.0));
            let mut m = Measure::default();
            let from = std::time::Instant::now();
            let got = read_measured(&line, span, &c, band, &mut m);
            let took = from.elapsed().as_secs_f64();
            let s = spent.entry(name).or_default();
            s.0 += took; s.1 += m.visits;
            let (tag, found, unread) = match &got {
                Ok(f) => ("ok", f.clone(), vec![]),
                Err(PatchRefusal::Stretches { found, unread }) => ("part", found.clone(), unread.clone()),
                Err(PatchRefusal::Whole(_)) => ("whole", vec![], vec![]),
            };
            let mut at: Vec<(f64, bool)> = found.iter().map(|x| { let (p, q) = x.advance.ends(); (0.5 * (p + q), x.incidence == Sign::Positive) }).collect();
            at.sort_by(|a, b| a.0.total_cmp(&b.0));
            // One crossing counted twice: two found on one side of the chart at
            // one place of it.
            for (i, x) in found.iter().enumerate() { for y in &found[..i] {
                let ((p, q), (r, s)) = (x.advance.ends(), y.advance.ends());
                let near = |k: usize| x.rect[k] <= y.rect[k + 1] && y.rect[k] <= x.rect[k + 1];
                if x.incidence == y.incidence && p <= s + band.escalate() && r <= q + band.escalate() && near(0) && near(2) {
                    println!("TWICE {case}.{l} {name} eps {eps:e} {x:?} {y:?}");
                }
            } }
            writeln!(out, "{case}.{l}\t{name}\t{eps:e}\t{tag}\t{at:?}\t{}\t{}\t{:.6}", unread.len(), m.visits, took).unwrap();
            if checks && tag != "whole" {
                let gap = 3.0 * band.escalate();
                for (t, side, u, v) in oracle(&c, line.origin, line.dir.get()) {
                    if !(span.0 + gap < t && t < span.1 - gap) { continue; }
                    let held = found.iter().any(|x| { let (p, q) = x.advance.ends(); p - gap <= t && t <= q + gap && (side > 0.0) == (x.incidence == Sign::Positive) })
                        || unread.iter().any(|w| w.window.0 - gap <= t && t <= w.window.1 + gap);
                    if !held { wrong += 1; println!("DROPPED {case}.{l} {name} eps {eps:e} t {t:e} side {side:e} at ({u}, {v}) of {at:?} {tag}"); }
                }
                let all = oracle(&c, line.origin, line.dir.get());
                let real = |x: &geom_brep::curve_face::line_patch::PatchCrossing<f64>| {
                    let (p, q) = x.advance.ends();
                    if all.iter().any(|m| p - gap <= m.0 && m.0 <= q + gap) { return true; }
                    // From the middle of its own rectangle, in it to the end.
                    let (o, d) = (line.origin, line.dir.get());
                    let [u0, u1, v0, v1] = x.rect;
                    let (mut u, mut v) = (0.5 * (u0 + u1), 0.5 * (v0 + v1));
                    for _ in 0..40 {
                        let j = c.ders(u, v);
                        let det = d.dot(j.du.cross(j.dv));
                        let off = o - j.point;
                        u = (u + d.dot(off.cross(j.dv)) / det).clamp(u0, u1);
                        v = (v + d.dot(j.du.cross(off)) / det).clamp(v0, v1);
                    }
                    let j = c.ders(u, v);
                    let off = j.point - o;
                    let t = off.dot(d);
                    (off - d * t).norm() < 2e-15 + 1e-3 * eps && p - gap <= t && t <= q + gap && (d.dot(j.du.cross(j.dv)) > 0.0) == (x.incidence == Sign::Positive)
                };
                for x in &found { if !real(x) { println!("UNSEEN-BY-ORACLE {case}.{l} {name} eps {eps:e} {x:?}"); } }
            }
        }
    }
    for (k, (s, v)) in &spent { println!("TIME {k}: {s:.3} s, {v} visits"); }
    println!("WRONG {wrong}");
}
