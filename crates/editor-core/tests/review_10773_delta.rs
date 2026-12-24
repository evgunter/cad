//! Review rows for the difference of #10773: a mate outside a row's cut
//! that states two poses inside it one, and what the store costs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, fname, insert, len};
use editor_core::coincide::{self, KeptProofs, NamedCoincidence, Proof, Recourse};
use editor_core::pose::PoseDef;
use editor_core::{
    BodyRead, CancelToken, CapEnd, Coord, Dimension, DocEdit, EvalOptions, Formula, FreeVar,
    LoopProgram, Node, Operand, PieceRole, Placed, ProfileDoc, ProfileEdgeRef, ProfileProgram,
    RecipeNodeId, RoleSeg, Stop, TargetAxis, VarDecl, VarName,
};
use geom_core::Tol;

type Rows = Vec<(RecipeNodeId, Vec<NamedCoincidence>)>;

fn rows(doc: &ProfileDoc) -> Rows {
    let opts = EvalOptions::default();
    let ev: editor_core::Evaluation<f64> =
        editor_core::evaluate(doc, None, &CancelToken::new(), &opts, Tol::witness()).expect("ran");
    assert_eq!(
        crate::corpus::failures(&ev),
        Vec::<String>::new(),
        "the document evaluates"
    );
    (ev.order.iter())
        .filter_map(|&node| Some((node, ev.stand(node).ok()?.coincidences().to_vec())))
        .filter(|(_, rows)| !rows.is_empty())
        .collect()
}

fn lent(rows: &Rows) -> Vec<(RecipeNodeId, &[NamedCoincidence])> {
    rows.iter().map(|(n, r)| (*n, &r[..])).collect()
}

fn proved(doc: &ProfileDoc, rows: &Rows, kept: &KeptProofs) -> Vec<Vec<Proof>> {
    let stop = Stop::default();
    coincide::prove_keeping(doc, &lent(rows), None, Tol::witness(), &stop, kept).expect("ran")
}

/// A length variable `name` at `value`.
fn declared(doc: ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let def = VarDecl::Free(FreeVar::continuous(Dimension::Length, value));
    let name = VarName::from_static(name);
    fixture::step(doc, DocEdit::DeclareVar { name, def }).0
}

fn named(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

/// A round of `radii`, one circle for each, raised by `height`: the
/// extrude, and the wall of the last circle.
struct Round {
    raised: RecipeNodeId,
    wall: editor_core::StableName,
    /// Whether that circle is a hole.
    hole: bool,
}

fn round(doc: ProfileDoc, radii: Vec<Formula>, height: f64) -> (ProfileDoc, Round) {
    let hole = radii.len() > 1;
    let loops = (radii.into_iter())
        .map(|radius| LoopProgram::Circle {
            centre: fixture::len2([0.0, 0.0]),
            radius,
        })
        .collect();
    let profile = ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = insert(doc, Node::Profile(profile));
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    let step = program.ids.last().expect("a loop")[0];
    let (doc, raised) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
        },
    );
    let piece = ProfileEdgeRef::Piece {
        step,
        role: PieceRole::Piece(0),
        member: Vec::new(),
    };
    let wall = fname(raised, RoleSeg::Lateral(piece.into()));
    (doc, Round { raised, wall, hole })
}

/// The axis of `of`'s wall, read in `body`.
fn axis(body: RecipeNodeId, of: &Round) -> Operand {
    Operand::Pose(Box::new(PoseDef::Axis {
        of: Operand::select(body, vec![of.wall.clone()]),
    }))
}

/// A copy of `of` in `beside`'s space, on the axis `onto`, slid by `z`.
fn on_axis(
    doc: ProfileDoc,
    of: &Round,
    beside: RecipeNodeId,
    onto: Operand,
    z: Formula,
) -> (ProfileDoc, RecipeNodeId) {
    let placed = Placed {
        // A hole's axis is against its extrude's.
        mates: vec![match of.hole {
            true => fixture::opposed(axis(of.raised, of), onto),
            false => fixture::same(axis(of.raised, of), onto),
        }],
        values: vec![
            (Coord::slide(TargetAxis::Z), z),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ],
    };
    let source = fixture::body_read(&doc, of.raised.into());
    let target = Operand::Var(fixture::space(&doc, beside));
    let place = Node::place(BodyRead::plain(source), target, placed.bundle());
    insert(doc, place)
}

