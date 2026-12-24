//! Review probes. Not for merge.
#![allow(clippy::all, clippy::pedantic, unused)]

use super::on_surface::Charted;
use super::*;
use crate::keys::SurfaceKey;
use crate::{SketchLine, SketchSegment};
use geom::{Circle, Curve3, Ellipse, Frame, Line, Surface};
use geom_core::*;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

use super::review_draw::*;

fn sk(s: &SketchSegment<f64>, e: Point2<f64>) -> std::result::Result<SketchSpan<f64>, SketchSpanRefusal> {
    match s { SketchSegment::Line(l) => Ok(SketchSpan::line(l, e)), SketchSegment::Arc { a, b, arc } => SketchSpan::arc(*a, *b, *arc), _ => panic!() }
}
fn show<T: Decide + geom::StoresFoot>(r: &Result<Meetings<T>, MeetRefusal<T>>) -> String {
    match r {
        Ok(m) => format!("Ok shared {} {:?}", m.shared.is_some(), m.points.iter().map(|p| (p.point, p.on_a, p.on_b)).collect::<Vec<_>>()),
        Err(e) => format!("Err {:?} found {}", e.fault, e.found.len()),
    }
}
fn reason<T: Real>(f: &MeetRefusal<T>) -> String {
    match f.fault {
        MeetFault::Escalated(i) => format!("esc {}", i.predicate.unwrap_or("?")),
        MeetFault::Touch(i) => format!("touch {}", i.predicate.unwrap_or("?")),
        MeetFault::Unsettled(u) => format!("uns {u:?}"),
        o => format!("{o:?}"),
    }
}

fn check(tag: &str, a: &D, b: &D, fr: &Frame<f64>, z: f64, got: &Result<Meetings<f64>, MeetRefusal<f64>>, tol: f64) -> Option<String> {
    let truth = oracle(a, b);
    let near_end = truth.iter().any(|&(ta, tb, _)| a.holds(ta).1 < 1e-6 || b.holds(tb).1 < 1e-6);
    let m = match got { Ok(m) => m, Err(e) => return Some(format!("R {}", reason(e))) };
    let mut bad = vec![];
    for (_, _, p) in &truth {
        let p3 = fr.at_local((p[0], p[1], 0.));
        if !m.points.iter().any(|q| (q.point - p3).norm() < tol) { bad.push(format!("MISSED {p:?}")) }
    }
    for q in &m.points {
        // own places
        for (d, h) in [(a, q.on_a), (b, q.on_b)] {
            let (t0, t1) = d.span();
            let t = match h { Hit::On { t, .. } => t, Hit::End(SpanEnd::Start) => t0, Hit::End(SpanEnd::Stop) => t1 };
            if t < t0 - 1e-9 || t > t1 + 1e-9 { bad.push(format!("PARAM {t} out of {t0} {t1}")) }
            let e = d.at(t);
            let e = (fr.at_local((e[0], e[1], 0.)) - q.point).norm();
            if e > 3. * z + 2e-12 { bad.push(format!("OFF {e:e}")) }
        }
        let (x, y, _) = fr.local(q.point);
        if !truth.iter().any(|(_, _, p)| (p[0] - x).hypot(p[1] - y) < tol) { bad.push(format!("FALSE? {x} {y}")) }
    }
    if m.points.len() != truth.len() { bad.push(format!("COUNT {} vs {}", m.points.len(), truth.len())) }
    if bad.is_empty() { None } else { Some(format!("B {tag} {} | {a:?} | {b:?} | {}", bad.join(";"), show(got))) }
}

fn caught(f: impl FnOnce() -> String) -> String {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| "PANICKED".into())
}

fn on_record<'a>(fr: &Frame<f64>, cs: &'a [Curve3<f64>; 2], s: [(f64, f64); 2]) -> InOnePlane<'a, f64> {
    let k = SurfaceKey::default();
    let rec = Charted::record(k, &Surface::Plane { frame: *fr });
    InOnePlane::on_record(&rec, [(k, Span::new(&cs[0], s[0])), (k, Span::new(&cs[1], s[1]))]).unwrap()
}

