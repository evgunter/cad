//! **A finding names a particular edit only once it is checked**
//! (`[intent.checked]`): the document with that edit made establishes
//! what the finding says is missing. Between two placed copies the
//! edit is a mate where a copy can still carry one (`[placement]`), and
//! otherwise one variable read for two. Each row here makes the edit it
//! is offered through the public edit door and asks the check again.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::run;
use crate::corpus::{PlacePart, Recorder, Revolved, placed_in, revolved};
use crate::fixture::{ang, desc, fname, len, len2, rest, same};
use editor_core::coincide::{Component, MateEdit, Recourse};
use editor_core::{
    Advisory, Bodies, BodyRead, CancelToken, CapEnd, CheckEvidence, CheckFinding, ChecksConfig,
    Coord, Dimension, DocEdit, EvalOptions, Formula, MateSense, NamedCoincidence, Node, Operand,
    Placed, ProfileDoc, ProgramStep, ProgramTarget, RecipeNodeId, Recording, RoleSeg, Severity,
    SlotId, Speaker, TargetAxis, VarId, VarKind, VarName,
};
use geom_core::Tol;
use topo::Relation;

/// The `unproven-coincidence` findings of `doc`, whose every node
/// evaluates.
fn unproven(doc: &ProfileDoc) -> Vec<CheckFinding> {
    let cfg = ChecksConfig {
        connectedness: Advisory::Off,
        at_rest: Severity::Off,
        unproven_coincidence: Advisory::Warn,
        unused: Advisory::Off,
    };
    let ev = run(doc);
    assert_eq!(
        crate::corpus::failures(&ev),
        Vec::<String>::new(),
        "the document evaluates"
    );
    editor_core::run_checks(
        doc,
        &ev,
        &cfg,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run")
    .findings
}

/// The row a finding reports, its recourse, and the component of one
/// axis it says is missing, where the row has axes.
fn found(finding: &CheckFinding) -> (&NamedCoincidence, &Recourse, Option<Component>) {
    let CheckEvidence::UnprovenCoincidence {
        row,
        recourse,
        residual,
        ..
    } = &finding.evidence
    else {
        panic!("an unproven coincidence: {finding:?}")
    };
    (row, recourse, residual.axes.map(|a| a.left))
}

/// Whether two rows state one coincidence.
fn alike(a: &NamedCoincidence, b: &NamedCoincidence) -> bool {
    let sorted = |r: &NamedCoincidence| {
        let mut cells = r.cells.clone();
        cells.sort();
        cells
    };
    a.relation == b.relation && a.site == b.site && sorted(a) == sorted(b)
}

/// Whether `placement`'s copy stands in `b` where it stands in `a`.
fn stands(a: &ProfileDoc, b: &ProfileDoc, placement: RecipeNodeId) -> bool {
    let [a, b] = [a, b].map(|doc| {
        editor_core::SolvedPoses::of(doc, &run(doc))
            .relative_map(placement)
            .unwrap_or_else(|| panic!("{placement:?} stands its copy"))
    });
    let apart = |u: geom_core::Vec3<f64>, v: geom_core::Vec3<f64>| (u - v).norm() > 1e-9;
    let (l, m) = (a.linear, b.linear);
    ![
        (l.c0, m.c0),
        (l.c1, m.c1),
        (l.c2, m.c2),
        (a.translation, b.translation),
    ]
    .into_iter()
    .any(|(u, v)| apart(u, v))
}

/// **`doc` with the edit `recourse` names made** through the public
/// doors, nothing of it moved: a mate leaves the copy where it stands,
/// so a row missing from its findings is proven and not gone. `None`
/// where it names no particular edit.
fn made(doc: &ProfileDoc, recourse: &Recourse) -> Option<ProfileDoc> {
    let step = |doc, edit| crate::fixture::step(doc, edit).0;
    let edited = match recourse {
        Recourse::Mate(edit) => {
            let mated = |sense: MateSense| {
                let mut run = Recording::start(doc, Tol::witness());
                run.constrain(
                    edit.placement,
                    edit.mating(sense),
                    &EvalOptions::default(),
                    &CancelToken::new(),
                )
                .unwrap_or_else(|e| panic!("the editor refuses {edit:?}: {e}"));
                run.doc().clone()
            };
            // Two axes the row decided one may run opposed.
            [MateSense::Same, MateSense::Opposed]
                .into_iter()
                .map(mated)
                .find(|mated| stands(doc, mated, edit.placement))
                .unwrap_or_else(|| panic!("{edit:?} moves the copy"))
        }
        &Recourse::OneVariable { from, to, to_named } => {
            let mut doc = doc.clone();
            if !to_named {
                doc = step(
                    doc,
                    DocEdit::RenameVar {
                        var: to.into(),
                        name: Some(VarName::new("one_for_both").unwrap()),
                    },
                );
            }
            let (node, slot) = the_slot_reading(&doc, from);
            let dimension = doc.var(to).unwrap().kind().dimension().unwrap();
            step(
                doc,
                DocEdit::SetParam {
                    node,
                    slot,
                    value: Formula::var(to, dimension).into(),
                    fresh: Vec::new(),
                },
            )
        }
        _ => return None,
    };
    Some(edited)
}

/// The one slot of `doc` reading `var`.
fn the_slot_reading(doc: &ProfileDoc, var: VarId) -> (RecipeNodeId, SlotId) {
    let slots: Vec<(RecipeNodeId, SlotId)> = doc
        .ids()
        .into_iter()
        .flat_map(|node| {
            let slots = doc.node(node).map(Node::slots).unwrap_or_default();
            slots.into_iter().map(move |slot| (node, slot))
        })
        .filter(|&(node, slot)| doc.slot(node, slot) == Some(var))
        .collect();
    let [slot] = slots[..] else {
        panic!("one slot reads {var:?}: {slots:?}")
    };
    slot
}

/// Whether `finding` is settled where the check answers `after`: the row
/// is no finding there, or, where the finding is that two axes are two,
/// none says so of it.
fn settles(finding: &CheckFinding, after: &[CheckFinding]) -> bool {
    let (row, _, left) = found(finding);
    !after.iter().any(|f| {
        let (r, _, still) = found(f);
        alike(r, row) && (left != Some(Component::Axis) || still == Some(Component::Axis))
    })
}

/// **Whether the edit `finding` names, made, establishes what it says is
/// missing** ([`settles`]); `None` where it names no particular edit.
fn settled(doc: &ProfileDoc, finding: &CheckFinding) -> Option<bool> {
    let edited = made(doc, found(finding).1)?;
    Some(settles(finding, &unproven(&edited)))
}

/// The finding's mate, if that is what it names.
fn mate_of(finding: &CheckFinding) -> Option<&MateEdit> {
    match found(finding).1 {
        Recourse::Mate(edit) => Some(edit),
        _ => None,
    }
}

/// A box `[x0, x1] × [0, 1]` of height `h`, in its own space.
fn slab(r: &mut Recorder, (x0, x1): (f64, f64), h: f64) -> RecipeNodeId {
    let p = r.insert(Node::Profile(desc(vec![vec![
        (x0, 0.0),
        (x1, 0.0),
        (x1, 1.0),
        (x0, 1.0),
    ]])));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(h),
    })
}

