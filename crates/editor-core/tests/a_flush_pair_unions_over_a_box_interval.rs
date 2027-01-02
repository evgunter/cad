//! **A body slid along another builds over a box on its slide as it does at
//! its nominal**: every decision of the `f64` build, in its order, and none
//! left open, which is what certifies a leaf. Each row boxes one variable,
//! declared for the slide and written where the body slides.
//!
//! - A block flush inside another, slid along the edges they share: the
//!   union and the intersection. Red if a closed foot's gap is read under
//!   a bound that is an unknown over the box: it reads up to several of the
//!   box's widths off zero.
//! - A die's pip slid across its face: the section site's foot is a closed
//!   one with no reach, so its residual is read alone and is zero at every
//!   member. Red if it is read under such a bound: the `Subtract` refuses at
//!   `SectionSiteRead::SiteFootAlong`.
//!
//! - A disc standing on another of its radius, turned about their axis:
//!   the union. Red if a re-chart drops the row of an edge it restates at
//!   the box scalar alone: the faces the rows went from are minted again
//!   later, and the two records part.
//!
//! The blocks are held off centre and centred. Centred, the middles of their
//! long edges are one point at the nominal alone: red if the edges' shared
//! run is read at both middles and not by its length, since whether the two
//! are one point is then asked, and is open over the box.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::eval::NodeValue;
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, Coord, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, TargetAxis, UnitSym, VarDecl,
    VarName,
};
use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Sign, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::{in_world_by, insert, len, step, turned_to, value_slot};

/// A node's record: each decision's name, sign and role, in order.
fn record<T: Decide + topo::AtRestPolicy>(
    node: &NodeValue<T>,
) -> Vec<(geom_core::Predicate, Sign, Role)> {
    node.verdicts
        .iter()
        .map(|v| (v.predicate, v.sign, v.role))
        .collect()
}

/// **Each of `nodes` over the box `±w` on the variable named `slide` holds
/// the `f64` build's record**, whole and in order, and leaves nothing open.
fn certifies_over_its_slide(doc: &ProfileDoc, slide: &str, nodes: &[(RecipeNodeId, &str)], w: f64) {
    let witness: Evaluation<f64> = evaluate(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let slide = doc.var_named(slide).expect("the slide's variable");
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(
            slide,
            BoxAxis::Varying { lo: -w, hi: w },
        )])))),
        ..EvalOptions::default()
    };
    let dials = SymbolicDials::default();
    let (boxed, _) =
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            evaluate::<Sym<Interval>>(doc, None, &CancelToken::new(), &opts, Tol::witness())
        });
    for &(node, what) in nodes {
        let what = format!("the {what}, slide ±{w:e}");
        let got = boxed
            .usable(node)
            .unwrap_or_else(|standing| panic!("{what}: {standing}: {:?}", boxed.node_error(node)));
        assert!(
            got.escalations.is_empty(),
            "{what}, leaves {} open: {:?}",
            got.escalations.len(),
            got.escalations.first()
        );
        let (at_f64, over_box) = (
            record(witness.usable(node).expect("the f64 build")),
            record(got),
        );
        let part = at_f64.iter().zip(&over_box).position(|(a, b)| a != b);
        assert!(
            part.is_none() && at_f64.len() == over_box.len(),
            "{what}, records as the f64 build does: {} and {}, parting at {part:?} ({:?}, {:?})",
            at_f64.len(),
            over_box.len(),
            part.map(|i| at_f64[i]),
            part.map(|i| over_box[i]),
        );
    }
}

/// The block `[0, 2]` long with a block over `inner` flush inside it, the
/// second slid along the first by a variable: the union and the intersection.
fn a_flush_block_slides(inner: (f64, f64)) {
    let doc = ProfileDoc::empty_derived("flush-pair-over-a-box", Tol::witness());
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    let (doc, b) = block_on(doc, a, inner, (0.0, 1.0), 0.0, 1.0);
    let name = || VarName::from_static("slide");
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name(),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: None,
            }),
        },
    );
    let slot = value_slot(&doc, b, Coord::slide(TargetAxis::X));
    let (doc, _) = step(
        doc,
        DocEdit::SetParam {
            node: b,
            slot,
            value: Formula::named(name(), Dimension::Length).into(),
            fresh: Vec::new(),
        },
    );
    let members = || Bodies::spelled(vec![a.into(), b.into()]);
    let (doc, union) = insert(doc, Node::Union { members: members() });
    let (doc, common) = insert(doc, Node::Intersect { members: members() });
    certifies_over_its_slide(
        &doc,
        "slide",
        &[(union, "union"), (common, "intersection")],
        1e-2,
    );
}

#[test]
fn a_block_flush_inside_another_unions_and_intersects_over_a_box_on_its_slide() {
    a_flush_block_slides((0.375, 1.5));
}

#[test]
fn a_block_flush_inside_another_and_centred_on_it_does_too() {
    a_flush_block_slides((0.5, 1.5));
}

#[test]
fn a_dies_pip_subtracts_over_a_box_on_its_slide() {
    let die = crate::corpus::die_pips::document_sliding_its_pip("slide");
    let pip = die.result.expect("the die's pip");
    certifies_over_its_slide(&die.doc, "slide", &[(pip, "pip")], 1e-3);
}

