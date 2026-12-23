//! Two poses a coaxial cone × cylinder reading over the region's window answers
//! against the section it is asked for. Both are RED at PR 9984's head.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::shared::tol::band;
use geom::Surface;
use geom_brep::{Components, ExtentBall, SectionRead};
use geom_core::{Point3, Vec3};

fn pair(half_angle: f64, r: f64, off: f64) -> (Surface<f64>, Surface<f64>) {
    let frame = |y: f64| geom::Frame::new(Point3::new(0.0, y, 0.0), Vec3::unit_x(), Vec3::unit_y());
    (
        Surface::Cone {
            frame: frame(0.0),
            half_angle: geom::HalfAngle::fixture(half_angle),
        },
        Surface::Cylinder {
            frame: frame(off),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        },
    )
}
fn listed(pair: &(Surface<f64>, Surface<f64>), region: ExtentBall<f64>) -> Result<usize, String> {
    match geom_brep::pair_section(
        &pair.0,
        &pair.1,
        Some(region),
        None::<geom_core::NoLane>,
        band(),
    ) {
        Ok(SectionRead::Built(s)) => match s.components() {
            Components::Counted(list) => Ok(list.len()),
            other => Err(format!("{other:?}")),
        },
        other => Err(format!("{other:?}")),
    }
}

/// The region holds the `+½` circle well inside it and ends five zeros short
/// of the mirror nappe's station, where no operand need reach.
#[test]
fn an_in_band_mirror_station_does_not_refuse_the_reached_circle() {
    let radius = 1.0 - 5.0 * band().zero();
    let got = listed(
        &pair(core::f64::consts::FRAC_PI_4, 0.5, 0.0),
        ExtentBall::fixture(Point3::new(0.5, 0.0, 0.0), radius),
    );
    assert!(
        matches!(got, Ok(1 | 2)),
        "the reached circle is listed, got {got:?}"
    );
}

/// A narrow cone whose axis passes `0.8` of the zero band off the wall's: the
/// two surfaces meet at stations `0.8·cot α` zeros either side of the minted
/// circle's, so a region clear of the circle's plane can hold a point of both.
#[test]
fn a_region_holding_a_point_of_both_surfaces_lists_a_circle() {
    let (alpha, r) = (1e-3_f64, 0.1);
    let off = 0.8 * band().zero();
    let pair = pair(alpha, r, off);
    // The cone's points toward `side·y`, where its radius is `r + side·off`:
    // before the minted circle's plane on one side, past it on the other.
    let deep = 0.5 * off / alpha.tan();
    assert!(deep > 20.0 * band().escalate());
    for side in [1.0, -1.0] {
        let radius = r + side * off;
        let on_both = Point3::new(radius / alpha.tan(), side * radius, 0.0);
        for s in [&pair.0, &pair.1] {
            assert!(geom_brep::implicit_residual(s, on_both).abs() < 1e-3 * band().zero());
        }
        let region = ExtentBall::fixture(on_both + Vec3::new(side * (1.0 - deep), 0.0, 0.0), 1.0);
        let got = listed(&pair, region);
        assert!(
            matches!(got, Ok(1 | 2)),
            "side {side}, {:.0} zeros inside the region: got {got:?}",
            deep / band().zero()
        );
    }
}

/// A tilt that carries the axes through each other at one end of the window
/// parts them by their sum at the other, whichever end that is. Green at the
/// head; RED where `separation_swing` reads one end alone, which no other row
/// catches (the greatest read at `hi` alone, or at `lo` alone).
#[test]
fn the_swing_reads_both_ends_of_the_window() {
    let zero = band().zero();
    for theta in [0.95 * zero, -0.95 * zero] {
        for side in [1.0, -1.0] {
            let (cone, _) = pair(0.5_f64.atan(), 0.45, 0.0);
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.3 * zero, 0.0),
                    Vec3::new(side * theta.cos(), side * theta.sin(), 0.0),
                    Vec3::unit_z(),
                ),
                radius: geom::Radius::fixture(0.45, geom_core::Tol::witness()),
            };
            let got = listed(&(cone, wall), ExtentBall::fixture(Point3::origin(), 1.0));
            assert!(
                matches!(&got, Err(e) if e.contains("coc_coaxial")),
                "theta {theta:e}: 1.25 zeros at an end, got {got:?}"
            );
        }
    }
}