/// The cap `end` of the extrude `of`, read in the body `body`.
fn cap(body: RecipeNodeId, of: RecipeNodeId, end: CapEnd) -> Operand {
    Operand::select(body, vec![fname(of, RoleSeg::Cap(end))])
}

/// A bundle resting `on` against `to`, slid `x` along the target's `x`.
fn resting(on: Operand, to: Operand, x: f64) -> Placed {
    Placed {
        mates: vec![rest(on, to)],
        values: vec![
            (Coord::slide(TargetAxis::X), len(x)),
            (
                Coord::slide(TargetAxis::Y),
                Formula::zero(Dimension::Length),
            ),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ],
    }
}

/// A bundle of values alone: the slides `to`, turned `spin` about the
/// target's `y`.
fn by_values([x, y, z]: [f64; 3], spin: Formula) -> Placed {
    let none = || Formula::zero(Dimension::Angle);
    Placed {
        mates: Vec::new(),
        values: vec![
            (Coord::slide(TargetAxis::X), len(x)),
            (Coord::slide(TargetAxis::Y), len(y)),
            (Coord::slide(TargetAxis::Z), len(z)),
            (Coord::Spin(Some(TargetAxis::X)), none()),
            (Coord::Spin(Some(TargetAxis::Y)), spin),
            (Coord::Spin(Some(TargetAxis::Z)), none()),
        ],
    }
}

/// `members` joined by `⊔`, placed in the world.
fn assembled(r: &mut Recorder, members: &[RecipeNodeId]) {
    let all = r.insert(Node::Assemble {
        members: Bodies::spelled(members.iter().map(|&m| m.into()).collect()),
    });
    r.place_part(all);
}

