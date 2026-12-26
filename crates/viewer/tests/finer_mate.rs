//! **A second pair of picks makes the mate finer** (DESIGN
//! `[placement.placement]`, *Constraints are on equal footing*): each pair
//! landed through the session's door as the panel lands it, the mate's
//! pairs read back one row each, and every one of them picked again, stood
//! off, turned or removed.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::flag_and_pivot::{Scene, flipped, near, posed};

use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::document::{
    Constraint, Coord, Dimension, DocEdit, Formula, FreeVar, Mate, MateSense, Operand,
    ProfileProgram, Sensed, VarKind, VarName,
};
use pncad::geom_core::linalg::{Point3, Vec3};
use viewer::one_mate::Why;
use viewer::placement::{MatePick, PlacementEditor};
use viewer::session::{DocSession, SessionOp};
use viewer::test_support::{MATING_AT, MATING_HEIGHT, block_section, len};

test_utils::gated_to![
    "crates/viewer/src/placement.rs",
    "crates/viewer/src/one_mate.rs",
    "crates/editor-core/src/mate/finer.rs",
    "crates/viewer/tests/flag_and_pivot.rs",
];

const LEFT: usize = 0;
const RIGHT: usize = 1;
/// The plate's half side, and the block's.
const HALF: [f64; 2] = [0.025, 0.02];
const TOP: f64 = MATING_HEIGHT[LEFT];

type Dir = [f64; 3];
const X: Dir = [1.0, 0.0, 0.0];
const BACK_X: Dir = [-1.0, 0.0, 0.0];
const FRONT: Dir = [0.0, -1.0, 0.0];
const REAR: Dir = [0.0, 1.0, 0.0];
const UP: Dir = [0.0, 0.0, 1.0];
const DOWN: Dir = [0.0, 0.0, -1.0];
const SIDES: [Dir; 6] = [X, BACK_X, FRONT, REAR, UP, DOWN];

/// The copy's face, and the plate's.
type Faces = (Dir, Dir);
const REST: Faces = (DOWN, UP);
const RIGHT_LEVEL: Faces = (X, X);
const FRONT_LEVEL: Faces = (FRONT, FRONT);

impl Scene {
    fn faces(&self, (on, to): Faces) -> Vec<MatePick> {
        vec![self.face(RIGHT, on), self.face(LEFT, to)]
    }

    /// Two picks with no row focused, as a person clicks them, landed in one
    /// undo step.
    fn pick_pair(&mut self, tool: &mut PlacementEditor, picks: Vec<MatePick>) {
        let states = self.session.history().len();
        assert_eq!(tool.active(), None, "a pick starts a pair");
        self.give(tool, picks);
        self.lands(tool);
        assert_eq!(self.session.history().len(), states + 1, "one step");
    }

    /// The copy with each of `pairs` landed in turn.
    fn mated(&mut self, pairs: &[Faces]) -> PlacementEditor {
        let mut tool = self.editor();
        for &pair in pairs {
            let picks = self.faces(pair);
            self.pick_pair(&mut tool, picks);
        }
        tool
    }

    /// The bundle's mates, and its values' freedoms.
    fn counts(&self) -> (usize, usize) {
        let bundle = self.bundle();
        let mates = bundle.iter().filter(|c| c.mate().is_some()).count();
        (mates, bundle.len() - mates)
    }

    fn undo(&mut self) {
        let undone = self.session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
        self.session.pump();
    }

    /// How far the copy's face `on` stands off the plate's `to` along `to`'s
    /// outward normal, and how the two face: `1` level, `-1` opposed.
    fn gap(&self, (on, to): Faces) -> (f64, f64) {
        let at = self.stands();
        let on_face = |half: f64, height: f64, d: Dir| {
            let z = if d[2] > 0.0 { height } else { 0.0 };
            Point3::new(half * d[0], half * d[1], z)
        };
        let own = on_face(HALF[RIGHT], MATING_HEIGHT[RIGHT], on);
        let own = Point3::new(own.x + MATING_AT[RIGHT], own.y, own.z);
        let target = on_face(HALF[LEFT], TOP, to);
        let (n, m) = (at.linear * Vec3::from_array(on), Vec3::from_array(to));
        ((at.transform_point(own) - target).dot(m), n.dot(m))
    }

    fn holds(&self, pair: Faces, facing: f64) -> bool {
        let (off, faces) = self.gap(pair);
        off.abs() < 1e-9 && (faces - facing).abs() < 1e-9
    }
}

/// How each row is numbered.
fn numbers(tool: &PlacementEditor) -> Vec<String> {
    (0..tool.rows().len())
        .map(|row| tool.numbered(row).to_string())
        .collect()
}

/// A freshly opened editor lists the rows `tool` does.
fn reopens_alike(scene: &Scene, tool: &PlacementEditor) {
    let fresh = scene.editor();
    let said = |tool: &PlacementEditor| -> Vec<_> {
        (tool.rows().iter().enumerate())
            .map(|(at, row)| (row.key(), row.kind(), tool.chooses_sense(at)))
            .collect()
    };
    assert_eq!(said(tool), said(&fresh));
}

