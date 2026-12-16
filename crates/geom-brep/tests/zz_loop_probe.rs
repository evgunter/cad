//! WIP PROBE ONLY: loop-stops review measurements (MAJOR 1, MAJOR 2).
#![allow(clippy::all, clippy::pedantic, missing_docs, unused)]

use geom::probe_trace::{self as tr, Run, floats};
use geom::{NurbsCurve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

fn curve(control: &[(f64, f64)], w: &[f64]) -> NurbsCurve3<f64> {
    let p = control.len() - 1;
    let mut k = vec![-2.0; p + 1];
    k.extend(vec![2.0; p + 1]);
    NurbsCurve3::new(
        KnotVector::clamped(k, p).unwrap(),
        control.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        w.to_vec(),
    )
    .unwrap()
}
fn curves() -> Vec<(&'static str, NurbsCurve3<f64>)> {
    vec![
        ("cubic", curve(&[(-2.0, 0.0), (-0.7, 3.0), (0.6, -3.0), (2.0, 0.5)], &[1.0; 4])),
        ("parabola", curve(&[(-2.0, 2.0), (0.0, -2.0), (2.0, 2.0)], &[1.0; 3])),
        ("quartic", curve(&[(-2.0, -1.0), (-1.1, 2.5), (0.2, -2.7), (1.3, 2.2), (2.0, -0.4)], &[1.0; 5])),
        ("rational", curve(&[(-2.0, 0.0), (0.0, 2.0), (2.0, 0.0)], &[1.0, 0.35, 1.0])),
    ]
}

fn bump() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let mut c = Vec::new();
    for iu in 0..4 {
        for iv in 0..4 {
            let (x, y) = (iu as f64 / 3.0, iv as f64 / 3.0);
            c.push(Point3::new(x, y, 0.9 * (x * (1.0 - x)) * (y * (1.0 - y)) * 4.0));
        }
    }
    NurbsSurface::new(k(), k(), c, vec![1.0; 16]).unwrap()
}

/// R_k: the shortest step (floats) has not fallen for k iterations. Returns the
/// iteration index at which it would fire, before the run's own exit.
fn rule(run: &Run, k: usize) -> Option<usize> {
    let st: Vec<u64> = run
        .its
        .iter()
        .map(|i| floats(i.u, i.un).max(if run.surface { floats(i.v, i.vn) } else { 0 }))
        .collect();
    let mut best = u64::MAX;
    let mut since = 0usize;
    for (n, &s) in st.iter().enumerate() {
        if s < best {
            best = s;
            since = 0;
        } else {
            since += 1;
            if since >= k {
                return Some(n);
            }
        }
    }
    None
}
fn shortest_at(run: &Run, upto: usize) -> &tr::It {
    run.its[..=upto]
        .iter()
        .min_by_key(|i| floats(i.u, i.un).max(if run.surface { floats(i.v, i.vn) } else { 0 }))
        .unwrap()
}

fn bucket(w: u64) -> &'static str {
    match w {
        0 => "0",
        1 => "1",
        2..=16 => "2-16",
        17..=1_000_000 => "17-1e6",
        _ => ">1e6",
    }
}

use std::collections::BTreeMap;

#[test]
fn zz_major1_curves() {
    tr::enable();
    let mut hist: BTreeMap<(String, &str, &str), usize> = BTreeMap::new();
    let mut pick: BTreeMap<String, usize> = BTreeMap::new();
    let mut totals: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (name, c) in curves() {
        let (lo, hi) = c.domain();
        let d = |p: Point3<f64>, t: f64| (c.eval(t.clamp(lo, hi)) - p).norm();
        // a local minimum of the distance (an end counts where it is one)
        let locmin = |p: Point3<f64>, t: f64| {
            let (h, d0) = (1e-6, d(p, t));
            (t - h < lo || d0 <= d(p, t - h)) && (t + h > hi || d0 <= d(p, t + h))
        };
        let mut runs: Vec<(&str, Point3<f64>, Run)> = Vec::new();
        for i in 0..61 {
            for j in 0..61 {
                let p = Point3::new(-4.0 + 8.0 * (i as f64 + 0.3141) / 61.0, -4.0 + 8.0 * (j as f64 + 0.2718) / 61.0, 0.0);
                for seed in [lo, hi, 0.0, 1.0] {
                    let _ = c.project_from_seed(p, seed);
                }
                let _ = c.project(p);
                runs.extend(tr::take().into_iter().map(|r| ("off", p, r)));
            }
        }
        for i in 0..3999 {
            let t = lo + (hi - lo) * (i as f64 + 0.5772) / 3999.0;
            let p = c.eval(t);
            for seed in [lo, hi, 0.0, 1.0] {
                let _ = c.project_from_seed(p, seed);
            }
            runs.extend(tr::take().into_iter().map(|r| ("on", p, r)));
        }
        for (set, p, r) in &runs {
            let e = totals.entry(format!("{name}/{set}")).or_default();
            e.0 += 1;
            let closes = r.exit == "cycle" || r.exit == "budget" || r.exit == "cos" || r.exit == "zero";
            if r.exit == "cycle" {
                e.1 += 1;
                let (per, wu, _, end) = tr::cycle_of(r).unwrap();
                let w = if wu <= 1 { "w<=1" } else if wu <= 16 { "w2-16" } else { "macro" };
                *hist.entry((format!("{set}"), if end { "clamp-closed" } else { "interior" }, w)).or_default() += 1;
                // what head settles on: the cycle's shortest-step iterate
                let cyc = &r.its[r.its.len() - per..];
                let s = cyc.iter().min_by_key(|i| floats(i.u, i.un)).unwrap();
                let ok = locmin(*p, s.u);
                *pick.entry(format!("head cycle settle [{w}]: {}", if ok { "a local min" } else { "NOT a local min" })).or_default() += 1;
            }
            if !closes { continue; }
            for k in [2usize, 3, 4] {
                if let Some(n) = rule(r, k) {
                    if n + 1 >= r.its.len() && r.exit != "cycle" && r.exit != "budget" { continue; }
                    let s = shortest_at(r, n);
                    let ok = locmin(*p, s.u);
                    let own = match r.exit { "cycle" => { let w = tr::cycle_of(r).unwrap().1; if w <= 16 { "on a <=16-float cycle" } else { "on a macro cycle" } }, "budget" => "on a budget run", _ => "BEFORE a cos/zero settle" };
                    *pick.entry(format!("R{k} fires {own}: {}", if ok { "a local min" } else { "NOT a local min" })).or_default() += 1;
                }
            }
        }
    }
    println!("TOTALS runs/cycle exits: {totals:?}");
    for (k, v) in &hist { println!("  CYC {k:?}: {v}"); }
    for (k, v) in &pick { println!("  PICK {k}: {v}"); }
}