/// `members` unioned, placed in the world.
fn unioned(r: &mut Recorder, members: Vec<BodyRead<Formula>>) {
    let all = r.insert(Node::Union {
        members: Bodies::spelled(members),
    });
    r.place_part(all);
}

/// A ring `ρ ∈ [inner, outer]`, `y ∈ [lo, hi]` revolved about `y`.
fn ring(r: &mut Recorder, (inner, outer): (f64, f64), (lo, hi): (f64, f64)) -> Revolved {
    let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point(len2([x, y])));
    revolved(
        r,
        vec![
            ProgramStep::At(len2([inner, lo])),
            to(outer, lo),
            to(outer, hi),
            to(inner, hi),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
}

/// The findings of `doc` saying two axes are two.
fn two_axes(doc: &ProfileDoc) -> Vec<CheckFinding> {
    unproven(doc)
        .into_iter()
        .filter(|f| found(f).2 == Some(Component::Axis))
        .collect()
}

/// **A collar resting on a face is sent to no axis mate.** The collar
/// stands on the shaft below the housing, its top mated against the
/// housing's bottom, and the shaft is mated onto the housing's axis. The
/// union glues the shaft's wall to the collar's, on two axes. An axis
/// mate would fix the collar's tilt, which its rest fixes, so the editor
/// refuses it, and the finding keeps the general words.
///
/// Red if the finding names the mate the editor refuses.
#[test]
fn a_collar_resting_on_a_face_is_sent_to_no_axis_mate() {
    let mut r = Recorder::new();
    let housing = ring(&mut r, (0.5, 1.0), (0.0, 1.0));
    let shaft = ring(&mut r, (0.0, 0.5), (-2.0, 1.5));
    let shaft_copy = placed_in(
        &mut r,
        &housing.body(),
        shaft.body(),
        Placed {
            mates: vec![same(shaft.axis(), housing.axis())],
            values: vec![
                (
                    Coord::slide(TargetAxis::Y),
                    Formula::zero(Dimension::Length),
                ),
                (Coord::SPIN, Formula::turn_over(4).unwrap()),
            ],
        },
    );
    let collar = ring(&mut r, (0.5, 0.75), (0.0, 0.5));
    let (top, bottom) = (collar.wall(&r, 3), housing.wall(&r, 1));
    let collar_copy = placed_in(
        &mut r,
        &housing.body(),
        collar.body(),
        Placed {
            mates: vec![rest(
                Operand::select(collar.body(), vec![top]),
                Operand::select(housing.body(), vec![bottom]),
            )],
            values: vec![
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Z), len(0.0)),
                (Coord::SPIN, ang(0.3)),
            ],
        },
    );
    unioned(
        &mut r,
        vec![
            BodyRead::plain(housing.body()),
            shaft_copy.into(),
            collar_copy.into(),
        ],
    );
    let refused = editor_core::apply(
        &r.doc,
        &DocEdit::AddConstraint {
            placement: collar_copy,
            mate: Box::new(same(collar.axis(), housing.axis())),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .err()
    .map(|e| e.to_string())
    .unwrap_or_default();
    assert!(
        refused.contains("already fix"),
        "the editor refuses the axis mate beside the rest: {refused:?}"
    );
    let findings = two_axes(&r.doc);
    assert!(
        !findings.is_empty(),
        "the shaft's wall and the collar's are two axes"
    );
    for f in &findings {
        assert!(mate_of(f).is_none(), "no copy takes an axis mate: {f}");
        let said = f.to_string();
        assert!(
            said.contains("read both cells' axes from one Axis") && !said.contains("mate"),
            "the finding keeps the general words: {said}"
        );
    }
}

/// **A copy placed by values alone is offered the plane mate, and the
/// mate proves the row**: a block standing on a slab by its typed
/// height, glued by a union and at rest in a `⊔`, and a block whose top
/// is typed flush with a resting block's. The mate is the placed copy's,
/// opposed where the faces rest on each other and the same way where
/// they line up.
///
/// Red if the finding names no mate, names another copy's, or the mate
/// made leaves the row unproven.
#[test]
fn a_copy_placed_by_values_is_offered_the_mate_that_proves_the_row() {
    for union in [true, false] {
        let mut r = Recorder::new();
        let floor = slab(&mut r, (-1.0, 3.0), 0.5);
        let block = slab(&mut r, (0.0, 1.0), 1.0);
        let copy = placed_in(
            &mut r,
            &floor.into(),
            block.into(),
            by_values([0.25, 0.0, 0.5], Formula::zero(Dimension::Angle)),
        );
        if union {
            unioned(&mut r, vec![floor.into(), copy.into()]);
        } else {
            assembled(&mut r, &[floor, copy]);
        }
        let findings = unproven(&r.doc);
        let rests: Vec<&CheckFinding> = findings
            .iter()
            .filter(|f| found(f).0.relation == Relation::SameOpposite)
            .collect();
        let [rest] = rests[..] else {
            panic!("union {union}: the block's base on the floor's top: {rests:?}")
        };
        let mate = mate_of(rest).unwrap_or_else(|| panic!("union {union}: names a mate: {rest}"));
        assert_eq!(
            (mate.placement, mate.kind, mate.sense),
            (copy, VarKind::Plane, Some(MateSense::Opposed)),
            "union {union}: the placed copy's base against the floor"
        );
        assert_eq!(settled(&r.doc, rest), Some(true), "union {union}: {rest}");
    }

    let mut r = Recorder::new();
    let floor = slab(&mut r, (-1.0, 3.0), 0.5);
    let (first, second) = (
        slab(&mut r, (0.0, 1.0), 1.0),
        slab(&mut r, (0.0, 1.0), 0.75),
    );
    let first_copy = placed_in(
        &mut r,
        &floor.into(),
        first.into(),
        resting(
            cap(first, first, CapEnd::Start),
            cap(floor, floor, CapEnd::End),
            0.0,
        ),
    );
    let second_copy = placed_in(
        &mut r,
        &floor.into(),
        second.into(),
        by_values([1.0, 0.0, 0.75], Formula::zero(Dimension::Angle)),
    );
    unioned(&mut r, vec![first_copy.into(), second_copy.into()]);
    let findings = unproven(&r.doc);
    let tops: Vec<&CheckFinding> = findings
        .iter()
        .filter(|f| {
            mate_of(f).is_some_and(|m| {
                m.sense == Some(MateSense::Same) && format!("{:?}", m.on).contains("Cap")
            })
        })
        .collect();
    let [top] = tops[..] else {
        panic!("the two tops: {findings:?}")
    };
    assert_eq!(
        mate_of(top).map(|m| m.placement),
        Some(second_copy),
        "the copy placed by values, not the one its rest fixes"
    );
    assert_eq!(settled(&r.doc, top), Some(true), "{top}");
    for f in &findings {
        assert!(
            mate_of(f).is_none_or(|m| m.placement == second_copy),
            "the resting copy takes no plane mate: {f}"
        );
    }
}

/// **A copy placed by values is offered an axis mate onto another's**:
/// the shaft and bearing's collar by values, onto the housing's axis,
/// which the shaft reads; and a shaft and a collar both placed by values,
/// the collar, placed later, onto the shaft's.
///
/// Red if either names no mate, or the mate made leaves the axes two.
#[test]
fn a_copy_placed_by_values_is_offered_the_axis_mate_that_makes_one_axis() {
    let mut r = Recorder::new();
    let housing = ring(&mut r, (0.5, 1.0), (0.0, 1.0));
    let shaft = ring(&mut r, (0.0, 0.5), (-2.0, 1.5));
    let collar = ring(&mut r, (0.5, 0.75), (0.0, 0.5));
    let quarter = Formula::turn_over(4).unwrap();
    let shaft_copy = placed_in(
        &mut r,
        &housing.body(),
        shaft.body(),
        by_values([0.0; 3], quarter),
    );
    let collar_copy = placed_in(
        &mut r,
        &housing.body(),
        collar.body(),
        by_values([0.0, -1.0, 0.0], Formula::zero(Dimension::Angle)),
    );
    unioned(&mut r, vec![shaft_copy.into(), collar_copy.into()]);
    let both = r.doc;
    let cd = crate::corpus::shaft_and_bearing::collar_by_values();
    for (scene, doc, copy) in [
        ("the collar alone by values", &cd.doc, None),
        ("both by values", &both, Some(collar_copy)),
    ] {
        let findings = two_axes(doc);
        let [f] = &findings[..] else {
            panic!("{scene}: the shaft's wall and the collar's: {findings:?}")
        };
        let mate = mate_of(f).unwrap_or_else(|| panic!("{scene}: names a mate: {f}"));
        assert_eq!((mate.kind, mate.sense), (VarKind::Axis, None), "{scene}");
        assert!(
            copy.is_none_or(|copy| copy == mate.placement),
            "{scene}: the copy placed later: {mate:?}"
        );
        assert_eq!(settled(doc, f), Some(true), "{scene}: {f}");
    }
}

/// A floor, a block and a pillar of equal typed height resting on it,
/// and a bridge mated onto the pillar's top, its underside level with
/// the block's top by the two heights alone, all four at rest in a `⊔`.
/// Answers the document, the block's extrude and the pillar's.
fn bridge() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    let floor = slab(&mut r, (-1.0, 5.0), 0.5);
    let (block, pillar) = (slab(&mut r, (0.0, 1.0), 1.0), slab(&mut r, (0.0, 1.0), 1.0));
    let span = slab(&mut r, (-2.0, 1.0), 0.5);
    let on_floor = |r: &mut Recorder, body: RecipeNodeId, x| {
        placed_in(
            r,
            &floor.into(),
            body.into(),
            resting(
                cap(body, body, CapEnd::Start),
                cap(floor, floor, CapEnd::End),
                x,
            ),
        )
    };
    let block_copy = on_floor(&mut r, block, 0.0);
    let pillar_copy = on_floor(&mut r, pillar, 2.0);
    let span_copy = placed_in(
        &mut r,
        &floor.into(),
        span.into(),
        resting(
            cap(span, span, CapEnd::Start),
            cap(pillar_copy, pillar, CapEnd::End),
            2.0,
        ),
    );
    assembled(&mut r, &[floor, block_copy, pillar_copy, span_copy]);
    (r.doc, block, pillar)
}

