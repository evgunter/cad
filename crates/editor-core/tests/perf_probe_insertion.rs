//! **PROBE (perf/probe-insertion), not a contract.** What a person has to
//! repair today after editing the middle of a chain of cuts, by
//! experiment. Run with
//! `cargo test -p editor-core --test all perf_probe_insertion -- --nocapture --test-threads=1`.
//!
//! The plate is 12 × 4 × 0.5 with ten round through-holes along `y = 2`,
//! each its own `Subtract`. A *repair* below is made by an oracle: the
//! entity on the same carrier in the same read's new table, named by an
//! explicit edit. So the counts are the least a person who picks right
//! every time can do. The viewer half is
//! `crates/viewer/tests/perf_probe_insertion.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::blocks::block;
use crate::fixture::{self, len};
use editor_core::{
    AttrKind, Bodies, BodyRead, CapEnd, DocEdit, EntityKind, Evaluation, LoopProgram, Node,
    NodeErrorKind, Operand, OperandSlot, ProfileDoc, ProfileProgram, RecipeNodeId, Recording,
    Resolution, RoleSeg, RunCtx, SlotId, SlotValue, StableName, StepArg, VarId,
    appearance::{AppearanceKey, Attr, Rgba8},
    names::{EntityKey, Entry},
    resolve::{ResolveError, rebind_suggestions, resolve_with_prior},
};
use geom_core::{Point3, Tol};

const L: f64 = 12.0;
const W: f64 = 4.0;
const H: f64 = 0.5;
const R: f64 = 0.1;

type Edit = DocEdit<ProfileProgram>;
type P3 = [f64; 3];

/// The document, a spoken label per node, and every edit counted.
#[derive(Clone)]
struct Bench {
    doc: ProfileDoc,
    label: BTreeMap<RecipeNodeId, String>,
    plate: RecipeNodeId,
    tools: Vec<RecipeNodeId>,
    profiles: Vec<RecipeNodeId>,
    cuts: Vec<RecipeNodeId>,
    edits: usize,
    /// The maintenance rows the edits reported, silent ones left out.
    maintenance: Vec<String>,
    log: Vec<String>,
}

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &Default::default())
}

fn last(doc: &ProfileDoc, node: RecipeNodeId) -> VarId {
    doc.read_of_node(node).expect("one output")
}

impl Bench {
    fn apply(&mut self, what: &str, edit: &Edit) -> Option<RecipeNodeId> {
        let applied = self
            .doc
            .apply(edit, Tol::witness())
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        self.edits += 1;
        self.log.push(what.to_owned());
        for row in fixture::without_anonymous(&applied.maintenance) {
            let said = format!("{row:?}");
            let arm = said.split([' ', '{']).next().unwrap().to_owned();
            self.maintenance.push(arm);
        }
        self.doc = applied.doc;
        applied.record.minted
    }

    fn insert(&mut self, name: &str, node: editor_core::AuthoredNode) -> RecipeNodeId {
        let id = self
            .apply(
                &format!("insert {name}"),
                &DocEdit::InsertNode {
                    node: Box::new(node),
                    fresh: Vec::new(),
                },
            )
            .expect("an insert mints");
        self.label.insert(id, name.to_owned());
        id
    }

    /// A round tool at `(x, y)`, standing in the plate's space.
    fn tool(&mut self, name: &str, x: f64, y: f64, r: f64) -> (RecipeNodeId, RecipeNodeId) {
        let profile = self.insert(
            &format!("profile {name}"),
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Circle {
                    centre: [len(x), len(y)],
                    radius: len(r),
                }],
                ids: Vec::new(),
                on: None,
            }),
        );
        let ext = self.insert(
            &format!("extrude {name}"),
            Node::Extrude {
                profile: profile.into(),
                distance: len(3.0),
            },
        );
        let (doc, placed) = fixture::slid(self.doc.clone(), self.plate, ext, [0.0, 0.0, -1.0]);
        self.doc = doc;
        self.edits += 1;
        self.log.push(format!("place {name}"));
        self.label.insert(placed, format!("tool {name}"));
        (profile, placed)
    }

    fn cut(&mut self, name: &str, from: RecipeNodeId, tool: RecipeNodeId) -> RecipeNodeId {
        self.insert(
            name,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(from)),
                tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(tool))]),
            },
        )
    }

    fn repoint(&mut self, cut: RecipeNodeId, from: RecipeNodeId) {
        let what = format!("{}.from = {}", self.label[&cut], self.label[&from]);
        self.apply(
            &what,
            &DocEdit::SetParam {
                node: cut,
                slot: SlotId::Operand(OperandSlot::From),
                value: SlotValue::Read(Operand::Node(from)),
                fresh: Vec::new(),
            },
        );
    }

    fn fillet(&mut self, name: &str, of: RecipeNodeId, edge: StableName) -> RecipeNodeId {
        self.insert(
            name,
            Node::Fillet {
                radius: len(R),
                selection: Operand::select(of, vec![edge]),
            },
        )
    }

    fn paint(&mut self, of: RecipeNodeId, name: StableName) {
        let body = last(&self.doc, of);
        self.apply(
            "paint",
            &DocEdit::SetAppearance {
                body,
                name,
                attr: Attr::Color(Rgba8::opaque(200, 30, 30)),
            },
        );
    }

    fn fresh_count(&mut self) {
        self.edits = 0;
        self.maintenance.clear();
        self.log.clear();
    }

    /// A variable by the node that outputs it.
    fn var(&self, v: VarId) -> String {
        self.doc
            .operation_of(v)
            .and_then(|n| self.label.get(&n).cloned())
            .unwrap_or_else(|| format!("{v:?}"))
    }

    /// A name written out along its derivation.
    fn short(&self, name: &StableName) -> String {
        let segs: Vec<String> = name
            .path
            .iter()
            .map(|seg| match seg {
                RoleSeg::From { read, of } => {
                    format!("From({} <- {})", self.var(*read), self.short(of))
                }
                other => {
                    let said = format!("{other:?}");
                    if said.len() > 90 {
                        format!(
                            "{}…[{} chars]",
                            said.chars().take(70).collect::<String>(),
                            said.len()
                        )
                    } else {
                        said
                    }
                }
            })
            .collect();
        format!(
            "{}:{}",
            self.label.get(&name.node).map_or("(gone)", String::as_str),
            segs.join("·")
        )
    }
}

