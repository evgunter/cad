//! **What a refused blend offers, held where the first rows do not
//! look** (the review of PR 10309): a blend refused at one member of a
//! family, half a rim asked wider than its disc, a chamfer asked far
//! past its wall, and the text door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::test_support::evaluate;
use editor_core::{
    AuthoredNode, CancelToken, Dimension, DocEdit, DocumentId, EvalOptions, Evaluation, Failure,
    FailureLever, Formula, LoopProgram, Node, NodeError, ProfileDoc, ProfileProgram, RecipeNodeId,
    Speaker, StableName, apply,
};
use geom_core::{Notation, Tell, Tol};

const RIM: &str = "pick every edge of this rim, so that the blend goes all the way round it";

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn mint(doc: &ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("edit refused: {e}"));
    let id = applied.record.minted.expect("an insert mints an id");
    (applied.doc, id)
}

fn mm(x: f64) -> Formula {
    Formula::length_in(x, quantity::MM).unwrap()
}

fn profile(tag: &str, one: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    mint(
        &ProfileDoc::empty(DocumentId::derive(tag), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![one.into()],
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// `outline` extruded `height` mm, and its edges whose names hold `of`.
fn prism(
    tag: &str,
    outline: LoopProgram<Formula>,
    height: f64,
    of: &str,
) -> (ProfileDoc, RecipeNodeId, Vec<StableName>) {
    let (doc, section) = profile(tag, outline);
    let (doc, solid) = mint(
        &doc,
        Node::Extrude {
            profile: section.into(),
            distance: mm(height),
            slide: editor_core::straight(),
        },
    );
    let edges = editor_core::all_edges(&eval(&doc), solid)
        .into_iter()
        .filter(|name| format!("{name:?}").contains(of))
        .collect();
    (doc, solid, edges)
}

fn plate(tag: &str) -> (ProfileDoc, RecipeNodeId, Vec<StableName>) {
    let outline = LoopProgram::Rectangle {
        centre: [mm(40.0), mm(25.0)].into(),
        width: mm(80.0),
        height: mm(50.0),
    };
    let (doc, plate, edges) = prism(tag, outline, 6.0, "LateralEdge");
    assert_eq!(edges.len(), 4, "the premise: four vertical edges");
    (doc, plate, edges)
}

fn failure(doc: &ProfileDoc, node: RecipeNodeId) -> Option<(Failure, NodeError)> {
    let ev = eval(doc);
    let e = crate::fixture::own_failure(&ev, node)?;
    Some((e.failure(doc, Speaker::of(doc)), e.clone()))
}

/// The size a failure says builds, in mm, for a reader working in mm: a
/// size that is a sum has no unit of its own to be told in.
fn size(failure: &Failure) -> Option<f64> {
    let n = failure.notation(Notation {
        length: quantity::MM,
        ..Notation::DEFAULT
    });
    failure.levers.iter().find_map(|l| match l {
        FailureLever::Slot {
            builds: Some(told), ..
        } => told
            .told_in(n)
            .to_string()
            .trim_end_matches(" mm")
            .parse()
            .ok(),
        _ => None,
    })
}

fn words(failure: &Failure) -> Vec<&'static str> {
    (failure.levers.iter())
        .filter_map(|l| match l {
            FailureLever::Words(words) => Some(*words),
            _ => None,
        })
        .collect()
}

/// **A blend refused at one member of a family says the size that
/// builds too**: the 80 × 50 × 6 mm plate, two vertical edges filleted
/// at `10 mm + 30 mm · scalar(k)`, `k = index(2)`. At `k = 1` it is the
/// 40 mm request that alone reads "24.9 mm builds" or "39.9 mm builds".
/// Red where the member's refusal is told whole, with no lever.
#[test]
fn a_blend_refused_at_one_member_of_a_family_states_a_size() {
    let (doc, plate, edges) = plate("remedy-member");
    let alone = mint(&doc, Node::fillet(plate, mm(40.0), edges[..2].to_vec()));
    let alone = failure(&alone.0, alone.1).expect("40 mm twice does not fit");
    assert!(size(&alone.0).is_some(), "the premise: alone it states one");
    let doc = crate::fixture::index(doc, "k", 2).0;
    let k = doc.var_named("k").expect("the index is declared");
    let k = Formula::count_to_scalar(Formula::var(k, Dimension::Count)).expect("a count");
    let radius = Formula::add(mm(10.0), Formula::mul(mm(30.0), k).unwrap()).unwrap();
    let (doc, family) = mint(&doc, Node::fillet(plate, radius, edges[..2].to_vec()));
    let doc = crate::fixture::yielded(doc, family);
    let (told, _) = failure(&doc, family).expect("the member at 40 mm is refused");
    assert_eq!(
        size(&told),
        size(&alone.0),
        "the member's refusal states no size: {} {:?}",
        told.headline(Notation::DEFAULT),
        told.levers
    );
}

/// **Half a rim is told to take the whole at every size asked**: one arc
/// of a Ø20 mm boss's top rim, chamfered. No size of it builds, and the
/// whole rim does at 5 mm. Red at 101 mm and over, where the least size
/// tried is still wider than the disc, so the last refusal is the
/// screen's and the lever that helps is not reached.
#[test]
fn half_a_rim_is_told_to_take_the_whole_at_every_size() {
    let disc = LoopProgram::Circle {
        centre: [mm(0.0), mm(0.0)].into(),
        radius: mm(10.0),
    };
    let (doc, boss, rim) = prism("remedy-disc", disc, 20.0, "RimEdge(End");
    assert_eq!(rim.len(), 2, "the premise: a rim of two arcs");
    let at = |edges: &[StableName], x: f64| {
        let (doc, node) = mint(&doc, Node::chamfer(boss, mm(x), edges.to_vec()));
        failure(&doc, node).map(|(told, _)| told)
    };
    assert!(at(&rim, 5.0).is_none(), "the premise: the whole rim builds");
    for x in [15.0, 40.0, 101.0, 150.0] {
        let told = at(&rim[..1], x).expect("half a rim is refused");
        assert_eq!(size(&told), None, "{x} mm: no size of half a rim builds");
        assert_eq!(words(&told).first(), Some(&RIM), "{x} mm");
    }
}

/// **A size far too big still finds the one that builds**: the whole
/// rim of that boss, chamfered. 9 mm builds, and at 99 mm the refusal
/// says a size. Red at 101 mm and over: the tries start from the size
/// asked, which the refusal measured against no room, and end at a
/// tenth of it.
#[test]
fn a_chamfer_ten_times_its_disc_states_a_size() {
    let disc = LoopProgram::Circle {
        centre: [mm(0.0), mm(0.0)].into(),
        radius: mm(10.0),
    };
    let (doc, boss, rim) = prism("remedy-far", disc, 20.0, "RimEdge(End");
    let at = |x: f64| {
        let (doc, node) = mint(&doc, Node::chamfer(boss, mm(x), rim.clone()));
        failure(&doc, node).map(|(told, _)| told)
    };
    assert!(at(9.0).is_none(), "the premise: 9 mm builds");
    for x in [15.0, 99.0, 101.0, 150.0] {
        let told = at(x).expect("wider than the disc");
        let Some(size) = size(&told) else {
            panic!("{x} mm: {}", told.headline(Notation::DEFAULT));
        };
        assert!(at(size).is_none(), "{x} mm: the stated {size} mm builds");
    }
}

/// **The text door says the size the pane says** (GUI-DESIGN G6: every
/// failure is one value said one way): the Python API raises
/// `NodeError`'s own text. Red where that text says "reduce the blend
/// size" and leaves out the 24.9 mm beside it at the pane.
#[test]
fn the_text_of_a_refusal_states_the_size_its_lever_does() {
    let (doc, plate, edges) = plate("remedy-text");
    let (doc, node) = mint(&doc, Node::fillet(plate, mm(40.0), edges[..2].to_vec()));
    let (told, error) = failure(&doc, node).expect("40 mm twice does not fit");
    let size = size(&told).expect("the lever states a size");
    let text = error.to_string();
    let metres = format!("{} m", size / 1000.0);
    assert!(
        text.contains(&metres) || text.contains(&format!("{size} mm")),
        "the lever says {size} mm builds, the text does not: {text}"
    );
}
