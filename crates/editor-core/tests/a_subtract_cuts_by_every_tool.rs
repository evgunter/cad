//! **A subtract's tool is a `Bodies` seat** (DESIGN `[repetition]`,
//! REFERENCES DM4): `subtract(a, holes)` cuts `a` by every member, as
//! the fold `a − t₁ − … − tₙ`, which is order-free in the tools and
//! fuses none of them with another.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, insert};
use editor_core::{
    Bodies, BodyRead, BooleanValue, DocEdit, Evaluation, Formula, LoopProgram, Node, Operand,
    ProfileDoc, ProfileProgram, RecipeNodeId, Resolution, RoleSeg, RunCtx, StableName, TargetAxis,
    ValuePayload, names::EntityKey, names::Entry,
};
use geom_core::Tol;

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &Default::default())
}

/// The plate, 3 × 1 × 0.2.
const PLATE: f64 = 3.0 * 0.2;
/// What one hole takes out of the plate: 0.25 × 0.5 through its 0.2.
const HOLE: f64 = 0.25 * 0.5 * 0.2;

fn volume(b: &topo::Body<f64>) -> f64 {
    let measured = topo::test_support::finished("the measured body", b.clone(), Tol::witness());
    topo::test_support::pinned_volume("the measured body", &measured, Tol::witness()).volume
}

/// The one body `id` holds, or a panic naming what it holds instead.
fn body(ev: &Evaluation<f64>, id: RecipeNodeId) -> &topo::Body<f64> {
    match ev.value(id).map(|v| &v.payload) {
        Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => body.body(),
        _ => panic!("{id:?} is not one body: {:?}", ev.stand(id)),
    }
}

/// The plate, and a 0.25 × 0.5 block through it at `x` in the plate's
/// space.
fn plate_and_hole(x: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a-subtract-cuts-by-every-tool", Tol::witness());
    let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 1.0), 0.2);
    let (doc, hole) = block_on(doc, plate, (x, x + 0.25), (0.25, 0.75), -1.0, 3.0);
    (doc, plate, hole)
}

/// **A plate cut by a row of two holes read whole is one plate with two
/// holes**, however the row is spelled at the tool seat: the family
/// spelled as one read, the family read whole, or its two members
/// written out. Each is one solid of the plate's volume less both holes,
/// and each face is named by the one read it came through: the plate's,
/// or the row's. The row read whole and spelled as one read name alike.
/// Red if a whole family at the tool makes one cut per member.
#[test]
fn a_plate_cut_by_a_row_read_whole_is_one_plate_with_every_hole() {
    let (doc, plate, hole) = plate_and_hole(0.25);
    let (doc, _, row) = fixture::row(doc, hole, ("k", 2), TargetAxis::X, 1.0);
    let cut = |doc, tool| {
        insert(
            doc,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(plate)),
                tool,
            },
        )
    };
    let member = |i| BodyRead::indexed(row, vec![Formula::count(i)]);
    let (doc, spelled) = cut(
        doc,
        Bodies::Spelled(vec![editor_core::Spell::all(BodyRead::plain(
            Operand::Node(row),
        ))]),
    );
    let (doc, whole) = cut(doc, Bodies::Family(BodyRead::plain(Operand::Node(row))));
    let (doc, written) = cut(doc, Bodies::spelled(vec![member(0), member(1)]));
    let ev = run(&doc);
    let row_read = doc.read_of_node(row).unwrap();
    for (what, id) in [
        ("spelled as one read", spelled),
        ("read whole", whole),
        ("written out", written),
    ] {
        let cut = body(&ev, id);
        assert_eq!(cut.solids().count(), 1, "the row {what}: one plate");
        let v = volume(cut);
        assert!(
            (v - (PLATE - 2.0 * HOLE)).abs() < 1e-9,
            "the row {what}: the plate less both holes, got {v}"
        );
        for (name, _) in ev.table_at(id).unwrap().iter() {
            if name.kind != editor_core::EntityKind::Face {
                continue;
            }
            assert!(
                name.node == plate
                    || matches!(
                        name.path.first(),
                        Some(RoleSeg::From { read, .. }) if name.node == id && *read == row_read
                    ),
                "the row {what}: a face of the plate, or a tool's by the read it came through, \
                 got {name:?}"
            );
        }
    }
    // Each name as spelled, the node's own id (which the names it
    // mints embed) said as `SELF`.
    let names = |id: RecipeNodeId| {
        let own = format!("{id:?}");
        let mut spelled: Vec<String> = ev
            .table_at(id)
            .unwrap()
            .iter()
            .map(|(n, _)| format!("{:?} {:?}", n.kind, n.path).replace(&own, "SELF"))
            .collect();
        spelled.sort();
        spelled
    };
    assert_eq!(
        names(spelled),
        names(whole),
        "the row read whole and spelled as one read name alike"
    );
}

