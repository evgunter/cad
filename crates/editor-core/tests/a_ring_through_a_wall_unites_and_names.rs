//! **A cylinder unites with a whole ring that passes through its wall**:
//! a mug and its handle, the handle written as a full tube standing
//! upright and centred on the wall. A ring through a block is the same
//! shape at a small part of the cost. The ring's two bands each hold a wrap
//! edge, the seam a face closed round the ring needs. The wall cuts each
//! band open, so where the seam falls outside the wall it is left between
//! two pieces of one band, and the merge glues the pieces across it: the
//! body and its names are the same wherever the ring's seam stands.
//!
//! A hole across the seam leaves two stretches of it between the same two
//! pieces, and they glue too: the piece is one face with a hole in it.
//! What stands in a wall is settled by the finished body, so the order of the
//! members does not show in it (`crates/topo/README.md`, `[topo.seams]`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use editor_core::names::{Entry, NameTable};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::test_support::{axes_at, evaluate, in_world, len};
use editor_core::{
    Bodies, BodyRead, CancelToken, EntityKind, EvalOptions, Evaluation, Formula, LoopProgram,
    MeridianEnd, NamedCell, Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg,
    StableName, TubeWindow,
};
use geom_core::Tol;

use crate::fixture::{insert, table};

/// What the ring passes through.
#[derive(Clone, Copy)]
enum Wall {
    /// A cylinder 40 mm in radius and 90 mm high; the ring stands upright,
    /// centred on its wall.
    Cup,
    /// A block round one side of the ring, whose section it holds.
    Block,
}

/// The ring, and what is done to it before the union.
#[derive(Clone, Copy)]
struct Ring {
    major: f64,
    minor: f64,
    /// Where the ring's seam stands, in degrees round it from the point
    /// farthest from the wall.
    seam: f64,
    /// Whether a square hole runs through the ring square to its plane,
    /// at the point farthest from the wall.
    drilled: bool,
}

/// The mug's handle.
const HANDLE: Ring = Ring {
    major: 0.025,
    minor: 0.005,
    seam: 0.0,
    drilled: false,
};
/// The ring through the block.
const LINK: Ring = Ring {
    major: 1.0,
    minor: 0.3,
    seam: 0.0,
    drilled: false,
};

fn prism(
    doc: ProfileDoc,
    section: LoopProgram<Formula>,
    height: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, section) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![section.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

fn disc(radius: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: len(radius),
    }
}

/// The union of the wall and the ring, the ring listed first where
/// `ring_first`: its evaluation and its node. The ring lies in the `xy`
/// plane about the origin, the wall round its point at `-x`.
fn unite(wall: Wall, ring: Ring, ring_first: bool) -> (Evaluation<f64>, RecipeNodeId) {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty_derived("a_ring_through_a_wall", tol);
    let (doc, body, at) = match wall {
        // Its axis along `y`, the ring's centre on its wall.
        Wall::Cup => {
            let (doc, cup) = prism(doc, disc(0.04), 0.09);
            let at = axes_at([-0.04, 0.045, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
            (doc, cup, at)
        }
        Wall::Block => {
            let corners = [(-1.6, -0.45), (-0.5, -0.45), (-0.5, 0.35), (-1.6, 0.35)];
            let (doc, block) = prism(doc, LoopProgram::polygon(corners).unwrap(), 1.0);
            let at = axes_at([0.0, 0.0, -0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
            (doc, block, at)
        }
    };
    let (doc, wall) = in_world(doc, body, &at, tol);
    let (doc, tube) = insert(
        doc,
        Node::Tube {
            major_radius: len(ring.major),
            window: TubeWindow::Full,
            minor_radius: len(ring.minor),
        },
    );
    let (s, c) = ring.seam.to_radians().sin_cos();
    let turned = axes_at([0.0; 3], [c, s, 0.0], [-s, c, 0.0]);
    let (mut doc, mut link) = in_world(doc, tube, &turned, tol);
    if ring.drilled {
        let (x, half) = (ring.major, ring.minor / 3.0);
        let corners = [
            (x - half, -half),
            (x + half, -half),
            (x + half, 1.2 * half),
            (x - half, 1.2 * half),
        ];
        let (d, drill) = prism(
            doc,
            LoopProgram::polygon(corners).unwrap(),
            4.0 * ring.minor,
        );
        let below = axes_at(
            [0.0, 0.0, -2.0 * ring.minor],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        );
        let (d, drill) = in_world(d, drill, &below, tol);
        (doc, link) = insert(
            d,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(link)),
                tool: Bodies::spelled(vec![Operand::Node(drill).into()]),
            },
        );
    }
    let mut members = vec![Operand::Node(wall), Operand::Node(link)];
    if ring_first {
        members.reverse();
    }
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members.into_iter().map(Into::into).collect()),
        },
    );
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    if let Some(e) = ev.node_error(union) {
        panic!("the union builds and names: {}", e.kind);
    }
    (ev, union)
}

