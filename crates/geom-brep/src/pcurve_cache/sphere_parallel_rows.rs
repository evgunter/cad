//! **A parallel's image on a sphere or a spheroid is read at the circle's
//! own point** ([`super::PoledChart::parallel_point`]): on a ball it
//! stands as far off the circle as the circle does off the ball, beside a
//! pole as at the equator, and on a spheroid farther by its radii's ratio.

use super::{
    Channel, Derivation, EnvelopeTerms, Pcurve, PcurveCache, PcurveCertifyError, carrier_harmonic,
    chart_pcurve, incidence,
};
use crate::admission_family_rows::{floor, read};
use crate::pcurve_cache::HeldEnds as _;
use geom::{Curve3, Surface};
use geom_core::predicate::Band;
use geom_core::tolerance::Tol;
use geom_core::{Interval, Point3, Real, Vec3};
use std::f64::consts::{FRAC_PI_2, TAU};
use test_utils::admission::{Draw, Reading};

/// A ball, and spheroids flat and tall: the polar radius over the
/// equatorial.
const POLAR: [f64; 3] = [1.0, 0.4, 2.0];

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The surface of equatorial radius `r` whose polar radius is `polar`
/// times it, and the circle of radius `rho` about its axis, on it at the
/// height `side` is on and then moved `over` along the axis outward; the
/// circle turns the way `turn` does.
fn parallel(
    frame: geom::Frame<f64>,
    (r, polar): (f64, f64),
    rho: f64,
    (side, turn): (f64, f64),
    over: f64,
) -> (Surface<f64>, Curve3<f64>) {
    let tol = Tol::witness();
    let surface = if polar.to_bits() == 1.0_f64.to_bits() {
        Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(r, tol),
        }
    } else {
        Surface::Spheroid {
            frame,
            radii: geom::SpheroidRadii::fixture(r, r * polar, tol),
        }
    };
    let ratio = rho / r;
    let height = polar * r * ((1.0 - ratio) * (1.0 + ratio)).sqrt() + over;
    let circle = Curve3::circle(
        frame.origin() + frame.axis() * (side * height),
        frame.axis() * turn,
        geom_core::Size::fixture(rho),
        frame.u_ref(),
    );
    (surface, circle)
}

/// A frame on no world axis, its origin off the world's.
fn tilted() -> geom::Frame<f64> {
    let axis = Vec3::new(0.48, 0.6, 0.64);
    geom::Frame::new(
        Point3::new(13.7, -41.3, 77.1),
        axis,
        axis.orthonormal_basis().0,
    )
}

/// The arm's whole bound, its upper end.
fn envelope<T: geom_core::Decide + geom_core::CertifiedEnclosure>(
    surface: &Surface<T>,
    circle: &Curve3<T>,
    beta: i32,
) -> f64 {
    let mut terms = EnvelopeTerms::new();
    incidence(
        carrier_harmonic(circle).unwrap(),
        surface,
        Derivation::SphereParallel { beta },
        T::one(),
        &mut terms,
    );
    terms.total().hi()
}

/// **The parallel's bound holds the floor at every latitude**, on balls
/// and spheroids of radii up to a hundred to one either way, at the corners
/// of the box the session-box door admits and anywhere in it, for parallels
/// from the equator down to a ten-millionth of the radius. *Breaks if* the
/// latitude is read off the height alone, below a tenth of the radius.
#[test]
fn a_parallels_miss_holds_the_floor_at_every_latitude() {
    let iv = |x: f64| <Interval as Real>::from_f64(x);
    let shapes = [(1.0, 1.0), (0.01, 0.4), (0.4, 2.5), (2.5, 100.0)];
    for (flat, tall) in shapes {
        for (least, most) in [(0.1, 1.0), (1e-3, 0.1), (1e-7, 1e-3)] {
            read(
                &format!("sphere_parallel, polar {flat} to {tall}, from {least:e}"),
                |rng| [rng.log_uniform(1e-3, 2e2), 0.0, 0.0],
                |[r, _, _]| [2.0 * r, 2.0 * r],
                |d: &Draw| {
                    // The ratios, log-uniform, off the draw's second
                    // direction, which a parallel has no use for.
                    let between = |lo: f64, hi: f64, t: f64| lo * libm::pow(hi / lo, t.abs());
                    let polar = between(flat, tall, d.b[0]);
                    let ratio = between(least, most, d.b[1]).min(0.999_999);
                    let axis = Vec3::new(d.a[0], d.a[1], d.a[2]);
                    let frame = geom::Frame::new(
                        Point3::new(d.p[0], d.p[1], d.p[2]),
                        axis,
                        axis.orthonormal_basis().0,
                    );
                    // The longer radius is the draw's.
                    let (r, turn) = (d.lengths[0] / polar.max(1.0), d.cs.1.signum());
                    let (surface, circle) =
                        parallel(frame, (r, polar), ratio * r, (d.cs.0.signum(), turn), 0.0);
                    let beta = if turn < 0.0 { -1 } else { 1 };
                    let value = envelope(&surface, &circle, beta);
                    let hi = envelope(
                        &surface.fixture_at(geom_core::lift::Stated(iv)),
                        &circle.fixture_at(geom_core::lift::Stated(iv)),
                        beta,
                    );
                    // The sup is held from above: `hi` is its upper end.
                    vec![Reading {
                        value,
                        lo: value.min(hi),
                        hi,
                    }]
                },
            );
        }
    }
}

