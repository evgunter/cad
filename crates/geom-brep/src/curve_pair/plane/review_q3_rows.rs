//! Second read's probes. They print, and assert little. Not for merge.
#![allow(clippy::all, clippy::pedantic, unused)]
use super::super::pose::{Candidate, Root};
use super::super::review_draw::*;
use super::super::*;
use super::*;
use geom::{Circle, Ellipse, Line};
use geom_core::lift::Stated;
use geom_core::*;
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

type Iv = Interval;
fn iv(x: f64) -> Iv { <Iv as Real>::from_f64(x) }
fn reason<T: Real>(f: &MeetRefusal<T>) -> String {
    match f.fault {
        MeetFault::Escalated(i) => format!("esc {}", i.predicate.unwrap_or("?")),
        MeetFault::Touch(i) => format!("touch {}", i.predicate.unwrap_or("?")),
        MeetFault::Unsettled(Unsettled::Meter { row }) => format!("uns {row:?}"),
        MeetFault::Unsettled(u) => format!("uns {u:?}"),
        o => format!("{o:?}"),
    }
}
fn kinds<T: Real>(r: &Result<Meetings<T>, MeetRefusal<T>>) -> String {
    match r {
        Ok(m) => { let mut v: Vec<_> = m.points.iter().map(|p| { let h = |h: &Hit<T>| match h { Hit::On { .. } => "on", Hit::End(SpanEnd::Start) => "start", Hit::End(_) => "stop" };
            format!("{}-{}", h(&p.on_a), h(&p.on_b)) }).collect(); v.sort(); format!("ok {}{v:?}", if m.shared.is_some() { "shared " } else { "" }) }
        Err(e) => format!("R {}", reason(e)),
    }
}
fn caught(f: impl FnOnce() -> String) -> String {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(90).collect::<String>()))
}
fn key() -> SurfaceKey { SurfaceKey::default() }
fn rec(f: &Frame<f64>) -> Charted<f64> { Charted::record(key(), &Surface::Plane { frame: *f }) }
fn door<'a>(f: &Frame<f64>, cs: &'a [Curve3<f64>; 2], s: [(f64, f64); 2]) -> InOnePlane<'a, f64> {
    InOnePlane::on_record(&rec(f), [(key(), Span::new(&cs[0], s[0])), (key(), Span::new(&cs[1], s[1]))]).unwrap()
}
fn door_iv(fr: &Frame<f64>, cs: &[Curve3<f64>; 2], s: [(f64, f64); 2], band: Band) -> [Result<Meetings<Iv>, MeetRefusal<Iv>>; 2] {
    let r = Charted::record(key(), &Surface::Plane { frame: fr.fixture_at(iv) });
    let c = [cs[0].fixture_at(Stated(iv)), cs[1].fixture_at(Stated(iv))];
    let q = |(x, y): (f64, f64)| (iv(x), iv(y));
    let (a, b) = (Span::new(&c[0], q(s[0])), Span::new(&c[1], q(s[1])));
    [InOnePlane::on_record(&r, [(key(), a), (key(), b)]).unwrap().meet(band), meet(&a, &b, band)]
}

/// Claim 1: every arm, both orders, large radii, spans turns away.
#[test]
fn q3_gap_every_arm() {
    for (z, rad, turns) in [(1e-12, 1e4, 0.), (1e-12, 1e4, 3.), (1e-12, 1e4, -7.), (1e-12, 1e2, 1000.), (1e-12, 1., 1e4), (1e-11, 1e5, 0.), (1e-9, 1e6, 2.), (1e-9, 1e3, 1e5)] {
        let band = Band::new(z, 10. * z).unwrap();
        for (ka, kb) in [(0u64, 0u64), (0, 1), (1, 0), (1, 1), (1, 2), (2, 1), (2, 2), (0, 2), (2, 0)] { for f in [0, 1] {
            let mut r = Rng(17 + ka * 3 + kb); let mut t: BTreeMap<String, usize> = BTreeMap::new();
            let (mut held, mut own, mut lie) = (0f64, 0f64, 0f64);
            for _ in 0..150 {
                let w = turns * TAU;
                let big = |r: &mut Rng, k: u64| { let ph = r.u(-PI, PI); match k { 0 => D::L([0., 0.], ph, (rad - 1., rad + 1.)), 1 => D::C([0., 0.], rad, ph, (w - 1., w + 1.), r.n(2) == 0), _ => D::E([0., 0.], (rad, rad / r.u(1.1, 4.)), ph, (w - 1., w + 1.), r.n(2) == 0) } };
                let sm = |r: &mut Rng, k: u64| { let ph = r.u(-PI, PI); match k { 0 => D::L([0., 0.], ph, (-1., 1.)), 1 => D::C([0., 0.], 1.5, ph, (w - 1., w + 1.), r.n(2) == 0), _ => D::E([0., 0.], (2., 1.), ph, (w - 1., w + 1.), r.n(2) == 0) } };
                let sw = r.n(2) == 0;
                let (a, mut b) = if sw { (sm(&mut r, ka), big(&mut r, kb)) } else { (big(&mut r, ka), sm(&mut r, kb)) };
                let mid = |r: &mut Rng, d: &D| { let (p, q) = d.span(); p + (q - p) * r.u(0.1, 0.9) };
                let (p, q) = (a.at(mid(&mut r, &a)), b.at(mid(&mut r, &b)));
                b.mv([p[0] - q[0], p[1] - q[1]]);
                let fr = frame(f); let cs = [a.curve(&fr), b.curve(&fr)];
                let d = door(&fr, &cs, [a.span(), b.span()]);
                let Ok(g) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| d.meet(band))) else { *t.entry("PANIC".into()).or_default() += 1; continue };
                let k = match &g { Ok(m) => format!("ok{}", m.points.len()), Err(e) => reason(e) };
                *t.entry(k).or_default() += 1;
                if let Ok(m) = g { for q in m.points { if let (Hit::On { t: s, margin }, Hit::On { t: u, .. }) = (q.on_a, q.on_b) {
                    let h = (d.spans[0].carrier.eval(s) - d.spans[1].carrier.eval(u)).norm();
                    held = held.max(h); own = own.max((cs[0].eval(s) - cs[1].eval(u)).norm());
                    for (x, sp) in [(s, a.span()), (u, b.span())] { if x < sp.0 || x > sp.1 { *t.entry("PARAM OFF SPAN".into()).or_default() += 1 } }
                } } }
            }
            println!("z {z:e} R {rad:e} turns {turns} frame {f} {ka}{kb}: held/z {:.2} own/z {:.2} {t:?}", held / z, own / z);
        } }
    }
}

