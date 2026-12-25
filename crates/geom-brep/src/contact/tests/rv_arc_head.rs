//! Review probe, this head alone: the forms, and boxes.
#![allow(clippy::pedantic, clippy::all, dead_code)]
use super::rv_arc_common::*;
use super::rv_cuts::{strips, twisted, verdict};
use super::*;

fn seed() -> u64 { std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1) }

fn value(b: &Bern<f64>, x: f64) -> f64 {
    let n = b.0.len() - 1;
    (0..=n).map(|k| {
        let binom = (0..k).fold(1.0, |a, i| a * (n - i) as f64 / (i + 1) as f64);
        binom * b.0[k] * x.powi(k as i32) * (1.0 - x).powi((n - k) as i32)
    }).sum()
}

/// Claim 1: each form along the edge is the chart's own at the same point of
/// the arc, by one positive factor to its degree, the place found by
/// bisection on the chart.
#[test]
fn rv_forms_are_the_walls_own() {
    let mut rng = test_utils::fuzz::pinned("rv_forms", seed());
    let (mut n, mut worst, mut worst_factor, mut unheld) = (0, 0.0_f64, 0.0_f64, 0);
    for case in 0..2500 {
        let arcs = 1 + rng.below(5);
        let each = if rng.below(4) == 0 { rng.range(2.9, 3.1) } else { rng.log_uniform(1e-3, 3.0) };
        let angle = (each * arcs as f64).min(6.0);
        let mut w = draw(&mut rng, angle, 0.7, arcs, 0.0);
        w.turn = [0.2, 1.4];
        let s = w.at(1.0, 0.0);
        let Some(h) = rv_held(&w, &s, (0.0, angle)) else { unheld += 1; continue };
        let row = PosedRow::of(s.spline_chart().unwrap(), h.pcurve(), (0.0, angle), band()).unwrap().unwrap();
        let j = rng.below(arcs);
        let (j0, j1) = (angle * j as f64 / arcs as f64, angle * (j + 1) as f64 / arcs as f64);
        let cut = |rng: &mut test_utils::fuzz::Rng| j0 + (j1 - j0) * rng.range(0.0, 1.0);
        let (x, y) = (cut(&mut rng), cut(&mut rng));
        let (x, y) = (x.min(y), x.max(y));
        let at = [(rng.below(3) > 0).then_some(x), (rng.below(3) > 0).then_some(y)];
        let (a, b) = (at[0].unwrap_or(j0), at[1].unwrap_or(j1));
        if b - a < 1e-3 * (j1 - j0) { continue; }
        let stretch = Stretch { ends: (a, b), parts: vec![Part { span: j, ends: at.map(|t| t.map(|t| row.place(j, t).at)), bend: row.bend(j, at) }], open: false };
        let leaves = stretch.restrict_vec(0, &row.leaves[j]);
        let weight = stretch.restrict(0, &row.weights[j]);
        let (mid, tau) = (0.5 * (a + b), ((b - a) / 4.0).tan());
        let carrier = unit_arc(1.0);
        let (piece, _) = conic_piece(carrier.conic().unwrap(), (a, b));
        let posed = Surface::Nurbs(std::sync::Arc::new(row.row.chart.clone()));
        let plain = W { pose: [false; 2], ..w.clone() };
        // How far the factor's root is from one all along.
        for i in 0..=6 {
            let y = f64::from(i) / 6.0;
            let t = mid + 2.0 * (tau * (2.0 * y - 1.0)).atan();
            let (u, _) = plain.uv(&posed, t);
            let sigma = (u * arcs as f64 - j as f64).clamp(0.0, 1.0);
            // The edge.
            let q = value(&piece.q, y);
            let on = [value(&piece.x[0], y) / q - t.cos(), value(&piece.x[1], y) / q - t.sin()];
            let tan = [value(&piece.d[0], y) / q + t.sin(), value(&piece.d[1], y) / q - t.cos()];
            // The wall.
            let whole = row.weights[j].at(sigma);
            let own = [0, 1, 2].map(|k| value(&row.leaves[j][k], sigma));
            let got = [0, 1, 2].map(|k| value(&leaves[k], y));
            let f_w = value(&weight, y) / whole;
            let big = own.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
            assert!(f_w > 0.0, "a factor of no sign: {case} {f_w}");
            let err = (0..3).map(|k| (got[k] / f_w.powi(2) - own[k]).abs() / big).fold(0.0, f64::max)
                .max(on[0].abs()).max(on[1].abs()).max(tan[0].abs()).max(tan[1].abs());
            worst = worst.max(err);
            worst_factor = worst_factor.max(f_w.max(1.0 / f_w));
            if err > 1e-8 { println!("FORM case {case} err {err:e} at {at:?} j {j} {w:?}"); }
            n += 1;
        }
    }
    println!("FORMS {n} points, worst {worst:e}, factors to {worst_factor:e}, unheld {unheld}");
    assert!(worst < 1e-8);
}

