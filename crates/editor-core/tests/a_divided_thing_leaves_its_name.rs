//! **What a name cites bare, its entity has alone** (`names/README.md`, N2):
//! an edit divides a thing that is selected, and no part of it may have the
//! name that the whole had. Each edit here moves one body by its values, so that
//! nothing is renamed below.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{desc, ends, insert, len, len2, out, point, run, scl};
use crate::resolve_group_membership::{Placed, moved};
use editor_core::names::{EntityKey, Entry, Qualifier};
use editor_core::{
    Bodies, EntityKind, Evaluation, LoopProgram, NamePat, Node, ProfileDoc, ProfileProgram,
    ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, Resolution, RoleSeg, RunCtx, SegPat,
    SegTag, StableName, VarId, resolve,
};
use geom_core::Tol;

type Box3 = [(f64, f64); 3];

fn named(label: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(label, Tol::witness())
}

fn extruded(
    doc: ProfileDoc,
    profile: ProfileProgram<editor_core::Formula>,
    dz: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(profile));
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(dz),
            slide: editor_core::straight(),
        },
    )
}

/// A block about its own origin's corner, stood at `at` against `root`.
fn block(doc: ProfileDoc, root: RecipeNodeId, [x, y, z]: Box3) -> (ProfileDoc, Placed) {
    let (dx, dy) = (x.1 - x.0, y.1 - y.0);
    let profile = desc(vec![vec![(0.0, 0.0), (dx, 0.0), (dx, dy), (0.0, dy)]]);
    let (doc, body) = extruded(doc, profile, z.1 - z.0);
    stood(doc, root, body, [x.0, y.0, z.0])
}

fn stood(
    doc: ProfileDoc,
    target: RecipeNodeId,
    body: RecipeNodeId,
    at: [f64; 3],
) -> (ProfileDoc, Placed) {
    let (doc, placement) = crate::fixture::slid(doc, target, body, at);
    (
        doc,
        Placed {
            placement,
            target,
            body,
            at,
        },
    )
}

/// A disc about its own origin.
fn disc(radius: f64) -> ProfileProgram<editor_core::Formula> {
    ProfileProgram {
        loops: vec![LoopProgram::circle(0.0, 0.0, radius).unwrap().into()],
        ids: Vec::new(),
        on: None,
    }
}

/// The extent of each entity that `name` is on in the body at `read`.
fn holds(ev: &Evaluation<f64>, read: VarId, name: &StableName) -> Vec<Box3> {
    match ev.table(read).expect("a table").lookup(name) {
        None => Vec::new(),
        Some(Entry::Unique(e)) => vec![extent(ev, read, e.key)],
        Some(Entry::Tied(es)) => es.iter().map(|e| extent(ev, read, e.key)).collect(),
    }
}

fn extent(ev: &Evaluation<f64>, read: VarId, of: EntityKey) -> Box3 {
    let body = &crate::fixture::in_space(ev.read_body(read, 0).unwrap().unwrap());
    let vertices: Vec<_> = match of {
        EntityKey::Edge(e) => ends(body, e).to_vec(),
        of => unreachable!("{of:?}: only edges are asked for"),
    };
    let points: Vec<[f64; 3]> = vertices
        .iter()
        .map(|&v| point(body, v).to_array())
        .collect();
    [0, 1, 2].map(|i| {
        let along = || points.iter().map(move |p| p[i]);
        (
            along().fold(f64::MAX, f64::min),
            along().fold(f64::MIN, f64::max),
        )
    })
}

fn near(a: &Box3, b: &Box3) -> bool {
    a.iter()
        .zip(b)
        .all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6)
}

/// The one name of the edge at `read` over `at`.
fn name_at(ev: &Evaluation<f64>, read: VarId, at: Box3) -> StableName {
    let found: Vec<StableName> = ev
        .table(read)
        .expect("a table")
        .iter()
        .filter(|(_, entry)| {
            let Entry::Unique(e) = entry else {
                return false;
            };
            matches!(e.key, EntityKey::Edge(_)) && near(&extent(ev, read, e.key), &at)
        })
        .map(|(name, _)| name.clone())
        .collect();
    assert_eq!(found.len(), 1, "one entity over {at:?}");
    found[0].clone()
}