/// The points an entity of `node`'s body holds, in its space.
fn points(ev: &Evaluation<f64>, node: RecipeNodeId, key: EntityKey) -> Option<Vec<P3>> {
    let body = fixture::in_space(ev.value(node)?.payload.one_body()??);
    let at = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z]
    };
    match key {
        EntityKey::Edge(e) => {
            // A hole's rim between its two crossings of a plate edge ends
            // on that edge's line and does not lie on it.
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

/// Where an entity the person means lies: `Some(c)` fixes a coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
struct On([Option<f64>; 3]);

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

/// The live names on `on`, of `kind`, in `node`'s table.
fn named_on(ev: &Evaluation<f64>, node: RecipeNodeId, kind: EntityKind, on: On) -> Vec<StableName> {
    let Some(table) = ev.table_at(node) else {
        return Vec::new();
    };
    table
        .iter()
        .filter(|(n, _)| n.kind == kind)
        .filter_map(|(n, entry)| match entry {
            Entry::Unique(r) => points(ev, node, r.key)
                .is_some_and(|pts| on.holds(&pts))
                .then(|| n.clone()),
            Entry::Tied(_) => None,
        })
        .collect()
}

fn one_on(ev: &Evaluation<f64>, node: RecipeNodeId, kind: EntityKind, on: On) -> StableName {
    let found = named_on(ev, node, kind, on);
    assert_eq!(found.len(), 1, "one {kind:?} on {on:?}");
    found.into_iter().next().unwrap()
}

const TOP_FRONT: On = On([None, Some(0.0), Some(H)]);
const TOP_BACK: On = On([None, Some(W), Some(H)]);
const BOTTOM_FRONT: On = On([None, Some(0.0), Some(0.0)]);
const BOTTOM_BACK: On = On([None, Some(W), Some(0.0)]);
const LEFT: On = On([Some(0.0), None, None]);
const RIGHT: On = On([Some(L), None, None]);

/// The plate and its ten cuts.
fn chain() -> Bench {
    chain_of(10)
}

fn chain_of(n: i32) -> Bench {
    let doc = ProfileDoc::empty_derived("perf-probe-insertion", Tol::witness());
    let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
    let mut b = Bench {
        doc,
        label: BTreeMap::from([(plate, "plate".to_owned())]),
        plate,
        tools: Vec::new(),
        profiles: Vec::new(),
        cuts: Vec::new(),
        edits: 0,
        maintenance: Vec::new(),
        log: Vec::new(),
    };
    let mut from = plate;
    for i in 1..=n {
        let (profile, tool) = b.tool(&format!("h{i}"), f64::from(i), 2.0, 0.2);
        from = b.cut(&format!("cut{i}"), from, tool);
        b.profiles.push(profile);
        b.tools.push(tool);
        b.cuts.push(from);
    }
    b
}

/// One held reference: what the person selected.
#[derive(Clone)]
struct Held {
    what: &'static str,
    /// The node reading the selection, or `None` for a paint.
    reader: Option<RecipeNodeId>,
    /// The node whose output it is read in.
    at: RecipeNodeId,
    kind: EntityKind,
    on: On,
}

/// One fillet and one paint on the last cut, one paint on the plate.
fn single() -> (Bench, Vec<Held>) {
    let mut b = chain();
    let c10 = b.cuts[9];
    let ev = eval(&b.doc);
    let edge = one_on(&ev, c10, EntityKind::Edge, TOP_FRONT);
    let base = one_on(&ev, b.plate, EntityKind::Face, LEFT);
    let far = one_on(&ev, c10, EntityKind::Face, LEFT);
    let f1 = b.fillet("fillet1", c10, edge);
    b.paint(b.plate, base);
    b.paint(c10, far);
    let held = vec![
        Held {
            what: "fillet1",
            reader: Some(f1),
            at: c10,
            kind: EntityKind::Edge,
            on: TOP_FRONT,
        },
        Held {
            what: "paint@plate",
            reader: None,
            at: b.plate,
            kind: EntityKind::Face,
            on: LEFT,
        },
        Held {
            what: "paint@cut10",
            reader: None,
            at: c10,
            kind: EntityKind::Face,
            on: LEFT,
        },
    ];
    b.fresh_count();
    (b, held)
}

/// One fillet selecting on the 5th cut's own output, and nothing else.
fn on_the_fifth() -> (Bench, Vec<Held>) {
    let mut b = chain();
    let c5 = b.cuts[4];
    let edge = one_on(&eval(&b.doc), c5, EntityKind::Edge, TOP_FRONT);
    let f = b.fillet("fillet@cut5", c5, edge);
    let held = vec![Held {
        what: "fillet@cut5",
        reader: Some(f),
        at: c5,
        kind: EntityKind::Edge,
        on: TOP_FRONT,
    }];
    b.fresh_count();
    (b, held)
}

/// Three fillets and two paints on the last cut; where `chained`, a
/// chamfer selecting on `fillet1`'s output and a fillet on that one's.
fn several(chained: bool) -> (Bench, Vec<Held>) {
    let mut b = chain();
    let c10 = b.cuts[9];
    let ev = eval(&b.doc);
    let mut held = Vec::new();
    for (what, on) in [
        ("fillet1", TOP_FRONT),
        ("fillet2", TOP_BACK),
        ("fillet3", BOTTOM_FRONT),
    ] {
        let edge = one_on(&ev, c10, EntityKind::Edge, on);
        let f = b.fillet(what, c10, edge);
        held.push(Held {
            what,
            reader: Some(f),
            at: c10,
            kind: EntityKind::Edge,
            on,
        });
    }
    for (what, on) in [("paintL@cut10", LEFT), ("paintR@cut10", RIGHT)] {
        let face = one_on(&ev, c10, EntityKind::Face, on);
        b.paint(c10, face);
        held.push(Held {
            what,
            reader: None,
            at: c10,
            kind: EntityKind::Face,
            on,
        });
    }
    if chained {
        let f1 = held[0].reader.unwrap();
        let ev = eval(&b.doc);
        let edge = one_on(&ev, f1, EntityKind::Edge, BOTTOM_BACK);
        let g1 = b.insert(
            "chamferA",
            Node::Chamfer {
                distance: len(R),
                selection: Operand::select(f1, vec![edge]),
            },
        );
        held.push(Held {
            what: "chamferA",
            reader: Some(g1),
            at: f1,
            kind: EntityKind::Edge,
            on: BOTTOM_BACK,
        });
        let ev = eval(&b.doc);
        let edge = one_on(&ev, g1, EntityKind::Edge, TOP_BACK);
        let g2 = b.fillet("filletB", g1, edge);
        held.push(Held {
            what: "filletB",
            reader: Some(g2),
            at: g1,
            kind: EntityKind::Edge,
            on: TOP_BACK,
        });
    }
    b.fresh_count();
    (b, held)
}

/// The names a held reference holds now.
fn names_of(b: &Bench, h: &Held) -> Vec<StableName> {
    match h.reader {
        Some(reader) => match b.doc.node(reader) {
            Some(Node::Fillet { selection, .. } | Node::Chamfer { selection, .. }) => b
                .doc
                .selection(*selection)
                .map_or(Vec::new(), |s| s.names.clone()),
            _ => Vec::new(),
        },
        None => b
            .doc
            .appearance()
            .keys()
            .filter(|k: &&AppearanceKey| Some(k.at) == b.doc.read_of_node(h.at))
            .map(|k| k.name.clone())
            // Paints on one body are told apart by what they name in the
            // start document; the caller asks by place.
            .collect(),
    }
}

/// The name of `h` before the edit.
fn before(ev0: &Evaluation<f64>, h: &Held) -> StableName {
    one_on(ev0, h.at, h.kind, h.on)
}

fn clip(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s.to_owned()
    }
}

/// What stands after an edit, said per held reference; answers how many
/// references are broken or waiting.
fn report(b: &Bench, b0: &Bench, ev0: &Evaluation<f64>, held: &[Held]) -> usize {
    let ev = eval(&b.doc);
    let mut broken = 0;
    for h in held {
        let old = before(ev0, h);
        let gone = b.doc.node(h.at).is_none() || h.reader.is_some_and(|r| b.doc.node(r).is_none());
        if gone {
            println!("  | {:<13} | DELETED WITH THE EDIT", h.what);
            broken += 1;
            continue;
        }
        let kept = names_of(b, h).contains(&old);
        // What the reference names now: the old name, or what an edit
        // (a splice's own rebind) wrote in its place.
        let held_name = if kept {
            old.clone()
        } else {
            names_of(b, h).into_iter().next().expect("a held name")
        };
        let site = last(&b.doc, h.at);
        let op = match h.reader {
            None => "-".to_owned(),
            Some(r) => match ev.stand(r) {
                Ok(_) => "BUILDS".to_owned(),
                Err(standing) => match fixture::own_failure(&ev, r).map(|e| &e.kind) {
                    Some(NodeErrorKind::SelectResolve { error, .. }) => {
                        format!("REFUSES SelectResolve({})", arm(error))
                    }
                    Some(other) => format!("REFUSES {}", clip(&format!("{other:?}"), 90)),
                    None => format!("NO VALUE {}", clip(&format!("{standing:?}"), 90)),
                },
            },
        };
        let right = named_on(&ev, h.at, h.kind, h.on);
        let answer = resolve_with_prior(
            RunCtx {
                doc: &b.doc,
                eval: &ev,
            },
            RunCtx {
                doc: &b0.doc,
                eval: ev0,
            },
            site,
            &held_name,
        );
        match answer {
            Ok(Resolution::Resolved(_)) => {
                println!(
                    "  | {:<13} | {op} | resolves{}{} | live pieces on its place: {}",
                    h.what,
                    if kept { "" } else { " (REWRITTEN by the edit)" },
                    if right.contains(&held_name) {
                        ", right entity"
                    } else {
                        ", NOT the entity meant"
                    },
                    right.len()
                );
            }
            Ok(Resolution::Failed(f)) => {
                broken += 1;
                let sugg = rebind_suggestions(&ev, &held_name);
                let rank = |list: &[StableName]| -> Vec<usize> {
                    right
                        .iter()
                        .filter_map(|r| list.iter().position(|o| o == r).map(|i| i + 1))
                        .collect()
                };
                println!(
                    "  | {:<13} | {op} | offers {} (right one at {:?}) | rebind_suggestions {} (right one at {:?}) | live pieces on its place: {}",
                    h.what,
                    f.offers.len(),
                    rank(&f.offers),
                    sugg.len(),
                    rank(&sugg),
                    right.len()
                );
                if let ResolveError::Vanished { diagnosis, .. } = &f.error {
                    println!(
                        "  |{:15}| diagnosis {}",
                        "",
                        clip(&format!("{diagnosis:?}"), 170)
                    );
                }
                println!(
                    "  |{:15}| said: {}",
                    "",
                    clip(&f.error.spoken(&b.doc, &ev).to_string(), 330)
                );
                for o in f.offers.iter().take(3) {
                    println!("  |{:15}| offer: {}", "", clip(&b.short(o), 160));
                }
            }
            Ok(Resolution::Indeterminate(i)) => {
                broken += 1;
                println!(
                    "  | {:<13} | {op} | INDETERMINATE {}",
                    h.what,
                    clip(&format!("{:?}", i.standing), 100)
                );
            }
            Err(refusal) => {
                broken += 1;
                println!(
                    "  | {:<13} | {op} | the resolve door refuses {refusal:?}",
                    h.what
                );
            }
        }
    }
    let losses: Vec<String> = ev
        .appearance
        .losses
        .iter()
        .map(|l| format!("{}@{}", clip(&format!("{:?}", l.cause), 40), b.var(l.body)))
        .collect();
    println!("  | evaluation's appearance losses: {losses:?}");
    broken
}

fn arm(e: &ResolveError) -> String {
    let s = format!("{e:?}");
    s.split([' ', '{', '(']).next().unwrap().to_owned()
}

/// **The repair rounds**: evaluate, repair every reference whose body
/// evaluated and that fails, evaluate again. Answers (edits, rounds).
fn repair(mut b: Bench, ev0: &Evaluation<f64>, held: &[Held]) -> (usize, usize, bool) {
    b.fresh_count();
    let mut rounds = 0;
    loop {
        let ev = eval(&b.doc);
        let mut wrote = Vec::new();
        let mut waiting = Vec::new();
        for h in held {
            if b.doc.node(h.at).is_none() || h.reader.is_some_and(|r| b.doc.node(r).is_none()) {
                continue;
            }
            let Some(table) = ev.table_at(h.at) else {
                waiting.push(h.what);
                continue;
            };
            let old = before(ev0, h);
            let names = names_of(&b, h);
            let stale: Option<StableName> = match h.reader {
                Some(_) => names.into_iter().find(|n| table.lookup(n).is_none()),
                None => names
                    .into_iter()
                    .find(|n| *n == old && table.lookup(n).is_none()),
            };
            let Some(stale) = stale else { continue };
            let right = named_on(&ev, h.at, h.kind, h.on);
            match (&right[..], h.reader) {
                ([to], reader) => {
                    let body = reader.map(|_| last(&b.doc, h.at));
                    b.apply(
                        "rebind",
                        &DocEdit::Rebind {
                            body,
                            from: stale,
                            to: to.clone(),
                        },
                    );
                    wrote.push(format!("{}: Rebind", h.what));
                }
                ([], _) => wrote.push(format!("{}: NOTHING LIVE THERE", h.what)),
                (several, Some(reader)) => {
                    b.apply(
                        "re-select",
                        &DocEdit::SetParam {
                            node: reader,
                            slot: SlotId::Operand(OperandSlot::Selection),
                            value: SlotValue::Read(Operand::select(h.at, several.to_vec())),
                            fresh: Vec::new(),
                        },
                    );
                    wrote.push(format!("{}: re-select {} pieces", h.what, several.len()));
                }
                (several, None) => {
                    let body = last(&b.doc, h.at);
                    b.apply(
                        "clear",
                        &DocEdit::ClearAppearance {
                            body,
                            name: stale,
                            kind: AttrKind::Color,
                        },
                    );
                    for to in several {
                        b.paint(h.at, to.clone());
                    }
                    wrote.push(format!("{}: clear and paint {}", h.what, several.len()));
                }
            }
        }
        if wrote.is_empty() || rounds > 6 {
            let whole = held
                .iter()
                .filter_map(|h| h.reader)
                .all(|r| b.doc.node(r).is_some() && ev.stand(r).is_ok())
                && ev.appearance.is_lossless();
            for h in held {
                if let Some(e) = h.reader.and_then(|r| fixture::own_failure(&ev, r)) {
                    println!(
                        "  STILL REFUSES {}: {}",
                        h.what,
                        clip(&format!("{:?}", e.kind), 200)
                    );
                }
            }
            println!(
                "  => repairs: {} edits in {rounds} round(s); every operation builds and no paint lost: {whole}",
                b.edits
            );
            return (b.edits, rounds, whole);
        }
        rounds += 1;
        println!("  round {rounds}: {wrote:?}; could not be asked yet: {waiting:?}");
    }
}

/// One case: the edit, what stands, the repairs.
fn case(title: &str, start: &(Bench, Vec<Held>), edit: impl FnOnce(&mut Bench)) -> Bench {
    let (b0, held) = start;
    let ev0 = eval(&b0.doc);
    for h in held {
        if let Some(r) = h.reader {
            assert!(
                ev0.stand(r).is_ok(),
                "{} builds at the start: {:?}",
                h.what,
                ev0.node_error(r)
            );
        }
    }
    assert!(ev0.appearance.is_lossless());
    let mut b = b0.clone();
    edit(&mut b);
    println!("\n== {title}");
    println!("  the edit: {} edits {:?}", b.edits, b.log);
    println!("  maintenance reported: {:?}", b.maintenance);
    let broken = report(&b, b0, &ev0, held);
    println!("  broken or waiting: {broken} of {}", held.len());
    repair(b.clone(), &ev0, held);
    b
}

/// A: a new cut between the 4th and the 5th.
fn insert_cut(b: &mut Bench) {
    let (_, tool) = b.tool("new", 4.5, 1.0, 0.1);
    let new = b.cut("cutNEW", b.cuts[3], tool);
    b.repoint(b.cuts[4], new);
}

#[test]
fn a_insert_a_cut_mid_chain() {
    let start = single();
    let after = case(
        "A. insert a cut between 4 and 5 (one fillet, two paints)",
        &start,
        insert_cut,
    );
    // F: both names.
    let (b0, held) = &start;
    let ev0 = eval(&b0.doc);
    let ev = eval(&after.doc);
    let old = before(&ev0, &held[0]);
    let new = one_on(&ev, held[0].at, EntityKind::Edge, TOP_FRONT);
    println!("\n== F. the filleted edge's StableName, read in cut10");
    println!("  before: {}", b0.short(&old));
    println!("  after:  {}", after.short(&new));
    println!(
        "  before, Debug ({} chars): {old:?}",
        format!("{old:?}").len()
    );
    println!(
        "  after, Debug ({} chars): {new:?}",
        format!("{new:?}").len()
    );
    println!("  before, Display: {old}");
    println!("  after, Display:  {new}");
}

#[test]
fn a_insert_a_cut_mid_chain_with_more_selected() {
    case(
        "A5. insert a cut, FIVE selected on cut10",
        &several(false),
        insert_cut,
    );
    case(
        "A7. insert a cut, five on cut10 and two chained",
        &several(true),
        insert_cut,
    );
}

/// `id` deleted by the viewer's gesture, as one action.
fn gesture(b: &mut Bench, id: RecipeNodeId) {
    let splice = editor_core::continuation::splice(&b.doc, id)
        .expect("a delete that splices")
        .expect("a node the document holds");
    let deleted: Vec<String> = splice.deleted.iter().map(|n| b.label[n].clone()).collect();
    let wrote: Vec<String> = splice
        .edits
        .iter()
        .map(|e| clip(&format!("{e:?}"), 24))
        .collect();
    b.log.push(format!(
        "ONE gesture; deletes {deleted:?}; hand-over edits {wrote:?}"
    ));
    let doc = b.doc.clone();
    let mut run = Recording::start(&doc, Tol::witness());
    splice.apply(&mut run).expect("the splice applies");
    let recorded = run.finish().expect("the action records");
    b.edits += 1;
    for row in fixture::without_anonymous(&recorded.maintenance) {
        let said = format!("{row:?}");
        b.maintenance
            .push(said.split([' ', '{']).next().unwrap().to_owned());
    }
    b.doc = recorded.doc;
}

fn swap(b: &mut Bench) {
    b.repoint(b.cuts[6], b.cuts[4]);
    b.repoint(b.cuts[5], b.cuts[3]);
    b.repoint(b.cuts[4], b.cuts[5]);
}

fn delete_by_hand(b: &mut Bench) {
    b.repoint(b.cuts[5], b.cuts[3]);
    let id = b.cuts[4];
    b.apply("delete cut5", &DocEdit::DeleteNode { id });
}

fn delete_first(b: &mut Bench) {
    let id = b.cuts[4];
    b.apply("delete cut5", &DocEdit::DeleteNode { id });
    b.repoint(b.cuts[5], b.cuts[3]);
}

#[test]
fn b_swap_two_cuts() {
    case("B. swap cuts 5 and 6", &single(), swap);
}

#[test]
fn c_delete_a_cut() {
    let s = single();
    case("C1. delete gesture on the Subtract cut5", &s, |b| {
        gesture(b, b.cuts[4])
    });
    case("C2. delete gesture on cut5's tool copy", &s, |b| {
        gesture(b, b.tools[4])
    });
    case("C2b. delete gesture on cut5's tool profile", &s, |b| {
        gesture(b, b.profiles[4])
    });
    case(
        "C3. re-point cut6 by hand, then DeleteNode cut5",
        &s,
        delete_by_hand,
    );
    case(
        "C4. DeleteNode cut5, then re-point cut6 by hand",
        &s,
        delete_first,
    );
}

#[test]
fn c_delete_a_cut_with_more_selected() {
    for (title, start) in [
        ("FIVE selected", several(false)),
        ("five and two chained", several(true)),
    ] {
        case(
            &format!("C5 ({title}). delete gesture on cut5's tool"),
            &start,
            |b| {
                gesture(b, b.tools[4]);
            },
        );
        case(&format!("C5 ({title}). by hand"), &start, delete_by_hand);
    }
}

fn circle_arg(b: &mut Bench, hole: usize, arg: StepArg, to: f64) {
    let node = b.profiles[hole];
    b.apply(
        &format!("h{} {arg:?} = {to}", hole + 1),
        &DocEdit::SetParam {
            node,
            slot: SlotId::Profile {
                loop_: 0,
                step: 0,
                arg,
            },
            value: SlotValue::Formula(len(to)),
            fresh: Vec::new(),
        },
    );
}

#[test]
fn d_change_a_hole() {
    let s = single();
    case("D1. hole 5's radius 0.2 -> 0.3", &s, |b| {
        circle_arg(b, 4, StepArg::Radius, 0.3)
    });
    case(
        "D2. hole 5 moves to y = 0.05, through the filleted edge",
        &s,
        |b| {
            circle_arg(b, 4, StepArg::CenterY, 0.05);
        },
    );
}

#[test]
fn e_insert_a_fillet_early() {
    case(
        "E. a fillet of the top back edge between cuts 2 and 3",
        &single(),
        |b| {
            let c2 = b.cuts[1];
            let edge = one_on(&eval(&b.doc), c2, EntityKind::Edge, TOP_BACK);
            let f = b.fillet("filletEARLY", c2, edge);
            b.repoint(b.cuts[2], f);
        },
    );
}

/// The operations the delete gesture and the takeover write names in.
#[test]
fn g_who_rewrites_names() {
    // A fillet early in the chain, then deleted by the gesture: do the
    // later selections come back, and by what recorded edits?
    let (b0, held) = single();
    let ev0 = eval(&b0.doc);
    let mut b = b0.clone();
    let c2 = b.cuts[1];
    let edge = one_on(&ev0, c2, EntityKind::Edge, TOP_BACK);
    let f = b.fillet("filletEARLY", c2, edge);
    b.repoint(b.cuts[2], f);
    b.fresh_count();
    gesture(&mut b, f);
    println!(
        "\n== G1. insert the early fillet, then delete it by the gesture, repairing nothing between"
    );
    println!("  {:?}", b.log);
    report(&b, &b0, &ev0, &held);
    let distinct: BTreeSet<_> = b.maintenance.iter().collect();
    println!("  maintenance {distinct:?}");
}

/// Keeps the imports of a cap name honest: the plate's own top edge.
#[test]
fn the_start_document_is_what_it_says() {
    let (b, held) = single();
    let ev = eval(&b.doc);
    assert_eq!(held.len(), 3);
    let own = one_on(&ev, b.plate, EntityKind::Edge, TOP_FRONT);
    assert!(matches!(
        own.path.first(),
        Some(RoleSeg::RimEdge(CapEnd::End, _))
    ));
}

#[test]
fn h_a_selection_on_the_edited_cut_itself() {
    let s = on_the_fifth();
    case(
        "A1. insert a cut between 4 and 5; the fillet selects on cut5 itself",
        &s,
        insert_cut,
    );
    case(
        "D2'. hole 5 moves through the filleted edge; the fillet selects on cut5 itself",
        &s,
        |b| {
            circle_arg(b, 4, StepArg::CenterY, 0.05);
        },
    );
}

#[test]
fn h_the_hole_through_the_edge_and_back() {
    let s = single();
    case("D2 again, counting straight pieces only", &s, |b| {
        circle_arg(b, 4, StepArg::CenterY, 0.05)
    });
    case(
        "D3. hole 5 through the edge and back, repairing nothing between",
        &s,
        |b| {
            circle_arg(b, 4, StepArg::CenterY, 0.05);
            circle_arg(b, 4, StepArg::CenterY, 2.0);
        },
    );
}

#[test]
fn h_the_delete_gesture_then_a_re_point_by_hand() {
    let s = single();
    println!("\n== C2 in full: what the gesture plans for cut5's tool");
    let b = &s.0;
    let plan = editor_core::continuation::splice(&b.doc, b.tools[4])
        .unwrap()
        .unwrap();
    println!(
        "  cut5 is {:?}, cut6 is {:?}, h6's copy is {:?}, cut4 is {:?}",
        b.cuts[4], b.cuts[5], b.tools[5], b.cuts[3]
    );
    println!("  edits: {:?}", plan.edits);
    println!("  cut6 before: {:?}", b.doc.node(b.cuts[5]));
    let after = case(
        "C2c. the gesture on cut5's tool, then cut6.from = cut4 by hand",
        &s,
        |b| {
            gesture(b, b.tools[4]);
            let ev = eval(&b.doc);
            println!(
                "  after the gesture alone, cut6: {:?}",
                fixture::own_failure(&ev, b.cuts[5]).map(|e| &e.kind)
            );
            b.repoint(b.cuts[5], b.cuts[3]);
        },
    );
    drop(after);
    case(
        "C2d. the gesture (five and two chained), then cut6.from = cut4 by hand",
        &several(true),
        |b| {
            gesture(b, b.tools[4]);
            b.repoint(b.cuts[5], b.cuts[3]);
        },
    );
    // The refusal's own recourse: "repair the edge it derives from".
    let mut b = s.0.clone();
    insert_cut(&mut b);
    let ev0 = eval(&s.0.doc);
    let ev = eval(&b.doc);
    let c5 = b.cuts[4];
    let from = one_on(&ev0, c5, EntityKind::Edge, TOP_FRONT);
    let to = one_on(&ev, c5, EntityKind::Edge, TOP_FRONT);
    println!("\n== A, following the refusal's recourse: rebind the edge it derives from, at cut5");
    for body in [Some(last(&b.doc, c5)), Some(last(&b.doc, b.cuts[9])), None] {
        let answer = b.doc.apply(
            &DocEdit::Rebind {
                body,
                from: from.clone(),
                to: to.clone(),
            },
            Tol::witness(),
        );
        println!(
            "  body {:?}: {}",
            body.map(|v| b.var(v)),
            answer.map_or_else(
                |e| clip(&format!("refused: {e:?}"), 60),
                |_| "applied".to_owned()
            )
        );
    }
}

/// A placement's copy of a body, a fillet selecting on the copy, and the
/// two actions that write names unasked: the takeover and the delete.
#[test]
fn i_the_takeover_and_the_delete_write_rebinds() {
    let doc = ProfileDoc::empty_derived("perf-probe-takeover", Tol::witness());
    let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
    let (doc, copy) = fixture::insert(doc, fixture::stood(plate));
    let edge = fixture::end_rim(&doc, plate, 0);
    let (doc, _) = fixture::insert(
        doc,
        Node::Fillet {
            radius: len(R),
            selection: Operand::select(copy, vec![edge]),
        },
    );
    let (doc, tool) = crate::blocks::block_on(doc, plate, (4.0, 5.0), (1.0, 2.0), -1.0, 3.0);
    let (doc, cut) = fixture::insert(
        doc,
        Node::Subtract {
            from: plate.into(),
            tool: tool.into(),
        },
    );
    let kinds = |edits: &[Edit]| -> Vec<String> {
        edits
            .iter()
            .map(|e| clip(&format!("{e:?}"), 2000))
            .collect()
    };
    let source = doc.copied_read(copy).expect("a placement reads a source");
    let took = editor_core::take_over(
        &doc,
        &[source],
        &Operand::Node(cut),
        &Default::default(),
        &editor_core::CancelToken::new(),
        Tol::witness(),
    )
    .expect("the takeover applies");
    println!("\n== G2. take_over(copy of the plate := cut), the edits it records");
    for e in kinds(&took.edits) {
        println!("  {e}");
    }
    println!(
        "  maintenance: {:?}",
        fixture::without_anonymous(&took.maintenance)
    );
    println!(
        "  evaluation: every node builds: {}",
        took.doc
            .ids()
            .iter()
            .all(|&n| eval(&took.doc).stand(n).is_ok())
    );
    let plan = editor_core::continuation::splice(&took.doc, tool)
        .unwrap()
        .unwrap();
    println!(
        "== G3. then the delete gesture on the cut's tool, the edits it records before its deletes"
    );
    for e in kinds(&plan.edits) {
        println!("  {e}");
    }
    let start = took.doc.clone();
    let mut run = Recording::start(&start, Tol::witness());
    plan.apply(&mut run).unwrap();
    let done = run.finish().unwrap();
    println!(
        "  maintenance: {:?}",
        fixture::without_anonymous(&done.maintenance)
    );
    let ev = eval(&done.doc);
    println!(
        "  every node builds: {}",
        done.doc.ids().iter().all(|&n| ev.stand(n).is_ok())
    );
}

/// A chain of blends alone, where the delete gesture does hand over: the
/// plate, `filletE`, `chamferG` on it, `filletH` on that, a paint on
/// `chamferG`'s output. Delete `filletE`.
#[test]
fn i_the_delete_gesture_in_a_chain_of_blends() {
    let doc = ProfileDoc::empty_derived("perf-probe-blends", Tol::witness());
    let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
    let mut b = Bench {
        doc,
        label: BTreeMap::from([(plate, "plate".to_owned())]),
        plate,
        tools: Vec::new(),
        profiles: Vec::new(),
        cuts: Vec::new(),
        edits: 0,
        maintenance: Vec::new(),
        log: Vec::new(),
    };
    let edge = |b: &Bench, at, on| one_on(&eval(&b.doc), at, EntityKind::Edge, on);
    let name = edge(&b, plate, TOP_BACK);
    let e = b.fillet("filletE", plate, name);
    let name = edge(&b, e, TOP_FRONT);
    let g = b.fillet("filletG", e, name);
    let name = edge(&b, g, BOTTOM_FRONT);
    let h = b.fillet("filletH", g, name);
    let name = edge(&b, h, BOTTOM_BACK);
    let i = b.fillet("filletI", h, name);
    let face = one_on(&eval(&b.doc), g, EntityKind::Face, LEFT);
    b.paint(g, face);
    let held = vec![
        Held {
            what: "filletG",
            reader: Some(g),
            at: e,
            kind: EntityKind::Edge,
            on: TOP_FRONT,
        },
        Held {
            what: "filletH",
            reader: Some(h),
            at: g,
            kind: EntityKind::Edge,
            on: BOTTOM_FRONT,
        },
        Held {
            what: "filletI",
            reader: Some(i),
            at: h,
            kind: EntityKind::Edge,
            on: BOTTOM_BACK,
        },
        Held {
            what: "paint@G",
            reader: None,
            at: g,
            kind: EntityKind::Face,
            on: LEFT,
        },
    ];
    b.fresh_count();
    let b0 = b.clone();
    let ev0 = eval(&b0.doc);
    println!(
        "\n== G4. plate > filletE > filletG > filletH > filletI, paint on G; delete filletE by the gesture"
    );
    let plan = editor_core::continuation::splice(&b.doc, e)
        .unwrap()
        .unwrap();
    println!(
        "  hand-over edits: {:?}",
        plan.edits
            .iter()
            .map(|x| clip(&format!("{x:?}"), 700))
            .collect::<Vec<_>>()
    );
    gesture(&mut b, e);
    println!("  maintenance: {:?}", b.maintenance);
    for (what, node) in [("filletG", g), ("filletH", h), ("filletI", i)] {
        let ev = eval(&b.doc);
        let why = fixture::own_failure(&ev, node).map(|x| clip(&format!("{:?}", x.kind), 60));
        println!("  {what}: builds {}, {why:?}", ev.stand(node).is_ok());
    }
    let mut left = held;
    // filletG now reads the plate, so its reference has moved.
    left[0].at = plate;
    left.remove(0);
    report(&b, &b0, &ev0, &left);
    repair(b, &ev0, &left);
}

/// The fillet on the very cut the gesture deletes.
#[test]
fn j_the_delete_gesture_with_the_fillet_on_the_deleted_cut() {
    let (b0, held) = on_the_fifth();
    let f = held[0].reader.unwrap();
    let mut b = b0.clone();
    println!("\n== C'. the gesture on cut5's tool, the fillet selecting on cut5 itself");
    let old = names_of(&b, &held[0]);
    println!("  fillet names before: {}", b.short(&old[0]));
    let plan = editor_core::continuation::splice(&b.doc, b.tools[4])
        .unwrap()
        .unwrap();
    for e in &plan.edits {
        println!("  edit: {}", clip(&format!("{e:?}"), 160));
    }
    let tool = b.tools[4];
    gesture(&mut b, tool);
    let ev = eval(&b.doc);
    println!(
        "  fillet names after: {}",
        b.short(&names_of(&b, &held[0])[0])
    );
    println!(
        "  maintenance {:?}; fillet builds: {}",
        b.maintenance,
        ev.stand(f).is_ok()
    );
}

/// One Subtract with a list of ten tools; an eleventh is added.
#[test]
fn j_a_list_of_tools_instead_of_a_chain() {
    let mut b = chain();
    let read = |id| BodyRead::plain(Operand::Node(id));
    let tools: Vec<RecipeNodeId> = b.tools.clone();
    let one = b.insert(
        "cutLIST",
        Node::Subtract {
            from: read(b.plate),
            tool: Bodies::spelled(tools.iter().copied().map(read).collect()),
        },
    );
    let ev = eval(&b.doc);
    let edge = one_on(&ev, one, EntityKind::Edge, TOP_FRONT);
    let face = one_on(&ev, one, EntityKind::Face, LEFT);
    let f = b.fillet("fillet@list", one, edge);
    b.paint(one, face);
    let held = vec![
        Held {
            what: "fillet@list",
            reader: Some(f),
            at: one,
            kind: EntityKind::Edge,
            on: TOP_FRONT,
        },
        Held {
            what: "paint@list",
            reader: None,
            at: one,
            kind: EntityKind::Face,
            on: LEFT,
        },
    ];
    b.fresh_count();
    let start = (b, held);
    let set = |b: &mut Bench, list: Vec<RecipeNodeId>| {
        b.apply(
            "SetMembers",
            &DocEdit::SetMembers {
                node: one,
                members: Bodies::spelled(list.into_iter().map(read).collect()),
            },
        );
    };
    case(
        "LIST1. an 11th tool added in the middle of the list",
        &start,
        |b| {
            let (_, new) = b.tool("new", 4.5, 1.0, 0.1);
            let mut list = tools.clone();
            list.insert(4, new);
            set(b, list);
        },
    );
    case("LIST2. the 5th tool dropped from the list", &start, |b| {
        let mut list = tools.clone();
        list.remove(4);
        set(b, list);
    });
    case("LIST3. the 5th and 6th tools swapped", &start, |b| {
        let mut list = tools.clone();
        list.swap(4, 5);
        set(b, list);
    });
    case("LIST4. the delete gesture on the 5th tool", &start, |b| {
        gesture(b, tools[4]);
    });
}

/// The part, its last cut placed in its world, over an edit of the part.
fn versions(n: i32, edit: impl FnOnce(&mut Bench)) -> [ProfileDoc; 2] {
    let mut b = chain_of(n);
    let c10 = *b.cuts.last().unwrap();
    b.doc = fixture::place(b.doc.clone(), c10).0;
    let v1 = b.doc.clone();
    edit(&mut b);
    [v1, b.doc]
}

fn across(title: &str, n: i32, edit: impl FnOnce(&mut Bench)) {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let [v1, v2] = versions(n, edit);
    let shelf = |doc: ProfileDoc| {
        let mut store = PartStore::new();
        let r = store.insert(doc, Tol::witness());
        (with_resolver(store), r)
    };
    let (o1, r1) = shelf(v1);
    let (o2, r2) = shelf(v2);
    println!("\n== {title}");
    println!(
        "  one part id, two pins: {}",
        r1.id == r2.id && r1.pin != r2.pin
    );

    // The host: the part, a block mated to the part's right side, a
    // fillet of the part's top front edge, paint on the part's left.
    let doc = ProfileDoc::empty_derived("perf-probe-assembly", Tol::witness());
    let (doc, inst) = fixture::insert(doc, fixture::mated_instance(r1));
    let ev = fixture::run(&doc, &o1);
    let right = one_on(&ev, inst, EntityKind::Face, RIGHT);
    let left = one_on(&ev, inst, EntityKind::Face, LEFT);
    let edge = one_on(&ev, inst, EntityKind::Edge, TOP_FRONT);
    let (doc, blk) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, copy) = fixture::insert(doc, fixture::stood(blk));
    let cap = StableName {
        kind: EntityKind::Face,
        node: blk,
        path: vec![RoleSeg::Cap(CapEnd::Start)],
    };
    let (doc, _) = fixture::constrain_at(
        doc,
        copy,
        fixture::rest(
            Operand::select(blk, vec![cap]),
            Operand::select(inst, vec![right.clone()]),
        ),
    );
    let (doc, fil) = fixture::insert(
        doc,
        Node::Fillet {
            radius: len(R),
            selection: Operand::select(inst, vec![edge.clone()]),
        },
    );
    let at = last(&doc, inst);
    let applied = doc
        .apply(
            &DocEdit::SetAppearance {
                body: at,
                name: left.clone(),
                attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
            },
            Tol::witness(),
        )
        .unwrap();
    let doc = applied.doc;
    let ev1 = fixture::run(&doc, &o1);
    let tell = |doc: &ProfileDoc, ev: &Evaluation<f64>| {
        for (what, n) in [("instance", inst), ("mated block", copy), ("fillet", fil)] {
            println!(
                "  {what}: builds {}; {}",
                ev.stand(n).is_ok(),
                ev.node_error(n).map_or(String::new(), |e| clip(
                    &format!("{} :: {:?}", e.spoken(doc, ev), e.kind),
                    700
                ))
            );
        }
        println!("  appearance losses: {}", ev.appearance.losses.len());
    };
    println!(" at version 1:");
    tell(&doc, &ev1);
    let moved = doc
        .apply(
            &DocEdit::UpdateReference {
                node: inst,
                new_pin: r2.pin,
            },
            Tol::witness(),
        )
        .expect("the update applies");
    println!(
        " UpdateReference applied; maintenance {:?}",
        fixture::without_anonymous(&moved.maintenance)
    );
    let ev2 = fixture::run(&moved.doc, &o2);
    tell(&moved.doc, &ev2);
    let mut now = moved.doc.clone();
    let mut edits = 0;
    for (what, name, kind, on, sited) in [
        ("mate's face", &right, EntityKind::Face, RIGHT, true),
        ("fillet's edge", &edge, EntityKind::Edge, TOP_FRONT, true),
        ("painted face", &left, EntityKind::Face, LEFT, false),
    ] {
        let answer = resolve_with_prior(
            RunCtx {
                doc: &moved.doc,
                eval: &ev2,
            },
            RunCtx {
                doc: &doc,
                eval: &ev1,
            },
            at,
            name,
        );
        let offers = match &answer {
            Ok(Resolution::Failed(f)) => f.offers.len(),
            _ => 0,
        };
        println!(
            "  {what}: resolve answers {}; offers {offers}, rebind_suggestions {}; live there now: {}",
            clip(&format!("{answer:?}"), 75),
            rebind_suggestions(&ev2, name).len(),
            named_on(&ev2, inst, kind, on).len()
        );
        if matches!(answer, Ok(Resolution::Resolved(_))) {
            continue;
        }
        let to = one_on(&ev2, inst, kind, on);
        let body = sited.then_some(at);
        match now.apply(
            &DocEdit::Rebind {
                body,
                from: name.clone(),
                to: to.clone(),
            },
            Tol::witness(),
        ) {
            Ok(a) => {
                edits += 1;
                now = a.doc;
            }
            Err(e) => {
                println!(
                    "  {what}: the Rebind is REFUSED: {}",
                    clip(&e.to_string(), 300)
                );
                // The other repair: clear, and paint again.
                let clear = DocEdit::ClearAppearance {
                    body: at,
                    name: name.clone(),
                    kind: AttrKind::Color,
                };
                let paint = DocEdit::SetAppearance {
                    body: at,
                    name: to,
                    attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
                };
                for edit in [clear, paint] {
                    match now.apply(&edit, Tol::witness()) {
                        Ok(a) => {
                            edits += 1;
                            now = a.doc;
                        }
                        Err(e) => println!("  {what}: also refused: {}", clip(&e.to_string(), 300)),
                    }
                }
            }
        }
    }
    println!(" after {edits} repairing edits in the assembly:");
    tell(&now, &fixture::run(&now, &o2));
}

