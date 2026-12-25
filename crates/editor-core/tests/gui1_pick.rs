//! GUI-1 Part B: the hit-test service (`resolve::pick`) end-to-end
//! through the public doors — every face of a real tessellated box
//! picks to a distinct resolvable `StableName`; a ray down a shared
//! edge refuses with both the faces it belongs to; a miss is the typed
//! miss; unusable nodes surface their typed `HitTestError`; two-body
//! occlusion orders by `t` regardless of target order; and the whole
//! thing is deterministic.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use bvh::test_support::ray;
use editor_core::NodeStanding;
use editor_core::{
    CancelToken, EvalOptions, Evaluation, HitTestError, MeshPickError, Node, PickTarget,
    ProfileDoc, RecipeNodeId, Resolution, RunCtx, ValuePayload, names::EntityKey, pick_face,
    resolve::MeshPick,
};
use fixture::{insert, len, on_frame};
use geom_core::Tol;
use mesh::{FacePatch, Mesh};

const DELTA: f64 = 0.1;

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

/// A unit cube `[0,1]³` shifted by `dx` along x, as one extrude node.
fn cube_doc_node(doc: ProfileDoc, dx: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(dx, 0.0), (dx + 1.0, 0.0), (dx + 1.0, 1.0), (dx, 1.0)]],
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    )
}

fn body_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> &topo::AtRestBody<f64> {
    match &ev.value(node).expect("extrude evaluates").payload {
        ValuePayload::Body(b) => b.holding().at_f64(),
        other => panic!("extrude payload is a body, got {}", other.kind_name()),
    }
}

fn mesh_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> Mesh {
    mesh::tessellate(body_of(ev, node), DELTA, Tol::witness()).expect("box tessellates")
}

/// The patch a pick resolved to, recovered through PUBLIC resolution
/// (name → entity → back-reference match against the mesh) — the
/// round trip that proves the name denotes the face whose patch was
/// hit.
fn resolved_patch<'a>(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    mesh: &'a Mesh,
    name: &editor_core::StableName,
) -> &'a FacePatch {
    let Resolution::Resolved(r) = crate::fixture::resolve_at_mint(RunCtx { doc, eval: ev }, name)
    else {
        panic!("picked name resolves");
    };
    let EntityKey::Face(fk) = r.entity.key else {
        panic!("picked name denotes a face");
    };
    mesh.patches
        .iter()
        .find(|p| p.face == fk)
        .expect("resolved face has a patch in the mesh")
}

/// Every position index of a patch has the given coordinate equal to
/// `plane` (axis: 0 = x, 1 = y, 2 = z) — the geometric identification
/// of an axis-aligned box face.
fn patch_on_plane(mesh: &Mesh, patch: &FacePatch, axis: usize, plane: f64) -> bool {
    patch.triangles.iter().flatten().all(|&i| {
        let p = mesh.positions[i as usize];
        let c = p.to_array()[axis];
        c == plane
    })
}

/// Picks every face of a box body through the public service: six
/// rays at face centers, six distinct names, each resolving to the
/// patch on the expected plane, at the expected `t` and hit point.
#[test]
fn picks_every_face_of_a_box() {
    let doc = ProfileDoc::empty_derived("gui1_pick", Tol::witness());
    let (doc, ext) = cube_doc_node(doc, 0.0);
    let ev = run(&doc);
    let mesh = mesh_of(&ev, ext);
    let pick = MeshPick::build(&mesh).expect("well-formed mesh");
    let targets = [PickTarget::new(&ev, ext, 0, &pick)];

    // (ray, axis, plane): each ray shoots at a face center from
    // outside, 2 units out, so every expected t is exactly 2.
    let cases = [
        (ray([0.5, 0.5, -2.0], [0.0, 0.0, 1.0]), 2usize, 0.0),
        (ray([0.5, 0.5, 3.0], [0.0, 0.0, -1.0]), 2, 1.0),
        (ray([-2.0, 0.5, 0.5], [1.0, 0.0, 0.0]), 0, 0.0),
        (ray([3.0, 0.5, 0.5], [-1.0, 0.0, 0.0]), 0, 1.0),
        (ray([0.5, -2.0, 0.5], [0.0, 1.0, 0.0]), 1, 0.0),
        (ray([0.5, 3.0, 0.5], [0.0, -1.0, 0.0]), 1, 1.0),
    ];
    let mut names = Vec::new();
    for (r, axis, plane) in cases {
        let hit = pick_face(&ev, &targets, &r)
            .expect("no hit-test error")
            .expect("face center rays hit");
        assert_eq!(hit.node, ext);
        assert_eq!(hit.body, 0);
        assert_eq!(hit.t, 2.0, "dyadic face-center hit is exact");
        let c = hit.point.to_array()[axis];
        assert_eq!(c, plane, "hit point lies on the face plane");
        let patch = resolved_patch(&doc, &ev, &mesh, &hit.name);
        assert!(
            patch_on_plane(&mesh, patch, axis, plane),
            "resolved patch lies on axis {axis} plane {plane}"
        );
        names.push(hit.name);
    }
    for (i, a) in names.iter().enumerate() {
        for b in names.iter().skip(i + 1) {
            assert_ne!(a, b, "six distinct face names");
        }
    }
}

