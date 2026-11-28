//! **A product of finished members carries their verdicts**
//! (`Framed::gathered`, `topo::gather_finished`): each member finished in its own
//! frame and placed by a joint, the aggregate finished by carrying, at
//! every scalar alike.
//!
//! The member is a union of two overlapping blocks (a Boolean's result,
//! a finished body at every scalar), copied twice into the world: once
//! turned about `z` by a joint (`theta`, `±0.03` rad), a few centimetres
//! off the axis, and once at rest. Finishing that product again from
//! values asks whether each turned edge's carrier starts at its turned
//! vertex, two enclosures of one point as wide as the joint, which plain
//! `Interval` cannot decide. A product of sweeps, whose leaves the switch
//! keeps at tier 2 over a box (`topo::AtRestPolicy::leaf`), is still
//! gathered as data and finished whole.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len, square};
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar, Held,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, TargetAxis, UnitSym, VarName,
    evaluate,
};
use geom_core::{Interval, Sym, SymBudget, Tol};

/// A block: a square of half-side 5 mm about `(cx, 0)`, extruded 1 cm.
fn block(r: &mut Recorder, cx: f64) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon(square(cx, 0.0, 0.005)).expect("finite corners")],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(0.01),
    })
}

/// The product: `member` copied turned by the joint at `x = 3 cm` and at
/// rest at `x = at_rest`, gathered. Returns the document and its
/// product's `⊔`.
fn product(finished: bool, at_rest: f64) -> (ProfileDoc, RecipeNodeId) {
    let (r, gather) = recorded(finished, at_rest);
    (r.doc, gather)
}

/// [`product`]'s recorder, to add to.
fn recorded(finished: bool, at_rest: f64) -> (Recorder, RecipeNodeId) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("theta"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Angle),
            distribution: Some(editor_core::Distribution::Uniform {
                lo: -0.03,
                hi: 0.03,
            }),
        }),
    });
    let a = block(&mut r, 0.0);
    let member = if finished {
        let b = block(&mut r, 0.004);
        let b = r.against(a, b, &editor_core::Frame::IDENTITY);
        r.insert(Node::Union {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        })
    } else {
        a
    };
    r.in_world_by(
        member,
        fixture::turned_to(
            [0.03, 0.0, 0.0],
            &[(
                TargetAxis::Z,
                Formula::named(VarName::from_static("theta"), Dimension::Angle),
            )],
        ),
    );
    r.in_world_by(member, fixture::turned_to([at_rest, 0.0, 0.0], &[]));
    r.assemble_world_copies();
    let gather = r
        .doc
        .product()
        .and_then(|var| r.doc.operation_of(var))
        .expect("the product is a gather");
    (r, gather)
}

/// A `⊔` of the two finished copies, cut by a block standing clear of
/// both: a cut of a `⊔` is a cut of each piece, assembled again
/// (`distribute::assembled`). Returns the document and the cut.
fn cut_product() -> (ProfileDoc, RecipeNodeId) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("theta"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: 0.02,
            display_unit: UnitSym::canonical_for(Dimension::Angle),
            distribution: Some(editor_core::Distribution::Uniform {
                lo: -0.03,
                hi: 0.03,
            }),
        }),
    });
    let a = block(&mut r, 0.0);
    let b = block(&mut r, 0.004);
    let b = r.against(a, b, &editor_core::Frame::IDENTITY);
    let member = r.insert(Node::Union {
        members: Bodies::spelled(vec![a.into(), b.into()]),
    });
    let turned = r.in_world_by(
        member,
        fixture::turned_to(
            [0.03, 0.0, 0.0],
            &[(
                TargetAxis::Z,
                Formula::named(VarName::from_static("theta"), Dimension::Angle),
            )],
        ),
    );
    let rest = r.in_world_by(member, fixture::turned_to([-0.03, 0.0, 0.0], &[]));
    let tool = block(&mut r, 0.0);
    let tool = r.in_world_by(tool, fixture::turned_to([0.0, 0.1, 0.0], &[]));
    let gather = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![turned.into(), rest.into()]),
    });
    let cut = r.insert(Node::Subtract {
        from: gather.into(),
        tool: tool.into(),
    });
    (r.doc, cut)
}

/// Options over the document's whole analyzed box.
fn over_the_box(doc: &ProfileDoc) -> EvalOptions {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    }
}

