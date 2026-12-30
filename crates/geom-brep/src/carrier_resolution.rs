//! **A carrier's own resolution over a window of its parameter**: a
//! bound on how far a point it evaluates there can lie from the locus
//! its construction meant, read relative to the window, never to the
//! world origin.
//!
//! The coordinates' own rounding at the model's extent, `u` times a
//! point's distance from the origin, is not charged: every margin in
//! the kernel carries it, and it is what the band's noise headroom `K`
//! presumes (DESIGN.md Q1, "a few ulp at the model's extent"). What is
//! charged is what a carrier's stored form amplifies past that: its
//! points are summed from terms as long as its semi-axes, so an
//! ellipse held at a centre `A` off the arc it serves resolves the arc
//! only to about `u·A`, however close to the origin the arc lies; one
//! held on that arc sums a point from its anchor by offsets as long as
//! the arc between them, and resolves it at that scale. Read so, the
//! resolution is the same wherever the part sits. A point read back to
//! its parameter on one held on its arc is read at the foot of its
//! perpendicular ([`geom::Conic::param_in`]), so its distance across the
//! arc is not carried along it; on one held at its centre the read is
//! radial, and carries that distance along the arc scaled by the axes'
//! ratio, which the semi-axes' term holds only within `64·speed_lo` of
//! the origin
//! (`work/curve/a-centre-held-conics-parameter-read-back-is-not-charged-in-its-resolution.md`).

use geom::Curve3;
use geom_core::SpanLocate;
use geom_core::running::UNIT_ROUNDOFF;

use geom::carrier_speed::speed_hi;

/// The roundings [`resolution`] charges per unit of its scale, `u`
/// times the length of the terms a point of the carrier is summed from:
///
/// - **evaluation**, at most 14: per coordinate, `sin_cos` (1), the
///   computed `v_ref = axis × u_ref` (2), the two products and the
///   frame scaling (3) and the two sums (1), at most 7 per term; the
///   point's Euclidean miss is at most `√3 < 2` times that;
/// - **construction**, fitted: the section tables build a carrier from
///   its two surfaces, and its points hold only to some multiple of `u`
///   times the length of those terms. No closed form is derived for
///   it. `the_resolution_bounds_each_section_tables_carrier` holds the
///   whole allowance (this bound plus the coordinates' `4ε·|p|`) at ten
///   times the exact miss on every other kind the tables mint a conic or a
///   line for. At 32 the worst miss is `0.081` of it (a cylinder's ellipse,
///   held on its arc; a sphere's circle `0.080`); at 16 those reach past
///   `0.1` and the row reds, so 32 is the smallest
///   power of two that keeps that tenfold margin, not a derived count.
///   A spheroid's section is held at four times (`the_resolution_bounds_a_spheroids_sections`): one small beside the
///   spheroid is built from a centre as far off as the radii, and what it
///   misses by is that centre's rounding (`0.22`, at the ratio 100).
const RESOLUTION_ROUNDINGS: f64 = 32.0;