/// A ray down the shared edge `x = 1 ∧ z = 1` hits the top and +x
/// faces at the same exact `t`, and the geometry does not say which
/// of them is in front — so the door names NEITHER and refuses with
/// both, one true hit each, listed in face-arena order. Repeatable,
/// and asserted against the mesh's own two patches.
#[test]
fn an_edge_ray_between_two_faces_refuses_with_both() {
    let doc = ProfileDoc::empty_derived("gui1_pick_edge", Tol::witness());
    let (doc, ext) = cube_doc_node(doc, 0.0);
    let ev = run(&doc);
    let mesh = mesh_of(&ev, ext);
    let pick = MeshPick::build(&mesh).expect("well-formed mesh");
    let targets = [PickTarget::new(&ev, ext, 0, &pick)];

    // Through (1, 0.5, 1) at t = 1: on the boundary of BOTH the top
    // (z = 1) and the +x (x = 1) faces. All coordinates dyadic, so
    // both faces' exact tests answer t = 1.0 bit-exactly.
    let r = ray([2.0, 0.5, 2.0], [-1.0, 0.0, -1.0]);
    let Err(HitTestError::Ambiguous { hits }) = pick_face(&ev, &targets, &r) else {
        panic!("the edge ray is tied between two faces and refuses");
    };
    assert_eq!(hits.len(), 2, "one hit per tied face: {hits:?}");
    for hit in &hits {
        assert_eq!(hit.t, 1.0, "each tied hit is the exact dyadic t");
    }

    // Determinism: the same pick refuses identically.
    let Err(HitTestError::Ambiguous { hits: again }) = pick_face(&ev, &targets, &r) else {
        panic!("and refuses the same way on the second ask");
    };
    assert_eq!(hits, again, "the refusal is the same value, to the bit");

    // The refusal LISTS the two patches containing the edge in
    // face-arena order, because flat triangle order is patch-major.
    let top = mesh
        .patches
        .iter()
        .position(|p| patch_on_plane(&mesh, p, 2, 1.0))
        .expect("top patch");
    let px = mesh
        .patches
        .iter()
        .position(|p| patch_on_plane(&mesh, p, 0, 1.0))
        .expect("+x patch");
    let mut expected = [top, px];
    expected.sort_unstable();
    let got: Vec<usize> = hits
        .iter()
        .map(|hit| {
            let face = resolved_patch(&doc, &ev, &mesh, &hit.name).face;
            mesh.patches
                .iter()
                .position(|p| p.face == face)
                .expect("the tied face is a patch of this mesh")
        })
        .collect();
    assert_eq!(
        got,
        expected.to_vec(),
        "both tied faces are named, earlier patch first (top {top}, +x {px})"
    );
}