/// **`what`, selected over `whole`, is on nothing once `mover` has gone `by` and
/// divided it into `parts`**, and the refusal offers both.
fn leaves(
    what: &str,
    (doc, read, mover): (ProfileDoc, VarId, Placed),
    by: [f64; 3],
    whole: Box3,
    parts: [Box3; 2],
) -> [StableName; 3] {
    let before = run(&doc, &Default::default());
    let name = name_at(&before, read, whole);
    let doc = moved(doc, &mover, by);
    let after = run(&doc, &Default::default());
    let parts = parts.map(|part| name_at(&after, read, part));
    let on = holds(&after, read, &name);
    assert!(
        on.is_empty(),
        "{what}: the name of the whole {whole:?} is on {on:?}"
    );
    let ctx = RunCtx {
        doc: &doc,
        eval: &after,
    };
    let Resolution::Failed(refused) = resolve(ctx, read, &name).unwrap() else {
        panic!("{what}: a selection of the whole resolves");
    };
    for part in &parts {
        let offers = &refused.offers;
        assert!(
            offers.contains(part),
            "{what}: {part:?} is not among {offers:?}"
        );
    }
    let [one, other] = parts;
    [name, one, other]
}

/// The one body of `node`.
fn of_one(doc: ProfileDoc, node: RecipeNodeId, mover: Placed) -> (ProfileDoc, VarId, Placed) {
    let read = out(&doc, node);
    (doc, read, mover)
}

/// A straight run along x, at one y and z.
fn along_x(x: (f64, f64), y: f64, z: f64) -> Box3 {
    [x, (y, y), (z, z)]
}

/// Two flush blocks have one edge along their fronts, named for the set of the
/// two. A third comes to stand across the second's.
#[test]
fn a_set_of_flush_edges() {
    let doc = named("a set of flush edges");
    let square = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let (doc, a) = extruded(doc, desc(vec![square]), 1.0);
    let (doc, b) = block(doc, a, [(4.0, 8.0), (0.0, 4.0), (0.0, 1.0)]);
    let (doc, c) = block(doc, a, [(5.0, 6.0), (1.0, 3.0), (0.5, 2.0)]);
    let members = vec![a.into(), b.placement.into(), c.placement.into()];
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members),
        },
    );
    leaves(
        "a set of flush edges",
        of_one(doc, u, c),
        [0.0, -2.0, 0.0],
        along_x((0.0, 8.0), 0.0, 1.0),
        [along_x((0.0, 5.0), 0.0, 1.0), along_x((6.0, 8.0), 0.0, 1.0)],
    );
}

/// The cube `0..1` on each axis, out of a STEP file.
fn imported_cube(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let file = include_bytes!("../../step-export/tests/fixtures/cube.step");
    insert(
        doc,
        Node::Import {
            file: editor_core::ImportFile::new(&file[..]),
            uncertainty: editor_core::ImportUncertainty::Declared,
            id: None,
        },
    )
}

/// Whether `of` is a name of an imported cell.
fn is_imported(of: &StableName) -> bool {
    matches!(of.path.as_slice(), [RoleSeg::Imported(_)])
}

/// [`a_seam_along_a_partly_merged_wall`], of an imported face: two cuts end an
/// imported cube in one plane, and a bore comes to stand across the edge that
/// they give its top.
#[test]
fn a_seam_of_an_imported_face() {
    let doc = named("a seam of an imported face");
    let (doc, a) = imported_cube(doc);
    let (doc, bore) = extruded(doc, disc(0.125), 2.0);
    let (doc, bore) = stood(doc, a, bore, [0.25, 0.625, -0.5]);
    let (doc, bored) = cut(doc, a, bore.placement);
    let (doc, first) = block(doc, a, [(0.5, 1.5), (-1.0, 0.25), (-0.5, 1.5)]);
    let (doc, stepped) = cut(doc, bored, first.placement);
    let (doc, second) = block(doc, a, [(0.5, 1.5), (-1.0, 1.5), (-0.5, 1.5)]);
    let (doc, end) = cut(doc, stepped, second.placement);
    let top = |y| [(0.5, 0.5), y, (1.0, 1.0)];
    let names = leaves(
        "a seam of an imported face",
        of_one(doc, end, bore),
        [0.25, 0.0, 0.0],
        top((0.0, 1.0)),
        [top((0.0, 0.5)), top((0.75, 1.0))],
    );
    for name in &names {
        assert!(
            matches!(&name.path[0], RoleSeg::Seam { a, b, .. } if is_imported(a) || is_imported(b)),
            "{name:?}"
        );
    }
    assert_eq!(names.each_ref().map(says_its_ends), [false, true, true]);
}