/// Reads over `r`, each wall turned on by `more[k]`, on images stated at one.
fn stated<T: Decide>(pair: [&W; 2], r: T, more: [T; 2]) -> Option<Option<Result<Contact<T>, Indeterminate>>> {
    let span = (T::zero(), c(pair[0].angle));
    let walls = [0, 1].map(|k| {
        let w = pair[k];
        let h = rv_held(w, &w.at::<f64>(1.0, 0.0), (0.0, w.angle))?;
        let crate::Pcurve::IsoArc { g0, gd, t0, angle, breaks, ends, .. } = h.pcurve() else { return None };
        let crate::Pcurve::IsoLine { line, .. } = crate::Pcurve::iso_row(T::zero(), (T::zero(), T::zero()), span) else { return None };
        let image = crate::Pcurve::IsoArc { line, g0: c(*g0), gd: c(*gd), t0: c(*t0), angle: c(*angle), breaks: breaks.clone(), ends: ends.iter().map(|&w| c(w)).collect() };
        Some((w.at::<T>(r, more[k]), image))
    });
    let [Some(a), Some(b)] = walls else { return None };
    let carrier = unit_arc(r);
    let edge = EdgeSpans::of(&carrier, span).unwrap();
    let rows = [a, b].map(|(s, i)| PosedRow::of(s.spline_chart().unwrap(), &i, span, band()));
    let [Some(Ok(x)), Some(Ok(y))] = rows else { return Some(None) };
    Some(Some(net_pieces(&edge, &x, Partner::Row(&y), span, band()).and_then(|cover| decide_cover(cover, unit_arms(), None, band()))))
}

