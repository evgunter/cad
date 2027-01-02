//! **The edge certificates admit their fitted chart images through the
//! net entry** (`geom_core::solved::admit_net`), and what comes back is
//! what the certificate bounded. The quarter-cylinder wall and the `y = 0`
//! plane through its `u = 0` ruling, with the ruling moved off the wall by
//! `off` along `x`, so only the wall side reads the move. The pair lane
//! reads a diagonal between two flat patches crossing along it,
//! the flat wall `z = 0` and the vertical wall through its off-iso
//! diagonal, the diagonal lifted `off` off the flat wall.
//!
//! - In band (`off` a quarter of ε) each lane certifies, and the envelope
//!   it reports bounds the move: the incidence lane
//!   (`plane_nurbs_incidence`), the residual lane (`plane_nurbs_limbs`,
//!   through `limbs_on`) and the pair lane
//!   (`nurbs_pair_limbs`, both images entered together).
//! - Off the wall (`off` a thousand ε) the wall has no image of the
//!   ruling, so the incidence lane refuses at the image's stop, off the
//!   wall at the distance it measured (`carrier_image`), before any net
//!   is entered.
//!
//! - The number that a lane certifies on a wall is the envelope of the
//!   pcurve row the mint admits there, bit for bit (C2, C4).
//!
//! Built with `PCERT_RADIAL_PAIR_MUTANT=net-entry-unchecked` (the
//! incidence lane admits its image with its limbs read as zero, the
//! certificate not run), the incidence rows go red at both scalars; with
//! `pair-enters-one-image` (the pair lane enters chart A's image for
//! both charts), the pair rows go red at both scalars.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Certifies, Interval, Point3, Real, Tol, Vec3};

use super::{
    EXACT_TUBE_PROVED, ExactRim, PlaneNurbsRefusal, nurbs_pair_limbs, plane_nurbs_incidence,
    plane_nurbs_limbs, tube_about_admitted,
};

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

/// A flat bilinear NURBS patch through four corners, rows then columns.
fn patch(corners: [(f64, f64, f64); 4]) -> NurbsSurface<f64> {
    let unit = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(
        unit(),
        unit(),
        corners.map(|(x, y, z)| Point3::new(x, y, z)).to_vec(),
        vec![1.0; 4],
    )
    .unwrap()
}

/// The pair lane's two charts and its carrier: the flat wall `z = 0`
/// over `[0, 1]²` and the vertical wall through its off-iso diagonal,
/// with the diagonal lifted `off` along `z`, off the flat wall alone
/// (`tests/spline_pair_any_carrier.rs`'s certifying pair).
fn pair_charts(off: f64) -> (NurbsSurface<f64>, NurbsSurface<f64>, Curve3<f64>) {
    let flat = |x, y| (x, y, 0.0);
    let at = |t: f64, z| (0.1 + 0.6 * t, 0.1 + 0.8 * t, z);
    (
        patch([
            flat(0.0, 0.0),
            flat(0.0, 1.0),
            flat(1.0, 0.0),
            flat(1.0, 1.0),
        ]),
        patch([at(-0.1, -0.5), at(-0.1, 0.5), at(1.1, -0.5), at(1.1, 0.5)]),
        Curve3::line(
            Point3::new(0.1, 0.1, off),
            geom::stated_direction(Vec3::new(0.6, 0.8, 0.0)),
        ),
    )
}

/// The diagonal's span the residual and pair rows read: a short one, so
/// the tube's boxes are few.
const SPAN: [f64; 2] = [0.4, 0.6];

/// The vertical plane through the pair's diagonal: the residual lane's
/// partner against the flat wall.
fn diagonal_plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.1, 0.1, 0.0),
            Vec3::new(0.8, -0.6, 0.0),
            Vec3::new(0.6, 0.8, 0.0),
        ),
    }
}

/// The fixture at `T`, and what the lane answers for it.
struct Fixture<T: geom_core::Real> {
    carrier: Curve3<T>,
    plane: Surface<T>,
    wall: Surface<T>,
    pair: (NurbsSurface<T>, NurbsSurface<T>, Curve3<T>),
    diagonal_plane: Surface<T>,
}

fn fixture<T: Certifies>(off: f64) -> Fixture<T> {
    let lift = |x: f64| T::from_f64(x);
    Fixture {
        carrier: ruling(off).fixture_at(geom_core::lift::Stated(lift)),
        plane: plane().fixture_at(geom_core::lift::Stated(lift)),
        wall: Surface::Nurbs(Arc::new(wall().fixture_at(lift))),
        diagonal_plane: diagonal_plane().fixture_at(geom_core::lift::Stated(lift)),
        pair: {
            let (a, b, carrier) = pair_charts(off);
            (
                a.fixture_at(lift),
                b.fixture_at(lift),
                carrier.fixture_at(geom_core::lift::Stated(lift)),
            )
        },
    }
}

/// The envelope of the pcurve row the mint's general lane admits for
/// `$carrier` over `$span` on `$wall`, at the concrete scalar `$t`.
macro_rules! envelope {
    ($t:ty, $carrier:expr, $span:expr, $wall:expr) => {
        crate::FittedLane::<$t>::certified()
            .general_image(
                $carrier,
                $span.map(<$t>::from_f64).into(),
                &Surface::Nurbs(Arc::new($wall.clone())),
                band(),
            )
            .unwrap_or_else(|e| panic!("at {}: the wall's row certifies: {e:?}", <$t>::NAME))
            .certificate()
            .envelope
    };
}

