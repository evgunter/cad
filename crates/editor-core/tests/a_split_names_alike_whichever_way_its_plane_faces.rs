//! **A split names a half alike whichever way its plane faces** (NS1,
//! `crates/editor-core/src/names/README.md`), and no name of the operand's
//! comes to denote more than it did (N1).
//!
//! Along an operand edge in the plane one half holds the edge itself and the
//! other a copy of it, and which is which follows the facing. So each scene
//! here has a plane that runs along one, is split both ways in one document,
//! and the two readings of each half are compared whole: every face, edge
//! and vertex, by its name and where it is.
//!
//! The last four tests ask which name a face takes: its own where the split
//! left it whole, and a piece's in each half where the split divided it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, run};
use crate::fixture::{self, insert, len, prism, slid};
use editor_core::{
    Bodies, BodyRead, Evaluation, LoopProgram, NameTable, Node, Operand, ProfileDoc,
    ProfileProgram, RecipeNodeId, RoleSeg, SplitHalf, StableName,
    names::{EntityKey, EntityKind, EntityRef, Entry},
};
use geom_core::{Point3, Tol};
use std::collections::BTreeMap;
use topo::{AtRestBody, Body, EdgeKey, FaceKey};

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
        centre: [len(0.0), len(0.0)],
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

fn at_rest(ev: &Evaluation<f64>, node: RecipeNodeId, port: u8) -> &AtRestBody<f64> {
    let value = ev.value(node).expect("the node builds");
    let framed = value.payload.output_body(port.into());
    framed.expect("the output is a body").holding().at_f64()
}

fn body_of(ev: &Evaluation<f64>, node: RecipeNodeId, port: u8) -> &Body<f64> {
    at_rest(ev, node, port)
}

/// The places of what a name denotes, one list for each candidate.
fn stands(body: &Body<f64>, entry: &Entry) -> Vec<Vec<Place>> {
    let mut at: Vec<_> = match entry {
        Entry::Unique(r) => vec![places(body, r.key)],
        Entry::Tied(of) => of.iter().map(|r| places(body, r.key)).collect(),
    };
    at.sort_unstable();
    at
}

