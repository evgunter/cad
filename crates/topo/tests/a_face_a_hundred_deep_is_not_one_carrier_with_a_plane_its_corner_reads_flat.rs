//! **A face a hundred deep is not one carrier with a face its mid-side
//! corner reads flat against.**
//!
//! A slab's top face (`z = 1`) is 2 wide and 100 deep, with a vertex in
//! the middle of its side, the two edges of that side each 1 long (the
//! side is bent in by 1/100 there, so that the walls under it are two
//! faces and the top's corner is cut at a divider). A tool stands
//! cornered on that vertex, its bottom face in the plane along the side
//! through it, tilted `0.5ε` per unit of depth, either way.
//!
//! At the corner the two faces' tilt reads `0.5ε` over the corner's arm,
//! a Zero: nothing parts near the vertex. Over the two faces, the slab's
//! far side stands `50ε` off the tool's plane, and the face-pair door
//! reads them apart: that verdict is what this row is about.
//!
//! Red where the face-pair door reads the pair over the corner's arm:
//! the pair then reads one carrier, glues as a rest, and the ops lump the
//! slab's top with the tool's bottom.
//!
//! **What the ops return.** The tool's bottom lies within `0.25ε` of
//! the slab's top over its whole footprint, so the pose has an answer:
//! the tool rests on the slab. The glue door reads each face against the
//! other's record over that face alone (`[topo.one-record.kept]`): the
//! tool's bottom reads Zero against the slab's record, and the slab's top
//! reads `50ε` apart from the tool's, so the slab's record holds the pair
//! in every order and every op builds on it.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};
use topo::AtRestBody;
use topo::boolean::{PairVerdict, carrier_pair_decided};
use topo::test_support::{face_facing, finished, mapped_cube, prism};

/// How far the slab's side is bent in at its middle vertex. The same
/// bent slab stands in three files, each a row on a different door:
/// `splitting/parallel_face_rows.rs` (the split's mint),
/// `tests/a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs`
/// (the face-pair door) and
/// `tests/a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs`
/// (the split through its door).
const BEND: f64 = 0.01;

/// The slab and the tool cornered on its mid-side vertex, the tool's
/// bottom tilted `theta` per unit of depth off the slab's top.
fn slab_and_tool(theta: f64, tol: Tol) -> [AtRestBody<f64>; 2] {
    let profile = [
        (0.0, 0.0),
        (1.0, BEND),
        (2.0, 0.0),
        (2.0, 100.0),
        (0.0, 100.0),
    ];
    let slab = prism::<f64>(&profile, 1.0, tol).body;
    let corner = Point3::new(1.0, BEND, 1.0);
    let rise = |x: f64, y: f64| Vec3::new(x, y, theta * y);
    let tool = mapped_cube(
        move |u, v, w| {
            corner + rise(0.5, 0.5) * u + rise(-0.5, 0.5) * v + Vec3::new(0.0, 0.0, 1.0) * w
        },
        tol,
    );
    [
        finished("the slab", slab, tol),
        finished("the tool", tool, tol),
    ]
}

#[test]
fn a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    for k in [0.5, -0.5] {
        let [slab, tool] = slab_and_tool(k * band.zero(), tol);
        let label = format!("tilt {k}·ε per unit");
        let door = carrier_pair_decided(
            &slab,
            face_facing(&slab, 1.0),
            &tool,
            face_facing(&tool, -1.0),
            band,
        );
        assert!(
            matches!(door, Ok(Ok(PairVerdict::Apart(_)))),
            "{label}: over the two faces the door reads them apart: {door:?}"
        );
        // The tool rests on the slab, on the slab's record (module docs).
        for (op, out) in [
            ("slab ∪ tool", topo::union(&slab, &tool, tol)),
            ("tool ∪ slab", topo::union(&tool, &slab, tol)),
            ("slab ∩ tool", topo::intersect(&slab, &tool, tol)),
            ("slab ∖ tool", topo::subtract(&slab, &tool, tol)),
            ("tool ∖ slab", topo::subtract(&tool, &slab, tol)),
        ] {
            match &out {
                Ok(topo::BooleanResult::Body(bb)) => {
                    topo::validate_geometric(&bb.body, tol)
                        .unwrap_or_else(|e| panic!("{label}, {op}: tier 3: {e:?}"));
                    for (f, _) in bb.body.faces() {
                        if let Ok(geom::Surface::Plane { frame, .. }) = bb.body.face_surface(f) {
                            let n = frame.axis();
                            let at_the_top = (frame.origin().z - 1.0).abs() < 0.25;
                            assert!(
                                !at_the_top || n.z.abs() < 0.5 || n.y.abs() < 1e-14,
                                "{label}, {op}: a horizontal face on the slab's record, not the \
                                 tool's tilted one: {n:?}"
                            );
                        }
                    }
                }
                Ok(_) => {}
                Err(e) => panic!("{label}, {op}: the tool rests on the slab: {e:?}"),
            }
        }
    }
}