#[test]
fn k_across_documents() {
    across("G. the part gains a cut between 4 and 5", 10, insert_cut);
    across("G control. the part's hole 5 changes radius", 10, |b| {
        circle_arg(b, 4, StepArg::Radius, 0.3);
    });
}

#[test]
fn l_across_documents_five_cuts() {
    across("Ga. five cuts, hole 3's radius", 5, |b| {
        circle_arg(b, 2, StepArg::Radius, 0.3);
    });
    across("Gb. five cuts, a cut inserted before cut3", 5, |b| {
        let (_, tool) = b.tool("new", 2.5, 1.0, 0.1);
        let new = b.cut("cutNEW", b.cuts[1], tool);
        b.repoint(b.cuts[2], new);
    });
}

/// A hole enlarged so that it trims a selected face, never dividing it:
/// the plate's top, opened by a shell and painted, on the last cut.
#[test]
fn l_a_trimmed_face_keeps_its_selection() {
    let top = On([None, None, Some(H)]);
    let mut b = chain();
    let c10 = b.cuts[9];
    let face = one_on(&eval(&b.doc), c10, EntityKind::Face, top);
    let shell = b.insert(
        "shell",
        Node::Shell {
            thickness: len(0.02),
            open: Operand::select(c10, vec![face.clone()]),
        },
    );
    b.paint(c10, face.clone());
    let area = |ev: &Evaluation<f64>| named_on(ev, c10, EntityKind::Face, top).len();
    for to in [0.2, 0.3, 0.9] {
        b.fresh_count();
        circle_arg(&mut b, 4, StepArg::Radius, to);
        let ev = eval(&b.doc);
        println!(
            "== c. hole 5 radius {to}: maintenance {:?}; name live {}; faces on the top plane {}; paint losses {}; cut10 builds {}; shell builds {} {:?}",
            b.maintenance,
            ev.table_at(c10)
                .is_some_and(|t| matches!(t.lookup(&face), Some(Entry::Unique(_)))),
            area(&ev),
            ev.appearance.losses.len(),
            ev.stand(c10).is_ok(),
            ev.stand(shell).is_ok(),
            ev.node_error(shell)
                .map(|e| clip(&format!("{:?}", e.kind), 200))
        );
    }
}

