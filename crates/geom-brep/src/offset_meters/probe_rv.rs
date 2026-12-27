//! Review probe: a span cell's cut encloses the chart, on random splines.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, warnings)]
use super::*;
use geom::surfaces::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Bounds as _, Interval, Point3, Real as _};

pub(crate) struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f64 { (self.u() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    pub fn n(&mut self, n: usize) -> usize { (self.u() % n as u64) as usize }
}

pub(crate) fn knots(r: &mut Rng, p: usize, spans: usize, scale: f64) -> KnotVector {
    let mut k = vec![0.0; p + 1];
    let mut t = 0.0;
    for i in 0..spans {
        t += scale * 10f64.powf(r.r(-1.0, 0.5));
        let m = if i + 1 == spans { p + 1 } else { 1 + r.n(p) };
        k.extend(std::iter::repeat_n(t, m));
    }
    KnotVector::clamped(k, p).unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum W { Ones, Equal(f64), Unlike, AlongOne, Some }

pub(crate) fn chart(r: &mut Rng, maxd: usize, boxes: bool) -> (NurbsSurface<Interval>, String, W) {
    let (p, q) = (1 + r.n(maxd), 1 + r.n(maxd));
    let ks = 10f64.powf(r.r(-3.0, 3.0));
    let (su, sv) = (1 + r.n(3), 1 + r.n(3));
    let ku = knots(r, p, su, ks);
    let kv = knots(r, q, sv, 1.0);
    let (nu, nv) = (ku.control_count(), kv.control_count());
    let scale = 10f64.powf(r.r(-3.0, 3.0));
    let far = if r.n(3) == 0 { 1e3 * scale } else { 0.0 };
    let w = match r.n(7) { 0 | 1 => W::Ones, 2 => W::Equal(1e140), 3 => W::Equal(3.7e-140), 4 => W::Unlike, 5 => W::AlongOne, _ => W::Some };
    let mild = r.n(2) == 0;
    let half = if boxes { scale * 10f64.powf(r.r(-9.0, -2.0)) } else { 0.0 };
    let collapse = r.n(6) == 0;
    let mut pts = vec![]; let mut ws = vec![];
    let first = [r.r(-1.,1.), r.r(-1.,1.), 0.0];
    for i in 0..nu { for j in 0..nv {
        let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
        let mut c = if mild { [x + r.r(-0.1, 0.1)/nu as f64, y + r.r(-0.1,0.1)/nv as f64, 0.2 * r.r(-1.0, 1.0)] }
            else { [r.r(-1.,1.), r.r(-1.,1.), r.r(-1.,1.)] };
        if collapse && i == 0 { c = first; }
        let c = c.map(|c| { let c = far + scale * c; if half == 0.0 { Interval::from_f64(c) } else { Interval::from_bounds(c - half * 0.5, c + half) } });
        pts.push(Point3::new(c[0], c[1], c[2]));
        ws.push(match w { W::Ones => 1.0, W::Equal(x) => x, W::Unlike => 10f64.powf(r.r(-1.5, 1.5)),
            W::AlongOne => 1.0 + (i as f64 * 1.7).sin() * 0.7, W::Some => if (i, j) == (nu - 1, nv - 1) { 2.5 } else { 1.25 } });
    }}
    let what = format!("({p},{q}) spans {su}x{sv} scale {scale:.1e} far {far:.1e} half {half:.1e} mild {mild} collapse {collapse} {w:?}");
    let b = |k: KnotVector| geom_core::spline::Knots::from(k).fixture_at(Interval::from_f64);
    let n = NurbsSurface::new(b(ku), b(kv), pts, ws.into_iter().map(Interval::from_f64).collect::<Vec<_>>()).unwrap();
    (n, what, w)
}

fn hits(a: Interval, b: Interval) -> bool {
    match (a.ends(), b.ends()) { (Some(a), Some(b)) => a.lo() <= b.hi() && b.lo() <= a.hi(), _ => true }
}
fn ball_holds(b: &crate::patch_bound::Ball, x: [Interval; 3]) -> bool {
    if b.reach.is_nan() { return true; }
    let d = std::array::from_fn::<_, 3, _>(|k| x[k] - b.centre[k]);
    let n = geom_core::Real::sqrt(geom_core::interval::norm_sq(&d));
    n.ends().map_or(true, |e| e.lo() <= b.reach)
}

/// Every cell of every cut against samples in its closure, interval `ders`.
#[test]
fn rv_cells_enclose() {
    let runs: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let seed: u64 = std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let (mut bad, mut cells_n, mut samples, mut curv, mut equal_native) = (0, 0u64, 0u64, 0u64, 0);
    for run in 0..runs {
        let mut r = Rng(seed.wrapping_mul(1_000_003) + run as u64);
        let (n, what, w) = chart(&mut r, if run % 10 == 0 { 7 } else { 4 }, run % 2 == 1);
        for splits in [1usize, 2, 4, 16] {
            if splits == 16 && run % 4 != 0 { continue; }
            let cells = shim::all(&n, splits);
            for cell in &cells {
                cells_n += 1;
                if w == W::Ones { equal_native += 1; }
                let kap = cell_curvature(cell);
                for s in 0..3 {
                    let at = |r: &mut Rng, (lo, hi): (f64, f64)| match r.n(4) { 0 => lo + (hi-lo)*1e-9, 1 => hi - (hi-lo)*1e-9, _ => (lo + (hi - lo) * r.f()).clamp(lo, hi) };
                    let (u, v) = (at(&mut r, cell.u), at(&mut r, cell.v));
                    if !(u > cell.u.0 && u < cell.u.1 && v > cell.v.0 && v < cell.v.1) { continue; }
                    let j = n.ders(Interval::from_f64(u), Interval::from_f64(v));
                    samples += 1;
                    let mut fail = |m: String| { bad += 1; if bad < 30 { println!("BAD run {run} {what} splits {splits} at ({u},{v}): {m}"); } };
                    let got = [j.du, j.dv, j.duu, j.duv, j.dvv].map(|d| d.to_array());
                    for (k, (g, b)) in got.iter().zip([cell.s_u, cell.s_v, cell.s_uu, cell.s_uv, cell.s_vv]).enumerate() {
                        for c in 0..3 { if !hits(g[c], b[c]) { fail(format!("partial {k} coord {c}: {:?} not in {:?}", g[c], b[c])); } }
                        if !ball_holds(&cell.balls[k], *g) { fail(format!("ball {k}")); }
                    }
                    let nrm = |x: &[Interval; 3]| geom_core::Real::sqrt(geom_core::interval::norm_sq(x)).ends();
                    if let Some(e) = nrm(&got[0]) { if e.lo() > cell.s_u_sup { fail("su sup".into()); } }
                    if let Some(e) = nrm(&got[1]) { if e.lo() > cell.s_v_sup { fail("sv sup".into()); } }
                    let m = geom_core::interval::cross(&got[0], &got[1]);
                    if let Some(e) = nrm(&m) {
                        if e.lo() > cell.m_sup { fail(format!("m sup {} < {}", cell.m_sup, e.lo())); }
                        if e.hi() < cell.m_inf { fail(format!("m inf {} > {}", cell.m_inf, e.hi())); }
                        // the curvature at the point, in f64, against the cell's range
                        if let Some((lo, hi)) = kap {
                            let f = |x: [Interval; 3]| x.map(|c| c.ends().map_or(f64::NAN, |e| 0.5 * (e.lo() + e.hi())));
                            let d = |a: [f64; 3], b: [f64; 3]| a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
                            let g = got.map(f);
                            let mm = f(m); let l = d(mm, mm).sqrt();
                            if n.control().iter().all(|p| p.x.ends().is_some_and(|e| e.point().is_some())) && l > 1e-6 * d(g[0],g[0]).sqrt() * d(g[1],g[1]).sqrt() {
                                curv += 1;
                                let nn = mm.map(|x| x / l);
                                let (e_, f_, g_) = (d(g[0],g[0]), d(g[0],g[1]), d(g[1],g[1]));
                                let (l_, m_, n_) = (d(g[2],nn), d(g[3],nn), d(g[4],nn));
                                let det = l * l;
                                let h = (e_*n_ - 2.0*f_*m_ + g_*l_)/(2.0*det); let k = (l_*n_ - m_*m_)/det;
                                let root = (h*h - k).max(0.0).sqrt();
                                let tol = 1e-5 * (h.abs() + root) + 1e-12;
                                if h + root > hi + tol || h - root < lo - tol { fail(format!("curvature [{},{}] not in [{lo},{hi}]", h-root, h+root)); }
                            }
                        }
                    }
                    let _ = s;
                }
            }
        }
    }
    println!("RV cells: {cells_n} cells, {samples} samples, {curv} curvatures, {equal_native} cells of weights one, BAD {bad}");
    assert_eq!(bad, 0);
}

/// The turn over random windows, one line each, to set two trees side by side.
#[test]
fn rv_turns() {
    let runs: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    for run in 0..runs {
        let mut r = Rng(77_000_003 + run as u64);
        let (n, what, w) = chart(&mut r, 4, run % 4 == 3);
        let (ku, kv) = (n.knots_u_f64_interim().domain(), n.knots_v_f64_interim().domain());
        let win = |r: &mut Rng, (a, b): (f64, f64)| { let l = 10f64.powf(r.r(-3.0, -0.3)) * (b - a); let s = r.r(a, b - l); [s, s + l] };
        let ([a, b], [c, d]) = (win(&mut r, ku), win(&mut r, kv));
        for res in [CellResolution::Span, CellResolution::Quarters, CellResolution::Eighths] {
            let t = window_normal_turn(&n, &[[a, b, c, d]], res);
            println!("TURN {run} {res:?} {w:?} {:?}", t);
        }
        let p = n.eval(Interval::from_f64(a), Interval::from_f64(c)).to_array().map(|x| x.ends().unwrap());
        let size = (ku.1 - ku.0).max(1e-300); let _ = size;
        for (name, cells) in [("span", ChartArmCells::beside_edge(&n, CellResolution::Span)), ("own", ChartArmCells::at_own_count(&n))] {
            let arm = cells.and_then(|c| c.arm_outward(p, 0.0, geom_core::Bounds::ends(Interval::from_f64(1e4)).unwrap()));
            println!("ARM {run} {name} {w:?} {arm:?} | {what}");
        }
    }
}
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