/// Claim 1: a wrong ta or tb, straight at `read_placed`.
#[test]
fn q3_wrong_parameters() {
    let z = 1e-9; let band = Band::new(z, 10. * z).unwrap(); let fr = frame(0);
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut r = Rng(3);
    for i in 0..4000 {
        let (ka, kb) = (r.n(3), r.n(3));
        let mk = |r: &mut Rng, k: u64| { let ph = r.u(-PI, PI); let w = [0., 1., -3.][r.n(3) as usize] * TAU; match k { 0 => D::L([0., 0.], ph, (-1., 1.)), 1 => D::C([0., 0.], 1.0, ph, (w - 1., w + 1.), true), _ => D::E([0., 0.], (1.5, 1.), ph, (w - 1., w + 1.), true) } };
        let (a, mut b) = (mk(&mut r, ka), mk(&mut r, kb));
        let mid = |r: &mut Rng, d: &D| { let (p, q) = d.span(); p + (q - p) * r.u(0.2, 0.8) };
        let (ta, tb) = (mid(&mut r, &a), mid(&mut r, &b));
        let (p, q) = (a.at(ta), b.at(tb)); b.mv([p[0] - q[0], p[1] - q[1]]);
        let (ca, cb) = (a.curve(&fr), b.curve(&fr));
        let off = [0., 0.4, 5., 30., 1e6][i % 5] * z; let who = i / 5 % 2;
        let (mut ua, mut ub) = (ta, tb);
        let turn = |r: &mut Rng, k: u64| if k == 0 { 0. } else { [0., TAU, -2. * TAU][r.n(3) as usize] };
        ua += turn(&mut r, ka); ub += turn(&mut r, kb);
        if who == 0 { ua += off } else { ub += off }
        let point = [fr.at_local((p[0], p[1], 0.)), ca.eval(ua), cb.eval(ub)][r.n(3) as usize];
        let mut f = Found::default();
        f.read_placed(&Span::new(&ca, a.span()), &Span::new(&cb, b.span()), Candidate { point, ta: ua, tb: ub, bound: None, root: Root::Crossing }, band);
        let d = (ca.eval(ua) - cb.eval(ub)).norm() / z;
        let cls = if d < 0.99 { "<1" } else if d < 1.01 { "~1" } else if d < 9.99 { "gap" } else { "past" };
        *t.entry(format!("{cls}: points {} held {}", f.points.len(), !f.held.is_empty())).or_default() += 1;
    }
    println!("{t:#?}");
}

