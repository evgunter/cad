//! **A cut through a bore's axis lands at every scalar.** The plainest
//! section of a bored plate is the plane through its axis and a vertex of
//! its rim, square to the wall there. The wedge between plane and wall is a
//! right angle on either side, so no reading of which side is the thin one
//! can matter (`[topo.split-face]`, `crates/topo/README.md`).
//!
//! Red at `Interval` where that side is asked of a cosine that is zero: its
//! enclosure turns the plane's normal by `[−1, 1]`, and the split refuses
//! under `split_knife_edge_side`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::interval::{iv, p2, p3, v3};
use geom_core::{Bounds, Interval, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};

/// The plate's corners and its bore's two vertices, each with its bulge.
const PLATE: [((f64, f64), f64); 4] = [
    ((-2.0, -2.0), 0.0),
    ((2.0, -2.0), 0.0),
    ((2.0, 2.0), 0.0),
    ((-2.0, 2.0), 0.0),
];
const BORE: [((f64, f64), f64); 2] = [((-0.5, 0.0), -1.0), ((0.5, 0.0), -1.0)];

/// Half the 4 × 4 × 1 plate less its bore of radius 0.5.
const HALF: f64 = 8.0 - std::f64::consts::PI / 8.0;

#[test]
fn a_cut_square_to_a_bores_wall_lands_at_f64() {
    let tol = Tol::witness();
    let loops = [&PLATE[..], &BORE[..]].map(|l| {
        bulge_loop(
            l.iter()
                .map(|&((x, y), b)| (Point2::new(x, y), b))
                .collect(),
        )
    });
    let profile = Profile::new(SketchPlane::xy(), loops.into())
        .validate(tol)
        .unwrap();
    let along = Extrusion::Distance {
        depth: 1.0,
        side: ExtrudeSide::Along,
    };
    let body = extrude(&profile, along, tol).unwrap().body;
    let body = sweep::test_support::finished("the plate", body, tol);
    for s in [1.0, -1.0] {
        let plane = topo::test_support::split_plane(
            Point3::new(0.5, 0.0, 0.0),
            Vec3::new(0.0, s, 0.0),
            tol,
        );
        let cut = topo::split(&body, &plane, tol).unwrap_or_else(|e| panic!("normal {s}: {e:?}"));
        for part in [&cut.above, &cut.below] {
            let part = part.body().expect("two halves");
            let v = topo::test_support::pinned_volume("a half", part, tol).volume;
            assert!((v - HALF).abs() <= 1e-9, "normal {s}: {v} against {HALF}");
        }
    }
}

#[test]
fn a_cut_square_to_a_bores_wall_lands_at_interval() {
    let tol = Tol::witness();
    let loops = [&PLATE[..], &BORE[..]]
        .map(|l| bulge_loop(l.iter().map(|&((x, y), b)| (p2(x, y), iv(b))).collect()));
    let profile = Profile::new(SketchPlane::<Interval>::xy(), loops.into())
        .validate(tol)
        .unwrap();
    let along = Extrusion::Distance {
        depth: iv(1.0),
        side: ExtrudeSide::Along,
    };
    let body = extrude(&profile, along, tol).unwrap().body;
    let body = sweep::test_support::finished("the plate", body, tol);
    for s in [1.0, -1.0] {
        let plane = topo::test_support::split_plane(p3(0.5, 0.0, 0.0), v3(0.0, s, 0.0), tol);
        let cut = topo::split(&body, &plane, tol).unwrap_or_else(|e| panic!("normal {s}: {e:?}"));
        for part in [&cut.above, &cut.below] {
            let v = topo::mass_properties(
                part.body().expect("two halves"),
                tol,
                topo::test_support::pinned_resolution(tol),
            )
            .unwrap()
            .met()
            .expect("the pinned resolution is met")
            .volume;
            assert!(
                v.lo() - 1e-12 <= HALF && HALF <= v.hi() + 1e-12,
                "normal {s}: [{}, {}] against {HALF}",
                v.lo(),
                v.hi()
            );
        }
    }
}