/// The union's names, by minted ids' places in the mint log: two documents
/// built by one sequence of edits over different values mint ids of one
/// place and different digests.
fn names(ev: &Evaluation<f64>, union: RecipeNodeId) -> BTreeMap<String, EntityKind> {
    table(ev, union)
        .iter()
        .map(|(name, entry)| {
            assert!(matches!(entry, Entry::Unique(_)), "no name is tied: {name}");
            (undigested(name), name.kind)
        })
        .collect()
}

/// `name`, spelled without its ids' digests.
fn undigested(name: &StableName) -> String {
    let text = format!("{name:?}");
    let mut parts = text.split("digest: ");
    let head = parts.next().unwrap().to_owned();
    parts.fold(head, |out, part| {
        out + part.trim_start_matches(|c: char| c.is_ascii_digit())
    })
}

/// Whether `name` is the ring's own seam or a piece of it, carried through
/// every node that read it.
fn on_the_rings_seam(name: &StableName) -> bool {
    match name.path.first() {
        Some(RoleSeg::From { of, .. }) => on_the_rings_seam(of.name()),
        Some(RoleSeg::Meridian(end, _)) => *end == MeridianEnd::Seam,
        _ => false,
    }
}

fn count(names: &BTreeMap<String, EntityKind>, kind: EntityKind) -> usize {
    names.values().filter(|&&k| k == kind).count()
}

/// The mug and its handle: two caps, two halves of the wall, and one face
/// for each of the ring's two bands. The names hold for a larger ring
/// listed first.
#[test]
fn a_mug_unites_with_a_whole_ring_for_its_handle() {
    let (ev, union) = unite(Wall::Cup, HANDLE, false);
    let body = crate::corpus::body_of(&ev, union);
    topo::validate_geometric(&body, Tol::witness()).expect("sound at tier 3");
    let held = names(&ev, union);
    assert_eq!(count(&held, EntityKind::Face), 6, "each band is one face");
    assert_eq!(count(&held, EntityKind::Edge), 14);
    assert_eq!(count(&held, EntityKind::Vertex), 8);
    let larger = Ring {
        major: 0.027,
        ..HANDLE
    };
    let (ev, union) = unite(Wall::Cup, larger, true);
    assert_eq!(names(&ev, union), held, "a larger ring, listed first");
}

#[test]
fn a_rings_names_hold_in_both_orders_at_another_radius_and_wherever_its_seam_stands() {
    let (ev, union) = unite(Wall::Block, LINK, false);
    let held = names(&ev, union);
    let bands = held
        .iter()
        .filter(|(name, kind)| **kind == EntityKind::Face && name.contains("Band("))
        .count();
    assert_eq!(bands, 2, "each band is one face: {held:?}");
    let larger = Ring {
        major: 1.05,
        ..LINK
    };
    let inside = Ring {
        seam: 180.0,
        ..LINK
    };
    for (what, ring, ring_first) in [
        ("the ring listed first", LINK, true),
        ("a larger ring", larger, false),
        ("a larger ring, listed first", larger, true),
        ("the ring's seam inside the wall", inside, false),
    ] {
        let (ev, union) = unite(Wall::Block, ring, ring_first);
        assert_eq!(names(&ev, union), held, "{what}");
    }
}

/// A square hole drilled across the ring's seam, away from the block: each
/// band is one face with the hole's rim in it, in both orders.
#[test]
fn a_band_drilled_across_its_seam_is_one_face() {
    let drilled = Ring {
        drilled: true,
        ..LINK
    };
    let mut held = Vec::new();
    for ring_first in [false, true] {
        let (ev, union) = unite(Wall::Block, drilled, ring_first);
        let names = names(&ev, union);
        assert!(
            table(&ev, union)
                .iter()
                .all(|(name, _)| !on_the_rings_seam(name)),
            "nothing is left of the seam"
        );
        held.push(names);
    }
    assert_eq!(held[0], held[1], "in either member order");
}

/// A block between the corners `lo` and `hi`.
fn block(doc: ProfileDoc, lo: [f64; 3], hi: [f64; 3]) -> (ProfileDoc, Operand) {
    let corners = [
        (lo[0], lo[1]),
        (hi[0], lo[1]),
        (hi[0], hi[1]),
        (lo[0], hi[1]),
    ];
    let (doc, block) = prism(doc, LoopProgram::polygon(corners).unwrap(), hi[2] - lo[2]);
    let at = axes_at([0.0, 0.0, lo[2]], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, block) = in_world(doc, block, &at, Tol::witness());
    (doc, Operand::Node(block))
}