/// A conic over `span` whose plane, turned about the direction `about`, stands ±h off z = 0.
fn standing((p, q): (f64, f64), about: f64, (t0, t1): (f64, f64), h: f64) -> (Curve3<f64>, f64) {
    let at = |tilt: f64, up: f64| {
        let axis = Vec3::new(about.sin() * tilt.sin(), -about.cos() * tilt.sin(), tilt.cos());
        let hinge = Vec3::new(about.cos(), about.sin(), 0.0);
        let square = axis.cross(hinge);
        let seam = hinge * about.cos() - square * about.sin();
        let fr = Frame::new(Point3::new(0.0, 0.0, up), axis, seam);
        if p == q { Curve3::Circle(Circle::new(fr, Size::fixture(p))) } else { Curve3::Ellipse(Ellipse::new(fr, Size::fixture(p), Size::fixture(q))) }
    };
    let hs = |c: &Curve3<f64>| (0..=400).map(|i| c.eval(t0 + (t1 - t0) * i as f64 / 400.).z).fold((f64::MAX, f64::MIN), |(l, k), z| (l.min(z), k.max(z)));
    let (lo, hi) = hs(&at(FRAC_PI_2, 0.0));
    let tilt = (2.0 * h / (hi - lo)).min(1.0).asin();
    let (lo, hi) = hs(&at(tilt, 0.0));
    (at(tilt, -0.5 * (lo + hi)), tilt)
}
/// image against shadow: the greatest over the span, and at its two ends.
fn moved(c: &Curve3<f64>, (t0, t1): (f64, f64)) -> (f64, f64) {
    let cs = [c.clone(), c.clone()];
    let h = door(&frame(0), &cs, [(t0, t1); 2]);
    let s = c.eval(t0);
    let d = |t: f64| { let (p, q) = (c.eval(t), h.spans[0].carrier.eval(t)); (p.x - s.x - q.x).hypot(p.y - s.y - q.y) };
    ((0..=400).map(|i| d(t0 + (t1 - t0) * i as f64 / 400.)).fold(0., f64::max), d(t0).max(d(t1)))
}

/// Claim 2: how far the image parts from the shadow, searched.
#[test]
fn q3_image_against_shadow() {
    for z in [1e-6, 1e-9] {
        println!("== z {z:e}");
        for (p, q) in [(1.0, 1.0), (1e2, 1e2), (1., 0.5), (1., 0.1), (1., 1e-2), (1., 1e-3), (1., 1e-4), (1e-2, 1e-4), (10., 1e-3), (1., 1e-5)] {
            for (name, mid) in [("sharp", 0.0), ("near sharp", 0.01), ("flat", FRAC_PI_2), ("oblique", 0.6)] {
                let mut best = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
                for k in 0..60 {
                    let half = 1e-6 * (PI / 1e-6f64).powf(k as f64 / 59.);
                    let span = (mid - half, mid + half);
                    // directions: about both axes at log spacing, and evenly.
                    let mut dirs: Vec<f64> = (0..24).map(|i| i as f64 * PI / 24.).collect();
                    for b in [0., FRAC_PI_2, (q * f64::cos(mid)).atan2(-p * f64::sin(mid))] { for e in 1..32 { for s in [1., -1.] { dirs.push(b + s * 10f64.powf(-(e as f64) / 3.)) } } }
                    for d in dirs {
                        let (c, tilt) = standing((p, q), d, span, z);
                        let (m, e) = moved(&c, span);
                        if m / z > best.0 {
                            let (x, y) = (c.eval(span.0), c.eval(span.1)); let c0 = c.eval(mid);
                            let u = (y - x) * (1. / (y - x).norm()); let w = c0 - x; let rise = (w - u * w.dot(u)).norm();
                            best = (m / z, e / z, half, tilt, rise / z, (y - x).norm() / z) }
                    }
                }
                println!("p {p:e} q {q:e} {name}: worst {:.2} zeros, ends {:.2}; half {:.2e} tilt {:.2e} rise {:.1} chord {:.1} zeros", best.0, best.1, best.2, best.3, best.4, best.5);
            }
        }
    }
}

