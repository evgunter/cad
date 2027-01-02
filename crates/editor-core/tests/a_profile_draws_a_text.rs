//! **A text is one entry of a profile, and each of its letters is named by
//! the character it is of** (DESIGN `[variables.text]`;
//! `names/README.md`, N1).
//!
//! The areas are the font's own outlines', added up here from what the
//! reader answers, so no volume below is read off the body it is held to.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/editor-core/src/edit.rs",
    "crates/editor-core/src/letters.rs",
    "crates/editor-core/src/program.rs",
    "crates/editor-core/src/refactor.rs",
    "crates/editor-core/src/eval/",
    "crates/editor-core/src/names/",
    "crates/editor-core/tests/corpus/",
    "crates/editor-core/tests/fixture/",
    "crates/text-outlines/",
];

use std::collections::BTreeSet;

use crate::corpus;
use crate::fixture;

use editor_core::{
    Applied, CapEnd, CharId, DocEdit, EntityKind, EvalOptions, Font, Formula, LetterFault,
    LetterRef, LoopEntry, Maintenance, Node, NodeErrorKind, Operand, ProfileDoc, ProfileEdgeRef,
    ProfileProgram, RecipeNodeId, RegionRef, RoleSeg, StableName, TextAcross, TextAlong,
    TextAnchor, TextEntry, TextFault, VarDecl, VarDef, VarName, apply, load, save,
};
use fixture::{insert, len, scl, table, tol};
use text_outlines::Segment;

/// The height of a capital in the rows below.
const HEIGHT: f64 = 0.007;

fn n(name: &'static str) -> VarName {
    VarName::from_static(name)
}

fn step(doc: &ProfileDoc, edit: &DocEdit<ProfileProgram>) -> Applied<ProfileProgram> {
    apply(doc, edit, tol()).expect("the edit is accepted")
}

/// A document whose variables `word` and `font` are `chars` and the font
/// that ships with the program.
fn worded(label: &str, chars: &str) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived(label, tol());
    [
        ("word", VarDecl::text(chars)),
        ("font", VarDecl::Font(Font::straight())),
    ]
    .into_iter()
    .fold(doc, |doc, (name, def)| {
        step(&doc, &DocEdit::DeclareVar { name: n(name), def }).doc
    })
}

/// The entry that writes `word` in `font`, from the origin along x.
fn entry() -> TextEntry<Formula> {
    TextEntry {
        text: Operand::Name(n("word")),
        font: Operand::Name(n("font")),
        height: len(HEIGHT),
        at: [len(0.0), len(0.0)],
        along: [scl(1.0), scl(0.0)],
        anchor: TextAnchor::default(),
    }
}

fn program(loops: Vec<LoopEntry<Formula>>) -> ProfileProgram<Formula> {
    ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    }
}

fn extruded(
    doc: ProfileDoc,
    loops: Vec<LoopEntry<Formula>>,
    depth: f64,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(program(loops)));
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

/// `word` raised by `depth`.
fn raised(label: &str, chars: &str, depth: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    extruded(worded(label, chars), vec![LoopEntry::Text(entry())], depth)
}

fn plate(x: (f64, f64), y: (f64, f64)) -> Vec<LoopEntry<Formula>> {
    fixture::desc(vec![vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]]).loops
}

fn rewritten(doc: &ProfileDoc, chars: &str) -> Applied<ProfileProgram> {
    step(
        doc,
        &DocEdit::DefineVar {
            var: doc.var_named("word").expect("declared").into(),
            def: VarDecl::text(chars),
            fresh: Vec::new(),
        },
    )
}

fn ids(doc: &ProfileDoc) -> Vec<CharId> {
    let var = doc.var_named("word").expect("declared");
    let text = doc.var(var).and_then(|var| var.def().text());
    text.expect("a text").ids().to_vec()
}

