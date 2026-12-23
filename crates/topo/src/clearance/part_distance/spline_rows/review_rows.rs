//! Review probes of the hull reading beside a spline face.
use super::super::super::{Cell, Hull, support_gap};
use super::super::super::review_switch as sw;
use super::*;
use geom_core::{Bounds as _, Real as _, Vec3 as V};
use test_utils::fuzz::Rng;

fn n_of(k: &str, d: usize) -> usize {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

fn vec(r: &mut Rng, s: f64) -> V<f64> {
    V::new(r.range(-s, s), r.range(-s, s), r.range(-s, s))
}

/// A clamped knot vector with interior runs of any multiplicity.
fn any_knots(r: &mut Rng) -> KnotVector {
    let d = 1 + r.below(3);
    let mut k = vec![0.0; d + 1];
    let mut at = 0.0;
    for _ in 0..r.below(4) {
        at += r.range(0.02, 0.24);
        let m = 1 + r.below(d);
        k.extend(vec![at; m]);
    }
    k.extend(vec![1.0; d + 1]);
    KnotVector::clamped(k, d).unwrap()
}

fn weights(r: &mut Rng, n: usize) -> Vec<f64> {
    let far = [1.0, 2.0, 1e3, 1e8][r.below(4)];
    (0..n).map(|_| r.log_uniform(1.0 / far, far.max(1.0 + 1e-9))).collect()
}

fn any_chart(r: &mut Rng) -> NurbsSurface<f64> {
    let (ku, kv) = (any_knots(r), any_knots(r));
    let (nu, nv) = (ku.control_count(), kv.control_count());
    let collapsed = r.below(4) == 0;
    let bump = r.log_uniform(1e-6, 1.0);
    let tip = p(0.0, 0.5, 0.1);
    let c = (0..nu * nv)
        .map(|k| {
            let (i, j) = (k / nv, k % nv);
            if collapsed && i == 0 {
                return tip;
            }
            p(i as f64 / nu as f64, j as f64 / nv as f64, 0.0) + vec(r, bump)
        })
        .collect();
    let w = weights(r, nu * nv);
    NurbsSurface::new(ku, kv, c, w).unwrap()
}

fn any_curve(r: &mut Rng) -> (&'static str, Curve3<f64>, (f64, f64)) {
    let (a, b) = (vec(r, 1.0), vec(r, 1.0));
    let o = Point3::origin() + vec(r, 1.0);
    let len = r.log_uniform(1e-6, 6.0);
    let from = r.range(-3.0, 3.0);
    let axis = a.cross(b);
    let size = |r: &mut Rng| geom_core::Size::fixture(r.log_uniform(1e-2, 1e2));
    match r.below(6) {
        0 => ("line", Curve3::line(o, geom_core::UnitVec3::chord(a).0), (from, from + len)),
        1 => ("circle", Curve3::circle(o, axis, size(r), a), (from, from + len)),
        2 => (
            "ellipse",
            Curve3::ellipse(o, axis.normalize(), size(r), size(r), a.normalize()).unwrap(),
            (from, from + len),
        ),
        3 => {
            let minor = r.range(0.05, 0.5);
            let ring = geom::RingTorus::fixture(1.0, minor, tol());
            let off = r.range(0.05, 0.9) * (1.0 - minor);
            (
                "spiric",
                Curve3::spiric(o, axis.normalize(), a.normalize(), ring, off, band()).unwrap(),
                (from, from + len),
            )
        }
        4 => {
            let n = 4 + r.below(5);
            let kn: Vec<f64> = (0..n).map(|i| i as f64 / n as f64).collect();
            let c = (0..n).map(|_| o + vec(r, 1.0)).collect();
            let per = geom::PeriodicNurbs3::new(kn, c, 1.0).unwrap();
            let l = r.log_uniform(1e-6, 1.0);
            let f = r.range(0.0, 1.0);
            ("periodic", Curve3::Periodic(Arc::new(per)), (f, f + l))
        }
        _ => {
            let k = any_knots(r);
            let n = k.control_count();
            let c = (0..n).map(|_| o + vec(r, 1.0)).collect();
            let w = weights(r, n);
            let l = r.log_uniform(1e-9, 1.0);
            let f = r.range(0.0, 1.0 - l);
            (
                "nurbs",
                Curve3::Nurbs(Arc::new(NurbsCurve3::new(k, c, w).unwrap())),
                (f, (f + l).min(1.0)),
            )
        }
    }
}

/// Every hull holds its content, and any direction's gap is a distance from
/// below, rigorously at `Interval`.
#[test]
fn review_every_hull_holds_and_any_direction_is_below() {
    let mut r = Rng::from_seed(n_of("RV_SEED", 7) as u64);
    let iv = |x: f64| Interval::from_bounds(x, x);
    let mut tally = std::collections::BTreeMap::<String, u32>::new();
    let mut worst: Vec<String> = Vec::new();
    for case in 0..n_of("RV_N", 3000) {
        let chart = any_chart(&mut r);
        let (kind, curve, t) = any_curve(&mut r);
        // Beside each other half the time.
        let span = |r: &mut Rng| {
            let l = r.log_uniform(1e-9, 1.0);
            match r.below(4) {
                0 => (0.0, l),
                1 => (1.0 - l, 1.0),
                _ => {
                    let f = r.range(0.0, 1.0 - l);
                    (f, f + l)
                }
            }
        };
        let (u, v) = (span(&mut r), span(&mut r));
        let within = |r: &mut Rng, (a, b): (f64, f64)| match r.below(5) {
            0 => a,
            1 => b,
            _ => r.range(a, b).clamp(a, b),
        };
        let (us, vs, ts) = (within(&mut r, u), within(&mut r, v), within(&mut r, t));
        let far = if r.below(4) == 0 { vec(&mut r, 1e4) } else { V::zero() };
        let to = curve.eval(ts) - chart.eval(us, vs);
        let apart = vec(&mut r, 1.0).normalize() * r.log_uniform(1e-10, 1.0);
        let chart = chart.map_points(|q| q + to + apart + far);
        let curve = match &curve {
            Curve3::Nurbs(n) => Curve3::Nurbs(Arc::new(n.map_points(|q| q + far))),
            c => c.clone(),
        };
        let chart = if matches!(curve, Curve3::Nurbs(_)) { chart } else { chart.map_points(|q| q - far) };
        let s = geom::Surface::Nurbs(Arc::new(chart)).fixture_at(geom_core::lift::Certified);
        let c: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(&curve);
        let piece = super::super::piece_of(&c, t, &s);
        let (hull, _) = &**piece.hull.as_ref().unwrap();
        let cell = Cell { u, v, enc: s.point_eval(us, vs), capped: false };
        let net = Hull::of(&s, cell);
        *tally.entry(format!("{kind} {}", match hull { Hull::Box(_) => "box", _ => "cover" })).or_default() += 1;
        *tally.entry(format!("cell {}", match net { Hull::Net(_) => "net", _ => "box" })).or_default() += 1;
        let cp: Vec<_> = (0..12).map(|_| within(&mut r, t)).chain([ts]).map(|t| c.eval(iv(t))).collect();
        let sp: Vec<_> = (0..24)
            .map(|_| (within(&mut r, u), within(&mut r, v)))
            .chain([(us, vs)])
            .map(|(u, v)| s.point_eval(u, v))
            .collect();
        let dot = |q: &Point3<Interval>, n: V<Interval>| q.x * n.x + q.y * n.y + q.z * n.z;
        let dist = |a: &Point3<Interval>, b: &Point3<Interval>| (*a - *b).norm().hi();
        let least = cp.iter().flat_map(|a| sp.iter().map(move |b| dist(a, b))).fold(f64::INFINITY, f64::min);
        if matches!(net, Hull::Net(_)) {
            for k in 0..10 {
                let mut n = vec(&mut r, 1.0);
                let scale = [1.0, 1.0, 1e-150, 1e150, 1e-160, 1e9, 1e-9][r.below(7)];
                n = n * scale;
                if k == 0 {
                    n = to + apart;
                }
                if let Some(g) = support_gap(hull, &net, n) {
                    if g.is_certified() && g.lo() > least {
                        worst.push(format!("case {case} {kind} gap {:e} > {least:e} along {n:?}", g.lo()));
                    }
                }
                let ni = n.map(Interval::from_f64);
                for (what, h, pts) in [("piece", hull, &cp), ("cell", &net, &sp)] {
                    let sup = h.support(ni);
                    if !(sup.lo().is_finite() && sup.hi().is_finite()) { continue; }
                    for q in pts {
                        let d = dot(q, ni);
                        if d.hi() < sup.lo() || d.lo() > sup.hi() {
                            worst.push(format!("case {case} {kind} {what} short: {d:?} of {sup:?} {n:?}"));
                        }
                    }
                }
            }
            for n in [V::zero(), V::new(f64::NAN, 1.0, 0.0), V::new(f64::INFINITY, 0.0, 0.0), V::new(5e-324, 0.0, 0.0), V::new(1e300, 1e300, 1.0)] {
                let g = support_gap(hull, &net, n);
                if let Some(g) = g {
                    if g.is_certified() && g.lo() > least { worst.push(format!("{n:?} {g:?} > {least:e}")); }
                }
                *tally.entry(format!("odd {:?} {}", n.x, g.is_some_and(|g| g.is_certified()))).or_default() += 1;
            }
            if let Some(g) = super::super::off_cell(&s, &piece, cell) {
                *tally.entry("off_cell read".into()).or_default() += 1;
                if g > 0.5 * least { *tally.entry("off_cell within half".into()).or_default() += 1; }
                if g > least {
                    worst.push(format!("case {case} {kind} off_cell {g:e} > {least:e}"));
                }
            }
        }
    }
    println!("{tally:#?}\n{} wrong", worst.len());
    for w in worst.iter().take(10) { println!("{w}"); }
    assert!(worst.is_empty());
}

fn cls(r: &Read) -> &'static str {
    match r {
        Read::Clear => "clear",
        Read::InBand(_) => "inband",
        Read::AtBand(_) => "atband",
        Read::Undecided(..) => "undecided",
    }
}

