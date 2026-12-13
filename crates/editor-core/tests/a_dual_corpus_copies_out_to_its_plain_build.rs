//! **Every body a dual build of the corpus holds, copied out to its base
//! scalar, is the plain build's body re-earned** (`topo::copy_out`): each
//! corpus document evaluated at `f64` and at `Dual64` (bound to its
//! record), and at every node the two build a body:
//!
//! - the dual body's copy and the plain body's own copy store the same
//!   numbers, bit for bit, every field of every record compared
//!   (`topo::copy_out::stored_differences`, which reads the fields
//!   `Debug` leaves out), certificates included;
//! - the plain body's copy differs from the plain body in
//!   certificate-kind fields alone: an edge's certificate and locus and a
//!   row's certificate and support, which a plain build carries from the
//!   certification that first made them (through a move, a split, a key
//!   remap) where the copy derives them for the record as it stands;
//! - the dual body's copy finishes at `f64`.
//!
//! Red, each run, with: a point moved one ulp in the copy, the copy's
//! arena refill dropped (a key moved), its row loop dropped, an edge's
//! declared authority cleared, an edge carried as it is. Green, each run,
//! with: an `OnPair` edge's stated image withheld from the edge door,
//! every edge read at one edge's reach, a carrier read as its periodic
//! reading, the null-face records dropped. The corpus holds no
//! spline-side `OnPair` edge, no periodic carrier and no null face at
//! rest, and a reach only decides a refusal the base gate decides again;
//! `topo`'s `copy_out::tests::a_null_face_record_crosses` holds the
//! null faces.
//!
//! A slow-set row: the fast set's is `sweep`'s three bodies
//! (`a_dual_body_copies_out_to_its_plain_build`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use editor_core::{BooleanValue, Evaluation, Framed, NodeResult, SplitSide, ValuePayload};
use geom_core::{Dual64, Tol};

/// The fields a copy derives again rather than carry
/// (`topo::copy_out::stored_differences`' names).
const CERTIFICATE_KIND: [&str; 3] = [": certificate", ": locus", ": support"];

/// The node bodies the corpus builds at both scalars, counted when this
/// row was written (the 33 corpus documents; the 5735 bodies of the
/// unit's measurement were every dual test row's, a wider set).
const COMPARED: usize = 311;

/// The bodies a node built, by slot, `None` where a slot holds none.
fn bodies<T: topo::AtRestPolicy + geom_core::Decide>(r: &NodeResult<T>) -> Vec<Option<&Framed<T>>> {
    fn side<T: topo::AtRestPolicy + geom_core::Decide>(s: &SplitSide<T>) -> Option<&Framed<T>> {
        match s {
            SplitSide::Body(b) => Some(b),
            SplitSide::Empty => None,
        }
    }
    match r {
        NodeResult::Ok(v) => match &v.payload {
            ValuePayload::Body(b) => vec![Some(b)],
            ValuePayload::Boolean(BooleanValue::Body { body, .. }) => vec![Some(body)],
            ValuePayload::Boolean(BooleanValue::Empty) => vec![None],
            ValuePayload::Split { above, below } => vec![side(above), side(below)],
            ValuePayload::Profile(_)
            | ValuePayload::Path(_)
            | ValuePayload::Measure { .. }
            | ValuePayload::Assertion(_)
            | ValuePayload::Datum(_) => vec![],
        },
        NodeResult::Members(family) => (0u8..)
            .map_while(|port| family.bodies(port).ok())
            .flat_map(|bodies| bodies.bodies())
            .collect(),
        NodeResult::Failed(_) | NodeResult::Poisoned { .. } => vec![],
    }
}

/// Every node body of `dual` copied out and held against `plain`'s;
/// the number of bodies compared.
fn copies_out(name: &str, dual: &Evaluation<Dual64>, plain: &Evaluation<f64>) -> usize {
    let tol = Tol::witness();
    let mut compared = 0;
    for (id, result) in &plain.nodes {
        let theirs = bodies(result);
        let ours = dual.nodes.get(id).map(bodies).unwrap_or_default();
        assert_eq!(
            ours.len(),
            theirs.len(),
            "{name} {id:?}: the dual build holds the plain build's slots"
        );
        for (slot, (d, p)) in ours.into_iter().zip(theirs).enumerate() {
            let (Some(d), Some(p)) = (d, p) else {
                assert!(
                    d.is_none() && p.is_none(),
                    "{name} {id:?}/{slot}: a body at both or neither"
                );
                continue;
            };
            let copy = topo::copy_out::copied_out(d.body(), tol)
                .unwrap_or_else(|e| panic!("{name} {id:?}/{slot}: the copy-out refused: {e:?}"));
            let own = topo::copy_out::copied_out(p.body(), tol)
                .unwrap_or_else(|e| panic!("{name} {id:?}/{slot}: the plain copy refused: {e:?}"));
            let differ = topo::copy_out::stored_differences(&copy, &own);
            assert!(
                differ.is_empty(),
                "{name} {id:?}/{slot}: certificates included, the dual copy is not the plain body's own copy: {differ:?}"
            );
            // The same by `Debug`, which does not walk the map under test
            // (an edge's `Debug` leaves out its reading and locus, which
            // the typed comparison above holds).
            assert!(
                format!("{copy:?}") == format!("{own:?}"),
                "{name} {id:?}/{slot}: the dual copy prints apart from the plain body's own copy"
            );
            let carried: Vec<_> = topo::copy_out::stored_differences(&own, p.body())
                .into_iter()
                .filter(|d| !CERTIFICATE_KIND.iter().any(|kind| d.ends_with(kind)))
                .collect();
            assert!(
                carried.is_empty(),
                "{name} {id:?}/{slot}: past its certificate-kind fields, the plain copy is not the plain body: {carried:?}"
            );
            topo::finish(topo::Built::of(copy), tol).unwrap_or_else(|e| {
                panic!("{name} {id:?}/{slot}: the copy does not finish: {e:?}")
            });
            compared += 1;
        }
    }
    compared
}

#[test]
fn the_corpus_copies_out_to_its_plain_build() {
    let compared: usize = corpus::documents()
        .iter()
        .map(|d| {
            copies_out(
                d.name,
                &corpus::eval::<Dual64>(&d.doc),
                &corpus::eval::<f64>(&d.doc),
            )
        })
        .sum();
    assert!(
        compared >= COMPARED,
        "{compared} node bodies compared, fewer than the corpus held when this row was \
         written: a document or a node that stopped building a body is a body this row no \
         longer reads"
    );
}
