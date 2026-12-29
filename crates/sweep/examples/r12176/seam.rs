//! Claim 3: the seam class's envelope on nets weighted both ways, against
//! the gap taken in double-double.
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{Pcurve, PcurveCache};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Bounds, Decide, Interval, Point3, Tol};
use std::sync::Arc;

/// A double-double, by the textbook error-free transforms.
#[derive(Clone, Copy)]
struct D(f64, f64);
fn two(a: f64, b: f64) -> D {
    let s = a + b;
    let t = s - a;
    D(s, (a - (s - t)) + (b - t))
}
impl D {
    fn of(a: f64) -> D {
        D(a, 0.0)
    }
    fn add(self, o: D) -> D {
        let s = two(self.0, o.0);
        let t = two(self.1, o.1);
        let r = two(s.0, s.1 + t.0);
        two(r.0, r.1 + t.1)
    }
    fn neg(self) -> D {
        D(-self.0, -self.1)
    }
    fn sub(self, o: D) -> D {
        self.add(o.neg())
    }
    fn mul(self, o: D) -> D {
        let p = self.0 * o.0;
        let e = self.0.mul_add(o.0, -p);
        two(p, e + self.0 * o.1 + self.1 * o.0)
    }
    fn div(self, o: D) -> D {
        let q = self.0 / o.0;
        let r = self.sub(o.mul(D::of(q)));
        let q2 = r.0 / o.0;
        let r = r.sub(o.mul(D::of(q2)));
        two(q, q2).add(D::of(r.0 / o.0))
    }
}
fn boor(knots: &[f64], p: usize, net: &[[D; 4]], t: f64) -> [D; 4] {
    let n = net.len();
    let span = (p..n)
        .rev()
        .find(|&k| knots[k] <= t && knots[k] < knots[k + 1])
        .unwrap();
    let mut d: Vec<[D; 4]> = net[span - p..=span].to_vec();
    for r in 1..=p {
        for j in (r..=p).rev() {
            let i = j + span - p;
            let a = D::of(t)
                .sub(D::of(knots[i]))
                .div(D::of(knots[i + p + 1 - r]).sub(D::of(knots[i])));
            let b = D::of(1.0).sub(a);
            d[j] = std::array::from_fn(|k| b.mul(d[j - 1][k]).add(a.mul(d[j][k])));
        }
    }
    d[p]
}
fn hom(p: Point3<f64>, w: f64) -> [D; 4] {
    let w = D::of(w);
    [D::of(p.x).mul(w), D::of(p.y).mul(w), D::of(p.z).mul(w), w]
}
/// The most the surface's column at `u` and the curve part, in double-double.
fn gap(s: &NurbsSurface<f64>, c: &NurbsCurve3<f64>, u: f64) -> f64 {
    let (nu, nv) = s.control_counts();
    let (ku, kv) = (
        s.knots_u_f64_interim().clone(),
        s.knots_v_f64_interim().clone(),
    );
    let column: Vec<[D; 4]> = (0..nv)
        .map(|j| {
            let row: Vec<_> = (0..nu)
                .map(|i| hom(s.control()[i * nv + j], s.weights()[i * nv + j]))
                .collect();
            boor(ku.knots(), ku.degree(), &row, u)
        })
        .collect();
    let net: Vec<[D; 4]> = c
        .control()
        .iter()
        .zip(c.weights())
        .map(|(p, w)| hom(*p, *w))
        .collect();
    let (a, b) = kv.domain();
    (0..=400)
        .map(|k| a + (b - a) * k as f64 / 400.0)
        .map(|t| {
            let (p, q) = (
                boor(kv.knots(), kv.degree(), &column, t),
                boor(kv.knots(), kv.degree(), &net, t),
            );
            let d: Vec<f64> = (0..3)
                .map(|k| p[k].div(p[3]).sub(q[k].div(q[3])).0)
                .collect();
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        })
        .fold(0.0, f64::max)
}
fn certify<T: Decide>(
    s: &NurbsSurface<f64>,
    c: &NurbsCurve3<f64>,
    u: f64,
    up: bool,
) -> Result<PcurveCache<T>, geom_brep::PcurveCertifyError> {
    let f = T::from_f64;
    let _ = up;
    PcurveCache::certify(
        Pcurve::IsoLine {
            line: geom_brep::ChartLine::column(f(u)),
            at0: f(0.0),
            rate: f(1.0),
        },
        f(0.0),
        f(1.0),
        &Curve3::Nurbs(Arc::new(c.fixture_at(f))),
        &Surface::Nurbs(Arc::new(s.fixture_at(f))),
        Band::linear(Tol::witness()).unwrap(),
    )
}
pub fn run(args: &[String]) {
    let n: usize = args[0].parse().unwrap();
    let mut x: u64 = 0x9E3779B97F4A7C15
        ^ args[1]
            .parse::<u64>()
            .unwrap()
            .wrapping_mul(0x2545F4914F6CDD1D);
    let mut r = move |a: f64, b: f64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64)
    };
    let eps = Tol::witness().eps();
    let (mut ok, mut refused, mut under, mut worst) =
        ([0u32; 2], [0u32; 2], [0u32; 2], [0.0f64; 2]);
    for case in 0..n {
        let clamp = |p: usize, inner: Vec<f64>| {
            let mut k = vec![0.0; p + 1];
            k.extend(inner);
            k.extend(vec![1.0; p + 1]);
            KnotVector::clamped(k, p).unwrap()
        };
        let (pu, pv) = (2 + (r(0.0, 2.0) as usize), 2 + (r(0.0, 2.0) as usize));
        let (ku, kv) = (
            clamp(pu, vec![r(0.2, 0.4), r(0.6, 0.8)]),
            clamp(pv, vec![r(0.3, 0.7)]),
        );
        let (nu, nv) = (pu + 3, pv + 2);
        let spread = r(0.0, 6.0);
        let size = 10f64.powf(r(-1.0, 3.0));
        let (mut pts, mut ws) = (vec![], vec![]);
        for i in 0..nu {
            for j in 0..nv {
                pts.push(Point3::new(
                    size * i as f64 + r(0.0, 0.4),
                    size * j as f64 + r(-0.4, 0.4),
                    size * r(0.0, 0.3),
                ));
                ws.push(10f64.powf(r(-spread / 2.0, spread / 2.0)));
            }
        }
        let s = NurbsSurface::new(ku.clone(), kv.clone(), pts, ws).unwrap();
        let u = r(0.05, 0.95);
        // The column, by a plain f64 collapse of my own, then moved.
        let (kk, p) = (ku.knots().to_vec(), pu);
        let span = (p..nu)
            .rev()
            .find(|&k| kk[k] <= u && kk[k] < kk[k + 1])
            .unwrap();
        let col: Vec<[f64; 4]> = (0..nv)
            .map(|j| {
                let mut d: Vec<[f64; 4]> = (span - p..=span)
                    .map(|i| {
                        let (q, w) = (s.control()[i * nv + j], s.weights()[i * nv + j]);
                        [q.x * w, q.y * w, q.z * w, w]
                    })
                    .collect();
                for r in 1..=p {
                    for j in (r..=p).rev() {
                        let i = j + span - p;
                        let a = (u - kk[i]) / (kk[i + p + 1 - r] - kk[i]);
                        d[j] = std::array::from_fn(|k| (1.0 - a) * d[j - 1][k] + a * d[j][k]);
                    }
                }
                d[p]
            })
            .collect();
        let kind = case % 4;
        let scale = 10f64.powf(r(-3.0, 3.0));
        let step = eps * r(0.1, 0.9);
        let c = NurbsCurve3::new(
            kv.clone(),
            col.iter()
                .map(|c| {
                    let q = Point3::new(c[0] / c[3], c[1] / c[3], c[2] / c[3]);
                    if kind == 1 {
                        Point3::new(q.x, q.y, q.z + step)
                    } else {
                        q
                    }
                })
                .collect(),
            col.iter()
                .map(|c| {
                    c[3] * scale
                        * match kind {
                            2 => 1.0 + r(-1.0, 1.0) * eps / size / 20.0,
                            3 => 1.0 + r(-1.0, 1.0) * 10.0 * eps / size,
                            _ => 1.0,
                        }
                })
                .collect(),
        )
        .unwrap();
        let g = gap(&s, &c, u);
        if kind == 0 && refused[0] < 12 {
            if let Err(e) = certify::<f64>(&s, &c, u, true) {
                println!(
                    "case {case}: gap {g:e}: {}",
                    format!("{e:?}").chars().take(260).collect::<String>()
                );
            }
        }
        let mut take = |k: usize, hi: Option<f64>| match hi {
            Some(hi) => {
                ok[k] += 1;
                if g > hi {
                    under[k] += 1;
                    if g - hi > worst[k] {
                        worst[k] = g - hi;
                        println!(
                            "lane {k} case {case} kind {kind} size {size:e} spread {spread}: gap {g:e} past the envelope {hi:e}"
                        );
                    }
                }
                if g > eps {
                    println!("lane {k}: CERTIFIED past eps: {g:e}");
                }
            }
            None => {
                refused[k] += 1;
                if g < 0.5 * eps && kind == 0 {
                    println!("lane {k} case {case}: refused the column itself, gap {g:e}");
                }
            }
        };
        take(
            0,
            certify::<f64>(&s, &c, u, true)
                .ok()
                .map(|c| c.certificate().envelope),
        );
        take(
            1,
            certify::<Interval>(&s, &c, u, true)
                .ok()
                .map(|c| c.certificate().envelope.hi()),
        );
    }
    println!(
        "eps {eps:e}: f64, interval: certified {ok:?} refused {refused:?} gap past the envelope {under:?}, by at most {worst:?}"
    );
}
