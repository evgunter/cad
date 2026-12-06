//! The recipe graph's structure over the corpus (`viewer::graph`): its
//! arrows are the scheduler's edges, and its cones are their
//! transitive closures.

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::{Node, ProfileProgram, RecipeNodeId};
use viewer::graph::{ArrowClass, ArrowRead, RecipeGraph};
use viewer::parts::PartFiles;
use viewer::seatclass::SeatClass;

type Doc = pncad::document::Doc<ProfileProgram>;

fn corpus() -> impl Iterator<Item = crate::corpus::CorpusDoc> {
    crate::corpus::documents()
        .into_iter()
        .chain(crate::corpus::stage6_beside_the_registry())
}

/// `Doc::upstream`'s edges, as `(read, reader)`, over every node.
fn scheduled(doc: &Doc) -> BTreeSet<(RecipeNodeId, RecipeNodeId)> {
    doc.ids()
        .into_iter()
        .flat_map(|id| doc.upstream(id).into_iter().map(move |at| (at, id)))
        .collect()
}

/// **The graph draws exactly the scheduler's edges**, over the corpus:
/// its arrows' endpoint pairs are `Doc::upstream`'s edge set, every
/// arrow joins two boxes, the boxes are every node but the world and
/// the space definers, and an observed arrow comes from a measure.
///
/// *Breaks if* a seat draws an arrow the scheduler has no edge for (a
/// space read, an instance's read of its own copy), if a scheduled edge
/// is drawn by no arrow, or if a seat's reach is dropped and the
/// scheduler's edge resurfaces as an observed arrow from a node that is
/// no measure.
#[test]
fn the_arrows_are_the_schedulers_edges_over_the_corpus() {
    let mut bad = Vec::new();
    let mut classes = BTreeMap::<ArrowClass, usize>::new();
    for d in corpus() {
        let graph = RecipeGraph::of(&d.doc, None, &PartFiles::default());
        let boxes: Vec<RecipeNodeId> = graph.boxes().iter().map(|held| held.id()).collect();
        let expected_boxes: Vec<RecipeNodeId> = d
            .doc
            .ids()
            .into_iter()
            .filter(|&id| !matches!(d.doc.node(id), Some(Node::World | Node::Space)))
            .collect();
        if boxes != expected_boxes {
            bad.push(format!(
                "{}: boxes {boxes:?}, nodes {expected_boxes:?}",
                d.name
            ));
        }
        let drawn: BTreeSet<_> = graph.arrows().map(|arrow| (arrow.from, arrow.to)).collect();
        let edges = scheduled(&d.doc);
        bad.extend(
            drawn
                .difference(&edges)
                .map(|e| format!("{}: drawn, not scheduled {e:?}", d.name)),
        );
        bad.extend(
            edges
                .difference(&drawn)
                .map(|e| format!("{}: scheduled, not drawn {e:?}", d.name)),
        );
        for arrow in graph.arrows() {
            *classes.entry(arrow.class()).or_default() += 1;
            if graph.node_box(arrow.from).is_none() || graph.node_box(arrow.to).is_none() {
                bad.push(format!("{}: an arrow off the boxes {arrow:?}", d.name));
            }
            if arrow.read == ArrowRead::Observed
                && !matches!(d.doc.node(arrow.from), Some(Node::Measure { .. }))
            {
                bad.push(format!("{}: observed from no measure {arrow:?}", d.name));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} disagreements:\n{}",
        bad.len(),
        bad.join("\n")
    );
    for class in [
        ArrowClass::Seat(SeatClass::Material),
        ArrowClass::Seat(SeatClass::Shape),
        ArrowClass::Seat(SeatClass::Reference),
        ArrowClass::Observed,
    ] {
        assert!(
            classes.get(&class).is_some_and(|&n| n > 0),
            "the corpus draws a {class:?} arrow (drawn: {classes:?})"
        );
    }
}

/// The nodes `step` reaches from `id`, transitively.
fn closure(
    id: RecipeNodeId,
    step: &BTreeMap<RecipeNodeId, Vec<RecipeNodeId>>,
) -> BTreeSet<RecipeNodeId> {
    let mut seen = BTreeSet::new();
    let mut next = vec![id];
    while let Some(at) = next.pop() {
        for &reached in step.get(&at).into_iter().flatten() {
            if seen.insert(reached) {
                next.push(reached);
            }
        }
    }
    seen
}

/// **The cones are `Doc::upstream`'s transitive closures**, over the
/// corpus: a box's upstream cone is what its scheduled reads reach,
/// and its downstream cone what reaches it, read off the inverted
/// edges here rather than the document's read index.
///
/// *Breaks if* the downstream walk drops the readers the read index
/// does not hold (an observed read) or keeps one it holds that the
/// scheduler does not (a space read).
#[test]
fn the_cones_are_the_transitive_closures_over_the_corpus() {
    let mut bad = Vec::new();
    let mut downstream_seen = 0;
    for d in corpus() {
        let graph = RecipeGraph::of(&d.doc, None, &PartFiles::default());
        let mut reads = BTreeMap::<RecipeNodeId, Vec<RecipeNodeId>>::new();
        let mut readers = BTreeMap::<RecipeNodeId, Vec<RecipeNodeId>>::new();
        for (at, id) in scheduled(&d.doc) {
            reads.entry(id).or_default().push(at);
            readers.entry(at).or_default().push(id);
        }
        for held in graph.boxes() {
            let id = held.id();
            let (up, down) = (graph.upstream(id), graph.downstream(id));
            downstream_seen += down.len();
            if up != closure(id, &reads) {
                bad.push(format!("{}: upstream of {id:?} {up:?}", d.name));
            }
            if down != closure(id, &readers) {
                bad.push(format!("{}: downstream of {id:?} {down:?}", d.name));
            }
        }
    }
    assert!(downstream_seen > 0, "the corpus has readers to walk");
    assert!(
        bad.is_empty(),
        "{} disagreements:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
