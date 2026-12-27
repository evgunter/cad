#[cfg(test)]
mod shim {
    use super::*;
    pub(crate) fn all(n: &NurbsSurface<Interval>, splits: usize) -> Vec<PatchCell> {
        let Ok(c) = SpanCells::of(n) else { return vec![] };
        c.cells().iter().flat_map(|&(at, ..)| c.cut(splits, at)).collect()
    }
}

/// Charts drawn from few numbers, so that keys fall together: one key, one
/// answer.
#[test]
fn rv_one_key_one_answer() {
    use std::collections::HashMap;
    let runs: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(20000);
    let mut seen: HashMap<Vec<u64>, (String, usize, (usize, usize))> = HashMap::new();
    let (mut hits_, mut across, mut bad, mut uncert) = (0, 0, 0, 0);
    let poison = geom_core::Real::sqrt(Interval::from_f64(-1.0));
    for run in 0..runs {
        let mut r = Rng(5_000_000_011 + run as u64);
        let (p, q) = (1 + r.n(2), 1 + r.n(2));
        let mut kv = |r: &mut Rng, p: usize| {
            let spans = 1 + r.n(4);
            let mut k = vec![0.0; p + 1];
            for i in 1..=spans { let m = if i == spans { p + 1 } else { 1 + r.n(p) }; k.extend(std::iter::repeat_n(i as f64, m)); }
            KnotVector::clamped(k, p).unwrap()
        };
        let (ku, kw) = (kv(&mut r, p), kv(&mut r, q));
        let nn = ku.control_count() * kw.control_count();
        let few = r.n(3);
        let num = |r: &mut Rng| match few { 0 => r.n(2) as f64, 1 => 0.0, _ => if r.n(6) == 0 { 1.0 } else { 0.0 } };
        let wt = r.n(3);
        let bad_at = if r.n(5) == 0 { Some(r.n(nn)) } else { None };
        let zero = [0.0, -0.0][r.n(2)];
        let pts: Vec<_> = (0..nn).map(|k| { let c = [num(&mut r), num(&mut r), num(&mut r)].map(|x| Interval::from_f64(if x == 0.0 { zero } else { x }));
            if bad_at == Some(k) { Point3::new(c[0], poison, c[2]) } else { Point3::new(c[0], c[1], c[2]) } }).collect();
        let base = [1.0, 2.0, 0.5][r.n(3)];
        let ws: Vec<_> = (0..nn).map(|_| Interval::from_f64(match wt { 0 => base, _ => base * (1.0 + (r.n(3) == 0) as u8 as f64) })).collect();
        let b = |k: KnotVector| geom_core::spline::Knots::from(k).fixture_at(Interval::from_f64);
        let Ok(n) = NurbsSurface::new(b(ku), b(kw), pts, ws) else { continue };
        let Ok(c) = SpanCells::of(&n) else { continue };
        for &(at, ..) in c.cells() {
            for splits in [1usize, 4] {
                let said = format!("{:?}", c.cut(splits, at));
                if bad_at.is_some() { uncert += 1; }
                match seen.entry(c.key(splits, at)) {
                    std::collections::hash_map::Entry::Occupied(e) => { hits_ += 1; let v = e.get();
                        if v.1 != run { across += 1; }
                        if v.0 != said { bad += 1; if bad < 6 { println!("BAD run {run} at {at:?} against run {} at {:?}\n{}\n{}", v.1, v.2, &v.0[..600.min(v.0.len())], &said[..600.min(said.len())]); } } }
                    std::collections::hash_map::Entry::Vacant(e) => { e.insert((said, run, at)); }
                }
            }
        }
    }
    println!("RV key: {} keys, {hits_} hits, {across} across charts, {uncert} readings of a chart with poison, BAD {bad}", seen.len());
    assert_eq!(bad, 0);
}
