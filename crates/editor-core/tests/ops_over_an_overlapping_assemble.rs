//! **Ops over an overlapping `⊔`, through the document** (the rule of
//! `work/bypiece/an-op-over-an-assembly-answers-only-for-what-it-made.md`;
//! DESIGN `[topology.tiers]`, `[operations.operators]`,
//! `[topology.records]`): an assembly keeps its pieces separate, its
//! overlap is one interference finding at the `⊔`, and an op over it
//! answers only for what it made.
//!
//! The operand is two crossed bars, `x` 4 × 1 × 1 along x from z 0 and
//! `y` 1 × 4 × 1 along y from z 0.25: their interiors overlap in the
//! 1 × 1 × 0.75 cell at the centre, and no face of one lies in a face
//! of the other. A row that holds the rule asserts it; a row that does
//! not asserts what the door does today and names the row its fix
//! lands under.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, insert, len, plane_on};
use editor_core::{
    Bodies, BodyRead, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId, StableName,
    names::EntityKey, names::Entry,
};
use geom_core::{Interval, Point3, Tol};
use topo::{Backing, Cell};

/// One bar's volume.
const BAR: f64 = 4.0;

/// A block's x span, y span, base z and height.
type Spans = ((f64, f64), (f64, f64), f64, f64);

/// The tool `t` through both bars' tops: 3 × 3 × 2 from z 0.5. It
/// shares 1.5 with `x` and 2.25 with `y`.
const T: Spans = ((-1.5, 1.5), (-1.5, 1.5), 0.5, 2.0);

/// `body` stood in the world, where the product reads it.
pub(crate) fn stand(doc: ProfileDoc, body: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let read = fixture::body_read(&doc, body.into());
    insert(doc, fixture::stood(BodyRead::plain(read)))
}

/// A block over `spans` in `target`'s space.
fn block_in(
    doc: ProfileDoc,
    target: RecipeNodeId,
    (x, y, z0, dz): Spans,
) -> (ProfileDoc, RecipeNodeId) {
    block_on(doc, target, x, y, z0, dz)
}

/// The bar `x` in the world, the bar `y` over `y_span` in its space,
/// and their `⊔`: `(doc, x, y, the ⊔)`.
fn bars(name: &str, y_span: (f64, f64)) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, x) = block(doc, (-2.0, 2.0), (-0.5, 0.5), 1.0);
    let (doc, x) = stand(doc, x);
    let (doc, y) = block_on(doc, x, (-0.5, 0.5), y_span, 0.25, 1.0);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![x.into(), y.into()]),
        },
    );
    (doc, x, y, asm)
}

/// [`bars`], crossed.
fn crossed(name: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    bars(name, (-2.0, 2.0))
}

/// `doc` with `of` split by the plane through `origin` along `normal`.
fn split(
    doc: ProfileDoc,
    of: RecipeNodeId,
    origin: [f64; 3],
    normal: [f64; 3],
) -> (ProfileDoc, RecipeNodeId) {
    let tool = plane_on(&doc, of, origin, normal);
    insert(
        doc,
        Node::Split {
            target: of.into(),
            tool,
        },
    )
}

/// The verb `op` (`−`, `∪` or `∩`) of `a` and `t`.
pub(crate) fn boolean(
    doc: ProfileDoc,
    op: char,
    a: Operand,
    t: RecipeNodeId,
) -> (ProfileDoc, RecipeNodeId) {
    let node = match op {
        '−' => Node::Subtract {
            from: BodyRead::plain(a),
            tool: Bodies::spelled(vec![t.into()]),
        },
        '∪' => Node::Union {
            members: Bodies::spelled(vec![BodyRead::plain(a), t.into()]),
        },
        '∩' => Node::Intersect {
            members: Bodies::spelled(vec![BodyRead::plain(a), t.into()]),
        },
        other => panic!("no verb {other}"),
    };
    insert(doc, node)
}

/// What one output built.
struct Built {
    solids: usize,
    /// Each solid's volume, summed.
    volume: f64,
    /// Each solid's volume, smallest first, where every face is planar
    /// ([`solid_volumes`]).
    volumes: Vec<f64>,
    records: topo::ContactRecords,
}

/// **Each solid's volume, smallest first**, by the divergence theorem
/// over its faces' polygonal loops: the cone from the origin over each
/// oriented loop: exact for a planar, straight-edged body ([`assert_volumes`]
/// checks it against the certified total), wrong for a curved one.
fn solid_volumes(body: &topo::Body<f64>) -> Vec<f64> {
    let at = |v| {
        let point = body.get_vertex(v).expect("a live vertex").point;
        *body.get_point(point).expect("a live point")
    };
    let mut volumes: Vec<f64> = body
        .solids()
        .map(|(solid, _)| {
            let mut six = 0.0;
            for face in body.faces_of_solid(solid).expect("a live solid") {
                for (_, l, _) in body.face(face).expect("a live face").loops() {
                    let topo::LoopBoundary::Cycle { first } = l.boundary else {
                        continue;
                    };
                    let ring: Vec<_> = body
                        .loop_cycle(first)
                        .expect("a closed loop")
                        .into_iter()
                        .map(|he| at(body.get_half_edge(he).expect("a live half-edge").start))
                        .collect();
                    let a = ring[0];
                    for w in ring[1..].windows(2) {
                        let (b, c) = (w[0], w[1]);
                        six += a.x * (b.y * c.z - b.z * c.y) - a.y * (b.x * c.z - b.z * c.x)
                            + a.z * (b.x * c.y - b.y * c.x);
                    }
                }
            }
            six / 6.0
        })
        .collect();
    volumes.sort_by(f64::total_cmp);
    volumes
}

pub(crate) fn framed<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
    port: u8,
) -> &editor_core::Framed<T> {
    ev.value(id)
        .and_then(|v| v.payload.output_body(u32::from(port)).ok())
        .unwrap_or_else(|| panic!("{id:?} holds no body at {port}"))
}

/// The refusal `id` evaluated to, spelled, if it refused.
pub(crate) fn refusal<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> Option<String> {
    crate::fixture::own_failure(ev, id).map(|e| format!("{:?}", e.kind))
}

