//! Review probes for the walk's shared run of two splines and its one
//! seed per run of kept pieces (`review/census-walk-2`). The dump rows
//! print; they are read by comparing this branch's output with main's.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout, clippy::cast_precision_loss, dead_code)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Point3, Vec3};
use test_utils::fuzz;

use super::{MeetRefusal, Meetings, Span, meet};

type Met = Result<Meetings<f64>, MeetRefusal<f64>>;
fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}
fn spline(d: usize, control: Vec<[f64; 3]>, weights: Vec<f64>) -> Curve3<f64> {
    let inner = control.len() - d;
    let mut knots = vec![0.0; d + 1];
    knots.extend((1..inner).map(|i| i as f64 / inner as f64));
    knots.extend(vec![1.0; d + 1]);
    let control = control.into_iter().map(|[x, y, z]| Point3::new(x, y, z)).collect();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(Knots::from(KnotVector::clamped(knots, d).unwrap()), control, weights).unwrap(),
    ))
}
fn show(met: &Met) -> String {
    let pts = |ps: &[super::Meeting<f64>]| {
        let mut v: Vec<_> = ps.iter().map(|m| format!("({:.6},{:.6},{:.6})", m.point.x + 0.0, m.point.y + 0.0, m.point.z + 0.0)).collect();
        v.sort();
        v.join(" ")
    };
    match met {
        Ok(m) => format!("OK shared={} n={} {}{}", m.shared.is_some(), m.points.len(), pts(&m.points), if besides(m).is_empty() { String::new() } else { format!(" BESIDE {}", pts(&besides(m))) }),
        Err(r) => {
            let f = format!("{:?}", r.fault);
            let kind = f.split(['(', ' ']).next().unwrap().to_owned();
            let ex = if f.contains("Exhausted") { "Exhausted" } else { "" };
            let pred = f.split("predicate: ").nth(1).map_or("", |s| s.split(',').next().unwrap());
            format!("ERR {kind}{ex} {pred} shared={} n={} {}", r.shared.is_some(), r.found.len(), pts(&r.found))
        }
    }
}
fn looped(dy: f64) -> Curve3<f64> {
    spline(3, vec![[0.0, dy, 0.0], [3.0, 2.0 + dy, 0.0], [-2.0, 2.0 + dy, 0.0], [1.0, dy, 0.0]], vec![1.0; 4])
}

/// Overlapping spans of one self-crossing spline: a run and a crossing.
#[test]
fn p1_a_run_and_a_crossing() {
    let (c, d) = (looped(0.0), looped(0.0));
    for (s, t) in [((0.0, 0.6), (0.4, 1.0)), ((0.0, 0.5), (0.5, 1.0)), ((0.0, 0.501), (0.5, 1.0)), ((0.0, 0.45), (0.55, 1.0))] {
        let t0 = std::time::Instant::now();
        let m = meet(&Span::new(&c, s), &Span::new(&d, t), band());
        println!("P1 {s:?} {t:?} {} [{:?}]", show(&m), t0.elapsed());
    }
}

/// Copies a net's distance apart in the band's gap, over spans that share
/// no parameter and lie far apart.
#[test]
fn p2_disjoint_spans_of_an_in_gap_copy() {
    let rail = |dy: f64| spline(1, vec![[0.0, dy, 0.0], [1.0, dy, 1.0]], vec![1.0; 2]);
    for dy in [0.0, 5e-10, 5e-9, 1e-7] {
        let (a, b) = (rail(0.0), rail(dy));
        for (s, t) in [((0.0, 0.3), (0.7, 1.0)), ((0.0, 0.5), (0.5, 1.0)), ((0.0, 1.0), (0.0, 1.0))] {
            let m = meet(&Span::new(&a, s), &Span::new(&b, t), band());
            println!("P2 dy={dy:e} {s:?} {t:?} {}", show(&m));
        }
    }
    let (a, b) = (looped(0.0), looped(5e-9));
    let m = meet(&Span::new(&a, (0.0, 0.45)), &Span::new(&b, (0.55, 1.0)), band());
    println!("P2 loop dy=5e-9 crossing {}", show(&m));
}