/// A ray that hits nothing is the TYPED miss (`Ok(None)`), not an
/// error and not a panic.
#[test]
fn miss_is_a_typed_miss() {
    let doc = ProfileDoc::empty_derived("gui1_pick_miss", Tol::witness());
    let (doc, ext) = cube_doc_node(doc, 0.0);
    let ev = run(&doc);
    let mesh = mesh_of(&ev, ext);
    let pick = MeshPick::build(&mesh).expect("well-formed mesh");
    let targets = [PickTarget::new(&ev, ext, 0, &pick)];
    // Points away from the box entirely.
    let r = ray([0.5, 0.5, -2.0], [0.0, 0.0, -1.0]);
    assert!(pick_face(&ev, &targets, &r).expect("no error").is_none());
    // A poison ray is a legal query and a typed miss, never an error.
    let r = ray([f64::NAN, 0.5, -2.0], [0.0, 0.0, 1.0]);
    assert!(pick_face(&ev, &targets, &r).expect("no error").is_none());
}

/// Failed / poisoned / unevaluated target nodes surface their typed
/// `HitTestError` — never flattened into a miss, and checked up front
/// (the ray's own outcome is irrelevant).
#[test]
fn unusable_nodes_surface_typed_errors() {
    let doc = ProfileDoc::empty_derived("gui1_pick_err", Tol::witness());
    let (doc, good) = cube_doc_node(doc, 0.0);
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    let (doc, bad) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.0), // degenerate: the extrude fails,
            slide: editor_core::straight(),
        },
    );
    // The good cube joins the bad extrude's space, as an operator's
    // operands share one.
    let (doc, good_in) = crate::fixture::stood_in(doc, good, bad);
    let (doc, poisoned) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![bad.into(), good_in.into()]),
        },
    );
    let ev = run(&doc);
    let mesh = mesh_of(&ev, good);
    let pick = MeshPick::build(&mesh).expect("well-formed mesh");
    // The mesh content is irrelevant: target standing is checked
    // before any geometry.
    let r = ray([0.5, 0.5, -2.0], [0.0, 0.0, 1.0]);

    let t = |node| [PickTarget::new(&ev, node, 0, &pick)];
    assert_eq!(
        pick_face(&ev, &t(bad), &r).expect_err("failed node is an error"),
        HitTestError::Standing(NodeStanding::Failed { node: bad })
    );
    assert_eq!(
        pick_face(&ev, &t(poisoned), &r).expect_err("poisoned node is an error"),
        HitTestError::Standing(NodeStanding::Poisoned {
            node: poisoned,
            through: bad
        })
    );
    let foreign = RecipeNodeId::new(0, 9999);
    assert_eq!(
        pick_face(&ev, &t(foreign), &r).expect_err("foreign node is an error"),
        HitTestError::Standing(NodeStanding::NotInDocument { node: foreign })
    );
    // A good target FIRST does not mask a bad one later in the slice.
    let both = [
        PickTarget::new(&ev, good, 0, &pick),
        PickTarget::new(&ev, bad, 0, &pick),
    ];
    assert_eq!(
        pick_face(&ev, &both, &r).expect_err("bad target still surfaces"),
        HitTestError::Standing(NodeStanding::Failed { node: bad })
    );
}

/// Two bodies along one ray: the nearer wins by `t`, independent of
/// target order; reversing the ray picks the other body.
#[test]
fn occlusion_orders_by_t_across_bodies() {
    let doc = ProfileDoc::empty_derived("gui1_pick_occl", Tol::witness());
    let (doc, near) = cube_doc_node(doc, 0.0); // x ∈ [0, 1]
    let (doc, far) = cube_doc_node(doc, 3.0); // x ∈ [3, 4]
    // One space to order hits in: the far cube's copy beside the near.
    let (doc, far) = fixture::slid(doc, near, far, [0.0; 3]);
    let ev = run(&doc);
    let mesh_near = mesh_of(&ev, near);
    let mesh_far = mesh_of(&ev, far);
    let pick_near = MeshPick::build(&mesh_near).expect("well-formed mesh");
    let pick_far = MeshPick::build(&mesh_far).expect("well-formed mesh");
    let tn = PickTarget::new(&ev, near, 0, &pick_near);
    let tf = PickTarget::new(&ev, far, 0, &pick_far);

    let forward = ray([-1.0, 0.5, 0.5], [1.0, 0.0, 0.0]);
    for targets in [[tn, tf], [tf, tn]] {
        let hit = pick_face(&ev, &targets, &forward)
            .expect("no error")
            .expect("hits the near cube");
        assert_eq!(
            hit.node, near,
            "nearest body wins regardless of target order"
        );
        assert_eq!(hit.t, 1.0);
        assert_eq!((hit.point.x, hit.point.y, hit.point.z), (0.0, 0.5, 0.5));
    }

    let backward = ray([6.0, 0.5, 0.5], [-1.0, 0.0, 0.0]);
    let hit = pick_face(&ev, &[tn, tf], &backward)
        .expect("no error")
        .expect("hits the far cube");
    assert_eq!(hit.node, far);
    assert_eq!(hit.t, 2.0);
    assert_eq!((hit.point.x, hit.point.y, hit.point.z), (4.0, 0.5, 0.5));
}