/// `id`'s output `port` at f64, or its refusal.
fn at_f64(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Result<Built, String> {
    let ev = crate::blocks::run(doc);
    if let Some(why) = refusal(&ev, id) {
        return Err(why);
    }
    let value = framed(&ev, id, port);
    let finished = value
        .holding()
        .finished(Tol::witness())
        .unwrap_or_else(|e| panic!("{id:?}'s body finishes: {e:?}"));
    let volume = topo::test_support::pinned_volume("the value", &finished, Tol::witness()).volume;
    let volumes = solid_volumes(value.body());
    Ok(Built {
        solids: value.body().solids().count(),
        volume,
        volumes,
        records: value.holding().records().clone(),
    })
}

/// `id`'s solid count at `port` at Interval, or its refusal.
fn at_interval(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Result<usize, String> {
    let ev = crate::corpus::eval::<Interval>(doc);
    match refusal(&ev, id) {
        Some(why) => Err(why),
        None => Ok(framed(&ev, id, port).body().solids().count()),
    }
}

/// The shell count of each solid of `id`'s output `port` at Interval,
/// or its refusal.
fn shells_at_interval(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Result<Vec<usize>, String> {
    let ev = crate::corpus::eval::<Interval>(doc);
    match refusal(&ev, id) {
        Some(why) => Err(why),
        None => Ok(framed(&ev, id, port)
            .body()
            .solids()
            .map(|(_, solid)| solid.shells.len())
            .collect()),
    }
}

/// The interference findings of the at-rest check over `doc` (every
/// `⊔` in it, and the product) with `id`'s output `port` its product.
fn interference(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> usize {
    let doc = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(Operand::Output { node: id, port }),
            },
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("the product slot takes {id:?}: {e:?}"))
        .doc;
    let ev = crate::blocks::run(&doc);
    let findings = fixture::at_rest(&doc, &ev).unwrap_or_else(|e| panic!("the check runs: {e}"));
    fixture::interference(&findings).len()
}

/// What the checks report over `doc` with `id`'s output `port` its
/// product, but for its variables nothing uses: how many overlaps, each
/// pair no check could read with the body it was reported over, and the
/// at-rest touches left unproven, each by the outputs its cells are read
/// at.
struct Reported {
    interference: usize,
    unread: Vec<(editor_core::FindingSubject, String)>,
    touches: Vec<Vec<editor_core::VarId>>,
}

fn reported(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Reported {
    let doc = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(Operand::Output { node: id, port }),
            },
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("the product slot takes {id:?}: {e:?}"))
        .doc;
    let ev = crate::blocks::run(&doc);
    let report = editor_core::run_checks(
        &doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the checks run: {e}"));
    let mut out = Reported {
        interference: fixture::interference(&report.findings).len(),
        unread: Vec::new(),
        touches: Vec::new(),
    };
    for finding in report.findings {
        match finding.evidence {
            editor_core::CheckEvidence::AtRest { evidence } => {
                out.unread.push((finding.subject, format!("{evidence:?}")));
            }
            editor_core::CheckEvidence::UnprovenCoincidence { row, .. }
                if row.site == topo::DecisionSite::CensusAtRest =>
            {
                out.touches.push(
                    row.cells
                        .iter()
                        .map(|cell| match cell {
                            editor_core::coincide::NamedCell::Entity { input, .. } => *input,
                            other => panic!("a touch at rest is between two cells: {other:?}"),
                        })
                        .collect(),
                );
            }
            _ => {}
        }
    }
    out
}

/// `id`'s output `port` read as the product says the `⊔`'s one overlap
/// and nothing else of the pieces: no pair its census could not read, and
/// no touch.
fn assert_only_the_old_overlap(what: &str, doc: &ProfileDoc, id: RecipeNodeId, port: u8) {
    let said = reported(doc, id, port);
    assert_eq!(said.interference, 1, "{what}: the ⊔'s one finding");
    assert!(said.unread.is_empty(), "{what}: unread: {:?}", said.unread);
    assert!(
        said.touches.is_empty(),
        "{what}: touches: {:?}",
        said.touches
    );
}

/// `id`'s output `port` built, at f64 and at Interval, as `solids`
/// solids of total volume `volume` (read at f64).
fn assert_built(
    what: &str,
    doc: &ProfileDoc,
    id: RecipeNodeId,
    port: u8,
    solids: usize,
    volume: f64,
) -> Built {
    let built = at_f64(doc, id, port).unwrap_or_else(|why| panic!("{what}: refused: {why}"));
    assert_eq!(built.solids, solids, "{what}: the solids");
    assert!(
        (built.volume - volume).abs() < 1e-9,
        "{what}: the volume {} is not {volume}",
        built.volume
    );
    assert_eq!(
        at_interval(doc, id, port),
        Ok(solids),
        "{what}: the solids at Interval"
    );
    built
}

/// Each solid of `built` at the volume `want` holds, smallest first, on
/// a planar body: the solids' volumes sum to the certified total.
fn assert_volumes(what: &str, built: &Built, want: &[f64]) {
    assert!(
        (built.volumes.iter().sum::<f64>() - built.volume).abs() < 1e-9,
        "{what}: the solids' volumes {:?} do not sum to {}",
        built.volumes,
        built.volume
    );
    assert!(
        built.volumes.len() == want.len()
            && built
                .volumes
                .iter()
                .zip(want)
                .all(|(v, w)| (v - w).abs() < 1e-9),
        "{what}: the solids' volumes {:?} are not {want:?}",
        built.volumes
    );
}

/// `id` refused at f64 and at Interval, each refusal spelling `word`.
fn assert_refused(what: &str, doc: &ProfileDoc, id: RecipeNodeId, word: &str) {
    let at = [
        ("f64", at_f64(doc, id, 0).err()),
        ("Interval", at_interval(doc, id, 0).err()),
    ];
    for (scalar, why) in at {
        let why = why.unwrap_or_else(|| panic!("{what}: built at {scalar}"));
        assert!(
            why.contains(word),
            "{what}: at {scalar} the refusal is not {word}: {why}"
        );
    }
}

/// The name of `node`'s edge between `a` and `b`.
fn edge_named(doc: &ProfileDoc, node: RecipeNodeId, a: [f64; 3], b: [f64; 3]) -> StableName {
    let ev = crate::blocks::run(doc);
    let body = fixture::in_space(framed(&ev, node, 0));
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let at = |p: Point3<f64>, q: [f64; 3]| (p - Point3::new(q[0], q[1], q[2])).norm() < 1e-12;
    fixture::table(&ev, node)
        .iter()
        .find_map(|(n, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Edge(e) => {
                    let (v0, v1) = body.edge_vertices(e).unwrap();
                    let (s, t) = (point(v0), point(v1));
                    ((at(s, a) && at(t, b)) || (at(s, b) && at(t, a))).then(|| n.clone())
                }
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .unwrap_or_else(|| panic!("an edge named between {a:?} and {b:?}"))
}

fn fillet(
    doc: ProfileDoc,
    of: RecipeNodeId,
    edge: StableName,
    r: f64,
) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Fillet {
            radius: len(r),
            selection: Operand::select(of, vec![edge]),
        },
    )
}

/// `of` hollowed to walls 0.1 thick, sealed.
fn shell(doc: ProfileDoc, of: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    insert(doc, Node::shell(of, len(0.1), None))
}

/// **The crossed bars' `⊔` keeps both bars, with one interference
/// finding**: two solids, each bar's volume, the overlap reported once.
#[test]
fn crossed_bars_assembled_keep_both_bars_with_one_finding() {
    let (doc, _, _, asm) = crossed("crossed-bars");
    assert_built("the ⊔", &doc, asm, 0, 2, 2.0 * BAR);
    assert_eq!(interference(&doc, asm, 0), 1, "the overlap, once");
}

/// The records of `id`'s body as a reader takes it, finished: at Interval a
/// `⊔`'s census runs there and not at the `⊔`.
fn records_taken<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> usize {
    let taken = framed(ev, id, 0)
        .holding()
        .finished(Tol::witness())
        .unwrap_or_else(|e| panic!("{id:?}'s body finishes: {e:?}"));
    topo::FinishedBody::records(&*taken).rows().len()
}

/// The at-rest rows the checks report of the product `id`, and its records
/// at f64 and at Interval.
fn touches(doc: &ProfileDoc, id: RecipeNodeId) -> (Vec<topo::Relation>, usize, usize) {
    let doc = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(id.into()),
            },
            Tol::witness(),
        )
        .expect("the product is set")
        .doc;
    let ev = crate::blocks::run(&doc);
    let report = editor_core::run_checks(
        &doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the checks run: {e}"));
    let rows = fixture::rests_said(&report)
        .into_iter()
        .map(|(_, row)| row.relation)
        .collect();
    let interval = crate::corpus::eval::<Interval>(&doc);
    (rows, records_taken(&ev, id), records_taken(&interval, id))
}

/// **A touch beside an overlap is said, and so is the overlap**
/// (`[assertions]`: no outcome of the census is silence). A bridge over a
/// slab, one foot sunk into it and the other resting on it: one
/// interference finding, and one contact with its record, at f64 and at
/// Interval. The crossed bars overlap and touch nowhere, so they report no
/// contact and hold no record. Red if the overlap silences the rest. A
/// touch that is the overlap's own shadow is
/// `census_records_what_it_decides::a_corner_line_inside_an_overlap_is_not_recorded`'s.
#[test]
fn a_foot_at_rest_beside_a_foot_that_sank_is_one_contact_and_one_interference() {
    let doc = ProfileDoc::empty_derived("a-foot-beside-an-overlap", Tol::witness());
    let (doc, slab) = block(doc, (0.0, 3.0), (0.0, 1.0), 1.0);
    let (doc, slab) = stand(doc, slab);
    // The bridge stands across y, between z 0.25 and 0.75: its feet reach
    // down to the slab's wall at y = 1, one 0.2 past it.
    let outline = vec![
        (0.25, 0.8),
        (0.75, 0.8),
        (0.75, 1.5),
        (2.25, 1.5),
        (2.25, 1.0),
        (2.75, 1.0),
        (2.75, 2.0),
        (0.25, 2.0),
    ];
    let (doc, outline) = insert(doc, Node::Profile(fixture::desc(vec![outline])));
    let (doc, bridge) = insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(0.5),
            slide: editor_core::straight(),
        },
    );
    let (doc, bridge) = fixture::slid(doc, slab, bridge, [0.0, 0.0, 0.25]);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![slab.into(), bridge.into()]),
        },
    );
    assert_eq!(interference(&doc, asm, 0), 1);
    assert_eq!(
        touches(&doc, asm),
        (vec![topo::Relation::SameOpposite], 1, 1)
    );

    let (doc, _, _, crossed) = crossed("crossed-bars-touch-nowhere");
    assert_eq!(interference(&doc, crossed, 0), 1);
    assert_eq!(touches(&doc, crossed), (vec![], 0, 0));
}

/// **A split of the crossed bars keeps each bar's pieces apart, and
/// the `⊔`'s one finding** (the rule's point 1): split across x at 0.25
/// and across z at 0.5, each side holds one piece of each bar at their
/// volumes, and the check reads the overlap once, at the `⊔`. Red on a
/// piece sort that reads the two crossing outers as one inside the
/// other.
#[test]
fn a_split_of_the_crossed_bars_keeps_each_bars_pieces_and_the_one_finding() {
    for (what, origin, normal, [above, below]) in [
        // Above x = 0.25: x's 1.75 and y's 0.25 × 4.
        ("across x", [0.25, 0.0, 0.5], [1.0, 0.0, 0.0], [2.75, 5.25]),
        // Above z = 0.5: x's 0.5 × 4 and y's 0.75 × 4.
        ("across z", [0.0, 0.0, 0.5], [0.0, 0.0, 1.0], [5.0, 3.0]),
    ] {
        let (doc, _, _, asm) = crossed("crossed-bars-split");
        let (doc, cut) = split(doc, asm, origin, normal);
        for (port, volume) in [(0, above), (1, below)] {
            let what = format!("{what}, side {port}");
            assert_built(&what, &doc, cut, port, 2, volume);
            assert_only_the_old_overlap(&what, &doc, cut, port);
        }
    }
}