/// Least-distance pairs by a dense grid, each refined by shrinking grids.
fn dense(a: (&Curve3<f64>, (f64, f64)), b: (&Curve3<f64>, (f64, f64))) -> Vec<(Point3<f64>, f64)> {
    const N: usize = 240;
    let at = |(c, (x, y)): (&Curve3<f64>, (f64, f64)), i: usize| c.eval(x + (y - x) * i as f64 / N as f64);
    let (pa, pb): (Vec<_>, Vec<_>) = (0..=N).map(|i| (at(a, i), at(b, i))).unzip();
    let g = |i: usize, j: usize| (pa[i] - pb[j]).norm();
    let mut out: Vec<(Point3<f64>, f64)> = Vec::new();
    for i in 0..=N {
        for j in 0..=N {
            let here = g(i, j);
            let mut least = true;
            for di in [-1i64, 0, 1] {
                for dj in [-1i64, 0, 1] {
                    let (x, y) = (i as i64 + di, j as i64 + dj);
                    if x >= 0 && y >= 0 && x <= N as i64 && y <= N as i64 && g(x as usize, y as usize) < here {
                        least = false;
                    }
                }
            }
            if !least || here > 0.2 {
                continue;
            }
            let (ha, hb) = ((a.1.1 - a.1.0) / N as f64, (b.1.1 - b.1.0) / N as f64);
            let (mut s, mut t) = (a.1.0 + ha * i as f64, b.1.0 + hb * j as f64);
            let (mut wa, mut wb) = (ha, hb);
            let mut best = here;
            for _ in 0..90 {
                let (s0, t0) = (s, t);
                for x in -4..=4 {
                    for y in -4..=4 {
                        let u = (s0 + wa * f64::from(x) / 4.0).clamp(a.1.0, a.1.1);
                        let v = (t0 + wb * f64::from(y) / 4.0).clamp(b.1.0, b.1.1);
                        let d = (a.0.eval(u) - b.0.eval(v)).norm();
                        if d < best {
                            (best, s, t) = (d, u, v);
                        }
                    }
                }
                wa *= 0.7;
                wb *= 0.7;
            }
            let p = a.0.eval(s);
            if best < 1e-7 && !out.iter().any(|(q, _)| (*q - p).norm() < 1e-7) {
                out.push((p, best));
            }
        }
    }
    out
}

