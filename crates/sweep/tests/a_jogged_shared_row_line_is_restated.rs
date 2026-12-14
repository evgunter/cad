//! **A line joint stated as a shared row is restated when a motion
//! stretches its parameter.** A D swept along an L
//! (`sweep::path_sweep`) joins its straight right side's plane wall to
//! its cylinder wall along a line, stated as a row of both
//! (`Structural::SharedRow`). The body is turned step by step, 7 degrees
//! about `(1, 2, 3)`; at the first step whose image of a joint's
//! direction the door squares (`geom_core::UnitVec3::through_isometry`
//! answering `k ≠ 1`), the joint's parameter is stretched by `k`, so
//! each wall's row image is read on the new parameter: it is the old
//! image restated by `geom_brep::Pcurve::stretched(k)`, bit for bit, and
//! the finished body moves through its door.
//!
//! Mutant it reds: the map leaving the shared row's images unstretched
//! (each then reads at `k·t` the point the old one reads at `k·t`, not
//! at `t`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom::Curve3;
use geom_brep::{CurveSelector, EdgeDescription, Structural};
use geom_core::{Band, Point2, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{PathLeg, RevolveAxis, path_sweep};
use topo::Body;

/// Each line joint stated as a shared row: its edge, its direction,
/// and the row.
#[allow(clippy::type_complexity)]
fn shared_row_lines(
    body: &Body<f64>,
) -> Vec<(
    topo::EdgeKey,
    UnitVec3<f64>,
    (geom_brep::SurfacePair, geom_brep::SharedRow<f64>),
)> {
    body.edges()
        .filter_map(|(ek, e)| {
            let c = body
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)?;
            let Curve3::Line(line) = c.stored_carrier() else {
                return None;
            };
            let EdgeDescription::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(row)),
            } = c.description()
            else {
                return None;
            };
            Some((ek, line.dir, (*pair, row.clone())))
        })
        .collect()
}

#[test]
fn a_jogged_shared_row_line_is_restated() {
    let tol = Tol::witness();
    let p = |x: f64, y: f64| Point2::new(x, y);
    let d = bulge_loop(vec![
        (p(-0.5, -0.5), 0.0),
        (p(0.5, -0.5), 0.0),
        (p(0.5, 0.5), 0.0),
        (p(-0.5, 0.5), 1.0),
    ]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![d])
        .validate(tol)
        .unwrap();
    let swept = path_sweep::<f64>(
        &profile,
        &[
            PathLeg::Line { length: 2.0 },
            PathLeg::Turn {
                axis: RevolveAxis {
                    origin: p(3.0, 0.0),
                    dir: Vec2::new(0.0, 1.0),
                },
                angle: FRAC_PI_2,
            },
            PathLeg::Line { length: 2.0 },
        ],
        tol,
    )
    .unwrap_or_else(|e| panic!("the L builds: {e}"));
    let start = (*swept.body).clone();
    assert!(
        !shared_row_lines(&start).is_empty(),
        "the L has a line joint stated as a shared row"
    );
    let band = Band::linear(tol).unwrap();
    let axis = UnitVec3::new(Vec3::new(1.0, 2.0, 3.0), "the jog's axis", band).unwrap();
    let motion = RigidMotion::rotation(axis, 7f64.to_radians()).unwrap();
    let linear = motion.to_affine().linear;
    let mut body = start;
    for n in 1..=400 {
        let squared: Vec<_> = shared_row_lines(&body)
            .into_iter()
            .filter_map(|(ek, dir, row)| {
                let k = dir.through_isometry(linear).1;
                (k != 1.0).then_some((ek, k, row))
            })
            .collect();
        let next = topo::transform_rigid(&body, &motion)
            .unwrap_or_else(|e| panic!("step {n}: the L moves: {e:?}"));
        if squared.is_empty() {
            body = next;
            continue;
        }
        let moved_rows = shared_row_lines(&next);
        for (ek, k, (pair, row)) in squared {
            let (_, _, moved) = moved_rows
                .iter()
                .find(|(e, _, _)| *e == ek)
                .expect("the joint is still a shared row");
            let (moved_pair, moved) = moved;
            for key in pair.keys() {
                let (before, after) = (
                    row.image_on(pair, key).unwrap(),
                    moved.image_on(*moved_pair, key).unwrap(),
                );
                let restated = before.stretched(k).expect("a line's row image restates");
                assert_eq!(
                    format!("{after:?}"),
                    format!("{restated:?}"),
                    "step {n}: {ek:?}'s row on {key:?} is the old one read on the stretched parameter"
                );
                assert_ne!(
                    format!("{after:?}"),
                    format!("{before:?}"),
                    "step {n}: {ek:?}'s row on {key:?} moved with its parameter"
                );
            }
        }
        let finished = topo::finish(topo::Built::of(body.clone()), tol)
            .unwrap_or_else(|e| panic!("step {n}: the jogged L finishes: {e:?}"));
        topo::FinishedBody::moved_by(&finished, &topo::Isometry::Proper(motion), tol)
            .unwrap_or_else(|e| panic!("step {n}: the finished L moves through its door: {e:?}"));
        return;
    }
    panic!("no step of 400 squares a joint");
}