#[test]
fn fuzz_crossings() {
    let n: u64 = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let aspect: f64 = std::env::var("ASPECT").ok().and_then(|s| s.parse().ok()).unwrap_or(20.);
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10. * z).unwrap();
        for (ka, kb) in [(0, 0), (0, 1), (1, 0), (0, 2), (2, 0), (1, 1), (1, 2), (2, 1), (2, 2)] {
            let mut r = Rng(77 + ka * 10 + kb);
            let mut tally: BTreeMap<String, usize> = BTreeMap::new();
            let mut order = 0;
            let mut bads = 0;
            for _ in 0..n {
                let (a, b) = pair(&mut r, ka, kb, aspect);
                let fr = frame(r.n(3));
                let (ca, cb) = (a.curve(&fr), b.curve(&fr));
                let cs = [ca.clone(), cb.clone()];
                let sc = [cb, ca];
                let got = on_record(&fr, &cs, [a.span(), b.span()]).meet(band);
                let rev = on_record(&fr, &sc, [b.span(), a.span()]).meet(band);
                let d3 = meet(&Span::new(&cs[0], a.span()), &Span::new(&cs[1], b.span()), band);
                if got.is_ok() != rev.is_ok() { order += 1 }
                if let (Ok(x), Ok(y)) = (&got, &rev) { if x.points.len() != y.points.len() { println!("ORDER {a:?} {b:?} {} {}", show(&got), show(&rev)) } }
                if d3.is_ok() && got.is_err() { *tally.entry(format!("meet ok, door refuses: {}", reason(got.as_ref().err().unwrap()))).or_default() += 1; }
                if let (Ok(x), Ok(y)) = (&got, &d3) { if x.points.len() != y.points.len() { println!("DIFF3D {a:?} {b:?} {} {}", show(&got), show(&d3)) } }
                for (t, g, p, q) in [("ab", &got, &a, &b), ("ba", &rev, &b, &a)] {
                    match check(t, p, q, &fr, z, g, (1e-5f64).max(z * 30.)) {
                        None => *tally.entry("ok".into()).or_default() += 1,
                        Some(s) if s.starts_with('R') => *tally.entry(s).or_default() += 1,
                        Some(s) => { *tally.entry("BAD".into()).or_default() += 1; bads += 1; if bads <= 3 { println!("z {z:e} {s}") } }
                    }
                }
            }
            println!("z {z:e} kinds {ka}{kb} order-split {order}: {tally:?}");
        }
    }
}

/// read_placed's gap in the two orders: point on b, ta wrong.
#[test]
fn gap_is_vacuous_when_the_point_is_the_second_spans() {
    use super::pose::{Candidate, Root};
    let band = Band::new(1e-9, 1e-8).unwrap();
    let line = |y: f64| Curve3::Line(Line::chord(Point3::new(0., y, 0.), Point3::new(1., y, 0.)).0);
    let (a, b) = (line(0.), line(0.1));
    for (who, y) in [("a's point", 0.0), ("b's point", 0.1)] {
        let mut f = Found::default();
        f.read_placed(&Span::new(&a, (0., 1.)), &Span::new(&b, (0., 1.)),
            Candidate { point: Point3::new(0.5, y, 0.), ta: 0.5, tb: 0.5, bound: None, root: Root::Crossing }, band);
        println!("{who}: points {:?} held {:?}", f.points.iter().map(|m| (m.point, m.on_a, m.on_b)).collect::<Vec<_>>(), f.held);
    }
}

/// Large circles: a root placed past the band, both orders.
#[test]
fn big_radius_orders() {
    for z in [1e-12, 1e-11, 1e-9] {
        let band = Band::new(z, 10. * z).unwrap();
        for rad in [1e2, 1e3, 1e4, 1e5, 1e6] {
            let mut r = Rng(5);
            let mut t: BTreeMap<String, usize> = BTreeMap::new();
            let mut worst = [0f64; 3];
            for _ in 0..200 {
                let ph = r.u(-PI, PI);
                let c = D::C([0., 0.], rad, ph, (-1., 1.), true);
                let p = c.at(r.u(-0.9, 0.9));
                let l = D::L(p, r.u(-PI, PI), (-1., 1.));
                let fr = frame(0);
                let cs = [l.curve(&fr), c.curve(&fr)];
                let sc = [c.curve(&fr), l.curve(&fr)];
                let run = |cs: &[Curve3<f64>; 2], s| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| on_record(&fr, cs, s).meet(band)));
                let (Ok(one), Ok(two)) = (run(&cs, [l.span(), c.span()]), run(&sc, [c.span(), l.span()])) else { *t.entry(format!("door PANICKED / meet {}", if meet(&Span::new(&cs[0], l.span()), &Span::new(&cs[1], c.span()), band).is_ok() { "ok" } else { "refuses" })).or_default() += 1; continue; };
                let d3 = meet(&Span::new(&cs[0], l.span()), &Span::new(&cs[1], c.span()), band);
                let d3r = meet(&Span::new(&sc[0], c.span()), &Span::new(&sc[1], l.span()), band);
                let k = |x: &Result<Meetings<f64>, MeetRefusal<f64>>| match x { Ok(m) => format!("ok{}", m.points.len()), Err(e) => reason(e) };
                *t.entry(format!("line-first {} / circle-first {} / meet {} / {}", k(&one), k(&two), k(&d3), k(&d3r))).or_default() += 1;
                for (i, (g, x)) in [(&one, &cs), (&two, &sc), (&d3, &cs)].into_iter().enumerate() {
                    if let Ok(m) = g { for q in &m.points {
                        let ev = |c: &Curve3<f64>, h: Hit<f64>, s: (f64, f64)| match h { Hit::On { t, .. } => c.eval(t), Hit::End(SpanEnd::Start) => c.eval(s.0), _ => c.eval(s.1) };
                        let (sa, sb) = if i == 1 { (c.span(), l.span()) } else { (l.span(), c.span()) };
                        worst[i] = worst[i].max((ev(&x[0], q.on_a, sa) - ev(&x[1], q.on_b, sb)).norm());
                    } }
                }
            }
            println!("z {z:e} R {rad:e}: worst gap line-first {:e} circle-first {:e} meet {:e}; {t:?}", worst[0], worst[1], worst[2]);
        }
    }
}

