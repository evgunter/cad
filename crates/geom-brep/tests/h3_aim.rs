//! Review probes (H3): aimed inputs.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code, clippy::disallowed_methods)]
#[path = "h3_common/mod.rs"]
mod h3;
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Surface};
use geom_core::{Arc2, Band, Decide, Interval, Point2, Point3, Real, Size, UnitVec3, Vec3};

use h3::{Sh, flat, in_sketch, on_record, tilted};
use geom_brep::curve_pair::on_surface::Charted;
use geom_brep::curve_pair::{InOnePlane, SketchSpan, Span, SpanEnd, meet};
use geom_brep::keys::SurfaceKey;
use geom_brep::{SketchLine, SketchSegment};

fn show<T: core::fmt::Debug, E: core::fmt::Debug>(r: Result<T, E>) -> String { format!("{r:?}").chars().take(420).collect() }

/// An arc within the band's zero of its plane, tilted about its chord.
#[test]
fn h3_tilted_short_arc() {
    for (r, s, z) in [(1.0f64, 0.005f64, 1e-9f64), (1.0, 0.04, 1e-6), (10.0, 0.3, 1e-6), (1.0, 0.0003, 1e-12), (0.5, 0.01, 1e-7)] {
        let band = Band::new(z, 10.0 * z).unwrap();
        let half = (s / (2.0 * r)).asin();
        let sag = r * (1.0 - half.cos());
        // heights run over [0, 0.9 z]: the ends in the plane, the crown 0.9 z over it
        let tau = (0.9 * z / sag).asin();
        // the chord on x, the bulge toward +y
        let (st, ct) = tau.sin_cos();
        let bulge = Vec3::new(0.0, ct, st);
        let axis = Vec3::new(1.0, 0.0, 0.0).cross(bulge);
        let centre = Point3::origin() - bulge * (r * half.cos());
        let circle = geom::Circle::new(geom::Frame::new(centre, axis, bulge), Size::fixture(r));
        let arc = Curve3::Circle(circle);
        let high = (0..=1000).map(|i| arc.eval(-half + 2.0 * half * i as f64 / 1000.0).z.abs()).fold(0.0, f64::max);
        let crown = arc.eval(0.0);
        let shift = r * (1.0 - ct);
        // lines in the plane along the crown's image: from below, ending half the shift
        // above the crown (they cross); from above, ending there too (they stand apart)
        println!("r {r} chord {s} eps {z:e}: tilt {tau:.2e} rad, greatest height {:.2} eps, image moved {:.1} eps", high / z, shift / z);
        println!("   the validator's check 5 read: {}", geom_brep::read_edge_incidence_held(&arc, -half, half, &Surface::Plane { frame: flat() }, band).map_or_else(|e| format!("REFUSES {e:?}"), |_| "ADMITS".into()));
        println!("   the mint's incidence over the span: {}", show(geom_brep::read_incidence(&arc, -half, half, &Surface::Plane { frame: flat() }, band)));
        let end = Point3::new(0.0, crown.y + shift / 2.0, 0.0);
        for (what, from, near) in [("truly CROSSING, line runs on past the arc", -0.1, crown.z / z), ("truly APART", 0.1, shift / 2.0 / z)] {
            let (l, len) = geom::Line::chord(Point3::new(0.0, crown.y + from, 0.0), end);
            let line = Curve3::Line(l);
            let a = Span::new(&arc, (-half, half));
            let b = Span::new(&line, (0.0, len));
            let key = SurfaceKey::default();
            let rec = Charted::record(key, &Surface::Plane { frame: flat() });
            for (o, x, y) in [("arc first", a, b), ("line first", b, a)] {
                let held = InOnePlane::on_record(&rec, [(key, x), (key, y)]).unwrap();
                let said = |r: Result<geom_brep::curve_pair::Meetings<f64>, geom_brep::curve_pair::MeetRefusal<f64>>| match r { Ok(m) => format!("{} meeting(s) {:?}", m.points.len(), m.points.iter().map(|p| (p.point, p.on_a, p.on_b)).collect::<Vec<_>>()), Err(e) => format!("refused {:?}", e.fault) }.chars().take(150).collect::<String>();
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| said(held.meet(band))));
                println!("   {what} ({near:.1} eps), {o}: door {}\n        meet {}", got.unwrap_or("PANIC".into()), said(meet(&x, &y, band)));
            }
        }
    }
}

