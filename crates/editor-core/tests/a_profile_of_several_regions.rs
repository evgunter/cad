//! **A word is one profile, and each letter's cap is its own**
//! (`crates/profile/README.md`, V3; `names/README.md`, "The caps of a
//! region").
//!
//! The word is three plain letters, an I, an L and an O, whose O is a
//! ring: four loops, three regions. Areas are sums of rectangles, so
//! every volume is closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/editor-core/src/edit.rs",
    "crates/editor-core/src/program.rs",
    "crates/editor-core/src/eval/",
    "crates/editor-core/src/names/",
    "crates/editor-core/src/persist/",
    "crates/editor-core/tests/corpus/",
    "crates/editor-core/tests/fixture/",
    "crates/profile/src/validate.rs",
    "crates/sweep/src/extrude.rs",
];

use std::collections::BTreeSet;

use crate::corpus;
use crate::fixture;

use editor_core::test_support::cap_role;
use editor_core::{
    Applied, CapEnd, DocEdit, EntityKind, EvalOptions, Formula, LoopEntry, LoopProgram,
    Maintenance, MeridianEnd, Node, NodeErrorKind, PersistError, ProfileDoc, ProfileProgram,
    ProgramStep, RecipeNodeId, RegionRef, RoleSeg, StableName, StepId, apply, load, save,
};
use fixture::{fname, insert, len, table, tol};

type Outline = Vec<(f64, f64)>;

fn rect(x: (f64, f64), y: (f64, f64)) -> Outline {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// The letter I, of area 1.
fn letter_i() -> Outline {
    rect((0.0, 0.5), (0.0, 2.0))
}

/// The letter L, of area 1.25.
fn letter_l() -> Outline {
    vec![
        (1.0, 0.0),
        (2.0, 0.0),
        (2.0, 0.5),
        (1.5, 0.5),
        (1.5, 2.0),
        (1.0, 2.0),
    ]
}

/// The letter O, a ring of area 3 − 0.5.
fn letter_o() -> [Outline; 2] {
    [rect((3.0, 4.5), (0.0, 2.0)), rect((3.5, 4.0), (0.5, 1.5))]
}

const WORD_AREA: f64 = 1.0 + 1.25 + 2.5;

fn word_loops() -> Vec<Outline> {
    let [o, hole] = letter_o();
    vec![letter_i(), letter_l(), o, hole]
}

fn word(label: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    extruded(ProfileDoc::empty_derived(label, tol()), word_loops(), 1.0)
}

fn extruded(
    doc: ProfileDoc,
    loops: Vec<Outline>,
    depth: f64,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(fixture::desc(loops)));
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(depth),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, extrude)
}

fn programs(loops: Vec<Outline>) -> Vec<LoopEntry<Formula>> {
    fixture::desc(loops).loops
}