/// Claim 2: a tilted conic and its neighbours read: a joint, a T into its inside, a crossing near an end,
/// each against `meet`.
#[test]
fn q3_tilted_conics_read() {
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10. * z).unwrap();
        for (p, q) in [(1.0, 1.0), (1., 0.3), (1., 1e-2), (1., 1e-3), (1e-2, 1e-2), (30., 2.)] {
            let mut t: BTreeMap<String, usize> = BTreeMap::new(); let mut shown = 0;
            let mut r = Rng(99);
            for _ in 0..600 {
                let mid = [0., FRAC_PI_2, r.u(-PI, PI)][r.n(3) as usize];
                let half = if r.n(6) == 0 { PI } else { r.lg((z * 0.3f64).sqrt(), 3.) };
                let span = (mid - half, mid + half);
                let about = r.u(-PI, PI);
                let (c, _) = standing((p, q), about, span, 0.5 * z * 0.999);
                for (what, at) in [("joint", 1.0), ("tee", r.u(0.1, 0.9)), ("cross", r.u(0.02, 0.98))] {
                    let s = span.0 + (span.1 - span.0) * at;
                    let (x, d) = (c.eval(s), c.deriv(s)); let v = Point3::new(x.x, x.y, 0.);
                    let g = d.y.atan2(d.x) + [1., -1.][r.n(2) as usize] * r.u(0.5, 2.5);
                    let len = r.lg((p * 0.01 * half).max(30. * z), 2.);
                    let dir = Vec3::new(g.cos(), g.sin(), 0.);
                    let from = if what == "cross" { v - dir * len } else { v };
                    let (l, n) = Line::chord(from, v + dir * len); let l = Curve3::Line(l);
                    let mut a = Span::new(&c, span); let mut b = Span::new(&l, (0., n));
                    if half < 3.1 && what == "joint" { a = a.joined(SpanEnd::Stop, v, band); b = b.joined(SpanEnd::Start, v, band); }
                    for (o, e) in [("ab", [(key(), a), (key(), b)]), ("ba", [(key(), b), (key(), a)])] {
                        let g = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| InOnePlane::on_record(&rec(&frame(0)), e).unwrap().meet(band)));
                        let k = match &g { Err(_) => "PANIC".to_string(), Ok(Err(e)) => format!("R {}", reason(e)), Ok(Ok(m)) => {
                            if m.points.iter().any(|q| (q.point - v).norm() < 5. * z + 1e-7 * half.min(1.) * 0.) { "right".into() } else if m.points.iter().any(|q| (q.point - v).norm() < 12. * z) { "within 12z".into() } else { format!("LOST ({} points)", m.points.len()) } } };
                        if (k.starts_with("LOST") || k.starts_with("PAN")) && shown < 4 { shown += 1; println!("z {z:e} {p} {q} mid {mid} half {half:e} about {about} {what} {o} {k}: v {v:?} meet {} door {}", kinds(&meet(&a, &b, band)), match &g { Ok(g) => format!("{:?}", g.as_ref().map(|m| m.points.iter().map(|q| q.point).collect::<Vec<_>>()).map_err(|_| "")), _ => String::new() }) }
                        *t.entry(format!("{what} {k}")).or_default() += 1;
                    }
                    let k = match meet(&a, &b, band) { Ok(m) if m.points.iter().any(|q| (q.point - v).norm() < 5. * z) => "right".into(), Ok(_) => "lost".into(), Err(e) => "R".to_string() };
                    *t.entry(format!("{what} [meet] {k}")).or_default() += 1;
                }
            }
            println!("z {z:e} p {p} q {q}: {t:#?}");
        }
    }
}

/// Claim 3: data that no check has read, at both scalars.
fn sketches<T: Decide + geom::StoresFoot>(who: &str, f: impl Fn(f64) -> T + Copy) {
    let z = 1e-9; let band = Band::new(z, 10. * z).unwrap();
    let pt = |x: f64, y: f64| Point2::new(f(x), f(y));
    let line = |a: Point2<T>, b: Point2<T>| SketchLine::through(a, b);
    let up = 10. * z; let e = f64::EPSILON;
    let (nan, inf) = (f64::NAN, f64::INFINITY);
    let arcs = [
        ("a at the centre", (0., 0.), (0., 1.), (0., 0.), 1., 1.),
        ("a at the centre, b too", (0., 0.), (0., 0.), (0., 0.), 1., 1.),
        ("a at the centre, radius within the band", (0., 0.), (0., 0.), (0., 0.), 5e-10, 1.),
        ("a off its circle by a metre", (2., 0.), (0., 1.), (0., 0.), 1., PI / 2.),
        ("b off by 10 zeros exactly", (1., 0.), (0., 1. + up), (0., 0.), 1., PI / 2.),
        ("b off by 10 zeros and a bit", (1., 0.), (0., (1. + up) * (1. + e)), (0., 0.), 1., PI / 2.),
        ("b off 10z - bit", (1., 0.), (0., (1. + up) * (1. - e)), (0., 0.), 1., PI / 2.),
        ("sweep of 5 turns", (1., 0.), (1., 0.), (0., 0.), 1., 10. * PI),
        ("sweep the wrong way", (1., 0.), (0., 1.), (0., 0.), 1., -PI / 2.),
        ("b NaN", (1., 0.), (nan, 1.), (0., 0.), 1., PI / 2.),
        ("a NaN", (nan, 0.), (0., 1.), (0., 0.), 1., PI / 2.),
        ("centre NaN", (1., 0.), (0., 1.), (nan, 0.), 1., PI / 2.),
        ("b infinite", (1., 0.), (inf, 1.), (0., 0.), 1., PI / 2.),
        ("radius NaN", (1., 0.), (0., 1.), (0., 0.), nan, PI / 2.),
        ("sweep NaN", (1., 0.), (0., 1.), (0., 0.), 1., nan),
        ("sweep infinite", (1., 0.), (0., 1.), (0., 0.), 1., inf),
        ("radius 1e200", (1e200, 0.), (0., 1e200), (0., 0.), 1e200, PI / 2.),
        ("radius 1e160 off", (1e160, 0.), (0., 1.1e160), (0., 0.), 1e160, PI / 2.),
        ("radius 1e-200", (1e-200, 0.), (0., 1e-200), (0., 0.), 1e-200, PI / 2.),
    ];
    for (n, a, b, c, r, s) in arcs {
        let got = caught(|| {
            let (a, b) = (pt(a.0, a.1), pt(b.0, b.1));
            let arc = match SketchSpan::arc(a, b, Arc2 { centre: pt(c.0, c.1), radius: f(r), sweep: f(s) }) { Ok(x) => x, Err(e) => return format!("made: {e:?}") };
            let q = (pt(-1., -1.), pt(2., 2.));
            let l = SketchSpan::line(&line(q.0, q.1).unwrap(), q.1);
            format!("{} | endless {}", caught(|| kinds(&InOnePlane::in_sketch(arc.clone(), l.clone()).meet(band))), caught(|| kinds(&InOnePlane::in_sketch(l.clone(), arc.clone().endless()).meet(band))))
        });
        println!("{who} arc {n}: {got}");
    }
    let q = (pt(-1., 0.), pt(1., 0.));
    for (n, a, b, end) in [("zero length", (0., 0.), (0., 0.), (0., 0.)), ("short", (0., 0.), (1e-12, 0.), (1e-12, 0.)), ("end off by a metre", (0., -1.), (0., 1.), (0., 2.)), ("end NaN", (0., -1.), (0., 1.), (nan, 1.)), ("start NaN", (nan, -1.), (0., 1.), (0., 1.)), ("end infinite", (0., -1.), (0., inf), (0., inf)), ("huge", (0., -1e200), (0., 1e200), (0., 1e200))] {
        let got = caught(|| match line(pt(a.0, a.1), pt(b.0, b.1)) { Err(e) => format!("made: {e:?}").chars().take(60).collect(), Ok(l) => {
            let l = SketchSpan::line(&l, pt(end.0, end.1)); let m = SketchSpan::line(&line(q.0, q.1).unwrap(), q.1);
            kinds(&InOnePlane::in_sketch(l, m).meet(band)) } });
        println!("{who} line {n}: {got}");
    }
}
#[test]
fn q3_unchecked_sketches() { sketches::<f64>("f64", |x| x); sketches::<Iv>("Interval", iv); }