/// **A split through the line two bars' skins cross along leaves two
/// stubs touching there, recorded by the split** (the rule's point 2, at
/// a door that takes the `⊔` whole): the crossed bars split by the plane
/// `x + y = 1`, through their corner line at (0.5, 0.5). Above, what is
/// left of each bar meets the other's only along that line, from z 0.25
/// to 1, on an edge the cut made on each: the side holds the touch and its
/// two ends, each record citing a row of the split's own, and the check
/// reports each row over the split's output. Below, the bars overlap as
/// they did, and nothing new is said of it. Red with no made-cell read (no
/// record), and on a read that takes every pair of the side for made (the
/// side below reports what the `⊔` did).
#[test]
fn a_split_through_a_corner_line_of_the_crossed_bars_records_the_touch_it_makes() {
    let (doc, _, _, asm) = crossed("crossed-bars-corner");
    let tool = fixture::plane_on_frame(&doc, asm, [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    let (doc, cut) = insert(
        doc,
        Node::Split {
            target: asm.into(),
            tool,
        },
    );
    let above = at_f64(&doc, cut, 0).unwrap_or_else(|why| panic!("above: refused: {why}"));
    assert_eq!(above.solids, 2, "above: a stub of each bar");
    let rows = above.records.rows();
    let edges = rows
        .iter()
        .filter(|r| matches!(r.record.cells(), [Cell::Edge(_), Cell::Edge(_)]))
        .count();
    assert_eq!(
        (edges, rows.len()),
        (1, 3),
        "the line and its ends: {rows:?}"
    );
    let ev = crate::blocks::run(&doc);
    let listed = &ev.value(cut).expect("the split built").coincidences;
    for r in rows {
        for b in r.cites.iter() {
            let Backing::Decided(k) = b else {
                panic!("above: a touch the split made cites {b:?}");
            };
            assert_eq!(
                listed[k as usize].site,
                topo::DecisionSite::CensusAtRest,
                "above: the row a touch cites"
            );
        }
    }
    let said = reported(&doc, cut, 0);
    let output = doc.output(cut, 0).expect("the split's side above");
    assert_eq!(
        said.touches,
        vec![vec![output; 2]; 3],
        "above: each touch is the split's, read at its output"
    );
    assert_eq!(said.interference, 1, "above: the ⊔'s one finding");
    assert!(said.unread.is_empty(), "above: {:?}", said.unread);
    assert_eq!(at_interval(&doc, cut, 0), Ok(2), "above, at Interval");

    let below = at_f64(&doc, cut, 1).unwrap_or_else(|why| panic!("below: refused: {why}"));
    assert_eq!((below.solids, below.records.len()), (2, 0), "below");
}

/// **A split's touch follows its body into a later op and a copy**: the
/// side above of the split through the corner line, shelled. The shell
/// carries the three records and reads none of the pair again, and the
/// check says the three touches once, as the split's.
#[test]
fn a_shell_of_a_split_side_carries_the_touch_the_split_made() {
    let (doc, _, _, asm) = crossed("crossed-bars-corner-shell");
    let tool = fixture::plane_on_frame(&doc, asm, [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    let (doc, cut) = insert(
        doc,
        Node::Split {
            target: asm.into(),
            tool,
        },
    );
    let (doc, s) = insert(
        doc,
        Node::shell(Operand::Output { node: cut, port: 0 }, len(0.05), None),
    );
    let built = at_f64(&doc, s, 0).unwrap_or_else(|why| panic!("the shell: refused: {why}"));
    assert_eq!(built.solids, 2, "the shell of each stub");
    let rows = built.records.rows();
    assert_eq!(rows.len(), 3, "the split's touches: {rows:?}");
    assert!(
        rows.iter()
            .all(|r| r.cites.iter().all(|b| matches!(b, Backing::Carried { .. }))),
        "each is carried: {rows:?}"
    );
    let said = reported(&doc, s, 0);
    assert_eq!(said.touches.len(), 3, "each touch once: {:?}", said.touches);
    assert!(said.unread.is_empty(), "{:?}", said.unread);
}

/// A rod of radius 0.5 about its own z, 4 tall, stood in the world, and a
/// block 2 × 1.65 × 1 from z 1 that its wall runs into, `y` from 0.35: no
/// vertex of either lies in the other and no line edge of the rod meets
/// the block, so what is between them is read of the rod's curved wall
/// alone, which the census cannot decide. `(doc, the ⊔)`.
fn rod_and_block(name: &str) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, circle) = insert(
        doc,
        Node::Profile(editor_core::ProfileProgram {
            loops: vec![
                editor_core::LoopProgram::circle_split(0.0, 0.0, 0.5, 2, 0.0)
                    .expect("a circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, rod) = insert(
        doc,
        Node::Extrude {
            profile: circle.into(),
            distance: len(4.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, rod) = stand(doc, rod);
    let (doc, block) = block_on(doc, rod, (-1.0, 1.0), (0.35, 2.0), 1.0, 1.0);
    insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![rod.into(), block.into()]),
        },
    )
}

/// **A pair a split or a shell carried is not read again, and one it made
/// and cannot read is said at that door**: a rod whose curved wall runs
/// into a block, a pair the census of the `⊔` leaves undecided.
///
/// - Split across z at 3, clear of the block, the side below holds the
///   whole pair, carried, beside the cap the cut made. Its checks say what
///   the `⊔`'s do and nothing more. Red on a gate that reads every pair of
///   the side, which leaves the same pair undecided at the split, and on
///   a product that keeps what its census finds between the side's solids.
/// - Shelled at 0.1, the rod's cavity wall, 0.4 round, runs into the block
///   too: a pair the shell made. The shell builds, and the check says the
///   pair undecided over the shell's output, beside the `⊔`'s own.
#[test]
fn a_curved_pair_is_undecided_at_the_door_that_made_it_and_nowhere_else() {
    let (doc, asm) = rod_and_block("rod-and-block");
    let at_the_assembly = reported(&doc, asm, 0);
    assert_eq!(
        at_the_assembly.interference, 0,
        "the premise: no overlap is decided"
    );
    let of_asm = editor_core::FindingSubject::Census {
        read: doc.output(asm, 0).expect("the ⊔'s output"),
    };
    assert!(
        !at_the_assembly.unread.is_empty()
            && at_the_assembly
                .unread
                .iter()
                .all(|(subject, _)| *subject == of_asm),
        "the premise: the ⊔ leaves the pair undecided: {:?}",
        at_the_assembly.unread
    );

    let (cut_doc, cut) = split(doc.clone(), asm, [0.0, 0.0, 3.0], [0.0, 0.0, 1.0]);
    let below = at_f64(&cut_doc, cut, 1).unwrap_or_else(|why| panic!("below: refused: {why}"));
    assert_eq!(below.solids, 2, "below: the rod's part and the block");
    let said = reported(&cut_doc, cut, 1);
    assert_eq!(
        said.unread, at_the_assembly.unread,
        "below: the ⊔'s and no more"
    );

    let (shelled, s) = shell(doc, asm);
    let built = at_f64(&shelled, s, 0).unwrap_or_else(|why| panic!("the shell: refused: {why}"));
    assert_eq!(built.solids, 2, "the rod and the block, each hollow");
    let said = reported(&shelled, s, 0);
    let of_shell = editor_core::FindingSubject::Census {
        read: shelled.output(s, 0).expect("the shell's output"),
    };
    let (at_asm, at_shell): (Vec<_>, Vec<_>) = said
        .unread
        .into_iter()
        .partition(|(subject, _)| *subject == of_asm);
    assert_eq!(
        at_asm, at_the_assembly.unread,
        "the shell: the ⊔'s, as it was"
    );
    assert!(
        !at_shell.is_empty() && at_shell.iter().all(|(subject, _)| *subject == of_shell),
        "the shell: the pair it made, at its output: {at_shell:?}"
    );
}

/// **What a split could not read of each side is said over that side**: the
/// rod and the block split across both, at z 1.5. The two caps of each side
/// lie on one plane, one of them round, and are read since ATREST PR 12236
/// (the region door reads outlines with arcs), so each side says one pair
/// left undecided, the rod's wall within reach of the block. Red where one
/// side's are said over the other's output.
#[test]
fn each_side_of_a_split_says_what_its_own_gate_left_unread() {
    let (doc, asm) = rod_and_block("rod-and-block-cut");
    let (doc, cut) = split(doc, asm, [0.0, 0.0, 1.5], [0.0, 0.0, 1.0]);
    let said = reported(&doc, cut, 0).unread;
    let over = |port| {
        let read = doc.output(cut, port).expect("the split's output");
        let of = editor_core::FindingSubject::Census { read };
        said.iter().filter(|(subject, _)| *subject == of).count()
    };
    assert_eq!([over(0), over(1)], [1, 1], "{said:?}");
}

/// **A meeting that no door read is still reported by the product**: the
/// side below of the crossed bars' split, cut whole by a tool through `y`
/// alone, is a Boolean's result, whose door reads no piece of it against
/// another; and that result split again, clear of the overlap, carries the
/// overlapping parts of `x` and `y`. No door decided that pair, so the
/// product's census says it over the split as it does over the Boolean. Red
/// on a product that discards what it finds between the solids of any
/// split's side.
#[test]
fn a_split_of_pieces_no_door_read_leaves_their_meeting_to_the_product() {
    let (doc, x, _, asm) = crossed("unread-pieces");
    let (doc, below) = split(doc, asm, [0.25, 0.0, 0.5], [1.0, 0.0, 0.0]);
    let side = Operand::Output {
        node: below,
        port: 1,
    };
    let (doc, t) = block_in(doc, x, ((-1.0, 1.0), (1.2, 1.8), -1.0, 3.0));
    let (doc, whole) = boolean(doc, '−', side, t);
    let premise = reported(&doc, whole, 0);
    assert!(
        premise
            .unread
            .iter()
            .any(|(_, e)| e.contains("InsideArrival")),
        "the premise: the Boolean's product says the overlap: {:?}",
        premise.unread
    );
    let (doc, cut) = split(doc, whole, [-1.5, 0.0, 0.5], [1.0, 0.0, 0.0]);
    let built = at_f64(&doc, cut, 0).unwrap_or_else(|why| panic!("refused: {why}"));
    assert_eq!(built.solids, 3, "x's part and y's two");
    let said = reported(&doc, cut, 0);
    assert!(
        said.unread.iter().any(|(_, e)| e.contains("InsideArrival")),
        "the split's product says the overlap: {:?}",
        said.unread
    );
}

/// **A split of a tee whose end lies inside its neighbour splits each
/// piece on its own, and keeps the `⊔`'s one finding**: the bar `y`
/// stopped at y = −0.3, inside `x`, split across y at 0, across z at 0.5
/// and across x at 0.25; each side holds one piece of each bar at their
/// volumes, and the check reads the overlap once, at the `⊔`. Red on a
/// piece sort that reads `y`'s piece as standing inside `x`'s material
/// (`Split(Pieces(Overlapping))`).
#[test]
fn a_split_of_a_tee_whose_end_lies_inside_its_neighbour_splits_each_piece() {
    // Each side's two solids, smallest first.
    for (what, origin, normal, [above, below]) in [
        // Above y = 0: x's 2.0 and y's 2.0; below: x's 2.0 and y's 0.3.
        (
            "across y",
            [0.0, 0.0, 0.5],
            [0.0, 1.0, 0.0],
            [[2.0, 2.0], [0.3, 2.0]],
        ),
        // Above z = 0.5: x's 2.0 and y's 0.75 × 2.3; below: 2.0 and 0.25 × 2.3.
        (
            "across z",
            [0.0, 0.0, 0.5],
            [0.0, 0.0, 1.0],
            [[1.725, 2.0], [0.575, 2.0]],
        ),
        // Above x = 0.25: x's 1.75 and y's 0.25 × 2.3; below: 2.25 and 0.75 × 2.3.
        (
            "across x",
            [0.25, 0.0, 0.5],
            [1.0, 0.0, 0.0],
            [[0.575, 1.75], [1.725, 2.25]],
        ),
    ] {
        let (doc, _, _, asm) = bars("tee-split", (-0.3, 2.0));
        let (doc, cut) = split(doc, asm, origin, normal);
        for (port, volumes) in [(0, above), (1, below)] {
            let what = format!("{what}, side {port}");
            let built = assert_built(&what, &doc, cut, port, 2, volumes.iter().sum());
            assert_volumes(&what, &built, &volumes);
            assert_eq!(
                interference(&doc, cut, port),
                1,
                "{what}: the ⊔'s one finding"
            );
        }
    }
}

/// **A split that leaves one piece's part wholly inside the other's
/// keeps both**: the bar `y` 1 × 2.3 × 0.5 from z 0.25, its end inside
/// `x`, split across y at 0; below, `y`'s 0.3 × 0.5 stub lies wholly
/// inside `x`'s half, an outer straight inside another piece's outer,
/// and stays a piece of its own beside it. Red on a piece sort that
/// probes one operand solid's shells against another's.
#[test]
fn a_split_leaving_one_piece_buried_in_the_other_keeps_both() {
    let doc = ProfileDoc::empty_derived("buried-split", Tol::witness());
    let (doc, x) = block(doc, (-2.0, 2.0), (-0.5, 0.5), 1.0);
    let (doc, x) = stand(doc, x);
    let (doc, y) = block_on(doc, x, (-0.5, 0.5), (-0.3, 2.0), 0.25, 0.5);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![x.into(), y.into()]),
        },
    );
    let (doc, cut) = split(doc, asm, [0.0, 0.0, 0.5], [0.0, 1.0, 0.0]);
    // Above: x's 2.0 and y's 2.0 × 0.5; below: x's 2.0 and y's 0.3 × 0.5.
    for (port, volume) in [(0, 3.0), (1, 2.15)] {
        let what = format!("side {port}");
        assert_built(&what, &doc, cut, port, 2, volume);
        assert_eq!(
            interference(&doc, cut, port),
            1,
            "{what}: the ⊔'s one finding"
        );
    }
}

/// **A cut or a meet of the `⊔` by a tool through both bars is right
/// piece by piece, and reports the overlap twice**: each bar is cut or
/// met alone (two solids, the volumes the bars give separately), but the
/// distribution's census over the cut pieces decides their overlap
/// again at the cut, beside the `⊔`'s own. The rule reports it once, at
/// the `⊔`; today's count moves under
/// `work/bypiece/a-cut-distributed-over-a-seat-re-decides-the-seat-and-reports-its-split-tool.md`.
#[test]
fn a_cut_of_the_crossed_bars_is_right_by_piece_and_reports_the_overlap_twice() {
    for (op, volume) in [('−', 2.0 * BAR - 1.5 - 2.25), ('∩', 1.5 + 2.25)] {
        let (doc, x, _, asm) = crossed("crossed-bars-cut");
        let (doc, t) = block_in(doc, x, T);
        let (doc, b) = boolean(doc, op, asm.into(), t);
        assert_built(&format!("⊔ {op} t"), &doc, b, 0, 2, volume);
        assert_eq!(
            interference(&doc, b, 0),
            2,
            "⊔ {op} t: the ⊔'s finding and the cut's census's"
        );
    }
}

/// The solids `id` holds: none where its value is the empty body.
fn left_solids<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> usize {
    assert_eq!(refusal(ev, id), None, "it builds");
    let value = ev.value(id).expect("a value");
    if value.payload.is_empty() {
        return 0;
    }
    framed(ev, id, 0).body().solids().count()
}

/// [`left_solids`], and their volume to a thousandth.
fn left(ev: &Evaluation<f64>, id: RecipeNodeId) -> (usize, f64) {
    let solids = left_solids(ev, id);
    let volume = match solids {
        0 => 0.0,
        _ => solid_volumes(framed(ev, id, 0).body()).iter().sum(),
    };
    (solids, (volume * 1e3).round() / 1e3)
}

/// **A cut by the `⊔` cuts by the bars' material** (DESIGN
/// `[coincidence.booleans]`; `crates/topo/README.md`,
/// `[topo.cut-material]`): a tool of the document reaches the kernel
/// whole. A block inside one bar alone is cut away whole, and a post
/// through both bars' tops keeps what stands over the higher one. Red where
/// a point of the target is asked of both bars' faces at once (a block
/// inside one bar comes back whole), and where the kernel cuts each bar out
/// as it stands.
#[test]
fn a_cut_by_the_crossed_bars_cuts_by_their_material() {
    for (what, spans, solids, volume) in [
        ("in y past x", ((-0.3, 0.3), (1.0, 1.5), 0.5, 0.5), 0, 0.0),
        (
            "in y before x",
            ((-0.3, 0.3), (-1.5, -1.0), 0.5, 0.5),
            0,
            0.0,
        ),
        ("in x past y", ((1.0, 1.5), (-0.3, 0.3), 0.4, 0.5), 0, 0.0),
        (
            "in x before y",
            ((-1.5, -1.0), (-0.3, 0.3), 0.4, 0.5),
            0,
            0.0,
        ),
        ("in both", ((-0.3, 0.3), (-0.3, 0.3), 0.4, 0.5), 0, 0.0),
        // From z 0.5 to 2.5, `y`'s top at 1.25.
        (
            "through both tops",
            ((-0.3, 0.3), (-0.3, 0.3), 0.5, 2.0),
            1,
            0.45,
        ),
    ] {
        let (doc, x, _, asm) = crossed("cut-by-crossed-bars");
        let (doc, t) = block_in(doc, x, spans);
        let (doc, cut) = boolean(doc, '−', t.into(), asm);
        assert_eq!(
            left(&crate::blocks::run(&doc), cut),
            (solids, volume),
            "{what}"
        );
        let ev = crate::corpus::eval::<Interval>(&doc);
        assert_eq!(left_solids(&ev, cut), solids, "{what}, at Interval");
    }
}

/// **A cut that leaves the crossing of the bars' skins refuses its
/// names**: the block `t` about both bars' tops keeps four vertices where
/// an edge of one bar pierces a side of the other. The kernel builds the
/// cut (`crates/topo/tests/a_boolean_of_overlapping_solids.rs`), and a
/// vertex where cells of one operand alone cross has no name yet
/// (`work/bypiece/a-vertex-where-a-cuts-tool-pieces-cross-has-no-name.md`).
#[test]
fn a_cut_leaving_the_crossing_of_the_bars_skins_refuses_its_names() {
    let (doc, x, _, asm) = crossed("cut-by-crossed-bars");
    let (doc, t) = block_in(doc, x, T);
    let (doc, cut) = boolean(doc, '−', t.into(), asm);
    assert_refused("t − ⊔", &doc, cut, "FusedToolPoint");
}

/// **A cut that leaves a rim where two bars meet names it**: a strip through
/// `x`'s top and across `y` keeps an edge between a face of one bar and a face
/// of the other. The same bars united by a node of their own cut the same.
#[test]
fn a_cut_leaving_a_rim_between_two_bars_names_it() {
    let strip = ((-1.0, 1.0), (-0.3, 0.3), 0.5, 2.0);
    let (doc, x, y, asm) = crossed("cut-by-crossed-bars");
    let (doc, t) = block_in(doc, x, strip);
    let (cut_doc, cut) = boolean(doc.clone(), '−', t.into(), asm);
    assert_built("t − ⊔", &cut_doc, cut, 0, 1, 2.4 - 0.3 - 0.45);
    let (doc, united) = boolean(doc, '∪', x.into(), y);
    let (doc, cut) = boolean(doc, '−', t.into(), united);
    assert_built("t − ∪", &doc, cut, 0, 1, 2.4 - 0.3 - 0.45);
}

/// **A union of the `⊔` with a tool through both bars refuses on a join
/// desync, and one that reaches one bar builds.** Each bar's union with `t`
/// builds alone. The `∪` that would make one solid of two overlapping pieces is
/// the rule's refusal (`crates/topo/README.md`, `[topo.one-run]`), which is
/// asked once the run has built; where `t` holds the bars' crossing the run
/// refuses first. A tool reaching only `x` builds `(x ∪ t) ⊔ y` with the `⊔`'s
/// one finding, per the rule.
#[test]
fn a_union_of_the_crossed_bars_refuses_where_it_fuses_both_and_builds_where_it_reaches_one() {
    let (doc, x, _, asm) = crossed("crossed-bars-union");
    let (doc, t) = block_in(doc, x, T);
    let (doc, b) = boolean(doc, '∪', asm.into(), t);
    assert_refused("⊔ ∪ t", &doc, b, "JoinDesync");
    for (which, shared) in [(0, 1.5), (1, 2.25)] {
        let (doc, x, y, _) = crossed("crossed-bars-union");
        let (doc, t) = block_in(doc, x, T);
        let (doc, b) = boolean(doc, '∪', [x, y][which].into(), t);
        let what = format!("bar {which} ∪ t alone");
        assert_built(&what, &doc, b, 0, 1, BAR + 18.0 - shared);
    }
    let (doc, x, _, asm) = crossed("crossed-bars-union");
    // 0.8 × 2 × 2 from z 0.5 at x's far end, clear of y, sharing 0.4 with x.
    let (doc, t) = block_in(doc, x, ((1.0, 1.8), (-1.0, 1.0), 0.5, 2.0));
    let (doc, b) = boolean(doc, '∪', asm.into(), t);
    assert_built(
        "⊔ ∪ a tool at x's end",
        &doc,
        b,
        0,
        2,
        2.0 * BAR + 3.2 - 0.4,
    );
    assert_eq!(interference(&doc, b, 0), 1, "the ⊔'s one finding");
}

/// **The centre cut out of the crossed bars leaves four stubs touching
/// along four edges the cut made, each recorded citing the cut** (the
/// rule's point 2, its worked case): four solids, each bar less its
/// 1 × 1 centre; four edge–edge records and the eight vertex–edge
/// records at their ends, every one citing a row the cut decided; and
/// the overlap, cut away, stays the `⊔`'s one finding. The census that
/// reads them is the distribution's own.
#[test]
fn the_centre_cut_out_of_the_crossed_bars_leaves_four_stubs_touching_along_four_edges() {
    let (doc, x, _, asm) = crossed("crossed-bars-centre");
    let (doc, c) = block_in(doc, x, ((-0.5, 0.5), (-0.5, 0.5), -1.0, 3.0));
    let (doc, cut) = boolean(doc, '−', asm.into(), c);
    let built = assert_built("the centre cut", &doc, cut, 0, 4, 2.0 * (BAR - 1.0));
    let rows = built.records.rows();
    let edges = rows
        .iter()
        .filter(|r| matches!(r.record.cells(), [Cell::Edge(_), Cell::Edge(_)]))
        .count();
    assert_eq!(edges, 4, "four edge–edge touches: {rows:?}");
    assert_eq!(
        rows.len(),
        12,
        "and a vertex–edge touch at each end: {rows:?}"
    );
    assert!(
        rows.iter()
            .all(|r| r.cites.iter().all(|b| matches!(b, Backing::Decided(_)))),
        "every record cites the cut's own rows: {rows:?}"
    );
    assert_eq!(interference(&doc, cut, 0), 1, "the ⊔'s one finding");
}

/// **A shell of the crossed bars hollows each bar, at f64 and at
/// Interval** (`shell(p ⊔ q)` is `shell(p) ⊔ shell(q)`): two solids of
/// 4 − 3.8 × 0.8 × 0.8 each at f64, two solids of an outer shell and a
/// cavity each at Interval, and the `⊔`'s one finding kept. Each bar's
/// cavity is read against its own walls only; where the cavities
/// overlap, the bars already did. Red at Interval on a cavity gate that
/// reads one bar's cavity against the other's walls (`CavityCrosses`).
#[test]
fn a_shell_of_the_crossed_bars_hollows_each_bar_at_f64_and_at_interval() {
    let hollow = BAR - 3.8 * 0.8 * 0.8;
    let (doc, _, _, asm) = crossed("crossed-bars-shell");
    let (whole, s) = shell(doc, asm);
    assert_built("the shell of the ⊔", &whole, s, 0, 2, 2.0 * hollow);
    assert_eq!(
        shells_at_interval(&whole, s, 0),
        Ok(vec![2, 2]),
        "Interval: each bar an outer shell and its cavity"
    );
    assert_only_the_old_overlap("the shell of the ⊔", &whole, s, 0);
}

/// **A fillet of the crossed bars clear of the neighbour keeps the
/// `⊔`'s one finding** (`fillet(p ⊔ q)` is `fillet(p) ⊔ q`): `x`'s far
/// top edge rounded at 0.2.
#[test]
fn a_fillet_of_the_crossed_bars_clear_of_the_neighbour_keeps_the_one_finding() {
    let (doc, _, _, asm) = crossed("crossed-bars-fillet");
    let edge = edge_named(&doc, asm, [2.0, -0.5, 1.0], [2.0, 0.5, 1.0]);
    let (doc, f) = fillet(doc, asm, edge, 0.2);
    let rounded = (1.0 - core::f64::consts::FRAC_PI_4) * 0.2 * 0.2;
    assert_built("the fillet", &doc, f, 0, 2, 2.0 * BAR - rounded);
    assert_eq!(interference(&doc, f, 0), 1, "the ⊔'s one finding");
}

/// The L: 2 × 2 less its 1 × 1 corner, 1 tall, stood in the world; its
/// concave edge stands at `x = y = 1`.
fn ell(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(
        doc,
        Node::Profile(fixture::desc(vec![vec![
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ]])),
    );
    let (doc, l) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    stand(doc, l)
}

/// The L and a second piece over `ring`, between `z.0` and `z.1`, assembled:
/// `(doc, L, the ⊔)`.
fn ell_and(
    name: &str,
    ring: Vec<(f64, f64)>,
    z: (f64, f64),
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, l) = ell(doc);
    let (doc, q) = piece_on(doc, l, vec![ring], z);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![l.into(), q.into()]),
        },
    );
    (doc, l, asm)
}

