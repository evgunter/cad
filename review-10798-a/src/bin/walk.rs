//! Claims 3, 4, 9: `meet` on random spline pairs against a sampled search
//! of its own. One line a case, so two trees' runs diff.
use geom::{Curve3, NurbsCurve3};
use geom_brep::curve_pair::{Hit, MeetingKind, Span, meet};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Point3, UnitVec3, Vec3};
use std::sync::Arc;
use test_utils::fuzz::Rng;

type C = Curve3<f64>;
fn spline(p: usize, breaks: Vec<f64>, pts: Vec<Point3<f64>>, w: Vec<f64>) -> C {
    let mut k = vec![breaks[0]; p]; k.extend(&breaks); k.extend(vec![breaks[breaks.len() - 1]; p]);
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(k, p).unwrap(), pts, w).unwrap()))
}
/// A random spline near the unit box, uneven where `uneven`.
fn random(r: &mut Rng, planar: bool, uneven: bool) -> C {
    let p = 2 + r.below(3);
    let spans = 1 + r.below(5);
    let mut b = vec![0.0]; for _ in 0..spans { b.push(b[b.len() - 1] + if uneven { r.log_uniform(0.01, 10.0) } else { r.range(0.5, 1.5) }); }
    let n = spans + p;
    let mut at = [r.range(-1.0, 0.0), r.range(-0.5, 0.5), 0.0];
    let dir = r.range(-0.6, 0.6);
    let pts = (0..n).map(|_| { let s = if uneven { r.log_uniform(3e-4, 0.8) } else { r.range(0.1, 0.5) }; let a = dir + r.range(-0.9, 0.9);
        let q = Point3::new(at[0], at[1], at[2]); at[0] += s * a.cos(); at[1] += s * a.sin(); if !planar { at[2] += s * r.range(-0.4, 0.4); } q }).collect();
    let w = (0..n).map(|_| if uneven { r.log_uniform(0.05, 20.0) } else { r.range(0.6, 1.6) }).collect();
    spline(p, b, pts, w)
}
fn moved(c: &C, f: impl Fn(Point3<f64>) -> Point3<f64>) -> C {
    let Curve3::Nurbs(n) = c else { panic!() };
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(n.knot_values().clone(), n.control().iter().map(|&q| f(q)).collect(), n.weights().to_vec()).unwrap()))
}
/// `(b cosh t, b sinh t, lift)`, one quadratic on powers of four.
fn hyperbola(b: f64, n: i32, lift: f64) -> C {
    let breaks: Vec<f64> = (0..=n).map(|i| 2.0_f64.powi(2 * i - n)).collect();
    let mut f = vec![breaks[0]; 2]; f.extend(&breaks); f.extend(vec![breaks[breaks.len() - 1]; 2]);
    let (pts, w) = f[1..f.len() - 1].windows(2).map(|w| { let (pq, s) = (w[0] * w[1], w[0] + w[1]); (Point3::new(b * (pq + 1.0) / s, b * (pq - 1.0) / s, lift), s / 2.0) }).unzip();
    spline(2, breaks, pts, w)
}
const NAMES: [&str; 9] = ["planar", "through", "uneven-through", "tangent", "near-tangent", "uneven-tangent", "beside", "hyperbola", "hyp-line"];
fn pair(r: &mut Rng, class: usize) -> (C, (f64, f64), C, (f64, f64)) {
    let dom = |c: &C| match c { Curve3::Nurbs(n) => n.domain(), _ => unreachable!() };
    if class >= 7 {
        let (b, n) = (r.log_uniform(1e-4, 1e-1), 2 + r.below(9) as i32);
        let a = hyperbola(b, n, 0.0); let gap = r.log_uniform(1e-7, 1e-2);
        let d = dom(&a);
        if class == 7 { let g = r.range(-0.02, 0.02); let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), if r.below(2) == 0 { 0.0 } else { g });
            let h = r.below(2) == 0; let c = moved(&a, |q| turn.transform_point(q) + if h { Vec3::unit_z() * gap } else { Vec3::new(gap, 0.0, 0.0) }); return (a, d, c, d); }
        let (s, t) = (d.0 * (d.1 / d.0).powf(r.unit() * 0.5), d.1);
        let (p, q) = (a.eval(s), a.eval(t)); let len = (q - p).norm();
        let off = if r.below(2) == 0 { Vec3::unit_z() * gap } else { Vec3::zero() };
        return (a, d, Curve3::line(p + off, UnitVec3::squared(q - p)), (-0.1 * len * r.unit(), len * r.range(0.5, 1.1)));
    }
    let uneven = matches!(class, 2 | 5) || (class == 6 && r.below(2) == 0);
    let (a, b) = (random(r, class != 1, uneven), random(r, class != 1, uneven));
    let (da, db) = (dom(&a), dom(&b));
    let (s, t) = (r.range(da.0, da.1), r.range(db.0, db.1));
    let ((pa, ta), (pb, tb)) = (a.ders1(s), b.ders1(t));
    let turn = |ang: f64| Affine3::rotation_about_axis(pb, Vec3::unit_z(), ang);
    let angle = |v: Vec3<f64>| v.y.atan2(v.x);
    let normal = Vec3::unit_z().cross(ta).normalize();
    let b = match class {
        0 => b,
        1 | 2 => moved(&b, |q| q + (pa - pb)),
        3 | 5 => { let m = turn(angle(ta) - angle(tb)); moved(&b, |q| m.transform_point(q) + (pa - pb)) }
        4 => { let m = turn(angle(ta) - angle(tb) + if r.below(2) == 0 { 0.0 } else { r.log_uniform(1e-5, 1e-2) }); let o = normal * (r.log_uniform(1e-10, 1e-3) * if r.below(2) == 0 { 1.0 } else { -1.0 }); moved(&b, |q| m.transform_point(q) + (pa - pb) + o) }
        _ => { let o = Vec3::unit_z() * r.log_uniform(2e-7, 1e-2); let c = moved(&a, |q| q + o); let run = |r: &mut Rng| { let (x, y) = (r.range(da.0, da.1), r.range(da.0, da.1)); (x.min(y), x.max(y) + 1e-3 * (da.1 - da.0)) }; let (x, y) = (run(r), run(r)); let f = |v: (f64, f64)| (v.0, v.1.min(da.1)); return (a, f(x), c, f(y)); }
    };
    (a, da, b, db)
}
/// Least gaps of two curves by samples even in arc, polished held.
fn truth(a: &C, sa: (f64, f64), b: &C, sb: (f64, f64)) -> Vec<(f64, f64, f64, f64)> {
    const N: usize = 160;
    let nodes = |c: &C, s: (f64, f64)| {
        let m = 6000; let ts: Vec<f64> = (0..=m).map(|i| { let f = i as f64 / m as f64; if s.0 > 0.0 && s.1 / s.0 > 50.0 { s.0 * (s.1 / s.0).powf(f) } else { s.0 + (s.1 - s.0) * f } }).collect();
        let ps: Vec<_> = ts.iter().map(|&t| c.eval(t)).collect();
        let mut acc = vec![0.0]; for i in 1..=m { acc.push(acc[i - 1] + (ps[i] - ps[i - 1]).norm()); }
        let len = acc[m]; let mut out = vec![]; let mut j = 0;
        for i in 0..=N { let want = len * i as f64 / N as f64; while j < m && acc[j] < want { j += 1; } out.push((ts[j], ps[j])); }
        // the slow end by parameter too
        for i in 0..40 { let k = i * m / 40; out.push((ts[k], ps[k])); }
        out.sort_by(|x, y| x.0.total_cmp(&y.0)); out
    };
    let (na, nb) = (nodes(a, sa), nodes(b, sb));
    let d: Vec<Vec<f64>> = na.iter().map(|x| nb.iter().map(|y| (x.1 - y.1).norm()).collect()).collect();
    let mut out: Vec<(f64, f64, f64, f64)> = vec![];
    for i in 0..na.len() { for j in 0..nb.len() {
        let least = (i.saturating_sub(1)..(i + 2).min(na.len())).all(|x| (j.saturating_sub(1)..(j + 2).min(nb.len())).all(|y| d[i][j] <= d[x][y]));
        if !least { continue }
        let (mut s, mut t) = (na[i].0, nb[j].0);
        for _ in 0..60 {
            let ((p, u), (q, v)) = (a.ders1(s), b.ders1(t)); let w = q - p;
            let (uu, vv, uv, wu, wv) = (u.dot(u), v.dot(v), u.dot(v), w.dot(u), w.dot(v));
            let det = uu * vv - uv * uv;
            let (ds, dt) = if det > 1e-14 * uu * vv { ((wu * vv - wv * uv) / det, (wu * uv - wv * uu) / det) } else { (wu / uu, 0.0) };
            let g = w.norm(); let mut k = 1.0;
            loop { let (x, y) = ((s + k * ds).clamp(sa.0, sa.1), (t + k * dt).clamp(sb.0, sb.1)); if (a.eval(x) - b.eval(y)).norm() < g { s = x; t = y; break } k *= 0.5; if k < 1e-6 { break } }
            if k < 1e-6 { break }
        }
        let (p, q) = (a.eval(s), b.eval(t)); let g = (p - q).norm();
        if out.iter().all(|o| (a.eval(o.0) - p).norm() > 1e-7) { let ((_, u), (_, v)) = (a.ders1(s), b.ders1(t)); out.push((s, t, g, u.normalize().cross(v.normalize()).norm())); }
    } }
    out
}
pub fn main() {
    let count: usize = std::env::args().nth(1).map_or(900, |s| s.parse().unwrap());
    let seed: u64 = std::env::args().nth(2).map_or(1, |s| s.parse().unwrap());
    let band = Band::new(1e-9, 1e-8).unwrap();
    let check = std::env::args().nth(3).is_none();
    let only: Option<usize> = std::env::var("CLASS").ok().map(|c| c.parse().unwrap());
    let mut miscounted = 0;
    let mut slow = 0.0; let (mut lost, mut invented) = (0, 0);
    for case in 0..count {
        let mut r = Rng::from_seed(seed.wrapping_mul(0x9e3779b97f4a7c15) ^ case as u64);
        let class = only.unwrap_or(case % 9);
        let (a, sa, b, sb) = pair(&mut r, class);
        let (x, y) = (Span::new(&a, sa), Span::new(&b, sb));
        let _ = meet(&x, &y, band);
        let clock = std::time::Instant::now();
        let got = meet(&x, &y, band);
        let ms = clock.elapsed().as_secs_f64() * 1e3; slow += ms;
        let kind = |k: &MeetingKind<f64>| match k { MeetingKind::Crossing => 'X', MeetingKind::Touch { .. } => 'T', MeetingKind::AtEnd => 'E', MeetingKind::Along => 'A', MeetingKind::Undecided => 'U' };
        let (what, points, full) = match &got {
            Ok(m) => (format!("ok{}", if m.shared.is_some() { "-run" } else { "" }), m.points.clone(), m.shared.is_none()),
            Err(e) => (format!("refused {}", format!("{:?}", e.fault).split(['(', '{', ' ']).next().unwrap().to_owned() + if format!("{:?}", e.fault).contains("Exhausted") { "-Exhausted" } else { "" }), e.found.clone(), false),
        };
        let mut ks: Vec<char> = points.iter().map(|m| kind(&m.kind)).collect(); ks.sort_unstable();
        println!("{case} {} {what} {} ms {ms:.3}", NAMES[class], ks.iter().collect::<String>());
        if !check { continue }
        let t = truth(&a, sa, &b, sb);
        for m in &points {
            let at = |h: &Hit<f64>, s: &Span<'_, f64>| s.at(*h);
            let g = (a.eval(at(&m.on_a, &x)) - b.eval(at(&m.on_b, &y))).norm();
            if g > 1.1e-9 { invented += 1; println!("  INVENTED gap {g:e} at {:?}", m.point); }
            if kind(&m.kind) == 'X' { let (u, v) = (a.deriv(at(&m.on_a, &x)).normalize(), b.deriv(at(&m.on_b, &y)).normalize());
                // one crossing: no second meeting of the search beside it within its own angle's reach
                let n = t.iter().filter(|q| q.2 < 1e-9 && (a.eval(q.0) - m.point).norm() < 1e-5).count(); if n > 1 { println!("  CROSSING with {n} true meetings beside, sine {:e}", u.cross(v).norm()); } }
        }
        // All proved crossings: as many as the search finds in the band.
        let inside = t.iter().filter(|q| q.2 < 9e-10).count();
        if full && !points.is_empty() && ks.iter().all(|k| *k == 'X') && inside > points.len() { miscounted += 1; println!("  MISCOUNT {} said, {inside} found: {t:?}", points.len()); }
        if full { for q in &t { if q.2 < 9e-10 && !points.iter().any(|m| (m.point - a.eval(q.0)).norm() < 1e-4) { lost += 1; println!("  LOST {q:?} at {:?}", a.eval(q.0)); } } }
    }
    eprintln!("total {slow:.0} ms, lost {lost}, invented {invented}, miscounted {miscounted}");
}
#[allow(dead_code)]
pub fn one() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (seed, case, class) = (a[0], a[1], a[2] as usize);
    let mut r = Rng::from_seed(seed.wrapping_mul(0x9e3779b97f4a7c15) ^ case);
    let (a, sa, b, sb) = pair(&mut r, class);
    for (c, s) in [(&a, sa), (&b, sb)] { if let Curve3::Nurbs(n) = c { println!("p {} on {s:?}\n knots {:?}\n points {:?}\n weights {:?}\n speed {:?}\n spans {:?}", n.degree(), n.knots_f64_interim().knots(), n.control().iter().map(|q| (q.x, q.y, q.z)).collect::<Vec<_>>(), n.weights(), geom::carrier_speed::speed_range(c), n.span_speed_upper_bounds().map(|v| v.iter().map(|x| (x.0, x.1, geom::carrier_speed::speed_inf_between(c, x.0.0, x.0.1).get(), geom::carrier_speed::curvature_hi_over(c, x.0))).collect::<Vec<_>>())); } }
    let (x, y) = (Span::new(&a, sa), Span::new(&b, sb));
    for (l, g) in [("ab", meet(&x, &y, Band::new(1e-9, 1e-8).unwrap())), ("ba", meet(&y, &x, Band::new(1e-9, 1e-8).unwrap()))] { match g { Ok(m) => println!("{l} ok {:#?}", m.points), Err(e) => println!("{l} refused {:?} found {:?}", e.fault, e.found) } }
    println!("search {:?}", truth(&a, sa, &b, sb));
}
