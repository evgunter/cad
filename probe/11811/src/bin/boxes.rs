//! Pairs of faces over a box, in the drive's symbolic Interval lane, against
//! members; and what the boundary pass says of two edges, either way round.
use geom::Curve3;
use geom_brep::curve_face::located;
use geom_brep::curve_pair::Span;
use geom_core::test_support::fixture;
use geom_core::{Interval, ParamSymbol, Sym, SymBudget, SymRetry, SymRules, Decide};
use probe11811::*;
use std::collections::BTreeMap;
use topo::touch_arc::probe11811::traced;

type Boxed = Sym<Interval>;
/// What of the pair the box is over.
#[derive(Clone, Copy, Debug)]
enum Over { Length, Offset, Radius, Turn }
#[derive(Clone, Copy, Debug)]
struct Shape { circle: bool, same: bool, over: Over, w: f64, ia: (f64, f64), ib: (f64, f64), r: f64, inside: bool }

fn pair<T: Decide + topo::AtRestPolicy>(f: &Frame, s: &Shape, by: T) -> Result<(Lam<T>, Lam<T>), String> {
    let c = |x: f64| fixture::<T>(x);
    let zero = c(0.0);
    let (len, off, rad, turn) = match s.over { Over::Length => (by, zero, zero, zero), Over::Offset => (zero, by, zero, zero), Over::Radius => (zero, zero, by, zero), Over::Turn => (zero, zero, zero, by) };
    let w = c(s.w * eps()) + off;
    if !s.circle {
        let (a0, a1, b0, b1) = (c(s.ia.0), c(s.ia.1), c(s.ib.0) + turn, c(s.ib.1) + len + turn);
        let d = c(0.5);
        let a = lamina(f, (a0, zero), &[Seg::Line { to: (a0, -d) }, Seg::Line { to: (a1, -d) }, Seg::Line { to: (a1, zero) }])?;
        let b = if s.same { lamina(f, (b0, w), &[Seg::Line { to: (b0, -d) }, Seg::Line { to: (b1, -d) }, Seg::Line { to: (b1, w) }])? }
            else { lamina(f, (b1, d), &[Seg::Line { to: (b0, d) }, Seg::Line { to: (b0, -w) }, Seg::Line { to: (b1, -w) }])? };
        return Ok((a, b));
    }
    let mk = |r: T, t0: T, t1: T, inside: bool| {
        let near = |a, b, rising| arc((zero, zero), (r, r), true, (a, b), rising, false);
        let k = if inside { r * c(0.6) } else { r * c(1.4) };
        let far = |a, b, rising| arc((zero, zero), (k, k), true, (a, b), rising, false);
        let p = |r: T, t: T| on(((zero, zero), r, r), t);
        if inside { lamina(f, p(r, t0), &[near(t0, t1, true), Seg::Line { to: p(k, t1) }, far(t1, t0, false)]) }
        else { lamina(f, p(k, t0), &[far(t0, t1, true), Seg::Line { to: p(r, t1) }, near(t1, t0, false)]) }
    };
    let r = c(s.r) + rad;
    let a = mk(r, c(s.ia.0), c(s.ia.1), s.inside)?;
    let rb = if s.inside { r - w } else { r + w };
    let b = mk(rb, c(s.ib.0) + turn, c(s.ib.1) + len + turn, s.inside == s.same)?;
    Ok((a, b))
}