/// **A foot rested, then two sides brought level, then two fronts**: one
/// mate, each pair one undo step, whichever part is picked first. The copy
/// moves only the way each pair asks, and stays on the plate: two faces
/// that look the same way open level, and two that look at each other
/// opposed. Undone, each step gives back the mate before it.
#[test]
fn each_pair_makes_the_mate_finer_in_one_step() {
    for to_first in [false, true] {
        let mut scene = Scene::blocks();
        let mut tool = scene.editor();
        let mut stood = vec![scene.stands()];
        let mut bundles = vec![scene.bundle()];
        for (nth, pair) in [REST, RIGHT_LEVEL, FRONT_LEVEL].into_iter().enumerate() {
            let mut picks = scene.faces(pair);
            if to_first {
                picks.reverse();
            }
            let was = scene.stands().translation;
            scene.pick_pair(&mut tool, picks);
            let moved = scene.stands().translation - was;
            let across = Vec3::from_array(pair.1);
            assert!(
                (moved - across * moved.dot(across)).norm() < 1e-9,
                "moved along {pair:?} alone: {moved:?}"
            );
            stood.push(scene.stands());
            bundles.push(scene.bundle());
            assert_eq!(scene.counts(), (1, [3, 1, 0][nth]), "{pair:?}");
            assert!(scene.holds(REST, -1.0));
            assert_eq!(tool.lit_pairs().len(), 2 * (nth + 1), "every pair is lit");
        }
        assert!(scene.holds(RIGHT_LEVEL, 1.0) && scene.holds(FRONT_LEVEL, 1.0));
        assert_eq!(
            numbers(&tool),
            ["mate 1 pair 1", "mate 1 pair 2", "mate 1 pair 3"]
        );
        reopens_alike(&scene, &tool);
        for (bundle, at) in bundles.iter().zip(&stood).rev().skip(1) {
            scene.undo();
            assert_eq!(&scene.bundle(), bundle);
            assert!((scene.stands().translation - at.translation).norm() < 1e-12);
        }
    }
    // Side against side.
    let mut scene = Scene::blocks();
    scene.mated(&[REST, (BACK_X, X)]);
    assert!(scene.holds(REST, -1.0), "at the plate's height");
    assert!(scene.holds((BACK_X, X), -1.0), "against each other");
}

/// **Any pair that crosses joins, from a mate of any kind**: an edge of the
/// face, an upright edge, a hole's round wall and a rim, each beside a rest
/// and in either order; and a third on a flag picked by its edges.
#[test]
fn edges_and_holes_make_a_mate_finer_too() {
    let near_edge = |scene: &Scene| vec![scene.front_edge(RIGHT, 0.0), scene.front_edge(LEFT, TOP)];
    let upright = |scene: &Scene| {
        [RIGHT, LEFT]
            .map(|body| {
                let half = HALF[body];
                scene.edge(body, scene.edge_named(body, [-half, -half, 0.0], UP))
            })
            .to_vec()
    };
    for rest_first in [true, false] {
        for (what, picks, kind, left) in [
            (
                "an edge of the face",
                &near_edge as &dyn Fn(&Scene) -> _,
                VarKind::Flag,
                1,
            ),
            ("an upright edge", &upright, VarKind::Pivot, 1),
        ] {
            let mut scene = Scene::blocks();
            let mut tool = scene.editor();
            let mut pairs = vec![scene.faces(REST), picks(&scene)];
            if !rest_first {
                pairs.reverse();
            }
            for pair in pairs {
                scene.pick_pair(&mut tool, pair);
            }
            let what = format!("{what}, rest first {rest_first}");
            assert_eq!(scene.counts(), (1, left), "{what}");
            let row = &tool.rows()[0];
            assert_eq!(row.mate_kind().unwrap_or(row.kind()), kind, "{what}");
            assert!(scene.holds(REST, -1.0), "{what}: it rests");
            assert!(
                scene.holds(FRONT_LEVEL, 1.0) || kind == VarKind::Pivot,
                "{what}"
            );
            reopens_alike(&scene, &tool);
            if kind == VarKind::Flag {
                // A side beside the flag of two edges.
                let side = scene.faces(RIGHT_LEVEL);
                scene.pick_pair(&mut tool, side);
                assert_eq!(scene.counts(), (1, 0), "{what}");
                assert!(scene.holds(RIGHT_LEVEL, 1.0) && scene.holds(FRONT_LEVEL, 1.0));
                assert_eq!(numbers(&tool), ["mate 1 pair 1", "mate 1 pair 2"]);
            }
        }
    }
    // The block's front edge on the plate's rear one: the block is turned
    // about, whichever way the two edges run, so both faces lie one side of
    // the line.
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST]);
    let rear = scene.edge_named(LEFT, [0.0, HALF[LEFT], TOP], X);
    let edges = vec![scene.front_edge(RIGHT, 0.0), scene.edge(LEFT, rear)];
    scene.pick_pair(&mut tool, edges);
    assert!(scene.holds(REST, -1.0) && scene.holds((FRONT, REAR), 1.0));

    // Two tubes, the axes read off their bores.
    let mut scene = Scene::tubes();
    let mut tool = scene.editor();
    let rest = scene.faces(REST);
    scene.pick_pair(&mut tool, rest);
    let bores = [RIGHT, LEFT]
        .map(|body| scene.rim_of(body, 0.0, viewer::test_support::TUBE_RADII[0]))
        .into_iter()
        .zip([RIGHT, LEFT])
        .map(|(name, body)| scene.edge(body, name))
        .collect();
    scene.pick_pair(&mut tool, bores);
    assert_eq!(scene.counts(), (1, 1));
    assert!(
        near(scene.at([0.0; 3]), [0.0, 0.0, TOP]),
        "{:?}",
        scene.at([0.0; 3])
    );
}