/// Claim 4: a class given over a box is every member's.
#[test]
fn rv_a_boxs_class_is_every_members() {
    let mut rng = test_utils::fuzz::pinned("rv_boxes", seed());
    let zero = band().zero();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let start = std::time::Instant::now();
    let mut bad = 0;
    for case in 0..400 {
        if start.elapsed().as_secs() > 50 { println!("STOPPED at {case}"); break; }
        let angle = rng.log_uniform(0.05, 3.0);
        let least = (angle / 2.6).ceil() as usize;
        let (a, b) = (least + rng.below(2), least + rng.below(2));
        let base = rng.range(-3.1, 3.1);
        let one = draw(&mut rng, angle, base, a, 0.0);
        let mut two = draw(&mut rng, angle, base, b, 0.0);
        let width = rng.log_uniform(1e-9, 1e-1);
        let off = match rng.below(5) { 0 | 1 => 0.0, 2 => width * rng.range(-3.0, 3.0), 3 => rng.range(-1.0, 1.0), _ => rng.range(-5.0, 5.0) * zero };
        two.turn = if rng.below(4) == 0 { [base + off, base + off + rng.range(-0.3, 0.3)] } else { [base + off; 2] };
        // 0 the size, 1 both turned together, 2 one turned, 3 both apart.
        let mode = rng.below(4);
        fn moved<T: Decide>(mode: usize, x: T) -> (T, [T; 2]) {
            let z = T::zero();
            let d = x - T::one();
            match mode { 0 => (x, [z, z]), 1 => (T::one(), [d, d]), 2 => (T::one(), [z, d]), _ => (T::one(), [d, z - d]) }
        }
        let got = over_one(width, |x| { let (r, m) = moved(mode, x); stated([&one, &two], r, m).map(|g| name(&g).to_owned()) });
        let Some(got) = got else { continue };
        *seen.entry(format!("m{mode}:{got}")).or_default() += 1;
        if got == "undecided" { continue; }
        for i in 0..=8 {
            let x = 1.0 + width * (f64::from(i) / 4.0 - 1.0);
            let (r, m) = moved::<f64>(mode, x);
            let s = [one.at(1.0, m[0]), two.at(1.0, m[1])];
            let _ = r;
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for k in 1..25 { let y = sines([&one, &two], &s, angle * f64::from(k) / 25.0)[1]; lo = lo.min(y); hi = hi.max(y); }
            let wrong = match &*got {
                "touch" => lo < -zero * 1.001 || hi > zero * 1.001,
                "pos" => lo < -zero, "neg" => hi > zero,
                "mixed" => lo > zero || hi < -zero || (hi < zero && lo > -zero),
                _ => false,
            };
            if wrong { bad += 1; println!("BOXWRONG case {case} mode {mode} width {width:e} {got} member {x} [{lo:e},{hi:e}] {one:?} {two:?}"); break; }
        }
    }
    println!("BOXES {seen:?} bad {bad} in {:?}", start.elapsed());
    assert_eq!(bad, 0);
}

/// A pair of arcs' walls over `ends`, along images stated at `f64`.
fn arcs_over<T: Decide>(pair: [&W; 2], ends: (T, T)) -> Option<Result<Contact<T>, Indeterminate>> {
    let walls = [0, 1].map(|k| {
        let w = pair[k];
        let h = rv_held(w, &w.at::<f64>(1.0, 0.0), (0.0, w.angle))?;
        let crate::Pcurve::IsoArc { g0, gd, t0, angle, breaks, ends: joints, .. } = h.pcurve() else { return None };
        let crate::Pcurve::IsoLine { line, .. } = crate::Pcurve::iso_row(T::zero(), (T::zero(), T::zero()), (T::zero(), T::one())) else { return None };
        let image = crate::Pcurve::IsoArc { line, g0: c(*g0), gd: c(*gd), t0: c(*t0), angle: c(*angle), breaks: breaks.clone(), ends: joints.iter().map(|&w| c(w)).collect() };
        Some((w.at::<T>(T::one(), T::zero()), image))
    });
    let [Some(a), Some(b)] = walls else { return None };
    covered([&a, &b], &unit_arc(T::one()), ends)
}

fn covered<T: Decide>(walls: [&(Surface<T>, crate::Pcurve<T>); 2], carrier: &Curve3<T>, ends: (T, T)) -> Option<Result<Contact<T>, Indeterminate>> {
    let edge = EdgeSpans::of(carrier, ends)?;
    let rows = walls.map(|(s, i)| PosedRow::of(s.spline_chart().unwrap(), i, ends, band()));
    let [Some(Ok(x)), Some(Ok(y))] = rows else { return None };
    Some(net_pieces(&edge, &x, Partner::Row(&y), ends, band()).and_then(|cover| decide_cover(cover, unit_arms(), None, band())))
}

