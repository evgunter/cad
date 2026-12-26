//! **A split and a shell read the cells they made against the other
//! pieces** (`docs/DESIGN.md` `[topology.tiers]`, "An op answers only for
//! what it made"), over assemblies whose answer is read off the shapes
//! themselves. A body whose pieces touch holds a record of the touch, of the
//! touch's own dimension, and the whole census over it finds nothing the
//! records do not say; a body whose pieces overlap says nothing of it past
//! the `⊔`'s own finding.
//!
//! `MADE_CELLS_CASES` and `MADE_CELLS_SEED` size a longer run of the two
//! random rows.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, insert, len};
use editor_core::{
    Bodies, BodyRead, CheckEvidence, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId,
    coincide::NamedCell,
};
use geom_core::{Interval, Tol};
use std::collections::BTreeMap;
use topo::{Backing, Cell};

type P = [f64; 3];
/// A block's low and high corners.
type Box3 = (P, P);

// ---- Building.

fn stand(doc: ProfileDoc, body: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let read = fixture::body_read(&doc, body.into());
    insert(doc, fixture::stood(BodyRead::plain(read)))
}

fn assemble(doc: ProfileDoc, of: Vec<Operand>) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(of.into_iter().map(BodyRead::plain).collect());
    insert(doc, Node::Assemble { members })
}

fn port(node: RecipeNodeId, port: u8) -> Operand {
    Operand::Output { node, port }
}

/// `boxes` stood in the world, the first from z 0.
fn stood(name: &str, boxes: &[Box3]) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (a, b) = boxes[0];
    assert_eq!(a[2], 0.0, "the first block stands on z 0");
    let (doc, x) = block(doc, (a[0], b[0]), (a[1], b[1]), b[2]);
    let (mut doc, x) = stand(doc, x);
    let mut ids = vec![x];
    for (a, b) in &boxes[1..] {
        let (d, y) = block_on(doc, x, (a[0], b[0]), (a[1], b[1]), a[2], b[2] - a[2]);
        doc = d;
        ids.push(y);
    }
    (doc, ids)
}

/// [`stood`], and their `⊔`.
fn assembled(name: &str, boxes: &[Box3]) -> (ProfileDoc, Vec<RecipeNodeId>, RecipeNodeId) {
    let (doc, ids) = stood(name, boxes);
    let (doc, asm) = assemble(doc, ids.iter().map(|&i| i.into()).collect());
    (doc, ids, asm)
}

/// `of` split by the plane through `o` along `n`, in `frame`'s space.
fn split(
    doc: ProfileDoc,
    of: Operand,
    frame: RecipeNodeId,
    o: P,
    n: P,
) -> (ProfileDoc, RecipeNodeId) {
    let tool = fixture::plane_on_frame(&doc, frame, o, n);
    let target = BodyRead::plain(of);
    insert(doc, Node::Split { target, tool })
}

/// `of` hollowed to walls `t` thick, sealed.
fn shell(doc: ProfileDoc, of: RecipeNodeId, t: f64) -> (ProfileDoc, RecipeNodeId) {
    let open = Operand::select(of, Vec::new());
    let thickness = len(t);
    insert(doc, Node::Shell { thickness, open })
}

/// A prism over `ring`, 1 tall from z 0 on its own xy.
fn prism(doc: ProfileDoc, ring: Vec<(f64, f64)>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(fixture::desc(vec![ring])));
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    )
}

// ---- Reading.

/// One output: its solids, and its records between two solids by the kinds
/// of their cells.
#[derive(Debug, Default, PartialEq, Clone)]
struct Held {
    solids: usize,
    records: BTreeMap<String, usize>,
}

impl Held {
    fn count(&self) -> usize {
        self.records.values().sum()
    }

    /// Whether the records say a touch of dimension `now`, or nothing
    /// where the pieces are apart (`None`). Two pieces that overlap
    /// (`Some(3)`) may rest on each other elsewhere, which `now` does not
    /// say.
    fn says(&self, now: Option<usize>) -> bool {
        let has = |kinds: &[&str]| kinds.iter().any(|k| self.records.contains_key(*k));
        match now {
            Some(0) => !self.records.is_empty(),
            Some(1) => has(&["ee", "ef"]),
            Some(2) => has(&["ff"]),
            Some(3) => true,
            _ => self.records.is_empty(),
        }
    }
}

