//! Review draws for PR 12207: whole tangent chains (slots, rounded outlines) at sizes about the one that my own reading says fits.
#![allow(warnings)]
use super::band_round_turn::{edges_where, prism, tol, volume, zz_corners, Outline, Side, Verb, VERBS};
use super::zz_feet::{block, inside, off, off_fast, regions, ring, shift, simple, walk, P, R};
use core::f64::consts::{PI, TAU};
use geom_core::{Band, Point3, Vec3};
use sweep::blend::{ZHIT, ZZ};
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::solid_contain::{point_in_solid, SolidContainment};
use topo::{validate_geometric, validate_pseudomanifold, AtRestBody, ContactRecords};
use core::sync::atomic::Ordering::Relaxed;

pub fn half(r: &mut R) -> f64 { [1.0, 1.0, 1.0f64.next_down(), 1.0f64.next_up(), (PI / 4.).tan()][r.n(5)] }
/// A polygon with some corners rounded.
pub fn rounded(p: &[P], r: &mut R, all: bool) -> Option<Outline> {
    let n = p.len(); let len = |a: P, b: P| (a.0 - b.0).hypot(a.1 - b.1); let mut cut = vec![0.; n]; let mut turn = vec![0.; n];
    for i in 0..n { let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]); let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1)); turn[i] = (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
        if all || r.u() < 0.7 { cut[i] = r.r(0.15, 0.49) * len(a, b).min(len(b, c)); } }
    let mut o = vec![]; for i in 0..n { let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]); if cut[i] == 0. { o.push((b.0, b.1, 0.)); continue } let at = |q: P| { let l = cut[i] / len(b, q); (b.0 + (q.0 - b.0) * l, b.1 + (q.1 - b.1) * l) };
        let (s, e) = (at(a), at(c)); o.push((s.0, s.1, (turn[i] / 4.).tan())); o.push((e.0, e.1, 0.)); } Some(o)
}
pub fn outline(r: &mut R) -> (String, Outline) {
    let w = r.r(0.05, 0.9); let k = r.n(10);
    let (n, o): (&str, Outline) = match k {
        0 | 1 => { let l = r.r(0.1, 2.5); let (a, b) = (half(r), half(r)); ("slot", vec![(0., 0., 0.), (l, 0., a), (l, w, 0.), (0., w, b)]) }
        2 | 3 => { let (rad, t) = (r.r(0.1, 2.) , r.r(0.3, 5.2)); let (a, b) = (half(r), half(r)); let q = |rr: f64, t: f64| (rr * t.cos(), rr * t.sin()); let (p1, p2, p3, p4) = (q(rad + w, 0.), q(rad + w, t), q(rad, t), q(rad, 0.)); ("curved slot", vec![(p1.0, p1.1, (t / 4.).tan()), (p2.0, p2.1, a), (p3.0, p3.1, -(t / 4.).tan()), (p4.0, p4.1, b)]) }
        4 => { let (l, a) = (r.r(0.3, 2.), half(r)); ("tombstone", vec![(0., 0., 0.), (w, r.r(-0.5, 0.5) * w, 0.), (w, l, a), (0., l, 0.)]) }
        5 => { let l = r.r(0.4, 2.); let (s1, s2) = (r.r(0.02, 0.4), r.r(0.02, 0.4)); // sides that come together, or part, toward the round end
            let (x1, x2) = (0.6, r.r(0.1, 1.1)); let m = ((x2 - x1) / 2.0f64).atan2(l); let _ = (s1, s2); let turn = PI - 2. * m; ("taper", vec![(-x1 / 2., 0., 0.), (x1 / 2., 0., 0.), (x2 / 2., l, ((PI + 2. * m) / 4.).tan()), (-x2 / 2., l, 0.)]) }
        _ => { let t: Vec<P> = match r.n(8) { 0 => vec![(0., 0.), (2., 0.), (2., 0.8), (0.8, 0.8), (0.8, 2.), (0., 2.)], 1 => vec![(0., 0.), (2.4, 0.), (2.4, 2.), (1.7, 2.), (1.7, 0.7), (0.7, 0.7), (0.7, 2.), (0., 2.)],
                2 => vec![(0., 0.), (3., 0.), (3., 0.9), (1.2, 0.9), (2.2, 2.6), (1.2, 3.2)], 3 => vec![(0., 0.), (3., 0.), (3., 3.), (0.8, 3.), (0.8, 1.6), (1.4, 1.6), (1.4, 2.4), (2.4, 2.4), (2.4, 0.6), (0., 0.6)],
                4 => vec![(0., 0.), (0.5, 0.), (0.5, 1.2), (1.5, 1.2), (1.5, 0.), (2., 0.), (2., 3.), (1.5, 3.), (1.5, 1.7), (0.5, 1.7), (0.5, 3.), (0., 3.)], 5 => vec![(0., 0.), (2., 0.), (0.6, 1.8)], 6 => vec![(0., 0.), (2.5, 0.), (2.5, 0.6), (1.6, 0.6), (1.6, 1.4), (2.5, 1.4), (2.5, 2.), (0., 2.)], _ => vec![(0., 0.), (2., 1.), (0., 2.), (0.6, 1.)] };
            let j: Vec<P> = t.iter().map(|&(x, y)| (x + r.r(-0.1, 0.1), y + r.r(-0.1, 0.1))).collect(); let all = r.u() < 0.5; ("rounded", rounded(&j, r, all).unwrap()) }
    };
    let (s, c) = r.r(0., TAU).sin_cos(); let still = r.u() < 0.3; let (s, c) = if still { (0., 1.) } else { (s, c) };
    let o: Outline = o.iter().map(|&(x, y, b)| (x * c - y * s, x * s + y * c, b)).collect(); (n.into(), o)
}
/// Whether side `i` runs on tangent into the next.
pub fn smooth(o: &Outline, i: usize) -> bool { let n = o.len(); let dir = |i: usize, end: bool| { let (a, b) = (o[i], o[(i + 1) % n]); let d = (b.1 - a.1).atan2(b.0 - a.0); let t = 2. * a.2.atan(); if end { d + t } else { d - t } }; let d = (dir((i + 1) % n, false) - dir(i, true)).rem_euclid(TAU); d < 1e-6 || d > TAU - 1e-6 }
pub fn room(o: &Outline, run: &[bool], g: f64, rim: Option<&[P]>) -> Option<f64> {
    let (n, size) = (o.len(), g.abs()); let step = (size * 0.04).max(0.004); let rg = regions(o, run, g, step)?; let mut m = f64::MAX;
    if let Some(rim) = rim { for (_, z) in &rg { for &q in rim { m = m.min(off_fast(z, q, m)) } } }
    let c = zz_corners(o, &|i| run[i], g);
    for (i, z) in &rg { for j in 0..n { if j == *i || (j + 1) % n == *i || (i + 1) % n == j { continue } let k = (j + 1) % n;
        for &q in &walk(Side::of(o, j), (o[j].0, o[j].1), (o[k].0, o[k].1), step) { m = m.min(off_fast(z, q, m)) }
        if run[j] { for &q in &walk(Side::of(o, j).inset(g), c[j], c[k], step) { m = m.min(off_fast(z, q, m)) } } } }
    Some(m)
}
pub fn zz_slots() {
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, count, probes) = (get("FROM", 0), get("COUNT", 20), get("PROBES", 15)); let say = std::env::var("SAY").is_ok(); let new_ = get("NEW", 0) as u8;
    let mut t = std::collections::BTreeMap::<String, usize>::new(); let t0 = std::time::Instant::now();
    'case: for id in from..from + count {
        let mut r = R(id as u64 * 104729 + 12207); let role = r.n(6); let (kind, mut o) = outline(&mut r); let mut blk = block(&mut r); let n = o.len();
        macro_rules! add { ($s:expr) => { *t.entry($s).or_default() += 1 } }
        if !simple(&o) { add!("skip".into()); continue }
        let (foot_like, is_boss) = (role < 4, role < 2); let way = if foot_like { -1. } else { 1. };
        // the request: whole chains
        let ends: Vec<usize> = (0..n).filter(|&i| !smooth(&o, i)).collect();
        let run: Vec<bool> = if ends.len() < 2 || r.u() < 0.45 { vec![true; n] } else { let a = r.n(ends.len()); let b = (a + 1 + r.n(ends.len() - 1)) % ends.len(); let (s, e) = ((ends[a] + 1) % n, ends[b]); let k = (e + n - s) % n; (0..n).map(|i| (i + n - s) % n <= k).collect() };
        let whole = run.iter().all(|&b| b);
        if role != 4 { let rim = ring(&blk, 0.05); let b0 = ring(&o, 0.05); let cen = (b0.iter().map(|p| p.0).sum::<f64>() / b0.len() as f64, b0.iter().map(|p| p.1).sum::<f64>() / b0.len() as f64);
            let (s, c) = r.r(0., TAU).sin_cos(); let at = |t: f64| (t * c - cen.0, t * s - cen.1); let gap = r.r(0.3, 2.5); let room = |t: f64| { let d = at(t); b0.iter().map(|&(x, y)| -off(&rim, (x + d.0, y + d.1))).fold(f64::MAX, f64::min) };
            if room(0.) < 0.2 { add!("skip".into()); continue } if room(0.) < gap { o = shift(&o, at(0.)) } else { let (mut a, mut b) = (0., 9.); for _ in 0..34 { let m = 0.5 * (a + b); if room(m) > gap { a = m } else { b = m } } o = shift(&o, at(a)); } }
        // the size that fits, by my own reading
        let rim = ring(&blk, 0.01); let rim_ = foot_like.then_some(&rim[..]); let fits = |s: f64| room(&o, &run, way * s, rim_).is_some_and(|m| m > 0.);
        let (mut a, mut b) = (0.01, 1.6); if !fits(a) { add!("skip".into()); continue } if fits(b) { a = b } else { for _ in 0..14 { let m = 0.5 * (a + b); if fits(m) { a = m } else { b = m } } }
        let lim = a; let f = [0.3, 0.8, 0.97, 0.995, 1.005, 1.03, 1.3][r.n(7)]; let size = (lim * f).min(1.6); if size < 0.012 { add!("skip".into()); continue }
        let m = room(&o, &run, way * size, rim_); let place = match m { None => "closes", Some(m) if m < -1e-4 => "MEETS", Some(m) if m < 1e-4 => "edge", _ => "clear" };
        let place = if f > 1. && place == "clear" && lim < 1.6 { "edge" } else { place };
        let turned = r.u() < 0.45; let (foot, u, v) = if turned { let k = Vec3::new(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)).normalize(); let u = k.cross(Vec3::new(0.2, 1.0, 0.1)).normalize(); (Point3::new(r.r(-1., 1.), r.r(-1., 1.), 0.7), u, k.cross(u)) } else { (Point3::new(0., 0., 0.), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.)) };
        let nn = u.cross(v); let sk = |z: f64| sketch_from_axes(foot + nn * z, u, v, tol()); let slab = |o: &Outline, a: f64, b: f64| at_rest(&prism::<f64>(o, sk(a), b - a), tol());
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match role { 4 => Some(slab(&o, -4., 0.)), 5 => topo::boolean::subtract(&slab(&blk, -4., 2.5), &slab(&o, 0., 4.), tol()).ok().map(|m| at_rest(&m.body().unwrap().body, tol())),
            _ if is_boss => topo::boolean::union(&slab(&blk, -4., 0.), &slab(&o, -1., 2.5), tol()).ok().map(|m| at_rest(&m.body().unwrap().body, tol())), _ => topo::boolean::subtract(&slab(&blk, -4., 0.), &slab(&o, -5., 1.), tol()).ok().map(|m| at_rest(&m.body().unwrap().body, tol())) }));
        let Ok(Some(body)) = made else { add!("fixture".into()); continue }; let body: AtRestBody<f64> = body;
        let p3 = |x: f64, y: f64, z: f64| foot + u * x + v * y + nn * z; let mut want = vec![];
        for i in 0..n { if run[i] { let j = (i + 1) % n; let (a, b) = (p3(o[i].0, o[i].1, 0.), p3(o[j].0, o[j].1, 0.)); let e = edges_where(&body, |p| (p - a).norm() < 1e-7 || (p - b).norm() < 1e-7); if e.len() != 1 { add!("fixture".into()); continue 'case } want.push(e[0]) } }
        if std::env::var("DUMP").is_ok() { println!("size {size:?} fits {lim:?} turned {turned}\noutline {o:?}\nblock {blk:?}\nrun {run:?}"); }
        let (v0, w0) = volume::<f64>(&body); let rs = ["foot", "foot", "mouth", "mouth", "top", "floor"][role];
        for verb in VERBS {
            let go = |f: u8| { ZZ.store(f, Relaxed); std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| verb.apply::<f64>(&body, &want, size))) };
            let tag = format!("id {id} {verb:?} {rs} {kind} {} turned={turned} s={size:.5} fits={lim:.5} room={m:?}", if whole { "whole" } else { "part" });
            let (Ok(old), h0) = (go(8), ZHIT.load(Relaxed)) else { println!("PANIC old {tag}"); continue }; let Ok(new) = go(new_) else { println!("PANIC {tag}"); add!("** panic".into()); continue }; let used = ZHIT.load(Relaxed) > h0;
            let k = |x: bool| if x { "built" } else { "refused" }; add!(format!("{place:6} main {:7} here {:7}{}", k(old.is_ok()), k(new.is_ok()), if used { "  (new reading used)" } else { "" }));
            if old.is_ok() && new.is_err() { println!("LOST {tag} {}", new.as_ref().err().unwrap()) }
            let word = |e: &sweep::blend::BlendError| format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string();
            if let Err(e) = &new { if place == "clear" { add!(format!("   clear, refuses {} [{rs} {kind}]", word(e))); if say { println!("over {tag} {e}") } } if used && word(e) == "NotFinished" { println!("LATE {tag} | {e} | main: {}", old.as_ref().err().map(|e| e.to_string()).unwrap_or_default()); } if used && place != "clear" { add!(format!("   used and refused by {}", word(e))) } }
            let Ok(out) = new else { continue };
            if place == "MEETS" || place == "closes" { println!("BUILT WHERE IT {place} {tag} main {}", k(old.is_ok())); add!(format!("** built where it {place}")); }
            if let Err(e) = validate_geometric(&out.body, tol()) { println!("INVALID {tag} main {} {e:?}", k(old.is_ok())); add!("** invalid".into()) }
            if let Err(e) = validate_pseudomanifold(&out.body, &ContactRecords::default(), tol()) { println!("PSEUDO {tag} main {} {e:?}", k(old.is_ok())); add!("** pseudo".into()) }
            let (v1, w1) = volume::<f64>(&out.body); let run_ = run.clone(); let truth = verb.moves_along(&o, &move |i| run_[i], size, way); let d = (v1 - v0).abs() - truth;
            if d.abs() > w0 + w1 + 1e-7 { println!("VOLUME {tag} main {} off by {d:.3e}", k(old.is_ok())); add!("** volume off".into()) }
            if old.is_err() && std::env::var("MESH").is_ok() { let area = { use geom_core::test_support::RawEnds as _; topo::mass_properties(&out.body, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.surface_area.hi() }; for d in [0.02, 0.002] { match mesh::tessellate(&out.body, d, tol()) { Err(e) => { println!("MESH {tag} {d} {e}"); add!("** mesh refused".into()) }
                Ok(m) => { add!("meshes".into()); if let Err(e) = mesh::validate::check_mesh(&m) { println!("MESH OPEN {tag} {d} {e:?}"); add!("** mesh open".into()) } if let Err(e) = mesh::validate::check_volume(&m, v1, area + 1e-6, d) { println!("MESH VOLUME {tag} {d} {e:?}"); add!("** mesh volume".into()) } } } } }
            if let Ok(q) = &old { if volume::<f64>(&q.body).0 != v1 { println!("DIFFERS {tag}") } }
            if let Some(rg) = regions(&o, &run, way * size, 0.01) { let band = Band::linear(tol()).unwrap(); let grow = matches!(role, 0 | 1 | 5); let own = ring(&o, 0.005);
                for _ in 0..probes { let g = &rg[r.n(rg.len())].1; let q0 = g[r.n(g.len())]; let q = (q0.0 + r.r(-1., 1.) * size, q0.1 + r.r(-1., 1.) * size); let h = r.r(0.02, 1.1) * size; let x = if h < size { match verb { Verb::Chamfer => size - h, _ => size - (size * size - (size - h).powi(2)).sqrt() } } else { 0. };
                    let taken = if x > 1e-9 { match regions(&o, &run, way * x, 0.01) { Some(z) => { if z.iter().any(|(_, g)| off(g, q).abs() < 3e-3) { continue } z.iter().any(|(_, g)| inside(g, q)) } None => continue } } else { false };
                    let onb = off(&rim, q); if role != 4 && onb.abs() < 3e-3 || off(&own, q).abs() < 3e-3 { continue } let ins = inside(&own, q); let base = match role { 0 | 1 => ins, 4 => ins, _ => onb < 0. && !ins };
                    let truth = if grow { base || taken } else { base && !taken }; add!("points".into());
                    if let Ok(s @ (SolidContainment::In | SolidContainment::Out)) = point_in_solid(&out.body, p3(q.0, q.1, if grow { h } else { -h }), band, tol()) { if (s == SolidContainment::In) != truth { println!("POINT {tag} {q:?} {h}"); add!("** point wrong".into()) } } } }
        }
    }
    println!("{count} cases in {:?}", t0.elapsed()); for (k, v) in t { println!("{v:6} {k}") }
}
