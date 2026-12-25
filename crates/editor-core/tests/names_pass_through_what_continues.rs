//! **A cut, a blend and a shell pass on the names of what they keep**
//! (`src/names/README.md`, N1): what a selection made after a run of them
//! denotes once the run is edited, and that no name denotes a thing that
//! another operation made.
//!
//! The plate is 12 × 4 × 0.5, with round through-holes along `y = 2`, each
//! its own cut.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::blocks::block;
use crate::corpus;
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, ang, len, out};
use editor_core::{
    Bodies, BodyRead, DocEdit, EntityKind, EvalOptions, Evaluation, LoopProgram, Node,
    NodeErrorKind, Operand, OperandSlot, ProfileDoc, ProfileProgram, RecipeNodeId, Resolution,
    RoleSeg, RunCtx, SlotId, SlotValue, StableName,
    appearance::{Attr, Rgba8},
    names::{EntityKey, Entry, VerbatimEdge, verbatim_edge},
    pose::{PoseRole, RoleRead},
    resolve::{ResolveError, resolve},
};
use geom_core::{Point3, Tol};

const L: f64 = 12.0;
const W: f64 = 4.0;
const H: f64 = 0.5;
const R: f64 = 0.1;

type P3 = [f64; 3];

#[derive(Clone)]
struct Run {
    doc: ProfileDoc,
    plate: RecipeNodeId,
    /// A body of this document in the plate's space, which a tool is placed
    /// against: the plate, except where the plate is a part's.
    space: RecipeNodeId,
    /// The body the run ends in.
    end: RecipeNodeId,
}

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

impl Run {
    fn plate() -> Self {
        let doc = ProfileDoc::empty_derived("names-pass-through", Tol::witness());
        let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
        Self {
            doc,
            plate,
            space: plate,
            end: plate,
        }
    }

    /// The plate with `n` holes, one cut each, and the cuts.
    fn holes(n: i32) -> (Self, Vec<RecipeNodeId>) {
        let mut run = Self::plate();
        let mut cuts = Vec::new();
        for i in 1..=n {
            let tool = run.tool(f64::from(i), 2.0, 0.2);
            cuts.push(run.cut(&[tool]));
        }
        (run, cuts)
    }

    fn insert(&mut self, node: editor_core::AuthoredNode) -> RecipeNodeId {
        let (doc, id) = fixture::insert(self.doc.clone(), node);
        self.doc = doc;
        id
    }

    fn apply(&mut self, edit: &DocEdit<ProfileProgram>) {
        self.doc = self.doc.apply(edit, Tol::witness()).expect("applies").doc;
    }

    /// A round tool at `(x, y)` through the plate, standing in its space.
    fn tool(&mut self, x: f64, y: f64, r: f64) -> RecipeNodeId {
        let profile = self.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: [len(x), len(y)],
                radius: len(r),
            }],
            ids: Vec::new(),
            on: None,
        }));
        self.swept(profile)
    }

    fn swept(&mut self, profile: RecipeNodeId) -> RecipeNodeId {
        let ext = self.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(3.0),
            slide: editor_core::straight(),
        });
        let (doc, placed) = fixture::slid(self.doc.clone(), self.space, ext, [0.0, 0.0, -1.0]);
        self.doc = doc;
        placed
    }

    /// A box tool through the plate, standing in its space.
    fn bar(&mut self, x: (f64, f64), y: (f64, f64)) -> RecipeNodeId {
        self.bar_from(x, y, -1.0)
    }

    /// A box tool from `z` up, past the plate's top.
    fn bar_from(&mut self, x: (f64, f64), y: (f64, f64), z: f64) -> RecipeNodeId {
        let (doc, bar) = block(self.doc.clone(), x, y, 3.0);
        let (doc, placed) = fixture::slid(doc, self.space, bar, [0.0, 0.0, z]);
        self.doc = doc;
        placed
    }

    /// Cuts the end by `tools`.
    fn cut(&mut self, tools: &[RecipeNodeId]) -> RecipeNodeId {
        self.cut_of(self.end, tools)
    }

    fn cut_of(&mut self, from: RecipeNodeId, tools: &[RecipeNodeId]) -> RecipeNodeId {
        let read = |n: &RecipeNodeId| BodyRead::plain(Operand::Node(*n));
        self.end = self.insert(Node::Subtract {
            from: read(&from),
            tool: Bodies::spelled(tools.iter().map(read).collect()),
        });
        self.end
    }

    fn fillet(&mut self, edge: &StableName) -> RecipeNodeId {
        self.end = self.insert(Node::Fillet {
            radius: len(R),
            selection: Operand::select(self.end, vec![edge.clone()]),
        });
        self.end
    }

    fn repoint(&mut self, cut: RecipeNodeId, from: RecipeNodeId) {
        self.apply(&DocEdit::SetParam {
            node: cut,
            slot: SlotId::Operand(OperandSlot::From),
            value: SlotValue::Read(Operand::Node(from)),
            fresh: Vec::new(),
        });
    }

    /// The one entity of the plate's own table on `on`.
    fn of_plate(&self, kind: EntityKind, on: On) -> StableName {
        one_on(&eval(&self.doc), self.plate, kind, on)
    }
}

/// The points of a face's boundary or the ends of a straight edge, where
/// `node`'s body computed them, in its space.
fn points(ev: &Evaluation<f64>, node: RecipeNodeId, key: EntityKey) -> Option<Vec<P3>> {
    let body = fixture::in_space(ev.value(node)?.payload.one_body()??);
    let at = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z]
    };
    match key {
        EntityKey::Edge(e) => {
            let curve = body.get_curve_geom(body.get_edge(e)?.curve)?;
            if !matches!(curve.certified()?.carrier(), topo::Curve3::Line(..)) {
                return None;
            }
            let (a, b) = body.edge_vertices(e)?;
            Some(vec![at(a), at(b)])
        }
        EntityKey::Face(f) => Some(
            fixture::face_vertices(&body, f)
                .into_iter()
                .map(at)
                .collect(),
        ),
        _ => None,
    }
}

/// Where an entity lies: `Some(c)` fixes a coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
struct On([Option<f64>; 3]);

const TOP_FRONT: On = On([None, Some(0.0), Some(H)]);
const TOP_BACK: On = On([None, Some(W), Some(H)]);
const TOP_LEFT: On = On([Some(0.0), None, Some(H)]);
const FRONT_LEFT: On = On([Some(0.0), Some(0.0), None]);
const LEFT: On = On([Some(0.0), None, None]);
const BOTTOM: On = On([None, None, Some(0.0)]);

impl On {
    fn holds(self, pts: &[P3]) -> bool {
        !pts.is_empty()
            && pts.iter().all(|p| {
                p.iter()
                    .zip(self.0)
                    .all(|(x, c)| c.is_none_or(|c| (x - c).abs() < 1e-9))
            })
    }
}

