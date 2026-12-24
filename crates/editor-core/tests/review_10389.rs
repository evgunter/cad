//! **What a leaning extrude's slides carry through a document** (D10
//! `[variables.kinds]`, the `Profile` bullet): a slide's derivative is
//! its difference, one passing through zero renames nothing, a split and
//! its inline keep each on its own axis, and a slide is a length.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, len, len2};
use crate::intent_s6_c_trace::eval;
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeValue, FreeVar, LoopProgram, Node,
    ProfileDoc, ProfileProgram, RecipeNodeId, SketchAxis, SlotId, VarDecl, VarName, all_edges,
    all_faces, all_vertices, vertex_position,
};
use geom_core::{Dual64, Tol};

fn named(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

fn declare(doc: ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let def = VarDecl::Free(FreeVar::continuous(Dimension::Length, value));
    fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def,
        },
    )
    .0
}

fn set(doc: ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let var = doc.var_named(name).unwrap().into();
    let value = FreeValue::Continuous(value);
    fixture::step(doc, DocEdit::SetVarValue { var, value }).0
}

fn write(doc: ProfileDoc, node: RecipeNodeId, slot: SlotId, value: Formula) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node,
        slot,
        value: value.into(),
        fresh: Vec::new(),
    };
    fixture::step(doc, edit).0
}

const FOOT: [(f64, f64); 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];

fn leaning(
    loops: Vec<LoopProgram<Formula>>,
    depth: Formula,
    slide: [Formula; 2],
) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("review-10389", Tol::witness());
    let doc = declare(declare(doc, "d", 1.5), "s", 0.0);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: depth,
            slide,
        },
    )
}

fn polygon() -> Vec<LoopProgram<Formula>> {
    vec![LoopProgram::polygon(FOOT).unwrap()]
}

/// **A slide passing through zero renames nothing**, and moves the far
/// end alone.
#[test]
fn a_slide_through_zero_keeps_every_name() {
    for depth in [named("d"), Formula::neg(named("d")).unwrap()] {
        let (doc, node) = leaning(
            polygon(),
            depth,
            [named("s"), Formula::zero(Dimension::Length)],
        );
        let read = |s: f64| {
            let doc = set(doc.clone(), "s", s);
            let ev = eval(&doc);
            let at: Vec<_> = all_vertices(&ev, node)
                .into_iter()
                .map(|v| (vertex_position(&ev, node, &v).unwrap(), v))
                .collect();
            (all_faces(&ev, node), all_edges(&ev, node), at)
        };
        let (faces, edges, still) = read(0.0);
        for s in [-0.75, 1e-13, 1e-8, 0.75, 30.0, 0.0] {
            let (f, e, at) = read(s);
            assert_eq!((&f, &e), (&faces, &edges), "at {s}");
            let mut moved = 0;
            for ((p, name), (q, was)) in at.iter().zip(&still) {
                assert_eq!(name, was);
                let off = p.x - q.x;
                assert!((p.y - q.y).abs() + (p.z - q.z).abs() < 1e-12, "at {s}");
                if q.z.abs() > 1.0 {
                    assert!((off - s).abs() < 1e-12, "at {s}: {off}");
                    moved += 1;
                } else {
                    assert!(off.abs() < 1e-12, "at {s}: {off}");
                }
            }
            assert_eq!(moved, 4);
        }
    }
}

