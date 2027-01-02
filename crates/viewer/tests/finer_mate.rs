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
    Constraint, Coord, Dimension, DocEdit, Formula, FreeVar, Mate, MateSense, MateSide, Operand,
    ProfileProgram, Sensed, VarKind, VarName,
};
use pncad::geom_core::linalg::{Affine3, Point3, Vec3};
use pncad::select::EntityKind;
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
            .map(|(at, row)| {
                (
                    tool.numbered(at),
                    row.loaded(),
                    row.kind(),
                    tool.chooses_sense(at),
                )
            })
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
    for rest_first in [true, false] {
        for (what, picks, kind, left) in [
            (
                "an edge of the face",
                Scene::front_edges as fn(&Scene) -> Vec<MatePick>,
                VarKind::Flag,
                1,
            ),
            ("an upright edge", Scene::upright, VarKind::Pivot, 1),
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

    // Nor is what rounding left of a zero, which a document may hold.
    let mut scene = Scene::blocks();
    let tool = scene.mated(&pairs[..1]);
    let (rest, _) = scene.one_mate();
    let spin = (scene.values(&tool).into_iter()).find(|(coord, _)| *coord == Coord::SPIN);
    let noise = viewer::test_support::ang(4e-17);
    scene.write_with(rest, vec![(spin.expect("a spin").0, noise)]);
    let mut tool = scene.editor();
    let level = scene.faces(RIGHT_LEVEL);
    scene.give(&mut tool, level);
    assert_eq!(goes(&scene, &tool), Vec::<&str>::new());

    // The sense that a pair's mate does not read is the pair's to choose as
    // soon as a pair before it is struck.
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&pairs);
    assert!(!tool.chooses_sense(2));
    tool.strike(0, true);
    assert!(tool.chooses_sense(2), "before it lands");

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
    assert!(moved.abs() < 1e-9, "it slid {moved} along the side");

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
                .expect("finite corners")
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        })
    }])
}