/// The gather's body as its value holds it.
fn held<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    gather: RecipeNodeId,
) -> Held<T> {
    if let Some(e) = ev.node_error(gather) {
        panic!("the gather builds: {:?}", e.kind);
    }
    ev.value(gather)
        .and_then(|v| v.payload.one_body().flatten())
        .expect("the gather holds one body")
        .holding()
        .clone()
}

/// **A product of finished members under a boxed joint is a finished
/// body at both box scalars**, and the product's census gathers it too.
/// Before the gather carried, its graft was a leaf there and its taker
/// finished it from values, refusing on the turned endpoints at plain
/// `Interval`.
#[test]
fn a_product_of_finished_members_under_a_boxed_joint_finishes_at_the_box_scalars() {
    let tol = Tol::witness();
    let (doc, gather) = product(true, -0.03);
    let opts = over_the_box(&doc);
    let ev: Evaluation<Interval> = evaluate(&doc, None, &CancelToken::new(), &opts, tol);
    let body = held(&ev, gather);
    assert!(
        matches!(body, Held::Finished(_)),
        "Interval: the gather holds a finished body"
    );
    body.finished(tol)
        .expect("Interval: the taker takes it as it is");
    // The census's own questions between the copies are its own, read
    // over the box; what is pinned is that its gather finishes.
    editor_core::product_recorded(&doc, &ev, tol)
        .unwrap_or_else(|e| panic!("Interval: the product's census gathers: {e:?}"));
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (finished, _) = geom_core::sym::with_session(budget, || {
        let ev: Evaluation<Sym<Interval>> = evaluate(&doc, None, &CancelToken::new(), &opts, tol);
        let body = held(&ev, gather);
        matches!(body, Held::Finished(_)) && body.finished(tol).is_ok()
    });
    assert!(finished, "Sym<Interval>: the gather holds a finished body");
}

/// **A product of sweeps is gathered as data while the switch lives**:
/// a sweep's leaf is tier 2 alone over a box, so no lane carries it, and
/// at `f64` its aggregate is finished whole at the gather, once.
#[test]
fn a_product_of_sweeps_is_finished_whole_while_their_leaves_are_not_finished() {
    let tol = Tol::witness();
    let (doc, gather) = product(false, -0.03);
    let ev: Evaluation<Interval> =
        evaluate(&doc, None, &CancelToken::new(), &over_the_box(&doc), tol);
    let body = held(&ev, gather);
    // The switch's state, read off its own type: whether a box scalar's
    // taker finishes its leaf.
    let tier_2 = <Interval as topo::AtRestPolicy>::TAKE_FINISHES;
    assert_eq!(
        matches!(body, Held::Leaf(_)),
        tier_2,
        "Interval: a gather of sweeps is a leaf exactly while the box scalars' leaf is tier 2"
    );
    #[cfg(debug_assertions)]
    if tier_2 {
        let before = topo::finishes_on_this_thread();
        let ev: Evaluation<f64> = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        let _ = held(&ev, gather);
        // The block's own finish, and the aggregate's, from values.
        let finishes = topo::finishes_on_this_thread() - before;
        assert_eq!(
            finishes, 2,
            "f64: the block finishes once and the sweeps' aggregate once more, from values"
        );
    }
}

/// **Every lane logs the same gather**: what the product's node logs,
/// then what a door that takes its body logs taking it, is the same at
/// `f64` and at `Interval` on the nominal, so a drive's witness and its
/// leaf compare equal there. Red if one lane carried what the other
/// derived: the derived lane's body is finished again where it is taken.
#[test]
fn a_gather_of_finished_members_logs_one_vector_at_every_lane() {
    let tol = Tol::witness();
    let (doc, gather) = product(true, -0.03);
    macro_rules! logged {
        ($t:ty) => {{
            let ev: Evaluation<$t> = evaluate(
                &doc,
                None,
                &CancelToken::new(),
                &EvalOptions::default(),
                tol,
            );
            let mut log = ev
                .value(gather)
                .map(|v| v.verdicts.to_vec())
                .expect("the gather builds");
            let bracket = geom_core::k_stats::Bracket::open();
            held(&ev, gather).finished(tol).expect("its body is taken");
            log.extend(bracket.finish().verdicts);
            log
        }};
    }
    assert_eq!(
        logged!(f64),
        logged!(Interval),
        "the gather's and its taker's verdict log at f64 and at Interval"
    );
}