fn ring(doc: ProfileDoc, seam: f64) -> (ProfileDoc, Operand) {
    let (doc, tube) = insert(
        doc,
        Node::Tube {
            major_radius: len(LINK.major),
            window: TubeWindow::Full,
            minor_radius: len(LINK.minor),
        },
    );
    let (s, c) = seam.to_radians().sin_cos();
    let at = axes_at([0.0; 3], [c, s, 0.0], [-s, c, 0.0]);
    let (doc, ring) = in_world(doc, tube, &at, Tol::witness());
    (doc, Operand::Node(ring))
}

fn run(doc: &ProfileDoc, node: RecipeNodeId) -> Evaluation<f64> {
    let ev = evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    if let Some(e) = ev.node_error(node) {
        panic!("it builds and names: {}", e.kind);
    }
    ev
}

#[test]
fn a_ring_a_bead_over_its_seam_and_a_block_name_alike_in_every_order() {
    let mut held: Option<BTreeMap<String, EntityKind>> = None;
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let doc = ProfileDoc::empty_derived("a_ring_and_a_bead", Tol::witness());
        let (doc, ring) = ring(doc, 0.0);
        let (doc, bead) = block(doc, [0.95, -0.1, 0.2], [1.08, 0.13, 0.42]);
        let (doc, wall) = block(doc, [-1.6, -0.45, -0.5], [-0.5, 0.35, 0.5]);
        let parts = [ring, bead, wall];
        let members = order.map(|i| parts[i].clone().into()).to_vec();
        let (doc, union) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(members),
            },
        );
        let ev = run(&doc, union);
        let names = names(&ev, union);
        assert_eq!(count(&names, EntityKind::Face), 13, "{order:?}");
        match &held {
            Some(held) => assert_eq!(&names, held, "{order:?}"),
            None => held = Some(names),
        }
    }
}

/// The volume of the solid node `node` holds, which is one piece.
fn volume(ev: &Evaluation<f64>, node: RecipeNodeId) -> f64 {
    let body = crate::corpus::finished_of(ev, node);
    assert_eq!(body.solids().count(), 1, "one piece");
    topo::test_support::pinned_volume("the result", &body, Tol::witness()).volume
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-9 * a.abs(), "{what}: {a} against {b}");
}

/// `node` less the block between `lo` and `hi`: the document and the cut.
fn less(doc: ProfileDoc, node: Operand, lo: [f64; 3], hi: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let (doc, tool) = block(doc, lo, hi);
    insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(node),
            tool: Bodies::spelled(vec![tool.into()]),
        },
    )
}

/// How many faces the body at `node` has, and how many of its names are
/// tied.
fn faces_and_ties(ev: &Evaluation<f64>, node: RecipeNodeId) -> (usize, usize) {
    let faces = crate::corpus::finished_of(ev, node).faces().count();
    let ties = table(ev, node)
        .iter()
        .filter(|(_, entry)| !matches!(entry, Entry::Unique(_)))
        .count();
    (faces, ties)
}

/// **A ring cut flat off its seam is one face and a cap**: the pieces the
/// cut leaves of its two bands meet round no vertex, so they glue, and
/// what bounds them is one closed section curve, named as the seam of the
/// ring and the block.
#[test]
fn a_ring_cut_flat_off_its_seam_is_one_face_and_a_cap() {
    let mut volumes = Vec::new();
    for seam in [60.0, 90.0, 180.0, 270.0] {
        let doc = ProfileDoc::empty_derived("a_ring_cut_flat", Tol::witness());
        let (doc, ring) = ring(doc, seam);
        let (doc, cut) = less(doc, ring, [-3.0, -3.0, -1.0], [0.8, 3.0, 1.0]);
        let ev = run(&doc, cut);
        let names = names(&ev, cut);
        assert_eq!(count(&names, EntityKind::Face), 2, "seam at {seam}");
        assert_eq!(count(&names, EntityKind::Edge), 1, "seam at {seam}");
        volumes.push(volume(&ev, cut));
    }
    for v in &volumes[1..] {
        close(volumes[0], *v, "wherever the seam stood");
    }
}

/// **A ring cut flat across its seam keeps the edges inside its cap, and
/// is cut again**: the seam meets the bands' edges round two vertices
/// inside the cap, so the merge holds the four pieces back
/// (`crates/topo/README.md`, the *Not yet* beside the maximal faces), and
/// a second cut that goes round the cap crosses those edges. *Breaks if*
/// the merge glues the cap: the second cut then refuses.
#[test]
fn a_ring_cut_flat_across_its_seam_is_cut_again() {
    let mut volumes = Vec::new();
    for seam in [0.0, 15.0, 30.0] {
        let doc = ProfileDoc::empty_derived("a_ring_cut_twice", Tol::witness());
        let (doc, ring) = ring(doc, seam);
        let (doc, cap) = less(doc, ring, [-3.0, -3.0, -1.0], [0.8, 3.0, 1.0]);
        let (doc, again) = less(
            doc,
            Operand::Node(cap),
            [-3.0, -3.0, -1.2],
            [0.95, 3.0, 1.2],
        );
        let ev = run(&doc, again);
        assert_eq!(faces_and_ties(&ev, cap), (5, 2), "seam at {seam}");
        volumes.push(volume(&ev, again));
    }
    for v in &volumes[1..] {
        close(volumes[0], *v, "wherever the seam stood");
    }
}

