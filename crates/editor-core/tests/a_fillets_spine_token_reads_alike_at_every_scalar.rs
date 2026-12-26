//! **A fillet's spine token reads alike at every scalar**
//! (`work/boxfinish/a-fillets-spine-token-is-matched-by-value-equality-which-the-symbolic-scalar-answers-false.md`).
//!
//! The lantern's mouth rim, filleted: a torus band whose spine radius
//! is a computed number with rounding width at an enclosure scalar.
//! Predicate 3 decides the
//! spine regular and the post-battery mint makes the band's ring from
//! its token. At `f64` and at plain `Interval` (at the nominal) the fillet builds; at
//! `Sym<Interval>` it refused `SurgeryInvariant` ("a band reached the
//! mint with no spine-regularity token ..."), with nothing logged,
//! because the token was matched to its record by a value equality that
//! scalar answers false (BOXFINISH M30 section 6).
//!
//! Each row holds the fillet node's standing at the scalars: at the
//! nominal (the box a drive's witness reads, here one of no axes: the
//! radius is a constant of the analysis) and over a box of real width
//! on the radius, which makes it a symbol of the replay.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar, Node, ProfileDoc,
    RecipeNodeId, Stand, VarDecl, VarId, VarName,
};
use geom_core::sym::with_session_rules;
use geom_core::{Interval, Sym, SymBudget, SymRules, Tol};

use crate::fixture::{self, ang, insert, on_frame, revolve_about, step};

/// The fillet's radius, a free length so a box can widen it.
const RADIUS: f64 = 0.04;

/// The lantern of `blend5_r1_probes` (mouth `(1.0, 0.6)`, top
/// `(0.8, 0.9)`: a cone-on-cone rim) with its mouth rim filleted at the
/// free length `radius`. Returns the document, the fillet and the
/// radius variable.
fn filleted_lantern() -> (ProfileDoc, RecipeNodeId, VarId) {
    let doc = ProfileDoc::empty_derived("spine_token_lantern", Tol::witness());
    let name = VarName::new("radius").expect("a valid name");
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, RADIUS)),
        },
    );
    let radius = doc.resolve_var(&name.into()).expect("declared");
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![
            (0.2, 0.0),
            (0.6, 0.0),
            (0.6, 0.3),
            (1.0, 0.6),
            (0.8, 0.9),
            (0.35, 1.2),
            (0.2, 1.2),
        ]],
    );
    let (doc, revolve) = insert(
        doc,
        revolve_about(
            profile,
            (0.0, 0.0),
            fixture::along_y(),
            ang(std::f64::consts::TAU),
        ),
    );
    let rim = editor_core::band_rim(revolve, fixture::vpiece(&doc, revolve, 0, 3));
    let (doc, fillet) = insert(
        doc,
        Node::Fillet {
            radius: Formula::var(radius, Dimension::Length),
            selection: editor_core::Operand::select(
                editor_core::Operand::output(revolve, 0),
                vec![rim],
            ),
        },
    );
    (doc, fillet, radius)
}

/// A box on the radius alone, offsets `[-w, w]`.
fn on_radius(radius: VarId, w: f64) -> ParamBox {
    ParamBox::from_axes(BTreeMap::from([(
        radius,
        BoxAxis::Varying { lo: -w, hi: w },
    )]))
}

fn opts(box_: Option<ParamBox>) -> EvalOptions {
    EvalOptions {
        param_box: box_.map(Arc::new),
        ..EvalOptions::default()
    }
}

/// The fillet's standing in `ev`: `Ok(())` where it built, its error
/// and the escalations it logged otherwise.
fn standing<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    fillet: RecipeNodeId,
) -> Result<(), String> {
    match (ev.stand(fillet), crate::fixture::own_failure(ev, fillet)) {
        (Ok(Stand::Value(_)), _) => Ok(()),
        (_, Some(e)) => Err(format!(
            "{:?}; escalations logged: {:?}",
            e.kind,
            e.escalations
                .iter()
                .map(geom_core::k_stats::Escalation::predicate)
                .collect::<Vec<_>>()
        )),
        (other, _) => Err(format!("no result of its own: {other:?}")),
    }
}