impl Scene {
    /// The block's `x` sides leaned by `by`, after it was mated.
    fn lean(&mut self, by: f64) {
        let doc = self.session.committed_doc();
        let [profile] = doc.upstream(self.bodies[RIGHT])[..] else {
            panic!("one profile")
        };
        let Some(pncad::document::Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        let base = viewer::sketch::written_program(doc, program);
        let (x, half) = (MATING_AT[RIGHT], HALF[RIGHT]);
        let out = 2.0 * half * by.tan();
        let lean = pncad::document::LoopProgram::polygon([
            (x - half, -half),
            (x + half, -half),
            (x + half + out, half),
            (x - half + out, half),
        ])
        .expect("finite corners");
        let edited = self.session.perform(SessionOp::EditSteps {
            node: profile,
            ids: base.kept_in_place(),
            base,
            loops: vec![lean.into()],
        });
        assert!(edited.refusal.is_none(), "{:?}", edited.refusal);
        self.session.pump();
    }

    /// How far the copy's corners are from where it stood at `was`.
    fn moved_from(&self, was: Affine3<f64>) -> f64 {
        let now = self.stands();
        let half = HALF[RIGHT];
        let corners = [-half, half].into_iter().flat_map(|x| {
            [-half, half].into_iter().flat_map(move |y| {
                [0.0, MATING_HEIGHT[RIGHT]].map(|z| Point3::new(MATING_AT[RIGHT] + x, y, z))
            })
        });
        corners
            .map(|p| (now.transform_point(p) - was.transform_point(p)).norm())
            .fold(0.0, f64::max)
    }

    /// What `tool`'s draft lets go of, each by its name and its formula.
    fn goes(&self, tool: &PlacementEditor) -> Vec<(String, String)> {
        let (doc, ev) = self.session.landed_pair().expect("landed");
        let proposal = (tool.proposal(doc, ev, self.session.tol())).expect("a bundle");
        let said = |(name, by): (&str, &Formula)| {
            (name.to_owned(), viewer::placement::value_text(doc, by))
        };
        proposal.lets_go(doc).into_iter().map(said).collect()
    }

    fn declare(&mut self, name: &str, value: f64) {
        let declared = self.session.perform(SessionOp::DeclareVar {
            name: VarName::new(name).expect("a name"),
            value: FreeVar::continuous(Dimension::Length, value),
        });
        assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
        self.session.pump();
    }

    /// The freedoms `tool`'s draft leaves, each as its field shows it.
    fn values(&self, tool: &PlacementEditor) -> Vec<(Coord<Operand>, String)> {
        let (doc, ev) = self.session.landed_pair().expect("landed");
        let proposal = (tool.proposal(doc, ev, self.session.tol())).expect("a bundle");
        (proposal.values.iter())
            .map(|row| {
                (
                    row.coord.clone(),
                    viewer::placement::value_text(doc, &row.by),
                )
            })
            .collect()
    }

    /// The upright edges at `-x`, `-y` of both bodies.
    fn upright(&self) -> Vec<MatePick> {
        [RIGHT, LEFT]
            .map(|body| {
                let at = [-HALF[body], -HALF[body], 0.0];
                self.edge(body, self.edge_named(body, at, UP))
            })
            .to_vec()
    }

    /// The front edge of the block's foot, and the plate's.
    fn front_edges(&self) -> Vec<MatePick> {
        vec![self.front_edge(RIGHT, 0.0), self.front_edge(LEFT, TOP)]
    }

    /// `side`'s variable, of the one mate's `to`, named `name`.
    fn name_the_target(&mut self, name: &str) {
        let mate = (self.bundle().iter())
            .find_map(|c| c.mate().cloned())
            .expect("a mate");
        let Operand::Var(side) = mate.to.read else {
            panic!("a side is a variable")
        };
        let (doc, _) = viewer::test_support::edited(
            self.session.committed_doc(),
            DocEdit::RenameVar {
                var: side.into(),
                name: Some(VarName::new(name).expect("a name")),
            },
            self.session.tol(),
        );
        self.session = DocSession::inline(doc, self.session.tol());
        self.session.pump();
    }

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
    // Parallel, and where the first already puts them, or at another height.
    for (parallel, adds_nothing) in [(REST, true), ((UP, UP), false), ((UP, DOWN), false)] {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&[REST]);
        let picks = scene.faces(parallel);
        let (why, said) = refused(&mut scene, &mut tool, picks);
        if adds_nothing {
            assert_eq!(why, Why::AddsNothing, "{parallel:?}");
            assert!(
                said.contains("adds nothing") && said.contains("assertion"),
                "{said}"
            );
        } else {
            assert_eq!(why, Why::Elsewhere, "{parallel:?}");
            assert!(
                said.contains("can't both hold") && said.contains("another distance"),
                "{said}"
            );
        }
        tool.strike(1, true);
        assert!(!scene.offered(&mut tool) && tool.pending().is_none());
    }
    // A third side parallel to the second.
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST, RIGHT_LEVEL]);
    let picks = scene.faces((BACK_X, BACK_X));
    let (why, _) = refused(&mut scene, &mut tool, picks);
    assert_eq!(why, Why::Elsewhere, "the two sides are not as far apart");

    // A face held already, picked again against another: neither part's
    // angles are at fault.
    for (again, side, whose) in [
        ((DOWN, X), MateSide::On, "the face of the copy"),
        ((X, UP), MateSide::To, "the face that the copy meets"),
    ] {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&[REST]);
        let picks = scene.faces(again);
        let (why, said) = refused(&mut scene, &mut tool, picks);
        assert_eq!(why, Why::HeldAlready(side, EntityKind::Face), "{again:?}");
        assert!(said.contains(whose) && !said.contains("angle"), "{said}");
    }

    let eps = pncad::geom_core::Tol::witness().eps();
    let small = (1e2 * eps).to_degrees();
    for degrees in [3.0_f64, -0.5, 0.0125, small] {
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
        assert!(degrees == small || said.contains(&words), "{said}");
    }

    // Somewhere under the angles it tells apart is one it cannot.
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
    scene.lean(by);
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
                tool.whole_offset(0)
                    .flatten()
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
        let tool = scene.editor();
        let by = (tool.whole_offset(0).flatten()).and_then(Formula::literal_value);
        assert_eq!(by, kept.then_some(0.004), "{goes} removed");
        assert_eq!(tool.rows().len(), 2, "{goes} removed: a row for each pair");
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
    scene.name_the_target("deck");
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
            let mut asks_the_bodies = false;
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
                    // Beside a rest, two sides more often than not, so that
                    // mates of three pairs come up.
                    let of = if pairs.is_empty() { 6 } else { 4 };
                    let pair = (SIDES[rng.below(of)], SIDES[rng.below(of)]);
                    let mut picks = scene.faces(pair);
                    if rng.below(2) == 0 {
                        picks.reverse();
                    }
                    scene.give(&mut tool, picks);
                    let opposed = scene.fixed_opposed(pair, &pairs);
                    asks_the_bodies = opposed.is_none();
                    next.push((pair, opposed.unwrap_or_default(), 0.0));
                }
            }
            if !scene.offered(&mut tool) {
                assert_eq!(scene.bundle(), before, "{what}: held");
                tool.discard(scene.session.committed_doc());
                continue;
            }
            past.push((before, pairs));
            pairs = next;
            assert_eq!(tool.rows().len(), pairs.len(), "{what}");
            if asks_the_bodies {
                let opened = scene.gap(pairs[1].0).1 < 0.0;
                pairs[1].1 = opened;
                scene.opens_clear(&tool, &pairs, &what);
            }
            let mut turned = Vec::new();
            for (at, &(pair, opposed, by)) in pairs.iter().enumerate() {
                let (off, facing) = scene.gap(pair);
                assert!(
                    (off - by).abs() < 1e-9,
                    "{what}: {pair:?} is {off}, not {by}"
                );
                assert!((facing.abs() - 1.0).abs() < 1e-9, "{what}: {pair:?}");
                // A pair whose sense the mate does not read turns with the
                // ones before it.
                if !tool.chooses_sense(at) {
                    turned.push((at, facing < 0.0));
                } else {
                    assert_eq!(facing < 0.0, opposed, "{what}: {pair:?}");
                    assert_eq!(tool.rows()[at].flip(), opposed, "{what}: {pair:?}");
                }
            }
            for (at, opposed) in turned {
                pairs[at].1 = opposed;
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
                .relative(scene.copies[RIGHT])
                .expect("it stands");
            let off = (solved.to_affine().translation - scene.stands().translation).norm();
            assert!(off < 1e-12, "{what}: a fresh solve stands it {off} off");
        }
        // The angles of what is left part, and its pairs go one by one: each
        // that stays stands the way round it did.
        let by = 10.0_f64.powf(-2.0 - 10.0 * rng.unit());
        scene.lean(by);
        let mut tool = scene.editor();
        while !pairs.is_empty() {
            let row = rng.below(pairs.len());
            let what = format!("round {round}, leant {by:e}, {row} of {pairs:?} removed");
            let stood = scene.stands();
            tool.strike(row, true);
            pairs.remove(row);
            scene.lands(&mut tool);
            let moved = scene.moved_from(stood);
            assert!(
                moved < 1e-9 + 4.0 * HALF[LEFT] * by,
                "{what}: thrown {moved}"
            );
            for (at, &(pair, opposed, _)) in pairs.iter().enumerate() {
                let facing = scene.gap(pair).1;
                assert!((facing.abs() - 1.0).abs() < 1e-3, "{what}: {pair:?}");
                assert_eq!(facing < 0.0, opposed, "{what}: {pair:?}");
                if tool.chooses_sense(at) {
                    assert_eq!(tool.rows()[at].flip(), opposed, "{what}: {pair:?}");
                }
            }
        }
    }
}

impl Scene {
    /// **Whether two faces picked beside `pairs`, which the copy holds, are to
    /// open opposed, where no body has a say**: a first pair is; one that
    /// already looks at the other is; and one whose direction the pairs
    /// before it fix stands as it does. `None` beside one pair, of two that
    /// do not look at each other.
    fn fixed_opposed(&self, (on, to): Faces, pairs: &[(Faces, bool, f64)]) -> Option<bool> {
        let facing = self.gap((on, to)).1;
        let [((_, up), ..)] = pairs else {
            return Some(pairs.is_empty() || facing < 0.0);
        };
        let along = Vec3::from_array(*up).dot(Vec3::from_array(to)).abs() > 0.5;
        (along || facing < -1e-6).then_some(facing < 0.0)
    }

