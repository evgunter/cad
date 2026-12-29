//! Review draws for PR 12249: holes, slots and second bosses beside a blended foot or mouth, at a drawn gap from what the blend takes.
use super::band_round_turn::{edges_where, prism, tol, volume, Outline, Side, Verb, VERBS};
use super::zz_feet::{block, boss, inside, off, off_fast, regions, ring, shift, simple, P, R};
use super::zz_slots::{outline, room, smooth};
use core::f64::consts::TAU;
use core::sync::atomic::Ordering::Relaxed;
use geom_core::{Point3, Vec3};
use sweep::blend::{ZHIT, ZZ};
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::{validate_geometric, validate_pseudomanifold, AtRestBody, ContactRecords};

fn feature(r: &mut R) -> (&'static str, Outline) {
    let a = r.r(0.02, 0.45); let (s, c) = r.r(0., TAU).sin_cos(); let b = [1.0, 1.0f64.next_down(), 1.0][r.n(3)];
    let (n, o): (_, Outline) = match r.n(7) {
        0 | 1 => ("round", vec![(-a, 0., b), (a, 0., b)]),
        2 => ("square", vec![(a, 0., 0.), (0., a, 0.), (-a, 0., 0.), (0., -a, 0.)]),
        3 => { let l = r.r(0.2, 2.5); ("slot", vec![(0., -a / 2., 0.), (l, -a / 2., b), (l, a / 2., 0.), (0., a / 2., b)]) }
        4 => { let l = r.r(0.3, 2.); ("bar", vec![(0., 0., 0.), (l, 0., 0.), (l, a, 0.), (0., a, 0.)]) }
        5 => { let l = r.r(0.4, 2.); ("ell", vec![(0., 0., 0.), (l, 0., 0.), (l, 0.1, 0.), (0.1, 0.1, 0.), (0.1, l, 0.), (0., l, 0.)]) }
        _ => { let (q, t) = (r.r(0.3, 1.5), r.r(0.5, 4.5)); let w = 0.12; let p = |m: f64, t: f64| (m * t.cos(), m * t.sin()); let (p1, p2, p3, p4) = (p(q + w, 0.), p(q + w, t), p(q, t), p(q, 0.)); ("curved slot", vec![(p1.0, p1.1, (t / 4.).tan()), (p2.0, p2.1, 1.), (p3.0, p3.1, -(t / 4.).tan()), (p4.0, p4.1, 1.)]) }
    };
    (n, o.iter().map(|&(x, y, b)| (x * c - y * s, x * s + y * c, b)).collect())
}
/// How far the outline `f` stands off all of `z`; below nought where it meets one, and where one lies in it.
fn gap(z: &[Vec<P>], f: &Outline, step: f64) -> f64 { let w = ring(f, step); let mut m = f64::MAX; for g in z { for &q in &w { m = m.min(off_fast(g, q, m)) } m = m.min(off_fast(&w, g[0], m)); for &q in g { let d = off_fast(&w, q, m); if d < m { m = d } } } m }

