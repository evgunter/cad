//! **The edge certificate admits its fitted chart image through the net
//! entry** (`geom_core::solved::admit_net`), and what comes back is what
//! the certificate bounded. The plane × NURBS incidence lane
//! (`plane_nurbs_incidence`) on the quarter-cylinder wall and the plane
//! through its `u = 0` ruling, with the ruling moved off the wall by `off`
//! along `x`, so only the wall side reads the move.
//!
//! - In band (`off` a quarter of ε) the lane certifies, and its limbs
//!   are the certificate's own: the incidence limbs read on the image
//!   the entry admits, the envelope at least the move.
//! - Off the wall (`off` a thousand ε) the lane refuses at a limb.
//!
//! Built with `PCERT_RADIAL_PAIR_MUTANT=net-entry-unchecked` (the image
//! admitted with its limbs read as zero, the certificate not run), both
//! rows go red at both scalars.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::test_support::upper;
use geom_core::{Band, Bounds, Certifies, Interval, Point3, Real, Tol, Vec3};

use super::{PlaneNurbsRefusal, Schedule, chart_image, entered_in_lane, plane_nurbs_incidence};

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the run's linear band")
}

fn eps() -> f64 {
    Tol::witness().get().eps
}

/// The rational quadratic quarter arc of the unit circle in `z = 0`,
/// ruled straight up one unit.
fn wall() -> NurbsSurface<f64> {
    let control = vec![
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 1.0),
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(1.0, 1.0, 1.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(0.0, 1.0, 1.0),
    ];
    let w = core::f64::consts::FRAC_1_SQRT_2;
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0, 1.0, w, w, 1.0, 1.0],
    )
    .unwrap()
}

/// The `y = 0` plane, through the wall's `u = 0` ruling.
fn plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    }
}

/// The ruling `(1 + off, 0, z)`, `z ∈ [0, 1]`.
fn ruling(off: f64) -> Curve3<f64> {
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![
                Point3::new(1.0 + off, 0.0, 0.0),
                Point3::new(1.0 + off, 0.0, 1.0),
            ],
            vec![1.0, 1.0],
        )
        .unwrap(),
    ))
}

/// The fixture at `T`, and what the lane answers for it.
struct Fixture<T: geom_core::Real> {
    carrier: Curve3<T>,
    plane: Surface<T>,
    wall: Surface<T>,
}

fn fixture<T: Certifies>(off: f64) -> Fixture<T> {
    let lift = |x: f64| T::from_f64(x);
    Fixture {
        carrier: ruling(off).map_scalar(geom_core::lift::Stated(lift)),
        plane: plane().map_scalar(geom_core::lift::Stated(lift)),
        wall: Surface::Nurbs(Arc::new(wall().map_scalar(lift))),
    }
}

/// Both rows at one concrete scalar `$t`: the lane's bound is spelled
/// at its own declaration, and a row needs only a scalar that meets it.
macro_rules! rows {
    ($t:ty, $in_band:ident, $off_the_wall:ident) => {
        #[test]
        fn $in_band() {
            type T = $t;
            let off = 0.25 * eps();
            let f = fixture::<T>(off);
            let params = (T::zero(), T::one());
            let got = plane_nurbs_incidence(&f.carrier, params, &f.plane, &f.wall, None, band())
                .unwrap_or_else(|e| panic!("at {}: a ruling in band certifies: {e:?}", T::NAME));
            // The certificate read by hand on the image the entry admits.
            let chart = f.wall.spline_chart().unwrap();
            let eval = |t| f.carrier.eval(t);
            let (domain, ends) = crate::carrier_net::carrier_span(&f.carrier, params);
            let image =
                chart_image(Schedule::new(&eval, domain, ends), chart, |_, _| Ok(())).unwrap();
            let (_, (on_locus, hull)) =
                geom_core::solved::admit_net(&image, entered_in_lane, |image| {
                    crate::ssi::certify::incidence_limbs(
                        &f.carrier,
                        params,
                        &[
                            crate::ssi::certify::IncidenceOperand::Analytic(&f.plane),
                            crate::ssi::certify::IncidenceOperand::Chart(chart, image),
                        ],
                        band(),
                        &mut crate::ssi::certify::Refused::default(),
                    )
                    .map_err(super::refusal)
                })
                .unwrap()
                .into_parts();
            assert!(
                got.hull_sup.same_value(hull) && got.on_locus_max.same_value(on_locus),
                "at {}: the lane's limbs are the certificate's on the admitted image: \
                 ({:?}, {:?}) vs ({on_locus:?}, {hull:?})",
                T::NAME,
                got.on_locus_max,
                got.hull_sup
            );
            assert!(
                got.hull_sup.hi() >= 0.5 * off,
                "at {}: the envelope bounds the move of {off:e} m: {:?}",
                T::NAME,
                got.hull_sup
            );
        }

        #[test]
        fn $off_the_wall() {
            type T = $t;
            let off = 1e3 * eps();
            let f = fixture::<T>(off);
            let params = (T::zero(), T::one());
            match plane_nurbs_incidence(&f.carrier, params, &f.plane, &f.wall, None, band()) {
                Err(PlaneNurbsRefusal::Limb { margin, .. }) => assert!(
                    upper(margin) >= 0.5 * off,
                    "at {}: the measured miss: {:e}",
                    T::NAME,
                    upper(margin)
                ),
                other => panic!(
                    "at {}: a ruling {off:e} m off the wall refuses at a limb: {other:?}",
                    T::NAME
                ),
            }
        }
    };
}

rows!(
    f64,
    in_band_the_lanes_limbs_are_the_admitted_images_certificate_at_f64,
    off_the_wall_the_lane_refuses_at_f64
);
rows!(
    Interval,
    in_band_the_lanes_limbs_are_the_admitted_images_certificate_at_interval,
    off_the_wall_the_lane_refuses_at_interval
);