fn held<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
    port: u8,
) -> Held {
    if let Some(e) = fixture::own_failure(ev, id) {
        panic!("{id:?} refused: {:?}", e.kind);
    }
    let output = |v: &editor_core::NodeValue<T>| {
        let framed = v.payload.output_body(u32::from(port)).ok()?;
        let mut records = BTreeMap::new();
        for row in framed.holding().records().rows() {
            let mut kinds = row.record.cells().map(|cell| match cell {
                Cell::Vertex(_) => 'v',
                Cell::Edge(_) => 'e',
                Cell::Face(_) => 'f',
            });
            kinds.sort_unstable();
            *records.entry(kinds.iter().collect()).or_default() += 1;
        }
        let solids = framed.body().solids().count();
        Some(Held { solids, records })
    };
    ev.value(id).and_then(output).unwrap_or_default()
}

/// The whole tier-3′ census of `id`'s `port` over the records it holds.
fn unrecorded(ev: &Evaluation<f64>, id: RecipeNodeId, port: u8) -> Vec<String> {
    let value = ev.value(id).unwrap();
    let Ok(framed) = value.payload.output_body(u32::from(port)) else {
        return Vec::new();
    };
    topo::validate_pseudomanifold(framed.body(), framed.holding().records(), Tol::witness())
        .err()
        .unwrap_or_default()
        .iter()
        .map(|e| format!("{e:?}").chars().take(200).collect())
        .collect()
}

/// What the checks say with `id`'s `port` the product: the overlaps, the
/// pairs no check could read, and the touches at rest left unproven.
#[derive(Debug)]
struct Said {
    interference: usize,
    unread: Vec<String>,
    touches: usize,
}

