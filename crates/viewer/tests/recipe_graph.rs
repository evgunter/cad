//! The recipe graph's structure over the corpus (`viewer::graph`): its
//! arrows are the scheduler's edges and the reads of the `new_space()`
//! boxes, and its cones are their transitive closures.

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::{CancelToken, EvalOptions, evaluate};
use pncad::document::{Node, ProfileProgram, RecipeNodeId};
use pncad::geom_core::Tol;
use viewer::graph::{Arrow, ArrowClass, ArrowRead, GraphBox, RecipeGraph};
use viewer::parts::PartFiles;
use viewer::seatclass::SeatClass;
use viewer::test_support::{edited, inserted, len};

type Doc = pncad::document::Doc<ProfileProgram>;

fn corpus() -> impl Iterator<Item = crate::corpus::CorpusDoc> {
    crate::corpus::documents()
        .into_iter()
        .chain(crate::corpus::stage6_beside_the_registry())
}

/// **The edges the graph draws**, as `(read, reader)`, over every node:
/// `Doc::upstream`'s, the scheduler's, and each read of a `new_space()`
/// that `Doc::spaces_read` names, which the scheduler has no edge for.
fn graph_edges(doc: &Doc) -> BTreeSet<(RecipeNodeId, RecipeNodeId)> {
    doc.ids()
        .into_iter()
        .flat_map(|id| doc.upstream(id).into_iter().map(move |at| (at, id)))
        .chain(space_reads(doc))
        .collect()
}

/// **Each read of a `new_space()`**, as `(space, reader)`: the pairs
/// `Doc::spaces_read` names whose definer is a `Node::Space`.
fn space_reads(doc: &Doc) -> BTreeSet<(RecipeNodeId, RecipeNodeId)> {
    doc.ids()
        .into_iter()
        .filter_map(|id| Some((id, doc.node(id)?)))
        .flat_map(|(id, node)| {
            doc.spaces_read(node)
                .into_iter()
                .map(move |(_, space)| (space, id))
        })
        .filter(|&(space, _)| matches!(doc.node(space), Some(Node::Space)))
        .collect()
}

/// **The core property on one small document, at the gate**: the
/// measured web's graph draws the scheduler's edges, its cones are
/// their closures, and it draws every class of arrow: a placement's
/// source, the profiles, the measure's walls and the assertion's read
/// of the measure. The corpus row below is the same reading over every
/// document, in the slow set.
#[test]
fn the_graph_is_the_schedulers_dag_on_the_measured_web() {
    let d = crate::corpus::measured_web::document();
    let graph = RecipeGraph::of(&d.doc, None, &PartFiles::default());
    let edges = graph_edges(&d.doc);
    let mut bad: Vec<String> = arrows_disagree(&d.doc, &graph, &edges).collect();
    bad.extend(cones_disagree(&graph, &edges).0);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    let classes: BTreeSet<ArrowClass> = graph.arrows().map(Arrow::class).collect();
    assert_eq!(
        classes.len(),
        4,
        "the measured web draws every class: {classes:?}"
    );
}

/// **A run dresses the boxes and moves nothing**: over a document whose
/// extrude fails, with a placement of it poisoned and a second extrude
/// nothing reads, the graph under the run has the structure of the
/// graph under no run; the failed box and the poisoned one both send
/// the eye to the extrude, the healthy tip to nowhere; and only the tip
/// is unused.
///
/// *Breaks if* the boxes are ordered or chosen by the run (its
/// schedule, a canceled prefix), or `cause` and `unused` are not filled.
#[test]
fn a_run_dresses_the_boxes_and_moves_no_structure() {
    let tol = Tol::witness();
    let (doc, extrude, moved) = crate::common::broken_document(tol);
    let profile = doc.upstream(extrude)[0];
    let (doc, tip) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.008),
        },
        tol,
    );
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let files = PartFiles::default();
    let run = RecipeGraph::of(&doc, Some(&ev), &files);
    assert_eq!(
        structure(&run),
        structure(&RecipeGraph::of(&doc, None, &files)),
        "a run moves no box and no arrow"
    );
    let cause = |id| run.node_box(id).map(|held| held.cause);
    assert_eq!(
        cause(extrude),
        Some(Some(extrude)),
        "the failed extrude is its own cause"
    );
    assert_eq!(
        cause(moved),
        Some(Some(extrude)),
        "the poisoned copy sends the eye to the extrude"
    );
    assert_eq!(cause(tip), Some(None), "the healthy tip has no cause");
    let unused: Vec<RecipeNodeId> = run
        .boxes()
        .iter()
        .filter(|held| held.unused)
        .map(GraphBox::id)
        .collect();
    assert_eq!(unused, vec![tip], "the tip alone is used by nothing");
}

