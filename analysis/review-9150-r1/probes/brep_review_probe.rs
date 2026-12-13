//! Review 9150 r1 probe (same file mounted on the head and on the base):
//! the conic × quadric doors' answers and noise readings, dumped for a
//! head-vs-base diff and for an mp oracle (probes/oracle_brep.py).
use core::f64::consts::TAU;
use std::fmt::Write as _;

use super::*;
use crate::curve_face::conic_oracle::{exact, graze};
use geom_core::{Point3, Vec3};

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (a.ln() + (b.ln() - a.ln()) * self.unit()).exp()
    }
}

fn wall(r: f64) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}
fn sphere_at(o: Point3<f64>, r: f64) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(o, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}
fn wall_at(o: Point3<f64>, r: f64) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(o, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}
fn cone(alpha: f64) -> geom::Surface<f64> {
    geom::Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        half_angle: geom::HalfAngle::fixture(alpha),
    }
}

/// (surface, a point on it, the outward normal there, two tangents).
fn site(kind: usize, r: f64) -> (geom::Surface<f64>, Point3<f64>, Vec3<f64>, Vec3<f64>, Vec3<f64>) {
    let (y, z) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    match kind {
        0 => (wall(r), Point3::new(r, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), y, z),
        1 => (sphere_at(Point3::origin(), r), Point3::new(r, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), y, z),
        _ => {
            let alpha = 0.5_f64;
            let h = r / alpha.tan();
            (
                cone(alpha),
                Point3::new(r, 0.0, h),
                Vec3::new(alpha.cos(), 0.0, -alpha.sin()),
                y,
                Vec3::new(alpha.sin(), 0.0, alpha.cos()),
            )
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Family {
    Circle,
    AtCentre(f64),
    OnArc(f64),
}

fn carrier(family: Family, on: Point3<f64>, normal: Vec3<f64>, tangent: Vec3<f64>, (rho, depth, b): (f64, f64, f64)) -> geom::Curve3<f64> {
    let toward = (normal * b.cos() + normal.cross(tangent) * b.sin()).normalize();
    let (at, axis) = (on + normal * depth, toward.cross(tangent).normalize());
    match family {
        Family::Circle => graze(on, normal, tangent, (rho, depth, b)),
        Family::AtCentre(k) => geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(at - toward * rho, axis, toward),
            geom_core::Size::fixture(rho),
            geom_core::Size::fixture(rho * k),
        )),
        Family::OnArc(k) => geom::Curve3::Ellipse(geom::Ellipse::anchored(
            at,
            axis,
            toward,
            geom_core::Size::fixture(rho),
            geom_core::Size::fixture(rho * k),
        )),
    }
}

fn verdict(got: &Result<Result<CircleRoots<f64>, Unsettled>, ConicQuadricRefusal>) -> String {
    match got {
        Ok(Ok(CircleRoots::Miss)) => "Miss".into(),
        Ok(Ok(CircleRoots::On(_))) => "On".into(),
        Ok(Ok(CircleRoots::Certified(found))) => {
            let mut s = format!("Certified {}", found.count());
            for t in found.roots() {
                let _ = write!(s, " {t:?}");
            }
            s
        }
        Ok(Err(why)) => format!("Unsettled {}", format!("{why:?}").replace(' ', "")),
        Err(why) => format!("Refused {}", format!("{why:?}").split(['(', ' ', '{']).next().unwrap()),
    }
}

const FAMILIES: [Family; 6] = [
    Family::Circle,
    Family::AtCentre(1.0),
    Family::AtCentre(0.8),
    Family::OnArc(1.0),
    Family::OnArc(0.8),
    Family::OnArc(1.25),
];

#[test]
fn review_doors() {
    let dir = std::env::var("REVIEW_OUT").unwrap();
    let mut out = String::new();
    // (A) the noise readings on the rows' poses.
    for rho in [1.0, 10.0, 100.0, 300.0, 700.0, 1000.0, 1500.0, 2000.0, 1e4, 1e5, 1e6] {
        for (fi, family) in FAMILIES.iter().enumerate() {
            let (s, on, n, y, z) = site(0, 1.0);
            let (g, b): (f64, f64) = (1.1, 0.7);
            let c = carrier(*family, on, n, y * g.cos() + z * g.sin(), (rho, -1e-6, b));
            let conic = c.conic().unwrap();
            let ladder = quadric_ladder(&conic, &s, (-1.0, 1.0)).unwrap().frame.noise_reading();
            let span = crate::curve_pair::Span::new(&c, (-1.0, 1.0));
            let pose = crate::curve_face::pose::conic_quadric_noise(&span, &s);
            let _ = writeln!(out, "NOISE wall rho={rho:e} fam={fi} ladder={ladder:e} pose={pose:?}");
            let (s, on, n, y, z) = site(1, 1.0);
            let c = carrier(*family, on, n, y * g.cos() + z * g.sin(), (rho, -1e-6, b));
            let span = crate::curve_pair::Span::new(&c, (-1.0, 1.0));
            let pose = crate::curve_face::pose::conic_quadric_noise(&span, &s);
            let _ = writeln!(out, "NOISE sphere rho={rho:e} fam={fi} pose={pose:?}");
        }
    }
    // (B) the doors on a fixed sweep.
    for set in 0..2 {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 + set);
        let n = 260;
        for i in 0..n {
            let r = if i % 2 == 0 { 1.0 } else { rng.log(0.01, 100.0) };
            let rho = if set == 0 { rng.log(1.0, 1e3) } else { rng.log(0.01, 2000.0) };
            let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let depth = side * if set == 0 { rng.log(1e-12, 1e-5) } else { rng.log(1e-12, 1e-1) };
            let (g, b) = (rng.range(0.0, TAU), if i % 5 == 0 { 0.0 } else { rng.range(0.0, TAU) });
            let g = if i % 7 == 0 { 0.0 } else { g };
            for kind in 0..3 {
                let (s, on, nrm, y, z) = site(kind, r);
                for (fi, family) in FAMILIES.iter().enumerate() {
                    let c = carrier(*family, on, nrm, y * g.cos() + z * g.sin(), (rho, depth, b));
                    let truth = exact::truth(&c, &s);
                    let _ = writeln!(
                        out,
                        "POSE {set}.{i}.{kind}.{fi} r={r:e} rho={rho:e} depth={depth:e} g={g} b={b} truth={:?} rdepth={:e}",
                        truth.roots, truth.residual_depth
                    );
                    for eps in [1e-6, 1e-9, 1e-12] {
                        let band = Band::new(eps, 10.0 * eps).unwrap();
                        let got = conic_quadric_roots(&c, -1.0, 1.0, &s, band);
                        let _ = writeln!(out, "DOOR {set}.{i}.{kind}.{fi} eps={eps:e} {}", verdict(&got));
                    }
                }
            }
        }
    }
    // (C) the zero lane on axis-aligned conics: stored numbers exact.
    let s0 = Point3::new(0.5, -0.25, 0.125);
    let (xh, zh) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    for a in [1.0, 30.0, 1e3, 1e6, 1e7, 1e8, 1e9] {
        for (hi, held) in ["arc", "centre", "circle"].iter().enumerate() {
            let size = geom_core::Size::fixture(a);
            let c = match hi {
                0 => geom::Curve3::Ellipse(geom::Ellipse::anchored(s0, zh, xh, size, size)),
                1 => geom::Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(s0 - xh * a, zh, xh), size, size)),
                _ => geom::Curve3::circle(s0 - xh * a, zh, size, xh),
            };
            let p0 = c.eval(0.0);
            for (di, (delta, r)) in [(0.3, 1.0), (1e-3, 1.0), (0.05, 0.25), (1e-6, 1.0), (0.7, 2.0)].into_iter().enumerate() {
                let o = s0 + Vec3::new(-(r - delta), 0.2 * r, 0.1 * r);
                let w = (4.0 * r / a).min(1.0);
                for (si, s) in [sphere_at(o, r), wall_at(o, r)].iter().enumerate() {
                    for eps in [1e-6, 1e-9, 1e-12] {
                        let band = Band::new(eps, 10.0 * eps).unwrap();
                        let got = conic_quadric_roots(&c, -w, w, s, band);
                        let _ = writeln!(
                            out,
                            "ZERO a={a:e} held={held} d={di} surf={si} eps={eps:e} S={:?},{:?},{:?} p0={:?},{:?},{:?} o={:?},{:?},{:?} r={r:?} w={w:?} {}",
                            s0.x, s0.y, s0.z, p0.x, p0.y, p0.z, o.x, o.y, o.z,
                            verdict(&got)
                        );
                    }
                }
            }
        }
    }
    std::fs::write(format!("{dir}/brep.txt"), out).unwrap();
}

