//! **Two faces picked beside an axis say which way the copy faces** (DESIGN
//! `[variables.poses]`): a part on its hole, a shaft in its hub and a flange
//! laid flush are each turned or run by the picks a person makes, landed as
//! the panel lands them, and judged by where the bodies' own faces and holes
//! stand.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::flag_and_pivot::Scene;

use pncad::document::pose::PoseValue;
use pncad::document::{
    AuthoredNode, Coord, Formula, LoopProgram, Node, Placed, ProfileProgram, ProgramArcData,
    ProgramStep, ProgramTarget, TargetAxis, VarKind,
};
use pncad::geom_core::linalg::{Affine3, Point3, Vec3};
use pncad::prelude::StableName;
use pncad::quantity::{MM, Notation};
use viewer::one_mate::Why;
use viewer::placement::{MatePick, PlacementEditor};
use viewer::session::SessionOp;
use viewer::test_support::{MATING_AT, MATING_HEIGHT, ang, len};

test_utils::gated_to![
    "crates/viewer/src/placement.rs",
    "crates/viewer/src/placement/pairs.rs",
    "crates/viewer/src/one_mate.rs",
    "crates/editor-core/src/mate/finer.rs",
    "crates/editor-core/src/pose.rs",
    "crates/viewer/tests/flag_and_pivot.rs",
];

const PLATE: usize = 0;
const PART: usize = 1;

type Dir = [f64; 3];
const UP: Dir = [0.0, 0.0, 1.0];
const DOWN: Dir = [0.0, 0.0, -1.0];
const FRONT: Dir = [0.0, -1.0, 0.0];
const REAR: Dir = [0.0, 1.0, 0.0];
const X: Dir = [1.0, 0.0, 0.0];
const BACK_X: Dir = [-1.0, 0.0, 0.0];

const HOLE: f64 = 0.004;

/// The outline `corners` with a round hole at each of `holes`.
fn holed(corners: Vec<[f64; 2]>, holes: Vec<[f64; 2]>) -> impl Fn([f64; 2]) -> AuthoredNode {
    move |[x, y]| {
        let at = corners.iter().map(|&[a, b]| (x + a, y + b));
        let outline = LoopProgram::polygon(at.collect::<Vec<_>>()).expect("finite corners");
        let mut loops = vec![outline.into()];
        loops.extend(holes.iter().map(|&[a, b]| {
            LoopProgram::Circle {
                centre: [len(x + a), len(y + b)],
                radius: len(HOLE),
            }
            .into()
        }));
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        })
    }
}

