#![allow(warnings, clippy::all)]
use super::*;
use geom::{Frame, NurbsCurve2, NurbsCurve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Tol, UnitVec3};
use std::sync::Arc;
use test_utils::fuzz::{self, Rng};
type P = Point3<f64>;
type V = Vec3<f64>;
fn envf(k: &str, d: f64) -> f64 {
    getv(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d)
}
fn ends(p: usize) -> KnotVector {
    KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p).unwrap()
}
fn bern(n: usize, i: usize, t: f64) -> f64 {
    let c = |n: usize, k: usize| (0..k).fold(1.0, |a, j| a * (n - j) as f64 / (j + 1) as f64);
    c(n, i) * t.powi(i as i32) * (1.0 - t).powi((n - i) as i32)
}
/// A sheet's ray over the run: its direction's angle about x at t.
#[derive(Clone)]
struct Ray {
    poles: Vec<(f64, f64)>,
    plane: bool,
    row: Vec<V>,
}
impl Ray {
    fn angle(&self, t: f64) -> f64 {
        let n = self.poles.len() - 1;
        let (mut y, mut z) = (0.0, 0.0);
        for (i, p) in self.poles.iter().enumerate() {
            let b = bern(n, i, t);
            y += b * p.0;
            z += b * p.1;
        }
        z.atan2(y)
    }
    fn side(&self, l: f64, along: bool, rev: bool, pe: f64) -> Side {
        // chart normal du x dv = x cross d. A half that walks +x has m = x cross d.
        // `along` is told of the half against the edge's own way, `rev` of the edge against x.
        let plus = along != rev;
        let sense = if plus {
            FaceSense::ALONG
        } else {
            FaceSense::ALONG.reversed()
        };
        let sheet = if self.plane {
            let d = V::new(0.0, self.poles[0].0, self.poles[0].1).normalize();
            let s: Surface<f64> = Surface::Plane {
                frame: Frame::new(P::origin(), V::unit_x().cross(d), V::unit_x()),
            };
            Sheet::Analytic(Box::new(s.read_brackets()))
        } else {
            let n = self.poles.len() - 1;
            let seam = envf("SEAM", 0.0) > 0.0;
            let mut rows = Vec::new();
            for i in 0..=n {
                let x = P::origin() + V::unit_x() * (l * i as f64 / n as f64) + self.row[i];
                rows.push([
                    x,
                    x + V::new(0.0, self.poles[i].0, self.poles[i].1) * l.min(1.0),
                ]);
            }
            let (c, (u0, u1)) = if seam {
                let at = |args: &[f64]| {
                    let mut r = rows.clone();
                    for (k, t) in args.iter().enumerate() {
                        for i in 0..n - k {
                            r[i] = [0, 1].map(|j| r[i][j] + (r[i + 1][j] - r[i][j]) * *t);
                        }
                    }
                    r[0]
                };
                let piece = |a: f64, b: f64| -> Vec<[P; 2]> {
                    (0..=n)
                        .map(|i| {
                            at(&(0..n)
                                .map(|j| if j < i { b } else { a })
                                .collect::<Vec<_>>())
                        })
                        .collect()
                };
                let mut net = piece(0.625, 1.09375);
                for i in 1..n {
                    net.push([0.0, 1.0].map(|z| {
                        P::new(
                            l * (1.5 - 2.0 * i as f64 / n as f64),
                            3.0 * l,
                            z * l.min(1.0),
                        )
                    }));
                }
                net.extend(piece(-0.078125, 0.625));
                let k = [
                    vec![0.0; n + 1],
                    vec![0.3; n],
                    vec![0.55; n],
                    vec![1.0; n + 1],
                ]
                .concat();
                let w = vec![1.0; 2 * net.len()];
                let c =
                    NurbsSurface::new(KnotVector::clamped(k, n).unwrap(), ends(1), net.concat(), w)
                        .unwrap();
                assert!(geom_brep::spline_net_closes(
                    &c,
                    geom_brep::ChartAxis::U,
                    Band::linear(Tol::witness()).unwrap()
                ));
                (c, (0.6, 1.24))
            } else {
                (
                    NurbsSurface::new(ends(n), ends(1), rows.concat(), vec![1.0; 2 * n + 2])
                        .unwrap(),
                    (0.0, 1.0),
                )
            };
            let (u0, u1) = if rev { (u1, u0) } else { (u0, u1) };
            let im = NurbsCurve2::new(
                KnotVector::clamped(vec![0.0, 0.0, pe, pe], 1).unwrap(),
                vec![Point2::new(u0, 0.0), Point2::new(u1, 0.0)],
                vec![1.0; 2],
            )
            .unwrap();
            let im: geom_brep::Pcurve<f64> = geom_brep::Pcurve::General(Arc::new(im));
            let image = im.read_brackets().unwrap();
            let whole = image.chart_box(point(0.0), point(pe));
            Sheet::Spline(Box::new(OnChart {
                chart: c.read_brackets(),
                image,
                whole,
            }))
        };
        Side {
            sheet,
            sense,
            along,
        }
    }
}
fn prove(ea: &Edge, eb: &Edge, run: Run, band: Band, most: usize) -> (Option<bool>, usize) {
    let (ea, eb) = if is_fitted(&ea.carrier) {
        (eb, ea)
    } else {
        (ea, eb)
    };
    let halves = |e: &Edge, (lo, hi): (f64, f64)| {
        let mid = geom::mid_param(lo, hi);
        [(lo, mid), (mid, hi)].map(|t| (t, e.over(t)))
    };
    let mut stack = vec![(
        (ea.params, ea.over(ea.params)),
        (eb.params, eb.over(eb.params)),
        None,
    )];
    let mut read = 0;
    while let Some(((ta, pa), (tb, pb), axis)) = stack.pop() {
        if pa.elsewhere(&pb, band) {
            continue;
        }
        read += 1;
        if read > most {
            return (None, read);
        }
        let axis = axis.or_else(|| ea.axis(ta, band));
        if axis.is_some_and(|x| pa.sheets_apart(&pb, run, x)) {
            continue;
        }
        for ha in halves(ea, ta) {
            for hb in halves(eb, tb) {
                stack.push((ha, hb, axis));
            }
        }
    }
    (Some(true), read)
}
#[test]
fn probe_run() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = Band::linear(tol).unwrap();
    let mut rng = fuzz::pinned_sweep("probe_run", 0x2a);
    let coplanar = envf("COPLANAR", 0.0);
    let lone = envf("LONE", 0.0) > 0.0;
    let most = envf("MOST", 16384.0) as usize;
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for case in 0..envf("N", 3000.0) as usize {
        let l = eps * rng.log_uniform(envf("L0", 20.0), envf("L1", 1e7));
        let amp = rng.log_uniform(envf("AMP0", 1e-3), envf("AMP1", 1.0));
        // b's lower ray's plane runs on into a's upper: coplanar pose
        let cop = rng.range(0.0, 1.0) < coplanar;
        // angles ccw: a2 < a1 < b2 < b1 < a2 + tau
        let gaps: Vec<f64> = (0..4).map(|_| rng.log_uniform(1e-3, 1.0)).collect();
        let sum: f64 = gaps.iter().sum();
        let g: Vec<f64> = gaps
            .iter()
            .map(|x| x / sum * core::f64::consts::TAU)
            .collect();
        let base = rng.range(-3.0, 3.0);
        let mut mids = [
            base + g[0],
            base,
            base + g[0] + g[1],
            base + g[0] + g[1] + g[2],
        ]; // a1, a2, b2, b1
        if cop {
            mids[3] = mids[0] + core::f64::consts::PI;
            let gap = rng.log_uniform(0.01, 0.6) * amp;
            mids[2] = mids[0] + gap;
            mids[1] = mids[0] - core::f64::consts::PI + gap * rng.range(0.1, 0.9);
        }
        let mut ray = |rng: &mut Rng, mid: f64, plane: bool| {
            let n = 2 + rng.below(4);
            let poles: Vec<(f64, f64)> = (0..=n)
                .map(|i| {
                    let a = mid
                        + if plane {
                            0.0
                        } else {
                            rng.range(-1.0, 1.0) * amp
                        };
                    (a.cos(), a.sin())
                })
                .collect();
            let row = (0..=n)
                .map(|i| {
                    if plane || rng.below(4) == 0 {
                        V::unit_x() * 0.0
                    } else {
                        V::new(0.0, rng.range(-0.45, 0.45), rng.range(-0.45, 0.45)) * eps
                    }
                })
                .collect();
            Ray { poles, plane, row }
        };
        let (pa1, pa2, pb2, pb1) = if cop {
            (true, rng.below(2) == 0, false, true)
        } else {
            (
                rng.below(2) == 0,
                rng.below(2) == 0,
                rng.below(3) == 0,
                rng.below(2) == 0,
            )
        };
        let (a1, a2, b2, b1) = (
            ray(&mut rng, mids[0], pa1),
            ray(&mut rng, mids[1], pa2),
            ray(&mut rng, mids[2], pb2),
            ray(&mut rng, mids[3], pb1),
        );
        if a1.plane && a2.plane && b1.plane && b2.plane {
            continue;
        }
        let carrier = |rng: &mut Rng, rev: bool| {
            let kind = if cop { 1 } else { rng.below(2) };
            let (p, q) = (P::origin(), P::new(l, 0.0, 0.0));
            let (p, q) = if rev { (q, p) } else { (p, q) };
            if kind == 0 {
                let off = V::new(0.0, rng.range(-0.4, 0.4), rng.range(-0.4, 0.4)) * eps;
                let to = V::new(0.0, rng.range(-0.4, 0.4), rng.range(-0.4, 0.4)) * eps;
                let d = (q + to) - (p + off);
                ("line", Curve3::line(p + off, UnitVec3::along(d)), d.norm())
            } else {
                let n = 5;
                let poles = (0..=n)
                    .map(|i| {
                        p + (q - p) * (i as f64 / n as f64)
                            + V::new(0.0, rng.range(-0.4, 0.4), rng.range(-0.4, 0.4)) * eps
                    })
                    .collect();
                (
                    "spline",
                    Curve3::Nurbs(Arc::new(
                        NurbsCurve3::new(ends(n), poles, vec![1.0; n + 1]).unwrap(),
                    )),
                    1.0,
                )
            }
        };
        let (ra, rb) = (rng.below(2) == 0, rng.below(2) == 0);
        let (ka, ca, la) = carrier(&mut rng, ra);
        let (kb, cb, lb) = carrier(&mut rng, rb);
        // wedge a is ccw from a2 to a1: a1's half walks +x, a2's -x.
        let ea = Edge {
            carrier: ca.read_brackets(),
            params: (0.0, la),
            band,
            sides: if ra {
                [a2.side(l, true, true, la), a1.side(l, false, true, la)]
            } else {
                [a1.side(l, true, false, la), a2.side(l, false, false, la)]
            },
        };
        let eb = Edge {
            carrier: cb.read_brackets(),
            params: (0.0, lb),
            band,
            sides: if rb {
                [b2.side(l, true, true, lb), b1.side(l, false, true, lb)]
            } else {
                [b1.side(l, true, false, lb), b2.side(l, false, false, lb)]
            },
        };
        let run = if ra == rb {
            Run::Together
        } else {
            Run::Opposed
        };
        // truth: the least the two gaps between the wedges get, of what is unwrapped from the middle, where one side at least is a net.
        let tau = core::f64::consts::TAU;
        let mut least = f64::INFINITY;
        let mut start = f64::INFINITY;
        for (x, y) in [(&a1, &b2), (&b1, &a2)] {
            if x.plane && y.plane {
                continue;
            }
            let at = |t: f64| y.angle(t) - x.angle(t);
            let m = at(0.5).rem_euclid(tau);
            start = start.min(m).min(tau - m);
            for dir in [-1.0, 1.0] {
                let mut g = m;
                let mut old = at(0.5);
                for i in 1..=2000 {
                    let new = at(0.5 + dir * i as f64 / 4000.0);
                    let mut d = new - old;
                    d -= tau * (d / tau).round();
                    g += d;
                    old = new;
                    least = least.min(g);
                }
            }
        }
        let slope = 6.0 * eps / l;
        // both wedges must be honest wedges and disjoint at the middle
        let order = {
            let a = a2.angle(0.5);
            let f = |r: &Ray| (r.angle(0.5) - a).rem_euclid(tau);
            let (x, y, z) = (f(&a1), f(&b2), f(&b1));
            x < y && y < z
        };
        if !order || start < 5.0 * slope {
            *tally.entry("skipped".into()).or_default() += 1;
            continue;
        }
        let overlaps = least < -(0.002_f64.max(20.0 * slope));
        let (said, pairs) = prove(&ea, &eb, run, band, most);
        let what = format!(
            "{}{} {}",
            if cop { "coplanar " } else { "" },
            if overlaps {
                "OVERLAPS"
            } else if least > 0.0 {
                "disjoint"
            } else {
                "between"
            },
            match said {
                Some(true) => "proved apart",
                _ => "not proved",
            }
        );
        println!(
            "CASE {case} L {:.0} least {least:.4} {ka}/{kb} opp {} | {what} | {pairs}",
            l / eps,
            ra != rb
        );
        *tally.entry(what).or_default() += 1;
        if overlaps && said == Some(true) && shown < 6 {
            shown += 1;
            println!(
                "FALSE case {case}: L {:.1} eps, least gap {least:.4} rad, {ka}/{kb} opposed {} pairs {pairs} coplanar {cop} planes {} {} {} {}",
                l / eps,
                ra != rb,
                a1.plane,
                a2.plane,
                b2.plane,
                b1.plane
            );
        }
    }
    println!("RUN {tally:#?}");
}

