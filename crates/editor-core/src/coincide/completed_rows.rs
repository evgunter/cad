//! What the mates of an edited cut state, completed by
//! the whole document's ([`Completed`]), against the mates of the whole
//! document with the same edit made, over random documents. Statements are
//! read off the recipe, so nothing here is evaluated.

use super::*;
use crate::coincide::cut::{Cut, Seeds};
use crate::coincide::stated::{Key, Mates};
use crate::coincide::whole::Whole;
use crate::names::{EntityKind, StableName};
use crate::test_support::len;
use crate::{CapEnd, Coord, Node, Operand, RoleSeg, TargetAxis};
use geom_core::Tol;

/// Numbers from a seed (`xorshift64*`).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let drawn = self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 33;
        usize::try_from(drawn).unwrap() % n
    }

    fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())]
    }
}

fn inserted(doc: &ProfileDoc, node: crate::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let edit = DocEdit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    };
    let applied = crate::apply(doc, &edit, Tol::witness()).expect("inserts");
    (applied.doc, applied.record.minted.expect("mints a node"))
}

/// A body: the operation whose output it is, and the disc it is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Body {
    at: RecipeNodeId,
    disc: usize,
}

/// A disc: its extrude, and its top, its foot and its wall.
struct Disc {
    raised: RecipeNodeId,
    faces: [StableName; 3],
}

struct Scene {
    doc: ProfileDoc,
    discs: Vec<Disc>,
    /// The discs where they are built, then every copy.
    bodies: Vec<Body>,
}

const KINDS: [VarKind; 3] = [VarKind::Plane, VarKind::Plane, VarKind::Axis];

/// A random mate of the copy `mated` onto one of `onto`.
fn mate(rng: &mut Rng, scene: &Scene, doc: &ProfileDoc, mated: Body, onto: &[Body]) -> MateEdit {
    let out = |body: Body| doc.output(body.at, 0).unwrap();
    let (to, axial) = (rng.of(onto), rng.below(3) == 0);
    let mut face = |of: Body, at: Body| {
        let k = if axial { 2 } else { rng.below(2) };
        MatePose::Face {
            body: out(at),
            face: Box::new(scene.discs[of.disc].faces[k].clone()),
        }
    };
    // A copy is mated by its source's face, as the door writes it.
    let Some(Node::Place { source, .. }) = doc.node(mated.at) else {
        panic!("a copy")
    };
    let source = doc.through_sources(source.read).read;
    let source = doc.operation_of(source).unwrap();
    let on = face(
        mated,
        Body {
            at: source,
            ..mated
        },
    );
    let to = face(to, to);
    MateEdit {
        placement: mated.at,
        copy: out(mated),
        kind: if axial { VarKind::Axis } else { VarKind::Plane },
        on,
        to,
        sense: rng.of(&[MateSense::Same, MateSense::Opposed]),
        reader: None,
        drops: Vec::new(),
    }
}

/// Two discs, and `copies` copies in the first one's space: the most of
/// them identity copies, of a disc or of another copy, some moved by a
/// value and some mated.
fn scene(rng: &mut Rng, copies: usize) -> Scene {
    let tol = Tol::witness();
    let mut doc = ProfileDoc::empty_derived("completed", tol);
    let mut discs = Vec::new();
    let mut bodies = Vec::new();
    for disc in 0..2 {
        let circle = crate::LoopProgram::Circle {
            centre: crate::test_support::len2([0.0, 0.0]).into(),
            radius: len(0.5),
        };
        let profile = Node::Profile(crate::ProfileProgram {
            loops: vec![circle.into()],
            ids: Vec::new(),
            on: None,
        });
        let (next, profile) = inserted(&doc, profile);
        let Some(Node::Profile(program)) = next.node(profile) else {
            panic!("a profile")
        };
        let piece = crate::ProfileEdgeRef::Piece {
            step: program.ids[0][0],
            role: crate::PieceRole::Piece(0),
            member: Vec::new(),
        };
        let raised = Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: crate::straight(),
        };
        let (next, raised) = inserted(&next, raised);
        let name = |seg| StableName {
            kind: EntityKind::Face,
            node: raised,
            path: vec![seg],
        };
        let faces = [
            name(crate::test_support::synthetic_cap(CapEnd::End)),
            name(crate::test_support::synthetic_cap(CapEnd::Start)),
            name(RoleSeg::Lateral(piece.into())),
        ];
        doc = next;
        discs.push(Disc { raised, faces });
        bodies.push(Body { at: raised, disc });
    }
    let space = Operand::Var(doc.node_space(discs[0].raised).unwrap());
    let mut scene = Scene { doc, discs, bodies };
    for _ in 0..copies {
        let of = rng.of(&scene.bodies);
        let source = crate::BodyRead::plain(crate::test_support::body_of(&scene.doc, of.at));
        let how = rng.below(8);
        let bundle = match how {
            0 => {
                let up = vec![(Coord::slide(TargetAxis::Z), len(3.0))];
                crate::Placed::of(&scene.doc, Vec::new(), up).bundle()
            }
            _ => crate::stand().bundle(),
        };
        let (doc, at) = inserted(&scene.doc, Node::place(source, space.clone(), bundle));
        scene.doc = doc;
        let copy = Body { at, disc: of.disc };
        // The more mates the more there is to say.
        for _ in 0..if how >= 5 { 2 } else { 0 } {
            let onto = scene.bodies.clone();
            let edit = mate(rng, &scene, &scene.doc, copy, &onto);
            if let Some(doc) = tried(&scene.doc, &edit, tol) {
                scene.doc = doc;
            }
        }
        scene.bodies.push(copy);
    }
    scene
}

