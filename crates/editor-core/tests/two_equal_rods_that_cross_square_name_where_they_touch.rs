//! **Two equal round rods that cross at right angles** meet in a body whose
//! walls touch at two points, square to both axes, and every seam between the
//! walls runs through both.
//!
//! Where a rod's own edge along its wall runs through the points, each is a
//! point of an edge of its own, which touches the other rod there and lies in
//! nothing else that the result keeps. The point is named by that edge
//! (`crates/editor-core/src/names/README.md`, Vertices), and so the two have a
//! name each. Where no edge of either rod runs through them, nothing tells the
//! two apart, and they are one tied name.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::a_notch_that_touches_a_top_names_in_every_order::alike;
use crate::blocks::{failure, run};
use crate::corpus::body_of;
use crate::fixture::{self, axes_at, in_world, insert, len, step, table};

use editor_core::test_support::{len2, scl};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeValue, FreeVar,
    LoopProgram, Node, ProfileDoc, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    UnitSym, VarDecl, VarName,
    names::{EntityKey, Entry, StableName},
};
use geom_core::Tol;

/// The rods' radius, and where their axes meet.
const R: f64 = 0.6;
const Z: f64 = 1.0;

/// The poses in which an edge of a rod runs through the two points: how far the
/// seams of the rod along z, and of the one along y, are turned from them, in
/// degrees.
const THROUGH: [(f64, f64); 8] = [
    (0.0, 0.0),
    (0.0, 45.0),
    (0.0, 90.0),
    (180.0, 0.0),
    (1.0, 0.0),
    (45.0, 0.0),
    (89.0, 0.0),
    (90.0, 0.0),
];
/// The poses in which none does.
const PAST: [(f64, f64); 4] = [(45.0, 45.0), (90.0, 90.0), (90.0, 45.0), (20.0, 70.0)];

/// Two rods in one document, their radii `rz` and `ry` and the first's length
/// `hz` its variables.
struct Rods {
    doc: ProfileDoc,
    along_z: RecipeNodeId,
    along_y: RecipeNodeId,
}

fn declared(doc: ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let def = VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length,
        value,
        display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: None,
    });
    let name = VarName::from_static(name);
    step(doc, DocEdit::DeclareVar { name, def }).0
}

fn set(doc: &ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let var = doc.var_named(name).expect("declared").into();
    let value = FreeValue::Continuous(value);
    step(doc.clone(), DocEdit::SetVarValue { var, value }).0
}

fn length(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

/// Where the rod along z stands, from `z = from`, its seams turned by `degrees`.
fn upright(from: f64, degrees: f64) -> geom_core::RigidMotion<f64> {
    let (s, c) = degrees.to_radians().sin_cos();
    axes_at([0.0, 0.0, from], [c, s, 0.0], [-s, c, 0.0])
}

fn rods((z_turn, y_turn): (f64, f64)) -> Rods {
    let mut doc = ProfileDoc::empty_derived("two equal rods", Tol::witness());
    for (name, value) in [("rz", R), ("ry", R), ("hz", 4.0)] {
        doc = declared(doc, name, value);
    }
    let mut rod = |radius: &'static str, h: Formula, at: &geom_core::RigidMotion<f64>| {
        let mut profile = fixture::desc(Vec::new());
        profile.loops = vec![
            LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                radius: length(radius),
            }
            .into(),
        ];
        let (d, p) = insert(doc.clone(), Node::Profile(profile));
        let (d, body) = insert(
            d,
            Node::Extrude {
                profile: p.into(),
                distance: h,
                slide: editor_core::straight(),
            },
        );
        let (d, placed) = in_world(d, body, at);
        doc = d;
        placed
    };
    let along_z = rod("rz", length("hz"), &upright(-1.0, z_turn));
    // Turned from +y, extruded toward −y.
    let (s, c) = y_turn.to_radians().sin_cos();
    let across = axes_at([0.0, 3.0, Z], [c, 0.0, s], [-s, 0.0, c]);
    let along_y = rod("ry", len(6.0), &across);
    Rods {
        doc,
        along_z,
        along_y,
    }
}

