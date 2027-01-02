//! **A block that stands inside a disc with an edge at the one vertex of
//! its closed rims** (`crates/topo/README.md` C7). The block's two faces
//! there run on, past their own trims, across the rim's far side, so the
//! rim is whole as its two ends are read against them: each leaves the
//! vertex to the side it stands on there, and every op is its closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{PI, TAU};

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::test_support::{finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanError, BooleanResult};

use crate::common::differential::every_op_both_orders;

fn tol() -> Tol {
    Tol::witness()
}

fn prism(name: &str, outline: ProfileLoop<f64>, (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let profile = Profile::new(sketch_at(z0), vec![outline])
        .validate(tol())
        .unwrap();
    let along = Extrusion::Distance {
        depth: z1 - z0,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let made = extrude(&profile, along, tol()).unwrap();
    finished(name, made.body.into_body(), tol())
}

/// The unit disc over `[0, 1]`, each rim one closed edge with its vertex
/// at azimuth `at`.
fn disc(at: f64) -> AtRestBody<f64> {
    let outline = profile::RawLoop::new([(
        Point2::new(at.cos(), at.sin()),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: TAU,
        }),
    )]);
    prism("the disc", outline, (0.0, 1.0))
}

/// The disc less the block touches itself along the block's edge at the
/// vertex, so it refuses at rest; every other op builds.
#[test]
fn a_block_in_a_discs_corner_builds_at_its_closed_forms() {
    const SIDE: f64 = 0.1;
    let (z, height) = ((0.4, 1.5), 0.6);
    let mut wrong = Vec::new();
    for at in [0.0f64, 0.77] {
        let disc = disc(at);
        for lean in [10.0f64, 40.0, 70.0] {
            // The block's first side leaves the vertex `lean` degrees off
            // the rim's tangent there, into the disc.
            let (s, c) = (at + PI / 2.0 + lean.to_radians()).sin_cos();
            let corner = |x: f64, y: f64| {
                let (x, y) = (SIDE * x, SIDE * y);
                Point2::new(at.cos() + x * c - y * s, at.sin() + x * s + y * c)
            };
            let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let outline = bulge_loop(corners.map(|(x, y)| (corner(x, y), 0.0)).to_vec());
            let block = prism("the block", outline, z);
            let volumes = (PI, SIDE * SIDE * (z.1 - z.0), SIDE * SIDE * height);
            for (op, got, want) in every_op_both_orders(&disc, &block, volumes, tol()) {
                let right = match &got {
                    Ok(BooleanResult::Body(made)) => {
                        let read = topo::test_support::pinned_volume("made", &made.body, tol());
                        op != "A ∖ B" && (read.volume - want).abs() < 1e-9 * want
                    }
                    Err(BooleanError::CoincidentWedges { .. }) => op == "A ∖ B",
                    _ => false,
                };
                if !right {
                    wrong.push(format!("at {at}, lean {lean}, {op}: {:?}", got.err()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 36: {wrong:#?}", wrong.len());
}