/// **A cap cut across its seam and then level** names the edge the first
/// cut left, which is one spline over several edges of the cap: each of its
/// ends is a crossing of the one that the second cut classified there.
#[test]
fn a_cap_cut_level_names_the_end_of_its_joined_edge() {
    let doc = ProfileDoc::empty_derived("a_cap_cut_level", Tol::witness());
    let (doc, ring) = ring(doc, 15.0);
    let (doc, cap) = less(doc, ring, [-3.0, -3.0, -1.0], [0.8, 3.0, 1.0]);
    let (doc, level) = less(doc, Operand::Node(cap), [0.0, -2.0, 0.02], [3.0, 2.0, 1.0]);
    let ev = run(&doc, level);
    assert!(volume(&ev, level) < volume(&ev, cap));
}

/// What the checks say of the joins nothing proves: two edges read as one
/// line.
fn joins_in_doubt(doc: &ProfileDoc, ev: &Evaluation<f64>) -> Vec<String> {
    use editor_core::{Advisory, ChecksConfig, Severity, Stop};
    let cfg = ChecksConfig {
        connectedness: Advisory::Off,
        at_rest: Severity::Off,
        unproven_coincidence: Advisory::Warn,
        unused: Advisory::Off,
    };
    editor_core::run_checks(doc, ev, &cfg, &Stop::default(), Tol::witness())
        .expect("the checks run")
        .findings
        .iter()
        .map(|f| format!("{f:?}"))
        .filter(|f| f.contains("CarrierJoin"))
        .collect()
}

/// Two collars of height 2 standing on one another about `z`, each a full
/// revolve with its seam at the angle given. Their wall runs through the
/// radii given at its foot, its joint and its top.
fn placed_collars(
    doc: ProfileDoc,
    seams: [f64; 2],
    [foot, joint, top]: [f64; 3],
) -> (ProfileDoc, [Operand; 2]) {
    let lower = ((seams[0], 0.0), 2.0, [foot, joint]);
    let upper = ((seams[1], 2.0), 2.0, [joint, top]);
    frusta(doc, [lower, upper])
}

/// A collar's seam's angle and its foot's height, its own height, and its radii
/// at its foot and at its top.
type Frustum = ((f64, f64), f64, [f64; 2]);

/// Two collars about `z`, each a full revolve.
fn frusta(mut doc: ProfileDoc, collars: [Frustum; 2]) -> (ProfileDoc, [Operand; 2]) {
    let placed = collars.map(|((seam, base), height, [below, above])| {
        let outline = [(0.0, 0.0), (below, 0.0), (above, height), (0.0, height)];
        let (d, section) = insert(
            doc.clone(),
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::polygon(outline).unwrap().into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        let turn = Formula::turn_over(1).unwrap();
        let up = crate::fixture::along_y();
        let (d, collar) = insert(
            d,
            crate::fixture::revolve_about(section, (0.0, 0.0), up, turn),
        );
        let (s, c) = f64::to_radians(seam).sin_cos();
        let at = axes_at([0.0, 0.0, base], [c, s, 0.0], [0.0, 0.0, 1.0]);
        let (d, placed) = in_world(d, Operand::output(collar, 0), &at, Tol::witness());
        doc = d;
        Operand::Node(placed)
    });
    (doc, placed)
}

/// [`placed_collars`], as one union.
fn collars(doc: ProfileDoc, seams: [f64; 2]) -> (ProfileDoc, RecipeNodeId) {
    let (doc, placed) = placed_collars(doc, seams, [1.0; 3]);
    insert(
        doc,
        Node::Union {
            members: Bodies::spelled(placed.map(Into::into).to_vec()),
        },
    )
}

/// **Two stacked collars cut across their joint**, their seams a quarter
/// turn apart: the slot opens the upper collar, whose seam goes, and the
/// two arcs the joint's rim had, one name between them, join into one edge
/// that has the name alone. The solid is the one the aligned collars make.
#[test]
fn stacked_collars_cut_across_their_joint_name_their_rim() {
    let mut volumes = Vec::new();
    for seams in [[90.0, 0.0], [0.0, 90.0], [0.0, 0.0]] {
        let doc = ProfileDoc::empty_derived("collars", Tol::witness());
        let (doc, stack) = collars(doc, seams);
        let (doc, cut) = less(
            doc,
            Operand::Node(stack),
            [-2.0, -0.2, 1.5],
            [-0.5, 0.3, 5.0],
        );
        let ev = run(&doc, cut);
        names(&ev, cut);
        assert_eq!(joins_in_doubt(&doc, &ev), Vec::<String>::new(), "{seams:?}");
        volumes.push(volume(&ev, cut));
    }
    close(volumes[0], volumes[2], "the lower seam turned");
    close(volumes[1], volumes[2], "the upper seam turned");
}

/// The faces of `table`, each as the face of the stack it is a piece of,
/// and how many it has that are no piece of one, a face merged of several
/// among them. `stack` are the operations that made the stack's faces.
fn stacks_faces(table: &NameTable, stack: &[RecipeNodeId]) -> (Vec<StableName>, usize) {
    fn within<'n>(name: &'n StableName, stack: &[RecipeNodeId]) -> Option<&'n StableName> {
        match name.path.first() {
            _ if stack.contains(&name.node) => Some(name),
            Some(RoleSeg::From { of, .. }) => within(of.name(), stack),
            Some(RoleSeg::SplitFragment { parent }) => within(parent, stack),
            _ => None,
        }
    }
    let mut kept = Vec::new();
    let mut fresh = 0;
    for (name, entry) in table.iter() {
        if name.kind != EntityKind::Face {
            continue;
        }
        assert!(matches!(entry, Entry::Unique(_)), "no face is tied: {name}");
        match within(name, stack) {
            Some(of) => kept.push(of.clone()),
            None => fresh += 1,
        }
    }
    kept.sort();
    (kept, fresh)
}

