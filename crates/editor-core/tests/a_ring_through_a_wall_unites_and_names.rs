//! **A cylinder unites with a whole ring that passes through its wall**:
//! a mug and its handle, the handle written as a full tube standing
//! upright and centred on the wall. A ring through a block is the same
//! shape at a small part of the cost. The ring's two bands each hold a wrap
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
    Bodies, BodyRead, CancelToken, EntityKind, EvalOptions, Evaluation, Formula, LoopProgram,
    MeridianEnd, Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg, StableName,
    TubeWindow, evaluate,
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
            loops: vec![section],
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

#[test]
fn a_seam_a_hole_divides_stays_as_pieces_of_the_rings_edge() {
    let drilled = Ring {
        drilled: true,
        ..LINK
    };
    let mut spelled = Vec::new();
    for ring_first in [false, true] {
        let (ev, union) = unite(Wall::Block, drilled, ring_first);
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