#[test]
fn p3_differential_dump() {
    let n: usize = std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(300);
    let shard: u64 = std::env::var("PROBE_SHARD").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut rng = fuzz::Rng::from_seed(0x9750_0002 + shard);
    let pick = |rng: &mut fuzz::Rng, k: usize| ((rng.range(0.0, k as f64)) as usize).min(k - 1);
    for k in 0..n {
        let d = 1 + pick(&mut rng, 4);
        let extra = 1 + pick(&mut rng, 4);
        let flat = rng.range(0.0, 1.0) < 0.75;
        let mk = |rng: &mut fuzz::Rng, scale: f64| -> Vec<[f64; 3]> {
            (0..d + extra)
                .map(|_| [scale * rng.range(-1.0, 1.0), scale * rng.range(-1.0, 1.0), if flat { 0.0 } else { scale * rng.range(-1.0, 1.0) }])
                .collect()
        };
        let mut ca = mk(&mut rng, 1.0);
        if rng.range(0.0, 1.0) < 0.15 && ca.len() > 2 {
            ca[1] = ca[0]; // slow start
        }
        let wa: Vec<f64> = (0..ca.len()).map(|_| if k % 3 == 0 { rng.range(0.5, 2.0) } else { 1.0 }).collect();
        let a = spline(d, ca.clone(), wa.clone());
        let mut sa = (0.0, 1.0);
        let mut sb = (0.0, 1.0);
        let kind = pick(&mut rng, 8);
        let through = a.eval(rng.range(0.1, 0.9));
        let (name, b) = match kind {
            0 => {
                let mut cb = mk(&mut rng, 1.0);
                cb[0] = ca[0];
                ("share-end", spline(d, cb, vec![1.0; ca.len()]))
            }
            1 => ("spline", spline(d, mk(&mut rng, 1.0), vec![1.0; ca.len()])),
            2 => {
                let dir = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.0).normalize();
                sb = (-1.5, 1.5);
                ("line", Curve3::line(through, geom::stated_direction(dir)))
            }
            3 => {
                sb = (0.0, rng.range(1.0, 6.0));
                let r = rng.range(0.2, 1.0);
                ("circle", super::meet_rows::circle([through.x - r, through.y, through.z], [0.0, 0.0, 1.0], r))
            }
            4 | 5 => {
                let cut = |rng: &mut fuzz::Rng| {
                    let (x, y) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
                    (x.min(y), x.max(y) + 0.01)
                };
                sa = cut(&mut rng);
                sb = cut(&mut rng);
                sa.1 = sa.1.min(1.0);
                sb.1 = sb.1.min(1.0);
                let dy = [0.0, 5e-10, 5e-9, 1e-7][pick(&mut rng, 4)];
                let cb = ca.iter().map(|&[x, y, z]| [x, y + dy, z]).collect();
                (["copy0", "copy5e-10", "copy5e-9", "copy1e-7"][[0.0, 5e-10, 5e-9, 1e-7].iter().position(|&q| q == dy).unwrap()], spline(d, cb, wa.clone()))
            }
            6 => {
                let m = 1 + pick(&mut rng, ca.len() - 1);
                let mut cb = ca.clone();
                cb[m][0] += rng.range(-0.3, 0.3);
                ("one-ctrl", spline(d, cb, wa.clone()))
            }
            _ => {
                let mut cb: Vec<_> = ca.clone();
                cb.reverse();
                let mut w = wa.clone();
                w.reverse();
                sb = (0.0, 0.4);
                sa = (0.0, 0.55);
                ("reversed-disjoint", spline(d, cb, w))
            }
        };
        let m = meet(&Span::new(&a, sa), &Span::new(&b, sb), band());
        let r = meet(&Span::new(&b, sb), &Span::new(&a, sa), band());
        let truth = if std::env::var("NODENSE").is_ok() { Vec::new() } else { dense((&a, sa), (&b, sb)) };
        let nt = truth.len();
        let mut tv: Vec<_> = truth.iter().take(6).map(|(p, d)| format!("({:.6},{:.6},{:.6})@{d:.1e}", p.x + 0.0, p.y + 0.0, p.z + 0.0)).collect();
        tv.sort();
        println!("D{k:05} {name} sa={sa:?} sb={sb:?}\nF{k:05} {}\nR{k:05} {}\nT{k:05} {nt} {}", show(&m), show(&r), tv.join(" "));
    }
}

/// A boxed displacement of a copy, over spans far apart: `f` is the copy's
/// lift, `± 0.01` m, the spans' least distance about 0.5 m.
#[test]
fn p2b_disjoint_spans_of_a_boxed_copy() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Interval, Real, Sym, SymBudget, SymRetry, SymRules};
    type B = Sym<Interval>;
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let t0 = std::time::Instant::now();
    let (out, _) = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        let p: B = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-0.01, 0.01), -0.01, 0.01);
        let f = B::from_f64;
        let rail = |y: B| {
            let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap()).fixture_at(B::from_f64);
            Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(knots, vec![Point3::new(f(0.0), y, f(0.0)), Point3::new(f(1.0), y, f(1.0))], vec![f(1.0), f(1.0)]).unwrap(),
            ))
        };
        let (a, b) = (rail(f(0.0)), rail(p));
        match meet(&Span::new(&a, (f(0.0), f(0.3))), &Span::new(&b, (f(0.7), f(1.0))), band()) {
            Ok(m) => format!("OK shared={} n={}", m.shared.is_some(), m.points.len()),
            Err(r) => format!("ERR {:?}", r.fault),
        }
    });
    println!("P2b boxed copy, disjoint spans: {out} [{:?}]", t0.elapsed());
}