/// A short arc whose circle's plane is turned about the arc's chord: every
/// point of the span is within the zero of the face.
#[test]
fn tilted_short_arc() {
    let z = 1e-9;
    let band = Band::new(z, 10. * z).unwrap();
    for (rad, len) in [(1.0f64, 0.2), (1., 0.05), (1., 0.02), (1., 0.01), (1., 0.0055), (1., 0.0053), (1., 0.004), (1., 1e-3), (100., 0.1), (100., 1.)] {
        let half = len / 2. / rad;
        let sag = rad * (1. - half.cos());
        // heights over the span = sag * sin(phi) at most
        let phi = (0.5 * z / sag).min(0.3f64);
        // chord on the x axis at y = 0, arc bulging to +y, plane turned by phi about x.
        let up = Vec3::new(0., phi.cos(), phi.sin());
        let n = Vec3::new(1., 0., 0.).cross(up);
        let centre = Point3::origin() + up * (-(rad * half.cos()));
        let c = Curve3::Circle(Circle::new(Frame::new(centre, n, up), Size::fixture(rad)));
        let span = Span::new(&c, (-half, half));
        let tier3 = crate::read_edge_incidence_held(&c, -half, half, &Surface::Plane { frame: frame(0) }, band).is_ok();
        println!("tier 3 reads the edge on the plane: {tier3}");
        let far = (0..=100).map(|i| c.eval(-half + 2. * half * i as f64 / 100.).z.abs()).fold(0., f64::max);
        let top = c.eval(0.0);
        let fr = frame(0);
        // a T: a line in the plane that ends at the arc's own middle; and one that crosses it there.
        for (name, l) in [("T", D::L([top.x, top.y], PI / 2., (0., 1.))), ("cross", D::L([top.x, top.y], PI / 2., (-1., 1.)))] {
            let lc = l.curve(&fr);
            let k = SurfaceKey::default();
            let rec = Charted::record(k, &Surface::Plane { frame: fr });
            let got = caught(|| show(&InOnePlane::on_record(&rec, [(k, span), (k, Span::new(&lc, l.span()))]).unwrap().meet(band)));
            let d3 = meet(&span, &Span::new(&lc, l.span()), band);
            println!("r {rad} len {len} phi {phi:e} height {far:e} rφ²/2 {:e} {name}: true {top:?}\n   door {got}\n   meet {}", rad * phi * phi / 2., show(&d3));
        }
    }
}

/// An edge definitely off its face on the right record.
#[test]
fn edge_off_its_face() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let fr = frame(0);
    let k = SurfaceKey::default();
    let rec = Charted::record(k, &Surface::Plane { frame: fr });
    let a = Curve3::Line(Line::chord(Point3::new(-1., 0., 0.), Point3::new(1., 0., 0.)).0);
    for h in [1e-8, 1e-3, 5.] {
        let b = Curve3::Line(Line::chord(Point3::new(0., -1., h), Point3::new(0., 1., h)).0);
        let (sa, sb) = (Span::new(&a, (0., 2.)), Span::new(&b, (0., 2.)));
        println!("h {h}: door {} | meet {}", show(&InOnePlane::on_record(&rec, [(k, sa), (k, sb)]).unwrap().meet(band)), show(&meet(&sa, &sb, band)));
    }
    // square to the plane
    let b = Curve3::Line(Line::chord(Point3::new(0.5, 0., -1.), Point3::new(0.5, 0., 1.)).0);
    println!("perpendicular: {}", show(&InOnePlane::on_record(&rec, [(k, Span::new(&a, (0., 2.))), (k, Span::new(&b, (0., 2.)))]).unwrap().meet(band)));
}

