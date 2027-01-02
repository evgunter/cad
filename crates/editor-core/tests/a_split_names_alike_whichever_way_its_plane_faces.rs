//! **A split names a half alike whichever way its plane faces** (NS1,
//! `crates/editor-core/src/names/README.md`), and no name of the operand's
//! comes to denote more than it did (N1).
//!
//! Along an operand edge in the plane one half holds the edge itself and the
//! other a copy of it, and which is which follows the facing. So each scene
//! here has a plane that runs along one, is split both ways in one document,
//! and the two readings of each half are compared whole: every face, edge
//! and vertex, by its name and where it is.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, run};
use crate::fixture::{self, insert, len, prism, slid};
use editor_core::{
    Bodies, BodyRead, Evaluation, LoopProgram, NameTable, Node, Operand, ProfileDoc,
    ProfileProgram, RecipeNodeId, RoleSeg, SplitHalf, StableName,
    names::{EntityKey, Entry},
};
use geom_core::Tol;
use topo::{Body, EdgeKey};

/// A place, in millionths.
type Place = [i64; 3];

/// A scene: the document, the node whose frame the plane is written in, and
/// the body to split, an output of a node.
type Scene = (ProfileDoc, RecipeNodeId, (RecipeNodeId, u8));

/// A plane, by a point and a normal.
type Plane = ([f64; 3], [f64; 3]);

fn doc() -> ProfileDoc {
    ProfileDoc::empty_derived("either-facing", Tol::witness())
}

fn union(doc: ProfileDoc, of: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(of.iter().map(|&m| m.into()).collect());
    insert(doc, Node::Union { members })
}

fn minus(doc: ProfileDoc, from: RecipeNodeId, tool: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let cut = Node::Subtract {
        from: from.into(),
        tool: tool.into(),
    };
    insert(doc, cut)
}