/// Two discs of one radius on one axis, the second standing on the first
/// with its seams off the first's, turned by `spun`. The placement writes
/// all six coordinates, so the turn is the only one with a variable.
#[test]
fn a_disc_standing_on_another_unions_over_a_box_on_its_turn() {
    let disc = |doc: ProfileDoc, phase: f64| {
        let (doc, profile) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::circle_split(0.0, 0.0, 1.0, 2, phase)
                        .unwrap()
                        .into(),
                ],
                ids: Vec::new(),
                on: None,
            }),
        );
        insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        )
    };
    let doc = ProfileDoc::empty_derived("a-disc-on-a-disc", Tol::witness());
    let (doc, a) = disc(doc, 0.0);
    let (doc, b) = disc(doc, 0.7);
    let name = || VarName::from_static("spun");
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name(),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Angle,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Angle),
                distribution: None,
            }),
        },
    );
    let placed = |doc, disc: RecipeNodeId, spin: Formula, up: f64| {
        let at = turned_to([0.0, 0.0, up], &[(TargetAxis::Z, spin)]);
        in_world_by(doc, disc, at)
    };
    let (doc, a) = placed(doc, a, Formula::zero(Dimension::Angle), 0.0);
    let (doc, b) = placed(doc, b, Formula::named(name(), Dimension::Angle), 1.0);
    let members = Bodies::spelled(vec![a.into(), b.into()]);
    let (doc, union) = insert(doc, Node::Union { members });
    certifies_over_its_slide(&doc, "spun", &[(union, "union of the discs")], 1e-6);
}

/// Two discs of the radius `a + b`, `0.1 + 0.2`, one standing on the other
/// about one axis, their seams apart; the second's sum is spelled
/// `b + a` where `swapped`.
fn discs_of_a_summed_radius(swapped: bool) -> (ProfileDoc, RecipeNodeId) {
    let read = |n| Formula::named(VarName::from_static(n), Dimension::Length);
    let mut doc = ProfileDoc::empty_derived("discs-of-a-summed-radius", Tol::witness());
    for (name, value) in [("a", 0.1), ("b", 0.2)] {
        doc = step(
            doc,
            DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, value)),
            },
        )
        .0;
    }
    let mut members = Vec::new();
    for (phase, up, [x, y]) in [
        (0.0, 0.0, ["a", "b"]),
        (0.7, 1.0, if swapped { ["b", "a"] } else { ["a", "b"] }),
    ] {
        let profile;
        (doc, profile) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::CircleSplit {
                        centre: [
                            Formula::zero(Dimension::Length),
                            Formula::zero(Dimension::Length),
                        ],
                        radius: Formula::add(read(x), read(y)).unwrap(),
                        n: 2,
                        phase: Formula::literal(phase, Dimension::Angle).unwrap(),
                    }
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            }),
        );
        let disc;
        (doc, disc) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        let placed;
        (doc, placed) = in_world_by(doc, disc, turned_to([0.0, 0.0, up], &[]));
        members.push(placed.into());
    }
    let members = Bodies::spelled(members);
    insert(doc, Node::Union { members })
}

/// Holds the discs' union to a build at `T` that asks whether two bounds
/// meet as often as the `f64` build does. The whole records part elsewhere
/// at the bare box (`EdgeFacePose::Clearance`), so they are not compared.
fn discs_unite<T: editor_core::eval::OwnRecord>(
    swapped: bool,
    evaluated: impl FnOnce(&ProfileDoc) -> Evaluation<T>,
) {
    let (doc, union) = discs_of_a_summed_radius(swapped);
    let ev = evaluated(&doc);
    let got = ev
        .usable(union)
        .unwrap_or_else(|_| panic!("swapped {swapped}: {:?}", ev.node_error(union)));
    let opts = EvalOptions::default();
    let float: Evaluation<f64> = evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
    let (at_f64, over_box) = (
        record(float.usable(union).expect("the f64 build")),
        record(got),
    );
    let asked = |of: &[(geom_core::Predicate, Sign, Role)]| {
        let bounds = geom_brep::claim::ClaimRead::BoundsMeet;
        let bounds = geom_core::decision::Decision::erased(bounds);
        of.iter().filter(|(name, ..)| *name == bounds).count()
    };
    assert!(asked(&at_f64) > 0, "the walls' two bounds are read");
    assert_eq!(asked(&at_f64), asked(&over_box), "swapped {swapped}");
}

fn over_the_first_addend(w: f64, swapped: bool) {
    discs_unite::<Sym<Interval>>(swapped, |doc| {
        let a = doc.var_named("a").unwrap();
        let axis = BoxAxis::Varying {
            lo: 0.1 - w,
            hi: 0.1 + w,
        };
        let opts = EvalOptions {
            param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(a, axis)])))),
            ..EvalOptions::default()
        };
        let dials = SymbolicDials::default();
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            evaluate(doc, None, &CancelToken::new(), &opts, Tol::witness())
        })
        .0
    });
}

/// **Discs whose one radius is a sum unite at the bare box scalar as at
/// `f64`**: the radius is known to a rounding.
#[test]
fn discs_of_a_summed_radius_unite_at_f64_and_at_the_bare_box() {
    let opts = EvalOptions::default();
    discs_unite::<f64>(false, |doc| {
        evaluate(doc, None, &CancelToken::new(), &opts, Tol::witness())
    });
    discs_unite::<Interval>(false, |doc| {
        evaluate(doc, None, &CancelToken::new(), &opts, Tol::witness())
    });
}

/// The same at the drive's scalar, at the nominal.
#[test]
fn discs_of_a_summed_radius_unite_at_the_drives_scalar() {
    over_the_first_addend(0.0, false);
}

/// The same over a box, the second disc's sum written the other way round.
#[test]
fn discs_of_a_swapped_sum_unite_over_a_box() {
    over_the_first_addend(1e-12, true);
}
