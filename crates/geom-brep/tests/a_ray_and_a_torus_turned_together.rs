//! **A ray meets a torus alike after both are turned** by quarter turns
//! ([`geom_brep::curve_face::line_quadric::line_torus_roots`]).
//!
//! A quarter turn's matrix holds `cos(π/2)` as it rounds, 6e-17, so a ray
//! across the axis, turned with its torus, poses a quartic whose odd
//! coefficient is 1e-66 where it was zero. Its fourth power is under the
//! least `f64`, and says nothing of the roots.

#![allow(clippy::expect_used)]

use geom::Frame;
use geom_brep::curve_face::line_quadric::line_torus_roots;
use geom_brep::roots::Roots;
use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

/// **Every ray that meets the torus at rest meets it as many times, and
/// at the same places along it, after any three quarter turns.** Rays along each axis from the centre, from
/// inside the hole and from the tube's middle circle. Red where the
/// quartic's signs are poison once a product of its coefficients runs
/// under the least subnormal: the door then refuses a ray through the
/// centre after two turns.
#[test]
fn a_ray_crosses_a_torus_as_often_after_any_three_quarter_turns() {
    let axes = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ];
    let quarter = core::f64::consts::FRAC_PI_2;
    let turns: Vec<RigidMotion<f64>> = axes
        .iter()
        .flat_map(|&a| {
            [quarter, -quarter]
                .map(|t| RigidMotion::rotation(UnitVec3::squared(a), t).expect("a turn"))
        })
        .collect();
    let band = Band::linear(Tol::witness()).expect("a band");
    let centre = Point3::new(0.1, 0.2, 0.3);
    let starts = [
        centre,
        Point3::new(0.4, -0.2, 0.35),
        Point3::new(1.0, 0.2, 0.3),
    ];
    let crossings = |start: Point3<f64>, i: usize, seq: &[&RigidMotion<f64>]| {
        let moved = |f: Frame<f64>| seq.iter().fold(f, |f, m| f.moved(m));
        let torus = moved(Frame::new(centre, axes[2], axes[0]));
        let ray = moved(Frame::new(start, axes[i], axes[(i + 1) % 3]));
        let line = |f: Frame<f64>| geom::Line {
            origin: f.origin(),
            dir: f.axis_unit(),
        };
        line_torus_roots(line(ray), line(torus), 1.0, 0.25, band)
            .ok()
            .map(|roots| {
                let mut at = match roots {
                    Roots::Certified(found) => found.roots().to_vec(),
                    Roots::Miss => Vec::new(),
                    Roots::On(never) => match never {},
                };
                at.sort_by(f64::total_cmp);
                at
            })
    };
    let mut read = 0;
    for start in starts {
        for i in 0..3 {
            let Some(at_rest) = crossings(start, i, &[]) else {
                continue;
            };
            for k in 1..=3u32 {
                for code in 0..turns.len().pow(k) {
                    let seq: Vec<_> = (0..k)
                        .map(|j| &turns[code / turns.len().pow(j) % turns.len()])
                        .collect();
                    let turned = crossings(start, i, &seq);
                    assert!(
                        turned.as_ref().is_some_and(|turned| {
                            turned.len() == at_rest.len()
                                && turned
                                    .iter()
                                    .zip(&at_rest)
                                    .all(|(a, b)| (a - b).abs() <= 1e-12)
                        }),
                        "from {start:?} along axis {i}, turns {code} of {k}: {turned:?} for {at_rest:?}"
                    );
                    read += 1;
                }
            }
        }
    }
    assert_eq!(
        read,
        8 * (6 + 36 + 216),
        "every ray but one answers at rest"
    );
}