fn on_part(part: &Part, f: f64) -> Point3<f64> {
    match part {
        Part::Line(a, b) => *a + (*b - *a) * f,
        Part::Arc(c, ax, st, r, (a, b)) => {
            let t = a + (b - a) * f;
            let u = st.normalize();
            let v = ax.normalize().cross(u);
            *c + u * (r * t.cos()) + v * (r * t.sin())
        }
        Part::Curve([a, b, c]) => {
            let q = |x: Point3<f64>, y: Point3<f64>| x + (y - x) * f;
            let (m, n) = (q(*a, *b), q(*b, *c));
            q(m, n)
        }
    }
}

/// An upper bound of the distance: a coarse grid, then a shrinking pattern
/// search from the best few.
fn truth(chart: &NurbsSurface<f64>, part: &Part, rects: &[((f64, f64), (f64, f64))], seed: (f64, f64)) -> f64 {
    let mut best = f64::INFINITY;
    for &((u0, u1), (v0, v1)) in rects {
        let d = |x: [f64; 3]| (on_part(part, x[2]) - chart.eval(u0 + (u1 - u0) * x[0], v0 + (v1 - v0) * x[1])).norm();
        let n = 10;
        let g = |i: usize| i as f64 / n as f64;
        let mut starts: Vec<(f64, [f64; 3])> = Vec::new();
        for i in 0..=n { for j in 0..=n { for k in 0..=n {
            let x = [g(i), g(j), g(k)];
            starts.push((d(x), x));
        }}}
        starts.sort_by(|a, b| a.0.total_cmp(&b.0));
        starts.truncate(2);
        let x = [(seed.0 - u0) / (u1 - u0), (seed.1 - v0) / (v1 - v0), 0.0];
        if x.iter().all(|x| (0.0..=1.0).contains(x)) { starts.push((d(x), x)); }
        for &(mut f, mut x) in &starts {
            let mut step = 0.06;
            let mut rounds = 0;
            while step > 1e-12 && rounds < 400 {
                rounds += 1;
                let mut moved = false;
                for a in 0..27 {
                    let y = [0, 1, 2].map(|i| (x[i] + step * (f64::from((a / 3_i32.pow(i as u32)) % 3) - 1.0)).clamp(0.0, 1.0));
                    let e = d(y);
                    if e < f { (f, x, moved) = (e, y, true); }
                }
                if !moved { step *= 0.5; }
            }
            best = best.min(f);
        }
    }
    best
}

