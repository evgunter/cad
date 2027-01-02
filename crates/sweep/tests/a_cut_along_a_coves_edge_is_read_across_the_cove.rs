//! **The run of a wedge is across its edge, and not along it.** A cove of
//! radius 1 along a bar 1 long, cut along the cove's edge by a plane that
//! leans off the wall there by 0.8·ε over a tenth of the cove's width. The
//! cove is cut back to that tenth at both of the bar's ends, so that each
//! rim at the edge lies on the plane. Across the whole cove the wedge opens
//! by 8·ε, in the band, though the wall's bow stands its far side well off
//! the plane, and the bar is 1 long (`[topo.split-face]`,
//! `crates/topo/README.md`).
//!
//! The cut refuses in the wedge's reading. Red, as two halves with a wedge
//! of 8·ε between them, where the run counts the way along the edge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};

const DEEP: f64 = 0.6;

fn prism(outline: &[((f64, f64), f64)], depth: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let outline = outline.iter().map(|&((x, y), b)| (Point2::new(x, y), b));
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(outline.collect())]);
    let along = Extrusion::Distance {
        depth,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let body = extrude(&profile.validate(tol).unwrap(), along, tol).unwrap();
    sweep::test_support::finished("a prism", body.body, tol)
}

fn raised(body: &topo::AtRestBody<f64>, z: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let up = Affine3::translation(Vec3::unit_z() * z);
    let up = geom_core::test_support::rigid(&up, tol);
    let body = topo::transform_rigid(body, &up).expect("moved along z");
    sweep::test_support::finished("moved", body, tol)
}

fn less(
    body: &topo::AtRestBody<f64>,
    tool: &topo::AtRestBody<f64>,
    tol: Tol,
) -> topo::AtRestBody<f64> {
    let topo::BooleanResult::Body(body) = topo::subtract(body, tool, tol).unwrap() else {
        panic!("the tool cuts the body");
    };
    body.body
}

#[test]
fn a_cut_along_a_coves_edge_is_read_across_the_cove() {
    let tol = Tol::witness();
    // The bow over the rim left, `rim²/2`, is 2·Kε.
    let rim = (4.0 * 10.0 * tol.eps()).sqrt();
    let wide = 10.0 * rim;
    let (px, py) = ((wide / 2.0).cos(), (wide / 2.0).sin());
    let bar = [
        ((px, -DEEP), 0.0),
        ((px + DEEP, -DEEP), 0.0),
        ((px + DEEP, DEEP), 0.0),
        ((px, DEEP), 0.0),
        ((px, py), -(wide / 4.0).tan()),
        ((px, -py), 0.0),
    ];
    let mut body = prism(&bar, 1.0, tol);
    let past = (rim - wide / 2.0).sin();
    let corners = [(-0.2, past), (2.0, past), (2.0, 2.0), (-0.2, 2.0)];
    let block = prism(&corners.map(|c| (c, 0.0)), 0.75, tol);
    for z in [0.75, -0.5] {
        body = less(&body, &raised(&block, z, tol), tol);
    }
    let p = Point3::new(px, -py, 1.0);
    for lean in [0.8, -0.8] {
        let turned = lean * tol.eps() / rim - wide / 2.0;
        for s in [1.0, -1.0] {
            let normal = Vec3::new(turned.cos(), turned.sin(), 0.0) * s;
            let plane = topo::test_support::split_plane(p, normal, tol);
            let got = topo::split(&body, &plane, tol).expect_err("the wedge is in band");
            let got = format!("{got:?}");
            assert!(
                got.contains("WedgeRead::Wedge"),
                "leant {lean}, normal {s}: {got:.400}"
            );
        }
    }
}