/// Whether, and onto what, a third round is mated outside every row's cut.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Elsewhere {
    Nothing,
    /// The base where it was built.
    TheBase,
    /// The shaft's own copy, a family of them.
    TheShaftsCopy,
}

/// **A shaft and the sleeve around it, each on the axis of an identity
/// copy of one base of its own**, their radii two variables: the row
/// between their walls is offered one variable for the two where their
/// axes are one.
fn shaft_and_sleeve(elsewhere: Elsewhere) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("r-delta-identity", Tol::witness());
    let doc = declared(declared(doc, "shaft", 0.5), "bore", 0.5);
    let (doc, base) = round(doc, vec![len(2.0)], 1.0);
    let (doc, one) = insert(doc, fixture::stood(base.raised));
    let (doc, two) = insert(doc, fixture::stood(base.raised));
    let (doc, shaft) = round(doc, vec![named("shaft")], 3.0);
    let (doc, sleeve) = round(doc, vec![len(1.0), named("bore")], 1.0);
    let (doc, on_one) = on_axis(doc, &shaft, one, axis(one, &base), len(4.0));
    let (doc, on_two) = on_axis(doc, &sleeve, two, axis(two, &base), len(5.0));
    let doc = match elsewhere {
        Elsewhere::Nothing => doc,
        Elsewhere::TheBase => {
            let (doc, ring) = round(doc, vec![len(3.0)], 1.0);
            on_axis(doc, &ring, base.raised, axis(base.raised, &base), len(20.0)).0
        }
        Elsewhere::TheShaftsCopy => {
            let (doc, ring) = round(doc, vec![len(0.25)], 1.0);
            let (doc, i) = fixture::index(doc, "i", 2);
            let up = Formula::mul(fixture::scalar_of(i), len(3.0)).expect("a length");
            let up = Formula::add(up, len(20.0)).expect("a length");
            let (doc, rings) = on_axis(doc, &ring, on_one, axis(on_one, &shaft), up);
            fixture::yielded(doc, rings)
        }
    };
    let read = |node| BodyRead::plain(Operand::output(node, 0));
    let members = editor_core::Bodies::spelled(vec![read(on_one), read(on_two)]);
    insert(doc, Node::Union { members }).0
}

fn held_to_the_whole(elsewhere: Elsewhere) -> Vec<Proof> {
    let doc = shaft_and_sleeve(elsewhere);
    let rows = rows(&doc);
    let whole = proved(&doc, &rows, &KeptProofs::uncut());
    let cut = proved(&doc, &rows, &KeptProofs::default());
    for (cut, whole) in cut.iter().flatten().zip(whole.iter().flatten()) {
        println!("{elsewhere:?}\n  cut   {cut:?}\n  whole {whole:?}");
    }
    assert!(cut == whole, "{elsewhere:?}: a cut says otherwise");
    whole.into_iter().flatten().collect()
}

#[test]
fn nothing_elsewhere() {
    assert!(!held_to_the_whole(Elsewhere::Nothing).is_empty());
}

/// **A mate onto a body states its axis in every identity copy of it**, so
/// one elsewhere states two copies in a row's cut one.
#[test]
fn a_mate_onto_the_base_of_two_identity_copies() {
    let proofs = held_to_the_whole(Elsewhere::TheBase);
    println!(
        "{} offered one variable",
        proofs
            .iter()
            .filter(|p| matches!(
                p,
                Proof::Unproven {
                    recourse: Recourse::OneVariable { .. },
                    ..
                }
            ))
            .count()
    );
}

#[test]
fn a_family_mated_onto_a_rows_own_copy() {
    assert!(!held_to_the_whole(Elsewhere::TheShaftsCopy).is_empty());
}

