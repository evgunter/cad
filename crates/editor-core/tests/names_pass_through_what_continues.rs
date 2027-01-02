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
    RoleSeg, RunCtx, SlotId, SlotValue, StableName, VarId,
    appearance::{Attr, Rgba8},
    names::{EntityKey, Entry, VerbatimEdge, verbatim_edge},
    pose::{PoseRole, RoleRead},
    resolve::{Diagnosis, RecipeEditRef, ResolveError, resolve},
};
use geom_core::{Point3, RigidMotion, Tol, Vec3};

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
            loops: vec![
                LoopProgram::Circle {
                    centre: [len(x), len(y)].into(),
                    radius: len(r),
                }
                .into(),
            ],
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
            value: SlotValue::from(Operand::Node(from)),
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
const BOTTOM_FRONT: On = On([None, Some(0.0), Some(0.0)]);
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
/// and the two bodies alone. A placed part's name is asked of the instance,
/// which marked it. `None` for a name that a gather, a copy or a split
/// stands between.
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
        .map(|(n, _)| same_carrier(ev, (at, n), (node, name)));
    answers.reduce(|a, b| a.or(b))
}

/// The name in the part of what `name` marks as `copy`'s.
fn in_the_part(copy: RecipeNodeId, name: &StableName) -> Option<StableName> {
    match name.path.split_first() {
        Some((RoleSeg::OfPart(of), tail)) if name.node == copy => {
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
    for d in corpus::documents() {
        let ev = eval(&d.doc);
        asked += every_name_is_its_makers(d.name, &d.doc, &ev);
    }
    assert!(asked > 500, "the corpus passes names on: {asked}");
    println!("{asked} names asked");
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
    let theirs: BTreeSet<StableName> = (names_at(&ev, run.plate).iter())
        .filter_map(|name| in_the_part(run.plate, name))
        .collect();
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

/// **The last operation on a placed part, taken out, renames nothing that
/// its reader selected**: read at the operation, and at a copy of its body.
/// Red where the operation spells the part's names otherwise than the
/// instance does.
#[test]
fn an_operation_taken_out_after_a_placed_part_renames_nothing() {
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
        let held = |doc: &ProfileDoc| {
            let Some(Node::Fillet { selection, .. }) = doc.node(fillet) else {
                panic!("the fillet")
            };
            doc.selection(*selection).unwrap().names.clone()
        };
        let plan = editor_core::continuation::splice(&run.doc, tool)
            .unwrap()
            .unwrap();
        let mut done = editor_core::Recording::start(&run.doc, Tol::witness());
        plan.apply(&mut done).unwrap();
        let doc = done.finish().unwrap().doc;
        assert_eq!(held(&doc), [edge]);
        let ev = fixture::run(&doc, &opts);
        assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
    }
}

/// **A selection made at a placed part itself outlives an operation put in
/// between**: the fillet reads the instance, and is then handed a cut of it.
/// Every name of the copy denotes the same in the cut, but where the cut
/// divides what it names. Red where the instance spells the part's names
/// otherwise than what continues it does.
#[test]
fn a_selection_at_a_placed_part_outlives_an_operation_put_in() {
    let (mut run, _, opts, _) = placed();
    let copy = run.plate;
    let before = fixture::run(&run.doc, &opts);
    let edge = one_on(&before, copy, EntityKind::Edge, TOP_FRONT);
    let fillet = run.fillet(&edge);
    let hole = run.tool(3.0, 2.0, 0.2);
    let cut = run.cut_of(copy, &[hole]);
    let read = run.doc.output(cut, 0).unwrap();
    run.apply(&DocEdit::SetParam {
        node: fillet,
        slot: SlotId::Operand(OperandSlot::Selection),
        value: SlotValue::from(Operand::select(Operand::Var(read), vec![edge])),
        fresh: Vec::new(),
    });
    let after = fixture::run(&run.doc, &opts);
    assert!(
        after.stand(fillet).is_ok(),
        "{:?}",
        after.node_error(fillet)
    );
    for name in names_at(&before, copy) {
        if name.kind == EntityKind::Edge || name.kind == EntityKind::Vertex {
            let was = denotes(&run, &before, copy, &name).map(|p| sorted(&p));
            let now = denotes(&run, &after, cut, &name).map(|p| sorted(&p));
            assert_eq!(was, now, "{name}");
        }
    }
}

/// **A pattern without the mark, asked at a placed part, is refused by
/// name**, since it can match nothing there: at the instance, at a copy of
/// it, and one mark short at a part in a part. One that the copy has no
/// entity for, marked or not, answers nothing, and so does one asked past a
/// cut, which makes names of its own. Red where the two are told alike.
#[test]
fn a_pattern_without_the_mark_is_refused_at_a_placed_part() {
    use editor_core::{CapEnd, NamePat, SegPat, SegTag, SelectRefusal, Selector};
    let (mut run, _, opts, mut store) = placed();
    let copy = run.plate;
    let moved = run.insert(fixture::stood(copy));
    let hole = run.tool(3.0, 2.0, 0.2);
    let cut = run.cut_of(copy, &[hole]);
    let of = |seg: SegPat| NamePat::of_kind(EntityKind::Face).seg(seg);
    let under = |pat: NamePat| of(SegPat::tag(SegTag::OfPart).of([pat]));
    let cap = || of(SegPat::tag(SegTag::Cap).side(CapEnd::End));
    let band = || of(SegPat::tag(SegTag::Band));
    let ev = fixture::run(&run.doc, &opts);
    let ask = |ev: &Evaluation<f64>, at, pat| editor_core::select(ev, at, &Selector::of(pat));
    for at in [copy, moved] {
        assert!(
            matches!(
                ask(&ev, at, cap()),
                Err(SelectRefusal::Unmarked { instance, .. }) if instance == copy
            ),
            "{at:?}"
        );
        assert_eq!(ask(&ev, at, under(cap())).unwrap().len(), 1);
        assert!(ask(&ev, at, band()).unwrap().is_empty(), "no such face");
        assert!(ask(&ev, at, under(band())).unwrap().is_empty());
    }
    assert!(
        ask(&ev, cut, cap()).unwrap().is_empty(),
        "the cut makes no cap"
    );

    let host = ProfileDoc::empty_derived("a-part-in-a-part", Tol::witness());
    let part = store.insert(producing(run.doc.clone(), copy), Tol::witness());
    let (host, outer) = fixture::insert(host, fixture::mated_instance(part));
    let ev = fixture::run(&host, &with_resolver(store));
    for short in [cap(), under(cap())] {
        assert!(matches!(
            ask(&ev, outer, short),
            Err(SelectRefusal::Unmarked { instance, .. }) if instance == outer
        ));
    }
    assert_eq!(ask(&ev, outer, under(under(cap()))).unwrap().len(), 1);
}

/// The names that `split`'s two halves hold.
fn names_of_halves(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    split: RecipeNodeId,
) -> [BTreeSet<StableName>; 2] {
    [editor_core::SplitHalf::Below, editor_core::SplitHalf::Above].map(|half| {
        let read = doc.output(split, half.port()).unwrap();
        let table = ev
            .table(read)
            .unwrap_or_else(|| panic!("{:?}", ev.node_error(split)));
        for (name, entry) in table.iter() {
            assert!(matches!(entry, Entry::Unique(_)), "{name} is tied");
        }
        table.iter().map(|(name, _)| name.clone()).collect()
    })
}

/// **An operation put in between a placed part and a split of it renames no
/// piece of the split's.** Red where the split names what it divides over
/// another spelling than its reader sees.
#[test]
fn an_operation_put_in_before_a_split_of_a_placed_part_renames_no_piece() {
    let (mut run, _, opts, _) = placed();
    let copy = run.plate;
    let tool = fixture::plane_on(&run.doc, run.space, [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let split = run.insert(Node::Split {
        target: Operand::Node(copy).into(),
        tool,
    });
    let before = fixture::run(&run.doc, &opts);
    let hole = run.tool(3.0, 2.0, 0.2);
    let cut = run.cut_of(copy, &[hole]);
    run.apply(&DocEdit::SetParam {
        node: split,
        slot: SlotId::Operand(OperandSlot::Target),
        value: SlotValue::from(Operand::Node(cut)),
        fresh: Vec::new(),
    });
    let after = fixture::run(&run.doc, &opts);
    let halves = names_of_halves(&run.doc, &before, split)
        .into_iter()
        .zip(names_of_halves(&run.doc, &after, split));
    for (was, now) in halves {
        let renamed: Vec<_> = was.difference(&now).collect();
        assert!(renamed.is_empty(), "{renamed:?}");
        let is_piece = |n: &&StableName| matches!(n.path[0], RoleSeg::SplitFragment { .. });
        assert!(was.iter().filter(is_piece).count() >= 4, "the premise");
    }
}

/// **A split that both documents made names its section apart from the
/// part's.** The part is one half of the plate split at `x = 6`, the host's
/// first edits are the part's own, and its split, which has the part's
/// split's id, is re-pointed to the placed part: the upper half turned
/// about, so that its section stands at `x = 7`, and the lower half moved on
/// by 3, whose section stands at `x = 9`. Red where the two sections have
/// one name (`Duplicate`), or where a part whose product is a lower half
/// comes in without its names (`Unnamed`).
#[test]
fn a_split_of_a_placed_half_that_both_documents_made_names_both_sections() {
    let halved = |id: &str| {
        let (doc, _, stood) = stood_plate(id);
        let tool = fixture::plane_on(&doc, stood, [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let target = Operand::Node(stood).into();
        let (doc, split) = fixture::insert(doc, Node::Split { target, tool });
        (doc, split)
    };
    let turned = editor_core::rotate_then_translate(
        [0.0, 0.0, 1.0],
        std::f64::consts::PI,
        [13.0, W, 0.0],
        fixture::band(),
    )
    .unwrap();
    for (half, at) in [
        (editor_core::SplitHalf::Above, turned),
        (
            editor_core::SplitHalf::Below,
            RigidMotion::translation(Vec3::new(3.0, 0.0, 0.0)).unwrap(),
        ),
    ] {
        let mut store = PartStore::new();
        let (part, made) = halved("halved-part");
        let product = Some(Operand::Var(part.output(made, half.port()).unwrap()));
        let set = DocEdit::SetProduct { product };
        let part = part.apply(&set, Tol::witness()).expect("applies").doc;
        let part = store.insert(part, Tol::witness());
        let (doc, split) = halved("halved-host");
        assert_eq!(split, made, "the premise: one id in both");
        let (doc, copy) = fixture::insert(doc, fixture::mated_instance(part));
        let (doc, posed) = editor_core::test_support::in_world(doc, copy, &at, Tol::witness());
        let again = DocEdit::SetParam {
            node: split,
            slot: SlotId::Operand(OperandSlot::Target),
            value: SlotValue::from(Operand::Node(posed)),
            fresh: Vec::new(),
        };
        let doc = doc.apply(&again, Tol::witness()).expect("applies").doc;
        let ev = fixture::run(&doc, &with_resolver(store));
        let sections: Vec<BTreeSet<_>> = names_of_halves(&doc, &ev, split)
            .into_iter()
            .map(|names| {
                (names.into_iter().filter(|n| n.kind == EntityKind::Face))
                    .filter(|n| {
                        let own = in_the_part(copy, n).unwrap_or_else(|| n.clone());
                        matches!(own.path.as_slice(), [RoleSeg::SectionFace])
                    })
                    .map(|n| n.node)
                    .collect()
            })
            .collect();
        assert_eq!(
            sections,
            [BTreeSet::from([split]), BTreeSet::from([split, copy])],
            "{half:?}"
        );
    }
}

/// **A part taken out below a cut, and put back**: the fillet that reads
/// the plate's edge past the cut builds in the document, over the part and
/// after the inline. Red where the split leaves the plate's name bare
/// above the cut, or the inline leaves the mark of a copy that is gone.
#[test]
fn a_split_and_an_inline_below_a_cut_keep_the_selection_above_it() {
    for divided in [false, true] {
        below_a_cut(divided);
    }
}

/// The row, over an edge that the cut leaves whole, or one that it divides,
/// each piece of which the kept cut tells by its own walls.
fn below_a_cut(divided: bool) {
    let doc = ProfileDoc::empty_derived("cut-from-under", Tol::witness());
    let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
    let (doc, stood) = fixture::insert(doc, fixture::stood(plate));
    let mut run = Run {
        doc,
        plate: stood,
        space: stood,
        end: stood,
    };
    let tool = match divided {
        true => run.bar((5.0, 6.0), (-1.0, 1.0)),
        false => run.tool(3.0, 2.0, 0.2),
    };
    let cut = run.cut(&[tool]);
    let edges = named_on(&eval(&run.doc), cut, EntityKind::Edge, TOP_FRONT);
    assert_eq!(edges.len(), 1 + usize::from(divided), "the premise");
    let edge = edges[0].clone();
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

/// **A half of a split placed part, cut**: the part's names have the mark,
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
            let marked = path.first().and_then(|s| s.get("OfPart"));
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

/// **A name of a placed part has the instance's mark once**, from the
/// instance on: at the instance, at a placement, a mirror or a draft of it,
/// and past the operations that continue those or a split of it. No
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
        // The instance's own table, and that of what comes between.
        let mut at = vec![copy];
        if let Operand::Node(node) = from {
            at.push(node);
        }
        // First a cut by one tool, or first one by a list; then another.
        for firsts in [&[3.0][..], &[3.0, 4.0]] {
            let mut body = from.clone();
            for xs in [firsts, &[1.5]] {
                let holes = xs.iter().map(|&x| read(run.tool(x, 2.0, 0.2))).collect();
                let cut = run.insert(Node::Subtract {
                    from: BodyRead::plain(body),
                    tool: Bodies::spelled(holes),
                });
                body = Operand::Node(cut);
                at.push(cut);
            }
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
                // With no run before this one, a cut is where it went, and
                // not the plate that made it.
                let NodeErrorKind::SelectResolve { error, .. } =
                    &ev.node_error(fillet).unwrap().kind
                else {
                    panic!("the selection refuses")
                };
                let ResolveError::Vanished { diagnosis, .. } = &**error else {
                    panic!("{error:?}")
                };
                let Diagnosis::RecipeEdit {
                    edit: RecipeEditRef::NodeChanged { node },
                } = diagnosis
                else {
                    panic!("{diagnosis:?}")
                };
                assert_ne!(*node, run.plate, "{bars:?}, listed {listed}");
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

/// **An edge that is now part of a longer one refuses**, and one whose
/// every stretch was removed does: a slot, and then the top planed down to
/// the slot's floor, whose front edge runs on past it at both ends; and a
/// divided front edge that a cut takes off. Red where the longer edge is
/// taken for the one that it holds, or a record outlives its edge.
#[test]
fn an_edge_in_a_longer_one_and_an_edge_that_is_gone_refuse() {
    let mut run = Run::plate();
    let front = run.of_plate(EntityKind::Edge, TOP_FRONT);
    let slot = run.bar_from((5.0, 7.0), (-1.0, 1.0), 0.25);
    let slotted = run.cut(&[slot]);
    let floor = On([None, Some(0.0), Some(0.25)]);
    let floor = one_on(&eval(&run.doc), slotted, EntityKind::Edge, floor);
    let plane = run.bar_from((-1.0, L + 1.0), (-1.0, W + 1.0), 0.25);
    let planed = run.cut(&[plane]);
    let off = run.bar((-1.0, L + 1.0), (-1.0, 1.5));
    let bare = run.cut_of(slotted, &[off]);
    let ev = eval(&run.doc);
    let long = one_on(
        &ev,
        planed,
        EntityKind::Edge,
        On([None, Some(0.0), Some(0.25)]),
    );
    assert_ne!(long, floor, "the premise: a longer edge");
    assert_eq!(denotes(&run, &ev, planed, &floor), None);
    for edge in [&front, &floor] {
        assert_eq!(denotes(&run, &ev, bare, edge), None);
        assert!(offered(&run, &ev, bare, edge).is_empty());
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
    /// A bite right across the plate's right end, which shortens the edges
    /// that run there.
    Bite,
    Fillet(On),
    Chamfer(On),
    /// Hollow, open at the bottom.
    Shell,
}

fn put(run: &mut Run, tools: &[RecipeNodeId], op: Op) -> Result<RecipeNodeId, String> {
    let select = |run: &Run, kind, on| Operand::select(run.end, vec![run.of_plate(kind, on)]);
    let node = match op {
        Op::Hole(_) | Op::Bite => {
            let tool = match op {
                Op::Hole(i) => tools[i],
                _ => run.bar((L - 2.0, L + 1.0), (-1.0, W + 1.0)),
            };
            let id = run.cut(&[tool]);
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
        Op::Shell => Node::shell(
            run.end,
            len(0.05),
            fixture::flat(vec![run.of_plate(EntityKind::Face, BOTTOM)]),
        ),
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

/// **Each pair of operations, in both orders.** Both orders build, and
/// each holds at least a third of the other's names, whatever the first did to
/// the edge that the second selects.
/// Where they give one solid, no name that both hold has two shapes.
/// Where they do not, a name that both hold is one role on one carrier
/// with another extent, so each run's names are still their makers'.
fn hold_in_both_orders(pairs: &[(Op, Op)]) {
    // h0, h1 apart; h2, h3 overlap on the front edge; h4 overlaps h1
    // inside the plate.
    let tools = [
        (3.0, 2.0, 0.2),
        (6.0, 2.0, 0.2),
        (5.0, 0.05, 0.2),
        (5.3, 0.05, 0.2),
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
        let (rx, xa, xb) = &xy.unwrap_or_else(|e| panic!("{x:?}, then {y:?}: {e}"));
        let (ry, ya, yb) = &yx.unwrap_or_else(|e| panic!("{y:?}, then {x:?}: {e}"));
        let (tx, ty) = (shapes(rx, [*xa, *xb]), shapes(ry, [*yb, *ya]));
        let both: Vec<_> = tx.keys().filter(|k| ty.contains_key(*k)).collect();
        let moved: Vec<_> = both.iter().filter(|k| tx[**k] != ty[**k]).collect();
        let cells = |t: &BTreeMap<_, (EntityKind, _)>| t.values().cloned().collect::<BTreeSet<_>>();
        let one_solid = cells(&tx) == cells(&ty);
        assert!(
            3 * both.len() >= tx.len().max(ty.len()),
            "{x:?}, {y:?}: {} of {} and {} names in both",
            both.len(),
            tx.len(),
            ty.len()
        );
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
        (Op::Hole(1), Op::Hole(4)),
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
        (Op::Bite, Op::Fillet(TOP_FRONT)),
        (Op::Bite, Op::Chamfer(TOP_FRONT)),
    ]);
}

/// [`hold_in_both_orders`] of three of the twelve pairs.
#[test]
fn a_name_never_moves_with_the_order_of_two_blends() {
    hold_in_both_orders(&[
        (Op::Fillet(TOP_BACK), Op::Fillet(TOP_FRONT)),
        (Op::Chamfer(FRONT_LEFT), Op::Fillet(TOP_BACK)),
        (Op::Chamfer(TOP_LEFT), Op::Chamfer(BOTTOM_FRONT)),
    ]);
}

// ---- What is left of an edge, past what is not a cut or a blend ----

fn read(node: RecipeNodeId) -> BodyRead<editor_core::Formula> {
    BodyRead::plain(Operand::Node(node))
}

/// The offers where `name` refuses at `at`, each by the x it spans.
fn offered(
    run: &Run,
    ev: &Evaluation<f64>,
    at: RecipeNodeId,
    name: &StableName,
) -> Vec<(f64, f64)> {
    let ctx = RunCtx {
        doc: &run.doc,
        eval: ev,
    };
    let Resolution::Failed(f) = resolve(ctx, out(&run.doc, at), name).unwrap() else {
        panic!("it refuses")
    };
    let mut spans: Vec<(f64, f64)> = f
        .offers
        .iter()
        .map(|n| span(&denotes(run, ev, at, n).expect("an offer resolves")))
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
}

/// **An edge in two stretches refuses past a gather**, whatever names them:
/// its selection was made at a union, or an intersect, and a slot divides
/// it below, where a blend names one of the stretches anew. The table of
/// the gather shows the other stretch alone on the edge's line. Red where
/// that one is taken for the edge. Both are offered.
#[test]
fn a_divided_edge_refuses_past_a_gather_whatever_a_blend_named() {
    let mut wrong = Vec::new();
    for meets in [false, true] {
        for chamfered in [false, true] {
            let mut run = Run::plate();
            let hole = run.tool(9.0, 2.0, 0.2);
            let cut = run.cut(&[hole]);
            let other = if meets {
                run.bar((-2.0, L + 2.0), (-2.0, W + 2.0))
            } else {
                run.bar((20.0, 22.0), (2.0, 3.0))
            };
            let members = Bodies::spelled(vec![read(cut), read(other)]);
            let gather = run.insert(if meets {
                Node::Intersect { members }
            } else {
                Node::Union { members }
            });
            let ev = eval(&run.doc);
            let edge = one_on(&ev, gather, EntityKind::Edge, TOP_FRONT);
            let below = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);

            let slot = run.bar((5.0, 6.0), (-1.0, 1.0));
            let slotted = run.cut_of(run.plate, &[slot]);
            let upright = one_on(&eval(&run.doc), slotted, EntityKind::Edge, FRONT_LEFT);
            let blend = if chamfered {
                run.insert(Node::Chamfer {
                    distance: len(R),
                    selection: Operand::select(slotted, vec![upright]),
                })
            } else {
                run.end = slotted;
                run.fillet(&upright)
            };
            run.repoint(cut, blend);
            let ev = eval(&run.doc);
            let what = format!("meets {meets}, chamfered {chamfered}");
            assert!(
                ev.stand(gather).is_ok(),
                "{what}: {:?}",
                ev.node_error(gather)
            );
            for (at_the, at, name) in [("cut", cut, &below), ("gather", gather, &edge)] {
                if let Some(taken) = denotes(&run, &ev, at, name) {
                    wrong.push(format!("{what}: the {at_the} takes {:?}", span(&taken)));
                    continue;
                }
                let offers = offered(&run, &ev, at, name);
                if offers != [(R, 5.0), (6.0, L)] {
                    wrong.push(format!("{what}: the {at_the} offers {offers:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **What is left of an edge past a gather is an offer and no answer**: the
/// edge is shortened below a union, and one stretch of it is left. Red where
/// the union's table takes what it shows for the edge.
#[test]
fn what_a_gather_shows_of_a_shortened_edge_is_offered_and_not_taken() {
    let mut run = Run::plate();
    let hole = run.tool(9.0, 2.0, 0.2);
    let cut = run.cut(&[hole]);
    let far = run.bar((20.0, 22.0), (2.0, 3.0));
    let union = run.insert(Node::Union {
        members: Bodies::spelled(vec![read(cut), read(far)]),
    });
    let edge = one_on(&eval(&run.doc), union, EntityKind::Edge, TOP_FRONT);
    run.end = run.plate;
    let upright = run.of_plate(EntityKind::Edge, FRONT_LEFT);
    let shortened = run.fillet(&upright);
    run.repoint(cut, shortened);
    let ev = eval(&run.doc);
    assert_eq!(denotes(&run, &ev, union, &edge), None);
    assert_eq!(offered(&run, &ev, union, &edge), [(R, L)]);
}

/// **An edge that a shell divides is what a later cut leaves of it**: a tube
/// opened at its outer wall keeps a piece of the wall's seam at each end, so
/// the seam refuses, and a cut that takes one end off leaves the other. Red
/// where the shell's record leaves out the pieces that it made.
#[test]
fn a_seam_that_a_shell_divides_is_the_piece_that_a_cut_leaves() {
    use editor_core::{ProgramStep, ProgramTarget};
    let ring = |run: &mut Run, (r0, r1): (f64, f64), (y0, y1): (f64, f64)| {
        let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point(fixture::len2([x, y]).into()));
        let profile = run.insert(Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start(fixture::len2([r0, y0]).into()),
                    to(r1, y0),
                    to(r1, y1),
                    to(r0, y1),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }));
        let turn = ang(std::f64::consts::TAU);
        let made = fixture::revolve_about(profile, (0.0, 0.0), fixture::along_y(), turn);
        let made = run.insert(made);
        run.insert(fixture::stood(BodyRead::plain(Operand::output(made, 0))))
    };
    let mut run = Run::plate();
    let tube = ring(&mut run, (0.25, 0.5), (0.0, 0.375));
    let end = ring(&mut run, (0.2, 0.7), (0.2, 0.6));
    let ev = eval(&run.doc);
    let on_the_wall = |kind| {
        let table = ev.table_at(tube).unwrap();
        let mut found = table.iter().filter_map(|(n, _)| {
            let p = denotes(&run, &ev, tube, n).filter(|_| n.kind == kind)?;
            let around = p.iter().all(|q| (q[0].hypot(q[2]) - 0.5).abs() < 1e-9);
            around.then(|| n.clone())
        });
        let one = found.next().expect("one on the wall");
        assert_eq!(found.next(), None, "one on the wall");
        one
    };
    // The one straight edge there is the seam.
    let (seam, wall) = (on_the_wall(EntityKind::Edge), on_the_wall(EntityKind::Face));
    let shell = run.insert(Node::shell(
        tube,
        len(0.0625),
        crate::fixture::flat(vec![wall]),
    ));
    let cut = run.cut_of(shell, &[end]);
    let ev = eval(&run.doc);
    assert!(ev.stand(cut).is_ok(), "{:?}", ev.node_error(cut));
    assert_eq!(denotes(&run, &ev, shell, &seam), None, "two pieces");
    let left = denotes(&run, &ev, cut, &seam).expect("one piece is left");
    assert!(left.iter().all(|p| p[1] < 0.1), "{left:?}");
}

/// **An edge in two stretches that a split's plane meets**: in a half where
/// one stretch is whole and the other divided, the edge refuses, and where
/// the plane parts the two, each half has the one that is left. Red where
/// a half forgets the stretch that the plane divides.
#[test]
fn a_half_that_holds_one_stretch_and_a_part_of_another_refuses() {
    use editor_core::SplitHalf;
    let mut run = Run::plate();
    let edge = run.of_plate(EntityKind::Edge, TOP_FRONT);
    let slot = run.bar((5.0, 6.0), (-1.0, 1.0));
    let slotted = run.cut(&[slot]);
    for (x, below, above) in [
        (9.0, None, None),
        (3.0, None, None),
        (5.5, Some((0.0, 5.0)), Some((6.0, L))),
    ] {
        let mut run = run.clone();
        let tool = fixture::plane_on(&run.doc, run.space, [x, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let split = run.insert(Node::Split {
            target: Operand::Node(slotted).into(),
            tool,
        });
        for (half, want) in [(SplitHalf::Below, below), (SplitHalf::Above, above)] {
            // At the half, and past a cut of it.
            let port = run.doc.output(split, half.port()).unwrap();
            let hole = run.tool(if half == SplitHalf::Below { 1.0 } else { 11.0 }, 2.0, 0.2);
            let cut = run.insert(Node::Subtract {
                from: BodyRead::plain(Operand::Var(port)),
                tool: Bodies::spelled(vec![read(hole)]),
            });
            let ev = eval(&run.doc);
            let ctx = RunCtx {
                doc: &run.doc,
                eval: &ev,
            };
            let here = resolve(ctx, port, &edge).unwrap();
            assert_eq!(
                matches!(here, Resolution::Resolved(_)),
                want.is_some(),
                "x = {x}, {half:?}: {here:?}"
            );
            if let Resolution::Failed(f) = &here {
                // Both stretches where the half holds some of each.
                let all = if (x < 5.0) == (half == SplitHalf::Below) {
                    1
                } else {
                    2
                };
                assert_eq!(f.offers.len(), all, "x = {x}, {half:?}: {:?}", f.offers);
            }
            let past = denotes(&run, &ev, cut, &edge).map(|p| span(&p));
            assert_eq!(past, want, "x = {x}, {half:?}, past a cut");
        }
    }
}

/// **What is left of a shortened edge comes through every operation that
/// makes a table from another**: the edge is selected past a cut over each,
/// and shortened below them all by a fillet of the upright at its end. Red
/// for each that drops the record.
#[test]
fn a_shortened_edges_selection_holds_past_every_carrier() {
    for between in [
        "a placement",
        "a mirror",
        "a draft",
        "a split",
        "a pick",
        "a family's member",
        "a union of one",
        "a cut of an assembly",
        "a cut by a list",
        "a shell",
    ] {
        // In the world, where a placement's copy stands.
        let (doc, _, stood) = stood_plate("carriers");
        let mut run = Run {
            doc,
            plate: stood,
            space: stood,
            end: stood,
        };
        let hole = run.tool(9.0, 2.0, 0.2);
        let first = run.cut(&[hole]);
        let whole = Operand::Node(first);
        let from = match between {
            "a placement" => BodyRead::plain(Operand::Node(run.insert(fixture::stood(first)))),
            "a mirror" => {
                let plane =
                    fixture::plane_on(&run.doc, run.space, [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                read(run.insert(Node::Mirror {
                    body: whole.into(),
                    plane,
                }))
            }
            "a draft" => {
                let ev = eval(&run.doc);
                let wall = one_on(&ev, first, EntityKind::Face, On([Some(L), None, None]));
                let level = fixture::plane_on(&run.doc, run.space, [0.0; 3], [0.0, 0.0, 1.0]);
                let pull = RoleRead::through(level.read.clone(), PoseRole::Normal);
                let angle = ang(2f64.to_radians());
                let body = Operand::output(first, 0);
                read(run.insert(Node::draft(body, vec![wall], level, pull, angle)))
            }
            "a split" => {
                let tool = fixture::plane_on(&run.doc, run.space, [0.0, 3.0, 0.0], [0.0, 1.0, 0.0]);
                let made = run.insert(Node::Split {
                    target: whole.into(),
                    tool,
                });
                let port = editor_core::SplitHalf::Below.port();
                BodyRead::plain(Operand::Var(run.doc.output(made, port).unwrap()))
            }
            "a pick" | "a cut of an assembly" => {
                let far = run.bar((20.0, 21.0), (0.0, 1.0));
                let both = run.insert(Node::Assemble {
                    members: Bodies::spelled(vec![read(first), read(far)]),
                });
                let piece = run.doc.output(first, 0).unwrap();
                if between == "a pick" {
                    let stood = run.insert(fixture::stood(both));
                    BodyRead::plain(Operand::pick(Operand::Node(stood), vec![piece]))
                } else {
                    read(both)
                }
            }
            "a family's member" => {
                let axis = editor_core::TargetAxis::Y;
                let (doc, _, xs) = fixture::row(run.doc.clone(), first, ("k", 3), axis, 10.0);
                run.doc = doc;
                BodyRead::indexed(xs, vec![editor_core::Formula::count(0)])
            }
            "a union of one" => read(run.insert(Node::Union {
                members: Bodies::spelled(vec![read(first)]),
            })),
            "a cut by a list" => {
                let two = [run.tool(7.0, 2.0, 0.2), run.tool(8.0, 2.0, 0.2)];
                read(run.cut(&two))
            }
            "a shell" => {
                let open = one_on(&eval(&run.doc), first, EntityKind::Face, BOTTOM);
                read(run.insert(Node::shell(
                    first,
                    len(0.05),
                    crate::fixture::flat(vec![open]),
                )))
            }
            other => panic!("{other}"),
        };
        let more = run.tool(4.0, 2.0, 0.2);
        let end = run.insert(Node::Subtract {
            from,
            tool: Bodies::spelled(vec![read(more)]),
        });
        let ev = eval(&run.doc);
        let edge = one_on(&ev, end, EntityKind::Edge, TOP_FRONT);
        let long = |ev: &Evaluation<f64>, run: &Run| {
            let (a, b) = span(&denotes(run, ev, end, &edge)?);
            Some(b - a)
        };
        let was = long(&ev, &run).unwrap();

        run.end = run.plate;
        let upright = run.of_plate(EntityKind::Edge, FRONT_LEFT);
        let shortened = run.fillet(&upright);
        run.repoint(first, shortened);
        let ev = eval(&run.doc);
        assert!(ev.stand(end).is_ok(), "{between}: {:?}", ev.node_error(end));
        let now = long(&ev, &run).unwrap_or_else(|| panic!("{between}: the edge is lost"));
        assert!((was - now - R).abs() < 1e-9, "{between}: {was}, then {now}");
    }
}

// ---- A piece of a placed part, and a part that holds a part ----

fn producing(doc: ProfileDoc, at: RecipeNodeId) -> ProfileDoc {
    let product = Some(Operand::Node(at));
    let set = DocEdit::SetProduct { product };
    doc.apply(&set, Tol::witness()).expect("applies").doc
}

/// The plate, standing, in a document named `id`, and the two nodes.
fn stood_plate(id: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(id, Tol::witness());
    let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
    let (doc, stood) = fixture::insert(doc, fixture::stood(plate));
    (doc, plate, stood)
}

/// **A selection past a cut of one piece of a placed part** says which copy
/// the piece is of. The part is an assembly of two copies of the plate's
/// part and stands here twice, and this document's own first edits are the
/// part's. The cut is re-pointed to the other copy's piece, to the twin
/// piece of its own copy, and to this document's copy of the plate. Red
/// where a selection carries over to any. An inline of the copy keeps it.
#[test]
fn a_picked_piece_says_which_copy_it_is_of() {
    let mut store = PartStore::new();
    let (inner, _, stood) = stood_plate("picked-inner");
    let inner = store.insert(producing(inner, stood), Tol::witness());
    let assembly = |id: &str| {
        let doc = ProfileDoc::empty_derived(id, Tol::witness());
        let (doc, one) = fixture::insert(doc, fixture::mated_instance(inner));
        let (doc, two) = fixture::insert(doc, fixture::mated_instance(inner));
        let along = editor_core::Coord::slide(editor_core::TargetAxis::Y);
        let (doc, moved) = fixture::copy_of(doc, two, vec![(along, len(20.0))]);
        let (doc, both) = fixture::insert(
            doc,
            Node::Assemble {
                members: Bodies::spelled(vec![read(one), read(moved)]),
            },
        );
        (doc, [one, moved], both)
    };
    let (part, pieces, both) = assembly("picked-part");
    let [near, twin] = pieces.map(|n| part.output(n, 0).unwrap());
    let part = store.insert(producing(part, both), Tol::witness());
    let (host, [own, _], _) = assembly("picked-host");
    assert_eq!(own, pieces[0], "the premise: one id in both");
    // What the tool is placed against.
    let (host, plate) = block(host, (0.0, L), (0.0, W), H);
    let (host, space) = fixture::insert(host, fixture::stood(plate));
    let (doc, a) = fixture::insert(host, fixture::mated_instance(part));
    let (doc, b) = fixture::insert(doc, fixture::mated_instance(part));
    let opts = with_resolver(store.clone());
    let mut run = Run {
        doc,
        plate: a,
        space,
        end: a,
    };
    let piece = |of: RecipeNodeId, which| Operand::pick(Operand::Node(of), vec![which]);
    let hole = run.tool(3.0, 2.0, 0.2);
    let cut = run.insert(Node::Subtract {
        from: BodyRead::plain(piece(a, near)),
        tool: Bodies::spelled(vec![read(hole)]),
    });
    let ev = fixture::run(&run.doc, &opts);
    let edge = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
    assert_eq!(edge.node, a, "the mark is this document's: {edge}");
    run.end = cut;
    let fillet = run.fillet(&edge);
    let ev = fixture::run(&run.doc, &opts);
    assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));

    let on_far = On([None, Some(20.0), Some(H)]);
    for (what, to, on) in [
        ("the other copy's piece", piece(b, near), TOP_FRONT),
        ("the twin piece", piece(a, twin), on_far),
        ("this document's own copy", Operand::Node(own), TOP_FRONT),
    ] {
        let mut run = run.clone();
        run.apply(&DocEdit::SetParam {
            node: cut,
            slot: SlotId::Operand(OperandSlot::From),
            value: SlotValue::from(to),
            fresh: Vec::new(),
        });
        let ev = fixture::run(&run.doc, &opts);
        one_on(&ev, cut, EntityKind::Edge, on);
        assert_eq!(denotes(&run, &ev, cut, &edge), None, "{what}");
        assert!(ev.stand(fillet).is_err(), "{what}");
    }

    let resolver = std::sync::Arc::new(store) as std::sync::Arc<dyn editor_core::PartResolver>;
    let doc = editor_core::inline(&run.doc, a, &resolver, Tol::witness())
        .unwrap_or_else(|e| panic!("{e:?}"))
        .doc;
    let ev = fixture::run(&doc, &opts);
    assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
    // The piece is a copy that this document places now.
    let edge = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
    assert!(doc.node(edge.node).is_some(), "{edge}");
    assert!(![a, own].contains(&edge.node), "{edge}");
}

/// **A piece has one name for each of its entities, however it is read**: a
/// `⊔` holds, keyed by the piece, each name that the piece has read alone.
/// In the part, whose piece is an instance's copy, and in a copy of the part,
/// out of which the piece is picked. Red where a pick has the marks of the
/// instances inside and the `⊔`'s names have not.
#[test]
fn a_pick_and_the_assembly_spell_a_piece_alike() {
    let mut store = PartStore::new();
    let (inner, _, stood) = stood_plate("alike-inner");
    let inner = store.insert(producing(inner, stood), Tol::witness());
    let doc = ProfileDoc::empty_derived("alike-part", Tol::witness());
    let (doc, one) = fixture::insert(doc, fixture::mated_instance(inner));
    let (doc, far) = block(doc, (30.0, 31.0), (0.0, 1.0), 1.0);
    let (doc, far) = fixture::insert(doc, fixture::stood(far));
    let members = Bodies::spelled(vec![read(one), read(far)]);
    let (part, both) = fixture::insert(doc, Node::Assemble { members });
    let piece = part.output(one, 0).unwrap();
    let kept = store.insert(producing(part.clone(), both), Tol::witness());
    let host = ProfileDoc::empty_derived("alike-host", Tol::witness());
    let (host, copy) = fixture::insert(host, fixture::mated_instance(kept));
    let opts = with_resolver(store);
    for (doc, at, instance) in [(part, both, None), (host, copy, Some(copy))] {
        let alone = match instance {
            None => Operand::Node(one),
            Some(_) => Operand::pick(Operand::Node(at), vec![piece]),
        };
        let (doc, alone) = fixture::insert(doc, fixture::stood(BodyRead::plain(alone)));
        let ev = fixture::run(&doc, &opts);
        let of_the_piece = |name: &StableName| {
            let (own, mark): (StableName, _) = match instance {
                None => (name.clone(), None),
                Some(at) => (in_the_part(at, name)?, Some(at)),
            };
            let [RoleSeg::From { read, of }] = own.path.as_slice() else {
                return None;
            };
            let of = of.name().clone();
            (*read == piece).then(|| match mark {
                Some(at) => fixture::marked(at, of),
                None => of,
            })
        };
        let whole: BTreeSet<_> = (names_at(&ev, at).iter())
            .filter_map(of_the_piece)
            .collect();
        let read_alone: BTreeSet<_> = (names_at(&ev, alone).into_iter())
            .filter(|n| n.kind != EntityKind::Body)
            .collect();
        assert!(whole.len() >= 26, "{whole:?}");
        assert_eq!(
            read_alone.symmetric_difference(&whole).collect::<Vec<_>>(),
            Vec::<&StableName>::new()
        );
    }
}

/// **A selection past a family says which copy of the part the family was
/// of.** Two copies of one part, a family of two over the first, assembled
/// and cut, and a fillet on an edge past the cut. The family's source is
/// then the other copy, whose names the part spells alike. Over the copies
/// themselves, and over a piece picked out of each. Red where the fillet
/// carries over to the other copy.
#[test]
fn a_selection_past_a_family_refuses_when_its_source_is_another_copy() {
    let mut store = PartStore::new();
    let (plain, _, stood) = stood_plate("family-part");
    let plain = store.insert(producing(plain, stood), Tol::witness());
    let (doc, _, near) = stood_plate("family-assembly");
    let (doc, far) = block(doc, (30.0, 31.0), (0.0, 1.0), 1.0);
    let (doc, far) = fixture::insert(doc, fixture::stood(far));
    let members = Bodies::spelled(vec![read(near), read(far)]);
    let (doc, both) = fixture::insert(doc, Node::Assemble { members });
    let near = doc.output(near, 0).unwrap();
    let pieces = store.insert(producing(doc, both), Tol::witness());
    let opts = with_resolver(store);
    for (part, picked) in [(plain, false), (pieces, true)] {
        let (host, _, space) = stood_plate("family-host");
        let (doc, a) = fixture::insert(host, fixture::mated_instance(part));
        let (doc, b) = fixture::insert(doc, fixture::mated_instance(part));
        let source = |of: RecipeNodeId| match picked {
            false => Operand::Node(of),
            true => Operand::pick(Operand::Node(of), vec![near]),
        };
        let source = |of| Operand::source(BodyRead::plain(source(of)));
        let from = |doc: &ProfileDoc, family, of| {
            let re_point = DocEdit::SetParam {
                node: family,
                slot: SlotId::Operand(OperandSlot::Source),
                value: SlotValue::from(source(of)),
                fresh: Vec::new(),
            };
            doc.apply(&re_point, Tol::witness()).expect("applies").doc
        };
        let (doc, _, family) = fixture::linear(doc, a, [0.0, 1.0, 0.0], 20.0, 2);
        let doc = from(&doc, family, a);
        let members = Bodies::Spelled(vec![editor_core::Spell::all(read(family))]);
        let (doc, all) = fixture::insert(doc, Node::Assemble { members });
        let mut run = Run {
            doc,
            plate: a,
            space,
            end: all,
        };
        let hole = run.tool(3.0, 2.0, 0.2);
        let cut = run.cut(&[hole]);
        let edge = one_on(
            &fixture::run(&run.doc, &opts),
            cut,
            EntityKind::Edge,
            TOP_FRONT,
        );
        let fillet = run.fillet(&edge);
        let ev = fixture::run(&run.doc, &opts);
        assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
        run.doc = from(&run.doc, family, b);
        let ev = fixture::run(&run.doc, &opts);
        one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
        assert_eq!(denotes(&run, &ev, cut, &edge), None, "picked: {picked}");
        assert!(ev.stand(fillet).is_err(), "picked: {picked}");
        run.doc = from(&run.doc, family, a);
        let ev = fixture::run(&run.doc, &opts);
        assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
    }
}

/// **A part taken out below a family, and put back**, keeps the selection
/// of an edge past a cut of the family, and of one stretch of an edge that
/// the cut divided. The family is over a body of this document's, over an
/// instance's copy, over a piece picked out of one, and over a family. Red
/// where the split or the inline respells what a family holds otherwise than
/// it spells the copy's own names.
#[test]
fn a_split_and_an_inline_below_a_family_keep_the_selections_above_it() {
    let mut store = PartStore::new();
    let (plain, _, stood) = stood_plate("under-plain");
    let plain = store.insert(producing(plain, stood), Tol::witness());
    let (doc, _, near) = stood_plate("under-assembly");
    let (doc, far) = block(doc, (30.0, 31.0), (0.0, 1.0), 1.0);
    let (doc, far) = fixture::insert(doc, fixture::stood(far));
    let members = Bodies::spelled(vec![read(near), read(far)]);
    let (doc, both) = fixture::insert(doc, Node::Assemble { members });
    let near = doc.output(near, 0).unwrap();
    let pieces = store.insert(producing(doc, both), Tol::witness());

    for over in ["a body", "a copy", "a pick", "a family"] {
        let empty = || ProfileDoc::empty_derived("family-from-under", Tol::witness());
        // What the family is over, and what goes into the part with it.
        let (doc, source, mut went) = match over {
            "a copy" | "a pick" => {
                let part = if over == "a copy" { plain } else { pieces };
                let (doc, copy) = fixture::insert(empty(), fixture::mated_instance(part));
                (doc, copy, BTreeSet::from([copy]))
            }
            _ => {
                let (doc, plate, stood) = stood_plate("family-from-under");
                (doc, stood, BTreeSet::from([stood, plate]))
            }
        };
        let (doc, i, mut family) = fixture::linear(doc, source, [0.0, 1.0, 0.0], 20.0, 2);
        let mut doc = doc;
        if over == "a pick" {
            let pick = Operand::pick(Operand::Node(source), vec![near]);
            let re_point = DocEdit::SetParam {
                node: family,
                slot: SlotId::Operand(OperandSlot::Source),
                value: SlotValue::from(Operand::source(BodyRead::plain(pick))),
                fresh: Vec::new(),
            };
            doc = doc.apply(&re_point, Tol::witness()).expect("applies").doc;
        } else if over == "a family" {
            let (next, j) = fixture::index_of(doc, "j", editor_core::Formula::count(2), Some(i));
            let along = fixture::slides_along(j, [0.0, 1.0, 0.0], 50.0);
            (doc, family) = fixture::family_of_members(next, family, along);
        }
        let members = Bodies::Spelled(vec![editor_core::Spell::all(read(family))]);
        let (doc, all) = fixture::insert(doc, Node::Assemble { members });
        let (doc, other) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
        let (doc, space) = fixture::insert(doc, fixture::stood(other));
        let mut run = Run {
            doc,
            plate: source,
            space,
            end: all,
        };
        let slot = run.bar((5.0, 6.0), (-1.0, 1.0));
        let cut = run.cut(&[slot]);
        let ev = fixture::run(&run.doc, &with_resolver(store.clone()));
        let stretches = named_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
        assert_eq!(
            stretches.len(),
            2,
            "the premise, over {over}: {stretches:?}"
        );
        let back = one_on(&ev, cut, EntityKind::Edge, TOP_BACK);
        let fillets = [&stretches[0], &back].map(|edge| {
            run.end = cut;
            run.fillet(edge)
        });
        let stand = |what: &str, doc: &ProfileDoc, store: &PartStore| {
            let ev = fixture::run(doc, &with_resolver(store.clone()));
            for fillet in fillets {
                let error = ev.node_error(fillet);
                assert!(ev.stand(fillet).is_ok(), "{what}, over {over}: {error:?}");
            }
        };
        stand("the premise", &run.doc, &store);
        let mut above: Vec<RecipeNodeId> = went.iter().copied().collect();
        while let Some(id) = above.pop() {
            for up in run.doc.upstream(id) {
                if went.insert(up) {
                    above.push(up);
                }
            }
        }
        let resolver = |store: &PartStore| {
            std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>
        };
        let out = editor_core::split(
            &run.doc,
            &went,
            editor_core::DocumentId::derive("family-from-under-part"),
            Tol::witness(),
            Some(&resolver(&store)),
            &editor_core::Stop::default(),
        )
        .unwrap_or_else(|refused| panic!("over {over}: {refused}"));
        let mut store = store.clone();
        store.insert(out.part.clone(), Tol::witness());
        stand("split", &out.remainder, &store);
        let back = editor_core::inline(
            &out.remainder,
            out.instance,
            &resolver(&store),
            Tol::witness(),
        )
        .unwrap_or_else(|refused| panic!("over {over}: {refused}"))
        .doc;
        stand("inlined", &back, &store);
    }
}

/// **An instance writes one mark on each name of its copy, however deep the
/// part is**: the names of a copy of a part in a part in a part are as many
/// as the innermost part's, each one level longer for each instance on the
/// way. A count of what is written, and so of the work.
#[test]
fn a_nested_parts_names_grow_by_one_mark_a_level() {
    let mut store = PartStore::new();
    let (inner, _, stood) = stood_plate("marks-inner");
    let own = names_at(&eval(&inner), stood).len();
    let mut part = store.insert(producing(inner, stood), Tol::witness());
    for depth in 1..=3 {
        let id = format!("marks-{depth}");
        let doc = ProfileDoc::empty_derived(&id, Tol::witness());
        let (doc, copy) = fixture::insert(doc, fixture::mated_instance(part));
        let ev = fixture::run(&doc, &with_resolver(store.clone()));
        let names = names_at(&ev, copy);
        assert_eq!(names.len(), own, "depth {depth}");
        for name in names.iter().filter(|n| n.kind != EntityKind::Body) {
            let marks =
                core::iter::successors(Some(name), |name| name.copied().map(|(_, of)| of.name()))
                    .count()
                    - 1;
            assert_eq!(marks, depth, "{name}");
        }
        part = store.insert(producing(doc, copy), Tol::witness());
    }
}

/// **A document saved before an instance marked its copy's names opens, and
/// refuses by name what it holds**: the fillet's edge is spelled as the part
/// spells it, whether this document minted that id or not. A repair at the
/// copy finds it. Red where the file does not open, where the fillet reads
/// this document's own plate, or where the repair is refused.
#[test]
fn a_document_saved_before_the_mark_opens_and_refuses_by_name() {
    for alike in [true, false] {
        let mut store = PartStore::new();
        let (part, _, theirs) = stood_plate("before-part");
        let part = store.insert(producing(part, theirs), Tol::witness());
        let opts = with_resolver(store);
        let host = match alike {
            true => stood_plate("before-host").0,
            false => ProfileDoc::empty_derived("before-host", Tol::witness()),
        };
        let (doc, copy) = fixture::insert(host, fixture::mated_instance(part));
        let mut run = Run {
            doc,
            plate: copy,
            space: copy,
            end: copy,
        };
        let ev = fixture::run(&run.doc, &opts);
        let edge = one_on(&ev, copy, EntityKind::Edge, TOP_FRONT);
        let bare = in_the_part(copy, &edge).expect("marked");
        assert_eq!(run.doc.node(bare.node).is_some(), alike, "the premise");
        let fillet = run.fillet(&edge);

        let text = editor_core::persist::save(&run.doc, Tol::witness()).expect("saves");
        // The mark's own older word is vocabulary that this build lacks.
        let worded = text.replace("\"OfPart\"", "\"Copy\"");
        assert_ne!(worded, text, "the premise: a mark is saved");
        assert!(editor_core::persist::load(&worded, Tol::witness()).is_err());
        let (header, body) = text.split_once('\n').expect("a header line");
        let mut body: serde_json::Value = serde_json::from_str(body).unwrap();
        let [new, old] = [&edge, &bare].map(|n| serde_json::to_value(n).unwrap());
        assert_eq!(replaced(&mut body, &new, &old), 1, "the one selection");
        let text = format!(
            "{header}\n{}\n",
            serde_json::to_string_pretty(&body).unwrap()
        );
        run.doc = editor_core::persist::load(&text, Tol::witness()).expect("opens");

        let ev = fixture::run(&run.doc, &opts);
        assert!(ev.stand(copy).is_ok(), "{:?}", ev.node_error(copy));
        let refused = ev.node_error(fillet).expect("the old spelling refuses");
        let says = refused.kind.to_string();
        let unmarked = says.contains("the name does not say that it is on");
        assert!(matches!(refused.kind, NodeErrorKind::SelectResolve { .. }));
        assert_eq!(unmarked, !alike, "{says}");
        let read = run.doc.output(copy, 0).unwrap();
        let ctx = RunCtx {
            doc: &run.doc,
            eval: &ev,
        };
        let Ok(Resolution::Failed(failed)) = resolve(ctx, read, &bare) else {
            panic!("the old spelling denotes nothing")
        };
        // This document's own plate has the name where it minted the id, so
        // that is whose it is taken for, and no other body's is offered.
        let marked = std::slice::from_ref(&edge);
        assert_eq!(failed.offers, if alike { &[] } else { marked });
        run.apply(&DocEdit::Rebind {
            body: run.doc.output(copy, 0),
            from: bare,
            to: edge,
        });
        let ev = fixture::run(&run.doc, &opts);
        assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
    }
}

/// `was` put as `now` wherever `v` holds it, and how often.
fn replaced(v: &mut serde_json::Value, was: &serde_json::Value, now: &serde_json::Value) -> usize {
    use serde_json::Value;
    if v == was {
        *v = now.clone();
        return 1;
    }
    match v {
        Value::Object(fields) => fields.values_mut().map(|v| replaced(v, was, now)).sum(),
        Value::Array(all) => all.iter_mut().map(|v| replaced(v, was, now)).sum(),
        _ => 0,
    }
}

/// **A piece picked two parts deep** has the mark of every instance on the
/// way to it, outermost first, and under them the name that its own part
/// gives it. Red where a mark is left out, or they are nested the other way.
#[test]
fn a_piece_picked_two_deep_has_every_mark_in_order() {
    let mut store = PartStore::new();
    let (inner, plate, stood) = stood_plate("deep-inner");
    let mut part = store.insert(producing(inner, stood), Tol::witness());
    // Each part an assembly of the part below it and a block.
    let mut way = Vec::new();
    for id in ["deep-near", "deep-far"] {
        let doc = ProfileDoc::empty_derived(id, Tol::witness());
        let (doc, copy) = fixture::insert(doc, fixture::mated_instance(part));
        let (doc, far) = block(doc, (30.0, 31.0), (0.0, 1.0), 1.0);
        let (doc, far) = fixture::insert(doc, fixture::stood(far));
        let members = Bodies::spelled(vec![read(copy), read(far)]);
        let (doc, both) = fixture::insert(doc, Node::Assemble { members });
        way.insert(0, (copy, doc.output(copy, 0).unwrap()));
        part = store.insert(producing(doc, both), Tol::witness());
    }
    let (host, _, space) = stood_plate("deep-host");
    let (doc, copy) = fixture::insert(host, fixture::mated_instance(part));
    let mut run = Run {
        doc,
        plate: copy,
        space,
        end: copy,
    };
    let path = way.iter().map(|&(_, read)| read).collect();
    let hole = run.tool(3.0, 2.0, 0.2);
    let cut = run.insert(Node::Subtract {
        from: BodyRead::plain(Operand::pick(Operand::Node(copy), path)),
        tool: Bodies::spelled(vec![read(hole)]),
    });
    let ev = fixture::run(&run.doc, &with_resolver(store));
    let mut name = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
    for want in [copy, way[0].0, way[1].0] {
        assert_eq!(name.node, want, "{name}");
        let [RoleSeg::OfPart(of)] = name.path.as_slice() else {
            panic!("a mark: {name}")
        };
        name = of.name().clone();
    }
    assert_eq!(name.node, plate, "{name}");
}

/// **An inline finds the marks inside a name**: the selected edge is a
/// seam, which cites the part's face under the copy's mark, and the part is
/// the plate's or one whose product is itself a copy of that. Red where a
/// cited name keeps the mark of the copy that went, or takes none of the
/// copy that came.
#[test]
fn an_inline_keeps_a_selection_that_cites_a_marked_name() {
    for nested in [false, true] {
        let mut store = PartStore::new();
        let (inner, _, stood) = stood_plate("cited-inner");
        let mut part = store.insert(producing(inner, stood), Tol::witness());
        if nested {
            let doc = ProfileDoc::empty_derived("cited-part", Tol::witness());
            let (doc, copy) = fixture::insert(doc, fixture::mated_instance(part));
            part = store.insert(producing(doc, copy), Tol::witness());
        }
        let opts = with_resolver(store.clone());
        let (host, _, space) = stood_plate("cited-host");
        let (doc, copy) = fixture::insert(host, fixture::mated_instance(part));
        let mut run = Run {
            doc,
            plate: copy,
            space,
            end: copy,
        };
        let bar = run.bar_from((3.0, 5.0), (-1.0, W + 1.0), 0.25);
        let cut = run.cut(&[bar]);
        let ev = fixture::run(&run.doc, &opts);
        let seam = one_on(&ev, cut, EntityKind::Edge, On([Some(3.0), None, Some(H)]));
        assert_eq!(seam.node, cut, "the premise: the cut made it");
        let front = one_on(&ev, cut, EntityKind::Edge, FRONT_LEFT);
        let first = run.fillet(&seam);
        run.end = cut;
        let second = run.fillet(&front);
        let resolver =
            std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>;
        let doc = editor_core::inline(&run.doc, copy, &resolver, Tol::witness())
            .unwrap()
            .doc;
        for (what, doc) in [("before", &run.doc), ("inlined", &doc)] {
            let ev = fixture::run(doc, &opts);
            for fillet in [first, second] {
                assert!(
                    ev.stand(fillet).is_ok(),
                    "nested {nested}, {what}: {:?}",
                    ev.node_error(fillet)
                );
            }
        }
    }
}

/// **A piece of a placed part's edge is qualified in this document's
/// terms**, by an operation that is older than the copy: the cut was made
/// over this document's plate, and then re-pointed to the copy. The inline
/// keeps the selection of the piece. Red where the qualifier is read as
/// the part's.
#[test]
fn a_piece_cut_by_an_operation_older_than_the_copy_keeps_its_selection() {
    let mut store = PartStore::new();
    let (inner, _, stood) = stood_plate("older-inner");
    let part = store.insert(producing(inner, stood), Tol::witness());
    let opts = with_resolver(store.clone());
    let (host, _, space) = stood_plate("older-host");
    let mut run = Run {
        doc: host,
        plate: space,
        space,
        end: space,
    };
    let slot = run.bar((5.0, 6.0), (-1.0, 1.0));
    let cut = run.cut(&[slot]);
    let copy = run.insert(fixture::mated_instance(part));
    run.repoint(cut, copy);
    let ev = fixture::run(&run.doc, &opts);
    let pieces = named_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
    assert_eq!(pieces.len(), 2, "the premise: {pieces:?}");
    let fillet = run.fillet(&pieces[0]);
    let ev = fixture::run(&run.doc, &opts);
    assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
    let resolver = std::sync::Arc::new(store) as std::sync::Arc<dyn editor_core::PartResolver>;
    let doc = editor_core::inline(&run.doc, copy, &resolver, Tol::witness())
        .unwrap_or_else(|e| panic!("{e:?}"))
        .doc;
    let ev = fixture::run(&doc, &opts);
    assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
}

/// **An assembly takes its part's new version**, with a hole put in early
/// and a bite out of the plate's end: a selection made at the copy
/// and one made past a cut of it both stand, on what is left of the edge.
#[test]
fn an_assembly_that_takes_the_parts_new_version_keeps_its_selections() {
    let mut run = Run::plate();
    let tool = run.tool(3.0, 2.0, 0.2);
    let first = run.cut(&[tool]);
    let stood = run.insert(fixture::stood(first));
    run.doc = producing(run.doc.clone(), stood);
    let old = run.doc.clone();
    let early = run.tool(9.0, 2.0, 0.2);
    run.cut_of(run.plate, &[early]);
    let bite = run.bar((-1.0, 1.0), (-1.0, W + 1.0));
    let bitten = run.cut(&[bite]);
    run.repoint(first, bitten);
    let mut store = PartStore::new();
    let old = store.insert(old, Tol::witness());

    let (host, _, space) = stood_plate("versions-host");
    let (doc, copy) = fixture::insert(host, fixture::mated_instance(old));
    let mut host = Run {
        doc,
        plate: copy,
        space,
        end: copy,
    };
    let ev = fixture::run(&host.doc, &with_resolver(store.clone()));
    let at_the_copy = one_on(&ev, copy, EntityKind::Edge, TOP_FRONT);
    let direct = host.fillet(&at_the_copy);
    let hole = host.tool(10.5, 2.0, 0.2);
    let cut = host.cut_of(copy, &[hole]);
    let ev = fixture::run(&host.doc, &with_resolver(store.clone()));
    let past_a_cut = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
    let above = host.fillet(&past_a_cut);

    let new = store.insert(run.doc.clone(), Tol::witness());
    host.apply(&DocEdit::UpdateReference {
        node: copy,
        new_pin: new.pin,
    });
    let ev = fixture::run(&host.doc, &with_resolver(store));
    for (at, name, fillet) in [(copy, &at_the_copy, direct), (cut, &past_a_cut, above)] {
        let now = denotes(&host, &ev, at, name).map(|p| span(&p));
        assert_eq!(now, Some((1.0, L)), "{name}");
        assert!(ev.stand(fillet).is_ok(), "{:?}", ev.node_error(fillet));
    }
}

/// **What a cut adds to the names does not grow with the chain below it**:
/// the names that the last of `n` cuts makes, and the levels of all that
/// its table holds. A cut that wrapped what it keeps would make every name
/// anew, each a level deeper than the cut before had it. This is a count of
/// what is written, and so stands for the work without a clock.
#[test]
fn a_cut_makes_as_many_names_at_a_chains_end_as_at_its_start() {
    fn levels(v: &serde_json::Value) -> usize {
        match v {
            serde_json::Value::Object(m) => {
                usize::from(m.contains_key("path")) + m.values().map(levels).sum::<usize>()
            }
            serde_json::Value::Array(a) => a.iter().map(levels).sum(),
            _ => 0,
        }
    }
    let (run, cuts) = Run::holes(8);
    let ev = eval(&run.doc);
    let held = |n: usize| names_at(&ev, cuts[n]);
    let weigh = |names: &BTreeSet<StableName>| {
        let each = names
            .iter()
            .map(|n| levels(&serde_json::to_value(n).unwrap()));
        each.sum::<usize>()
    };
    let added = |n: usize| {
        let (below, here) = (held(n - 1), held(n));
        (
            here.difference(&below).count(),
            weigh(&here) - weigh(&below),
        )
    };
    let at_the_start = added(1);
    assert!(at_the_start.0 > 0, "the premise: it makes a wall");
    for n in 2..cuts.len() {
        assert_eq!(added(n), at_the_start, "the cut of hole {n}");
    }
}

// ---- A piece of a placed part that is an assembly itself ----

/// Documents that hold a part `Q` of two copies of a part `P`, itself the
/// plate and a copy of a plain part, each beside the other in a `⊔`.
struct Assembled {
    store: PartStore,
    /// `P`, and `Q`.
    near: editor_core::DocRef,
    part: editor_core::DocRef,
    /// The reads of `Q`'s two pieces, each a copy of `P`.
    pieces: [VarId; 2],
}

/// `of` copied, `by` from where it stands, along the world's axes.
fn moved(doc: ProfileDoc, of: RecipeNodeId, by: P3) -> (ProfileDoc, RecipeNodeId) {
    use editor_core::{Coord, TargetAxis as A};
    let along = |(axis, d)| (Coord::slide(axis), len(d));
    fixture::copy_of(
        doc,
        of,
        [A::X, A::Y, A::Z].into_iter().zip(by).map(along).collect(),
    )
}

/// How far `Q`'s second piece stands from its first.
const APART: f64 = 20.0;

fn both(
    doc: ProfileDoc,
    first: RecipeNodeId,
    of: RecipeNodeId,
    by: P3,
) -> (ProfileDoc, [RecipeNodeId; 2], RecipeNodeId) {
    let (doc, moved) = moved(doc, of, by);
    let members = Bodies::spelled(vec![read(first), read(moved)]);
    let (doc, all) = fixture::insert(doc, Node::Assemble { members });
    (doc, [first, moved], all)
}

/// What `Q` is made of, in the document `id`, and the reads of its pieces.
fn assembled_in(
    id: &str,
    inner: editor_core::DocRef,
) -> (ProfileDoc, [RecipeNodeId; 2], RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(id, Tol::witness());
    let (doc, one) = fixture::insert(doc, fixture::mated_instance(inner));
    let (doc, two) = fixture::insert(doc, fixture::mated_instance(inner));
    both(doc, one, two, [0.0, APART, 0.0])
}

impl Assembled {
    fn new() -> Self {
        let mut store = PartStore::new();
        let (plain, _, stood) = stood_plate("assembled-plain");
        let plain = store.insert(producing(plain, stood), Tol::witness());
        let (doc, _, stood) = stood_plate("assembled-near");
        let (doc, copy) = fixture::insert(doc, fixture::mated_instance(plain));
        let (doc, _, all) = both(doc, stood, copy, [0.0, 0.0, 5.0]);
        let near = store.insert(producing(doc, all), Tol::witness());
        let (doc, copies, all) = assembled_in("assembled-far", near);
        let pieces = copies.map(|n| doc.output(n, 0).unwrap());
        let part = store.insert(producing(doc, all), Tol::witness());
        Self {
            store,
            near,
            part,
            pieces,
        }
    }

    /// A document with two copies of `Q`, the second moved, and a plate of
    /// its own. Its first edits are `Q`'s where `alike`, which gives the ids
    /// that the pieces' names are headed at to both.
    fn host(&self, alike: bool) -> (Run, [RecipeNodeId; 2]) {
        let doc = match alike {
            true => {
                let (doc, copies, _) = assembled_in("assembled-host", self.near);
                let ids = copies.map(|n| doc.output(n, 0).unwrap());
                assert_eq!(ids, self.pieces, "the premise: one id in both");
                doc
            }
            false => ProfileDoc::empty_derived("assembled-host", Tol::witness()),
        };
        let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
        let (doc, space) = fixture::insert(doc, fixture::stood(plate));
        let (doc, a) = fixture::insert(doc, fixture::mated_instance(self.part));
        let (doc, b) = fixture::insert(doc, fixture::mated_instance(self.part));
        let (doc, b) = moved(doc, b, [0.0, 0.0, 0.25]);
        let run = Run {
            doc,
            plate: a,
            space,
            end: a,
        };
        (run, [a, b])
    }

    fn opts(&self) -> EvalOptions {
        with_resolver(self.store.clone())
    }
}

/// What `v` has that this document could not have written: a name with no
/// mark that is headed at none of `doc`'s nodes or at an instance's, a mark
/// at another node, or a mark inside a path. What stands under a mark is a
/// part's, and is not looked at.
fn not_of(doc: &ProfileDoc, v: &serde_json::Value) -> Option<String> {
    use serde_json::Value;
    match v {
        Value::Object(name) if name.contains_key("path") => {
            let node: RecipeNodeId = serde_json::from_value(name["node"].clone()).unwrap();
            let path = name["path"].as_array().unwrap();
            let marked = path.first().is_some_and(|s| s.get("OfPart").is_some());
            let instance = match doc.node(node) {
                None => return Some(format!("a node of no operation here: {v}")),
                Some(at) => matches!(at, Node::InstantiatePart { .. }),
            };
            if instance != marked && name["kind"] != "Body" {
                return Some(format!("marked: {marked}, at an instance: {instance}: {v}"));
            }
            path[usize::from(marked)..].iter().find_map(|s| {
                let again = s.get("OfPart").is_some();
                again
                    .then(|| format!("a mark past the head: {v}"))
                    .or_else(|| not_of(doc, s))
            })
        }
        Value::Object(fields) => fields.values().find_map(|v| not_of(doc, v)),
        Value::Array(all) => all.iter().find_map(|v| not_of(doc, v)),
        _ => None,
    }
}

/// Whether `name` denotes an entity of `node`'s body.
fn resolves(run: &Run, ev: &Evaluation<f64>, node: RecipeNodeId, name: &StableName) -> bool {
    let ctx = RunCtx {
        doc: &run.doc,
        eval: ev,
    };
    let at = resolve(ctx, out(&run.doc, node), name).expect("a body's read");
    matches!(at, Resolution::Resolved(_))
}

/// The names of `node`'s table that hold a mark, anywhere in them, each
/// resolving there and spelled as `doc` can spell it.
fn marked_names(run: &Run, ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<StableName> {
    let mut marked = Vec::new();
    for name in names_at(ev, node) {
        let wire = serde_json::to_value(&name).unwrap();
        assert_eq!(not_of(&run.doc, &wire), None);
        if name.kind == EntityKind::Body {
            continue;
        }
        assert!(resolves(run, ev, node, &name), "{name}");
        if wire.to_string().contains("OfPart") {
            marked.push(name);
        }
    }
    marked
}

/// **A piece that is itself an assembly says which copy it is of, past what
/// is made of it**: `Q`'s first piece is picked out of one of two copies of
/// `Q` and cut, as it is and placed again. Every name past the cut is one
/// this document can write and that resolves there, and none of them denotes
/// anything once the cut is of the other copy's piece, or of the twin piece.
/// Asked also where this document's first edits are `Q`'s, and so have the
/// ids that `Q` gives the pieces of the piece. Red where what the piece
/// holds is handed on without the marks that its own names have.
#[test]
fn a_picked_assembly_says_which_copy_it_is_of() {
    let q = Assembled::new();
    let opts = q.opts();
    for (alike, placed) in [(false, false), (false, true), (true, false), (true, true)] {
        let (mut run, [a, b]) = q.host(alike);
        let hole = run.tool(3.0, 2.0, 0.2);
        let piece = |of, which| Operand::pick(Operand::Node(of), vec![which]);
        let [near, twin] = q.pieces;
        let from = match placed {
            true => Operand::Node(run.insert(fixture::stood(BodyRead::plain(piece(a, near))))),
            false => piece(a, near),
        };
        let cut = run.insert(Node::Subtract {
            from: BodyRead::plain(from.clone()),
            tool: Bodies::spelled(vec![read(hole)]),
        });
        let ev = fixture::run(&run.doc, &opts);
        let names = marked_names(&run, &ev, cut);
        assert!(names.len() >= 50, "{}", names.len());
        let (at, slot) = match &from {
            Operand::Node(at) => (*at, OperandSlot::Source),
            _ => (cut, OperandSlot::From),
        };
        for to in [piece(b, near), piece(a, twin)] {
            let mut run = run.clone();
            run.apply(&DocEdit::SetParam {
                node: at,
                slot: SlotId::Operand(slot),
                value: match placed {
                    true => SlotValue::from(Operand::source(BodyRead::plain(to))),
                    false => SlotValue::from(to),
                },
                fresh: Vec::new(),
            });
            let ev = fixture::run(&run.doc, &opts);
            assert!(ev.stand(cut).is_ok(), "{:?}", ev.node_error(cut));
            for name in &names {
                let carried = resolves(&run, &ev, cut, name);
                assert!(!carried, "alike {alike}, placed {placed}: {name}");
            }
        }
    }
}

/// **A split below a cut of a picked assembly keeps what is selected past
/// it**: the copy of `Q` and the placement of its piece go into a part, whose
/// product is then that placement, and every name past the cut that a paint
/// holds still denotes what it did. Put back, too. Red where the part's
/// product hands on what the piece holds without the marks of its names.
#[test]
fn a_split_below_a_picked_assembly_keeps_the_paint_past_it() {
    let q = Assembled::new();
    let (mut run, [a, _]) = q.host(false);
    let hole = run.tool(3.0, 2.0, 0.2);
    let piece = Operand::pick(Operand::Node(a), vec![q.pieces[0]]);
    let stood = run.insert(fixture::stood(BodyRead::plain(piece)));
    let cut = run.insert(Node::Subtract {
        from: read(stood),
        tool: Bodies::spelled(vec![read(hole)]),
    });
    let body = out(&run.doc, cut);
    let faces: Vec<StableName> = marked_names(&run, &fixture::run(&run.doc, &q.opts()), cut)
        .into_iter()
        .filter(|name| name.kind == EntityKind::Face)
        .collect();
    assert!(faces.len() >= 12, "{}", faces.len());
    // A colour for each, to know it by when its name is another.
    let colours: Vec<_> = (1u8..)
        .zip(&faces)
        .map(|(i, name)| (name.clone(), Attr::Color(Rgba8::opaque(i, 2, 3))))
        .collect();
    for (name, attr) in &colours {
        run.apply(&DocEdit::SetAppearance {
            body,
            name: name.clone(),
            attr: attr.clone(),
        });
    }
    let painted = |doc: &ProfileDoc, store: &PartStore| {
        let ev = fixture::run(doc, &with_resolver(store.clone()));
        let run = Run {
            doc: doc.clone(),
            ..run.clone()
        };
        assert!(ev.stand(cut).is_ok(), "{:?}", ev.node_error(cut));
        // Where each colour is.
        let lies = |(key, look): (&editor_core::appearance::AppearanceKey, _)| {
            let pts = denotes(&run, &ev, cut, &key.name).expect("a painted face");
            (format!("{look:?}"), sorted(&pts))
        };
        doc.appearance()
            .iter()
            .map(lies)
            .collect::<BTreeMap<_, _>>()
    };
    let before = painted(&run.doc, &q.store);
    assert_eq!(before.len(), faces.len());
    let resolver = |store: &PartStore| {
        std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>
    };
    let split = editor_core::split(
        &run.doc,
        &BTreeSet::from([a, stood]),
        editor_core::DocumentId::derive("assembled-under"),
        Tol::witness(),
        Some(&resolver(&q.store)),
        &editor_core::Stop::default(),
    )
    .unwrap_or_else(|refused| panic!("{refused}"));
    let mut store = q.store.clone();
    store.insert(split.part.clone(), Tol::witness());
    assert_eq!(painted(&split.remainder, &store), before);
    let back = editor_core::inline(
        &split.remainder,
        split.instance,
        &resolver(&store),
        Tol::witness(),
    )
    .unwrap_or_else(|refused| panic!("{refused}"));
    assert_eq!(painted(&back.doc, &store), before);
}

/// **Every name past a cut of a placed part has the instance's mark,
/// whatever the part's product is that holds pieces**: a `⊔`, a `⊔` that the
/// part cut, and a piece that is an assembly, as its pick reads it and
/// placed. Each stands here twice. What the cut keeps has the name that the
/// copy gives it, and no name of the one cut is a name of the other. Red
/// where a product hands on its pieces with fewer marks than its own names
/// have, or a cut leaves out those of what it is of.
#[test]
fn a_cut_of_a_placed_part_marks_what_each_piece_holds() {
    let q = Assembled::new();
    let mut store = q.store.clone();
    let products = ["a `⊔`", "a cut `⊔`", "a pick", "a placed pick"].map(|what| {
        let id = format!("assembled-product, {what}");
        let doc = ProfileDoc::empty_derived(&id, Tol::witness());
        let mut run = match what {
            "a `⊔`" => return (what, q.near),
            "a cut `⊔`" => {
                let (doc, _, stood) = stood_plate(&id);
                let (doc, copy) = fixture::insert(doc, fixture::stood(stood));
                let (doc, _, all) = both(doc, stood, copy, [0.0, 0.0, 5.0]);
                Run {
                    doc,
                    plate: stood,
                    space: stood,
                    end: all,
                }
            }
            _ => {
                let (doc, copy) = fixture::insert(doc, fixture::mated_instance(q.part));
                Run {
                    doc,
                    plate: copy,
                    space: copy,
                    end: copy,
                }
            }
        };
        let pick = Operand::pick(Operand::Node(run.end), vec![q.pieces[0]]);
        let product = match what {
            "a cut `⊔`" => {
                let hole = run.tool(5.0, 2.0, 0.2);
                Operand::Node(run.cut(&[hole]))
            }
            "a pick" => pick,
            _ => Operand::Node(run.insert(fixture::stood(BodyRead::plain(pick)))),
        };
        run.apply(&DocEdit::SetProduct {
            product: Some(product),
        });
        (what, store.insert(run.doc, Tol::witness()))
    });
    let opts = with_resolver(store);
    for (what, part) in products {
        let (doc, _, space) = stood_plate("assembled-two");
        let (doc, a) = fixture::insert(doc, fixture::mated_instance(part));
        let (doc, b) = fixture::insert(doc, fixture::mated_instance(part));
        let mut run = Run {
            doc,
            plate: a,
            space,
            end: a,
        };
        let cuts = [a, b].map(|of| {
            let hole = run.tool(3.0, 2.0, 0.2);
            run.cut_of(of, &[hole])
        });
        let ev = fixture::run(&run.doc, &opts);
        // What a cut keeps of a copy has the name that the copy gives it, with
        // every mark inside the part too.
        for (of, cut) in [(a, cuts[0]), (b, cuts[1])] {
            let held = names_at(&ev, of);
            let kept = |n: &&StableName| n.node == of && n.path.len() == 1;
            let kept: Vec<_> = names_at(&ev, cut)
                .into_iter()
                .filter(|n| kept(&n))
                .collect();
            assert!(kept.len() >= 40, "{what}: {}", kept.len());
            for name in &kept {
                assert!(held.contains(name), "{what}: {name}");
            }
        }
        let [one, two] =
            cuts.map(|cut| -> BTreeSet<_> { marked_names(&run, &ev, cut).into_iter().collect() });
        assert!(one.len() >= 50, "{what}: {}", one.len());
        let shared: Vec<_> = one.intersection(&two).collect();
        assert!(shared.is_empty(), "{what}: {shared:?}");
    }
}

/// `v` with every mark in it taken off: as a part spells its own names, and
/// so as a document saved before the mark holds them.
fn unmark(v: &mut serde_json::Value) {
    use serde_json::Value;
    if let Some(of) = v.pointer("/path/0/OfPart").cloned() {
        let tail = v["path"].as_array().unwrap()[1..].to_vec();
        *v = of;
        v["path"].as_array_mut().unwrap().extend(tail);
        return unmark(v);
    }
    match v {
        Value::Object(fields) => fields.values_mut().for_each(unmark),
        Value::Array(all) => all.iter_mut().for_each(unmark),
        _ => {}
    }
}

/// **A name that leaves the marks out is told so wherever the copy's names
/// went on to, and offered the name that has them**: at a copy of a part
/// that holds a part, at a placement of it, in an assembly and a union with
/// a body of this document's, and past a cut. Red where the question is
/// asked of the instance's own body alone, or of one mark.
#[test]
fn a_name_without_its_marks_is_told_so_wherever_it_went() {
    let q = Assembled::new();
    let doc = ProfileDoc::empty_derived("told-host", Tol::witness());
    let (doc, own) = block(doc, (30.0, 31.0), (0.0, 1.0), 1.0);
    let (doc, own) = fixture::insert(doc, fixture::stood(own));
    let (doc, copy) = fixture::insert(doc, fixture::mated_instance(q.near));
    let mut run = Run {
        doc,
        plate: copy,
        space: own,
        end: copy,
    };
    let placed = run.insert(fixture::stood(copy));
    let members = || Bodies::spelled(vec![read(copy), read(own)]);
    let all = run.insert(Node::Assemble { members: members() });
    let one = run.insert(Node::Union { members: members() });
    let hole = run.tool(3.0, 2.0, 0.2);
    let cut = run.cut_of(copy, &[hole]);
    let ev = fixture::run(&run.doc, &q.opts());
    for (what, node) in [
        ("the instance", copy),
        ("a placement", placed),
        ("an assembly", all),
        ("a union", one),
        ("a cut", cut),
    ] {
        let mut asked = 0;
        for name in marked_names(&run, &ev, node) {
            let mut bare = serde_json::to_value(&name).unwrap();
            unmark(&mut bare);
            let bare: StableName = serde_json::from_value(bare).expect("a name");
            let ctx = RunCtx {
                doc: &run.doc,
                eval: &ev,
            };
            let Ok(Resolution::Failed(failed)) = resolve(ctx, out(&run.doc, node), &bare) else {
                panic!("at {what}, {bare} denotes nothing")
            };
            let unmarked = matches!(
                &failed.error,
                ResolveError::Vanished {
                    diagnosis: Diagnosis::RecipeEdit {
                        edit: RecipeEditRef::Unmarked { instance }
                    },
                    ..
                } if *instance == copy
            );
            assert!(unmarked, "at {what}, {bare}: {:?}", failed.error);
            assert_eq!(failed.offers, [name], "at {what}");
            asked += 1;
        }
        assert!(asked >= 50, "at {what}: {asked}");
    }
}

/// **A name of this document's own is never taken for a part's without its
/// mark**: an edge of the plate is selected at a placement of it, which is
/// then of a copy of a part that minted the same id. The selection refuses,
/// says nothing of a mark, and is offered no edge of the copy. Red where the
/// question does not ask whose id it is.
#[test]
fn a_name_of_this_documents_is_not_told_that_it_lacks_a_mark() {
    let (mut run, own, opts, _) = placed();
    let stood = run.insert(fixture::stood(own));
    let edge = one_on(&eval_with(&run, &opts), stood, EntityKind::Edge, TOP_FRONT);
    assert_eq!(edge.node, own);
    run.end = stood;
    let fillet = run.fillet(&edge);
    run.apply(&DocEdit::SetParam {
        node: stood,
        slot: SlotId::Operand(OperandSlot::Source),
        value: SlotValue::from(Operand::source(read(run.plate))),
        fresh: Vec::new(),
    });
    let ev = eval_with(&run, &opts);
    one_on(&ev, stood, EntityKind::Edge, TOP_FRONT);
    let ctx = RunCtx {
        doc: &run.doc,
        eval: &ev,
    };
    let Ok(Resolution::Failed(failed)) = resolve(ctx, out(&run.doc, stood), &edge) else {
        panic!("the plate is not here any more")
    };
    assert!(failed.offers.is_empty(), "{:?}", failed.offers);
    for said in [
        failed.error.to_string(),
        ev.node_error(fillet).expect("refuses").kind.to_string(),
    ] {
        assert!(!said.contains("does not say that it is on"), "{said}");
    }
}

fn eval_with(run: &Run, opts: &EvalOptions) -> Evaluation<f64> {
    fixture::run(&run.doc, opts)
}

/// **A pick two parts deep outlives an inline and a split**: its second step
/// is in the ids of the inner part, which the part between minted too, for
/// its own plate. An instance is inlined that a piece is picked out of, and
/// a placement of an assembly, picked out of alike, is split into a part of
/// its own. A cut and a family read the pick, and each has the faces that it
/// had, where they were. Red where the second step is carried as the
/// document's own.
#[test]
fn a_pick_two_parts_deep_is_carried_as_it_is_spelled() {
    let q = Assembled::new();
    let mut store = q.store.clone();
    // The plate first, as `P` has it, then a copy of `P` beside it.
    let around = |id: &str| {
        let (doc, _, stood) = stood_plate(id);
        let (doc, copy) = fixture::insert(doc, fixture::mated_instance(q.near));
        let (doc, [stood, far], all) = both(doc, stood, copy, [0.0, APART, 0.0]);
        let path = [far, stood].map(|n| doc.output(n, 0).unwrap());
        (doc, all, path)
    };
    let (part, all, path) = around("deep-pick-part");
    let part = store.insert(producing(part, all), Tol::witness());
    for (inlined, over_family) in [(true, false), (true, true), (false, false), (false, true)] {
        let (doc, copy) = match inlined {
            true => {
                let doc = ProfileDoc::empty_derived("deep-pick-host", Tol::witness());
                fixture::insert(doc, fixture::mated_instance(part))
            }
            false => {
                let (doc, all, _) = around("deep-pick-host");
                fixture::insert(doc, fixture::stood(all))
            }
        };
        let (doc, own) = block(doc, (30.0, 31.0), (0.0, 1.0), 1.0);
        let (doc, space) = fixture::insert(doc, fixture::stood(own));
        let mut run = Run {
            doc,
            plate: copy,
            space,
            end: copy,
        };
        let pick = Operand::pick(Operand::Node(copy), path.to_vec());
        let end = if over_family {
            let (doc, _, family) =
                fixture::linear(run.doc.clone(), space, [1.0, 0.0, 0.0], 50.0, 2);
            run.doc = doc;
            run.apply(&DocEdit::SetParam {
                node: family,
                slot: SlotId::Operand(OperandSlot::Source),
                value: SlotValue::from(Operand::source(BodyRead::plain(pick))),
                fresh: Vec::new(),
            });
            let (doc, member) = fixture::member(run.doc.clone(), family, 1);
            run.doc = doc;
            member
        } else {
            let hole = run.tool(3.0, 2.0, 0.2);
            run.insert(Node::Subtract {
                from: BodyRead::plain(pick),
                tool: Bodies::spelled(vec![read(hole)]),
            })
        };
        let what = format!("inlined {inlined}, over a family {over_family}");
        let faces = |ev: &Evaluation<f64>| {
            assert!(ev.stand(end).is_ok(), "{what}: {:?}", ev.node_error(end));
            let table = ev.table_at(end).expect("a table");
            let at = |(name, entry): (&StableName, &Entry)| match entry {
                Entry::Unique(e) if name.kind == EntityKind::Face => {
                    Some(sorted(&points(ev, end, e.key).expect("a face")))
                }
                _ => None,
            };
            table.iter().filter_map(at).collect::<BTreeSet<_>>()
        };
        let before = faces(&eval_with(&run, &with_resolver(store.clone())));
        assert!(before.len() >= 6, "{what}");
        let resolver =
            std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>;
        let mut store = store.clone();
        let doc = if inlined {
            editor_core::inline(&run.doc, copy, &resolver, Tol::witness())
                .unwrap_or_else(|refused| panic!("{what}: {refused}"))
                .doc
        } else {
            let mut went = BTreeSet::from([copy]);
            let mut above = vec![copy];
            while let Some(id) = above.pop() {
                above.extend(
                    run.doc
                        .upstream(id)
                        .into_iter()
                        .filter(|&up| went.insert(up)),
                );
            }
            let split = editor_core::split(
                &run.doc,
                &went,
                editor_core::DocumentId::derive("deep-pick-split"),
                Tol::witness(),
                Some(&resolver),
                &editor_core::Stop::default(),
            )
            .unwrap_or_else(|refused| panic!("{what}: {refused}"));
            store.insert(split.part, Tol::witness());
            split.remainder
        };
        assert_eq!(faces(&fixture::run(&doc, &with_resolver(store))), before);
    }
}

/// **A path that enters a part past its first step is walked as far as it is
/// this document's**: a piece `[t, x]`, where `t` is an instance in a list and
/// `x` a piece of its part, is placed, and picked out of again. The edit goes
/// in, and a split of all below the last pick carries it, where this document
/// has minted the part's ids for a list of its own too, and where that list
/// goes along. Red where the last step of a pick is taken for the document's
/// own because the pick's body is, or is carried by its id alone.
#[test]
fn a_pick_out_of_a_pick_that_enters_a_part_is_carried() {
    // `x`, a placed list of two boxes, beside a box.
    let q = |id: &str| {
        let (doc, _, one) = stood_plate(id);
        let far = |doc, x| {
            let (doc, far) = block(doc, (x, x + 1.0), (0.0, 1.0), 1.0);
            fixture::insert(doc, fixture::stood(far))
        };
        let list = |doc, members: [RecipeNodeId; 2]| {
            let members = Bodies::spelled(members.map(read).to_vec());
            fixture::insert(doc, Node::Assemble { members })
        };
        let (doc, two) = far(doc, 20.0);
        let (doc, inner) = list(doc, [one, two]);
        let (doc, x) = fixture::insert(doc, fixture::stood(inner));
        let (doc, box_) = far(doc, 40.0);
        let (doc, all) = list(doc, [x, box_]);
        let reads = [x, one].map(|n| doc.output(n, 0).unwrap());
        (doc, all, reads)
    };
    let mut store = PartStore::new();
    let (part, all, [x, one]) = q("entered-part");
    let part = store.insert(producing(part, all), Tol::witness());
    for (alike, along) in [(false, false), (true, false), (true, true)] {
        let doc = if alike {
            let (doc, _, ids) = q("entered-host");
            assert_eq!(ids, [x, one], "the premise: one id in both");
            doc
        } else {
            ProfileDoc::empty_derived("entered-host", Tol::witness())
        };
        let (doc, t) = fixture::insert(doc, fixture::mated_instance(part));
        let (doc, own) = block(doc, (90.0, 91.0), (0.0, 1.0), 1.0);
        let (doc, own) = fixture::insert(doc, fixture::stood(own));
        let members = Bodies::spelled(vec![read(t), read(own)]);
        let (doc, list) = fixture::insert(doc, Node::Assemble { members });
        let (doc, copy) = fixture::insert(doc, fixture::stood(list));
        let path = vec![doc.output(t, 0).unwrap(), x];
        let piece = BodyRead::plain(Operand::pick(Operand::Node(copy), path));
        let (doc, placed) = fixture::insert(doc, fixture::stood(piece));
        let last = BodyRead::plain(Operand::pick(Operand::Node(placed), vec![one]));
        let (doc, end) = fixture::insert(doc, fixture::stood(last));
        let ev = fixture::run(&doc, &with_resolver(store.clone()));
        assert!(
            ev.stand(end).is_ok(),
            "{alike}, {along}: {:?}",
            ev.node_error(end)
        );
        let faces = names_at(&ev, end).len();
        // The host's own list, whose reads the part's have the ids of.
        let own = doc.operation_of(x).filter(|_| along);
        let mut above: Vec<_> = own.into_iter().chain([placed]).collect();
        let mut below: BTreeSet<_> = above.iter().copied().collect();
        while let Some(id) = above.pop() {
            above.extend(doc.upstream(id).into_iter().filter(|&up| below.insert(up)));
        }
        let resolver =
            std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>;
        let split = editor_core::split(
            &doc,
            &below,
            editor_core::DocumentId::derive("entered-split"),
            Tol::witness(),
            Some(&resolver),
            &editor_core::Stop::default(),
        )
        .unwrap_or_else(|refused| panic!("{alike}, {along}: {refused}"));
        let mut store = store.clone();
        store.insert(split.part, Tol::witness());
        let ev = fixture::run(&split.remainder, &with_resolver(store));
        assert!(
            ev.stand(end).is_ok(),
            "{alike}, {along}: {:?}",
            ev.node_error(end)
        );
        assert_eq!(names_at(&ev, end).len(), faces, "{alike}, {along}");
    }
}

/// **An edge that the part shortened is told so too**: the copy's table has
/// no row of the name, and denotes it as what is left of the edge. Asked at
/// the instance and at a placement of it. Red where the rows alone are asked.
#[test]
fn a_shortened_edges_name_without_its_mark_is_told_so() {
    let mut part = Run::plate();
    let whole = names_at(&eval(&part.doc), part.plate);
    let corner = part.bar((10.0, L + 1.0), (-1.0, 1.0));
    let cut = part.cut(&[corner]);
    let stood = part.insert(fixture::stood(cut));
    let mut store = PartStore::new();
    let kept = store.insert(producing(part.doc.clone(), stood), Tol::witness());
    let doc = ProfileDoc::empty_derived("shortened-host", Tol::witness());
    let (doc, copy) = fixture::insert(doc, fixture::mated_instance(kept));
    let (doc, placed) = fixture::insert(doc, fixture::stood(copy));
    let ev = fixture::run(&doc, &with_resolver(store));
    let ctx = RunCtx {
        doc: &doc,
        eval: &ev,
    };
    for node in [copy, placed] {
        let table = ev.table_at(node).expect("a table");
        let mut asked = 0;
        for bare in &whole {
            let marked = fixture::marked(copy, bare.clone());
            if table.lookup(&marked).is_some() || table.denotes(&marked).is_none() {
                continue;
            }
            let Ok(Resolution::Failed(failed)) = resolve(ctx, out(&doc, node), bare) else {
                panic!("{bare} denotes nothing")
            };
            assert_eq!(failed.offers, [marked]);
            asked += 1;
        }
        assert_eq!(asked, 4, "the premise: two edges of each large face");
    }
}

/// **The rim of a placed part, opened where an outline crosses the hollow's,
/// is made of marked names**: its faces and corners are named for the edges
/// that bound them, each of them the copy's. Two copies share none, and a
/// name that leaves the marks out is told so and offered the right one. Red
/// where a walk of a name passes over the edges that such a name holds.
#[test]
fn a_rim_named_for_its_edges_has_their_marks() {
    // A channel, whose floor two walls rise from.
    let outline = [
        (4.5, 1.5),
        (1.5, 1.5),
        (1.5, 4.0),
        (0.0, 4.0),
        (0.0, 0.0),
        (6.0, 0.0),
        (6.0, 4.0),
        (4.5, 4.0),
    ];
    let doc = ProfileDoc::empty_derived("rim-part", Tol::witness());
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon(outline).unwrap().into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, prism) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, stood) = fixture::insert(doc, fixture::stood(prism));
    let floor = fixture::fname(prism, fixture::wall(&doc, prism, 0));
    let mut store = PartStore::new();
    let part = store.insert(producing(doc, stood), Tol::witness());
    let doc = ProfileDoc::empty_derived("rim-host", Tol::witness());
    let (doc, a) = fixture::insert(doc, fixture::mated_instance(part));
    let (doc, b) = fixture::insert(doc, fixture::mated_instance(part));
    let mut run = Run {
        doc,
        plate: a,
        space: a,
        end: a,
    };
    let shells = [a, b].map(|copy| {
        let open = vec![fixture::marked(copy, floor.clone())];
        run.insert(Node::shell(copy, len(0.125), fixture::flat(open)))
    });
    let ev = fixture::run(&run.doc, &with_resolver(store));
    let rims = shells.map(|shell| -> BTreeSet<StableName> {
        let edged = |name: &StableName| {
            matches!(
                name.path[0],
                RoleSeg::RimStrip(_) | RoleSeg::RimCrossing { .. } | RoleSeg::WallEnd(_)
            )
        };
        let names = marked_names(&run, &ev, shell);
        names.into_iter().filter(edged).collect()
    });
    let has = |tag: fn(&RoleSeg) -> bool| rims[0].iter().any(|n| tag(&n.path[0]));
    assert!(
        has(|s| matches!(s, RoleSeg::RimCrossing { .. })),
        "{rims:?}"
    );
    assert!(
        has(|s| matches!(s, RoleSeg::RimStrip(_) | RoleSeg::WallEnd(_))),
        "{rims:?}"
    );
    assert!(rims[0].is_disjoint(&rims[1]));
    for (rim, shell) in rims.iter().zip(shells) {
        for name in rim {
            let mut bare = serde_json::to_value(name).unwrap();
            unmark(&mut bare);
            let bare: StableName = serde_json::from_value(bare).expect("a name");
            let ctx = RunCtx {
                doc: &run.doc,
                eval: &ev,
            };
            let Ok(Resolution::Failed(failed)) = resolve(ctx, out(&run.doc, shell), &bare) else {
                panic!("{bare} denotes nothing")
            };
            assert_eq!(failed.offers, std::slice::from_ref(name), "{bare}");
        }
    }
}