/// A round rod about the z axis, from z 0.
fn rod(doc: ProfileDoc, radius: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let outline = LoopProgram::Circle {
        centre: [len(0.0), len(0.0)].into(),
        radius: len(radius),
    };
    let profile = Node::Profile(ProfileProgram {
        loops: vec![outline.into()],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = insert(doc, profile);
    let rod = Node::Extrude {
        profile: profile.into(),
        distance: len(height),
        slide: editor_core::straight(),
    };
    insert(doc, rod)
}

fn cut(
    doc: ProfileDoc,
    frame: RecipeNodeId,
    (node, port): (RecipeNodeId, u8),
    (at, normal): Plane,
) -> (ProfileDoc, RecipeNodeId) {
    let tool = fixture::plane_on_frame(&doc, frame, at, normal);
    let target = if port == 0 && doc.output(node, 1).is_none() {
        node.into()
    } else {
        BodyRead::plain(Operand::Output { node, port })
    };
    insert(doc, Node::Split { target, tool })
}

fn place(body: &Body<f64>, v: topo::VertexKey) -> Place {
    let p = fixture::point(body, v);
    #[allow(clippy::cast_possible_truncation)]
    [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64)
}

/// The places of an entity's vertices, least first.
fn places(body: &Body<f64>, key: EntityKey) -> Vec<Place> {
    let mut at: Vec<Place> = match key {
        EntityKey::Vertex(v) => vec![place(body, v)],
        EntityKey::Edge(e) => fixture::ends(body, e).map(|v| place(body, v)).to_vec(),
        EntityKey::Face(f) => {
            let vertices = fixture::face_vertices(body, f);
            vertices.into_iter().map(|v| place(body, v)).collect()
        }
        EntityKey::Body => Vec::new(),
    };
    at.sort_unstable();
    at
}

fn body_of(ev: &Evaluation<f64>, node: RecipeNodeId, port: u8) -> &Body<f64> {
    let value = ev.value(node).expect("the node builds");
    let framed = value.payload.output_body(port.into());
    framed.expect("the output is a body").body()
}

/// Every name of a half with the places of what it names, the split's own id
/// read as `node`.
///
/// A face of the operand that stands whole in the half reads as its own
/// name. *Not yet:* where it touches the plane along an edge, one facing says
/// that it is a piece of itself
/// (`work/refs/a-split-calls-a-whole-face-a-piece-in-one-facing.md`).
fn rows(
    ev: &Evaluation<f64>,
    (cut, half): (RecipeNodeId, SplitHalf),
    node: RecipeNodeId,
    (operand, operand_body): (&NameTable, &Body<f64>),
) -> Vec<(Vec<Vec<Place>>, String)> {
    let body = body_of(ev, cut, half.port());
    let table = fixture::half(ev, cut, half);
    let of = |body: &Body<f64>, entry: &Entry| {
        let mut at: Vec<_> = match entry {
            Entry::Unique(r) => vec![places(body, r.key)],
            Entry::Tied(of) => of.iter().map(|r| places(body, r.key)).collect(),
        };
        at.sort_unstable();
        at
    };
    let mut out: Vec<_> = table
        .iter()
        .map(|(name, entry)| {
            let at = of(body, entry);
            let whole = match name.path.as_slice() {
                [RoleSeg::SplitFragment { parent }] => operand
                    .denotes(parent)
                    .is_some_and(|entry| extent(&of(operand_body, entry)) == extent(&at)),
                _ => false,
            };
            let said = match name.path.as_slice() {
                [RoleSeg::SplitFragment { parent }] if whole => format!("{parent:?}"),
                _ => format!("{name:?}"),
            };
            (at, said.replace(&format!("{cut:?}"), &format!("{node:?}")))
        })
        .collect();
    out.sort_unstable();
    out
}

/// The least and greatest of `at` along each axis. A face that stands whole
/// keeps these, though a vertex part way along an edge of it may go.
fn extent(at: &[Vec<Place>]) -> [Option<(i64, i64)>; 3] {
    [0, 1, 2].map(|axis| {
        let along = || at.iter().flatten().map(|place| place[axis]);
        along().min().zip(along().max())
    })
}

/// How far apart an edge's ends are.
fn reach(body: &Body<f64>, e: EdgeKey) -> f64 {
    let [a, b] = fixture::ends(body, e).map(|v| fixture::point(body, v));
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

/// What is wrong with `scene` split by `plane` in both facings.
fn faults((doc, frame, whole): Scene, plane: Plane) -> Vec<String> {
    let (at, normal) = plane;
    let (doc, up) = cut(doc, frame, whole, plane);
    let (doc, down) = cut(doc, frame, whole, (at, normal.map(|c| -c)));
    let ev = run(&doc);
    for cut in [up, down] {
        if let Some(refused) = fixture::own_failure(&ev, cut) {
            return vec![format!("refused {:?}", refused.kind)];
        }
    }
    let read = ev.output_var(whole.0, whole.1).expect("the operand builds");
    let operand = ev.table(read).expect("the operand is named");
    let operand_body = body_of(&ev, whole.0, whole.1);

    let whole_part = (operand, operand_body);

    let mut out = Vec::new();
    for (half, turned) in [
        (SplitHalf::Above, SplitHalf::Below),
        (SplitHalf::Below, SplitHalf::Above),
    ] {
        let a = rows(&ev, (up, half), up, whole_part);
        let b = rows(&ev, (down, turned), up, whole_part);
        for (which, of, other) in [("one", &a, &b), ("the other", &b, &a)] {
            for row in of.iter().filter(|row| !other.contains(row)) {
                out.push(format!("{half:?}, {which} facing only: {row:?}"));
            }
        }
        for (cut, half) in [(up, half), (down, turned)] {
            let table = fixture::half(&ev, cut, half);
            let body = body_of(&ev, cut, half.port());
            for (name, was) in edges(operand) {
                let Some(Entry::Unique(r)) = table.denotes(name) else {
                    continue;
                };
                let EntityKey::Edge(is) = r.key else {
                    panic!("an edge's name denotes an edge: {name:?}")
                };
                let (long, longer) = (reach(operand_body, was), reach(body, is));
                if longer > long + 1e-6 {
                    out.push(format!("{half:?}: {name:?} grew from {long} to {longer}"));
                }
            }
        }
    }
    out
}

fn edges(table: &NameTable) -> impl Iterator<Item = (&StableName, EdgeKey)> {
    table.iter().filter_map(|(name, entry)| match entry {
        Entry::Unique(r) => match r.key {
            EntityKey::Edge(e) => Some((name, e)),
            _ => None,
        },
        Entry::Tied(_) => None,
    })
}

#[track_caller]
fn alike(what: &str, scene: Scene, plane: Plane) {
    let faults = faults(scene, plane);
    assert!(faults.is_empty(), "{what}:\n{}", faults.join("\n"));
}

const ACROSS: [f64; 3] = [1.0, 0.0, 0.0];

/// A bar and a post at its end that runs on below it and behind it.
fn bar_and_post() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, post) = block(doc(), (2.0, 2.5), (1.5, 2.5), 2.0);
    let (doc, bar) = block_on(doc, post, (0.0, 2.5), (1.0, 2.0), 1.5, 1.0);
    let (doc, whole) = union(doc, &[post, bar]);
    (doc, post, whole)
}

/// The plane through both inside corners of [`bar_and_post`].
const SLANT: Plane = ([0.0, 1.5, 1.5], [0.0, -1.0, 1.0]);

/// **Two inside corners end to end, with no chord between them**: two posts
/// under a bar, one corner line, two walls.
#[test]
fn a_line_along_two_inside_corners() {
    let ring = vec![(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)];
    let (doc, bar) = prism(doc(), ring, 1.0);
    let ring = vec![(0.0, -1.0), (0.9, -1.0), (0.9, 0.5), (0.0, 0.5)];
    let (doc, one) = prism(doc, ring, 0.5);
    let (doc, one) = slid(doc, bar, one, [0.0; 3]);
    let ring = vec![(0.5, -1.0), (0.9, -1.0), (0.9, 0.5), (-0.25, 0.5)];
    let (doc, two) = prism(doc, ring, 0.5);
    let (doc, two) = slid(doc, bar, two, [0.0, 0.0, 0.5]);
    let (doc, whole) = union(doc, &[bar, one, two]);
    let plane = ([0.0; 3], [1.0, -1.0, 0.0]);
    alike("two posts", (doc, bar, (whole, 0)), plane);
}

/// A bar and a post, stood along z, with a wedge on the bar's back whose
/// underside lies in the plane through the post's corner.
fn bar_post_and_wedge() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let ring = vec![(1.0, 1.5), (2.0, 1.5), (2.0, 2.5), (1.0, 2.5)];
    let (doc, bar) = prism(doc(), ring, 2.5);
    let ring = vec![(1.5, 0.0), (2.5, 0.0), (2.5, 2.0), (1.5, 2.0)];
    let (doc, post) = prism(doc, ring, 0.5);
    let (doc, post) = slid(doc, bar, post, [0.0, 0.0, 2.0]);
    let ring = vec![(2.0, 2.0), (2.4, 2.4), (2.0, 2.4)];
    let (doc, wedge) = prism(doc, ring, 1.0);
    let (doc, wedge) = slid(doc, bar, wedge, [0.0; 3]);
    let (doc, whole) = union(doc, &[bar, post, wedge]);
    (doc, bar, whole)
}