type Iv = Interval;
fn iv(x: f64) -> Iv { <Iv as Real>::from_f64(x) }
fn door_iv(fr: &Frame<f64>, cs: &[Curve3<f64>; 2], s: [(f64, f64); 2], band: Band) -> Result<Meetings<Iv>, MeetRefusal<Iv>> {
    use geom_core::lift::Stated;
    let k = SurfaceKey::default();
    let rec = Charted::record(k, &Surface::Plane { frame: fr.fixture_at(iv) });
    let c = [cs[0].fixture_at(Stated(iv)), cs[1].fixture_at(Stated(iv))];
    let q = |(x, y): (f64, f64)| (iv(x), iv(y));
    InOnePlane::on_record(&rec, [(k, Span::new(&c[0], q(s[0]))), (k, Span::new(&c[1], q(s[1])))]).unwrap().meet(band)
}
fn kinds<T: Real>(r: &Result<Meetings<T>, MeetRefusal<T>>) -> String {
    match r {
        Ok(m) => { let mut v: Vec<_> = m.points.iter().map(|p| { let h = |h: &Hit<T>| match h { Hit::On { .. } => "on", Hit::End(_) => "end" };
            format!("{}-{} {}", h(&p.on_a), h(&p.on_b), match p.kind { MeetingKind::Crossing => "x", MeetingKind::Touch { .. } => "touch", MeetingKind::AtEnd => "atend", MeetingKind::Along => "along", MeetingKind::Undecided => "und" }) }).collect(); v.sort(); format!("ok {}{v:?}", if m.shared.is_some() { "shared " } else { "" }) }
        Err(e) => format!("R {}", reason(e)),
    }
}

/// Touches: b's carrier moved and turned to touch a at a drawn point.
#[test]
fn fuzz_touches() {
    let n = 60;
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10. * z).unwrap();
        for aspect in [2.0, 20., 200.] { for (ka, kb) in [(0, 1), (1, 0), (1, 1), (0, 2), (2, 0), (1, 2), (2, 1), (2, 2)] {
            let mut r = Rng(31 + 10 * ka + kb);
            let mut t: BTreeMap<String, usize> = BTreeMap::new();
            let (mut away, mut arcgap, mut arcfar) = (0f64, 0f64, 0f64);
            for _ in 0..n {
                let (mut a, mut b) = (draw(&mut r, ka, aspect), draw(&mut r, kb, aspect));
                for d in [&mut a, &mut b] { if let D::L(_, _, s) = d { *s = (-1., 1.5) } }
                let mid = |r: &mut Rng, d: &D| { let (p, q) = d.span(); p + (q - p) * r.u(0.3, 0.7) };
                let (ta, tb) = (mid(&mut r, &a), mid(&mut r, &b));
                let h = 1e-6;
                let dirn = |d: &D, t: f64| { let (p, q) = (d.at(t - h), d.at(t + h)); (q[1] - p[1]).atan2(q[0] - p[0]) };
                // externally: put the centres on opposite sides
                let ang = dirn(&a, ta) - dirn(&b, tb);
                let side = |d: &D, t: f64| { let c = match d { D::L(..) => return 0., D::C(c, ..) | D::E(c, ..) => *c }; let (p, w) = (d.at(t), dirn(d, t)); (-(c[0] - p[0]) * w.sin() + (c[1] - p[1]) * w.cos()).signum() };
                let flip = if side(&a, ta) * side(&b, tb) > 0. { PI } else { 0. };
                match &mut b { D::L(_, d, _) => *d += ang, D::C(_, _, d, _, _) | D::E(_, _, d, _, _) => *d += ang + flip }
                let (p, q) = (a.at(ta), b.at(tb));
                b.mv([p[0] - q[0], p[1] - q[1]]);
                // a central difference leaves an angle error ~1e-10; put it back by reading imp's sign is not worth it
                let fr = frame(r.n(3));
                let cs = [a.curve(&fr), b.curve(&fr)];
                let got = on_record(&fr, &cs, [a.span(), b.span()]).meet(band);
                let gi = door_iv(&fr, &cs, [a.span(), b.span()], band);
                *t.entry(format!("f64 {}", kinds(&got))).or_default() += 1;
                *t.entry(format!("ivl {}", kinds(&gi))).or_default() += 1;
                if let Ok(m) = &got { for q in &m.points {
                    away = away.max((q.point - fr.at_local((p[0], p[1], 0.))).norm());
                    if let MeetingKind::Touch { arc, .. } = &q.kind { for (sa, sb) in arc.ends {
                        arcgap = arcgap.max((cs[0].eval(sa) - cs[1].eval(sb)).norm());
                        arcfar = arcfar.max((cs[0].eval(sa) - q.point).norm());
                        let (Hit::On { t, .. }) = q.on_a else { continue };
                        if (sa - t).abs() > 1.0 { println!("ARC PARAM {sa} vs {t} {a:?} {b:?}") }
                        if let Hit::On { t, .. } = q.on_b { if (sb - t).abs() > 1.0 { println!("ARC PARAM B {sb} vs {t} span {:?} kinds {ka}{kb}", b.span()) } }
                    } }
                } }
            }
            println!("z {z:e} aspect {aspect} {ka}{kb} away {away:e} arc-end gap {arcgap:e} arc reach {arcfar:e} {t:?}");
        } }
    }
}

