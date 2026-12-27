//! Pairs of faces along one line, circle or ellipse against the area worked out.
use probe11811::*;
use std::collections::BTreeMap;
use topo::touch_arc::probe11811::{MUTANT, traced};
use std::sync::atomic::Ordering::Relaxed;
use std::f64::consts::TAU;

struct Case { a: Lam<f64>, b: Lam<f64>, vague: bool, m: f64, least: f64, len: f64, same: bool, what: String }

fn lines(rng: &mut Rng) -> Option<Case> {
    let e = eps();
    let f = frame(rng);
    let scale = rng.pick(&[1.0, 1.0, 0.01, 30.0]);
    let ia = (0.0, rng.f(0.2, 1.0) * scale);
    let tiny = |rng: &mut Rng| rng.pick(&[0.0, 0.5, -0.5, 0.9, 5.0, 11.0, 20.0, 50.0, 100.0, 1e4]) * e;
    let len = rng.f(0.05, 1.5) * scale;
    let ib = match rng.below(5) {
        0 => { let t = tiny(rng); (ia.1 - t, ia.1 - t + len) }
        1 => { let t = tiny(rng); (ia.0 - t, ia.1 + tiny(rng)) }
        2 => ia,
        _ => { let s = rng.f(-0.5, 0.9) * scale; (s, s + len) }
    };
    let same = rng.below(4) == 0;
    let ws = [0.0, 0.0, 0.5, -0.5, 0.9, -0.9, 2.0, 5.0, 12.0, 20.0, -20.0, 100.0, 1000.0];
    let w0 = rng.pick(&ws);
    let w1 = if rng.yes() { w0 } else { rng.pick(&ws) };
    let small = rng.pick(&[0.0, 0.0, 0.4]);
    let verts = |rng: &mut Rng, i: (f64, f64)| {
        let mut v: Vec<f64> = (0..rng.pick(&[0usize, 0, 1, 2])).map(|_| rng.f(i.0 + 0.1 * (i.1 - i.0), i.0 + 0.9 * (i.1 - i.0))).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let mk = |rng: &mut Rng, i: (f64, f64), y: &dyn Fn(f64) -> f64, amp: f64| -> Vec<(f64, f64)> {
        let mut v = vec![i.0]; v.extend(verts(rng, i)); v.push(i.1);
        v.into_iter().map(|x| (x, y(x) + rng.f(-amp, amp) * e)).collect()
    };
    let pa = mk(rng, ia, &|_| 0.0, small);
    // B's line stands `w` ε into A.
    let sign = if same { 1.0 } else { -1.0 };
    let pb = mk(rng, ib, &|x| sign * (w0 + (w1 - w0) * (x - ib.0) / (ib.1 - ib.0)) * e, small);
    let d = rng.f(0.2, 0.7) * scale;
    let below = |p: &[(f64, f64)]| {
        let (l, r) = (p[0], p[p.len() - 1]);
        let mut s = vec![Seg::Line { to: (l.0, -d) }, Seg::Line { to: (r.0, -d) }];
        s.extend(p[1..].iter().rev().map(|&to| Seg::Line { to }));
        (l, s)
    };
    let above = |p: &[(f64, f64)]| {
        let (l, r) = (p[0], p[p.len() - 1]);
        let mut s: Vec<_> = p[1..].iter().map(|&to| Seg::Line { to }).collect();
        s.extend([Seg::Line { to: (r.0, d) }, Seg::Line { to: (l.0, d) }]);
        (l, s)
    };
    let (sa, sega) = below(&pa);
    let (sb, segb) = if same { below(&pb) } else { above(&pb) };
    let (lo, hi) = (ia.0.max(ib.0), ia.1.min(ib.1));
    let y = |p: &[(f64, f64)], x: f64| {
        let k = p.windows(2).position(|w| x <= w[1].0).unwrap_or(p.len() - 2);
        p[k].1 + (p[k + 1].1 - p[k].1) * (x - p[k].0) / (p[k + 1].0 - p[k].0)
    };
    let mut xs = vec![lo, hi]; xs.extend(pa.iter().chain(&pb).map(|p| p.0).filter(|&x| x > lo && x < hi));
    let m = xs.iter().map(|&x| y(&pa, x) - y(&pb, x)).fold(f64::MIN, f64::max) / e;
    let least = xs.iter().map(|&x| y(&pa, x) - y(&pb, x)).fold(f64::MAX, f64::min) / e;
    let a = lamina(&f, sa, &sega).map_err(|e| if std::env::var_os("WHY").is_some() { println!("{e}") }).ok()?; let b = lamina(&f, sb, &segb).map_err(|e| if std::env::var_os("WHY").is_some() { println!("{e}") }).ok()?;
    Some(Case { a, b, vague: false, m, least, len: (hi - lo) / e, same, what: format!("L ia {ia:?} ib {ib:?} w {w0} {w1} na {} nb {}", pa.len(), pb.len()) })
}

fn conics(rng: &mut Rng, ellipse: bool) -> Option<Case> {
    let e = eps();
    let f = frame(rng);
    let r = rng.pick(&[1.0, 0.4, 0.05, 7.0]);
    let q = if ellipse { rng.pick(&[0.9, 0.5, 0.2]) } else { 1.0 };
    let la = rng.pick(&[0.3, 1.5, 3.3, 4.5, 6.0]) * rng.f(0.8, 1.02);
    let a0 = rng.f(0.0, TAU);
    let ia = (a0, a0 + la);
    let tiny = |rng: &mut Rng| rng.pick(&[0.0, 0.5, -0.5, 0.9, 5.0, 11.0, 20.0, 50.0, 100.0, 1e4]) * e / r;
    let lb = rng.pick(&[0.3, 1.5, 3.3, 4.5, 6.0]) * rng.f(0.8, 1.02);
    let ib = match rng.below(6) {
        0 => { let t = tiny(rng); (ia.1 - t, ia.1 - t + lb) }
        1 => ia,
        2 => (ia.1 - tiny(rng), ia.0 + TAU + tiny(rng)),
        3 => (ia.1 - rng.f(0.0, 0.4) * la, ia.0 + TAU + rng.f(0.0, 0.4) * la),
        _ => { let s = rng.f(0.0, TAU); (s, s + lb) }
    };
    if ib.1 - ib.0 < 0.02 || ib.1 - ib.0 > 6.25 || la > 6.25 { return None; }
    let same = rng.below(4) == 0;
    let w = rng.pick(&[0.0, 0.0, 0.0, 0.5, -0.5, 0.9, -0.9, 2.0, 5.0, 15.0, 25.0, -25.0, 100.0]);
    let shift = if ellipse || rng.yes() { (0.0, 0.0) } else { let t = rng.f(0.0, TAU); let s = rng.pick(&[0.05, 0.4, 0.9, 30.0]) * e; (s * t.cos(), s * t.sin()) };
    let inside = rng.yes();
    // A is inside the curve or outside it, B on the other side but where `same`.
    let sa = if inside { 1.0 } else { -1.0 };
    let rb = r - sa * w * e;
    let mk = |rng: &mut Rng, c: (f64, f64), r: f64, (t0, t1): (f64, f64), inside: bool| {
        let k = if inside { rng.f(0.5, 0.8) } else { rng.f(1.2, 1.5) };
        let ab = |k: f64| (r * k, r * k * q);
        let flip = rng.yes();
        let near = |a: f64, b: f64, rising| arc(c, ab(1.0), !ellipse, (a, b), rising, flip);
        let far = |a: f64, b: f64, rising| arc(c, ab(k), !ellipse, (a, b), rising, false);
        let p = |k: f64, t: f64| on((c, ab(k).0, ab(k).1), t);
        let mid = (rng.below(3) == 0).then(|| rng.f(t0 + 0.1 * (t1 - t0), t1 - 0.1 * (t1 - t0)));
        let split = |a: f64, b: f64, rising| match mid { None => vec![near(a, b, rising)], Some(m) => vec![near(a, m, rising), near(m, b, rising)] };
        if inside {
            let mut s = split(t0, t1, true);
            s.extend([Seg::Line { to: p(k, t1) }, far(t1, t0, false)]);
            (p(1.0, t0), s)
        } else {
            let mut s = vec![far(t0, t1, true), Seg::Line { to: p(1.0, t1) }];
            s.extend(split(t1, t0, false));
            (p(k, t0), s)
        }
    };
    let (pa, xa) = mk(rng, (0.0, 0.0), r, ia, inside);
    let (pb, xb) = mk(rng, shift, rb, ib, inside == same);
    let (mut m, mut least, mut len) = (f64::MIN, f64::MAX, f64::MIN);
    for k in [-1.0, 0.0, 1.0, 2.0, -2.0] {
        let (lo, hi) = (ia.0.max(ib.0 + k * TAU), ia.1.min(ib.1 + k * TAU));
        len = len.max((hi - lo) * r / e);
        // An overlap no longer than the band holds no area whatever stands in it.
        if (hi - lo) * r / e > 12.0 {
            for i in 0..=200 {
                let t = lo + (hi - lo) * i as f64 / 200.0;
                let h = q / ((q * t.cos()).powi(2) + t.sin().powi(2)).sqrt();
                // How far B's curve stands into A's side.
                let by = sa * (r - rb) * h / e - sa * (shift.0 * t.cos() + shift.1 * t.sin()) / e;
                m = m.max(by); least = least.min(by);
            }
        }
    }
    let a = lamina(&f, pa, &xa).map_err(|e| if std::env::var_os("WHY").is_some() { println!("{e}") }).ok()?; let b = lamina(&f, pb, &xb).map_err(|e| if std::env::var_os("WHY").is_some() { println!("{e}") }).ok()?;
    let near = [ia.0, ia.1].iter().any(|x| [ib.0, ib.1].iter().any(|y| { let d = (x - y).rem_euclid(TAU); d.min(TAU - d) * r / e < 200.0 }));
    let vague = near && shift.0.hypot(shift.1) > 2.0 * e;
    Some(Case { a, b, vague, m, least, len, same, what: format!("{} r {r} q {q} ia {ia:?} ib {ib:?} w {w} shift {:?}", if ellipse { "E" } else { "C" }, (shift.0 / e, shift.1 / e)) })
}

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let (kind, seed, secs) = (arg[1].as_str(), arg[2].parse::<u64>().unwrap(), arg[3].parse::<u64>().unwrap());
    let mutants: Vec<u8> = arg.get(4).map_or(vec![0, 1], |s| s.split(',').map(|x| x.parse().unwrap()).collect());
    let mut rng = Rng::new(seed);
    let began = std::time::Instant::now();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut trace: BTreeMap<String, usize> = BTreeMap::new();
    let (mut drawn, mut bad, mut shown) = (0, 0, 0);
    while began.elapsed().as_secs() < secs {
        let c = match kind { "L" => lines(&mut rng), "C" => conics(&mut rng, false), "E" => conics(&mut rng, true), _ => panic!() };
        let Some(c) = c else { *tally.entry("not built".into()).or_default() += 1; continue };
        drawn += 1;
        // What the two share: Some(area?), or None in the band.
        // A second centre moves an arc's end by as much, which `len` does not say.
        let truth = if c.vague { None } else if c.len < 1.0 { Some(false) } else if c.len < 12.0 { None }
            else if c.same { Some(true) } else if c.m <= 1.0 { Some(false) } else if c.m > 10.5 { Some(true) } else { None };
        let bucket = if c.len < 1.0 { "no overlap" } else if c.len < 12.0 { "short overlap" } else if c.same { "same side" }
            else if c.m <= -10.0 { "gap" } else if c.m <= 1.0 && c.least >= -1.0 { "all in the zero" } else if c.m <= 1.0 { "in the zero, or short of it" } else if c.m <= 10.5 { "in the band" } else { "strip past the band" };
        let mut said = Vec::new();
        for &mu in &mutants {
            MUTANT.store(mu, Relaxed);
            for (o, (x, y)) in [(&c.a, &c.b), (&c.b, &c.a)].into_iter().enumerate() {
                let (r, t) = traced(|| share(x, y));
                let shown_trace = t.clone();
                if mu == mutants[0] {
                    for t in t { if t.run || t.one_curve {
                        *trace.entry(format!("{:?} listed {} one {} run {} settled {} holds {} carriers {} touch says {:?}", t.kinds, t.listed, t.one_curve, t.run, t.settled, t.holds, t.carriers, t.touch_says)).or_default() += 1;
                    } }
                }
                let word = match &r { Ok(true) => "area", Ok(false) => "none", Err(e) => if e.contains("TouchUndecided") { "TouchUndecided" } else { "other refusal" } };
                if bucket == "all in the zero" && let Err(e) = &r { *tally.entry(format!("m{mu} all in the zero: {e}")).or_default() += 1; if mu == 0 { shown += 1; if shown < 4 { println!("OPEN {e} m {} least {} {}", c.m, c.least, c.what); } } }
                *tally.entry(format!("m{mu} {bucket:27} {word}")).or_default() += 1;
                let wrong = matches!((&r, truth), (Ok(a), Some(b)) if *a != b);
                if wrong { bad += 1; *tally.entry(format!("m{mu} WRONG {bucket} said {r:?}")).or_default() += 1; if bad < 12 { println!("WRONG m{mu} order {o} said {r:?} truth {truth:?} m {} len {} same {} {}", c.m, c.len, c.same, c.what); println!("   by {shown_trace:?}"); } }
                said.push(r);
            }
        }
        for (i, r) in said.iter().enumerate().skip(1) {
            if let (Ok(a), Ok(b)) = (&said[0], r) && a != b { *tally.entry(format!("DIFFER with m{} order {}", mutants[i / 2], i % 2)).or_default() += 1; }
        }
    }
    println!("{kind} seed {seed}: {drawn} pairs drawn, {bad} wrong");
    for (k, n) in tally { println!("  {n:8} {k}"); }
    for (k, n) in trace { println!("  {n:8} {k}"); }
}