/// Two boxes in one union, `n` more boxes beside them that no row reads,
/// and `more` copies of a post resting in a union of their own.
fn wide(n: usize, posts: i64) -> ProfileDoc {
    use crate::blocks::block;
    let mut doc = declared(
        ProfileDoc::empty_derived("r-delta-wide", Tol::witness()),
        "off",
        1.0,
    );
    if posts > 0 {
        // The slab's depth and the posts' height are one variable, so the
        // rests are proven and no edit is tried.
        let (d, slab) = block(
            declared(doc, "h", 1.0),
            (-1.0, 4.0 * posts as f64),
            (-1.0, 2.0),
            1.0,
        );
        let deep = DocEdit::SetParam {
            node: slab,
            slot: editor_core::SlotId::Distance,
            value: named("h").into(),
            fresh: Vec::new(),
        };
        let d = fixture::step(d, deep).0;
        let (d, post) = block(d, (0.0, 1.0), (0.0, 1.0), 0.5);
        let (d, i) = fixture::index(d, "i", posts);
        let along = Formula::mul(fixture::scalar_of(i), len(3.0)).expect("a length");
        let values = vec![
            (Coord::slide(TargetAxis::X), along),
            (Coord::slide(TargetAxis::Z), named("h")),
        ];
        let placed = Placed::of(&d, Vec::new(), values);
        let source = fixture::body_read(&d, post.into());
        let target = Operand::Var(fixture::space(&d, slab));
        let place = Node::place(BodyRead::plain(source), target, placed.bundle());
        let (d, copies) = insert(d, place);
        let d = fixture::yielded(d, copies);
        let read = |node| BodyRead::plain(Operand::Node(node));
        let members = editor_core::Bodies::Spelled(vec![
            editor_core::Spell::One(read(slab)),
            editor_core::Spell::All(read(copies)),
        ]);
        doc = insert(d, Node::Union { members }).0;
    } else {
        let (d, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
        let (d, b) = block(d, (0.0, 1.0), (0.0, 1.0), 1.0);
        let top = fname(a, RoleSeg::Cap(CapEnd::End));
        let foot = fname(b, RoleSeg::Cap(CapEnd::Start));
        let placed = Placed {
            mates: vec![fixture::rest(
                Operand::select(b, vec![foot]),
                Operand::select(a, vec![top]),
            )],
            values: vec![
                (Coord::slide(TargetAxis::X), len(0.25)),
                (Coord::slide(TargetAxis::Y), len(0.25)),
                (Coord::SPIN, Formula::zero(Dimension::Angle)),
            ],
        };
        let source = fixture::body_read(&d, b.into());
        let target = Operand::Var(fixture::space(&d, a));
        let place = Node::place(BodyRead::plain(source), target, placed.bundle());
        let (d, on) = insert(d, place);
        let read = |node| BodyRead::plain(Operand::Node(node));
        let members = editor_core::Bodies::spelled(vec![read(a), read(on)]);
        doc = insert(d, Node::Union { members }).0;
    }
    while doc.len() < n {
        doc = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0).0;
    }
    doc
}

/// **What an edit that nothing reads costs the kept door**, beside what
/// the door reads nothing kept: run it in a release build.
#[test]
#[ignore = "a measurement, for a release build"]
fn review_what_an_edit_beside_costs() {
    for (nodes, posts) in [(20, 0), (200, 0), (800, 0), (200, 50), (800, 50)] {
        let doc = wide(nodes, posts);
        let rows = rows(&doc);
        let kept = KeptProofs::default();
        let stop = Stop::default();
        let t = std::time::Instant::now();
        proved(&doc, &rows, &kept);
        let first = t.elapsed();
        let edits: Vec<ProfileDoc> = (1..=8)
            .map(|k| {
                let var = VarName::from_static("off").into();
                let value = editor_core::FreeValue::Continuous(1.0 + f64::from(k));
                fixture::step(doc.clone(), DocEdit::SetVarValue { var, value }).0
            })
            .collect();
        let time = |rows: &Rows| {
            let mut took: Vec<_> = (edits.iter())
                .map(|doc| {
                    let lent = lent(rows);
                    let t = std::time::Instant::now();
                    let said =
                        coincide::proved_already(doc, &lent, None, Tol::witness(), &stop, &kept);
                    let took = t.elapsed();
                    assert!(said.iter().flatten().all(Option::is_some), "all kept");
                    took
                })
                .collect();
            took.sort();
            took[took.len() / 2]
        };
        let all = time(&rows);
        let none = time(&Vec::new());
        println!(
            "{} nodes, {} rows: first {first:?}, after an edit beside {all:?}, of which no row \
             {none:?}; holds {}",
            doc.len(),
            rows.iter().map(|(_, r)| r.len()).sum::<usize>(),
            kept.held(),
        );
    }
}