/// a's end stands δ off b, on the side a leaves by.
#[test]
fn fuzz_t_joints() {
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10. * z).unwrap();
        for (ka, kb) in [(0, 0), (0, 1), (1, 0), (0, 2), (2, 0), (1, 1), (1, 2), (2, 1), (2, 2)] {
            let mut r = Rng(131 + 10 * ka + kb);
            let mut t: BTreeMap<String, usize> = BTreeMap::new();
            for i in 0..80 {
                let (mut a, b) = (draw(&mut r, ka, 50.), draw(&mut r, kb, 50.));
                let k = [0., 0.5, 0.9, 1.1, 5., 9., 11., 30.][i % 8];
                let (t0, _) = a.span();
                let (p, q) = b.span();
                let tb = p + (q - p) * r.u(0.05, 0.95);
                let h = 1e-6;
                let (x, y) = (b.at(tb - h), b.at(tb + h));
                let w = (y[1] - x[1]).atan2(y[0] - x[0]);
                let mut nn = [-w.sin(), w.cos()];
                let (x, y) = (a.at(t0), a.at(t0 + h));
                let v = [(y[0] - x[0]) , (y[1] - x[1])];
                let l = v[0].hypot(v[1]);
                let s = (v[0] * nn[0] + v[1] * nn[1]) / l;
                if s.abs() < 0.2 { continue }
                if s < 0. { nn = [-nn[0], -nn[1]] }
                let (p, q) = (b.at(tb), a.at(t0));
                a.mv([p[0] - q[0] + nn[0] * k * z, p[1] - q[1] + nn[1] * k * z]);
                let fr = frame(r.n(3));
                let cs = [a.curve(&fr), b.curve(&fr)];
                let sc = [b.curve(&fr), a.curve(&fr)];
                let at_end = |m: &Meetings<f64>, first: bool| m.points.iter().any(|q| if first { q.on_a == Hit::End(SpanEnd::Start) } else { q.on_b == Hit::End(SpanEnd::Start) });
                let g = on_record(&fr, &cs, [a.span(), b.span()]).meet(band);
                let gr = on_record(&fr, &sc, [b.span(), a.span()]).meet(band);
                let w = |g: &Result<Meetings<f64>, MeetRefusal<f64>>, f| match g { Ok(m) => if at_end(m, f) { "end".to_string() } else { "none".into() }, Err(e) => reason(e) };
                let gi = door_iv(&fr, &cs, [a.span(), b.span()], band);
                let i = match &gi { Ok(m) => if m.points.iter().any(|q| matches!(q.on_a, Hit::End(SpanEnd::Start))) { "end".to_string() } else { "none".into() }, Err(e) => reason(e) };
                *t.entry(format!("k {k}: {} / rev {} / ivl {i}", w(&g, true), w(&gr, false))).or_default() += 1;
            }
            println!("z {z:e} {ka}{kb} {t:#?}");
        }
    }
}