/// The variable the extrude `node` reads its height off.
fn height(doc: &ProfileDoc, node: RecipeNodeId) -> VarId {
    doc.slot(node, SlotId::Distance).expect("a height")
}

/// The finding of [`bridge`]'s one pair of faces against each other, the
/// bridge's underside on the block's top. The rows beside it are its side
/// walls, flush by their profiles.
fn underside(doc: &ProfileDoc) -> CheckFinding {
    let mut findings = unproven(doc);
    findings.retain(|f| found(f).0.relation == Relation::SameOpposite);
    let [_] = findings[..] else {
        panic!("the bridge's underside on the block's top: {findings:?}")
    };
    findings.remove(0)
}

/// **A row at rest between copies with no freedom left names one
/// variable**: the bridge's underside on the block's top, each copy's
/// tilt and height fixed by its rest, so neither takes a mate; their gap
/// is the difference of the two heights, so the finding names one for
/// both, and that edit proves the row.
///
/// Red if a row at rest is offered no variable edit, or a mate the
/// editor refuses.
#[test]
fn a_row_at_rest_between_mated_copies_names_one_variable() {
    let (doc, block, pillar) = bridge();
    let f = &underside(&doc);
    assert_eq!(
        *found(f).1,
        Recourse::OneVariable {
            from: height(&doc, pillar),
            to: height(&doc, block),
            to_named: false,
        },
        "{f}"
    );
    assert_eq!(settled(&doc, f), Some(true), "{f}");
}