fn over_a_box(rng: &mut Rng, tally: &mut BTreeMap<String, usize>) {
    let f = frame(rng);
    let circle = rng.yes();
    let over = rng.pick(&[Over::Length, Over::Offset, Over::Offset, Over::Radius, Over::Turn]);
    let ia = (0.3, 0.3 + rng.f(0.5, if circle { 5.5 } else { 1.0 }));
    let s0 = ia.0 + rng.f(-0.3, 0.8) * (ia.1 - ia.0);
    let ib = if circle && rng.below(3) == 0 { (ia.1 - 0.2, ia.0 + std::f64::consts::TAU + 0.15) } else { (s0, s0 + rng.f(0.3, 1.0)) };
    let s = Shape { circle, same: rng.below(4) == 0, over, w: rng.pick(&[0.0, 0.0, 0.5, 3.0, 20.0, -20.0]), ia, ib, r: rng.pick(&[1.0, 0.4]), inside: rng.yes() };
    let half = match over { Over::Offset => rng.pick(&[0.3, 1.0, 3.0, 15.0, 100.0]) * eps(), _ => rng.pick(&[1e-7, 1e-5, 1e-3]) };
    let read = |by: f64| pair::<f64>(&f, &s, by).and_then(|(a, b)| share(&a, &b));
    let members: Vec<_> = (0..=8).map(|i| read(half * (i as f64 / 4.0 - 1.0))).collect();
    let mut run = 0;
    let boxed = geom_core::sym::with_session_retry(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), SymRetry::kept_atom(), || {
        let by = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-half, half), -half, half);
        let (a, b) = pair::<Boxed>(&f, &s, by)?;
        let (r, t) = traced(|| [share(&a, &b), share(&b, &a)]);
        run = t.iter().filter(|t| t.run).count();
        if r[0].is_ok() && r[1].is_ok() && r[0] != r[1] { return Err("ORDERS DIFFER".into()); }
        r[0].clone().or(r[1].clone())
    }).0;
    let kind = if circle { "circle" } else { "line" };
    let word = match &boxed {
        Ok(x) => {
            let against = members.iter().any(|m| matches!(m, Ok(y) if y != x));
            let open = members.iter().filter(|m| m.is_err()).count();
            if against { println!("WRONG over the box {boxed:?} members {members:?} {s:?} half {half:e}"); "box says, a member says OTHERWISE".into() }
            else if open > 0 { format!("box says {x}, some members open") } else { format!("box and members say {x}") }
        }
        Err(e) if e.contains("mev") || e.contains("mef") => "box not built".into(),
        Err(e) if e.contains("DIFFER") => { println!("{e} {s:?}"); e.clone() }
        Err(_) => if members.windows(2).all(|m| m[0].is_ok() && m[0] == m[1]) { "box open, members agree".into() } else { "box open, members open or apart".into() },
    };
    *tally.entry(format!("{kind:7} {over:?} {word}{}", if run > 0 { " [run]" } else { "" })).or_default() += 1;
}

