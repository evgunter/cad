//! **The writers take only a mesh each of whose solids bounds a region**
//! (`crates/mesh/README.md` `[mesh.boundary]`), on the bodies thinner
//! than δ that `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`
//! names: refused at a coarse δ, naming it, and written at a fine one.
//! And solids are read apart, so solids that touch or overlap are written
//! as they are.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use mesh::{BoundaryFailure, FacePatch, Mesh, read_bounds, tessellate};
use profile::{Profile, SketchPlane};
use slotmap::KeyData;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, FaceKey, SolidKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The unit-radius ball, less a rod along z through its centre of
/// radius `r`.
fn bored(ball: f64, r: f64) -> AtRestBody<f64> {
    let ball = topo::test_support::finished(
        "the ball",
        sweep::test_support::ball_poled_y(ball, Vec3::new(0.0, 0.0, 0.0), tol()),
        tol(),
    );
    let rod = rod(r, -2.0, 4.0);
    topo::subtract(&ball, &rod, tol())
        .expect("the rod subtracts")
        .body()
        .expect("a body is left")
        .body
        .clone()
}

/// A rod of radius `r` along z, from `z0` for `depth`.
fn rod(r: f64, z0: f64, depth: f64) -> AtRestBody<f64> {
    let circle = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let section = Profile::new(plane, vec![circle.into()])
        .validate(tol())
        .unwrap();
    extrude(
        &section,
        Extrusion::Distance {
            depth,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body
}

/// Tessellated at `delta`, then written: the read's refusal, or the
/// file's length.
fn export(body: &AtRestBody<f64>, delta: f64) -> Result<usize, mesh::Unbounded> {
    let mesh = tessellate(body, delta, tol()).expect("tessellates");
    let bounds = read_bounds(&mesh)?;
    let mut out = Vec::new();
    stl::write_binary(&bounds, &stl::BinaryOptions::default(), &mut out).expect("writes");
    Ok(out.len())
}

/// Refused at `delta`, naming it: the faces' meshes cross, and beside
/// the crossing points wind `winding`.
fn refused_crossing(body: &AtRestBody<f64>, delta: f64, winding: i64, what: &str) {
    match export(body, delta) {
        Err(refusal) => {
            assert_eq!(refusal.chordal, delta, "{what}: it names δ");
            assert!(
                matches!(refusal.failure, BoundaryFailure::Winding { winding: w, .. } if w == winding),
                "{what}: the faces' meshes cross, and inside the crossing it winds {winding}: \
                 {refusal}"
            );
            assert!(
                refusal
                    .to_string()
                    .ends_with("; a finer δ may separate the faces"),
                "{what}: {refusal}"
            );
        }
        Ok(_) => panic!("{what}: written, though its faces' meshes cross"),
    }
}

/// **The ball bored to a wall 0.05 thick**: at δ 1 its outer face's
/// chords and its bore's cross (the mesh's signed volume is still
/// positive), at δ 0.005 they are apart.
#[test]
fn a_bored_ball_is_written_only_at_a_delta_that_parts_its_faces() {
    let body = bored(1.05, 1.0);
    refused_crossing(&body, 1.0, -1, "δ 1");
    assert!(export(&body, 5e-3).is_ok(), "δ 0.005 parts the faces");
}

/// **The ball's equatorial ring outside a rod**, 0.2 tall and 0.005
/// thick: refused at δ 0.1, written at δ 0.001.
#[test]
fn a_thin_ring_is_written_only_at_a_delta_that_parts_its_faces() {
    let body = bored(1.0, (1.0f64 - 0.1 * 0.1).sqrt());
    refused_crossing(&body, 0.1, -1, "δ 0.1");
    assert!(export(&body, 1e-3).is_ok(), "δ 0.001 parts the faces");
}

/// **Solids are read apart**: two boxes, each its own solid, one
/// overlapping the other and a third touching it along an edge, are
/// written as they are, every triangle of each.
#[test]
fn solids_that_touch_or_overlap_are_written_as_they_are() {
    let mut positions = Vec::new();
    let mut patches = Vec::new();
    for (k, lo) in [[0.0, 0.0, 0.0], [0.5, 0.5, 0.5], [1.0, -1.0, 0.0]]
        .iter()
        .enumerate()
    {
        let base = u32::try_from(positions.len()).unwrap();
        for i in 0..8 {
            positions.push(Point3::new(
                lo[0] + f64::from(i & 1),
                lo[1] + f64::from((i >> 1) & 1),
                lo[2] + f64::from((i >> 2) & 1),
            ));
        }
        let n = u64::try_from(k).unwrap() + 1;
        patches.push(FacePatch {
            face: FaceKey::from(KeyData::from_ffi(n)),
            solid: SolidKey::from(KeyData::from_ffi(n)),
            triangles: [
                [0, 2, 1],
                [1, 2, 3],
                [4, 5, 6],
                [5, 7, 6],
                [0, 1, 4],
                [1, 5, 4],
                [2, 6, 3],
                [3, 6, 7],
                [0, 4, 2],
                [2, 4, 6],
                [1, 3, 5],
                [3, 7, 5],
            ]
            .map(|t| t.map(|v| base + v))
            .to_vec(),
        });
    }
    let mesh = Mesh {
        positions,
        patches,
        boundaries: Vec::new(),
        chordal: 1.0,
    };
    let bounds = read_bounds(&mesh).expect("each box bounds a region");
    let mut out = Vec::new();
    stl::write_binary(&bounds, &stl::BinaryOptions::default(), &mut out).unwrap();
    assert_eq!(out.len(), 84 + 50 * 36, "every triangle of the three");
    // The same boxes as one solid: the overlap winds 2.
    let mut one = mesh.clone();
    for p in &mut one.patches {
        p.solid = SolidKey::from(KeyData::from_ffi(1));
    }
    assert!(
        matches!(
            read_bounds(&one).map_err(|e| e.failure),
            Err(BoundaryFailure::Winding { winding: 2, .. })
        ),
        "one solid of three boxes crosses itself"
    );
}

/// **A rod through a ball-shaped cavity**, 0.01 of air between them at
/// the equator: the box, less the unit ball, with a rod of radius 0.99
/// along z through it, one solid. Its two faces are material on both
/// sides of a thin gap, so where their meshes cross at a coarse δ the
/// overlap winds 2; at δ 0.003 they are apart.
#[test]
fn a_rod_in_a_cavity_is_written_only_at_a_delta_that_parts_its_faces() {
    let ball = topo::test_support::finished(
        "the ball",
        sweep::test_support::ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), tol()),
        tol(),
    );
    let brick = topo::test_support::finished(
        "the box",
        sweep::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (-1.5, 1.5), tol()),
        tol(),
    );
    let cavity = topo::subtract(&brick, &ball, tol())
        .expect("the ball subtracts")
        .body()
        .expect("the box is left")
        .body
        .clone();
    let body = topo::union(&cavity, &rod(0.99, -1.5, 3.0), tol())
        .expect("the rod unites")
        .body()
        .expect("a body")
        .body
        .clone();
    assert_eq!(body.solids().count(), 1, "the rod joins the box: one solid");
    refused_crossing(&body, 0.1, 2, "δ 0.1");
    assert!(export(&body, 3e-3).is_ok(), "δ 0.003 parts the faces");
}