// ---- Two operations in both orders, read with the names that the
// proposal gives: a name that a cut, a fillet or a shell keeps is passed
// on, so its `From` over the continued body is taken off. ----

/// `name` as the proposal has it. `strict`: a piece keeps the wrapper of
/// the operation that cut it; else a piece is stated on its parent's own
/// name.
fn passed_on(v: &serde_json::Value, chain: &BTreeSet<String>, strict: bool) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::Object(m) if m.contains_key("path") && m.contains_key("node") => {
            let mut m = m.clone();
            let path = m["path"].as_array().unwrap().clone();
            if let Some(f) = path[0].get("From")
                && !chain.contains(&format!("gathers {}", m["node"]))
                && chain.contains(&f["read"].to_string())
                && !(strict && path.len() > 1)
            {
                let inner = passed_on(&f["of"], chain, strict);
                let mut inner = inner.as_object().unwrap().clone();
                let rest = path[1..].iter().map(|s| passed_on(s, chain, strict));
                inner["path"].as_array_mut().unwrap().extend(rest);
                return Value::Object(inner);
            }
            m["path"] = path.iter().map(|s| passed_on(s, chain, strict)).collect();
            Value::Object(m)
        }
        Value::Object(m) => {
            let mut out = serde_json::Map::new();
            for (k, v) in m {
                let mut v = passed_on(v, chain, strict);
                // Sets, which the emitters sort by the wrapped names.
                if ["Merged", "Borders", "Keeps", "Ends", "EdgeCrossing"].contains(&k.as_str())
                    && let Some(a) = v.as_array_mut()
                {
                    a.sort_by_key(ToString::to_string);
                }
                out.insert(k.clone(), v);
            }
            Value::Object(out)
        }
        Value::Array(a) => a.iter().map(|v| passed_on(v, chain, strict)).collect(),
        other => other.clone(),
    }
}