/// **`carrier`'s resolution over `t0 ..= t1`** (metres): the
/// [`RESOLUTION_ROUNDINGS`] roundings of the terms its points are
/// summed from — a conic's semi-axes, twice its [`speed_hi`] at most,
/// and an ellipse held on its arc its offsets from the anchor and the
/// anchor's own ([`geom::Conic::summand_reach`]); a line's reach
/// `|dir|·τ` — and one of the parameter, `u·τ` times
/// [`speed_hi`], `τ` the window's larger end in magnitude. `None` for a
/// kind with no honest bound here: a spiric, whose radial root loses
/// its digits where the oval runs flat across the trace, and a spline,
/// whose fit is certified at its own tolerance.
pub fn resolution<T: SpanLocate>(carrier: &Curve3<T>, t0: T, t1: T) -> Option<T> {
    let speed = speed_hi(carrier)?;
    let tau = t0.abs().max(t1.abs());
    // `speed_hi` answers a line and the conics alone.
    let reach = carrier
        .conic()
        .map_or(tau, |conic| conic.summand_reach((t0, t1)));
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    Some(T::from_f64(UNIT_ROUNDOFF) * speed * (T::from_f64(RESOLUTION_ROUNDINGS) * reach + tau))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom::Surface;
    use geom_core::{Band, Point3, Vec3};

    use super::*;
    use crate::Reach;
    use crate::exact_q::Q;
    use crate::intersect::{
        PlaneConeSection, PlaneCylinderSection, PlaneSphereSection, PlaneSpheroidSection,
        PlaneTorusSection, plane_cone_section, plane_cylinder_section, plane_sphere_section,
        plane_spheroid_section, plane_torus_section,
    };

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    fn q3(v: Vec3<f64>) -> [Q; 3] {
        [Q::of(v.x), Q::of(v.y), Q::of(v.z)]
    }

    fn dot(a: &[Q; 3], b: &[Q; 3]) -> Q {
        a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
    }

    /// `|p − o|²` and `((p − o)·a)²/|a|²` exactly: the squared distance
    /// from `o` and the squared height along `a`.
    fn split(p: Point3<f64>, o: Point3<f64>, a: Vec3<f64>) -> (Q, Q) {
        let (d, a) = (q3(p - o), q3(a));
        let h = dot(&d, &a);
        (dot(&d, &d), h.mul(&h).div(&dot(&a, &a)))
    }

    /// The point's exact residual against `s` and the rate that turns
    /// it into a distance to first order, read in `f64` (a cofactor, so
    /// its own rounding moves the distance by a relative `u`).
    fn residual(s: &Surface<f64>, p: Point3<f64>) -> (Q, f64) {
        match *s {
            Surface::Plane { frame, .. } => {
                let (origin, normal) = (frame.origin(), frame.axis());
                (dot(&q3(p - origin), &q3(normal)), normal.norm())
            }
            Surface::Cylinder { frame, radius, .. } => {
                let (origin, axis) = (frame.origin(), frame.axis());
                let (dd, hh) = split(p, origin, axis);
                let r = Q::of(radius.get());
                let perp = (p - origin).cross(axis).norm() / axis.norm();
                (dd.sub(&hh).sub(&r.mul(&r)), perp + radius.get())
            }
            Surface::Sphere { frame, radius, .. } => {
                let center = frame.origin();
                let (dd, _) = split(p, center, Vec3::unit_z());
                let r = Q::of(radius.get());
                (dd.sub(&r.mul(&r)), (p - center).norm() + radius.get())
            }
            Surface::Spheroid { frame, radii } => {
                // ρ⊥²·c² + h²·a² − a²·c², at the length of its gradient.
                let (center, axis) = (frame.origin(), frame.axis());
                let (dd, hh) = split(p, center, axis);
                let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
                let (aa, cc) = (Q::of(a).mul(&Q::of(a)), Q::of(c).mul(&Q::of(c)));
                let form = dd.sub(&hh).mul(&cc).add(&hh.mul(&aa)).sub(&aa.mul(&cc));
                let (perp, h) = ((p - center).cross(axis).norm(), (p - center).dot(axis));
                (form, 2.0 * (perp * c * c).hypot(h * a * a))
            }
            Surface::Cone(cone) => {
                let (apex, axis) = (cone.apex(), cone.axis());
                // ρ⊥²·cos²α − h²·sin²α = (ρ⊥ cos α − h sin α)(ρ⊥ cos α + h sin α),
                // its first factor the distance to the nappe.
                let (dd, hh) = split(p, apex, axis);
                let (s, c) = cone.slope().sin_cos();
                let (cc, ss) = (Q::of(c).mul(&Q::of(c)), Q::of(s).mul(&Q::of(s)));
                let perp = (p - apex).cross(axis).norm() / axis.norm();
                let h = (p - apex).dot(axis) / axis.norm();
                (
                    dd.sub(&hh).mul(&cc).sub(&hh.mul(&ss)),
                    perp * c + h.abs() * s,
                )
            }
            Surface::Torus { frame, ring, .. } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis) = (frame.origin(), frame.axis());
                // (|d|² + R² − r²)² − 4R²ρ⊥² = (D² − r²)(D′² − r²), D and
                // D′ the distances to the tube's near and far centre points.
                let (dd, hh) = split(p, center, axis);
                let (rr, big) = (Q::of(minor_radius), Q::of(major_radius));
                let (r2, big2) = (rr.mul(&rr), big.mul(&big));
                let s = dd.add(&big2).sub(&r2);
                let four = Q::of(4.0);
                let f = s.mul(&s).sub(&four.mul(&big2).mul(&dd.sub(&hh)));
                let d = p - center;
                let h = d.dot(axis) / axis.norm();
                let perp = d.cross(axis).norm() / axis.norm();
                let near = ((perp - major_radius).powi(2) + h * h).sqrt();
                let far2 = (perp + major_radius).powi(2) + h * h;
                (f, (near + minor_radius) * (far2 - minor_radius.powi(2)))
            }
            _ => unreachable!("the rows read only the analytic kinds"),
        }
    }

    /// The point at `t` on `carrier`, held off both `surfaces` to its
    /// resolution plus the coordinates' own rounding at the point's
    /// distance from the origin (`4ε·|p|`, two roundings of each of
    /// three coordinates, which the bound leaves to the band), and the
    /// worst ratio of miss to that allowance.
    fn held(carrier: &Curve3<f64>, t: f64, surfaces: [&Surface<f64>; 2]) -> f64 {
        let p = carrier.eval(t);
        let bound =
            resolution(carrier, t, t).unwrap() + 4.0 * f64::EPSILON * (p - Point3::origin()).norm();
        let mut worst = 0.0_f64;
        for s in surfaces {
            let (q, rate) = residual(s, p);
            let within = |b: f64| {
                let edge = 0.99 * b * rate;
                q.within(-edge, edge)
            };
            assert!(
                within(bound),
                "{carrier:?} at {t} misses {s:?} past its allowance {bound:e}"
            );
            // The least fraction of the allowance the miss lies within,
            // bisected to a 2⁻²⁰ of it.
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..20 {
                let mid = 0.5 * (lo + hi);
                if within(bound * mid) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            worst = worst.max(hi);
        }
        worst
    }

    /// Each carrier seamed as the join seams a chord's
    /// ([`Curve3::seamed_across`]), at parameters about an arc's middle
    /// `theta`, which lies up to a quarter turn from the seam, and across
    /// a wide arc: on an ellipse held on its arc, which no re-seam moves,
    /// over its whole held section, its anchor's mirror included.
    fn sweep(carrier: &Curve3<f64>, surfaces: [&Surface<f64>; 2]) -> f64 {
        let mut worst = 0.0_f64;
        for theta in [0.0, 0.4, 0.8, 1.3, 2.2, 3.0, -1.0, -1.5] {
            let seamed = carrier
                .seamed_across(theta)
                .unwrap_or_else(|| carrier.clone());
            let middle = seamed
                .param_near(carrier.eval(theta), 0.0)
                .expect("a conic reads its parameter");
            for dt in [-0.5, -0.05, -1e-4, 0.0, 1e-4, 0.05, 0.5] {
                worst = worst.max(held(&seamed, middle + dt, surfaces));
            }
        }
        worst
    }

    fn line_sweep(line: &Curve3<f64>, surfaces: [&Surface<f64>; 2]) -> f64 {
        [-3.0, -0.7, 0.0, 0.2, 1.5]
            .into_iter()
            .map(|t| held(line, t, surfaces))
            .fold(0.0, f64::max)
    }

    fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
        let n = normal.normalize();
        let u = if n.x.abs() < 0.9 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        Surface::Plane {
            frame: geom::Frame::new(origin, n, (u - n * u.dot(n)).normalize()),
        }
    }

    fn tilted(t: f64, phi: f64) -> Vec3<f64> {
        Vec3::new(phi.cos(), phi.sin(), t)
    }

    /// **The resolution bounds every carrier the section tables mint**,
    /// against the exact miss of its evaluated points off both surfaces
    /// it is cut from (exact rationals on the stored data; a cone's
    /// `cos α`, `sin α` as they are read off its slope). The poses lie about the
    /// origin, so the coordinates' rounding at the model's extent, which
    /// the bound leaves to the band (module docs), is no larger than the
    /// carrier's own. Planes from square to `1e-6` off a cylinder's axis
    /// and off-axis (centres to `1e6` away), a frustum's ellipses toward
    /// its parabola and its axis-normal circle, a sphere's small and
    /// great circles, a torus's meridian and concentric circles, and the
    /// rulings of a cylinder and a cone. Each miss must lie under a tenth
    /// of its allowance, so the constant halved reds the row.
    #[test]
    fn the_resolution_bounds_each_section_tables_carrier() {
        let mut worst = Vec::new();
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let reach = |at| Reach::fixture(at, 1.0);
        let mut w = 0.0_f64;
        for t in [1.0, 0.3, 1e-2, 1e-4, 1e-6] {
            for (off, phi) in [(0.0, 0.4), (0.37, 1.9), (0.9, 5.1)] {
                let n = tilted(t, phi);
                let cut = plane(Point3::new(off * phi.cos(), off * phi.sin(), 0.5), n);
                match plane_cylinder_section(&cut, &cyl, &reach(Point3::origin()), band()).unwrap()
                {
                    PlaneCylinderSection::TiltedEllipse(c) | PlaneCylinderSection::Rim(c) => {
                        w = w.max(sweep(&c, [&cut, &cyl]));
                    }
                    other => panic!("t {t}: {other:?}"),
                }
            }
        }
        let rim = plane(Point3::new(0.0, 0.0, 0.3), Vec3::unit_z());
        match plane_cylinder_section(&rim, &cyl, &reach(Point3::origin()), band()).unwrap() {
            PlaneCylinderSection::Rim(c) => w = w.max(sweep(&c, [&rim, &cyl])),
            other => panic!("square: {other:?}"),
        }
        let along = plane(Point3::new(0.3, 0.0, 0.0), Vec3::new(1.0, 0.2, 0.0));
        match plane_cylinder_section(&along, &cyl, &reach(Point3::origin()), band()).unwrap() {
            PlaneCylinderSection::ParallelLines { l1, l2 } => {
                worst.push((
                    "line",
                    line_sweep(&l1, [&along, &cyl]).max(line_sweep(&l2, [&along, &cyl])),
                ));
            }
            other => panic!("along: {other:?}"),
        }
        worst.push(("cylinder", w));

        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 2.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::unit_x(),
            ),
            geom::ConeSlope::fixture(0.5_f64),
        ));
        let mut w = 0.0_f64;
        let parabolic = core::f64::consts::FRAC_PI_2 - 0.5_f64.atan();
        for f in [0.0, 0.3, 0.9, 0.999, 0.99999] {
            for phi in [0.0_f64, 2.3] {
                let tilt = f * parabolic;
                let n = Vec3::new(tilt.sin() * phi.cos(), tilt.sin() * phi.sin(), tilt.cos());
                let cut = plane(Point3::new(0.0, 0.0, 0.6), n);
                let got =
                    plane_cone_section(&cut, &cone, &reach(Point3::new(0.0, 0.0, 0.6)), band());
                match got.unwrap() {
                    PlaneConeSection::TiltedEllipse(c) | PlaneConeSection::AxisNormalCircle(c) => {
                        w = w.max(sweep(&c, [&cut, &cone]));
                    }
                    other => panic!("f {f}: {other:?}"),
                }
            }
        }
        let through = plane(Point3::new(0.0, 0.0, 2.0), Vec3::new(1.0, 0.3, 0.0));
        match plane_cone_section(&through, &cone, &reach(Point3::new(0.0, 0.0, 1.0)), band())
            .unwrap()
        {
            PlaneConeSection::ApexLinePair { l1, l2 } => {
                let l = line_sweep(&l1, [&through, &cone]).max(line_sweep(&l2, [&through, &cone]));
                let prior = worst[0].1;
                worst[0].1 = prior.max(l);
            }
            other => panic!("through the apex: {other:?}"),
        }
        worst.push(("cone", w));

        let ball = Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.2, -0.1, 0.3), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.3, geom_core::Tol::witness()),
        };
        let mut w = 0.0_f64;
        for (d, n) in [
            (0.0, Vec3::new(0.0, 0.0, 1.0)),
            (0.7, Vec3::new(1.0, 2.0, 2.0)),
            (1.25, Vec3::new(-0.3, 0.1, 1.0)),
        ] {
            let n = n.normalize();
            let cut = plane(Point3::new(0.2, -0.1, 0.3) + n * d, n);
            match plane_sphere_section(&cut, &ball, band()).unwrap() {
                PlaneSphereSection::Circle(c) => w = w.max(sweep(&c, [&cut, &ball])),
                other => panic!("d {d}: {other:?}"),
            }
        }
        worst.push(("sphere", w));

        let torus = Surface::Torus {
            frame: geom::Frame::new(Point3::new(0.1, 0.2, -0.3), Vec3::unit_y(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let mut w = 0.0_f64;
        for cut in [
            plane(Point3::new(0.1, 0.2, -0.3), Vec3::unit_z()),
            plane(Point3::new(0.1, 0.2, -0.3), Vec3::new(1.0, 0.0, 1.0)),
            plane(Point3::new(0.1, 0.2, -0.3), Vec3::unit_y()),
            plane(Point3::new(0.1, 0.5, -0.3), Vec3::unit_y()),
        ] {
            let arm = geom_core::test_support::fixture_lever(3.0);
            match plane_torus_section(&cut, &torus, arm, band()).unwrap() {
                PlaneTorusSection::MeridianCircles { c1, c2 }
                | PlaneTorusSection::ConcentricCircles { c1, c2 } => {
                    w = w.max(sweep(&c1, [&cut, &torus]).max(sweep(&c2, [&cut, &torus])));
                }
                other => panic!("{cut:?}: {other:?}"),
            }
        }
        worst.push(("torus", w));

        println!("worst miss over the bound, per kind: {worst:?}");
        for (kind, ratio) in worst {
            assert!(ratio < 0.1, "{kind}: a miss at {ratio} of the bound");
        }
    }

    /// **The resolution bounds every ellipse the table mints on a spheroid**,
    /// as [`the_resolution_bounds_each_section_tables_carrier`] holds the other
    /// kinds: near-round ones and ones a hundred times as long as wide, cut from
    /// square to their axis to along it, through the middle and near the edge.
    /// Each miss lies under a quarter of its allowance.
    #[test]
    fn the_resolution_bounds_a_spheroids_sections() {
        let mut w = 0.0_f64;
        for (a, c) in [(1.3, 1.95), (1.3, 0.8), (1.0, 100.0), (100.0, 1.0)] {
            let at = Point3::new(0.2, -0.1, 0.3);
            let axis = Vec3::new(0.6, 0.0, 0.8);
            let egg = Surface::Spheroid {
                frame: geom::Frame::new(at, axis, Vec3::unit_y()),
                radii: geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
            };
            for tilt in [0.0_f64, 1e-2, 0.7, 1.5, core::f64::consts::FRAC_PI_2] {
                let n = axis * tilt.cos() + Vec3::unit_y() * tilt.sin();
                let support = (a * tilt.sin()).hypot(c * tilt.cos());
                for part in [0.0, 0.6, -0.99] {
                    let cut = plane(at + n * (support * part), n);
                    match plane_spheroid_section(&cut, &egg, band()).unwrap() {
                        PlaneSpheroidSection::Parallel(k) | PlaneSpheroidSection::Aslant(k) => {
                            w = w.max(sweep(&k, [&cut, &egg]));
                        }
                        other => panic!("({a}, {c}) at {tilt}, {part}: {other:?}"),
                    }
                }
            }
        }
        assert!(w < 0.25, "a miss at {w} of the bound");
    }

    /// Whether `carrier`'s point at `t` stands within `bound` metres of
    /// both `surfaces`, exactly.
    fn stands(carrier: &Curve3<f64>, t: f64, surfaces: [&Surface<f64>; 2], bound: f64) -> bool {
        let p = carrier.eval(t);
        surfaces.into_iter().all(|s| {
            let (q, rate) = residual(s, p);
            q.within(-bound * rate, bound * rate)
        })
    }

    /// The parameter at which `carrier` passes nearest the origin, by
    /// three passes of 4096 samples, each a 64th the width of the last.
    fn nearest_the_origin(carrier: &Curve3<f64>) -> (f64, f64) {
        let (mut mid, mut half) = (0.0, core::f64::consts::PI);
        let mut best = (f64::INFINITY, 0.0);
        for _ in 0..3 {
            for k in 0..=4096 {
                let t = mid + half * (f64::from(k) / 2048.0 - 1.0);
                let d = (carrier.eval(t) - Point3::origin()).norm();
                if d < best.0 {
                    best = (d, t);
                }
            }
            (mid, half) = (best.1, half / 64.0);
        }
        best
    }

    /// **A far-centred cone or cylinder section stands on both its
    /// surfaces at its arc's own scale.** Random planes a part in `1e3`
    /// to `1e7` short of a cone's parabola, and `1e-3` to `1e-6` off a
    /// cylinder's axis and off it: each ellipse whose centre lies past
    /// the box with a part inside it, read at 17 points over ±80 m of arc
    /// about the point nearest the origin, against the exact residual of
    /// each surface.
    ///
    /// Each is held on its arc, and every point stands within `4u` of its
    /// own distance from the origin (and a metre), whatever the
    /// semi-axis, up to `1e6` here: the cone's at its near vertex
    /// ([`geom::Ellipse::anchored`]), the cylinder's where its arc stands
    /// level with the reach's pivot on the axis, about half a radian from
    /// any vertex ([`geom::Ellipse::anchored_at`]). Red if either is read
    /// from its centre, or the cylinder's from a vertex.
    #[test]
    fn a_far_centred_section_stands_at_the_scale_its_form_is_stored_at() {
        let mut rng = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            (rng >> 11) as f64 / (1u64 << 53) as f64
        };
        let u = f64::EPSILON * 0.5;
        // Per semi-axis decade: how many carriers were read.
        let mut read = std::collections::BTreeMap::<(&str, i32), usize>::new();
        let mut check = |kind: &'static str, c: &Curve3<f64>, surfaces: [&Surface<f64>; 2]| {
            let conic = c.conic().unwrap();
            let a = conic.speed_hi();
            if (conic.center() - Point3::origin()).norm() < 1e3 {
                return;
            }
            let (near, t0) = nearest_the_origin(c);
            if near > 500.0 {
                return;
            }
            *read.entry((kind, a.log10().floor() as i32)).or_default() += 1;
            for k in -8..=8 {
                let t = t0 + f64::from(k) * 10.0 / a;
                let p = c.eval(t);
                let scale = if c.data().named(geom::CurveDatum::Anchor).is_some() {
                    1.0 + (p - Point3::origin()).norm()
                } else {
                    a
                };
                assert!(
                    stands(c, t, surfaces, 4.0 * u * scale),
                    "{kind}, semi-axis {a:e}: the point at {t:e} is past 4u of {scale:e} \
                     off a surface it was cut from: {c:?}"
                );
            }
        };
        let reach = |at| Reach::Measured { at, lever: 1.0 };
        let axis = Vec3::new(1.0, 2.0, 2.0).normalize();
        let origin = Point3::new(0.3, -0.2, 0.1);
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, Vec3::new(2.0, -1.0, 0.0)),
            radius: geom::Radius::fixture(1.7, geom_core::Tol::witness()),
        };
        for tilt in [1e-3, 1e-4, 1e-5, 1e-6] {
            for _ in 0..12 {
                let side = Vec3::new(next() - 0.5, next() - 0.5, next() - 0.5);
                let side = (side - axis * side.dot(axis)).normalize();
                let n = (side + axis * (tilt * (0.5 + next()))).normalize();
                let cut = plane(origin + side * (1.7 * (next() - 0.5)), n);
                let got = plane_cylinder_section(&cut, &cyl, &reach(Point3::origin()), band());
                if let Ok(PlaneCylinderSection::TiltedEllipse(c)) = got {
                    assert!(c.data().named(geom::CurveDatum::Anchor).is_some(), "{c:?}");
                    check("cylinder", &c, [&cut, &cyl]);
                }
            }
        }
        let half = 0.4_f64;
        let axis = Vec3::new(0.1, -0.2, -1.0).normalize();
        let apex = Point3::new(0.2, 0.1, 2.0);
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, axis, Vec3::new(1.0, 0.0, 0.1)),
            geom::ConeSlope::fixture_half_angle(half),
        ));
        let parabolic = core::f64::consts::FRAC_PI_2 - half;
        for off in [1e-3, 1e-4, 1e-5, 1e-6, 1e-7] {
            for _ in 0..12 {
                let side = Vec3::new(next() - 0.5, next() - 0.5, next() - 0.5);
                let side = (side - axis * side.dot(axis)).normalize();
                let tilt = parabolic * (1.0 - off * (0.5 + next()));
                let n = axis * tilt.cos() + side * tilt.sin();
                let at = apex + axis * (1.0 + next());
                let cut = plane(at, n);
                if let Ok(PlaneConeSection::TiltedEllipse(c)) =
                    plane_cone_section(&cut, &cone, &reach(at), band())
                {
                    assert!(c.data().named(geom::CurveDatum::Anchor).is_some(), "{c:?}");
                    check("cone", &c, [&cut, &cone]);
                }
            }
        }
        // Each kind is read at every decade of semi-axis the row names.
        for decade in 3..=6 {
            assert!(
                read.get(&("cone", decade)).is_some_and(|&n| n >= 6),
                "cone sections at 1e{decade}: {read:?}"
            );
        }
        for decade in 4..=6 {
            assert!(
                read.get(&("cylinder", decade)).is_some_and(|&n| n >= 6),
                "cylinder sections at 1e{decade}: {read:?}"
            );
        }
    }

    /// **The resolution is the same wherever the part sits.** A circle
    /// and an ellipse held on its arc (`θ₀ = 0.45`, semi-axes `1e4` and
    /// `1`), each moved across the model, read the same bound, and a far
    /// centre is charged its distance from the arc. Red if a held
    /// carrier's bound reads the anchor's distance from the origin.
    #[test]
    fn the_resolution_reads_the_window_not_the_origin() {
        let (s0, c0) = 0.45_f64.sin_cos();
        let held = |x0: f64| {
            Curve3::ellipse_anchored_at(
                Point3::new(x0, -0.5 * x0, 0.25 * x0),
                Vec3::unit_z(),
                Vec3::unit_x(),
                (geom_core::Size::fixture(1e4), geom_core::Size::fixture(1.0)),
                (c0, s0),
            )
            .unwrap()
        };
        let held_at_origin = resolution(&held(0.0), -1e-3, 1e-3).unwrap();
        for x0 in [1.0, 30.0, 1e3, 3e4] {
            assert_eq!(
                resolution(&held(x0), -1e-3, 1e-3).unwrap(),
                held_at_origin,
                "held, x0 {x0}"
            );
        }
        let circle = |x0: f64| {
            Curve3::circle(
                Point3::new(x0, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )
        };
        let at_origin = resolution(&circle(0.0), 0.0, 0.1).unwrap();
        for x0 in [30.0, 1e3, 3e4] {
            assert_eq!(
                resolution(&circle(x0), 0.0, 0.1).unwrap(),
                at_origin,
                "x0 {x0}"
            );
        }
        let far = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(-1e5, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1e5),
            geom_core::Size::fixture(1.0),
        ));
        let rho = resolution(&far, -1e-3, 1e-3).unwrap();
        assert!(rho > 2e-10 && rho < 1e-9, "{rho:e}");
        let spiric = Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
            offset: 0.5,
        };
        assert_eq!(resolution(&spiric, 0.0, 1.0), None);
    }

    /// **A held carrier's read back resolves wherever the part sits.**
    /// Semi-axes `(x, 1)` at `x` = `1e4`, `3e4` and `1e6`, held at
    /// `θ₀ = 0.45` with the anchor at the origin and `1`, `10` and `100`
    /// m off it, over a window `±1e-6` about the anchor at the band's
    /// `ε/K = 1e-10`: a point stood off the arc by `4u·|P|` across it (the
    /// coordinates' own rounding, which every margin carries) reads back
    /// ([`geom::Conic::param_in`]) to a parameter whose point misses it
    /// by no more than that offset and the resolution, and the
    /// resolution is within `ε/K` at every pose. The same arc held at its
    /// centre resolves only at `x = 1e4` (`7.2e-11`); the held one
    /// resolves at all twelve (`3.6e-15` to `1.1e-14`). Red if the read
    /// back is radial, which carries the offset along the arc `x` times
    /// over (`1e-12` at `x = 1e4` and 100 m), and if the resolution
    /// charges the part's distance from the origin.
    #[test]
    fn a_held_carriers_read_back_resolves_wherever_the_part_sits() {
        let (s0, c0) = 0.45_f64.sin_cos();
        let eps_over_k = 1e-10;
        let u = UNIT_ROUNDOFF;
        let mut centre_resolved = 0;
        for x in [1e4, 3e4, 1e6] {
            for at in [
                Point3::origin(),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(10.0, 0.0, 0.0),
                Point3::new(0.0, 60.0, 80.0),
            ] {
                let sizes = (geom_core::Size::fixture(x), geom_core::Size::fixture(1.0));
                let held = Curve3::ellipse_anchored_at(
                    at,
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                    sizes,
                    (c0, s0),
                )
                .unwrap();
                let k = held.conic().unwrap();
                let rho = resolution(&held, -1e-6, 1e-6).unwrap();
                assert!(rho <= eps_over_k, "x {x:e} at {at:?}: held ρ {rho:e}");
                // The same arc held at its centre, `A − x·cos θ₀·x̂ − sin θ₀·ŷ`.
                let c = at - Vec3::unit_x() * (x * c0) - Vec3::unit_y() * s0;
                let centre =
                    Curve3::ellipse(c, Vec3::unit_z(), sizes.0, sizes.1, Vec3::unit_x()).unwrap();
                let rho_c = resolution(&centre, 0.45 - 1e-6, 0.45 + 1e-6).unwrap();
                centre_resolved += usize::from(rho_c <= eps_over_k);
                for t in [-1e-6, 0.0, 3e-7, 1e-6] {
                    let p = k.point_at(t);
                    let tangent = k.derivative_at(t).normalize();
                    let across = Vec3::unit_z().cross(tangent);
                    let off = 4.0 * u * (p - Point3::origin()).norm().max(1.0);
                    let vertex = p + across * off;
                    let back = k.param_in(vertex, (-1e-6, 1e-6));
                    let miss = k.point_at(back).distance(vertex);
                    assert!(
                        miss <= 2.0 * off + rho,
                        "x {x:e} at {at:?} t {t:e}: the read back misses by {miss:e}, past the \
                         offset {off:e} and ρ {rho:e}"
                    );
                }
            }
        }
        assert_eq!(
            centre_resolved, 4,
            "the centre-held twin resolves at x = 1e4 alone"
        );
    }

    /// **A cylinder's tilted section resolves its anchor's branch
    /// wherever the part sits, and its mirror at the semi-axis's scale.**
    /// A unit cylinder about `z` through `(x0, x0/2, 0)` cut by the plane
    /// `x + tilt·z = x0 + 0.3`, at the reviewed poses `(x0, tilt)`
    /// `(0, 1e-4)`, `(10, 1e-4)`, `(100, 1e-3)` and `(1000, 1e-3)`, ε 1e-9,
    /// `K = 10`. The section's points at height `0.5` on its two in-box
    /// branches (`y ≷ 0`) are read back ([`geom::Conic::param_in`]) and
    /// the resolution taken over `±1e-3` about each. On the anchor's
    /// branch the resolution is within `ε/K` at every pose, where the
    /// part's distance from the origin once reached `1e-9`. The mirror,
    /// `t ≈ −2θ₀`, sums its point from terms up to twice the semi-axis
    /// (`summand_reach` 4, the centre form's 2): `u·a·(128 + τ)`, read
    /// here in `u·a`, so at `a = 1e4` it is past `ε/K` where the centre
    /// form's `u·a·(64 + τ)` is not. Red if the mirror's charge grows,
    /// and if either branch's read back misses the section's point by
    /// more than its resolution and the coordinates' `4u·|p|`.
    #[test]
    fn a_tilted_cylinder_section_resolves_its_anchor_branch_off_the_origin() {
        let eps_over_k = 1e-10;
        let u = UNIT_ROUNDOFF;
        for (x0, tilt) in [(0.0, 1e-4), (10.0, 1e-4), (100.0, 1e-3), (1e3, 1e-3)] {
            let o = Point3::new(x0, 0.5 * x0, 0.0);
            let cyl = Surface::Cylinder {
                frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            };
            let cut = Surface::Plane {
                frame: geom::Frame::new(
                    o + Vec3::new(0.3, 0.0, 0.0),
                    Vec3::new(1.0, 0.0, tilt).normalize(),
                    Vec3::unit_y(),
                ),
            };
            let reach = Reach::fixture(o + Vec3::new(0.3, 0.2, 0.5), 1.0);
            let Ok(PlaneCylinderSection::TiltedEllipse(c)) =
                plane_cylinder_section(&cut, &cyl, &reach, band())
            else {
                panic!("x0 {x0} tilt {tilt:e}: not a tilted ellipse");
            };
            let e = c.conic().unwrap();
            let a = e.speed_hi();
            for side in [1.0, -1.0] {
                let x = 0.3 - 0.5 * tilt;
                let p = o + Vec3::new(x, side * (1.0 - x * x).sqrt(), 0.5);
                let t = e.param_in(p, (0.0, 0.0));
                let rho = resolution(&c, t - 1e-3, t + 1e-3).unwrap();
                let miss = e.point_at(t).distance(p);
                let allowance = 4.0 * u * (p - Point3::origin()).norm();
                assert!(
                    miss <= rho + allowance,
                    "x0 {x0} tilt {tilt:e} side {side}: the read back misses by {miss:e}, ρ \
                     {rho:e}"
                );
                if side > 0.0 {
                    assert!(
                        rho <= eps_over_k,
                        "x0 {x0} tilt {tilt:e}: the anchor's branch reads ρ {rho:e}"
                    );
                } else {
                    let tau = t.abs() + 1e-3;
                    assert!(
                        rho <= u * a * (128.0 + tau) * (1.0 + 1e-3),
                        "x0 {x0} tilt {tilt:e}: the mirror reads ρ {:.1} u·a",
                        rho / (u * a)
                    );
                }
            }
        }
    }
}