/// The names in `node`'s table on `on`, by the least x that each reaches.
fn named_on(ev: &Evaluation<f64>, node: RecipeNodeId, kind: EntityKind, on: On) -> Vec<StableName> {
    let table = ev.table_at(node).expect("a table");
    let mut found: Vec<(f64, StableName)> = table
        .iter()
        .filter(|(n, _)| n.kind == kind)
        .filter_map(|(n, entry)| match entry {
            Entry::Unique(r) => {
                let pts = points(ev, node, r.key).filter(|pts| on.holds(pts))?;
                let x = pts.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
                Some((x, n.clone()))
            }
            Entry::Tied(_) => None,
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, n)| n).collect()
}

fn one_on(ev: &Evaluation<f64>, node: RecipeNodeId, kind: EntityKind, on: On) -> StableName {
    let found = named_on(ev, node, kind, on);
    let [one] = found.as_slice() else {
        panic!("one {kind:?} on {on:?}, got {found:?}")
    };
    one.clone()
}

/// What a selection of `name` in `node`'s body denotes: its points, or
/// `None` where it refuses.
fn denotes(
    run: &Run,
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    name: &StableName,
) -> Option<Vec<P3>> {
    let ctx = RunCtx {
        doc: &run.doc,
        eval: ev,
    };
    match resolve(ctx, out(&run.doc, node), name).expect("a body's read") {
        Resolution::Resolved(at) => points(ev, node, at.entity.key),
        Resolution::Failed(_) => None,
        Resolution::Indeterminate(i) => panic!("{i:?}"),
    }
}

/// Points in no particular order.
fn sorted(pts: &[P3]) -> Vec<[i64; 3]> {
    #[allow(clippy::cast_possible_truncation)]
    let mut pts: Vec<_> = pts
        .iter()
        .map(|p| p.map(|c| (c * 1e7).round() as i64))
        .collect();
    pts.sort_unstable();
    pts
}

/// The x range of an edge on the plate's long side.
fn span(pts: &[P3]) -> (f64, f64) {
    let xs = || pts.iter().map(|p| p[0]);
    let round = |x: f64| (x * 1e6).round() / 1e6;
    (
        round(xs().fold(f64::INFINITY, f64::min)),
        round(xs().fold(f64::NEG_INFINITY, f64::max)),
    )
}

// ---- The check that rests on no emitter ----

/// **Every name denotes what its minter made**: for each unique face,
/// edge and vertex of `node`'s table, the entity that the minting node's
/// own table gives the name lies on the same carrier, in the same sense.
///
/// It is asked where the names came up through operations that keep a
/// body in place, so that the two stand in one space, and reads the names
/// and the two bodies alone. A placed part's name is asked of the copy it
/// is marked with, under the name inside the mark. `None` for a name that a
/// gather, a copy or a split stands between.
fn wrong_maker(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    name: &StableName,
) -> Option<Result<(), String>> {
    // Down from the node through what each operation continues.
    let mut at = node;
    while at != name.node {
        let edge = verbatim_edge(doc, doc.node(at)?)?;
        let VerbatimEdge::Continued { body: Some(body) } = edge else {
            return None;
        };
        at = doc.operation_of(body)?;
    }
    if at == node {
        return None;
    }
    let unmarked = matches!(doc.node(at), Some(Node::InstantiatePart { .. }))
        .then(|| in_the_part(at, name))
        .flatten();
    let (whole, name) = (name, unmarked.as_ref().unwrap_or(name));
    let head = name
        .path
        .iter()
        .position(|s| matches!(s, RoleSeg::Fragment(_)))
        .unwrap_or(name.path.len());
    let table = ev.table_at(at)?;
    // The minter holds the name itself, or the whole or other pieces of
    // what this one is a piece of.
    let of_one = |n: &StableName| {
        n.kind == name.kind
            && n.path.len() >= head
            && n.path[..head] == name.path[..head]
            && n.path[head..]
                .iter()
                .all(|s| matches!(s, RoleSeg::Fragment(_)))
    };
    let mut made: Vec<(&StableName, &Entry)> = table.iter().filter(|(n, _)| of_one(n)).collect();
    if made.iter().any(|(n, _)| *n == name) {
        made.retain(|(n, _)| *n == name);
    }
    if made.is_empty() {
        return Some(Err(format!("{at:?} minted no such name")));
    }
    // A tie at the minter says no one entity.
    made.retain(|(_, entry)| matches!(entry, Entry::Unique(_)));
    let answers = made
        .iter()
        .map(|(n, _)| same_carrier(ev, (at, n), (node, whole)));
    answers.reduce(|a, b| a.or(b))
}

/// The name in the part of what `name` marks as `copy`'s.
fn in_the_part(copy: RecipeNodeId, name: &StableName) -> Option<StableName> {
    match name.path.split_first() {
        Some((RoleSeg::Copy(of), tail)) if name.node == copy => {
            let mut bare = StableName::clone(of);
            bare.path.extend(tail.iter().cloned());
            Some(bare)
        }
        _ => None,
    }
}

fn same_carrier(
    ev: &Evaluation<f64>,
    (at, made): (RecipeNodeId, &StableName),
    (node, name): (RecipeNodeId, &StableName),
) -> Result<(), String> {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-7;
    match name.kind {
        EntityKind::Vertex => {
            let p = editor_core::vertex_position(ev, at, made).map_err(|e| format!("{e:?}"))?;
            let q = editor_core::vertex_position(ev, node, name).map_err(|e| format!("{e:?}"))?;
            let d = q - p;
            near(d.dot(d), 0.0)
                .then_some(())
                .ok_or(format!("a vertex moved from {p:?} to {q:?}"))
        }
        EntityKind::Face | EntityKind::Edge => {
            let face = name.kind == EntityKind::Face;
            let (kinds, poses) = if face {
                let kind = |n, x| format!("{:?}", editor_core::face_carrier_kind(ev, n, x));
                (
                    (kind(at, made), kind(node, name)),
                    (
                        editor_core::face_frame(ev, at, made),
                        editor_core::face_frame(ev, node, name),
                    ),
                )
            } else {
                let kind = |n, x| format!("{:?}", editor_core::edge_carrier_kind(ev, n, x));
                (
                    (kind(at, made), kind(node, name)),
                    (
                        editor_core::edge_frame(ev, at, made),
                        editor_core::edge_frame(ev, node, name),
                    ),
                )
            };
            if kinds.0 != kinds.1 {
                return Err(format!("a {} became a {}", kinds.0, kinds.1));
            }
            // A carrier with no frame says its kind alone.
            let (Ok(p), Ok(q)) = poses else {
                return Ok(());
            };
            let d = q.origin - p.origin;
            let cross = p.axis.cross(q.axis);
            let turned = !near(cross.dot(cross), 0.0);
            let along = d.dot(p.axis);
            let off = d - p.axis * along;
            let apart = if kinds.0.contains("Plane") {
                !near(along, 0.0)
            } else if kinds.0.contains("Line") || kinds.0.contains("Cylinder") {
                !near(off.dot(off), 0.0)
            } else {
                !near(d.dot(d), 0.0)
            };
            let flipped = face && (p.axis.dot(q.axis) > 0.0) != (p.sense == q.sense);
            if turned || apart || flipped {
                return Err(format!("{p:?} became {q:?}"));
            }
            Ok(())
        }
        EntityKind::Body => Ok(()),
    }
}