/// Heights play no part: the same edges lifted off the plane give the same log and answer.
#[test]
fn lifted_edges_read_the_same() {
    let mut diff = 0; let mut n = 0;
    let bad = ["Tilt", "PlaneApart", "SlantTight", "LevelFlat", "Height", "Across"];
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for z in [1e-6, 1e-9, 1e-12] { let band = Band::new(z, 10. * z).unwrap();
        for (ka, kb) in [(0, 0), (0, 1), (1, 0), (0, 2), (2, 0), (1, 1), (1, 2), (2, 1), (2, 2)] {
            let mut r = Rng(400 + ka * 10 + kb);
            for _ in 0..60 {
                let (a, mut b) = pair(&mut r, ka, kb, 20.);
                if r.n(2) == 0 { let d = r.lg(0.1 * z, 1e3 * z); b.mv([d, -d]); }
                let fr = frame(0);
                let up = |h: f64| Frame::new(Point3::new(0., 0., h), Vec3::new(0., 0., 1.), Vec3::new(1., 0., 0.));
                let run = |h: [f64; 2]| { let cs = [a.curve(&up(h[0])), b.curve(&up(h[1]))];
                    let (g, rec) = k_stats::detached(|| on_record(&fr, &cs, [a.span(), b.span()]).meet(band));
                    let sides = match &g { Ok(m) => format!("{:?}", m.points.iter().map(|p| (p.point.x, p.point.y, p.on_a, p.on_b)).collect::<Vec<_>>()), Err(e) => format!("{:?} {}", e.fault, e.found.len()) };
                    let names: Vec<_> = rec.recorded().verdicts.iter().map(|v| v.predicate.to_string()).chain(rec.recorded().escalations.iter().map(|e| e.predicate().to_string())).collect();
                    (format!("{sides} {:?}", rec.recorded()), names) };
                let (x, names) = run([0., 0.]); let (y, _) = run([3.7, -12.1]);
                for q in names { *rows.entry(format!("{ka}{kb} {q}")).or_default() += 1; }
                n += 1; if x != y { diff += 1; if diff < 3 { println!("DIFF {a:?} {b:?}\n{x}\n{y}") } }
            }
        } }
    println!("{n} pairs, {diff} differ when lifted");
    for (q, c) in rows { if bad.iter().any(|b| q.contains(b)) { println!("coplanarity row read: {q} {c}") } }
}

/// Order and record place: what the door says of one pair, in the gap's neighbourhood.
#[test]
fn order_near_the_band() {
    for z in [1e-6, 1e-9, 1e-12] { let band = Band::new(z, 10. * z).unwrap();
        for (ka, kb) in [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)] {
            let mut r = Rng(700 + ka * 10 + kb);
            let mut t: BTreeMap<String, usize> = BTreeMap::new();
            for _ in 0..150 {
                let (a, mut b) = pair(&mut r, ka, kb, 20.);
                // move an end of b near a
                let e = b.at(b.span().0); let (tx, k) = (a.span().0 + (a.span().1 - a.span().0) * r.u(0.1, 0.9), r.lg(0.1, 30.));
                let p = a.at(tx); let g = r.u(-PI, PI);
                b.mv([p[0] - e[0] + k * z * g.cos(), p[1] - e[1] + k * z * g.sin()]);
                let fr = frame(r.n(2));
                let cs = [a.curve(&fr), b.curve(&fr)]; let sc = [b.curve(&fr), a.curve(&fr)];
                let x = on_record(&fr, &cs, [a.span(), b.span()]).meet(band); let y = on_record(&fr, &sc, [b.span(), a.span()]).meet(band).map(|m| Meetings { points: m.points.into_iter().map(|p| p.swapped()).collect(), ..m });
                let d3 = meet(&Span::new(&cs[0], a.span()), &Span::new(&cs[1], b.span()), band);
                let (x, y, d) = (kinds(&x), kinds(&y), kinds(&d3));
                if x != y { *t.entry(format!("ORDER {x} | {y}")).or_default() += 1 }
                if ka != 2 && kb != 2 || ka == 0 { if x != d && !d.starts_with('R') { *t.entry(format!("DOOR {x} | MEET {d}")).or_default() += 1 } }
            }
            println!("z {z:e} {ka}{kb}: {t:?}");
        } }
}