/// The plane through the corner of [`bar_post_and_wedge`].
const LEANING: Plane = ([1.5, 1.5, 0.0], [1.0, -1.0, 0.0]);

/// **A section that merged with a face of the part further along the plane.**
/// The bar and post stood along z, with a wedge on the bar's back whose
/// underside lies in the plane. The wedge is nowhere near the line, which is a
/// chord of the bar's underside. Red where it is named as a seam of the merged
/// face.
#[test]
fn a_line_beside_a_section_that_merged_further_along() {
    let (doc, bar, whole) = bar_post_and_wedge();
    alike("a wedge", (doc, bar, (whole, 0)), LEANING);
}

/// **The same, with a slot that parts the bar's underside.** One piece of it
/// runs along the corner, and says nothing of the corner's edge (`Keeps`). Its
/// chord there makes the other piece's chord one of two, so both state their
/// ends. Red where either half of that turns on the facing.
#[test]
fn a_parted_face_beside_a_section_that_merged_further_along() {
    let (doc, bar, whole) = bar_post_and_wedge();
    let ring = vec![(0.5, 1.0), (1.75, 1.0), (1.75, 1.75), (0.5, 1.75)];
    let (doc, slot) = prism(doc, ring, 0.3);
    let (doc, slot) = slid(doc, bar, slot, [0.0, 0.0, 1.2]);
    let (doc, slotted) = minus(doc, whole, slot);
    alike("a slotted wedge", (doc, bar, (slotted, 0)), LEANING);
}