/// **The variable edit is named only where one slot's edit leaves
/// nothing of the variable in the gap**: with the pillar's height read by
/// a second slot too, "the slot reading it" is no one edit, so the
/// finding names the block's slot; with the block's read twice as well,
/// it names no variable.
///
/// Red if the finding names a variable several slots read as the one to
/// leave.
#[test]
fn a_variable_two_slots_read_is_not_the_one_to_leave() {
    // A post beside the scene, its height the variable `var`, which its
    // second reader makes a name of.
    let read_twice = |doc: ProfileDoc, var: VarId, name: &str| {
        let (doc, _) = crate::fixture::step(
            doc,
            DocEdit::RenameVar {
                var: var.into(),
                name: Some(VarName::new(name).unwrap()),
            },
        );
        let (doc, profile) = crate::fixture::insert(
            doc,
            Node::Profile(desc(vec![vec![(9.0, 0.0), (9.5, 0.0), (9.5, 0.5)]])),
        );
        crate::fixture::insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: Formula::var(var, Dimension::Length),
            },
        )
        .0
    };
    let (doc, block, pillar) = bridge();
    let (block, pillar) = (height(&doc, block), height(&doc, pillar));
    let one = |doc: &ProfileDoc| {
        let f = &underside(doc);
        if let Some(settled) = settled(doc, f) {
            assert!(settled, "{f}");
        }
        found(f).1.clone()
    };
    let doc = read_twice(doc, pillar, "pillar");
    let doc = read_twice(doc, block, "block");
    assert_eq!(one(&doc), Recourse::OneConstruction, "both read twice");
    let (doc, _, _) = bridge();
    let doc = read_twice(doc, block, "block");
    let (doc, _) = crate::fixture::step(
        doc,
        DocEdit::RenameVar {
            var: pillar.into(),
            name: Some(VarName::new("pillar").unwrap()),
        },
    );
    assert_eq!(
        one(&doc),
        Recourse::OneVariable {
            from: pillar,
            to: block,
            to_named: true,
        },
        "the pillar's one slot"
    );
}

