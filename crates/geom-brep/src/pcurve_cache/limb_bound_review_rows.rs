//! **Limb 2's bound over the true distance**, by sampling: random poses
//! of a carrier beside each analytic operand whose metre conversion
//! divides by a lever, the lever taken from far past the band down to
//! rounding, through zero inside a part, and across an apex.
//!
//! The oracle is the meridian half-plane's own geometry, spelled here
//! apart from [`projected::Meters`].

use super::*;
use crate::pcurve_cache::Limb2Locus;

/// A pose: what it is, the operand, the carrier, its window, and the
/// distance of a point `(ρ, z)` of the operand's frame from the locus.
struct Pose {
    what: String,
    surface: Surface<f64>,
    carrier: Curve3<f64>,
    window: (f64, f64),
    distance: Box<dyn Fn(f64, f64) -> f64>,
}

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

/// The distance of `(ρ, z)` from the arc in `ρ ≥ 0` of the circle of
/// radius `r` about `(major, 0)`: `major < r` a spindle's sheet, whose
/// apexes close it.
fn arc_distance(major: f64, r: f64, rho: f64, z: f64) -> f64 {
    let m = (rho - major).hypot(z);
    if major >= r || (m > 0.0 && major + r * (rho - major) / m >= 0.0) {
        return (m - r).abs();
    }
    let h = ((r - major) * (r + major)).sqrt();
    rho.hypot(z.abs() - h)
}

/// The distance of `(ρ, z)` from a cone's opening nappe, or from both.
fn cone_distance(alpha: f64, both: bool, rho: f64, z: f64) -> f64 {
    let one = |z: f64| {
        let along = rho * alpha.sin() + z * alpha.cos();
        if along >= 0.0 {
            (rho * alpha.cos() - z * alpha.sin()).abs()
        } else {
            rho.hypot(z)
        }
    };
    if both { one(z).min(one(-z)) } else { one(z) }
}

/// A line through the point at `mid` along the unit `dir`.
fn line(mid: Point3<f64>, dir: Vec3<f64>) -> Curve3<f64> {
    Curve3::line(mid, geom::stated_direction(dir))
}