/// `target` split by the `xy` plane of a frame that stands in the world at
/// `at`.
fn split_at(
    doc: ProfileDoc,
    target: RecipeNodeId,
    at: &geom_core::RigidMotion<f64>,
) -> (ProfileDoc, RecipeNodeId) {
    let moves = editor_core::test_support::moves_at(at);
    let placed = editor_core::Placed::of(&doc, Vec::new(), moves);
    let world = Operand::Var(editor_core::VarId::WORLD);
    let (doc, datum) = insert(doc, Node::datum(world, placed.bundle()));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    insert(
        doc,
        Node::Split {
            target: Operand::Node(target).into(),
            tool: RoleRead::through(Operand::Var(frame), PoseRole::Xy),
        },
    )
}

/// **A stack already slotted is split on a slant**: the split joins the
/// pieces its own cut parts, and an edge the join killed is still a piece
/// of the operand's. *Breaks if* the split chases an edge to its operand's
/// without the joins' lineage: it then panics.
#[test]
fn a_slotted_stack_is_split_on_a_slant() {
    let doc = ProfileDoc::empty_derived("a_slotted_stack", Tol::witness());
    let (doc, stack) = collars(doc, [90.0, 0.0]);
    let (doc, slotted) = less(
        doc,
        Operand::Node(stack),
        [-2.0, -0.2, 1.5],
        [-0.4, 0.3, 5.0],
    );
    let at = axes_at([0.0, 0.0, 2.2], [1.0, 0.0, -1.0], [0.0, 1.0, 0.0]);
    let (doc, split) = split_at(doc, slotted, &at);
    let ev = run(&doc, split);
    // Above, the top, the slot's three sides, the collars' two walls glued
    // into one, which is `Merged` and so no piece of one face, and the cut.
    // Below, the lower wall still goes round and is glued to nothing: it,
    // the upper wall either side of the slot, the foot, the slot's floor and
    // its three sides, and the cut.
    for (half, faces) in [
        (editor_core::SplitHalf::Above, (4, 2)),
        (editor_core::SplitHalf::Below, (8, 1)),
    ] {
        let (kept, fresh) = stacks_faces(crate::fixture::half(&ev, split, half), &[stack, slotted]);
        assert_eq!((kept.len(), fresh), faces, "{half:?}: {kept:?}");
    }
}

/// **A seam cut in two is named as a piece, though the glue takes its other
/// piece**: the plane crosses the upper collar's seam. Below, the wall is cut
/// open and the seam's lower end goes; above, the rest of it is a piece of
/// the stack's edge and not the edge. *Breaks if* only the edges that both
/// halves still hold say what the split divided.
#[test]
fn a_seam_whose_other_piece_is_glued_away_is_named_as_a_piece() {
    let doc = ProfileDoc::empty_derived("a_seam_cut", Tol::witness());
    let (doc, stack) = collars(doc, [90.0, 0.0]);
    let at = axes_at([0.0, 0.0, 2.2], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]);
    let (doc, split) = split_at(doc, stack, &at);
    let ev = run(&doc, split);
    let seams = |half| {
        let edges = crate::fixture::half(&ev, split, half).iter();
        let of = |name: &StableName| format!("{name:?}").contains("Meridian(");
        let (mut whole, mut pieces) = (0, 0);
        for (name, _) in edges.filter(|(name, _)| name.kind == EntityKind::Edge) {
            match name.path.first() {
                Some(RoleSeg::SplitFragment { parent }) => pieces += usize::from(of(parent)),
                Some(RoleSeg::From { .. }) => whole += usize::from(of(name)),
                _ => {}
            }
        }
        (whole, pieces)
    };
    assert_eq!(seams(editor_core::SplitHalf::Above), (0, 1), "above");
}

