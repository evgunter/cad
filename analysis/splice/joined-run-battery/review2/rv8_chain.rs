//! A record carried through a second, a third and a fourth union, in every order, the scene sheared so that its walls lean at any sine.
use crate::Body;
use crate::test_support_fixtures as fx;
use geom_core::{Point3, Tol};
type Solid = (Vec<(f64, f64)>, f64, f64);
fn rect(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Solid { (vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z.0, z.1) }
fn dia(x: f64, z: (f64, f64)) -> Solid { (vec![(x + 0.15, 0.8), (x, 1.0), (x - 0.15, 0.8), (x, 0.6)], z.0, z.1) }
/// The stretches in `y` a plan holds at `x`, off its corners.
fn at_x(plan: &[(f64, f64)], x: f64) -> Vec<(f64, f64)> {
    let mut ys = vec![];
    for i in 0..plan.len() { let (a, b) = (plan[i], plan[(i + 1) % plan.len()]); if (a.0 > x) != (b.0 > x) { ys.push(a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)); } }
    ys.sort_by(f64::total_cmp);
    ys.chunks(2).map(|c| (c[0], c[1])).collect()
}
/// The volume of the union, by layers and midpoints: every plan is made of straight pieces over a grid of 0.05.
fn volume(members: &[(Solid, Option<Solid>)]) -> f64 {
    let mut zs: Vec<f64> = members.iter().flat_map(|(s, c)| [Some(s), c.as_ref()].into_iter().flatten().flat_map(|s| [s.1, s.2]).collect::<Vec<_>>()).collect();
    zs.sort_by(f64::total_cmp);
    let dx = 0.0025;
    let mut total = 0.0;
    for w in zs.windows(2) {
        if w[1] - w[0] < 1e-12 { continue; }
        let z = 0.5 * (w[0] + w[1]);
        let mut area = 0.0;
        for k in 0..2400 { let x = -1.5 + dx * (f64::from(k) + 0.5);
            let mut on: Vec<(f64, f64)> = vec![];
            for (s, c) in members { if z < s.1 || z > s.2 { continue; }
                let gone = c.as_ref().filter(|c| z > c.1 && z < c.2).map_or(vec![], |c| at_x(&c.0, x));
                for (lo, hi) in at_x(&s.0, x) { let mut lo = lo; for g in &gone { if g.1 <= lo || g.0 >= hi { continue; } if g.0 > lo { on.push((lo, g.0)); } lo = g.1; } if lo < hi { on.push((lo, hi)); } } }
            on.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut top = f64::NEG_INFINITY;
            for (lo, hi) in on { area += (hi - lo.max(top)).max(0.0) * dx; top = top.max(hi); } }
        total += area * (w[1] - w[0]);
    }
    total
}
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 { return vec![vec![]]; }
    orders(n - 1).into_iter().flat_map(|o| (0..n).map(move |k| { let mut o = o.clone(); o.insert(k, n - 1); o })).collect()
}
#[test]
fn rv8_chain() {
    let tol = Tol::witness();
    let every = std::env::var("RV_EVERY").map_or(1, |s| s.parse::<usize>().unwrap());
    let plate = (rect((0.0, 3.0), (0.0, 2.0), (0.0, 2.0)), Some((vec![(-1.0, -1.0), (2.0, -1.0), (2.0, 1.0), (1.0, 1.0), (1.0, 1.5), (-1.0, 1.5)], 1.0, 3.0)));
    let one = |s: Solid| (s, None);
    let m = || one(rect((-0.5, 1.3), (1.0, 1.6), (0.5, 2.7)));
    let t = |x| one(rect(x, (-1.0, 3.0), (0.5, 3.0)));
    let (low, on) = ((0.47, 1.03), (1.0, 1.4));
    let scenes: Vec<(&str, Vec<(Solid, Option<Solid>)>)> = vec![
        ("far", vec![plate.clone(), m(), t((0.4, 0.6)), one(dia(1.6, low))]),
        ("near", vec![plate.clone(), m(), t((0.2, 0.4)), one(dia(0.75, low))]),
        ("far-on-top", vec![plate.clone(), m(), t((0.4, 0.6)), one(dia(1.6, on))]),
        ("near-on-top", vec![plate.clone(), m(), t((0.2, 0.4)), one(dia(0.75, on))]),
        ("at-the-corner", vec![plate.clone(), m(), t((0.4, 0.6)), one(dia(1.0, low))]),
        ("two-diamonds", vec![plate.clone(), m(), one(dia(1.6, low)), one(dia(0.75, on))]),
        ("at-the-walls-end", vec![plate.clone(), m(), t((0.2, 0.4)), one(dia(1.3, low))]),
        ("at-the-other-end", vec![plate.clone(), m(), t((0.2, 0.4)), one(dia(-0.5, low))]),
        ("beside-the-bar", vec![plate.clone(), m(), t((0.2, 0.4)), one(dia(0.4, low))]),
        ("twice", vec![plate.clone(), one(rect((-0.5, 0.7), (1.0, 1.6), (0.5, 2.7))), one(rect((0.6, 1.3), (1.0, 1.6), (0.5, 2.7))), t((0.2, 0.4)), one(dia(0.75, low))]),
    ];
    if let Ok(short) = std::env::var("RV_SHORT") { let _ = short; }
    let mut jobs = vec![];
    for (k, (_, of)) in scenes.iter().enumerate() { for sine in [1.0, 0.5, 0.25, 0.21, 0.19, 0.15, 0.1, 0.05, 0.02] { if std::env::var("RV_SINES").is_ok_and(|w| !w.split(',').any(|q| q.parse::<f64>() == Ok(sine))) { continue; } for lean in [1.0, -1.0] { if sine == 1.0 && lean < 0.0 { continue; }
        for (j, order) in orders(of.len()).into_iter().enumerate() { if of.len() < 5 || j % every == 0 { if std::env::var("RV_ORDER").is_ok_and(|w| w != format!("{} {lean} {order:?}", scenes[k].0)) { continue; } jobs.push((k, sine, lean, order)); } } } } }
    // `RV_LESS`: the last member is cut away, not joined.
    let less = std::env::var("RV_LESS").is_ok();
    let own: Vec<Vec<f64>> = scenes.iter().map(|(_, of)| of.iter().map(|m| volume(std::slice::from_ref(m))).collect()).collect();
    let owed: Vec<f64> = scenes.iter().map(|(_, of)| volume(of)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| while let Some((k, sine, lean, order)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
        let (name, of) = &scenes[*k];
        let c: f64 = lean * f64::sqrt(1.0 - sine * sine) / sine;
        // `RV_SIDE`: how far the walls lean along the seam, for each unit they lean across it.
        let side = std::env::var("RV_SIDE").map_or(0.0, |s| s.parse::<f64>().unwrap());
        let (c, d) = { let whole = f64::sqrt(1.0 - sine * sine) / sine; let turn = f64::hypot(1.0, side); (lean * whole / turn, whole * side / turn) };
        let zero = geom_core::Band::linear(tol).unwrap().zero();
        let short = std::env::var("RV_SHORT").ok().map(|s| s.parse::<f64>().unwrap());
        let solid = |s: &Solid| { let mut s = s.clone(); if let Some(len) = short && s.0.len() == 4 && s.0[0].1 == 0.8 { s.2 = 1.0 + len * sine * zero; } let s = &s; let mut b = Body::<f64>::new();
            fx::prism_ops(&mut b, &s.0, (s.1, s.2), |x, y, z| Point3::new(x + d * (z - 1.0), y + c * (z - 1.0), z), fx::FaceGeometry::Certified, tol);
            fx::describe_as_intersections(&mut b, tol); if std::env::var("RV_CUB").is_ok() { splines(&mut b, tol); } crate::finish(crate::Built::of(b), tol).map_err(|e| format!("fixture {e:?}")) };
        let member = |i: usize| -> Result<crate::AtRestBody<f64>, String> { let x = solid(&of[i].0)?; match &of[i].1 { None => Ok(x), Some(cut) => match crate::subtract(&x, &solid(cut)?, tol) { Ok(crate::BooleanResult::Body(g)) => Ok(g.body), o => Err(format!("fixture {:?}", o.err())) } } };
        let run = || -> Result<f64, String> {
            let mut at = member(order[0])?;
            for (step, &i) in order.iter().enumerate().skip(1) { let tool = member(i)?; let got = if less && step + 1 == order.len() { crate::subtract(&at, &tool, tol) } else { crate::union(&at, &tool, tol) }; at = match got { Ok(crate::BooleanResult::Body(g)) => g.body, o => return Err(format!("step {step}: {:?}", o.err())) }; }
            crate::mass_properties(&at, tol, crate::test_support::resolution(1e-6)).ok().and_then(|m| m.met().ok().map(|m| m.volume)).ok_or_else(|| "no volume".into())
        };
        let said = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) { Err(_) => "PANIC".to_owned(), Ok(Ok(v)) => if { let owed = owed[*k] - if less { own[*k][*order.last().unwrap()] } else { 0.0 }; (v - owed).abs() < if short.is_some() { 2e-2 } else { 2e-5 } } { "right".into() } else { format!("WRONG {v} owed {}", owed[*k]) }, Ok(Err(e)) => format!("refused {}", e.chars().take(330).collect::<String>()) };
        println!("BAT {name} {sine} {lean} {order:?}: {said}");
    }); });
}

/// Each edge that runs along the seam stated as the same line on a cubic.
fn splines(a: &mut Body<f64>, tol: Tol) {
    let e = geom_core::Vec3::new(1.0, 0.0, 0.0);
    let of: Vec<_> = a.edges().map(|(k, _)| k).filter(|&k| { let c = a.proven_edge(k).certified().unwrap(); let (t0, t1) = c.params(); let d = c.carrier().eval(t1) - c.carrier().eval(t0); d.norm() > 0.2 && d.normalize().dot(e).abs() > 0.99999 }).collect();
    if !of.is_empty() { super::rv3_bars::state_as_cubics_of(a, e, tol, of.len()); }
}