fn poses(g: &mut test_utils::fuzz::Rng) -> Vec<Pose> {
    let mut out = Vec::new();
    let delta = |g: &mut test_utils::fuzz::Rng| {
        let d = g.log_uniform(1e-13, 1e-5);
        if g.below(2) == 0 { d } else { -d }
    };
    // A ring torus by its hole, `major - minor` from wide to rounding,
    // and sheets either side of a horn.
    let kind = g.below(3);
    let minor = g.range(0.3, 3.0);
    let hole = g.log_uniform(5e-8, 0.5) * minor;
    let (major, name) = match kind {
        0 => (minor + hole, "ring"),
        1 => (minor - hole, "apple"),
        _ => (-(minor - hole), "lemon"),
    };
    let tol = geom_core::Tol::witness();
    let torus = if kind == 0 {
        Surface::Torus {
            frame: frame(),
            ring: geom::RingTorus::fixture(major, minor, tol),
        }
    } else {
        Surface::Spindle {
            frame: frame(),
            sheet: geom::SpindleSheet::fixture(major, minor, tol),
        }
    };
    let distance = move |rho: f64, z: f64| arc_distance(major, minor, rho, z);
    let turn = g.range(0.0, core::f64::consts::TAU);
    let radial = Vec3::new(turn.cos(), turn.sin(), 0.0);
    let normal = Vec3::new(-turn.sin(), turn.cos(), 0.0);
    // A meridian circle `δ` off the tube, its zero on the hole's side.
    let d = delta(g);
    let half = g.log_uniform(1e-6, 1.0);
    let off = g.log_uniform(1e-6, 0.5) * if g.below(2) == 0 { 1.0 } else { -1.0 };
    let meridian = Curve3::circle(
        Point3::origin() + radial * major,
        normal,
        geom_core::Size::fixture(minor + d),
        radial * -1.0,
    );
    out.push(Pose {
        what: format!("{name} {major} {minor}: meridian off by {d:e}"),
        surface: torus.clone(),
        carrier: meridian,
        window: (off - half, off + half),
        distance: Box::new(distance),
    });
    // A short line tangent at a point of the tube by the hole, along the
    // meridian or round the axis.
    let v = core::f64::consts::PI + g.log_uniform(1e-6, 0.5) * g.range(-1.0, 1.0).signum();
    let (rho, z) = (major + (minor + d) * v.cos(), (minor + d) * v.sin());
    let at = Point3::origin() + radial * rho + Vec3::unit_z() * z;
    let along = if g.below(2) == 0 {
        (radial * -v.sin()) + Vec3::unit_z() * v.cos()
    } else {
        normal
    };
    let reach = g.log_uniform(1e-8, 1e-3);
    out.push(Pose {
        what: format!("{name} {major} {minor}: tangent line at v={v}, off by {d:e}"),
        surface: torus,
        carrier: line(at, along),
        window: (-reach, reach),
        distance: Box::new(distance),
    });
    // A cone: a ruling moved `δ` out, over a window that may cross the
    // apex or stop short of it, on the nappe and on the double cone.
    let alpha = g.log_uniform(1e-3, 1.4);
    let cone = Surface::Cone {
        frame: frame(),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let ruling = radial * alpha.sin() + Vec3::unit_z() * alpha.cos();
    let out_of = radial * alpha.cos() - Vec3::unit_z() * alpha.sin();
    let far = g.log_uniform(1e-7, 1.0);
    let near = match g.below(3) {
        0 => 0.0,
        1 => g.log_uniform(1e-9, 1.0) * far,
        _ => -g.log_uniform(1e-9, 0.9) * far,
    };
    out.push(Pose {
        what: format!("cone {alpha}: ruling off by {d:e} over [{near:e}, {far:e}]"),
        surface: cone,
        carrier: line(Point3::origin() + out_of * d, ruling),
        window: (near, far),
        distance: Box::new(move |rho, z| cone_distance(alpha, false, rho, z)),
    });
    out
}

/// **No bound that limb 2 reads is under the carrier's true distance**,
/// at 601 samples of its window. The one pose left out is a cone's
/// ruling across the apex read at the face's locus, whose bound is the
/// double cone's
/// (`work/pcert/a-face-limb-two-reading-clears-a-carrier-on-the-other-nappe.md`).
#[test]
fn limb_twos_bound_is_over_the_true_distance() {
    let mut g = test_utils::fuzz::start("limb_twos_bound_is_over_the_true_distance");
    let (mut read, mut cleared) = (0, 0);
    for _ in 0..test_utils::fuzz::scaled(20) {
        let zero = g.log_uniform(1e-12, 1e-5);
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for p in poses(&mut g) {
            for locus in [Limb2Locus::Face, Limb2Locus::Carrier] {
                let half_angle = match p.surface {
                    Surface::Cone { half_angle, .. } => Some(half_angle.get()),
                    _ => None,
                };
                if half_angle.is_some() && locus == Limb2Locus::Face && p.window.0 < 0.0 {
                    continue;
                }
                let Ok(got) = limb2_offset_sup(&p.carrier, p.window, &p.surface, locus, band)
                else {
                    continue;
                };
                let upper = got.upper();
                if !upper.is_finite() {
                    continue;
                }
                read += 1;
                cleared += u32::from(upper <= zero);
                for k in 0..=600 {
                    let t = p.window.0 + (p.window.1 - p.window.0) * f64::from(k) / 600.0;
                    let q = p.carrier.eval(t);
                    let (rho, z) = (q.x.hypot(q.y), q.z);
                    let far = match (half_angle, locus) {
                        (Some(alpha), Limb2Locus::Carrier) => cone_distance(alpha, true, rho, z),
                        _ => (p.distance)(rho, z),
                    };
                    assert!(
                        far <= upper + 4e-15 * (1.0 + far),
                        "{} {locus:?} at zero {zero:e}: {far:e} at {t:e} over the bound {upper:e}",
                        p.what
                    );
                }
            }
        }
    }
    assert!(read > 20 && cleared > 0, "{read} read, {cleared} cleared");
}