/// The square `[lo, hi]²`.
fn square(lo: f64, hi: f64) -> Vec<(f64, f64)> {
    vec![(lo, lo), (hi, lo), (hi, hi), (lo, hi)]
}

/// **A fillet whose added material reaches another piece builds, and says so
/// once** (Ev, PR 7068: "new interference finding at the fillet, no
/// refusal"). The L's concave edge rounded at 0.5 fills its corner out to
/// the arc about `(1.5, 1.5)`. A second piece there, at f64 and at Interval:
///
/// - *crossing the arc*, or *buried in the fill*, clear of the L before;
/// - *holding the fill whole*, no wall of it meeting the fill, and
///   overlapping the L before;
/// - *across the corner*, running through both legs and through the fill
///   between them, with no corner of its own there and none of its walls
///   meeting the arc.
///
/// Each says one interference over the fillet's own output, beside what the
/// `⊔` said. A piece *past the arc* says nothing. Red where the clearance of
/// another piece refuses the blend, or where the overlap goes unsaid.
#[test]
fn a_fillet_reaching_another_piece_builds_with_a_finding_of_its_own() {
    let through = (0.0, 1.0);
    let across = vec![(1.4, 0.7), (1.5, 0.7), (0.7, 1.5), (0.7, 1.4)];
    for (what, ring, z, before, new) in [
        ("crossing the arc", square(1.05, 1.3), through, 0, 1),
        ("buried in the fill", square(1.02, 1.05), (0.4, 0.6), 0, 1),
        (
            "holding the fill whole",
            square(0.5, 2.5),
            (-0.5, 1.5),
            1,
            1,
        ),
        ("across the corner", across, (0.25, 0.75), 2, 1),
        ("past the arc", square(1.6, 1.9), through, 0, 0),
    ] {
        let (doc, _, asm) = ell_and("fillet-reaches", ring, z);
        assert_eq!(interference(&doc, asm, 0), before, "{what}: the ⊔'s own");
        let corner = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        let (doc, f) = fillet(doc, asm, corner, 0.5);
        let built = at_f64(&doc, f, 0).unwrap_or_else(|why| panic!("{what}: refused: {why}"));
        assert_eq!(built.solids, 2, "{what}");
        assert_eq!(at_interval(&doc, f, 0), Ok(2), "{what}, at Interval");
        let said = reported(&doc, f, 0);
        assert_eq!(said.interference, before + new, "{what}: {:?}", said.unread);
        let of_the_fillet = editor_core::FindingSubject::Census {
            read: doc.output(f, 0).expect("the fillet's output"),
        };
        for at_interval in [false, true] {
            let findings = if at_interval {
                at_rest_findings(&doc, &crate::corpus::eval::<Interval>(&doc))
            } else {
                at_rest_findings(&doc, &crate::blocks::run(&doc))
            };
            let own: Vec<_> = findings
                .iter()
                .filter(|(subject, _)| *subject == of_the_fillet)
                .collect();
            assert_eq!(own.len(), new, "{what}, Interval {at_interval}: {own:?}");
            for (_, finding) in own {
                assert!(finding.is_loud(), "{what}");
                let editor_core::Overlap::Added { added, reached } = &finding.overlap else {
                    panic!("{what}: {:?}", finding.overlap);
                };
                assert_ne!(added.face, reached.face, "{what}: two faces");
            }
        }
    }
}