/// Edges off their face on the right record.
#[test]
fn h3_off_the_face() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let key = SurfaceKey::default();
    let rec = Charted::record(key, &Surface::Plane { frame: flat() });
    let line = |p: [f64; 3], q: [f64; 3]| { let (l, n) = geom::Line::chord(Point3::new(p[0], p[1], p[2]), Point3::new(q[0], q[1], q[2])); (Curve3::Line(l), (0.0, n)) };
    let a = line([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    for (what, b) in [("1 mm over", line([0.0, -1.0, 1e-3], [0.0, 1.0, 1e-3])), ("1 m over", line([0.0, -1.0, 1.0], [0.0, 1.0, 1.0])),
        ("leaning 45 deg", line([0.0, -1.0, -1.0], [0.0, 1.0, 1.0])), ("square to it", line([0.0, 0.0, -1.0], [0.0, 0.0, 1.0]))] {
        for (o, x, y) in [("on first", &a, &b), ("off first", &b, &a)] {
            let (x, y) = (Span::new(&x.0, x.1), Span::new(&y.0, y.1));
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| show(InOnePlane::on_record(&rec, [(key, x), (key, y)]).unwrap().meet(band))));
            println!("{what} {o}: {}\n   meet: {}", got.unwrap_or("PANIC".into()), show(meet(&x, &y, band)));
        }
    }
}

/// The gap reported for a touch 0.6 eps off, by order and door.
#[test]
fn h3_margin() {
    let z = 1e-9;
    let band = Band::new(z, 10.0 * z).unwrap();
    let l = Sh { kind: 0, c: [0.0, 1.0 + 0.6 * z], p: 1.0, q: 1.0, tilt: 0.0, rev: false, t: (-1.0, 1.0), whole: false };
    let c = Sh { kind: 1, c: [0.0, 0.0], p: 1.0, q: 1.0, tilt: 0.0, rev: false, t: (0.5, 2.5), whole: false };
    for p in [[l, c], [c, l]] {
        let [d, m] = on_record::<f64>(p, &flat(), band, true);
        println!("{}{} door {:?}\n   meet {:?}", p[0].kind, p[1].kind, d.unwrap().map(|m| m.1), m.unwrap().map(|m| m.1));
    }
}

/// The lowering of a segment.
#[test]
fn h3_lowering() {
    let f = |x, y| Point2::new(x, y);
    let mut worst = std::collections::BTreeMap::<String, f64>::new();
    for (r, z) in [(1.0f64, 1e-12f64), (1e6, 1e-9), (1e6, 1e-6), (1e3, 1e-12), (1e-3, 1e-9)] {
        for sw in [1e-6f64, -1e-6, 0.3, -0.3, 3.0, -PI, TAU, -TAU, TAU - 1e-6, -(TAU - 1e-6), TAU - 1e-9] {
            for i in 0..50 {
                let t0 = -3.0 + 0.1237 * i as f64;
                let c = f(0.3 * r, -0.7 * r);
                let at = |t: f64| f(c.x + r * t.cos(), c.y + r * t.sin());
                let (a, b) = (at(t0), if sw.abs() == TAU { at(t0) } else { at(t0 + sw) });
                let seg = SketchSegment::Arc { a, b, arc: Arc2 { centre: c, radius: r, sweep: sw } };
                let s = SketchSpan::of(&seg, b).unwrap();
                // crossed by a radial line at a tenth, half and nine tenths of the sweep
                for w in [0.1, 0.5, 0.9] {
                    let t = t0 + sw * w;
                    let (dx, dy) = (t.cos(), t.sin());
                    let h = 0.05 * r;
                    let (p, q) = (f(c.x + (r - h) * dx, c.y + (r - h) * dy), f(c.x + (r + h) * dx, c.y + (r + h) * dy));
                    let line = SketchSpan::of(&SketchSegment::Line(SketchLine::through(p, q).unwrap()), q).unwrap();
                    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| InOnePlane::in_sketch(s.clone(), line.clone()).meet(Band::new(z, 10.0 * z).unwrap())));
                    let k = |x: &str| format!("r {r:e} eps {z:e} sweep {sw:e}: {x}");
                    match got {
                        Err(_) => { *worst.entry(k("PANIC")).or_default() += 1.0; }
                        Ok(Err(e)) => { *worst.entry(k(&format!("refused {:?}", e.fault).chars().take(120).collect::<String>())).or_default() += 1.0; }
                        Ok(Ok(m)) if m.points.len() != 1 => { *worst.entry(k(&format!("{} MEETINGS", m.points.len()))).or_default() += 1.0; }
                        Ok(Ok(m)) => {
                            let off = (m.points[0].point.x - at(t).x).hypot(m.points[0].point.y - at(t).y);
                            let e = worst.entry(k("off/r")).or_default(); *e = e.max(off / r);
                        }
                    }
                }
            }
        }
    }
    for (k, v) in worst { println!("{k} {v:.2e}"); }
    // an end the holder states wrongly, and spans of two sketches
    let band = Band::new(1e-9, 1e-8).unwrap();
    let seg = SketchSegment::Line(SketchLine::through(f(0.0, 0.0), f(1.0, 0.0)).unwrap());
    let other = SketchSpan::of(&SketchSegment::Line(SketchLine::through(f(0.5, 1.0), f(0.5, 2.0)).unwrap()), f(0.5, 0.0)).unwrap();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| show(InOnePlane::in_sketch(SketchSpan::of(&seg, f(1.0, 0.0)).unwrap(), other).meet(band))));
    println!("wrong end: {}", got.unwrap_or("PANIC".into()));
}

