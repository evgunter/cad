//! REVIEW PROBE (not for merge): the cost of a face at Sym and Interval beside
//! its sphere's, and stored (f64) records read at Interval.
#![allow(clippy::all, warnings)]
use super::zz_review_probe::*;
use geom::{Curve3, Frame, Surface};
use geom_brep::FaceSense;
use geom_brep::props::*;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::*;
type Q = Sym<Interval>;
fn ty(e: &PropsError) -> String { let s = format!("{e:?}"); let p = s.find("predicate").map(|i| s[i..].chars().take(90).collect::<String>()).unwrap_or_default(); format!("{:.30} .. {p}", s) }
#[test]
#[ignore = "review probe"]
fn cost() {
    let budget = SymBudget { max_terms: std::env::var("REVIEW_TERMS").ok().map_or(512, |s| s.parse().unwrap()), max_degree: 24 };
    for (nm, o, th) in [("home", [0.; 3], 0.), ("tilted far", [600., -200., 90.], 0.7)] {
        for (sh, lo, hi, turn) in [("cap", 0.4, f64::INFINITY, None), ("zone", -0.35, 0.8, None), ("wedge zone", -0.35, 0.8, Some(2.0)), ("lune", f64::NEG_INFINITY, f64::INFINITY, Some(1.0))] {
            for (a, c) in [(1., 1.), (1., 2.), (2., 0.75)] {
                let p = P { a, c, o, th, ph: 0.3 };
                let sphere = a == c;
                let mut line = format!("{nm:10} {sh:10} {}", if sphere { "sphere  " } else if c > a { "prolate " } else { "oblate  " });
                let run = |f: &mut dyn FnMut() -> String| { let t = std::time::Instant::now(); let r = f(); format!(" {:.1} ms {r} |", t.elapsed().as_secs_f64() * 1e3) };
                line += &run(&mut || { let s = S::<Interval>::new(p, Interval::from_f64(a), Interval::from_f64(c)); let l = s.face(lo, hi, 0.3, turn); go(&s, &l, sphere, |x| x.hi() - x.lo()) });
                line += &run(&mut || geom_core::sym::with_session(budget, || {
                    let h = 1e-6;
                    let over = |n: &str, x: f64| Q::param_over(ParamSymbol::new(test_utils::symbol_id(n)), Interval::from_bounds(x - h, x + h), x - h, x + h);
                    let ra = over("ra", a); let s = S::<Q>::new(p, ra, if sphere { ra } else { over("rc", c) });
                    let l = s.face(lo, hi, 0.3, turn); go(&s, &l, sphere, |x| x.value().hi() - x.value().lo()) }).0);
                println!("{line}");
            }
        }
    }
}
fn go<T: Decide>(s: &S<T>, l: &[Vec<LoopEdge<T>>], sphere: bool, w: impl Fn(T) -> f64) -> String {
    let ls: Vec<&[_]> = l.iter().map(Vec::as_slice).collect();
    let surf = if sphere { Surface::Sphere { frame: Frame::new(s.o, s.k, s.x), radius: geom::Radius::fixture(s.a, Tol::witness()) } } else { s.surface() };
    match curved_face_loops(&surf, &ls, FaceSense::ALONG, band()) { Ok(m) => format!("w {:.1e} {:.1e}", w(m.flux), w(m.area)), Err(e) => ty(&e) }
}
/// Stored f64 records of ideal faces, read at Interval as the certified lane does.
#[test]
#[ignore = "review probe"]
fn stored() {
    for big in [1., 10., 100., 500., 1000.] { for ratio in [1., 3., 10., 30., 60., 100.] { for prolate in [true, false] {
        let (a, c) = if prolate { (big / ratio, big) } else { (big, big / ratio) };
        let mut r = Rng(3); let (mut okf, mut oki, mut n) = (0, 0, 0); let mut why = std::collections::BTreeMap::<String, usize>::new(); let mut wide = 0f64;
        while n < 60 {
            let mut p = place(&mut r); p.a = a; p.c = c;
            let (lo, hi, u0, turn) = shape(&mut r);
            n += 1;
            let s = S::<f64>::new(p, a, c); let l = s.face(lo, hi, u0, turn);
            if s.measure(&l, FaceSense::ALONG).is_ok() { okf += 1; }
            let (si, li): (Surface<Interval>, Vec<Vec<LoopEdge<Interval>>>) = (s.surface().read_brackets(), l.iter().map(|e| e.iter().map(|e| e.read_brackets()).collect()).collect());
            let ls: Vec<&[_]> = li.iter().map(Vec::as_slice).collect();
            match curved_face_loops(&si, &ls, FaceSense::ALONG, band()) { Ok(m) => { oki += 1; wide = wide.max((m.flux.hi() - m.flux.lo()) / (big * big * big)); } Err(e) => *why.entry(ty(&e)).or_default() += 1 }
        }
        println!("{} big={big} ratio={ratio}: f64 {okf}/{n} interval {oki}/{n} width/R^3 {wide:.1e} {why:?}", if prolate { "prolate" } else { "oblate " });
    } } }
}
/// The slow and the wide faces of the box population, beside a sphere on the same shape.
#[test]
#[ignore = "review probe"]
fn outliers() {
    let budget = SymBudget { max_terms: 512, max_degree: 24 };
    let inf = f64::INFINITY;
    for (nm, a, c, o, th, ph, lo, hi, u0, turn, rel) in [
        ("wide", 7.623059031062203, 13.934495573470269, [840.0440314877413, 50.90321163160172, 440.68839283336604], 0.38817819536670095, 1.6991343663814233, -inf, 0.2970304006817368, 0.5780146438489804, 0.0013601699902701216, 1e-6),
        ("wide 0.2 rad", 7.623059031062203, 13.934495573470269, [840.0440314877413, 50.90321163160172, 440.68839283336604], 0.38817819536670095, 1.6991343663814233, -inf, 0.2970304006817368, 0.5780146438489804, 0.2, 1e-6),
        ("wide at home", 7.623059031062203, 13.934495573470269, [0.; 3], 0.38817819536670095, 1.6991343663814233, -inf, 0.2970304006817368, 0.5780146438489804, 0.0013601699902701216, 1e-6),
    ] {
        for sphere in [true, false] {
            let c = if sphere { a } else { c };
            let p = P { a, c, o, th, ph };
            let t = std::time::Instant::now();
            let got = geom_core::sym::with_session(budget, || {
                let over = |n: &str, x: f64| { let h = x * rel; Q::param_over(ParamSymbol::new(test_utils::symbol_id(n)), Interval::from_bounds(x - h, x + h), x - h, x + h) };
                let ra = over("ra", a); let s = S::<Q>::new(p, ra, if sphere { ra } else { over("rc", c) });
                let l = s.face(lo, hi, u0, Some(turn));
                let ls: Vec<&[_]> = l.iter().map(Vec::as_slice).collect();
                let surf = if sphere { Surface::Sphere { frame: Frame::new(s.o, s.k, s.x), radius: geom::Radius::fixture(s.a, Tol::witness()) } } else { s.surface() };
                match curved_face_loops(&surf, &ls, FaceSense::ALONG, band()) { Ok(m) => format!("area [{:.6e}, {:.6e}]", m.area.value().lo(), m.area.value().hi()), Err(e) => ty(&e) }
            }).0;
            println!("{nm} sphere={sphere}: {:.2} s {got}", t.elapsed().as_secs_f64());
        }
    }
}
/// Where the slow face spends its time.
#[test]
#[ignore = "review probe"]
fn slowest() {
    let S_ = std::env::var("REVIEW_OUT").unwrap();
    let text = std::fs::read_to_string(format!("{S_}/slow.txt")).unwrap();
    for line in text.lines() {
        let v: Vec<f64> = line.split_whitespace().skip(1).take(12).map(|s| s.parse().unwrap()).collect();
        for sphere in [true, false] {
            let (a, c) = (v[0], if sphere { v[0] } else { v[1] });
            let p = P { a, c, o: [v[2], v[3], v[4]], th: v[5], ph: v[6] };
            let t = std::time::Instant::now();
            let got = geom_core::sym::with_session(SymBudget { max_terms: 512, max_degree: 24 }, || {
                let over = |n: &str, x: f64| { let h = x * v[11]; Q::param_over(ParamSymbol::new(test_utils::symbol_id(n)), Interval::from_bounds(x - h, x + h), x - h, x + h) };
                let ra = over("ra", a); let s = S::<Q>::new(p, ra, if sphere { ra } else { over("rc", c) });
                let l = s.face(v[7], v[8], v[9], Some(v[10]));
                let ls: Vec<&[_]> = l.iter().map(Vec::as_slice).collect();
                let surf = if sphere { Surface::Sphere { frame: Frame::new(s.o, s.k, s.x), radius: geom::Radius::fixture(s.a, Tol::witness()) } } else { s.surface() };
                match curved_face_loops(&surf, &ls, FaceSense::ALONG, band()) { Ok(m) => format!("area [{:.6e}, {:.6e}]", m.area.value().lo(), m.area.value().hi()), Err(e) => ty(&e) }
            }).0;
            println!("a={a:.3} c={c:.3} turn={:.2e} rel={:.0e} sphere={sphere}: {:.2} s {got}", v[10], v[11], t.elapsed().as_secs_f64());
        }
    }
}
/// The ideal value against the enclosure of its STORED f64 record.
#[test]
#[ignore = "review probe"]
fn stored_against_ideal() {
    use core::f64::consts::PI;
    for (place, o, th) in [("home", [0.; 3], 0.), ("tilt", [0.; 3], 0.7), ("far", [600., -200., 90.], 0.7)] { for ratio in [1., 2., 10., 0.1, 100.] {
        let (a, c) = (1., ratio); let p = P { a, c, o, th, ph: 0.3 };
        let s = S::<f64>::new(p, a, c); let mut out = [0f64; 2]; let mut wid = 0f64;
        for i in 0..40 { let (u0, w) = (0.1 * i as f64, 0.5 + 0.1 * i as f64);
            let l = s.face(f64::NEG_INFINITY, f64::INFINITY, u0, Some(w)); let want = a * a * c * 2. * ((u0 + w) - u0);
            // about the centre, so the flux is the lune's share
            let about = |x: &LoopEdge<f64>| x.clone();
            let si: Surface<Interval> = s.surface().read_brackets(); let li: Vec<Vec<LoopEdge<Interval>>> = l.iter().map(|e| e.iter().map(|e| e.read_brackets()).collect()).collect();
            let ls: Vec<&[_]> = li.iter().map(Vec::as_slice).collect(); let lf: Vec<&[_]> = l.iter().map(Vec::as_slice).collect();
            let m = curved_face_loops(&si, &ls, FaceSense::ALONG, band()).unwrap(); let f = curved_face_loops(&s.surface(), &lf, FaceSense::ALONG, band()).unwrap();
            // area is place-free
            let want_a = { let q = (a * a - c * c).abs().sqrt(); if a == c { 2. * a * c * w } else if c > a { a * w * (a + c * c / q * q.atan2(a)) } else { a * w * (a + c * c / q * (q / c).asinh()) } };
            out[0] = out[0].max((m.area.lo() - want_a).max(want_a - m.area.hi()).max(0.) / want_a); out[1] = out[1].max((f.area - want_a).abs() / want_a); wid = wid.max((m.area.hi() - m.area.lo()) / want_a);
            let _ = (want, about, PI);
        }
        println!("{place} ratio={ratio}: area: ideal outside the stored record's enclosure by {:.1e}; f64 off by {:.1e}; enclosure {wid:.1e} wide (relative)", out[0], out[1]);
    } }
}
/// The mirror of the author's complement: what a wedge of a SOUTH cap leaves.
#[test]
#[ignore = "review probe"]
fn southern_complement() {
    for (a, c) in [(1., 1.), (1., 3.), (3., 1.)] {
        let s = S::<f64>::new(P { a, c, o: [0.; 3], th: 0., ph: 0. }, a, c);
        let l = backwards(&[s.polygon(&[(0., f64::NEG_INFINITY), (1., f64::NEG_INFINITY), (1., 0.2), (0., 0.2)])]);
        let ls: Vec<&[_]> = l.iter().map(Vec::as_slice).collect();
        println!("{a} {c}: {:.120}", format!("{:?}", curved_face_holding(&s.surface(), &ls, &[s.o + s.k * c], FaceSense::ALONG, band())));
    }
}
/// One Sym face by its turn and its box: REVIEW_ONE = "a c turn rel far terms".
#[test]
#[ignore = "review probe"]
fn one() {
    let v: Vec<f64> = std::env::var("REVIEW_ONE").unwrap().split_whitespace().map(|s| s.parse().unwrap()).collect();
    for sphere in [true, false] {
        let (a, c) = (v[0], if sphere { v[0] } else { v[1] });
        let p = P { a, c, o: if v[4] == 0. { [0.; 3] } else { [600., -200., 90.] }, th: if v[4] == 0. { 0. } else { 0.7 }, ph: 0.3 };
        let t = std::time::Instant::now();
        let got = geom_core::sym::with_session(SymBudget { max_terms: v[5] as usize, max_degree: if v[5] > 1000. { 128 } else { 24 } }, || {
            let over = |n: &str, x: f64| { let h = x * v[3]; Q::param_over(ParamSymbol::new(test_utils::symbol_id(n)), Interval::from_bounds(x - h, x + h), x - h, x + h) };
            let ra = over("ra", a); let s = S::<Q>::new(p, ra, if sphere { ra } else { over("rc", c) });
            let l = s.face(-0.35, 0.8, 0.3, if v[2] == 0. { None } else { Some(v[2]) });
            go(&s, &l, sphere, |x| x.value().hi() - x.value().lo())
        }).0;
        println!("a={a} c={c} turn={:.1e} rel={:.0e} far={} terms={} sphere={sphere}: {:.2} s {got}", v[2], v[3], v[4], v[5], t.elapsed().as_secs_f64());
    }
}
/// A seam region of a spheroid's faces reads as its sphere's.
#[test]
#[ignore = "review probe"]
fn seams() {
    let (n, z) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut rows = vec![];
    for (a, c) in [(1., 1.), (1., 10.), (10., 1.), (3., 0.5)] {
        let s = S::<f64>::new(P { a, c, o: [3., 1., -2.], th: 0.7, ph: 0.3 }, a, c);
        let lune = |u0: f64, w: f64| s.polygon(&[(u0, z), (u0 + w, z), (u0 + w, n), (u0, n)]);
        let zone = |u0: f64, w: f64, lo: f64, hi: f64| s.polygon(&[(u0, lo), (u0 + w, lo), (u0 + w, hi), (u0, hi)]);
        let tau = core::f64::consts::TAU;
        let cases: Vec<(Vec<Vec<LoopEdge<f64>>>, Vec<Vec<LoopEdge<f64>>>)> = vec![
            (vec![], vec![lune(0., 2.), lune(2., tau - 2.)]),
            (vec![], vec![lune(0., 1.), lune(1., 2.), lune(3., tau - 3.)]),
            (vec![zone(0., 2., -0.3, 0.5)], vec![zone(0., 1., -0.3, 0.5), zone(1., 1., -0.3, 0.5)]),
            (vec![zone(0., 2., 0.3, n)], vec![zone(0., 1., 0.3, n), zone(1., 1., 0.3, n)]),
            (vec![stated(vec![s.rim(0.2, 0., tau, true, (0, 0))])], vec![zone(0., 3., 0.2, n), zone(3., tau - 3., 0.2, n)]),
        ];
        let mut row = vec![];
        for (b, m) in &cases { for flip in 0..4u32 {
            let b: Vec<&[_]> = b.iter().map(Vec::as_slice).collect(); let ms: Vec<&[_]> = m.iter().map(Vec::as_slice).collect();
            let l = seam_loops(&s.surface(), &b, &ms, band()).unwrap();
            let claims: Vec<(bool, core::ops::Range<usize>)> = (0..ms.len()).map(|i| (flip >> i.min(1) & 1 == 0, i..i + 1)).collect();
            row.push(format!("{:.60} {:.60}", format!("{:?}", sphere_region_material_sign(&l, band())), format!("{:?}", sphere_region_cover(&l, &claims, band()))));
        } }
        rows.push(row);
    }
    for r in &rows[0] { println!("{r}"); }
    println!("same on every spheroid as on the round one: {}", rows.iter().all(|r| r == &rows[0]));
}