/// **A shaft standing by a value on one identity copy of a base and on the
/// axis of another**: the row between its foot and the base's top is
/// offered a rest. `elsewhere` a third round rests on that same top, read
/// in the base, or on the top of the shaft's own copy.
fn standing(elsewhere: Elsewhere) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("r-delta-standing", Tol::witness());
    let (doc, base) = round(doc, vec![len(2.0)], 1.0);
    let (doc, one) = insert(doc, fixture::stood(base.raised));
    let (doc, two) = insert(doc, fixture::stood(base.raised));
    let (doc, shaft) = round(doc, vec![len(0.5)], 3.0);
    let (doc, on) = on_axis(doc, &shaft, one, axis(two, &base), len(1.0));
    let cap = |body: RecipeNodeId, of: &Round, end| {
        Operand::select(body, vec![fname(of.raised, RoleSeg::Cap(end))])
    };
    // Resting on the top it reads in `body`.
    let rested = |doc: ProfileDoc, of: &Round, body: RecipeNodeId, read: &Round| {
        let placed = Placed {
            mates: vec![fixture::rest(
                cap(of.raised, of, CapEnd::Start),
                cap(body, read, CapEnd::End),
            )],
            values: vec![
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Y), len(0.0)),
                (Coord::SPIN, Formula::zero(Dimension::Angle)),
            ],
        };
        let source = fixture::body_read(&doc, of.raised.into());
        let target = Operand::Var(fixture::space(&doc, body));
        let place = Node::place(BodyRead::plain(source), target, placed.bundle());
        insert(doc, place).0
    };
    let doc = match elsewhere {
        Elsewhere::Nothing => doc,
        Elsewhere::TheBase => {
            let (doc, ring) = round(doc, vec![len(0.25)], 1.0);
            rested(doc, &ring, base.raised, &base)
        }
        Elsewhere::TheShaftsCopy => {
            let (doc, ring) = round(doc, vec![len(0.25)], 1.0);
            rested(doc, &ring, on, &shaft)
        }
    };
    let read = |node| BodyRead::plain(Operand::output(node, 0));
    let members = editor_core::Bodies::spelled(vec![read(one), read(on)]);
    insert(doc, Node::Union { members }).0
}

/// **The mate a row is offered is the whole document's, whatever is mated
/// elsewhere onto the same base or onto the row's own copy.**
#[test]
fn a_rest_offered_with_a_mate_elsewhere_on_its_planes() {
    for elsewhere in [
        Elsewhere::Nothing,
        Elsewhere::TheBase,
        Elsewhere::TheShaftsCopy,
    ] {
        let doc = standing(elsewhere);
        let rows = rows(&doc);
        let whole = proved(&doc, &rows, &KeptProofs::uncut());
        let cut = proved(&doc, &rows, &KeptProofs::default());
        assert!(cut == whole, "{elsewhere:?}: {cut:#?} against {whole:#?}");
        let mates = (whole.iter().flatten())
            .filter(|proof| {
                matches!(
                    proof,
                    Proof::Unproven {
                        recourse: Recourse::Mate(_),
                        ..
                    }
                )
            })
            .count();
        println!(
            "{elsewhere:?}: {} rows, {mates} mates",
            whole.iter().flatten().count()
        );
        assert!(mates > 0, "{elsewhere:?}: the premise, a mate is offered");
    }
}

/// **Runs side by side on two documents, every other one canceled a moment
/// in, leave only answers each document's own.**
#[test]
fn canceled_runs_beside_others_leave_each_document_its_answers() {
    let docs = [wide(4, 2), wide(4, 3)];
    let asked: Vec<_> = docs
        .iter()
        .map(|doc| {
            let rows = rows(doc);
            let want = proved(doc, &rows, &KeptProofs::default());
            (doc, rows, want)
        })
        .collect();
    let kept = KeptProofs::default();
    let canceled = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for worker in 0..4usize {
            let (asked, kept, canceled) = (&asked, &kept, &canceled);
            scope.spawn(move || {
                for turn in 0..6usize {
                    let (doc, rows, want) = &asked[(worker + turn) % 2];
                    let stop = Stop::default();
                    let hand = ((worker + turn / 2) % 2 == 0).then(|| {
                        let token = stop.cancel.clone();
                        let after = std::time::Duration::from_micros(700 << (turn + worker));
                        std::thread::spawn(move || {
                            std::thread::sleep(after);
                            token.cancel();
                        })
                    });
                    let lent = lent(rows);
                    match coincide::prove_keeping(doc, &lent, None, Tol::witness(), &stop, kept) {
                        Ok(said) => assert!(&said == want, "worker {worker}, turn {turn}"),
                        Err(_) => {
                            canceled.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                    if let Some(hand) = hand {
                        hand.join().expect("the canceling hand");
                    }
                }
            });
        }
    });
    println!("{canceled:?} canceled, {} held", kept.held());
    for (doc, rows, want) in &asked {
        assert!(&proved(doc, rows, &kept) == want, "after them all");
    }
}