/// `MeshPick::build` refuses a mesh whose triangle indexes outside
/// its position buffer — typed, with the offending site named in
/// arena-key-free vocabulary.
#[test]
fn corrupt_mesh_is_a_typed_build_error() {
    let doc = ProfileDoc::empty_derived("gui1_pick_corrupt", Tol::witness());
    let (doc, ext) = cube_doc_node(doc, 0.0);
    let ev = run(&doc);
    let mut mesh = mesh_of(&ev, ext);
    // Corrupt one triangle's index past the buffer.
    let bad = mesh.positions.len() as u32;
    mesh.patches[0].triangles[0][1] = bad;
    assert_eq!(
        MeshPick::build(&mesh).expect_err("corrupt index refuses"),
        MeshPickError::PositionOutOfRange {
            patch: 0,
            triangle: 0,
            index: bad
        }
    );
}

/// The edge twin of `patch_names`: one name per drawn boundary
/// polyline, total, distinct, and denoting the EDGE the polyline was
/// tessellated from — the door a viewer's edge hit test inverts
/// through so no `EdgeKey` has to cross into layer 3.
#[test]
fn boundary_names_are_total_distinct_and_the_polylines_own() {
    let doc = ProfileDoc::empty_derived("gui1_pick_edges", Tol::witness());
    let (doc, ext) = cube_doc_node(doc, 0.0);
    let ev = run(&doc);
    let np = editor_core::NodePick::build(&ev, ext, 0, DELTA, Tol::witness())
        .expect("the box tessellates and indexes");
    let names = np
        .boundary_names(&ev)
        .expect("the index and the evaluation are the same document's");
    assert_eq!(
        names.len(),
        np.mesh().boundaries.len(),
        "one name per drawn boundary polyline",
    );
    assert_eq!(names.len(), 12, "a box draws twelve edges");
    let mut seen = std::collections::BTreeSet::new();
    for (position, name) in names.iter().enumerate() {
        let name = name
            .as_ref()
            .expect("naming emission is total, so no drawn edge is unnamed");
        // The same name the key-taking door answers for the polyline's
        // own back-reference: the position-in, name-out door is the
        // key-in one with the key kept inside.
        let key = np.mesh().boundaries[position].edge;
        assert_eq!(
            Some(name),
            editor_core::edge_name(&ev, ext, 0, key).ok(),
            "polyline {position} names the edge it was tessellated from",
        );
        assert!(seen.insert(name.clone()), "one name per edge");
        assert!(
            matches!(
                crate::fixture::resolve_at_mint(
                    RunCtx {
                        doc: &doc,
                        eval: &ev
                    },
                    name
                ),
                Resolution::Resolved(_)
            ),
            "a just-drawn edge's name resolves in the run it was drawn from",
        );
    }
}