/// A box from `x0`, `y0` to `x1`, `y1`.
fn boxed([x0, y0]: [f64; 2], [x1, y1]: [f64; 2]) -> Vec<[f64; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// A plate with a hole at its middle and a ledge beside it: `INNER` looks
/// towards the hole from 12 mm in front of it, and its front away from 25 mm.
fn ledged() -> Vec<[f64; 2]> {
    vec![
        [-0.025, -0.025],
        [0.025, -0.025],
        [0.025, INNER],
        [0.012, INNER],
        [0.012, 0.025],
        [-0.025, 0.025],
    ]
}
const INNER: f64 = -0.012;

/// A lever on the plate: its hole 6 mm from its front.
fn levered() -> Scene {
    Scene::of([
        &holed(ledged(), vec![[0.0, 0.0]]),
        &holed(boxed([-0.01, -0.006], [0.03, 0.01]), vec![[0.0, 0.0]]),
    ])
}

/// How a sentence says a length here.
const IN_MM: Notation = Notation {
    length: MM,
    ..Notation::CANONICAL
};

impl Scene {
    /// `body`'s flat faces that look along `dir`, each by its distance that
    /// way from the body's axis.
    fn flats(&self, body: usize, dir: Dir) -> Vec<(StableName, f64)> {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let node = self.bodies[body];
        let out = MATING_AT[body] * dir[0];
        (pncad::select::all_faces(ev, node).into_iter())
            .filter_map(|name| {
                let tol = self.session.tol();
                match pncad::select::entity_pose(ev, node, &name, VarKind::Plane, tol) {
                    Ok(Ok(Some(PoseValue::Plane { normal, offset })))
                        if (normal.get() - Vec3::from_array(dir)).norm() < 1e-9 =>
                    {
                        Some((name, offset - out))
                    }
                    _ => None,
                }
            })
            .collect()
    }

    fn flat(&self, body: usize, dir: Dir, off: f64) -> MatePick {
        let (name, _) = (self.flats(body, dir).into_iter())
            .find(|(_, at)| (at - off).abs() < 1e-9)
            .unwrap_or_else(|| panic!("no face of {body} looks {dir:?} at {off}"));
        viewer::session::FaceSelection {
            name,
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    /// The round wall of `body` nearest to being about its own axis.
    fn wall(&self, body: usize) -> MatePick {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let node = self.bodies[body];
        let name = (pncad::select::all_faces(ev, node).into_iter())
            .find(|name| {
                let tol = self.session.tol();
                let read = pncad::select::entity_pose(ev, node, name, VarKind::Axis, tol);
                matches!(read, Ok(Ok(Some(PoseValue::Axis(line))))
                    if (line.foot() - Point3::new(MATING_AT[body], 0.0, 0.0)).norm() < 1e-9)
            })
            .expect("a round wall");
        viewer::session::FaceSelection {
            name,
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    /// The hole at `(x, y)` of `body`, by its rim at the height `z`.
    fn hole(&self, body: usize, [x, y]: [f64; 2], z: f64) -> MatePick {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let node = self.bodies[body];
        let at = Point3::new(MATING_AT[body] + x, y, z);
        let name = (pncad::select::all_edges(ev, node).into_iter())
            .find(|name| {
                let tol = self.session.tol();
                let read = pncad::select::entity_pose(ev, node, name, VarKind::Pivot, tol);
                matches!(read, Ok(Ok(Some(PoseValue::Pivot { point, .. })))
                    if (point - at).norm() < 1e-9)
            })
            .expect("a rim there");
        self.edge(body, name)
    }

    fn holes(&self) -> Vec<MatePick> {
        let top = MATING_HEIGHT[PLATE];
        vec![
            self.hole(PART, [0.0; 2], 0.0),
            self.hole(PLATE, [0.0; 2], top),
        ]
    }

    fn rest(&self) -> Vec<MatePick> {
        vec![
            self.flat(PART, DOWN, 0.0),
            self.flat(PLATE, UP, MATING_HEIGHT[PLATE]),
        ]
    }

    /// `picks` clicked with no row focused, landed as one undo step.
    fn turns(&mut self, tool: &mut PlacementEditor, picks: Vec<MatePick>) {
        let states = self.session.history().len();
        assert_eq!(tool.active(), None, "a pick starts a pair");
        self.give(tool, picks);
        self.lands(tool);
        assert_eq!(self.session.history().len(), states + 1, "one step");
    }

    fn undone(&mut self) {
        let undone = self.session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
        self.session.pump();
    }

    /// Where the plate stands.
    fn plate(&self) -> Affine3<f64> {
        let (doc, ev) = self.session.landed_pair().expect("landed");
        pncad::document::SolvedPoses::of(doc, ev)
            .relative(self.copies[PLATE])
            .expect("the plate stands")
            .to_affine()
    }

    /// The plate's `at`, off its axis at its foot, where it stands.
    fn on_plate(&self, at: [f64; 3]) -> Point3<f64> {
        let at = Point3::new(MATING_AT[PLATE] + at[0], at[1], at[2]);
        self.plate().transform_point(at)
    }

    /// The part's own origin off the plate's hole at its top, and which way
    /// the part's `on` looks beside the plate's `to`: `1` alike, `-1`
    /// opposed.
    fn off_and_facing(&self, on: Dir, to: Dir) -> (f64, f64) {
        let foot = Point3::from_array(self.at([0.0; 3]));
        let mouth = self.on_plate([0.0, 0.0, MATING_HEIGHT[PLATE]]);
        let look = |at: Affine3<f64>, dir| at.linear * Vec3::from_array(dir);
        let facing = look(self.stands(), on).dot(look(self.plate(), to));
        ((foot - mouth).norm(), facing)
    }

    /// What each row says of a pair that does not meet.
    fn told(&self, tool: &PlacementEditor) -> Vec<(usize, String)> {
        let (doc, ev) = self.session.landed_pair().expect("landed");
        let proposal = tool
            .proposal(doc, ev, self.session.tol())
            .expect("a bundle");
        let said = proposal.apart.iter();
        said.map(|apart| (apart.row, apart.said(IN_MM))).collect()
    }

    /// How far apart the one pair stands that does not meet.
    fn gap_left(&self, tool: &PlacementEditor) -> f64 {
        let (doc, ev) = self.session.landed_pair().expect("landed");
        let proposal = tool.proposal(doc, ev, self.session.tol());
        let proposal = proposal.expect("a bundle");
        let [apart] = proposal.apart[..] else {
            panic!("{:?}", proposal.apart)
        };
        apart.distance.expect("a distance")
    }

    /// The plate stood turned by `by` about its own hole, and moved.
    fn turn_plate(&mut self, by: f64) {
        let placement = self.copies[PLATE];
        let tool = PlacementEditor::edit(self.session.committed_doc(), placement);
        let tool = tool.expect("a placement");
        let values = Placed::unmated(vec![
            (Coord::slide(TargetAxis::X), len(0.01)),
            (Coord::spin(TargetAxis::Z), ang(by)),
        ]);
        let op = SessionOp::SetBundle {
            placement,
            base: tool.door().expect("open").base.clone(),
            target: tool.target().expect("open").clone(),
            constraints: values.bundle().to_vec(),
        };
        let outcome = self.session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        self.session.pump();
    }

    /// `body`'s outline drawn again, its holes as they are.
    fn redraw(&mut self, body: usize, corners: &[[f64; 2]]) {
        let doc = self.session.committed_doc();
        let [profile] = doc.upstream(self.bodies[body])[..] else {
            panic!("one profile")
        };
        let Some(Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        let base = viewer::sketch::written_program(doc, program);
        let at = corners.iter().map(|&[x, y]| (MATING_AT[body] + x, y));
        let outline = LoopProgram::polygon(at.collect::<Vec<_>>()).expect("finite corners");
        let mut loops = base.loops.clone();
        loops[0] = outline.into();
        let edited = self.session.perform(SessionOp::EditSteps {
            node: profile,
            ids: base.kept_in_place(),
            base,
            loops,
        });
        assert!(edited.refusal.is_none(), "{:?}", edited.refusal);
        self.session.pump();
    }

    /// The freedoms that the bundle leaves to numbers.
    fn left(&self) -> usize {
        self.bundle().iter().filter(|c| c.value().is_some()).count()
    }
}

/// **A lever set on its hole turns to a ledge by two more clicks**, whatever
/// the distances: it stays on its hole, nothing is left, and its row says how
/// far apart the two stand. A ledge that looks towards the hole is set against
/// the lever's front, and one that looks away level with it. Turned, the plate
/// takes the lever along; its ledge moved, the lever stays and the row says
/// the new gap; and each step is undone alone.
#[test]
fn a_part_on_its_hole_turns_against_a_ledge_by_picks() {
    turned_to_a_ledge(REAR, INNER, "6 mm", "12 mm");
}

/// [`a_part_on_its_hole_turns_against_a_ledge_by_picks`], level with one.
#[test]
fn a_part_on_its_hole_turns_level_with_a_ledge_by_picks() {
    turned_to_a_ledge(FRONT, 0.025, "19 mm", "25 mm");
}

/// The lever turned to the ledge that looks `to`, `off` from the hole: the gap
/// its row says, and the one once the ledge has moved 6 mm away.
fn turned_to_a_ledge(to: Dir, off: f64, gap: &str, moved_gap: &str) {
    let level = to == FRONT;
    let facing = if level { 1.0 } else { -1.0 };
    let what = format!("{to:?}");
    let mut scene = levered();
    let mut tool = scene.editor();
    let mut stood = vec![(scene.bundle(), scene.at([0.03, 0.0, 0.0]))];
    let mut picks = vec![scene.holes(), scene.rest()];
    if level {
        picks.reverse();
    }
    for pair in picks {
        scene.turns(&mut tool, pair);
        stood.push((scene.bundle(), scene.at([0.03, 0.0, 0.0])));
    }
    if level {
        // Stood the other way about, it turns to the ledge the same.
        tool.type_value(Coord::SPIN, ang(2.5));
        scene.lands(&mut tool);
        stood.push((scene.bundle(), scene.at([0.03, 0.0, 0.0])));
    }
    let flats = vec![scene.flat(PART, FRONT, 0.006), scene.flat(PLATE, to, off)];
    scene.turns(&mut tool, flats);
    let (foot, looks) = scene.off_and_facing(FRONT, to);
    assert!(foot < 1e-9, "{what}: {foot} off its hole");
    assert!((looks - facing).abs() < 1e-9, "{what}: {looks}");
    assert_eq!(scene.left(), 0, "{what}: nothing is left");
    let row = tool.rows().len() - 1;
    let [(at, said)] = &scene.told(&tool)[..] else {
        panic!("{what}: {:?}", scene.told(&tool))
    };
    assert_eq!(*at, row);
    assert!(
        said.contains(&format!("stand {gap} apart")) && said.contains("which way"),
        "{what}: {said}"
    );
    assert_eq!(tool.rows()[row].kind(), VarKind::Direction, "{what}");
    assert_eq!(tool.rows()[row].flip(), facing < 0.0, "{what}");

    if level {
        // One press turns it about, on its hole.
        tool.set_sense(row, facing > 0.0);
        scene.lands(&mut tool);
        let (foot, looks) = scene.off_and_facing(FRONT, to);
        assert!(
            foot < 1e-9 && (looks + facing).abs() < 1e-9,
            "{what}: flipped"
        );
        scene.undone();
    }
    scene.turn_plate(0.7);
    let (foot, looks) = scene.off_and_facing(FRONT, to);
    assert!(
        foot < 1e-9 && (looks - facing).abs() < 1e-9,
        "{what}: it follows"
    );
    scene.undone();
    let mut moved = ledged();
    if to == REAR {
        (moved[2][1], moved[3][1]) = (-0.018, -0.018);
    } else {
        (moved[0][1], moved[1][1]) = (-0.031, -0.031);
    }
    let was = scene.at([0.03, 0.0, 0.0]);
    scene.redraw(PLATE, &moved);
    let near =
        |a: [f64; 3], b: [f64; 3]| (Point3::from_array(a) - Point3::from_array(b)).norm() < 1e-9;
    assert!(near(scene.at([0.03, 0.0, 0.0]), was), "{what}: it stays");
    let told = scene.told(&scene.editor());
    assert!(
        told[0].1.contains(&format!("stand {moved_gap} apart")),
        "{what}: {told:?}"
    );
    scene.undone();
    for (bundle, at) in stood.iter().rev() {
        scene.undone();
        assert_eq!(&scene.bundle(), bundle, "{what}");
        assert!(near(scene.at([0.03, 0.0, 0.0]), *at), "{what}: undone");
    }
}

/// **The turn's pair removed gives the pivot back with the part where it
/// stands**, and a draft put on the part's front later leaves it placed, its
/// row saying the angle.
#[test]
fn the_turns_pair_goes_alone_and_a_later_draft_unplaces_nothing() {
    let mut scene = levered();
    let mut tool = scene.editor();
    for pair in [scene.holes(), scene.rest()] {
        scene.turns(&mut tool, pair);
    }
    let flats = vec![
        scene.flat(PART, FRONT, 0.006),
        scene.flat(PLATE, REAR, INNER),
    ];
    scene.turns(&mut tool, flats);
    let was = scene.at([0.03, 0.0, 0.0]);
    scene.slant_front(0.1);
    let told = scene.told(&scene.editor());
    assert!(
        told.iter()
            .any(|(row, said)| *row == 2 && said.contains("stand 5.71° and")),
        "{told:?}"
    );
    let (_, looks) = scene.off_and_facing(X, X);
    assert!((looks.abs() - 1.0).abs() < 1e-9, "turned as it was");
    scene.undone();
    let mut tool = scene.editor();
    tool.strike(2, true);
    scene.lands(&mut tool);
    assert_eq!(
        (tool.rows().len(), scene.left()),
        (2, 1),
        "the spin is left"
    );
    let now = scene.at([0.03, 0.0, 0.0]);
    assert!((Point3::from_array(now) - Point3::from_array(was)).norm() < 1e-9);
}

impl Scene {
    /// The part's walls leaned along `y` by `by` over its height.
    fn slant_front(&mut self, by: f64) {
        let slanted = self.session.perform(SessionOp::SetSlot {
            node: self.bodies[PART],
            slot: pncad::document::SlotId::Slide(pncad::document::SketchAxis::Y),
            value: viewer::SlotValue::Continuous(by * MATING_HEIGHT[PART]),
        });
        assert!(slanted.refusal.is_none(), "{:?}", slanted.refusal);
        self.session.pump();
    }
}

/// A round of radius `r` with a flat `off` its middle, looking `quarter`
/// quarter turns from `+x`: its loop, about `(x, y)`.
fn d_shape([x, y]: [f64; 2], r: f64, off: f64, quarter: usize) -> LoopProgram<Formula> {
    let half = (r * r - off * off).sqrt();
    let at = |a: f64, b: f64| {
        let [a, b] = [[a, b], [-b, a], [-a, -b], [b, -a]][quarter];
        [len(x + a), len(y + b)]
    };
    LoopProgram::Chain(vec![
        ProgramStep::Start(at(off, half)),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: at(0.0, 0.0),
            winding: pncad::prelude::ArcSweep::Ccw,
            target: ProgramTarget::Point(at(off, -half)),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// **A D-shaped shaft on its hub's axis turns to fit and keeps its slide**,
/// however either was drawn: its flat comes against the hub's, a tenth of a
/// millimetre clear as the two were made, and the slide moves it along the
/// axis alone.
#[test]
fn a_d_shaped_shaft_turns_to_fit_however_it_was_drawn() {
    let looks = |quarter: usize| [X, REAR, BACK_X, FRONT][quarter];
    for (hub, shaft) in [(0, 0), (0, 2), (0, 1), (3, 1)] {
        let what = format!("hub {hub}, shaft {shaft}");
        let mut scene = Scene::of([
            &move |[x, y]| {
                let corners = boxed([-0.02, -0.02], [0.02, 0.02]);
                let at = corners.iter().map(|&[a, b]| (x + a, y + b));
                let outline = LoopProgram::polygon(at.collect::<Vec<_>>()).expect("finite");
                Node::Profile(ProfileProgram {
                    loops: vec![outline.into(), d_shape([x, y], 0.0101, 0.0061, hub).into()],
                    ids: Vec::new(),
                    on: None,
                })
            },
            &move |at| {
                Node::Profile(ProfileProgram {
                    loops: vec![d_shape(at, 0.01, 0.006, shaft).into()],
                    ids: Vec::new(),
                    on: None,
                })
            },
        ]);
        let mut tool = scene.editor();
        let walls = vec![scene.wall(PART), scene.wall(PLATE)];
        scene.turns(&mut tool, walls);
        // The hub's flat looks into its hole.
        let inward = looks((hub + 2) % 4);
        let flats = vec![
            scene.flat(PART, looks(shaft), 0.006),
            scene.flat(PLATE, inward, -0.0061),
        ];
        scene.turns(&mut tool, flats);
        let (_, facing) = scene.off_and_facing(looks(shaft), looks(hub));
        assert!((facing - 1.0).abs() < 1e-9, "{what}: {facing}, it fits");
        assert_eq!(scene.left(), 1, "{what}: the slide");
        let told = scene.told(&tool);
        assert!(told[0].1.contains("stand 0.1 mm apart"), "{what}: {told:?}");
        let was = scene.at([0.0; 3]);
        tool.type_value(Coord::SLIDE, len(0.013));
        scene.lands(&mut tool);
        let now = scene.at([0.0; 3]);
        assert!(
            (now[0] - was[0]).abs() < 1e-9 && (now[1] - was[1]).abs() < 1e-9,
            "{what}: along the axis"
        );
        assert!((now[2].abs() - 0.013).abs() < 1e-9, "{what}: {now:?}");
        scene.undone();
        scene.undone();
        assert_eq!(scene.left(), 2, "{what}: the slide and the spin");
    }
}

/// **A face through the axis takes the nearer turn**, since neither way fits
/// better.
#[test]
fn a_face_through_the_axis_takes_the_nearer_turn() {
    turned_the_nearer_way(false, &[0.4, 2.8]);
}

/// **Two edges beside a pivot take the nearer turn too**, and their row says
/// how far apart they stand.
#[test]
fn two_edges_take_the_nearer_turn_and_say_their_distance() {
    turned_the_nearer_way(true, &[2.8]);
}

/// A part spun on its hole by each of `spins`, and turned by two edges or two
/// faces, the copy's face through its hole.
fn turned_the_nearer_way(edges: bool, spins: &[f64]) {
    // A part whose front runs through its hole's middle, beside the hole.
    let stepped = vec![
        [-0.02, -0.01],
        [0.01, -0.01],
        [0.01, 0.0],
        [0.03, 0.0],
        [0.03, 0.02],
        [-0.02, 0.02],
    ];
    for &spun in spins {
        let what = format!("edges {edges}, spun {spun}");
        let mut scene = Scene::of([
            &holed(ledged(), vec![[0.0, 0.0]]),
            &holed(stepped.clone(), vec![[0.0, 0.0]]),
        ]);
        let mut tool = scene.editor();
        let holes = scene.holes();
        scene.turns(&mut tool, holes);
        tool.type_value(Coord::SPIN, ang(spun));
        scene.lands(&mut tool);
        let (_, was) = scene.off_and_facing(X, X);
        let picks = if edges {
            let front = |body, y| scene.edge(body, scene.edge_named(body, [0.0, y, 0.0], X));
            vec![front(PART, -0.01), front(PLATE, -0.025)]
        } else {
            vec![
                scene.flat(PART, FRONT, 0.0),
                scene.flat(PLATE, FRONT, 0.025),
            ]
        };
        scene.turns(&mut tool, picks);
        let (_, now) = scene.off_and_facing(X, X);
        assert!(
            (now.abs() - 1.0).abs() < 1e-9 && now * was > 0.0,
            "{what}: {was} to {now}"
        );
        let told = scene.told(&tool);
        // The front runs through the hole, and the edge 10 mm from it, on its
        // far side; the plate's are 25 mm before it.
        let gap = if edges { "35 mm" } else { "25 mm" };
        assert!(
            matches!(&told[..], [(1, said)]
                if said.contains(&format!("stand {gap} apart")) && said.contains("which way")),
            "{what}: {told:?}"
        );
    }
}

/// **What looks or runs along the axis ends no turn, and is told so**: a
/// second hole on a second hole, beside the holes' axes and beside a pivot,
/// and two faces square to a pivot's axis. The document is as it was.
#[test]
fn what_runs_along_the_axis_is_refused_in_words() {
    let second = [0.018, 0.0];
    for rested in [false, true] {
        let mut scene = Scene::of([
            &holed(ledged(), vec![[0.0; 2], [-0.018, 0.0]]),
            &holed(boxed([-0.01, -0.006], [0.03, 0.01]), vec![[0.0; 2], second]),
        ]);
        let mut tool = scene.editor();
        let mut pairs = vec![scene.holes()];
        if rested {
            pairs.push(scene.rest());
        }
        for pair in pairs {
            scene.turns(&mut tool, pair);
        }
        let rims = vec![
            scene.hole(PART, second, 0.0),
            scene.hole(PLATE, [-0.018, 0.0], MATING_HEIGHT[PLATE]),
        ];
        let tops = vec![
            scene.flat(PART, UP, MATING_HEIGHT[PART]),
            scene.flat(PLATE, DOWN, 0.0),
        ];
        for picks in [rims, tops].into_iter().take(1 + usize::from(rested)) {
            let before = scene.bundle();
            scene.give(&mut tool, picks);
            assert!(!scene.offered(&mut tool), "it is held");
            assert_eq!(scene.bundle(), before);
            let why = scene.session.way_out(&tool).why.expect("said");
            assert_eq!(why.why, Why::AlongTheAxis(0), "{why}");
            let said = why.to_string();
            assert!(
                said.contains("mate 1's axis") && said.contains("`spin`"),
                "{said}"
            );
            tool.strike(tool.rows().len() - 1, true);
        }
    }
}

/// **A flag is run along its line by a hole**: a lever laid flush by its foot
/// and its front, then along that by its hole, with nothing left; where the
/// holes stand further from the fronts on one part, the first two pairs are
/// held and the row says how far apart the holes end.
#[test]
fn a_hole_ends_the_slide_of_a_part_laid_flush() {
    for (front, told) in [(-0.025, None), (-0.023, Some("2 mm"))] {
        let mut scene = Scene::of([
            &holed(ledged(), vec![[0.0; 2]]),
            &holed(boxed([-0.01, front], [0.03, 0.01]), vec![[0.0; 2]]),
        ]);
        let mut tool = scene.editor();
        let fronts = vec![
            scene.flat(PART, FRONT, -front),
            scene.flat(PLATE, FRONT, 0.025),
        ];
        for pair in [scene.rest(), fronts, scene.holes()] {
            scene.turns(&mut tool, pair);
        }
        assert_eq!((scene.left(), tool.rows().len()), (0, 3));
        let (off, looks) = scene.off_and_facing(FRONT, FRONT);
        let off_by = -0.025 - front;
        assert!((looks - 1.0).abs() < 1e-9, "the fronts are level");
        assert!((off - off_by.abs()).abs() < 1e-9, "{off}");
        let said = scene.told(&tool);
        match told {
            None => assert!(said.is_empty(), "{said:?}"),
            Some(by) => {
                let [(2, said)] = &said[..] else {
                    panic!("{said:?}")
                };
                assert!(
                    said.contains(&format!("stand {by} apart")) && said.contains("distances"),
                    "{said}"
                );
            }
        }
        scene.undone();
        assert_eq!((scene.left(), scene.told(&scene.editor()).len()), (1, 0));
    }
}

/// **Two flats picked first and then the axes along them are not joined
/// unasked**, since the one mate would no longer hold the flats together: one
/// press holds the axes first, and the flats' row then says how far apart
/// they stand.
#[test]
fn flats_held_first_give_way_to_an_axis_by_one_press() {
    let mut scene = levered();
    let mut tool = scene.editor();
    let flats = vec![
        scene.flat(PART, FRONT, 0.006),
        scene.flat(PLATE, REAR, INNER),
    ];
    scene.turns(&mut tool, flats);
    let before = scene.bundle();
    let walls = vec![scene.wall(PART), scene.wall(PLATE)];
    scene.give(&mut tool, walls);
    assert!(!scene.offered(&mut tool), "it is held");
    assert_eq!(scene.bundle(), before);
    let way = scene.session.way_out(&tool);
    let why = way.why.expect("said");
    assert_eq!(why.why, Why::RunsAlong, "{why}");
    let one = way.one.expect("a press");
    assert_eq!(one.label(), "hold mate 2 first");
    one.put(&mut tool);
    scene.lands(&mut tool);
    let (_, looks) = scene.off_and_facing(FRONT, REAR);
    assert!((looks + 1.0).abs() < 1e-9, "{looks}");
    assert_eq!((scene.left(), tool.rows().len()), (1, 2));
    let told = scene.told(&tool);
    assert!(
        matches!(&told[..], [(1, said)] if said.contains("stand 6 mm apart")),
        "{told:?}"
    );
    scene.undone();
    assert_eq!(scene.bundle(), before);

    // The row that picks fill is the one it was, where it has moved to.
    let mut tool = scene.editor();
    let walls = vec![scene.wall(PART), scene.wall(PLATE)];
    scene.give(&mut tool, walls);
    let keys = |tool: &PlacementEditor| tool.rows().iter().map(|r| r.key()).collect::<Vec<_>>();
    let [first, second] = keys(&tool)[..] else {
        panic!("two rows")
    };
    tool.focus(1);
    tool.hold_first(1);
    assert_eq!((keys(&tool), tool.active()), (vec![second, first], Some(0)));
}

/// What the bundle of `tool`'s draft lets go of, as the panel says it.
fn lets_go(scene: &Scene, tool: &PlacementEditor) -> Vec<(&'static str, Formula)> {
    let (doc, ev) = scene.session.landed_pair().expect("landed");
    let proposal = tool.proposal(doc, ev, scene.session.tol());
    let proposal = proposal.expect("a bundle");
    let gone = proposal.lets_go(doc).into_iter();
    gone.map(|(what, by)| (what, by.clone())).collect()
}

/// **An offset goes with the plane it stood off, and the panel says so**: two
/// faces read for the way they look hold no distance, whether they are the
/// pair before, now held second, or a new pair whose offset was typed first.
#[test]
fn an_offset_that_a_turn_drops_is_said() {
    let by = len(0.005);
    let flats = |scene: &Scene| {
        vec![
            scene.flat(PART, FRONT, 0.006),
            scene.flat(PLATE, REAR, INNER),
        ]
    };
    let mut scene = levered();
    let mut tool = scene.editor();
    let picks = flats(&scene);
    scene.turns(&mut tool, picks);
    tool.set_offset(0, Some(by.clone()));
    scene.lands(&mut tool);
    let stood_off = scene.bundle();
    let walls = vec![scene.wall(PART), scene.wall(PLATE)];
    scene.give(&mut tool, walls);
    assert!(!scene.offered(&mut tool), "it is held");
    let one = scene.session.way_out(&tool).one.expect("a press");
    one.put(&mut tool);
    assert_eq!(lets_go(&scene, &tool), [("offset", by.clone())]);
    scene.lands(&mut tool);
    scene.undone();
    assert_eq!(scene.bundle(), stood_off, "undo gives it back");

    let mut scene = levered();
    let mut tool = scene.editor();
    for pair in [scene.holes(), scene.rest()] {
        scene.turns(&mut tool, pair);
    }
    tool.add_mate(VarKind::Plane);
    tool.set_offset(2, Some(by.clone()));
    let picks = flats(&scene);
    scene.give(&mut tool, picks);
    assert_eq!(lets_go(&scene, &tool), [("offset", by)]);
}

/// An outline with a straight front along `x`, and a side from the front's
/// far end that looks `by` degrees off `x`, 40 mm long.
fn sided(by: f64) -> Vec<[f64; 2]> {
    let (s, c) = by.to_radians().sin_cos();
    vec![
        [-0.02, -0.01],
        [0.03, -0.01],
        [0.03 - 0.04 * s, -0.01 + 0.04 * c],
        [-0.02, 0.03],
    ]
}

/// Two parts drawn as [`sided`] by `[plate, part]`, the part's front edge on
/// the plate's, and the picks of their two sides.
fn by_their_sides(sides: [f64; 2]) -> (Scene, PlacementEditor, Vec<MatePick>) {
    let [plate, part] = sides.map(|by| holed(sided(by), vec![[0.0; 2]]));
    let mut scene = Scene::of([&plate, &part]);
    let mut tool = scene.editor();
    let front = |body| scene.edge(body, scene.edge_named(body, [0.0, -0.01, 0.0], X));
    let fronts = vec![front(PART), front(PLATE)];
    scene.turns(&mut tool, fronts);
    let side = |body: usize| {
        let (s, c) = sides[body].to_radians().sin_cos();
        let [(name, _)] = &scene.flats(body, [c, s, 0.0])[..] else {
            panic!("one side of {body}")
        };
        viewer::session::FaceSelection {
            name: name.clone(),
            node: scene.copies[body],
            body: 0,
        }
        .into()
    };
    let picks = vec![side(PART), side(PLATE)];
    (scene, tool, picks)
}

/// The part's side set by [`by_their_sides`] beside the plate's lands as `kind`
/// and its row says `words`, each way round of `sides`.
fn lands_either_way(sides: [f64; 2], kind: VarKind, words: &str) {
    let [a, b] = sides;
    for sides in [[a, b], [b, a]] {
        let (mut scene, mut tool, picks) = by_their_sides(sides);
        scene.give(&mut tool, picks);
        scene.lands(&mut tool);
        assert_eq!(tool.rows()[1].kind(), kind, "{sides:?}");
        if kind == VarKind::Direction {
            // From the middle of the part's side to the plate's.
            let [plate, part] = sides.map(|by| by.to_radians().sin_cos());
            let middle = [0.03 - 0.02 * part.0, -0.01 + 0.02 * part.1, 0.0];
            let off = Point3::from_array(scene.at(middle)) - scene.on_plate([0.03, -0.01, 0.0]);
            let gap = off.dot(Vec3::new(plate.1, plate.0, 0.0)).abs();
            assert!(
                (scene.gap_left(&tool) - gap).abs() < 1e-9,
                "{sides:?}: {gap}"
            );
        }
        let told = scene.told(&tool);
        assert!(
            matches!(&told[..], [(1, said)] if said.contains(words)),
            "{sides:?}: {told:?}"
        );
        if a == b {
            return;
        }
    }
}

/// **A face square to the axis is set on it, and its row says how far the
/// other part's leans**, whichever of the two is the copy's.
#[test]
fn a_face_square_to_the_axis_is_set_on_one_that_leans() {
    lands_either_way([0.0, 3.0], VarKind::Plane, "stand 3° apart");
}

/// **Two faces that look across the axis say which way the copy faces**, by
/// both parts' angles together, so that which of them is the copy changes
/// nothing; and their row says the angle and the distance that are left.
#[test]
fn two_faces_across_the_axis_are_read_so_from_either_part() {
    lands_either_way([44.0, 48.0], VarKind::Direction, "stand 4° and");
}

/// [`two_faces_across_the_axis_are_read_so_from_either_part`], at a chamfer's
/// 45° on both.
#[test]
fn two_chamfers_are_read_for_the_way_they_look() {
    lands_either_way([45.0, 45.0], VarKind::Direction, "mm apart");
}

/// **Two faces that look along the axis and lean on both parts are refused**,
/// however little their leans differ: a pivot would let the one turn against
/// the other.
#[test]
fn two_faces_that_lean_along_the_axis_are_refused() {
    for sides in [[10.0, 13.0], [10.0, 10.00001]] {
        let (mut scene, mut tool, picks) = by_their_sides(sides);
        let before = scene.bundle();
        scene.give(&mut tool, picks);
        assert!(!scene.offered(&mut tool), "{sides:?}: it is held");
        assert_eq!(scene.bundle(), before);
        let why = scene.session.way_out(&tool).why.expect("said");
        let Why::OffSquare([own, met]) = why.why else {
            panic!("{sides:?}: {why}")
        };
        let [plate, part] = sides.map(f64::to_radians);
        assert!((own - part).abs() < 1e-9 && (met - plate).abs() < 1e-9);
    }
}

/// **A pair that comes to lean on both parts says the angle where the copy
/// stands**: the plate's side, square to the axis, is drawn anew leaning as
/// the part's does, and the two then stand as far apart as the copy is turned.
#[test]
fn a_pair_that_comes_to_lean_says_the_angle_as_it_stands() {
    let (mut scene, mut tool, picks) = by_their_sides([0.0, 10.0]);
    scene.turns(&mut tool, picks);
    tool.type_value(Coord::SPIN, ang(core::f64::consts::PI));
    scene.lands(&mut tool);
    scene.redraw(PLATE, &sided(13.0));
    let told = scene.told(&scene.editor());
    let looks = |at: Affine3<f64>, by: f64| {
        let (s, c) = by.to_radians().sin_cos();
        at.linear * Vec3::new(c, s, 0.0)
    };
    let apart = looks(scene.stands(), 10.0).dot(looks(scene.plate(), 13.0));
    let apart = apart.acos().to_degrees();
    assert!((apart - 23.0).abs() < 1e-6 || (apart - 3.0).abs() < 1e-6);
    assert!(
        matches!(&told[..], [(1, said)] if said.contains(&format!("stand {apart:.0}° apart"))),
        "{apart}: {told:?}"
    );
    // Leaning alike, they are no distance apart that the seat leaves, and say
    // the angle still.
    scene.redraw(PLATE, &sided(10.0));
    let told = scene.told(&scene.editor());
    assert!(
        matches!(&told[..], [(1, said)] if said.contains("° apart")),
        "{told:?}"
    );
}

/// **A round wall drawn in quarters stands as far from another as their axes
/// do**, and says nothing where they are one: a quarter's middle is off its
/// axis.
#[test]
fn a_quarter_wall_says_how_far_apart_the_axes_are() {
    let quartered = |[x, y]: [f64; 2]| {
        let corners = boxed([-0.02, -0.01], [0.03, 0.03]);
        let at = corners.iter().map(|&[a, b]| (x + a, y + b));
        let outline = LoopProgram::polygon(at.collect::<Vec<_>>()).expect("finite corners");
        let hole = LoopProgram::CircleSplit {
            centre: [len(x), len(y)],
            radius: len(HOLE),
            n: 4,
            phase: ang(0.0),
        };
        Node::Profile(ProfileProgram {
            loops: vec![outline.into(), hole.into()],
            ids: Vec::new(),
            on: None,
        })
    };
    let whole = holed(boxed([-0.02, -0.01], [0.03, 0.03]), vec![[0.0; 2]]);
    let mut scene = Scene::of([&whole, &quartered]);
    let mut tool = scene.editor();
    let front = |body| scene.edge(body, scene.edge_named(body, [0.0, -0.01, 0.0], X));
    let fronts = vec![front(PART), front(PLATE)];
    scene.turns(&mut tool, fronts);
    let apart = |scene: &Scene| scene.at([0.0; 3])[0] - scene.on_plate([0.0; 3]).x;
    let slid = |scene: &mut Scene, tool: &mut PlacementEditor, by: f64| {
        let mut values =
            (scene.bundle().into_iter()).filter_map(|c| Some(c.value()?.coord.clone()));
        let slide = values.find(Coord::is_slide).expect("a slide is left");
        tool.type_value(slide, len(by));
        scene.lands(tool);
    };
    let walls = vec![scene.wall(PART), scene.wall(PLATE)];
    scene.turns(&mut tool, walls);
    assert_eq!(tool.rows()[1].kind(), VarKind::Direction);
    slid(&mut scene, &mut tool, 0.01);
    let off = apart(&scene);
    assert!(off.abs() > 1e-3, "the premise");
    let gap = scene.gap_left(&tool);
    assert!((gap - off.abs()).abs() < 1e-9, "{gap} beside {off}");
    slid(&mut scene, &mut tool, 0.01 - off);
    assert!(apart(&scene).abs() < 1e-9, "the premise");
    assert!(scene.told(&tool).is_empty(), "{:?}", scene.told(&tool));
}

/// **Two leaning faces that a pivot cannot hold are held by what the refusal
/// says to do**: as a direction mate they turn the copy, and picked once more,
/// as planes, they meet, with nothing left.
#[test]
fn two_leaning_faces_are_turned_and_then_brought_together() {
    let (mut scene, mut tool, picks) = by_their_sides([10.0, 10.0]);
    scene.give(&mut tool, picks.clone());
    assert!(!scene.offered(&mut tool), "it is held");
    let why = scene.session.way_out(&tool).why.expect("said").to_string();
    assert!(why.contains("direction mate"), "{why}");
    let landed = scene.session.landed_pair();
    tool.choose_kind(1, VarKind::Direction, landed);
    scene.lands(&mut tool);
    assert_eq!(scene.left(), 1, "the slide");
    // A new row is of the kind that was chosen last.
    tool.add_mate(VarKind::Plane);
    scene.give(&mut tool, picks);
    scene.lands(&mut tool);
    assert_eq!((scene.left(), tool.rows().len()), (0, 3));
    let (sin, cos) = 10.0_f64.to_radians().sin_cos();
    let own = scene.at([0.03, -0.01, 0.0]);
    let off = Point3::from_array(own) - scene.on_plate([0.03, -0.01, 0.0]);
    assert!(off.dot(Vec3::new(cos, sin, 0.0)).abs() < 1e-9, "{off:?}");
}

/// **A leaning face is before or behind the axis as its middle is**, and not
/// as the axis's own nearest point to the part's origin is: this part's side
/// crosses the line of its front beyond the front's end, and all of the side
/// is past there.
#[test]
fn a_leaning_face_opens_by_where_its_middle_stands() {
    // Each side starts on the front's line; the plate's leans back over the
    // front, and the part's away from it.
    let (mut scene, mut tool, picks) = by_their_sides([60.0, -60.0]);
    scene.give(&mut tool, picks);
    scene.lands(&mut tool);
    assert_eq!(tool.rows()[1].kind(), VarKind::Direction);
    assert!(tool.rows()[1].flip(), "against each other");
}