fn chain_reads(b: &Bench) -> BTreeSet<String> {
    b.cuts
        .iter()
        .chain([&b.plate])
        .map(|&n| serde_json::to_value(last(&b.doc, n)).unwrap().to_string())
        .collect()
}

fn as_proposed(b: &Bench, name: &StableName, strict: bool) -> String {
    let v = serde_json::to_value(name).unwrap();
    passed_on(&v, &chain_reads(b), strict).to_string()
}

#[derive(Clone, Copy, Debug)]
enum Op {
    /// A round hole through the plate, by the index of its tool.
    Hole(usize),
    Fillet(On),
    Chamfer(On),
    /// Hollow, open at the bottom.
    Shell,
}

const TOP_LEFT: On = On([Some(0.0), None, Some(H)]);
const FRONT_LEFT: On = On([Some(0.0), Some(0.0), None]);
const BOTTOM: On = On([None, None, Some(0.0)]);

/// `op` on `from`; `Err` where the entity it selects on the plate has no
/// entity of that name left, as proposed.
fn put(b: &mut Bench, from: RecipeNodeId, op: Op) -> Result<RecipeNodeId, &'static str> {
    let ev = eval(&b.doc);
    let find = |b: &Bench, kind, on| -> Result<StableName, &'static str> {
        let want = as_proposed(b, &one_on(&ev, b.plate, kind, on), false);
        let table = ev.table_at(from).ok_or("the body before it is refused")?;
        table
            .iter()
            .map(|(n, _)| n)
            .find(|n| as_proposed(b, n, false) == want)
            .cloned()
            .ok_or("its selection does not resolve")
    };
    let id = match op {
        Op::Hole(i) => {
            let tool = b.tools[i];
            b.cut(&format!("{op:?}"), from, tool)
        }
        Op::Fillet(on) => {
            let e = find(b, EntityKind::Edge, on)?;
            b.fillet(&format!("{op:?}"), from, e)
        }
        Op::Chamfer(on) => {
            let e = find(b, EntityKind::Edge, on)?;
            b.insert(
                "chamfer",
                Node::Chamfer {
                    distance: len(R),
                    selection: Operand::select(from, vec![e]),
                },
            )
        }
        Op::Shell => {
            let f = find(b, EntityKind::Face, BOTTOM)?;
            b.insert(
                "shell",
                Node::Shell {
                    thickness: len(0.05),
                    open: Operand::select(from, vec![f]),
                },
            )
        }
    };
    b.cuts.push(id);
    let ev = eval(&b.doc);
    if let Some(e) = fixture::own_failure(&ev, id) {
        println!(
            "      ({op:?} refused: {})",
            clip(&format!("{:?}", e.kind), 160)
        );
        return Err("the operation refuses");
    }
    Ok(id)
}