/// What the comparisons met: how many edits were made, and how many pairs
/// of poses are one only by a mate that the cut lacks, before any edit and
/// after one.
#[derive(Debug, Default)]
struct Met {
    edits: usize,
    refused: usize,
    standing: usize,
    edited: usize,
    taken_back: usize,
}

fn compared(seed: u64, met: &mut Met) {
    let tol = Tol::witness();
    let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let copies = 5 + rng.below(8);
    let scene = scene(&mut rng, copies);
    let doc = &scene.doc;
    let seeds = Seeds {
        nodes: (0..2 + rng.below(3))
            .map(|_| rng.of(&scene.bodies[2..]).at)
            .collect(),
        ..Seeds::default()
    };
    let cut = to_edit(Cut::of(doc, &seeds).doc(), &[]);
    let held: Vec<Body> = (scene.bodies.iter())
        .filter(|body| cut.node(body.at).is_some())
        .copied()
        .collect();
    let placed: Vec<Body> = held
        .iter()
        .filter(|b| b.at != scene.discs[b.disc].raised)
        .copied()
        .collect();
    let rows = Vec::new();
    let whole = Whole::of(doc, &rows, tol);
    for turn in 0..6 {
        let edit = (turn > 0).then(|| {
            let mated = rng.of(&placed);
            mate(&mut rng, &scene, doc, mated, &held)
        });
        let edited = |doc: &ProfileDoc| match &edit {
            Some(edit) => tried(doc, edit, tol),
            None => Some(doc.clone()),
        };
        let (here, there) = match (edited(&cut), edited(doc)) {
            (Some(here), Some(there)) => (here, there),
            (None, None) => {
                met.refused += 1;
                continue;
            }
            (here, there) => panic!(
                "seed {seed}, turn {turn}: the door takes the edit on the cut: {}, whole: {}",
                here.is_some(),
                there.is_some()
            ),
        };
        met.edits += 1;
        // Every pose of every body the cut holds, by either's walk alike.
        let mut keys: Vec<Key> = Vec::new();
        for body in &held {
            for (name, kind) in scene.discs[body.disc].faces.iter().zip(KINDS) {
                let at = |doc: &ProfileDoc| {
                    let read = doc.output(body.at, 0).unwrap();
                    crate::coincide::construction(doc, read, name, tol).expect("walked")
                };
                let at = (at(&here), at(&there));
                assert_eq!(at.0, at.1, "seed {seed}: one construction");
                let key = match kind {
                    VarKind::Axis => Key::axis(&here, &at.0),
                    _ => Key::plane(&at.0),
                };
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
        let alone = Stated::of(&here, tol);
        let said = Stated::of(&there, tol);
        let before = Stated::of(doc, tol);
        let (_, asked) = whole.recorded(|whole| {
            let completed = Completed {
                doc: &here,
                stated: &alone,
                whole,
            };
            for a in &keys {
                for b in &keys {
                    let (cut, all) = (completed.sense(a, b), said.sense(a, b));
                    assert_eq!(cut, all, "seed {seed}, turn {turn}: {a:?} and {b:?}");
                    let by_another = all.is_some() && alone.sense(a, b).is_none();
                    match edit {
                        None => met.standing += usize::from(by_another),
                        Some(_) => met.edited += usize::from(by_another),
                    }
                    met.taken_back += usize::from(before.sense(a, b).is_some() && all.is_none());
                }
                // Of a class, what is read in the cut's own copies.
                let class = |mates: &dyn Mates| {
                    let class = mates.class(a).into_iter();
                    let mut class: Vec<String> = class
                        .filter(|(at, _)| (keys.iter()).any(|key| Key::plane(at) == *key))
                        .map(|at| format!("{at:?}"))
                        .collect();
                    class.sort();
                    class
                };
                assert_eq!(
                    class(&completed),
                    class(&said),
                    "seed {seed}, turn {turn}: {a:?}"
                );
            }
            // The whole document takes nothing, though its own mates be
            // left out: a check on it rests on them alone.
            let uncut = Completed {
                doc: &there,
                stated: &Stated::default(),
                whole,
            };
            for a in &keys {
                assert_eq!(uncut.class(a).len(), 1, "seed {seed}: uncut");
            }
        });
        assert!(
            !asked.is_empty(),
            "seed {seed}: what it was told is written down"
        );
    }
}

/// The document made. It is one that shows each fault this was tried
/// against: nothing completed, a moved copy's statements kept, a class
/// not followed as it grows, and a statement taken that the document
/// makes itself. More seeds look further.
const SEEDS: [u64; 1] = [8];

/// **An edited cut's mates, completed, state of any two of its poses what
/// the whole document's state with the same edit made.**
#[test]
fn a_completed_cut_states_what_the_edited_document_does() {
    let mut met = Met::default();
    for seed in SEEDS {
        compared(seed, &mut met);
    }
    assert!(
        met.standing > 0 && met.edited > 0 && met.taken_back > 0,
        "{met:?}"
    );
}

/// **Two mates that each write one pivot for themselves state it one from
/// either side of a cut.** Two pins are mated to one rim, and a cut holds one
/// pin and not the other. Completed, it says of its pin's pivot what the
/// whole document does, the other pin's among it, whichever of the two mates
/// the document holds first.
///
/// Red where the two writings are stated one by one of the mates alone: the
/// cut that holds that mate's pin makes its statements itself, and it never
/// meets the other.
#[test]
fn a_pivot_written_twice_is_one_from_either_side_of_a_cut() {
    use crate::coincide::stated::held_on;
    let tol = Tol::witness();
    let mut rng = Rng(1);
    let Scene { doc, discs, .. } = scene(&mut rng, 0);
    let (pin, foot) = (discs[0].raised, &discs[0].faces[1]);
    let space = || Operand::Var(doc.node_space(pin).unwrap());
    let source = |doc: &ProfileDoc| crate::BodyRead::plain(crate::test_support::body_of(doc, pin));
    let up = vec![(Coord::slide(TargetAxis::Z), len(3.0))];
    let up = crate::Placed::unmated(up).bundle();
    let (mut doc, stood) = inserted(&doc, Node::place(source(&doc), space(), up));
    // The rim of the foot: one edge, of the disc's one piece.
    let RoleSeg::Lateral(piece) = &discs[0].faces[2].path[0] else {
        panic!("a wall")
    };
    let rim = StableName {
        kind: EntityKind::Edge,
        node: foot.node,
        path: vec![RoleSeg::RimEdge(CapEnd::Start, piece.clone())],
    };
    let pivot = |doc: &ProfileDoc, body| {
        let body = crate::BodyRead::plain(crate::test_support::body_of(doc, body));
        let of = Operand::select(body, vec![rim.clone()]);
        Operand::Pose(Box::new(crate::pose::PoseDef::Pivot { of }))
    };
    let pins = [0.25, 0.5].map(|spin| {
        let mate = crate::mate::Mate {
            on: pivot(&doc, pin).into(),
            to: pivot(&doc, stood).into(),
            sensed: Some(crate::mate::Sensed::new(MateSense::Same)),
        };
        let bundle = crate::Placed {
            mates: vec![mate],
            values: vec![(Coord::SPIN, crate::test_support::ang(spin))],
        };
        let space = Operand::Var(doc.node_space(pin).unwrap());
        let copy = Node::place(source(&doc), space, bundle.bundle());
        let (next, copy) = inserted(&doc, copy);
        doc = next;
        copy
    });
    let rows = Vec::new();
    let whole = Whole::of(&doc, &rows, tol);
    let said = Stated::of(&doc, tol);
    for (held, other) in [(pins[0], pins[1]), (pins[1], pins[0])] {
        let seeds = Seeds {
            nodes: [held].into(),
            ..Seeds::default()
        };
        let cut = to_edit(Cut::of(&doc, &seeds).doc(), &[]);
        assert!(cut.node(other).is_none(), "the premise: one pin is cut off");
        let alone = Stated::of(&cut, tol);
        let mut poses = held_on(&cut, held, tol);
        let Some((kind @ VarKind::Pivot, at)) = poses.pop() else {
            panic!("a pivot")
        };
        let key = Key::of(kind, at);
        whole.recorded(|whole| {
            let completed = Completed {
                doc: &cut,
                stated: &alone,
                whole,
            };
            let class = |mates: &dyn Mates| {
                let mut class: Vec<_> = (mates.class(&key).into_iter())
                    .map(|at| format!("{at:?}"))
                    .collect();
                class.sort();
                class
            };
            // The two pins' own, and the rim's written by each.
            assert_eq!(class(&said).len(), 4, "the premise");
            assert_eq!(class(&completed), class(&said));
        });
    }
}
