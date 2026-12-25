//! **A cut, a blend and a shell pass on the names of what they keep**
//! (`src/names/README.md`, N1): what a selection made after a run of them
//! denotes once the run is edited, and that no name denotes a thing that
//! another operation made.
//!
//! The plate is 12 × 4 × 0.5, with round through-holes along `y = 2`, each
//! its own cut.
#![allow(clippy::all, dead_code, unused)]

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