/// The area that `chars` covers at [`HEIGHT`], and how far it runs along
/// the line: the reader's answer, by the shoelace formula. The font's
/// outlines do not overlap, and a hole runs the other way.
fn drawn(chars: &str) -> (f64, f64) {
    let font = Font::straight();
    let line = text_outlines::outlines(font.reader, font.file.bytes(), chars).expect("reads");
    let scale = HEIGHT / line.capital_height.expect("a height");
    let twice: f64 = (line.glyphs.iter().flat_map(|glyph| &glyph.contours))
        .map(|contour| {
            let mut at = contour.start;
            let mut twice = 0.0;
            for segment in &contour.segments {
                let &Segment::Line(to) = segment else {
                    panic!("the font is of straight lines")
                };
                twice += at[0] * to[1] - at[1] * to[0];
                at = to;
            }
            twice
        })
        .sum();
    let advance: f64 = line.glyphs.iter().map(|glyph| glyph.advance[0]).sum();
    (twice.abs() / 2.0 * scale * scale, advance * scale)
}

fn volume(doc: &ProfileDoc, node: RecipeNodeId) -> f64 {
    let ev = fixture::run(doc, &EvalOptions::default());
    let bad = corpus::failures(&ev);
    assert!(bad.is_empty(), "the document evaluates: {bad:?}");
    let body = topo::Body::clone(&(corpus::body_of(&ev, node)));
    topo::test_support::pinned_volume(
        "the font's own areas",
        &topo::test_support::finished("the measured body", body, tol()),
        tol(),
    )
    .volume
}

fn near(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs(),
        "got {got:e}, want {want:e}"
    );
}

fn names(doc: &ProfileDoc, node: RecipeNodeId) -> BTreeSet<StableName> {
    let ev = fixture::run(doc, &EvalOptions::default());
    let bad = corpus::failures(&ev);
    assert!(bad.is_empty(), "the document evaluates: {bad:?}");
    table(&ev, node).iter().map(|(n, _)| n.clone()).collect()
}

/// The letter that `name` is of, where it is a cap's or a wall's.
fn letter_of(name: &StableName) -> Option<&LetterRef> {
    match &name.path[..] {
        [RoleSeg::Cap(_, RegionRef::Letter { letter, .. })] => Some(letter),
        [RoleSeg::Lateral(run)] => match run.pieces() {
            [ProfileEdgeRef::Letter { letter, .. }] => Some(letter),
            _ => None,
        },
        _ => None,
    }
}

/// The faces of `names` that are of the character `id`.
fn faces_of(names: &BTreeSet<StableName>, id: CharId) -> BTreeSet<StableName> {
    (names.iter())
        .filter(|name| name.kind == EntityKind::Face)
        .filter(|name| letter_of(name).is_some_and(|letter| letter.chars == [id]))
        .cloned()
        .collect()
}

/// The box around `node`'s body in the plane of the profile.
fn spans(doc: &ProfileDoc, node: RecipeNodeId) -> [[f64; 2]; 2] {
    let ev = fixture::run(doc, &EvalOptions::default());
    let body = corpus::body_of(&ev, node);
    body.vertices().map(|(v, _)| fixture::point(&body, v)).fold(
        [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]],
        |[low, high], p| {
            [
                [low[0].min(p.x), low[1].min(p.y)],
                [high[0].max(p.x), high[1].max(p.y)],
            ]
        },
    )
}

/// **A part number engraved**: one profile, one extrude and one subtract.
#[test]
fn a_part_number_is_engraved_in_a_plate() {
    let (doc, _, tool) = raised("engraved", "PN 104-B8", 0.001);
    let (area, advance) = drawn("PN 104-B8");
    near(volume(&doc, tool), area * 0.001);

    let (doc, _, plate) = extruded(
        doc,
        plate((-0.005, advance + 0.005), (-0.005, 0.012)),
        0.005,
    );
    let (doc, tool) = fixture::slid(doc, plate, tool, [0.0, 0.0, 0.0045]);
    let (doc, engraved) = insert(
        doc,
        Node::Subtract {
            from: plate.into(),
            tool: tool.into(),
        },
    );
    near(
        volume(&doc, engraved),
        (advance + 0.01) * 0.017 * 0.005 - area * 0.0005,
    );
}

/// **A part number embossed**: the letters joined to the plate that they
/// stand in.
#[test]
fn a_part_number_is_embossed_on_a_plate() {
    let (doc, _, letters) = raised("embossed", "A-42", 0.001);
    let (area, advance) = drawn("A-42");
    let (doc, _, plate) = extruded(
        doc,
        plate((-0.005, advance + 0.005), (-0.005, 0.012)),
        0.005,
    );
    let (doc, letters) = fixture::slid(doc, plate, letters, [0.0, 0.0, 0.0045]);
    let (doc, embossed) = fixture::union_over(doc, &[plate, letters]);
    near(
        volume(&doc, embossed),
        (advance + 0.01) * 0.017 * 0.005 + area * 0.0005,
    );
}