    /// The two blocks' reach along x, y and z that both take in; none along
    /// one that they part along. The block stands square to the plate.
    fn shared(&self) -> [f64; 3] {
        let half = HALF[RIGHT];
        let ends = [[-half, -half, 0.0], [half, half, MATING_HEIGHT[RIGHT]]];
        let [a, b] = ends.map(|end| self.at(end));
        let plate = [HALF[LEFT], HALF[LEFT], TOP];
        [0, 1, 2].map(|k| {
            let low = if k == 2 { 0.0 } else { -plate[k] };
            (a[k].max(b[k]).min(plate[k]) - a[k].min(b[k]).max(low)).max(0.0)
        })
    }

    /// **The second pair, just opened, stands clear, and was turned over for
    /// a reason**: opened level, the blocks share no room; opposed, they do
    /// once it is pressed level, were the copy slid along the line that the
    /// two pairs leave it.
    fn opens_clear(&mut self, tool: &PlacementEditor, pairs: &[(Faces, bool, f64)], what: &str) {
        let [((_, first), _, by), ((_, second), opposed, _)] = pairs else {
            panic!("{what}: two pairs")
        };
        let room = |shared: [f64; 3]| shared.iter().all(|&by| by > 1e-6);
        if !opposed {
            // A foot sunk by its own offset is in the plate already.
            assert!(
                *by < 0.0 || !room(self.shared()),
                "{what}: one in the other"
            );
            return;
        }
        let doc = self.session.committed_doc().clone();
        let again = DocSession::inline(doc, self.session.tol());
        let kept = core::mem::replace(&mut self.session, again);
        self.session.pump();
        let mut level = tool.clone();
        level.set_sense(1, false);
        self.lands(&mut level);
        let mut shared = self.shared();
        for k in (0..3).filter(|&k| first[k] == 0.0 && second[k] == 0.0) {
            shared[k] = f64::MAX;
        }
        assert!(room(shared), "{what}: level is clear, {shared:?}");
        self.session = kept;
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
    for flats in [(BACK_X, BACK_X), (X, X)] {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&[REST]);
        let edges = scene.upright();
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
    let edges = scene.upright();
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

/// A profile through `corners`, off the body's own axis.
fn section(corners: &'static [[f64; 2]]) -> impl Fn([f64; 2]) -> pncad::document::AuthoredNode {
    move |[x, y]| {
        let corners = corners.iter().map(|&[a, b]| (x + a, y + b));
        let outline = pncad::document::LoopProgram::polygon(corners.collect::<Vec<_>>());
        pncad::document::Node::Profile(ProfileProgram {
            loops: vec![outline.expect("finite corners").into()],
            ids: Vec::new(),
            on: None,
        })
    }
}

/// The body `drawn`, with the block.
fn beside_the_block(drawn: &dyn Fn([f64; 2]) -> pncad::document::AuthoredNode) -> Scene {
    Scene::of([drawn, &|at| block_section(at, 2.0 * HALF[RIGHT])])
}

/// An L: a base, and a wall standing at its `-x` end, whose inner faces look
/// along `+y` and `+x`; and the block.
fn ell() -> Scene {
    const HALF_L: f64 = HALF[LEFT];
    beside_the_block(&section(&[
        [-HALF_L, -HALF_L],
        [HALF_L, -HALF_L],
        [HALF_L, WALL - HALF_L],
        [WALL - HALF_L, WALL - HALF_L],
        [WALL - HALF_L, HALF_L],
        [-HALF_L, HALF_L],
    ]))
}

const WALL: f64 = 0.01;

impl Scene {
    /// The L's inner face looking along `dir`.
    fn inner(&self, dir: Dir) -> MatePick {
        self.face_at(dir, WALL - HALF[LEFT])
    }

    /// The left body's face looking along `dir`, `off` that way from its
    /// axis at its foot.
    fn face_at(&self, dir: Dir, off: f64) -> MatePick {
        let at = Vec3::from_array(dir).dot(Vec3::new(MATING_AT[LEFT], 0.0, 0.0)) + off;
        let (_, ev) = self.session.landed_pair().expect("landed");
        let node = self.bodies[LEFT];
        let name = pncad::select::all_faces(ev, node)
            .into_iter()
            .find(|name| {
                let tol = self.session.tol();
                let read = pncad::select::entity_pose(ev, node, name, VarKind::Plane, tol);
                let Ok(Ok(Some(pncad::document::pose::PoseValue::Plane { offset, normal }))) = read
                else {
                    return false;
                };
                (normal.get() - Vec3::from_array(dir)).norm() < 1e-9 && (offset - at).abs() < 1e-9
            })
            .expect("a face there");
        viewer::session::FaceSelection {
            name,
            node: self.copies[LEFT],
            body: 0,
        }
        .into()
    }
}

/// **A second pair of faces opens clear of what it meets**, however the block
/// stands turned on the first: set against a wall that stands beside it,
/// whichever of its sides is picked, and level with the side of a plate that
/// it rests on, whose sides are all below it. The row shows which, and one
/// press turns it.
#[test]
fn a_second_pair_of_faces_opens_with_neither_body_in_the_other() {
    // Turned so that the side picked looks away from the wall, stands square
    // to it, and looks half away and half towards it.
    for (nth, (degrees, back)) in [(0.0_f64, X), (90.0, BACK_X), (180.0, BACK_X), (120.0, X)]
        .into_iter()
        .enumerate()
    {
        let mut scene = ell();
        let mut tool = scene.editor();
        let foot = vec![scene.face(RIGHT, FRONT), scene.inner(REAR)];
        scene.pick_pair(&mut tool, foot);
        let spin = viewer::test_support::ang(degrees.to_radians());
        tool.type_value(Coord::SPIN, spin);
        scene.offered(&mut tool);
        let wall = vec![scene.face(RIGHT, back), scene.inner(X)];
        scene.pick_pair(&mut tool, wall);
        let off = |scene: &Scene| {
            let middle = scene.at([0.0, 0.0, MATING_HEIGHT[RIGHT] / 2.0])[0];
            middle - (MATING_AT[LEFT] - HALF[LEFT] + WALL)
        };
        let what = format!("turned {degrees}, by {back:?}");
        assert!((off(&scene) - HALF[RIGHT]).abs() < 1e-9, "{what}");
        assert!(tool.chooses_sense(1) && tool.rows()[1].flip(), "{what}");
        if nth == 0 {
            tool.set_sense(1, false);
            scene.lands(&mut tool);
            assert!((off(&scene) + HALF[RIGHT]).abs() < 1e-9, "{what}, turned");
        }
    }
    for (pair, facing) in [
        (RIGHT_LEVEL, 1.0),
        ((BACK_X, BACK_X), 1.0),
        ((REAR, FRONT), -1.0),
        // Square to each other.
        ((FRONT, X), 1.0),
        ((X, REAR), 1.0),
    ] {
        let mut scene = Scene::blocks();
        let tool = scene.mated(&[REST, pair]);
        assert!(scene.holds(REST, -1.0), "{pair:?}: it rests");
        assert!(scene.holds(pair, facing), "{pair:?}: {:?}", scene.gap(pair));
        assert_eq!(tool.rows()[1].flip(), facing < 0.0, "{pair:?}: its row");
    }
}

/// **A foot sunk or lifted by an offset is no reason to turn a side over**:
/// it opens level all the same, and the copy stays as far off the plate. One
/// that lifts the block clear of a wall lets it stand level with that.
#[test]
fn a_side_opens_level_however_the_foot_stands_off() {
    for by in [0.002, -1e-7, -0.002] {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&[REST]);
        tool.set_offset(0, Some(len(by)));
        scene.lands(&mut tool);
        let sides = scene.faces(RIGHT_LEVEL);
        scene.pick_pair(&mut tool, sides);
        assert!(scene.holds(RIGHT_LEVEL, 1.0), "stood off by {by}");
        let (off, facing) = scene.gap(REST);
        assert!(
            (off - by).abs() < 1e-9 && facing < 0.0,
            "stood off by {by}: {off}"
        );
    }
    // Lifted over the wall's head, the block has nothing beside it.
    for (by, level) in [(0.05, true), (0.01, false)] {
        let mut scene = ell();
        let mut tool = scene.editor();
        let foot = vec![scene.face(RIGHT, FRONT), scene.inner(REAR)];
        scene.pick_pair(&mut tool, foot);
        tool.set_offset(0, Some(len(by)));
        scene.lands(&mut tool);
        let wall = vec![scene.face(RIGHT, X), scene.inner(X)];
        scene.pick_pair(&mut tool, wall);
        assert_eq!(tool.rows()[1].flip(), !level, "lifted by {by}");
    }
}

/// A floor from `x = -0.05` to `end`, its top at `y = -0.01`, and what
/// stands on it between `x = -0.04` and `x = 0`: a post with square corners,
/// or a half round, whose arc's ends are both on the floor.
fn floor_with_a_post(round: bool, end: f64) -> Scene {
    use pncad::document::{ProgramArcData, ProgramStep, ProgramTarget};
    beside_the_block(&move |[x, y]| {
        let at = |a: f64, b: f64| [len(x + a), len(y + b)];
        let line = |a, b| ProgramStep::LineTo(ProgramTarget::Point(at(a, b).into()));
        let mut steps = vec![
            ProgramStep::Start(at(-0.05, -0.02).into()),
            line(end, -0.02),
            line(end, FLOOR),
            line(0.0, FLOOR),
        ];
        if round {
            steps.push(ProgramStep::ArcTo(ProgramArcData::Center {
                c: at(-0.02, FLOOR).into(),
                winding: pncad::prelude::ArcSweep::Ccw,
                target: ProgramTarget::Point(at(-0.04, FLOOR).into()),
            }));
        } else {
            steps.extend([line(0.0, 0.01), line(-0.04, 0.01), line(-0.04, FLOOR)]);
        }
        steps.push(line(-0.05, FLOOR));
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
        pncad::document::Node::Profile(ProfileProgram {
            loops: vec![pncad::document::LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        })
    })
}

const FLOOR: f64 = -0.01;

/// **Two ends that look the same way are level where the block stands clear
/// of what is beside it on the floor, and opposed where it stands into it**,
/// a post with a round outline read by its outline. A block drawn off the
/// end of the floor is read as if it stood on its middle.
#[test]
fn an_end_opens_level_beside_a_post_and_opposed_into_it() {
    // Where the block's middle is, from the floor's.
    for (x, level) in [(0.025, true), (-0.01, false), (0.3, true)] {
        for round in [false, true] {
            let what = format!("at {x}, round {round}");
            let mut scene = floor_with_a_post(round, 0.05);
            let mut tool = scene.editor();
            let foot = vec![scene.face(RIGHT, FRONT), scene.face_at(REAR, FLOOR)];
            scene.pick_pair(&mut tool, foot);
            let along = Coord::slide(pncad::document::TargetAxis::X);
            assert!(scene.values(&tool).iter().any(|(coord, _)| *coord == along));
            tool.type_value(along, len(MATING_AT[LEFT] + x - MATING_AT[RIGHT]));
            scene.lands(&mut tool);
            let middle = scene.at([0.0, 0.0, 0.0])[0] - MATING_AT[LEFT];
            assert!((middle - x).abs() < 1e-9, "{what}: premise, at {middle}");
            let ends = scene.faces((UP, UP));
            scene.pick_pair(&mut tool, ends);
            let facing = (scene.stands().linear * Vec3::from_array(UP)).z;
            assert_eq!(facing > 0.0, level, "{what}: its end looks {facing}");
            assert_eq!(tool.rows()[1].flip(), !level, "{what}: its row");
        }
    }
    // Stood on its side on a floor that just holds it beside the post, from
    // where it is drawn off the end: the middle is the one it has once it is
    // turned.
    for side in [X, BACK_X] {
        let mut scene = floor_with_a_post(false, 0.032);
        let mut tool = scene.editor();
        let foot = vec![scene.face(RIGHT, FRONT), scene.face_at(REAR, FLOOR)];
        scene.pick_pair(&mut tool, foot);
        let along = Coord::slide(pncad::document::TargetAxis::X);
        tool.type_value(along, len(0.3));
        scene.lands(&mut tool);
        let ends = vec![scene.face(RIGHT, side), scene.face(LEFT, UP)];
        scene.pick_pair(&mut tool, ends);
        assert!(!tool.rows()[1].flip(), "{side:?}: clear of the post");
    }
    // Drawn off the end of an L's base, beside whose whole length its wall
    // stands, turned or not, and the base read by a name or not: the wall is
    // still beside it there.
    for (degrees, side) in [(0.0_f64, X), (90.0, BACK_X), (180.0, BACK_X)] {
        for (off, named) in [(0.3, false), (-0.1, false), (0.3, true)] {
            let what = format!("turned {degrees}, {off} along, named {named}");
            let mut scene = ell();
            let mut tool = scene.editor();
            let foot = vec![scene.face(RIGHT, FRONT), scene.inner(REAR)];
            scene.pick_pair(&mut tool, foot);
            let along = Coord::slide(pncad::document::TargetAxis::Z);
            assert!(scene.values(&tool).iter().any(|(coord, _)| *coord == along));
            tool.type_value(along, len(off));
            let spin = viewer::test_support::ang(degrees.to_radians());
            tool.type_value(Coord::SPIN, spin);
            scene.lands(&mut tool);
            if named {
                scene.name_the_target("deck");
                tool = scene.editor();
            }
            let wall = vec![scene.face(RIGHT, side), scene.inner(X)];
            scene.pick_pair(&mut tool, wall);
            let middle = scene.at([0.0, 0.0, MATING_HEIGHT[RIGHT] / 2.0])[0];
            let middle = middle - (MATING_AT[LEFT] - HALF[LEFT] + WALL);
            assert!(
                (middle - HALF[RIGHT]).abs() < 1e-9,
                "{what}: against the wall, {middle}"
            );
        }
    }
}

/// **An upright edge and a side beside it make one mate, whichever is picked
/// first**, though the sides look the same way and the copy may have to turn:
/// the two edges come together, and the two sides.
#[test]
fn an_upright_edge_and_a_side_beside_it_join_in_either_order() {
    for sides in [FRONT_LEVEL, (BACK_X, BACK_X), (FRONT, BACK_X)] {
        for edge_first in [true, false] {
            let what = format!("{sides:?}, the edge first {edge_first}");
            let mut scene = Scene::blocks();
            let mut tool = scene.editor();
            let mut pairs = [scene.upright(), scene.faces(sides)];
            if !edge_first {
                pairs.reverse();
            }
            for pair in pairs {
                scene.pick_pair(&mut tool, pair);
            }
            assert_eq!(scene.counts(), (1, 1), "{what}");
            assert!(scene.gap(sides).0.abs() < 1e-9, "{what}: the sides");
            let [x, y, _] = scene.at([-HALF[RIGHT], -HALF[RIGHT], 0.0]);
            let corner = (MATING_AT[LEFT] - HALF[LEFT], -HALF[LEFT]);
            assert!(
                (x - corner.0).abs() < 1e-9 && (y - corner.1).abs() < 1e-9,
                "{what}: the edges, {x} {y}"
            );
            reopens_alike(&scene, &tool);
        }
    }
}

/// **Two that no one mate says are refused in the panel's words**, whatever
/// their kinds: a corner on a corner beside a rest, or beside an upright edge
/// through it.
#[test]
fn a_corner_beside_a_rest_is_refused_in_the_panels_words() {
    for first in [Scene::upright, |scene: &Scene| scene.faces(REST)] {
        let mut scene = Scene::blocks();
        let mut tool = scene.editor();
        let first = first(&scene);
        scene.pick_pair(&mut tool, first);
        let corners = vec![scene.corner(RIGHT, 0.0), scene.corner(LEFT, TOP)];
        let (why, said) = refused(&mut scene, &mut tool, corners);
        assert_eq!(why, Why::NoOneMate);
        assert!(
            said.contains("mates 1 and 2") && said.contains("Remove one") && said.contains("pick"),
            "{said}"
        );
        assert!(
            !said.contains("node") && !said.contains("constraint"),
            "{said}"
        );
    }
}

/// **A removal that a pair holds up says which**, a pair that has a pick its
/// kind cannot read being why the draft waits.
#[test]
fn a_removal_held_by_a_pair_that_cannot_be_read_says_so() {
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST, RIGHT_LEVEL]);
    let half = vec![scene.front_edge(RIGHT, 0.0), scene.face(LEFT, FRONT)];
    scene.give(&mut tool, half);
    assert!(!scene.offered(&mut tool), "premise: it is held");
    let held_by = |scene: &Scene, tool: &PlacementEditor| {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        match tool.proposal(doc, ev, scene.session.tol()) {
            Err(viewer::placement::PlacementError::KindDoesNotRead { row, .. }) => row,
            other => panic!("the axis reads no flat face: {other:?}"),
        }
    };
    assert_eq!(tool.removal_waits(held_by(&scene, &tool)), None);
    tool.strike(1, true);
    assert!(!scene.offered(&mut tool), "premise: so is the removal");
    let said = tool.removal_waits(held_by(&scene, &tool)).expect("said");
    assert!(said.contains("nothing is removed until mate 2"), "{said}");
}