/// **The arm reads its exact pose**: on a ball of radius 10 a circle of
/// radius 4 at height 3, whose point is 5 from the centre, images at
/// radius 8 and height 6, a miss of 5; a still circle of radius a quarter
/// at height 9 images at the pole, 1 and its own radius off. At `f64` and at `Interval`, above and below.
/// *Breaks if* the stretch, the lift or the still circle's pole moves.
#[test]
fn a_parallels_miss_reads_its_exact_pose() {
    let tol = Tol::witness();
    let iv = |x: f64| <Interval as Real>::from_f64(x);
    let ball = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(10.0, tol),
    };
    for side in [1.0, -1.0] {
        for (rho, h, beta, want) in [(4.0, 3.0, 1, 5.0_f64), (0.25, 9.0, 0, 1.25)] {
            let circle = Curve3::circle(
                Point3::new(0.0, 0.0, side * h),
                Vec3::unit_z(),
                geom_core::Size::fixture(rho),
                Vec3::unit_x(),
            );
            let at_f64 = envelope(&ball, &circle, beta);
            let at_interval = envelope(
                &ball.fixture_at(geom_core::lift::Stated(iv)),
                &circle.fixture_at(geom_core::lift::Stated(iv)),
                beta,
            );
            assert_eq!(at_f64.to_bits(), want.to_bits(), "f64, winding {beta}");
            assert!(
                at_interval >= want && at_interval <= want + 1e-12,
                "Interval, winding {beta}: {at_interval:e} for {want}"
            );
        }
    }
}

/// **The arm's exact pose on a spheroid**: radii 40 and 12.5, a circle of
/// radius 12 at height 5, whose squashed point is 20 from the centre,
/// images at radius 24 and height 10, a miss of 13. *Breaks if* the height
/// is squashed twice, or not at all.
#[test]
fn a_parallels_miss_reads_its_exact_pose_on_a_spheroid() {
    let surface = Surface::Spheroid {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radii: geom::SpheroidRadii::fixture(40.0, 12.5, Tol::witness()),
    };
    for side in [1.0, -1.0] {
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, side * 5.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(12.0),
            Vec3::unit_x(),
        );
        let read = envelope(&surface, &circle, 1);
        assert!((read - 13.0).abs() <= 1e-13, "{read:e}");
    }
}

/// **A parallel half an ε off its surface along the axis has an image
/// within ε of it, however near the pole**, on balls and on spheroids up
/// to two to one; at the smaller radii the move puts its centre past the
/// pole. Each certifies over its whole turn. On a longer spheroid the
/// image can stand more than ε off such a circle
/// ([`super::PoledChart::parallel_point`]'s *Not yet*). *Breaks if* the
/// latitude is read off the height alone.
#[test]
fn a_parallel_within_the_band_images_within_it_at_every_latitude() {
    let band = band();
    for polar in POLAR {
        for (r, rhos) in [
            (1.0, [0.5, 0.1, 1e-3, 1e-5]),
            (100.0, [50.0, 1e-1, 1e-2, 1e-4]),
            (800.0, [400.0, 1e-1, 1e-2, 1e-4]),
        ] {
            // The ball of 800 m on a tall spheroid's axis leaves the box.
            let r = if polar > 1.0 { r / polar } else { r };
            for (rho, side) in rhos.into_iter().flat_map(|x| [(x, 1.0), (x, -1.0)]) {
                // A circle whose turn is not past the band is a point.
                let rho = f64::max(rho, 20.0 * band.escalate());
                for over in [0.0, 0.5 * band.zero(), -0.5 * band.zero()] {
                    let (surface, circle) = parallel(tilted(), (r, polar), rho, (side, 1.0), over);
                    let what = format!("polar {polar}, R {r}, ρ {rho:e}, side {side}, {over:e}");
                    let image = chart_pcurve(&circle, &surface, band)
                        .unwrap_or_else(|e| panic!("{what}: no image: {e:?}"));
                    let held =
                        PcurveCache::certify(image.clone(), 0.0, TAU, &circle, &surface, band)
                            .unwrap_or_else(|e| panic!("{what}: refused: {e:?}"));
                    assert!(held.certificate().envelope <= band.zero(), "{what}");
                    let uv = image.eval(0.0);
                    let miss = (surface.eval(uv.x, uv.y) - circle.eval(0.0)).norm();
                    assert!(miss <= band.zero(), "{what}: the image stands {miss:e} off");
                }
            }
        }
    }
}

/// **A circle within the band of a pole is a point, and no edge has an
/// image there**: its winding decides Zero and its image is the pole
/// itself, whatever its centre's height within the band, and a whole turn
/// of it is no length, so check 2 refuses the edge.
#[test]
fn a_circle_within_the_band_of_a_pole_is_no_edge() {
    let band = band();
    for polar in POLAR {
        for side in [1.0, -1.0] {
            for over in [0.0, 0.5 * band.zero(), -0.5 * band.zero()] {
                let rho = 0.1 * band.zero();
                let (surface, circle) = parallel(tilted(), (1.0, polar), rho, (side, 1.0), over);
                let image = chart_pcurve(&circle, &surface, band).unwrap();
                let Pcurve::Harmonic {
                    u: Channel::Angle { winding: 0, .. },
                    v: Channel::Angle { phase, winding: 0 },
                } = image
                else {
                    panic!("a still image: {image:?}")
                };
                assert_eq!(phase.to_bits(), (side * FRAC_PI_2).to_bits());
                let refused = PcurveCache::certify(image, 0.0, TAU, &circle, &surface, band);
                assert!(
                    matches!(refused, Err(PcurveCertifyError::IntervalNotForward)),
                    "{refused:?}"
                );
            }
        }
    }
}
