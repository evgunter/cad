// A scratch instrument, never merged: whether a box of a line pair says that no interior is met
// while a member's is and its middle's is not. Add `#[cfg(test)] mod door_draw;` to curve_pair.rs,
// make found_meeting_rows::over_a_box pub(super), and run it with N draws (and S, the seed).
#![allow(warnings)]
use super::found_meeting_rows::over_a_box;
use super::*;
use geom::*; use geom_core::*; use geom_core::k_stats::Bracket;
const E: f64 = 1e-9;
/// (answered, interior of either met, open escalations' names)
fn read<T: StoresFoot>(p: T, w: usize, at: [f64; 7], swap: bool) -> (Option<bool>, Vec<String>) {
    let q = |i: usize| if i == w { p } else { T::from_f64(at[i]) };
    let z = T::zero();
    let a = Curve3::line(Point3::new(z, q(4), q(5)), UnitVec3::squared(Vec3::new(q(6).cos(), q(6).sin(), z)));
    let b = Curve3::line(Point3::new(z, z, z), UnitVec3::squared(Vec3::new(T::one(), z, z)));
    let (sa, sb) = (Span::new(&a, (q(0), q(1))), Span::new(&b, (q(2), q(3))));
    let br = Bracket::open();
    let met = if swap { meet(&sb, &sa, Band::new(E, 10.0 * E).unwrap()) } else { meet(&sa, &sb, Band::new(E, 10.0 * E).unwrap()) };
    let log = br.finish();
    let inner = met.ok().map(|m| m.shares_a_run() || m.points.iter().any(|m| matches!(m.on_a, Hit::On { .. }) || matches!(m.on_b, Hit::On { .. })));
    (inner, log.escalations.iter().map(|e| format!("{:?}", e.source.predicate)).collect())
}
#[test]
fn door_draw() {
    let mut r = test_utils::fuzz::Rng::from_seed(std::env::var("S").map_or(1, |s| s.parse().unwrap()));
    let mut t = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for i in 0..std::env::var("N").map_or(2000, |s| s.parse().unwrap()) {
        let sg = |r: &mut test_utils::fuzz::Rng| if r.below(2) == 0 { 1.0 } else { -1.0 };
        let long = r.log_uniform(1e-2, 2.0);
        // the overlap of [-long, o] and [0, other]
        let o = r.range(-15.0, 40.0) * E;
        let other = if r.below(2) == 0 { r.log_uniform(1e-2, 2.0) } else { r.range(2.0, 60.0) * E };
        let off = if r.below(2) == 0 { 0.0 } else { r.range(-1.5, 1.5) * E };
        let turn = if r.below(2) == 0 { 0.0 } else { sg(&mut r) * r.log_uniform(1e-10, 1e-1) };
        let at = [-long, o, 0.0, other, off, 0.0, turn];
        let w = [0, 1, 1, 2, 3, 4, 6][r.below(7)];
        let h = r.log_uniform(0.1, 100.0) * E;
        for swap in [false, true] {
            let (bx, open) = over_a_box(at[w], h, |p| read(p, w, at, swap));
            let ms: Vec<_> = (0..=24).map(|k| read(at[w] - h + 2.0 * h * k as f64 / 24.0, w, at, swap)).collect();
            let mid = ms[12].0;
            let some = ms.iter().any(|m| m.0 == Some(true));
            let refuse = ms.iter().any(|m| m.0.is_none());
            if bx == Some(false) {
                let key = format!("box says none, {}: middle {:?}, some member meets {some}, some refuses {refuse}", if open.is_empty() { "SILENT" } else { "open" }, mid);
                if mid == Some(false) && some && shown < 12 { shown += 1; let mut o = open.clone(); o.sort(); o.dedup(); println!("LEAF {i} w {w} h {h:e} swap {swap} at {at:?} members {} open {o:?}", ms.iter().map(|m| match m.0 { None => '?', Some(true) => 'M', _ => '.' }).collect::<String>()); }
                *t.entry(key).or_default() += 1;
            } else { *t.entry(format!("box {bx:?}")).or_default() += 1; }
        }
    }
    for (k, v) in t { println!("{v:7} {k}"); }
}