/// [`wrong_maker`] over every operation of `doc` that continues a body.
/// The names asked.
fn every_name_is_its_makers(what: &str, doc: &ProfileDoc, ev: &Evaluation<f64>) -> usize {
    let mut asked = 0;
    let mut wrong = Vec::new();
    for (node, _) in ev.stands() {
        let Some(table) = ev.table_at(node) else {
            continue;
        };
        for (name, entry) in table.iter() {
            if name.kind == EntityKind::Body || !matches!(entry, Entry::Unique(_)) {
                continue;
            }
            if let Some(answer) = wrong_maker(doc, ev, node, name) {
                asked += 1;
                if let Err(why) = answer {
                    wrong.push(format!("{what}, at {node:?}: {name}: {why}"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {asked}:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(5)].join("\n")
    );
    asked
}

/// **No name in the corpus denotes a thing that another operation
/// made.** Red where a cut names what a tool left as its body's, or
/// passes on a name to the wrong cell.
#[test]
fn every_name_passed_on_in_the_corpus_is_its_makers() {
    let mut asked = 0;
    let mut shortened = Compared::default();
    for d in corpus::documents() {
        let ev = eval(&d.doc);
        asked += every_name_is_its_makers(d.name, &d.doc, &ev);
        left_by_both(d.name, &ev, &mut shortened);
    }
    assert!(asked > 500, "the corpus passes names on: {asked}");
    assert!(shortened.both + shortened.renamed > 0, "{shortened:?}");
    println!("{asked} names asked, {shortened:?}");
}

/// How [`left_by_both`] found the edges it read.
#[derive(Default, Debug)]
struct Compared {
    /// The record and the line answer, alike.
    both: usize,
    /// The record alone: a blend named what is left anew.
    renamed: usize,
    /// The line alone, wrongly: it does not show a stretch that a longer
    /// edge holds, or one that a blend named anew.
    hidden: usize,
}

/// **What is left of a shortened edge, by the operations' records and by
/// its line**, over every table of `ev`: one answer wherever both have
/// one, and an edge that the table still holds.
fn left_by_both(what: &str, ev: &Evaluation<f64>, seen: &mut Compared) {
    for (node, _) in ev.stands() {
        let Some(table) = ev.table_at(node) else {
            continue;
        };
        for edge in table.shortened() {
            assert!(
                edge.by_record.is_none() || !edge.in_a_longer,
                "{what}, {node:?}: {edge:?} is part of a longer one"
            );
            assert!(
                edge.stretches.iter().all(|e| table.name_of(e).is_some()),
                "{what}, {node:?}: {edge:?} is of an edge that is gone"
            );
            match (edge.by_record, edge.by_line) {
                (Some(record), Some(line)) => {
                    assert_eq!(record, line, "{what}, {node:?}: {}", edge.name);
                    seen.both += 1;
                }
                (Some(_), None) => {
                    assert_eq!(edge.on_line, 0, "{what}, {node:?}: {edge:?}");
                    seen.renamed += 1;
                }
                (None, Some(_)) => {
                    let unseen = edge.in_a_longer || edge.stretches.len() > edge.on_line;
                    assert!(unseen, "{what}, {node:?}: {edge:?}");
                    seen.hidden += 1;
                }
                (None, None) => {}
            }
        }
    }
}

/// **The record of a shortened edge and its line agree wherever both
/// answer, and neither can stand for the other**: the line holds no row of
/// an edge that a blend named anew, and shows one stretch of an edge in
/// two where the other has another name. Red where a record points at an
/// edge that a later operation removed, or at a longer edge that holds the
/// one named.
#[test]
fn the_records_and_the_lines_agree_on_a_shortened_edge() {
    let mut seen = Compared::default();
    for blend_first in [true, false] {
        let mut run = Run::plate();
        let edge = run.of_plate(EntityKind::Edge, FRONT_LEFT);
        if blend_first {
            run.fillet(&edge);
        }
        let corner = run.tool(L, 0.0, 0.3);
        run.cut(&[corner]);
        let across = run.tool(6.0, 0.0, 0.3);
        run.cut(&[across]);
        if !blend_first {
            run.fillet(&edge);
        }
        let far = run.tool(9.0, 0.0, 0.3);
        let near = run.tool(3.0, 0.0, 0.3);
        run.cut(&[far, near]);
        // The front, and every stretch of its edges, comes off.
        let front = run.bar((-1.0, L + 1.0), (-1.0, 1.0));
        run.cut(&[front]);
        left_by_both("shortened", &eval(&run.doc), &mut seen);
    }
    // A slot, and then the top planed down to its floor: the floor's front
    // edge runs on past the slot at both ends.
    let mut run = Run::plate();
    let slot = run.bar_from((5.0, 7.0), (-1.0, 1.0), 0.25);
    let slotted = run.cut(&[slot]);
    let floor = On([None, Some(0.0), Some(0.25)]);
    let edge = one_on(&eval(&run.doc), slotted, EntityKind::Edge, floor);
    let plane = run.bar_from((-1.0, L + 1.0), (-1.0, W + 1.0), 0.25);
    let planed = run.cut(&[plane]);
    let ev = eval(&run.doc);
    assert_eq!(
        denotes(&run, &ev, planed, &edge),
        None,
        "a longer edge holds it"
    );
    left_by_both("planed", &ev, &mut seen);
    assert!(
        seen.both > 0 && seen.renamed > 0 && seen.hidden > 0,
        "{seen:?}"
    );
}

// ---- Edits below a selection ----

/// The names of a chain of ten cuts at its end, an edit in its middle,
/// and what each denotes after it.
fn after(edit: impl FnOnce(&mut Run, &[RecipeNodeId])) -> (Run, RecipeNodeId) {
    let (mut run, cuts) = Run::holes(6);
    let last = *cuts.last().unwrap();
    let before = eval(&run.doc);
    let edge = one_on(&before, last, EntityKind::Edge, TOP_FRONT);
    let left = one_on(&before, last, EntityKind::Face, LEFT);
    let kept: Vec<(StableName, Vec<P3>)> = before
        .table_at(last)
        .unwrap()
        .iter()
        .filter(|(n, _)| n.node == run.plate)
        .filter_map(|(n, e)| match e {
            Entry::Unique(r) => Some((n.clone(), points(&before, last, r.key)?)),
            Entry::Tied(_) => None,
        })
        .collect();
    assert_eq!(
        kept.len(),
        18,
        "the plate's faces and edges, all under its own names"
    );
    let fillet = run.fillet(&edge);
    let body = out(&run.doc, last);
    run.apply(&DocEdit::SetAppearance {
        body,
        name: left,
        attr: Attr::Color(Rgba8::opaque(200, 30, 30)),
    });
    edit(&mut run, &cuts);
    let ev = eval(&run.doc);
    for (name, pts) in &kept {
        let now = denotes(&run, &ev, last, name);
        // The two large faces gain or lose a hole, and stay their planes.
        let same = now.as_ref().is_some_and(|now| {
            sorted(now) == sorted(pts)
                || (name.kind == EntityKind::Face
                    && [BOTTOM, On([None, None, Some(H)])]
                        .iter()
                        .any(|on| on.holds(pts) && on.holds(now)))
        });
        assert!(
            same || name == &edge && now.is_some(),
            "{name}: {pts:?} became {now:?}"
        );
    }
    assert!(
        ev.stand(fillet).is_ok(),
        "the fillet builds: {:?}",
        ev.node_error(fillet)
    );
    assert!(
        ev.appearance.is_lossless(),
        "the paint holds: {:?}",
        ev.appearance.losses
    );
    every_name_is_its_makers("the edited chain", &run.doc, &ev);
    (run, last)
}

#[test]
fn a_selection_at_a_chains_end_holds_over_an_edit_in_its_middle() {
    // A cut put in before the fourth.
    after(|run, cuts| {
        let tool = run.tool(10.5, 1.0, 0.2);
        let new = run.cut_of(cuts[2], &[tool]);
        run.repoint(cuts[3], new);
    });
    // The third and fourth in the other order.
    after(|run, cuts| {
        run.repoint(cuts[3], cuts[1]);
        run.repoint(cuts[2], cuts[3]);
        run.repoint(cuts[4], cuts[2]);
    });
    // The fourth deleted, by hand.
    after(|run, cuts| {
        run.repoint(cuts[4], cuts[2]);
        run.apply(&DocEdit::DeleteNode { id: cuts[3] });
    });
}

/// A fillet of another edge, put in early: every name but those of the
/// edge it took and what it trimmed.
#[test]
fn an_early_fillet_of_another_edge_keeps_the_selection_at_the_end() {
    let (mut run, cuts) = Run::holes(4);
    let last = cuts[3];
    let edge = one_on(&eval(&run.doc), last, EntityKind::Edge, TOP_FRONT);
    let fillet = run.fillet(&edge);
    let back = run.of_plate(EntityKind::Edge, TOP_BACK);
    run.end = cuts[0];
    let early = run.fillet(&back);
    run.repoint(cuts[1], early);
    let ev = eval(&run.doc);
    assert_eq!(
        denotes(&run, &ev, last, &edge).map(|p| span(&p)),
        Some((0.0, L))
    );
    assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
    assert_eq!(
        denotes(&run, &ev, last, &back),
        None,
        "the filleted edge is gone"
    );
    every_name_is_its_makers("an early fillet", &run.doc, &ev);
}

// ---- A placed part ----

/// A part that is the plate, and a host whose first edits are the part's:
/// the host with a copy of the part, which the run works on, the host's own
/// plate, and what finds the part.
fn placed() -> (Run, RecipeNodeId, EvalOptions, PartStore) {
    let drawn = |id: &str| {
        let doc = ProfileDoc::empty_derived(id, Tol::witness());
        let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
        let (doc, stood) = fixture::insert(doc, fixture::stood(plate));
        let product = Some(Operand::Node(stood));
        let set = DocEdit::SetProduct { product };
        (
            doc.apply(&set, Tol::witness()).expect("applies").doc,
            plate,
            stood,
        )
    };
    let mut store = PartStore::new();
    let (part, theirs, _) = drawn("placed-plate");
    let part = store.insert(part, Tol::witness());
    let (host, own, space) = drawn("placed-host");
    assert_eq!(own, theirs, "the premise: one id in both");
    let (doc, copy) = fixture::insert(host, fixture::mated_instance(part));
    let run = Run {
        doc,
        plate: copy,
        space,
        end: copy,
    };
    (run, own, with_resolver(store.clone()), store)
}

fn names_at(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeSet<StableName> {
    let table = ev
        .table_at(node)
        .unwrap_or_else(|| panic!("{:?}", ev.node_error(node)));
    table.iter().map(|(n, _)| n.clone()).collect()
}

/// **A placed part's names are told from the document's own**, though one
/// id mints both: the copy is cut by a copy of the document's own plate.
/// Every name that the cut keeps is the part's under the copy's mark. Red
/// where the cut passes on the part's name bare, or marks it with itself.
#[test]
fn a_placed_parts_names_are_the_copys() {
    let (mut run, own, opts, _) = placed();
    let (doc, tool) = fixture::slid(run.doc.clone(), run.space, own, [3.0, 1.0, 0.25]);
    run.doc = doc;
    let cut = run.cut(&[tool]);
    let far = run.tool(1.0, 2.0, 0.2);
    let more = run.tool(2.0, 2.0, 0.2);
    let again = run.cut(&[far, more]);
    let ev = fixture::run(&run.doc, &opts);
    let theirs = names_at(&ev, run.plate);
    for node in [cut, again] {
        let mut marked = 0;
        for (name, entry) in ev.table_at(node).expect("it builds").iter() {
            assert!(matches!(entry, Entry::Unique(_)), "{name} is tied");
            assert_ne!(
                name.node, own,
                "{name} is neither the part's nor the plate's"
            );
            if let Some(bare) = in_the_part(run.plate, name) {
                let whole = |n: &StableName| {
                    let head = |n: &StableName| {
                        let is_piece = |s: &RoleSeg| matches!(s, RoleSeg::Fragment(_));
                        n.path.iter().position(is_piece).unwrap_or(n.path.len())
                    };
                    n.path[..head(n)].to_vec()
                };
                assert!(theirs.iter().any(|n| whole(n) == whole(&bare)), "{bare}");
                marked += 1;
            }
        }
        assert!(marked >= 10, "{marked} names of the part");
    }
    assert!(every_name_is_its_makers("a placed part", &run.doc, &ev) > 20);
}

/// **An operation put in just after a placed part, and taken out again,
/// renames nothing above it**: the fillet's edge is read past a cut of the
/// copy, and another cut comes between the copy and that one. Red where
/// the mark names the operation that wrote it.
#[test]
fn an_operation_put_in_after_a_placed_part_renames_nothing() {
    let (mut run, _, opts, _) = placed();
    let tool = run.tool(3.0, 2.0, 0.2);
    let first = run.cut(&[tool]);
    let before = fixture::run(&run.doc, &opts);
    let edge = one_on(&before, first, EntityKind::Edge, TOP_FRONT);
    let fillet = run.fillet(&edge);
    let before = fixture::run(&run.doc, &opts);
    let other = run.tool(6.0, 2.0, 0.2);
    let new = run.cut_of(run.plate, &[other]);
    run.repoint(first, new);
    let after = fixture::run(&run.doc, &opts);
    for node in [first, fillet] {
        let (was, now) = (names_at(&before, node), names_at(&after, node));
        assert!(
            was.is_subset(&now),
            "{:?}",
            was.difference(&now).collect::<Vec<_>>()
        );
        assert!(now.len() > was.len(), "the new cut's walls");
    }
    run.repoint(first, run.plate);
    run.apply(&DocEdit::DeleteNode { id: new });
    let back = fixture::run(&run.doc, &opts);
    for node in [first, fillet] {
        assert_eq!(names_at(&before, node), names_at(&back, node));
    }
}

/// **The last operation on a placed part, taken out, hands its reader the
/// part's own names**: read at the operation, and at a copy of its body.
/// Red where a selection keeps a mark that the body it now reads has none
/// of.
#[test]
fn a_placed_parts_names_come_back_bare() {
    for through_a_copy in [false, true] {
        let (mut run, _, opts, _) = placed();
        let tool = run.tool(3.0, 2.0, 0.2);
        let cut = run.cut(&[tool]);
        if through_a_copy {
            run.end = run.insert(fixture::stood(cut));
        }
        let ev = fixture::run(&run.doc, &opts);
        let edge = one_on(&ev, run.end, EntityKind::Edge, TOP_FRONT);
        assert_eq!(edge.node, run.plate, "the premise: it is marked");
        let fillet = run.fillet(&edge);
        let plan = editor_core::continuation::splice(&run.doc, tool)
            .unwrap()
            .unwrap();
        let mut done = editor_core::Recording::start(&run.doc, Tol::witness());
        plan.apply(&mut done).unwrap();
        let doc = done.finish().unwrap().doc;
        let ev = fixture::run(&doc, &opts);
        assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
    }
}

/// **A part taken out below a cut, and put back**: the fillet that reads
/// the plate's edge past the cut builds in the document, over the part and
/// after the inline. Red where the split leaves the plate's name bare
/// above the cut, or the inline leaves the mark of a copy that is gone.
#[test]
fn a_split_and_an_inline_below_a_cut_keep_the_selection_above_it() {
    let doc = ProfileDoc::empty_derived("cut-from-under", Tol::witness());
    let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
    let (doc, stood) = fixture::insert(doc, fixture::stood(plate));
    let mut run = Run {
        doc,
        plate: stood,
        space: stood,
        end: stood,
    };
    let tool = run.tool(3.0, 2.0, 0.2);
    let cut = run.cut(&[tool]);
    let edge = one_on(&eval(&run.doc), cut, EntityKind::Edge, TOP_FRONT);
    let fillet = run.fillet(&edge);
    assert!(eval(&run.doc).stand(fillet).is_ok(), "the premise");
    let mut went = BTreeSet::from([stood, plate]);
    let mut above = run.doc.upstream(plate);
    while let Some(id) = above.pop() {
        if went.insert(id) {
            above.extend(run.doc.upstream(id));
        }
    }
    let out = editor_core::split(
        &run.doc,
        &went,
        editor_core::DocumentId::derive("cut-from-under-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .unwrap_or_else(|refused| panic!("{refused}"));
    let mut store = PartStore::new();
    store.insert(out.part.clone(), Tol::witness());
    let opts = with_resolver(store.clone());
    let ev = fixture::run(&out.remainder, &opts);
    assert!(
        ev.stand(fillet).is_ok(),
        "split: {:?}",
        ev.node_error(fillet)
    );
    let resolver = std::sync::Arc::new(store) as std::sync::Arc<dyn editor_core::PartResolver>;
    let back = editor_core::inline(&out.remainder, out.instance, &resolver, Tol::witness())
        .unwrap()
        .doc;
    let ev = fixture::run(&back, &opts);
    assert!(
        ev.stand(fillet).is_ok(),
        "inlined: {:?}",
        ev.node_error(fillet)
    );
}

/// **A half of a split placed part, cut**: the part's names take the mark,
/// and what the split named at itself does not. Red where the split's cap
/// is marked as the part's.
#[test]
fn a_split_of_a_placed_part_keeps_its_own_names() {
    let (mut run, _, opts, _) = placed();
    let tool = fixture::plane_on(&run.doc, run.space, [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let split = run.insert(Node::Split {
        target: Operand::Node(run.plate).into(),
        tool,
    });
    let hole = run.tool(3.0, 2.0, 0.2);
    let half = run
        .doc
        .output(split, editor_core::SplitHalf::Below.port())
        .unwrap();
    let cut = run.insert(Node::Subtract {
        from: BodyRead::plain(Operand::Var(half)),
        tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(hole))]),
    });
    let ev = fixture::run(&run.doc, &opts);
    let names = names_at(&ev, cut);
    assert!(
        names
            .iter()
            .any(|n| n.node == split && n.kind == EntityKind::Face),
        "the section face"
    );
    assert!(names.iter().any(|n| n.node == run.plate), "the part's");
    for name in names.iter().filter_map(|n| in_the_part(run.plate, n)) {
        assert_ne!(name.node, split, "{name} is the split's");
    }
}

/// What is wrong with a name or a segment as `copy`'s mark goes, at every
/// depth: a name of the part, which `own` minted, stands under one mark of
/// the copy, and no other mark is anywhere. `within` is whether what is
/// read stands under the copy's mark already. What `split` named is its
/// own, whatever it cites.
fn mismarked(
    read: &serde_json::Value,
    [copy, own, split]: [&serde_json::Value; 3],
    within: bool,
) -> Option<&'static str> {
    use serde_json::Value;
    let below = |v: &Value, within| mismarked(v, [copy, own, split], within);
    match read {
        Value::Object(name) if name.contains_key("path") => {
            let path = name["path"].as_array().unwrap();
            let marked = path.first().and_then(|s| s.get("Copy"));
            match marked {
                None if name["node"] == *split => None,
                Some(_) if within => Some("is marked twice"),
                Some(_) if name["node"] != *copy => Some("is marked as another node's"),
                Some(of) => {
                    below(of, true).or_else(|| path[1..].iter().find_map(|s| below(s, false)))
                }
                None if name["node"] == *own && !within => Some("is bare"),
                None => path.iter().find_map(|s| below(s, within)),
            }
        }
        Value::Object(fields) => fields.values().find_map(|v| below(v, within)),
        Value::Array(all) => all.iter().find_map(|v| below(v, within)),
        _ => None,
    }
}

/// **A name of a placed part has the instance's mark once**, from the first
/// operation that continues the copy on: with nothing between the instance
/// and that operation, or a placement, a mirror, a draft or a split. No
/// name of the part is left bare, and none is marked by what came between
/// or marked again by the next cut. Red where the mark is left off, put on
/// twice, or names another node.
#[test]
fn a_name_of_a_placed_part_has_one_mark() {
    fn json(v: &impl serde::Serialize) -> serde_json::Value {
        serde_json::to_value(v).unwrap()
    }
    for between in ["nothing", "a placement", "a mirror", "a draft", "a split"] {
        let (mut run, own, opts, _) = placed();
        let copy = run.plate;
        let mut split = None;
        let from = match between {
            "nothing" => Operand::Node(copy),
            "a placement" => Operand::Node(run.insert(fixture::stood(copy))),
            "a mirror" => {
                let plane =
                    fixture::plane_on(&run.doc, run.space, [5.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                Operand::Node(run.insert(Node::Mirror {
                    body: Operand::Node(copy).into(),
                    plane,
                }))
            }
            "a draft" => {
                let ev = fixture::run(&run.doc, &opts);
                let end = On([Some(L), None, None]);
                let wall = one_on(&ev, copy, EntityKind::Face, end);
                let read = Operand::output(copy, 0);
                let level = fixture::plane_on(&run.doc, run.space, [0.0; 3], [0.0, 0.0, 1.0]);
                let pull = RoleRead::through(level.read.clone(), PoseRole::Normal);
                let angle = ang(2f64.to_radians());
                Operand::Node(run.insert(Node::draft(read, vec![wall], level, pull, angle)))
            }
            _ => {
                let tool = fixture::plane_on(&run.doc, run.space, [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                let made = run.insert(Node::Split {
                    target: Operand::Node(copy).into(),
                    tool,
                });
                split = Some(made);
                let port = editor_core::SplitHalf::Below.port();
                Operand::Var(run.doc.output(made, port).unwrap())
            }
        };
        let mut at = Vec::new();
        let mut body = from;
        for x in [3.0, 1.5] {
            let hole = run.tool(x, 2.0, 0.2);
            let cut = run.insert(Node::Subtract {
                from: BodyRead::plain(body),
                tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(hole))]),
            });
            body = Operand::Node(cut);
            at.push(cut);
        }
        let ev = fixture::run(&run.doc, &opts);
        for node in at {
            let names = names_at(&ev, node);
            let mut of_the_part = 0;
            for name in &names {
                let wrong = mismarked(
                    &json(name),
                    [&json(&copy), &json(&own), &json(&split)],
                    false,
                );
                assert_eq!(wrong, None, "after {between}: {name}");
                of_the_part += usize::from(in_the_part(copy, name).is_some());
            }
            assert!(of_the_part >= 8, "after {between}: {of_the_part}");
        }
    }
}

// ---- What tells names apart ----

/// **One tool that cuts twice, with a fillet between**: the second cut
/// takes the fillet off again, so each wall that it had is one face that
/// both cuts left, by one tool under one read. The two are two names, told
/// apart by the cut, and the face lists both.
#[test]
fn one_tool_that_cuts_twice_is_told_apart_by_the_cut() {
    let mut run = Run::plate();
    let tool = run.bar((5.0, 7.0), (-1.0, 1.0));
    let first = run.cut(&[tool]);
    let ev = eval(&run.doc);
    let inner = one_on(
        &ev,
        first,
        EntityKind::Edge,
        On([Some(5.0), Some(1.0), None]),
    );
    run.fillet(&inner);
    let second = run.cut(&[tool]);
    let ev = eval(&run.doc);
    let table = ev.table_at(second).unwrap();
    assert!(
        table.iter().all(|(_, e)| matches!(e, Entry::Unique(_))),
        "no two entities share a name"
    );
    let read = out(&run.doc, tool);
    let left_by = |n: &StableName, cut| {
        n.node == cut && matches!(n.path.as_slice(), [RoleSeg::From { read: r, .. }] if *r == read)
    };
    let both = table
        .iter()
        .filter(|(n, _)| n.kind == EntityKind::Face)
        .filter(|(n, _)| match n.path.as_slice() {
            [RoleSeg::Merged(set)] => {
                set.iter().any(|m| left_by(m, first)) && set.iter().any(|m| left_by(m, second))
            }
            _ => false,
        })
        .count();
    assert_eq!(
        both,
        3,
        "each wall of the slot lies on both cuts': {:#?}",
        table.iter().map(|(n, _)| n.to_string()).collect::<Vec<_>>()
    );
    every_name_is_its_makers("one tool twice", &run.doc, &ev);
}

/// **A body cut by a copy of itself, slid**: the two carry one set of
/// names, and only the seat tells the copy's.
#[test]
fn a_body_cut_by_its_own_copy_ties_nothing() {
    let mut run = Run::plate();
    let (doc, copy) = fixture::slid(run.doc.clone(), run.plate, run.plate, [3.0, 1.0, 0.25]);
    run.doc = doc;
    let cut = run.cut(&[copy]);
    let ev = eval(&run.doc);
    assert!(ev.stand(cut).is_ok(), "{:?}", ev.node_error(cut));
    let table = ev.table_at(cut).unwrap();
    assert!(
        table.iter().all(|(_, e)| matches!(e, Entry::Unique(_))),
        "{table:?}"
    );
    every_name_is_its_makers("a body and its copy", &run.doc, &ev);
}

/// **A cut of two copies held apart** (`⊔`): what it keeps is named as
/// the `⊔` names it, and one tool's wall on each piece is two names.
#[test]
fn a_cut_of_two_copies_names_each_pieces_wall() {
    let mut run = Run::plate();
    let (doc, copy) = fixture::slid(run.doc.clone(), run.plate, run.plate, [0.0, 6.0, 0.0]);
    run.doc = doc;
    let read = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
    let both = run.insert(Node::Assemble {
        members: Bodies::spelled(vec![read(run.plate), read(copy)]),
    });
    let tool = run.bar((5.0, 7.0), (-1.0, 20.0));
    let cut = run.cut_of(both, &[tool]);
    let far = run.tool(1.0, 2.0, 0.2);
    let again = run.cut(&[far]);
    let ev = eval(&run.doc);
    assert!(ev.stand(again).is_ok(), "{:?}", ev.node_error(again));
    let held: BTreeSet<StableName> = ev
        .table_at(both)
        .unwrap()
        .iter()
        .map(|(n, _)| n.clone())
        .collect();
    for node in [cut, again] {
        let table = ev.table_at(node).unwrap();
        assert!(
            table.iter().all(|(_, e)| matches!(e, Entry::Unique(_))),
            "{table:?}"
        );
        let kept = table.iter().filter(|(n, _)| held.contains(n)).count();
        assert!(kept >= 12, "{kept} names of the two plates pass on whole");
        let left = one_on_each(&ev, node, LEFT);
        assert_eq!(left.len(), 2);
        assert!(left.iter().all(|n| held.contains(n)), "{left:?}");
    }
    every_name_is_its_makers("two copies", &run.doc, &ev);
}

fn one_on_each(ev: &Evaluation<f64>, node: RecipeNodeId, on: On) -> Vec<StableName> {
    named_on(ev, node, EntityKind::Face, on)
}

/// **Paint stays on the body it was put on**: a cut of that body holds
/// the painted face under the same name, and is not painted.
#[test]
fn paint_on_a_body_does_not_follow_it_through_a_cut() {
    let mut run = Run::plate();
    let left = run.of_plate(EntityKind::Face, LEFT);
    let body = out(&run.doc, run.plate);
    run.apply(&DocEdit::SetAppearance {
        body,
        name: left.clone(),
        attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
    });
    let tool = run.tool(3.0, 2.0, 0.2);
    let cut = run.cut(&[tool]);
    let ev = eval(&run.doc);
    assert!(
        ev.table_at(cut).unwrap().lookup(&left).is_some(),
        "the name goes on"
    );
    assert!(ev.appearance.is_lossless());
    let painted: Vec<RecipeNodeId> = ev.appearance.resolved.keys().copied().collect();
    assert_eq!(painted, [run.plate], "the plate alone is painted");
}

/// **A cut by a list names what it keeps and makes as one cut does**, and
/// a tool added to the list renames nothing.
#[test]
fn a_cut_by_a_list_passes_on_its_bodys_names() {
    let mut run = Run::plate();
    let tools = [2.0, 4.0, 6.0].map(|x| run.tool(x, 0.05, 0.2));
    let mut names = Vec::new();
    for n in 1..=3 {
        let mut run = run.clone();
        let cut = run.cut(&tools[..n]);
        let ev = eval(&run.doc);
        every_name_is_its_makers("a list of tools", &run.doc, &ev);
        let own = run.plate;
        let table = ev.table_at(cut).unwrap();
        let plates = table.iter().filter(|(n, _)| n.node == own).count();
        let front = named_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
        assert_eq!(front.len(), n + 1, "the front edge in pieces: {front:?}");
        assert!(
            front.iter().all(|f| f.node == own),
            "each stated on its own name"
        );
        names.push((plates, front[0].clone(), cut));
        let edge = run.of_plate(EntityKind::Edge, TOP_FRONT);
        assert_eq!(
            denotes(&run, &ev, cut, &edge),
            None,
            "in several pieces it refuses"
        );
    }
}

// ---- A shortened edge ----

/// The front edge under `bars`, one cut each or one cut of all.
fn trimmed(bars: &[(f64, f64)], listed: bool) -> (Run, Evaluation<f64>, StableName) {
    let mut run = Run::plate();
    let edge = run.of_plate(EntityKind::Edge, TOP_FRONT);
    let tools: Vec<_> = bars.iter().map(|&x| run.bar(x, (-1.0, 1.0))).collect();
    if listed {
        run.cut(&tools);
    } else {
        for tool in tools {
            run.cut(&[tool]);
        }
    }
    let ev = eval(&run.doc);
    assert!(ev.stand(run.end).is_ok(), "{:?}", ev.node_error(run.end));
    (run, ev, edge)
}

/// **An edge that is shortened, and stays in one piece, keeps its
/// selection**, in either order and by one cut or two; one that is in
/// several pieces refuses, and offers them.
#[test]
fn a_shortened_edge_keeps_its_selection_and_a_divided_one_refuses() {
    let (left, right) = ((-1.0, 1.0), (10.0, 13.0));
    let middle = (5.0, 6.0);
    for (bars, want) in [
        (vec![left], Some((1.0, L))),
        (vec![left, right], Some((1.0, 10.0))),
        (vec![right, left], Some((1.0, 10.0))),
        (vec![middle], None),
        // Divided, then one of the two removed; and the other order.
        (vec![middle, (5.5, 13.0)], Some((0.0, 5.0))),
        (vec![(5.5, 13.0), middle], Some((0.0, 5.0))),
        (vec![middle, left], None),
    ] {
        for listed in [false, true] {
            if listed && bars.len() == 2 && bars.contains(&(5.5, 13.0)) {
                // Two tools that overlap are one more question.
                continue;
            }
            let (mut run, ev, edge) = trimmed(&bars, listed);
            let end = run.end;
            let got = denotes(&run, &ev, end, &edge).map(|p| span(&p));
            assert_eq!(got, want, "{bars:?}, listed {listed}");
            let fillet = run.fillet(&edge);
            let ev = eval(&run.doc);
            assert_eq!(
                ev.stand(fillet).is_ok(),
                want.is_some(),
                "{bars:?}, listed {listed}"
            );
            if want.is_none() {
                assert!(matches!(
                    ev.node_error(fillet).unwrap().kind,
                    NodeErrorKind::SelectResolve { ref error, .. }
                        if matches!(**error, ResolveError::Vanished { .. })
                ));
                let ctx = RunCtx {
                    doc: &run.doc,
                    eval: &ev,
                };
                let Resolution::Failed(f) = resolve(ctx, out(&run.doc, end), &edge).unwrap() else {
                    panic!("it refuses")
                };
                assert_eq!(f.offers.len(), 2, "both pieces are offered: {:?}", f.offers);
            }
        }
    }
}

/// **One piece of a divided edge** keeps its selection when a later cut
/// shortens it again, and never becomes its sibling: where it is removed,
/// or where the cut that made it goes, its selection refuses.
#[test]
fn a_pieces_selection_holds_shortened_again_and_never_becomes_its_sibling() {
    let mut run = Run::plate();
    let slot = run.bar((5.0, 6.0), (-1.0, 1.0));
    let divided = run.cut(&[slot]);
    let ev = eval(&run.doc);
    let pieces = named_on(&ev, divided, EntityKind::Edge, TOP_FRONT);
    let [p, q] = pieces.as_slice() else {
        panic!("two pieces: {pieces:?}")
    };
    for (bar, listed, (p_is, q_is)) in [
        // P shortened at its far end, and at the end that the slot made.
        ((-1.0, 1.0), false, (Some((1.0, 5.0)), Some((6.0, L)))),
        ((4.0, 5.5), false, (Some((0.0, 4.0)), Some((6.0, L)))),
        // P gone: Q is the one piece left on the edge's line.
        ((-1.0, 5.5), false, (None, Some((6.0, L)))),
        // The slot gone, and the edge whole again but for the bar.
        ((-1.0, 1.0), true, (None, None)),
    ] {
        let mut run = run.clone();
        let tool = run.bar(bar, (-1.0, 1.0));
        let from = if listed { run.plate } else { divided };
        let end = run.cut_of(from, &[tool]);
        let ev = eval(&run.doc);
        let is = |n| denotes(&run, &ev, end, n).map(|p| span(&p));
        assert_eq!((is(p), is(q)), (p_is, q_is), "{bar:?}");
    }
}

/// A fillet that shortens an edge, and a cut after it: one rule.
#[test]
fn an_edge_that_a_fillet_shortened_keeps_its_selection_through_a_cut() {
    let mut run = Run::plate();
    let front = run.of_plate(EntityKind::Edge, TOP_FRONT);
    let upright = run.of_plate(EntityKind::Edge, FRONT_LEFT);
    let filleted = run.fillet(&upright);
    let tool = run.bar((10.0, 13.0), (-1.0, 1.0));
    let cut = run.cut(&[tool]);
    let ev = eval(&run.doc);
    let at = |n| denotes(&run, &ev, n, &front).map(|p| span(&p));
    assert_eq!(at(filleted), Some((R, L)));
    assert_eq!(at(cut), Some((R, 10.0)));
}

// ---- Two operations in both orders ----

#[derive(Clone, Copy, Debug)]
enum Op {
    /// A round hole through the plate, by the index of its tool.
    Hole(usize),
    Fillet(On),
    Chamfer(On),
    /// Hollow, open at the bottom.
    Shell,
}

fn put(run: &mut Run, tools: &[RecipeNodeId], op: Op) -> Result<RecipeNodeId, String> {
    let select = |run: &Run, kind, on| Operand::select(run.end, vec![run.of_plate(kind, on)]);
    let node = match op {
        Op::Hole(i) => {
            let id = run.cut(&[tools[i]]);
            let ev = eval(&run.doc);
            return match fixture::own_failure(&ev, id) {
                Some(e) => Err(format!("{:?}", e.kind)),
                None => Ok(id),
            };
        }
        Op::Fillet(on) => Node::Fillet {
            radius: len(R),
            selection: select(run, EntityKind::Edge, on),
        },
        Op::Chamfer(on) => Node::Chamfer {
            distance: len(R),
            selection: select(run, EntityKind::Edge, on),
        },
        Op::Shell => Node::Shell {
            thickness: len(0.05),
            open: select(run, EntityKind::Face, BOTTOM),
        },
    };
    run.end = run.insert(node);
    let ev = eval(&run.doc);
    match fixture::own_failure(&ev, run.end) {
        Some(e) => Err(format!("{:?}", e.kind)),
        None => Ok(run.end),
    }
}

/// Every edge and face of the end by its name, each operation's id read
/// as the operation it means, with the shape it has.
fn shapes(run: &Run, ops: [RecipeNodeId; 2]) -> BTreeMap<String, (EntityKind, Vec<[i64; 3]>)> {
    let ev = eval(&run.doc);
    let said = |n: &StableName| {
        let mut s = serde_json::to_string(n).unwrap();
        for (id, who) in ops.iter().zip(["@X", "@Y"]) {
            let read = serde_json::to_string(&out(&run.doc, *id)).unwrap();
            let id = serde_json::to_string(id).unwrap();
            s = s
                .replace(&read, &format!("\"out{who}\""))
                .replace(&id, &format!("\"{who}\""));
        }
        // A set's order is the ids', which the two runs mint apart.
        let mut v: serde_json::Value = serde_json::from_str(&s).unwrap();
        sort_sets(&mut v);
        v.to_string()
    };
    let body = fixture::in_space(
        ev.value(run.end)
            .unwrap()
            .payload
            .one_body()
            .unwrap()
            .unwrap(),
    );
    let at = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        #[allow(clippy::cast_possible_truncation)]
        [p.x, p.y, p.z].map(|c| (c * 1e7).round() as i64)
    };
    let mut held = BTreeMap::new();
    for (n, entry) in ev.table_at(run.end).unwrap().iter() {
        let Entry::Unique(r) = entry else { continue };
        let mut pts: Vec<[i64; 3]> = match r.key {
            EntityKey::Edge(e) => {
                let (a, c) = body.edge_vertices(e).unwrap();
                vec![at(a), at(c)]
            }
            EntityKey::Face(f) => fixture::face_vertices(&body, f)
                .into_iter()
                .map(at)
                .collect(),
            _ => continue,
        };
        pts.sort_unstable();
        assert!(
            held.insert(said(n), (n.kind, pts)).is_none(),
            "one name, two cells: {n}"
        );
    }
    held
}

fn sort_sets(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(m) => {
            for (k, v) in m.iter_mut() {
                sort_sets(v);
                if ["Merged", "Borders", "Keeps", "Ends", "EdgeCrossing"].contains(&k.as_str())
                    && let Some(a) = v.as_array_mut()
                {
                    a.sort_by_key(ToString::to_string);
                }
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(sort_sets),
        _ => {}
    }
}

/// **Each pair of operations, in both orders.** Both orders
/// build, whatever the first did to the edge that the second selects.
/// Where they give one solid, no name that both hold has two shapes.
/// Where they do not, a name that both hold is one role on one carrier
/// with another extent, so each run's names are still their makers'.
fn hold_in_both_orders(pairs: &[(Op, Op)]) {
    // h0, h1 apart; h2, h3 overlap on the front edge; h4 takes the
    // front edge's left end; h5 overlaps h1 inside the plate.
    let tools = [
        (3.0, 2.0, 0.2),
        (6.0, 2.0, 0.2),
        (5.0, 0.05, 0.2),
        (5.3, 0.05, 0.2),
        (0.05, 0.05, 0.3),
        (6.2, 2.0, 0.2),
    ];
    let mut report = Vec::new();
    for &(x, y) in pairs {
        let run = |first: Op, second: Op| {
            let mut run = Run::plate();
            let tools: Vec<_> = tools.iter().map(|&(x, y, r)| run.tool(x, y, r)).collect();
            let a = put(&mut run, &tools, first)?;
            let b = put(&mut run, &tools, second)?;
            every_name_is_its_makers("a pair", &run.doc, &eval(&run.doc));
            Ok::<_, String>((run, a, b))
        };
        let (xy, yx) = (run(x, y), run(y, x));
        let (Ok((rx, xa, xb)), Ok((ry, ya, yb))) = (&xy, &yx) else {
            report.push(format!(
                "{x:?}, {y:?}: {:.120} / {:.120}",
                xy.as_ref().err().map_or("builds", |e| e),
                yx.as_ref().err().map_or("builds", |e| e)
            ));
            continue;
        };
        let (tx, ty) = (shapes(rx, [*xa, *xb]), shapes(ry, [*yb, *ya]));
        let both: Vec<_> = tx.keys().filter(|k| ty.contains_key(*k)).collect();
        let moved: Vec<_> = both.iter().filter(|k| tx[**k] != ty[**k]).collect();
        let cells = |t: &BTreeMap<_, (EntityKind, _)>| t.values().cloned().collect::<BTreeSet<_>>();
        let one_solid = cells(&tx) == cells(&ty);
        report.push(format!(
            "{x:?}, {y:?}: one solid {one_solid}; {} and {} names, {} in both, {} of another shape",
            tx.len(),
            ty.len(),
            both.len(),
            moved.len()
        ));
        if one_solid {
            assert!(moved.is_empty(), "{x:?}, {y:?}: {moved:?}");
        }
        assert!(
            moved.iter().all(|k| tx[**k].0 == EntityKind::Face),
            "{x:?}, {y:?}: only a face has another extent: {moved:?}"
        );
    }
    println!("{}", report.join("\n"));
}

/// [`hold_in_both_orders`] of three of the twelve pairs.
#[test]
fn a_name_never_moves_with_the_order_of_two_holes() {
    hold_in_both_orders(&[
        (Op::Hole(0), Op::Hole(1)),
        (Op::Hole(1), Op::Hole(5)),
        (Op::Hole(2), Op::Hole(3)),
    ]);
}

/// [`hold_in_both_orders`] of three of the twelve pairs.
#[test]
fn a_name_never_moves_with_the_order_of_a_shell() {
    hold_in_both_orders(&[
        (Op::Hole(0), Op::Shell),
        (Op::Hole(2), Op::Shell),
        (Op::Fillet(TOP_FRONT), Op::Shell),
    ]);
}

/// [`hold_in_both_orders`] of three of the twelve pairs.
#[test]
fn a_name_never_moves_with_the_order_of_a_hole_and_a_fillet() {
    hold_in_both_orders(&[
        (Op::Hole(0), Op::Fillet(TOP_FRONT)),
        (Op::Hole(2), Op::Fillet(TOP_FRONT)),
        (Op::Hole(4), Op::Fillet(TOP_FRONT)),
    ]);
}

/// [`hold_in_both_orders`] of three of the twelve pairs.
#[test]
fn a_name_never_moves_with_the_order_of_two_blends() {
    hold_in_both_orders(&[
        (Op::Fillet(TOP_LEFT), Op::Fillet(TOP_FRONT)),
        (Op::Fillet(FRONT_LEFT), Op::Fillet(TOP_FRONT)),
        (Op::Chamfer(FRONT_LEFT), Op::Chamfer(TOP_FRONT)),
    ]);
}
