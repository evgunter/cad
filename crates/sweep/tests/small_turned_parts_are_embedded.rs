//! **A turned part is embedded at any size, in any pose, and cut to a
//! wedge**: ordinary bodies of revolution from a millimetre to a metre,
//! each edge that leaves a face it meets asked its rest
//! (`docs/DESIGN.md` `[topology.tiers]`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

/// A profile's corners, `(x, y, bulge)`, at a size of one.
type Corners = &'static [(f64, f64, f64)];

/// A disc bored through and countersunk: a cone's seat running into the
/// cylinder of its bore.
const COUNTERSUNK: Corners = &[
    (0.1, 0.0, 0.0),
    (1.0, 0.0, 0.0),
    (1.0, 0.3, 0.0),
    (0.2, 0.3, 0.0),
    (0.1, 0.2, 0.0),
];

/// A cylinder with a cone for a tip.
const TIPPED: Corners = &[
    (0.0, 0.0, 0.0),
    (0.5, 0.0, 0.0),
    (0.5, 0.4, 0.0),
    (0.0, 1.0, 0.0),
];

/// An arc past a half turn, both ends on the axis: an apple's sheet, whose
/// circle runs on past the axis at either end.
const APPLE: Corners = &[(0.0, 0.0, 1.5), (0.0, 1.0, 0.0)];

/// A stemmed cup whose rim turns in on an arc centred past the axis.
const GOBLET: Corners = &[
    (0.0, 0.0, 0.0),
    (0.3, 0.0, 0.0),
    (0.3, 0.05, 0.0),
    (0.05, 0.1, 0.0),
    (0.05, 0.5, 0.3),
    (0.4, 1.0, 0.0),
    (0.35, 1.0, -0.25),
    (0.0, 0.55, 0.0),
];

/// As built, or turned by `0.37·i` about an axis of its own for each `i`.
fn pose(i: u8) -> Option<RigidMotion<f64>> {
    let a = f64::from(i);
    (i > 0).then(|| {
        RigidMotion::rotation_about_normalized_axis(
            Point3::origin(),
            Vec3::new((1.7 * a).sin(), (2.9 * a).cos(), (0.6 * a).sin() + 0.1).normalize(),
            0.37 * a,
        )
        .unwrap()
    })
}

/// The profile at `size`, revolved by `turn` and posed, asked whether every
/// face meets every other where it should alone.
fn asked(profile: Corners, size: f64, turn: Revolution<f64>, at: u8) -> Embedding {
    let tol = Tol::witness();
    let corners = profile
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x * size, y * size), bulge))
        .collect();
    let mut body = revolved_about_y(corners, turn, tol);
    if let Some(motion) = pose(at) {
        body = topo::transform_rigid(&body, &motion).unwrap();
    }
    let body = topo::finish(topo::Built::of(body), tol).unwrap();
    let faces = body.faces().map(|(k, _)| k).collect();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let band = Band::linear(tol).unwrap();
    embedded(&body.geometric(), faces, band, budgets).verdict
}

fn each_is_embedded(profile: Corners, sizes: &[f64], turn: Revolution<f64>, poses: &[u8]) {
    for &size in sizes {
        for &at in poses {
            let read = asked(profile, size, turn, at);
            assert!(
                matches!(read, Embedding::Embedded),
                "{size} m across, pose {at}: {read:?}"
            );
        }
    }
}

/// Red where a face's cell is cut across the wider of its chart's two
/// spans: on a cone or a cylinder that is an angle against a length, so the
/// cells of a part this small are cut round its axis alone.
#[test]
fn a_countersunk_disc_is_embedded_at_every_size() {
    each_is_embedded(
        COUNTERSUNK,
        &[0.001, 0.01, 1.0],
        Revolution::Full,
        &[0, 1, 3],
    );
}

/// Red as the countersunk disc's row is.
#[test]
fn a_cylinder_with_a_cone_tip_is_embedded_at_every_size() {
    each_is_embedded(TIPPED, &[0.001, 0.005, 1.0], Revolution::Full, &[0, 1, 3]);
}

/// Red where the foot of a point beside the axis is taken on the arc of the
/// sheet's circle past its apex, a point of the other sheet: the station's
/// own check panics.
#[test]
fn a_wedge_that_holds_an_apple_sheet_is_embedded() {
    for turn in [1.0, 4.0] {
        each_is_embedded(APPLE, &[0.01, 1.0], Revolution::Partial(turn), &[0, 1]);
    }
}

/// Red as the apple's row is.
#[test]
fn a_goblet_cut_to_a_wedge_is_embedded() {
    each_is_embedded(GOBLET, &[1.0], Revolution::Partial(1.0), &[0, 1]);
}
