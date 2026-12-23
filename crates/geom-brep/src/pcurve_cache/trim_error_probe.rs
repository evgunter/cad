//! PROBE (second review): not for merge. The error against samples.
use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_core::scalar_map::Included as _;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Point2, Point3, Vec3};

use super::harmonic_sup_rows::{band, zero};
use super::iso_arc_weight_rows::ArcRow;
use super::{Pcurve, PcurveCache};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

fn kv(n: usize, p: usize) -> KnotVector {
    let mut k = vec![0.0; p + 1];
    k.extend((1..n - p).map(|i| i as f64 / (n - p) as f64));
    k.extend(vec![1.0; p + 1]);
    KnotVector::clamped(k, p).unwrap()
}

/// A wavy net `(nu, nv)` of degrees `(pu, pv)`, weights varying along `v`.
fn wavy(r: &mut Rng, nu: usize, nv: usize, pu: usize, pv: usize, rational: bool) -> NurbsSurface<f64> {
    let wv: Vec<f64> = (0..nv).map(|_| if rational { r.within(0.6, 1.7) } else { 1.0 }).collect();
    let mut c = Vec::new();
    let mut w = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
            c.push(Point3::new(x + r.within(-0.05, 0.05), 2.0 * y + r.within(-0.05, 0.05), r.within(-0.1, 0.1)));
            w.push(wv[j]);
        }
    }
    NurbsSurface::new(kv(nu, pu), kv(nv, pv), c, w).unwrap()
}

/// The chart with every control point moved by up to `amp` on each axis.
fn shaken(r: &mut Rng, s: &Surface<f64>, amp: f64) -> Surface<f64> {
    let n = s.spline_chart().unwrap();
    let c = n
        .control()
        .iter()
        .map(|p| *p + Vec3::new(r.within(-amp, amp), r.within(-amp, amp), r.within(-amp, amp)))
        .collect();
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(n.knot_values_u().clone(), n.knot_values_v().clone(), c, n.weights().to_vec()).unwrap(),
    ))
}

#[derive(Default, Debug)]
struct Tally {
    read: usize,
    none: usize,
    under: usize,
    uncertified: usize,
    least: f64,
    most: f64,
}

fn check(t: &mut Tally, row: &PcurveCache<f64>, c: &Curve3<f64>, s: &Surface<f64>) {
    let Some(e) = row.trim_error(c, s, band()) else {
        t.none += 1;
        return;
    };
    // The same reading of the row's inputs lifted to point brackets.
    let (t0, t1) = row.params();
    let mut sup = 0.0_f64;
    for k in 0..=600 {
        let x = (t0 + (t1 - t0) * f64::from(k) / 600.0).min(t1);
        let p = row.pcurve().eval(x);
        sup = sup.max((s.eval(p.x, p.y) - c.eval(x)).norm());
    }
    t.read += 1;
    if sup > e + 4e-15 {
        t.under += 1;
    }
    let q = if e > 1e-13 { sup / e } else { 1.0 };
    t.least = if t.read == 1 { q } else { t.least.min(q) };
    t.most = t.most.max(q);
}

fn stated(image: &Pcurve<f64>, span: (f64, f64), c: &Curve3<f64>, s: &Surface<f64>) -> Option<PcurveCache<f64>> {
    PcurveCache::certify_stated_image(image, span, c, s, band(), Some(crate::FittedLane::certified())).ok()
}