pub fn holes() {
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, count) = (get("FROM", 0), get("COUNT", 20)); let say = std::env::var("SAY").is_ok(); let f = get("NEW", 0) as u8; let meshes = std::env::var("MESH").is_ok();
    let mut t = std::collections::BTreeMap::<String, usize>::new(); let t0 = std::time::Instant::now();
    'case: for id in from..from + count {
        let mut r = R(id as u64 * 15485863 + 12249); macro_rules! add { ($s:expr) => { *t.entry($s).or_default() += 1 } }
        let top = std::env::var("TOP").is_ok(); let way = if top { 1. } else { -1. }; let is_boss = r.u() < 0.5; let (kind, mut o) = if r.u() < 0.6 { ("polygon".to_string(), boss(&mut r)) } else { outline(&mut r) }; let blk = block(&mut r); let n = o.len(); let mut o = o;
        if !simple(&o) { add!("skip a".into()); continue }
        let rim = ring(&blk, 0.05); let b0 = ring(&o, 0.05); let cen = (b0.iter().map(|p| p.0).sum::<f64>() / b0.len() as f64, b0.iter().map(|p| p.1).sum::<f64>() / b0.len() as f64); o = shift(&o, (-cen.0, -cen.1));
        let ends: Vec<usize> = (0..n).filter(|&i| !smooth(&o, i)).collect(); let run: Vec<bool> = if std::env::var("PART").is_err() || ends.len() < 2 { vec![true; n] } else { let a = r.n(ends.len()); let b = (a + 1 + r.n(ends.len() - 1)) % ends.len(); let (s, e) = ((ends[a] + 1) % n, ends[b]); let k = (e + n - s) % n; (0..n).map(|i| (i + n - s) % n <= k).collect() }; let whole = run.iter().all(|&b| b);
        // a size that the outline itself takes
        let fits = |s: f64| room(&o, &run, way * s, (!top).then_some(&rim[..])).is_some_and(|m| m > 0.02); let mut size = r.r(0.04, 0.7); for _ in 0..8 { if fits(size) { break } size *= 0.7 } if !fits(size) { add!("skip b".into()); continue }
        let Some(rg) = regions(&o, &run, way * size, 0.004) else { add!("skip c".into()); continue }; let z: Vec<Vec<P>> = rg.into_iter().map(|(_, g)| g).collect(); let own = ring(&o, 0.02);
        // one to three features, each at a drawn gap
        let many = [1, 1, 1, 2, 3][r.n(5)]; let mut feats: Vec<(&str, Outline, u8, f64)> = vec![]; let mut second = None;
        for _ in 0..many * if top { 30 } else { 6 } { if feats.len() == many { break }
            let (nm, f0) = feature(&mut r); let what = r.n(3) as u8; let want: f64 = [3e-5, 1e-3, 0.01, 0.06, 0.3, -1e-3, -0.02, -0.1][r.n(8)];
            // the aim: past a side's end on its line, off a corner, or square off a side
            let i = r.n(n); let j = (i + 1) % n; let (a, b) = (o[i], o[j]); let l = (b.0 - a.0).hypot(b.1 - a.1); let u = ((b.0 - a.0) / l, (b.1 - a.1) / l); let nn = (-way * u.1, way * u.0);
            let (start, dir) = match r.n(4) { 0 | 1 => { let w = r.r(-0.1, 1.1) * size; let s = if r.u() < 0.5 { 1. } else { -1. }; let e = if s > 0. { b } else { a }; ((e.0 + nn.0 * w, e.1 + nn.1 * w), (u.0 * s, u.1 * s)) }
                2 => { let (s, c) = r.r(0., TAU).sin_cos(); ((b.0, b.1), (c, s)) } _ => { let w = r.u(); ((a.0 + (b.0 - a.0) * w, a.1 + (b.1 - a.1) * w), nn) } };
            let at = |d: f64| shift(&f0, (start.0 + dir.0 * d, start.1 + dir.1 * d));
            let g = |d: f64| gap(&z, &at(d), 0.02); let mut hi: f64 = 0.; while hi < 6. && g(hi) < want.max(0.) + 0.02 { hi += 0.15 } if hi >= 6. { continue } let mut lo: f64 = (hi - 0.15f64).max(0.);
            { let w = ring(&at(hi), 0.05); if w.iter().any(|&p| -way * off(&own, p) < -0.03) || (!top && w.iter().any(|&p| off(&rim, p) > 0.)) { continue } } let fine = |d: f64| gap(&z, &at(d), 0.003); for _ in 0..16 { let m = 0.5 * (lo + hi); if fine(m) > want { hi = m } else { lo = m } }
            let q = at(hi); let w = ring(&q, 0.02); if !top && w.iter().any(|&p| off(&rim, p) > -0.05) { continue } // within the block
            if w.iter().any(|&p| -way * off(&own, p) < 0.012) || (!top && own.iter().any(|&p| inside(&w, p))) { continue } // and clear of the outline itself
            if feats.iter().any(|h| { let v = ring(&h.1, 0.02); w.iter().any(|&p| off(&v, p) < 0.03) || inside(&w, v[0]) }) { continue }
            let mut m = fine(hi);
            if nm == "round" && what == 2 && !top && whole && second.is_none() && r.u() < 0.6 { // a second boss whose foot is asked for too
                let m2 = m - size; if m2.abs() > 2e-4 { second = Some(feats.len()); m = m2 } }
            feats.push((nm, q, what, m)); }
        if feats.is_empty() { add!("skip d".into()); continue }
        if let Some(k) = second { let e: P = { let (a, b) = (feats[k].1[0], feats[k].1[1]); (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1)) }; let rad = (feats[k].1[0].0 - e.0).hypot(feats[k].1[0].1 - e.1); for h in 0..feats.len() { if h != k { let d = ring(&feats[h].1, 0.004).iter().map(|p| (p.0 - e.0).hypot(p.1 - e.1)).fold(f64::MAX, f64::min) - rad - size; feats[h].3 = feats[h].3.min(d); } } if ring(&blk, 0.01).iter().any(|p| (p.0 - e.0).hypot(p.1 - e.1) < rad + size + 0.01) { continue } }
        let m = feats.iter().map(|h| h.3).fold(f64::MAX, f64::min); let place = if m > 1e-5 { "clear" } else if m < -2e-4 { "MEETS" } else { "edge" };
        let turned = r.u() < 0.45; let (foot, u, v) = if turned { let k = Vec3::new(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)).normalize(); let u = k.cross(Vec3::new(0.2, 1.0, 0.1)).normalize(); (Point3::new(r.r(-1., 1.), r.r(-1., 1.), 0.7), u, k.cross(u)) } else { (Point3::new(0., 0., 0.), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.)) };
        let nn = u.cross(v); let sk = |z: f64| sketch_from_axes(foot + nn * z, u, v, tol()); let slab = |o: &Outline, a: f64, b: f64| at_rest(&prism::<f64>(o, sk(a), b - a), tol()); let blind = r.r(0.3, 1.5); let tall = r.r(0.9, 2.);
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let done = |m: Result<topo::boolean::BooleanResult<f64>, _>| -> Option<AtRestBody<f64>> { let m: Result<_, topo::boolean::BooleanError> = m; m.ok().map(|m| at_rest(&m.body().unwrap().body, tol())) };
            let mut b = if top { slab(&o, -4., 0.) } else if is_boss { done(topo::boolean::union(&slab(&blk, -4., 0.), &slab(&o, -1., 2.5), tol()))? } else { done(topo::boolean::subtract(&slab(&blk, -4., 0.), &slab(&o, -5., 1.), tol()))? };
            for (_, q, what, _) in &feats { b = match what { 0 => done(topo::boolean::subtract(&b, &slab(q, -5., 3.), tol()))?, 1 => done(topo::boolean::subtract(&b, &slab(q, -blind, 3.), tol()))?, _ => done(topo::boolean::union(&b, &slab(q, -0.8, tall), tol()))? } } Some(b) }));
        let Ok(Some(body)) = made else { add!("fixture".into()); continue };
        let p3 = |x: f64, y: f64| foot + u * x + v * y; let mut want = vec![]; let mut find = |a: (f64, f64, f64), b: (f64, f64, f64), all: bool| { let (a, b) = (p3(a.0, a.1), p3(b.0, b.1)); let e = edges_where(&body, |p| (p - a).norm() < 1e-7 || (p - b).norm() < 1e-7); let ok = !e.is_empty() && (all || e.len() == 1); want.extend(e); ok };
        for i in 0..n { if run[i] && !find(o[i], o[(i + 1) % n], false) { add!("fixture".into()); continue 'case } } if let Some(k) = second { let q = &feats[k].1; if !find(q[0], q[1], true) { add!("fixture".into()); continue 'case } }
        let (v0, w0) = volume::<f64>(&body); let names = feats.iter().map(|h| format!("{}{} {:.1e}", h.0, ["", " blind", " boss"][h.2 as usize], h.3)).collect::<Vec<_>>().join(", ");
        for verb in VERBS {
            let go = |f: u8| { ZZ.store(f, Relaxed); std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| verb.apply::<f64>(&body, &want, size))) };
            let tag = format!("id {id} {verb:?} {} {kind} {} turned={turned} s={size:.4} second={second:?} [{names}]", if top { "top" } else if is_boss { "foot" } else { "mouth" }, if whole { "whole" } else { "part" });
            let Ok(old) = go(8) else { println!("PANIC old {tag}"); continue }; let h0 = ZHIT.load(Relaxed); let Ok(new) = go(f) else { println!("PANIC {tag}"); add!("** panic".into()); continue }; let used = ZHIT.load(Relaxed) > h0;
            let k = |x: bool| if x { "built" } else { "refused" }; add!(format!("{place:6} main {:7} here {:7}{}", k(old.is_ok()), k(new.is_ok()), if used { "  (new reading used)" } else { "" }));
            if old.is_ok() && new.is_err() { println!("LOST {tag} {}", new.as_ref().err().unwrap()); add!("** lost".into()) }
            let word = |e: &sweep::blend::BlendError| format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string();
            if let Err(e) = &new { if place == "clear" { add!(format!("   clear, refuses {} turned={turned} second={}", word(e), second.is_some())); if say { println!("over {tag} {e}") } } else { add!(format!("   {place}, refuses {}", word(e))) } }
            let Ok(out) = new else { continue };
            if place == "MEETS" { println!("BUILT OVER {tag} main {}", k(old.is_ok())); add!("** built over a feature".into()); }
            if let Err(e) = validate_geometric(&out.body, tol()) { println!("INVALID {tag} main {} {e:?}", k(old.is_ok())); add!("** invalid".into()) }
            if let Err(e) = validate_pseudomanifold(&out.body, &ContactRecords::default(), tol()) { println!("PSEUDO {tag} main {} {e:?}", k(old.is_ok())); add!("** pseudo".into()) }
            let (v1, w1) = volume::<f64>(&out.body); let mut truth = { let run = run.clone(); verb.moves_along(&o, &move |i| run[i], size, way) }; if let Some(k) = second { let q = verb.moves_along(&feats[k].1, &|_| true, size, -1.); if is_boss { truth += q } else { truth -= q } }
            let d = (v1 - v0).abs() - truth.abs(); if d.abs() > w0 + w1 + 1e-7 { println!("VOLUME {tag} main {} off by {d:.3e}", k(old.is_ok())); add!("** volume off".into()) }
            if meshes && used { let area = { use geom_core::test_support::RawEnds as _; topo::mass_properties(&out.body, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.surface_area.hi() }; match mesh::tessellate(&out.body, 0.01, tol()) { Err(e) => { println!("MESH {tag} {e}"); add!("** mesh refused".into()) } Ok(m) => { add!("meshes".into()); if let Err(e) = mesh::validate::check_mesh(&m) { println!("MESH OPEN {tag} {e:?}"); add!("** mesh open".into()) } if let Err(e) = mesh::validate::check_volume(&m, v1, area + 1e-6, 0.01) { println!("MESH VOLUME {tag} {e:?}"); add!("** mesh volume".into()) } } } }
        }
    }
    println!("{count} cases in {:?}", t0.elapsed()); for (k, v) in t { println!("{v:6} {k}") }
}