/// **The first pair of two faces opens opposed whatever it is**, so sides
/// picked before the rest set the block beside the plate where the rest first
/// would have set it on it: what each order gives.
#[test]
fn a_first_pair_opens_opposed_whichever_it_is() {
    for (pairs, on_the_plate) in [([REST, RIGHT_LEVEL], true), ([RIGHT_LEVEL, REST], false)] {
        let mut scene = Scene::blocks();
        let tool = scene.mated(&pairs);
        assert!(tool.rows()[0].flip());
        assert!((scene.gap(pairs[0]).1 + 1.0).abs() < 1e-9);
        let middle = scene.at([0.0, 0.0, MATING_HEIGHT[RIGHT] / 2.0]);
        assert_eq!(middle[2] > TOP && middle[0] < HALF[LEFT], on_the_plate);
        // Turned level, the side first gives what the rest first does.
        if !on_the_plate {
            let mut scene = Scene::blocks();
            let mut tool = scene.mated(&pairs[..1]);
            tool.set_sense(0, false);
            scene.lands(&mut tool);
            let rest = scene.faces(REST);
            scene.pick_pair(&mut tool, rest);
            assert!(scene.holds(REST, -1.0) && scene.holds(RIGHT_LEVEL, 1.0));
        }
    }
}

/// **A pair removed keeps the copy where it stands though the parts' angles
/// have parted**, by less than the tolerance tells or by degrees: what is
/// left is read the way round it stands.
#[test]
fn a_pair_removed_after_the_angles_part_throws_nothing() {
    let eps = pncad::geom_core::Tol::witness().eps();
    let (little, more) = (1e-3 * eps, 1e3 * eps);
    for (by, goes) in [(little, 0), (little, 1), (more, 0), (more, 2), (0.02, 1)] {
        let mut scene = Scene::blocks();
        scene.mated(&[REST, RIGHT_LEVEL, FRONT_LEVEL]);
        scene.lean(by);
        let mut tool = scene.editor();
        let stood = scene.stands();
        tool.strike(goes, true);
        scene.lands(&mut tool);
        // A leaning side comes back to its face by its lean, over the plate.
        let moved = scene.moved_from(stood);
        assert!(
            moved < 1e-9 + 4.0 * HALF[LEFT] * by,
            "leant {by:e}, {goes} removed: thrown {moved}"
        );
    }
}