/// [`a_set_of_flush_edges`], the first of which is an imported block's.
#[test]
fn a_set_of_an_imported_edge_and_a_flush_one() {
    let doc = named("a set of an imported edge and a flush one");
    let (doc, a) = imported_cube(doc);
    let (doc, b) = block(doc, a, [(1.0, 2.0), (0.0, 1.0), (0.0, 1.0)]);
    let (doc, c) = block(doc, a, [(1.25, 1.5), (0.25, 0.75), (0.5, 2.0)]);
    let (doc, u) = united(doc, &[a, b.placement, c.placement]);
    let names = leaves(
        "a set of an imported edge and a flush one",
        of_one(doc, u, c),
        [0.0, -0.5, 0.0],
        along_x((0.0, 2.0), 0.0, 1.0),
        [
            along_x((0.0, 1.25), 0.0, 1.0),
            along_x((1.5, 2.0), 0.0, 1.0),
        ],
    );
    // The part over the second block alone is named for that block's edge.
    for name in &names[..2] {
        let [RoleSeg::Merged(set), ..] = name.path.as_slice() else {
            panic!("{name:?}")
        };
        let cites = |n: &StableName| match n.path.as_slice() {
            [RoleSeg::From { of, .. }] => is_imported(of),
            _ => false,
        };
        assert!(set.iter().any(cites), "{name:?}");
    }
}

/// The seam of a step's wall on a slab runs up z. For z in 0..3 a third member has
/// both the floor and the wall there, so the seam runs along its edge. A block hidden
/// in the step comes out across the seam in that stretch.
#[test]
fn a_seam_partly_along_a_members_edge() {
    let doc = named("a seam partly along a member's edge");
    let slab = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 1.0), (0.0, 1.0)];
    let (doc, a) = extruded(doc, desc(vec![slab]), 8.0);
    let (doc, p) = block(doc, a, [(2.0, 4.0), (0.5, 2.0), (0.0, 8.0)]);
    let ell = vec![
        (1.0, 0.25),
        (3.0, 0.25),
        (3.0, 2.0),
        (2.0, 2.0),
        (2.0, 1.0),
        (1.0, 1.0),
    ];
    let (doc, q) = extruded(doc, desc(vec![ell]), 3.0);
    let (doc, q) = stood(doc, a, q, [0.0; 3]);
    let (doc, r) = block(doc, a, [(2.5, 3.5), (0.75, 1.75), (1.0, 2.0)]);
    let members = [a, p.placement, q.placement, r.placement]
        .map(Into::into)
        .to_vec();
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members),
        },
    );
    let up = |z| [(2.0, 2.0), (1.0, 1.0), z];
    leaves(
        "a seam partly along a member's edge",
        of_one(doc, u, r),
        [-1.0, 0.0, 0.0],
        up((0.0, 8.0)),
        [up((0.0, 1.0)), up((2.0, 8.0))],
    );
}

/// `from` cut by `tool`.
fn cut(doc: ProfileDoc, from: RecipeNodeId, tool: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Subtract {
            from: from.into(),
            tool: tool.into(),
        },
    )
}

/// `members` in one union.
fn united(doc: ProfileDoc, members: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let members = members.iter().map(|&m| m.into()).collect();
    insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members),
        },
    )
}

/// What comes after the operation that names the edge.
#[derive(Clone, Copy, Debug)]
enum Then {
    Nothing,
    /// A pocket in the top.
    Cut,
    /// A block standing on the top.
    Union,
}

/// `body` with `then` done to its top, at z = 1, over x and y from `at`.
fn then(
    doc: ProfileDoc,
    (root, body): (RecipeNodeId, RecipeNodeId),
    at: (f64, f64),
    then: Then,
) -> (ProfileDoc, RecipeNodeId) {
    let over = |z| [(at.0, at.0 + 0.5), (at.1, at.1 + 0.5), z];
    match then {
        Then::Nothing => (doc, body),
        Then::Cut => {
            let (doc, pocket) = block(doc, root, over((0.75, 1.5)));
            cut(doc, body, pocket.placement)
        }
        Then::Union => {
            let (doc, post) = block(doc, root, over((0.75, 1.5)));
            united(doc, &[body, post.placement])
        }
    }
}