/// The near-gap families' certified counts (in_band_sweep's row reads a floor).
#[test]
fn review_near_gap() {
    let dir = std::env::var("REVIEW_OUT").unwrap();
    let mut out = String::new();
    for eps in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for (fi, family) in [Family::Circle, Family::AtCentre(1.25), Family::AtCentre(0.999), Family::AtCentre(1.001), Family::AtCentre(0.8), Family::OnArc(1.25), Family::OnArc(0.8)].iter().enumerate() {
            for rho in [700.0, 1500.0] {
                let mut tally = std::collections::BTreeMap::<String, usize>::new();
                for depth in [-0.5e-6, -0.6e-6, -0.7e-6, -0.8e-6, -0.9e-6, -1e-6, -1.1e-6, -1.2e-6, -1.5e-6, -2e-6] {
                    for (g, b) in [(1.2_f64, 0.7), (1.1, 0.7), (1.2, 0.6), (1.3, 0.8)] {
                        let (s, on, n, y, z) = site(0, 1.0);
                        let c = carrier(*family, on, n, y * g.cos() + z * g.sin(), (rho, depth, b));
                        let got = conic_quadric_roots(&c, -1.0, 1.0, &s, band);
                        let v = verdict(&got);
                        let class = v.split(' ').take(2).collect::<Vec<_>>().join(" ");
                        *tally.entry(class).or_default() += 1;
                        let _ = writeln!(out, "GAPPOSE eps={eps:e} fam={fi} rho={rho} depth={depth:e} g={g} b={b} {v}");
                    }
                }
                let _ = writeln!(out, "GAP eps={eps:e} fam={fi} rho={rho} {tally:?}");
            }
        }
    }
    std::fs::write(format!("{dir}/gap.txt"), out).unwrap();
}