/// The provenance-atomic door (`NodePick`): built against the
/// evaluation payload itself, its target answers exactly what a
/// correctly-assembled raw target answers, its mesh is the same
/// tessellation it picks against, and every unusable input is a
/// typed `NodePickError` — never a silent wrong pairing.
#[test]
fn node_pick_door_is_prepaired_and_typed() {
    let doc = ProfileDoc::empty_derived("gui1_pick_door", Tol::witness());
    let (doc, ext) = cube_doc_node(doc, 0.0);
    let (doc, lone_profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    let (doc, bad) = insert(
        doc,
        Node::Extrude {
            profile: lone_profile.into(),
            distance: len(0.0), // degenerate: fails,
            slide: editor_core::straight(),
        },
    );
    let ev = run(&doc);

    let np = editor_core::NodePick::build(&ev, ext, 0, DELTA, Tol::witness())
        .expect("the box tessellates and indexes");
    assert_eq!(np.node(), ext);
    assert_eq!(np.body(), 0);
    assert!(
        !np.mesh().patches.is_empty(),
        "the display mesh rides along"
    );

    // The door's target answers exactly the raw, correctly-paired path.
    let mesh = mesh_of(&ev, ext);
    let pick = MeshPick::build(&mesh).expect("well-formed mesh");
    let raw = [PickTarget::new(&ev, ext, 0, &pick)];
    let r = ray([0.5, 0.5, -2.0], [0.0, 0.0, 1.0]);
    let via_door = pick_face(&ev, &[np.target()], &r)
        .expect("no error")
        .expect("hits");
    let via_raw = pick_face(&ev, &raw, &r).expect("no error").expect("hits");
    assert_eq!(via_door.name, via_raw.name);
    assert_eq!(via_door.t.to_bits(), via_raw.t.to_bits());

    // Typed refusals, arm by arm.
    use editor_core::NodePickError;
    assert_eq!(
        editor_core::NodePick::build(&ev, lone_profile, 0, DELTA, Tol::witness())
            .expect_err("a profile denotes no body"),
        NodePickError::NotABody { node: lone_profile }
    );
    assert_eq!(
        editor_core::NodePick::build(&ev, ext, 1, DELTA, Tol::witness())
            .expect_err("an extrude has one output body"),
        NodePickError::NoSuchBody { node: ext, body: 1 }
    );
    assert_eq!(
        editor_core::NodePick::build(&ev, bad, 0, DELTA, Tol::witness())
            .expect_err("a failed node has no body to pair"),
        NodePickError::Standing(NodeStanding::Failed { node: bad })
    );
    let foreign = RecipeNodeId::new(0, 9999);
    assert_eq!(
        editor_core::NodePick::build(&ev, foreign, 0, DELTA, Tol::witness())
            .expect_err("a foreign id has no result"),
        NodePickError::Standing(NodeStanding::NotInDocument { node: foreign })
    );
}

/// **A picked pattern member is hit through `pick_front`**: a family of
/// two prisms a binder yields, each member's pick built at its place,
/// is met on that member's own top cap at its own height, named as the
/// family names it there. The family stands (`Evaluation::built`) though
/// it is no one value. Red if the pick door asks a target for one value
/// (`usable`), which refuses a family by its standing.
#[test]
fn a_pattern_members_pick_is_hit_on_its_own_body() {
    use editor_core::{Dimension, Formula, NodePick, RoleSeg};
    let doc = ProfileDoc::empty_derived("pick-pattern", Tol::witness());
    let (doc, k) = fixture::index_of(doc, "k", Formula::count(2), None);
    let (doc, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![fixture::square(0.0, 0.0, 0.5)],
    );
    let by = Formula::count_to_scalar(Formula::var(k, Dimension::Count)).unwrap();
    let distance = Formula::add(len(0.25), Formula::mul(by, len(0.25)).unwrap()).unwrap();
    let (doc, tall) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance,
            slide: editor_core::straight(),
        },
    );
    let doc = fixture::yielded(doc, tall);
    let ev = run(&doc);
    let from = 5.0;
    for body in 0..2_u32 {
        let pick =
            NodePick::build(&ev, tall, body, 0.05, Tol::witness()).expect("a member's pick builds");
        let hit = pick_face(
            &ev,
            &[pick.target()],
            &editor_core::test_support::down_from(0.1, 0.1, from),
        )
        .expect("the pick door admits a family that built")
        .expect("the ray meets the member");
        assert_eq!((hit.node, hit.body), (tall, body), "member {body}");
        let top = 0.25 * f64::from(body + 1);
        assert!(
            (hit.point.z - top).abs() < 1e-9,
            "member {body}: met on its own top, z {} against {top}",
            hit.point.z
        );
        let [RoleSeg::Member { at, .. }] = hit.name.path.as_slice() else {
            panic!("member {body}: the family's name, {:?}", hit.name)
        };
        assert_eq!(at, &vec![(k, body)], "member {body}: named at its place");
    }
}
