//! **A coincidence proof is kept while what it read stands**
//! ([`editor_core::coincide::KeptProofs`]): it is the answer the door
//! would give now, and an edit asks again the rows that read what it
//! changed and no others.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::coincide::{self, KeptProofs, NamedCoincidence, Proof};
use editor_core::{CancelToken, EvalOptions, Evaluation, ProfileDoc, RecipeNodeId, Stop};
use geom_core::Tol;

/// A document's rows, each deciding node's in decision order, and those
/// at rest under their first copy's.
type Rows = Vec<(RecipeNodeId, Vec<NamedCoincidence>)>;

/// The rows of `doc`, evaluated.
fn rows(doc: &ProfileDoc, opts: &EvalOptions) -> Rows {
    let ev: Evaluation<f64> =
        editor_core::evaluate(doc, None, &CancelToken::new(), opts, Tol::witness());
    let mut rows: Rows = ev
        .order
        .iter()
        .filter_map(|&node| Some((node, ev.value(node)?.coincidences.to_vec())))
        .filter(|(_, rows)| !rows.is_empty())
        .collect();
    for (node, row) in crate::coincidence_door::at_rest_rows(doc, &ev) {
        match rows.last_mut() {
            Some((last, rows)) if *last == node && rows[0].site == row.site => rows.push(row),
            _ => rows.push((node, vec![row])),
        }
    }
    rows
}

fn lent(rows: &Rows) -> Vec<(RecipeNodeId, &[NamedCoincidence])> {
    rows.iter().map(|(node, rows)| (*node, &rows[..])).collect()
}

/// One document's rows, and what the door is asked them with.
struct Asked<'a> {
    doc: &'a ProfileDoc,
    rows: Rows,
    opts: &'a EvalOptions,
    stop: Stop,
}

impl<'a> Asked<'a> {
    fn of(doc: &'a ProfileDoc, opts: &'a EvalOptions) -> Self {
        Self {
            doc,
            rows: rows(doc, opts),
            opts,
            stop: Stop::default(),
        }
    }

    fn proved(&self, kept: &KeptProofs) -> Vec<Vec<Proof>> {
        coincide::prove_keeping(
            self.doc,
            &lent(&self.rows),
            self.opts.resolver.as_ref(),
            Tol::witness(),
            &self.stop,
            kept,
        )
        .expect("an uncanceled door")
    }

    /// The rows that nothing kept answers, each with its node's place.
    fn asked_again(&self, kept: &KeptProofs) -> Vec<(usize, NamedCoincidence)> {
        coincide::proved_already(
            self.doc,
            &lent(&self.rows),
            self.opts.resolver.as_ref(),
            Tol::witness(),
            &self.stop,
            kept,
        )
        .into_iter()
        .zip(&self.rows)
        .enumerate()
        .flat_map(|(n, (proofs, (_, rows)))| {
            (proofs.into_iter().zip(rows))
                .filter(|(proof, _)| proof.is_none())
                .map(move |(_, row)| (n, row.clone()))
        })
        .collect()
    }
}

#[test]
#[ignore = "explore"]
fn explore() {
    use crate::corpus as c;
    let opts = EvalOptions::default();
    for cd in [
        c::blocks_on_one_floor::document(),
        c::boss_tangent_by_value::document(),
        c::revolves_on_one_axis::document(),
        c::shaft_and_bearing::document(),
        c::shaft_and_bearing::one_radius(),
        c::shaft_and_bearing::collar_by_values(),
        c::pin_in_bore::document(),
        c::heatsink::document(),
        c::table::document(),
        c::die::document(),
    ] {
        let t = std::time::Instant::now();
        let asked = Asked::of(&cd.doc, &opts);
        let ev = t.elapsed();
        let kept = KeptProofs::default();
        let t = std::time::Instant::now();
        let fresh = asked.proved(&kept);
        let first = t.elapsed();
        let t = std::time::Instant::now();
        let again = asked.asked_again(&kept).len();
        eprintln!(
            "XX {} rows {} ev {ev:?} door {first:?} already {:?} again {again} held {} {:?}",
            cd.name,
            fresh.iter().map(Vec::len).sum::<usize>(),
            t.elapsed(),
            kept.held(),
            fresh
                .iter()
                .flatten()
                .map(crate::coincidence_door::proof_words)
                .collect::<Vec<_>>()
        );
    }
}
