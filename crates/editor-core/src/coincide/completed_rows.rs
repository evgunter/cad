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
            centre: crate::test_support::len2([0.0, 0.0]),
            radius: len(0.5),
        };
        let profile = Node::Profile(crate::ProfileProgram {
            loops: vec![circle],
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
            name(RoleSeg::Cap(CapEnd::End)),
            name(RoleSeg::Cap(CapEnd::Start)),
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