#[test]
fn the_error_holds_samples_of_every_class() {
    let mut r = Rng(0xdeadbeefcafe);
    let mut out: std::collections::BTreeMap<String, Tally> = Default::default();
    let amps = [0.0, 0.1, 0.5, 0.9, 3.0].map(|s| s * zero());
    for round in 0..24 {
        for rational in [false, true] {
            // A spline seam on a boundary or interior column, forward and back.
            let n = wavy(&mut r, 4, 6, 2, 3, rational);
            let s = Surface::Nurbs(Arc::new(n.clone()));
            for (which, u) in [("start", 0.0), ("end", 1.0), ("inside", r.within(0.2, 0.8))] {
                let col = match which {
                    "start" => crate::nurbs_iso::boundary_iso_u(&n, false).unwrap(),
                    "end" => crate::nurbs_iso::boundary_iso_u(&n, true).unwrap(),
                    _ => crate::nurbs_iso::interior_iso_u(&n, u).unwrap(),
                };
                let c = Curve3::Nurbs(Arc::new(col));
                let span = if round % 2 == 0 { (0.0, 1.0) } else { (r.within(0.0, 0.3), r.within(0.6, 1.0)) };
                let drift = r.within(-0.3, 0.3) * zero();
                let u2 = if which == "inside" { u + drift } else { u };
                let v0 = 0.2 * drift;
                let v0 = v0.max(0.0);
                let image = Pcurve::iso_line_for_tests([u2, v0], [0.0, 1.0 - 2.0 * v0]).unwrap();
                let t = out.entry(format!("iso seam {which} rational {rational}")).or_default();
                match stated(&image, span, &c, &s) {
                    Some(row) => {
                        for a in amps {
                            check(t, &row, &c, &shaken(&mut r, &s, a));
                        }
                    }
                    None => t.uncertified += 1,
                }
            }
            // A net's image: a diagonal of a bilinear flat sheet, a spline carrier.
            let k = 5;
            let pts: Vec<(f64, f64)> = (0..k).map(|i| (0.1 + 0.2 * i as f64, r.within(0.1, 0.9))).collect();
            let w: Vec<f64> = (0..k).map(|_| if rational { r.within(0.7, 1.4) } else { 1.0 }).collect();
            let img = NurbsCurve2::new(kv(k, 3), pts.iter().map(|&(x, y)| Point2::new(x, y)).collect(), w.clone()).unwrap();
            let car = NurbsCurve3::new(kv(k, 3), pts.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(), w).unwrap();
            let flat = Surface::Nurbs(Arc::new(NurbsSurface::new(kv(2, 1), kv(2, 1),
                vec![Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0), Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 1.0, 0.0)],
                vec![1.0; 4]).unwrap()));
            let c = Curve3::Nurbs(Arc::new(car));
            let span = if round % 2 == 0 { (0.0, 1.0) } else { (0.25, 0.7) };
            let t = out.entry(format!("net rational {rational}")).or_default();
            if round < 8 {
                match stated(&Pcurve::General(Arc::new(img.clone())), span, &c, &flat) {
                    Some(row) => for a in amps { check(t, &row, &c, &shaken(&mut r, &flat, a)) },
                    None => t.uncertified += 1,
                }
                let t = out.entry(format!("fit rational {rational}")).or_default();
                match PcurveCache::admit_fit(img, span.0, span.1, &c, &flat, band(), crate::FittedLane::<f64>::certified()) {
                    Ok(row) => for a in amps { check(t, &row, &c, &shaken(&mut r, &flat, a)) },
                    Err(_) => t.uncertified += 1,
                }
            }
        }
        // A line on a row of a plain net, its span any part, its rate any.
        let (w, sp) = (r.within(0.5, 40.0), r.within(0.5, 3.0));
        let s = Surface::Nurbs(Arc::new(NurbsSurface::new(kv(3, 2), kv(2, 1), (0..6).map(|k| {
            Point3::new(w * (k / 2) as f64 / 2.0, sp * (k % 2) as f64, 0.0)
        }).collect(), vec![1.0; 6]).unwrap()));
        let v = [0.0, 1.0, r.within(0.1, 0.9)][round % 3];
        let c = Curve3::line(Point3::new(0.0, sp * v, 0.0), geom_core::UnitVec3::squared(Vec3::unit_x()));
        let image = Pcurve::iso_line_for_tests([0.0, v], [1.0 / w, 0.0]).unwrap();
        let t = out.entry("iso line".into()).or_default();
        match stated(&image, (0.1 * w, w), &c, &s) {
            Some(row) => for a in amps { check(t, &row, &c, &shaken(&mut r, &s, a)) },
            None => t.uncertified += 1,
        }
        // Arc rims: plain and unequal end weights, a quarter and a half, part spans.
        let q = core::f64::consts::FRAC_1_SQRT_2;
        let radius = r.within(0.5, 20.0);
        let (a, b, d) = (r.within(0.6, 1.6), r.within(0.6, 1.6), r.within(0.6, 1.6));
        let g = |x: f64, y: f64| (x * y).sqrt() * q;
        for (what, arc) in [
            ("quarter", ArcRow::quarter(radius, [1.0, q, 1.0])),
            ("quarter unequal", ArcRow::quarter(radius, [a, g(a, b), b])),
            ("half", ArcRow::half(radius, [1.0, q, 1.0, q, 1.0])),
            ("half unequal", ArcRow::half(radius, [a, g(a, b), b, g(b, d), d])),
        ] {
            let (c, s) = (arc.carrier_for_probe(), arc.wall::<f64>());
            let t = out.entry(format!("arc {what}")).or_default();
            let end = arc.angle();
            let Ok(Some(image)) = crate::pick_arc_rim(&c, (0.0, end), &s, band()) else {
                t.uncertified += 1;
                continue;
            };
            let over = 0.3 * zero() / radius;
            let span = [(0.0, end), (0.3, 0.8 * end), (0.0, end + over), (-over, end)][round % 4];
            match PcurveCache::certify(image, span.0, span.1, &c, &s, band()) {
                Ok(row) => for a in amps { check(t, &row, &c, &shaken(&mut r, &s, a)) },
                Err(_) => t.uncertified += 1,
            }
        }
    }
    let mut bad = 0;
    for (k, t) in &out {
        println!("{k}: {t:?}");
        bad += t.under;
    }
    assert_eq!(bad, 0);
}

