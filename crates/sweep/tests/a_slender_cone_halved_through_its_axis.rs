//! **A slightly tapered round body cut in half through its axis builds.**
//! The cutting plane holds the cone's apex, so the wall's section is two
//! rulings, and the apex stands as far off as the body is slender: a
//! thousand kilometres for a tenth of a millimetre over ten metres. Each
//! ruling's edge stores a point of its line, which the session-box door
//! asks: held at the apex it refuses the body, and held where the cut is
//! it does not (`geom_brep::PlaneConeSection`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{brick, finished, try_revolved_about_y_at};

/// The frustum about `y` from radius `radius` at `y = 0` to `radius −
/// taper` at `y = height`.
fn vessel(radius: f64, taper: f64, height: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let body = try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(radius, 0.0), 0.0),
            (Point2::new(radius - taper, height), 0.0),
            (Point2::new(0.0, height), 0.0),
        ],
        Revolution::Full,
        tol,
    )
    .expect("the vessel revolves");
    finished("the vessel", body, tol)
}

/// `topo::intersect` or `topo::subtract`.
type Op = fn(
    &topo::AtRestBody<f64>,
    &topo::AtRestBody<f64>,
    Tol,
) -> Result<topo::BooleanResult<f64>, topo::BooleanError>;

/// `op` of the vessel and a brick on one side of a plane through its axis
/// is a finished body of half its volume.
fn halves((radius, taper, height): (f64, f64, f64), op: Op) {
    let tol = Tol::witness();
    let whole = vessel(radius, taper, height, tol);
    let side = 2.0 * radius + 1.0;
    let half = brick::<f64>((0.0, side), (-1.0, height + 1.0), (-side, side), tol);
    let cut = op(&whole, &finished("the half space's brick", half, tol), tol)
        .unwrap_or_else(|e| panic!("the cut builds: {e}"));
    let body = &cut.body().expect("the cut leaves a body").body;
    assert_eq!(topo::validate_geometric(body, tol), Ok(()));
    let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    let (top, sum) = (radius - taper, 2.0 * radius - taper);
    let want = core::f64::consts::PI * height * (sum * sum - radius * top) / 6.0;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-9 * want.max(1.0),
        "volume {} ± {}, want {want}",
        read.volume,
        read.volume_pad
    );
}

/// The vessels, `(radius, taper, height)`, the apex `radius·height/taper`
/// off: 1,000 km for the first two, past the 731 km the door reads at ε =
/// 1e-9, and 1,250 m for the column, past the 1,002 m it reads at the least
/// ε. There the first two's walls, whole, are past the box already.
const TANK: (f64, f64, f64) = (10.0, 1e-4, 10.0);
const TUBE: (f64, f64, f64) = (1.0, 1e-5, 10.0);
const COLUMN: (f64, f64, f64) = (0.5, 2e-3, 5.0);

/// Whether the run's box holds the wall of a vessel whose apex is 1,000 km
/// off.
fn reads_the_tank() -> bool {
    test_utils::eps_row(Tol::witness().eps()) != "least"
}

/// [`reads_the_tank`], where the tube's taper is also decided: at 1e-6 it
/// is inside the band.
fn reads_the_tube() -> bool {
    test_utils::eps_row(Tol::witness().eps()) == "1e-9"
}

/// *Breaks if* a plane through a cone's apex stores its rulings there.
#[test]
fn a_tank_meets_half_a_space() {
    if reads_the_tank() {
        halves(TANK, topo::intersect);
    }
}

/// *Breaks if* as [`a_tank_meets_half_a_space`].
#[test]
fn a_tank_less_half_a_space() {
    if reads_the_tank() {
        halves(TANK, topo::subtract);
    }
}

/// *Breaks if* as [`a_tank_meets_half_a_space`].
#[test]
fn a_tube_meets_half_a_space() {
    if reads_the_tube() {
        halves(TUBE, topo::intersect);
    }
}

/// *Breaks if* as [`a_tank_meets_half_a_space`].
#[test]
fn a_tube_less_half_a_space() {
    if reads_the_tube() {
        halves(TUBE, topo::subtract);
    }
}

/// *Breaks if* as [`a_tank_meets_half_a_space`], at the least ε.
#[test]
fn a_column_meets_half_a_space() {
    halves(COLUMN, topo::intersect);
}

/// *Breaks if* as [`a_tank_meets_half_a_space`], at the least ε.
#[test]
fn a_column_less_half_a_space() {
    halves(COLUMN, topo::subtract);
}