/// Two cuts whose left walls lie in the plane x = 7 end a plate, the first for y
/// in 0..1 alone, and the bore of a hole comes to stand across the edge there. The
/// refusal offers both parts past an operation that wraps their names, too.
#[test]
fn a_seam_along_a_partly_merged_wall() {
    seam_along_a_partly_merged_wall(Then::Nothing);
}

#[test]
fn a_seam_along_a_partly_merged_wall_and_an_operation_after() {
    for after in [Then::Cut, Then::Union] {
        seam_along_a_partly_merged_wall(after);
    }
}

fn seam_along_a_partly_merged_wall(after: Then) {
    let plate = vec![(0.0, 0.0), (12.0, 0.0), (12.0, 4.0), (0.0, 4.0)];
    let doc = named("a seam along a partly merged wall");
    let (doc, a) = extruded(doc, desc(vec![plate]), 1.0);
    let (doc, bore) = extruded(doc, disc(1.0), 2.0);
    let (doc, bore) = stood(doc, a, bore, [3.0, 2.0, -0.5]);
    let (doc, bored) = cut(doc, a, bore.placement);
    let (doc, first) = block(doc, a, [(7.0, 13.0), (-1.0, 1.0), (-0.5, 1.5)]);
    let (doc, stepped) = cut(doc, bored, first.placement);
    let (doc, second) = block(doc, a, [(7.0, 13.0), (-1.0, 5.0), (-0.5, 1.5)]);
    let (doc, end) = cut(doc, stepped, second.placement);
    let (doc, end) = then(doc, (a, end), (0.5, 0.5), after);
    let top = |y| [(7.0, 7.0), y, (1.0, 1.0)];
    let names = leaves(
        &format!("a seam along a partly merged wall, then {after:?}"),
        of_one(doc, end, bore),
        [4.0, 0.5, 0.0],
        top((0.0, 4.0)),
        [top((0.0, 1.5)), top((3.5, 4.0))],
    );
    // A pattern leaves out which stretch a name is of, so it finds all three.
    if matches!(after, Then::Nothing) {
        let seam = SegPat::tag(SegTag::Seam).of([NamePat::any(), NamePat::any()]);
        let seam = NamePat::of_kind(EntityKind::Edge).seg(seam);
        for name in &names {
            assert!(seam.matches(name), "{name:?}");
        }
    }
}

/// A plate with a post against its side, and a pocket cut in from that side. The
/// post hides a stretch of the edge between the side and the pocket's floor, once
/// it is slid there, and a second cut through the post shows a part of that again.
/// So the edge that the first cut made has company only in the second's result.
fn a_pocket_beside_a_post(after: Then) -> (ProfileDoc, RecipeNodeId, Placed) {
    let doc = named("a seam of an earlier cut");
    let plate = vec![(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)];
    let (doc, a) = extruded(doc, desc(vec![plate]), 1.0);
    let (doc, post) = block(doc, a, [(-1.0, 0.0), (4.0, 7.5), (0.25, 2.0)]);
    let (doc, u) = united(doc, &[a, post.placement]);
    let (doc, pocket) = block(doc, a, [(0.0, 4.0), (1.0, 4.0), (0.5, 1.5)]);
    let (doc, first) = cut(doc, u, pocket.placement);
    let (doc, through) = block(doc, a, [(-1.0, 0.0), (3.0, 4.25), (0.25, 2.25)]);
    let (doc, second) = cut(doc, first, through.placement);
    let (doc, end) = then(doc, (a, second), (6.0, 6.0), after);
    (doc, end, post)
}

/// The edge between a plate's side and its pocket's floor, over `y`.
fn along_the_pocket(y: (f64, f64)) -> Box3 {
    [(0.0, 0.0), y, (0.5, 0.5)]
}

/// **An edge that an earlier operation named as a seam is asked what a seam is
/// asked**: its name cites the two walls still.
#[test]
fn a_seam_of_an_earlier_cut() {
    seam_of_an_earlier_cut(Then::Nothing);
}

#[test]
fn a_seam_of_an_earlier_cut_and_an_operation_after() {
    for after in [Then::Cut, Then::Union] {
        seam_of_an_earlier_cut(after);
    }
}

fn seam_of_an_earlier_cut(after: Then) {
    let (doc, end, post) = a_pocket_beside_a_post(after);
    leaves(
        &format!("a seam of an earlier cut, then {after:?}"),
        of_one(doc, end, post),
        [0.0, -2.0, 0.0],
        along_the_pocket((1.0, 4.0)),
        [along_the_pocket((1.0, 2.0)), along_the_pocket((3.0, 4.0))],
    );
}