/// Whole readings with the hull reading on and off, against sampled truth.
#[test]
fn review_whole_readings_on_and_off() {
    let mut r = Rng::from_seed(n_of("RV_SEED", 7) as u64);
    let k = band().escalate();
    let (mut table, mut lost, mut wrong) = (std::collections::BTreeMap::<String, u32>::new(), Vec::new(), Vec::new());
    let (mut dearer, mut sums) = (Vec::new(), [(0u64, 0.0f64); 2]);
    for case in 0..n_of("RV_N", 150) {
        let n = 2 + r.below(4);
        let bump = r.log_uniform(1e-4, 0.6);
        let slim = r.log_uniform(0.02, 1.0);
        let rows = [0.0, slim].map(|y| {
            (0..n).map(|i| p(i as f64 / (n - 1) as f64, y, 0.0) + vec(&mut r, bump * slim.max(0.1))).collect::<Vec<_>>()
        });
        let w: Vec<f64> = (0..n).map(|_| r.log_uniform(0.2, 5.0)).collect();
        let zig = r.below(3) == 0;
        let chart = if zig {
            let m = 3 + r.below(3);
            let wide = r.log_uniform(1e-3, 0.5);
            let pts: Vec<(f64, f64)> = (0..m).map(|i| (if i % 2 == 0 { 0.0 } else { slim } + r.range(-0.2, 0.2) * slim, wide * i as f64)).collect();
            ruled(&pts)
        } else { between(rows, &w) };
        let spans = if zig { chart.control().len() / 2 - 1 } else { 1 };
        let ell = !zig && r.below(3) == 0;
        let zround: Vec<(f64, f64)> = (0..=spans).map(|i| (0.95, i as f64 / spans as f64)).chain((0..=spans).rev().map(|i| (0.0, i as f64 / spans as f64))).collect();
        let zcut = |c: &NurbsSurface<f64>| sheet(c, &zround);
        let round = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.5, 0.5), (0.5, 1.0), (0.0, 1.0)];
        let cut = |c: &NurbsSurface<f64>| inside(c, &round);
        let full = |c: &NurbsSurface<f64>| whole(c);
        let rects: &[((f64, f64), (f64, f64))] = if ell {
            &[((0.0, 1.0), (0.0, 0.5)), ((0.0, 0.5), (0.0, 1.0))]
        } else if zig { &[((0.0, 0.95), (0.0, 1.0))] } else { &[((0.0, 1.0), (0.0, 1.0))] };
        // A place, on or past the trim, and a direction leaving it.
        let (u, v) = match r.below(4) {
            0 => (r.range(0.05, 0.95), 0.0),
            1 => (0.0, 0.0),
            2 => (r.range(0.51, 0.95), r.range(0.51, 0.95)),
            _ => (r.range(0.05, 0.95), r.range(0.05, 0.45)),
        };
        let at = chart.eval(u, v);
        let h = 1e-5;
        let (ua, va) = (u.min(1.0 - h), v.min(1.0 - h));
        let (su, sv) = (chart.eval(ua + h, va) - chart.eval(ua, va), chart.eval(ua, va + h) - chart.eval(ua, va));
        let nrm = su.cross(sv).normalize();
        let ang = r.range(-3.2, 3.2);
        let e1 = su.normalize();
        let tan = e1 * ang.cos() + nrm.cross(e1) * ang.sin();
        let gap = k * match r.below(4) { 0 => r.range(0.8, 1.2), 1 => r.range(1.05, 3.0), 2 => r.log_uniform(1.0, 1e3), _ => r.log_uniform(1.0, 1e7) };
        let side = if r.below(2) == 0 { 1.0 } else { -1.0 };
        let near = n_of("RV_NEAR", 0) == 1;
        let gap = if near { k * r.range(1.05, 1.5) } else { gap };
        let slope = [0.0, 0.0, r.log_uniform(1e-6, 1.0)][r.below(3)];
        let dir = (tan + nrm * (side * slope)).normalize();
        let len = r.log_uniform(1e-3, 2.0);
        let start = at + nrm * (side * gap);
        let part = match r.below(3) {
            0 => Part::Line(start, start + dir * len),
            1 => {
                let rad = r.log_uniform(0.05, 5.0);
                let to_c = nrm.cross(dir).normalize() * [1.0, -1.0][r.below(2)];
                let to_c = if r.below(2) == 0 { to_c } else { nrm * side };
                let ax = to_c.cross(-dir);
                let _ = ax;
                // At angle 0 the arc is at `start`, moving along `dir`.
                let u0 = -to_c;
                let axis = u0.cross(dir);
                Part::Arc(start + to_c * rad, axis, u0, rad, (0.0, (len / rad).min(5.0)))
            }
            _ => Part::Curve([start, start + dir * (len * 0.5), start + dir * len + vec(&mut r, 0.2 * len)]),
        };
        let id = RigidMotion::identity();
        let mut got = Vec::new();
        let modes = std::env::var("RV_MODES").unwrap_or_else(|_| "0,100".into());
        let modes: Vec<i32> = modes.split(',').map(|m| m.parse().unwrap()).collect();
        if n_of("RV_ONLY", case) != case { continue; }
        for (i, m) in modes.iter().copied().enumerate() {
            sw::set(m);
            sw::CUTS.with(|c| c.set((0, 0)));
            let t = std::time::Instant::now();
            let face: Face<'_> = if ell { (&chart, &cut) } else if zig { (&chart, &zcut) } else { (&chart, &full) };
            let g = read(face, &part, &id);
            let s = t.elapsed().as_secs_f64();
            let c = sw::CUTS.with(|c| c.get());
            if i < 2 { sums[i].0 += u64::from(c.0); sums[i].1 += s; }
            if modes.len() > 2 { println!("MODE {m}: {} {c:?} {s:.3}s", cls(&g)); }
            got.push((g, c, s));
        }
        sw::set(0);
        if n_of("RV_ONLY", usize::MAX) == case {
            println!("control {:?} weights {:?} trim {}", chart.control(), chart.weights(), if ell { "ell" } else { "whole" });
            println!("u {u} v {v} gap {:.4} bands side {side} dir {dir:?} nrm {nrm:?} slope {slope:e}", gap / k);
            if let Part::Arc(c, a, st, rad, sp) = &part { println!("arc {c:?} {a:?} {st:?} {rad} {sp:?}"); }
        }
        let what = match part { Part::Line(..) => "line", Part::Arc(..) => "arc", Part::Curve(..) => "curve" };
        let (a, b) = (cls(&got[0].0), cls(&got[1].0));
        *table.entry(format!("on {a:9} off {b}")).or_default() += 1;
        let tr = truth(&chart, &part, rects, (u, v));
        if a == "clear" && tr < k * (1.0 - 1e-6) || a == "inband" && tr > k * (1.0 + 1e-6) && false {
            wrong.push(format!("case {case} {what} {a} at {tr:e}"));
        }
        let dec = |x: &str| x == "clear" || x == "inband";
        if dec(b) && !dec(a) || dec(a) && dec(b) && a != b {
            lost.push(format!("case {case} {what} n{n} ell {ell} on {:?} off {:?} truth {:.3} bands len {len:.3} gap {:.2e}", got[0], got[1], tr / k, gap / k));
        }
        if got[0].1.0 > got[1].1.0 + 8 {
            dearer.push((got[0].1.0 as f64 / f64::from(got[1].1.0.max(1)), format!("case {case} {what} n{n} ell {ell} zig {zig} len {len:.3} gap {:.2e} bands bump {bump:.1e}: on {a} {:?} {:.3}s off {b} {:?} {:.3}s", gap / k, got[0].1, got[0].2, got[1].1, got[1].2)));
        }
        if n_of("RV_V", 0) == 1 { println!("{case} {what} {:?} {:?} truth {:.3}", got[0], got[1], tr / k); }
    }
    println!("{table:#?}\ncuts, seconds on {:?} off {:?}", sums[0], sums[1]);
    println!("WRONG {}", wrong.len());
    for w in &wrong { println!("{w}"); }
    println!("LOST {}", lost.len());
    for w in lost.iter().take(15) { println!("{w}"); }
    dearer.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("DEARER {}", dearer.len());
    for (_, w) in dearer.iter().take(12) { println!("{w}"); }
    assert!(wrong.is_empty());
}