/// Every edge and face by its proposed name, with the shape it has.
fn shapes(b: &Bench, node: RecipeNodeId, strict: bool) -> BTreeMap<String, (EntityKind, String)> {
    let ev = eval(&b.doc);
    let body = fixture::in_space(ev.value(node).unwrap().payload.one_body().unwrap().unwrap());
    let at = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z].map(|c| (c * 1e7).round() as i64)
    };
    let mut out = BTreeMap::new();
    for (n, entry) in ev.table_at(node).unwrap().iter() {
        let Entry::Unique(r) = entry else {
            println!("      (a tie: {})", b.short(n));
            continue;
        };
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
        let was = out.insert(as_proposed(b, n, strict), (n.kind, format!("{pts:?}")));
        if was.is_some() {
            println!("      COLLISION on {}", b.short(n));
        }
    }
    out
}

#[test]
fn i_two_operations_in_both_orders() {
    // h0, h1 apart; h2, h3 overlap on the front edge; h4 takes the
    // front edge's left end; h5 lies inside the plate near the fillet.
    let tools = [
        (3.0, 2.0, 0.2),
        (6.0, 2.0, 0.2),
        (5.0, 0.05, 0.2),
        (5.3, 0.05, 0.2),
        (0.05, 0.05, 0.3),
        (6.2, 2.0, 0.2),
    ];
    let pairs = [
        ("two holes apart", Op::Hole(0), Op::Hole(1)),
        ("two holes that overlap", Op::Hole(1), Op::Hole(5)),
        (
            "two bites that overlap on one edge",
            Op::Hole(2),
            Op::Hole(3),
        ),
        ("a hole and the shell", Op::Hole(0), Op::Shell),
        ("a bite and the shell", Op::Hole(2), Op::Shell),
        ("a fillet and the shell", Op::Fillet(TOP_FRONT), Op::Shell),
        (
            "a hole and a fillet far from it",
            Op::Hole(0),
            Op::Fillet(TOP_FRONT),
        ),
        (
            "a bite and the fillet of that edge",
            Op::Hole(2),
            Op::Fillet(TOP_FRONT),
        ),
        (
            "the edge's end cut off, and its fillet",
            Op::Hole(4),
            Op::Fillet(TOP_FRONT),
        ),
        (
            "two fillets that share a corner",
            Op::Fillet(TOP_LEFT),
            Op::Fillet(TOP_FRONT),
        ),
        (
            "a corner's upright fillet and a top one",
            Op::Fillet(FRONT_LEFT),
            Op::Fillet(TOP_FRONT),
        ),
        (
            "a corner's upright chamfer and a top one",
            Op::Chamfer(FRONT_LEFT),
            Op::Chamfer(TOP_FRONT),
        ),
    ];
    for (title, x, y) in pairs {
        println!("\n== I. {title}: {x:?}, {y:?}");
        let run = |first: Op, second: Op| {
            let mut b = chain_of(0);
            for (i, (px, py, r)) in tools.iter().enumerate() {
                let (_, tool) = b.tool(&format!("t{i}"), *px, *py, *r);
                b.tools.push(tool);
            }
            let plate = b.plate;
            let mid = put(&mut b, plate, first)?;
            let end = put(&mut b, mid, second)?;
            Ok::<_, &'static str>((b, end))
        };
        let (xy, yx) = (run(x, y), run(y, x));
        let (Ok((bx, ex)), Ok((by, ey))) = (&xy, &yx) else {
            println!(
                "  first order: {}; second: {}",
                xy.as_ref().err().unwrap_or(&"builds"),
                yx.as_ref().err().unwrap_or(&"builds")
            );
            continue;
        };
        // One edit sequence mints one id, so the operations' own ids
        // differ between the two orders: a name that cites one is told by
        // the operation it means.
        let relabel = |b: &Bench, first_is_x: bool, s: String| {
            let mut s = s;
            for (i, &n) in b.cuts.iter().enumerate() {
                let who = if (i == 0) == first_is_x { "@X" } else { "@Y" };
                let id = serde_json::to_value(n).unwrap().to_string();
                let read = serde_json::to_value(last(&b.doc, n)).unwrap().to_string();
                s = s
                    .replace(&read, &format!("\"out{who}\""))
                    .replace(&id, &format!("\"{who}\""));
            }
            s
        };
        for strict in [false, true] {
            let table = |b: &Bench, e, first| -> BTreeMap<String, (EntityKind, String)> {
                shapes(b, e, strict)
                    .into_iter()
                    .map(|(k, v)| (relabel(b, first, k), v))
                    .collect()
            };
            let (tx, ty) = (table(bx, *ex, true), table(by, *ey, false));
            let both: Vec<_> = tx.keys().filter(|k| ty.contains_key(*k)).collect();
            let moved: Vec<_> = both.iter().filter(|k| tx[**k].1 != ty[**k].1).collect();
            let shapes_x: BTreeSet<_> = tx.values().collect();
            let same_solid = shapes_x == ty.values().collect::<BTreeSet<_>>();
            println!(
                "  {}: same cells {same_solid}; names {} / {}, in both {}, of those with another shape {}",
                if strict {
                    "pieces wrapped"
                } else {
                    "pieces bare   "
                },
                tx.len(),
                ty.len(),
                both.len(),
                moved.len()
            );
            for k in moved {
                println!(
                    "      {:?} {}\n         {}\n         {}",
                    tx[*k].0,
                    clip(k, 200),
                    clip(&tx[*k].1, 260),
                    clip(&ty[*k].1, 260)
                );
            }
            for (side, a, o) in [("X,Y", &tx, &ty), ("Y,X", &ty, &tx)] {
                for (k, v) in a.iter().filter(|(k, _)| !o.contains_key(*k)).take(8) {
                    println!("      only {side}: {:?} {}", v.0, clip(k, 230));
                }
            }
        }
    }
}