/// A seam of an earlier cut that has its line to itself keeps its name past a cut
/// elsewhere.
#[test]
fn a_seam_of_an_earlier_cut_alone_on_its_line() {
    let (doc, end, _) = a_pocket_beside_a_post(Then::Nothing);
    let one = |doc: &ProfileDoc, node| {
        let ev = run(doc, &Default::default());
        name_at(&ev, out(doc, node), along_the_pocket((1.0, 4.0)))
    };
    let name = one(&doc, end);
    assert!(!says_its_ends(&name));
    let (doc, after, _) = a_pocket_beside_a_post(Then::Cut);
    assert_eq!(one(&doc, after).path, name.path);
}

/// Two flush bars and a post in one union, whose set-named edge a later cut gives
/// company: it takes a part of the post away, over the second bar's edge.
#[test]
fn a_set_of_an_earlier_union() {
    set_of_an_earlier_union(Then::Nothing);
}

#[test]
fn a_set_of_an_earlier_union_and_an_operation_after() {
    for after in [Then::Cut, Then::Union] {
        set_of_an_earlier_union(after);
    }
}

fn set_of_an_earlier_union(after: Then) {
    let doc = named("a set of an earlier union");
    let bar = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let (doc, a) = extruded(doc, desc(vec![bar]), 1.0);
    let (doc, b) = block(doc, a, [(4.0, 8.0), (0.0, 4.0), (0.0, 1.0)]);
    let (doc, post) = block(doc, a, [(5.0, 8.0), (-1.0, 0.0), (-0.75, 0.75)]);
    let (doc, u) = united(doc, &[a, b.placement, post.placement]);
    let (doc, through) = block(doc, a, [(6.0, 8.5), (-1.0, 0.0), (0.25, 2.25)]);
    let (doc, end) = cut(doc, u, through.placement);
    let (doc, end) = then(doc, (a, end), (1.0, 2.0), after);
    let front = |x| along_x(x, 0.0, 1.0);
    leaves(
        &format!("a set of an earlier union, then {after:?}"),
        of_one(doc, end, post),
        [0.0, 0.0, 1.25],
        front((0.0, 8.0)),
        [front((0.0, 5.0)), front((6.0, 8.0))],
    );
}

/// The inner edge of a rebate runs along an edge of the body for z in 0..4 and
/// along one of the tool that cuts the rest of it for z in 4..8. The same tool has
/// a block that comes to stand across it.
#[test]
fn a_set_of_an_edge_and_a_tools() {
    let doc = named("a set of an edge and a tool's");
    let ell = vec![
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (2.0, 2.0),
        (2.0, 4.0),
        (0.0, 4.0),
    ];
    let (doc, a) = extruded(doc, desc(vec![ell]), 4.0);
    let (doc, rest) = block(doc, a, [(0.0, 4.0), (0.0, 4.0), (4.0, 8.0)]);
    let (doc, body) = united(doc, &[a, rest.placement]);
    let (doc, rebate) = block(doc, a, [(2.0, 5.0), (2.0, 5.0), (4.0, 9.0)]);
    let (doc, bridge) = block(doc, a, [(4.5, 5.0), (4.5, 5.0), (0.5, 9.0)]);
    let (doc, across) = block(doc, a, [(3.0, 7.0), (3.0, 7.0), (1.0, 2.0)]);
    let tool = [rebate.placement, bridge.placement, across.placement];
    let (doc, tool) = united(doc, &tool);
    let (doc, end) = cut(doc, body, tool);
    let up = |z| [(2.0, 2.0), (2.0, 2.0), z];
    leaves(
        "a set of an edge and a tool's",
        of_one(doc, end, across),
        [-2.0, -2.0, 0.0],
        up((0.0, 8.0)),
        [up((0.0, 1.0)), up((2.0, 8.0))],
    );
}

