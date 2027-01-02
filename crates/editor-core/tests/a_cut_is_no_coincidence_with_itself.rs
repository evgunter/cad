//! **A cut is no coincidence with itself**: where an edge of one body
//! passes through a face of the other, the vertex the cut mints there is on
//! the face by the crossing, and no decision puts it there. So a cut across
//! a rounded outline, with nothing of the two bodies touching, states no
//! coincidence and the checks have nothing to say. A coincidence the two
//! bodies do have at the cut still says so.
//!
//! The kernel's rows, edge kind by face kind, are
//! `topo::boolean::reduce`'s `crossed_end_rows`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, failure, run};
use crate::fixture::{
    against, along_x, ang, band, insert, len, len2, plane_on, revolve_about, scl,
};
use editor_core::{
    Advisory, CheckFinding, ChecksConfig, EntityKind,
    EntityKind::{Edge, Face, Vertex},
    Evaluation, Formula, Frame, LoopProgram, NamedCell, Node, Operand, ProfileDoc, ProfileProgram,
    ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, Severity, ValuePayload,
};
use geom_core::Tol;
use topo::DecisionSite;

/// A profile of one loop, inserted.
fn profile(doc: ProfileDoc, outline: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// `outline` extruded by `height`.
fn extruded(
    doc: ProfileDoc,
    outline: LoopProgram<Formula>,
    height: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = profile(doc, outline);
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

/// The half disc of radius 5 on `x ≥ 0`: one arc from `(0, −5)` to
/// `(0, 5)` and the line back, four high.
fn half_disc() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a_cut_is_no_coincidence_with_itself", Tol::witness());
    let arc = ProgramArcData::Bulge {
        target: ProgramTarget::Point(len2([0.0, 5.0]).into()),
        b: scl(1.0),
    };
    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, -5.0]).into()),
        ProgramStep::ArcTo(arc),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    extruded(doc, outline, 4.0)
}

/// The first output of `body` turned by `angle` about `axis` and moved by
/// `to`, in `target`'s space.
fn placed(
    doc: ProfileDoc,
    target: RecipeNodeId,
    body: RecipeNodeId,
    (axis, angle): ([f64; 3], f64),
    to: [f64; 3],
) -> (ProfileDoc, RecipeNodeId) {
    let at = Frame::rotate_then_translate(axis, angle, to, band()).unwrap();
    against(doc, target, Operand::output(body, 0), &at)
}

/// A cut evaluated.
struct Cut {
    doc: ProfileDoc,
    ev: Evaluation<f64>,
    node: RecipeNodeId,
}

/// `from` less `tool`, which must build.
fn cut(doc: ProfileDoc, from: RecipeNodeId, tool: RecipeNodeId) -> Cut {
    let (doc, node) = insert(
        doc,
        Node::Subtract {
            from: from.into(),
            tool: tool.into(),
        },
    );
    let ev = run(&doc);
    assert!(failure(&ev, node).is_none(), "{:?}", failure(&ev, node));
    Cut { doc, ev, node }
}

impl Cut {
    /// What the checks say of coincidences nothing proves.
    fn cautions(&self) -> Vec<CheckFinding> {
        let cfg = ChecksConfig {
            connectedness: Advisory::Off,
            at_rest: Severity::Off,
            unproven_coincidence: Advisory::Warn,
            unused: Advisory::Off,
        };
        let stop = editor_core::Stop::default();
        editor_core::run_checks(&self.doc, &self.ev, &cfg, &stop, Tol::witness())
            .expect("the checks run")
            .findings
    }

    /// The kinds of the two cells each vertex identity the cut decided
    /// relates, the kept body's first.
    fn fused(&self) -> Vec<[EntityKind; 2]> {
        let kind = |cell: &NamedCell| match cell {
            NamedCell::Entity { name, .. } => name.kind,
            other => panic!("a cut relates cells of its two bodies: {other:?}"),
        };
        let value = self.ev.value(self.node).expect("the cut evaluated");
        value
            .coincidences
            .iter()
            .filter(|row| row.site == DecisionSite::VertexFusion)
            .map(|row| [kind(&row.cells[0]), kind(&row.cells[1])])
            .collect()
    }

    /// The cut decided no vertex identity, and the checks say nothing.
    fn assert_quiet(&self, what: &str) {
        let (fused, cautions) = (self.fused(), self.cautions());
        assert!(
            fused.is_empty() && cautions.is_empty(),
            "{what}: {fused:?}, {cautions:?}"
        );
    }