/// One pose, in full: REVIEW_ONE="kind fam r rho depth g b eps t0 t1".
#[test]
fn review_one() {
    let Ok(spec) = std::env::var("REVIEW_ONE") else { return };
    for one in spec.split(';') {
        let v: Vec<f64> = one.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let (s, on, nrm, y, z) = site(v[0] as usize, v[2]);
        let c = carrier(FAMILIES[v[1] as usize], on, nrm, y * v[5].cos() + z * v[5].sin(), (v[3], v[4], v[6]));
        let band = Band::new(v[7], 10.0 * v[7]).unwrap();
        let got = conic_quadric_roots(&c, v[8], v[9], &s, band);
        let truth = exact::truth(&c, &s);
        let res: Vec<String> = truth.roots.iter().map(|&t| format!("{:e}", crate::implicit_residual(&s, c.eval(t)))).collect();
        eprintln!("ONE {one}\n  got {got:?}\n  truth {:?} residual there {res:?} rdepth {:e}", truth.roots, truth.residual_depth);
        {
            use crate::curve_face::conic_oracle::{arc_truth, holds_on_arc};
            let span = (v[8], v[9]);
            let on_arc = arc_truth(|t| crate::implicit_residual(&s, c.eval(t)), span, &truth.roots, 10.0 * v[7]);
            let judged = match &got {
                Ok(Ok(CircleRoots::Miss)) => format!("{:?}", holds_on_arc(&[], &on_arc, span, 10.0 * v[7])),
                Ok(Ok(CircleRoots::Certified(found))) => format!("{:?}", holds_on_arc(found.roots(), &on_arc, span, 10.0 * v[7])),
                _ => "refused".to_string(),
            };
            eprintln!("  the suite's judge (holds_on_arc): {judged}");
        }
        for k in 0..=8 {
            let t = v[8] + (v[9] - v[8]) * f64::from(k) / 8.0;
            eprintln!("  residual at {t:.3}: {:e}", crate::implicit_residual(&s, c.eval(t)));
        }
    }
}