/// A hairpin whose turn is a band's size: the end of a segment on its
/// second leg, near the turn.
#[test]
fn p4_a_hairpin_in_the_band() {
    for h in [3e-9, 5e-9, 9e-9, 2e-8] {
        for back in [0.0, 2e-9, 5e-9, 1e-8, 1e-3] {
            let c = spline(1, vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, h, 0.0], [-1.0, h, 0.0]], vec![1.0; 4]);
            let q = Point3::new(1.0 - back, h, 0.0);
            let up = Curve3::line(q, geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)));
            let m = meet(&Span::new(&up, (0.0, 1.0)), &Span::new(&c, (0.0, 1.0)), band());
            println!("P4 h={h:e} back={back:e} {}", show(&m));
        }
    }
}

/// A meeting's parameters on its two spans.
fn params(a: &Span<'_, f64>, b: &Span<'_, f64>, ps: &[super::Meeting<f64>]) -> Vec<(f64, f64)> {
    ps.iter().map(|m| (a.at(m.on_a), b.at(m.on_b))).collect()
}

/// Spans of a self-crossing cubic and its copy, their ends put on and about
/// the crossing's own parameters, rising and falling, against the crossing
/// found by Newton. One line a read: compared across trees.
#[test]
fn p6_cuts_about_the_crossing() {
    let shard: u64 = std::env::var("PROBE_SHARD").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let n: usize = std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let mut rng = fuzz::Rng::from_seed(0x6000 + shard);
    let mut lost = 0;
    for k in 0..n {
        let near = [[0.0, 0.0], [3.0, 2.0], [-2.0, 2.0], [1.0, 0.0]];
        let ctl: Vec<[f64; 3]> = near.iter().map(|&[x, y]| [x + rng.range(-0.25, 0.25), y + rng.range(-0.25, 0.25), 0.0]).collect();
        let w: Vec<f64> = (0..4).map(|_| if k % 3 == 0 { rng.range(0.5, 2.0) } else { 1.0 }).collect();
        let dy = [0.0, 0.0, 5e-10, 5e-9, 1e-7, 1e-3][rng.below(6)];
        let c = spline(3, ctl.clone(), w.clone());
        let d = spline(3, ctl.iter().map(|&[x, y, z]| [x, y + dy, z]).collect(), w);
        let newton = |a: &Curve3<f64>, b: &Curve3<f64>, mut s: f64, mut t: f64| {
            for _ in 0..60 {
                let ((p, u), (q, v)) = (a.ders1(s), b.ders1(t));
                let (g, det) = (q - p, u.x * v.y - u.y * v.x);
                s += (g.x * v.y - g.y * v.x) / det;
                t += (g.x * u.y - g.y * u.x) / det;
            }
            let gap = (a.eval(s) - b.eval(t)).norm();
            (gap < 1e-12 && (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) && (s - t).abs() > 0.1).then_some((s, t))
        };
        let (Some(x), Some(y)) = (newton(&c, &d, 0.067, 0.933), newton(&c, &d, 0.933, 0.067)) else { continue };
        let end = |rng: &mut fuzz::Rng| {
            let at = [x.0, x.1, y.0, y.1][rng.below(4)];
            let off = [0.0, 1e-12, 1e-10, 1e-9, 4e-9, 1e-7, 1e-3][rng.below(7)] * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            match rng.below(5) {
                0 => 0.0,
                1 => 1.0,
                2 => rng.unit(),
                _ => (at + off).clamp(0.0, 1.0),
            }
        };
        let mut cut = || loop {
            let (s, t) = (end(&mut rng), end(&mut rng));
            if (s - t).abs() > 0.02 {
                return (s, t);
            }
        };
        let (sa, sb) = (cut(), cut());
        let (a, b) = (Span::new(&c, sa), Span::new(&d, sb));
        let m = meet(&a, &b, band());
        let within = |(s, t): (f64, f64), v: f64, by: f64| s.min(t) - by <= v && v <= s.max(t) + by;
        let common = (sa.0.min(sa.1).max(sb.0.min(sb.1)), sa.0.max(sa.1).min(sb.0.max(sb.1)));
        // The crossings well inside both spans or exactly at an end.
        let truth: Vec<_> = [x, y].into_iter().filter(|&(s, t)| within(sa, s, 0.0) && within(sb, t, 0.0)).collect();
        let mut miss = Vec::new();
        if let Ok(met) = &m {
            let all: Vec<_> = params(&a, &b, &met.points).into_iter().chain(params(&a, &b, &besides(met))).collect();
            for &(s, t) in &truth {
                let on_run = met.shared.is_some() && common.0 - 1e-8 <= s.min(t) && s.max(t) <= common.1 + 1e-8;
                let p = c.eval(s);
                let seen = all.iter().any(|&(u, v)| (c.eval(u) - p).norm() < 2e-8 || (d.eval(v) - p).norm() < 2e-8);
                if !on_run && !seen {
                    miss.push((s, t));
                }
            }
        }
        lost += miss.len();
        println!("X{k:05} {} beside={} | dy={dy:e} sa={sa:?} sb={sb:?} truth={truth:?} MISS={miss:?}", show(&m).chars().take(150).collect::<String>(), m.as_ref().map_or(0, |m| besides(m).len()));
    }
    println!("LOST {lost}");
}
fn besides(m: &Meetings<f64>) -> Vec<super::Meeting<f64>> {
    m.beside.to_vec()
}