/// A bar has a step at height 1 for x in 4..5, and one box trims the rest of its top
/// to that height, so the trimmed top and the step's are one face. A slot from below
/// comes through that top, below the bar's own, so that nothing upstream is in two.
/// The edge along the front lies partly along the step's own.
#[test]
fn an_edge_along_a_top_trimmed_flush_with_a_step() {
    let doc = named("an edge along a top trimmed flush with a step");
    let bar = vec![
        (0.0, 0.0),
        (5.0, 0.0),
        (5.0, 1.0),
        (4.0, 1.0),
        (4.0, 1.25),
        (0.0, 1.25),
    ];
    let (doc, a) = extruded(doc, desc(vec![bar]), 2.0);
    let (doc, slot) = block(doc, a, [(1.5, 2.5), (-1.0, 0.75), (-0.5, 2.5)]);
    let (doc, slotted) = cut(doc, a, slot.placement);
    let (doc, trim) = block(doc, a, [(-1.0, 6.0), (1.0, 3.0), (-0.5, 2.5)]);
    let (doc, end) = cut(doc, slotted, trim.placement);
    leaves(
        "an edge along a top trimmed flush with a step",
        of_one(doc, end, slot),
        [0.0, 0.35, 0.0],
        along_x((0.0, 5.0), 1.0, 2.0),
        [along_x((0.0, 1.5), 1.0, 2.0), along_x((2.5, 5.0), 1.0, 2.0)],
    );
}

/// Whether `name` says which stretch of its edge it is.
fn says_its_ends(name: &StableName) -> bool {
    name.path.last().is_some_and(states_ends)
}

/// Whether `seg` states ends.
fn states_ends(seg: &RoleSeg) -> bool {
    matches!(seg, RoleSeg::Fragment(Qualifier::Ends(_)))
}

/// The upright edges of a half disc of radius 5 on `x >= 0`, 4 high, both
/// between its flat and its round wall.
const FLAT_TO_ROUND: [Box3; 2] = [
    [(0.0, 0.0), (-5.0, -5.0), (0.0, 4.0)],
    [(0.0, 0.0), (5.0, 5.0), (0.0, 4.0)],
];

fn half_disc(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let arc = ProgramArcData::Bulge {
        target: ProgramTarget::Point(len2([0.0, 5.0])),
        b: scl(1.0),
    };
    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, -5.0])),
        ProgramStep::ArcTo(arc),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let profile = ProfileProgram {
        loops: vec![outline.into()],
        ids: Vec::new(),
        on: None,
    };
    extruded(doc, profile, 4.0)
}

/// **Two whole edges of one member are two lines, though the same two walls are
/// beside both**: neither holds any part of the other. So a cut elsewhere, or a
/// member that stands elsewhere, renames neither.
#[test]
fn two_whole_edges_between_two_walls_keep_their_names() {
    let (doc, d) = half_disc(named("two whole edges between two walls"));
    let own = |doc: &ProfileDoc, node| {
        let ev = run(doc, &Default::default());
        let read = out(doc, node);
        FLAT_TO_ROUND.map(|at| name_at(&ev, read, at))
    };
    let [near, far] = own(&doc, d);
    assert!(near != far && !says_its_ends(&near) && !says_its_ends(&far));

    let (cut_doc, pocket) = block(doc.clone(), d, [(1.0, 2.0), (-1.0, 1.0), (3.0, 5.0)]);
    let (cut_doc, one) = cut(cut_doc, d, pocket.placement);
    assert_eq!(own(&cut_doc, one), [near.clone(), far.clone()], "one cut");
    let (cut_doc, pocket) = block(cut_doc, d, [(3.0, 3.5), (-1.0, 1.0), (3.0, 5.0)]);
    let (cut_doc, two) = cut(cut_doc, one, pocket.placement);
    assert_eq!(own(&cut_doc, two), [near, far], "two cuts");

    let united = |posts: &[(f64, f64)]| {
        let mut doc = doc.clone();
        let mut members = vec![d.into()];
        for &x in posts {
            let (next, post) = block(doc, d, [x, (-1.0, 1.0), (3.0, 5.0)]);
            doc = next;
            members.push(post.placement.into());
        }
        let (doc, u) = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(members),
            },
        );
        own(&doc, u).map(|n| n.path.clone())
    };
    // The union's own node differs with its members, so the paths are compared.
    let one = united(&[(1.0, 2.0)]);
    assert!(!one.iter().flatten().any(states_ends), "whole, so bare");
    assert_eq!(one, united(&[(1.0, 2.0), (3.0, 3.5)]));
}

