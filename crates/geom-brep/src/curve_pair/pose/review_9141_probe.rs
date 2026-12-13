//! Review 9141 probe (scratch, not committed): `level_on`'s |x0| reading
//! against a double-double truth of the stored numbers.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::disallowed_methods)]
use geom::{Circle, Conic, Curve3, Ellipse, Frame};
use geom_core::{Bounds, Interval, Point3, Size, Vec3};

#[derive(Clone, Copy)]
struct Dd(f64, f64);
fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let bb = s - a;
    Dd(s, (a - (s - bb)) + (b - bb))
}
fn two_prod(a: f64, b: f64) -> Dd {
    let p = a * b;
    Dd(p, a.mul_add(b, -p))
}
impl Dd {
    fn add(self, o: Dd) -> Dd {
        let s = two_sum(self.0, o.0);
        let t = two_sum(self.1, o.1);
        let c = two_sum(s.0, s.1 + t.0);
        two_sum(c.0, c.1 + t.1)
    }
    fn neg(self) -> Dd {
        Dd(-self.0, -self.1)
    }
    fn mul_f(self, b: f64) -> Dd {
        let p = two_prod(self.0, b);
        two_sum(p.0, p.1 + self.1 * b)
    }
    fn v(self) -> f64 {
        self.0 + self.1
    }
}
fn dd(x: f64) -> Dd {
    Dd(x, 0.0)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn sym(&mut self) -> f64 {
        2.0 * self.unit() - 1.0
    }
    fn pick<const N: usize>(&mut self, xs: [f64; N]) -> f64 {
        xs[(self.next() % N as u64) as usize]
    }
}

fn frame(rng: &mut Rng, mode: u64, base: Option<&Frame<f64>>) -> (Vec3<f64>, Vec3<f64>) {
    // (axis, u)
    let axis = match (mode, base) {
        (0, Some(b)) => b.axis(),                         // coplanar
        (1, Some(b)) => b.u_ref(),                        // a's axis along b's u: rho_u = 0
        (2, Some(b)) => (b.axis() + b.u_ref() * (1e-9 * rng.sym())).normalize(),
        _ => Vec3::new(rng.sym(), rng.sym(), rng.sym()).normalize(),
    };
    let h = Vec3::new(rng.sym(), rng.sym(), rng.sym());
    let u = axis.cross(h).normalize();
    (axis, u)
}

/// centre (dd per component) of a stored ellipse: origin, or origin - A*u for arc-held.
fn centre(origin: Point3<f64>, u: Vec3<f64>, big: f64, arc: bool) -> [Dd; 3] {
    let o = [origin.x, origin.y, origin.z];
    let uu = [u.x, u.y, u.z];
    core::array::from_fn(|i| {
        if arc {
            dd(o[i]).add(two_prod(big, uu[i]).neg())
        } else {
            dd(o[i])
        }
    })
}
fn dot_dd(a: [Dd; 3], w: Vec3<f64>) -> Dd {
    a[0].mul_f(w.x).add(a[1].mul_f(w.y)).add(a[2].mul_f(w.z))
}