/// Claim 3: edges that no check has read: square to the plane, off it, on far planes.
fn edges_unchecked<T: Decide + geom::StoresFoot>(who: &str, f: impl Fn(f64) -> T + Copy + 'static) {
    let z = 1e-9; let band = Band::new(z, 10. * z).unwrap();
    let at = |c: &Curve3<f64>| c.fixture_at(Stated(f));
    let line = |a: [f64; 3], b: [f64; 3]| { let (l, n) = Line::chord(Point3::new(a[0], a[1], a[2]), Point3::new(b[0], b[1], b[2])); (Curve3::Line(l), (0., n)) };
    let circ = |axis: [f64; 3], seam: [f64; 3], s| (Curve3::Circle(Circle::new(Frame::new(Point3::new(0.2, 0., 0.), Vec3::new(axis[0], axis[1], axis[2]), Vec3::new(seam[0], seam[1], seam[2])), Size::fixture(1.))), s);
    let ell = |axis: [f64; 3], seam: [f64; 3], s| (Curve3::Ellipse(Ellipse::new(Frame::new(Point3::new(0.2, 0., 0.), Vec3::new(axis[0], axis[1], axis[2]), Vec3::new(seam[0], seam[1], seam[2])), Size::fixture(1.), Size::fixture(0.5))), s);
    let x = line([-1., 0., 0.], [1., 0., 0.]);
    let cases = [
        ("line square to the plane", line([0.5, 0., -1.], [0.5, 0., 1.])),
        ("short line square, within the band", line([0.5, 0., -4e-10], [0.5, 0., 4e-10])),
        ("line at 45 degrees", line([0.5, 0., -1.], [0.5, 2., 1.])),
        ("circle square, tangent at mid along the normal", circ([0., 1., 0.], [1., 0., 0.], (-1., 1.))),
        ("tiny arc square, tangent along the normal, within the band", circ([0., 1., 0.], [1., 0., 0.], (-4e-10, 4e-10))),
        ("circle square, tangent at mid in the plane", circ([0., 1., 0.], [0., 0., 1.], (-1., 1.))),
        ("circle at 0.5 rad", circ([0., 0.479, 0.877], [1., 0., 0.], (-1., 1.))),
        ("ellipse square, tangent along the normal", ell([0., 1., 0.], [1., 0., 0.], (-1., 1.))),
        ("ellipse square", ell([0., 1., 0.], [0., 0., 1.], (-1., 1.))),
    ];
    let fr = frame(0).fixture_at(f); let r = Charted::record(key(), &Surface::Plane { frame: fr });
    for (n, (c, s)) in cases {
        let (c, xc) = (at(&c), at(&x.0)); let q = |(a, b): (f64, f64)| (f(a), f(b));
        for (o, first) in [("first", true), ("second", false)] {
            let got = caught(|| { let (u, v) = ((key(), Span::new(&c, q(s))), (key(), Span::new(&xc, q(x.1)))); kinds(&InOnePlane::on_record(&r, if first { [u, v] } else { [v, u] }).unwrap().meet(band)) });
            println!("{who} edge {n}, {o}: {got} | meet {}", caught(|| kinds(&meet(&Span::new(&c, q(s)), &Span::new(&xc, q(x.1)), band))));
        }
    }
}
#[test]
fn q3_unchecked_edges() { edges_unchecked::<f64>("f64", |x| x); edges_unchecked::<Iv>("Interval", iv); }