/// A union in the run: what the proposal, which leaves a union's `From`
/// alone, does for a selection made after it.
#[test]
fn j_a_union_in_the_run() {
    #[derive(Clone)]
    struct Run {
        b: Bench,
        unions: Vec<RecipeNodeId>,
        steps: Vec<RecipeNodeId>,
    }
    fn unite(r: &mut Run, of: &[RecipeNodeId]) -> RecipeNodeId {
        let id = r.b.insert(
            "union",
            Node::Union {
                members: Bodies::spelled(
                    of.iter()
                        .map(|&n| BodyRead::plain(Operand::Node(n)))
                        .collect(),
                ),
            },
        );
        r.unions.push(id);
        r.b.cuts.push(id);
        id
    }
    // plate, cut A, cut B, [union with a boss], cut C, cut D.
    let build = |edit: &str, with_union: bool| -> Run {
        let mut r = Run {
            b: chain_of(0),
            unions: vec![],
            steps: vec![],
        };
        let xs = [2.0, 3.0, 4.0, 5.0, 8.0, 9.0, 10.0];
        for (i, x) in xs.iter().enumerate() {
            let (_, t) = r.b.tool(&format!("t{i}"), *x, 2.0, 0.2);
            r.b.tools.push(t);
        }
        // A boss is the same rod, longer than the plate is thick.
        let t = r.b.tools.clone();
        let plate = r.b.plate;
        let mut from = plate;
        let mut cut = |r: &mut Run, from, i: usize| {
            let id = r.b.cut(&format!("cut{i}"), from, t[i]);
            r.b.cuts.push(id);
            r.steps.push(id);
            id
        };
        if edit == "a cut first" {
            from = cut(&mut r, from, 4);
        }
        from = cut(&mut r, from, 0);
        from = cut(&mut r, from, 1);
        if edit == "a cut just before the union" {
            from = cut(&mut r, from, 4);
        }
        if with_union {
            let mut of = vec![from, r.b.tools[5]];
            if edit == "a boss added to the union's list" {
                of.push(r.b.tools[6]);
            }
            from = unite(&mut r, &of);
        }
        from = cut(&mut r, from, 2);
        if edit == "a second union between two cuts" {
            let boss = r.b.tools[6];
            from = unite(&mut r, &[from, boss]);
        }
        from = cut(&mut r, from, 3);
        r.steps.push(from);
        r
    };
    let named = |r: &Run| -> (String, String) {
        let ev = eval(&r.b.doc);
        let end = *r.steps.last().unwrap();
        let n = one_on(&ev, end, EntityKind::Edge, TOP_FRONT);
        let mut chain = chain_reads(&r.b);
        for &u in &r.unions {
            chain.insert(format!("gathers {}", serde_json::to_value(u).unwrap()));
        }
        let v = passed_on(&serde_json::to_value(&n).unwrap(), &chain, false).to_string();
        // Built afresh each time, so ids are told by what they are.
        let mut s = v;
        let label = &r.b.label;
        for &n in label.keys() {
            let id = serde_json::to_value(n).unwrap().to_string();
            if let Some(var) = r.b.doc.read_of_node(n) {
                let var = serde_json::to_value(var).unwrap().to_string();
                s = s.replace(
                    &format!("\"read\":{var}"),
                    &format!("\"read\":<{}>", label[&n]),
                );
            }
            s = s.replace(
                &format!("\"node\":{id}"),
                &format!("\"node\":<{}>", label[&n]),
            );
        }
        (s, format!("{:?}", r.b.maintenance))
    };
    for with_union in [false, true] {
        println!(
            "\n== J. a run {} a union",
            if with_union { "with" } else { "without" }
        );
        let (was, _) = named(&build("", with_union));
        println!("  the top front edge: {was}");
        for edit in [
            "a cut first",
            "a cut just before the union",
            "a boss added to the union's list",
            "a second union between two cuts",
        ] {
            let (is, _) = named(&build(edit, with_union));
            println!(
                "  {edit}: {}",
                if is == was {
                    "the same name".to_owned()
                } else {
                    format!("RENAMED {is}")
                }
            );
        }
    }
}
