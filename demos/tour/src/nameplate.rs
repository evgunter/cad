//! **The nameplate**: a part number cut into one plate and raised on
//! another, out of one variable of one document.
//!
//! The word is a text in a profile, beside whatever else the profile
//! draws (`LoopEntry::Text`): a string, a font and the height of a
//! capital. The document holds the string as a variable and the font
//! as another, whole, so it draws the same letters on a machine that has no font at
//! all. Both plates read the same two, so one edit rewrites both, and
//! the edit here turns `PN 104-B` into `PN 117-C`.
//!
//! **Oracle**: what is cut out of the one plate is what stands on the
//! other, so the two volumes add to two plain plates. That reads nothing
//! of the letters, and a letter that is missing or doubled on one plate
//! alone breaks it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pncad::document::{
    BodyRead, CancelToken, Dimension, Doc, DocEdit, EvalOptions, Evaluation, Font, Formula,
    LoopEntry, LoopProgram, Node, OnFace, Operand, ProfileDoc, ProfileProgram, RecipeNodeId,
    Recording, TextAcross, TextAlong, TextAnchor, TextEntry, VarDecl, VarName, apply,
    straight as straight_up,
};
use pncad::geom_core::Tol;
use pncad::prelude::StableName;
use pncad::select::{CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector, select};
use pncad::topo::mass_properties;

use crate::world::{body_of, evaluated};
use crate::{SceneBody, TourStop, View};

/// The plates: how long, how wide and how thick.
const LONG: f64 = 0.06;
const WIDE: f64 = 0.016;
const THICK: f64 = 0.004;
/// The height of a capital.
const HEIGHT: f64 = 0.007;
/// How deep the letters are cut, and how high they stand.
const DEPTH: f64 = 0.0006;
/// How far apart the two plates' middles are.
const APART: f64 = 0.022;

/// The variable that holds the word.
fn word() -> VarName {
    VarName::from_static("word")
}

fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("a length")
}

/// The variable that holds the font.
fn font() -> VarName {
    VarName::from_static("font")
}

/// The word, its middle at the height `y`.
fn text(y: f64) -> TextEntry<Formula> {
    TextEntry {
        font: Operand::Name(font()),
        at: [len(0.0), len(y)],
        anchor: TextAnchor {
            along: TextAlong::Middle,
            across: TextAcross::Middle,
        },
        ..TextEntry::new(Operand::Name(word()), len(HEIGHT))
    }
}

fn top_of(ev: &Evaluation<f64>, body: RecipeNodeId) -> StableName {
    let top = NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(CapEnd::End));
    let found = select(ev, body, &Selector::of(top)).expect("a pattern that can match here");
    found.into_iter().next().expect("an extrude has an end cap")
}

/// One plate whose middle is at the height `y`, and the letters on its top,
/// `deep` along the top's normal: the plate, then the letters.
fn lettered(
    doc: &mut Recording<'_, ProfileProgram>,
    y: f64,
    deep: f64,
    tol: Tol,
) -> [RecipeNodeId; 2] {
    let prism = |profile: RecipeNodeId, distance| Node::Extrude {
        profile: profile.into(),
        distance: len(distance),
        slide: straight_up(),
    };
    let outline = LoopProgram::rectangle(0.0, y, LONG, WIDE).expect("a finite rectangle");
    let outline = ProfileProgram {
        loops: vec![outline.into()],
        ids: Vec::new(),
        on: None,
    };
    let outline = doc.insert(Node::Profile(outline)).expect("the outline");
    let plate = doc.insert(prism(outline, THICK)).expect("the plate");
    let top = top_of(&evaluated(doc.doc(), tol), plate);
    let word = doc
        .draw_on_face(
            plate.into(),
            top,
            vec![LoopEntry::Text(text(y))],
            OnFace::nearest(),
            (&EvalOptions::default(), &CancelToken::new()),
        )
        .expect("the word");
    let letters = doc.insert(prism(word, deep)).expect("the letters");
    [plate, letters]
}

