//! **A thin cut along a narrow cove's edge lands.** A bar
//! 1 long with a cove of radius 0.05 along it, 0.01 rad wide (a wall
//! 5e-4 across), cut along the cove's edge by a plane leaning off the wall
//! there by `1e3·ε`. The wedge is read over the wall's run, 5e-4, on one
//! side and over the reach along the edge, 1, on the other. The halves are
//! summed against the bar's exact volume, and each passes tier 3
//! (`[topo.split-face]`, `crates/topo/README.md`).
//!
//! Red where the two readings refuse one another
//! (`split_knife_edge_straddle`), though the cut's halves pass tier 3.
//! Only the one normal is asked: on the other the join refuses. Asked at
//! 1e-9 alone: at 1e-6 the reduction refuses under `enters_material`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};

const RADIUS: f64 = 0.05;
const SPAN: f64 = 0.01;
/// The bar's half-width, and its thickness behind the cove.
const WIDE: f64 = 0.2;

#[test]
fn a_cut_along_a_narrow_coves_edge_lands() {
    let tol = Tol::witness();
    if tol.eps() != 1e-9 {
        return;
    }
    let (px, py) = (RADIUS * (SPAN / 2.0).cos(), RADIUS * (SPAN / 2.0).sin());
    let bar = [
        ((px, -WIDE), 0.0),
        ((px + WIDE, -WIDE), 0.0),
        ((px + WIDE, WIDE), 0.0),
        ((px, WIDE), 0.0),
        ((px, py), -(SPAN / 4.0).tan()),
        ((px, -py), 0.0),
    ];
    let bar = bulge_loop(
        bar.iter()
            .map(|&((x, y), b)| (Point2::new(x, y), b))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![bar])
        .validate(tol)
        .unwrap();
    let along = Extrusion::Distance {
        depth: 1.0,
        side: ExtrudeSide::Along,
    };
    let body = extrude(&profile, along, tol).unwrap().body;
    let body = sweep::test_support::finished("the bar", body, tol);
    // The bar is a rectangle and the cove's circular segment.
    let segment = 0.5 * RADIUS * RADIUS * (SPAN - SPAN.sin());
    let whole = 2.0 * WIDE * WIDE - segment;
    let turned = std::f64::consts::FRAC_PI_2 - SPAN / 2.0 + 1e3 * tol.eps();
    let normal = Vec3::new(turned.sin(), -turned.cos(), 0.0);
    let plane = topo::test_support::split_plane(Point3::new(px, -py, 0.0), normal, tol);
    let cut = topo::split(&body, &plane, tol).unwrap_or_else(|e| panic!("{e:?}"));
    let volumes = [&cut.above, &cut.below].map(|part| {
        let part = part.body().expect("two halves");
        topo::validate_geometric(part, tol).unwrap_or_else(|e| panic!("{e:?}"));
        topo::test_support::pinned_volume("a half", part, tol).volume
    });
    assert!(
        (volumes[0] + volumes[1] - whole).abs() <= 1e-9,
        "{volumes:?} against {whole}"
    );
}