/// **A crossing at the run's own cut.** The cubic crosses itself at
/// `½ ∓ √0.1875`; one span starts at the later parameter, so the run is cut
/// at the crossing's point, and the other passes that point once more,
/// outside the run: inside itself, or at its own start.
#[test]
fn p7_a_crossing_at_the_cut() {
    let (c, d) = (looped(0.0), looped(0.0));
    let r = 0.1875f64.sqrt();
    let (e, l) = (0.5 - r, 0.5 + r);
    for (what, sa, sb) in [
        ("later start, other through it", (0.0, 1.0), (l, 1.0)),
        ("later start, other ends inside", (0.0, 0.97), (l, 1.0)),
        ("later start, both start there", (e, 1.0), (l, 1.0)),
        ("later start, 1e-6 past", (0.0, 1.0), (l + 1e-6, 1.0)),
        ("later start, 1e-6 before", (0.0, 1.0), (l - 1e-6, 1.0)),
        ("earlier stop, other through it", (0.0, 1.0), (0.0, e)),
        ("earlier stop, other ends inside", (0.02, 1.0), (0.0, e)),
    ] {
        for flip in [false, true] {
            let (a, b) = (Span::new(&c, sa), Span::new(&d, sb));
            let m = if flip { meet(&b, &a, band()) } else { meet(&a, &b, band()) };
            println!("P7 {what} flip={flip} {}", show(&m).chars().take(260).collect::<String>());
        }
    }
}

/// Cuts a decreasing distance from the crossing: how near the run's end a
/// crossing must stand before it is no longer reported, and at what
/// distance along the curve and between the two parameters.
#[test]
fn p8_the_ring_at_the_cut() {
    let (c, d) = (looped(0.0), looped(0.0));
    let r = 0.1875f64.sqrt();
    let (e, l) = (0.5 - r, 0.5 + r);
    for off in [0.0, 1e-10, 3e-10, 5e-10, 1e-9, 2e-9, 3e-9, 5e-9, 1e-8, 3e-8, 1e-7] {
        for (what, sa, sb) in [
            ("out: b starts before l", (0.0, 1.0), (l - off, 1.0)),
            ("in: b starts past l", (0.0, 1.0), (l + off, 1.0)),
            ("both start, b before l", (e, 1.0), (l - off, 1.0)),
            ("both start before", (e - off, 1.0), (l - off, 1.0)),
            ("a ends at e+off", (0.0, e + off), (e / 2.0, 1.0)),
        ] {
            let (a, b) = (Span::new(&c, sa), Span::new(&d, sb));
            let m = meet(&a, &b, band());
            let gone = (c.eval(l) - c.eval(l - off)).norm();
            let kept = m.as_ref().map_or_else(|r| r.beside.to_vec(), |m| m.beside.to_vec());
            println!("P8 off={off:e} chord={gone:.1e} {what}: {} params={:?}", show(&m).chars().take(200).collect::<String>(), params(&a, &b, &kept));
        }
    }
}