fn ids(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<Vec<StepId>> {
    match doc.node(profile) {
        Some(Node::Profile(p)) => p.ids.clone(),
        other => panic!("a profile, got {other:?}"),
    }
}

fn kept(loops: &[Vec<StepId>]) -> Vec<Vec<Option<StepId>>> {
    loops
        .iter()
        .map(|lp| lp.iter().copied().map(Some).collect())
        .collect()
}

fn reshaped(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    loops: Vec<LoopEntry<Formula>>,
    ids: Vec<Vec<Option<StepId>>>,
) -> Applied<ProfileProgram> {
    apply(
        doc,
        &DocEdit::SetProgram {
            node,
            loops,
            ids,
            fresh: Vec::new(),
        },
        tol(),
    )
    .expect("the reshaping is accepted")
}

/// The end cap over the region the step `opener` opens.
fn cap_over(extrude: RecipeNodeId, end: CapEnd, opener: StepId) -> StableName {
    fname(
        extrude,
        RoleSeg::Cap(
            end,
            RegionRef::Drawn {
                step: opener,
                member: Vec::new(),
            },
        ),
    )
}

fn names(doc: &ProfileDoc, node: RecipeNodeId) -> BTreeSet<StableName> {
    let ev = fixture::run(doc, &EvalOptions::default());
    let bad = corpus::failures(&ev);
    assert!(bad.is_empty(), "the document evaluates: {bad:?}");
    table(&ev, node).iter().map(|(n, _)| n.clone()).collect()
}

fn caps(names: &BTreeSet<StableName>) -> BTreeSet<StableName> {
    names
        .iter()
        .filter(|n| n.kind == EntityKind::Face && matches!(n.path[..], [RoleSeg::Cap(..)]))
        .cloned()
        .collect()
}

fn volume(doc: &ProfileDoc, node: RecipeNodeId) -> f64 {
    let ev = fixture::run(doc, &EvalOptions::default());
    let bad = corpus::failures(&ev);
    assert!(bad.is_empty(), "the document evaluates: {bad:?}");
    let body = topo::Body::clone(&(corpus::body_of(&ev, node)));
    topo::test_support::pinned_volume(
        "closed-form mass properties",
        &topo::test_support::finished("the measured body", body, tol()),
        tol(),
    )
    .volume
}

/// The least x of the face `name` denotes: which letter it is on.
fn left_edge(doc: &ProfileDoc, node: RecipeNodeId, name: &StableName) -> f64 {
    let ev = fixture::run(doc, &EvalOptions::default());
    let body = corpus::body_of(&ev, node);
    fixture::face_vertices(&body, fixture::face_of(table(&ev, node), "cap", name))
        .into_iter()
        .map(|v| fixture::point(&body, v).x)
        .fold(f64::INFINITY, f64::min)
}

/// **A word sketched once is extruded once and subtracted once**: the
/// extrude is one body of a solid per letter, and one subtract engraves
/// them all.
#[test]
fn a_word_of_three_letters_is_one_sketch_one_extrude_and_one_subtract() {
    let (doc, _, tool) = word("word-engraved");
    assert!((volume(&doc, tool) - WORD_AREA).abs() < 1e-12);
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert_eq!(corpus::body_of(&ev, tool).solids().count(), 3);

    let (doc, _, plate) = extruded(doc, vec![rect((-1.0, 5.5), (-1.0, 3.0))], 1.25);
    let (doc, tool) = fixture::slid(doc, plate, tool, [0.0, 0.0, 0.25]);
    let (doc, engraved) = insert(
        doc,
        Node::Subtract {
            from: plate.into(),
            tool: tool.into(),
        },
    );
    let want = 6.5 * 4.0 * 1.25 - WORD_AREA;
    assert!((volume(&doc, engraved) - want).abs() < 1e-11);
}

/// Each region's two caps are named by the step that opens its outer
/// loop, and each names that letter's face.
#[test]
fn a_cap_is_named_by_the_step_that_opens_its_region() {
    let (doc, profile, extrude) = word("word-caps");
    let ids = ids(&doc, profile);
    let want: BTreeSet<_> = [0, 1, 2]
        .into_iter()
        .flat_map(|l| [CapEnd::Start, CapEnd::End].map(|end| cap_over(extrude, end, ids[l][0])))
        .collect();
    assert_eq!(
        caps(&names(&doc, extrude)),
        want,
        "six caps, and none over the O's hole"
    );
    for (l, x) in [(0, 0.0), (1, 1.0), (2, 3.0)] {
        let at = left_edge(&doc, extrude, &cap_over(extrude, CapEnd::End, ids[l][0]));
        assert!((at - x).abs() < 1e-12, "loop {l}'s cap starts at {at}");
    }
    assert_eq!(
        cap_role(&doc, extrude, CapEnd::End),
        cap_over(extrude, CapEnd::End, ids[0][0]).path[0]
    );
}

/// **Adding a letter renames no other letter's faces**, wherever the new
/// one is written.
#[test]
fn adding_a_letter_renames_nothing() {
    let (doc, profile, extrude) = word("word-letter-added");
    let before = names(&doc, extrude);
    let old = ids(&doc, profile);
    for at in 0..=old.len() {
        let mut loops = word_loops();
        loops.insert(at, rect((-2.0, -1.0), (0.0, 2.0)));
        let mut keep = kept(&old);
        keep.insert(at, vec![None; old[0].len()]);
        let applied = reshaped(&doc, profile, programs(loops), keep);
        assert!(stranded(&applied).is_empty(), "{:?}", applied.maintenance);
        let after = names(&applied.doc, extrude);
        assert!(
            before.is_subset(&after),
            "written {at}: {:?}",
            before.difference(&after).collect::<Vec<_>>()
        );
        assert_eq!(caps(&after).len(), 8);
    }
}

/// **The order the letters are written in names nothing**: swapping any
/// two loops leaves the set of names, and what each cap names, as it
/// was.
#[test]
fn swapping_two_letters_changes_no_name() {
    let (doc, profile, extrude) = word("word-letters-swapped");
    let before = names(&doc, extrude);
    let old = ids(&doc, profile);
    let l_cap = cap_over(extrude, CapEnd::End, old[1][0]);
    for (a, b) in [(0, 1), (0, 2), (1, 2), (2, 3), (0, 3)] {
        let mut loops = word_loops();
        loops.swap(a, b);
        let mut keep = kept(&old);
        keep.swap(a, b);
        let applied = reshaped(&doc, profile, programs(loops), keep);
        assert!(stranded(&applied).is_empty(), "{:?}", applied.maintenance);
        assert_eq!(names(&applied.doc, extrude), before, "loops {a} and {b}");
        assert!((left_edge(&applied.doc, extrude, &l_cap) - 1.0).abs() < 1e-12);
    }
}

/// A shell open at `face`, a holder of its name.
fn holding(doc: ProfileDoc, at: RecipeNodeId, face: &StableName) -> ProfileDoc {
    insert(doc, Node::shell(at, len(0.01), vec![face.clone()])).0
}

fn stranded(applied: &Applied<ProfileProgram>) -> Vec<String> {
    applied
        .maintenance
        .iter()
        .filter_map(|m| match m {
            Maintenance::Strand { took, .. } | Maintenance::StrandedSelection { took, .. } => {
                Some(format!("{took:?}"))
            }
            _ => None,
        })
        .collect()
}

/// **A letter whose opening step is replaced gives its cap a new name**,
/// and the old one is stranded and never comes to mean another letter.
#[test]
fn replacing_the_step_that_opens_a_region_renames_its_cap_alone() {
    let (doc, profile, extrude) = word("word-opener-replaced");
    let old = ids(&doc, profile);
    let gone = cap_over(extrude, CapEnd::End, old[1][0]);
    let before = caps(&names(&doc, extrude));
    let mut keep = kept(&old);
    keep[1][0] = None;
    let held = holding(doc.clone(), extrude, &gone);
    assert_eq!(
        stranded(&reshaped(
            &held,
            profile,
            programs(word_loops()),
            keep.clone()
        )),
        ["Step"]
    );
    let applied = reshaped(&doc, profile, programs(word_loops()), keep);
    let after = caps(&names(&applied.doc, extrude));
    assert!(!after.contains(&gone));
    assert_eq!(
        before.intersection(&after).count(),
        4,
        "the I's and the O's"
    );
    let new = cap_over(extrude, CapEnd::End, ids(&applied.doc, profile)[1][0]);
    assert!(after.contains(&new));
}

/// **A loop whose first step is kept and written second** has another
/// step open it, so its cap takes that step's name.
#[test]
fn a_step_inserted_before_the_opening_one_renames_the_cap() {
    let (doc, profile, extrude) = extruded(
        ProfileDoc::empty_derived("region-opener-moved", tol()),
        vec![letter_i()],
        1.0,
    );
    let old = ids(&doc, profile);
    let gone = cap_over(extrude, CapEnd::End, old[0][0]);
    let mut steps = old[0].iter().copied().map(Some).collect::<Vec<_>>();
    steps.rotate_right(1);
    let mut corners = letter_i();
    corners.rotate_right(1);
    let held = holding(doc, extrude, &gone);
    let program = programs(vec![corners]);
    match apply(
        &held,
        &DocEdit::SetProgram {
            node: profile,
            loops: program,
            ids: vec![steps],
            fresh: Vec::new(),
        },
        tol(),
    ) {
        Ok(applied) => {
            assert!(
                stranded(&applied).iter().all(|t| t == "Region") && !stranded(&applied).is_empty(),
                "{:?}",
                applied.maintenance
            );
        }
        Err(e) => panic!("the rotation is accepted: {e}"),
    }
}

/// **A loop drawn round a region makes its loop a hole**, and the cap is
/// the new loop's: the old name vanishes.
#[test]
fn a_loop_drawn_round_a_region_takes_the_cap() {
    let (doc, profile, extrude) = word("word-letter-ringed");
    let old = ids(&doc, profile);
    let mut loops = word_loops();
    loops.push(rect((-0.5, 0.75), (-0.5, 2.5)));
    let mut keep = kept(&old);
    keep.push(vec![None; old[0].len()]);
    let applied = reshaped(&doc, profile, programs(loops), keep);
    let after = caps(&names(&applied.doc, extrude));
    let new = ids(&applied.doc, profile);
    assert!(!after.contains(&cap_over(extrude, CapEnd::End, old[0][0])));
    for opener in [old[1][0], old[2][0], new[4][0]] {
        assert!(after.contains(&cap_over(extrude, CapEnd::End, opener)));
    }
    assert_eq!(after.len(), 6);
}

/// A document written before a cap held its region refuses typed, and
/// says to regenerate it.
#[test]
fn a_document_whose_cap_names_no_region_refuses_typed() {
    let (doc, _, extrude) = word("word-old-file");
    let cap = fname(extrude, cap_role(&doc, extrude, CapEnd::End));
    let text = save(&holding(doc, extrude, &cap), tol()).expect("saves");
    let (header, body) = text.split_once('\n').expect("an id line, then the body");
    let compact = serde_json::from_str::<serde_json::Value>(body)
        .expect("the body is JSON")
        .to_string();
    let new = serde_json::to_value(&cap.path[0]).unwrap().to_string();
    assert!(compact.contains(&new), "the shell spells the cap {new}");
    let old = format!("{header}\n{}\n", compact.replace(&new, r#"{"Cap":"End"}"#));
    match load(&old, tol()) {
        Err(e @ PersistError::Unreadable { .. }) => assert!(
            e.to_string().contains(editor_core::REGENERATE_RECOURSE),
            "{e}"
        ),
        other => panic!("an old cap refuses Unreadable, got {other:?}"),
    }
}

/// The faces of `role` in `node`'s table, each with the least x of its
/// corners.
fn capped(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    role: impl Fn(&RoleSeg) -> bool,
) -> Vec<(StableName, f64)> {
    names(doc, node)
        .into_iter()
        .filter(|n| n.kind == EntityKind::Face && matches!(&n.path[..], [seg] if role(seg)))
        .map(|n| {
            let at = left_edge(doc, node, &n);
            (n, at)
        })
        .collect()
}

/// `Node::Revolve` of `profile` about `y`, by `angle`.
fn turned(doc: ProfileDoc, profile: RecipeNodeId, angle: f64) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: editor_core::Pose2Def::moved(
                editor_core::SketchAxis::X,
                [len(0.0), len(0.0)],
                fixture::ang(core::f64::consts::FRAC_PI_2),
            )
            .into(),
            angle: fixture::ang(angle),
        },
    )
}