/// **A parted mate turned says the angle its parts differ by**, not the half
/// turn it was given, and names each pair.
#[test]
fn a_parted_mate_turned_says_its_parts_own_angle() {
    for (pairs, parted) in [
        ([REST, FRONT_LEVEL, RIGHT_LEVEL], 3),
        ([FRONT_LEVEL, RIGHT_LEVEL, REST], 2),
    ] {
        let mut scene = Scene::blocks();
        scene.mated(&pairs);
        scene.lean(3.0_f64.to_radians());
        let mut tool = scene.editor();
        let turned = !tool.rows()[0].flip();
        tool.set_sense(0, turned);
        assert!(!scene.offered(&mut tool), "it is held");
        let why = scene.session.way_out(&tool).why.expect("said");
        let said = why.to_string();
        assert!(
            said.contains("mate 1 pair 1 in place")
                && said.contains(&format!("mate 1 pair {parted} brings"))
                && said.contains("3° apart"),
            "{said}"
        );
    }
}

/// **An edge of a face that a variable names joins its rest**, as an edge of
/// one that none names does.
#[test]
fn an_edge_of_a_named_face_joins_the_rest() {
    let mut scene = Scene::blocks();
    scene.mated(&[REST]);
    scene.name_the_target("deck");
    let mut tool = scene.editor();
    // Beside a side, the name stays in what the mate reads.
    let names_gone = |scene: &Scene, tool: &PlacementEditor| {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = (tool.proposal(doc, ev, scene.session.tol())).expect("a bundle");
        let names = proposal
            .names_gone
            .iter()
            .filter_map(|&var| doc.var_name(var));
        names.map(ToString::to_string).collect::<Vec<_>>()
    };
    let mut beside = tool.clone();
    let level = scene.faces(RIGHT_LEVEL);
    scene.give(&mut beside, level);
    assert_eq!(names_gone(&scene, &beside), Vec::<String>::new());
    // A flag of the face with its edge reads the face, and says that it does.
    let edges = scene.front_edges();
    scene.give(&mut tool, edges);
    assert_eq!(names_gone(&scene, &tool), ["deck"]);
    scene.lands(&mut tool);
    assert_eq!(scene.counts(), (1, 1));
    assert!(scene.holds(REST, -1.0) && scene.holds(FRONT_LEVEL, 1.0));
}