/// **A pair removed gives back the coarser mate, and the copy stays where it
/// stands**: the last leaves the mate as it was before it, and any other
/// what the rest say, each written as one step. A pair whose sense the mate
/// did not read keeps the copy the way up it is once it is alone.
#[test]
fn a_pair_removed_leaves_what_the_others_say() {
    let pairs = [REST, RIGHT_LEVEL, FRONT_LEVEL];
    for (picked, goes) in [(2, 0), (3, 0), (3, 1)] {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&pairs[..picked]);
        let (stood, states) = (scene.stands(), scene.session.history().len());
        tool.strike(goes, true);
        scene.lands(&mut tool);
        assert_eq!(scene.session.history().len(), states + 1, "one step");
        assert_eq!(tool.rows().len(), picked - 1);
        let now = scene.stands();
        assert!(
            (now.translation - stood.translation).norm() < 1e-9
                && (now.linear.c0 - stood.linear.c0).norm() < 1e-9
                && (now.linear.c2 - stood.linear.c2).norm() < 1e-9,
            "{picked} pairs, {goes} removed: the copy moved from {stood:?} to {now:?}"
        );
        for (nth, &pair) in pairs[..picked].iter().enumerate() {
            let facing = if nth == 0 { -1.0 } else { 1.0 };
            assert!(scene.holds(pair, facing), "{pair:?} where it was");
        }
        let left = scene.counts();
        assert_eq!(
            left,
            (1, if picked == 3 { 1 } else { 3 }),
            "{goes} of {picked}"
        );
        reopens_alike(&scene, &tool);
    }
    // What a removal gives back is measured where the copy stands, so the
    // number it replaces is not lost; one that a finer mate ends is.
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&pairs[..2]);
    tool.type_value(Coord::Slide(None), len(0.007));
    scene.lands(&mut tool);
    let goes = |scene: &Scene, tool: &PlacementEditor| {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = tool
            .proposal(doc, ev, scene.session.tol())
            .expect("a bundle");
        let names = proposal.lets_go(doc).into_iter().map(|(name, _)| name);
        names.collect::<Vec<_>>()
    };
    let mut fewer = tool.clone();
    fewer.strike(1, true);
    assert_eq!(goes(&scene, &fewer), Vec::<&str>::new());
    let front = scene.faces(FRONT_LEVEL);
    scene.give(&mut tool, front);
    assert_eq!(goes(&scene, &tool), ["slide along the line"]);

    // The last pair's removal is the mate before it, to the read.
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&pairs[..1]);
    let before = scene.one_mate().0;
    let level = scene.faces(RIGHT_LEVEL);
    scene.pick_pair(&mut tool, level);
    tool.strike(1, true);
    scene.lands(&mut tool);
    let after = scene.one_mate().0;
    assert_eq!(
        (&after.on, &after.to, after.sense()),
        (&before.on, &before.to, before.sense())
    );

    // A flag of a face and its edge lets go of the edge.
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&pairs[..1]);
    let edges = vec![scene.front_edge(RIGHT, 0.0), scene.front_edge(LEFT, TOP)];
    scene.pick_pair(&mut tool, edges);
    let stood = scene.at([0.0; 3]);
    assert_eq!(tool.rows()[0].coarser(), Some(VarKind::Plane));
    tool.take_second(0);
    scene.lands(&mut tool);
    assert_eq!(
        (tool.rows()[0].kind(), scene.counts()),
        (VarKind::Plane, (1, 3))
    );
    assert!(near(scene.at([0.0; 3]), stood));
}

/// **Every pair of a mate is picked again, turned and stood off alone**, the
/// others staying as they were.
#[test]
fn each_pair_is_edited_by_itself() {
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST, RIGHT_LEVEL, FRONT_LEVEL]);
    // The second pair's side on the copy picked again: its other side.
    tool.focus(1);
    let other = scene.faces((BACK_X, BACK_X));
    scene.give(&mut tool, other);
    scene.lands(&mut tool);
    assert!(scene.holds(REST, -1.0) && scene.holds(FRONT_LEVEL, 1.0));
    assert!(
        scene.holds((BACK_X, BACK_X), 1.0),
        "level on the other side"
    );
    assert_eq!(
        tool.active(),
        Some(1),
        "the pair picked again keeps the picks"
    );
    // Stood off, each along its own face.
    for (row, pair, facing, by) in [
        (0, REST, -1.0, 0.003),
        (1, (BACK_X, BACK_X), 1.0, 0.004),
        (2, FRONT_LEVEL, 1.0, -0.002),
    ] {
        tool.set_offset(row, Some(len(by)));
        scene.lands(&mut tool);
        let (off, faces) = scene.gap(pair);
        assert!(
            (off - by).abs() < 1e-9 && (faces - facing).abs() < 1e-9,
            "{pair:?}: {off}"
        );
        assert_eq!(
            scene.editor().rows()[row]
                .offset()
                .and_then(Formula::literal_value),
            Some(by),
            "its row shows it"
        );
    }
    for (row, pair) in [(0, REST), (1, (BACK_X, BACK_X)), (2, FRONT_LEVEL)] {
        tool.set_offset(row, None);
        scene.lands(&mut tool);
        assert!(scene.gap(pair).0.abs() < 1e-9, "{pair:?} back");
    }
    // The second pair turned: the block hangs past the plate's side.
    assert!(
        tool.chooses_sense(1) && !tool.chooses_sense(2),
        "a frame's third plane has none"
    );
    tool.set_sense(1, true);
    scene.lands(&mut tool);
    assert!(scene.holds((BACK_X, BACK_X), -1.0) && scene.holds(REST, -1.0));
}