/// **A document revolves a word**: one solid per letter, and each
/// letter's two caps, over the I, the L and the O and none over the O's
/// hole, named by its opening step.
#[test]
fn a_revolved_word_names_each_letters_caps() {
    let doc = ProfileDoc::empty_derived("word-revolved", tol());
    let shifted = word_loops()
        .into_iter()
        .map(|lp| lp.into_iter().map(|(x, y)| (x + 1.0, y)).collect())
        .collect();
    let (doc, profile) = insert(doc, Node::Profile(fixture::desc(shifted)));
    let (doc, revolve) = turned(doc, profile, 0.5);
    let ids = ids(&doc, profile);
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert_eq!(corpus::body_of(&ev, revolve).solids().count(), 3);
    for end in [MeridianEnd::Start, MeridianEnd::End] {
        // The start caps stand in the sketch, the end caps a turn on.
        let nearer = if end == MeridianEnd::Start {
            1.0
        } else {
            0.5_f64.cos()
        };
        for (l, x) in [(0, 1.0), (1, 2.0), (2, 4.0)] {
            let want = RegionRef::Drawn {
                step: ids[l][0],
                member: Vec::new(),
            };
            let of = capped(
                &doc,
                revolve,
                |seg| matches!(seg, RoleSeg::RevolveCap(e, r) if *e == end && *r == want),
            );
            let [(_, at)] = of[..] else {
                panic!("one {end:?} cap over loop {l}: {of:?}")
            };
            assert!((at - x * nearer).abs() < 1e-12, "loop {l}, {end:?}: {at}");
        }
    }
    let all = capped(&doc, revolve, |seg| matches!(seg, RoleSeg::RevolveCap(..)));
    assert_eq!(all.len(), 6);
}

