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
    Applied, AuthoredStep, CapEnd, CharId, DocEdit, EntityKind, EvalOptions, Font, Formula,
    LetterFault, LetterRef, Letters, LoopEntry, Maintenance, Node, NodeErrorKind, Operand,
    ProfileDoc, ProfileEdgeRef, ProfileProgram, RecipeNodeId, RegionRef, RoleSeg, StableName,
    StepHandleRefusal, StepId, TextAcross, TextAlong, TextAnchor, TextDecl, TextEntry, TextFault,
    VarDecl, VarName, apply, keep_grid, load, save,
};
use fixture::{insert, len, scl, table, tol};
use text_outlines::{Refusal, Segment};

/// The height of a capital in the rows below.
const HEIGHT: f64 = 0.007;

fn n(name: &'static str) -> VarName {
    VarName::from_static(name)
}

fn step(doc: &ProfileDoc, edit: &DocEdit<ProfileProgram>) -> Applied<ProfileProgram> {
    apply(doc, edit, tol()).expect("the edit is accepted")
}

/// A font with a letter for each way that outlines stand to each other
/// (`made/make.py` beside it says which).
fn outlines_font() -> Font {
    Font::new(&include_bytes!("../../text-outlines/tests/fonts/made/outlines.ttf")[..])
}

/// A document whose variables `word` and `font` are `chars` and the font
/// that ships with the program.
fn worded(label: &str, chars: &str) -> ProfileDoc {
    worded_in(Font::straight(), label, chars)
}