/// The corpus documents a finding names a particular edit in: how many
/// findings name a variable edit, and how many a mate. A document not
/// here is offered none.
const NAMED: [(&str, [usize; 2]); 5] = [
    ("axis_projection", [2, 0]),
    ("kitchen_sink", [0, 2]),
    ("blocks_on_one_floor", [1, 0]),
    ("revolves_on_one_axis", [0, 1]),
    ("shaft_and_bearing_collar_by_values", [0, 1]),
];

/// Corpus documents this law does not read: `cone_on_sphere`'s checks do
/// not run at `f64`, and the door's replay of the two dice costs minutes
/// each.
const NOT_READ: [&str; 3] = ["cone_on_sphere", "die", "die_composed_tour"];

/// How many tests the corpus is dealt over.
const PARTS: usize = 6;

/// **Every edit a finding of the corpus names, made, establishes what
/// the finding says is missing**, over the documents at an index
/// congruent to `part` mod [`PARTS`]: the corpus's checks cost minutes.
/// The scenes are not chosen for the edits, so a check that asks less
/// than the editor or the door does shows here.
fn the_corpus_edits_settle(part: usize) {
    let documents = crate::corpus::documents()
        .into_iter()
        .chain(crate::corpus::stage6_beside_the_registry());
    for (_, cd) in documents.enumerate().filter(|(i, _)| i % PARTS == part) {
        if NOT_READ.contains(&cd.name) {
            continue;
        }
        let mut named = [0usize; 2];
        let findings = unproven(&cd.doc);
        // One edit is made once, however many rows it settles.
        let mut made_once: Vec<(&Recourse, Vec<CheckFinding>)> = Vec::new();
        for f in &findings {
            let recourse = found(f).1;
            let at = match made_once.iter().position(|(r, _)| *r == recourse) {
                Some(at) => at,
                None => {
                    let Some(edited) = made(&cd.doc, recourse) else {
                        continue;
                    };
                    made_once.push((recourse, unproven(&edited)));
                    made_once.len() - 1
                }
            };
            named[usize::from(mate_of(f).is_some())] += 1;
            assert!(
                settles(f, &made_once[at].1),
                "{}: {}",
                cd.name,
                editor_core::Said(f, Speaker::of(&cd.doc)).sentence()
            );
        }
        let want = NAMED
            .iter()
            .find(|(name, _)| *name == cd.name)
            .map_or([0; 2], |(_, want)| *want);
        assert_eq!(
            named, want,
            "{}: the findings naming a variable edit, and a mate",
            cd.name
        );
    }
}

/// The first deal of [`the_corpus_edits_settle`].
///
/// Red if a finding names an edit that does not settle it, or a document
/// is offered more or fewer than [`NAMED`] holds.
#[test]
fn every_edit_the_corpus_is_offered_settles_its_finding_part_0() {
    the_corpus_edits_settle(0);
}

/// The second deal.
#[test]
fn every_edit_the_corpus_is_offered_settles_its_finding_part_1() {
    the_corpus_edits_settle(1);
}

/// The third deal.
#[test]
fn every_edit_the_corpus_is_offered_settles_its_finding_part_2() {
    the_corpus_edits_settle(2);
}

/// The fourth deal.
#[test]
fn every_edit_the_corpus_is_offered_settles_its_finding_part_3() {
    the_corpus_edits_settle(3);
}

/// The fifth deal.
#[test]
fn every_edit_the_corpus_is_offered_settles_its_finding_part_4() {
    the_corpus_edits_settle(4);
}

/// The sixth deal.
#[test]
fn every_edit_the_corpus_is_offered_settles_its_finding_part_5() {
    the_corpus_edits_settle(5);
}