/// **Numbers and variables whose freedom goes are listed, and a slide or a
/// spin that is left keeps the copy where the pairs leave it**: a rested
/// block slid by a variable and spun by a number is brought level.
#[test]
fn what_a_finer_mate_lets_go_of_is_listed() {
    let mut scene = Scene::blocks();
    let declared = scene.session.perform(SessionOp::DeclareVar {
        name: VarName::new("px").expect("a name"),
        value: FreeVar::continuous(Dimension::Length, 0.011),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    scene.session.pump();
    let mut tool = scene.mated(&[REST]);
    let coords: Vec<Coord<Operand>> = {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = tool
            .proposal(doc, ev, scene.session.tol())
            .expect("a bundle");
        proposal
            .values
            .iter()
            .map(|row| row.coord.clone())
            .collect()
    };
    let [x, y, spin] = &coords[..] else {
        panic!("two slides and a spin: {coords:?}")
    };
    let by = viewer::placement::typed_value(scene.session.committed_doc(), x.clone(), "px")
        .unwrap_or_else(|refused| panic!("{refused}"));
    tool.type_value(x.clone(), by);
    tool.type_value(y.clone(), len(0.005));
    tool.type_value(spin.clone(), viewer::test_support::ang(0.02));
    scene.lands(&mut tool);
    let picks = scene.faces(RIGHT_LEVEL);
    scene.give(&mut tool, picks);
    let goes: Vec<(String, String)> = {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = tool
            .proposal(doc, ev, scene.session.tol())
            .expect("a bundle");
        let said = |(name, by): (&str, &Formula)| {
            (name.to_owned(), viewer::placement::value_text(doc, by))
        };
        proposal.lets_go(doc).into_iter().map(said).collect()
    };
    assert_eq!(goes.len(), 3, "{goes:?}");
    assert!(goes.iter().any(|(_, by)| by.contains("px")), "{goes:?}");
    let was = scene.stands();
    scene.lands(&mut tool);
    assert_eq!(scene.counts(), (1, 1));
    assert!(scene.holds(RIGHT_LEVEL, 1.0));
    // The point the flag reads its slide at moves across the line alone.
    let foot = Point3::new(MATING_AT[RIGHT] + HALF[RIGHT], 0.0, 0.0);
    let along = |at: pncad::geom_core::linalg::Affine3<f64>| at.transform_point(foot).y;
    let moved = along(scene.stands()) - along(was);
    assert!(moved.abs() < 1e-3, "it slid {moved} along the side");

    // Zeros go unsaid.
    let scene = Scene::blocks();
    let mut tool = scene.editor();
    let picks = scene.faces(REST);
    scene.give(&mut tool, picks);
    let (doc, ev) = scene.session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, scene.session.tol())
        .expect("a bundle");
    assert_eq!(
        (proposal.retired.len(), proposal.lets_go(doc)),
        (4, Vec::new())
    );
}

/// Why a second pair is refused, and the words the panel says.
fn refused(scene: &mut Scene, tool: &mut PlacementEditor, picks: Vec<MatePick>) -> (Why, String) {
    let (before, states) = (scene.bundle(), scene.session.history().len());
    scene.give(tool, picks);
    assert!(!scene.offered(tool), "it is held");
    assert_eq!(
        (scene.bundle(), scene.session.history().len()),
        (before, states),
        "the document is as it was"
    );
    let way = scene.session.way_out(tool);
    assert_eq!(way.opposite, None);
    let why = way
        .why
        .unwrap_or_else(|| panic!("said: {:?}", tool.pending()));
    let said = why.to_string();
    (why.why, said)
}

/// A block whose `x` side leans `by` radians off square to its front.
fn leaning(by: f64) -> Scene {
    Scene::of([&|at| block_section(at, 2.0 * HALF[LEFT]), &move |[x, y]| {
        let half = HALF[RIGHT];
        let out = 2.0 * half * by.tan();
        pncad::document::Node::Profile(ProfileProgram {
            loops: vec![
                pncad::document::LoopProgram::polygon([
                    (x - half, y - half),
                    (x + half, y - half),
                    (x + half + out, y + half),
                    (x - half, y + half),
                ])
                .expect("finite corners"),
            ],
            ids: Vec::new(),
            on: None,
        })
    }])
}

impl Scene {
    /// The block's leaning side, and the plate's `x` side.
    fn leaning_side(&self, by: f64) -> Vec<MatePick> {
        vec![
            self.face(RIGHT, [by.cos(), -by.sin(), 0.0]),
            self.face(LEFT, X),
        ]
    }
}

/// **The three refusals keep apart in words**: a pair that adds nothing is
/// sent to an assertion, one whose bodies' angles differ says by how much,
/// and one the tolerance cannot tell says that. Each leaves the document as
/// it was, and taken out again leaves nothing held.
#[test]
fn a_pair_that_does_not_join_says_which_of_three_it_is() {
    for parallel in [(UP, UP), (UP, DOWN), REST] {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&[REST]);
        let picks = scene.faces(parallel);
        let (why, said) = refused(&mut scene, &mut tool, picks);
        assert_eq!(why, Why::AddsNothing, "{parallel:?}");
        assert!(
            said.contains("adds nothing") && said.contains("assertion"),
            "{said}"
        );
        tool.strike(1, true);
        assert!(!scene.offered(&mut tool) && tool.pending().is_none());
    }
    // A third side parallel to the second.
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST, RIGHT_LEVEL]);
    let picks = scene.faces((BACK_X, BACK_X));
    let (why, _) = refused(&mut scene, &mut tool, picks);
    assert_eq!(why, Why::AddsNothing);

    for degrees in [3.0_f64, -0.5, 0.0125] {
        let by = degrees.to_radians();
        let mut scene = leaning(by);
        let mut tool = scene.mated(&[FRONT_LEVEL]);
        let picks = scene.leaning_side(by);
        let (why, said) = refused(&mut scene, &mut tool, picks);
        let Why::AnglesDiffer(apart) = why else {
            panic!("{why:?}")
        };
        assert!((apart - by.abs()).abs() < 1e-9, "{apart}");
        let words = format!("{}° apart", degrees.abs());
        assert!(said.contains(&words), "{said}");
    }

    // Somewhere under the angles it tells apart is one it cannot.
    let eps = pncad::geom_core::Tol::witness().eps();
    let told = (0..40).any(|k| {
        let by = eps * 1e-4 * 1.3_f64.powi(k);
        let mut scene = leaning(by);
        let mut tool = scene.mated(&[FRONT_LEVEL]);
        let picks = scene.leaning_side(by);
        scene.give(&mut tool, picks);
        !scene.offered(&mut tool)
            && (scene.session.way_out(&tool).why).is_some_and(|why| {
                why.why == Why::Undecided && why.to_string().contains("too close to tell")
            })
    });
    assert!(told, "no lean is undecided");
}

