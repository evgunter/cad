//! Review probe on tori and spindle sheets.
use super::*;
use crate::region::clear_probe::{Tally, bare, compare, offset};
use test_utils::fuzz::{Rng, scaled, start};

fn within(x: f64, (lo, hi): (f64, f64), clear: f64) -> Option<bool> {
    if (x - lo).abs() < clear || (x - hi).abs() < clear { None } else { Some(x > lo && x < hi) }
}
fn wrap(x: f64, (lo, hi): (f64, f64)) -> f64 { let m = 0.5 * (lo + hi); m + (x - m + PI).rem_euclid(TAU) - PI }

type Win = ((f64, f64), (f64, f64), bool);

fn cell(s: &Sheet, (us, vs, spline): Win, hole: bool, k: u64) -> Vec<Edge<f64>> {
    // Bottom, the side it runs up, top, the side it runs down.
    let e = vec![
        s.parallel(vs.0, us, !hole, k),
        s.meridian(us.1, vs, !hole, k + 1),
        s.parallel(vs.1, us, hole, k + 2),
        s.meridian(us.0, vs, hole, k + 3),
    ];
    if spline { e.iter().map(crate::region::fixture_spline_of_arc).collect() } else { e }
}

fn run(big: impl Fn(&mut Rng) -> f64, spline: bool, interval: bool, what: &str, n: usize) {
    let mut rng = start(what);
    let mut t = Tally::default();
    let b = Band::new(1e-9, 1e-8).unwrap();
    for _ in 0..scaled(n) {
        let big = big(&mut rng);
        let ring = big > 1.0;
        let s = if rng.below(2) == 0 { Sheet::plain(big) } else { Sheet::tilted(big) };
        let top = if ring { PI } else { s.apex().v * 0.98 };
        let gap = |rng: &mut Rng| if rng.below(2) == 0 { rng.log_uniform(5e-7, 1e-3) } else { rng.range(0.02, 0.1) };
        let (v0, v1) = (rng.range(-top, -0.2 * top), rng.range(0.2 * top, top));
        let u0 = rng.range(-3.0, 3.0);
        let width = rng.range(0.8, 5.8);
        let m = 1 + rng.below(3);
        let sp = |rng: &mut Rng| spline && rng.below(2) == 0;
        let outer: Win = ((u0, u0 + width), (v0, v1), sp(&mut rng));
        let mut holes: Vec<Win> = Vec::new();
        let step = width / m as f64;
        for i in 0..m {
            let us = (u0 + step * i as f64 + gap(&mut rng), u0 + step * (i + 1) as f64 - gap(&mut rng));
            let (lo, hi) = (v0 + gap(&mut rng), v1 - gap(&mut rng));
            let cut = v0 + (v1 - v0) * rng.range(0.3, 0.7);
            if rng.below(2) == 0 { holes.push((us, (lo, hi), sp(&mut rng))); } else {
                let g = gap(&mut rng);
                holes.push((us, (lo, cut - g), sp(&mut rng)));
                holes.push((us, (cut + g, hi), sp(&mut rng)));
            }
        }
        // Half the time no outer loop: the whole torus less its holes.
        let whole = ring && rng.below(2) == 0;
        let mut edges = if whole { vec![] } else { cell(&s, outer, false, 1) };
        for (i, h) in holes.iter().enumerate() {
            let mut c = cell(&s, *h, true, 10 * (i as u64 + 1));
            for e in &mut c { e.cycle = i + 1; }
            edges.extend(c);
        }
        if edges.iter().any(|e| e.turn.is_none() && matches!(e.carrier, geom::Curve3::Circle(_))) { continue; }
        let build = |edges: Vec<Edge<f64>>| if ring {
            let torus = geom::Surface::Torus { frame: s.frame, ring: geom::RingTorus::fixture(big, 1.0, geom_core::Tol::witness()) };
            TorusFaceRegion::on(Charted::record(Default::default(), &torus), geom_brep::FaceSense::ALONG, edges)
        } else { s.region(edges) };
        let has = |(us, vs, _): Win, u: f64, v: f64, clear: f64| {
            let r = (big + v.cos()).abs().max(1e-3);
            match (within(wrap(u, us), us, clear / r), within(wrap(v, vs), vs, clear)) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            }
        };
        let truth = |u, v, c| {
            let mut got = if whole { Some(true) } else { has(outer, u, v, c) };
            for h in &holes {
                got = match (got, has(*h, u, v, c)) { (Some(false), _) | (_, Some(true)) => Some(false), (Some(true), Some(false)) => Some(true), _ => None };
            }
            got
        };
        let all: Vec<Win> = core::iter::once(outer).chain(holes.iter().copied()).collect();
        let mut at = Vec::new();
        for _ in 0..20 {
            let w = all[rng.below(all.len())];
            let (eu, ev) = ([w.0.0, w.0.1][rng.below(2)], [w.1.0, w.1.1][rng.below(2)]);
            let (u, v) = (rng.range(w.0.0, w.0.1), rng.range(w.1.0, w.1.1));
            let (ou, ov) = (offset(&mut rng), offset(&mut rng));
            let (u, v) = match rng.below(6) {
                0 => (rng.range(-PI, PI), rng.range(-top, top)),
                1 => (eu + ou, v), 2 => (u, ev + ov), 3 => (eu + ou, ev + ov), 4 => (eu, ev + ov), _ => (eu + ou, ev),
            };
            at.push((u, if ring { v } else { v.clamp(-top, top) }));
        }
        let (head, base) = (build(edges.clone()), build(bare(&edges)));
        if interval {
            use geom_core::{Interval, Real as _};
            let w = match rng.below(3) { 0 => 0.0, 1 => rng.log_uniform(1e-12, 1e-9), _ => rng.log_uniform(1e-9, 1e-3) };
            let bx = Interval::from_bounds(-w, w);
            let (on, lift) = crate::stand_rows::enclosed(&head.charted, &edges);
            let (h, bs) = (TorusFaceRegion::on(on.clone(), head.sense, lift.clone()), TorusFaceRegion::on(on.clone(), head.sense, bare(&lift)));
            let pts: Vec<_> = at[..8].iter().map(|&(u, v)| (on.surface().eval(Interval::from_f64(u) + bx, Interval::from_f64(v) + bx), truth(u, v, 4e-8 + 4.0 * w))).collect();
            compare(&format!("{big} box {w:e}"), &mut t, (&h, &bs), |r, p, placed, b| r.contains_beside(p, placed, b), &pts, b);
        } else {
            let pts: Vec<_> = at.iter().map(|&(u, v)| (s.at(u, v), truth(u, v, 4e-8))).collect();
            compare(&format!("{big}"), &mut t, (&head, &base), |r, p, placed, b| r.contains_beside(p, placed, b), &pts, b);
        }
    }
    t.print(what);
}

#[test] fn probe_torus() { run(|r| r.log_uniform(1.05, 20.0), false, false, "torus", 200); }
#[test] fn probe_torus_splines() { run(|r| r.log_uniform(1.05, 5.0), true, false, "torus, splines", 60); }
#[test] fn probe_spindle() { run(|r| r.range(-0.8, 0.8), false, false, "spindle", 200); }
#[test] fn probe_interval_torus() { run(|r| r.log_uniform(1.05, 5.0), false, true, "Interval torus", 30); }
#[test] fn probe_interval_spindle() { run(|r| r.range(-0.8, 0.8), false, true, "Interval spindle", 30); }
