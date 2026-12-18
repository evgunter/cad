//! Review probe (PR 9012): spline point incidence over a reviewer's own
//! battery, printed one case per line for an outside oracle.
#![allow(clippy::all, clippy::pedantic, clippy::restriction)]

use std::io::Write;
use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_brep::read_point_incidence;
use geom_core::{Band, Point3};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize % n
    }
}

fn knots(rng: &mut Lcg, p: usize, start: f64, width: f64) -> Vec<f64> {
    let interior = rng.below(3);
    let mut k: Vec<f64> = core::iter::repeat_n(start, p + 1).collect();
    for i in 0..interior {
        // dyadic fractions of the width, so the knot is the same number wherever it is read
        let f = (i as f64 + 1.0) / (interior as f64 + 1.0);
        let f = (f * 8.0).round() / 8.0;
        let v = start + width * f;
        if v > start && v < start + width && k.last().is_none_or(|l| *l < v) {
            k.push(v);
        }
    }
    k.extend(core::iter::repeat_n(start + width, p + 1));
    k
}

#[test]
fn review_incidence_probe() {
    let out = std::env::var("REVIEW_PROBE_OUT").expect("REVIEW_PROBE_OUT");
    let mut f = std::fs::File::create(out).unwrap();
    let mut rng = Lcg(0x9012_5eed_0001);
    let mut id = 0usize;
    for patch in 0..120 {
        let (pu, pv) = (2 + rng.below(4), 2 + rng.below(4));
        let size = [1.0, 30.0, 300.0, 1000.0][patch % 4];
        let start = [0.0, 1000.0, 0.0][patch % 3];
        let width = [1.0, 2.0][patch % 2];
        let (ku, kv) = (
            knots(&mut rng, pu, start, width),
            knots(&mut rng, pv, start, width),
        );
        let (nu, nv) = (ku.len() - pu - 1, kv.len() - pv - 1);
        // where the patch stands: every coordinate within the box of 1e3
        let reach = 1000.0 - size;
        let centre = if reach <= 0.0 {
            [0.0, 0.0, 0.0]
        } else {
            [
                rng.range(-reach, reach),
                rng.range(-reach, reach),
                rng.range(-reach, reach),
            ]
        };
        let rational = patch % 5 != 0;
        let decades = [0.0, 1.0, 3.0, 4.5][(patch / 4) % 4];
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for i in 0..nu {
            for j in 0..nv {
                let x = (i as f64 / (nu - 1) as f64 - 0.5) * size;
                let y = (j as f64 / (nv - 1) as f64 - 0.5) * size;
                let z = rng.range(-0.15, 0.15) * size;
                let clamp = |v: f64| v.clamp(-1000.0, 1000.0);
                control.push(Point3::new(
                    clamp(centre[0] + x),
                    clamp(centre[1] + y),
                    clamp(centre[2] + z),
                ));
                weights.push(if rational {
                    10f64.powf(rng.range(-decades / 2.0, decades / 2.0))
                } else {
                    1.0
                });
            }
        }
        let chart = NurbsSurface::new(
            KnotVector::clamped(ku.clone(), pu).unwrap(),
            KnotVector::clamped(kv.clone(), pv).unwrap(),
            control.clone(),
            weights.clone(),
        )
        .unwrap();
        let surface = Surface::Nurbs(Arc::new(chart.clone()));
        let hex = |v: &[f64]| {
            v.iter()
                .map(|x| format!("{:016x}", x.to_bits()))
                .collect::<Vec<_>>()
                .join(",")
        };
        writeln!(
            f,
            "PATCH {patch} {pu} {pv} {nu} {nv} ku={} kv={} w={} c={}",
            hex(&ku),
            hex(&kv),
            hex(&weights),
            hex(&control
                .iter()
                .flat_map(|p| [p.x, p.y, p.z])
                .collect::<Vec<_>>()),
        )
        .unwrap();
        for _ in 0..3 {
            let u = start + width * rng.range(0.03, 0.97);
            let v = start + width * rng.range(0.03, 0.97);
            let jet = chart.ders(u, v);
            let n = jet.du.cross(jet.dv);
            let len = n.norm();
            let n = [n.x / len, n.y / len, n.z / len];
            let p = jet.point;
            for eps in [2.5e-13, 1e-12, 1e-11, 1e-10, 1e-9] {
                let band = Band::new(eps, 10.0 * eps).unwrap();
                for m in [
                    0.0, 0.5, 0.9, 0.95, 0.99, 1.01, 1.05, 1.1, 2.0, 5.0, 9.0, 9.9, 10.1, 11.0,
                    12.0, 20.0,
                ] {
                    for sign in [1.0, -1.0] {
                        if m == 0.0 && sign < 0.0 {
                            continue;
                        }
                        let d = sign * m * eps;
                        let q = Point3::new(p.x + d * n[0], p.y + d * n[1], p.z + d * n[2]);
                        let read = read_point_incidence(q, &surface, band);
                        let text = format!("{read:?}");
                        let kind = if read.is_ok() {
                            "On"
                        } else if text.contains("Undecided") || text.contains("Indeterminate") {
                            "Undecided"
                        } else {
                            "Off"
                        };
                        let short: String = text.chars().take(260).collect();
                        writeln!(
                            f,
                            "CASE {id} {patch} u={:016x} v={:016x} eps={eps:e} m={} q={} {kind} | {}",
                            u.to_bits(),
                            v.to_bits(),
                            sign * m,
                            hex(&[q.x, q.y, q.z]),
                            short.replace('\n', " ")
                        )
                        .unwrap();
                        id += 1;
                    }
                }
            }
        }
    }
    eprintln!("review probe: {id} readings");
}