/// The crossing with one parameter in the run and the other `off` past its
/// end: the ring's choice.
#[test]
fn p9_the_ring_past_the_run() {
    let (c, d) = (looped(0.0), looped(0.0));
    let r = 0.1875f64.sqrt();
    let l = 0.5 + r;
    for off in [-1e-9, 0.0, 1e-10, 1e-9, 2e-9, 3e-9, 4e-9, 5e-9, 1e-8, 1e-7, 1e-6] {
        let (a, b) = (Span::new(&c, (0.0, 1.0)), Span::new(&d, (0.0, l - off)));
        let m = meet(&a, &b, band());
        let kept = m.as_ref().map_or_else(|r| r.beside.to_vec(), |m| m.beside.to_vec());
        println!("P9 off={off:e} chord={:.1e}: {} params={:?}", (c.eval(l) - c.eval(l - off)).norm(), show(&m).chars().take(200).collect::<String>(), params(&a, &b, &kept));
    }
}

/// `Interval` spans whose shared cut is an enclosure `w` wide: what is read
/// beside the run is the crossing alone, or a refusal.
#[test]
fn p10_an_enclosed_cut_at_interval() {
    use geom_core::{Interval, Real};
    let f = Interval::from_f64;
    let cubic = || {
        let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap()).fixture_at(Interval::from_f64);
        let ctl = [[0.0, 0.0], [3.0, 2.0], [-2.0, 2.0], [1.0, 0.0]].map(|[x, y]| Point3::new(f(x), f(y), f(0.0))).to_vec();
        Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, ctl, vec![f(1.0); 4]).unwrap()))
    };
    let straight = || {
        let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap()).fixture_at(Interval::from_f64);
        Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, vec![Point3::new(f(0.0), f(0.0), f(0.0)), Point3::new(f(1.0), f(0.5), f(0.0))], vec![f(1.0); 2]).unwrap()))
    };
    for w in [0.0, 1e-16, 1e-15, 1e-12, 1e-10, 1e-9] {
        for (name, c, d) in [("cubic", cubic(), cubic()), ("straight", straight(), straight())] {
            let cut = Interval::from_bounds(0.4 - w, 0.4 + w);
            let (a, b) = (Span::new(&c, (f(0.0), f(0.6))), Span::new(&d, (cut, f(1.0))));
            let out = match meet(&a, &b, band()) {
                Ok(m) => format!("OK shared={} n={} beside={:?}", m.shared.is_some(), m.points.len(), m.beside.iter().map(|m| (m.on_a, m.on_b)).collect::<Vec<_>>()),
                Err(r) => format!("ERR {:?} shared={} beside={:?}", r.fault, r.shared.is_some(), r.beside.iter().map(|m| (m.on_a, m.on_b)).collect::<Vec<_>>()),
            };
            println!("P10 w={w:e} {name}: {}", out.chars().take(420).collect::<String>());
        }
    }
}

