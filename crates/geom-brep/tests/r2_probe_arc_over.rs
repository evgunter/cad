//! Review probe (r2): `ConicBranch::arc_over` through `pair_section`,
//! against the implicit equations and against generator tracing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{ClassCarrier, ExtentBall, SectionRead};
use geom_core::{NoLane, Point3, Vec3};

fn cone(alpha: f64) -> Surface<f64> {
    Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(alpha),
    }
}
fn plane(q: Point3<f64>, n: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(q, n, n.orthonormal_basis().0),
    }
}
/// distance-like residual to the double cone about z through origin
fn off_cone(alpha: f64, p: Point3<f64>) -> f64 {
    (p.x.hypot(p.y) * alpha.cos() - p.z.abs() * alpha.sin()).abs()
}

struct Lcg(u64);
impl Lcg {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (a.ln() + (b.ln() - a.ln()) * self.f()).exp()
    }
}

/// One case. Returns a line of measurement; panics never: prints FAIL lines.
fn case(label: &str, alpha: f64, q: Point3<f64>, n: Vec3<f64>, c: Point3<f64>, r: f64) -> (usize, bool) {
    let (p, k) = (plane(q, n), cone(alpha));
    let region = ExtentBall::fixture(c, r);
    let read = geom_brep::pair_section(&p, &k, Some(region), None::<NoLane>, band());
    // truth: trace generators
    let mut inside: Vec<Point3<f64>> = vec![];
    let m = 40000;
    for i in 0..m {
        let th = core::f64::consts::TAU * (f64::from(i) + 0.5) / f64::from(m);
        let g = Vec3::new(alpha.sin() * th.cos(), alpha.sin() * th.sin(), alpha.cos());
        let den = g.dot(n);
        if den.abs() < 1e-300 {
            continue;
        }
        let t = (q - Point3::origin()).dot(n) / den;
        let pt = Point3::origin() + g * t;
        if pt.distance(c) < r {
            inside.push(pt);
        }
    }
    let section = match read {
        Ok(SectionRead::Built(s)) => s,
        other => {
            let s = format!("{other:?}");
            println!("[r2] {label}: NOT BUILT ({} true pts inside) {}", inside.len(), &s[..s.len().min(160)]);
            return (inside.len(), false);
        }
    };
    let comps = match section.counted() {
        Some(cs) => cs,
        None => {
            println!("[r2] {label}: not counted");
            return (inside.len(), false);
        }
    };
    let mut arcs: Vec<&Curve3<f64>> = vec![];
    let mut other = 0;
    for comp in comps {
        match &comp.carrier {
            ClassCarrier::Span { curve, .. } if matches!(curve, Curve3::Nurbs(_)) => arcs.push(curve),
            _ => other += 1,
        }
    }
    if other > 0 {
        // not an open conic (or unminted)
        let s = format!("{:?}", comps.iter().map(|c| &c.carrier).collect::<Vec<_>>());
        println!("[r2] {label}: {other} non-arc components, {} inside: {}", inside.len(), &s[..s.len().min(200)]);
        return (inside.len(), false);
    }
    // residuals and coverage
    let a = Vec3::unit_z();
    let vhat = n.cross(a).normalize();
    let mut ok = true;
    let mut worst = 0.0_f64;
    let mut worst_scale = 1.0;
    let mut spans_total = 0;
    let mut covered = vec![false; inside.len()];
    let mut wmax = 1.0_f64;
    for arc in &arcs {
        let Curve3::Nurbs(nc) = arc else { unreachable!() };
        let kv = nc.knot_values().values().to_vec();
        let w = nc.weights();
        wmax = wmax.max(w.iter().copied().fold(0.0, f64::max) / w.iter().copied().fold(f64::INFINITY, f64::min));
        spans_total += w.len() - 2;
        for win in kv.windows(2) {
            if win[1] <= win[0] {
                continue;
            }
            for i in 0..=64 {
                let u = win[0] + (win[1] - win[0]) * f64::from(i) / 64.0;
                let pt = nc.eval(u);
                let scale = (pt - Point3::origin()).norm().max((q - Point3::origin()).norm()).max(1e-300);
                let res = (pt - q).dot(n).abs().max(off_cone(alpha, pt));
                if res / scale > worst / worst_scale {
                    worst = res;
                    worst_scale = scale;
                }
            }
        }
        let (lo, hi) = nc.domain();
        let (e0, e1) = (nc.eval(lo), nc.eval(hi));
        let nappe = e0.z.signum();
        if e0.z.signum() != e1.z.signum() || nc.eval(0.5 * (lo + hi)).z.signum() != nappe {
            println!("[r2] {label}: FAIL an arc crosses nappes {e0:?} {e1:?}");
            ok = false;
        }
        let (h0, h1) = ((e0 - Point3::origin()).dot(vhat), (e1 - Point3::origin()).dot(vhat));
        let (hl, hh) = (h0.min(h1), h0.max(h1));
        for (i, pt) in inside.iter().enumerate() {
            let h = (*pt - Point3::origin()).dot(vhat);
            if pt.z.signum() == nappe && h >= hl && h <= hh {
                covered[i] = true;
            }
        }
    }
    let missing = covered.iter().filter(|c| !**c).count();
    if missing > 0 {
        let i = covered.iter().position(|c| !*c).unwrap();
        println!(
            "[r2] {label}: FAIL {missing}/{} true points in the region not covered, e.g. {:?} (depth in ball {:e})",
            inside.len(), inside[i], r - inside[i].distance(c)
        );
        ok = false;
    }
    let ulps = worst / (worst_scale * f64::EPSILON);
    if ulps > 64.0 {
        println!("[r2] {label}: FAIL residual {worst:e} at scale {worst_scale:e} = {ulps:.0} eps");
        ok = false;
    }
    println!(
        "[r2] {label}: {} arcs {spans_total} spans wratio {wmax:.2e} inside {} resid {ulps:.1} eps ok {ok}",
        arcs.len(), inside.len()
    );
    (inside.len(), ok)
}