/// `profile` swept along a line of length 2.
fn along_a_line(doc: ProfileDoc, profile: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let (doc, path) = insert(
        doc,
        Node::Path(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::At(fixture::len2([0.0, 0.0])),
                    ProgramStep::Angle(fixture::ang(0.0)),
                    ProgramStep::Line(len(2.0)),
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Sweep {
            profile: profile.into(),
            path: path.into(),
            heading: fixture::ang(0.0),
        },
    )
}

/// **A path sweep's two caps of one letter are its start and its end**:
/// the start in the sketch, the end where the path stops.
#[test]
fn a_swept_words_caps_are_named_at_their_ends() {
    let doc = ProfileDoc::empty_derived("word-path-swept", tol());
    let (doc, profile) = insert(doc, Node::Profile(fixture::desc(word_loops())));
    let (doc, sweep) = along_a_line(doc, profile);
    let ids = ids(&doc, profile);
    let ev = fixture::run(&doc, &EvalOptions::default());
    let body = corpus::body_of(&ev, sweep);
    assert_eq!(caps(&names(&doc, sweep)).len(), 6);
    for (l, x) in [(0, 0.0), (1, 1.0), (2, 3.0)] {
        for (end, z) in [(CapEnd::Start, 0.0), (CapEnd::End, 2.0)] {
            let name = cap_over(sweep, end, ids[l][0]);
            let at: Vec<_> =
                fixture::face_vertices(&body, fixture::face_of(table(&ev, sweep), "cap", &name))
                    .into_iter()
                    .map(|v| fixture::point(&body, v))
                    .collect();
            assert!(
                at.iter().all(|p| (p.z - z).abs() < 1e-12),
                "{end:?}: {at:?}"
            );
            let left = at.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
            assert!((left - x).abs() < 1e-12, "loop {l}, {end:?}: {left}");
        }
    }
}

/// `each k { circle((3k, 0), 1) }` for `k` of three, extruded 1: three
/// discs side by side and no plate round them.
fn discs() -> (ProfileDoc, RecipeNodeId, editor_core::VarId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("discs-in-a-row", tol());
    let (doc, k) = fixture::index_of(doc, "k", Formula::count(3), None);
    let across = Formula::mul(len(3.0), fixture::scalar_of(k)).unwrap();
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopEntry::Each {
                index: Formula::var(k, editor_core::Dimension::Count),
                body: LoopProgram::Circle {
                    centre: [across, len(0.0)],
                    radius: len(1.0),
                },
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, k, extrude)
}

/// **A block's copies are regions of their own**: one step opens every
/// disc, and each cap is told by its member, in the name and in its
/// words.
#[test]
fn a_blocks_regions_are_named_and_said_by_member() {
    let (doc, profile, k, extrude) = discs();
    assert!((volume(&doc, extrude) - 3.0 * core::f64::consts::PI).abs() < 1e-9);
    let step = ids(&doc, profile)[0][0];
    let want: BTreeSet<_> = (0..3)
        .flat_map(|at| {
            [CapEnd::Start, CapEnd::End].map(|end| {
                fname(
                    extrude,
                    RoleSeg::Cap(
                        end,
                        RegionRef::Drawn {
                            step,
                            member: vec![(k, at)],
                        },
                    ),
                )
            })
        })
        .collect();
    let all = caps(&names(&doc, extrude));
    assert_eq!(all, want);
    let said: BTreeSet<String> = all
        .iter()
        .map(|n| editor_core::test_support::said_text(&doc.spoken_name(n)))
        .collect();
    assert_eq!(said.len(), 6, "no two caps are said alike: {said:?}");
    for at in 0..3 {
        let over = format!("over member {at}'s loop 0");
        let of = said.iter().filter(|s| s.contains(&over)).count();
        assert_eq!(of, 2, "{over}: {said:?}");
    }
}

/// A plate from the origin and a smaller block whose left side is at the
/// variable `x`, extruded 1.
fn block_at_a_variable(x: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("region-moved-by-value", tol());
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: editor_core::VarName::new("x").unwrap(),
            def: editor_core::VarDecl::Free(editor_core::FreeVar::continuous(
                editor_core::Dimension::Length,
                x,
            )),
        },
    );
    let at = doc.var_named("x").expect("declared");
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::rectangle(0.0, 0.0, 4.0, 4.0).unwrap().into(),
                LoopProgram::Rectangle {
                    centre: [Formula::var(at, editor_core::Dimension::Length), len(0.0)],
                    width: len(1.0),
                    height: len(1.0),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, extrude)
}