/// **A pair of two faces made an axis takes the edges instead**, and lands as
/// the flag they make.
#[test]
fn a_pair_of_faces_is_made_one_of_edges() {
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST, FRONT_LEVEL]);
    let stood = scene.at([0.0; 3]);
    tool.choose_kind(1, VarKind::Axis, scene.session.landed_pair());
    tool.focus(1);
    let edges = scene.front_edges();
    scene.give(&mut tool, edges);
    scene.lands(&mut tool);
    assert_eq!(
        (tool.rows().len(), tool.rows()[0].kind(), scene.counts()),
        (1, VarKind::Flag, (1, 1))
    );
    assert!(near(scene.at([0.0; 3]), stood));
}

/// **What a removal or a finer mate lets go of is what is lost**: an
/// expression in the removed pair's offset is said, a slide that goes on
/// under another name is not, nor is a number that is read again.
#[test]
fn only_what_is_lost_is_listed() {
    let mut scene = Scene::blocks();
    scene.declare("px", 0.003);
    let mut tool = scene.mated(&[REST, RIGHT_LEVEL]);
    let by = viewer::placement::typed_offset(scene.session.committed_doc(), "px + 2 mm")
        .unwrap_or_else(|refused| panic!("{refused}"));
    tool.set_offset(1, by);
    scene.lands(&mut tool);
    tool.strike(1, true);
    let goes = scene.goes(&tool);
    assert!(
        matches!(&goes[..], [(name, by)] if name == "offset" && by.contains("px")),
        "{goes:?}"
    );
    // A number of a removed pair goes with the row that showed it.
    tool.strike(1, false);
    tool.set_offset(1, Some(len(0.004)));
    scene.lands(&mut tool);
    tool.strike(1, true);
    assert_eq!(scene.goes(&tool), []);

    // The slide along the plate's side, which a level front leaves alone.
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST]);
    let slides = scene.values(&tool);
    let along = slides.iter().map(|(coord, _)| coord.clone()).nth(1);
    tool.type_value(along.expect("a second slide"), len(0.007));
    scene.lands(&mut tool);
    let level = scene.faces(RIGHT_LEVEL);
    scene.give(&mut tool, level);
    assert_eq!(scene.goes(&tool), [], "{:?}", scene.values(&tool));
    scene.lands(&mut tool);
    let kept = scene.values(&tool);
    assert!(
        matches!(&kept[..], [(_, by)] if by == "0.007 m"),
        "{kept:?}"
    );
}