/// **A mate whose bodies' angles part after it was made keeps its first pair
/// and says how far off the second is**, and can still be edited: stood off,
/// and that pair removed.
#[test]
fn a_pair_that_parts_later_says_its_angle_and_stays_editable() {
    let by = 3.0_f64.to_radians();
    let mut scene = leaning(0.0);
    scene.mated(&[FRONT_LEVEL, RIGHT_LEVEL]);
    let doc = scene.session.committed_doc();
    let [profile] = doc.upstream(scene.bodies[RIGHT])[..] else {
        panic!("one profile")
    };
    let Some(pncad::document::Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    let base = viewer::sketch::written_program(doc, program);
    let (x, half) = (MATING_AT[RIGHT], HALF[RIGHT]);
    let lean = pncad::document::LoopProgram::polygon([
        (x - half, -half),
        (x + half, -half),
        (x + half + 2.0 * half * by.tan(), half),
        (x - half, half),
    ])
    .expect("finite corners");
    let edited = scene.session.perform(SessionOp::EditSteps {
        node: profile,
        ids: base.kept_in_place(),
        base,
        loops: vec![lean],
    });
    assert!(edited.refusal.is_none(), "{:?}", edited.refusal);
    scene.session.pump();
    let apart = |scene: &Scene| {
        let tool = scene.editor();
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        tool.proposal(doc, ev, scene.session.tol())
            .expect("a bundle")
            .apart
    };
    let [(1, angle)] = apart(&scene)[..] else {
        panic!("the second pair: {:?}", apart(&scene))
    };
    assert!((angle - by).abs() < 1e-9, "{angle}");
    assert!(scene.holds(FRONT_LEVEL, -1.0), "the first is held");

    let mut tool = scene.editor();
    tool.set_offset(0, Some(len(0.002)));
    scene.lands(&mut tool);
    assert!((scene.gap(FRONT_LEVEL).0 - 0.002).abs() < 1e-9);
    assert_eq!(apart(&scene).len(), 1);
    tool.strike(1, true);
    scene.lands(&mut tool);
    assert!((scene.gap(FRONT_LEVEL).0 - 0.002).abs() < 1e-9);
    assert_eq!((scene.counts(), apart(&scene).len()), ((1, 3), 0));
}

/// The mate `scene` holds, its first pair stood off inside, turned, and the
/// whole stood off: a pivot as a document may hold it.
fn stood_off_pivot(scene: &Scene, axis_first: bool, by: f64) -> Mate<Formula> {
    let pick = |body, up: bool| scene.selected(body, if up { UP } else { DOWN });
    let upright = |body: usize| {
        let half = HALF[body];
        posed(PoseDef::Axis {
            of: scene.entity(body, scene.edge_named(body, [-half, -half, 0.0], UP)),
        })
    };
    let cut = |plane, axis| {
        let (pose, by) = if axis_first {
            (axis, plane)
        } else {
            (plane, axis)
        };
        posed(PoseDef::Cut { pose, by })
    };
    let on = cut(pick(RIGHT, false), upright(RIGHT));
    let to = cut(pick(LEFT, true), upright(LEFT));
    let to = posed(PoseDef::Slide {
        along: RoleRead::through(to.read.clone(), PoseRole::Axis),
        pose: to,
        by: len(by),
    });
    let sense = if axis_first {
        MateSense::Same
    } else {
        MateSense::Opposed
    };
    Mate {
        on,
        to,
        sensed: Some(Sensed::new(sense)),
    }
}

impl Scene {
    fn entity(&self, body: usize, name: pncad::prelude::StableName) -> Operand {
        // The copy reads its body, and the target is read as placed.
        let node = [self.copies[LEFT], self.bodies[RIGHT]][body];
        Operand::select(
            pncad::document::BodyRead::plain(Operand::output(node, 0)),
            vec![name],
        )
    }

    fn selected(&self, body: usize, dir: Dir) -> RoleRead<Operand> {
        posed(PoseDef::Plane {
            face: self.entity(body, self.face_named(body, dir)),
        })
    }
}

/// **A document's cut of any shape opens, and is written again unchanged**:
/// one whose whole stands off lists its pairs and that offset, which is
/// edited, and goes on holding the copy off where a pair is removed; one of
/// no form the pairs are read from is one row, as before.
#[test]
fn a_cut_written_by_hand_opens_and_is_kept() {
    for axis_first in [false, true] {
        for goes in [None, Some(0), Some(1)] {
            let mut scene = Scene::blocks();
            let mate = stood_off_pivot(&scene, axis_first, 0.004);
            scene.write(mate);
            let what = format!("axis first {axis_first}, removed {goes:?}");
            let (before, stood) = (scene.bundle(), scene.at([0.0; 3]));
            assert!((stood[2] - TOP - 0.004).abs() < 1e-9, "{what}: {stood:?}");
            let mut tool = scene.editor();
            let (doc, ev) = scene.session.landed_pair().expect("landed");
            let proposal = tool
                .proposal(doc, ev, scene.session.tol())
                .expect("a bundle");
            assert_eq!(proposal.bundle, before, "{what}");
            assert_eq!(tool.rows().len(), 2, "{what}");
            let held = |tool: &PlacementEditor| {
                tool.rows()[0]
                    .whole_offset()
                    .and_then(Formula::literal_value)
            };
            assert_eq!(held(&tool), Some(0.004), "{what}");
            match goes {
                None => {
                    tool.set_whole_offset(1, Some(len(0.007)));
                    scene.lands(&mut tool);
                    assert_eq!(held(&scene.editor()), Some(0.007), "{what}");
                    assert!((scene.at([0.0; 3])[2] - TOP - 0.007).abs() < 1e-9, "{what}");
                }
                Some(row) => {
                    tool.strike(row, true);
                    scene.lands(&mut tool);
                    let at = scene.at([0.0; 3]);
                    assert!(near(at, stood), "{what}: {at:?}, not {stood:?}");
                    let [left] = scene.editor().rows().to_vec().try_into().expect("one row");
                    let by = left.offset().and_then(Formula::literal_value);
                    let rests = left.kind() == VarKind::Plane;
                    assert_eq!(by, rests.then_some(0.004), "{what}");
                }
            }
        }
    }
    // A frame turned over whole is one row, and one of three pairs three.
    let mut scene = Scene::blocks();
    let cut = |scene: &Scene, body: usize, over: bool| {
        let mut held = scene.selected(body, if body == LEFT { UP } else { DOWN });
        if over {
            held = flipped(held);
        }
        for dir in [FRONT, X] {
            held = posed(PoseDef::Cut {
                pose: held,
                by: scene.selected(body, dir),
            });
        }
        held
    };
    // One stood off as a whole along its `z`, which runs down where the first
    // pair is opposed: each pair that goes leaves the copy as it stands, and
    // the offset is the flag's where the first still says which way.
    for (goes, kept) in [(2, true), (1, true), (0, false)] {
        let mut scene = Scene::blocks();
        let to = cut(&scene, LEFT, true);
        let to = posed(PoseDef::Slide {
            along: RoleRead::through(to.read.clone(), PoseRole::Z),
            pose: to,
            by: len(-0.004),
        });
        let on = cut(&scene, RIGHT, false);
        scene.write(Mate {
            on,
            to,
            sensed: None,
        });
        let stood = scene.at([0.0; 3]);
        assert!((stood[2] - TOP - 0.004).abs() < 1e-9, "{stood:?}");
        let mut tool = scene.editor();
        assert_eq!(tool.rows().len(), 3);
        tool.strike(goes, true);
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = tool
            .proposal(doc, ev, scene.session.tol())
            .expect("a bundle");
        let gone: Vec<_> = (proposal.offsets_gone.iter())
            .filter_map(Formula::literal_value)
            .collect();
        assert_eq!(gone, if kept { vec![] } else { vec![-0.004] }, "{goes}");
        scene.lands(&mut tool);
        let at = scene.at([0.0; 3]);
        assert!(near(at, stood), "{goes} removed: {at:?}, not {stood:?}");
        let by = scene.editor().rows()[0]
            .offset()
            .and_then(Formula::literal_value);
        assert_eq!(by, kept.then_some(0.004), "{goes} removed");
    }
    for (over, rows) in [(true, 1), (false, 3)] {
        let to = cut(&scene, LEFT, !over);
        let mate = Mate {
            on: cut(&scene, RIGHT, false),
            to: if over { flipped(to) } else { to },
            sensed: None,
        };
        scene.write(mate);
        let (before, tool) = (scene.bundle(), scene.editor());
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = tool
            .proposal(doc, ev, scene.session.tol())
            .expect("a bundle");
        assert_eq!((proposal.bundle, tool.rows().len()), (before, rows));
    }
}

/// **The Properties pane's `remove` takes the whole mate**, each of its
/// pairs, as one step.
#[test]
fn a_mate_removed_whole_takes_every_pair() {
    let mut scene = Scene::blocks();
    scene.mated(&[REST, RIGHT_LEVEL]);
    let id = (scene.bundle().iter())
        .find_map(|c| c.mate().map(|_| c.id))
        .expect("a mate");
    let mate = pncad::document::MateRef {
        placement: scene.copies[RIGHT],
        id,
    };
    let mut tool =
        PlacementEditor::edit_striking(scene.session.committed_doc(), mate).expect("a mate");
    let stood = scene.at([0.0; 3]);
    scene.lands(&mut tool);
    assert_eq!((scene.counts(), tool.rows().len()), ((0, 6), 0));
    assert!(near(scene.at([0.0; 3]), stood), "the copy stays");
}

/// **A pair joins a mate whose side is a named plane**, and the row says the
/// name still.
#[test]
fn a_named_side_is_kept_as_a_pair_joins_it() {
    let mut scene = Scene::blocks();
    scene.mated(&[REST]);
    let to = scene
        .bundle()
        .iter()
        .find_map(|c| c.mate().cloned())
        .expect("a mate");
    let Operand::Var(side) = to.to.read else {
        panic!("a side is a variable")
    };
    let (doc, _) = viewer::test_support::edited(
        scene.session.committed_doc(),
        DocEdit::RenameVar {
            var: side.into(),
            name: Some(VarName::new("deck").expect("a name")),
        },
        scene.session.tol(),
    );
    scene.session = DocSession::inline(doc, scene.session.tol());
    scene.session.pump();
    let mut tool = scene.editor();
    let picks = scene.faces(RIGHT_LEVEL);
    scene.pick_pair(&mut tool, picks);
    assert!(scene.holds(REST, -1.0) && scene.holds(RIGHT_LEVEL, 1.0));
    let speaker = pncad::document::Speaker::of(scene.session.committed_doc());
    let said = format!("{:?}", tool.seats(0, speaker));
    assert!(tool.rows().len() == 2 && said.contains("deck"), "{said}");
}

/// **Any run of picks, removals, senses, offsets and undos is what a fresh
/// solve of the document says**: at each landing the copy holds every pair
/// the rows list, in its sense and at its offset, a fresh editor lists the
/// same rows and writes nothing, and a held draft leaves the document as it
/// was. An undo gives back the bundle before.
#[test]
fn random_pairs_removals_and_undos_agree_with_a_fresh_solve() {
    let mut rng = test_utils::fuzz::start("finer-mate-pairs");
    for round in 0..test_utils::fuzz::scaled(2) {
        let mut scene = Scene::blocks();
        let mut tool = scene.editor();
        // What each landing wrote, and the pairs its rows then hold.
        type Pairs = Vec<(Faces, bool, f64)>;
        let mut pairs: Pairs = Vec::new();
        let mut past: Vec<(Vec<Constraint<Formula>>, Pairs)> = Vec::new();
        for step in 0..10 {
            let what = format!("round {round} step {step} ({})", test_utils::fuzz::replay());
            let before = scene.bundle();
            let mut next = pairs.clone();
            match rng.below(6) {
                0 if !pairs.is_empty() => {
                    let row = rng.below(pairs.len());
                    tool.strike(row, true);
                    next.remove(row);
                }
                1 if !past.is_empty() => {
                    let (bundle, was) = past.pop().expect("a step");
                    scene.undo();
                    assert_eq!(scene.bundle(), bundle, "{what}: undone");
                    pairs = was;
                    tool = scene.editor();
                    continue;
                }
                2 if !pairs.is_empty() => {
                    let row = rng.below(pairs.len());
                    let by = (rng.below(9) as f64 - 4.0) * 1e-3;
                    tool.set_offset(row, (by != 0.0).then(|| len(by)));
                    next[row].2 = by;
                }
                3 if !pairs.is_empty() => {
                    let row = rng.below(pairs.len());
                    if !tool.chooses_sense(row) {
                        continue;
                    }
                    let flip = !tool.rows()[row].flip();
                    tool.set_sense(row, flip);
                    next[row].1 = flip;
                }
                _ => {
                    let pair = (SIDES[rng.below(6)], SIDES[rng.below(6)]);
                    let mut picks = scene.faces(pair);
                    if rng.below(2) == 0 {
                        picks.reverse();
                    }
                    scene.give(&mut tool, picks);
                    next.push((pair, false, 0.0));
                }
            }
            if !scene.offered(&mut tool) {
                assert_eq!(scene.bundle(), before, "{what}: held");
                tool.discard(scene.session.committed_doc());
                continue;
            }
            past.push((before, pairs));
            // A pair picked opened its own sense, and one alone now keeps it.
            for (row, pair) in tool.rows().iter().zip(&mut next) {
                if row.flip() != pair.1 && scene.gap(pair.0).1.abs() > 0.5 {
                    pair.1 = scene.gap(pair.0).1 < 0.0;
                }
            }
            pairs = next;
            assert_eq!(tool.rows().len(), pairs.len(), "{what}");
            for (at, &(pair, opposed, by)) in pairs.iter().enumerate() {
                let (off, facing) = scene.gap(pair);
                assert!(
                    (off - by).abs() < 1e-9,
                    "{what}: {pair:?} is {off}, not {by}"
                );
                assert!((facing.abs() - 1.0).abs() < 1e-9, "{what}: {pair:?}");
                if tool.chooses_sense(at) {
                    assert_eq!(facing < 0.0, opposed, "{what}: {pair:?}");
                    assert_eq!(tool.rows()[at].flip(), opposed, "{what}: {pair:?}");
                }
            }
            reopens_alike(&scene, &tool);
            let fresh = scene.editor();
            let (doc, ev) = scene.session.landed_pair().expect("landed");
            let proposal = fresh
                .proposal(doc, ev, scene.session.tol())
                .expect("a bundle");
            assert_eq!(proposal.bundle, scene.bundle(), "{what}: a fresh editor");
            let mut again =
                DocSession::inline(scene.session.committed_doc().clone(), scene.session.tol());
            again.pump();
            let (doc, ev) = again.landed_pair().expect("landed");
            let solved = pncad::document::SolvedPoses::of(doc, ev)
                .relative_map(scene.copies[RIGHT])
                .expect("it stands");
            let off = (solved.translation - scene.stands().translation).norm();
            assert!(off < 1e-12, "{what}: a fresh solve stands it {off} off");
        }
    }
}

/// **A datum's mates are not made one**, since its near side is a role of
/// its own frame: a second pair is held, says so, and the document is as it
/// was.
#[test]
fn a_datums_second_mate_is_held_and_says_what_to_do() {
    let mut scene = Scene::blocks();
    let space = (scene.session.committed_doc())
        .node_space(scene.copies[LEFT])
        .expect("a space");
    let made = (scene.session).perform(SessionOp::AddDatum { space, seat: None });
    let datum = made.made.expect("the datum");
    scene.session.pump();
    let mut tool = PlacementEditor::edit(scene.session.committed_doc(), datum).expect("open");
    tool.add_mate(VarKind::Plane);
    let top = scene.face(LEFT, UP);
    scene.give(&mut tool, vec![top]);
    scene.lands(&mut tool);
    tool.add_mate(VarKind::Axis);
    let upright = scene.edge_named(LEFT, [HALF[LEFT], -HALF[LEFT], 0.0], UP);
    let picks = vec![scene.edge(LEFT, upright)];
    let (why, said) = refused(&mut scene, &mut tool, picks);
    assert_eq!(why, Why::OnADatum);
    assert!(said.contains("frame mate"), "{said}");
}

/// **Faces picked along a pivot's axis, to end the turn it leaves, are
/// refused in words that say what does end it**, whichever came first, and
/// it does: the pair removed, the spin typed turns the copy about the axis.
/// Faces across the axis are not said so.
#[test]
fn flats_beside_a_pivot_say_that_the_turn_is_a_number() {
    let upright = |scene: &Scene| -> Vec<MatePick> {
        [RIGHT, LEFT]
            .map(|body| {
                let at = [-HALF[body], -HALF[body], 0.0];
                scene.edge(body, scene.edge_named(body, at, UP))
            })
            .to_vec()
    };
    for flats in [(BACK_X, BACK_X), (X, X)] {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&[REST]);
        let edges = upright(&scene);
        scene.pick_pair(&mut tool, edges);
        let picks = scene.faces(flats);
        let (why, said) = refused(&mut scene, &mut tool, picks);
        assert_eq!(why, Why::TurnLeft(0), "{flats:?}");
        assert!(
            said.contains("Remove mate 2") && said.contains("`spin`"),
            "{said}"
        );
        tool.strike(2, true);
        let corner = [-HALF[RIGHT], -HALF[RIGHT], 0.0];
        let (was, stood) = (scene.stands().linear.c0, scene.at(corner));
        tool.type_value(Coord::SPIN, viewer::test_support::ang(0.3));
        scene.lands(&mut tool);
        let turned = was.dot(scene.stands().linear.c0);
        assert!((turned - 0.3_f64.cos()).abs() < 1e-9, "turned: {turned}");
        assert!(near(scene.at(corner), stood), "about the axis");
    }
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST]);
    let edges = upright(&scene);
    scene.pick_pair(&mut tool, edges);
    let tops = scene.faces((UP, UP));
    scene.give(&mut tool, tops);
    assert!(!scene.offered(&mut tool));
    let why = scene.session.way_out(&tool).why;
    assert!(!matches!(
        why,
        Some(viewer::one_mate::Unjoined {
            why: Why::TurnLeft(_),
            ..
        })
    ));
}