/// The stall table's spline row (`STALL_CUTS`), measured with the hull reading on and off.
#[test]
fn review_the_stall_tables_spline_row() {
    let k = band().escalate();
    for size in [1.0e6, 3.0e6, 1.0e7, 1.0e8] {
        for bands in [-7.0, 1.5, 3.0, 7.0] {
            for m in [0, 100] {
                sw::set(m);
                sw::CUTS.with(|c| c.set((0, 0)));
                let t = std::time::Instant::now();
                let got = super::super::rows::beside_a_quarter_wall(size * tol().eps(), true, bands * k, true);
                println!("size {size:e} eps, {bands} bands, switch {m}: {} (cuts, longest idle) {:?} {:?}", cls(&got), sw::CUTS.with(|c| c.get()), t.elapsed());
            }
        }
    }
    sw::set(0);
}

/// An arc or line a little past the band off a flat or gently bent square.
#[test]
fn review_a_near_part_off_a_gentle_patch() {
    let k = band().escalate();
    let modes = std::env::var("RV_MODES").unwrap_or_else(|_| "0,100".into());
    let id = RigidMotion::identity();
    for bow in [0.0, 1e-4, 1e-2] {
        let row = |y: f64| vec![p(0.0, y, 0.0), p(0.5, y, 2.0 * bow), p(1.0, y, 0.0)];
        let chart = between([row(0.0), row(1.0)], &[1.0; 3]);
        for bands in [1.02, 1.05, 1.1, 1.3, 2.0, 5.0] {
            let h = bands * k;
            // Over the middle, whose height is `bow`.
            let parts = [
                ("arc in the plane over it", Part::Arc(p(0.5, 0.5, bow + h), V::unit_z(), V::unit_x(), 0.3, (0.0, 3.0))),
                ("arc touching down", Part::Arc(p(0.5, 0.5, bow + h + 0.5), V::unit_y(), V::unit_z() * -1.0, 0.5, (-1.0, 1.0))),
                ("arc touching down from its start", Part::Arc(p(0.5, 0.5, bow + h + 0.5), V::unit_y(), V::unit_z() * -1.0, 0.5, (0.0, 1.0))),
                ("line along the ruling", Part::Line(p(0.5, 0.1, bow + h), p(0.5, 0.9, bow + h))),
                ("line rising along the ruling", Part::Line(p(0.5, 0.1, bow + h), p(0.5, 0.9, bow + h + 0.2))),
            ];
            for (what, part) in &parts {
                let mut line = format!("bow {bow:e} {bands} bands, {what}:");
                for m in modes.split(',').map(|m| m.parse().unwrap()) {
                    sw::set(m);
                    sw::CUTS.with(|c| c.set((0, 0)));
                    let t = std::time::Instant::now();
                    let g = read((&chart, &whole), part, &id);
                    line += &format!(" [{m}] {} {:?} {:.2}s", cls(&g), sw::CUTS.with(|c| c.get()), t.elapsed().as_secs_f64());
                }
                println!("{line}");
            }
        }
    }
    sw::set(0);
}