fn intersected(doc: ProfileDoc, members: [RecipeNodeId; 2]) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Intersect {
            members: Bodies::spelled(members.map(Into::into).to_vec()),
        },
    )
}

/// `16/3 · r³`, which no turn of the seams changes.
fn has_the_volume(doc: &ProfileDoc, members: [RecipeNodeId; 2], label: &str) {
    let (doc, met) = intersected(doc.clone(), members);
    let body = body_of(&run(&doc), met);
    let tol = Tol::witness();
    let measured = topo::test_support::finished(label, body, tol);
    let got = topo::test_support::pinned_volume(label, &measured, tol);
    let want = 16.0 / 3.0 * R.powi(3);
    let band = topo::test_support::pinned_len(tol);
    topo::test_support::assert_volume_near(label, got.volume, got.volume_pad, want, band);
}

#[test]
fn each_point_where_the_rods_touch_has_a_name_in_both_orders() {
    for turns in THROUGH {
        let label = format!("{turns:?}");
        let s = rods(turns);
        let table = alike(&label, &s.doc, &[s.along_z, s.along_y]);
        for x in [-R, R] {
            let alone = vec![vec![format!("{:?}", [x, 0.0, Z])]];
            let names = table.values().filter(|stands| **stands == alone).count();
            assert_eq!(names, 1, "{label}: a name of the point at x = {x} alone");
        }
        has_the_volume(&s.doc, [s.along_z, s.along_y], &label);
    }
}

/// No edge of either rod runs through the points, and the walls that meet
/// there are the same two at both: one name, tied between the two vertices and
/// no others.
#[test]
fn two_points_that_no_edge_tells_apart_are_one_tied_name() {
    for turns in PAST {
        let label = format!("{turns:?}");
        let s = rods(turns);
        let table = alike(&label, &s.doc, &[s.along_z, s.along_y]);
        let ends = [-R, R].map(|x| vec![format!("{:?}", [x, 0.0, Z])]);
        let held: Vec<_> = table
            .values()
            .filter(|stands| ends.iter().any(|end| stands.contains(end)))
            .collect();
        assert_eq!(held, [&ends.to_vec()], "{label}: one name, at both points");
        has_the_volume(&s.doc, [s.along_z, s.along_y], &label);
    }
}

/// `section` extruded by `height`, placed by `at`.
fn prism(
    doc: ProfileDoc,
    section: LoopProgram<Formula>,
    height: f64,
    at: &geom_core::RigidMotion<f64>,
) -> (ProfileDoc, RecipeNodeId) {
    let mut profile = fixture::desc(Vec::new());
    profile.loops = vec![section.into()];
    let (doc, p) = insert(doc, Node::Profile(profile));
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    );
    in_world(doc, body, at)
}

/// The rod along z united from two halves, their joints on its seams.
fn halved(s: &Rods, z_turn: f64) -> (ProfileDoc, RecipeNodeId) {
    let half = |from: f64| {
        LoopProgram::Chain(vec![
            ProgramStep::Start(len2([from, 0.0])),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([-from, 0.0])),
                b: scl(1.0),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])
    };
    let at = upright(-1.0, z_turn);
    let (doc, one) = prism(s.doc.clone(), half(R), 4.0, &at);
    let (doc, other) = prism(doc, half(-R), 4.0, &at);
    insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![one.into(), other.into()]),
        },
    )
}

/// The rod along z with a slot through it, clear of the rod along y.
fn slotted(s: &Rods, z_turn: f64) -> (ProfileDoc, RecipeNodeId) {
    let across = [(-0.1, -2.0), (0.1, -2.0), (0.1, 2.0), (-0.1, 2.0)];
    let section = LoopProgram::polygon(across).unwrap();
    let (doc, slot) = prism(s.doc.clone(), section, 0.3, &upright(2.0, z_turn));
    insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(s.along_z),
            tool: Bodies::spelled(vec![slot.into()]),
        },
    )
}

/// How many points each name of a vertex at a touch stands at, least first.
fn at_the_touches(table: &BTreeMap<String, Vec<Vec<String>>>) -> Vec<usize> {
    let ends = [-R, R].map(|x| vec![format!("{:?}", [x, 0.0, Z])]);
    let mut held: Vec<usize> = table
        .values()
        .filter(|stands| ends.iter().any(|end| stands.contains(end)))
        .map(Vec::len)
        .collect();
    held.sort_unstable();
    held
}