/// The meeting's tangent through the chart, against a difference of the
/// door at `f64`: both edges and the plane move along (1, 2, 3), and the
/// second along the plane as well.
#[test]
fn h3_moving() {
    type D = geom_core::Dual<f64, f64>;
    let band = Band::new(1e-9, 1e-8).unwrap();
    let fr = tilted();
    let c = |k, q, tilt| Sh { kind: k, c: [0.2, 0.1], p: 1.5, q, tilt, rev: false, t: (0.1, 2.6), whole: false };
    let l = Sh { kind: 0, c: [0.0, -2.0], p: 1.0, q: 1.0, tilt: 1.4, rev: false, t: (0.5, 6.0), whole: false };
    let mv = Vec3::new(1.0, 2.0, 3.0);
    let along = fr.u_ref() * 0.7 + fr.v_ref() * 0.4;
    fn shift<T: Real>(c: &Curve3<T>, by: Vec3<T>) -> Curve3<T> {
        match c {
            Curve3::Line(l) => Curve3::Line(geom::Line { origin: l.origin + by, dir: l.dir }),
            Curve3::Circle(k) => Curve3::Circle(k.placed(|f| f.with_origin(f.origin() + by))),
            Curve3::Ellipse(k) => Curve3::Ellipse(k.mapped(|f| f.with_origin(f.origin() + by))),
            _ => unreachable!(),
        }
    }
    fn go<T: geom::StoresFoot>(p: [Sh; 2], fr: &geom::Frame<f64>, s: T, mv: Vec3<f64>, along: Vec3<f64>, band: Band) -> Vec<(Point3<T>, T, T)> {
        let l = T::from_f64;
        let v = |v: Vec3<f64>| Vec3::new(l(v.x) * s, l(v.y) * s, l(v.z) * s);
        let (a, b) = (shift(&p[0].curve(fr).fixture_at(geom_core::lift::Stated(l)), v(mv)), shift(&p[1].curve(fr).fixture_at(geom_core::lift::Stated(l)), v(mv + along)));
        let f = fr.fixture_at(l);
        let f = f.with_origin(f.origin() + v(mv));
        let key = SurfaceKey::default();
        let rec = Charted::record(key, &Surface::Plane { frame: f });
        let (sa, sb) = (Span::new(&a, (l(p[0].t.0), l(p[0].t.1))), Span::new(&b, (l(p[1].t.0), l(p[1].t.1))));
        let m = InOnePlane::on_record(&rec, [(key, sa), (key, sb)]).unwrap().meet(band).unwrap();
        m.points.iter().map(|m| (m.point, sa.at(m.on_a), sb.at(m.on_b))).collect()
    }
    for p in [[l, c(1, 1.5, 0.3)], [c(1, 1.5, 0.3), l], [l, c(2, 0.8, 0.3)], [c(1, 1.5, 0.0), c(2, 3.0, 0.9)], [c(2, 0.8, 0.0), c(2, 0.7, 1.2)], [l, Sh { tilt: 0.2, c: [-2.0, 0.5], ..l }]] {
        let d = go::<D>(p, &fr, D::variable(0.0), mv, along, band);
        let h = 1e-4;
        let (x, y) = (go::<f64>(p, &fr, -h, mv, along, band), go::<f64>(p, &fr, h, mv, along, band));
        println!("{}{}: {} meetings", p[0].kind, p[1].kind, d.len());
        for (d, (x, y)) in d.iter().zip(x.iter().zip(&y)) {
            let fd = (y.0 - x.0) * (0.5 / h);
            println!("   point dual ({:.6} {:.6} {:.6}) diff ({:.6} {:.6} {:.6}); ta {:.6}/{:.6} tb {:.6}/{:.6}", d.0.x.deriv, d.0.y.deriv, d.0.z.deriv, fd.x, fd.y, fd.z, d.1.deriv, (y.1 - x.1) * 0.5 / h, d.2.deriv, (y.2 - x.2) * 0.5 / h);
        }
    }
}