/// **Two tools that overlap each other still cut**: the fold cuts each
/// where it stands, fusing neither with the other, so the plate loses
/// their union once, in either order. Red if the fold refuses or counts
/// the overlap twice.
#[test]
fn a_tool_list_whose_members_overlap_each_other_still_cuts() {
    let (doc, plate, first) = plate_and_hole(0.25);
    let (doc, wide) = block_on(doc, plate, (0.25, 1.0), (0.25, 0.75), -1.0, 3.0);
    let (doc, second) = block_on(doc, plate, (0.75, 1.5), (0.3, 0.7), -1.0, 3.0);
    let read = |id| BodyRead::plain(Operand::Node(id));
    let (doc, forward) = insert(
        doc,
        Node::Subtract {
            from: read(plate),
            tool: Bodies::spelled(vec![read(wide), read(second)]),
        },
    );
    let (doc, backward) = insert(
        doc,
        Node::Subtract {
            from: read(plate),
            tool: Bodies::spelled(vec![read(second), read(wide)]),
        },
    );
    let (doc, three) = insert(
        doc,
        Node::Subtract {
            from: read(plate),
            tool: Bodies::spelled(vec![read(wide), read(second), read(first)]),
        },
    );
    let ev = run(&doc);
    // 0.75 × 0.5 and 0.75 × 0.4, sharing 0.25 × 0.4, through 0.2.
    let removed = (0.75 * 0.5 + 0.75 * 0.4 - 0.25 * 0.4) * 0.2;
    for (what, id) in [
        ("in list order", forward),
        ("reversed", backward),
        ("with a third inside the first", three),
    ] {
        let cut = body(&ev, id);
        assert_eq!(cut.solids().count(), 1, "{what}: one plate");
        let v = volume(cut);
        assert!(
            (v - (PLATE - removed)).abs() < 1e-9,
            "{what}: the plate less the tools' union, got {v}"
        );
    }
}

/// A tool through the plate in `xs` × `ys`, from `z0` up `dz`: a block,
/// or, where `round`, the circle inscribed in that span.
type Cut = (&'static str, (f64, f64), (f64, f64), f64, f64, bool);

/// **The first cuts the tool-count rows take**, every one in `x < 1.5`
/// so a second tool at `x ≥ 2` is disjoint from it: a hole through the
/// plate, a blind pocket, a notch through its edge, a slot across it
/// (the plate's faces split in two), and a round bore (closed edges, a
/// conventional vertex on each).
const FIRST_CUTS: [Cut; 5] = [
    (
        "a hole through",
        (0.25, 0.5),
        (0.25, 0.75),
        -1.0,
        3.0,
        false,
    ),
    ("a blind pocket", (0.25, 0.5), (0.25, 0.75), 0.1, 3.0, false),
    (
        "a notch through the edge",
        (-1.0, 0.5),
        (0.25, 0.75),
        -1.0,
        3.0,
        false,
    ),
    ("a slot across", (0.25, 0.5), (-1.0, 2.0), -1.0, 3.0, false),
    ("a round bore", (0.3, 0.7), (0.3, 0.7), -1.0, 3.0, true),
];

/// Where the second tool stands: `x` from here on.
const SECOND_FROM: f64 = 2.0;

fn tool_of(doc: ProfileDoc, plate: RecipeNodeId, cut: &Cut) -> (ProfileDoc, RecipeNodeId) {
    let &(_, xs, ys, z0, dz, round) = cut;
    if !round {
        return block_on(doc, plate, xs, ys, z0, dz);
    }
    let r = (xs.1 - xs.0) / 2.0;
    let circle = LoopProgram::circle(xs.0 + r, (ys.0 + ys.1) / 2.0, r).expect("a finite circle");
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![circle.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, rod) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: fixture::len(dz),
            slide: editor_core::straight(),
        },
    );
    fixture::slid(doc, plate, rod, [0.0, 0.0, z0])
}

/// **What an entity of the cut is, short of the second tool**: its
/// points that lie in `x < SECOND_FROM`, sorted, with a conventional
/// vertex (whose position is the kernel's convention, not the entity's)
/// counted rather than placed.
fn extent(ev: &Evaluation<f64>, id: RecipeNodeId, key: EntityKey) -> (Vec<[i64; 3]>, usize) {
    let b = body(ev, id);
    let vertices: Vec<topo::VertexKey> = match key {
        EntityKey::Body => Vec::new(),
        EntityKey::Face(f) => fixture::face_vertices(b, f).into_iter().collect(),
        EntityKey::Edge(e) => fixture::ends(b, e).to_vec(),
        EntityKey::Vertex(v) => vec![v],
    };
    let q = |x: f64| (x * 1e6).round() as i64;
    let mut placed = Vec::new();
    let mut conventional = 0;
    for v in vertices {
        match fixture::point_modulo_position(b, v) {
            Some(p) if p.x < SECOND_FROM => placed.push([q(p.x), q(p.y), q(p.z)]),
            Some(_) => {}
            None => conventional += 1,
        }
    }
    placed.sort_unstable();
    placed.dedup();
    (placed, conventional)
}