/// A quarter arc in the tangent plane of a twisted patch, over its middle, on
/// the side it falls away on: least distance `h`, at the arc's start.
#[test]
fn review_an_arc_in_the_tangent_plane_of_a_twisted_patch() {
    let k = band().escalate();
    let id = RigidMotion::identity();
    let modes = std::env::var("RV_MODES").unwrap_or_else(|_| "0,100,10".into());
    for c in [1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1, 1.0] {
        // z = c (x − 1/2)(y − 1/2)
        let z = |x: f64, y: f64| c * (x - 0.5) * (y - 0.5);
        let chart = between([[0.0, 1.0].map(|x| p(x, 0.0, z(x, 0.0))).to_vec(), [0.0, 1.0].map(|x| p(x, 1.0, z(x, 1.0))).to_vec()], &[1.0; 2]);
        for bands in [1.06, 1.1, 1.5, 3.0, 10.0, 100.0, 1000.0] {
            for rad in [0.4, 0.05] {
                let h = bands * k;
                // From the middle along +x, bending to −y.
                let part = Part::Arc(p(0.5, 0.5 - rad, h), -V::unit_z(), V::unit_y(), rad, (0.0, 1.5));
                let mut line = format!("c {c:e} {bands} bands r {rad}: truth {:.3}", truth(&chart, &part, &[((0.0, 1.0), (0.0, 1.0))], (0.5, 0.5)) / k);
                for m in modes.split(',').map(|m| m.parse().unwrap()) {
                    sw::set(m);
                    sw::CUTS.with(|c| c.set((0, 0)));
                    let t = std::time::Instant::now();
                    let g = read((&chart, &whole), &part, &id);
                    line += &format!(" | [{m}] {} {:?} {:.2}s", cls(&g), sw::CUTS.with(|c| c.get()), t.elapsed().as_secs_f64());
                }
                println!("{line}");
            }
        }
    }
    sw::set(0);
}