/// The names of `node`'s faces on the plane with outward normal `n` through
/// `at`.
fn faces_on(doc: &ProfileDoc, node: RecipeNodeId, n: [f64; 3], at: [f64; 3]) -> Vec<StableName> {
    let ev = crate::blocks::run(doc);
    let body = fixture::in_space(framed(&ev, node, 0));
    let there = |f| {
        topo::face_normal::face_plane(&body, f).is_some_and(|p| {
            let to = Point3::new(at[0], at[1], at[2]) - p.origin;
            (p.normal - geom_core::Vec3::new(n[0], n[1], n[2])).norm() < 1e-9
                && to.dot(p.normal).abs() < 1e-9
        })
    };
    fixture::table(&ev, node)
        .iter()
        .filter_map(|(name, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Face(f) => there(f).then(|| name.clone()),
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .collect()
}

/// `walls` of `of` drafted by `slope` along +z from the level at `z0`: a wall
/// is `slope·(z − z0)` further into its material at height `z`.
fn drafted(
    doc: ProfileDoc,
    of: RecipeNodeId,
    walls: Vec<StableName>,
    z0: f64,
    slope: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let read = Operand::output(of, 0);
    let level = |z| plane_on(&doc, read.clone(), [0.0, 0.0, z], [0.0, 0.0, 1.0]);
    let node = Node::draft(
        read.clone(),
        walls,
        level(z0),
        editor_core::pose::RoleRead::through(level(0.0).read, editor_core::pose::PoseRole::Normal),
        fixture::ang(slope.atan()),
    );
    insert(doc, node)
}

/// **A draft that leans a wall into another piece builds, and says so once**,
/// as a fillet does. The L's wall at `x = 2`, 1 wide and 1 high, leans out by
/// `z/2`, at f64 and at Interval, over a second piece that it runs into, that
/// lies whole in what it adds, that holds that whole, and that it stops short
/// of. A piece seated on the wall drafts too: leaning in leaves it, and
/// leaning out runs into it. Red where the draft refuses for another piece,
/// or an overlap goes unsaid.
#[test]
fn a_draft_leaning_into_another_piece_builds_with_a_finding_of_its_own() {
    let across =
        |x: (f64, f64), y: (f64, f64)| vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let (within, tall) = ((0.25, 0.75), (0.0, 1.0));
    for (what, ring, z, slope, before, new) in [
        ("into it", across((2.2, 3.0), within), tall, -0.5, 0, 1),
        (
            "round it",
            across((2.1, 2.2), within),
            (0.6, 0.8),
            -0.5,
            0,
            1,
        ),
        (
            "within it",
            across((1.5, 3.0), (-0.5, 1.5)),
            (-0.5, 1.5),
            -0.5,
            1,
            1,
        ),
        ("short of it", across((2.6, 3.0), within), tall, -0.5, 0, 0),
        (
            "into its seat",
            across((2.0, 3.0), within),
            tall,
            -0.5,
            0,
            1,
        ),
        ("off its seat", across((2.0, 3.0), within), tall, 0.5, 0, 0),
    ] {
        let (doc, _, asm) = ell_and("draft-reaches", ring, z);
        assert_eq!(interference(&doc, asm, 0), before, "{what}: the ⊔'s own");
        let mut wall = faces_on(&doc, asm, [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
        assert_eq!(wall.len(), 1, "{what}: the L's wall");
        let (doc, d) = drafted(doc, asm, vec![wall.remove(0)], 0.0, slope);
        assert_eq!(at_interval(&doc, d, 0), Ok(2), "{what}, at Interval");
        assert_eq!(told_at_both(&doc, d), [(new, 0); 2], "{what}");
        assert_eq!(interference(&doc, d, 0), before + new, "{what}");
    }
}

/// **Each drafted piece says its own overlaps**: the L and a third piece lean
/// one wall each into the piece between them, in one request.
#[test]
fn two_drafted_pieces_each_say_their_overlap_with_a_third() {
    let block = |x: (f64, f64)| vec![(x.0, 0.0), (x.1, 0.0), (x.1, 1.0), (x.0, 1.0)];
    let (doc, asm) = ell_and_two("two-drafts-into-one", block((3.0, 4.0)), {
        vec![(2.3, 0.25), (2.7, 0.25), (2.7, 0.75), (2.3, 0.75)]
    });
    let walls = [([1.0, 0.0, 0.0], 2.0), ([-1.0, 0.0, 0.0], 3.0)]
        .map(|(n, x)| faces_on(&doc, asm, n, [x, 0.0, 0.0]).remove(0));
    for wall in &walls {
        let (doc, d) = drafted(doc.clone(), asm, vec![wall.clone()], 0.0, -0.45);
        assert_eq!(told_at_both(&doc, d), [(1, 0); 2], "one wall");
    }
    let (doc, d) = drafted(doc, asm, walls.to_vec(), 0.0, -0.45);
    assert_eq!(told_at_both(&doc, d), [(2, 0); 2], "both walls");
}

/// **Two pieces that one draft leans into each other are one finding**: at the
/// top each wall is 0.45 out of the 0.6 between them, so they share only what
/// the draft added to both, and neither wall alone reaches the other. Drafted
/// one after the other, the second says it.
#[test]
fn two_pieces_drafted_into_each_other_are_one_finding() {
    let ring = vec![(2.6, 0.25), (4.0, 0.25), (4.0, 0.75), (2.6, 0.75)];
    let (doc, _, asm) = ell_and("leaning-into-each-other", ring, (0.0, 1.0));
    let (to_it, back) = ([1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
    let mine = faces_on(&doc, asm, to_it, [2.0, 0.0, 0.0]).remove(0);
    let theirs = faces_on(&doc, asm, back, [2.6, 0.0, 0.0]).remove(0);
    let walls = vec![mine.clone(), theirs];
    let (both, d) = drafted(doc.clone(), asm, walls, 0.0, -0.45);
    assert_eq!(told_at_both(&both, d), [(1, 0); 2], "in one request");
    assert_eq!(interference(&both, d, 0), 1);
    let (doc, first) = drafted(doc, asm, vec![mine], 0.0, -0.45);
    assert_eq!(told_at_both(&doc, first), [(0, 0); 2], "one wall");
    let theirs = faces_on(&doc, first, back, [2.6, 0.0, 0.0]).remove(0);
    let (doc, second) = drafted(doc, first, vec![theirs], 0.0, -0.45);
    assert_eq!(told_at_both(&doc, second), [(1, 0); 2], "then the other");
}

/// The L with its concave edge at `(1, 1)`, a second piece on `ring`, and a
/// third on `bar`, assembled.
fn ell_and_two(
    name: &str,
    ring: Vec<(f64, f64)>,
    bar: Vec<(f64, f64)>,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, ell) = ell(ProfileDoc::empty_derived(name, Tol::witness()));
    let (doc, second) = piece_on(doc, ell, vec![ring], (0.0, 1.0));
    let (doc, third) = piece_on(doc, ell, vec![bar], (0.25, 0.75));
    let members = Bodies::spelled(vec![ell.into(), second.into(), third.into()]);
    insert(doc, Node::Assemble { members })
}

/// A prism over `rings`, the first the outer one, in `on`'s space.
pub(crate) fn piece_on(
    doc: ProfileDoc,
    on: RecipeNodeId,
    rings: Vec<Vec<(f64, f64)>>,
    z: (f64, f64),
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(fixture::desc(rings)));
    let (doc, prism) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(z.1 - z.0),
            slide: editor_core::straight(),
        },
    );
    fixture::slid(doc, on, prism, [0.0, 0.0, z.0])
}

/// The fillet of `edges` of `asm` at `r`, or its chamfer.
pub(crate) fn blended(
    doc: ProfileDoc,
    asm: RecipeNodeId,
    edges: Vec<StableName>,
    r: f64,
    round: bool,
) -> (ProfileDoc, RecipeNodeId) {
    let selection = Operand::select(asm, edges);
    let node = if round {
        Node::Fillet {
            radius: len(r),
            selection,
        }
    } else {
        Node::Chamfer {
            distance: len(r),
            selection,
        }
    };
    insert(doc, node)
}

/// How many overlaps the blend `f` says it added, at f64 and at Interval.
fn added_at_both(doc: &ProfileDoc, f: RecipeNodeId) -> [usize; 2] {
    let of = editor_core::FindingSubject::Census {
        read: doc.output(f, 0).expect("the blend's output"),
    };
    let ev = crate::blocks::run(doc);
    if let Some(why) = refusal(&ev, f) {
        panic!("refused: {why}");
    }
    let interval = crate::corpus::eval::<Interval>(doc);
    let count = |found: Vec<(editor_core::FindingSubject, _)>| {
        found.iter().filter(|(subject, _)| *subject == of).count()
    };
    [
        count(at_rest_findings(doc, &ev)),
        count(at_rest_findings(doc, &interval)),
    ]
}

/// **Each pair of pieces a request makes overlap is said**: two Ls facing
/// each other, their concave edges filled by one request, and a bar that
/// runs from the one fill into the other. `fillet(p1 ⊔ p2 ⊔ q)` overlaps
/// `q` twice. Red where what one band reaches in a piece stands for what
/// another piece's band does.
#[test]
fn two_filled_pieces_each_say_their_overlap_with_a_third() {
    let facing = vec![
        (4.0, 4.0),
        (2.0, 4.0),
        (2.0, 3.0),
        (3.0, 3.0),
        (3.0, 2.0),
        (4.0, 2.0),
    ];
    let bar = vec![(1.05, 1.1), (1.1, 1.05), (2.95, 2.9), (2.9, 2.95)];
    let (doc, asm) = ell_and_two("two-into-one", facing, bar);
    let edges = [1.0, 3.0].map(|c| edge_named(&doc, asm, [c, c, 0.0], [c, c, 1.0]));
    for round in [true, false] {
        for edge in &edges {
            let (doc, f) = blended(doc.clone(), asm, vec![edge.clone()], 0.5, round);
            assert_eq!(added_at_both(&doc, f), [1, 1], "one, round {round}");
        }
        let (doc, f) = blended(doc.clone(), asm, edges.to_vec(), 0.5, round);
        assert_eq!(added_at_both(&doc, f), [2, 2], "both, round {round}");
    }
}

/// **The other piece is read as the request leaves it.** A block's corner
/// stands in the fill of the L's edge, and the request rounds that corner
/// too, clear of the fill; then the corner has a slot along it that its own
/// band takes off whole. Neither overlaps the fill, and neither refuses. Red
/// where a face of the block is read as it was, its end faces among them, and
/// where another piece's band refuses the block's own.
#[test]
fn a_corner_that_the_request_takes_out_of_the_fill_overlaps_nothing() {
    for round in [true, false] {
        for z in [(0.25, 0.75), (-0.5, 1.5)] {
            for (corner, r, slot) in [
                (1.2, if round { 0.7 } else { 0.5 }, None),
                (1.15, 0.6, Some(square(1.155, 1.17))),
            ] {
                let what = format!("round {round}, z {z:?}, slot {}", slot.is_some());
                let (doc, ell) = ell(ProfileDoc::empty_derived("corner-taken", Tol::witness()));
                let rings = core::iter::once(square(corner, 2.5)).chain(slot).collect();
                let (doc, q) = piece_on(doc, ell, rings, z);
                let members = Bodies::spelled(vec![ell.into(), q.into()]);
                let (doc, asm) = insert(doc, Node::Assemble { members });
                let edges = vec![
                    edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]),
                    edge_named(&doc, asm, [corner, corner, z.0], [corner, corner, z.1]),
                ];
                let (doc, f) = blended(doc, asm, edges, r, round);
                assert_eq!(added_at_both(&doc, f), [0, 0], "{what}");
            }
        }
    }
}