/// **A value edit that moves a loop into another takes its cap**: the
/// loop is a hole there, at odd depth, and moved out again it has the
/// cap by the same name.
#[test]
fn a_loop_moved_into_another_by_a_value_loses_its_cap() {
    let (doc, profile, extrude) = block_at_a_variable(6.0);
    let ids = ids(&doc, profile);
    let [plate, block] = [0, 1]
        .map(|l: usize| [CapEnd::Start, CapEnd::End].map(|end| cap_over(extrude, end, ids[l][0])));
    let both: BTreeSet<_> = [plate.clone(), block].concat().into_iter().collect();
    assert_eq!(caps(&names(&doc, extrude)), both);
    let x = doc.var_named("x").expect("declared");
    let moved = |to: f64| {
        fixture::step(
            doc.clone(),
            DocEdit::SetVarValue {
                var: x.into(),
                value: editor_core::FreeValue::Continuous(to),
            },
        )
        .0
    };
    assert_eq!(
        caps(&names(&moved(0.5), extrude)),
        plate.into_iter().collect(),
        "inside the plate it is a hole"
    );
    assert_eq!(caps(&names(&moved(-6.0), extrude)), both);
}

/// **An island whose hole is deleted loses its cap**: it is a hole in
/// the frame then.
#[test]
fn deleting_the_hole_round_an_island_takes_the_islands_cap() {
    let frame = [
        rect((0.0, 6.0), (0.0, 6.0)),
        rect((1.0, 5.0), (1.0, 5.0)),
        rect((2.0, 4.0), (2.0, 4.0)),
    ];
    let (doc, profile, extrude) = extruded(
        ProfileDoc::empty_derived("region-island-freed", tol()),
        frame.to_vec(),
        1.0,
    );
    let old = ids(&doc, profile);
    let over = |l: usize| cap_over(extrude, CapEnd::End, old[l][0]);
    let before = caps(&names(&doc, extrude));
    assert_eq!(before.len(), 4);
    assert!(before.contains(&over(2)));
    let mut keep = kept(&old);
    keep.remove(1);
    let left = programs(vec![frame[0].clone(), frame[2].clone()]);
    let applied = reshaped(&doc, profile, left, keep);
    let after = caps(&names(&applied.doc, extrude));
    assert_eq!(after.len(), 2);
    assert!(after.contains(&over(0)) && !after.contains(&over(2)));
}