#[test]
fn review_9141_x0_reading_against_dd_truth() {
    let mut rng = Rng(0x9141_9141_dead_beef);
    let n: usize = std::env::var("R9141_N").ok().and_then(|s| s.parse().ok()).unwrap_or(200_000);
    let (mut worst_read, mut worst_x0, mut min_ratio, mut max_ratio) = (0.0_f64, f64::INFINITY, f64::INFINITY, 0.0_f64);
    let (mut bad_x0, mut bad_fourth, mut bad_iv) = (0usize, 0usize, 0usize);
    let mut worst_desc = String::new();
    let mut ratios: Vec<f64> = Vec::new();
    for it in 0..n {
        let boxr = rng.pick([0.0, 1.0, 1e3, 1e3, 1e6]);
        let cb = Point3::new(boxr * rng.sym(), boxr * rng.sym(), boxr * rng.sym());
        let big_b = rng.pick([1e-2, 1.0, 30.0, 400.0, 1e4, 1e6, 1e9]);
        let asp = rng.pick([1.0, 1.0, 3.0, 1e2, 1e4, 1e6]);
        let (bsu, bsv) = if rng.next() % 4 == 0 { (big_b / asp, big_b) } else { (big_b, big_b / asp) };
        let (axb, ub) = frame(&mut rng, 9, None);
        let b_arc = rng.next() % 2 == 0;
        let fb = Frame::new(cb, axb, ub);
        let eb = if b_arc {
            Ellipse::anchored_on(fb, Size::fixture(bsu), Size::fixture(bsv))
        } else {
            Ellipse::new(fb, Size::fixture(bsu), Size::fixture(bsv))
        };
        // a: near b's arc or anywhere
        let ra = rng.pick([1e-6, 1e-3, 0.3, 1.0, 30.0, 660.0, 1e5]);
        let asp_a = rng.pick([1.0, 1.0, 2.0, 1e3]);
        let near = rng.next() % 2 == 0;
        let ca = if near {
            eb.point_at(rng.sym() * 3.2) + Vec3::new(rng.sym(), rng.sym(), rng.sym()) * (ra * rng.pick([0.0, 1e-9, 1.0, 2.0]))
        } else {
            let d = rng.pick([0.0, 1e-12, 1.0, 1e3]);
            Point3::new(cb.x + d * rng.sym(), cb.y + d * rng.sym(), cb.z + d * rng.sym())
        };
        let mode = rng.next() % 5;
        let (axa, ua) = frame(&mut rng, mode, Some(&fb));
        let fa = Frame::new(ca, axa, ua);
        let a_kind = rng.next() % 3;
        let a = match a_kind {
            0 => Curve3::Circle(Circle::new(fa, Size::fixture(ra))),
            1 => Curve3::Ellipse(Ellipse::new(fa, Size::fixture(ra), Size::fixture(ra / asp_a))),
            _ => Curve3::Ellipse(Ellipse::anchored_on(fa, Size::fixture(ra), Size::fixture(ra / asp_a))),
        };
        let b = Curve3::Ellipse(eb);
        let (ka, kb) = (a.conic().unwrap(), b.conic().unwrap());
        // dd truth
        let (sau, sav) = ka.semi_axes();
        let cen_a = centre(ca, ka.u_ref(), sau, a_kind == 2);
        let cen_b = centre(cb, kb.u_ref(), bsu, b_arc);
        let w: [Dd; 3] = core::array::from_fn(|i| cen_a[i].add(cen_b[i].neg()));
        let (ubv, vbv) = (kb.u_ref(), kb.v_ref());
        let (uav, vav) = (ka.u_ref(), ka.v_ref());
        let vec_dd = |v: Vec3<f64>, s: f64| -> [Dd; 3] { [two_prod(v.x, s), two_prod(v.y, s), two_prod(v.z, s)] };
        let (a1, a2) = (vec_dd(uav, sau), vec_dd(vav, sav));
        let mut x0_bounds = [0.0; 2];
        let mut truths = [(0.0, 0.0, 0.0); 2];
        // white-box replica of level_on's read
        let (big_a, big_bb) = kb.semi_axes();
        let squares = (big_a.powi(2), big_bb.powi(2));
        let read = |theta: f64| {
            let [px, py, pz] = ka.running_point(theta);
            let p = Point3::new(px.value, py.value, pz.value);
            let (_, (gx, gy)) = kb.level_at(p);
            let (x, y) = (gx.abs() * squares.0 / 2.0, gy.abs() * squares.1 / 2.0);
            let offset = x + y + big_a + big_bb + kb.height_of(p).abs();
            let terms = 2.0 * offset + ka.speed_hi();
            let charge = px.error + py.error + pz.error + geom_core::rounding_charge(terms);
            (x, y, charge)
        };
        let pi = core::f64::consts::PI;
        let rs = [0.0, pi / 2.0, pi, pi + pi / 2.0].map(read);
        for (k, axis) in [ubv, vbv].into_iter().enumerate() {
            let x0 = dot_dd(w, axis);
            let (rc, rsn) = (dot_dd(a1, axis), dot_dd(a2, axis));
            let tx = [x0.add(rc), x0.add(rsn), x0.add(rc.neg()), x0.add(rsn.neg())].map(|d| d.v().abs());
            for q in 0..4 {
                let got = if k == 0 { rs[q].0 } else { rs[q].1 };
                let r = (got - tx[q]).abs() / rs[q].2;
                if r > worst_read {
                    worst_read = r;
                    worst_desc = format!("it {it} axis {k} q {q}: got {got:e} truth {:e} charge {:e} b_arc {b_arc} a_kind {a_kind} L {big_b:e} asp {asp:e} ra {ra:e} box {boxr:e}", tx[q], rs[q].2);
                }
            }
            let charge = rs[0].2.max(rs[1].2).max(rs[2].2).max(rs[3].2);
            let g = |q: usize| if k == 0 { rs[q].0 } else { rs[q].1 };
            let bound = g(0).max(g(2)).min(g(1).max(g(3))) + charge;
            let t = x0.v().abs();
            if bound < t {
                bad_x0 += 1;
            }
            if t > 0.0 {
                worst_x0 = worst_x0.min(bound / t);
            }
            x0_bounds[k] = bound;
            truths[k] = (x0.v(), rc.v(), rsn.v());
        }
        // fourth: truth sup over angles
        let sq = [bsu * bsu, bsv * bsv];
        let truth = (0..1440)
            .map(|i| {
                let t = f64::from(i) * core::f64::consts::TAU / 1440.0;
                let (s, c) = t.sin_cos();
                (0..2)
                    .map(|k| {
                        let (x0, rc, rsn) = truths[k];
                        let (x1, dx1) = (rc * c + rsn * s, rsn * c - rc * s);
                        (2.0 * x0 * x1 + 8.0 * (x1 * x1 - dx1 * dx1)) / sq[k]
                    })
                    .sum::<f64>()
                    .abs()
            })
            .fold(0.0_f64, f64::max);
        let fourth = super::level_on(&ka, &kb).fourth();
        if !(fourth >= truth * (1.0 - 1e-11)) {
            bad_fourth += 1;
            if bad_fourth < 40 {
                eprintln!("FOURTH BELOW: it {it} bound {fourth:e} truth {truth:e} ratio {:.6} | x0,rc,rs u: {:?} v: {:?} | x0bounds {:?} | sq {:?} ra {ra:e} a_kind {a_kind} b_arc {b_arc} mode {mode} box {boxr:e}", fourth/truth, truths[0], truths[1], x0_bounds, sq);
            }
        }
        if truth > 0.0 && fourth.is_finite() {
            let r = fourth / truth;
            min_ratio = min_ratio.min(r);
            max_ratio = max_ratio.max(r);
            ratios.push(r);
        }
        // Interval lane
        if it % 8 == 0 {
            let ia: Curve3<Interval> = a.map_scalar(geom_core::lift::Embed);
            let ib: Curve3<Interval> = b.map_scalar(geom_core::lift::Embed);
            let f = super::level_on(&ia.conic().unwrap(), &ib.conic().unwrap()).fourth();
            if !(f.lo() >= truth * (1.0 - 1e-11)) {
                bad_iv += 1;
                if bad_iv < 5 {
                    eprintln!("INTERVAL BELOW: it {it} [{:e},{:e}] truth {truth:e} f64 {fourth:e}", f.lo(), f.hi());
                }
            }
        }
    }
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let q = |p: f64| ratios[((ratios.len() - 1) as f64 * p) as usize];
    eprintln!("n {n}: worst |read - truth|/charge {worst_read:.4} ({worst_desc})");
    eprintln!("least x0 bound/|x0| {worst_x0:.6}; x0 below truth {bad_x0}; fourth below truth {bad_fourth}; interval lo below truth {bad_iv}");
    eprintln!("fourth/truth: min {min_ratio:.4} median {:.3} p99 {:.3} max {max_ratio:.3e}", q(0.5), q(0.99));
    assert_eq!((bad_x0, bad_fourth, bad_iv), (0, 0, 0));
    assert!(worst_read <= 1.0);
}

