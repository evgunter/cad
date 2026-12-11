//! **A record a door's census mints cites a row of the value's own
//! coincidences** (`[topology.records]`: the census is the `⊔`'s
//! deciding operation): at a `⊔`, and at a cut of a `⊔`'s pieces, whose
//! value lists each piece's rows and then its census's. The product its
//! census gathers cites the same rows from its own list.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, failure, run};
use crate::fixture::insert;
use editor_core::{Bodies, BodyRead, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId};
use geom_core::Tol;

/// A = [0, 2]² × [0, 1] with B = [0.5, 1.5]² × [1, 2] standing on it,
/// joined by `⊔`: the census keeps one face/face record, A's top
/// against B's bottom.
fn stacked() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a-census-row-is-the-values", Tol::witness());
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    (doc, a, asm)
}

/// The rows each of `id`'s records cites, the value's list's length,
/// and how many of them its census decided: red where a record cites a
/// row the value does not list, or a census row no record cites.
fn cited_rows(ev: &Evaluation<f64>, id: RecipeNodeId) -> (Vec<u32>, usize, usize) {
    let value = ev
        .value(id)
        .unwrap_or_else(|| panic!("{id:?}: {:?}", failure(ev, id)));
    let cited = value.contacts().decided();
    let census = value
        .coincidences
        .iter()
        .filter(|row| row.site == topo::DecisionSite::CensusAtRest)
        .count();
    for &k in &cited {
        assert!(
            (k as usize) < value.coincidences.len(),
            "{id:?}: a record cites row {k} of {} rows",
            value.coincidences.len()
        );
    }
    (cited, value.coincidences.len(), census)
}

/// **At a `⊔`**: its census's one record cites row 0 of the value's
/// list, a census row. Red where the value lists no census row, or the
/// record cites past its list.
#[test]
fn a_unions_census_record_cites_its_own_row() {
    let (doc, _, asm) = stacked();
    let ev = run(&doc);
    let (cited, rows, census) = cited_rows(&ev, asm);
    assert_eq!(cited, [0], "the census's one record cites row 0");
    assert_eq!((rows, census), (1, 1), "the value lists the census's row");
}

/// **At a cut of a `⊔`'s pieces**: a tool flush with A's top and bottom
/// and clear of B cuts A's far wall, so A's piece decides rows of its
/// own, and the census of the two pieces records A's top against B's
/// bottom again. The value lists A's rows, then the census's; the
/// census's record cites the census's row there. The product the door's
/// census gathers cites the same touch from its own list, which numbers
/// the census's rows from 0. Red on a record citing past either list,
/// and on the product's census record citing a row its census did not
/// number (the census's row read after the pieces' rows).
#[test]
fn a_cut_of_pieces_lists_its_census_rows_after_the_pieces() {
    let (doc, a, asm) = stacked();
    let (doc, t) = block_on(doc, a, (1.8, 2.5), (-0.5, 2.5), 0.0, 1.0);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(asm)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(t))]),
        },
    );
    let ev = run(&doc);
    let var = doc.output(cut, 0).unwrap();
    let gathers = editor_core::assemble_gathers(&doc, &ev, Tol::witness(), None);
    let product = gathers
        .iter()
        .find(|g| g.var == var)
        .expect("the cut's census gathers")
        .gather
        .as_ref()
        .unwrap_or_else(|e| panic!("the cut's census gathered: {e:?}"));
    let recorded = product
        .coincidences
        .iter()
        .filter(|r| r.row.site == topo::DecisionSite::CensusAtRest)
        .count();
    let minted = product.contacts().decided();
    assert!(!minted.is_empty(), "the product holds the census's record");
    for k in minted {
        assert!(
            (k as usize) < recorded,
            "the product's record cites row {k}, though its census recorded {recorded}"
        );
    }
    let (cited, rows, census) = cited_rows(&ev, cut);
    assert!(
        rows > census && census > 0,
        "the premise: A's piece decided rows, and the census one or more: {rows} rows, {census} \
         the census's"
    );
    let value = ev.value(cut).unwrap();
    let first_census = value
        .coincidences
        .iter()
        .position(|row| row.site == topo::DecisionSite::CensusAtRest)
        .unwrap();
    assert!(
        value.coincidences[first_census..]
            .iter()
            .all(|row| row.site == topo::DecisionSite::CensusAtRest),
        "the census's rows follow every piece's"
    );
    assert!(
        cited.iter().any(|&k| k as usize >= first_census),
        "the census's record cites a census row: {cited:?}, census from {first_census}"
    );
}
