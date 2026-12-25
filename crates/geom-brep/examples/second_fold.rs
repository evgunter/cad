//! Review probe (never merged): a crossing on a short fast leg between two
//! creases, which every stop beside it polishes away from, into the ring of a
//! meeting already found. `second_fold [z]`.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code)]
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_brep::curve_pair::{Span, meet};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

/// The polyline through `pts`, each `(t, x, y)`.
fn poly(pts: &[(f64, f64, f64)]) -> Curve3<f64> {
    let mut k = vec![pts[0].0];
    k.extend(pts.iter().map(|p| p.0));
    k.push(pts[pts.len() - 1].0);
    let net = pts.iter().map(|p| Point3::new(p.1, p.2, 0.0)).collect();
    let net = NurbsCurve3::new(KnotVector::clamped(k, 1).unwrap(), net, vec![1.0; pts.len()]);
    Curve3::Nurbs(Arc::new(net.unwrap()))
}

/// The polyline at `t`.
fn at_poly(pts: &[(f64, f64, f64)], t: f64) -> Point3<f64> {
    let k = pts.windows(2).position(|w| t <= w[1].0).unwrap_or(pts.len() - 2);
    let (p, q) = (pts[k], pts[k + 1]);
    let u = (t - p.0) / (q.0 - p.0);
    Point3::new(p.1 + (q.1 - p.1) * u, p.2 + (q.2 - p.2) * u, 0.0)
}
/// The polyline with each crease rounded over `d` of its parameter either
/// side: the quadratic whose controls are its points at the knots' averages,
/// which is the polyline itself along every leg.
fn rounded(pts: &[(f64, f64, f64)], d: f64) -> Curve3<f64> {
    let (t0, t1) = (pts[0].0, pts[pts.len() - 1].0);
    let mut k = vec![t0; 3];
    for p in &pts[1..pts.len() - 1] {
        k.extend([p.0 - d, p.0, p.0 + d]);
    }
    k.extend([t1; 3]);
    let net: Vec<_> = (0..k.len() - 3).map(|i| at_poly(pts, 0.5 * (k[i + 1] + k[i + 2]))).collect();
    let w = vec![1.0; net.len()];
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(k, 2).unwrap(), net, w).unwrap()))
}

#[derive(Clone, Debug)]
struct Fold {
    /// Each crease rounded over this many of the stop's half pieces, by a
    /// quadratic with simple knots (`C¹`); a polyline at zero.
    round: f64,
    /// The fast leg's half length and the stop's reach there, over `e`.
    half: f64,
    reach: f64,
    level: i32,
    /// How far the fast leg's middle stands from a dyadic place, in pieces.
    shift: f64,
    /// The top of the fold and the fast leg's `x`, over `e`.
    top: (f64, f64),
    x: f64,
    /// The slope and the speed of the leg after it, and the speed before it.
    slope: f64,
    after: f64,
    before: f64,
    /// What follows: a second meeting far off, at this slope (none at zero).
    back: f64,
    from: f64,
}

/// The polyline and its two (or three) crossings' `x`.
fn fold(f: &Fold, e: f64) -> (Curve3<f64>, Vec<f64>) {
    let h = 0.5f64.powi(f.level);
    let fast = f.reach * e / h;
    let c = 0.375 + f.shift * h;
    let dt = f.half * e / fast;
    let (tx, ty) = (f.top.0 * e, f.top.1 * e);
    let (px, py) = (f.x * e, f.half * e);
    let leg = (px - tx).hypot(py - ty);
    let run = f.after * (0.525 - dt) / (1.0 + f.slope * f.slope).sqrt();
    let mut pts = vec![
        (0.0, 0.0, 0.0),
        (c - dt - leg / f.before, tx, ty),
        (c - dt, px, py),
        (c + dt, px, -py),
        (0.9, px + run, -py - f.slope * run),
    ];
    let mut at = vec![0.0, px];
    if f.back != 0.0 {
        // Comes to the line again and ends on it, at a slight angle.
        let end = pts[4];
        pts.push((1.0, end.1 + -end.2 / f.back, 0.0));
        at.push(end.1 + -end.2 / f.back);
    }
    if f.round > 0.0 {
        return (rounded(&pts, f.round * h), at);
    }
    (poly(&pts), at)
}