/// Two bars and a filler between them are flush, and a post stands on the filler,
/// flush with their fronts, so that both bars' front edges are whole, on one line,
/// between the same two walls. Each is named for its own bar's edge alone. The post
/// goes along the line, and where it stands on a bar that bar's name is on nothing.
#[test]
fn whole_edges_of_two_members_on_one_line() {
    let doc = named("whole edges of two members on one line");
    let bar = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let (doc, a) = extruded(doc, desc(vec![bar]), 1.0);
    let (doc, b) = block(doc, a, [(5.0, 9.0), (0.0, 4.0), (0.0, 1.0)]);
    let (doc, f) = block(doc, a, [(4.0, 5.0), (0.0, 4.0), (0.0, 1.0)]);
    let (doc, p) = block(doc, a, [(4.0, 5.0), (0.0, 1.0), (0.5, 2.0)]);
    let members = [a, b.placement, f.placement, p.placement]
        .map(Into::into)
        .to_vec();
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members),
        },
    );
    let read = out(&doc, u);
    let front = |x| along_x(x, 0.0, 1.0);
    let ev = run(&doc, &Default::default());
    let left = name_at(&ev, read, front((0.0, 4.0)));
    let right = name_at(&ev, read, front((5.0, 9.0)));
    assert!(left != right && !says_its_ends(&left) && !says_its_ends(&right));

    // By, the parts there are then, and what each bar's name is on.
    let whole = |x| vec![front(x)];
    for (by, parts, on_left, on_right) in [
        (-1.0, [(0.0, 3.0), (4.0, 9.0)], vec![], vec![]),
        (1.0, [(0.0, 5.0), (6.0, 9.0)], vec![], vec![]),
        (0.5, [(0.0, 4.5), (5.5, 9.0)], vec![], vec![]),
        (-0.5, [(0.0, 3.5), (4.5, 9.0)], vec![], vec![]),
        (
            0.0,
            [(0.0, 4.0), (5.0, 9.0)],
            whole((0.0, 4.0)),
            whole((5.0, 9.0)),
        ),
    ] {
        let ev = run(&moved(doc.clone(), &p, [by, 0.0, 0.0]), &Default::default());
        for part in parts {
            name_at(&ev, read, front(part));
        }
        assert_eq!(holds(&ev, read, &left), on_left, "the left bar's, by {by}");
        assert_eq!(
            holds(&ev, read, &right),
            on_right,
            "the right bar's, by {by}"
        );
    }
}

/// Two bars overlap along one line. Where the post stands at an end of one, that
/// one's edge is whole and holds the overlap, and the other is partly gone into it.
/// No move leaves a bar's name on an edge that is not the whole of the bar's.
#[test]
fn a_whole_edge_and_one_partly_gone_into_it() {
    let doc = named("a whole edge and one partly gone into it");
    let bar = vec![(0.0, 0.0), (5.0, 0.0), (5.0, 4.0), (0.0, 4.0)];
    let (doc, a) = extruded(doc, desc(vec![bar]), 1.0);
    let (doc, b) = block(doc, a, [(3.0, 9.0), (0.0, 4.0), (0.0, 1.0)]);
    let (doc, p) = block(doc, a, [(5.0, 5.5), (0.0, 1.0), (0.5, 2.0)]);
    let members = [a, b.placement, p.placement].map(Into::into).to_vec();
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members),
        },
    );
    let read = out(&doc, u);
    let front = |x| along_x(x, 0.0, 1.0);
    let at_the_end = run(&doc, &Default::default());
    let left = name_at(&at_the_end, read, front((0.0, 5.0)));
    let rest = name_at(&at_the_end, read, front((5.5, 9.0)));
    assert!(!says_its_ends(&left) && says_its_ends(&rest));

    // The post at the start of the other bar's edge: now that one is whole.
    let moved_back = run(
        &moved(doc.clone(), &p, [-2.5, 0.0, 0.0]),
        &Default::default(),
    );
    let right = name_at(&moved_back, read, front((3.0, 9.0)));
    assert!(!says_its_ends(&right));
    assert_eq!(holds(&moved_back, read, &left), Vec::<Box3>::new());
    assert_eq!(holds(&moved_back, read, &rest), Vec::<Box3>::new());
    assert_eq!(holds(&at_the_end, read, &right), Vec::<Box3>::new());

    // Amid the overlap, and on each bar alone, neither is whole.
    for by in [-1.0, -4.0, 2.0] {
        let ev = run(&moved(doc.clone(), &p, [by, 0.0, 0.0]), &Default::default());
        for whole in [&left, &right] {
            assert_eq!(holds(&ev, read, whole), Vec::<Box3>::new(), "by {by}");
        }
    }
}