/// **`name`, published by the cut in `from`, read in `to`**: what it
/// resolves to there, as an extent, or the failure's text.
fn read_across(
    (from_doc, from_ev): (&ProfileDoc, &Evaluation<f64>),
    (to_doc, to_ev): (&ProfileDoc, &Evaluation<f64>),
    cut: RecipeNodeId,
    name: &StableName,
) -> Result<(Vec<[i64; 3]>, usize), String> {
    let at = to_doc.read_of_node(cut).expect("the cut's read");
    let resolution = editor_core::resolve::resolve_with_prior(
        RunCtx {
            doc: to_doc,
            eval: to_ev,
        },
        RunCtx {
            doc: from_doc,
            eval: from_ev,
        },
        at,
        name,
    )
    .expect("the cut's read holds a body");
    match resolution {
        Resolution::Resolved(r) => Ok(extent(to_ev, cut, r.entity.key)),
        other => Err(format!("{other:?}")),
    }
}

/// **Adding a tool to a subtract renames nothing its other cuts made,
/// and dropping one renames nothing the cuts that stay made**
/// (NAMES N0: a name reads what the entity is, never how many tools
/// the cut was lowered with). The plate less `t0` is one node; the
/// same node with `[t0, t1]`, `t1` disjoint from `t0`, is that node
/// after a `SetMembers`, so the names embed one id. One tool is one
/// pair run and two are the n-ary fold, and they name alike: every
/// name the one-tool cut publishes resolves after `t1` is added, to an
/// entity of the same extent away from `t1`, and every name the
/// two-tool cut publishes that does not cite `t1` resolves after `t1`
/// is dropped, alike, while each that cites `t1` no longer resolves.
/// Red if either lowering spells an entity of the first cut its own
/// way.
#[test]
fn adding_or_dropping_a_disjoint_tool_keeps_the_other_cuts_names() {
    for first in &FIRST_CUTS {
        let what = first.0;
        let doc = ProfileDoc::empty_derived("a-subtract-cuts-by-every-tool", Tol::witness());
        let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 1.0), 0.2);
        let (doc, t0) = tool_of(doc, plate, first);
        let (doc, t1) = block_on(
            doc,
            plate,
            (SECOND_FROM, SECOND_FROM + 0.25),
            (0.25, 0.75),
            -1.0,
            3.0,
        );
        let read = |id| BodyRead::plain(Operand::Node(id));
        let (one, cut) = insert(
            doc,
            Node::Subtract {
                from: read(plate),
                tool: Bodies::spelled(vec![read(t0)]),
            },
        );
        let (two, _) = fixture::step(
            one.clone(),
            DocEdit::SetMembers {
                node: cut,
                members: Bodies::spelled(vec![read(t0), read(t1)]),
            },
        );
        let (ev_one, ev_two) = (run(&one), run(&two));
        let t1_read = format!("{:?}", two.read_of_node(t1).unwrap());
        let cites_t1 = |n: &StableName| format!("{n:?}").contains(&t1_read);
        // Every row is one entity: a tie would need its own reading.
        let published = |ev: &Evaluation<f64>| -> Vec<(StableName, EntityKey)> {
            ev.table_at(cut)
                .unwrap_or_else(|| panic!("{what}: the cut evaluates: {:?}", ev.stand(cut)))
                .iter()
                .map(|(n, e)| match e {
                    Entry::Unique(e) => (n.clone(), e.key),
                    Entry::Tied(_) => panic!("{what}: {n:?} is tied"),
                })
                .collect()
        };
        let from_one = published(&ev_one);
        assert!(
            from_one
                .iter()
                .any(|(n, _)| format!("{n:?}")
                    .contains(&format!("{:?}", one.read_of_node(t0).unwrap()))),
            "{what}: the first cut publishes names citing t0"
        );
        for (name, key) in &from_one {
            assert_eq!(
                read_across((&one, &ev_one), (&two, &ev_two), cut, name),
                Ok(extent(&ev_one, cut, *key)),
                "{what}: {name:?}, published by the one-tool cut, reads alike once t1 is added"
            );
        }
        let from_two = published(&ev_two);
        assert!(
            from_two.iter().any(|(n, _)| cites_t1(n)),
            "{what}: the two-tool cut publishes names citing t1"
        );
        for (name, key) in &from_two {
            let read = read_across((&two, &ev_two), (&one, &ev_one), cut, name);
            if cites_t1(name) {
                assert!(
                    read.is_err(),
                    "{what}: {name:?} cites t1, so it no longer resolves once t1 is dropped"
                );
            } else {
                assert_eq!(
                    read,
                    Ok(extent(&ev_two, cut, *key)),
                    "{what}: {name:?}, published by the two-tool cut, reads alike once t1 is dropped"
                );
            }
        }
    }
}
