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
    Applied, CapEnd, DocEdit, EntityKind, EvalOptions, Formula, LoopProgram, Maintenance, Node,
    PersistError, ProfileDoc, ProfileProgram, RecipeNodeId, RegionRef, RoleSeg, StableName, StepId,
    apply, load, save,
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

fn programs(loops: Vec<Outline>) -> Vec<LoopProgram<Formula>> {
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
    loops: Vec<LoopProgram<Formula>>,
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
