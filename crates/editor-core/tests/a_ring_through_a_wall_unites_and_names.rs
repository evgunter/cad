//! **A cylinder unites with a whole ring that passes through its wall**:
//! a mug and its handle, the handle written as a full tube standing
//! upright and centred on the wall. The ring's two bands each hold a wrap
//! edge, the seam a face closed round the ring needs. The wall cuts each
//! band open, so where the seam falls outside the wall it is left between
//! two pieces of one band, and the merge glues the pieces across it: the
//! body and its names are the same wherever the ring's seam stands.
//!
//! A hole drilled across the seam leaves two stretches of it between the
//! same two pieces. The merge glues no run whose pieces share two edges,
//! so the stretches stay, each named as a piece of the ring's own edge
//! (`names/README.md`, "Flush edges").
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use editor_core::names::Entry;
use editor_core::test_support::{axes_at, in_world, len};
use editor_core::{
    Bodies, BodyRead, CancelToken, EntityKind, EvalOptions, Evaluation, LoopProgram, MeridianEnd,
    Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg, StableName, TubeWindow,
    evaluate,
};
use geom_core::Tol;

use crate::fixture::{insert, table};

/// The cylinder's radius and height, metres.
const CUP: (f64, f64) = (0.04, 0.09);
/// The ring's major radius, metres.
const MAJOR: f64 = 0.025;
/// The ring's minor radius, metres.
const MINOR: f64 = 0.005;

/// What the ring is built as.
#[derive(Clone, Copy)]
struct Ring {
    major: f64,
    /// Where the ring's seam stands, in degrees round it from the point
    /// farthest from the cylinder's axis.
    seam: f64,
    /// A rod of this radius drilled through the ring square to its plane,
    /// at the point farthest from the cylinder's axis.
    drilled: Option<f64>,
}

const HANDLE: Ring = Ring {
    major: MAJOR,
    seam: 0.0,
    drilled: None,
};

fn rod(doc: ProfileDoc, (radius, height): (f64, f64)) -> (ProfileDoc, RecipeNodeId) {
    let (doc, section) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                radius: len(radius),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(height),
        },
    )
}

/// The union of the cylinder and the ring, the ring first where
/// `ring_first`: its evaluation and its node.
fn unite(ring: Ring, ring_first: bool) -> (Evaluation<f64>, RecipeNodeId) {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty_derived("a_ring_through_a_wall", tol);
    let (doc, cup) = rod(doc, CUP);
    let (doc, tube) = insert(
        doc,
        Node::Tube {
            major_radius: len(ring.major),
            window: TubeWindow::Full,
            minor_radius: len(MINOR),
        },
    );
    let (s, c) = ring.seam.to_radians().sin_cos();
    let upright = axes_at([CUP.0, 0.0, CUP.1 / 2.0], [c, 0.0, s], [-s, 0.0, c]);
    let (mut doc, mut handle) = in_world(doc, tube, &upright, tol);
    if let Some(radius) = ring.drilled {
        let (d, drill) = rod(doc, (radius, 8.0 * MINOR));
        let across = axes_at(
            [CUP.0 + ring.major, 4.0 * MINOR, CUP.1 / 2.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        let (d, drill) = in_world(d, drill, &across, tol);
        (doc, handle) = insert(
            d,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(handle)),
                tool: Bodies::spelled(vec![Operand::Node(drill).into()]),
            },
        );
    }
    let here = axes_at([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, cup) = in_world(doc, cup, &here, tol);
    let mut members = vec![Operand::Node(cup), Operand::Node(handle)];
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

#[test]
fn a_ring_through_a_wall_unites_and_keeps_its_names() {
    let (ev, union) = unite(HANDLE, false);
    let body = crate::corpus::body_of(&ev, union);
    topo::validate_geometric(&body, Tol::witness()).expect("sound at tier 3");
    let held = names(&ev, union);
    // Two caps, two halves of the wall, two bands of the ring outside it.
    assert_eq!(count(&held, EntityKind::Face), 6, "each band is one face");
    assert_eq!(count(&held, EntityKind::Edge), 14);
    assert_eq!(count(&held, EntityKind::Vertex), 8);
    for (what, ring, ring_first) in [
        ("the ring listed first", HANDLE, true),
        (
            "a larger ring",
            Ring {
                major: 0.027,
                ..HANDLE
            },
            false,
        ),
        (
            "the ring's seam inside the wall",
            Ring {
                seam: 180.0,
                ..HANDLE
            },
            false,
        ),
    ] {
        let (ev, union) = unite(ring, ring_first);
        assert_eq!(names(&ev, union), held, "{what}");
    }
}

#[test]
fn a_seam_a_hole_divides_stays_as_pieces_of_the_rings_edge() {
    let drilled = Ring {
        drilled: Some(0.001),
        ..HANDLE
    };
    let mut spelled = Vec::new();
    for ring_first in [false, true] {
        let (ev, union) = unite(drilled, ring_first);
        let seams = table(&ev, union)
            .iter()
            .filter(|(name, _)| on_the_rings_seam(name))
            .map(|(name, entry)| {
                let held = match entry {
                    Entry::Unique(_) => 1,
                    Entry::Tied(es) => es.len(),
                };
                (undigested(name), held)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            seams.iter().map(|(_, n)| n).sum::<usize>(),
            4,
            "the hole leaves two stretches of the seam in each band: {seams:?}"
        );
        spelled.push(seams);
    }
    assert_eq!(spelled[0], spelled[1], "in either member order");
}