impl Dd {
    fn mul(self, o: Dd) -> Dd {
        let p = two_prod(self.0, o.0);
        two_sum(p.0, p.1 + (self.0 * o.1 + self.1 * o.0))
    }
}

/// F's rounding read as a length, |F^ - F| / |grad F|, against a dd truth
/// of the stored numbers, p's f64 coordinates taken as the input.
#[test]
fn review_9141_level_rounding_as_a_length() {
    let u = f64::EPSILON * 0.5;
    let mut rng = Rng(0x9141_0002_1234_5678);
    let n = Vec3::new(0.0, 0.0, 1.0);
    let toward = Vec3::new(0.6, 0.8, 0.0);
    let emin = geom_core::tolerance::EPS_MIN;
    eprintln!("EPS_MIN {emin:e}");
    let mut rows: Vec<(String, f64, bool, f64)> = vec![
        ("far vertex-in-box".into(), emin / 6e-16, false, emin),
        ("far vertex-in-box".into(), emin / 6e-16, true, emin),
        ("far vertex-in-box".into(), 1e-12 / 6e-16, false, 1e-12),
        ("far vertex-in-box".into(), 1e-9 / 6e-16, false, 1e-9),
        ("far vertex-in-box".into(), 1e-9 / 6e-16, true, 1e-9),
    ];
    for big in [1.0, 30.0, 400.0] {
        for arc in [false, true] {
            rows.push(("in-box centre".into(), big, arc, emin));
        }
    }
    for (what, big, arc, eps) in rows {
        for third in [3.0, 1.0, 1e2, 1e6] {
            let far = what.starts_with("far");
            if far && third != 3.0 {
                continue;
            }
            let small = big / third;
            let vertex = if far {
                Point3::new(123.4, -56.7, 0.0)
            } else {
                Point3::new(700.0, -650.0, 0.0) + toward * big
            };
            let (sa, sb) = (Size::fixture(big), Size::fixture(small));
            let b = if arc {
                Ellipse::anchored(vertex, n, toward, sa, sb)
            } else {
                Ellipse::new(Frame::new(vertex - toward * big, n, toward), sa, sb)
            };
            let origin = if arc { vertex } else { vertex - toward * big };
            let (ub, vb) = (Conic::<f64>::u_ref(&b), Conic::<f64>::v_ref(&b));
            let (mut worst, mut worst_f, mut mean) = (0.0_f64, 0.0_f64, 0.0_f64);
            let m = 40_000;
            for _ in 0..m {
                let theta = if far { rng.sym() * 100.0 / small } else { rng.sym() * 3.2 };
                let off = rng.pick([0.0, 1e-12, 1e-9, 1e-6, 1e-3]);
                let p = b.point_at(theta) + Vec3::new(rng.sym(), rng.sym(), rng.sym()) * off;
                let (f, (gx, gy)) = Conic::<f64>::level_at(&b, p);
                let w = [two_sum(p.x, -origin.x), two_sum(p.y, -origin.y), two_sum(p.z, -origin.z)];
                let (x, y) = (dot_dd(w, ub), dot_dd(w, vb));
                let (a2, b2) = (two_prod(big, big), two_prod(small, small));
                let num = if arc {
                    // X = A + x
                    x.mul_f(2.0 * big).add(x.mul(x)).mul(b2).add(y.mul(y).mul(a2))
                } else {
                    x.mul(x).mul(b2).add(y.mul(y).mul(a2)).add(a2.mul(b2).neg())
                };
                let truth = num.v() / (a2.v() * b2.v());
                let grad = (gx * gx + gy * gy).sqrt();
                let len = (f - truth).abs() / grad;
                worst = worst.max(len);
                worst_f = worst_f.max((f - truth).abs());
                mean += len / m as f64;
            }
            eprintln!(
                "{what}: L {big:.4e} L/s {third:e} arc-held {arc}: worst dF/|grad| {worst:.3e} m = {:.2} u*L = {:.3} eps({eps:e}); mean {:.2} u*L; worst |dF| {:.2} u",
                worst / (u * big),
                worst / eps,
                mean / (u * big),
                worst_f / u
            );
        }
    }
}