/// Claim 4: who refuses at `Interval` what `meet` decides, wider than the row's draws.
#[test]
fn q3_interval_refusals() {
    let n = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    for z in [1e-6, 1e-9, 1e-12] { let band = Band::new(z, 10. * z).unwrap();
        for (what, scale, shift) in [("crossing", 1., 0.), ("joint", 1., 0.), ("tee", 1., 0.), ("apart 100z", 1., 100.), ("small crossing", 0.01, 0.), ("crossing", 20., 0.), ("joint", 20., 0.), ("tee", 20., 0.), ("apart 100z", 20., 100.)] { for (ka, kb) in [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)] { for f in [0, 1] {
            let mut r = Rng(5 + ka * 7 + kb); let mut t: BTreeMap<String, usize> = BTreeMap::new();
            for _ in 0..n {
                let mk = |r: &mut Rng, k: u64| { let ph = r.u(-PI, PI); let s0 = r.u(-PI, PI); let s = (s0, s0 + r.u(0.3, 3.)); match k { 0 => D::L([0., 0.], ph, (0., scale * r.u(0.1, 2.))), 1 => D::C([0., 0.], scale * r.u(0.2, 2.), ph, s, r.n(2) == 0), _ => { let p = scale * r.u(0.4, 2.); D::E([0., 0.], (p, p * r.u(0.2, 0.9)), ph, s, r.n(2) == 0) } } };
                let (mut a, mut b) = (mk(&mut r, ka), mk(&mut r, kb)); let c = [r.u(-1., 1.), r.u(-1., 1.)]; a.mv(c);
                let mid = |r: &mut Rng, d: &D| { let (p, q) = d.span(); p + (q - p) * r.u(0.2, 0.8) };
                let (ta, tb) = match what { "joint" => (a.span().1, b.span().0), "tee" => (mid(&mut r, &a), b.span().0), _ => (mid(&mut r, &a), mid(&mut r, &b)) };
                let h = 1e-6; let dir = |d: &D, t: f64| { let (p, q) = (d.at(t - h), d.at(t + h)); (q[1] - p[1]).atan2(q[0] - p[0]) };
                if (dir(&a, ta) - dir(&b, tb)).sin().abs() < 0.4 { continue }
                let (p, q) = (a.at(ta), b.at(tb)); b.mv([p[0] - q[0] + shift * z, p[1] - q[1]]);
                let fr = frame(f); let cs = [a.curve(&fr), b.curve(&fr)];
                let g = door(&fr, &cs, [a.span(), b.span()]).meet(band); let d = meet(&Span::new(&cs[0], a.span()), &Span::new(&cs[1], b.span()), band);
                let [gi, di] = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| door_iv(&fr, &cs, [a.span(), b.span()], band))) { Ok(x) => x, Err(_) => { *t.entry("PANIC iv".into()).or_default() += 1; continue } };
                *t.entry("n".into()).or_default() += 1;
                if d.is_ok() && g.is_err() { *t.entry(format!("f64 door refuses, meet ok: {}", kinds(&g))).or_default() += 1 }
                if di.is_ok() && gi.is_err() { *t.entry(format!("ivl door refuses, meet ok: {}", kinds(&gi))).or_default() += 1 }
                if di.is_err() && gi.is_ok() { *t.entry("ivl door ok, meet refuses".into()).or_default() += 1 }
                if let (Ok(x), Ok(y)) = (&g, &gi) { if x.points.len() != y.points.len() { *t.entry("SCALARS DISAGREE".into()).or_default() += 1 } }
            }
            if t.len() > 1 { println!("z {z:e} {what} size {scale} {ka}{kb} frame {f}: {t:?}") }
        } } }
    }
}

