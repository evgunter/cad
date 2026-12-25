//! **Two copies of a boxed loft in one place are censused as at the
//! nominal.** A loft whose lower section is `p = 0.5 ± 0.01` m wide,
//! placed twice at the identity: each rail of one copy lies along its
//! rail in the other, two of them moving with `p`. The product's census
//! reads those rails as runs on their nets
//! (`geom_brep::curve_pair`'s walk, "One spline, first"), so it answers
//! over the box what it answers at `f64`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use core::mem::{Discriminant, discriminant};

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Evaluation, ProfileDoc, product_recorded};
use geom_core::{Decide, Interval, Sym, Tol};
use topo::{CensusContact, EdgeKey, ValidationError};

/// The product's census: each finding's kind in order, and the pairs of
/// edges read overlapping along one curve.
fn census<T: Decide + topo::AtRestPolicy>(
    doc: &ProfileDoc,
    evaluation: &Evaluation<T>,
) -> (Vec<Discriminant<ValidationError>>, Vec<[EdgeKey; 2]>) {
    let product = product_recorded(doc, evaluation, Tol::witness()).expect("the copies gather");
    let runs = product
        .census
        .iter()
        .filter_map(|e| match e {
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeEdgeOverlap { a, b },
                ..
            } => Some([*a, *b]),
            _ => None,
        })
        .collect();
    (product.census.iter().map(discriminant).collect(), runs)
}

/// `loft` placed twice in one place, censused at `f64` and over its
/// variable's `± 0.01`: the four pairs of rails overlap, and every other
/// finding is of the same kind in the same order.
fn censused_alike((doc, loft): (ProfileDoc, editor_core::RecipeNodeId), label: &str) {
    let (doc, _) = crate::fixture::place(doc, loft);
    let (doc, _) = crate::fixture::place(doc, loft);
    let nominal: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let (kinds, runs) = census(&doc, &nominal);
    assert_eq!(
        runs.len(),
        4,
        "{label}: each rail lies along its copy: {runs:?}"
    );

    let half = 0.01;
    let axes = std::collections::BTreeMap::from([(
        crate::eval10_section_reads_the_nominal::var(&doc),
        BoxAxis::Varying {
            lo: -half,
            hi: half,
        },
    )]);
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    crate::fixture::in_session(|| {
        let boxed: Evaluation<Sym<Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        let (boxed_kinds, boxed_runs) = census(&doc, &boxed);
        assert_eq!(
            boxed_runs, runs,
            "{label}: the same rails overlap over the box"
        );
        assert_eq!(
            boxed_kinds, kinds,
            "{label}: the same findings over the box"
        );
    });
}

/// The census ends, and says the same at both scalars. Red where the walk
/// reads no run of one spline (`one_spline_run` answering `None`): at `f64`
/// the rails are then reported crossing at a point, and over the box two of
/// them are not read. Red too where the corner a moving side shares with a
/// rail answers for no more than its own ring: beside it the walk reads the
/// side's end as wide as the box, and four pairs are left undecided.
#[test]
fn a_boxed_lofts_copies_census_as_at_the_nominal() {
    let square = crate::eval10_section_reads_the_nominal::square_loft_doc(0.5);
    censused_alike(square, "square");
}

/// The same where the side that moves runs aslant, from `(p, 1 + p/2)` to
/// `(0, 1)`, so that its direction is no axis and no closed form of it is
/// exact.
#[test]
fn a_boxed_lofts_copies_census_as_at_the_nominal_where_a_side_runs_aslant() {
    let aslant = crate::eval10_section_reads_the_nominal::slanted_loft_doc(0.5, 0.5);
    censused_alike(aslant, "aslant");
}
