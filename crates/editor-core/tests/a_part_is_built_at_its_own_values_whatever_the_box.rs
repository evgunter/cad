//! **A part is built at its own document's values, whatever box its reader is
//! evaluated over**, though the box names a variable of the part: a variable's
//! id is its place in its document's edits, so two documents can hold one id.
//! So a part's build is one build at every member of a drive's leaf, and the
//! drive asks nothing of a question it leaves open.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::drive::SymbolicDials;
use editor_core::test_support::{evaluate, measured_slab};
use editor_core::{
    BoxAxis, CancelToken, DocEdit, EvalOptions, Evaluation, ParamBox, RecipeNodeId, ValuePayload,
};
use geom_core::{Bounds as _, Interval, Sym, Tol};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The widest coordinate of a point of the body `node` built, and how far the
/// body reaches along the slab's depth.
fn width_and_reach(built: &Evaluation<Sym<Interval>>, node: RecipeNodeId) -> (f64, f64) {
    let Some(ValuePayload::Body(body)) = built.value(node).map(|v| &v.payload) else {
        panic!(
            "the body builds: {:?}",
            built.node_error(node).map(|e| &e.kind)
        );
    };
    let coordinates: Vec<_> = (body.body().points())
        .flat_map(|(_, p)| p.to_array())
        .map(|c| c.ends().expect("a coordinate is certified"))
        .collect();
    let widest = (coordinates.iter()).fold(0.0, |w: f64, c| w.max(c.hi() - c.lo()));
    let reach = (coordinates.iter()).fold(0.0, |r: f64, c| r.max(c.hi().abs()).max(c.lo().abs()));
    (widest, reach)
}

/// A slab two deep, its depth free over a millimetre each way, instantiated
/// beside a slab one deep, over a box that varies the depth of the second by a
/// quarter. The two depths are one id, so the box names both. The instance is two deep and no wider than its rounding, and the reader's
/// own slab is half a unit wide. Red where a box crosses into a part.
#[test]
fn a_part_is_built_at_its_own_values_whatever_the_box() {
    let tol = Tol::witness();
    let part = measured_slab("a-part-with-a-free-depth", 2.0, tol);
    let (doc, product) = fixture::insert(part.doc, fixture::stood(part.block));
    let set = DocEdit::SetProduct {
        product: Some(product.into()),
    };
    let mut parts = fixture::resolver::PartStore::default();
    let part_ref = parts.insert(doc.apply(&set, tol).expect("a product").doc, tol);

    let host = measured_slab("a-host-with-a-free-depth", 1.0, tol);
    let (doc, instance) = fixture::insert(host.doc, fixture::mated_instance(part_ref));
    assert_eq!(part.depth, host.depth, "the premise: the box names both");
    let quarter = BoxAxis::Varying {
        lo: -0.25,
        hi: 0.25,
    };
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(
            host.depth, quarter,
        )])))),
        ..fixture::resolver::with_resolver(parts)
    };
    let dials = SymbolicDials::default();
    geom_core::sym::with_session_rules(dials.budget(), dials.rules, || {
        let built = evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts, tol);
        let (widest, reach) = width_and_reach(&built, instance);
        assert!(widest < 1e-12, "the box has crossed: {widest:e}");
        assert!((reach - 2.0).abs() < 1e-12, "the part's own depth: {reach}");
        let (widest, _) = width_and_reach(&built, host.block);
        assert!(widest >= 0.5, "the host's depth varies: {widest:e}");
    });
}
