//! **A split through a block whose two bores cross is named** (`names/README.md`,
//! Vertices). The bores meet along splines, which place no point and so say no
//! way along them, and a half joins what the cut left of the two arcs they meet
//! in. The split's own records say which side of each crossing a half holds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use editor_core::names::{Entry, NameRef, Sense};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::test_support::{axes_at, evaluate, in_world, len, moves_at};
use editor_core::{
    Bodies, CancelToken, EvalOptions, Formula, Frame, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, RecipeNodeId, RoleSeg, SplitHalf, StableName,
};
use geom_core::Tol;

use crate::fixture::{half, insert};

/// `outline` extruded by `height` and stood at `at`.
fn solid(
    doc: ProfileDoc,
    outline: LoopProgram<Formula>,
    height: f64,
    at: &Frame,
) -> (ProfileDoc, RecipeNodeId) {
    let section = Node::Profile(ProfileProgram {
        loops: vec![outline],
        ids: Vec::new(),
        on: None,
    });
    let (doc, section) = insert(doc, section);
    let (doc, solid) = insert(
        doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    );
    in_world(doc, solid, at, Tol::witness())
}

/// The block 4 square and 2 high on `z = 0`, less a bore of radius 0.6 about
/// `z` and one of 0.4 along `y` at `z = 1`.
fn bored_block() -> (ProfileDoc, RecipeNodeId) {
    let disc = |r| LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: len(r),
    };
    let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let doc = ProfileDoc::empty_derived("two_bores_cross", Tol::witness());
    let block = LoopProgram::polygon(square).unwrap();
    let (doc, block) = solid(doc, block, 2.0, &axes_at([0.0; 3], x, y));
    let (doc, up) = solid(doc, disc(0.6), 4.0, &axes_at([0.0, 0.0, -1.0], x, y));
    let (doc, across) = solid(doc, disc(0.4), 6.0, &axes_at([0.0, -3.0, 1.0], z, x));
    insert(
        doc,
        Node::Subtract {
            from: block.into(),
            tool: Bodies::spelled(vec![Operand::Node(up).into(), Operand::Node(across).into()]),
        },
    )
}

/// `bored` split by the plane that holds the tangent at azimuth 0.4 of the
/// circle of `radius` about `z` on `z = 0`, and leans 0.3 in over it.
fn split(doc: ProfileDoc, bored: RecipeNodeId, radius: f64) -> (ProfileDoc, RecipeNodeId) {
    let ((sp, cp), (sf, cf)) = (0.3_f64.sin_cos(), 0.4_f64.sin_cos());
    let on = [radius * cf, radius * sf, 0.0];
    let at = axes_at(on, [-sf, cf, 0.0], [-sp * cf, -sp * sf, cp]);
    let placed = editor_core::Placed::of(&doc, Vec::new(), moves_at(&at));
    let world = Operand::Var(editor_core::VarId::WORLD);
    let (doc, datum) = insert(doc, Node::datum(world, placed.bundle()));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    insert(
        doc,
        Node::Split {
            target: bored.into(),
            tool: RoleRead::through(Operand::Var(frame), PoseRole::Xy),
        },
    )
}

/// `sense` of the crossing of `edge` read against the other half: a seam names
/// its other side, and any other line runs out where it ran in.
fn other_half(edge: &StableName, sense: Sense) -> Sense {
    let Sense::Through { entering } = &sense else {
        return sense.flipped();
    };
    let sides = edge.path.iter().find_map(|seg| match seg {
        RoleSeg::Seam { a, b } => Some([a, b]),
        _ => None,
    });
    let [a, b] = sides.expect("a line of two things is a seam");
    let other = if entering.as_slice() == [a.clone()] {
        b
    } else {
        a
    };
    Sense::Through {
        entering: vec![other.clone()],
    }
}

/// **Both halves are named, and agree at every crossing**: where a line runs
/// into one half it runs out of the other. The plane touches the first
/// bore's rim or clears it, and cuts the arcs that the bores meet in each
/// time. *Breaks if* the way along a spline is asked of the spline.
#[test]
fn a_plane_through_the_bores_meeting_names_both_halves() {
    let (mut doc, bored) = bored_block();
    let mut splits = Vec::new();
    for (radius, touches) in [(0.6, true), (0.62, false)] {
        let (next, node) = split(doc, bored, radius);
        doc = next;
        splits.push((radius, touches, node));
    }
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    for (radius, touches, split) in splits {
        if let Some(e) = ev.node_error(split) {
            panic!("a plane at {radius}: {}", e.kind);
        }
        // Line and sense → how many vertices of the half say it.
        let senses = |side| {
            let mut said: BTreeMap<_, usize> = BTreeMap::new();
            let mut touch = Vec::new();
            for (name, entry) in half(&ev, split, side).iter() {
                let Some(RoleSeg::CrossingVertex { edge, sense }) = name.path.first() else {
                    continue;
                };
                let held = match entry {
                    Entry::Unique(_) => 1,
                    Entry::Tied(held) => held.len(),
                };
                if matches!(sense, Sense::Inside | Sense::Outside) {
                    touch.push(sense.clone());
                } else {
                    said.insert((edge.clone(), sense.clone()), held);
                }
            }
            (said, touch)
        };
        let (below, no_touch) = senses(SplitHalf::Below);
        let (above, touch) = senses(SplitHalf::Above);
        let above = above.into_iter().map(|((line, sense), held)| {
            let sense = other_half(&line, sense);
            ((line, sense), held)
        });
        let above: BTreeMap<_, usize> = above.collect();
        // A half cut open along a wall holds that wall's own seam no longer,
        // so only the other half has a vertex on it.
        let shared = |line: &NameRef| {
            let on = |half: &BTreeMap<(NameRef, Sense), usize>| {
                half.keys().any(|(other, _)| other == line)
            };
            on(&below) && on(&above)
        };
        let alone = below
            .keys()
            .chain(above.keys())
            .filter(|(line, _)| !shared(line) && !format!("{line:?}").contains("LateralEdge"));
        let alone: Vec<_> = alone.collect();
        let both = |half: &BTreeMap<(NameRef, Sense), usize>| -> BTreeMap<_, _> {
            let held = half.iter().filter(|((line, _), _)| shared(line));
            held.map(|(said, n)| (said.clone(), *n)).collect()
        };
        assert_eq!(both(&below), both(&above), "a plane at {radius}");
        // The plane crosses the splines between the two bores' walls twice.
        let from = |side: &NameRef| matches!(side.path.first(), Some(RoleSeg::From { .. }));
        let splines = both(&below).into_keys().filter(|(line, _)| {
            matches!(line.path.first(), Some(RoleSeg::Seam { a, b }) if from(a) && from(b))
        });
        assert_eq!(splines.count(), 2, "a plane at {radius}");
        assert_eq!(no_touch, [], "a plane at {radius}");
        if touches {
            // The half that holds the rim says it of both cusps, and the
            // other of its one vertex there.
            assert_eq!(touch, [Sense::Outside], "a plane at {radius}");
            let [(rim, one), (again, other)] = alone[..] else {
                panic!("a plane at {radius} has cusps {alone:?}");
            };
            assert!(rim == again && one != other, "two sides of one rim");
        } else {
            assert_eq!(touch, [], "a plane at {radius}");
            assert!(alone.is_empty(), "a plane at {radius}: {alone:?}");
        }
    }
}