fn say(f: &Fold, z: f64) -> Vec<(String, usize)> {
    let e = 10.0 * z;
    let band = Band::new(z, e).unwrap();
    let (b, at) = fold(f, e);
    let a = Curve3::line(
        Point3::new(f.from, 0.0, 0.0),
        UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
    );
    let long = at[at.len() - 1].max(1e-3) * 1.3 - f.from;
    let over = if f.back != 0.0 { (0.0, 1.0) } else { (0.0, 0.875) };
    let (sa, sb) = (Span::new(&a, (0.0, long)), Span::new(&b, over));
    [(&sa, &sb), (&sb, &sa)]
        .map(|(p, q)| match meet(p, q, band) {
            Ok(m) => {
                let xs: Vec<_> = m.points.iter().map(|m| m.point.x).collect();
                let lost = at.iter().filter(|&&x| !xs.iter().any(|&y| (x - y).abs() <= 1.01 * e)).count();
                (format!("OK at {xs:?} of {at:?}"), if lost > 0 { 2 } else { 1 })
            }
            Err(r) => (format!("{:?}", r.fault).chars().take(70).collect(), 0),
        })
        .to_vec()
}

fn drawn(n: u64) -> Fold {
        let mut r = Rng::from_seed((n + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        Fold {
            round: 0.0,
            half: r.range(0.3, 0.99),
            reach: r.range(0.55, 0.999),
            level: 14 + r.below(12) as i32,
            shift: r.range(-2.0, 2.0),
            top: (r.range(0.5, 6.0), r.range(2.0, 8.0)),
            x: r.range(1.0, 15.0),
            slope: r.log_uniform(0.05, 5.0),
            after: r.log_uniform(1e-3, 0.1),
            before: r.log_uniform(1e-3, 0.1),
            back: 0.0,
            from: if r.below(2) == 0 { 0.0 } else { -r.log_uniform(1e-6, 1e-2) },
        }
}

fn main() {
    let z: f64 = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(1e-9);
    let own = |back, from| Fold {
        round: 0.0,
        half: 0.9,
        reach: 0.97,
        level: 21,
        shift: 0.0,
        top: (3.0, 4.0),
        x: 7.0,
        slope: 0.5,
        after: 0.01,
        before: 0.01,
        back,
        from,
    };
    for (what, back, from) in [
        ("a corner", 0.0, 0.0),
        ("inside the line", 0.0, -0.003),
        ("a corner, and back at 0.3", 0.3, 0.0),
        ("a corner, and back at 1e-3", 1e-3, 0.0),
        ("a corner, and back at 1e-4", 1e-4, 0.0),
    ] {
        for (s, _) in say(&own(back, from), z) {
            println!("{what}: {s}");
        }
    }
    if let Some(n) = std::env::args().nth(4).and_then(|v| v.parse::<u64>().ok()) {
        let f = drawn(n);
        for back in [0.0, 1e-2] {
            let f = Fold { back, ..f.clone() };
            let e = 10.0 * z;
            let (b, at) = fold(&f, e);
            println!("{f:?}\nroots x {at:?}\n{b:?}");
            let (mut last, mut top) = (0.0f64, 0.0f64);
            for k in 0..=4_000_000 {
                let t = 0.374 + 0.002 * k as f64 / 4e6;
                let p = b.eval(t);
                if p.y.signum() != last && last != 0.0 {
                    println!("  changes side at t {t:.10}, x {:e}, after standing {:.2} e off", p.x, top / e);
                    top = 0.0;
                }
                top = top.max(p.y.abs());
                last = p.y.signum();
            }
            for (s, _) in say(&f, z) {
                println!("  meet: {s}");
            }
        }
        return;
    }
    let mut tally = std::collections::BTreeMap::<String, [usize; 3]>::new();
    let from: u64 = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(0);
    let to: u64 = std::env::args().nth(3).and_then(|v| v.parse().ok()).unwrap_or(4000);
    for n in from..to {
        let f = drawn(n);
        let mut poses = vec![("alone", f.clone())];
        // `P2_ONLY` names the folds to read with their far legs, so that two
        // trees read the same ones.
        let only = std::env::var("P2_ONLY").ok();
        let named = only.as_ref().map(|v| v.split(',').any(|k| k == n.to_string()));
        if named.unwrap_or_else(|| say(&f, z).iter().any(|s| s.1 == 2)) {
            // The same fold, and the line met again far off at a slight angle.
            for back in [3.0, 1.0, 0.3, 0.1, 3e-2, 1e-2, 3e-3, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5] {
                poses.push(("and back", Fold { back, ..f.clone() }));
            }
            for back in [0.0, 0.3, 1e-2, 1e-3] {
                for round in [0.02, 0.2] {
                    poses.push(("rounded", Fold { back, round, ..f.clone() }));
                }
            }
        }
        for (what, f) in poses {
            for (k, (s, c)) in say(&f, z).into_iter().enumerate() {
                tally.entry(what.into()).or_default()[c] += 1;
                println!("DRAW {n} {k} {:e}r{} {} {s} {f:?}", f.back, f.round, ["refuses", "right", "LOST"][c]);
            }
        }
    }
    println!("{tally:?} (refuses, right, loses)");
}
