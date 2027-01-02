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
    Bodies, CancelToken, EvalOptions, Formula, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, RecipeNodeId, RoleSeg, SplitHalf, StableName,
};
use geom_core::Tol;

use crate::fixture::{half, insert};

/// `outline` extruded by `height` and stood at `at`.
fn solid(
    doc: ProfileDoc,
    outline: LoopProgram<Formula>,
    height: f64,
    at: &geom_core::RigidMotion<f64>,
) -> (ProfileDoc, RecipeNodeId) {
    let section = Node::Profile(ProfileProgram {
        loops: vec![outline.into()],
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

/// The block 2 square and 1 high on `z = 0`, less a bore of radius 0.6 about
/// `z` and one of 0.05 along `y` at `z = 0.3`, from the first out to `y = 1`.
fn bored_block() -> (ProfileDoc, RecipeNodeId) {
    let disc = |r| LoopProgram::Circle {
        centre: [len(0.0), len(0.0)].into(),
        radius: len(r),
    };
    let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let doc = ProfileDoc::empty_derived("two_bores_cross", Tol::witness());
    let block = LoopProgram::polygon(square).unwrap();
    let (doc, block) = solid(doc, block, 1.0, &axes_at([0.0; 3], x, y));
    let (doc, up) = solid(doc, disc(0.6), 2.0, &axes_at([0.0, 0.0, -0.5], x, y));
    // Its walls part along the lines at `z = 0.3`.
    let across = axes_at([0.0, 3.0, 0.3], x, z);
    let (doc, across) = solid(doc, disc(0.05), 3.0, &across);
    insert(
        doc,
        Node::Subtract {
            from: block.into(),
            tool: Bodies::spelled(vec![Operand::Node(up).into(), Operand::Node(across).into()]),
        },
    )
}

/// `bored` split by the plane that touches the first bore's rim on `z = 0` at
/// azimuth 1, and leans 0.3 in over it: at `z = 0.3` it leaves that bore's wall
/// through the second bore.
fn split(doc: ProfileDoc, bored: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let ((sp, cp), (sf, cf)) = (0.3_f64.sin_cos(), 1.0_f64.sin_cos());
    let on = [0.6 * cf, 0.6 * sf, 0.0];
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

/// Whether `line` is the seam of an extruded wall, a tool's own included.
fn is_a_walls_seam(line: &StableName) -> bool {
    match line.path.first() {
        Some(RoleSeg::From { of, .. }) => is_a_walls_seam(of),
        first => matches!(first, Some(RoleSeg::LateralEdge(_))),
    }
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
/// into one half it runs out of the other. The plane cuts the second bore
/// open along its seam, so a half holds as one edge what the cut left of two
/// splines that the bores meet in, and it touches the first bore's rim.
/// *Breaks if* the way along a spline is asked of the spline.
#[test]
fn a_plane_through_the_bores_meeting_names_both_halves() {
    let (doc, bored) = bored_block();
    let (doc, split) = split(doc, bored);
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    if let Some(e) = ev.node_error(split) {
        panic!("it builds and names: {}", e.kind);
    }
    // Line and sense → how many vertices of the half say it, and each touch.
    let senses = |side| {
        let mut said: BTreeMap<(NameRef, Sense), usize> = BTreeMap::new();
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
    // A half cut open along a wall holds that wall's own seam no longer, so
    // only the other half has a vertex on it.
    let shared = |line: &NameRef| {
        let on =
            |half: &BTreeMap<(NameRef, Sense), usize>| half.keys().any(|(other, _)| other == line);
        on(&below) && on(&above)
    };
    let both = |half: &BTreeMap<(NameRef, Sense), usize>| -> BTreeMap<_, _> {
        let held = half.iter().filter(|((line, _), _)| shared(line));
        held.map(|(said, n)| (said.clone(), *n)).collect()
    };
    assert_eq!(both(&below), both(&above));
    // The plane crosses the splines between the two bores' walls twice.
    let from = |side: &NameRef| matches!(side.path.first(), Some(RoleSeg::From { .. }));
    let splines = both(&below).into_keys().filter(
        |(line, _)| matches!(line.path.first(), Some(RoleSeg::Seam { a, b }) if from(a) && from(b)),
    );
    assert_eq!(splines.count(), 2);
    // The half that holds the rim says it of both cusps, and the other of its
    // one vertex there.
    assert_eq!((no_touch, touch), (Vec::new(), vec![Sense::Outside]));
    let alone = below
        .keys()
        .chain(above.keys())
        .filter(|(line, _)| !shared(line) && !is_a_walls_seam(line));
    let alone: Vec<_> = alone.collect();
    let [(rim, one), (again, other)] = alone[..] else {
        panic!("the rim has cusps {alone:?}");
    };
    assert!(rim == again && one != other, "two sides of one rim");
}