/// The rows at one concrete scalar `$t`: each lane's bound is spelled at
/// its own declaration, and a row needs only a scalar that meets it.
macro_rules! rows {
    ($t:ty, $incidence:ident, $residual:ident, $pair:ident, $off_the_wall:ident) => {
        #[test]
        fn $incidence() {
            type T = $t;
            let off = 0.25 * eps();
            let f = fixture::<T>(off);
            let got = plane_nurbs_incidence(
                &f.carrier,
                (T::zero(), T::one()),
                &f.plane,
                &f.wall,
                None,
                band(),
            )
            .unwrap_or_else(|e| panic!("at {}: a ruling in band certifies: {e:?}", T::NAME));
            assert!(
                got.hull_sup.hi() >= 0.5 * off && got.hull_sup.hi() <= band().zero(),
                "at {}: the incidence lane's envelope bounds the move of {off:e} m within \
                 the band: {:?}",
                T::NAME,
                got.hull_sup
            );
        }

        #[test]
        fn $residual() {
            type T = $t;
            let off = 0.25 * eps();
            let f = fixture::<T>(off);
            let got = plane_nurbs_limbs(
                &f.pair.2,
                SPAN.map(T::from_f64).into(),
                &f.diagonal_plane,
                &f.pair.0,
                fixture_lever(T::one()),
                band(),
            )
            .unwrap_or_else(|e| panic!("at {}: a diagonal in band certifies: {e:?}", T::NAME));
            // The diagonal lies in its plane, whose own bound is a rounding.
            assert_eq!(
                got.hull_sup.to_bits(),
                envelope!(T, &f.pair.2, SPAN, &f.pair.0).to_bits(),
                "at {}: the residual lane certifies its wall's row",
                T::NAME
            );
            assert!(
                got.hull_sup.hi() >= 0.5 * off && got.hull_sup.hi() <= band().zero(),
                "at {}: the residual lane's envelope bounds the move of {off:e} m within \
                 the band: {:?}",
                T::NAME,
                got.hull_sup
            );
        }

        #[test]
        fn $pair() {
            type T = $t;
            let off = 0.25 * eps();
            let f = fixture::<T>(off);
            let got = nurbs_pair_limbs(
                &f.pair.2,
                SPAN.map(T::from_f64).into(),
                &f.pair.0,
                &f.pair.1,
                fixture_lever(T::one()),
                band(),
            )
            .unwrap_or_else(|e| {
                panic!(
                    "at {}: a ruling in band of both charts certifies: {e:?}",
                    T::NAME
                )
            });
            let rows = [&f.pair.0, &f.pair.1].map(|wall| envelope!(T, &f.pair.2, SPAN, wall));
            assert_eq!(
                got.hull_sup.to_bits(),
                rows[0].max(rows[1]).to_bits(),
                "at {}: the pair lane certifies its two walls' rows, {rows:?}",
                T::NAME
            );
            assert!(
                got.hull_sup.hi() >= 0.5 * off && got.hull_sup.hi() <= band().zero(),
                "at {}: the pair lane's envelope bounds the move of {off:e} m within the \
                 band: {:?}",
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
                Err(PlaneNurbsRefusal::WallImage(crate::WallImageStop::OffWall {
                    distance,
                    ..
                })) => assert!(
                    distance >= 0.5 * off,
                    "at {}: the measured distance: {distance:e}",
                    T::NAME,
                ),
                other => panic!(
                    "at {}: a ruling {off:e} m off the wall has no image on it: {other:?}",
                    T::NAME
                ),
            }
        }
    };
}

rows!(
    f64,
    in_band_the_incidence_lanes_envelope_bounds_the_move_at_f64,
    in_band_the_residual_lanes_envelope_bounds_the_move_at_f64,
    in_band_the_pair_lanes_envelope_bounds_the_move_at_f64,
    off_the_wall_the_lane_refuses_at_f64
);
rows!(
    Interval,
    in_band_the_incidence_lanes_envelope_bounds_the_move_at_interval,
    in_band_the_residual_lanes_envelope_bounds_the_move_at_interval,
    in_band_the_pair_lanes_envelope_bounds_the_move_at_interval,
    off_the_wall_the_lane_refuses_at_interval
);

/// **A pair's tube proved about an exact chart's polyline is refused by
/// name**, on either chart, and a pair whose charts both read their fitted
/// images passes: the pair lane's last check, at its own level with
/// hand-built readings (no carrier reaches it: an exact image is a
/// boundary row, and the tube refuses along it). Red where the refusal is
/// dropped. The row pins the helper, not its call: `pair_limbs`'
/// wiring of `tube_about_admitted` is unpinned, since no carrier reaches
/// the arm, so no row can drive the lane to it.
#[test]
fn a_tube_about_an_exact_charts_polyline_is_refused_by_name() {
    let exact = || Some(ExactRim::Certified(()));
    let fitted = || Some(ExactRim::<()>::Refused(None, None));
    for (what, pair) in [
        ("chart A exact", [exact(), None]),
        ("chart B exact", [fitted(), exact()]),
        ("both exact", [exact(), exact()]),
    ] {
        assert!(
            matches!(
                tube_about_admitted([&pair[0], &pair[1]]),
                Err(PlaneNurbsRefusal::Unsupported { what }) if what == EXACT_TUBE_PROVED
            ),
            "{what}: a tube about an exact image's polyline bounds no admitted net"
        );
    }
    for (what, pair) in [
        ("no circle", [None, None]),
        ("both fitted", [fitted(), Some(ExactRim::InBand)]),
    ] {
        assert!(
            tube_about_admitted([&pair[0], &pair[1]]).is_ok(),
            "{what}: the tube is about the admitted nets"
        );
    }
}