/// **The graph is the scheduler's DAG and the space reads**, over the
/// corpus, one graph per document read both ways ([`arrows_disagree`],
/// [`cones_disagree`]). No corpus document places into a `new_space()`;
/// [`a_space_is_a_box_its_placements_read`] draws one.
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
        let edges = graph_edges(&d.doc);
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

/// **A space is a box, and its placements' reads of it are arrows**:
/// on the parametric plate with a `new_space()` the extrude is placed
/// into and a second nothing reads, both spaces are boxes, the orphan
/// one marked unused; each space box's readers are exactly the nodes
/// `Doc::spaces_read` names it for, through a reference; the cones run
/// through the space; and the graph still lays out, a DAG.
///
/// *Breaks if* a space is no box (an orphan space reachable from no
/// surface), its arrows disagree with `Doc::spaces_read`, or a space
/// read draws as anything but a reference.
#[test]
#[allow(clippy::expect_used)]
fn a_space_is_a_box_its_placements_read() {
    use pncad::document::{BodyRead, Operand, stand};
    let tol = Tol::witness();
    let (doc, _, extrude) = crate::common::parametric_plate(tol);
    let (doc, room) = inserted(&doc, Node::Space, tol);
    let (doc, orphan) = inserted(&doc, Node::Space, tol);
    let room_space = doc.output(room, 0).expect("a new space defines its space");
    let (doc, placed) = inserted(
        &doc,
        Node::place(
            BodyRead::plain(Operand::Node(extrude)),
            Operand::Var(room_space),
            stand().bundle(),
        ),
        tol,
    );
    let graph = RecipeGraph::of(&doc, None, &PartFiles::default());
    let edges = graph_edges(&doc);
    let mut bad: Vec<String> = arrows_disagree(&doc, &graph, &edges).collect();
    bad.extend(cones_disagree(&graph, &edges).0);
    assert!(bad.is_empty(), "{}", bad.join("\n"));

    for space in [room, orphan] {
        let named: BTreeSet<RecipeNodeId> = doc
            .ids()
            .into_iter()
            .filter(|&id| {
                doc.node(id).is_some_and(|node| {
                    doc.spaces_read(node).iter().any(|&(_, read)| read == space)
                })
            })
            .collect();
        let readers: BTreeSet<RecipeNodeId> = graph.readers_of(space).iter().copied().collect();
        assert_eq!(readers, named, "{space:?}'s readers are its spaces_read");
        assert!(graph.reads_of(space).is_empty(), "a space reads nothing");
    }
    assert_eq!(
        graph.readers_of(room),
        [placed],
        "the placement reads the room"
    );
    let into: Vec<ArrowClass> = graph
        .reads_of(placed)
        .iter()
        .filter(|arrow| arrow.from == room)
        .map(Arrow::class)
        .collect();
    assert_eq!(
        into,
        [ArrowClass::Seat(SeatClass::Reference)],
        "one reference arrow from the room"
    );
    let unused = |id| graph.node_box(id).map(|held| held.unused);
    assert_eq!(
        unused(orphan),
        Some(true),
        "the orphan space is a box, unused"
    );
    assert_eq!(unused(room), Some(false), "the room is a box, used");
    assert!(graph.downstream_cone(room).contains(&placed));
    assert!(graph.upstream_cone(placed).contains(&room));
    let layout = graph.layout_input().layout();
    let layer = |id| {
        let at = graph.boxes().iter().position(|held| held.id() == id);
        layout.layers[at.expect("a box")]
    };
    assert!(
        layer(room) < layer(placed),
        "the room is laid out above what reads it"
    );
}