/// A rod that another feature made is read as one drawn whole: one with a slot
/// through it, and one united from two halves. The two joints of the halves
/// run between the same two walls, so they are one line, and where the other
/// rod has no edge through the points nothing tells the two apart
/// (`work/borders/a-rod-united-from-two-halves-ties-the-two-points-where-it-touches-an-equal-rod.md`).
#[test]
fn a_rod_that_was_cut_or_united_names_where_it_touches() {
    for (turns, slot, halves) in [
        ((0.0, 0.0), vec![1, 1], vec![1, 1]),
        ((45.0, 0.0), vec![1, 1], vec![1, 1]),
        ((0.0, 45.0), vec![1, 1], vec![2]),
        ((45.0, 45.0), vec![2], vec![2]),
    ] {
        let s = rods(turns);
        for (what, (doc, rod), want) in [
            ("slotted", slotted(&s, turns.0), slot),
            ("halved", halved(&s, turns.0), halves),
        ] {
            let label = format!("{what}, {turns:?}");
            let table = alike(&label, &doc, &[rod, s.along_y]);
            assert_eq!(at_the_touches(&table), want, "{label}");
        }
    }
}

/// The box from `lo` to `hi`.
fn slab(doc: ProfileDoc, lo: [f64; 3], hi: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let [w, d, h] = std::array::from_fn(|i| hi[i] - lo[i]);
    let section = LoopProgram::polygon([(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)]).unwrap();
    prism(
        doc,
        section,
        h,
        &axes_at(lo, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    )
}

/// **A block that keeps one of the two points, or both**: each point left has a
/// name or the two tie, in all six orders of the three. Where the block cuts
/// through a rod's wall, the pieces of it above and below a point can be of
/// different halves. An edge of the other rod that touches there then meets no
/// one face, and the seams name the point.
#[test]
fn a_block_beside_the_points_names_them_in_every_order() {
    let one_side = ([0.0, -5.0, -5.0], [5.0; 3]);
    let both = ([-5.0, -0.3, -5.0], [5.0; 3]);
    for (turns, kept, want) in [
        ((0.0, 0.0), one_side, vec![1]),
        ((0.0, 45.0), one_side, vec![1]),
        ((45.0, 0.0), one_side, vec![1]),
        ((45.0, 45.0), one_side, vec![1]),
        ((0.0, 0.0), both, vec![1, 1]),
        ((0.0, 45.0), both, vec![1, 1]),
        ((45.0, 0.0), both, vec![1, 1]),
        ((45.0, 45.0), both, vec![2]),
    ] {
        let s = rods(turns);
        let (doc, block) = slab(s.doc.clone(), kept.0, kept.1);
        let label = format!("{turns:?}, from {:?}", kept.0);
        let table = alike(&label, &doc, &[s.along_z, s.along_y, block]);
        assert_eq!(at_the_touches(&table), want, "{label}");
    }
}

/// The same three as two intersects, whichever two meet first and in either
/// order of the second.
#[test]
fn a_block_that_keeps_one_side_names_the_point_as_two_steps() {
    for turns in [(0.0, 0.0), (0.0, 45.0), (45.0, 0.0), (45.0, 45.0)] {
        let s = rods(turns);
        let (doc, block) = slab(s.doc.clone(), [0.0, -5.0, -5.0], [5.0; 3]);
        let [z, y] = [s.along_z, s.along_y];
        for [a, b, last] in [
            [z, y, block],
            [y, z, block],
            [z, block, y],
            [block, z, y],
            [y, block, z],
            [block, y, z],
        ] {
            let (doc, first) = intersected(doc.clone(), [a, b]);
            let label = format!("{turns:?}: {a} and {b}, then {last}");
            let table = alike(&label, &doc, &[first, last]);
            assert_eq!(at_the_touches(&table), [1], "{label}");
        }
    }
}

/// **A block moved off one of the points and back** leaves the other's name as
/// it was: the edge that touches there names it whether or not its twin is in
/// the result.
#[test]
fn a_point_keeps_its_name_while_a_block_comes_and_goes_at_the_other() {
    let s = rods((0.0, 0.0));
    let (doc, block) = slab(s.doc.clone(), [-5.0; 3], [5.0; 3]);
    let members = [s.along_z, s.along_y, block].map(Into::into).to_vec();
    let (doc, met) = insert(
        doc,
        Node::Intersect {
            members: Bodies::spelled(members),
        },
    );
    let stood_from = |doc: &ProfileDoc, x: f64| {
        let at = axes_at([x, -5.0, -5.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        fixture::pin(doc.clone(), block, &at, &EvalOptions::default())
    };
    let right = |doc: &ProfileDoc, points: usize| {
        let held = vertices(&run(doc), met);
        let at = |x: f64| -> Vec<StableName> {
            let there = held.iter().filter(|(_, xs)| xs[..] == [x]);
            there.map(|(name, _)| name.clone()).collect()
        };
        assert_eq!(at(-R).len() + at(R).len(), points);
        let [name] = &at(R)[..] else {
            panic!("one name of the right point: {held:?}")
        };
        name.clone()
    };
    let before = right(&doc, 2);
    let off = stood_from(&doc, 0.0);
    assert_eq!(right(&off, 1), before, "the left point gone");
    let back = stood_from(&off, -5.0);
    assert_eq!(right(&back, 2), before, "and back");
}

/// Each name of a vertex → the x of every vertex it holds.
fn vertices(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeMap<StableName, Vec<f64>> {
    let body = body_of(ev, node);
    table(ev, node)
        .iter()
        .filter_map(|(name, entry)| {
            let held = match entry {
                Entry::Unique(e) => std::slice::from_ref(e),
                Entry::Tied(es) => es,
            };
            let xs: Vec<f64> = held
                .iter()
                .filter_map(|e| match e.key {
                    EntityKey::Vertex(v) => Some(topo::readback::vertex_point(&body, v).unwrap().x),
                    _ => None,
                })
                .collect();
            (!xs.is_empty()).then(|| (name.clone(), xs))
        })
        .collect()
}

/// **A name stays with its point through an edit**, or names nothing after
/// it: never the other point. The rod made longer, moved along its axis, and
/// both rods made thicker keep both; one made thinner than the other parts each
/// point, and what was a point there may be none.
#[test]
fn an_edit_never_moves_a_name_to_the_other_point() {
    // Both rods' edges through the points, and either's alone.
    for turns in [(0.0, 0.0), (0.0, 45.0), (45.0, 0.0)] {
        let s = rods(turns);
        let (doc, met) = intersected(s.doc.clone(), [s.along_z, s.along_y]);
        let before = vertices(&run(&doc), met);
        assert_eq!(before.len(), 2, "{turns:?}: {before:?}");
        let moved = fixture::pin(
            doc.clone(),
            s.along_z,
            &upright(-1.5, turns.0),
            &EvalOptions::default(),
        );
        let thicker = set(&set(&doc, "rz", 0.7), "ry", 0.7);
        let mut edits = vec![
            ("longer", set(&doc, "hz", 5.0), true),
            ("moved along its axis", moved, true),
            ("both thicker", thicker, true),
        ];
        // Two rods a hair apart in radius cost seconds each, so one pose.
        if turns == (0.0, 0.0) {
            edits.extend([
                ("the rod along y thinner", set(&doc, "ry", 0.59), false),
                ("the rod along z thinner", set(&doc, "rz", 0.59), false),
            ]);
        }
        for (label, edited, stays) in edits {
            let ev = run(&edited);
            assert!(failure(&ev, met).is_none(), "{turns:?}, {label}");
            let after = vertices(&ev, met);
            for (name, xs) in &before {
                let [x] = xs[..] else {
                    panic!("{turns:?}: a name of two points: {name}")
                };
                match after.get(name) {
                    Some(now) => assert!(
                        now.iter().all(|n| n.signum() == x.signum()),
                        "{turns:?}, {label}: {name} was at x = {x} and is at {now:?}"
                    ),
                    None => assert!(!stays, "{turns:?}, {label}: {name} is gone"),
                }
            }
        }
    }
}