/// **A split leaves its half the faces that the same cut by a subtract
/// leaves it**: the stacked collars cut on a slant through their joint, so
/// the upper one is open and the lower one still goes round. Each side is
/// the same faces of the stack, one piece of each, and the cut.
#[test]
fn a_split_and_a_subtract_leave_a_cut_open_collar_the_same_faces() {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty_derived("collars_split", tol);
    let (doc, stack) = collars(doc, [180.0, 180.0]);
    // The plane x + z = 2, its normal the side the subtract takes away.
    let above = axes_at([0.0, 0.0, 2.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 1.0]);
    let (doc, split) = split_at(doc, stack, &above);
    let corners = [(-6.0, -6.0), (6.0, -6.0), (6.0, 6.0), (-6.0, 6.0)];
    let (doc, slab) = prism(doc, LoopProgram::polygon(corners).unwrap(), 6.0);
    let (doc, slab) = in_world(doc, slab, &above, tol);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stack)),
            tool: Bodies::spelled(vec![Operand::Node(slab).into()]),
        },
    );
    let ev = run(&doc, cut);
    assert!(ev.node_error(split).is_none(), "the split builds");
    let below = crate::fixture::half(&ev, split, editor_core::SplitHalf::Below);
    let (half, sections) = stacks_faces(below, &[stack]);
    let (kept, walls) = stacks_faces(table(&ev, cut), &[stack]);
    assert_eq!((sections, walls), (1, 1), "one face where it is cut");
    assert_eq!(half.len(), 3, "a foot and two walls: {half:?}");
    assert_eq!(half, kept);
}

/// **Two collars and a block through the upper one, in every member
/// order**: the step that joins the rim's two arcs reads two pieces of one
/// line, which is no coincidence and no panic.
#[test]
fn two_collars_and_a_block_unite_in_every_order() {
    let mut held: Option<BTreeMap<String, EntityKind>> = None;
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let doc = ProfileDoc::empty_derived("collars_and_a_block", Tol::witness());
        let (doc, [lower, upper]) = placed_collars(doc, [90.0, 0.0], [1.0; 3]);
        let (doc, boss) = block(doc, [-2.0, -0.2, 1.5], [-0.5, 0.3, 5.0]);
        let parts = [lower, upper, boss];
        let members = order.map(|i| parts[i].clone().into()).to_vec();
        let (doc, union) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(members),
            },
        );
        let ev = run(&doc, union);
        let names = names(&ev, union);
        match &held {
            Some(held) => assert_eq!(&names, held, "{order:?}"),
            None => held = Some(names),
        }
    }
}

/// **Two collars of one cone and a post through the upper one, in every
/// member order**: the post opens the upper collar's wall, whose seam goes,
/// as on a cylinder. *Breaks if* a cone's opened seam stays, or a step before
/// the last settles the wall.
#[test]
fn two_cone_collars_and_a_post_name_alike_in_every_order() {
    let mut held: Option<(BTreeMap<String, EntityKind>, f64)> = None;
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let doc = ProfileDoc::empty_derived("cones", Tol::witness());
        let (doc, [lower, upper]) = placed_collars(doc, [0.0, 0.0], [1.2, 1.0, 0.8]);
        let (doc, post) = block(doc, [-2.0, 0.0, 1.5], [0.0, 2.0, 5.0]);
        let parts = [lower, upper, post];
        let (doc, union) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(order.map(|i| parts[i].clone().into()).to_vec()),
            },
        );
        let ev = run(&doc, union);
        let read = (names(&ev, union), volume(&ev, union));
        assert_eq!(count(&read.0, EntityKind::Face), 10, "{order:?}");
        match &held {
            Some((names, volume)) => {
                assert_eq!(&read.0, names, "{order:?}");
                close(read.1, *volume, "the orders");
            }
            None => held = Some(read),
        }
    }
}

/// **A cone whose wall a pocket opens at its seam unites with one that fills
/// the pocket**, and the one wall closes on itself. Its seam is a piece of the
/// first cone's below the pocket and the second's from there, so it is named for
/// both. *Breaks if* an edge with one face on both its sides is read as having
/// one side: the union then refuses.
#[test]
fn a_wall_closed_over_a_pocket_at_its_seam_is_named_for_both_seams() {
    let doc = ProfileDoc::empty_derived("a_filled_pocket", Tol::witness());
    let below = ((0.0, 0.0), 1.0, [1.0, 1.25]);
    let above = ((0.0, 0.6), 1.2, [1.15, 1.45]);
    let (doc, [below, above]) = frusta(doc, [below, above]);
    let (doc, pocketed) = less(doc, below, [0.8, -0.1, 0.6], [1.6, 0.1, 1.1]);
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![above.into(), Operand::Node(pocketed).into()]),
        },
    );
    let ev = run(&doc, union);
    let held = names(&ev, union);
    assert_eq!(count(&held, EntityKind::Face), 3, "two caps and one wall");
    assert_eq!(count(&held, EntityKind::Edge), 3, "two rims and one seam");
    let slope = std::f64::consts::PI * 1.8 / 3.0;
    let whole = slope * (1.0 + 1.45 + 1.45 * 1.45);
    close(volume(&ev, union), whole, "the whole cone");
}