/// **A sweep's refusal names a loop as the document writes it**. The
/// kernel counts region by region, so a loop written before another's
/// hole is later in its count: here the block, written second, is its
/// loop 2.
#[test]
fn a_refusal_counts_the_loops_as_written() {
    let plate = rect((1.0, 9.0), (0.0, 4.0));
    let hole = rect((2.0, 3.0), (1.0, 2.0));
    let across = rect((-3.0, -1.0), (0.0, 1.0));
    let doc = ProfileDoc::empty_derived("refusal-as-written", tol());
    let (doc, profile) = insert(doc, Node::Profile(fixture::desc(vec![plate, across, hole])));
    let (doc, revolve) = turned(doc, profile, 0.5);
    let ev = fixture::run(&doc, &EvalOptions::default());
    match fixture::own_failure(&ev, revolve).map(|e| &e.kind) {
        Some(NodeErrorKind::Revolve(sweep::RevolveError::VertexCrossesAxis {
            loop_index: 1,
            ..
        })) => {}
        other => panic!("the block written second is across the axis: {other:?}"),
    }
}

/// An ellipse arc has no wall yet, so each sweep refuses one: a word
/// whose second written loop is an ellipse.
#[test]
fn every_sweep_counts_an_unbuilt_loop_as_written() {
    let mut loops = programs(vec![
        rect((1.0, 9.0), (0.0, 4.0)),
        rect((2.0, 3.0), (1.0, 2.0)),
    ]);
    loops.insert(
        1,
        LoopProgram::Ellipse {
            centre: fixture::len2([14.0, 1.0]),
            along: [fixture::scl(1.0), fixture::scl(0.0)],
            a: len(2.0),
            b: len(1.0),
        }
        .into(),
    );
    let doc = ProfileDoc::empty_derived("unbuilt-as-written", tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, revolve) = turned(doc, profile, 0.5);
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, sweep) = along_a_line(doc, profile);
    let ev = fixture::run(&doc, &EvalOptions::default());
    match fixture::own_failure(&ev, sweep).map(|e| &e.kind) {
        Some(NodeErrorKind::PathSweep(editor_core::PathSweepRefusal::Build { source, .. })) => {
            assert!(
                matches!(
                    &**source,
                    sweep::PathSweepError::Section {
                        source: sweep::ExtrudeError::EllipseUnbuilt { loop_index: 1, .. }
                    } | sweep::PathSweepError::Line {
                        source: sweep::ExtrudeError::EllipseUnbuilt { loop_index: 1, .. },
                        ..
                    }
                ),
                "the ellipse is written second: {source:?}"
            );
        }
        other => panic!("the ellipse is written second: {other:?} {:?} {:?}", ev.usable(sweep).err(), ev.node_error(sweep)),
    }
    for node in [revolve, extrude] {
        match fixture::own_failure(&ev, node).map(|e| &e.kind) {
            Some(
                NodeErrorKind::Revolve(sweep::RevolveError::EllipseUnbuilt {
                    loop_index: 1, ..
                })
                | NodeErrorKind::Extrude(sweep::ExtrudeError::EllipseUnbuilt {
                    loop_index: 1, ..
                }),
            ) => {}
            other => panic!("the ellipse is written second: {other:?}"),
        }
    }
}