/// Claim 4: the sketch door, which charts nothing.
#[test]
fn q3_interval_sketch() {
    let z = 1e-12;  for z in [1e-9, 1e-12] { let band = Band::new(z, 10. * z).unwrap();
    for (k, kb, far) in [(0, 0, 1.), (0, 1, 1.), (1, 1, 1.), (0, 0, 20.), (0, 1, 20.), (1, 1, 20.)] { let mut r = Rng(8 + k + kb); let mut t: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..100 {
            let c = [r.u(-far, far), r.u(-far, far)]; let q0 = r.u(-PI, PI); let g = r.u(-PI, PI); let g2 = g + r.u(0.5, 2.6);
            fn mk<T: Decide>(f: impl Fn(f64) -> T, k: u64, c: [f64; 2], g: f64, l: (f64, f64)) -> SketchSpan<T> {
                let p = |x: f64, y: f64| Point2::new(f(x), f(y));
                if k == 0 { let (a, b) = (p(c[0] - l.0 * g.cos(), c[1] - l.0 * g.sin()), p(c[0] + l.1 * g.cos(), c[1] + l.1 * g.sin())); SketchSpan::line(&SketchLine::through(a, b).unwrap(), b) }
                else { let rr = l.0; let o = [c[0] + rr * g.sin(), c[1] - rr * g.cos()]; let s = (c[1] - o[1]).atan2(c[0] - o[0]); let (t0, w) = (s - 0.5, 0.5 + l.1.min(1.)); let e = |t: f64| p(o[0] + rr * t.cos(), o[1] + rr * t.sin());
                    SketchSpan::arc(e(t0), e(t0 + w), Arc2 { centre: p(o[0], o[1]), radius: f(rr), sweep: f(w) }).unwrap() } }
            let (l, m) = ((far * r.u(0.1, 1.), far * r.u(0.1, 1.)), (far * r.u(0.1, 1.), far * r.u(0.1, 1.)));
            let a = kinds(&InOnePlane::in_sketch(mk(|x| x, k, c, g, l), mk(|x| x, kb, c, g2, m)).meet(band));
            let b = kinds(&InOnePlane::in_sketch(mk(iv, k, c, g, l), mk(iv, kb, c, g2, m)).meet(band));
            *t.entry(format!("f64 {a}")).or_default() += 1; *t.entry(format!("ivl {b}")).or_default() += 1;
        }
        println!("sketch z {z:e} {k}{kb} size {far}: {t:?}"); } }
}

/// Claim 2: a whole thin ellipse, within the zero of its face, whose image is turned about its middle: a line
/// that stops past its side, and one that stops short of it.
#[test]
fn q3_thin_ellipse_flips() {
    for (z, p, qs) in [(1e-6, 1.0, [3e-3, 1e-3, 5e-4, 3e-4, 2e-4, 1e-4]), (1e-9, 1.0, [1e-4, 3e-5, 1e-5, 6e-6, 5e-6, 3e-6]), (1e-6, 0.1, [1e-3, 3e-4, 1e-4, 6e-5, 5e-5, 3e-5]), (1e-6, 100., [3e-2, 1e-2, 5e-3, 3e-3, 2e-3, 1e-3])] { let band = Band::new(z, 10. * z).unwrap(); for q in qs {
        let mut best = (0f64, 0f64, 0f64);
        for m in [0.3, 0.6, 1.0, 1.7, 3., 10.] { let mid = m * q / p; for d in [0., 1e-7, 1e-6, 1e-5, -1e-7, -1e-6, -1e-5, 1e-4, -1e-4] {
            let span = (mid - PI, mid + PI); let (c, _) = standing((p, q), d, span, 0.999 * z); let (w, _) = moved(&c, span); if w / z > best.0 { best = (w / z, mid, d) } } }
        let (w, mid, d) = best; let span = (mid - PI, mid + PI);
        let (c, tilt) = standing((p, q), d, span, 0.999 * z);
        let up = crate::read_edge_incidence_held(&c, span.0, span.1, &Surface::Plane { frame: frame(0) }, band).is_ok();
        println!("z {z:e} p {p} q {q:e} ({:.0} zeros), tip radius {:.3} zeros: image off by {w:.1} zeros, tilt {tilt:.2e}, mid {mid:.1e}, tier 3 passes it {up}", q / z, q * q / p / z);
        // the side at t = 0.8π, from outside, square to the major axis
        let cs = [c.clone(), c.clone()]; let h = door(&frame(0), &cs, [span; 2]); let s0 = c.eval(span.0);
        for t in [2.6f64, -2.6] {
            let x = c.eval(t); let i = h.spans[0].carrier.eval(t); let i = Point3::new(i.x + s0.x, i.y + s0.y, 0.);
            let side = x.y.signum(); // outward
            // where image and shadow cross the same abscissa: the image's own height there, by its parameter
            let gap = (i.y - x.y) * side;
            for f in [0.5] {
                let stop = Point3::new(x.x, x.y + (i.y - x.y) * f, 0.);
                let (l, n) = Line::chord(Point3::new(x.x, x.y + side * 0.3 * p, 0.), stop); let l = Curve3::Line(l);
                for whole in [true, false] {
                    let mut a = Span::new(&c, span); if whole { a = a.endless() } let b = Span::new(&l, (0., n));
                    let run = |e| caught(|| kinds(&InOnePlane::on_record(&rec(&frame(0)), e).unwrap().meet(band)));
                    println!("   t {t} endless {whole}: image {:.1} zeros outward of the shadow; line stops half way: door {} / {} | meet {}", gap / z, run([(key(), a), (key(), b)]), run([(key(), b), (key(), a)]), kinds(&meet(&a, &b, band)));
                }
            }
        }
    } }
}