/// **Every number a node writes, turned to the other zero alone, makes
/// another node of it**, for each kind of node that writes one, and no
/// two of a node's numbers have one address.
#[test]
fn each_number_of_each_kind_of_node_is_compared_by_its_bits() {
    use editor_core::{
        AssertionRelation, AuthoredNode, Axis3, Claim, LoftSection, ProgramStep, ProgramTarget,
        StationMove, TubeWindow, VarId,
    };
    let zero = || len(0.0);
    let read = || Operand::Var(VarId::WORLD);
    let section = |station| LoftSection {
        profile: read(),
        station,
        id: None,
    };
    let slide = || StationMove::Slide {
        along: Axis3::Z,
        by: zero(),
    };
    let program = || ProfileProgram {
        loops: vec![
            LoopProgram::Chain(vec![
                ProgramStep::At([zero(), zero()]),
                ProgramStep::Line(zero()),
                ProgramStep::LineTo(ProgramTarget::Point([zero(), zero()])),
                ProgramStep::Turn(zero()),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]),
            LoopProgram::Circle {
                centre: [zero(), zero()],
                radius: zero(),
            },
        ],
        ids: Vec::new(),
        on: None,
    };
    let doc = ProfileDoc::empty_derived("r-delta-bits", Tol::witness());
    let values = || {
        let by = vec![
            (Coord::slide(TargetAxis::X), zero()),
            (Coord::slide(TargetAxis::Y), zero()),
            (Coord::SPIN, zero()),
        ];
        Placed::of(&doc, Vec::new(), by).bundle()
    };
    let clearance = |bounds| {
        Node::Assertion(Claim::Clearance {
            a: read(),
            b: read(),
            bounds,
        })
    };
    let value = |value: f64| {
        Node::Assertion(Claim::Value {
            value: len(value),
            bound: zero(),
            relation: AssertionRelation::AtMost,
        })
    };
    let nodes: Vec<(&str, usize, AuthoredNode)> = vec![
        ("profile", 9, Node::Profile(program())),
        ("path", 9, Node::Path(program())),
        (
            "tube",
            5,
            Node::HollowTube {
                major_radius: zero(),
                minor_radius: zero(),
                window: TubeWindow::Arc {
                    t0: zero(),
                    t1: zero(),
                },
                wall: zero(),
            },
        ),
        (
            "loft",
            4,
            Node::Loft {
                first: read(),
                first_id: None,
                then: vec![section(vec![slide(), slide()]), section(vec![slide()])],
                v_degree: zero(),
            },
        ),
        (
            "indexed place",
            // Its two indices, then a value for each of six freedoms.
            8,
            Node::place(
                BodyRead::indexed(RecipeNodeId::WORLD, vec![zero(), zero()]),
                read(),
                values(),
            ),
        ),
        ("datum", 6, Node::datum(read(), values())),
        ("value", 1, value(0.0)),
        (
            "band",
            2,
            clearance(editor_core::ClearanceBounds::Within {
                lo: zero(),
                hi: zero(),
            }),
        ),
    ];
    for (kind, count, node) in &nodes {
        let slots = node.own_slots();
        let unlike: std::collections::BTreeSet<_> =
            slots.iter().map(|slot| format!("{slot:?}")).collect();
        assert_eq!((slots.len(), unlike.len()), (*count, *count), "{kind}");
        assert!(node.bit_eq(&node.clone()), "{kind}");
        for slot in slots {
            let mut other = node.clone();
            *other.expr_mut(slot).expect("its own slot") = len(-0.0);
            assert!(!node.bit_eq(&other), "{kind}: {slot:?}");
            assert!(!other.bit_eq(node), "{kind}: {slot:?}, turned about");
        }
    }
    // What is claimed about has no slot.
    assert_eq!(value(0.0), value(-0.0), "the premise, by value");
    assert!(!value(0.0).bit_eq(&value(-0.0)));
}