/// **A loft counts them so too**: a square hole that a triangle meets at
/// the middle section has walls that come to a corner there, which a skin
/// of degree 2 does not build. The hole is written before the outer loop,
/// which the kernel counts first.
#[test]
fn a_lofts_refusal_counts_the_loops_as_written() {
    let square = rect((-1.0, 1.0), (-1.0, 1.0));
    let triangle = vec![(-1.0, -1.0), (1.0, -1.0), (0.0, 1.0)];
    let outer = rect((-5.0, 5.0), (-3.0, 3.0));
    let doc = ProfileDoc::empty_derived("loft-as-written", tol());
    let section = |doc, hole| insert(doc, Node::Profile(fixture::desc(vec![hole, outer.clone()])));
    let (doc, first) = section(doc, square.clone());
    let (doc, middle) = section(doc, triangle);
    let (doc, last) = section(doc, square);
    let raised = |profile: RecipeNodeId, by| editor_core::LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![editor_core::StationMove::Slide {
            along: editor_core::Axis3::Z,
            by: len(by),
        }],
    };
    let (doc, loft) = insert(
        doc,
        Node::Loft {
            first: first.into(),
            first_id: None,
            then: vec![raised(middle, 1.0), raised(last, 2.0)],
            matching: editor_core::LoftMatch::Wrap,
            v_degree: Formula::count(2),
        },
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    match fixture::own_failure(&ev, loft).map(|e| &e.kind) {
        Some(NodeErrorKind::Skin { error, .. }) => assert!(
            matches!(**error, sweep::SkinError::CornerRimDegree { loop_index: 0, .. }),
            "the hole is written first: {error:?}"
        ),
        other => panic!(
            "the hole's walls come to a corner: {other:?} {:?}",
            ev.usable(loft).err()
        ),
    }
}