/// The recipe, and its two plates: the one cut and the one raised.
fn document(tol: Tol) -> (ProfileDoc, [RecipeNodeId; 2]) {
    let blank = Doc::empty_derived("nameplate", tol);
    let mut doc = Recording::start(&blank, tol);
    doc.declare(word(), VarDecl::text("PN 104-B"))
        .expect("the word is declared");
    doc.declare(font(), VarDecl::Font(Font::straight()))
        .expect("the font is declared");
    let [plate, letters] = lettered(&mut doc, 0.0, -DEPTH, tol);
    let cut = doc
        .insert(Node::Subtract {
            from: plate.into(),
            tool: letters.into(),
        })
        .expect("the engraving");
    let [plate, letters] = lettered(&mut doc, -APART, DEPTH, tol);
    let raised = doc
        .insert(Node::Union {
            members: pncad::document::Bodies::spelled(vec![
                BodyRead::from(plate),
                BodyRead::from(letters),
            ]),
        })
        .expect("the lettering");
    let doc = doc.finish().expect("every edit applied").doc;
    (doc, [cut, raised])
}

/// `doc` with its word rewritten.
fn rewritten(doc: &ProfileDoc, to: &str, tol: Tol) -> ProfileDoc {
    let edit = DocEdit::DefineVar {
        var: word().into(),
        def: VarDecl::text(to),
        fresh: Vec::new(),
    };
    apply(doc, &edit, tol).expect("the word is rewritten").doc
}

/// This scene's recipe, as a document the GUI can open: both plates,
/// placed in the world.
pub fn gallery_document(tol: Tol) -> ProfileDoc {
    let (mut doc, plates) = document(tol);
    let mut product = Vec::new();
    for plate in plates {
        let placed = crate::world::place_in_world(&doc, plate, tol);
        product.push(Operand::Node(placed.placement));
        doc = placed.doc;
    }
    crate::world::set_product(&doc, &product, tol)
}

/// The volume of each plate, held to the oracle: they add to two plain
/// plates, and the one that is cut is the smaller.
fn volumes(ev: &Evaluation<f64>, plates: [RecipeNodeId; 2], tol: Tol) -> [f64; 2] {
    let [cut, raised] = plates.map(|node| {
        let body = crate::booleans::at_rest(&body_of(ev, node, tol), tol);
        mass_properties(&body, tol, crate::printed())
            .expect("a plate has a volume")
            .enclosure
    });
    let plain = LONG * WIDE * THICK;
    let off = (cut.volume + raised.volume - 2.0 * plain).abs();
    assert!(
        off <= cut.volume_pad + raised.volume_pad + 1e-12 * plain && cut.volume < plain,
        "the plates hold {} and {}, and two plain ones {plain} each",
        cut.volume,
        raised.volume
    );
    [cut.volume, raised.volume]
}

/// The nameplate's stop.
pub fn stop(tol: Tol) -> TourStop {
    let (first, plates) = document(tol);
    let [before, _] = volumes(&evaluated(&first, tol), plates, tol);
    let doc = rewritten(&first, "PN 117-C", tol);
    let ev = evaluated(&doc, tol);
    let [after, _] = volumes(&ev, plates, tol);
    assert!(
        (before - after).abs() > 1e-11,
        "another word takes another volume: {before} and {after}"
    );
    let [cut, raised] = plates;
    let drawn = |name: &str, colour, node| {
        SceneBody::plain(name, colour, body_of(&ev, node, tol))
            .named(&ev, node)
            .of_node(&ev, node, tol)
    };
    TourStop {
        name: "nameplate",
        caption: "nameplate (one word, cut and raised)".to_string(),
        montage: false,
        story: "a part number, 7 mm high, cut 0.6 mm into one plate and raised as far on another. \
                The word is one variable of the document, which also holds the font, and both \
                plates read it, so the one edit made here rewrites both",
        ops: "a document: word = \"PN 104-B\", font = the one that ships; per plate Node::Profile(rectangle) -> \
              Node::Extrude, then Node::Profile(a text, drawn on its top) -> Node::Extrude, and \
              Node::Subtract or Node::Union; then word = \"PN 117-C\"",
        delta: 1e-4,
        note: Some(
            "what is cut from the one plate is what stands on the other, so the two volumes add \
             to two plain plates, whatever the letters are"
                .to_string(),
        ),
        view: View {
            elev: 55.0,
            azim: -80.0,
            up: 'z',
        },
        bodies: vec![
            drawn("engraved", [0.72, 0.62, 0.35], cut),
            drawn("embossed", [0.55, 0.60, 0.66], raised),
        ],
    }
}