/// A rod about the vertical through `at`, of radius `r` between the heights
/// `z`, in `on`'s space.
pub(crate) fn rod_on(
    doc: ProfileDoc,
    on: RecipeNodeId,
    at: (f64, f64),
    r: f64,
    z: (f64, f64),
) -> (ProfileDoc, RecipeNodeId) {
    let circle = editor_core::LoopProgram::circle_split(at.0, at.1, r, 2, 0.0);
    let (doc, circle) = insert(
        doc,
        Node::Profile(editor_core::ProfileProgram {
            loops: vec![circle.expect("a circle").into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, rod) = insert(
        doc,
        Node::Extrude {
            profile: circle.into(),
            distance: len(z.1 - z.0),
            slide: editor_core::straight(),
        },
    );
    fixture::slid(doc, on, rod, [0.0, 0.0, z.0])
}

/// **A block whose corner is past both walls of an outside corner is in the
/// fill there**: a square boss on a plate, its foot's two edges from the corner
/// at the origin filled at 0.1, and a block over the plate whose near corner
/// stands 0.007 out from the corner along each axis, no wall of it beside a wall
/// of the boss. One overlap, at f64 and at Interval. Red where what the two
/// fills add between them is in no reach, by silence.
#[test]
fn a_block_past_both_walls_of_a_filled_corner_overlaps_the_fill() {
    let doc = ProfileDoc::empty_derived("past-both-walls", Tol::witness());
    let (doc, plate) = block(doc, (-1.0, 1.0), (-1.0, 1.0), 1.0);
    let (doc, plate) = stand(doc, plate);
    let (doc, boss) = block_on(doc, plate, (-1.0, 0.0), (-1.0, 0.0), 0.5, 1.5);
    let members = Bodies::spelled(vec![BodyRead::plain(plate), boss.into()]);
    let (doc, boss) = insert(doc, Node::Union { members });
    let (doc, beside) = block_on(doc, plate, (0.007, 0.7), (0.007, 0.7), 1.005, 0.7);
    let members = Bodies::spelled(vec![boss.into(), beside.into()]);
    let (doc, asm) = insert(doc, Node::Assemble { members });
    let edges = [[-1.0, 0.0, 1.0], [0.0, -1.0, 1.0]];
    let mut edges = edges.map(|end| edge_named(&doc, asm, [0.0, 0.0, 1.0], end));
    edges.sort();
    for round in [true, false] {
        let (doc, f) = blended(doc.clone(), asm, edges.to_vec(), 0.1, round);
        assert_eq!(added_at_both(&doc, f), [1, 1], "round {round}");
    }
}

/// **A fillet round a curved foot says what it reaches, or that it did not
/// read**: a post of radius 0.5 on a plate, its foot rounded at 0.3 and so
/// filled out to 0.8 from the axis. A block beside it with a corner in the
/// fill overlaps it, with the round fillet's pairs with its walls undecided
/// beside that; one well clear says nothing; and one whose wall runs
/// into the fill between its corners and the middles of its edges is said not
/// decided, over the fillet, naming the two faces and what to do.
/// Red where any of the three refuses, or an unread one is silent.
#[test]
fn a_fillet_round_a_curved_foot_says_what_it_reaches() {
    for (what, (x, y), overlaps, unread) in [
        ("a corner in the fill", ((0.52, 1.5), (-0.03, 1.0)), 1, true),
        ("a wall in the fill", ((0.55, 1.5), (-0.7, 1.95)), 0, true),
        ("clear", ((1.2, 1.5), (-1.0, 1.0)), 0, false),
    ] {
        let doc = ProfileDoc::empty_derived("fillet-round-a-foot", Tol::witness());
        let (doc, plate) = block(doc, (-2.0, 2.0), (-2.0, 2.0), 1.0);
        let (doc, plate) = stand(doc, plate);
        let (doc, post) = rod_on(doc, plate, (0.0, 0.0), 0.5, (0.5, 2.5));
        let members = Bodies::spelled(vec![BodyRead::plain(plate), post.into()]);
        let (doc, post) = insert(doc, Node::Union { members });
        // Beside the foot, standing off the plate by 0.02.
        let (doc, beside) = block_on(doc, plate, x, y, 1.02, 0.5);
        let members = Bodies::spelled(vec![post.into(), beside.into()]);
        let (doc, asm) = insert(doc, Node::Assemble { members });
        let foot = rim_at(&doc, asm, 1.0, 0.5);
        assert!(!foot.is_empty(), "the post's foot is a rim of the plate");
        let (doc, f) = insert(
            doc,
            Node::Fillet {
                radius: len(0.3),
                selection: Operand::select(asm, foot),
            },
        );
        let ev = crate::blocks::run(&doc);
        if let Some(why) = refusal(&ev, f) {
            panic!("{what}: refused: {why}");
        }
        assert_eq!(framed(&ev, f, 0).body().solids().count(), 2, "{what}");
        let own = editor_core::FindingSubject::Census {
            read: doc.output(f, 0).expect("the fillet's output"),
        };
        let checks = fixture::at_rest(&doc, &ev).unwrap_or_else(|e| panic!("{what}: {e}"));
        let of_the_fillet = checks.iter().filter(|c| c.subject == own);
        let (mut added, mut undecided, mut reach_undecided) = (0, 0, 0);
        for check in of_the_fillet {
            match &check.evidence {
                editor_core::CheckEvidence::Interference { .. } => added += 1,
                editor_core::CheckEvidence::AtRest { evidence } => {
                    undecided += 1;
                    if let editor_core::AtRestEvidence::AddedUndecided { added, reached } = evidence
                    {
                        reach_undecided += 1;
                        assert_ne!(added.face, reached.face, "{what}: two faces");
                        let told = check.to_string();
                        assert!(
                            told.contains("reaches another piece, at ")
                                && told.contains("a fillet's radius"),
                            "{what}: both faces and what to do: {told}"
                        );
                    }
                }
                other => panic!("{what}: {other:?}"),
            }
        }
        assert_eq!(added, overlaps, "{what}: {checks:?}");
        assert_eq!(undecided > 0, unread, "{what}: {checks:?}");
        let between = usize::from(what == "a wall in the fill");
        assert_eq!(reach_undecided, between, "{what}: {checks:?}");
    }
}

/// How many overlaps the blend `f` says its material makes, and how many
/// pieces it says it could not read that material against, at `T`.
fn told_of<T>(doc: &ProfileDoc, ev: &editor_core::Evaluation<T>, f: RecipeNodeId) -> (usize, usize)
where
    T: topo::CertifiedPolicy
        + editor_core::checks::at_rest::LocalizeLane
        + geom_core::CertifiedBounds,
{
    if let Some(why) = refusal(ev, f) {
        panic!("refused: {why}");
    }
    let own = editor_core::FindingSubject::Census {
        read: doc.output(f, 0).expect("the blend's output"),
    };
    let checks = fixture::at_rest(doc, ev).unwrap_or_else(|e| panic!("the checks run: {e}"));
    let (mut overlaps, mut undecided) = (0, 0);
    for check in checks.iter().filter(|c| c.subject == own) {
        match &check.evidence {
            editor_core::CheckEvidence::Interference { .. } => overlaps += 1,
            editor_core::CheckEvidence::AtRest {
                evidence: editor_core::AtRestEvidence::AddedUndecided { .. },
            } => undecided += 1,
            _ => {}
        }
    }
    (overlaps, undecided)
}

/// [`told_of`], at f64 and at Interval.
fn told_at_both(doc: &ProfileDoc, f: RecipeNodeId) -> [(usize, usize); 2] {
    [
        told_of(doc, &crate::blocks::run(doc), f),
        told_of(doc, &crate::corpus::eval::<Interval>(doc), f),
    ]
}

/// **A flat piece beside a flat crease's fill is clear of it or overlaps
/// it**, never undecided. The L's edge at `(1, 1)` filled at 0.5, by a round
/// and by a chamfer:
///
/// - *a thin plate* across the fill, running on into both legs: no corner of
///   it is in the fill, nor the middle of the fill in it;
/// - *a frame*, that plate with a window the fill reaches past;
/// - *a frame round the fill*, whose window holds the fill whole;
/// - *flush on the chamfer's strip*, a block whose wall lies in the strip's
///   plane, `1e-3` into it and as far off it: flush, the touch answers for it
///   (`x + y = 2.5` is past the round, which is clear of all three);
/// - *a leaning slab* across the fill, far past the L at one end and below it,
///   its outline from one corner and from the next.
///
/// Red where the first two are undecided, where a touch is an overlap or
/// undecided, and where the slab's faces are read by fewer than their corners
/// and it goes unsaid.
#[test]
fn a_flat_piece_beside_a_flat_fill_is_read_exactly() {
    let plate = || square(0.5, 2.5);
    let on_the_strip = |off: f64| {
        let d = off * core::f64::consts::FRAC_1_SQRT_2;
        [(1.1, 1.4), (1.4, 1.1), (1.6, 1.3), (1.3, 1.6)]
            .map(|(x, y)| (x + d, y + d))
            .to_vec()
    };
    let slab = |first: usize| {
        let mut ring = [(-0.6, 0.1), (-0.6, 0.15), (3.0, 0.15), (3.0, 0.1)].map(|(u, n)| {
            let s = core::f64::consts::FRAC_1_SQRT_2;
            (1.0 + (n - u) * s, 1.0 + (n + u) * s)
        });
        ring.rotate_left(first);
        ring.to_vec()
    };
    let (thin, block) = ((0.4, 0.45), (0.25, 0.75));
    for (what, rings, z, by_round, by_chamfer) in [
        ("a thin plate", vec![plate()], thin, 1, 1),
        ("a frame", vec![plate(), square(0.8, 1.1)], thin, 1, 1),
        (
            "a frame round the fill",
            vec![plate(), square(0.8, 1.6)],
            thin,
            0,
            0,
        ),
        ("into the strip", vec![on_the_strip(-1e-3)], block, 0, 1),
        ("flush on the strip", vec![on_the_strip(0.0)], block, 0, 0),
        ("off the strip", vec![on_the_strip(1e-3)], block, 0, 0),
        ("a slab", vec![slab(0)], (-3.0, 1.2), 1, 1),
        (
            "a slab from its next corner",
            vec![slab(1)],
            (-3.0, 1.2),
            1,
            1,
        ),
    ] {
        let (doc, l) = ell(ProfileDoc::empty_derived(
            "flat-beside-flat",
            Tol::witness(),
        ));
        let (doc, q) = piece_on(doc, l, rings, z);
        let members = Bodies::spelled(vec![l.into(), q.into()]);
        let (doc, asm) = insert(doc, Node::Assemble { members });
        let corner = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        for (round, want) in [(true, by_round), (false, by_chamfer)] {
            let (doc, f) = blended(doc.clone(), asm, vec![corner.clone()], 0.5, round);
            let told = told_at_both(&doc, f);
            assert_eq!(told, [(want, 0); 2], "{what}, round {round}");
        }
    }
}

/// **Two pieces' fills that meet are said once.** Two Ls facing each other
/// across their inner corners at `(1, 1)` and `(1.3, 1.3)`, both corners filled
/// at 0.5 by one request. Each fill runs into the other piece only where the
/// other's own fill replaces its wall, so no wall of either meets a fill, and
/// only one band read against the other tells of it. Red where that reading is
/// dropped, and where each fill says it for itself.
#[test]
fn two_pieces_whose_fills_meet_are_told() {
    let facing = vec![
        (2.3, 2.3),
        (0.6, 2.3),
        (0.6, 1.3),
        (1.3, 1.3),
        (1.3, 0.6),
        (2.3, 0.6),
    ];
    let (doc, _, asm) = ell_and("fills-that-meet", facing, (0.0, 1.0));
    let edges = [1.0, 1.3].map(|c| edge_named(&doc, asm, [c, c, 0.0], [c, c, 1.0]));
    for round in [true, false] {
        let (doc, f) = blended(doc.clone(), asm, edges.to_vec(), 0.5, round);
        for (overlaps, undecided) in told_at_both(&doc, f) {
            assert_eq!(overlaps + undecided, 1, "one for the two, round {round}");
        }
    }
}

/// **Each member of a family of fillets says its own overlap, as that
/// member's**: the L's edge filled at `0.2 + 0.3·k`, `k = index(3)`, beside a
/// block whose corner stands at `(1.1, 1.1)`. The first member's fill ends
/// short of it and the other two reach it. Red where a family's overlaps are
/// dropped, or are all the first member's.
#[test]
fn each_member_of_a_family_says_its_own_overlap() {
    let (doc, _, asm) = ell_and("a-family-of-fills", square(1.1, 1.3), (0.0, 1.0));
    let corner = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
    let doc = fixture::index(doc, "k", 3).0;
    let k = doc.var_named("k").expect("the index is declared");
    let k = editor_core::Formula::count_to_scalar(editor_core::Formula::var(
        k,
        editor_core::Dimension::Count,
    ))
    .expect("a count");
    let step = editor_core::Formula::mul(len(0.3), k).expect("a length");
    let radius = editor_core::Formula::add(len(0.2), step).expect("a length");
    let selection = Operand::select(asm, vec![corner]);
    let (doc, f) = insert(doc, Node::Fillet { radius, selection });
    let doc = fixture::yielded(doc, f);
    let ev = crate::blocks::run(&doc);
    if let Some(why) = refusal(&ev, f) {
        panic!("refused: {why}");
    }
    let own = doc.output(f, 0).expect("the fillets' output");
    let mut members = Vec::new();
    for (_, finding) in at_rest_findings(&doc, &ev) {
        assert_eq!((finding.a.var, finding.b.var), (own, own));
        let editor_core::Overlap::Added { added, reached } = &finding.overlap else {
            panic!("an overlap of added material: {:?}", finding.overlap);
        };
        let copies = [finding.a, finding.b, added.copy, reached.copy];
        assert!(copies.iter().all(|c| c.member == finding.a.member));
        members.push(finding.a.member);
    }
    members.sort_unstable();
    assert_eq!(members, [1, 2]);
}

/// The names of `node`'s edges on the circle of radius `r` about the z axis
/// at height `z`: those whose two ends are both on it.
fn rim_at(doc: &ProfileDoc, node: RecipeNodeId, z: f64, r: f64) -> Vec<StableName> {
    let ev = crate::blocks::run(doc);
    let body = fixture::in_space(framed(&ev, node, 0));
    let on = |v| {
        let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        (p.z - z).abs() < 1e-12 && (p.x.hypot(p.y) - r).abs() < 1e-12
    };
    fixture::table(&ev, node)
        .iter()
        .filter_map(|(n, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Edge(e) => {
                    let (v0, v1) = body.edge_vertices(e).unwrap();
                    (on(v0) && on(v1)).then(|| n.clone())
                }
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .collect()
}

/// Each overlap the checks report over `ev`, with what it is reported over.
fn at_rest_findings<T>(
    doc: &ProfileDoc,
    ev: &Evaluation<T>,
) -> Vec<(
    editor_core::FindingSubject,
    editor_core::InterferenceFinding,
)>
where
    T: topo::CertifiedPolicy
        + editor_core::checks::at_rest::LocalizeLane
        + geom_core::CertifiedBounds,
{
    let findings = fixture::at_rest(doc, ev).unwrap_or_else(|e| panic!("the check runs: {e}"));
    findings
        .into_iter()
        .filter_map(|f| match f.evidence {
            editor_core::CheckEvidence::Interference { finding } => Some((f.subject, *finding)),
            _ => None,
        })
        .collect()
}

/// **A blend that takes material off says nothing new of an overlap it runs
/// through**: the crossed bars, `x`'s long top edge at y 0.5 rounded and
/// chamfered at 0.2, through the middle of `y`. Both build, and the one
/// overlap is the `⊔`'s. The chamfer's flat strip reads against every wall of
/// `y`. Red where a convex band's clearance reads another piece.
#[test]
fn a_blend_taking_material_through_an_overlap_builds_with_the_one_finding() {
    let (doc, _, _, asm) = crossed("convex-through-the-overlap");
    let edge = edge_named(&doc, asm, [-2.0, 0.5, 1.0], [2.0, 0.5, 1.0]);
    let (rounded, f) = fillet(doc.clone(), asm, edge.clone(), 0.2);
    let taken = (1.0 - core::f64::consts::FRAC_PI_4) * 0.2 * 0.2 * BAR;
    assert_built("rounded", &rounded, f, 0, 2, 2.0 * BAR - taken);
    let said = reported(&rounded, f, 0);
    assert_eq!(said.interference, 1);
    let (cut, c) = insert(
        doc,
        Node::Chamfer {
            distance: len(0.2),
            selection: Operand::select(asm, vec![edge]),
        },
    );
    assert_built("chamfered", &cut, c, 0, 2, 2.0 * BAR - 0.02 * BAR);
    assert_only_the_old_overlap("chamfered", &cut, c, 0);
}

/// **A whole-body Boolean of a split side holding both crossed bars
/// refuses where the tool reaches both**: the side below x = 0.25 holds
/// one piece of each bar, an ordinary two-solid body with no `⊔` to
/// distribute over, so the kernel's Boolean takes it whole. `t` reaches the
/// two where they overlap, so its cut and its meet refuse naming them, and
/// its union refuses `JoinDesync`; a cut by a tool through one piece alone
/// builds piece by piece, as it does against a split side of `x` alone, or
/// of a `⊔` whose bars are apart. Red where a section of `x`'s face is
/// placed by a point asked of both pieces at once (`SectionLoopMixed`). The
/// rule builds the cut and the meet piece by piece, and so does the kernel's
/// `boolean_by_solid`, which no document takes yet:
/// `work/bypiece/a-split-sides-cut-takes-one-run-over-pieces-that-overlap.md`.
#[test]
fn a_whole_body_boolean_of_a_side_holding_both_crossed_bars_refuses() {
    let below = |doc, of| {
        let (doc, cut) = split(doc, of, [0.25, 0.0, 0.5], [1.0, 0.0, 0.0]);
        (doc, Operand::Output { node: cut, port: 1 })
    };
    let side = |name: &str, y_span| {
        let (doc, x, _, asm) = bars(name, y_span);
        let (doc, side) = below(doc, asm);
        (doc, x, side)
    };
    for (op, why) in [
        ('−', "SolidsOverlap"),
        ('∪', "JoinDesync"),
        ('∩', "SolidsOverlap"),
    ] {
        let (doc, x, a) = side("crossed-side", (-2.0, 2.0));
        let (doc, t) = block_in(doc, x, T);
        let (doc, b) = boolean(doc, op, a, t);
        assert_refused(&format!("side {op} t"), &doc, b, why);
    }
    let through_x = ((-1.8, -1.2), (-1.0, 1.0), -1.0, 3.0);
    let (doc, x, a) = side("crossed-side", (-2.0, 2.0));
    let (doc, t) = block_in(doc, x, through_x);
    let (doc, b) = boolean(doc, '−', a, t);
    // x's 2.25 less 0.6, in two, and y's 0.75 × 4 whole.
    let what = "side − a tool through x";
    let built = assert_built(what, &doc, b, 0, 3, 2.25 - 0.6 + 3.0);
    assert_volumes(what, &built, &[0.2, 1.45, 3.0]);

    let (doc, x, a) = side("crossed-side", (-2.0, 2.0));
    let (doc, t) = block_in(doc, x, ((-1.0, 1.0), (1.2, 1.8), -1.0, 3.0));
    let (doc, b) = boolean(doc, '−', a, t);
    // x's 2.25 whole; y's 0.75 × 4 less 0.75 × 0.6, in two.
    let what = "side − a tool through y";
    assert_built(what, &doc, b, 0, 3, 2.25 + 3.0 - 0.45);

    let (doc, x, a) = side("apart-side", (1.0, 2.0));
    let (doc, t) = block_in(doc, x, through_x);
    let (doc, b) = boolean(doc, '−', a, t);
    let what = "an apart side − a tool through x";
    assert_built(what, &doc, b, 0, 3, 2.25 - 0.6 + 0.75);

    let doc = ProfileDoc::empty_derived("one-bar-side", Tol::witness());
    let (doc, x) = block(doc, (-2.0, 2.0), (-0.5, 0.5), 1.0);
    let (doc, x) = stand(doc, x);
    let (doc, a) = below(doc, x);
    let (doc, t) = block_in(doc, x, through_x);
    let (doc, b) = boolean(doc, '−', a, t);
    assert_built(
        "one bar's side − a tool through it",
        &doc,
        b,
        0,
        2,
        2.25 - 0.6,
    );
}

/// **A split of a tube and a rod filling its bore and reaching into its
/// wall keeps each section its own**: the tube 4 × 4 × 4 with a 2 × 2
/// bore, the rod 3 × 3 × 2 from z 1, split across z at 2. On the plane
/// the rod's section outline lies inside the tube's and around the
/// tube's bore, so a section nesting read across pieces would hand the
/// bore to the rod's section. Each side holds the tube's half and the
/// rod's at their volumes, with the `⊔`'s one finding.
#[test]
fn a_split_of_a_rod_filling_a_tubes_bore_keeps_each_section_its_own() {
    let doc = ProfileDoc::empty_derived("tube-rod-split", Tol::witness());
    let (doc, a) = block(doc, (-2.0, 2.0), (-2.0, 2.0), 4.0);
    let (doc, a) = stand(doc, a);
    let (doc, bore) = block_on(doc, a, (-1.0, 1.0), (-1.0, 1.0), -1.0, 6.0);
    let (doc, tube) = boolean(doc, '−', a.into(), bore);
    let (doc, rod) = block_on(doc, a, (-1.5, 1.5), (-1.5, 1.5), 1.0, 2.0);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![tube.into(), rod.into()]),
        },
    );
    assert_built("the ⊔", &doc, asm, 0, 2, 48.0 + 18.0);
    let (doc, cut) = split(doc, asm, [0.0, 0.0, 2.0], [0.0, 0.0, 1.0]);
    for port in [0, 1] {
        let what = format!("side {port}");
        let built = assert_built(&what, &doc, cut, port, 2, 24.0 + 9.0);
        assert_volumes(&what, &built, &[9.0, 24.0]);
        assert_eq!(
            interference(&doc, cut, port),
            1,
            "{what}: the ⊔'s one finding"
        );
    }
}

/// **A slit of one piece is never ringed into another piece's
/// section**: the block 4 × 4 × 4 less a blind pocket 1 × 1 from z 2,
/// assembled with a rod 1 × 2 × 2 through the pocket's floor, split by
/// the plane x + z = 3.5. The plane holds the pocket's floor edge at
/// x = 1.5, which the block wraps at both ends: a slit trace of the
/// block's section, lying inside the rod's section outline too. At f64
/// each side holds the block's part and the rod's at their volumes, with
/// the `⊔`'s one finding; the slit nested into the rod's section built
/// one solid of one shell. The same split with the rod clear of the
/// floor edge builds the same way.
///
/// At Interval each side holds its two solids too. Red there if the join
/// orders crossings of different faces: two of them, on the two solids,
/// share a coordinate of the plane, computed apart.
#[test]
fn a_split_through_a_pockets_floor_edge_inside_a_rod_keeps_the_slit_its_own() {
    // The block above x + z = 3.5 is 39.5 less the pocket's 2, below
    // 24.5; the rod is cut in half.
    for (what, rod_y, rod) in [
        ("through the floor edge", (1.0, 3.0), 4.0),
        ("clear of it", (0.0, 1.0), 2.0),
    ] {
        let doc = ProfileDoc::empty_derived("keel-split", Tol::witness());
        let (doc, a) = block(doc, (0.0, 4.0), (0.0, 4.0), 4.0);
        let (doc, a) = stand(doc, a);
        let (doc, pocket) = block_on(doc, a, (1.5, 2.5), (1.5, 2.5), 2.0, 3.0);
        let (doc, holed) = boolean(doc, '−', a.into(), pocket);
        let (doc, r) = block_on(doc, a, (1.0, 2.0), rod_y, 1.0, 2.0);
        let (doc, asm) = insert(
            doc,
            Node::Assemble {
                members: Bodies::spelled(vec![holed.into(), r.into()]),
            },
        );
        assert_built(what, &doc, asm, 0, 2, 62.0 + rod);
        let tool = fixture::plane_on_frame(&doc, asm, [1.5, 2.0, 2.0], [1.0, 0.0, 1.0]);
        let (doc, cut) = insert(
            doc,
            Node::Split {
                target: asm.into(),
                tool,
            },
        );
        for (port, block) in [(0, 37.5), (1, 24.5)] {
            let what = format!("{what}, side {port}");
            let built =
                at_f64(&doc, cut, port).unwrap_or_else(|why| panic!("{what}: refused: {why}"));
            assert_eq!(built.solids, 2, "{what}: the solids");
            assert_volumes(&what, &built, &[rod / 2.0, block]);
            assert_eq!(
                interference(&doc, cut, port),
                1,
                "{what}: the ⊔'s one finding"
            );
        }
        for port in [0, 1] {
            assert_eq!(
                at_interval(&doc, cut, port),
                Ok(2),
                "{what}, side {port}: the solids at Interval"
            );
        }
    }
}

/// **A block cut by a bolt standing on its plate builds, at a box too**,
/// where the block dips into the plate and its wall crosses the bolt's foot:
/// the cut fuses the two pieces of its tool along the foot's outline, and the
/// wall crosses edges of that outline. *Breaks if* a crossing of one has no
/// name.
#[test]
fn a_block_cut_by_a_bolt_on_its_plate_builds() {
    let doc = ProfileDoc::empty_derived("a_bolt_on_its_plate", Tol::witness());
    let (doc, plate) = block(doc, (-1.0, 1.0), (-1.0, 1.0), 0.2);
    let (doc, plate) = stand(doc, plate);
    let (doc, bolt) = block_on(doc, plate, (-0.2, 0.2), (-0.2, 0.2), 0.2, 0.2);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![plate.into(), bolt.into()]),
        },
    );
    let (doc, cut) = block_in(doc, plate, ((-0.07, 0.73), (-0.4, 0.4), 0.1, 0.4));
    let (doc, less) = boolean(doc, '−', cut.into(), asm);
    let built = at_f64(&doc, less, 0).expect("the cut is named");
    assert_eq!(built.solids, 1);
    assert!((built.volume - 0.1704).abs() < 1e-9, "{}", built.volume);
    assert_eq!(at_interval(&doc, less, 0), Ok(1));
}

