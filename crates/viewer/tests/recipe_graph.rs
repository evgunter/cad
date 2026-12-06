//! The recipe graph's structure over the corpus (`viewer::graph`): its
//! arrows are the scheduler's edges, and its cones are their
//! transitive closures.

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::{Node, ProfileProgram, RecipeNodeId};
use viewer::graph::{Arrow, ArrowClass, ArrowRead, RecipeGraph};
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

/// **The graph is the scheduler's DAG**, over the corpus, one graph
/// per document read both ways ([`arrows_disagree`], [`cones_disagree`]).
/// A parameter edit (each document's `bump`) leaves the structure as
/// it was, since the graph reads no value. Each of the four arrow
/// classes is drawn somewhere in the corpus, and some box has a
/// reader, so neither half passes over nothing.
#[test]
fn the_graph_is_the_schedulers_dag_over_the_corpus() {
    let mut bad = Vec::new();
    let mut classes = BTreeMap::<ArrowClass, usize>::new();
    let mut downstream_seen = 0;
    for d in corpus() {
        let files = PartFiles::default();
        let graph = RecipeGraph::of(&d.doc, None, &files);
        let edges = scheduled(&d.doc);
        for arrow in graph.arrows() {
            *classes.entry(arrow.class()).or_default() += 1;
        }
        bad.extend(arrows_disagree(&d.doc, &graph, &edges).map(|e| format!("{}: {e}", d.name)));
        if structure(&graph) != structure(&RecipeGraph::of(&d.bumped(), None, &files)) {
            bad.push(format!("{}: a parameter edit moved the structure", d.name));
        }
        let (cones, readers) = cones_disagree(&graph, &edges);
        downstream_seen += readers;
        bad.extend(cones.into_iter().map(|e| format!("{}: {e}", d.name)));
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
    assert!(downstream_seen > 0, "the corpus has readers to walk");
}

/// **The graph's structure**: its boxes in order and its arrows in
/// order, each with its seat and class.
fn structure(graph: &RecipeGraph) -> (Vec<RecipeNodeId>, Vec<(Arrow, ArrowClass)>) {
    (
        graph.boxes().iter().map(|held| held.id()).collect(),
        graph
            .arrows()
            .map(|arrow| (*arrow, arrow.class()))
            .collect(),
    )
}

/// **The graph draws exactly the scheduler's edges**: its arrows'
/// endpoint pairs are `edges` (`Doc::upstream`'s), every arrow joins
/// two boxes, the boxes are every node but the world and the space
/// definers, and an observed arrow comes from a measure.
///
/// *Breaks if* a seat draws an arrow the scheduler has no edge for (a
/// space read, an instance's read of its own copy), if a scheduled edge
/// is drawn by no arrow, or if a seat's reach is dropped and the
/// scheduler's edge resurfaces as an observed arrow from a node that is
/// no measure.
fn arrows_disagree(
    doc: &Doc,
    graph: &RecipeGraph,
    edges: &BTreeSet<(RecipeNodeId, RecipeNodeId)>,
) -> impl Iterator<Item = String> {
    let mut bad = Vec::new();
    let boxes: Vec<RecipeNodeId> = graph.boxes().iter().map(|held| held.id()).collect();
    let nodes: Vec<RecipeNodeId> = doc
        .ids()
        .into_iter()
        .filter(|&id| !matches!(doc.node(id), Some(Node::World | Node::Space)))
        .collect();
    if boxes != nodes {
        bad.push(format!("boxes {boxes:?}, nodes {nodes:?}"));
    }
    let drawn: BTreeSet<_> = graph.arrows().map(|arrow| (arrow.from, arrow.to)).collect();
    bad.extend(
        drawn
            .difference(edges)
            .map(|e| format!("drawn, not scheduled {e:?}")),
    );
    bad.extend(
        edges
            .difference(&drawn)
            .map(|e| format!("scheduled, not drawn {e:?}")),
    );
    for arrow in graph.arrows() {
        if graph.node_box(arrow.from).is_none() || graph.node_box(arrow.to).is_none() {
            bad.push(format!("an arrow off the boxes {arrow:?}"));
        }
        if arrow.read == ArrowRead::Observed
            && !matches!(doc.node(arrow.from), Some(Node::Measure { .. }))
        {
            bad.push(format!("observed from no measure {arrow:?}"));
        }
    }
    bad.into_iter()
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

/// **The cones are the scheduler's transitive closures**: a box's
/// upstream cone is what its scheduled reads reach, and its downstream
/// cone what reaches it, read off `edges` inverted here rather than the
/// document's read index. Answers the disagreements and how many
/// readers the downstream cones held.
///
/// *Breaks if* the downstream walk drops the readers the read index
/// does not hold (an observed read) or keeps one it holds that the
/// scheduler does not (a space read).
fn cones_disagree(
    graph: &RecipeGraph,
    edges: &BTreeSet<(RecipeNodeId, RecipeNodeId)>,
) -> (Vec<String>, usize) {
    let mut bad = Vec::new();
    let mut seen = 0;
    let mut reads = BTreeMap::<RecipeNodeId, Vec<RecipeNodeId>>::new();
    let mut readers = BTreeMap::<RecipeNodeId, Vec<RecipeNodeId>>::new();
    for &(at, id) in edges {
        reads.entry(id).or_default().push(at);
        readers.entry(at).or_default().push(id);
    }
    for held in graph.boxes() {
        let id = held.id();
        let (up, down) = (graph.upstream(id), graph.downstream(id));
        seen += down.len();
        if up != closure(id, &reads) {
            bad.push(format!("upstream of {id:?} {up:?}"));
        }
        if down != closure(id, &readers) {
            bad.push(format!("downstream of {id:?} {down:?}"));
        }
    }
    (bad, seen)
}