/// **An edge of the part that runs on along an inside corner**, in a plane
/// that holds a face of the part: the edge for part, and drawn for the rest,
/// so a seam of its two faces. Red where the corner's edge counts as held.
#[test]
fn an_edge_that_runs_on_along_an_inside_corner() {
    let ring = vec![(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)];
    let (doc, bar) = prism(doc(), ring, 0.5);
    let ring = vec![(-1.0, 0.0), (0.0, 0.0), (1.0, 1.0), (-1.0, 1.0)];
    let (doc, ramp) = prism(doc, ring, 0.5);
    let (doc, ramp) = slid(doc, bar, ramp, [0.0, 0.0, -0.5]);
    let ring = vec![(0.0, -1.0), (0.9, -1.0), (0.9, 0.5), (0.0, 0.5)];
    let (doc, post) = prism(doc, ring, 0.5);
    let (doc, post) = slid(doc, bar, post, [0.0; 3]);
    let (doc, whole) = union(doc, &[bar, ramp, post]);
    let plane = ([0.0; 3], [1.0, -1.0, 0.0]);
    alike("a ramp", (doc, bar, (whole, 0)), plane);
}

/// **A face that the split merged on both sides of the line**: a shaft with a
/// flat, cut in the flat's plane. The section merges with the flat, and the
/// two pieces of the wall merge with each other. Red where the flat's own
/// edge keeps its name on the longer line.
#[test]
fn a_shaft_cut_along_its_flat() {
    let (doc, shaft) = rod(doc(), 1.0, 3.0);
    let (doc, waste) = block_on(doc, shaft, (0.6, 2.0), (-2.0, 2.0), 2.0, 2.0);
    let (doc, whole) = minus(doc, shaft, waste);
    let plane = ([0.6, 0.0, 0.0], ACROSS);
    alike("a flat", (doc, shaft, (whole, 0)), plane);
}

/// **A chord that runs on beside a merged wall**: a shaft and a lug, cut
/// through the corner where the lug's side leaves the wall.
#[test]
fn a_shaft_cut_through_the_corner_of_its_lug() {
    let (doc, shaft) = rod(doc(), 1.0, 3.0);
    let (doc, lug) = block_on(doc, shaft, (0.0, 2.0), (0.0, 0.8), 0.0, 1.0);
    let (doc, whole) = union(doc, &[shaft, lug]);
    let plane = ([0.6, 0.0, 0.0], ACROSS);
    alike("a lug", (doc, shaft, (whole, 0)), plane);
}

/// **A half cut again**, the first cut passing through the corners' length.
#[test]
fn a_half_cut_again_along_a_corner() {
    for half in [SplitHalf::Above, SplitHalf::Below] {
        let (doc, post, whole) = bar_and_post();
        let (doc, first) = cut(doc, post, (whole, 0), ([2.25, 0.0, 0.0], ACROSS));
        alike("a half", (doc, post, (first, half.port())), SLANT);
    }
}

/// **The pieces of the face beside the line.** A slot parts the bar's
/// underside in the half, and one piece's boundary runs along the corner's
/// edge. The half holds nothing of that edge, so the piece does not say it
/// keeps a stretch of it. Red where it does in the facing that holds the
/// original.
#[test]
fn the_pieces_of_a_face_beside_a_corner() {
    let (doc, post, whole) = bar_and_post();
    let (doc, slot) = block_on(doc, post, (0.5, 1.0), (0.0, 1.75), 0.0, 1.75);
    let (doc, slotted) = minus(doc, whole, slot);
    alike("a slot", (doc, post, (slotted, 0)), SLANT);
}