/// Two copies of a boxed straight rail at `Sym<Interval>` over spans that
/// share a part: a run, and nothing beside it.
#[test]
fn p11_a_part_beside_a_boxed_run() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Interval, Real, Sym, SymBudget, SymRetry, SymRules};
    type B = Sym<Interval>;
    for half in [0.0, 1e-9, 0.01] {
        for bent in [false, true] {
            let budget = SymBudget { max_terms: 4096, max_degree: 128 };
            let t0 = std::time::Instant::now();
            let (out, _) = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
                let p: B = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(0.5 - half, 0.5 + half), 0.5 - half, 0.5 + half);
                let f = B::from_f64;
                let rail = || {
                    let (d, ks) = if bent { (2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]) } else { (1, vec![0.0, 0.0, 1.0, 1.0]) };
                    let knots = Knots::from(KnotVector::clamped(ks, d).unwrap()).fixture_at(B::from_f64);
                    let mut ctl = vec![Point3::new(p, f(0.0), f(0.0)), Point3::new(f(1.0), f(0.0), f(1.0))];
                    if bent {
                        ctl.insert(1, Point3::new(f(0.5), f(0.4), f(0.5)));
                    }
                    let n = ctl.len();
                    Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, ctl, vec![f(1.0); n]).unwrap()))
                };
                let (a, b) = (rail(), rail());
                match meet(&Span::new(&a, (f(0.0), f(0.6))), &Span::new(&b, (f(0.4), f(1.0))), band()) {
                    Ok(m) => format!("OK shared={} beside={:?}", m.shared.is_some(), m.beside.iter().map(|m| (m.on_a, m.on_b)).collect::<Vec<_>>()),
                    Err(r) => format!("ERR {:?} shared={} beside={}", r.fault, r.shared.is_some(), r.beside.len()),
                }
            });
            println!("P11 half={half:e} bent={bent}: {} [{:?}]", out.chars().take(330).collect::<String>(), t0.elapsed());
        }
    }
}

/// The aimed draws of `p6` at `Interval`, every cut an enclosure `w` wide:
/// what is settled beside a run is each crossing owed and no other.
#[test]
fn p12_aimed_cuts_at_interval() {
    use geom_core::{Interval, Real};
    let shard: u64 = std::env::var("PROBE_SHARD").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let n: usize = std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(100);
    let mut rng = fuzz::Rng::from_seed(0x1200 + shard);
    let f = Interval::from_f64;
    let (mut ok, mut err, mut lost, mut faux) = (0, 0, 0, 0);
    for k in 0..n {
        let near = [[0.0, 0.0], [3.0, 2.0], [-2.0, 2.0], [1.0, 0.0]];
        let ctl: Vec<[f64; 3]> = near.iter().map(|&[x, y]| [x + rng.range(-0.25, 0.25), y + rng.range(-0.25, 0.25), 0.0]).collect();
        let c = spline(3, ctl.clone(), vec![1.0; 4]);
        let (mut s, mut t) = (0.067, 0.933);
        for _ in 0..60 {
            let ((p, u), (q, v)) = (c.ders1(s), c.ders1(t));
            let (g, det) = (q - p, u.x * v.y - u.y * v.x);
            (s, t) = (s + (g.x * v.y - g.y * v.x) / det, t + (g.x * u.y - g.y * u.x) / det);
        }
        if !((0.0..1.0).contains(&s) && (0.0..1.0).contains(&t) && (s - t).abs() > 0.1 && (c.eval(s) - c.eval(t)).norm() < 1e-12) {
            continue;
        }
        let aimed = k % 2 == 0;
        let end = |rng: &mut fuzz::Rng| match rng.below(4) {
            0 => 0.0,
            1 => 1.0,
            2 => rng.unit(),
            _ if aimed => [s, t][rng.below(2)],
            _ => rng.unit(),
        };
        let mut cut = || loop {
            let (x, y) = (end(&mut rng), end(&mut rng));
            if (x - y).abs() > 0.02 {
                return (x.min(y), x.max(y));
            }
        };
        let (sa, sb) = (cut(), cut());
        let w = [0.0, 1e-16, 1e-13][k % 3];
        let wide = |x: f64| if x == 0.0 || x == 1.0 { f(x) } else { Interval::from_bounds(x - w, x + w) };
        let make = || {
            let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap()).fixture_at(Interval::from_f64);
            let pts = ctl.iter().map(|&[x, y, z]| Point3::new(f(x), f(y), f(z))).collect();
            Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, pts, vec![f(1.0); 4]).unwrap()))
        };
        let (cc, dd) = (make(), make());
        let (a, b) = (Span::new(&cc, (wide(sa.0), wide(sa.1))), Span::new(&dd, (wide(sb.0), wide(sb.1))));
        let m = meet(&a, &b, band());
        let mid = |x: Interval| geom_core::bracket_mid(geom_core::Decide::enclosure_probe(x).unwrap());
        let (shared, all, settled) = match &m {
            Ok(m) => (m.shared.is_some(), &m.beside, true),
            Err(r) => (r.shared.is_some(), &r.beside, false),
        };
        let read: Vec<(f64, f64)> = all.iter().map(|m| (mid(a.at(m.on_a)), mid(b.at(m.on_b)))).collect();
        let pts: Vec<(f64, f64)> = m.as_ref().map_or(Vec::new(), |m| m.points.iter().map(|m| (mid(a.at(m.on_a)), mid(b.at(m.on_b)))).collect());
        let (lo, hi) = (sa.0.max(sb.0), sa.1.min(sb.1));
        let owed: Vec<_> = [(s, t), (t, s)].into_iter().filter(|&(x, y)| sa.0 <= x && x <= sa.1 && sb.0 <= y && y <= sb.1 && !(shared && lo <= x.min(y) && x.max(y) <= hi)).collect();
        let false_ones = read.iter().filter(|r| ![(s, t), (t, s)].iter().any(|o| (o.0 - r.0).abs() + (o.1 - r.1).abs() < 1e-6)).count();
        let miss = if settled { owed.iter().filter(|o| !read.iter().chain(&pts).any(|r| (c.eval(r.0) - c.eval(o.0)).norm() < 1e-7)).count() } else { 0 };
        if settled { ok += 1 } else { err += 1 }
        lost += miss;
        faux += false_ones;
        let why = m.as_ref().err().map(|r| { let f = format!("{:?}", r.fault); f.split("predicate: ").nth(1).map_or(f.clone(), str::to_owned).chars().take(60).collect::<String>() });
        println!("I{k:05} aimed={aimed} w={w:e} settled={settled} shared={shared} overlap={} why={why:?} lost={miss} false={false_ones} sa={sa:?} sb={sb:?} read={read:?} owed={owed:?}", hi > lo);
    }
    println!("ITOTAL ok={ok} err={err} lost={lost} false={faux}");
}