/// **Three stacked cylinders and a post through the upper two, in every
/// member order**: the lowest wall closes the run, so the whole of it keeps
/// the cuts its authors wrote, though the upper two alone are open. *Breaks
/// if* a step before the last glues what a later member closes.
#[test]
fn a_wall_a_later_member_closes_keeps_its_cuts_in_every_order() {
    let mut held: Option<BTreeMap<String, EntityKind>> = None;
    for order in [[0, 1, 2, 3], [1, 2, 3, 0], [3, 2, 1, 0], [2, 0, 3, 1]] {
        let doc = ProfileDoc::empty_derived("a_stack_and_a_post", Tol::witness());
        let (doc, disc) = prism(doc, disc(1.0), 2.0);
        let mut parts = Vec::new();
        let mut doc = doc;
        for height in [0.0, 2.0, 4.0] {
            let up = axes_at([0.0, 0.0, height], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
            let (d, part) = in_world(doc, disc, &up, Tol::witness());
            doc = d;
            parts.push(Operand::Node(part));
        }
        let (doc, post) = block(doc, [-2.0, -0.2, 1.5], [-0.4, 0.3, 7.0]);
        parts.push(post);
        let (doc, union) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(order.map(|i: usize| parts[i].clone().into()).to_vec()),
            },
        );
        let ev = run(&doc, union);
        let names = names(&ev, union);
        // Two caps, three bands in two halves each, and the post's six.
        assert_eq!(count(&names, EntityKind::Face), 14, "{order:?}");
        match &held {
            Some(held) => assert_eq!(&names, held, "{order:?}"),
            None => held = Some(names),
        }
    }
}

/// **Three members' edges on one line, two of them end to end along the
/// third**: a rod and two skirts, each a third of a turn round it, flush
/// with its top rim. The union takes out the point where the skirts' arcs
/// meet, a join that states nothing where the rod's rim lies along both,
/// and the rows between faces and edges are the same in every member
/// order, those that say the skirts' walls are one among them. A row at a
/// vertex is a step's own, and turns on which member the step folds in.
#[test]
fn an_arc_two_skirts_share_with_a_rod_loses_no_row_in_any_order() {
    let mut held = None;
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let tol = Tol::witness();
        let mut doc = ProfileDoc::empty_derived("a_rod_and_two_skirts", tol);
        let mut about = |outline: Vec<(f64, f64)>, parts: u32, from: f64| {
            let (d, section) = insert(
                doc.clone(),
                Node::Profile(ProfileProgram {
                    loops: vec![LoopProgram::polygon(outline).unwrap().into()],
                    ids: Vec::new(),
                    on: None,
                }),
            );
            let turn = Formula::turn_over(parts.into()).unwrap();
            let up = crate::fixture::along_y();
            let (d, solid) = insert(
                d,
                crate::fixture::revolve_about(section, (0.0, 0.0), up, turn),
            );
            let (s, c) = f64::to_radians(from).sin_cos();
            let at = axes_at([0.0; 3], [c, s, 0.0], [0.0, 0.0, 1.0]);
            let (d, placed) = in_world(d, Operand::output(solid, 0), &at, tol);
            doc = d;
            Operand::Node(placed)
        };
        let rod = about(
            vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            1,
            40.0,
        );
        let skirt = vec![(1.0, 0.0), (2.0, 0.0), (1.0, 1.0)];
        let near = about(skirt.clone(), 3, 0.0);
        let far = about(skirt, 3, 120.0);
        let parts = [rod, near, far];
        let members = order.map(|i| parts[i].clone().into()).to_vec();
        let (doc, union) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(members),
            },
        );
        let ev = run(&doc, union);
        let rows: BTreeSet<_> = ev
            .value(union)
            .expect("the union has a value")
            .coincidences
            .iter()
            .filter(|r| {
                r.cells.iter().all(|c| {
                    matches!(c, NamedCell::Entity { name, .. } if name.kind != EntityKind::Vertex)
                })
            })
            .map(|r| {
                let mut cells = r.cells.clone();
                cells.sort();
                (cells, format!("{:?} at {:?}", r.relation, r.site))
            })
            .collect();
        let of = |node: &Operand| match node {
            Operand::Node(id) => doc.output(*id, 0).expect("a placed copy"),
            other => panic!("a member is a node: {other:?}"),
        };
        let skirts = [&parts[1], &parts[2]].map(of);
        let walls = rows
            .iter()
            .filter(|(cells, _)| {
                let on = |v| {
                    cells.iter().any(
                        |c| matches!(c, NamedCell::Entity { input, name } if *input == v && name.kind == EntityKind::Face),
                    )
                };
                on(skirts[0]) && on(skirts[1])
            })
            .count();
        assert!(walls >= 2, "both walls of the skirts are one, {order:?}");
        match &held {
            Some(held) => assert_eq!(&rows, held, "{order:?}"),
            None => held = Some(rows),
        }
    }
}