/// The sketch lowering.
#[test]
fn sketch_lowering() {
    let mut worst = 0f64;
    for rad in [1e-3, 1.0, 1e3, 1e6] { for sweep in [1e-6, 1e-3, 1.0, 3.0, TAU - 1e-9, TAU - 1e-3, TAU] { for sg in [1., -1.] { for ph in [0.0, 0.3, 2.5, -3.0] {
        let c = Point2::new(0.25 - rad * 0.5, 7.0);
        let at = |t: f64| Point2::new(c.x + rad * t.cos(), c.y + rad * t.sin());
        let (a, b) = (at(ph), at(ph + sg * sweep));
        let s = sk(&SketchSegment::Arc { a, b, arc: Arc2 { centre: c, radius: rad, sweep: sg * sweep } }, b).unwrap();
        // read it through a line crossing at its middle, square to it
        let m = ph + sg * sweep / 2.; let l = (rad * sweep / 4.).min(0.25);
        let (p, q) = (Point2::new(c.x + (rad - l) * m.cos(), c.y + (rad - l) * m.sin()), Point2::new(c.x + (rad + l) * m.cos(), c.y + (rad + l) * m.sin()));
        let ln = sk(&SketchSegment::Line(SketchLine::through(p, q).unwrap()), q).unwrap();
        for z in [1e-9, 1e-12] { let band = Band::new(z, 10. * z).unwrap();
            let got = caught(|| { let g = InOnePlane::in_sketch(s.clone(), ln.clone()).meet(band);
                match &g { Ok(x) if x.points.len() == 1 => { let Hit::On { t, .. } = x.points[0].on_a else { return kinds(&g) }; let e = (t - sweep / 2.).abs() * rad; if e < 1e-15 * rad * 8. + 1e-15 { "good".into() } else { format!("t off by {e:e} m") } } _ => kinds(&g) } });
            if got != "good" { println!("z {z:e} R {rad:e} sweep {} ph {ph}: {got}", sg * sweep) }
        }
    } } } }
    // an end off its carrier by k zeros
    for k in [0.5, 5., 11.] { let z = 1e-9; let band = Band::new(z, 10. * z).unwrap();
        let (a, b) = (Point2::new(1., 0.), Point2::new(0., 1. + k * z));
        let s = sk(&SketchSegment::Arc { a, b, arc: Arc2 { centre: Point2::new(0., 0.), radius: 1., sweep: PI / 2. } }, b).unwrap();
        let q = Point2::new(-1., 2.); let l = sk(&SketchSegment::Line(SketchLine::through(b, q).unwrap()), q).unwrap();
        println!("end {k} zeros off its arc: {}", caught(|| kinds(&InOnePlane::in_sketch(s, l).meet(band))));
    }
}

/// The tangent of a meeting, against a finite difference.
#[test]
fn dual_tangent() {
    use geom_core::lift::Stated;
    type Du = Dual<f64>;
    // a line sliding up with x across a circle turning plane-free: y = x
    let run = |x: f64| { let c = Curve3::Circle(Circle::new(frame(1), Size::fixture(2.0))); let f = frame(1);
        let p = f.at_local((0., x, 0.)); let l = Curve3::Line(Line { origin: p, dir: f.u_ref_unit() }); [l, c] };
    let band = Band::new(1e-9, 1e-8).unwrap();
    let v = |x: f64| { let m = on_record(&frame(1), &run(x), [(0., 3.), (-1., 1.)]).meet(band).unwrap(); let q = m.points[0]; (q.point, match q.on_a { Hit::On { t, .. } => t, _ => f64::NAN }, match q.on_b { Hit::On { t, .. } => t, _ => f64::NAN }) };
    let h = 1e-6; let (p, q) = (v(0.7 - h), v(0.7 + h));
    println!("finite: dp {:?} dta {} dtb {}", (q.0 - p.0) * (0.5 / h), (q.1 - p.1) / 2. / h, (q.2 - p.2) / 2. / h);
    let f64s = |x: f64| <Du as Real>::from_f64(x);
    let fd = frame(1).fixture_at(f64s);
    let [_, c] = run(0.7); let c = c.fixture_at(Stated(f64s));
    let x = Dual::new(0.7, 1.0);
    let o = fd.origin() + fd.v_ref() * x;
    let l = Curve3::Line(Line { origin: o, dir: fd.u_ref_unit() });
    let k = SurfaceKey::default(); let rec = Charted::record(k, &Surface::Plane { frame: fd });
    let (sl, sc) = (Span::new(&l, (f64s(0.), f64s(3.))), Span::new(&c, (f64s(-1.), f64s(1.))));
    for e in [[(k, sl), (k, sc)], [(k, sc), (k, sl)]] { let m = InOnePlane::on_record(&rec, e).unwrap().meet(band).unwrap(); println!("dual: {:?} {:?} {:?}", m.points[0].point, m.points[0].on_a, m.points[0].on_b); }
}