/// **A number typed on a freedom that a removal keeps is written as it was
/// typed**, not as rounding reads it back.
#[test]
fn a_typed_number_is_kept_through_a_removal() {
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST]);
    let edges = scene.upright();
    scene.pick_pair(&mut tool, edges);
    tool.type_value(Coord::SPIN, viewer::test_support::ang(0.3));
    scene.lands(&mut tool);
    let typed = scene.values(&tool);
    let stood = scene.stands();
    tool.strike(1, true);
    scene.lands(&mut tool);
    assert!(scene.moved_from(stood) < 1e-9);
    let spin = |values: &[(Coord<Operand>, String)]| {
        let spin = values.iter().find(|(coord, _)| *coord == Coord::SPIN);
        spin.map(|(_, by)| by.clone())
    };
    assert_eq!(spin(&scene.values(&tool)), spin(&typed));
}

/// **A row that says two pairs beside a rest is held whole, and each row is
/// followed to where it lands**: what is held by a row's key stays that
/// row's, and the pair the row did not have takes one of its own.
#[test]
fn a_flag_row_beside_a_rest_keeps_each_rows_key() {
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST]);
    let rest = tool.rows()[0].key();
    tool.add_mate(VarKind::Flag);
    let flag = tool.rows()[1].key();
    let sides = vec![
        scene.face(RIGHT, X),
        scene.face(RIGHT, FRONT),
        scene.face(LEFT, X),
        scene.face(LEFT, FRONT),
    ];
    scene.give(&mut tool, sides);
    scene.lands(&mut tool);
    let keys: Vec<_> = tool
        .rows()
        .iter()
        .map(viewer::placement::MateRow::key)
        .collect();
    assert_eq!(keys.len(), 3);
    assert_eq!((keys[0], keys[2]), (flag, rest), "{keys:?}");
    assert!(keys[1] != flag && keys[1] != rest, "{keys:?}");
    // A pair's key is its own as the ones before it leave, and as an undo
    // brings them back.
    tool.strike(0, true);
    scene.lands(&mut tool);
    let left: Vec<_> = tool
        .rows()
        .iter()
        .map(viewer::placement::MateRow::key)
        .collect();
    assert_eq!(left, keys[1..]);
    scene.undo();
    let landed = scene.session.landed_pair().expect("landed");
    let _ = tool.reconcile(scene.session.committed_doc(), landed);
    let back: Vec<_> = tool
        .rows()
        .iter()
        .map(viewer::placement::MateRow::key)
        .collect();
    assert_eq!(back.len(), 3);
    assert_eq!(back[1..], left);
    assert!(!keys[1..].contains(&back[0]), "{back:?}");
    // So is one picked again, whose sides the undo gives back.
    tool.focus(0);
    let other = scene.faces((BACK_X, BACK_X));
    scene.give(&mut tool, other);
    scene.lands(&mut tool);
    scene.undo();
    let landed = scene.session.landed_pair().expect("landed");
    let _ = tool.reconcile(scene.session.committed_doc(), landed);
    let again: Vec<_> = (tool.rows().iter())
        .map(viewer::placement::MateRow::key)
        .collect();
    assert_eq!(again, back);
}

impl Scene {
    /// `op` done, and `tool` brought after it as the app does.
    fn walks(&mut self, tool: &mut PlacementEditor, op: SessionOp) {
        let done = self.session.perform(op);
        assert!(done.refusal.is_none(), "{:?}", done.refusal);
        self.session.pump();
        let landed = self.session.landed_pair().expect("landed");
        let _ = tool.reconcile(self.session.committed_doc(), landed);
    }
}

/// **A row is the row it was however often a removal is undone and done
/// again**: each keeps its key, and what the editor holds of it, the offset
/// of its own among them, is that row's.
#[test]
fn undo_and_redo_leave_each_row_its_key() {
    for goes in 0..3 {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&[REST, RIGHT_LEVEL, FRONT_LEVEL]);
        for (row, by) in [(0, 0.001), (1, 0.002), (2, 0.003)] {
            tool.set_offset(row, Some(len(by)));
            scene.lands(&mut tool);
        }
        let rows = |tool: &PlacementEditor| -> Vec<_> {
            (tool.rows().iter())
                .map(|row| (row.key(), row.offset().and_then(Formula::literal_value)))
                .collect()
        };
        // Opened afresh, its keys are the first ones.
        let mut tool = scene.editor();
        let mut stay = rows(&tool);
        stay.remove(goes);
        tool.strike(goes, true);
        scene.lands(&mut tool);
        assert_eq!(rows(&tool), stay, "{goes} removed");
        for turn in 0..2 {
            for op in [SessionOp::Undo, SessionOp::Redo] {
                let what = format!("{goes} removed, turn {turn}, {op:?}");
                scene.walks(&mut tool, op);
                let now = rows(&tool);
                let kept = now.iter().filter(|row| stay.contains(row)).copied();
                assert_eq!(kept.collect::<Vec<_>>(), stay, "{what}: {now:?}");
                assert!(!tool.holds_changes(), "{what}: nothing waits");
                assert!(!scene.offered(&mut tool), "{what}: nor lands");
            }
        }
    }
}

/// **A row is found by what it reads before it is by its place**: a landing
/// that takes one pair away and adds another leaves as many, and its undo
/// puts each row a place on from where it was.
#[test]
fn a_row_is_found_by_what_it_reads_before_its_place() {
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST, RIGHT_LEVEL]);
    let side = tool.rows()[1].key();
    tool.strike(0, true);
    let fronts = scene.faces(FRONT_LEVEL);
    scene.pick_pair(&mut tool, fronts);
    let front = tool.rows()[1].key();
    assert_eq!((tool.rows().len(), tool.rows()[0].key()), (2, side));
    scene.walks(&mut tool, SessionOp::Undo);
    let keys: Vec<_> = (tool.rows().iter())
        .map(viewer::placement::MateRow::key)
        .collect();
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[1], side, "the side is a place on: {keys:?}");
    assert!(keys[0] != side && keys[0] != front, "{keys:?}");
}