/// **A ring's cap and a block over part of it unite alike in both member
/// orders**, wherever the ring's seam stood: the cap's rim is one spline
/// edge, joined from pieces of the cap's. *Breaks if* a piece that was cut
/// before the graft is read back to the other operand: the rim is then no
/// edge of the cap's, and a spline has no other reading.
#[test]
fn a_rings_cap_and_a_block_name_alike_in_both_orders() {
    for seam in [0.0, 60.0] {
        let [cap_first, block_first] = [false, true].map(|flip| {
            let doc = ProfileDoc::empty_derived("a_cap_and_a_block", Tol::witness());
            let (doc, ring) = ring(doc, seam);
            let (doc, cap) = less(doc, ring, [-3.0, -3.0, -1.0], [0.8, 3.0, 1.0]);
            let (doc, slab) = block(doc, [0.0, -2.0, 0.02], [3.0, 2.0, 1.0]);
            let mut members = vec![Operand::Node(cap), slab];
            if flip {
                members.reverse();
            }
            let members = Bodies::spelled(members.into_iter().map(Into::into).collect());
            let (doc, union) = insert(doc, Node::Union { members });
            let ev = run(&doc, union);
            (names(&ev, union), volume(&ev, union))
        });
        assert_eq!(cap_first.0, block_first.0, "seam at {seam}");
        close(cap_first.1, block_first.1, "the two orders");
    }
}

/// **A wall whose seam is cut in two loses the half that divides it and keeps
/// the half that closes it**: a hole across the seam and a slot from it to the
/// top leave a strip of the wall that touches the rest along the upper half
/// alone. The strip glues, and the lower half stays the wall's own seam. So
/// the solid has the faces that it has with its seam clear of the cuts.
/// *Breaks if* the glue takes a face's own seam for one that it made.
#[test]
fn a_wall_keeps_its_own_seam_where_a_strip_of_it_is_glued_back() {
    let cut = |seam: f64| {
        let doc = ProfileDoc::empty_derived("half_a_seam", Tol::witness());
        let (doc, [collar, _]) = placed_collars(doc, [seam, 0.0], [1.0; 3]);
        let (doc, holed) = less(doc, collar, [0.3, -0.2, 0.75], [2.0, 0.5, 1.25]);
        let (doc, cut) = less(doc, Operand::Node(holed), [0.3, 0.3, 1.0], [2.0, 0.5, 3.0]);
        let ev = run(&doc, cut);
        (faces_and_ties(&ev, cut), volume(&ev, cut))
    };
    let (across, clear) = (cut(0.0), cut(90.0));
    assert_eq!(across.0, (9, 0), "the seam under the cuts");
    assert_eq!(across.0, clear.0, "wherever the seam stood");
    close(across.1, clear.1, "wherever the seam stood");
}

/// **A block less a ring's cap and a post across its seam builds in both tool
/// orders**, one solid. Beside the block alone the cap glues over its seam,
/// and the post's hole keeps the seam in the solid, so a crossing on it is
/// read at a vertex that the pair's own result has lost. *Breaks if* a
/// judgement's crossing goes with the vertex it was read at. *Not yet* the
/// same faces and names in both orders:
/// `work/borders/a-post-across-a-ring-caps-seam-gives-other-faces-by-tool-order.md`.
#[test]
fn a_block_less_a_ring_cap_and_a_post_builds_in_both_tool_orders() {
    let [cap_first, post_first] = [false, true].map(|flip| {
        let doc = ProfileDoc::empty_derived("two_tools", Tol::witness());
        let (doc, ring) = ring(doc, 0.0);
        let (doc, cap) = less(doc, ring, [-3.0, -3.0, -1.0], [0.8, 3.0, 1.0]);
        let (doc, slab) = block(doc, [0.5, -2.0, -1.0], [3.0, 2.0, 0.05]);
        let (doc, post) = block(doc, [0.9, -0.2, -2.0], [1.0, 0.2, 2.0]);
        let mut tools = vec![Operand::Node(cap).into(), post.into()];
        if flip {
            tools.reverse();
        }
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: BodyRead::plain(slab),
                tool: Bodies::spelled(tools),
            },
        );
        volume(&run(&doc, cut), cut)
    });
    close(cap_first, post_first, "the two orders");
}