/// **A letter's faces keep their names while the others are edited**, and
/// the faces of a letter that went are of no other letter.
#[test]
fn editing_a_letter_renames_no_other_letters_faces() {
    let (doc, _, extrude) = raised("renamed", "B14", 0.001);
    let before = names(&doc, extrude);
    let old = ids(&doc);
    // Each letter has two caps and a wall a side at least.
    for &id in &old {
        assert!(faces_of(&before, id).len() > 4, "{id}");
    }
    let edited = rewritten(&doc, "BX-4").doc;
    let after = names(&edited, extrude);
    let new = ids(&edited);
    assert_eq!([new[0], new[3]], [old[0], old[2]]);
    for kept in [old[0], old[2]] {
        assert_eq!(faces_of(&after, kept), faces_of(&before, kept));
    }
    assert!(faces_of(&after, old[1]).is_empty(), "the 1 went");
    assert!(!faces_of(&after, new[1]).is_empty() && !faces_of(&after, new[2]).is_empty());
}

/// A cap is named by the outline around its region, and a letter in two
/// parts has a region for each.
#[test]
fn a_letter_in_two_parts_has_a_cap_for_each() {
    let (doc, _, extrude) = raised("two-parts", "i:O", 0.001);
    let all = names(&doc, extrude);
    let caps = |id| {
        let caps = (faces_of(&all, id).into_iter())
            .filter(|name| matches!(name.path[..], [RoleSeg::Cap(CapEnd::End, _)]));
        caps.count()
    };
    let chars = ids(&doc);
    // The O's hole is no region.
    assert_eq!([caps(chars[0]), caps(chars[1]), caps(chars[2])], [2, 2, 1]);
}

/// A name that an author holds follows its letter, also when letters are
/// put in before it, and goes when the letter does.
#[test]
fn a_held_face_of_a_letter_follows_the_letter() {
    // A hundred times the size, so that the shell is clear of the coarsest
    // band that the suite runs at.
    let large = TextEntry {
        height: len(100.0 * HEIGHT),
        ..entry()
    };
    let (doc, _, extrude) = extruded(worded("held", "104"), vec![LoopEntry::Text(large)], 0.1);
    let old = ids(&doc);
    let held = faces_of(&names(&doc, extrude), old[2])
        .into_iter()
        .find(|name| matches!(name.path[..], [RoleSeg::Cap(CapEnd::End, _)]))
        .expect("the 4's top");
    let (doc, shell) = insert(
        doc,
        Node::shell(extrude, len(0.03), fixture::flat(vec![held])),
    );
    let refused = |doc: &ProfileDoc| {
        let ev = fixture::run(doc, &EvalOptions::default());
        ev.node_error(shell).map(|error| format!("{error:?}"))
    };
    assert_eq!(refused(&doc), None);
    for middle_edited in ["1X4", "1i774", "14"] {
        let edited = rewritten(&doc, middle_edited).doc;
        assert_eq!(refused(&edited), None, "the 4 of {middle_edited} is there");
    }
    assert_eq!(refused(&rewritten(&doc, "A-4").doc), None);
    assert!(refused(&rewritten(&doc, "107").doc).is_some(), "the 4 went");
}