fn worded_in(font: Font, label: &str, chars: &str) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived(label, tol());
    [
        ("word", VarDecl::text(chars)),
        ("font", VarDecl::Font(font)),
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

/// `chars` of [`outlines_font`] raised by 1 mm.
fn raised_in_outlines(chars: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = worded_in(outlines_font(), "outlines", chars);
    extruded(doc, vec![LoopEntry::Text(entry())], 0.001)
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
    let (doc, _, tool) = raised("engraved", "P 10", 0.001);
    let (area, advance) = drawn("P 10");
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
    assert_eq!(refused(&rewritten(&doc, "i774").doc), None);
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
        matches!(&missing, TextFault::Letters(why) if matches!(
            &**why,
            LetterFault::Reader { refusal: Refusal::NoCharacter { .. }, letters: Some(letters) }
                if *letters == Letters::of("A漢", 1..2)
        )),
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
    let renamed: BTreeSet<StableName> = (names(&doc, extrude).iter())
        .map(|name| {
            editor_core::refactor::remap_name(
                name,
                &out.node_map,
                &out.step_map,
                &out.section_map,
                &out.strut_map,
                &out.char_map,
                &Default::default(),
            )
            .expect("the split's maps cover the letters' names")
        })
        .collect();
    assert_eq!(names(&out.part, out.node_map[&extrude]), renamed);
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

/// Each way that outlines do not make a profile's loops, by the letter.
#[test]
fn letters_that_no_profile_holds_refuse_by_letter() {
    let why = |chars: &str| {
        let (doc, profile, _) = raised_in_outlines(chars);
        match refusal(&doc, profile) {
            TextFault::Letters(why) => *why,
            other => panic!("{chars} refuses by its letters, got {other:?}"),
        }
    };
    let of = |chars: &str, at: usize| Letters::of(chars, at..at + 1);
    let twice = |chars: &str, [inner, outer]: [usize; 2]| LetterFault::FilledTwice {
        inner: of(chars, inner),
        outer: of(chars, outer),
    };
    // One outline of a letter in another that runs its way, and a letter in
    // another's ink, whichever way it runs.
    assert_eq!(why("HD"), twice("HD", [1, 1]));
    assert_eq!(why("HMN"), twice("HMN", [2, 1]));
    assert_eq!(why("HMP"), twice("HMP", [2, 1]));
    assert_eq!(why("HT"), LetterFault::Meet([of("HT", 1), of("HT", 1)]));
    assert_eq!(why("MO"), LetterFault::Meet([of("MO", 0), of("MO", 1)]));
    assert_eq!(why("HX"), LetterFault::MeetsItself(of("HX", 1)));
    assert_eq!(why("HC"), LetterFault::Curved(of("HC", 1)));

    // A font of an `a`, which says no height for a capital and has no `H`.
    let uncapped = include_bytes!("../../text-outlines/tests/fonts/made/variable.ttf");
    let doc = worded_in(Font::new(&uncapped[..]), "uncapped", "a");
    let (doc, profile, _) = extruded(doc, vec![LoopEntry::Text(entry())], 0.001);
    let fault = refusal(&doc, profile);
    assert!(
        matches!(&fault, TextFault::Letters(why) if **why == LetterFault::NoCapitals),
        "{fault:?}"
    );
}

/// A letter in the hole of another is drawn there, whichever way each runs
/// and whichever outline the font lists first.
#[test]
fn a_letter_in_the_hole_of_another_is_drawn() {
    // A unit of the font at this height, whose capitals are 700 tall.
    let unit = HEIGHT / 700.0;
    for (chars, area) in [
        ("O", 600.0 * 600.0 - 400.0 * 400.0),
        ("Q", 600.0 * 600.0 - 400.0 * 400.0),
        ("RN", 600.0 * 600.0 - 400.0 * 400.0 + 200.0 * 200.0),
        ("RP", 600.0 * 600.0 - 400.0 * 400.0 + 200.0 * 200.0),
    ] {
        let (doc, _, extrude) = raised_in_outlines(chars);
        near(volume(&doc, extrude), area * unit * unit * 0.001);
    }
}

/// The letters that `names` say.
fn lettered(names: &BTreeSet<StableName>) -> BTreeSet<&LetterRef> {
    names.iter().filter_map(letter_of).collect()
}

/// The letters that the caps of `names` are of.
fn capped(names: &BTreeSet<StableName>) -> BTreeSet<LetterRef> {
    (names.iter())
        .filter(|name| matches!(name.path[..], [RoleSeg::Cap(..)]))
        .filter_map(letter_of)
        .cloned()
        .collect()
}

/// **A letter is named by every character that drew it**, and by which glyph
/// of theirs, and a side by the font's first segment in it.
#[test]
fn a_glyph_is_named_by_all_its_characters_and_its_number() {
    let letter = |chars: &[CharId], glyph, contour| LetterRef {
        chars: chars.to_vec(),
        glyph,
        contour,
    };
    // `f` and `i` in one glyph of two outlines.
    let (doc, _, extrude) = raised_in_outlines("fi");
    let chars = ids(&doc);
    assert_eq!(chars.len(), 2);
    assert_eq!(
        capped(&names(&doc, extrude)),
        [letter(&chars, 0, 0), letter(&chars, 0, 1)].into()
    );
    // An accent that is a glyph of its own.
    let (doc, _, extrude) = raised_in_outlines("e\u{301}");
    let chars = ids(&doc);
    assert_eq!(
        capped(&names(&doc, extrude)),
        [letter(&chars, 0, 0), letter(&chars, 1, 0)].into()
    );
    // The second segment of the `L` goes on along the first.
    let (doc, _, extrude) = raised_in_outlines("L");
    let sides: BTreeSet<u32> = (names(&doc, extrude).iter())
        .filter_map(|name| match &name.path[..] {
            [RoleSeg::Lateral(run)] => match run.pieces() {
                [ProfileEdgeRef::Letter { segment, .. }] => Some(*segment),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(sides, [0, 2, 3, 4].into());
}

/// **Two names are said in the same words only where nothing tells them
/// apart**: a digit written twice is said by its place, and an accent by its
/// glyph.
#[test]
fn letters_written_twice_are_said_apart() {
    let apart = |doc: &ProfileDoc, extrude| {
        let all = names(doc, extrude);
        let said: BTreeSet<String> = (all.iter())
            .map(|name| editor_core::test_support::said_text(&doc.spoken_name(name)))
            .collect();
        assert_eq!(said.len(), all.len(), "{said:?}");
        said
    };
    let (doc, _, extrude) = raised("twice", "11", 0.001);
    let said = apart(&doc, extrude);
    assert!(said.iter().any(|said| said.contains("\"1\" (character 2)")));
    let (doc, _, extrude) = raised_in_outlines("e\u{301}");
    let said = apart(&doc, extrude);
    assert!(said.iter().any(|said| said.contains("glyph 1 of")));
}

/// **A letter's neighbour can change what the letter draws**, by the font's
/// own rules. It keeps its characters, so it keeps its names, which then say
/// the outlines with those numbers in the new glyph.
#[test]
fn a_neighbour_that_changes_a_letters_glyph_renames_nothing() {
    let (doc, _, extrude) = raised_in_outlines("s");
    let before = names(&doc, extrude);
    let edited = rewritten(&doc, "st").doc;
    let after = names(&edited, extrude);
    assert!(before.is_subset(&after), "the s kept its names");
    let s = ids(&doc)[0];
    assert_eq!(capped(&before).len(), 1);
    let dotted = capped(&after);
    assert_eq!(dotted.iter().filter(|l| l.chars == [s]).count(), 2);
}

/// What an evaluation keeps of the one before is told apart by what the
/// letters are named by, and the drawing of a string by its font.
#[test]
fn a_letter_is_never_served_for_another() {
    // The same string, each of its characters new.
    let (doc, _, extrude) = raised("served", "H", 0.001);
    let prior = fixture::run(&doc, &EvalOptions::default());
    let fresh = DocEdit::DefineVar {
        var: doc.var_named("word").expect("declared").into(),
        def: VarDecl::Text(TextDecl {
            chars: "H".to_owned(),
            ids: Some(vec![None]),
        }),
        fresh: Vec::new(),
    };
    let edited = step(&doc, &fresh).doc;
    assert_ne!(ids(&doc), ids(&edited));
    let served = fixture::run_with_prior(&edited, &prior);
    let served: BTreeSet<_> = (table(&served, extrude).iter())
        .map(|(name, _)| name.clone())
        .collect();
    assert_eq!(served, names(&edited, extrude));

    // The same string in another font.
    let (other, _, extrude) = raised_in_outlines("H");
    let unit = HEIGHT / 700.0;
    near(volume(&other, extrude), 400.0 * 700.0 * unit * unit * 0.001);
}

/// The same, of a name that a node holds: a shell opened at one glyph of a
/// letter is not the one opened at another, nor at another outline of it.
#[test]
fn a_node_that_holds_a_letters_name_is_told_by_its_glyph_and_its_outline() {
    for chars in ["e\u{301}", "i"] {
        let (doc, _, extrude) = raised_in_outlines(chars);
        let tops: Vec<StableName> = (names(&doc, extrude).into_iter())
            .filter(|name| matches!(name.path[..], [RoleSeg::Cap(CapEnd::End, _)]))
            .collect();
        let [one, other] = &tops[..] else {
            panic!("{chars} has two tops: {tops:?}")
        };
        let open = |name: &StableName| fixture::flat(vec![name.clone()]);
        let (doc, shell) = insert(doc, Node::shell(extrude, len(0.0002), open(one)));
        let prior = fixture::run(&doc, &EvalOptions::default());
        let Node::Shell { open: reopened, .. } =
            Node::<ProfileProgram<Formula>, Formula>::shell(extrude, len(0.0002), open(other))
        else {
            panic!("a shell")
        };
        let edit = DocEdit::SetShellOpen {
            node: shell,
            open: reopened,
            fresh: Vec::new(),
        };
        let edited = step(&doc, &edit).doc;
        let served = fixture::run_with_prior(&edited, &prior);
        let served: BTreeSet<_> = (table(&served, shell).iter())
            .map(|(name, _)| name.clone())
            .collect();
        assert_eq!(served, names(&edited, shell), "{chars}");
        assert_ne!(served, names(&doc, shell), "{chars}");
    }
}

/// Two programs whose texts stand by other anchors are not equal.
#[test]
fn a_texts_anchor_is_part_of_its_program() {
    let anchored = |along| {
        let anchor = TextAnchor {
            along,
            ..TextAnchor::default()
        };
        program(vec![LoopEntry::Text(TextEntry { anchor, ..entry() })])
    };
    assert_eq!(anchored(TextAlong::End), anchored(TextAlong::End));
    assert_ne!(anchored(TextAlong::Start), anchored(TextAlong::End));
}

/// A string written in place, in the font that `font` names.
fn in_place(chars: &str) -> LoopEntry<Formula> {
    LoopEntry::Text(TextEntry {
        text: TextDecl::from(chars).into(),
        ..entry()
    })
}

fn step_ids(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<Vec<StepId>> {
    match doc.node(profile) {
        Some(Node::Profile(program)) => program.ids.clone(),
        other => panic!("a profile, got {other:?}"),
    }
}

fn set_program(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    loops: Vec<LoopEntry<Formula>>,
    ids: Vec<Vec<Option<StepId>>>,
) -> ProfileDoc {
    let edit = DocEdit::SetProgram {
        node,
        loops,
        ids,
        fresh: Vec::new(),
    };
    step(doc, &edit).doc
}

/// **A profile written again keeps the names of its texts' letters**, by the
/// steps that it keeps: a text read by its variable, and one written in
/// place, which keeps its characters as an edit of a variable does.
#[test]
fn a_profile_written_again_keeps_its_letters() {
    let doc = worded("written-again", "104");
    let (doc, profile, extrude) = extruded(doc, vec![in_place("104")], 0.001);
    let before = names(&doc, extrude);
    let kept = step_ids(&doc, profile)[0][0];
    // By the address of the text's step, as a program's author says it.
    let loops = || vec![in_place("104")];
    let grid = keep_grid(&loops(), &[vec![(AuthoredStep::TEXT, kept)]]).expect("a text's step");
    assert_eq!(grid, [[Some(kept)]]);
    let same = set_program(&doc, profile, loops(), grid);
    assert_eq!(names(&same, extrude), before);

    // Beside another loop, moved to the second place, and edited.
    let mut loops = plate((-0.05, -0.04), (0.0, 0.01));
    loops.push(in_place("1X4"));
    let ids = vec![vec![None; loops[0].authored_steps()], vec![Some(kept)]];
    let moved = set_program(&doc, profile, loops, ids);
    let after = names(&moved, extrude);
    let held = lettered(&before);
    let gone = (held.iter()).filter(|&&l| !after.iter().any(|name| letter_of(name) == Some(l)));
    // The 0 has two outlines, its own and its hole.
    assert_eq!(gone.count(), 2, "the 1 and the 4 stay, and the 0 went");

    // A step that is not kept is another text.
    let new = set_program(&doc, profile, vec![in_place("104")], vec![vec![None]]);
    assert!(lettered(&names(&new, extrude)).is_disjoint(&lettered(&before)));

    // The same at the text's own seat.
    let rewritten = step(
        &doc,
        &DocEdit::SetParam {
            node: profile,
            slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Text(0)),
            value: editor_core::SlotValue::Read(Operand::from(TextDecl::from("104")).into()),
            fresh: Vec::new(),
        },
    );
    assert_eq!(names(&rewritten.doc, extrude), before);
}

/// A text that someone has named, or that another profile reads, keeps its
/// characters, so a string written where it was read is a new text.
#[test]
fn a_string_written_over_a_named_text_is_a_new_text() {
    let (doc, profile, extrude) = raised("named", "14", 0.001);
    let before = names(&doc, extrude);
    let kept = vec![vec![Some(step_ids(&doc, profile)[0][0])]];
    let same = set_program(&doc, profile, vec![LoopEntry::Text(entry())], kept.clone());
    assert_eq!(names(&same, extrude), before);
    let in_place = set_program(&doc, profile, vec![in_place("14")], kept);
    assert!(lettered(&names(&in_place, extrude)).is_disjoint(&lettered(&before)));
    assert_eq!(ids(&in_place), ids(&doc), "`word` has its own still");
}

/// The step of a text has no roles, and is no step of a chain.
#[test]
fn a_texts_step_is_addressed_as_a_text() {
    let (doc, profile, _) = raised("addressed", "1", 0.001);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    assert_eq!(program.step(0, &AuthoredStep::TEXT), Ok(program.ids[0][0]));
    assert_eq!(
        program.piece(0, &AuthoredStep::TEXT, editor_core::PieceRole::Leg),
        Err(StepHandleRefusal::Text { loop_: 0 })
    );
    let chain = plate((0.0, 1.0), (0.0, 1.0));
    assert!(!AuthoredStep::TEXT.is_in(&chain[0]));
}

fn said_refusal(doc: &ProfileDoc, node: RecipeNodeId) -> String {
    let ev = fixture::run(doc, &EvalOptions::default());
    let error = ev.node_error(node).expect("the profile refuses");
    error.spoken(doc, &ev).to_string()
}

/// **What the loops refuse says the letter and what to do**: one too small
/// to build, two texts that meet, and a text that meets another loop.
#[test]
fn a_letter_that_its_loop_refuses_is_said() {
    let (doc, profile, _) = {
        let small = TextEntry {
            height: len(1e-12),
            ..entry()
        };
        extruded(worded("small", "A1"), vec![LoopEntry::Text(small)], 0.001)
    };
    assert!(matches!(
        refusal(&doc, profile),
        TextFault::TooSmall(letters) if letters == Letters::of("A1", 0..1)
    ));
    let said = said_refusal(&doc, profile);
    assert!(said.contains("Recourse: make the text taller"), "{said}");

    let texts = vec![LoopEntry::Text(entry()), LoopEntry::Text(entry())];
    let (doc, profile, _) = extruded(worded("two", "H"), texts, 0.001);
    let said = said_refusal(&doc, profile);
    for words in [
        "\"H\" (character 1) of the text at written loop 0",
        "\"H\" (character 1) of the text at written loop 1",
        "set the text apart",
    ] {
        assert!(said.contains(words), "{said}");
    }

    let mut loops = plate((-0.001, 0.001), (-0.001, 0.001));
    loops.push(LoopEntry::Text(entry()));
    let (doc, profile, _) = extruded(worded("plate", "H"), loops, 0.001);
    let said = said_refusal(&doc, profile);
    for words in [
        "loop 0 is written loop 0",
        "\"H\" (character 1) of the text at written loop 1",
    ] {
        assert!(said.contains(words), "{said}");
    }
}

/// A text whose string or font was deleted says what to write there.
#[test]
fn a_text_whose_variable_was_deleted_says_what_to_write() {
    for (name, recourse) in [
        ("word", "write a string there"),
        ("font", "write a font there"),
    ] {
        let (doc, profile, _) = raised("deleted", "H", 0.001);
        let var = doc.var_named(name).expect("declared").into();
        let doc = step(&doc, &DocEdit::DeleteVar { var }).doc;
        let said = said_refusal(&doc, profile);
        assert!(said.contains(recourse), "{said}");
        assert!(!said.contains("operation"), "{said}");
    }
}
