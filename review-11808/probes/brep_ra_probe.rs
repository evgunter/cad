//! Review probes of PR 11808 (a reviewer's own file).
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stderr)]
use super::*;
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::interval::certification::Certification as _;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol};
use std::sync::Arc;

pub(crate) struct Rng(pub u64);
impl Rng {
    pub fn new(salt: u64) -> Self {
        let s = std::env::var("CAD_FUZZ_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(7u64);
        Self((s ^ salt).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    pub fn log(&mut self, a: f64, b: f64) -> f64 {
        self.within(a.ln(), b.ln()).exp()
    }
    pub fn upto(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn i(x: f64) -> Interval {
    Interval::point(x)
}
fn at(p: Point3<f64>) -> Point3<Interval> {
    p.map(Interval::point)
}
pub(crate) fn kv(r: &mut Rng, p: usize, inner: usize) -> KnotVector {
    let mut k: Vec<f64> = (0..inner).map(|_| r.within(0.05, 0.95)).collect();
    k.sort_by(f64::total_cmp);
    KnotVector::clamped([vec![0.0; p + 1], k, vec![1.0; p + 1]].concat(), p).unwrap()
}
pub(crate) fn held(k: &KnotVector) -> Knots<Interval> {
    Knots::from(k.clone()).map(Interval::point).unwrap()
}
/// a bracket about a weight in 0.1..10, of relative half width drawn from 1e-15 to `most`
pub(crate) fn wb(r: &mut Rng, most: f64) -> (f64, f64) {
    let w = r.log(0.1, 10.0);
    let h = r.log(1e-15, most);
    (w * (1.0 - h), w * (1.0 + h))
}
pub(crate) fn member(r: &mut Rng, b: (f64, f64)) -> f64 {
    match r.upto(3) {
        0 => b.0,
        1 => b.1,
        _ => r.within(b.0, b.1),
    }
}

#[test]
fn ra_rows_apart_is_a_bound() {
    let mut r = Rng::new(1);
    let (mut worst, mut tight) = (0.0f64, f64::INFINITY);
    for case in 0..4000 {
        let p = 1 + r.upto(4);
        let inner = r.upto(4);
        let k = kv(&mut r, p, inner);
        let n = p + 1 + inner;
        let far = if r.next() < 0.3 { 1e4 } else { 0.0 };
        let size = r.log(1e-3, 1e2);
        let net: Vec<Point3<f64>> = (0..n)
            .map(|_| Point3::new(far + size * r.next(), size * r.next(), size * r.next()))
            .collect();
        let most = if case % 2 == 0 { 0.9 } else { 1e-3 };
        let rows: Vec<_> = (0..n).map(|_| wb(&mut r, most)).collect();
        let hw: Vec<_> = rows
            .iter()
            .map(|b| Interval::from_bounds(b.0, b.1))
            .collect();
        let hn: Vec<_> = net.iter().map(|p| at(*p)).collect();
        let charge = weight_rows_apart(&hw, &hw, &hn).hi();
        let floor = 1e-12 * (far + size);
        for _ in 0..8 {
            let a: Vec<f64> = rows.iter().map(|b| member(&mut r, *b)).collect();
            let b: Vec<f64> = rows.iter().map(|b| member(&mut r, *b)).collect();
            let own = weight_rows_apart(&a, &b, &net);
            let ca = NurbsCurve3::<f64>::new(k.clone(), net.clone(), a).unwrap();
            let cb = NurbsCurve3::<f64>::new(k.clone(), net.clone(), b).unwrap();
            let far = (0..=60)
                .map(|k| f64::from(k) / 60.0)
                .map(|t| ca.eval(t).distance(cb.eval(t)))
                .fold(0.0, f64::max);
            assert!(
                far <= charge + floor && far <= own + floor,
                "{case}: {far} against {charge}, own {own}"
            );
            if own > 1e3 * floor {
                worst = worst.max(far / own);
                tight = tight.min(far / own);
            }
        }
    }
    eprintln!("RA rows apart: greatest reached/own charge {worst:.4}, least {tight:.2e}");
}

#[test]
fn ra_places_apart_is_a_bound() {
    let mut r = Rng::new(2);
    let mut worst = 0.0f64;
    for case in 0..20000 {
        let most = if case % 2 == 0 { 0.95 } else { 1e-3 };
        let n = 2 + 2 * r.upto(3);
        let rows: Vec<_> = (0..n).map(|_| wb(&mut r, most)).collect();
        let hw: Vec<_> = rows
            .iter()
            .map(|b| Interval::from_bounds(b.0, b.1))
            .collect();
        let charge = arc_places_apart(&hw, &hw).hi();
        let a: Vec<f64> = rows.iter().map(|b| member(&mut r, *b)).collect();
        let b: Vec<f64> = rows.iter().map(|b| member(&mut r, *b)).collect();
        let own = arc_places_apart(&a, &b);
        for j in 0..n - 1 {
            let place = |e: &[f64], t: f64| {
                let l = (e[j + 1] / e[j]).sqrt();
                l * t / (1.0 - t + l * t)
            };
            for k in 0..=50 {
                let t = f64::from(k) / 50.0;
                let d = (place(&a, t) - place(&b, t)).abs();
                assert!(
                    d <= charge + 1e-14 && d <= own + 1e-14,
                    "{case}: {d} against {charge}, {own}"
                );
                if own > 1e-10 {
                    worst = worst.max(d / own);
                }
            }
        }
    }
    eprintln!("RA places apart: greatest reached/own charge {worst:.4}");
}

/// Through the door: the column of a wall over wide weights and a carrier of the same brackets.
#[test]
fn ra_a_seams_certificate_holds_its_members() {
    let mut r = Rng::new(3);
    let (mut ok, mut no, mut worst) = (
        0,
        std::collections::BTreeMap::<String, usize>::new(),
        0.0f64,
    );
    let eps = Tol::witness().eps();
    for case in 0..std::env::var("RA_N").map_or(1200, |n| n.parse().unwrap()) {
        let p = 1 + r.upto(3);
        let inner = r.upto(3);
        let k = kv(&mut r, p, inner);
        let n = p + 1 + inner;
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let col: Vec<Point3<f64>> = (0..n)
            .map(|j| Point3::new(0.2 * r.next(), j as f64, r.next()))
            .collect();
        let far: Vec<Point3<f64>> = col
            .iter()
            .map(|q| Point3::new(q.x + 1.0, q.y, q.z))
            .collect();
        let rel = eps * r.log(1e-4, 10.0);
        let rows: Vec<(f64, f64)> = (0..n)
            .map(|_| {
                let w = r.log(0.1, 10.0);
                (w * (1.0 - rel), w * (1.0 + rel))
            })
            .collect();
        let hw: Vec<_> = rows
            .iter()
            .map(|b| Interval::from_bounds(b.0, b.1))
            .collect();
        let wall = NurbsSurface::new(
            held(&ku),
            held(&k),
            col.iter().chain(&far).map(|p| at(*p)).collect(),
            [hw.clone(), hw.clone()].concat(),
        )
        .unwrap();
        let back = case % 2 == 1;
        let carrier =
            NurbsCurve3::new(held(&k), col.iter().map(|p| at(*p)).collect(), hw.clone()).unwrap();
        let (carrier, ends) = if back {
            (carrier.reversed(), (1.0, 0.0))
        } else {
            (carrier, (0.0, 1.0))
        };
        let (t0, t1) = carrier.knot_values().domain();
        let image = Pcurve::iso_column(i(0.0), (i(ends.0), i(ends.1)), (t0, t1));
        match PcurveCache::certify(
            image,
            t0,
            t1,
            &Curve3::Nurbs(Arc::new(carrier)),
            &Surface::Nurbs(Arc::new(wall)),
            band(),
        ) {
            Err(e) => {
                if back && no.len() < 3 {
                    eprintln!("RA back {case}: {e:?}");
                }
                let s = format!("{e:?}");
                *no.entry(s.chars().take(60).collect()).or_default() += 1;
            }
            Ok(c) => {
                ok += 1;
                let env = c.certificate().envelope.hi();
                for _ in 0..12 {
                    let a: Vec<f64> = rows.iter().map(|b| member(&mut r, *b)).collect();
                    let b: Vec<f64> = rows.iter().map(|b| member(&mut r, *b)).collect();
                    let ca = NurbsCurve3::<f64>::new(k.clone(), col.clone(), a).unwrap();
                    let cb = NurbsCurve3::<f64>::new(k.clone(), col.clone(), b).unwrap();
                    let d = (0..=40)
                        .map(|k| f64::from(k) / 40.0)
                        .map(|t| ca.eval(t).distance(cb.eval(t)))
                        .fold(0.0, f64::max);
                    assert!(d <= env + 1e-14, "{case} back {back}: {d} past {env}");
                    if env > 1e-13 {
                        worst = worst.max(d / env);
                    }
                }
            }
        }
    }
    eprintln!("RA seam at {eps:e}: certified {ok}, refused {no:?}, reached/envelope {worst:.3}");
}

/// The mark after every operation at Interval, and the readers it licenses.
#[test]
fn ra_an_interior_row_holds_its_members() {
    let mut r = Rng::new(4);
    let mut worst_w = 0.0f64;
    for case in 0..1500 {
        let (pu, pv) = (1 + r.upto(3), 1 + r.upto(3));
        let (iu, iv) = (r.upto(3), r.upto(3));
        let (ku, kvv) = (kv(&mut r, pu, iu), kv(&mut r, pv, iv));
        let (nu, nv) = (pu + 1 + iu, pv + 1 + iv);
        let net: Vec<Point3<f64>> = (0..nu * nv)
            .map(|k| {
                Point3::new(
                    (k / nv) as f64 + r.next(),
                    (k % nv) as f64 + r.next(),
                    r.next(),
                )
            })
            .collect();
        let column: Vec<_> = (0..nu).map(|_| wb(&mut r, 0.05)).collect();
        let hc: Vec<_> = column
            .iter()
            .map(|b| Interval::from_bounds(b.0, b.1))
            .collect();
        let wide = NurbsSurface::over_one_column(
            held(&ku),
            held(&kvv),
            net.iter().map(|p| at(*p)).collect(),
            &hc,
        )
        .unwrap();
        let a: Vec<f64> = column.iter().map(|b| member(&mut r, *b)).collect();
        let one = NurbsSurface::<f64>::new(
            ku.clone(),
            kvv.clone(),
            net.clone(),
            (0..nu * nv).map(|k| a[k / nv]).collect(),
        )
        .unwrap();
        // a chain of the operations that carry the mark, tracked by hand
        let (mut w, mut m, mut along_v) = (wide, one, true);
        for _ in 0..r.upto(6) {
            match r.upto(6) {
                0 => {
                    w = w.transposed();
                    m = m.transposed();
                    along_v = !along_v;
                }
                1 => {
                    w = w.reversed_u();
                    m = m.reversed_u();
                }
                2 => {
                    w = w.reversed_v();
                    m = m.reversed_v();
                }
                3 => {
                    w = w.map_points(|p| Point3::new(p.y, -p.x, p.z + i(2.0)));
                    m = m.map_points(|p| Point3::new(p.y, -p.x, p.z + 2.0));
                }
                4 => {
                    w = w.map_points(|p| Point3::new(p.x * i(3.0), p.y * i(3.0), p.z * i(3.0)));
                    m = m.map_points(|p| Point3::new(p.x * 3.0, p.y * 3.0, p.z * 3.0));
                }
                _ => {
                    w = w.with_rect_memo();
                }
            }
        }
        assert_eq!(
            (
                w.weights_constant_along(true),
                w.weights_constant_along(false)
            ),
            (!along_v, along_v),
            "{case}"
        );
        // the weights really are constant along it
        let (_, cv) = w.control_counts();
        let hw = w.held_weights();
        for k in 0..hw.len() {
            let to = if along_v { k - k % cv } else { k % cv };
            assert!(hw[k].lo() == hw[to].lo() && hw[k].hi() == hw[to].hi());
        }
        let ((u0, u1), (v0, v1)) = (
            m.knots_u_f64_interim().domain(),
            m.knots_v_f64_interim().domain(),
        );
        let u = r.within(u0, u1);
        let row = crate::nurbs_iso::interior_iso_u(&w, i(u)).unwrap();
        for k in 0..=20 {
            let v = v0 + (v1 - v0) * f64::from(k) / 20.0;
            let (g, p) = (row.eval(i(v)), m.eval(u, v));
            for (g, p) in [(g.x, p.x), (g.y, p.y), (g.z, p.z)] {
                assert!(
                    g.lo() - 1e-11 <= p && p <= g.hi() + 1e-11,
                    "{case}: {p} outside {g:?}"
                );
                if (g.hi() - g.lo()).is_infinite() && worst_w.is_finite() {
                    eprintln!(
                        "RA inf {case} deg {pu} {pv} inner {iu} {iv} u {u} v {v}: knots {:?} {:?} weights {:?} row control {:?} w {:?}",
                        w.knots_u_f64_interim().knots(),
                        w.knots_v_f64_interim().knots(),
                        hw,
                        row.control(),
                        row.held_weights()
                    );
                }
                worst_w = worst_w.max(g.hi() - g.lo());
            }
        }
    }
    eprintln!("RA interior rows: widest {worst_w:.3}");
}