/// Two drawn edges of near one curve: what the pass says each way round, and
/// how far apart the two stand over what both spans hold.
fn either_way(rng: &mut Rng, tally: &mut BTreeMap<String, usize>) {
    let e = eps();
    let f = frame(rng);
    let kind = rng.below(3);
    let r = rng.pick(&[1.0, 0.1, 5.0]);
    let small = |rng: &mut Rng| rng.pick(&[0.0, 0.0, 0.4, 0.9, 1.1, 5.0, 30.0]) * e;
    let len = |rng: &mut Rng| if rng.below(3) == 0 { rng.pick(&[0.5, 3.0, 9.0, 11.0, 15.0, 25.0, 60.0]) * e } else { rng.f(0.05, 1.2) };
    let (a0, la) = (rng.f(0.0, 3.0), len(rng));
    let (part, short) = (rng.f(-0.2, 1.0), rng.pick(&[0.5, 5.0, 11.0, 15.0, 30.0]));
    let start = rng.pick(&[a0, a0 + la, a0 + part * la, a0 + la - short * e]);
    let lb = len(rng);
    let full = kind > 0 && rng.below(4) == 0;
    let (a, b) = if kind == 0 {
        let (y0, y1) = (small(rng), small(rng));
        let (Some(a), Some(b)) = (line(&f, (a0, 0.0), (a0 + la, 0.0)), line(&f, (start, y0), (start + lb, y1))) else { return };
        (a, b)
    } else {
        let tau = std::f64::consts::TAU;
        let q = if kind == 1 { 1.0 } else { 0.6 };
        let d = small(rng);
        let ta = (a0, a0 + if full { tau } else if rng.yes() { la } else { la.min(1.0) * 5.8 });
        let tb = if rng.below(3) == 0 { (ta.1 - 0.1, ta.0 + tau + 0.1) } else { (start, start + lb) };
        if tb.1 - tb.0 <= 0.0 { return; }
        let mk = |r: f64, t: (f64, f64), flip| curve(&f, &arc((0.0, 0.0), (r, r * q), kind == 1, t, true, flip)).unwrap();
        (mk(r, ta, false), mk(r + d, tb, rng.yes()))
    };
    let (sa, sb) = (Span::new(&a.0, a.1), Span::new(&b.0, b.1));
    let (one, other) = (located(&sa, &[(b.0.eval(b.1.0), Span::new(&b.0, b.1))], &[], band()), located(&sb, &[(a.0.eval(a.1.0), Span::new(&a.0, a.1))], &[], band()));
    let (x, y) = (one.with_edge(0), other.with_edge(0));
    let name = ["line", "circle", "ellipse"][kind];
    let open = !one.undecided().is_empty() || !other.undecided().is_empty();
    let agree = (x.shares_a_run, x.one_curve) == (y.shares_a_run, y.one_curve);
    *tally.entry(format!("either way {name:8} run {} {}", x.shares_a_run, if agree { "both ways" } else if open { "one way, the other refuses" } else { "one way, DIFFER" })).or_default() += 1;
    if x.shares_a_run && !x.one_curve { *tally.entry("a run and not one curve".into()).or_default() += 1; }
    if x.shares_a_run {
        // Each place of the first that the second's span holds too.
        let mut worst = 0.0_f64;
        let (t0, t1) = b.1;
        for i in 0..=400 {
            let p = a.0.eval(a.1.0 + (a.1.1 - a.1.0) * i as f64 / 400.0);
            let near = (0..=800).map(|j| { let g = b.0.eval(t0 + (t1 - t0) * j as f64 / 800.0); (g - p).norm() });
            // Within a zero of the second is on both; none stands in the band.
            let d = match &b.0 { Curve3::Line(_) => { let (p0, p1) = (b.0.eval(t0), b.0.eval(t1)); let u = (p1 - p0) / (p1 - p0).norm(); let k = (p - p0).dot(u); if k < 0.0 || k > (p1 - p0).norm() { continue; } (p - p0 - u * k).norm() }
                _ => { let _ = near; let k = b.0.param_near(p, 0.5 * (t0 + t1)).unwrap(); if k < t0 || k > t1 { continue; } (b.0.eval(k) - p).norm() } };
            worst = worst.max(d / e);
        }
        *tally.entry(format!("  a run {name:8} parts by {}", if worst <= 1.0 + 1e-6 { "at most the zero" } else { "MORE than the zero" })).or_default() += 1;
    }
}
fn line(f: &Frame, a: (f64, f64), b: (f64, f64)) -> Option<(Curve3<f64>, (f64, f64))> {
    let s = geom_brep::EdgeCurveSpec::line_between(f.at(a.0, a.1), f.at(b.0, b.1));
    Some((s.carrier.curve().clone(), (s.param_start, s.param_end)))
}

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let (what, mut rng, secs) = (arg[1].as_str(), Rng::new(arg[2].parse().unwrap()), arg[3].parse::<u64>().unwrap());
    let began = std::time::Instant::now();
    let mut tally = BTreeMap::new();
    while began.elapsed().as_secs() < secs {
        if what == "box" { over_a_box(&mut rng, &mut tally); } else { either_way(&mut rng, &mut tally); }
    }
    for (k, n) in tally { println!("  {n:8} {k}"); }
}
