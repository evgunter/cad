//! Times the evaluation of a word engraved in a plate: give words, or a number of
//! letters. In `demos/tour`: `cargo run --release --example engrave_time -- 10 20 50`.
//! `cut=false` is the plate and the letters extruded, `cut=true` the cut as well.

use pncad::document::{
    CancelToken, Dimension, Doc, DocEdit, EvalOptions, Evaluation, Font, Formula, LoopEntry,
    LoopProgram, Node, OnFace, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, Recording,
    TextAcross, TextAlong, TextAnchor, TextEntry, VarDecl, VarName, apply, straight as straight_up,
};
use pncad::geom_core::Tol;
use pncad::prelude::StableName;
use pncad::select::{CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector, select};

use pncad::document::evaluate;
fn evaluated(doc: &Doc<ProfileProgram>, tol: Tol) -> Evaluation<f64> {
    evaluate(doc, None, &CancelToken::new(), &EvalOptions::default(), tol).expect("runs")
}

/// The plates: how long, how wide and how thick.
const WIDE: f64 = 0.016;
const THICK: f64 = 0.004;
/// The height of a capital.
const HEIGHT: f64 = 0.007;
/// How deep the letters are cut, and how high they stand.
const DEPTH: f64 = 0.0006;
/// How far apart the two plates' middles are.

/// The variable that holds the word.
fn word() -> VarName {
    VarName::from_static("word")
}

fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("a length")
}

/// The word, its middle at the height `y`.
fn text(y: f64) -> TextEntry<Formula> {
    let number = |v| Formula::literal(v, Dimension::Scalar).expect("a number");
    TextEntry {
        text: Operand::Name(word()),
        font: Font::straight().into(),
        height: len(HEIGHT),
        at: [len(0.0), len(y)],
        along: [number(1.0), number(0.0)],
        anchor: TextAnchor {
            along: TextAlong::Middle,
            across: TextAcross::Middle,
        },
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
    long: f64,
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
    let outline = LoopProgram::rectangle(0.0, y, long, WIDE).expect("a finite rectangle");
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

fn engraved(to: &str, long: f64, cut: bool, tol: Tol) -> ProfileDoc {
    let blank = Doc::empty_derived("nameplate", tol);
    let mut doc = Recording::start(&blank, tol);
    doc.declare(word(), VarDecl::text("I")).expect("declared");
    let [plate, letters] = lettered(long, &mut doc, 0.0, -DEPTH, tol);
    if cut {
        doc.insert(Node::Subtract {
            from: plate.into(),
            tool: letters.into(),
        })
        .expect("cut");
    }
    let edit = DocEdit::DefineVar {
        var: word().into(),
        def: VarDecl::text(to),
        fresh: Vec::new(),
    };
    apply(&doc.finish().expect("applied").doc, &edit, tol)
        .expect("rewritten")
        .doc
}
fn main() {
    let tol = Tol::witness();
    let abc = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789ABCDEFGHIJKLMN";
    for a in std::env::args().skip(1) {
        let w: String = match a.parse::<usize>() {
            Ok(n) => abc.chars().take(n).collect(),
            _ => a,
        };
        let n = w.chars().count() as f64;
        for cut in [false, true] {
            let doc = engraved(&w, 0.006 * n + 0.004, cut, tol);
            let t = std::time::Instant::now();
            let ev = evaluated(&doc, tol);
            let took = t.elapsed();
            let ok = doc.ids().iter().all(|&i| ev.node_error(i).is_none());
            println!("{n} {w} cut={cut}: {took:?} ok={ok}");
        }
    }
}