/// Over a box whose edge ends slide by its width across joints of both
/// walls: a class given is the one every member has, known by construction.
#[test]
fn rv_boxed_cuts() {
    let mut rng = test_utils::fuzz::pinned("rv_boxed_cuts", seed());
    let e = band().zero();
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    let start = std::time::Instant::now();
    let mut n = 0;
    let kind_only = std::env::var("RV_KIND").unwrap_or_default();
    // A small session: a proof not found is a class not read, and never a wrong one.
    fn small<R>(width: f64, f: impl FnOnce(Boxed) -> R) -> R {
        let budget = geom_core::SymBudget { max_terms: 64, max_degree: 8 };
        let (lo, hi) = (1.0 - width, 1.0 + width);
        geom_core::sym::with_session(budget, || f(geom_core::Sym::param_over(geom_core::ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi))).0
    }
    while start.elapsed().as_secs() < 45 && n < 1500 {
        n += 1;
        let width = if rng.below(6) == 0 { 0.0 } else { rng.log_uniform(1e-12, 1e-3) };
        let off = match rng.below(3) { 0 => 0.0, 1 => rng.range(1.2e-8, 1e-6), _ => -rng.range(1.2e-8, 1e-6) };
        let past = if rng.below(2) == 0 { 0.0 } else { rng.range(-3.0, 3.0) * e };
        let last = rng.below(2) == 0;
        let near = |rng: &mut test_utils::fuzz::Rng, at: f64| at + if rng.below(2) == 0 { 0.0 } else { rng.range(-2.0, 2.0) * e };
        let (truth, got, kind);
        if kind_only == "arc" {
            kind = "arc";
            let base = rng.range(-3.1, 3.1);
            let mut one = draw(&mut rng, 1.0, base, 2, 0.0);
            let mut two = { let n = [2, 4][rng.below(2)]; draw(&mut rng, 1.0, base, n, 0.0) };
            for w in [&mut one, &mut two] { w.pose = [false; 2]; w.leave[1] = 1.0 * w.leave[1]; }
            two.turn = [base + off; 2];
            // The end is spelled another way than the joint.
            let read = small(width, |x| {
                let at = (x - Boxed::one()) + c(0.5 + past);
                name(&arcs_over([&one, &two], if last { (Boxed::zero(), at) } else { (at, Boxed::one()) })).to_owned()
            });
            got = read;
            let s = [one.at::<f64>(1.0, 0.0), two.at(1.0, 0.0)];
            let y = sines([&one, &two], &s, 0.31)[1];
            truth = if off == 0.0 { "touch" } else if y > 0.0 { "pos" } else { "neg" };
        } else {
            kind = "line";
            let rate = rng.log_uniform(1.0, 300.0);
            let place = 0.5;
            let mut k = |rng: &mut test_utils::fuzz::Rng| (0..rng.below(4)).map(|_| near(rng, place)).collect::<Vec<_>>();
            let (a, b) = (k(&mut rng), k(&mut rng));
            let mk = |x: &[f64], y: &[f64]| [twisted(x, (place, rate), 0.0, 1.0, 0.5), twisted(y, (place, rate), off, -1.0, -0.5)];
            truth = strips(&mk(&[], &[]), (0.0, 1.0));
            let pair = mk(&a, &b);
            let whole = rng.below(2) == 0;
            got = small(width, |x| {
                let at = (x - Boxed::one()) + c(place + past);
                let ends = if whole { (Boxed::zero(), x * c(0.9)) } else if last { (Boxed::zero(), at) } else { (at, Boxed::one()) };
                let walls = [0, 1].map(|k| (pair[k].surface::<Boxed>(), crate::Pcurve::iso_row(Boxed::zero(), ends, ends)));
                name(&covered([&walls[0], &walls[1]], &line([0.0; 3], [1.0, 0.0, 0.0]), ends)).to_owned()
            });
        }
        let v = verdict(truth, &got);
        let w = if width == 0.0 { "0" } else if width < 1e-9 { "<e" } else if width < 1e-8 { "in" } else { ">" };
        *seen.entry(format!("{kind} {w} {v}")).or_default() += 1;
        if v == "WRONG" { println!("BOXCUT {kind} width {width:e} past {:.2} off {off:e} last {last} truth {truth} got {got}", past / e); }
    }
    println!("BOXCUTS {n} {seen:?}");
}
