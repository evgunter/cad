//! **A plane through a spline wall's pole** ([`super::pole_lines`]): an egg's
//! quarter and half walls, by planes that hold its axis, that touch it there
//! and that pass near it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};
use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use crate::intersect::SectionError;
use crate::pair_section::{
    ClassCarrier, ComponentShape, Components, NoCarrier, PairSection, SectionRead, SsiLane,
    pair_section,
};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The egg's meridian over one arc round the axis: a quarter turn, or half.
fn wall(half: bool) -> NurbsSurface<f64> {
    let arc: Vec<(f64, f64, f64)> = if half {
        let w = 1.0 / 3.0;
        vec![
            (1.0, 0.0, 1.0),
            (1.0, 2.0, w),
            (-1.0, 2.0, w),
            (-1.0, 0.0, 1.0),
        ]
    } else {
        vec![(1.0, 0.0, 1.0), (1.0, 1.0, FRAC_1_SQRT_2), (0.0, 1.0, 1.0)]
    };
    let meridian = [
        (0.0, -1.0, 1.0),
        (0.95, -1.0, 1.1),
        (1.0, 0.35, 0.9),
        (0.5, 1.3, 1.05),
        (0.0, 1.3, 1.0),
    ];
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for &(x, y, wa) in &arc {
        for (r, z, wm) in meridian {
            points.push(Point3::new(r * x + 0.0, r * y + 0.0, z));
            weights.push(wa * wm);
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    NurbsSurface::new(
        KnotVector::bezier(arc.len() - 1, (0.0, 1.0)).unwrap(),
        KnotVector::clamped(knots, 3).unwrap(),
        points,
        weights,
    )
    .unwrap()
}

fn section(
    net: NurbsSurface<f64>,
    at: Point3<f64>,
    normal: Vec3<f64>,
) -> Result<PairSection<f64>, SectionError> {
    let u = if normal.z.abs() < 0.9 {
        Vec3::unit_z()
    } else {
        Vec3::unit_x()
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(at, normal, u),
    };
    let wall = Surface::Nurbs(Arc::new(net));
    match pair_section(&plane, &wall, None, Some(SsiLane::marched()), band())? {
        SectionRead::Built(section) => Ok(section),
        SectionRead::Elsewhere(_) => panic!("a plane and a spline wall are the value's"),
    }
}

/// The plane through the axis at the azimuth `deg`.
fn through_the_axis(net: NurbsSurface<f64>, deg: f64) -> PairSection<f64> {
    let (s, c) = (deg / 90.0 * FRAC_PI_2).sin_cos();
    section(net, Point3::origin(), Vec3::new(-s, c, 0.0))
        .unwrap_or_else(|e| panic!("at {deg}: {e:?}"))
}

fn listed(section: &PairSection<f64>) -> &[crate::pair_section::SectionComponent<f64>] {
    let Components::Counted(listed) = section.components() else {
        panic!("the whole section is listed")
    };
    listed
}

/// **The section is the meridian at the plane's azimuth, whole**, on every
/// chart of the wall, and the poles alone where the plane passes beside the
/// wall. Red against: a cell read by the net's own control points, which reach
/// past it; the poles' rows read with the others, whose sine is `0/0`.
#[test]
fn a_plane_through_the_axis_meets_the_wall_in_its_meridian() {
    for (half, deg, lines) in [
        (false, 45.0, vec![45.0]),
        (false, 1.0, vec![1.0]),
        (false, 0.0, vec![0.0]),
        (false, 90.0, vec![90.0]),
        (false, 135.0, vec![]),
        (true, 30.0, vec![30.0]),
        (true, 90.0, vec![90.0]),
        (true, 0.0, vec![0.0, 180.0]),
    ] {
        for net in [wall(half), wall(half).transposed(), wall(half).reversed_v()] {
            let section = through_the_axis(net, deg);
            let found = listed(&section);
            if lines.is_empty() {
                assert_eq!(found.len(), 2, "the two poles");
                for c in found {
                    assert_eq!(c.shape, ComponentShape::Point);
                    assert!(matches!(
                        c.carrier,
                        ClassCarrier::Unminted(NoCarrier::Touch)
                    ));
                    let p = c.witness.unwrap();
                    assert!(p.x == 0.0 && p.y == 0.0, "{p:?}");
                }
                continue;
            }
            assert_eq!(found.len(), lines.len(), "at {deg}");
            for (c, want) in found.iter().zip(&lines) {
                let ClassCarrier::Fitted(carried) = &c.carrier else {
                    panic!("a line of the chart is carried")
                };
                let carried = carried.as_ref().as_ref().unwrap();
                let (lo, hi) = carried.span();
                for k in 0..=8 {
                    let p = carried.carrier().eval(lo + (hi - lo) * f64::from(k) / 8.0);
                    // The ends are the poles' own points.
                    if k == 0 || k == 8 {
                        assert!(
                            p.x == 0.0
                                && p.y == 0.0
                                && ((p.z + 1.0).abs() < 1e-15 || (p.z - 1.3).abs() < 1e-15),
                            "{p:?}"
                        );
                        continue;
                    }
                    let azimuth = geom_core::Real::atan2(p.y, p.x) / FRAC_PI_2 * 90.0;
                    assert!(
                        (azimuth.rem_euclid(360.0) - want).abs() < 1e-9,
                        "{azimuth} {want}"
                    );
                }
            }
        }
    }
}

/// **A plane through a pole that cuts no whole line refuses, and so does one
/// in band of a pole.** Red against: a cell with no line taken as clear of the
/// plane; a pole in band taken as on it.
#[test]
fn a_plane_that_meets_a_pole_any_other_way_refuses() {
    let top = Point3::new(0.0, 0.0, 1.3);
    let on = "the plane does not cut the wall along whole lines of its chart";
    for (what, at, normal, why) in [
        ("touches the pole", top, Vec3::unit_z(), on),
        ("leans through the pole", top, Vec3::new(0.6, 0.0, 0.8), on),
        (
            "is in band of both",
            Point3::new((band().zero() * band().escalate()).sqrt(), 0.0, 0.0),
            Vec3::unit_x(),
            "not decided clear of the plane",
        ),
    ] {
        let got = section(wall(false), at, normal);
        assert!(
            matches!(&got, Err(SectionError::Unaccounted { cause }) if cause.contains(why)),
            "{what}: {got:?}"
        );
    }
}

/// **A plane turned off a wall's side by an angle in the band refuses as
/// undecided**, though it holds the poles: beside the wall nothing says that it
/// is clear, and into it nothing says where. Red against a sine in band taken
/// for a wall that stands off.
#[test]
fn a_plane_beside_a_wall_in_band_of_its_side_is_undecided() {
    let turn = 1.5 * (band().zero() * band().escalate()).sqrt();
    // Beside the quarter wall, whose own side is at zero.
    let got = section(wall(false), Point3::origin(), Vec3::new(turn, 1.0, 0.0));
    assert!(
        matches!(&got, Err(SectionError::Escalated { .. })),
        "{got:?}"
    );
}

/// **A side of the wall in the plane to a rounding, or to a part of the band,
/// is the section**, either way the plane is turned off it. Red against the
/// first cut that reads: a quarter turn's far end runs along the plane, so a
/// whole cell shows no more than the plane's own turn, which the band holds.
#[test]
fn a_plane_turned_off_a_side_within_the_band_cuts_along_it() {
    for half in [false, true] {
        for by in [1e-17, 1e-15, 0.01 * band().zero(), 0.05 * band().zero()] {
            for turn in [by, -by] {
                let got = section(wall(half), Point3::origin(), Vec3::new(-turn, 1.0, 0.0));
                let got = got.unwrap_or_else(|e| panic!("{half} turned {turn:e}: {e:?}"));
                assert_eq!(listed(&got).len(), if half { 2 } else { 1 }, "{turn:e}");
            }
        }
    }
}

/// A wall whose weights are no product is not read as one.
#[test]
fn weights_that_do_not_factor_refuse() {
    let net = wall(false);
    let mut weights = net.weights().to_vec();
    weights[7] *= 1.01;
    let uneven = NurbsSurface::new(
        net.knot_values_u().clone(),
        net.knot_values_v().clone(),
        net.control().to_vec(),
        weights,
    )
    .unwrap();
    let (s, c) = (0.5 * FRAC_PI_2).sin_cos();
    let got = section(uneven, Point3::origin(), Vec3::new(-s, c, 0.0));
    assert!(
        matches!(got, Err(SectionError::Unaccounted { .. })),
        "{got:?}"
    );
}