fn said(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Said {
    let product = Some(Operand::Output { node: id, port });
    let edit = editor_core::DocEdit::SetProduct { product };
    let doc = doc.apply(&edit, Tol::witness()).unwrap().doc;
    let report = editor_core::run_checks(
        &doc,
        &crate::blocks::run(&doc),
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the checks run: {e}"));
    let mut out = Said {
        interference: fixture::interference(&report.findings).len(),
        unread: Vec::new(),
        touches: 0,
    };
    for finding in &report.findings {
        match &finding.evidence {
            CheckEvidence::AtRest { evidence } => {
                let evidence = format!("{:?} {evidence:?}", finding.subject);
                out.unread.push(evidence.chars().take(300).collect());
            }
            CheckEvidence::UnprovenCoincidence { row, .. }
                if row.site == topo::DecisionSite::CensusAtRest =>
            {
                out.touches += 1;
            }
            _ => {}
        }
    }
    out
}

/// What is wrong with the outputs of `id`, each `(port, now)` two pieces
/// that meet as `now`: a touch without its record, a meeting the whole
/// census finds unrecorded, a record two passes both minted, a pair said
/// unread between straight-edged pieces, another answer at Interval, or a
/// refusal.
fn faults(doc: &ProfileDoc, id: RecipeNodeId, outputs: &[(u8, Option<usize>)]) -> Vec<String> {
    let ev = crate::blocks::run(doc);
    if let Some(why) = refusal(&ev, id) {
        return vec![format!("refused: {why}")];
    }
    let interval = crate::corpus::eval::<Interval>(doc);
    let mut out = Vec::new();
    for &(port, now) in outputs {
        let here = held(&ev, id, port);
        let mut say = |fault: String| out.push(format!("side {port}, meeting {now:?}: {fault}"));
        if !here.says(now) {
            say(format!("holds {here:?}"));
        }
        if now != Some(3) {
            for missed in unrecorded(&ev, id, port) {
                say(format!("unrecorded {missed}"));
            }
        }
        let value = ev.value(id).unwrap();
        if let Ok(framed) = value.payload.output_body(u32::from(port)) {
            for row in framed.holding().records().rows() {
                let decided = |b: Backing| matches!(b, Backing::Decided(_));
                if row.cites.iter().filter(|&b| decided(b)).count() > 1 {
                    say(format!("recorded twice {:?}", row.cites));
                }
            }
        }
        for unread in said(doc, id, port).unread {
            say(format!("unread {unread}"));
        }
        let certified = held(&interval, id, port);
        if certified != here {
            say(format!("at Interval {certified:?}, at f64 {here:?}"));
        }
    }
    out
}

/// The refusal `id` evaluated to, if it refused.
fn refusal(ev: &Evaluation<f64>, id: RecipeNodeId) -> Option<String> {
    let kind = &fixture::own_failure(ev, id)?.kind;
    Some(format!("{kind:?}").chars().take(300).collect())
}

// ---- The scenes.

/// The crossed bars: they overlap about the z axis, and their walls meet
/// along the line `x = y = 0.5`, z `[0.25, 1]`.
const BARS: [Box3; 2] = [
    ([-2.0, -0.5, 0.0], [2.0, 0.5, 1.0]),
    ([-0.5, -2.0, 0.25], [0.5, 2.0, 1.25]),
];

/// **A touch is recorded on whichever side the cut leaves it**: the crossed
/// bars split along their corner line, the tool facing either way. Red
/// where a side's touches are named, or numbered, as the other side's are.
#[test]
fn a_touch_is_recorded_on_the_side_below_as_on_the_side_above() {
    let mut told = Vec::new();
    for (facing, side) in [(1.0, 0), (-1.0, 1)] {
        let (doc, ids, asm) = assembled("facing", &BARS);
        let normal = [facing, facing, 0.0];
        let (doc, cut) = split(doc, asm.into(), ids[0], [0.5, 0.5, 0.5], normal);
        let sides = [(side, Some(1)), (1 - side, Some(3))];
        assert_eq!(faults(&doc, cut, &sides), Vec::<String>::new());
        let ev = crate::blocks::run(&doc);
        assert_eq!(held(&ev, cut, 1 - side).count(), 0, "the overlap's side");
        let here = held(&ev, cut, side);
        assert_eq!(here.solids, 2);
        told.push(here);
    }
    assert_eq!(told[0], told[1]);
    assert!(told[0].count() > 0);
}

/// **Each record a split mints cites the row that decided it**, on both
/// sides, past the split's own rows and past the other side's: two pairs of
/// crossed bars on one plane, one leaving its touch above and one below, and
/// a block whose notch ends on the plane, which gives the split rows of its
/// own ahead of both. Red where the rows before a side's are not counted.
#[test]
fn a_record_cites_its_own_row_on_either_side() {
    let away = |(a, b): Box3| {
        let at = |p: P| [p[0] + 6.0, p[1] - 4.0, p[2]];
        (at(a), at(b))
    };
    let boxes = [BARS[0], BARS[1], away(BARS[0]), away(BARS[1])];
    let (doc, mut ids) = stood("rows", &boxes);
    // The notch's end is `(-6, 7)`, and it opens along the plane's normal, so
    // the block's two horns touch there above the plane.
    let ring = vec![
        (-8.0, 7.0),
        (-6.0, 5.0),
        (-4.0, 7.0),
        (-6.0, 7.0),
        (-6.0, 9.0),
    ];
    let (doc, notched) = prism(doc, ring);
    let (doc, notched) = fixture::slid(doc, ids[0], notched, [0.0; 3]);
    ids.push(notched);
    let (doc, asm) = assemble(doc, ids.iter().map(|&i| i.into()).collect());
    let (doc, cut) = split(doc, asm.into(), ids[0], [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    let ev = crate::blocks::run(&doc);
    let value = ev.value(cut).unwrap();
    let own = value.coincidences.iter();
    let own = own.filter(|row| row.site != topo::DecisionSite::CensusAtRest);
    assert!(
        own.count() > 0,
        "the premise: the split has rows of its own"
    );
    for side in 0..2 {
        let framed = value.payload.output_body(u32::from(side)).unwrap();
        let output = doc.output(cut, side).expect("a split has two outputs");
        let table = ev.table(output).expect("the side is named");
        let mut read = 0;
        for record in framed.holding().records().rows() {
            for cite in record.cites.iter() {
                let Backing::Decided(k) = cite else { continue };
                let row = &value.coincidences[k as usize];
                if row.site != topo::DecisionSite::CensusAtRest {
                    continue;
                }
                read += 1;
                let mut cells = record.record.cells().map(|cell| {
                    let key = match cell {
                        Cell::Vertex(v) => editor_core::names::EntityKey::Vertex(v),
                        Cell::Edge(e) => editor_core::names::EntityKey::Edge(e),
                        Cell::Face(f) => editor_core::names::EntityKey::Face(f),
                    };
                    let at = editor_core::names::EntityRef { body: 0, key };
                    format!("{:?}", table.name_of(&at).expect("a named cell"))
                });
                cells.sort();
                let mut named: Vec<String> = row
                    .cells
                    .iter()
                    .map(|cell| match cell {
                        NamedCell::Entity { name, .. } => format!("{name:?}"),
                        other => panic!("a touch is between two cells: {other:?}"),
                    })
                    .collect();
                named.sort();
                assert_eq!(named, cells, "side {side}, row {k}");
            }
        }
        assert!(read > 0, "side {side} records a touch");
    }
}

/// Two triangular prisms with one corner line between them, the z axis, one
/// lifted by `lift`: their materials overlap below `y = 0` and above it
/// meet along the axis alone. `swap` lists the other first, and `turn`
/// starts each ring at another corner.
fn wedges(lift: f64, swap: bool, turn: (usize, usize)) -> (ProfileDoc, RecipeNodeId) {
    let mut a = vec![(0.0, 0.0), (-0.4, -2.0), (2.0, 1.0)];
    let mut b = vec![(0.0, 0.0), (-2.0, 1.0), (0.4, -2.0)];
    a.rotate_left(turn.0);
    b.rotate_left(turn.1);
    if swap {
        core::mem::swap(&mut a, &mut b);
    }
    let doc = ProfileDoc::empty_derived("wedges", Tol::witness());
    let (doc, a) = prism(doc, a);
    let (doc, a) = stand(doc, a);
    let (doc, b) = prism(doc, b);
    let (doc, b) = fixture::slid(doc, a, b, [0.0, 0.0, lift]);
    assemble(doc, vec![a.into(), b.into()])
}

/// **A cut along an edge two pieces share reads that edge again**: the
/// operand's edge lies on the plane and keeps its place, and the material
/// round it is parted, so an overlap along it is now a touch. Whichever
/// wedge is listed first, whichever way the tool faces, wherever each ring
/// starts: three records, each said once. Red where a cell of the operand
/// that lies on the cut is taken as carried.
#[test]
fn a_cut_along_a_shared_corner_line_records_the_touch_it_leaves() {
    let mut wrong = Vec::new();
    for lift in [0.25, 0.0] {
        for swap in [false, true] {
            for up in [1.0, -1.0] {
                for turn in [(0, 0), (1, 0), (0, 1), (2, 1)] {
                    let (doc, asm) = wedges(lift, swap, turn);
                    let (doc, cut) = split(doc, asm.into(), asm, [0.0; 3], [0.0, up, 0.0]);
                    let side = u8::from(up < 0.0);
                    let ev = crate::blocks::run(&doc);
                    let (here, said) = (held(&ev, cut, side), said(&doc, cut, side));
                    let missed = unrecorded(&ev, cut, side);
                    if (here.count(), said.touches) != (3, 3)
                        || !said.unread.is_empty()
                        || !missed.is_empty()
                    {
                        wrong.push(format!(
                            "lift {lift} swap {swap} up {up} turn {turn:?}: {here:?} {said:?} {missed:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A side names the bar its records passed.** A block that a second one
/// runs into for x below 0 and meets along one line at x 0, and a third
/// block resting on the first, cut at x 0: the side above holds the third's
/// record and the line's, each confirmed, tier 3′. With a rod and a block
/// beside them that the rod's wall runs into, the cut makes a pair that does
/// not read, and the line recorded beside it leaves the side at tier 3. Red
/// where the bar is not read again.
#[test]
fn a_side_with_a_pair_left_unread_is_not_at_tier_three_prime() {
    let resting: [Box3; 2] = [
        ([-2.0, 6.0, 0.0], [2.0, 7.0, 1.0]),
        ([-2.0, 5.0, 0.0], [2.0, 6.0, 1.0]),
    ];
    for (beside_a_rod, bar) in [(false, topo::Bar::Tier3Prime), (true, topo::Bar::Tier3)] {
        let (doc, mut ids) = stood("bar", &resting);
        let slab = ids[0];
        let (doc, into) = prism(doc, vec![(0.0, 7.0), (2.0, 8.0), (-2.0, 8.0), (-2.0, 6.5)]);
        let (mut doc, into) = fixture::slid(doc, slab, into, [0.0; 3]);
        ids.push(into);
        if beside_a_rod {
            let circle = editor_core::LoopProgram::circle_split(0.0, 0.0, 0.5, 2, 0.0);
            let circle = Node::Profile(editor_core::ProfileProgram {
                loops: vec![circle.expect("a circle")],
                ids: Vec::new(),
                on: None,
            });
            let (d, circle) = insert(doc, circle);
            let rod = Node::Extrude {
                profile: circle.into(),
                distance: len(4.0),
                slide: editor_core::straight(),
            };
            let (d, rod) = insert(d, rod);
            let (d, rod) = fixture::slid(d, slab, rod, [0.0; 3]);
            let (d, block) = block_on(d, slab, (-1.0, 1.0), (0.35, 2.0), 1.0, 1.0);
            ids.extend([rod, block]);
            doc = d;
        }
        let (doc, asm) = assemble(doc, ids.iter().map(|&i| i.into()).collect());
        let (doc, cut) = split(doc, asm.into(), slab, [0.0, 7.0, 0.0], [1.0, 0.0, 0.0]);
        let ev = crate::blocks::run(&doc);
        let value = ev
            .value(cut)
            .unwrap_or_else(|| panic!("{:?}", refusal(&ev, cut)));
        let above = value.payload.output_body(0).unwrap();
        let finished = above.holding().finished(Tol::witness()).unwrap();
        assert!(held(&ev, cut, 0).says(Some(1)), "the line is recorded");
        assert_eq!(said(&doc, cut, 0).unread.is_empty(), !beside_a_rod);
        assert_eq!(finished.bar(), bar);
    }
}

/// A slab, and over it a bridge whose foot at low x runs into the slab and
/// whose other rests on it: the document, the slab and their `⊔`.
fn bridge() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, ids) = stood(
        "bridge",
        &[
            ([0.0; 3], [4.0, 1.0, 1.0]),
            ([0.0, 0.0, 2.0], [4.0, 1.0, 3.0]),
            ([0.0, 0.25, 0.5], [0.5, 0.75, 2.5]),
            ([3.0, 0.25, 1.0], [3.5, 0.75, 2.5]),
        ],
    );
    let members = ids[1..].iter().map(|&i| BodyRead::plain(Operand::from(i)));
    let members = Bodies::spelled(members.collect());
    let (doc, bridge) = insert(doc, Node::Union { members });
    let (doc, asm) = assemble(doc, vec![ids[0].into(), bridge.into()]);
    (doc, ids[0], asm)
}

/// **A touch beside an overlap is still a touch once the overlap is cut
/// away**: the `⊔` recorded the resting foot, and the side holding it
/// carries that record.
#[test]
fn a_rest_beside_an_overlap_is_held_once_the_overlap_is_cut_away() {
    let (doc, slab, asm) = bridge();
    let whole = said(&doc, asm, 0);
    assert_eq!((whole.interference, whole.touches), (1, 1), "{whole:?}");
    let (doc, cut) = split(doc, asm.into(), slab, [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let sides = [(0, Some(2)), (1, Some(3))];
    assert_eq!(faults(&doc, cut, &sides), Vec::<String>::new());
}

/// **What a door decided is not asked again of its copies**: a side holding
/// the crossed bars' overlap, mirrored or stood elsewhere, assembled with a
/// block clear of it. The one finding is the `⊔`'s, and the split's own
/// touch, on its other side, is said once by the split. Red where a mirror or a
/// placement drops which solids the split told apart.
#[test]
fn a_copy_of_a_side_says_nothing_new_of_its_pieces() {
    let (doc, ids, asm) = assembled("copies", &BARS);
    let (doc, cut) = split(doc, asm.into(), ids[0], [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    let plane = fixture::plane_on_frame(&doc, ids[0], [0.0; 3], [0.0, 0.0, 1.0]);
    let body = BodyRead::plain(port(cut, 1));
    let (doc, mirrored) = insert(doc, Node::Mirror { body, plane });
    let (doc, stood) = fixture::slid(doc, ids[0], port(cut, 1), [9.0, 0.0, 0.0]);
    let (doc, far) = block_on(doc, ids[0], (20.0, 21.0), (0.0, 1.0), 0.0, 1.0);
    let bare = said(&doc, cut, 1).touches;
    for (what, of) in [
        ("the side", port(cut, 1)),
        ("its mirror", mirrored.into()),
        ("its copy", stood.into()),
    ] {
        let (doc, more) = assemble(doc.clone(), vec![of, far.into()]);
        let told = said(&doc, more, 0);
        assert_eq!(told.interference, 1, "{what}: {told:?}");
        assert!(told.unread.is_empty(), "{what}: {told:?}");
        assert_eq!(told.touches, bare, "{what}: {told:?}");
    }
}

/// **A second cut across a touch carries it and reads what it made**: the
/// corner line's upper side cut across at z 0.6, dividing the two edges that
/// touch. Each side holds its part of the touch, said once.
#[test]
fn a_second_cut_across_a_touch_leaves_it_recorded_on_both_sides() {
    let (doc, ids, asm) = assembled("twice", &BARS);
    let (doc, cut) = split(doc, asm.into(), ids[0], [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    let (doc, again) = split(doc, port(cut, 0), ids[0], [0.0, 0.0, 0.6], [0.0, 0.0, 1.0]);
    let sides = [(0, Some(1)), (1, Some(1))];
    assert_eq!(faults(&doc, again, &sides), Vec::<String>::new());
}

/// **Two blocks at rest, cut across**: each side holds the rest the `⊔`
/// recorded, over an area.
#[test]
fn a_cut_across_two_blocks_at_rest_keeps_the_rest_on_each_side() {
    let mut wrong = Vec::new();
    for (rest, ys, z0, dz) in [
        ("equal", (0.0, 1.0), 0.0, 1.0),
        ("inside", (0.25, 0.75), 0.25, 0.5),
        ("half off", (0.5, 1.5), 0.25, 1.0),
    ] {
        for (cut_at, o, n) in [
            ("y", [0.5, 0.6, 0.5], [0.0, 1.0, 0.0]),
            ("z", [0.5, 0.5, 0.5], [0.0, 0.0, 1.0]),
            ("slant", [1.0, 0.6, 0.5], [0.0, 1.0, 1.0]),
        ] {
            let q = ([1.0, ys.0, z0], [2.0, ys.1, z0 + dz]);
            let (doc, ids, asm) = assembled("rest", &[([0.0; 3], [1.0; 3]), q]);
            let (doc, cut) = split(doc, asm.into(), ids[0], o, n);
            for fault in faults(&doc, cut, &[(0, Some(2)), (1, Some(2))]) {
                wrong.push(format!("{rest}, cut {cut_at}: {fault}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A shell records what its cavity comes to touch**: a block of side 4
/// hollowed to 0.5, a second block inside its cavity, through its wall or
/// on it.
#[test]
fn a_shell_records_what_its_cavity_comes_to_touch() {
    let mut wrong = Vec::new();
    for (what, b, now) in [
        ("on one wall", ([0.5, 1.0, 1.0], [2.5, 3.0, 3.0]), Some(2)),
        ("in a corner", ([0.5; 3], [2.5; 3]), Some(2)),
        ("clear", ([1.0; 3], [3.0; 3]), None),
        ("filling the cavity", ([0.5; 3], [3.5; 3]), Some(2)),
        ("through a wall", ([1.0; 3], [5.0, 3.0, 3.0]), Some(3)),
        (
            "outside, on it",
            ([4.0, 1.0, 1.0], [6.0, 3.0, 3.0]),
            Some(2),
        ),
    ] {
        let (doc, _, asm) = assembled("cavity", &[([0.0; 3], [4.0; 3]), b]);
        let (doc, hollow) = shell(doc, asm, 0.5);
        // The second block is hollowed too, so what it is solid in is its
        // wall, and the touch is that wall's.
        for fault in faults(&doc, hollow, &[(0, now)]) {
            wrong.push(format!("{what}: {fault}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A piece with a cavity is one piece**: a hollow block and a bar through
/// it, cut and hollowed. The pair the `⊔` decided is said by the `⊔` alone.
#[test]
fn a_hollow_piece_traces_to_its_own_solid() {
    let (doc, ids) = stood(
        "hollow",
        &[
            ([0.0; 3], [4.0; 3]),
            ([1.0; 3], [3.0; 3]),
            ([-1.0, 1.5, 1.5], [5.0, 2.5, 2.5]),
        ],
    );
    let from = BodyRead::plain(Operand::from(ids[0]));
    let tool = Bodies::spelled(vec![ids[1].into()]);
    let (doc, hollow) = insert(doc, Node::Subtract { from, tool });
    let (doc, asm) = assemble(doc, vec![hollow.into(), ids[2].into()]);
    let old = said(&doc, asm, 0).interference;
    assert!(old > 0, "the premise: the bar runs through the walls");
    let cuts: [(P, P); 4] = [
        ([2.0, 2.0, 2.0], [0.0, 0.0, 1.0]),
        ([0.5, 2.0, 2.0], [1.0, 0.0, 0.0]),
        ([2.0, 2.0, 1.0], [0.0, 0.0, 1.0]),
        ([2.0, 1.5, 1.5], [0.0, 1.0, 1.0]),
    ];
    let mut made: Vec<_> = cuts
        .into_iter()
        .map(|(o, n)| split(doc.clone(), asm.into(), ids[0], o, n))
        .flat_map(|(doc, cut)| [(doc.clone(), cut, 0), (doc, cut, 1)])
        .collect();
    let (shelled, id) = shell(doc, asm, 0.25);
    made.push((shelled, id, 0));
    for (doc, id, side) in made {
        let told = said(&doc, id, side);
        assert_eq!(told.interference, old, "{id:?} side {side}: {told:?}");
        assert!(told.unread.is_empty(), "{id:?} side {side}: {told:?}");
    }
}

// ---- Random blocks, against the answer read off them.

/// How the closures of two blocks meet on the side `s·(n·p − n·o) ≥ 0`:
/// `None` apart, `Some(3)` overlapping, else the dimension of the touch.
fn meets(a: Box3, b: Box3, o: P, n: P, s: f64) -> Option<usize> {
    let lo: P = std::array::from_fn(|i| a.0[i].max(b.0[i]));
    let hi: P = std::array::from_fn(|i| a.1[i].min(b.1[i]));
    if (0..3).any(|i| lo[i] > hi[i]) {
        return None;
    }
    let dim = (0..3).filter(|&i| lo[i] < hi[i]).count();
    let at: Vec<(P, f64)> = (0..8)
        .map(|k| {
            let p: P = std::array::from_fn(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] });
            (p, s * (0..3).map(|i| n[i] * (p[i] - o[i])).sum::<f64>())
        })
        .collect();
    let max = at.iter().map(|&(_, d)| d).fold(f64::MIN, f64::max);
    if max > 1e-12 {
        return Some(dim);
    }
    if max < -1e-12 {
        return None;
    }
    // The corners on the plane span what is left of the meeting.
    let on = at.iter().filter(|(_, d)| d.abs() < 1e-12);
    let on: Vec<P> = on.map(|&(p, _)| p).collect();
    let mut span: Vec<P> = Vec::new();
    for p in &on {
        let mut v: P = std::array::from_fn(|i| p[i] - on[0][i]);
        for b in &span {
            let bb: f64 = b.iter().map(|x| x * x).sum();
            let vb: f64 = v.iter().zip(b).map(|(x, y)| x * y).sum();
            v = std::array::from_fn(|i| v[i] - b[i] * vb / bb);
        }
        if v.iter().map(|x| x * x).sum::<f64>() > 1e-12 {
            span.push(v);
        }
    }
    Some(span.len())
}

/// Whether anything of `a` lies strictly on the side.
fn on_side(a: Box3, o: P, n: P, s: f64) -> bool {
    meets(a, a, o, n, s) == Some(3)
}

/// How two bodies, each a union of blocks, meet on a side ([`meets`]);
/// `None` too where the side does not hold both.
fn unions_meet(a: &[Box3], b: &[Box3], o: P, n: P, s: f64) -> Option<usize> {
    let there = |of: &[Box3]| -> Vec<Box3> {
        let of = of.iter().copied();
        of.filter(|&x| on_side(x, o, n, s)).collect()
    };
    let (a, b) = (there(a), there(b));
    a.iter()
        .flat_map(|&x| b.iter().map(move |&y| meets(x, y, o, n, s)))
        .max()
        .flatten()
}

struct Rng(u64);

impl Rng {
    fn seeded(default: u64) -> Self {
        Self(env("MADE_CELLS_SEED", default) | 1)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }

    /// `below(n)` halves.
    #[allow(clippy::cast_precision_loss)]
    fn half(&mut self, n: u64) -> f64 {
        self.below(n) as f64 * 0.5
    }

    fn span(&mut self) -> (f64, f64) {
        let a = self.below(5);
        #[allow(clippy::cast_precision_loss)]
        let low = a as f64 * 0.5;
        (low, low + 0.5 + self.half(5 - a))
    }

    /// A block on the half lattice, standing on z 0 where `first`.
    fn block(&mut self, first: bool) -> Box3 {
        let (x, y, mut z) = (self.span(), self.span(), self.span());
        if first {
            z.0 = 0.0;
        }
        ([x.0, y.0, z.0], [x.1, y.1, z.1])
    }

    /// A plane through a lattice point.
    fn plane(&mut self) -> (P, P) {
        const NORMALS: [P; 9] = [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, -1.0],
            [1.0, 1.0, 0.0],
            [1.0, -1.0, 0.0],
            [-1.0, 0.0, 1.0],
            [0.0, 1.0, -1.0],
            [1.0, 1.0, 1.0],
            [1.0, 2.0, -1.0],
        ];
        let o = std::array::from_fn(|_| self.half(6));
        (o, NORMALS[usize::try_from(self.below(9)).unwrap()])
    }
}

fn env(name: &str, default: u64) -> u64 {
    let set = std::env::var(name).ok();
    set.and_then(|s| s.parse().ok()).unwrap_or(default)
}

/// Every fault of the two sides of `cut`, whose operand's pieces are `a`
/// and `b` and whose plane is `(o, n)`.
fn faults_of_sides(
    doc: &ProfileDoc,
    cut: RecipeNodeId,
    (a, b): (&[Box3], &[Box3]),
    (o, n): (P, P),
) -> Vec<String> {
    let sides = [(0, 1.0), (1, -1.0)].map(|(side, s)| (side, unions_meet(a, b, o, n, s)));
    faults(doc, cut, &sides)
}

/// Whether `fault` is the refusal of a split that
/// `work/heldrecords/a-split-leaving-a-corner-of-an-area-two-pieces-rest-on-refuses-its-record.md`
/// holds.
fn filed(fault: &str) -> bool {
    let carry = fault.contains("ContactCarry") && fault.contains("Unread");
    fault.starts_with("refused: ") && carry
}

/// **Two random blocks, assembled and cut**: a side whose pieces touch says
/// that touch. Two blocks that overlap touch nowhere else, so such a side
/// holds no record.
#[test]
fn a_split_of_two_random_blocks_records_what_their_shapes_say() {
    let mut rng = Rng::seeded(0x9E37_79B9);
    let mut wrong = Vec::new();
    for case in 0..env("MADE_CELLS_CASES", 12) {
        let (a, b) = (rng.block(true), rng.block(false));
        let (o, n) = rng.plane();
        let (doc, ids, asm) = assembled("two blocks", &[a, b]);
        let (doc, cut) = split(doc, asm.into(), ids[0], o, n);
        let mut faults = faults_of_sides(&doc, cut, (&[a], &[b]), (o, n));
        let ev = crate::blocks::run(&doc);
        for (side, s) in [(0, 1.0), (1, -1.0)] {
            let overlap = unions_meet(&[a], &[b], o, n, s) == Some(3);
            if overlap && held(&ev, cut, side).count() > 0 {
                faults.push(format!("side {side} overlaps and holds a record"));
            }
        }
        for fault in faults {
            wrong.push(format!("case {case} {a:?} {b:?} o {o:?} n {n:?} {fault}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Two random unions of two blocks, assembled and cut**, as above: their
/// pieces may overlap in one place and touch in another.
#[test]
fn a_split_of_two_random_unions_records_what_their_shapes_say() {
    let mut rng = Rng::seeded(0x51_7CC1);
    let (mut wrong, mut refused) = (Vec::new(), 0);
    let cases = env("MADE_CELLS_CASES", 8);
    for case in 0..cases {
        let mut of = |first: bool| -> [Box3; 2] {
            let a = rng.block(first);
            loop {
                // A union is one piece where its blocks share an area.
                let b = rng.block(false);
                if meets(a, b, [-9.0; 3], [1.0; 3], 1.0) >= Some(2) {
                    return [a, b];
                }
            }
        };
        let (a, b) = (of(true), of(false));
        let (o, n) = rng.plane();
        let (doc, ids) = stood("two unions", &[a[0], a[1], b[0], b[1]]);
        let union = |doc, ids: &[RecipeNodeId]| {
            let members = ids.iter().map(|&i| BodyRead::plain(Operand::from(i)));
            let members = Bodies::spelled(members.collect());
            insert(doc, Node::Union { members })
        };
        let (doc, x) = union(doc, &ids[..2]);
        let (doc, y) = union(doc, &ids[2..]);
        let (doc, asm) = assemble(doc, vec![x.into(), y.into()]);
        let (doc, cut) = split(doc, asm.into(), ids[0], o, n);
        let faults = faults_of_sides(&doc, cut, (&a, &b), (o, n));
        refused += usize::from(faults.iter().any(|fault| filed(fault)));
        for fault in faults.iter().filter(|fault| !filed(fault)) {
            wrong.push(format!("case {case} {a:?} {b:?} o {o:?} n {n:?} {fault}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    let cases = usize::try_from(cases).unwrap();
    assert!(
        refused * 3 <= cases,
        "{refused} of {cases} cases refused, and say nothing"
    );
}

#[test]
#[ignore = "probe"]
fn chord_probe() {
    let mut rng = Rng::seeded(0x51_7CC1);
    let mut refused = BTreeMap::<String, usize>::new();
    for case in 0..env("MADE_CELLS_CASES", 200) {
        let mut of = |first: bool| -> [Box3; 2] {
            let a = rng.block(first);
            loop {
                let b = rng.block(false);
                if meets(a, b, [-9.0; 3], [1.0; 3], 1.0) >= Some(2) {
                    return [a, b];
                }
            }
        };
        let a = of(true);
        let third = of(false);
        let (o, n) = rng.plane();
        let three = env("PROBE_THREE", 0) == 1;
        let mut boxes = a.to_vec();
        if three { boxes.extend(third); }
        let (doc, ids) = stood("probe", &boxes);
        let members = ids.iter().map(|&i| BodyRead::plain(Operand::from(i)));
        let (doc, x) = insert(doc, Node::Union { members: Bodies::spelled(members.collect()) });
        let before = doc.clone();
        let (doc, cut) = split(doc, x.into(), ids[0], o, n);
        if env("PROBE_ONLY", case) != case { continue; }
        let n = if env("PROBE_FLIP", 0) == 1 { n.map(|x| -x) } else { n };
        let (doc, cut) = if env("PROBE_FLIP", 0) == 1 {
            let _ = cut;
            split(before, x.into(), ids[0], o, n)
        } else { (doc, cut) };
        eprintln!("CASE {case} {boxes:?} o {o:?} n {n:?}");
        let ev = crate::blocks::run(&doc);
        if let Some(why) = refusal(&ev, cut) {
            eprintln!("REFUSED {why}");
            *refused.entry(why.chars().take(120).collect()).or_default() += 1;
            continue;
        }
        if ev.value(cut).is_none() {
            eprintln!("POISONED");
            continue;
        }
        for h in [editor_core::SplitHalf::Above, editor_core::SplitHalf::Below] {
            for (name, e) in fixture::half(&ev, cut, h).iter() {
                eprintln!("NAME {h:?} {name:?} => {e:?}");
            }
        }
    }
    eprintln!("TOTAL {refused:#?}");
}