/// Rest-shaped arcs: begun 1.1 bands from a corner of a twisted or bowed
/// square, leaving over the face or past it, in a plane tilted by a slope.
/// Read with the hull reading (0), as PR 10051 alone (100), with boxes alone
/// as main reads (101), and with the hull but no bend cut (10).
#[test]
fn review_rest_shaped_arcs_from_a_corner() {
    let k = band().escalate();
    let id = RigidMotion::identity();
    let modes = [0, 100, 101, 10];
    let (mut wrong, mut lost) = (0, 0);
    for c in [1e-6, 1e-5, 1e-4, 1e-2, 0.3] {
        for bowed in [false, true] {
            let z = |x: f64, y: f64| if bowed { 0.0 } else { c * x * y };
            let row = |y: f64| vec![p(0.0, y, z(0.0, y)), p(0.5, y, z(0.5, y) - if bowed { 2.0 * c } else { 0.0 }), p(1.0, y, z(1.0, y))];
            let chart = between([row(0.0), row(1.0)], &[1.0; 3]);
            for slope in [0.0, 1e-3, 0.1, 1.0] {
                // The heading at the corner, and which way the arc turns.
                for (head, turn) in [(0.6_f64, 1.0), (0.1, -1.0), (-0.3, -1.0), (2.2, 1.0), (3.9, 1.0)] {
                    let d = V::new(head.cos(), head.sin(), slope).normalize();
                    let flat = V::new(-head.sin(), head.cos(), 0.0) * turn;
                    let over = (0.0..1.5).contains(&head);
                    let from = Point3::origin() + if over { V::unit_z() * (1.1 * k) } else { d * (1.1 * k * 1.5) };
                    let part = Part::Arc(from + flat * 0.4, (-flat).cross(d), -flat, 0.4, (0.0, 1.2));
                    let tr = truth(&chart, &part, &[((0.0, 1.0), (0.0, 1.0))], (0.0, 0.0)) / k;
                    let mut line = format!("{} {c:e} slope {slope} head {head} turn {turn}: truth {tr:.3}", if bowed { "bow" } else { "twist" });
                    let mut classes = Vec::new();
                    for m in modes {
                        sw::set(m);
                        sw::CUTS.with(|c| c.set((0, 0)));
                        let g = read((&chart, &whole), &part, &id);
                        classes.push(cls(&g));
                        if cls(&g) == "clear" && tr < 0.999_999 { wrong += 1; }
                        line += &format!(" | [{m}] {} {:?}", cls(&g), sw::CUTS.with(|c| c.get()));
                    }
                    let dec = |x: &str| x == "clear" || x == "inband";
                    if !dec(classes[0]) && (dec(classes[1]) || dec(classes[2])) { lost += 1; line += "  <== LOST"; }
                    println!("{line}");
                }
            }
        }
    }
    sw::set(0);
    println!("wrong {wrong} lost {lost}");
    // The twisted row again, as main reads it.
    for (c, bands, rad) in [(1e-6, 1.1, 0.4), (1e-6, 3.0, 0.4), (1e-6, 10.0, 0.4), (1e-6, 3.0, 0.05), (1e-5, 100.0, 0.4)] {
        let z = |x: f64, y: f64| c * (x - 0.5) * (y - 0.5);
        let chart = between([0.0, 1.0].map(|y| [0.0, 1.0].map(|x| p(x, y, z(x, y))).to_vec()), &[1.0; 2]);
        let part = Part::Arc(p(0.5, 0.5 - rad, bands * k), -V::unit_z(), V::unit_y(), rad, (0.0, 1.5));
        for (pose, m) in &poses() {
            let mut line = format!("tangent twist {c:e} {bands} bands r {rad} {pose}:");
            for s in modes {
                sw::set(s);
                sw::CUTS.with(|c| c.set((0, 0)));
                let g = read((&chart, &whole), &part, m);
                line += &format!(" | [{s}] {} {:?}", cls(&g), sw::CUTS.with(|c| c.get()));
            }
            println!("{line}");
        }
    }
    sw::set(0);
}
