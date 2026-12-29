//! **What clears comes into the band from an end alone**: a shape-1 search
//! over spline curves with their control heights at the scale of the band,
//! half of them with a foot that is level or falls a little, each against a
//! fine sample. A point within a zero of the plane has a way to an end of the
//! curve that stays within three, and no point is more than a zero below. The
//! cells that each way of clearing is met by are written out in
//! `super::stands_on::rows`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::stands_on::rows::{band, bezier, clears, slope_over};
use geom::{Frame, Surface};
use geom_core::{Tol, Vec3};

test_utils::gated_to![
    "crates/topo/src/census/stands_on.rs",
    "crates/topo/src/spline_trim.rs",
];

#[test]
fn a_curve_that_clears_is_in_the_band_beside_its_ends_alone() {
    let heights = [-0.95, 0.95, 0.0, 5.0, 11.5, 40.0, 200.0, -30.0];
    let steps = [0.0, 0.0, -0.1, 0.1, 4.0, 4.0, 40.0];
    let mut draws = test_utils::fuzz::start("stands_on::a_curve_that_clears");
    for draw in 0..test_utils::fuzz::scaled(200) {
        let p = 3 + draws.below(4);
        let mut at = 0.0;
        let zeros: Vec<f64> = (0..=p)
            .map(|i| {
                if draw % 2 == 0 {
                    return heights[draws.below(heights.len())];
                }
                if i > 0 {
                    at += steps[draws.below(steps.len())];
                }
                at
            })
            .collect();
        let c = bezier(&zeros);
        // An end below the plane is the vertex's to refuse.
        if zeros[0] < -1.0 || zeros[p] < -1.0 || !clears(&c, (0.0, 1.0)) {
            continue;
        }
        let sample: Vec<f64> = (0..=1000)
            .map(|k| c.eval(f64::from(k) / 1e3).z / band().zero())
            .collect();
        let near = |part: &[f64]| part.iter().all(|&h| h <= 3.0 + 1e-6);
        for (k, &h) in sample.iter().enumerate() {
            assert!(
                h >= -1.0 - 1e-6,
                "{zeros:?}: {h} at {k} of 1000; {}",
                test_utils::fuzz::replay()
            );
            assert!(
                h > 1.0 || near(&sample[..=k]) || near(&sample[k..]),
                "{zeros:?}: in the band at {k} of 1000, off its ends; {}",
                test_utils::fuzz::replay()
            );
        }
    }
}

/// **No point of a carrier near the plane is on less of a slope than is told**
/// ([`super::stands_on::climbs`]): each closed form against a grid over the
/// part of the surface that a face has, the surface at any lean and the plane
/// at any level.
#[test]
fn no_point_near_the_plane_is_less_steep_than_is_told() {
    let tol = Tol::witness();
    let mut draws = test_utils::fuzz::start("stands_on::no_point_near_the_plane");
    let mut steep = [0; 8];
    for draw in 0..test_utils::fuzz::scaled(400) {
        let mut at = |lo, hi| draws.range(lo, hi);
        let lean = [0.0, at(0.0, 3.2), at(0.0, 0.3)][draw / 8 % 3];
        let (sin, cos) = lean.sin_cos();
        let turned = at(0.0, 6.3);
        let axis = Vec3::new(sin, 0.0, cos);
        let (across, side) = (Vec3::new(cos, 0.0, -sin), Vec3::unit_y());
        let seam = across * turned.cos() + side * turned.sin();
        let frame = Frame::new(geom_core::Point3::origin(), axis, seam);
        let radius = |r| geom::Radius::fixture(r, tol);
        let (r, q) = (at(0.3, 2.0), at(0.3, 2.0));
        let (lo, length) = (at(-1.0, 1.0), at(0.1, 2.0));
        let kind = draw % 8;
        let surface = match kind {
            0 => Surface::Plane { frame },
            1 => Surface::Cylinder {
                frame,
                radius: radius(r),
            },
            2 => Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::fixture(r + 2.0, q, tol),
            },
            3 => Surface::Sphere {
                frame,
                radius: radius(r),
            },
            4 => Surface::Spheroid {
                frame,
                radii: geom::SpheroidRadii::fixture(r, q + 2.0, tol),
            },
            5 => {
                let slope = geom::ConeSlope::fixture(at(0.05, 2.0));
                Surface::Cone(geom::Cone::at_circle(frame, radius(r), slope))
            }
            6 => Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(r + q, r, tol),
            },
            _ => Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(-q * r / 2.1, r, tol),
            },
        };
        const N: i32 = 32;
        let part = |i: i32| f64::from(i) / f64::from(N);
        let turn = core::f64::consts::TAU;
        let v = |i: i32| match kind {
            0 | 1 | 2 | 5 => lo + length * part(i),
            3 | 4 => (part(i) - 0.5) * 3.1,
            6 => turn * part(i),
            // The lemon's sheet ends at its two apexes.
            _ => (part(i) * 2.0 - 1.0) * (q / 2.1).acos() * 0.99,
        };
        let u = |i: i32| if kind == 0 { part(i) } else { turn * part(i) };
        let grid: Vec<_> = (0..=N)
            .flat_map(|i| (0..=N).map(move |j| (i, j)))
            .map(|(i, j)| (surface.eval(u(i), v(j)), surface.normal(u(i), v(j))))
            .collect();
        let level = at(-1.5, 1.5);
        let near = at(0.01, 0.2);
        let range = |from: geom_core::Point3<f64>, along: Vec3<f64>| {
            let reach = grid.iter().map(|&(p, _)| (p - from).dot(along));
            reach.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), t| {
                (l.min(t), h.max(t))
            })
        };
        let told = slope_over(&surface, level, near, range);
        let seen = (grid.iter())
            .filter(|(p, n)| (p.z - level).abs() <= near && n.z.is_finite())
            .map(|(_, n)| (1.0 - n.z * n.z).max(0.0).sqrt())
            .fold(f64::INFINITY, f64::min);
        assert!(
            told <= seen + 1e-9,
            "{surface:?} at {level}, near {near}: told {told}, seen {seen}; {}",
            test_utils::fuzz::replay()
        );
        if seen.is_finite() && told > 0.45 {
            steep[kind] += 1;
        }
    }
    // A plane at a lean drawn over a turn is seldom steep and met by the grid.
    let curved = &steep[1..];
    assert!(curved.iter().all(|&n| n > 0), "told steep: {steep:?}");
}