/// Claim 4: the same carriers and ends through the sketch door and through `meet`, and both scalars on edges, by size.
#[test]
fn q3_refusals_by_size() {
    fn both<T: Decide + geom::StoresFoot>(d: &InOnePlane<'_, T>, band: Band) -> (String, String) {
        let [a, b] = &d.spans; let (x, y) = (a.span(band), b.span(band));
        let m = match (x, y) { (Ok(x), Ok(y)) => kinds(&meet(&x, &y, band)), _ => "R end".into() };
        (kinds(&d.meet(band)), m)
    }
    for z in [1e-9, 1e-12] { let band = Band::new(z, 10. * z).unwrap();
        for far in [1., 5., 20., 100.] { for (k, kb) in [(0, 0), (0, 1), (1, 0), (1, 1)] { let mut r = Rng(8 + k + kb); let mut t: BTreeMap<String, usize> = BTreeMap::new();
            for _ in 0..200 {
                let c = [r.u(-far, far), r.u(-far, far)]; let g = r.u(-PI, PI); let g2 = g + r.u(0.5, 2.6);
                let l = [(far * r.u(0.1, 1.), far * r.u(0.1, 1.)), (far * r.u(0.1, 1.), far * r.u(0.1, 1.))];
                fn mk<T: Decide>(f: impl Fn(f64) -> T, k: u64, c: [f64; 2], g: f64, l: (f64, f64)) -> SketchSpan<T> {
                    let p = |x: f64, y: f64| Point2::new(f(x), f(y));
                    if k == 0 { let (a, b) = (p(c[0] - l.0 * g.cos(), c[1] - l.0 * g.sin()), p(c[0] + l.1 * g.cos(), c[1] + l.1 * g.sin())); SketchSpan::line(&SketchLine::through(a, b).unwrap(), b) }
                    else { let rr = l.0; let o = [c[0] + rr * g.sin(), c[1] - rr * g.cos()]; let s = (c[1] - o[1]).atan2(c[0] - o[0]); let (t0, w) = (s - 0.5, 0.5 + l.1.min(1.)); let e = |t: f64| p(o[0] + rr * t.cos(), o[1] + rr * t.sin());
                        SketchSpan::arc(e(t0), e(t0 + w), Arc2 { centre: p(o[0], o[1]), radius: f(rr), sweep: f(w) }).unwrap() } }
                let d = InOnePlane::in_sketch(mk(|x| x, k, c, g, l[0]), mk(|x| x, kb, c, g2, l[1])); let i = InOnePlane::in_sketch(mk(iv, k, c, g, l[0]), mk(iv, kb, c, g2, l[1]));
                for (n, (a, b)) in [("f64", both(&d, band)), ("ivl", both(&i, band))] {
                    let s = |x: &String| if x.starts_with('R') { "refuses" } else { "answers" };
                    *t.entry(format!("{n} sketch {} meet {}", s(&a), s(&b))).or_default() += 1; if a.starts_with('R') && b.starts_with("ok") { *t.entry(format!("  {n} {a}")).or_default() += 1 }
                }
            }
            println!("bysize z {z:e} size {far} {k}{kb}: {t:?}"); } } }
}

/// Claim 3: an end at the band's edge to the last bit, at both scalars, where a box can be a point.
#[test]
fn q3_ends_at_the_bands_edge() {
    fn run<T: Decide + geom::StoresFoot>(f: impl Fn(f64) -> T, z: f64, k: f64, len: f64) -> String {
        let band = Band::new(z, 8. * z).unwrap(); let p = |x: f64, y: f64| Point2::new(f(x), f(y));
        let l = SketchLine::through(p(0., 0.), p(len, 0.)).unwrap();
        let d = 8. * z * (1. + k * f64::EPSILON);
        let mut out = String::new();
        for end in [p(len, d), p(len + d, 0.), p(len - d, 0.)] { let m = SketchLine::through(p(0.25, -1.), p(0.25, 1.)).unwrap();
            out += &caught(|| kinds(&InOnePlane::in_sketch(SketchSpan::line(&l, end), SketchSpan::line(&m, p(0.25, 1.))).meet(band))); out += "; "; }
        out
    }
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    for z in [1e-9, 2f64.powi(-30), 2f64.powi(-20), 1e-12] { for k in -4..=8 { for len in [1., 0.5, 3., 0.7] {
        for (n, s) in [("f64", run::<f64>(|x| x, z, k as f64, len)), ("ivl", run::<Iv>(iv, z, k as f64, len))] { for q in s.split("; ") { *t.entry(format!("{n} {q}")).or_default() += 1 } } } } }
    println!("edge {t:#?}");
}