/// Which short tilted spans the mint's incidence read lets through: circles
/// and ellipses, tilted about the chord with 0.9 eps of height.
#[test]
fn h3_mint_admits() {
    let plane = Surface::Plane { frame: flat() };
    for z in [1e-6f64, 1e-9, 1e-12] { for r in [1e-3f64, 0.1, 1.0, 100.0] { for ratio in [1.0f64, 0.5, 0.05] { for half in [1e-3f64, 1e-2, 0.1, 1.0, 3.1] {
        let band = Band::new(z, 10.0 * z).unwrap();
        let sag = r * (1.0 - half.cos());
        let mut best = 0.0f64;
        // the greatest tilt the read does not refuse, by halving
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        let made = |tau: f64| {
            let (st, ct) = tau.sin_cos();
            let bulge = Vec3::new(0.0, ct, st);
            let axis = Vec3::new(1.0, 0.0, 0.0).cross(bulge);
            let on = geom::Frame::new(Point3::origin() - bulge * (r * half.cos()), axis, bulge);
            if ratio == 1.0 { Curve3::Circle(geom::Circle::new(on, Size::fixture(r))) } else { Curve3::Ellipse(geom::Ellipse::new(on, Size::fixture(r), Size::fixture(r * ratio))) }
        };
        for _ in 0..60 { let m = 0.5 * (lo + hi); if geom_brep::read_edge_incidence_held(&made(m), -half, half, &plane, band).is_ok() { best = m; lo = m } else { hi = m } }
        let shift = r * (1.0 - best.cos());
        if half == 0.01 { println!("greatest admitted: eps {z:e} r {r} ratio {ratio}: tilt {best:.2e}, r*tilt {:.2} eps", r * best / z); }
        if shift > 0.05 * z { println!("ADMITTED eps {z:e} r {r} ratio {ratio} half {half}: tilt {best:.2e}, height {:.2} eps, image moved {:.2} eps", sag * best.sin() / z, shift / z); }
    } } } }
    println!("done");
}

/// Vertices the holder has off the carriers' ends, by up to 0.9 eps each way.
#[test]
fn h3_vertices() {
    let z = 1e-9;
    let band = Band::new(z, 10.0 * z).unwrap();
    let fr = tilted();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..400 {
        let (u, w) = (i as f64 * 0.37, i as f64 * 1.13);
        let off = |t: f64| fr.u_ref() * (0.9 * z * t.cos()) + fr.v_ref() * (0.9 * z * t.sin());
        let v = fr.at_local((0.4, 0.2, 0.0));
        let (p, q) = (v + off(u), v + off(w));
        let (l, n) = geom::Line::chord(fr.at_local((-1.0, 0.1, 0.0)), p);
        let (k, m) = geom::Line::chord(q, fr.at_local((0.3 + (i % 7) as f64 * 0.2, 1.3, 0.0)));
        let (a, b) = (Curve3::Line(l), Curve3::Line(k));
        let key = SurfaceKey::default();
        let rec = Charted::record(key, &Surface::Plane { frame: fr });
        let bare = [Span::new(&a, (0.0, n)), Span::new(&b, (0.0, m))];
        let named = [bare[0].joined(SpanEnd::Stop, v, band), bare[1].joined(SpanEnd::Start, v, band)];
        for (what, [a, b]) in [("bare", bare), ("named", named)] {
            let got = InOnePlane::on_record(&rec, [(key, a), (key, b)]).unwrap().meet(band);
            let w = match got { Ok(m) => format!("{} {:?}", m.points.len(), m.points.first().map(|p| (matches!(p.on_a, geom_brep::curve_pair::Hit::End(_)), matches!(p.on_b, geom_brep::curve_pair::Hit::End(_)), (p.point - v).norm() == 0.0))), Err(_) => "refused".into() };
            *tally.entry(format!("{what}: {w}")).or_default() += 1;
        }
    }
    println!("{tally:#?}");
}
