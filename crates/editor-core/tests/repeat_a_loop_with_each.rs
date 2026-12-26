//! **A profile's loop list repeats a loop with `each k { loop }`**
//! (`docs/PATHS-DESIGN.md` §2 *Composition*, DESIGN `[repetition]`):
//! the block is one written loop drawn once per value of `k`, and it
//! takes `k` whole, so the profile holding it is one profile with every
//! copy, not a family.
//!
//! The witness is a bolt-circle plate: an outer square and
//! `each k { circle(c(k), r) }`, `k = index(n)`, `c(k)` the polar point
//! at `scalar(k)·turn/6` on a circle of radius 2.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::fixture::{self, insert, len};
use editor_core::{
    Dimension, DocEdit, EditError, Evaluation, FreeValue, FreeVar, LoopProgram, Node,
    NodeErrorKind, PointArg, ProfileDoc, ProfileEdgeRef, ProfileProgram, ProgramRefusal,
    RecipeNodeId, Resolution, ResolveError, RoleSeg, RunCtx, SlotId, StableName, StraySeat,
    ValuePayload, VarDecl, VarId, VarName, resolve,
};
use geom_core::Tol;

/// The plate's hole radius.
const HOLE: f64 = 0.3;
/// The bolt circle's radius.
const BOLT_CIRCLE: f64 = 2.0;

/// A plate document: its count parameter, its index, its profile and
/// the plate's extrusion.
struct Plate {
    doc: ProfileDoc,
    n: VarId,
    k: VarId,
    profile: RecipeNodeId,
    ext: RecipeNodeId,
}

/// `text` parsed over `doc`'s named variables.
fn formula(doc: &ProfileDoc, text: &str) -> editor_core::Formula {
    let params: BTreeMap<VarName, Dimension> = doc
        .var_ids()
        .into_iter()
        .filter_map(|id| {
            let name = doc.var_name(id)?.clone();
            let dim = doc.var(id)?.kind().dimension()?;
            Some((name, dim))
        })
        .collect();
    editor_core::parse_formula(text, &params).unwrap()
}

/// `c(k)`: the polar point at `scalar(k)·turn/6` on the bolt circle.
fn centre(doc: &ProfileDoc) -> [editor_core::Formula; 2] {
    ["cos", "sin"].map(|f| {
        editor_core::Formula::mul(
            len(BOLT_CIRCLE),
            formula(doc, &format!("{f}(scalar(k) * turn / 6)")),
        )
        .unwrap()
    })
}

/// The hole: `circle(c(k), r)`.
fn hole(doc: &ProfileDoc) -> LoopProgram<editor_core::Formula> {
    LoopProgram::Circle {
        centre: centre(doc).into(),
        radius: len(HOLE),
    }
}

/// A document with the count `n = count` and the index `k = index(n)`.
fn indexed(name: &str, count: i64) -> (ProfileDoc, VarId, VarId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let doc = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::new("n").unwrap(),
            def: VarDecl::Free(FreeVar::Count { value: count }),
        },
    )
    .0;
    let n = doc.var_named("n").expect("declared");
    let (doc, k) = fixture::index_of(
        doc,
        "k",
        editor_core::Formula::var(n, Dimension::Count),
        None,
    );
    (doc, n, k)
}

/// **The plate**: an 8 × 8 square and `each k { circle(c(k), r) }`,
/// extruded 1.
fn plate(count: i64) -> Plate {
    let (doc, n, k) = indexed("repeat-plate", count);
    let body = hole(&doc);
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
                LoopProgram::Each {
                    index: editor_core::Formula::var(k, Dimension::Count),
                    body: Box::new(body),
                },
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    Plate {
        doc,
        n,
        k,
        profile,
        ext,
    }
}

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &Default::default())
}

/// The hole's one step id.
fn hole_step(p: &Plate) -> editor_core::StepId {
    let Some(Node::Profile(program)) = p.doc.node(p.profile) else {
        panic!("{:?} is a profile", p.profile)
    };
    program.ids[1][0]
}

