//! **A tool on a face a hundred deep glues, where the pair reading over
//! both faces reads it apart.**
//!
//! A slab's top face (`z = 1`) is 2 wide and 100 deep, with a vertex in
//! the middle of its side, the two edges of that side each 1 long (the
//! side is bent in by 1/100 there, so that the walls under it are two
//! faces and the top's corner is cut at a divider). A tool stands
//! cornered on that vertex, its bottom face in the plane along the side
//! through it, tilted `0.5ε` per unit of depth, either way.
//!
//! Two readings of "these faces are one carrier" stand side by side
//! here (`work/oneround/two-readings-of-one-carrier-stand-side-by-side.md`):
//!
//! - **The pair reading** (`boolean::carrier_pair_decided`, over one ball
//!   round both faces): the slab's far side stands `50ε` off the tool's
//!   plane, and it reads the pair apart.
//! - **The glue door's rule** (`[topo.one-record.kept]`, each face read
//!   against the other's record over that face alone): the tool's bottom
//!   lies within `0.25ε` of the slab's top over its whole footprint and
//!   reads Zero against the slab's record, while the slab's top reads
//!   `50ε` apart from the tool's. So the slab's record holds the pair in
//!   every order: the door glues it as a rest, and the tool rests on the
//!   slab.
//!
//! Every op builds, at its closed form: the slab is `199.99` (`200`
//! less the bend's notch), the tool `0.5`; `∪ = 200.49`, `∩` empty,
//! `slab ∖ tool = 199.99`, `tool ∖ slab = 0.5`, and no face at the top
//! wears the tool's tilted record. Red where the door stops gluing the
//! pair, or glues it on the tool's record.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};
use topo::AtRestBody;
use topo::boolean::{PairVerdict, carrier_pair_decided};
use topo::test_support::{face_facing, finished, mapped_cube, prism};

/// How far the slab's side is bent in at its middle vertex. The same
/// bent slab stands in three files, each a row on a different door:
/// `splitting/parallel_face_rows.rs` (the split's mint),
/// `tests/a_tool_on_a_face_a_hundred_deep_glues_where_the_pair_reading_reads_it_apart.rs`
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
fn a_tool_on_a_face_a_hundred_deep_glues_where_the_pair_reading_reads_it_apart() {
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
            "{label}: the pair reading over the two faces reads them apart: {door:?}"
        );
        // The tool rests on the slab, on the slab's record, every op at its
        // closed form (module docs).
        for (op, out, want) in [
            ("slab ∪ tool", topo::union(&slab, &tool, tol), 200.49),
            ("tool ∪ slab", topo::union(&tool, &slab, tol), 200.49),
            ("slab ∩ tool", topo::intersect(&slab, &tool, tol), 0.0),
            ("tool ∩ slab", topo::intersect(&tool, &slab, tol), 0.0),
            ("slab ∖ tool", topo::subtract(&slab, &tool, tol), 199.99),
            ("tool ∖ slab", topo::subtract(&tool, &slab, tol), 0.5),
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
                    let got = topo::test_support::volume_at(op, &bb.body, tol, tol.eps()).volume;
                    assert!(
                        (got - want).abs() <= 1e-6_f64.max(10.0 * tol.eps()) * 200.49,
                        "{label}, {op}: volume {got}, the closed form {want}"
                    );
                }
                Ok(_) => assert!(want == 0.0, "{label}, {op}: empty where {want} is owed"),
                Err(e) => panic!("{label}, {op}: the tool rests on the slab: {e:?}"),
            }
        }
    }
}