#[test]
fn r2_axis_parallel_sweep() {
    let mut rng = Lcg(7);
    let mut bad = 0;
    for i in 0..400 {
        let alpha = rng.range(0.02, 1.55);
        let d = rng.log(1e-7, 10.0);
        let r = rng.log(1e-3, 1e3);
        let az = rng.range(0.0, core::f64::consts::TAU);
        let n = Vec3::new(az.cos(), az.sin(), 0.0);
        let q = Point3::origin() + n * d;
        // a centre near the curve: a point on the plane at random height, nudged
        let y = rng.range(-1.0, 1.0) * r * 2.0;
        let vh = n.cross(Vec3::unit_z());
        let base = q + vh * y + Vec3::unit_z() * (rng.range(-1.0, 1.0) * d.hypot(y) / alpha.tan());
        let c = base + Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * (0.5 * r);
        let (_, ok) = case(&format!("axis#{i} a={alpha:.3} d={d:.2e} r={r:.2e}"), alpha, q, n, c, r);
        if !ok {
            bad += 1;
        }
    }
    println!("[r2] axis sweep: {bad} not-ok of 400");
}

#[test]
fn r2_near_generator_handover() {
    let alpha = 0.5_f64;
    let mut bad = 0;
    for &delta in &[
        0.3, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 3e-9, 1e-9, 3e-10, 1e-10, 1e-11, 1e-12, 1e-13, 1e-14, 1e-15, 0.0,
    ] {
        for sgn in [1.0, -1.0] {
            // plane normal at angle phi from the axis; parabola at phi = pi/2 - alpha
            let phi = core::f64::consts::FRAC_PI_2 - alpha + sgn * delta;
            let n = Vec3::new(phi.sin(), 0.0, phi.cos());
            for &(h, r) in &[(1.0, 2.0), (1.0, 30.0), (1e-3, 2e-3), (100.0, 150.0)] {
                let q = Point3::new(0.0, 0.0, h);
                let c = Point3::new(0.0, 0.1 * h, 0.9 * h);
                let (_, ok) = case(&format!("gen delta={:+.0e} h={h} r={r}", sgn * delta), alpha, q, n, c, r);
                if !ok {
                    bad += 1;
                }
            }
        }
    }
    println!("[r2] handover: {bad} not-ok");
}

#[test]
fn r2_region_grazing_the_vertex() {
    // plane x = d; vertex of the upper branch at (d, 0, d/tan a). A ball below it
    // along -x side... approach the vertex from inside the cone's hollow: centre at
    // (d - r - gap, 0, z_v): the nearest branch point to the centre is near the vertex.
    let alpha = 0.5_f64;
    let d = 0.3;
    let zv = d / alpha.tan();
    for &gap in &[1e-3, 1e-6, 1e-8, 3e-9, 1e-9, 1e-10, 0.0, -1e-10, -1e-9, -1e-8, -1e-6] {
        let r = 0.2;
        // ball centred on the plane, above the vertex inside the hyperbola's hollow
        // (points with z > branch): nearest branch point is the vertex below it? No: use the
        // convex side: centre below the vertex on the axis side.
        let c = Point3::new(d, 0.0, zv - r - gap);
        let _ = case(&format!("graze gap={gap:+.0e}"), alpha, Point3::new(d, 0.0, 0.0), Vec3::unit_x(), c, r);
    }
}

/// Claim 9: the section value's open conic at `Interval`.
#[test]
fn r2_the_open_conic_at_interval() {
    use geom_core::Interval;
    let alpha = 0.5_f64;
    let k: Surface<Interval> = cone(alpha).fixture_at(geom_core::lift::Embed);
    for (what, q, n) in [
        ("hyperbola", Point3::new(0.3, 0.0, 0.0), Vec3::unit_x()),
        ("parabola", Point3::new(0.0, 0.0, 1.0), {
            let phi = core::f64::consts::FRAC_PI_2 - alpha;
            Vec3::new(phi.sin(), 0.0, phi.cos())
        }),
    ] {
        let p: Surface<Interval> = plane(q, n).fixture_at(geom_core::lift::Embed);
        let c: Point3<Interval> = Point3::new(Interval::from_bounds(0.1, 0.1), Interval::from_bounds(0.1, 0.1), Interval::from_bounds(0.9, 0.9));
        let region = ExtentBall::fixture(c, Interval::from_bounds(2.0, 2.0));
        let read = geom_brep::pair_section(&p, &k, Some(region), None::<NoLane>, band());
        match read {
            Ok(SectionRead::Built(s)) => match s.counted() {
                Some(cs) => {
                    for comp in cs {
                        match &comp.carrier {
                            ClassCarrier::Span { curve: Curve3::Nurbs(nc), .. } => {
                                let t = format!("{:?}", nc.weights());
                                let kv = format!("{:?}", nc.knot_values().values());
                                println!("[r2] interval {what}: an arc, knots {} weights {}", &kv[..kv.len().min(200)], &t[..t.len().min(500)]);
                            }
                            other => {
                                let t = format!("{other:?}");
                                println!("[r2] interval {what}: component {}", &t[..t.len().min(200)]);
                            }
                        }
                    }
                }
                None => println!("[r2] interval {what}: not counted"),
            },
            other => {
                let t = format!("{other:?}");
                println!("[r2] interval {what}: {}", &t[..t.len().min(300)]);
            }
        }
    }
}