/// **Where a text stands**: its anchor at `at`, the line along `along`, and
/// a capital as tall as it says.
#[test]
fn a_text_stands_by_its_anchor_and_runs_its_own_way() {
    let (_, advance) = drawn("HH");
    let start = {
        let (doc, _, extrude) = raised("anchor-start", "HH", 0.001);
        spans(&doc, extrude)
    };
    assert!(start[0][1].abs() < 1e-15 && (start[1][1] - HEIGHT).abs() < 1e-15);
    let anchored = |along, across, way: [f64; 2]| {
        let text = TextEntry {
            at: [len(0.02), len(0.03)],
            along: way.map(scl),
            anchor: TextAnchor { along, across },
            ..entry()
        };
        let doc = worded("anchored", "HH");
        let (doc, _, extrude) = extruded(doc, vec![LoopEntry::Text(text)], 0.001);
        spans(&doc, extrude)
    };
    let close = |got: [[f64; 2]; 2], want: [[f64; 2]; 2]| {
        let off = (got.iter().flatten().zip(want.iter().flatten()))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(off < 1e-15, "got {got:?}, want {want:?}");
    };
    // Along x at any length of the direction.
    let moved = |dx: f64, dy: f64| start.map(|[x, y]| [x + 0.02 + dx, y + 0.03 + dy]);
    close(
        anchored(TextAlong::Start, TextAcross::Baseline, [3.0, 0.0]),
        moved(0.0, 0.0),
    );
    close(
        anchored(TextAlong::Middle, TextAcross::Middle, [1.0, 0.0]),
        moved(-advance / 2.0, -HEIGHT / 2.0),
    );
    close(
        anchored(TextAlong::End, TextAcross::Top, [1.0, 0.0]),
        moved(-advance, -HEIGHT),
    );
    // Up the page: the letters' up is the page's left.
    let [[low, _], [high, _]] = start;
    close(
        anchored(TextAlong::Start, TextAcross::Baseline, [0.0, 2.0]),
        [[0.02 - HEIGHT, 0.03 + low], [0.02, 0.03 + high]],
    );
}

fn refusal(doc: &ProfileDoc, profile: RecipeNodeId) -> TextFault {
    let ev = fixture::run(doc, &EvalOptions::default());
    match ev.node_error(profile).map(|error| &error.kind) {
        Some(NodeErrorKind::Text { loop_: 0, fault }) => fault.clone(),
        other => panic!("the profile refuses by its text, got {other:?}"),
    }
}

/// **A text that draws nothing that a profile holds refuses**, and says
/// what to write in its place.
#[test]
fn a_text_that_draws_nothing_refuses_by_its_reason() {
    let text = |chars: &str| {
        let (doc, profile, _) = raised("refused", chars, 0.001);
        refusal(&doc, profile)
    };
    for blank in ["", " ", "\t ", "\n"] {
        assert!(
            matches!(text(blank), TextFault::Letters(why) if *why == LetterFault::Blank),
            "{blank:?}"
        );
    }
    let missing = text("A漢");
    assert!(
        matches!(&missing, TextFault::Letters(why) if matches!(**why, LetterFault::Reader { .. })),
        "{missing:?}"
    );
    assert!(missing.to_string().contains('漢'), "{missing}");

    let sized = |height: f64, along: [f64; 2]| {
        let text = TextEntry {
            height: len(height),
            along: along.map(scl),
            ..entry()
        };
        let (doc, profile, _) = extruded(worded("sized", "A"), vec![LoopEntry::Text(text)], 0.001);
        refusal(&doc, profile)
    };
    assert!(matches!(sized(0.0, [1.0, 0.0]), TextFault::Height));
    assert!(matches!(sized(-0.001, [1.0, 0.0]), TextFault::Height));
    assert!(matches!(sized(0.001, [0.0, 0.0]), TextFault::Along));
}

/// A string written at the seat is a text that no one has named, and the
/// whole document comes back from its saved text with every name.
#[test]
fn a_text_written_in_place_is_saved_and_loaded_with_its_names() {
    let text = TextEntry {
        text: editor_core::TextDecl::from("R2").into(),
        font: Font::straight().into(),
        ..entry()
    };
    let doc = ProfileDoc::empty_derived("in-place", tol());
    let (doc, _, extrude) = extruded(doc, vec![LoopEntry::Text(text)], 0.001);
    let loaded = load(&save(&doc, tol()).expect("saves"), tol()).expect("loads");
    assert_eq!(loaded, doc);
    assert_eq!(names(&loaded, extrude), names(&doc, extrude));
}