/// The members whose hole wall `ext`'s table names, each with its name.
fn hole_walls(ev: &Evaluation<f64>, p: &Plate) -> BTreeMap<u32, StableName> {
    let step = hole_step(p);
    fixture::table(ev, p.ext)
        .iter()
        .filter_map(|(name, _)| match name.path.as_slice() {
            [RoleSeg::Lateral(run)] => match run.pieces() {
                [
                    ProfileEdgeRef::Piece {
                        step: s, member, ..
                    },
                ] if *s == step => match member.as_slice() {
                    [(index, value)] if *index == p.k => Some((*value, name.clone())),
                    other => panic!("a hole's piece is keyed by k alone: {other:?}"),
                },
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// The validated loops of `profile`'s one value.
fn loops_of(ev: &Evaluation<f64>, profile: RecipeNodeId) -> usize {
    match &ev
        .value(profile)
        .unwrap_or_else(|| panic!("the profile is one value: {:?}", ev.stand(profile)))
        .payload
    {
        ValuePayload::Profile(p) => p.validated.loops().len(),
        other => panic!("a profile, got {}", other.kind_name()),
    }
}

/// **One profile, seven loops, one body with six holes**: the block
/// takes `k` whole, so the profile is no family, and each hole's wall
/// is named by its member. Red if the block makes the profile a family,
/// or draws one hole, or the walls are not each a member's.
#[test]
fn a_block_of_holes_is_one_profile_holding_every_copy() {
    let p = plate(6);
    let ev = run(&p.doc);
    assert!(
        ev.stand(p.profile)
            .ok()
            .and_then(editor_core::Stand::family)
            .is_none(),
        "the profile is not a family: {:?}",
        ev.stand(p.profile)
    );
    assert_eq!(loops_of(&ev, p.profile), 7, "the plate and six holes");
    assert!(
        matches!(
            ev.value(p.ext).map(|v| &v.payload),
            Some(ValuePayload::Body(_))
        ),
        "the extrude is one body: {:?}",
        ev.stand(p.ext)
    );
    let walls = hole_walls(&ev, &p);
    assert_eq!(
        walls.keys().copied().collect::<Vec<_>>(),
        (0..6).collect::<Vec<_>>(),
        "six inner walls, one per member"
    );
}

/// **The block saves and loads**: the loaded document writes the same
/// text again and draws the same seven loops.
/// Red if the block is lost or reshaped on the way through the file.
#[test]
fn a_block_saves_and_loads() {
    let p = plate(6);
    let text = editor_core::save(&p.doc, Tol::witness()).unwrap();
    assert!(text.contains("\"Each\""), "the block is written as a block");
    let loaded = editor_core::load(&text, Tol::witness()).expect("the block loads");
    assert_eq!(
        editor_core::save(&loaded, Tol::witness()).unwrap(),
        text,
        "and writes the same text"
    );
    assert_eq!(loops_of(&run(&loaded), p.profile), 7);
}

/// **A member past the count vanishes**: hole 5's wall, named at six,
/// resolves `Vanished` once `n` is 4, and hole 3's still resolves. Red
/// if a member's name re-points to another hole, or a dropped member
/// still resolves.
#[test]
fn hole_fives_wall_vanishes_when_the_count_drops_to_four() {
    let p = plate(6);
    let ev = run(&p.doc);
    let walls = hole_walls(&ev, &p);
    let at = p.doc.output(p.ext, 0).expect("the extrude's body");
    let four = fixture::step(
        p.doc.clone(),
        DocEdit::SetVarValue {
            var: editor_core::VarRef::Id(p.n),
            value: FreeValue::Count(4),
        },
    )
    .0;
    let after = run(&four);
    let new = RunCtx {
        doc: &four,
        eval: &after,
    };
    assert_eq!(loops_of(&after, p.profile), 5, "the plate and four holes");
    assert!(
        matches!(
            resolve(new, at, &walls[&3]).unwrap(),
            Resolution::Resolved(_)
        ),
        "hole 3's wall resolves at four"
    );
    match resolve(new, at, &walls[&5]).unwrap() {
        Resolution::Failed(f) => assert!(
            matches!(f.error, ResolveError::Vanished { .. }),
            "hole 5's wall vanished: {:?}",
            f.error
        ),
        other => panic!("hole 5's wall does not resolve at four: {other:?}"),
    }
}

/// **A count of zero draws no hole** (the designers' agreed
/// recommendation, as a family of zero members has none): the plate is
/// the plain square, its extrude one body, every hole's name
/// `Vanished`. Red if a zero count refuses, or draws a hole.
#[test]
fn a_count_of_zero_is_the_plain_plate() {
    let p = plate(6);
    let ev = run(&p.doc);
    let walls = hole_walls(&ev, &p);
    let at = p.doc.output(p.ext, 0).expect("the extrude's body");
    let zero = fixture::step(
        p.doc.clone(),
        DocEdit::SetVarValue {
            var: editor_core::VarRef::Id(p.n),
            value: FreeValue::Count(0),
        },
    )
    .0;
    let after = run(&zero);
    assert_eq!(loops_of(&after, p.profile), 1, "the plain plate");
    assert!(
        matches!(
            after.value(p.ext).map(|v| &v.payload),
            Some(ValuePayload::Body(_))
        ),
        "the extrude is one body: {:?}",
        after.stand(p.ext)
    );
    assert!(hole_walls(&after, &p).is_empty(), "no hole is named");
    let new = RunCtx {
        doc: &zero,
        eval: &after,
    };
    for (member, name) in &walls {
        match resolve(new, at, name).unwrap() {
            Resolution::Failed(f) => assert!(
                matches!(f.error, ResolveError::Vanished { .. }),
                "hole {member}'s wall vanished: {:?}",
                f.error
            ),
            other => panic!("hole {member}'s wall does not resolve at zero: {other:?}"),
        }
    }
}

/// **A count that does not evaluate refuses as the index's count**:
/// `n` deleted, the profile refuses `IndexCount` naming `k`. Red if the
/// block draws nothing silently, or the refusal names no index.
#[test]
fn a_count_that_does_not_evaluate_refuses_naming_the_index() {
    let p = plate(6);
    let gone = fixture::step(
        p.doc.clone(),
        DocEdit::DeleteVar {
            var: editor_core::VarRef::Id(p.n),
        },
    )
    .0;
    let ev = run(&gone);
    match crate::fixture::own_failure(&ev, p.profile).map(|e| &e.kind) {
        Some(NodeErrorKind::IndexCount { index, .. }) => {
            assert_eq!(*index, p.k, "the refusal names k");
        }
        other => panic!("the profile refuses the index's count: {other:?}"),
    }
}

/// **Lockstep**: a bolt, a circle at `c(k)` reading the same `k` with
/// no braces, is a family of six whose member `k` sits on hole `k`; at
/// a count of zero it is empty. Red if the block's whole-taking changed
/// what another reader of `k` reaches.
#[test]
fn a_bolt_reading_the_same_index_is_a_family_on_the_holes() {
    let p = plate(6);
    let bolt_loop = hole(&p.doc);
    let (doc, bolt) = insert(
        p.doc.clone(),
        Node::Profile(ProfileProgram {
            loops: vec![bolt_loop],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, pin) = insert(
        doc,
        Node::Extrude {
            profile: bolt.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let doc = fixture::yielded(doc, pin);
    let ev = run(&doc);
    let members = &ev
        .stand(bolt)
        .ok()
        .and_then(editor_core::Stand::family)
        .expect("the bolt is a family")
        .members;
    assert_eq!(members.members.len(), 6, "one bolt per member");
    // Each hole's vertices, keyed by the member its pieces name.
    let holes: BTreeMap<u32, Vec<geom_core::Point2<f64>>> =
        match &ev.value(p.profile).unwrap().payload {
            ValuePayload::Profile(v) => v
                .pieces
                .edges
                .iter()
                .zip(v.validated.loops())
                .filter_map(|(pieces, lp)| match pieces.first()? {
                    ProfileEdgeRef::Piece { member, .. } => match member.as_slice() {
                        [(index, value)] if *index == p.k => Some((*value, lp.vertices().to_vec())),
                        _ => None,
                    },
                    ProfileEdgeRef::Section { .. } => None,
                })
                .collect(),
            other => panic!("a profile, got {}", other.kind_name()),
        };
    assert_eq!(holes.len(), 6, "six holes, one per member: {holes:?}");
    let near = |a: &geom_core::Point2<f64>, b: &geom_core::Point2<f64>| {
        (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
    };
    for (at, value) in &members.members {
        let ValuePayload::Profile(v) = &value.payload else {
            panic!("a bolt member is a profile")
        };
        let bolt = v.validated.loops()[0].vertices();
        let k = f64::from(at[0]);
        let angle = k * std::f64::consts::TAU / 6.0;
        let c = (BOLT_CIRCLE * angle.cos(), BOLT_CIRCLE * angle.sin());
        assert!(
            bolt.iter()
                .all(|p| ((p.x - c.0).hypot(p.y - c.1) - HOLE).abs() < 1e-9),
            "bolt {k} is the circle of radius r about c({k}): {bolt:?}"
        );
        let hole = &holes[&at[0]];
        assert!(
            bolt.iter().all(|p| hole.iter().any(|h| near(h, p))),
            "bolt {k} sits on hole {k}: {bolt:?} against {hole:?}"
        );
    }
    let zero = fixture::step(
        doc,
        DocEdit::SetVarValue {
            var: editor_core::VarRef::Id(p.n),
            value: FreeValue::Count(0),
        },
    )
    .0;
    let ev = run(&zero);
    assert_eq!(
        ev.stand(bolt)
            .ok()
            .and_then(editor_core::Stand::family)
            .map(|f| f.members.members.len()),
        Some(0),
        "at zero the bolt family is empty: {:?}",
        ev.stand(bolt)
    );
}

/// **A node that is itself a family over `k` reads the whole plate at
/// each member** (`[repetition]`: a whole-taking seat reads the whole
/// family inside a member reaching the same index): an extrude whose
/// depth reads `k` is six bodies, each with all six holes. Red if a
/// member's read of the profile saw one hole.
#[test]
fn a_family_over_the_index_reads_every_hole_at_each_member() {
    let p = plate(6);
    let depth = editor_core::Formula::add(
        len(1.0),
        editor_core::Formula::mul(fixture::scalar_of(p.k), len(0.25)).unwrap(),
    )
    .unwrap();
    let (doc, deep) = insert(
        p.doc.clone(),
        Node::Extrude {
            profile: p.profile.into(),
            distance: depth,
            slide: editor_core::straight(),
        },
    );
    let doc = fixture::yielded(doc, deep);
    let ev = run(&doc);
    let step = hole_step(&p);
    let mut seen: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for (name, _) in fixture::table(&ev, deep).iter() {
        let [RoleSeg::Member { at, of }] = name.path.as_slice() else {
            continue;
        };
        if let [RoleSeg::Lateral(run)] = of.path.as_slice()
            && let [
                ProfileEdgeRef::Piece {
                    step: s, member, ..
                },
            ] = run.pieces()
            && *s == step
            && let ([(_, outer)], [(_, hole)]) = (at.as_slice(), member.as_slice())
        {
            seen.entry(*outer).or_default().insert(*hole);
        }
    }
    assert_eq!(seen.len(), 6, "six extrusions: {seen:?}");
    for (member, holes) in &seen {
        assert_eq!(holes.len(), 6, "member {member} cuts every hole: {holes:?}");
    }
}

/// **A read of `k` outside the braces refuses at the edit door**,
/// typed, naming the index and the slot: the plate's centre `x` set to
/// read `k`. Red if the profile silently becomes a family, or the
/// refusal names no slot.
#[test]
fn a_step_outside_the_braces_reading_the_index_refuses_at_the_edit_door() {
    let p = plate(6);
    let slot = SlotId::Profile {
        loop_: 0,
        step: 0,
        arg: PointArg::Center.x(),
    };
    let x = editor_core::Formula::mul(fixture::scalar_of(p.k), len(0.1)).unwrap();
    let refused = editor_core::apply(
        &p.doc,
        &DocEdit::SetParam {
            node: p.profile,
            slot,
            value: x.into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect_err("the stray read refuses");
    match refused {
        EditError::ProfileProgramRefused { refusal, .. } => assert_eq!(
            *refusal,
            ProgramRefusal::StrayIndexRead {
                index: p.k,
                seat: StraySeat::Slot(slot),
            }
        ),
        other => panic!("refused as the program's: {other:?}"),
    }
}

/// **The same read in a file refuses at the load door**: the saved
/// plate with the square's centre and the hole's swapped, so the
/// square reads `k`. Red if the load door admits it.
#[test]
fn a_step_outside_the_braces_reading_the_index_refuses_at_the_load_door() {
    let p = plate(6);
    let text = editor_core::save(&p.doc, Tol::witness()).unwrap();
    let key = p.profile.0.to_string();
    let doctored = crate::wire::doctored(&text, |v| {
        let loops = &mut v["snapshot"]["nodes"][key.as_str()]["Profile"]["loops"];
        let square = loops[0]["Rectangle"]["centre"].clone();
        let hole = loops[1]["Each"]["body"]["Circle"]["centre"].clone();
        loops[0]["Rectangle"]["centre"] = hole;
        loops[1]["Each"]["body"]["Circle"]["centre"] = square;
    });
    match editor_core::load(&doctored, Tol::witness()) {
        Err(editor_core::PersistError::ProfileProgram { refusal, .. }) => assert_eq!(
            *refusal,
            ProgramRefusal::StrayIndexRead {
                index: p.k,
                seat: StraySeat::Slot(SlotId::Profile {
                    loop_: 0,
                    step: 0,
                    arg: PointArg::Center.x(),
                }),
            }
        ),
        other => panic!("the load door refuses the stray read: {other:?}"),
    }
}

/// **A frame reaching `k` is outside the braces**: a profile drawn on
/// a datum spun by `k` and holding a block over `k` refuses at the
/// insert door, naming the frame. Red if the frame's read is let
/// through.
#[test]
fn a_frame_reaching_the_index_refuses_as_a_stray_read() {
    let (doc, _, k) = indexed("repeat-frame", 6);
    let spin = formula(&doc, "scalar(k) * turn / 6");
    let bundle = editor_core::Placed::of(
        &doc,
        Vec::new(),
        vec![(
            editor_core::Coord::Spin(Some(editor_core::TargetAxis::Z)),
            spin,
        )],
    )
    .bundle();
    let (doc, datum) = insert(
        doc,
        Node::datum(editor_core::Operand::Var(VarId::WORLD), bundle),
    );
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let body = hole(&doc);
    let refused = editor_core::apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
                    LoopProgram::Each {
                        index: editor_core::Formula::var(k, Dimension::Count),
                        body: Box::new(body),
                    },
                ],
                ids: Vec::new(),
                on: Some(editor_core::DrawnOn {
                    frame: editor_core::Operand::Var(frame),
                    faces: Vec::new(),
                }),
            })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect_err("the frame's read refuses");
    match refused {
        EditError::ProfileProgramRefused { refusal, .. } => assert_eq!(
            *refusal,
            ProgramRefusal::StrayIndexRead {
                index: k,
                seat: StraySeat::Operand(editor_core::OperandSlot::Frame),
            }
        ),
        other => panic!("refused as the program's: {other:?}"),
    }
}

/// **A profile with no block whose step reads `k` is still a family**:
/// the stray-read door reads only programs holding a block. (The
/// family's own naming is pinned by
/// `g_index_families::a_profile_reading_the_index_is_a_family_named_by_its_pieces`.)
#[test]
fn a_profile_with_no_block_reading_the_index_is_a_family() {
    let (doc, _, _) = indexed("repeat-family", 3);
    let body = hole(&doc);
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![body],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let doc = fixture::yielded(doc, ext);
    let ev = run(&doc);
    assert_eq!(
        ev.stand(profile)
            .ok()
            .and_then(editor_core::Stand::family)
            .map(|f| f.members.members.len()),
        Some(3),
        "one profile per member"
    );
}

/// **A block inside a block refuses at the door, typed**: a grid of
/// holes waits on the nesting question. Red if it is admitted.
#[test]
fn a_block_inside_a_block_refuses_at_the_door() {
    let (doc, _, k) = indexed("repeat-nested", 2);
    let body = hole(&doc);
    let refused = editor_core::apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
                    LoopProgram::Each {
                        index: editor_core::Formula::var(k, Dimension::Count),
                        body: Box::new(LoopProgram::Each {
                            index: editor_core::Formula::var(k, Dimension::Count),
                            body: Box::new(body),
                        }),
                    },
                ],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect_err("a nested block refuses");
    match refused {
        EditError::ProfileProgramRefused { refusal, .. } => {
            assert_eq!(*refusal, ProgramRefusal::NestedBlock { loop_: 1 });
        }
        other => panic!("refused as the program's: {other:?}"),
    }
}

/// **A path holds no block**: a path is one chain of legs, and a block
/// draws a loop per member, so the path door refuses it as its own
/// fault. Red if it is admitted, or refused as a closed loop.
#[test]
fn a_path_holding_a_block_refuses_at_the_door() {
    let (doc, _, k) = indexed("repeat-path", 2);
    let body = hole(&doc);
    let refused = editor_core::apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Path(ProfileProgram {
                loops: vec![LoopProgram::Each {
                    index: editor_core::Formula::var(k, Dimension::Count),
                    body: Box::new(body),
                }],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect_err("a path holding a block refuses");
    match refused {
        EditError::ProfileProgramRefused { refusal, .. } => assert_eq!(
            *refusal,
            ProgramRefusal::NotAPath(editor_core::PathFault::Block)
        ),
        other => panic!("refused as the path's program: {other:?}"),
    }
}

/// **The lowering is flat, and the two lowerings agree**: the plate
/// resolves to seven ordinary loops, kernel loops 1..6 written loop 1
/// at members 0..5, each drawing the step shapes, from the written
/// steps, the value-free walk draws for written loop 1's one
/// representative (empty member, read as any member). Red if the
/// resolution and the walk disagree on a kernel loop's written loop,
/// written steps or drawn shapes, if the walk draws a block more than
/// once or with a member, or a member is misnumbered.
#[test]
fn the_block_lowers_to_flat_loops_its_map_agreeing_with_the_walk() {
    let p = plate(6);
    let Some(Node::Profile(program)) = p.doc.node(p.profile) else {
        panic!("a profile")
    };
    let resolved = program
        .resolve_with(&p.doc.var_env::<f64>(), Tol::witness().into(), None, &p.doc)
        .expect("the plate resolves");
    assert_eq!(resolved.loops.len(), 7, "seven kernel loops");
    assert!(
        resolved.loops[1..]
            .iter()
            .all(|steps| matches!(steps.as_slice(), [profile::Step::Circle { .. }])),
        "each copy is an ordinary circle"
    );
    let (shapes, walked) = program.walk();
    assert_eq!(walked.block(1), Some(p.k), "the walk knows the block");
    let representatives: Vec<(u32, &[(VarId, u32)])> = walked
        .loops()
        .iter()
        .map(|w| (w.loop_(), w.member().as_slice()))
        .collect();
    assert_eq!(
        representatives,
        vec![(0, &[][..]), (1, &[][..])],
        "the walk draws each written loop once, under no member"
    );
    assert_eq!(
        resolved.written.block(1),
        Some(p.k),
        "so does the resolution"
    );
    for (kernel, at) in resolved.written.loops().iter().enumerate() {
        let (representative, walk) = walked
            .kernel_loops(at.loop_())
            .next()
            .expect("the walk draws every written loop");
        assert_eq!(at.steps(), walk.steps(), "kernel loop {kernel}'s steps");
        let drawn: Vec<editor_core::StepShape> = resolved.loops[kernel]
            .iter()
            .map(editor_core::shape_of_recorded)
            .collect();
        assert_eq!(
            drawn, shapes[representative],
            "kernel loop {kernel} draws its representative's shapes"
        );
        let want: Vec<(VarId, u32)> = if kernel == 0 {
            Vec::new()
        } else {
            vec![(p.k, u32::try_from(kernel - 1).unwrap())]
        };
        assert_eq!(at.member(), &want, "kernel loop {kernel}'s member");
    }
    assert!(
        !resolved.written.is_identity(),
        "a block's map is no identity"
    );
}

/// **The key holds the map**: `each k { C1 } C2` and `C1 each k { C2 }`
/// at a count of one resolve to the same loops under the same step ids,
/// and name their pieces apart, so their profiles key apart. Red if a
/// memo hit could serve one's names for the other's.
#[test]
fn two_programs_drawing_alike_from_different_blocks_key_apart() {
    let (doc, _, k) = indexed("repeat-key", 1);
    let c1 = LoopProgram::circle(-2.0, 0.0, HOLE).unwrap();
    let c2 = LoopProgram::circle(2.0, 0.0, HOLE).unwrap();
    let each = |lp: &LoopProgram<editor_core::Formula>| LoopProgram::Each {
        index: editor_core::Formula::var(k, Dimension::Count),
        body: Box::new(lp.clone()),
    };
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
                each(&c1),
                c2.clone(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    let kept: Vec<Vec<Option<editor_core::StepId>>> = program.kept_in_place();
    let swapped = fixture::step(
        doc.clone(),
        DocEdit::SetProgram {
            node: profile,
            loops: vec![
                LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
                c1,
                each(&c2),
            ],
            ids: kept,
            fresh: Vec::new(),
        },
    )
    .0;
    let key = |doc: &ProfileDoc| {
        let ev = run(doc);
        ev.value(profile)
            .unwrap_or_else(|| panic!("the profile evaluates: {:?}", ev.stand(profile)))
            .content_key
    };
    assert_ne!(key(&doc), key(&swapped), "the map moves the key");
}

/// A plate whose block draws `body` (built over the document's `k`)
/// once per member, `n = count`, extruded 1.
fn plate_of(
    name: &str,
    count: i64,
    body: impl FnOnce(&ProfileDoc) -> LoopProgram<editor_core::Formula>,
) -> Plate {
    let (doc, n, k) = indexed(name, count);
    let body = body(&doc);
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
                LoopProgram::Each {
                    index: editor_core::Formula::var(k, Dimension::Count),
                    body: Box::new(body),
                },
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    Plate {
        doc,
        n,
        k,
        profile,
        ext,
    }
}

/// **A validation refusal names the written loop and member each
/// kernel loop it cites is**: two holes of radius 1.5 two apart
/// overlap, and the profile refuses as `RepeatedProfile`, every loop it
/// cites past the square written loop 1 at its member. Red if the
/// refusal is the bare kernel one, or a cited loop is mismapped.
#[test]
fn a_validation_refusal_names_each_loops_written_loop_and_member() {
    let p = plate_of("repeat-overlap", 2, |doc| LoopProgram::Circle {
        centre: centre(doc).into(),
        radius: len(1.5),
    });
    let ev = run(&p.doc);
    let Some(err) = crate::fixture::own_failure(&ev, p.profile) else {
        panic!("overlapping holes refuse: {:?}", ev.stand(p.profile))
    };
    let NodeErrorKind::RepeatedProfile { at, .. } = &err.kind else {
        panic!("refused as a repeated profile: {:?}", err.kind)
    };
    assert!(!at.is_empty(), "the refusal cites the holes: {at:?}");
    for (kernel, loop_, member) in at {
        assert!(*kernel >= 1, "a hole is cited, not the square: {at:?}");
        assert_eq!(*loop_, 1, "kernel loop {kernel} is written loop 1");
        assert_eq!(
            member,
            &vec![(p.k, kernel - 1)],
            "kernel loop {kernel} is member {}",
            kernel - 1
        );
    }
    let said = err.kind.to_string();
    assert!(
        said.contains("is written loop 1 at member"),
        "the sentence says it: {said}"
    );
}

/// **A body that does not read `k` still repeats `n` times**: the
/// index is the block's read, so the profile reads `k` and a count of
/// one draws one copy and zero none. Red if the block's index is no
/// read the document's census sees.
#[test]
fn a_body_not_reading_the_index_repeats_once_per_member() {
    let p = plate_of("repeat-fixed-body", 1, |_| {
        LoopProgram::circle(3.0, 3.0, HOLE).unwrap()
    });
    // A read of an index is a free read of what its count reads.
    assert!(
        p.doc.free_reads()[&p.profile].contains(&p.n),
        "the profile reads its block's index, and so its count: {:?}",
        p.doc.free_reads().get(&p.profile)
    );
    assert_eq!(loops_of(&run(&p.doc), p.profile), 2, "one copy at n = 1");
    let zero = fixture::step(
        p.doc.clone(),
        DocEdit::SetVarValue {
            var: editor_core::VarRef::Id(p.n),
            value: FreeValue::Count(0),
        },
    )
    .0;
    assert_eq!(loops_of(&run(&zero), p.profile), 1, "none at n = 0");
}

/// **Deleting the index leaves the block unresolved at evaluation**,
/// as it leaves every other reader of it: the edit is admitted, and
/// the profile refuses naming the index whose count did not evaluate.
/// Red if the delete is refused, or the profile panics or draws.
#[test]
fn deleting_the_index_leaves_the_block_unresolved() {
    let p = plate_of("repeat-deleted-index", 3, |_| {
        LoopProgram::circle(3.0, 3.0, HOLE).unwrap()
    });
    let doc = fixture::step(
        p.doc.clone(),
        DocEdit::DeleteVar {
            var: editor_core::VarRef::Id(p.k),
        },
    )
    .0;
    let ev = run(&doc);
    match crate::fixture::own_failure(&ev, p.profile) {
        Some(err) => match &err.kind {
            NodeErrorKind::IndexCount { index, .. } => assert_eq!(*index, p.k),
            other => panic!("refused naming the index: {other:?}"),
        },
        None => panic!("the block is unresolved: {:?}", ev.stand(p.profile)),
    }
}

/// **A block over a variable that is no index refuses at the door**,
/// naming it. Red if it is admitted.
#[test]
fn a_block_over_no_index_refuses_at_the_door() {
    let (doc, n, _) = indexed("repeat-not-an-index", 2);
    let refused = editor_core::apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
                    LoopProgram::Each {
                        index: editor_core::Formula::var(n, Dimension::Count),
                        body: Box::new(LoopProgram::circle(3.0, 3.0, HOLE).unwrap()),
                    },
                ],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect_err("a block over no index refuses");
    match refused {
        EditError::ProfileProgramRefused { refusal, .. } => {
            assert_eq!(*refusal, ProgramRefusal::NotAnIndex { loop_: 1, var: n })
        }
        other => panic!("refused as the program's: {other:?}"),
    }
}

/// **A handle names no piece of a block**: the hole's step asked for
/// its piece refuses `Repeated`, naming the loop and the index. Red if
/// it answers a piece with no member.
#[test]
fn a_handle_on_a_block_is_refused_as_repeated() {
    let p = plate(3);
    let Some(Node::Profile(program)) = p.doc.node(p.profile) else {
        panic!("a profile")
    };
    let h = editor_core::AuthoredStep::of_program(&program.loops[1], 0).unwrap();
    assert_eq!(
        program.piece(1, &h, profile::PieceRole::Piece(0)),
        Err(editor_core::StepHandleRefusal::Repeated {
            loop_: 1,
            index: p.k
        })
    );
}

/// **A reshaping reports a block's piece it takes**: a paint on member
/// 1's hole wall, the block's split cut from three arcs to two with
/// its step kept, strands — the wall's third arc is drawn no more, at
/// any member. Red if a held name keyed by its member is read against
/// the value-free partition with the member left on.
#[test]
fn a_reshaping_reports_a_blocks_piece_it_takes() {
    let split = |doc: &ProfileDoc, n: u32| LoopProgram::CircleSplit {
        centre: centre(doc).into(),
        radius: len(HOLE),
        n,
        phase: editor_core::Formula::zero(Dimension::Angle),
    };
    let p = plate_of("repeat-reshaped", 3, |doc| split(doc, 3));
    let step = hole_step(&p);
    let ev = run(&p.doc);
    let wall = fixture::table(&ev, p.ext)
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| match name.path.as_slice() {
            [RoleSeg::Lateral(run)] => {
                run.pieces().iter().all(|piece| {
                    matches!(piece, ProfileEdgeRef::Piece { step: s, member, .. }
                    if *s == step && member.as_slice() == [(p.k, 1)])
                }) && run.pieces().iter().any(|piece| {
                    matches!(
                        piece,
                        ProfileEdgeRef::Piece {
                            role: profile::PieceRole::Piece(2),
                            ..
                        }
                    )
                })
            }
            _ => false,
        })
        .expect("member 1's hole wall over its third arc");
    let body = p.doc.output(p.ext, 0).expect("the extrusion's body");
    let painted = fixture::step(
        p.doc.clone(),
        DocEdit::SetAppearance {
            body,
            name: wall.clone(),
            attr: editor_core::appearance::Attr::Color(editor_core::appearance::Rgba8::opaque(
                200, 30, 30,
            )),
        },
    )
    .0;
    let Some(Node::Profile(program)) = painted.node(p.profile) else {
        panic!("a profile")
    };
    let applied = editor_core::apply(
        &painted,
        &DocEdit::SetProgram {
            node: p.profile,
            loops: vec![
                LoopProgram::rectangle(0.0, 0.0, 8.0, 8.0).unwrap(),
                LoopProgram::Each {
                    index: editor_core::Formula::var(p.k, Dimension::Count),
                    body: Box::new(split(&painted, 2)),
                },
            ],
            ids: program.kept_in_place(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the reshaping is admitted");
    let strands: Vec<_> = fixture::without_anonymous(&applied.maintenance)
        .into_iter()
        .filter(|m| matches!(m, editor_core::Maintenance::StrandedAppearance { .. }))
        .collect();
    assert!(
        matches!(
            strands.as_slice(),
            [editor_core::Maintenance::StrandedAppearance {
                took: editor_core::Took::Piece,
                ..
            }]
        ),
        "the paint on member 1's wall strands, its piece taken: {:?}",
        applied.maintenance
    );
}