thread_local! { static VARS: std::cell::RefCell<std::collections::HashMap<String, String>> = Default::default(); }
fn getv(k: &str) -> Result<String, ()> {
    VARS.with(|v| v.borrow().get(k).cloned())
        .or_else(|| std::env::var(k).ok())
        .ok_or(())
}
fn setv(k: &str, v: &str) {
    VARS.with(|m| m.borrow_mut().insert(k.into(), v.into()));
}
#[test]
fn fuzz_plain() {
    setv("N", "1200");
    probe_run();
    panic!("show");
}
#[test]
fn fuzz_coplanar() {
    setv("N", "1200");
    setv("COPLANAR", "1");
    probe_run();
    panic!("show");
}
#[test]
fn fuzz_short() {
    setv("N", "1200");
    setv("L0", "20");
    setv("L1", "2000");
    probe_run();
    panic!("show");
}
#[test]
fn fuzz_mid() {
    setv("N", "1200");
    setv("L0", "100");
    setv("L1", "100000");
    setv("AMP1", "0.1");
    probe_run();
    panic!("show");
}

#[test]
fn fuzz_seam() {
    setv("N", "1200");
    setv("SEAM", "1");
    probe_run();
    panic!("show");
}

#[test]
fn fuzz_seam_coplanar() {
    setv("N", "1200");
    setv("SEAM", "1");
    setv("COPLANAR", "1");
    probe_run();
    panic!("show");
}

#[test]
fn fuzz_seam_short() {
    setv("N", "1200");
    setv("SEAM", "1");
    setv("L0", "20");
    setv("L1", "2000");
    probe_run();
    panic!("show");
}