/// The rectangle over `x` and `y`.
fn over(x: (f64, f64), y: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// **A piece inside the filled one is in no fill**, though it touches the wall
/// that the fill covers, from behind: a block with a wall in it, and one with
/// an edge on it. The two overlapped before, and the fill adds nothing to
/// that. Red where a touch on the wall says an overlap whichever side of the
/// wall the piece is on.
#[test]
fn a_piece_touching_the_filled_wall_from_behind_is_in_no_fill() {
    for (what, ring) in [
        ("a wall", over((0.7, 1.0), (1.1, 1.3))),
        (
            "an edge",
            vec![(1.0, 1.2), (0.9, 1.3), (0.8, 1.2), (0.9, 1.1)],
        ),
    ] {
        let doc = ProfileDoc::empty_derived("behind-the-wall", Tol::witness());
        let (doc, l) = ell(doc);
        let (doc, q) = piece_on(doc, l, vec![ring], (0.25, 0.75));
        let members = Bodies::spelled(vec![l.into(), q.into()]);
        let (doc, asm) = insert(doc, Node::Assemble { members });
        let filled = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        for round in [true, false] {
            let (doc, f) = blended(doc.clone(), asm, vec![filled.clone()], 0.5, round);
            assert_eq!(told_at_both(&doc, f), [(0, 0); 2], "{what}, round {round}");
        }
    }
}