    /// The result's face, edge and vertex counts, and whether it has a
    /// vertex at each of `at`.
    fn body(&self, at: &[[f64; 3]]) -> [usize; 3] {
        let value = self.ev.value(self.node).expect("the cut evaluated");
        let ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. }) = &value.payload
        else {
            panic!("the cut leaves a body");
        };
        let body = body.body();
        for p in at {
            assert!(
                body.vertex_points().any(|(_, q)| {
                    (q.x - p[0]).abs() + (q.y - p[1]).abs() + (q.z - p[2]).abs() < 1e-9
                }),
                "a vertex at {p:?}"
            );
        }
        [
            body.faces().count(),
            body.edges().count(),
            body.vertices().count(),
        ]
    }
}

/// **A box standing across a rounded outline cuts it with no caution**:
/// its side at `x = 3` crosses each rim of the half disc twice, at
/// `y = ±4`, and nothing of the two bodies touches. Red, with four
/// cautions, where the piece of a rim past a crossing is decided against
/// the side that made it.
#[test]
fn a_box_across_a_rounded_outline_cuts_it_with_no_caution() {
    let (doc, disc) = half_disc();
    let (doc, side) = block_on(doc, disc, (3.0, 10.0), (-10.0, 10.0), -1.0, 6.0);
    let cut = cut(doc, disc, side);
    cut.assert_quiet("the cut");
    let corners = [-4.0, 4.0].map(|y| [0.0, 4.0].map(|z| [3.0, y, z]));
    assert_eq!(cut.body(corners.as_flattened()), [6, 12, 8]);
}

/// **A tilted plane through the end cap cuts it with no caution**: the
/// plane through `(2, y, 4)`, falling toward `+x`, crosses the top rim
/// twice, at `y = ±√21`.
#[test]
fn a_tilted_cut_through_an_end_cap_has_no_caution() {
    let (doc, disc) = half_disc();
    let (doc, slab) = block(doc, (-20.0, 20.0), (-20.0, 20.0), 20.0);
    let (doc, slab) = placed(doc, disc, slab, ([0.0, 1.0, 0.0], 0.3), [2.0, 0.0, 4.0]);
    let cut = cut(doc, disc, slab);
    cut.assert_quiet("the cut");
    let y = 21f64.sqrt();
    assert_eq!(cut.body(&[[2.0, y, 4.0], [2.0, -y, 4.0]]), [5, 9, 6]);
}

/// **A split across a rounded outline states no coincidence either**: the
/// plane `x = 3` crosses each rim twice, and the split reads every crossing
/// of an edge before it cuts it.
#[test]
fn a_split_across_a_rounded_outline_states_no_coincidence() {
    let (doc, disc) = half_disc();
    let tool = plane_on(&doc, disc, [3.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let target = disc.into();
    let (doc, split) = insert(doc, Node::Split { target, tool });
    let ev = run(&doc);
    let value = ev.value(split).expect("the split evaluated");
    assert!(value.coincidences.is_empty(), "{:?}", value.coincidences);
}

/// **Straight edges through a rounded wall cut it with no caution**: a
/// slot narrower than the half disc and inside its height sends four
/// edges through the wall.
#[test]
fn a_slot_into_a_rounded_wall_has_no_caution() {
    let (doc, disc) = half_disc();
    let (doc, slot) = block_on(doc, disc, (2.0, 10.0), (-3.0, 3.0), 1.0, 2.0);
    let cut = cut(doc, disc, slot);
    cut.assert_quiet("the cut");
    let mouth = [-3.0, 3.0].map(|y| [1.0, 3.0].map(|z| [4.0, y, z]));
    assert_eq!(cut.body(mouth.as_flattened()), [9, 18, 12]);
}

/// **A plane through the arc's own end keeps that coincidence**, and only
/// that: the box's side runs from `(0, −5)`, where the outline's arc and
/// line meet, across the arc again at `(5 sin 60°, 5 sin 30°)`.
#[test]
fn a_plane_through_the_arcs_own_end_still_says_so() {
    let (doc, disc) = half_disc();
    let (doc, tool) = block(doc, (0.0, 20.0), (-10.0, 20.0), 6.0);
    let turn = ([0.0, 0.0, 1.0], -30f64.to_radians());
    let (doc, tool) = placed(doc, disc, tool, turn, [0.0, -5.0, -1.0]);
    let cut = cut(doc, disc, tool);
    assert_eq!(cut.fused(), [[Vertex, Face]; 2]);
    let (x, y) = (5.0 * 0.75f64.sqrt(), 2.5);
    assert_eq!(cut.body(&[[x, y, 0.0], [x, y, 4.0]]), [5, 9, 6]);
}

/// **A plane through a vertex between two arcs keeps that coincidence**:
/// the disc is two arcs meeting at 60° and 240°, and the box's side at
/// `x = 2.5` passes through the first joint and crosses the other arc.
#[test]
fn a_plane_through_an_outlines_vertex_still_says_so() {
    let doc = ProfileDoc::empty_derived("a_plane_through_a_vertex", Tol::witness());
    let outline = LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]).into(),
        radius: len(5.0),
        n: 2,
        phase: ang(60f64.to_radians()),
    };
    let (doc, disc) = extruded(doc, outline, 4.0);
    let (doc, tool) = block_on(doc, disc, (2.5, 10.0), (-10.0, 10.0), -1.0, 6.0);
    let cut = cut(doc, disc, tool);
    assert_eq!(cut.fused(), [[Vertex, Face]; 2]);
    let y = 5.0 * 0.75f64.sqrt();
    assert_eq!(cut.body(&[[2.5, -y, 0.0], [2.5, -y, 4.0]]), [4, 6, 4]);
}