/// thin_far_rows' thin grid, broken down by category (answered / right).
#[test]
fn review_9141_thin_grid_breakdown() {
    use super::super::{Span, meet};
    use geom_core::Band;
    use std::collections::BTreeMap;
    const K: f64 = 10.0;
    let n = Vec3::new(0.0, 0.0, 1.0);
    let mut tab: BTreeMap<String, (u32, u32, u32)> = BTreeMap::new();
    for eps in [geom_core::tolerance::EPS_MIN, 1e-12] {
        let band = Band::new(eps, K * eps).unwrap();
        for centre in [Point3::new(0.0, 0.0, 0.0), Point3::new(999.0, 999.0, 0.0)] {
            for big in [1.0, 400.0] {
                for aspect in [1e2, 1e6] {
                    for arc_held in [false, true] {
                        let (uu, vv) = (Vec3::new(0.6, 0.8, 0.0), Vec3::new(-0.8, 0.6, 0.0));
                        let (sa, sb) = (Size::fixture(big), Size::fixture(big / aspect));
                        let b = if arc_held {
                            Ellipse::anchored(centre + uu * big, n, uu, sa, sb)
                        } else {
                            Ellipse::new(Frame::new(centre, n, uu), sa, sb)
                        };
                        let carrier = Curve3::Ellipse(b);
                        for (theta, out) in [(core::f64::consts::FRAC_PI_2, vv), (0.0, uu)] {
                            let vertex = b.point_at(theta);
                            let radius = 0.3 * big;
                            for tilt in [0.0, 0.3] {
                                let axis = n * f64::cos(tilt) + n.cross(out) * f64::sin(tilt);
                                for g in [3.0, 1e3, -3.0, -1e3] {
                                    let c = vertex + out * (radius + g * K * eps);
                                    let a = Curve3::Circle(Circle::new(Frame::new(c, axis, out * -1.0), Size::fixture(radius)));
                                    let (sa, sb) = ((-0.5, 0.5), (theta - 0.5, theta + 0.5));
                                    let (a, b) = (Span::new(&a, sa), Span::new(&carrier, sb));
                                    for got in [meet(&a, &b, band), meet(&b, &a, band)] {
                                        let keys = [
                                            format!("tilt {tilt} gap {g}"),
                                            format!("vertex {} aspect {aspect:e} tilt {tilt}", if theta == 0.0 { "major" } else { "minor" }),
                                            format!("arc_held {arc_held} tilt {tilt}"),
                                            format!("eps {eps:e}"),
                                            format!("L {big} centre {}", centre.x),
                                        ];
                                        for k in keys {
                                            let e = tab.entry(k).or_default();
                                            e.0 += 1;
                                            if let Ok(m) = &got {
                                                e.1 += 1;
                                                let pts = m.points.len();
                                                let right = m.shared.is_none()
                                                    && if tilt == 0.0 && g < 0.0 { pts == 1 || pts == 2 } else { pts == 0 };
                                                e.2 += u32::from(right);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for (k, (all, ans, right)) in tab {
        eprintln!("{k}: reads {all} answered {ans} right {right}");
    }
}