/// **A value edit moves no box**: the measured web evaluated, and again
/// with its hole radius changed, hands the layout the same sizes and
/// arrows, so the same layout, while a box's readout says another value.
///
/// *Breaks if* a box's size is read off what its row says of its value,
/// or an arrow's key or weight off a value.
#[test]
// Panicking is a test's failure mechanism (workspace lint note).
#[allow(clippy::expect_used)]
fn a_value_edit_leaves_every_box_size_and_the_layout() {
    let tol = Tol::witness();
    let d = crate::corpus::measured_web::document();
    let var = d
        .doc
        .var_named(crate::corpus::measured_web::HOLE_R)
        .expect("the measured web declares its hole radius");
    let (edited, _) = edited(
        &d.doc,
        pncad::document::DocEdit::SetVarValue {
            var: var.into(),
            value: pncad::document::FreeValue::Continuous(0.15),
        },
        tol,
    );
    let graph = |doc: &Doc| {
        let ev = evaluate::<f64>(doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
        RecipeGraph::of(doc, Some(&ev), &PartFiles::default())
    };
    let (before, after) = (graph(&d.doc), graph(&edited));
    let readouts = |graph: &RecipeGraph| -> Vec<_> {
        graph
            .boxes()
            .iter()
            .map(|held| held.row.readout.clone())
            .collect()
    };
    assert_ne!(
        readouts(&before),
        readouts(&after),
        "the premise: the edit moves what a box says"
    );
    let (input, moved) = (before.layout_input(), after.layout_input());
    assert_eq!(input.sizes, moved.sizes, "every box keeps its size");
    assert_eq!(input, moved, "the layout reads the same graph");
    assert_eq!(input.layout(), moved.layout(), "and lays it out the same");
}

/// **The graph's structure**: its boxes in order and its arrows in
/// order, each with its seat and class.
fn structure(graph: &RecipeGraph) -> (Vec<RecipeNodeId>, Vec<Arrow>) {
    (
        graph.boxes().iter().map(|held| held.id()).collect(),
        graph.arrows().copied().collect(),
    )
}

/// **The graph draws exactly the scheduler's edges and the space
/// reads**: its arrows' endpoint pairs are `edges` ([`scheduled`]),
/// every arrow joins two boxes, the boxes are every node but the world,
/// an observed arrow comes from a measure, and an arrow from a
/// `new_space()` is a reference.
///
/// *Breaks if* a seat draws an arrow the scheduler has no edge for and
/// no `new_space()` read accounts for (an instance's read of its own
/// copy, a read of a construction's own space), if an edge is drawn by
/// no arrow, if a space is no box, or if a seat's reach is dropped and
/// the scheduler's edge resurfaces as an observed arrow from a node
/// that is no measure.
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
        .filter(|&id| !matches!(doc.node(id), Some(Node::World)))
        .collect();
    if boxes != nodes {
        bad.push(format!("boxes {boxes:?}, nodes {nodes:?}"));
    }
    let drawn: BTreeSet<_> = graph.arrows().map(|arrow| (arrow.from, arrow.to)).collect();
    bad.extend(
        drawn
            .difference(edges)
            .map(|e| format!("drawn, not an edge {e:?}")),
    );
    bad.extend(
        edges
            .difference(&drawn)
            .map(|e| format!("an edge, not drawn {e:?}")),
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
        if matches!(doc.node(arrow.from), Some(Node::Space))
            && arrow.class() != ArrowClass::Seat(SeatClass::Reference)
        {
            bad.push(format!("a space read that is no reference {arrow:?}"));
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

/// **The cones are the edges' transitive closures**: a box's
/// upstream cone is what its reads reach, and its downstream
/// cone what reaches it, read off `edges` inverted here rather than the
/// document's read index. Answers the disagreements and how many
/// readers the downstream cones held.
///
/// *Breaks if* the downstream walk drops the readers the read index
/// does not hold (an observed read) or keeps one it holds that the
/// graph draws no arrow for (a read of the world's space).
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
        let (up, down) = (graph.upstream_cone(id), graph.downstream_cone(id));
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

/// **A measure's box reads the landed run, as every box's status
/// does**: while the document has moved past the landed evaluation,
/// the box shows what that run measured on the document it ran over,
/// and the new value arrives with the run that measures it.
///
/// Red if the graph blanks a value while a run is outstanding, or keeps
/// the old one once the new run has landed.
#[test]
#[allow(clippy::expect_used)]
fn a_measure_box_shows_the_landed_value_until_the_next_run_lands() {
    use pncad::document::{Dimension, MeasurePrimitive, Node, SitedRef};
    use pncad::prelude::StableName;
    use pncad::select::{CapEnd, EntityKind, RoleSeg};
    use viewer::props::{Computed, SlotValue};
    use viewer::session::{DocSession, SessionOp};
    use viewer::tree::Readout;

    let tol = Tol::witness();
    // The plate is `thickness / 2` deep, and the measure reads it back.
    let (mut doc, _, extrude) = crate::common::parametric_plate(tol);
    let cap = |end| {
        SitedRef::new(
            extrude,
            StableName {
                kind: EntityKind::Face,
                node: extrude,
                path: vec![RoleSeg::Cap(end)],
            },
        )
    };
    let measure = crate::common::insert_into(
        &mut doc,
        Node::measure(&MeasurePrimitive::Distance {
            a: cap(CapEnd::Start),
            b: cap(CapEnd::End),
        }),
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let measured = |session: &DocSession| {
        session
            .recipe_graph()
            .node_box(measure)
            .expect("a measure is a box")
            .row
            .readout
            .clone()
    };
    let reading = |metres| {
        Some(Readout::Value(Computed {
            canonical: metres,
            dimension: Dimension::Length,
        }))
    };
    let landed = reading(0.004);
    assert_eq!(measured(&session), landed);

    session.perform(SessionOp::SetVariable {
        var: crate::common::thickness_var(session.committed_doc()),
        value: SlotValue::Continuous(0.012),
    });
    assert!(session.busy(), "the premise: the document has moved on");
    assert_eq!(
        measured(&session),
        landed,
        "the box is the landed picture's until the next one lands"
    );
    session.pump();
    assert_eq!(measured(&session), reading(0.006));
}

/// **No words the viewer shows send the reader to a tree**: there is no
/// feature tree (GUI-DESIGN G6), so no string literal in the crate's
/// production source — a pick prompt, a hover text, a refusal — says
/// "tree" as a word. Test-only items are not read; an identifier that
/// holds the word inside it (`viewer_tree`) is not the word.
///
/// *Breaks if* a prompt tells a person to pick something "in the tree".
#[test]
#[allow(clippy::expect_used)]
fn no_shown_words_send_the_reader_to_a_tree() {
    use test_utils::source::{Region, cfg_test_extents, code_only, keeping, rust_sources};

    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut hits = Vec::new();
    for path in rust_sources(&src) {
        let text = std::fs::read_to_string(&path).expect("a readable source file");
        let tests = cfg_test_extents(&code_only(&text));
        let literals = keeping(&text, &[Region::Literal]).to_ascii_lowercase();
        let bytes = literals.as_bytes();
        for (at, _) in literals.match_indices("tree") {
            let alone = (at == 0 || !word(bytes[at - 1]))
                && bytes.get(at + 4).is_none_or(|&after| !word(after));
            if alone && !tests.iter().any(|extent| extent.contains(&at)) {
                let line = text[..at].lines().count();
                hits.push(format!("{}:{line}", path.display()));
            }
        }
    }
    assert!(hits.is_empty(), "shown words that say \"tree\": {hits:#?}");
}

/// **A node's row read alone is its row in the list, and the list is
/// the graph's boxes**: for every node of a measured plate beside a
/// `new_space()` nothing reads, `node_row` answers what `tree_rows`
/// holds for it (the world, which has no row, answering `None` in
/// both), the rows are the recipe graph's boxes, and once a run lands
/// the space, which the run schedules nowhere, is `Ok`; before a run
/// lands and after.
///
/// *Breaks if* the status read of one node, the rows and the graph's
/// boxes stop agreeing on which nodes have a row (a run's rows dropping
/// the space it does not schedule), or dress them differently.
#[test]
#[allow(clippy::expect_used)]
fn a_nodes_row_read_alone_is_its_row_in_the_list() {
    use viewer::session::DocSession;

    use pncad::document::{MeasurePrimitive, SitedRef};
    use pncad::prelude::StableName;
    use pncad::select::{CapEnd, EntityKind, RoleSeg};

    // The parametric plate and a measure across it: a profile, a
    // variable-driven extrude and an observation, which `dress` reads
    // a landed value into. (A corpus document costs seconds to land.)
    let tol = Tol::witness();
    let (mut doc, _, extrude) = crate::common::parametric_plate(tol);
    let cap = |end| {
        SitedRef::new(
            extrude,
            StableName {
                kind: EntityKind::Face,
                node: extrude,
                path: vec![RoleSeg::Cap(end)],
            },
        )
    };
    crate::common::insert_into(
        &mut doc,
        Node::measure(&MeasurePrimitive::Distance {
            a: cap(CapEnd::Start),
            b: cap(CapEnd::End),
        }),
        tol,
    );
    let orphan = crate::common::insert_into(&mut doc, Node::Space, tol);
    let ids = doc.ids();
    let mut session = DocSession::inline(doc, tol);
    let agree = |session: &DocSession, when: &str| {
        let rows = session.tree_rows();
        for &id in &ids {
            let listed = rows.iter().find(|row| row.id == id);
            assert_eq!(session.node_row(id).as_ref(), listed, "{when}: {id:?}");
        }
        let boxes: BTreeSet<RecipeNodeId> = session
            .recipe_graph()
            .boxes()
            .iter()
            .map(GraphBox::id)
            .collect();
        let listed: BTreeSet<RecipeNodeId> = rows.iter().map(|row| row.id).collect();
        assert_eq!(boxes, listed, "{when}: the rows are the boxes");
        assert!(
            listed.contains(&orphan),
            "{when}: the orphan space has a row"
        );
    };
    agree(&session, "before a run lands");
    session.pump();
    agree(&session, "landed");
    assert_eq!(
        session.node_row(orphan).map(|row| row.status),
        Some(viewer::tree::RowStatus::Ok),
        "a landed run is over the space it schedules nowhere"
    );
}