/// **An edge of the tool standing on the arc keeps that coincidence**:
/// two faces of the tool meet at `(3, 4, 4)`, on the top rim.
#[test]
fn a_tools_edge_on_the_arc_still_says_so() {
    let (doc, disc) = half_disc();
    let (doc, tool) = block(doc, (0.0, 10.0), (-14.0, 0.0), 20.0);
    let tilt = 0.35f64;
    // Turned about its long edge's line, and slid ten down its own `z`, so
    // the edge runs through `(3, 4, 4)`.
    let to = [3.0, 4.0 + 10.0 * tilt.sin(), 4.0 - 10.0 * tilt.cos()];
    let (doc, tool) = placed(doc, disc, tool, ([1.0, 0.0, 0.0], tilt), to);
    let cut = cut(doc, disc, tool);
    assert_eq!(cut.fused(), [[Edge, Edge]]);
    assert_eq!(cut.body(&[[3.0, 4.0, 4.0]]), [6, 12, 8]);
}

/// **A plane tangent to the arc keeps that coincidence**: it touches the
/// top rim at `(5, 0, 4)` and crosses it nowhere.
#[test]
fn a_plane_tangent_to_the_arc_still_says_so() {
    let (doc, disc) = half_disc();
    let (doc, tool) = block(doc, (-3.0, 3.0), (-3.0, 3.0), 5.0);
    let tilt = ([0.0, 1.0, 0.0], 45f64.to_radians());
    let (doc, tool) = placed(doc, disc, tool, tilt, [5.0, 0.0, 4.0]);
    let cut = cut(doc, disc, tool);
    assert_eq!(cut.fused(), [[Edge, Face]]);
    assert_eq!(cut.body(&[]), [4, 6, 4]);
}

/// A profile turned once about its own `x`.
fn revolved(doc: ProfileDoc, outline: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = profile(doc, outline);
    let turn = Formula::turn_over(1).expect("a whole turn");
    insert(doc, revolve_about(p, (0.0, 0.0), along_x(), turn))
}

/// **A ring sunk across a block's side cuts it with no caution**: its
/// tube's circles and the block's edge cross each other's faces, and
/// neither body holds a point of the other's outline.
#[test]
fn a_ring_across_a_blocks_side_has_no_caution() {
    let doc = ProfileDoc::empty_derived("a_ring_across_a_side", Tol::witness());
    let (doc, base) = block(doc, (0.0, 10.0), (0.0, 10.0), 4.0);
    let tube = LoopProgram::Circle {
        centre: len2([0.0, 3.0]).into(),
        radius: len(1.0),
    };
    let (doc, ring) = revolved(doc, tube);
    let up = ([0.0, 1.0, 0.0], -90f64.to_radians());
    let (doc, ring) = placed(doc, base, ring, up, [0.3, 5.0, 3.6]);
    cut(doc, base, ring).assert_quiet("the ring");
}

/// **Two equal rods crossing keep the identities at their nodes, and
/// those alone**: the upright rod's seams run through the two nodes, where
/// the walls are tangent, and every other place a rim or a seam meets the
/// other wall is a crossing.
#[test]
fn equal_rods_crossing_keep_the_identities_at_their_nodes() {
    let doc = ProfileDoc::empty_derived("equal_rods", Tol::witness());
    let rod = |phase: f64| LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]).into(),
        radius: len(2.0),
        n: 2,
        phase: ang(phase),
    };
    let (doc, upright) = extruded(doc, rod(90f64.to_radians()), 12.0);
    let (doc, across) = extruded(doc, rod(0.3), 12.0);
    let turn = ([0.0, 1.0, 0.0], 90f64.to_radians());
    let (doc, across) = placed(doc, upright, across, turn, [-6.0, 0.0, 6.0]);
    let cut = cut(doc, upright, across);
    assert_eq!(cut.fused(), [[Edge, Face]; 2]);
    assert_eq!(cut.body(&[[0.0, 2.0, 6.0], [0.0, -2.0, 6.0]]), [8, 12, 8]);
}