/// **What an author leaves out of a text** stands as if it were written:
/// the font that ships, from the origin along x. Ten such texts hold ten
/// font variables and one file.
#[test]
fn a_text_says_its_string_and_its_height_and_the_rest_has_a_default() {
    let left_out = || TextEntry::new(Operand::Name(n("word")), len(HEIGHT));
    let word = || worded("defaults", "R2");
    let (short, _, a) = extruded(word(), vec![LoopEntry::Text(left_out())], 0.001);
    let (whole, _, b) = extruded(word(), vec![LoopEntry::Text(entry())], 0.001);
    assert_eq!(volume(&short, a), volume(&whole, b));

    let fonts = |doc: &ProfileDoc| {
        let vars = doc.vars().values();
        vars.filter(|var| matches!(var.def(), VarDef::Font(_)))
            .count()
    };
    let before = fonts(&word());
    let ten = (0..10).fold(word(), |doc, _| {
        extruded(doc, vec![LoopEntry::Text(left_out())], 0.001).0
    });
    assert_eq!((fonts(&ten) - before, ten.files().len()), (10, 1));
}

/// An edit that writes a font at a seat spells it with its file, since the
/// document that takes the edit may not have it.
#[test]
fn an_edit_read_back_draws_in_the_font_written_at_its_seat() {
    let text = TextEntry {
        text: editor_core::TextDecl::from("R2").into(),
        font: Font::straight().into(),
        ..entry()
    };
    let edit = DocEdit::InsertNode {
        node: Box::new(Node::Profile(program(vec![LoopEntry::Text(text)]))),
        fresh: Vec::new(),
    };
    let spelled = serde_json::to_string(&edit).expect("an edit is spelled");
    let back: DocEdit<ProfileProgram> = serde_json::from_str(&spelled).expect("and read back");
    let doc = ProfileDoc::empty_derived("edit-spelled", tol());
    let [read, written] = [&back, &edit].map(|edit| step(&doc, edit).doc);
    assert_eq!(read, written);
    for (file, whole) in read.files().values().zip(written.files().values()) {
        assert_eq!(file.bytes(), whole.bytes());
    }
    assert_eq!(read.files().len(), 1);
}

/// **A document split at a letter's body** carries the text, and a name of
/// one of its faces still says the same letter there.
#[test]
fn a_split_carries_a_text_and_the_names_of_its_letters() {
    let (doc, profile, extrude) = raised("split", "104", 0.001);
    let doc = fixture::place(doc, extrude).0;
    let out = fixture::split_world(
        &doc,
        &[profile, extrude].into(),
        editor_core::DocumentId::derive("split-part"),
        tol(),
        None,
    )
    .expect("the split is accepted");
    let (was, now) = (ids(&doc), ids(&out.part));
    assert_eq!(now.len(), 3);
    let want: Vec<_> = was.iter().map(|id| out.char_map[id]).collect();
    assert_eq!(now, want);
    let carried = out.node_map[&extrude];
    let there = names(&out.part, carried);
    for (from, to) in was.iter().zip(&now) {
        assert_eq!(
            faces_of(&names(&doc, extrude), *from).len(),
            faces_of(&there, *to).len()
        );
    }
}

/// A letter's face is said by the character that it is of.
#[test]
fn a_letters_face_is_said_by_its_character() {
    let (doc, _, extrude) = raised("spoken", "AB", 0.001);
    let b = ids(&doc)[1];
    let top = faces_of(&names(&doc, extrude), b)
        .into_iter()
        .find(|name| matches!(name.path[..], [RoleSeg::Cap(CapEnd::End, _)]))
        .expect("the B's top");
    let said = editor_core::test_support::said_text(&doc.spoken_name(&top));
    assert!(said.contains("\"B\""), "{said}");
    let gone = rewritten(&doc, "A").doc;
    let said = editor_core::test_support::said_text(&gone.spoken_name(&top));
    assert!(said.contains("a letter that is gone"), "{said}");
}

/// Maintenance takes nothing from a document whose text is edited: which
/// letters a string draws is its font's to say, so a name of a letter that
/// went stays, and refuses where it is read.
#[test]
fn an_edit_of_a_text_drops_no_name() {
    let (doc, _, extrude) = raised("maintained", "104", 0.001);
    let held = faces_of(&names(&doc, extrude), ids(&doc)[0]);
    let (doc, _) = insert(
        doc,
        Node::shell(
            extrude,
            len(0.0001),
            fixture::flat(held.into_iter().take(1).collect()),
        ),
    );
    let applied = rewritten(&doc, "204");
    assert!(
        !(applied.maintenance.iter()).any(|m| matches!(
            m,
            Maintenance::Strand { .. } | Maintenance::StrandedSelection { .. }
        )),
        "{:?}",
        applied.maintenance
    );
}
