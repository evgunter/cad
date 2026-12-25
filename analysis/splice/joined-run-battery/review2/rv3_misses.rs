//! Item 3: a run that leaves the side its end is on, comes back to it and meets it apart from the end.
use super::*;
use geom_core::{Tol, Vec3};
struct R(u64);
impl R { fn f(&mut self, a: f64, b: f64) -> f64 {
    self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64) } }
/// y(s) = y0 + -4A/a² s(s−a), z = h(1−s/r), s in bands, to 30 r; optionally run backwards so that the end is the span's stop.
#[test]
fn rv3_misses() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    let n = std::env::var("RV_N").map_or(4000, |s| s.parse::<usize>().unwrap());
    let mut r = R(std::env::var("RV_SEED").map_or(1, |s| s.parse::<u64>().unwrap()) * 104729);
    let poses: Vec<[f64; 9]> = (0..n).map(|_| core::array::from_fn(|_| r.f(0.0, 1.0))).collect();
    let body = crate::test_support_fixtures::brick::<f64>((-0.5, 0.5), (0.0, 1.0), (0.0, 1.0), tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let plane = body.face(top).unwrap().surface().unwrap().clone();
    for (i, p) in poses.iter().enumerate() {
        if std::env::var("RV_ONLY").is_ok_and(|o| !o.split(',').any(|k| k.parse::<usize>() == Ok(i))) { continue; }
        let amp = if p[0] < 0.5 { 1.0 } else { -1.0 } * (0.5f64.max(3.0 * 40f64.powf(p[1])));
        let a = 60.0 * 3000f64.powf(p[2]);
        let root = a * (1.03 * 15f64.powf(p[3]));
        let (h, y0) = (0.1 + 0.85 * p[4], [0.0, 0.9 * (2.0 * p[5] - 1.0)][usize::from(p[6] < 0.7)]);
        let h = if p[7] < 0.5 { h } else { -h };
        let (long, back) = (30.0 * root, p[8] < 0.5);
        if long * z > 0.4 { continue; }
        // Bézier control: a quadratic in s raised to a cubic.
        let (c1, c2) = (4.0 * amp / a * long, -4.0 * amp / (a * a) * long * long);
        let ys = [0.0, c1 / 3.0, (2.0 * c1 + c2) / 3.0, c1 + c2];
        let mut ctl: Vec<_> = (0..4).map(|k| { let t = k as f64 / 3.0;
            Point3::origin() + Vec3::new(long * t * z, (y0 + ys[k]) * z, 1.0 + h * (1.0 - long * t / root) * z) }).collect();
        if back { ctl.reverse(); }
        if (y0 + ys[3]).abs() * z > 0.4 { continue; }
        let kv = geom_core::spline::KnotVector::clamped(vec![0., 0., 0., 0., 1., 1., 1., 1.], 3).unwrap();
        let c = geom::Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(kv, ctl, vec![1.0; 4]).unwrap()));
        let got = wall_crossing(&body, top, Operand::B, &plane, &c, 0.0, 1.0, super::EdgeEnds::unnamed(), band, &super::door_escalates);
        // The truth: y = 0 at these s, from y0 + c s (s - a) with c = -4A/a².
        let q = -4.0 * amp / (a * a);
        let disc = (a * a - 4.0 * y0 / q).max(0.0).sqrt();
        let at = 0.5 * (a + disc);
        let bulge = amp.abs();
        let said = match &got {
            Ok(SpanVerdict::Pierce { t, at: on, .. }) => { let s = if back { 1.0 - t } else { *t } * long; let kind = if matches!(on, StandsOn::In(_)) { "in" } else { "edge" };
                format!("pierce-{kind}-{}", if (s - at).abs() < 0.02 * a + 20.0 { "ok" } else { "ELSEWHERE" }) }
            Ok(o) => format!("{o:?}").chars().take_while(|c| c.is_alphanumeric()).collect(),
            Err(e) => format!("refused {}", format!("{e:?}").chars().take(200).collect::<String>()),
        };
        let clear = bulge > 11.0 && at + 12.0 < root;
        let crossed = geom_brep::curve_face::cross(&geom_brep::curve_pair::Span::new(&c, (0.0, 1.0)), &plane, band);
        if std::env::var("RV_TRACE").is_ok() { println!("TRACE cross {}", match &crossed { Ok(c) => format!("ok {:?}", c.meetings), Err(e) => format!("err found {:?} windows {:?}", e.found, e.windows) }.chars().take(500).collect::<String>()); }
        println!("MIS {i} clear={clear} {said} | A={amp:.1} a={a:.0} at={at:.0} root={root:.0} h={h:.2} y0={y0:.2} back={back} slope={:.1e}", 4.0 * bulge / a);
    }
}