#[test]
fn zz_major2_bump() {
    tr::enable();
    let s0 = bump();
    let dir = Vec3::new(1.0, -0.7, 0.3);
    println!("MAJOR2 (shift, offset): exits | budget-run stats");
    for shift in [0.0, 100.0, 400.0] {
        let o = dir * shift;
        let s = s0.map_points(|p| p + o);
        for e in -12..=-3 {
            let off = 10f64.powi(e);
            let mut exits: BTreeMap<&str, usize> = BTreeMap::new();
            let (mut steps_last, mut distinct, mut spread, mut mincos) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let mut fire: BTreeMap<usize, (usize, f64)> = BTreeMap::new();
            for i in 0..19 {
                for j in 0..19 {
                    let (u, v) = (0.05 + 0.05 * i as f64, 0.05 + 0.05 * j as f64);
                    let jet = s0.ders(u, v);
                    let n = jet.du.cross(jet.dv);
                    let n = n * (1.0 / n.norm());
                    let p = jet.point + o + n * off;
                    let _ = s.project(p);
                    let runs = tr::take();
                    // the final run project() returns from is the last traced
                    for r in &runs {
                        *exits.entry(r.exit).or_default() += 1;
                        if r.exit == "budget" {
                            let st: Vec<u64> = r.its.iter().map(|i| floats(i.u, i.un).max(floats(i.v, i.vn))).collect();
                            let tail = &r.its[r.its.len().saturating_sub(16)..];
                            steps_last.extend(st[st.len().saturating_sub(16)..].iter().copied());
                            let mut d: Vec<(u64, u64)> = tail.iter().map(|i| (i.u.to_bits(), i.v.to_bits())).collect();
                            d.sort(); d.dedup();
                            distinct.push(d.len());
                            let sp = floats(f64::from_bits(0), 0.0) + { let a=tail.iter().map(|i| i.u).fold(f64::NEG_INFINITY,f64::max); let b=tail.iter().map(|i| i.u).fold(f64::INFINITY,f64::min); floats(a,b) };
                            let spv = { let a=tail.iter().map(|i| i.v).fold(f64::NEG_INFINITY,f64::max); let b=tail.iter().map(|i| i.v).fold(f64::INFINITY,f64::min); floats(a,b) };
                            spread.push(sp.max(spv));
                            mincos.push(r.its.iter().map(|i| i.cos_u.max(i.cos_v)).fold(f64::INFINITY, f64::min));
                            for k in [2usize, 3, 4] {
                                if let Some(nf) = rule(r, k) {
                                    let it = shortest_at(r, nf);
                                    let e = fire.entry(k).or_insert((0, 0.0));
                                    e.0 += 1;
                                    e.1 = e.1.max((it.dist - off).abs());
                                }
                            }
                        }
                    }
                }
            }
            let med = |v: &mut Vec<u64>| { v.sort(); if v.is_empty() { 0 } else { v[v.len() / 2] } };
            let mx = |v: &Vec<u64>| v.iter().copied().max().unwrap_or(0);
            let mut sl = steps_last.clone();
            let nb = mincos.len();
            let mc_med = { let mut m = mincos.clone(); m.sort_by(f64::total_cmp); if m.is_empty() { f64::NAN } else { m[m.len() / 2] } };
            let dmed = { let mut d = distinct.clone(); d.sort(); if d.is_empty() { 0 } else { d[d.len() / 2] } };
            println!(
                "  shift {shift} off 1e{e}: exits {exits:?} | budget {nb}: tail step floats med {} max {}; distinct iterates in last16 med {dmed}; tail spread floats med {} max {}; min cos med {mc_med:e}; R_k fires (k: count, max |dist-offset| m) {fire:?}",
                med(&mut sl), mx(&steps_last), med(&mut spread.clone()), mx(&spread)
            );
        }
    }
}