/// **A slide's derivative through the wiring is its difference**, at a
/// slide of zero, for a boss and a pocket's tool.
#[test]
fn a_slides_derivative_is_its_difference() {
    for (sign, s0) in [(1.0, 0.0), (-1.0, 0.0), (1.0, 0.6), (-1.0, -0.6)] {
        let depth = Formula::mul(
            Formula::literal(sign, Dimension::Scalar).unwrap(),
            named("d"),
        )
        .unwrap();
        // One variable on both axes, twice as fast along y.
        let twice = Formula::mul(
            Formula::literal(2.0, Dimension::Scalar).unwrap(),
            named("s"),
        )
        .unwrap();
        let (doc, node) = leaning(polygon(), depth, [named("s"), twice]);
        let doc = set(doc, "s", s0);
        let seeding = editor_core::Seeding::one(doc.var_named("s").unwrap());
        let opts = EvalOptions {
            seeding,
            ..EvalOptions::default()
        };
        let ev = editor_core::test_support::evaluate_any::<Dual64>(
            &doc,
            None,
            &CancelToken::new(),
            &opts,
            Tol::witness(),
        );
        let h = 1e-4;
        let (up, down) = (
            eval(&set(doc.clone(), "s", s0 + h)),
            eval(&set(doc.clone(), "s", s0 - h)),
        );
        for v in all_vertices(&up, node) {
            let [a, b] = [&up, &down].map(|ev| vertex_position(ev, node, &v).unwrap());
            let p = vertex_position(&ev, node, &v).unwrap();
            for (got, want) in [
                (p.x.deriv, (a.x - b.x) / (2.0 * h)),
                (p.y.deriv, (a.y - b.y) / (2.0 * h)),
                (p.z.deriv, (a.z - b.z) / (2.0 * h)),
            ] {
                assert!((got - want).abs() < 1e-9, "{sign} {s0}: {got} for {want}");
            }
        }
    }
}

/// **A slide takes a length**, and a save from before it refuses, saying
/// to write it again.
#[test]
fn a_slide_refuses_an_angle_and_a_save_without_one() {
    let (doc, node) = leaning(polygon(), named("d"), editor_core::straight());
    for axis in [SketchAxis::X, SketchAxis::Y] {
        let edit = DocEdit::SetParam {
            node,
            slot: SlotId::Slide(axis),
            value: Formula::literal(0.2, Dimension::Angle).unwrap().into(),
            fresh: Vec::new(),
        };
        let refused = doc
            .apply(&edit, Tol::witness())
            .err()
            .expect("an angle is no slide");
        assert!(
            refused
                .to_string()
                .contains("needs a length expression, got an angle"),
            "{refused}"
        );
    }
    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    let slide = text.find("\"slide\"").expect("a slide is saved");
    let at = text[..slide].rfind(',').unwrap();
    let end = slide + text[slide..].find(']').unwrap() + 1;
    let old = format!("{}{}", &text[..at], &text[end..]);
    let refused = editor_core::load(&old, Tol::witness())
        .err()
        .expect("an older save refuses");
    let said = refused.to_string();
    assert!(
        said.contains("missing field `slide`") && said.contains("regenerate the file"),
        "{said}"
    );
}

/// **A split and its inline keep each slide on its own axis**: the part
/// a leaning extrude is cut into builds it leaning as it did, and
/// inlined it is the document's extrude again.
#[test]
fn a_split_and_its_inline_keep_each_slide_on_its_axis() {
    use fixture::resolver::{PartStore, with_resolver};
    let by = [0.5, -0.25, 1.5];
    let (doc, node) = leaning(polygon(), len(by[2]), len2([by[0], by[1]]));
    let (doc, _) = fixture::place(doc, node);
    let read = |doc: &ProfileDoc| {
        let ids = doc.ids();
        ids.iter().find_map(|&id| {
            let by = editor_core::extrude_translation(doc.node(id)?, doc.nominal_env())?;
            Some(by.to_array())
        })
    };
    assert_eq!(read(&doc), Some(by));
    let cut = std::collections::BTreeSet::from_iter(doc.ids().iter().copied());
    let id = editor_core::DocumentId::derive("review-10389-part");
    let out = fixture::split_world(&doc, &cut, id, Tol::witness(), None).expect("it splits");
    assert_eq!(read(&out.part), Some(by), "the part's");
    let mut store = PartStore::default();
    store.insert(out.part.clone(), Tol::witness());
    let resolver = with_resolver(store).resolver.unwrap();
    let back = editor_core::inline(&out.remainder, out.instance, &resolver, Tol::witness());
    assert_eq!(read(&back.expect("it inlines").doc), Some(by), "inlined");
}