/// The gap's side for a circle and an ellipse, and at Interval; and with one mutant (3) the fix.
#[test]
fn vacuous_gap_by_arm() {
    for (z, rad) in [(1e-12, 1e4), (1e-11, 1e5)] { let band = Band::new(z, 10. * z).unwrap();
        for (ka, kb) in [(0u64, 1u64), (1, 0), (1, 2), (2, 1)] {
            let mut r = Rng(91); let mut t: BTreeMap<String, usize> = BTreeMap::new(); let mut worst = 0f64; let mut past = 0;
            for _ in 0..200 {
                let ph = r.u(-PI, PI); let c = D::C([0., 0.], rad, ph, (-1., 1.), true); let p = c.at(r.u(-0.9, 0.9));
                let other = if ka == 0 || kb == 0 { D::L(p, r.u(-PI, PI), (-1., 1.)) } else { let mut e = D::E([0., 0.], (2., 1.), r.u(-PI, PI), (0.2, 1.4), true); let q = e.at(r.u(0.4, 1.2)); e.mv([p[0] - q[0], p[1] - q[1]]); e };
                let (a, b) = if ka == 1 { (c, other) } else { (other, c) };
                let fr = frame(0); let cs = [a.curve(&fr), b.curve(&fr)];
                let Ok(g) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| on_record(&fr, &cs, [a.span(), b.span()]).meet(band))) else { *t.entry("PANIC".into()).or_default() += 1; continue };
                *t.entry(kinds(&g)).or_default() += 1;
                if let Ok(m) = g { for q in m.points { if let (Hit::On { t: s, margin }, Hit::On { t: u, .. }) = (q.on_a, q.on_b) { let d = (cs[0].eval(s) - cs[1].eval(u)).norm(); if d > worst { worst = d; println!("  gap {d:e}, margin said {margin:?}") } if d > 10. * z { past += 1 } } } }
            }
            println!("z {z:e} R {rad:e} kinds {ka}{kb}: worst gap {worst:e}, {past} meetings past K·ε; {t:?}");
        } }
}

/// Whether the 3-D door's touch arc is on another turn from the meeting too.
#[test]
fn arc_turns() {
    let band = Band::new(1e-9, 1e-8).unwrap(); let fr = frame(0);
    for w in [0., 3., -2.] { let c = D::C([0., 1.], 1.0, -PI / 2., (-1. + w * TAU, 1. + w * TAU), true); let l = D::L([0., 0.], 0., (-1., 1.)); let c2 = D::C([0., -2.], 2.0, PI / 2., (-1. + w * TAU, 1. + w * TAU), true); let e2 = D::E([0., -2.], (2.0, 1.0), PI / 2., (-1. + w * TAU, 1. + w * TAU), true);
        for (n, x, y) in [("line-circle", l, c), ("circle-line", c, l), ("circle-circle", c, c2), ("circle-ellipse", c, e2), ("ellipse-circle", e2, c)] {
            let cs = [x.curve(&fr), y.curve(&fr)];
            for (d, g) in [("door", on_record(&fr, &cs, [x.span(), y.span()]).meet(band)), ("meet", meet(&Span::new(&cs[0], x.span()), &Span::new(&cs[1], y.span()), band))] {
                let m = match g { Ok(m) => m, Err(e) => { println!("{n} {d} refuses {}", reason(&e)); continue } };
                for q in m.points { let t = |h| match h { Hit::On { t, .. } => t, _ => f64::NAN }; if let MeetingKind::Touch { arc } = q.kind { println!("turns {w} {n} {d}: at ({:.3}, {:.3}) arc {:.3?}", t(q.on_a), t(q.on_b), arc.ends) } }
            }
        } }
}

/// The door reads a vertex as its holder has it: a vertex 0.9 zeros off its carrier's end.
#[test]
fn holders_ends() {
    let z = 1e-9; let band = Band::new(z, 10. * z).unwrap(); let fr = frame(0); let k = SurfaceKey::default(); let rec = Charted::record(k, &Surface::Plane { frame: fr });
    let v = Point3::new(1.0 + 0.9 * z, 0., 0.);
    let a = Curve3::Line(Line::chord(Point3::new(0., 0., 0.), Point3::new(1., 0., 0.)).0); let b = Curve3::Line(Line::chord(Point3::new(1. + 1.8 * z, 0., 0.), Point3::new(1. + 1.8 * z, 1., 0.)).0);
    for named in [false, true] { let (mut x, mut y) = (Span::new(&a, (0., 1.)), Span::new(&b, (0., 1.))); if named { x = x.joined(SpanEnd::Stop, v, band); y = y.joined(SpanEnd::Start, v, band); }
        println!("ends named at the vertex {named}: {}", kinds(&InOnePlane::on_record(&rec, [(k, x), (k, y)]).unwrap().meet(band))); }
}