/// On a body of enclosures the bound is of every member: brackets of the
/// chart as wide as `w`, against members of it at `f64`.
#[test]
fn the_error_holds_every_member_of_a_wide_chart() {
    let mut r = Rng(99);
    let n = wavy(&mut r, 4, 6, 2, 3, true);
    let s = Surface::Nurbs(Arc::new(n.clone()));
    let c = Curve3::Nurbs(Arc::new(crate::nurbs_iso::boundary_iso_u(&n, false).unwrap()));
    let image = Pcurve::iso_line_for_tests([0.0, 0.0], [0.0, 1.0]).unwrap();
    let row = stated(&image, (0.0, 1.0), &c, &s).unwrap();
    let at = PcurveCache::certify_stated_image(
        &Pcurve::<Interval>::iso_line_for_tests([0.0, 0.0], [0.0, 1.0]).unwrap(), (Interval::from_bounds(0.0, 0.0), Interval::from_bounds(1.0, 1.0)),
        &c.included(), &s.included(), band(), Some(crate::FittedLane::certified()),
    ).unwrap();
    for w in [0.0, 1e-12, 1e-10] {
        let wide = n.included();
        let ctl = wide.control().iter().map(|p| {
            p.map(|x| x + Interval::from_bounds(-w, w))
        }).collect();
        let wide = Surface::Nurbs(Arc::new(NurbsSurface::new(wide.knot_values_u().clone(), wide.knot_values_v().clone(), ctl, wide.weights().to_vec()).unwrap()));
        let e = at.trim_error(&c.included(), &wide, band()).unwrap();
        for _ in 0..40 {
            let m = shaken(&mut r, &s, w);
            for k in 0..=200 {
                let x = f64::from(k) / 200.0;
                let p = row.pcurve().eval(x);
                assert!((m.eval(p.x, p.y) - c.eval(x)).norm() <= e + 2e-15);
            }
        }
        println!("width {w:e}: error {e:e}");
    }
}
