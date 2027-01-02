//! **A cut along a narrow cove's edge, within the band of it, is a knife
//! edge.** A bar 1 long with a cove of radius 0.05 along it, 0.01 rad wide
//! (a wall 5e-4 across), cut along the cove's edge by a plane leaning off
//! the wall there by `1e3·ε`. Across the wall the two part by `ε/2` at the
//! most, so they are tangent as far as the band tells, though along the
//! edge the wall is 1 long: a wedge opens across its edge and not along
//! it, over the narrower face's run (`[topo.split-face]`,
//! `crates/topo/README.md`).
//!
//! The refusal is `KnifeEdge` under either normal, by the reading from
//! above and the one from below alike. Red, as two halves or as the band's
//! refusal (`topo::SplitKnifeRead::Straddle`), where either lever counts the
//! wall's run along the edge. Leant by 0.3 the wedge is a corner, and the
//! cut lands. At 1e-6 the cove's own bow, 3ε off its chord, is in the band
//! at its far edge, so only the second cut is asked there.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};

const RADIUS: f64 = 0.05;
const SPAN: f64 = 0.01;
/// The bar's half-width, and its thickness behind the cove.
const WIDE: f64 = 0.2;

#[test]
fn a_cut_along_a_narrow_coves_edge_is_a_knife_edge() {
    let tol = Tol::witness();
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
        slide: None,
    };
    let body = extrude(&profile, along, tol).unwrap().body;
    let body = sweep::test_support::finished("the bar", body, tol);
    let cut = |lean: f64, side: f64| {
        let turned = std::f64::consts::FRAC_PI_2 - SPAN / 2.0 + lean;
        let normal = Vec3::new(turned.sin(), -turned.cos(), 0.0) * side;
        let plane = topo::test_support::split_plane(Point3::new(px, -py, 0.0), normal, tol);
        topo::split(&body, &plane, tol)
    };
    let bowed = tol.eps() < 1e-6;
    if !bowed {
        test_utils::vacuity::clause_not_asked(
            "a cut along a narrow cove's edge",
            "it is a knife edge",
            "the cove's wall bows under the band off its chord at this ε",
        );
    }
    for side in [1.0, -1.0].into_iter().filter(|_| bowed) {
        let got = cut(1e3 * tol.eps(), side);
        assert!(
            got.as_ref().is_err_and(|e| e.knife_edge().is_some()),
            "normal {side}: {got:?}"
        );
    }
    // The bar is a rectangle and the cove's circular segment.
    let segment = 0.5 * RADIUS * RADIUS * (SPAN - SPAN.sin());
    let whole = 2.0 * WIDE * WIDE - segment;
    for side in [1.0, -1.0] {
        let parts = cut(0.3, side).unwrap_or_else(|e| panic!("normal {side}: {e:?}"));
        let volumes = [&parts.above, &parts.below].map(|part| {
            let part = part.body().expect("two halves");
            topo::test_support::pinned_volume("a half", part, tol).volume
        });
        assert!(
            (volumes[0] + volumes[1] - whole).abs() <= 1e-9,
            "normal {side}: {volumes:?} against {whole}"
        );
    }
}