/// Every name of a half with the places of what it names, the split's own id
/// read as `node`.
fn rows(
    ev: &Evaluation<f64>,
    (cut, half): (RecipeNodeId, SplitHalf),
    node: RecipeNodeId,
) -> Vec<(Vec<Vec<Place>>, String)> {
    let body = body_of(ev, cut, half.port());
    let mut out: Vec<_> = fixture::half(ev, cut, half)
        .iter()
        .map(|(name, entry)| {
            let said = format!("{name:?}").replace(&format!("{cut:?}"), &format!("{node:?}"));
            (stands(body, entry), said)
        })
        .collect();
    out.sort_unstable();
    out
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

    let mut out = Vec::new();
    for (half, turned) in [
        (SplitHalf::Above, SplitHalf::Below),
        (SplitHalf::Below, SplitHalf::Above),
    ] {
        let a = rows(&ev, (up, half), up);
        let b = rows(&ev, (down, turned), up);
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

/// The least and greatest of a face along each axis.
type Extent = [(f64, f64); 3];

/// The extent of each face of an output, and how far along `n` from `o` it
/// reaches, both read off its mesh: a curved face goes beyond its corners.
fn extents(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    port: u8,
    (o, n): Plane,
) -> BTreeMap<FaceKey, (Extent, (f64, f64))> {
    let mesh = mesh::tessellate(at_rest(ev, node, port), 1e-4, Tol::witness()).expect("it meshes");
    let of = |patch: &mesh::FacePatch| {
        let points = || {
            let corners = patch.triangles.iter().flatten();
            corners.map(|&i| mesh.positions[i as usize])
        };
        let span = |read: &dyn Fn(Point3<f64>) -> f64| {
            let none = (f64::INFINITY, f64::NEG_INFINITY);
            points()
                .map(read)
                .fold(none, |(a, b), x| (a.min(x), b.max(x)))
        };
        let along = [span(&|p| p.x), span(&|p| p.y), span(&|p| p.z)];
        let off = span(&|p| n[0] * (p.x - o[0]) + n[1] * (p.y - o[1]) + n[2] * (p.z - o[2]));
        (along, off)
    };
    mesh.patches
        .iter()
        .map(|patch| (patch.face, of(patch)))
        .collect()
}

/// Whether two extents are one, to within what the meshes leave out.
fn same(a: &Extent, b: &Extent) -> bool {
    let near = |x: f64, y: f64| (x - y).abs() < 1e-3;
    a.iter()
        .zip(b)
        .all(|(a, b)| near(a.0, b.0) && near(a.1, b.1))
}

/// The face that an entry holds.
///
/// # Panics
///
/// Where it is tied, or is no face: no scene that reads faces has a tie.
#[track_caller]
fn face_of(entry: &Entry) -> FaceKey {
    match entry {
        Entry::Unique(EntityRef {
            key: EntityKey::Face(f),
            ..
        }) => *f,
        other => panic!("one face: {other:?}"),
    }
}

/// The faces of an operand, each with where it stands, by whether a split's
/// plane leaves it whole.
struct Faces {
    whole: Vec<(StableName, Extent)>,
    divided: Vec<(StableName, Extent)>,
}

/// Whether `name` is a merged face's that holds some of `face`.
fn merges(name: &StableName, face: &StableName) -> bool {
    matches!(name.path.first(), Some(RoleSeg::Merged(of)) if of.contains(face))
}

/// Reads each face of the operand `of` in both halves of `cut`, whose plane is
/// `plane`. The plane divides a face that has points on each side of it, and
/// leaves any other whole. A whole one goes by its own name, in one half, and
/// by no other. A divided one goes by its own name in neither, and has a piece
/// in each, which may be merged with another face's. A face that lies in the
/// plane may be merged with the section, and is then passed over.
///
/// # Panics
///
/// Where a face goes by another name than that.
#[track_caller]
fn faces(ev: &Evaluation<f64>, of: RecipeNodeId, cut: RecipeNodeId, plane: Plane) -> Faces {
    let halves = [SplitHalf::Above, SplitHalf::Below].map(|h| {
        let stand = extents(ev, cut, h.port(), plane);
        (fixture::half(ev, cut, h), stand)
    });
    let operand = ev.table(ev.output_var(of, 0).expect("it builds"));
    let stand = extents(ev, of, 0, plane);
    let mut out = Faces {
        whole: Vec::new(),
        divided: Vec::new(),
    };
    for (face, entry) in operand.expect("it is named").iter() {
        if face.kind != EntityKind::Face {
            continue;
        }
        let (was, (least, most)) = stand[&face_of(entry)];
        let is_whole = !(least < -1e-5 && most > 1e-5);
        let named = |is: &dyn Fn(&StableName) -> bool| {
            halves.each_ref().map(|(table, stand)| -> Vec<Extent> {
                let hits = table.iter().filter(|(name, _)| is(name));
                hits.map(|(_, entry)| stand[&face_of(entry)].0).collect()
            })
        };
        let own = named(&|name| name == face).concat();
        let pieces = named(
            &|name| matches!(name.path.first(), Some(RoleSeg::SplitFragment { parent }) if **parent == *face),
        );
        let merged = named(&|name| merges(name, face));
        let none = |at: &[Vec<Extent>; 2]| at.iter().all(Vec::is_empty);
        let in_plane = least > -1e-5 && most < 1e-5;
        if in_plane && own.is_empty() && none(&pieces) && !none(&merged) {
            continue;
        }
        let itself = matches!(own.as_slice(), [is] if same(is, &was));
        let in_each = (0..2).all(|i| !pieces[i].is_empty() || !merged[i].is_empty());
        if is_whole && itself && none(&pieces) && none(&merged) {
            out.whole.push((face.clone(), was));
        } else if !is_whole && own.is_empty() && in_each {
            out.divided.push((face.clone(), was));
        } else {
            panic!(
                "{face:?} at {was:?} is itself at {own:?}, with pieces at {pieces:?}, \
                 merged at {merged:?}"
            );
        }
    }
    out
}

/// **A face is whole or in pieces, and says which**, in both facings. The
/// plane touches two faces of the post along an edge, and goes through others.
/// A divided face has a piece in each half, and none takes the face's own name
/// for being the only one in its half. Red where a whole face is called a
/// piece of itself.
#[test]
fn a_face_is_whole_in_one_half_or_a_piece_in_each() {
    let (doc, post, whole) = bar_and_post();
    let (at, normal) = SLANT;
    let (doc, up) = cut(doc, post, (whole, 0), SLANT);
    let (doc, down) = cut(doc, post, (whole, 0), (at, normal.map(|c| -c)));
    let ev = run(&doc);
    let [up, down] = [up, down].map(|cut| faces(&ev, whole, cut, SLANT));
    assert!(!up.whole.is_empty() && !up.divided.is_empty());
    assert_eq!(up.whole, down.whole);
    assert_eq!(up.divided, down.divided);
}

/// **A piece that is alone in its half says that it is a piece, where the rest
/// of its face is merged.** A shaft's wall is two faces, and a slot takes away
/// one of the two seams between them above a collar. Above the plane what is
/// left of the two merges. Below it each has one piece, which is not the whole
/// wall. Red where a merged face does not count as holding the faces it is
/// merged from: each wall's own name then reads as a shorter piece of it.
#[test]
fn a_piece_is_a_piece_where_the_rest_of_its_face_is_merged() {
    for normal in [[0.0, 0.0, 1.0], [0.2, 0.1, 1.0]] {
        let (doc, shaft) = rod(doc(), 1.0, 3.0);
        let (doc, waste) = block_on(doc, shaft, (-2.0, -0.8), (-0.3, 0.3), 1.0, 3.0);
        let (doc, slotted) = minus(doc, shaft, waste);
        let at = [0.0, 0.0, 2.0];
        let scene = (doc.clone(), shaft, (slotted, 0));
        alike("a slotted shaft", scene, (at, normal));

        let (doc, cut) = cut(doc, shaft, (slotted, 0), (at, normal));
        let ev = run(&doc);
        let faces = faces(&ev, slotted, cut, (at, normal));
        let is_merged = |(face, _): &&(StableName, Extent)| {
            let above = fixture::half(&ev, cut, SplitHalf::Above);
            above.iter().any(|(name, _)| merges(name, face))
        };
        assert_eq!(faces.divided.iter().filter(is_merged).count(), 2);
    }
}

/// **A curved face that the plane touches is whole.** A shaft's wall, along a
/// line in the middle of it, and along the rim under a narrower shaft. The
/// plane divides a tower beside the shaft, in both.
#[test]
fn a_curved_face_that_the_plane_touches_is_whole() {
    let (beside, shaft) = rod(doc(), 1.0, 3.0);
    let (beside, arm) = block_on(beside, shaft, (-2.0, 0.0), (-0.5, 0.5), 0.0, 1.0);
    let (beside, tower) = block_on(beside, shaft, (-2.5, -1.5), (-0.5, 3.0), 0.0, 1.0);
    let (beside, whole) = union(beside, &[shaft, arm, tower]);
    let along = ([0.0, 1.0, 0.0], [0.0, 1.0, 0.0]);

    let (under, low) = rod(doc(), 1.0, 1.0);
    let (under, high) = rod(under, 0.5, 2.0);
    let (under, high) = slid(under, low, high, [0.0; 3]);
    let (under, foot) = block_on(under, low, (0.0, 2.0), (-0.3, 0.3), 0.0, 0.5);
    let (under, tower) = block_on(under, low, (1.5, 2.0), (-0.3, 0.3), 0.0, 1.5);
    let (under, stepped) = union(under, &[low, high, foot, tower]);
    let across = ([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);

    for (what, (doc, frame, whole), plane) in [
        ("a tangent plane", (beside, shaft, whole), along),
        ("a step", (under, low, stepped), across),
    ] {
        alike(what, (doc.clone(), frame, (whole, 0)), plane);
        let (doc, cut) = cut(doc, frame, (whole, 0), plane);
        let faces = faces(&run(&doc), whole, cut, plane);
        assert!(!faces.whole.is_empty() && !faces.divided.is_empty());
    }
}

/// **A divided face that a boolean joins again is not the face it was.** The
/// union of a split's two halves has every face of the part where it was. A
/// face that the split left whole is still read by its own name there. One
/// that it divided is named from its pieces.
#[test]
fn a_divided_face_that_a_union_joins_again_is_named_from_its_pieces() {
    let (at, normal) = SLANT;
    for plane in [SLANT, (at, normal.map(|c| -c))] {
        let (doc, post, whole) = bar_and_post();
        let (doc, cut) = cut(doc, post, (whole, 0), plane);
        let halves = [0, 1].map(|port| BodyRead::plain(Operand::Output { node: cut, port }));
        let members = Bodies::spelled(halves.to_vec());
        let (doc, joined) = insert(doc, Node::Union { members });
        let ev = run(&doc);
        if let Some(refused) = fixture::own_failure(&ev, joined) {
            panic!("the halves join: {:?}", refused.kind);
        }
        let (table, stand) = (fixture::table(&ev, joined), extents(&ev, joined, 0, plane));
        let faces = faces(&ev, whole, cut, plane);
        let read_as = |face: &StableName| -> Vec<Extent> {
            let of_face = |name: &StableName| matches!(name.path.as_slice(), [RoleSeg::From { of, .. }] if **of == *face);
            let hits = table.iter().filter(|(name, _)| of_face(name));
            hits.map(|(_, entry)| stand[&face_of(entry)].0).collect()
        };
        for (face, was) in &faces.whole {
            assert!(
                matches!(read_as(face).as_slice(), [is] if same(is, was)),
                "{face:?}"
            );
        }
        for (face, was) in &faces.divided {
            assert!(read_as(face).is_empty(), "{face:?}");
            let again = table.iter().find(|(name, entry)| {
                name.kind == EntityKind::Face && same(&stand[&face_of(entry)].0, was)
            });
            let (name, _) = again.expect("the union joins its pieces");
            let from_pieces = format!("SplitFragment {{ parent: {face:?} }}");
            assert!(format!("{name:?}").contains(&from_pieces), "{name:?}");
        }
    }
}