/// Two spans of one bent rail end to end at `0.4`, no run in it: over a box,
/// and at `Interval` with the cut enclosed.
#[test]
fn p13_abutting_spans_of_a_bent_rail() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Interval, Real, Sym, SymBudget, SymRetry, SymRules};
    fn bent<T: geom::StoresFoot>(p: T) -> Curve3<T> {
        let f = T::from_f64;
        let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()).fixture_at(T::from_f64);
        let ctl = vec![Point3::new(p, f(0.0), f(0.0)), Point3::new(f(0.5), f(0.4), f(0.5)), Point3::new(f(1.0), f(0.0), f(1.0))];
        Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, ctl, vec![f(1.0); 3]).unwrap()))
    }
    fn say<T: geom::StoresFoot>(m: Result<Meetings<T>, MeetRefusal<T>>) -> String {
        match m {
            Ok(m) => format!("OK n={}", m.points.len()),
            Err(r) => {
                let f = format!("{:?}", r.fault);
                format!("ERR {} n={}", f.split("predicate: ").nth(1).unwrap_or(&f), r.found.len())
            }
        }
    }
    type B = Sym<Interval>;
    for half in [0.0, 1e-9, 0.01] {
        let budget = SymBudget { max_terms: 4096, max_degree: 128 };
        let (out, _) = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
            let p: B = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(0.5 - half, 0.5 + half), 0.5 - half, 0.5 + half);
            let f = B::from_f64;
            let (a, b) = (bent(p), bent(p));
            say(meet(&Span::new(&a, (f(0.0), f(0.4))), &Span::new(&b, (f(0.4), f(1.0))), band()))
        });
        println!("P13 box half={half:e}: {out}");
    }
    for w in [0.0, 1e-16, 1e-13, 1e-12] {
        let f = Interval::from_f64;
        let cut = Interval::from_bounds(0.4 - w, 0.4 + w);
        let (a, b) = (bent(f(0.5)), bent(f(0.5)));
        println!("P13 interval w={w:e}: {}", say(meet(&Span::new(&a, (f(0.0), cut)), &Span::new(&b, (cut, f(1.0))), band())));
    }
}