/// **A pair picked again on the faces it holds writes nothing.**
#[test]
fn a_pair_picked_again_where_it_is_writes_no_step() {
    let mut scene = Scene::blocks();
    let pairs = [REST, RIGHT_LEVEL];
    let mut tool = scene.mated(&pairs);
    tool.set_offset(1, Some(len(0.003)));
    scene.lands(&mut tool);
    let (bundle, states) = (scene.bundle(), scene.session.history().len());
    for (row, pair) in pairs.into_iter().enumerate() {
        tool.focus(row);
        let picks = scene.faces(pair);
        scene.give(&mut tool, picks);
        assert!(!scene.offered(&mut tool), "{pair:?}: nothing to land");
        assert!(tool.pending().is_none() && tool.closing_loses().is_none());
    }
    assert_eq!(
        (scene.bundle(), scene.session.history().len()),
        (bundle, states)
    );
}

/// **An offset of the whole mate is added to a pair's own** where a removal
/// leaves that pair alone.
#[test]
fn a_whole_offset_is_added_to_the_one_a_pair_left_has() {
    let mut scene = Scene::blocks();
    let mate = stood_off_pivot(&scene, false, 0.004);
    scene.write(mate);
    let mut tool = scene.editor();
    tool.set_offset(0, Some(len(0.003)));
    scene.lands(&mut tool);
    let stood = scene.stands();
    assert!((scene.gap(REST).0 - 0.007).abs() < 1e-9);
    tool.strike(1, true);
    scene.lands(&mut tool);
    assert!(scene.moved_from(stood) < 1e-9, "the copy stays");
    let by = scene.editor().rows()[0]
        .offset()
        .and_then(Formula::literal_value);
    assert!(by.is_none_or(|by| (by - 0.007).abs() < 1e-12), "{by:?}");
}

/// **A pair keeps its focus, and what its kind has no place for, as the
/// bundle is loaded again**, and its mate's other pairs take neither.
#[test]
fn a_reload_gives_each_pair_back_its_own() {
    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST, RIGHT_LEVEL]);
    tool.set_offset(1, Some(len(0.003)));
    scene.lands(&mut tool);
    // The second pair's sides made upright edges, which stand off by nothing.
    tool.focus(1);
    tool.choose_kind(1, VarKind::Axis, scene.session.landed_pair());
    let edges = scene.upright();
    scene.give(&mut tool, edges);
    scene.lands(&mut tool);
    assert_eq!(tool.rows().len(), 2);
    assert!(tool.unused_offset(1).is_some() && tool.unused_offset(0).is_none());
    // Another change, and its undo.
    tool.set_offset(0, Some(len(0.002)));
    scene.lands(&mut tool);
    scene.undo();
    let landed = scene.session.landed_pair().expect("landed");
    let _ = tool.reconcile(scene.session.committed_doc(), landed);
    assert_eq!(tool.rows()[0].offset(), None, "premise: undone");
    assert!(tool.unused_offset(1).is_some() && tool.unused_offset(0).is_none());
    assert_eq!(tool.active(), Some(1));
    tool.choose_kind(1, VarKind::Plane, scene.session.landed_pair());
    let by = tool.rows()[1].offset().and_then(Formula::literal_value);
    assert_eq!(by, Some(0.003), "its own, and not the first pair's");
}

impl Scene {
    /// `body` slanted: its top moved by `by` along x.
    fn slant(&mut self, body: usize, by: f64) {
        let slanted = self.session.perform(SessionOp::SetSlot {
            node: self.bodies[body],
            slot: pncad::document::SlotId::Slide(pncad::document::SketchAxis::X),
            value: viewer::SlotValue::Continuous(by),
        });
        assert!(slanted.refusal.is_none(), "{:?}", slanted.refusal);
        self.session.pump();
    }
}

/// **An axis that leans to the face, alike on both parts, is told so**, and
/// one that runs along it and is no edge of it that.
#[test]
fn an_axis_that_makes_no_pivot_says_how_it_stands() {
    let mut scene = Scene::blocks();
    for body in [LEFT, RIGHT] {
        scene.slant(body, 0.1 * MATING_HEIGHT[body]);
    }
    let mut tool = scene.mated(&[REST]);
    let leaning = [RIGHT, LEFT]
        .map(|body| {
            let at = [-HALF[body], -HALF[body], 0.0];
            scene.edge(body, scene.edge_named(body, at, [0.1, 0.0, 1.0]))
        })
        .to_vec();
    let (why, said) = refused(&mut scene, &mut tool, leaning);
    let Why::OffSquare(by) = why else {
        panic!("{why:?}")
    };
    assert!((by - 0.1_f64.atan()).abs() < 1e-9, "{by}");
    assert!(said.contains("off square"), "{said}");

    let mut scene = Scene::blocks();
    let mut tool = scene.mated(&[REST]);
    let top = MATING_HEIGHT[RIGHT];
    let edges = vec![scene.front_edge(RIGHT, top), scene.front_edge(LEFT, TOP)];
    let (why, said) = refused(&mut scene, &mut tool, edges);
    assert_eq!(why, Why::RunsAlong);
    assert!(said.contains("no edge of it"), "{said}");
}

/// **A pivot whose axis has since leant says by how much**, on whichever
/// part it leans.
#[test]
fn a_pivot_parted_on_either_part_says_its_angle() {
    for body in [LEFT, RIGHT] {
        let mut scene = Scene::blocks();
        let mut tool = scene.mated(&[REST]);
        let edges = scene.upright();
        scene.pick_pair(&mut tool, edges);
        scene.slant(body, 0.1 * MATING_HEIGHT[body]);
        let tool = scene.editor();
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = (tool.proposal(doc, ev, scene.session.tol())).expect("a bundle");
        let [(1, by)] = proposal.apart[..] else {
            panic!("{body}: {:?}", proposal.apart)
        };
        assert!((by - 0.1_f64.atan()).abs() < 1e-9, "{body}: {by}");
    }
}