/// **A cut of a `⊔` of finished members carries at a box scalar**: each
/// piece is cut by itself and the pieces assembled again
/// (`distribute::assembled`) through the same gather, which finishes
/// nothing: at plain `Interval` on the nominal turn the cut builds, and
/// its evaluation runs the finishes of its operands and of each piece's
/// cut, none of the assembly. A gather that derived its aggregate runs
/// one more.
#[cfg(debug_assertions)]
#[test]
fn a_cut_of_a_gather_of_finished_members_carries_at_interval() {
    let tol = Tol::witness();
    let (doc, cut) = cut_product();
    let before = topo::finishes_on_this_thread();
    let ev: Evaluation<Interval> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let finishes = topo::finishes_on_this_thread() - before;
    if let Some(e) = ev.node_error(cut) {
        panic!("Interval: the cut builds: {:?}", e.kind);
    }
    assert_eq!(
        finishes, 6,
        "Interval: the cut's evaluation finishes its operands and each piece's cut, and the \
         assembly none (measured 6)"
    );
}

/// **The product's body measures through its members' kept
/// certificates**, at `f64`: two copies of a union of two blocks, `1.4e-6`
/// m³ each, read through the carried runs and the same as a finish of the
/// body from values reads. A gather that carried another part's runs, or
/// fewer of them, reds here.
#[test]
fn a_products_body_measures_through_its_members_kept_certificates() {
    let tol = Tol::witness();
    let (doc, gather) = product(true, -0.03);
    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let Held::Finished(body) = held(&ev, gather) else {
        panic!("f64: the gather of finished members holds a finished body")
    };
    let settle = || topo::Settle::Resolution(quantity::Length::from_meters(tol.get().eps));
    let carried = body
        .measure(settle())
        .expect("the carried certificate measures");
    let derived = topo::finish(topo::Body::clone(&body), tol)
        .expect("the product finishes from values at f64")
        .measure(settle())
        .expect("the derived certificate measures");
    let (c, d) = (carried.enclosure.volume, derived.enclosure.volume);
    let close = |a: f64, b: f64| (a - b).abs() <= 16.0 * f64::EPSILON * a.abs().max(b.abs());
    assert!(close(c, d), "the carried volume {c:e} is the derived {d:e}");
    assert!(
        (c - 2.8e-6).abs() <= 1e-15,
        "two copies of the union, 2.8e-6: {c:e}"
    );
}

/// **What lies between members is still asked, at `f64`**: two finished
/// copies standing in one place are carried into one finished body, and
/// the product's census, which reads that body, finds them: an `Ok` census
/// naming a finding.
#[test]
fn two_copies_in_one_place_are_found_overlapping_at_f64() {
    let tol = Tol::witness();
    let (doc, _) = product(true, 0.03);
    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let census = editor_core::product_recorded(&doc, &ev, tol).map(|p| p.census);
    assert!(
        matches!(&census, Ok(found) if !found.is_empty()),
        "f64: the census finds the two copies overlapping: {census:?}"
    );
}

/// **What the census reads between carried members at plain `Interval`
/// over the joint's box: undecided, in one place and apart alike.** The
/// gather carries both copies finished; the census between them reads its
/// residuals over the turned copy's box and escalates whether the copies
/// overlap or stand 6 cm apart, so at this scalar it tells neither from
/// the other (`work/boxfinish/the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart.md`).
#[test]
fn at_interval_the_census_between_carried_members_reads_undecided_in_one_place_and_apart() {
    let tol = Tol::witness();
    for (what, at_rest) in [("in one place", 0.03), ("apart", -0.03)] {
        let (doc, _) = product(true, at_rest);
        let ev: Evaluation<Interval> =
            evaluate(&doc, None, &CancelToken::new(), &over_the_box(&doc), tol);
        let census = editor_core::product_recorded(&doc, &ev, tol)
            .map(|p| p.census)
            .unwrap_or_else(|e| panic!("{what}: the product gathers: {e:?}"));
        assert!(
            !census.is_empty()
                && census.iter().all(|f| matches!(
                    f,
                    topo::ValidationError::CensusEscalated { .. }
                        | topo::ValidationError::CensusUndecidable { .. }
                )),
            "{what}: the census escalates and finds nothing definite: {census:?}"
        );
    }
}
