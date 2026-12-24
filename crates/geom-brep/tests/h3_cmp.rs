//! Review probe (H3): `meet`'s answers and logs over random pairs in space, as text lines.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code, clippy::disallowed_methods)]
use core::f64::consts::TAU;
use core::hash::{Hash, Hasher};
use geom::{Curve3, Frame, StoresFoot};
use geom_core::lift::Stated;
use geom_core::{Band, Interval, Point3, Size, Vec3, k_stats};

use geom_brep::curve_pair::{Span, SpanEnd, meet};

fn next(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
fn u(s: &mut u64, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * ((next(s) >> 11) as f64 / (1u64 << 53) as f64) }

fn go<T: StoresFoot>(c: &[Curve3<f64>; 2], t: [(f64, f64); 2], whole: [bool; 2], join: Option<Point3<f64>>, band: Band) -> String {
    let l = T::from_f64;
    let cv = [0, 1].map(|k: usize| c[k].fixture_at(Stated(l)));
    let sp = [0, 1].map(|k: usize| {
        let s = Span::new(&cv[k], (l(t[k].0), l(t[k].1)));
        let s = match join { Some(q) => s.joined(SpanEnd::Start, Point3::new(l(q.x), l(q.y), l(q.z)), band), None => s };
        if whole[k] { s.endless() } else { s }
    });
    let (r, rec) = k_stats::detached(|| meet(&sp[0], &sp[1], band));
    let r = format!("{r:?}");
    let rec = rec.recorded();
    let log = format!("{:?} | {:?}", rec.verdicts, rec.escalations);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (&r, &log).hash(&mut h);
    let tag = if r.starts_with("Ok") { "Ok" } else { "Err" };
    format!("{tag} n{} v{} e{} {:016x}", r.matches("Meeting {").count(), rec.verdicts.len(), rec.escalations.len(), h.finish())
}

#[test]
fn h3_cmp() {
    let n: u64 = std::env::var("H3_N").ok().and_then(|v| v.parse().ok()).unwrap_or(3000);
    let mut out = String::new();
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10.0 * z).unwrap();
        for i in 0..n {
            let s = &mut (i * 7919 + z.to_bits());
            let (ka, kb) = [(0, 1), (1, 0), (0, 2), (2, 0), (1, 1), (1, 2), (2, 1), (2, 2), (0, 0), (0, 1), (0, 2), (1, 0)][(i % 12) as usize];
            let base = [u(s, -2.0, 2.0), u(s, -2.0, 2.0), u(s, -2.0, 2.0)];
            let n0 = Vec3::new(u(s, -1.0, 1.0), u(s, -1.0, 1.0), u(s, 0.2, 1.0));
            let f = Frame::new(Point3::new(base[0], base[1], base[2]), n0, Vec3::new(1.0, 0.3, 0.1));
            // out of plane: none, in-band, in-gap, small, large
            let amt = |s: &mut u64| { let m = [0.0, 0.0, 0.5 * z, 5.0 * z, 30.0 * z, 1e-3, 0.7][(next(s) % 7) as usize]; m * u(s, -1.0, 1.0) };
            let mut mk = |k: u8, meet_at: [f64; 2], tangent: Option<f64>| {
                let (h, t) = (amt(s), amt(s));
                let tilt = u(s, -3.0, 3.0);
                let p = u(s, 0.2, 3.0);
                let q = if k == 1 { p } else { p * u(s, 0.1, 1.0) };
                let at = u(s, -9.0, 9.0);
                let (du, dv) = if k == 0 { (1.0, 0.0) } else { (-p * at.sin(), q * at.cos()) };
                let tilt = tangent.map_or(tilt, |d| d - dv.atan2(du));
                let (sin, cos) = tilt.sin_cos();
                let (x, y) = if k == 0 { (at, 0.0) } else { (p * at.cos(), q * at.sin()) };
                let c = [meet_at[0] - x * cos + y * sin, meet_at[1] - x * sin - y * cos];
                let u_ref = f.u_ref() * cos + f.v_ref() * sin + f.axis() * t;
                let o = f.at_local((c[0], c[1], h));
                let ax = f.axis() - u_ref * (t + amt(s));
                let make = |o: Point3<f64>| { let on = Frame::new(o, ax, u_ref); match k {
                    0 => { let (l, _) = geom::Line::chord(o, o + u_ref); Curve3::Line(l) }
                    1 => Curve3::Circle(geom::Circle::new(on, Size::fixture(p))),
                    _ => Curve3::Ellipse(geom::Ellipse::new(on, Size::fixture(p), Size::fixture(q))),
                } };
                // the curve's point at `at` stands h over the common point
                let cv = make(o + (f.at_local((0.0, 0.0, h)) - make(o).eval(at)));
                let mut len = || if next(s) % 4 == 0 { z * u(s, 0.0, 40.0) } else { u(s, 0.0, 3.0) };
                let mut tt = (at - len(), at + len());
                let mut whole = false;
                if k != 0 && next(s) % 6 == 0 { tt = (tt.0, tt.0 + TAU); whole = next(s) % 2 == 0; }
                if next(s) % 5 == 0 { tt.0 = at; }
                if next(s) % 8 == 0 { let w = tt.1 - tt.0; tt = (tt.0 + 0.6, tt.0 + 0.6 + w); }
                (cv, tt, whole, tilt + dv.atan2(du))
            };
            let a = mk(ka, [0.0, 0.0], None);
            let near = if i % 3 == 0 { Some(a.3) } else { None };
            let b = mk(kb, [0.0, 0.0], near);
            let c = [a.0, b.0];
            out += &format!("{z:e} {i} {ka}{kb} f64 {}\n", go::<f64>(&c, [a.1, b.1], [a.2, b.2], None, band));
            if i % 3 == 0 { out += &format!("{z:e} {i} {ka}{kb} Int {}\n", go::<Interval>(&c, [a.1, b.1], [a.2, b.2], None, band)); }
        }
    }
    std::fs::write(std::env::var("H3_OUT").unwrap(), out).unwrap();
}