fn at_sym(doc: &ProfileDoc, box_: ParamBox) -> Evaluation<Sym<Interval>> {
    let budget = SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    };
    let (ev, _) = with_session_rules(budget, SymRules::shipped(), || {
        evaluate::<Sym<Interval>>(
            doc,
            None,
            &CancelToken::new(),
            &opts(Some(box_)),
            Tol::witness(),
        )
    });
    ev
}

/// At the nominal the fillet builds at `f64`, at `Interval` and at
/// `Sym<Interval>`, over the box a drive's witness reads (no axes: the
/// radius has no tolerance). Red on main at the third.
#[test]
fn a_fillet_whose_spine_has_rounding_width_builds_at_every_scalar_at_the_nominal() {
    let (doc, fillet, _) = filleted_lantern();
    let nominal = ParamBox::from_axes(BTreeMap::new());
    let f: Evaluation<f64> = evaluate(&doc, None, &CancelToken::new(), &opts(None), Tol::witness());
    assert_eq!(standing(&f, fillet), Ok(()), "f64");
    let iv: Evaluation<Interval> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &opts(Some(nominal.clone())),
        Tol::witness(),
    );
    assert_eq!(standing(&iv, fillet), Ok(()), "Interval at the nominal");
    let sy = at_sym(&doc, nominal);
    assert_eq!(
        standing(&sy, fillet),
        Ok(()),
        "Sym<Interval> at the nominal"
    );
}

/// Over a box of real width on the radius (half-width 1e-11) the spine
/// is an enclosure as wide as the box makes it, and the radius a symbol
/// of the replay. At `Sym<Interval>` the fillet passes the post-battery
/// mint, and either builds or refuses after it,
/// in the surgery: today its contact edge's description escalates on
/// `geom_brep::EnvelopeRead::MapResidual` (a reading over a box of real width where plain
/// `Interval` decides, the BOXFINISH read door's ground). Red on main,
/// where `Sym<Interval>` refused at the mint (`SurgeryInvariant`,
/// nothing logged). Plain `Interval` built it over the same box until
/// `boxfinish/plain-box-lane`; it no longer binds a span of width
/// (ERROR-DESIGN E1), so the row reads the pair alone.
///
/// Pinned red at the least ε, where the contact edge escalates on
/// `geom_brep::CertifyRead::TangentGapHullSup` instead:
/// `work/boxfinish/a-fillet-over-a-box-on-its-radius-escalates-its-contact-edge-on-the-touch-hull-at-1e-12.md`.
#[test]
fn a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the lantern's fillet over a box on its radius",
        &[
            "left: Some(\"geom_brep::CertifyRead::TangentGapHullSup\")",
            "right: Some(\"geom_brep::EnvelopeRead::MapResidual\")",
        ],
        a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair_row,
    );
}

/// The row [`a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair`]
/// runs, under its pin.
fn a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair_row() {
    let (doc, fillet, radius) = filleted_lantern();
    let box_ = on_radius(radius, 1e-11);
    let sy = at_sym(&doc, box_);
    match (sy.stand(fillet), crate::fixture::own_failure(&sy, fillet)) {
        (Ok(Stand::Value(_)), _) => {}
        (_, Some(e)) => {
            let editor_core::NodeErrorKind::Blend {
                error: sweep::blend::BlendError::Op { site, source },
                ..
            } = &e.kind
            else {
                panic!("Sym<Interval> refuses before the surgery: {:?}", e.kind);
            };
            assert_eq!(*site, "surgery contact edge", "{:?}", e.kind);
            let topo::EulerOpError::DescriptionUncertified {
                error: geom_brep::CertifyError::Escalated { cause, .. },
                ..
            } = source.as_ref()
            else {
                panic!("the contact edge refuses on another cause: {source:?}");
            };
            assert_eq!(
                cause.predicate,
                Some(geom_brep::EnvelopeRead::MapResidual.erased()),
                "{cause:?}"
            );
            assert!(
                e.escalations
                    .iter()
                    .any(|x| x.predicate() == geom_brep::EnvelopeRead::MapResidual.erased()),
                "and it is logged"
            );
        }
        (other, _) => panic!("no result of its own: {other:?}"),
    }
}
