//! **The coincidence door** (D10, INTENT stage 4 PR B): every
//! coincidence an operation decides from values is a row on its node's
//! value, its cells named in the tables of the inputs the decision
//! read; the door proves a row structural or leaves it unproven; and
//! the `unproven-coincidence` check reports what it leaves.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, failure, run};
use crate::emit_shared_rim_several::{construction, own_name};
use crate::fixture::{fname, insert, len, len2, on_frame, out, table};

use editor_core::{
    Advisory, CapEnd, CheckEvidence, CheckId, ChecksConfig, EntityKind, EvalOptions, Evaluation,
    FindingSubject, Formula, LoopProgram, NamedCell, NamedCoincidence, Node, ProfileDoc,
    ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, Proof, RecipeNodeId, RoleSeg, Rung,
    Severity, SplitHalf, StableName, ValuePayload, VarId, coincide, names::EntityKey, names::Entry,
};
use geom_core::{MarginDiag, Point3, Tol};
use topo::{DecisionSite, Relation};

/// The `unproven-coincidence` check alone, over `ev`.
pub(crate) fn unproven(doc: &ProfileDoc, ev: &Evaluation<f64>) -> Vec<editor_core::CheckFinding> {
    let cfg = ChecksConfig {
        connectedness: Advisory::Off,
        at_rest: Severity::Off,
        unproven_coincidence: Advisory::Warn,
        unused: Advisory::Off,
    };
    let report =
        editor_core::run_checks(doc, ev, &cfg, &editor_core::Stop::default(), Tol::witness())
            .expect("the checks run");
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.check == CheckId::UnprovenCoincidence)
    );
    report.findings
}

/// The rows `node` decided.
fn rows(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<NamedCoincidence> {
    ev.value(node)
        .unwrap_or_else(|| {
            let root = match ev.usable(node) {
                Err(editor_core::NodeStanding::Poisoned { through, .. }) => through,
                _ => node,
            };
            panic!("{node:?} evaluated: {root:?} {:?}", failure(ev, root))
        })
        .coincidences
        .to_vec()
}

/// The door's proof of each of `node`'s `rows`, given in its decision
/// order.
pub(crate) fn proofs(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    rows: &[NamedCoincidence],
) -> Vec<Proof> {
    coincide::prove(
        doc,
        &[(node, rows)],
        None,
        Tol::witness(),
        &editor_core::Stop::default(),
    )
    .expect("an uncanceled door")
    .pop()
    .expect("one node asked")
}

/// What each proof left the replay saying, `None` for a proven row.
fn replays(proofs: &[Proof]) -> Vec<Option<coincide::Unreplayed>> {
    proofs
        .iter()
        .map(|p| match p {
            Proof::Structural(_) => None,
            Proof::Unproven { residual, .. } => Some(residual.replay.clone()),
        })
        .collect()
}

/// Each proof's recourse, `None` for a proven row.
fn recourses(proofs: &[Proof]) -> Vec<Option<coincide::Recourse>> {
    proofs
        .iter()
        .map(|p| match p {
            Proof::Structural(_) => None,
            Proof::Unproven { recourse, .. } => Some(recourse.clone()),
        })
        .collect()
}

/// The door's proof of `row`, as the first of `node`'s rows at its site.
pub(crate) fn proof(doc: &ProfileDoc, node: RecipeNodeId, row: &NamedCoincidence) -> Proof {
    proofs(doc, node, core::slice::from_ref(row)).remove(0)
}

/// The variable `split`'s port for `half` defines.
fn port(doc: &ProfileDoc, split: RecipeNodeId, half: SplitHalf) -> VarId {
    doc.output(split, half.port())
        .expect("a split defines a port per half")
}

fn entity(input: VarId, name: &StableName) -> NamedCell {
    NamedCell::Entity {
        input,
        name: name.clone(),
    }
}

/// **A glued rest is recorded** (§11 row 3). A plate resting flush on
/// a block, unioned: the union holds one `SameOpposite` row naming the
/// block's top and the plate's bottom by their operands' own names,
/// decided by the plane ladder, and the check reports it unproven: the
/// two caps are two constructions. The plate's four bottom corners,
/// each decided on the block's top, are a row each, reported alike.
#[test]
fn a_glued_rest_and_its_corners_are_unproven_rows_named_by_their_operands() {
    let doc = ProfileDoc::empty_derived("coincide-declared-rest", Tol::witness());
    let (doc, base) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, plate) = block_on(doc, base, (0.5, 1.5), (0.5, 1.5), 1.0, 0.5);
    let top = fname(
        base,
        editor_core::test_support::cap_role(&doc, base, CapEnd::End, geom_core::Tol::witness()),
    );
    let bottom = own_name(
        &doc,
        plate,
        EntityKind::Face,
        vec![editor_core::test_support::cap_role(
            &doc,
            plate,
            CapEnd::Start,
            geom_core::Tol::witness(),
        )],
    );
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![base.into(), plate.into()]),
        },
    );
    let ev = run(&doc);
    let got = rows(&ev, union);
    assert_eq!(got.len(), 5, "the rest and its four corners: {got:?}");
    let row = &got[0];
    for corner in &got[1..] {
        assert!(
            corner.site == DecisionSite::VertexFusion
                && corner.relation == Relation::OnCarrier
                && matches!(&corner.cells[0], NamedCell::Entity { name, .. }
                    if name.node == construction(&doc, plate) && name.kind == EntityKind::Vertex)
                && corner.cells[1] == entity(out(&doc, base), &top),
            "a plate corner on the block's top: {corner:?}"
        );
    }
    assert_eq!(
        row.cells,
        [
            entity(out(&doc, base), &top),
            entity(out(&doc, plate), &bottom)
        ],
        "the cells are the operands' own cap names"
    );
    assert_eq!(
        (row.relation, row.site),
        (Relation::SameOpposite, DecisionSite::PlaneLadder)
    );
    assert_eq!(
        row.margin.kind(),
        geom_core::MarginKind::Value,
        "the reading's own margin, never a synthetic one"
    );
    let Proof::Unproven { residual, .. } = proof(&doc, union, row) else {
        panic!("the same-construction rung proves a glue of two extrudes")
    };
    assert!(
        matches!(residual.constructions.as_slice(), [Ok(a), Ok(b)] if a.origin != b.origin),
        "two constructions: {residual:?}"
    );
    let findings = unproven(&doc, &ev);
    assert_eq!(findings.len(), 5, "every row reported: {findings:?}");
    assert!(
        findings
            .iter()
            .all(|f| f.subject == FindingSubject::Node(union)),
        "attributed to the deciding node: {findings:?}"
    );
    match &findings[0].evidence {
        CheckEvidence::UnprovenCoincidence { row: found, .. } => assert_eq!(**found, *row),
        other => panic!("{other:?}"),
    }
    let said = findings[0].to_string();
    assert!(
        said.contains("at the current values; not proven for others: decided from values (")
            && said.contains("the two cells are two constructions")
            && said.contains("Recourse:"),
        "{said}"
    );
    // The check refuses nothing and changes no body: the union built.
    assert!(failure(&ev, union).is_none());
}

/// A face of `node`'s body 0 whose plane has outward normal `n` and
/// passes through `p`, by name.
fn face_on(ev: &Evaluation<f64>, node: RecipeNodeId, p: [f64; 3], n: [f64; 3]) -> StableName {
    let body = match &ev.value(node).expect("the node evaluated").payload {
        ValuePayload::Body(b) => b.clone(),
        other => panic!("expected a body, got {other:?}"),
    };
    face_of(ev, node, &crate::fixture::in_space(&body), 0, p, n)
}

/// [`face_on`] on one half of `split`, read off the split's own value:
/// the half's body and the split's rows for that output.
fn half_face_on(
    ev: &Evaluation<f64>,
    split: RecipeNodeId,
    half: SplitHalf,
    p: [f64; 3],
    n: [f64; 3],
) -> StableName {
    let side = match &ev.value(split).expect("the split evaluated").payload {
        ValuePayload::Split { above, below } => match half {
            SplitHalf::Above => above,
            SplitHalf::Below => below,
        },
        other => panic!("expected a split, got {other:?}"),
    };
    let editor_core::SplitSide::Body(body) = side else {
        panic!("{half:?} holds material")
    };
    face_of(
        ev,
        split,
        &crate::fixture::in_space(body),
        half.output_body(),
        p,
        n,
    )
}

/// The face of output `index` of `node`, a plane through `p` facing `n`.
fn face_of(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    body: &topo::Body<f64>,
    index: u32,
    p: [f64; 3],
    n: [f64; 3],
) -> StableName {
    // The read holding output `index`, and the body's index in its table
    // (a split's half is body 0 of its own, NAMES N1).
    let (var, index) = ev.body_read_of(node, index).expect("the node evaluated");
    ev.table(var)
        .expect("the node evaluated")
        .iter()
        .find_map(|(name, entry)| match entry {
            Entry::Unique(r) if r.body == index => match r.key {
                EntityKey::Face(f) => match topo::face_normal::face_carrier_desc(body, f)? {
                    geom_brep::CarrierDesc::Plane(geom_brep::PlaneDesc { origin, normal }) => {
                        let facing =
                            (normal - geom_core::Vec3::new(n[0], n[1], n[2])).norm() < 1e-12;
                        let on = normal.dot(Point3::new(p[0], p[1], p[2]) - origin).abs() < 1e-12;
                        (facing && on).then(|| name.clone())
                    }
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .unwrap_or_else(|| panic!("{node:?} has a face through {p:?} facing {n:?}"))
}

/// **The same construction read twice is proven, through the
/// placement** (§11 row 4). A box's placed copy split in two: each
/// half's `−x` wall is a piece of the one extruded wall, read through
/// the one placement, so a row over them is
/// `Structural(SameConstruction)`. The box's own wall against a half's
/// is two constructions — the placed copy is not the unplaced one — and
/// stays unproven.
///
/// The row is built here over the scene's real cells; the production
/// rows over a split's walls and caps are the reunion's
/// ([`a_reunited_splits_section_caps_are_one_construction`]).
#[test]
fn a_row_over_one_placed_construction_is_proven_the_same_construction() {
    let doc = ProfileDoc::empty_derived("coincide-same-source", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, placed) = crate::fixture::slid(doc, the_box, the_box, [3.0, 0.0, 0.0]);
    let tool = crate::fixture::plane_on(&doc, the_box, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: placed.into(),
            tool,
        },
    );
    let ev = run(&doc);
    let wall = |half, z| half_face_on(&ev, split, half, [3.0, 0.5, z], [-1.0, 0.0, 0.0]);
    let row = |cells: [NamedCell; 2]| NamedCoincidence {
        cells: cells.to_vec(),
        origin: editor_core::RowOrigin::Node,
        relation: Relation::SameOriented,
        site: DecisionSite::PlaneLadder,
        margin: MarginDiag::value(0.0),
        discharge: topo::Discharge::Numeric,
    };
    let (above, below) = (
        port(&doc, split, SplitHalf::Above),
        port(&doc, split, SplitHalf::Below),
    );
    let halves = row([
        entity(above, &wall(SplitHalf::Above, 0.75)),
        entity(below, &wall(SplitHalf::Below, 0.25)),
    ]);
    assert_eq!(
        proof(&doc, split, &halves),
        Proof::Structural(Rung::SameConstruction),
        "the two pieces of one placed wall"
    );
    let unplaced = face_on(&ev, the_box, [0.0, 0.5, 0.5], [-1.0, 0.0, 0.0]);
    let across = row([
        entity(out(&doc, the_box), &unplaced),
        entity(above, &wall(SplitHalf::Above, 0.75)),
    ]);
    assert!(
        matches!(proof(&doc, split, &across), Proof::Unproven { .. }),
        "an unplaced wall and its placed copy are two constructions"
    );
}

/// **A union's rows are its pairwise judgement's, in the author's
/// order** (#4323: the list is the author's stated order). Two blocks
/// overlapping in x, their caps and y-walls flush, unioned as `[a, b]`
/// and as `[b, a]`: the same decisions either way, a row per flush
/// family, each its first cell the listed-first member's face, named by
/// that member's own table, and a row per corner of each block decided
/// on the other's boundary.
#[test]
fn a_unions_rows_follow_its_member_order() {
    let doc = ProfileDoc::empty_derived("coincide-union-order", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.0, 1.0), 0.0, 1.0);
    let n = crate::fixture::flush_segs(&doc, a).len();
    let mut seen = Vec::new();
    for members in [[a, b], [b, a]] {
        let (doc, union) = crate::fixture::union_over(doc.clone(), &members);
        let ev = run(&doc);
        let got = rows(&ev, union);
        let (faces, corners): (Vec<_>, Vec<_>) = got
            .iter()
            .partition(|r| r.site == DecisionSite::PlaneLadder);
        assert_eq!(faces.len(), n, "{members:?}: one row per flush family");
        assert!(
            corners.len() == 8
                && corners
                    .iter()
                    .all(|r| (r.relation, r.site)
                        == (Relation::OnCarrier, DecisionSite::VertexFusion)),
            "{members:?}: the four corners of each block inside the other's x span: {corners:?}"
        );
        for row in faces {
            assert_eq!(row.relation, Relation::SameOriented);
            let input = |c: &NamedCell| match c {
                // A copy carries its source's names, so the cell's
                // name is the source's and its input the member read.
                NamedCell::Entity { input, .. }
                    if members.iter().any(|&m| out(&doc, m) == *input) =>
                {
                    *input
                }
                other => panic!("{members:?}: a cell is a member's own face: {other:?}"),
            };
            assert_eq!(
                row.cells.iter().map(input).collect::<Vec<_>>(),
                members.map(|m| out(&doc, m)),
                "{members:?}: the listed-first member's cell first"
            );
        }
        seen.push(got);
    }
    let unordered = |got: &[NamedCoincidence]| {
        let mut pairs: Vec<Vec<String>> = got
            .iter()
            .map(|r| {
                let mut pair: Vec<String> = r.cells.iter().map(|c| format!("{c:?}")).collect();
                pair.sort();
                pair
            })
            .collect();
        pairs.sort();
        pairs
    };
    assert_eq!(
        unordered(&seen[0]),
        unordered(&seen[1]),
        "the same decisions in either order"
    );
}

/// **A family's members are placed apart.** The walk reads each
/// member's placement off its `Member` segment, so member 1's side
/// and member 2's are two constructions even though one extrude minted
/// both, while one member's top read twice is one. Their tops are two as
/// well, and the replay shows them one plane.
#[test]
fn a_familys_members_are_two_constructions_of_one_minted_face() {
    let doc = ProfileDoc::empty_derived("coincide-pattern", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, pattern) = crate::fixture::linear(doc, the_box, [1.0, 0.0, 0.0], 3.0, 3);
    let part = |doc: ProfileDoc, i: i64| crate::fixture::member(doc, pattern, i);
    let (doc, first) = part(doc, 1);
    // One member, read twice at one copy of it: two copies of a member
    // are two placements.
    let again = first;
    let (doc, second) = part(doc, 2);
    let ev = run(&doc);
    let top_at = |node, x: f64| face_on(&ev, node, [x, 0.5, 1.0], [0.0, 0.0, 1.0]);
    let row = |cells: [NamedCell; 2]| NamedCoincidence {
        cells: cells.to_vec(),
        origin: editor_core::RowOrigin::Node,
        relation: Relation::SameOriented,
        site: DecisionSite::PlaneLadder,
        margin: MarginDiag::value(0.0),
        discharge: topo::Discharge::Numeric,
    };
    let one = row([
        entity(out(&doc, first), &top_at(first, 3.5)),
        entity(out(&doc, again), &top_at(again, 3.5)),
    ]);
    assert_eq!(
        proof(&doc, again, &one),
        Proof::Structural(Rung::SameConstruction),
        "one member read twice"
    );
    let tops = row([
        entity(out(&doc, first), &top_at(first, 3.5)),
        entity(out(&doc, second), &top_at(second, 6.5)),
    ]);
    assert_eq!(
        proof(&doc, second, &tops),
        Proof::Structural(Rung::CarrierVerdict),
        "one plane at any spacing along it, though no node decided the row"
    );
    let side_at = |node, x: f64| face_on(&ev, node, [x, 0.5, 0.5], [1.0, 0.0, 0.0]);
    let two = row([
        entity(out(&doc, first), &side_at(first, 4.0)),
        entity(out(&doc, second), &side_at(second, 7.0)),
    ]);
    let Proof::Unproven { residual, .. } = proof(&doc, second, &two) else {
        panic!("two members are two placements")
    };
    let [Ok(a), Ok(b)] = residual.constructions.as_slice() else {
        panic!("both cells walk to the box: {residual:?}")
    };
    assert_eq!(a.origin, b.origin, "one extrude minted both sides");
    assert_ne!(a.maps, b.maps, "placed by two members");
    assert_eq!(
        residual.to_string(),
        "the two cells are one construction placed or reflected apart; the replay with every variable a \
         symbol took other decisions there",
        "a row no node decided matches no row of the replay"
    );
}

/// The name of `node`'s edge between two points.
fn edge_named(ev: &Evaluation<f64>, node: RecipeNodeId, a: [f64; 3], b: [f64; 3]) -> StableName {
    let body = match &ev.value(node).expect("the node evaluated").payload {
        ValuePayload::Body(b) => crate::fixture::in_space(b),
        ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. }) => {
            crate::fixture::in_space(body)
        }
        other => panic!("expected a body, got {other:?}"),
    };
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let at = |p: Point3<f64>, q: [f64; 3]| (p - Point3::new(q[0], q[1], q[2])).norm() < 1e-12;
    table(ev, node)
        .iter()
        .find_map(|(n, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Edge(e) => {
                    let (v0, v1) = body.edge_vertices(e).unwrap();
                    let s = point(v0);
                    let t = point(v1);
                    ((at(s, a) && at(t, b)) || (at(s, b) && at(t, a))).then(|| n.clone())
                }
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .unwrap_or_else(|| panic!("an edge named between {a:?} and {b:?}"))
}

/// **The mitre leaves the battery** (§11 row 5). A box with both rims
/// filleted turns at its eight corners: the fillet holds eight
/// `CommonFoot` rows, each naming the two rim edges that turn there
/// by the box's own names. The two edges are two constructions, and
/// replayed with every variable a symbol the turn's reading — the gap
/// between its two bands' feet and the overrun chord — is the zero form
/// in lowest terms, so the door proves each and nothing is reported
/// (`work/sym/the-mitres-feet-distance-freezes-at-sym.md`).
#[test]
fn a_filleted_box_proves_its_turn_at_every_corner() {
    let doc = ProfileDoc::empty_derived("coincide-mitre", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 2.0), (0.0, 1.5), 1.0);
    let ev = run(&doc);
    let corners = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.5], [0.0, 1.5]];
    let rim = |z: f64| -> Vec<StableName> {
        (0..4)
            .map(|i| {
                let (p, q) = (corners[i], corners[(i + 1) % 4]);
                edge_named(&ev, the_box, [p[0], p[1], z], [q[0], q[1], z])
            })
            .collect()
    };
    let edges: Vec<StableName> = [rim(0.0), rim(1.0)].concat();
    let (doc, fillet) = insert(doc, Node::fillet(the_box, len(0.1), edges.clone()));
    let ev = run(&doc);
    let got = rows(&ev, fillet);
    assert_eq!(got.len(), 8, "one row per corner: {got:?}");
    for row in &got {
        assert_eq!(
            (row.relation, row.site),
            (Relation::CommonFoot, DecisionSite::BatteryTurn)
        );
        for cell in &row.cells {
            let NamedCell::Entity { input, name } = cell else {
                panic!("a turn's cells are edges: {cell:?}")
            };
            assert!(
                *input == out(&doc, the_box)
                    && edges.contains(name)
                    && name.kind == EntityKind::Edge,
                "{cell:?} is a requested rim edge of the box"
            );
        }
    }
    let proved = proofs(&doc, fillet, &got);
    assert_eq!(
        replays(&proved),
        [const { None }; 8],
        "the door proves each turn: its margin is the zero form in lowest terms \
         (work/sym/the-mitres-feet-distance-freezes-at-sym.md)"
    );
    assert_eq!(recourses(&proved), vec![None; 8]);
    assert!(unproven(&doc, &ev).is_empty());
}

/// **A supplementary chamfer's turn reaches the door unproven.** The
/// sheared box `{0 ≤ z ≤ 1, s z ≤ x ≤ 2 + s z, s z ≤ y ≤ 1.5 + s z}`,
/// two sheared prisms intersected, has a top corner `(2 + s, s, 1)`
/// whose two top edges make supplementary angles with its lateral edge:
/// the chamfer's feet on that edge are one point, so its two top edges
/// chamfered mitre and record one `CommonFoot` row, which the door takes
/// and does not prove — the same freeze as the box's
/// (`work/sym/the-mitres-feet-distance-freezes-at-sym.md`).
#[test]
fn a_supplementary_chamfer_turn_is_recorded_unproven() {
    let s = 0.3;
    let (z0, z1) = (-0.5, 1.5);
    let doc = ProfileDoc::empty_derived("coincide-supplementary", Tol::witness());
    // Each prism is drawn on its own xy. The `y`-running prism is the
    // root, its own frame the world's plane `y = 3.5` (x along x, y
    // along z, extruded toward −y); the `x`-running one stands on the
    // plane `x = 3.5` (x along −y, y along z, extruded toward −x),
    // spelled in the root's own coordinates, where a world point `p`
    // reads `(p.x, p.z, 3.5 − p.y)`.
    let identity = ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, along_y) = on_frame(
        doc,
        identity.0,
        identity.1,
        identity.2,
        vec![vec![(0.0, 0.0), (2.0, 0.0), (2.0 + s, 1.0), (s, 1.0)]],
    );
    let (doc, along_x) = on_frame(
        doc,
        identity.0,
        identity.1,
        identity.2,
        vec![vec![
            (-1.5 - s * z0, z0),
            (-s * z0, z0),
            (-s * z1, z1),
            (-1.5 - s * z1, z1),
        ]],
    );
    let extrude = |profile: RecipeNodeId| Node::Extrude {
        profile: profile.into(),
        distance: len(5.0),
        slide: editor_core::straight(),
    };
    let (doc, y) = insert(doc, extrude(along_y));
    let (doc, x) = insert(doc, extrude(along_x));
    let (doc, x) = crate::fixture::against(
        doc,
        y,
        x,
        &crate::fixture::axes_at([3.5, 0.0, 3.5], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    );
    let (doc, sheared) = insert(
        doc,
        Node::Intersect {
            members: editor_core::Bodies::spelled(vec![y.into(), x.into()]),
        },
    );
    let ev = run(&doc);
    let into_y = |p: [f64; 3]| [p[0], p[2], 3.5 - p[1]];
    let w = into_y([2.0 + s, s, 1.0]);
    let edges = vec![
        edge_named(&ev, sheared, w, into_y([s, s, 1.0])),
        edge_named(&ev, sheared, w, into_y([2.0 + s, 1.5 + s, 1.0])),
    ];
    let (doc, chamfer) = insert(doc, Node::chamfer(sheared, len(0.1), edges));
    let ev = run(&doc);
    let got = rows(&ev, chamfer);
    let [row] = &got[..] else {
        panic!("one turn, one row: {got:?}")
    };
    assert_eq!(
        (row.relation, row.site),
        (Relation::CommonFoot, DecisionSite::BatteryTurn)
    );
    let proved = proofs(&doc, chamfer, &got);
    assert!(
        matches!(proved[..], [Proof::Unproven { .. }]),
        "the door takes the supplementary turn and does not prove it: {proved:?}"
    );
    assert_eq!(unproven(&doc, &ev).len(), 1);
}

/// `profile` extruded one unit and split by the plane `y = at`.
fn split_prism(
    id: &str,
    profile: &[(f64, f64)],
    at: f64,
) -> (ProfileDoc, Evaluation<f64>, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(id, Tol::witness());
    let (doc, p) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![profile.to_vec()],
    );
    let (doc, prism) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let tool = crate::fixture::plane_on_frame(&doc, prism, [0.0, at, 0.0], [0.0, 1.0, 0.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: prism.into(),
            tool,
        },
    );
    let ev = run(&doc);
    (doc, ev, split)
}

/// **A cut through a vertex records nothing** (§11 row 6's second
/// half): a diamond prism split by `y = 1` has four operand vertices ON
/// the plane (the diamond's side corners, at both ends), each with one
/// run on either side, so the plane cuts there and leaves no pieces
/// touching.
#[test]
fn a_split_through_a_vertex_that_only_cuts_records_nothing() {
    let diamond = [(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
    let (doc, ev, split) = split_prism("coincide-through-vertex", &diamond, 1.0);
    assert!(failure(&ev, split).is_none(), "{:?}", failure(&ev, split));
    assert!(
        rows(&ev, split).is_empty(),
        "an ON vertex that cuts is no pinch"
    );
    assert!(unproven(&doc, &ev).is_empty());
}

/// **A split through a pinch records it** (§11 row 6's first half): the
/// notched prism's tip `(4, 1)` has both neighbours above `y = 1`, so the
/// split leaves two pieces touching there, one row per tip vertex, each
/// the operand vertex the split's side verdict read ON the tool, and one
/// of the tip line between them, the operand edge the two pieces' copies
/// lie along.
#[test]
fn a_split_through_a_pinch_records_one_row_per_pinched_vertex() {
    let notched = [
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 2.0),
        (7.0, 1.0),
        (6.0, 1.0),
        (5.0, 2.0),
        (4.0, 1.0),
        (3.0, 2.0),
        (0.0, 2.0),
    ];
    let (_, ev, split) = split_prism("coincide-pinch", &notched, 1.0);
    let rows = rows(&ev, split);
    assert_eq!(
        rows.len(),
        3,
        "one row per tip vertex and the line: {rows:?}"
    );
    let kind = |row: &NamedCoincidence| match &row.cells[0] {
        NamedCell::Entity { name, .. } => Some(name.kind),
        _ => None,
    };
    for row in &rows {
        assert_eq!(
            (row.relation, row.site),
            (Relation::OnCarrier, DecisionSite::SplitOn)
        );
        assert!(
            matches!(&row.cells[1], NamedCell::Tool { .. }),
            "an operand cell on the tool: {row:?}"
        );
    }
    let vertices: Vec<_> = rows
        .iter()
        .filter(|r| kind(r) == Some(EntityKind::Vertex))
        .collect();
    assert_eq!(vertices.len(), 2, "two tip vertices: {rows:?}");
    assert_ne!(
        vertices[0].cells[0], vertices[1].cells[0],
        "the two tip vertices"
    );
    assert_eq!(
        rows.iter()
            .filter(|r| kind(r) == Some(EntityKind::Edge))
            .count(),
        1,
        "the tip line: {rows:?}"
    );
}

/// **A pinch row's tool cell is the split's tool read, whatever pose
/// the tool is**: a frame read at its `xy`, a plane slid off a face,
/// and that slide named. None is an operation's output, so the cell is keyed by the
/// read, with the role it is read through.
#[test]
fn a_pinch_rows_tool_cell_is_the_tool_read_for_every_pose_tool() {
    let notched = [
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 2.0),
        (7.0, 1.0),
        (6.0, 1.0),
        (5.0, 2.0),
        (4.0, 1.0),
        (3.0, 2.0),
        (0.0, 2.0),
    ];
    for shape in ["frame", "slide", "named slide"] {
        let doc = ProfileDoc::empty_derived(&format!("coincide-pinch-{shape}"), Tol::witness());
        let (doc, p) = on_frame(
            doc,
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![notched.to_vec()],
        );
        let (doc, prism) = insert(
            doc,
            Node::Extrude {
                profile: p.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        let tool = if shape == "frame" {
            crate::fixture::plane_on_frame(&doc, prism, [0.0, 1.0, 0.0], [0.0, 1.0, 0.0])
        } else {
            crate::fixture::plane_on(&doc, prism, [0.0, 1.0, 0.0], [0.0, 1.0, 0.0])
        };
        let (doc, split) = insert(
            doc,
            Node::Split {
                target: prism.into(),
                tool,
            },
        );
        let Some(Node::Split { tool, .. }) = doc.node(split).cloned() else {
            panic!("{shape}: the split")
        };
        let doc = if shape == "named slide" {
            crate::fixture::step(
                doc,
                editor_core::DocEdit::RenameVar {
                    var: tool.read.into(),
                    name: Some(editor_core::VarName::from_static("cut")),
                },
            )
            .0
        } else {
            doc
        };
        assert!(
            doc.var(tool.read)
                .is_some_and(|var| var.def().pose().is_some())
                && doc.operation_of(tool.read).is_none(),
            "{shape}: the premise: the tool is a pose definition, no operation's output"
        );
        let rows = rows(&run(&doc), split);
        assert_eq!(
            rows.len(),
            3,
            "{shape}: one row per tip vertex and one of the tip line: {rows:?}"
        );
        for row in &rows {
            assert_eq!(
                row.cells[1],
                NamedCell::Tool {
                    input: tool.read,
                    role: tool.role,
                },
                "{shape}: the tool cell is the split's tool read"
            );
        }
    }
}

/// **Turning the check off removes the reports and nothing else**
/// (§14 Q2): the report lists it skipped, and the evaluation it read is
/// the one it was handed.
#[test]
fn the_check_off_is_visibly_skipped() {
    let doc = ProfileDoc::empty_derived("coincide-off", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 2.0), (0.0, 1.5), 1.0);
    let ev = run(&doc);
    let edges = vec![
        edge_named(&ev, the_box, [0.0, 0.0, 1.0], [2.0, 0.0, 1.0]),
        edge_named(&ev, the_box, [2.0, 0.0, 1.0], [2.0, 1.5, 1.0]),
    ];
    let (doc, fillet) = insert(doc, Node::fillet(the_box, len(0.1), edges));
    let ev = run(&doc);
    assert_eq!(rows(&ev, fillet).len(), 1, "one turn decided");
    let cfg = ChecksConfig {
        unproven_coincidence: Advisory::Off,
        ..ChecksConfig::default()
    };
    let report = editor_core::run_checks(
        &doc,
        &ev,
        &cfg,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run");
    assert!(report.skipped.contains(&CheckId::UnprovenCoincidence));
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.check != CheckId::UnprovenCoincidence),
        "{:?}",
        report.findings
    );
    assert_eq!(
        rows(&ev, fillet).len(),
        1,
        "the rows ride the value all the same"
    );
}

/// **A split's section faces are its tool's plane read twice** (§11
/// row 4, on the spec's own scene). A box split in two and the halves
/// unioned again, the section caps resting on each other: the union records
/// one `SameOpposite` row over the two caps, and the door proves it,
/// since both lie on the one tool plane the split read. The whole
/// check run over the document is quiet: the lint's silent half, end
/// to end.
#[test]
fn a_reunited_splits_section_caps_are_one_construction() {
    let doc = ProfileDoc::empty_derived("coincide-reunite", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let tool = crate::fixture::plane_on(&doc, the_box, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: the_box.into(),
            tool,
        },
    );
    let ev = run(&doc);
    let cap = |half, z, nz| half_face_on(&ev, split, half, [0.5, 0.5, z], [0.0, 0.0, nz]);
    let (above_cap, below_cap) = (
        cap(SplitHalf::Above, 0.5, -1.0),
        cap(SplitHalf::Below, 0.5, 1.0),
    );
    assert!(
        matches!(above_cap.path.as_slice(), [RoleSeg::SectionFace])
            && matches!(below_cap.path.as_slice(), [RoleSeg::SectionFace]),
        "the premise: each cap is a section face of the split, {above_cap:?}, {below_cap:?}"
    );
    let (above_read, below_read) = (
        port(&doc, split, SplitHalf::Above),
        port(&doc, split, SplitHalf::Below),
    );
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![above_read.into(), below_read.into()]),
        },
    );
    let ev = run(&doc);
    assert!(failure(&ev, union).is_none(), "{:?}", failure(&ev, union));
    let got = rows(&ev, union);
    let caps = [
        entity(above_read, &above_cap),
        entity(below_read, &below_cap),
    ];
    let row = got
        .iter()
        .find(|r| r.cells == caps)
        .unwrap_or_else(|| panic!("the caps' row: {got:?}"));
    assert_eq!(
        (row.relation, row.site),
        (Relation::SameOpposite, DecisionSite::PlaneLadder)
    );
    assert_eq!(
        proof(&doc, union, row),
        Proof::Structural(Rung::SameConstruction),
        "both caps lie on the one tool plane"
    );
    let [Ok(a), Ok(b)] = caps.each_ref().map(|c| match c {
        NamedCell::Entity { input, name } => {
            coincide::construction(&doc, *input, name, Tol::witness())
        }
        NamedCell::Tool { .. } | NamedCell::Piece { .. } => unreachable!(),
    }) else {
        panic!("both caps walk")
    };
    let Some(Node::Split { tool, .. }) = doc.node(split) else {
        panic!("the split")
    };
    assert_eq!(a.origin, coincide::Origin::Pose(tool.read, tool.role));
    assert_eq!(a, b);
    // The halves' copies of one crossing are one construction: the
    // split, the crossed edge and the sense against the `Above` half.
    for proof in proofs(&doc, union, &got) {
        assert_eq!(
            proof,
            Proof::Structural(Rung::SameConstruction),
            "every row of the reunion is one construction, with no replay"
        );
    }
    let report = editor_core::run_checks(
        &doc,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run");
    assert!(
        !report.skipped.contains(&CheckId::UnprovenCoincidence),
        "the premise: the check ran"
    );
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.check != CheckId::UnprovenCoincidence),
        "a proven row is not reported: {:?}",
        report.findings
    );
}

/// Whether `cell` names a split's crossing vertex (a placement's copy
/// carries it verbatim).
fn a_crossing(cell: &NamedCell) -> bool {
    matches!(
        cell,
        NamedCell::Entity { name, .. }
            if matches!(name.path.first(), Some(RoleSeg::CrossingVertex { .. }))
    )
}

/// **A split's crossing vertex lies on its tool's plane, and so on the
/// face the plane is read off.** A unit block `X` standing in a wider
/// slab `Y` half as tall is split by the plane of `Y`'s top, and `X`'s
/// upper half is unioned with `Y`. The four crossings of `X`'s struts
/// lie on `Y`'s top as the split built them, and the section face is
/// `Y`'s top read again, so every row the union decides there is the
/// first rung's, with no replay. The replay cannot prove the crossings
/// at any budget: the plane's normal is the document's, opaque to the
/// tier.
///
/// *Breaks if* a crossing vertex is not read as lying on its split's
/// tool plane.
#[test]
fn a_split_on_a_faces_plane_lays_its_crossings_on_that_face() {
    let doc = ProfileDoc::empty_derived("coincide-crossings-on-a-face", Tol::witness());
    let (doc, slab) = block(doc, (-1.0, 2.0), (-1.0, 2.0), 0.5);
    let (doc, x) = block_on(doc, slab, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
    let tool = crate::fixture::plane_on(&doc, slab, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: x.into(),
            tool,
        },
    );
    let upper = port(&doc, split, SplitHalf::Above);
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![upper.into(), slab.into()]),
        },
    );
    let ev = run(&doc);
    assert!(failure(&ev, union).is_none(), "{:?}", failure(&ev, union));
    let got = rows(&ev, union);
    let crossings: Vec<&NamedCoincidence> = got
        .iter()
        .filter(|r| r.relation == Relation::OnCarrier && r.cells.iter().any(a_crossing))
        .collect();
    assert_eq!(
        crossings.len(),
        4,
        "the premise: each strut's crossing on the slab's top: {got:?}"
    );
    for (row, proof) in got.iter().zip(proofs(&doc, union, &got)) {
        assert_eq!(
            proof,
            Proof::Structural(Rung::SameConstruction),
            "the union's row over the slab's top is one construction: {row:?}"
        );
    }
}

/// **A half's copy of an operand vertex the tool passes through stays
/// a coincidence of values**: a unit cube turned off every axis stands
/// in a slab, levelled so that one of its middle corners is at the
/// slab's top by the numbers alone. The cube is split by the plane of
/// the slab's top, and its upper half is unioned with the slab. That
/// corner's copy (`OnToolVertex`) lies on the slab's top where its
/// values put it, not as the split built it, so the row laying it
/// there is no first-rung proof, and the check reports it. The
/// crossings beside it lie on the top by construction.
///
/// *Breaks if* an `OnToolVertex` is read as lying on its split's tool
/// by construction.
#[test]
fn a_corner_the_tool_passes_through_is_not_on_it_by_construction() {
    use geom_core::Point3;
    let band = geom_core::Band::linear(Tol::witness()).expect("the witness band");
    let turn = editor_core::rotate_then_translate([1.0, 2.0, 3.0], 0.4, [0.5, 0.5, 0.25], band)
        .expect("a turn about a unit axis");
    let mut heights: Vec<f64> = [0.0, 1.0]
        .into_iter()
        .flat_map(|x| {
            [0.0, 1.0]
                .into_iter()
                .flat_map(move |y| [0.0, 1.0].map(|z| [x, y, z]))
        })
        .map(|[x, y, z]| turn.to_affine().transform_point(Point3::new(x, y, z)).z)
        .collect();
    heights.sort_by(f64::total_cmp);
    let level = heights[3];
    let doc = ProfileDoc::empty_derived("coincide-on-tool-vertex", Tol::witness());
    let (doc, slab) = block(doc, (-2.0, 3.0), (-2.0, 3.0), level);
    let (doc, cube) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, cube) = crate::fixture::against(doc, slab, cube, &turn);
    let tool = crate::fixture::plane_on(&doc, slab, [0.0, 0.0, level], [0.0, 0.0, 1.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: cube.into(),
            tool,
        },
    );
    let upper = port(&doc, split, SplitHalf::Above);
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![upper.into(), slab.into()]),
        },
    );
    let ev = run(&doc);
    assert!(failure(&ev, union).is_none(), "{:?}", failure(&ev, union));
    let got = rows(&ev, union);
    let on_tool = |cell: &NamedCell| {
        matches!(cell, NamedCell::Entity { name, .. }
            if matches!(name.path.first(), Some(RoleSeg::OnToolVertex { .. })))
    };
    let proven = proofs(&doc, union, &got);
    let laid: Vec<(&NamedCoincidence, &Proof)> = got
        .iter()
        .zip(&proven)
        .filter(|(r, _)| r.relation == Relation::OnCarrier && r.cells.iter().any(on_tool))
        .collect();
    assert_eq!(
        laid.len(),
        1,
        "the premise: the levelled corner laid on the slab's top: {got:?}"
    );
    for (row, proof) in &laid {
        assert!(
            matches!(proof, Proof::Unproven { .. }),
            "a corner on the tool by its values is unproven: {row:?} {proof:?}"
        );
    }
    for (row, proof) in got.iter().zip(&proven) {
        if row.cells.iter().any(a_crossing) {
            assert_eq!(
                *proof,
                Proof::Structural(Rung::SameConstruction),
                "a crossing lies on the top by construction: {row:?}"
            );
        }
    }
}

/// **A crossing of a half a placement moves is not on the unmoved
/// face by construction**: [`a_split_on_a_faces_plane_lays_its_crossings_on_that_face`]'s
/// scene, with the upper half placed `(0.25, 0, 0)` along the slab
/// before the union. Each crossing's construction carries the
/// placement's map and the slab's top does not, so though the half
/// still rests on the top, no crossing row is the first rung's.
///
/// *Breaks if* a crossing is laid on its tool's face without the maps
/// above the split.
#[test]
fn a_placed_halfs_crossings_are_not_on_the_unplaced_face_by_construction() {
    let doc = ProfileDoc::empty_derived("coincide-placed-half", Tol::witness());
    let (doc, slab) = block(doc, (-1.0, 2.0), (-1.0, 2.0), 0.5);
    let (doc, x) = block_on(doc, slab, (0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
    let tool = crate::fixture::plane_on(&doc, slab, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: x.into(),
            tool,
        },
    );
    let upper = port(&doc, split, SplitHalf::Above);
    let (doc, moved) = crate::fixture::against(
        doc,
        slab,
        upper,
        &editor_core::test_support::shift([0.25, 0.0, 0.0]),
    );
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![moved.into(), slab.into()]),
        },
    );
    let ev = run(&doc);
    assert!(failure(&ev, union).is_none(), "{:?}", failure(&ev, union));
    let got = rows(&ev, union);
    let crossings: Vec<(&NamedCoincidence, Proof)> = got
        .iter()
        .zip(proofs(&doc, union, &got))
        .filter(|(r, _)| r.relation == Relation::OnCarrier && r.cells.iter().any(a_crossing))
        .collect();
    assert_eq!(
        crossings.len(),
        4,
        "the premise: the four crossings: {got:?}"
    );
    for (row, proof) in crossings {
        assert_ne!(
            proof,
            Proof::Structural(Rung::SameConstruction),
            "a placed crossing is read on the unplaced top by construction: {row:?}"
        );
    }
}

/// **An arc crossed twice reunites**: a disc's cylinder split by a
/// plane off its axis, so each rim circle is crossed twice and each
/// half holds one crossing of each sense on it, then the halves
/// unioned again. The halves' copies pair per crossing, the `Above`
/// half's `Enters` with the `Below` half's `Leaves`, so every crossing
/// row is the first rung's.
///
/// *Breaks if* the two halves' copies of a crossing are read with each
/// half's own sense, or ranked apart.
#[test]
fn an_arc_crossed_twice_reunites_by_construction() {
    let doc = ProfileDoc::empty_derived("coincide-arc-twice", Tol::witness());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::circle(0.0, 0.0, 0.5).expect("a circle").into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, disc) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, wall) = block_on(doc, disc, (-1.0, 1.0), (-1.0, 0.2), 0.0, 1.0);
    let tool = crate::fixture::plane_on(&doc, wall, [0.0, 0.2, 0.0], [0.0, 1.0, 0.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: disc.into(),
            tool,
        },
    );
    let (above, below) = (
        port(&doc, split, SplitHalf::Above),
        port(&doc, split, SplitHalf::Below),
    );
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![above.into(), below.into()]),
        },
    );
    let ev = run(&doc);
    assert!(failure(&ev, union).is_none(), "{:?}", failure(&ev, union));
    let got = rows(&ev, union);
    let crossings: Vec<(&NamedCoincidence, Proof)> = got
        .iter()
        .zip(proofs(&doc, union, &got))
        .filter(|(r, _)| r.cells.iter().any(a_crossing))
        .collect();
    assert_eq!(
        crossings.len(),
        4,
        "the premise: two crossings on each rim: {got:?}"
    );
    for (row, proof) in crossings {
        assert_eq!(
            proof,
            Proof::Structural(Rung::SameConstruction),
            "a crossing's two copies are one construction: {row:?}"
        );
    }
}

/// **A section edge lies on the operand face it runs across**: a row
/// laying the upper half's section edge on the lower half's fragment
/// of that edge's wall is the first rung's, and one laying it on the
/// fragment of a wall it does not cross is not. The rows are written
/// here: no node decides an edge on a face of the other half.
///
/// *Breaks if* a section edge is not read as on its wall, or is read
/// as on every wall.
#[test]
fn a_section_edge_lies_on_the_wall_it_runs_across() {
    let doc = ProfileDoc::empty_derived("coincide-section-edge", Tol::witness());
    let (doc, cube) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let tool = crate::fixture::plane_on(&doc, cube, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: cube.into(),
            tool,
        },
    );
    let (above, below) = (
        port(&doc, split, SplitHalf::Above),
        port(&doc, split, SplitHalf::Below),
    );
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![above.into(), below.into()]),
        },
    );
    let ev = run(&doc);
    let names = |half| -> Vec<StableName> {
        crate::fixture::half(&ev, split, half)
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    };
    let (upper, lower) = (names(SplitHalf::Above), names(SplitHalf::Below));
    let (edge, across) = upper
        .iter()
        .find_map(|n| match n.path.first() {
            Some(RoleSeg::SectionEdge { face }) => Some((n.clone(), face.clone())),
            _ => None,
        })
        .expect("the premise: a section edge of the upper half");
    let fragment = |of: &dyn Fn(&StableName) -> bool| {
        lower
            .iter()
            .find(|n| {
                n.kind == EntityKind::Face
                    && matches!(n.path.first(), Some(RoleSeg::SplitFragment { parent }) if of(parent))
            })
            .cloned()
            .expect("the premise: a fragment of the lower half")
    };
    let its_wall = fragment(&|parent| *parent == *across);
    let another = fragment(&|parent| {
        *parent != *across && matches!(parent.path.first(), Some(RoleSeg::Lateral(_)))
    });
    let laid = |face: &StableName| {
        let margin = MarginDiag::value(0.0);
        NamedCoincidence {
            cells: vec![entity(above, &edge), entity(below, face)],
            relation: Relation::OnCarrier,
            site: DecisionSite::VertexFusion,
            margin,
            discharge: topo::Discharge::of(margin),
            origin: coincide::RowOrigin::Node,
        }
    };
    assert_eq!(
        proof(&doc, union, &laid(&its_wall)),
        Proof::Structural(Rung::SameConstruction),
        "the section edge on its own wall's fragment"
    );
    assert_ne!(
        proof(&doc, union, &laid(&another)),
        Proof::Structural(Rung::SameConstruction),
        "the section edge on a wall it does not cross"
    );
}

/// Two unit blocks apart along x, their caps and y-walls on one
/// carrier each, joined by `op`: the boolean's own rows and its node.
fn apart(subtract: bool, id: &str) -> (ProfileDoc, Evaluation<f64>, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(id, Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block_on(doc, a, (2.0, 3.0), (0.0, 1.0), 0.0, 1.0);
    let boolean = if subtract {
        Node::Subtract {
            from: a.into(),
            tool: b.into(),
        }
    } else {
        Node::Union {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        }
    };
    let (doc, node) = insert(doc, boolean);
    let ev = run(&doc);
    assert!(failure(&ev, node).is_none(), "{:?}", failure(&ev, node));
    (doc, ev, node)
}

/// **Faces on one carrier that never meet record no row, through the
/// containment fallback too.** Two blocks apart, their caps and y-walls
/// on one carrier each: the union's boundaries never cross, so it is
/// the fallback's assembly, and the subtraction's is operand A whole
/// (the single-operand finish). No face of one block meets a face of
/// the other, so the result records no row (D1).
#[test]
fn the_fallbacks_record_no_row_for_faces_that_never_meet() {
    for (op, subtract, id) in [
        ("union", false, "coincide-apart-union"),
        ("subtract", true, "coincide-apart-subtract"),
    ] {
        let (doc, ev, node) = apart(subtract, id);
        let got = rows(&ev, node);
        assert!(got.is_empty(), "{op:?}: no row for faces apart: {got:?}");
        assert!(unproven(&doc, &ev).is_empty(), "{op:?}");
    }
}

/// A one-loop profile program.
fn profile_of(doc: ProfileDoc, steps: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![steps.into()],
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// **A profile junction the lattice reads as a corner is no row on its
/// profile** (§11 row 21, at the document). A line meets an arc at a
/// turn `φ = √ε`: `sin φ · arm`, far past the band, which the lattice
/// reads as a corner, and so does validation's joint pass, which reads
/// the same turn (`profile::Gate::PathJunctionTurn`). The profile builds with no
/// tangent joint, so it carries no `ProfileJunction` row and the check
/// reports nothing; a circle, whose joints its form constructs, holds
/// none either. A junction a document's profile could decide tangent
/// would have to read Zero at validation's arm, which is at least the
/// lattice's, and the lattice refuses an undeclared Zero junction, so
/// no document reaches that arm
/// (`work/coincide/a-profile-junction-row-has-no-reaching-document.md`).
///
/// Red if the junction refuses, or a row is recorded for it or for the
/// circle.
#[test]
fn a_profile_junction_the_lattice_reads_as_a_corner_is_no_row() {
    let phi = Tol::witness().eps().sqrt();
    let c = [1.0 - phi.sin(), phi.cos()];
    let doc = ProfileDoc::empty_derived("g_profile_junction", Tol::witness());
    let (doc, p) = profile_of(
        doc,
        LoopProgram::Chain(vec![
            ProgramStep::Start(len2([0.0, 0.0])),
            ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 0.0]))),
            ProgramStep::ArcTo(ProgramArcData::Center {
                c: len2(c),
                winding: profile::ArcSweep::Ccw,
                target: ProgramTarget::Point(len2([c[0], c[1] + 1.0])),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]),
    );
    let (doc, circle) = profile_of(
        doc,
        LoopProgram::Circle {
            centre: len2([0.0, 0.0]),
            radius: len(1.0),
        },
    );
    let ev = run(&doc);
    assert!(
        rows(&ev, p).is_empty(),
        "the junction is a corner: {:?}",
        rows(&ev, p)
    );
    assert!(
        rows(&ev, circle).is_empty(),
        "a circle's joints are constructed"
    );
    let findings = unproven(&doc, &ev);
    assert!(findings.is_empty(), "{findings:?}");
}

/// **A same-carrier junction no constructor made refuses at
/// evaluation**, the door admitting it (`[recipe.doors]`: a junction's
/// turn is a value). A leg of `ε/10` rise over 1 mm turns off the 10 m
/// line by `1e-7` rad. Levered by the shorter leg's arm, the lattice
/// reads that turn as `0.1ε`, Zero, and refuses the undeclared tangent
/// junction at step 2, as validation reads the same leg's far end
/// within ε of the line, one carrier continuing. Before the shorter-arm
/// reading the lattice levered the 10 m arriving leg and built a corner
/// validation recorded as one `SameOriented` row at `ProfileJunction`;
/// with both reading the short leg, a document reaches neither of that
/// arm's relations
/// (`work/coincide/a-profile-junction-row-has-no-reaching-document.md`).
///
/// Red if the junction builds, or refuses for anything but its turn.
#[test]
fn a_profile_junction_on_one_carrier_refuses_at_evaluation() {
    let rise = 0.1 * Tol::witness().eps();
    let doc = ProfileDoc::empty_derived("g_profile_same_carrier", Tol::witness());
    let node = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, 0.0])),
                ProgramStep::LineTo(ProgramTarget::Point(len2([10.0, 0.0]))),
                ProgramStep::LineTo(ProgramTarget::Point(len2([10.001, rise]))),
                ProgramStep::LineTo(ProgramTarget::Point(len2([10.001, 5.0]))),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let applied = doc
        .apply(
            &editor_core::DocEdit::InsertNode {
                node: Box::new(node),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("the door reads no value");
    let id = applied.record.minted.expect("the insert mints the profile");
    let ev = editor_core::test_support::evaluate::<f64>(
        &applied.doc,
        None,
        &editor_core::CancelToken::new(),
        &editor_core::EvalOptions::default(),
        Tol::witness(),
    );
    match ev.node_error(id).map(|e| &e.kind) {
        Some(editor_core::NodeErrorKind::ProfileReplay {
            loop_: 0,
            member,
            error:
                error @ profile::ReplayError {
                    kind: profile::ReplayErrorKind::Path(e),
                    ..
                },
        }) if member.is_empty()
            && error.step() == 2
            && e.kind() == profile::PathErrorKind::JunctionTurnWithinTolerance => {}
        other => panic!("the junction refuses as tangent at step 2, got {other:?}"),
    }
}

/// The names of `node`'s edges with both ends at height `z`.
fn rim_named(ev: &Evaluation<f64>, node: RecipeNodeId, z: f64) -> Vec<StableName> {
    let body = match &ev.value(node).expect("the node evaluated").payload {
        ValuePayload::Body(b) => crate::fixture::in_space(b),
        other => panic!("expected a body, got {other:?}"),
    };
    let height = |v| body.get_point(body.get_vertex(v).unwrap().point).unwrap().z;
    let mut rim: Vec<StableName> = table(ev, node)
        .iter()
        .filter_map(|(n, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Edge(e) => {
                    let (v0, v1) = body.edge_vertices(e).unwrap();
                    let ends = [v0, v1];
                    ends.iter()
                        .all(|&v| (height(v) - z).abs() < 1e-12)
                        .then(|| n.clone())
                }
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .collect();
    rim.sort();
    rim
}

/// **A blend's tangent joints and coaxial supports leave the battery**.
/// A disc (a circle profile extruded) filleted along its top rim: the
/// fillet holds one `Coaxial` row per rim link, decided at
/// `BatterySupportAxis` over the cap and the wall, and one
/// `Tangent { aligned: true }` row per junction, decided at
/// `BatteryJoint` over the two rim edges meeting there, each named by
/// the disc's own names. The cap and the wall are two constructions;
/// replayed with every variable a symbol, each coaxiality is the zero
/// polynomial, and so is each joint's form now that the disc reads no
/// frame (D10): nothing is reported.
///
/// Red if either decision stops being recorded, or is not carried to
/// the fillet's value.
#[test]
fn a_filleted_disc_records_its_coaxial_supports_and_tangent_joints() {
    let doc = ProfileDoc::empty_derived("coincide-disc", Tol::witness());
    let (doc, p) = profile_of(
        doc,
        LoopProgram::Circle {
            centre: len2([0.0, 0.0]),
            radius: len(1.0),
        },
    );
    let (doc, disc) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let ev = run(&doc);
    let rim = rim_named(&ev, disc, 1.0);
    let (doc, fillet) = insert(doc, Node::fillet(disc, len(0.1), rim.clone()));
    let ev = run(&doc);
    let got = rows(&ev, fillet);
    assert_eq!(rim.len(), 2, "the circle's rim is two arcs");
    assert_eq!(got.len(), 4, "two supports, two joints: {got:?}");
    let (axes, joints) = got.split_at(2);
    for row in axes {
        assert_eq!(
            (row.relation, row.site),
            (Relation::Coaxial, DecisionSite::BatterySupportAxis)
        );
        let kinds: Vec<EntityKind> = row
            .cells
            .iter()
            .map(|cell| match cell {
                NamedCell::Entity { input, name } if Some(*input) == doc.output(disc, 0) => {
                    name.kind
                }
                cell => panic!("a support is a face of the disc: {cell:?}"),
            })
            .collect();
        assert_eq!(kinds, [EntityKind::Face; 2], "{row:?}");
    }
    for row in joints {
        assert_eq!(
            (row.relation, row.site),
            (
                Relation::Tangent { aligned: true },
                DecisionSite::BatteryJoint
            )
        );
        let names: Vec<&StableName> = row
            .cells
            .iter()
            .map(|cell| match cell {
                NamedCell::Entity { input, name } if Some(*input) == doc.output(disc, 0) => name,
                cell => panic!("a joint's cells are edges of the disc: {cell:?}"),
            })
            .collect();
        assert!(
            names[0] != names[1] && names.iter().all(|n| rim.contains(n)),
            "a joint names the disc's two rim edges: {row:?}"
        );
    }
    let proved = proofs(&doc, fillet, &got);
    assert_eq!(
        proved,
        [const { Proof::Structural(Rung::MarginIdentity) }; 4],
        "each support's departure from the shared axis, and each joint's, is the zero \
         polynomial"
    );
    let findings = unproven(&doc, &ev);
    assert!(
        findings.is_empty(),
        "the report carries the door's verdict, every row proven: {findings:?}"
    );
}

/// **A union records a vertex touch once, as a pair does.** Two blocks
/// kissing at a corner: their two-member union — the pair — holds one
/// `VertexFusion` row, cited by its one record. Folded into a union with
/// a third block apart, the pairwise judgement decides the same touch
/// and publishes its row, and the fold step's row, which the union's
/// record cites, states the same two member cells, so the record cites
/// the judged row: the union's rows and findings are the pair's, the
/// vertex touch once.
#[test]
fn a_union_records_a_vertex_touch_once() {
    let doc = ProfileDoc::empty_derived("coincide-union-kiss", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block_on(doc, a, (1.0, 2.0), (1.0, 2.0), 1.0, 2.0);
    let (doc, far) = block_on(doc, a, (6.0, 7.0), (0.0, 1.0), 0.0, 1.0);
    let (doc, pair) = crate::fixture::union_over(doc, &[a, b]);
    // The kiss is the last step's, so its record is the union's.
    let (doc, union) = crate::fixture::union_over(doc, &[far, a, b]);
    let ev = run(&doc);
    let mut all = Vec::new();
    for (what, node) in [("pair", pair), ("union", union)] {
        let got = rows(&ev, node);
        let fusions = got
            .iter()
            .filter(|r| r.site == DecisionSite::VertexFusion)
            .count();
        assert_eq!(
            fusions, 1,
            "{what}: one vertex row for the one kiss: {got:#?}"
        );
        let value = ev.value(node).expect("evaluated");
        let ValuePayload::Boolean(editor_core::BooleanValue::Body { .. }) = &value.payload else {
            panic!("{what}: a boolean body")
        };
        let contacts = &value.contacts();
        assert_eq!(contacts.len(), 1, "{what}: one record: {contacts:?}");
        all.push(got.len());
    }
    assert_eq!(all[0], all[1], "the union's rows are the pair's");
    let findings = unproven(&doc, &ev);
    let at = |node| {
        findings
            .iter()
            .filter(|f| matches!(f.subject, FindingSubject::Node(n) if n == node))
            .count()
    };
    assert_eq!(at(pair), at(union), "{findings:#?}");
}

/// **The door's cost on `node`'s rows, measured**: the deferred replay,
/// then each row's margin discharged, with its time and its DAG's size,
/// and for a row left unproven its forms and the nodes they froze,
/// in the door's own session (`coincide::with_replay_session`); a dial
/// opens another, at `TERMS` terms (the door's 256 unset) and without
/// the drive's retry ladder under `NORETRY`. Release builds;
/// `--nocapture`.
fn measure_rows(doc: &ProfileDoc, node: RecipeNodeId) {
    use geom_core::sym::deferred;
    use geom_core::{Sym, SymBudget, SymRules};
    let symbols = editor_core::EvalOptions {
        symbols: true,
        ..editor_core::EvalOptions::default()
    };
    let t = std::time::Instant::now();
    // The door's own session (`coincide::with_replay_session`), unless a
    // dial asks for another: `TERMS=<n>` a budget, `NORETRY` no ladder.
    let dialled = std::env::var_os("TERMS").is_some() || std::env::var_os("NORETRY").is_some();
    let body = |opts: &editor_core::EvalOptions| {
        let ev: Evaluation<Sym<f64>> = editor_core::test_support::evaluate(
            doc,
            None,
            &editor_core::CancelToken::new(),
            opts,
            Tol::witness(),
        );
        eprintln!("replay {:?}", t.elapsed());
        let rows = ev
            .value(node)
            .expect("the node replays")
            .coincidences
            .to_vec();
        for r in &rows {
            let t = std::time::Instant::now();
            let d = deferred::discharge(r.margin);
            eprintln!(
                "ROW {:?} {:?} {:?} {:?} {:?}",
                r.site,
                r.relation,
                d,
                t.elapsed(),
                deferred::dag_size(r.margin)
            );
            if !d {
                for f in deferred::render(r.margin) {
                    eprintln!("  FORM {f}");
                }
                for f in deferred::explain_frozen(r.margin, 3) {
                    eprintln!("  FROZE {f}");
                }
            }
        }
    };
    let ((), counts) = if dialled {
        let opts = symbols.clone();
        deferred::with_deferred_session(
            SymBudget {
                max_terms: std::env::var("TERMS")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(256),
                max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
            },
            SymRules::shipped(),
            if std::env::var_os("NORETRY").is_some() {
                geom_core::SymRetry::none()
            } else {
                editor_core::drive::DEFAULT_SYM_RETRY
            },
            || body(&opts),
        )
    } else {
        coincide::with_replay_session(symbols, |opts| body(opts))
    };
    eprintln!("total {:?} {counts:?}", t.elapsed());
}

#[test]
#[ignore = "a measurement: run in release with --nocapture"]
fn measure_the_box_mitre_at_sym() {
    let doc = ProfileDoc::empty_derived("coincide-mitre", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 2.0), (0.0, 1.5), 1.0);
    let ev = run(&doc);
    let corners = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.5], [0.0, 1.5]];
    let rim = |z: f64| -> Vec<StableName> {
        (0..4)
            .map(|i| {
                let (p, q) = (corners[i], corners[(i + 1) % 4]);
                edge_named(&ev, the_box, [p[0], p[1], z], [q[0], q[1], z])
            })
            .collect()
    };
    let edges: Vec<StableName> = [rim(0.0), rim(1.0)].concat();
    let (doc, fillet) = insert(doc, Node::fillet(the_box, len(0.1), edges));
    measure_rows(&doc, fillet);
}

#[test]
#[ignore = "a measurement: run in release with --nocapture"]
fn measure_the_filleted_disc_at_sym() {
    let doc = ProfileDoc::empty_derived("coincide-disc", Tol::witness());
    let (doc, p) = profile_of(
        doc,
        LoopProgram::Circle {
            centre: len2([0.0, 0.0]),
            radius: len(1.0),
        },
    );
    let (doc, disc) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let ev = run(&doc);
    let rim = rim_named(&ev, disc, 1.0);
    let (doc, fillet) = insert(doc, Node::fillet(disc, len(0.1), rim));
    measure_rows(&doc, fillet);
}

/// **The door binds every variable a symbol of its own; the analysis
/// lane binds an untoleranced one as its value**
/// (`unproven-coincidence-lint-binds-every-variable-as-a-symbol`). The
/// declared rest above stands a plate on a block whose height and the
/// plate's floor are two variables typed to one metre — the floor a
/// slide of the block's start cap along its outward normal, `−z`, by
/// `−1`: the lint reports the row (that test), and here the two
/// environments read their sum. In the analysis lane's environment
/// both are constants, so the sum decides Zero as a theorem; in the
/// door's they are two symbols, so it decides Zero only by value.
#[test]
fn two_variables_typed_equal_are_one_constant_to_the_analysis_lane_and_two_symbols_to_the_door() {
    use editor_core::analysis::{ParamBox, var_env_over, var_env_symbolic};
    use editor_core::{FreeVar, expr::ParamValue};
    use geom_core::{Band, Decide, Sym, SymBudget};
    let doc = ProfileDoc::empty_derived("coincide-two-metres", Tol::witness());
    let (doc, base) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, _) = block_on(doc, base, (0.5, 1.5), (0.5, 1.5), 1.0, 0.5);
    let typed = |want: f64| -> Vec<editor_core::VarId> {
        doc.free_vars()
            .filter_map(|(id, free)| match *free {
                FreeVar::Continuous { value, .. } => (value == want).then_some(id),
                _ => None,
            })
            .collect()
    };
    let (heights, floors) = (typed(1.0), typed(-1.0));
    assert!(
        !heights.is_empty() && !floors.is_empty(),
        "the block's height and the plate's floor: {heights:?} {floors:?}"
    );
    let metres = [heights[0], floors[0]];
    let band = Band::linear(Tol::witness()).expect("a band");
    let difference = |env: &editor_core::VarEnv<Sym<f64>>| {
        let value = |&id: &VarId| match env.binding(id) {
            Ok(ParamValue::Continuous { value, .. }) => *value,
            other => panic!("{id:?} binds {other:?}"),
        };
        let decided = (value(&metres[0]) + value(&metres[1]))
            .sign_within(band)
            .expect("a difference of nothing decides");
        (decided.sign, decided.margin.marked_proven())
    };
    let budget = SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    };
    let ((analysis, door), _) = geom_core::sym::with_session(budget, || {
        let over = var_env_over::<Sym<f64>, _>(&doc, &ParamBox::from_axes(Default::default()))
            .expect("the nominal box binds");
        let symbolic = var_env_symbolic::<Sym<f64>, _>(&doc).expect("every variable binds");
        (difference(&over), difference(&symbolic))
    });
    assert_eq!(
        analysis,
        (geom_core::Sign::Zero, true),
        "the analysis lane reads two constants and their sum is the zero polynomial"
    );
    assert_eq!(
        door,
        (geom_core::Sign::Zero, false),
        "the door reads two symbols: Zero at the values, no proof"
    );
}

/// **Two variables typed equal name the edit that reads one for both**
/// (the door's recourse, "make the slot reading `v` read `w`").
/// `blocks_on_one_floor` stands two unit cubes on one floor, each
/// extruded by a height of its own typed one metre, so the union's
/// flush tops differ by the two heights' difference alone: the door
/// reads that residual off the replay, `|h₀ − h₁|`, and names both.
///
/// - **Neither named**: the second cube's height reads the first's, the
///   one declared first, and the finding names the first height before
///   the second slot reads it (an anonymous variable has one reader).
/// - **The first named**: the same pair, and the finding names no
///   naming step.
/// - **The second named alone**: the first cube's height reads the
///   named one, so no naming step is needed.
/// - **The edit applied** (the second extrude reads the first height,
///   named): the tops prove.
///
/// Red if the residual stops naming the two heights, picks the other
/// one to read, says a naming step for a named variable or none for an
/// anonymous one, or the edit it names does not prove the row.
#[test]
fn two_heights_typed_equal_name_the_edit_that_reads_one_for_both() {
    let cd = crate::corpus::blocks_on_one_floor::document();
    let extrudes: Vec<RecipeNodeId> = cd
        .doc
        .ids()
        .into_iter()
        .filter(|&id| matches!(cd.doc.node(id), Some(Node::Extrude { .. })))
        .collect();
    let height = |node| {
        cd.doc
            .slot(node, editor_core::SlotId::Distance)
            .expect("an extrude reads its distance")
    };
    // The floor, then the two cubes, in recipe order.
    let [_, first, second] = extrudes[..] else {
        panic!("three extrudes: {extrudes:?}")
    };
    let (h0, h1) = (height(first), height(second));
    let rename = |doc: ProfileDoc, var: editor_core::VarId, name: &str| {
        crate::fixture::step(
            doc,
            editor_core::DocEdit::RenameVar {
                var: var.into(),
                name: Some(editor_core::VarName::new(name).expect("a name")),
            },
        )
        .0
    };
    // The rows the door names a variable edit for, and the finding each
    // draws, said with the document's names.
    let edits = |doc: &ProfileDoc| {
        let ev = run(doc);
        let rows: Vec<(NamedCoincidence, coincide::Recourse)> = proved_rows(doc, &ev)
            .into_iter()
            .flat_map(|(_, rows, proofs)| rows.into_iter().zip(proofs))
            .filter_map(|(row, proof)| match proof {
                Proof::Unproven {
                    recourse: recourse @ coincide::Recourse::OneVariable { .. },
                    ..
                } => Some((row, recourse)),
                Proof::Unproven { .. } | Proof::Structural(_) => None,
            })
            .collect();
        let findings: Vec<String> = unproven(doc, &ev)
            .iter()
            .filter(|f| {
                matches!(&f.evidence, CheckEvidence::UnprovenCoincidence { row, .. }
                    if rows.iter().any(|(r, _)| **row == *r))
            })
            .map(|f| {
                editor_core::Said(f, editor_core::Speaker::of(doc))
                    .sentence()
                    .to_string()
            })
            .collect();
        (rows, findings)
    };
    let one = |from, to, to_named| coincide::Recourse::OneVariable { from, to, to_named };
    let cases = [
        (
            "neither named",
            cd.doc.clone(),
            one(h1, h0, false),
            format!("name #{} and make the slot reading #{} read it", h0.0, h1.0),
        ),
        (
            "the first named",
            rename(cd.doc.clone(), h0, "cube"),
            one(h1, h0, true),
            format!("Recourse: make the slot reading #{} read cube", h1.0),
        ),
        (
            "the second named alone",
            rename(cd.doc.clone(), h1, "top"),
            one(h0, h1, true),
            format!("Recourse: make the slot reading #{} read top", h0.0),
        ),
    ];
    let mut tops = None;
    for (case, doc, want, edit) in cases {
        let (rows, findings) = edits(&doc);
        assert_eq!(
            rows.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>(),
            [want],
            "{case}: the tops alone name the edit: {rows:?}"
        );
        assert!(
            findings.len() == 1 && findings[0].contains(&edit),
            "{case}: the tops' finding says {edit:?}: {findings:?}"
        );
        tops = Some(rows[0].0.clone());
    }
    let tops_row = tops.expect("three cases");
    let doc = rename(cd.doc.clone(), h0, "cube");
    let (doc, _) = crate::fixture::step(
        doc,
        editor_core::DocEdit::SetParam {
            node: second,
            slot: editor_core::SlotId::Distance,
            value: Formula::var(h0, editor_core::Dimension::Length).into(),
            fresh: Vec::new(),
        },
    );
    let ev = run(&doc);
    let proofs: Vec<Proof> = proved_rows(&doc, &ev)
        .into_iter()
        .flat_map(|(_, rows, proofs)| rows.into_iter().zip(proofs))
        .filter(|(r, _)| r.cells == tops_row.cells && r.relation == tops_row.relation)
        .map(|(_, proof)| proof)
        .collect();
    assert!(
        matches!(proofs[..], [Proof::Structural(_)]),
        "the edit applied: one height read twice proves the tops: {proofs:?}"
    );
}

/// **A formula's constant is exact at `Sym`**: `Ratio::eval` embeds
/// its numerator and denominator and divides, and the symbolic tier
/// holds the quotient as the rational it is, so `(1/3)·3 − 1` and
/// `(1/10)·10 − 1` are the zero polynomial, where `f64` rounds both
/// quotients.
#[test]
fn a_ratio_evaluates_exactly_at_sym() {
    use geom_core::{Band, Decide, Sym, SymBudget};
    let band = Band::linear(Tol::witness()).expect("a band");
    let budget = SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    };
    let (theorems, _) = geom_core::sym::with_session(budget, || {
        [(1, 3), (1, 10), (-7, 6)].map(|(num, den)| {
            let ratio = editor_core::Ratio::new(num, den).expect("in range");
            let whole = editor_core::Ratio::new(num, 1).expect("in range");
            let back = ratio.eval::<Sym<f64>>()
                * editor_core::Ratio::new(den as i64, 1)
                    .expect("in range")
                    .eval::<Sym<f64>>()
                - whole.eval::<Sym<f64>>();
            back.sign_within(band)
                .expect("decides")
                .margin
                .marked_proven()
        })
    });
    assert_eq!(theorems, [true; 3]);
}

/// **The door's proof of each row of the corpus**, one line a row
/// (`ROW <document> <node> <index> <relation> <site> <proof>`), the
/// `⊔`s' at-rest rows among them, over the registry and INTENT stage
/// 6's scenes beside it, whose refused nodes are a line each (`REFUSED
/// <document> <node> <kind>`): the instrument a change to a rung is
/// diffed by, base against head. A census, not a gate.
#[test]
#[ignore = "a census: cargo nextest run -p editor-core --run-ignored only --no-capture -E 'test(=coincidence_door::census_the_door_per_row_over_the_corpus)'"]
fn census_the_door_per_row_over_the_corpus() {
    for cd in crate::corpus::documents()
        .into_iter()
        .chain(crate::corpus::stage6_beside_the_registry())
    {
        let ev = run(&cd.doc);
        for (node, _) in ev.stands() {
            if let Some(e) = crate::fixture::own_failure(&ev, node) {
                let kind = match &e.kind {
                    editor_core::NodeErrorKind::Boolean { error: b, .. } => {
                        format!(
                            "Boolean/{}",
                            crate::fixture::variant_name(&format!("{b:?}"))
                        )
                    }
                    kind => crate::fixture::variant_name(&format!("{kind:?}")),
                };
                println!("REFUSED {} {} {kind}", cd.name, node.0.ordinal());
            }
        }
        for (node, rows, proofs) in proved_rows(&cd.doc, &ev) {
            for (i, (row, proof)) in rows.iter().zip(&proofs).enumerate() {
                println!(
                    "ROW {} {} {i} {:?} {:?} {}",
                    cd.name,
                    node.0.ordinal(),
                    row.relation,
                    row.site,
                    proof_words(proof)
                );
            }
        }
        // The `⊔`s' at-rest rows, each under its first copy's placement,
        // as the `unproven-coincidence` check asks them.
        for (i, (node, row)) in at_rest_rows(&cd.doc, &ev).iter().enumerate() {
            println!(
                "ROW {} {} at-rest/{i} {:?} {:?} {}",
                cd.name,
                node.0.ordinal(),
                row.relation,
                row.site,
                proof_words(&proof(&cd.doc, *node, row))
            );
        }
    }
}

/// **A proof in the census's words**: the rung that proved it, or
/// `unproven/<replay>/<recourse>`, a variable edit by its kind alone and
/// a mate by its pose's.
pub(crate) fn proof_words(proof: &Proof) -> String {
    match proof {
        Proof::Structural(rung) => format!("{rung:?}"),
        Proof::Unproven {
            residual,
            recourse: coincide::Recourse::OneVariable { .. },
        } => format!("unproven/{:?}/OneVariable", residual.replay),
        Proof::Unproven {
            residual,
            recourse: coincide::Recourse::Mate(edit),
        } => format!("unproven/{:?}/Mate({:?})", residual.replay, edit.kind),
        Proof::Unproven { residual, recourse } => {
            format!("unproven/{:?}/{recourse:?}", residual.replay)
        }
    }
}

/// **Every evaluated node's rows, each with the door's proof**, in
/// evaluation then decision order, asked of the door at once.
pub(crate) fn proved_rows(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
) -> Vec<(RecipeNodeId, Vec<NamedCoincidence>, Vec<Proof>)> {
    let nodes: Vec<(RecipeNodeId, &[NamedCoincidence])> = ev
        .order
        .iter()
        .filter_map(|&node| ev.value(node).map(|v| (node, &*v.coincidences)))
        .filter(|(_, rows)| !rows.is_empty())
        .collect();
    let proofs = coincide::prove(
        doc,
        &nodes,
        None,
        Tol::witness(),
        &editor_core::Stop::default(),
    )
    .expect("an uncanceled door");
    nodes
        .into_iter()
        .zip(proofs)
        .map(|((node, rows), proofs)| (node, rows.to_vec(), proofs))
        .collect()
}

/// **The at-rest rows of `doc`'s `⊔`s**: the world product's, then each
/// other `⊔`'s that gathered, each under its first copy's node.
pub(crate) fn at_rest_rows(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
) -> Vec<(RecipeNodeId, NamedCoincidence)> {
    let Ok(product) = editor_core::product_recorded(doc, ev, Tol::witness()) else {
        return Vec::new();
    };
    product
        .coincidences
        .iter()
        .chain(
            product
                .assembles
                .iter()
                .filter_map(|assemble| assemble.gather.as_ref().ok())
                .flat_map(|gathered| gathered.coincidences.iter()),
        )
        .map(|r| (r.copies.0.node, r.row.clone()))
        .collect()
}

/// **What the door proves on the corpus**: every document's rows, by
/// the rung that proved each or why none did, and what the door costs:
/// the replay at `Sym` alone, of the rows' nodes and what they read, and
/// the whole door, whose difference is the discharge. A census for the PR that changes a rung, not a gate.
#[test]
#[ignore = "a census: run in release with --nocapture"]
fn census_the_door_over_the_corpus() {
    for cd in crate::corpus::documents() {
        let ev = run(&cd.doc);
        let nodes: Vec<(RecipeNodeId, &[NamedCoincidence])> = ev
            .order
            .iter()
            .filter_map(|&node| ev.value(node).map(|v| (node, &*v.coincidences)))
            .filter(|(_, rows)| !rows.is_empty())
            .collect();
        let t = std::time::Instant::now();
        // The replay alone, in the door's own session.
        let replay = (!nodes.is_empty()).then(|| {
            coincide::with_replay_session(
                editor_core::EvalOptions {
                    symbols: true,
                    ..editor_core::EvalOptions::default()
                },
                |opts| {
                    let mut read: Vec<RecipeNodeId> = Vec::new();
                    for &(node, rows) in &nodes {
                        for row in rows {
                            read.extend(coincide::reads_of(&cd.doc, node, row));
                        }
                    }
                    let _ = editor_core::eval::evaluate_reads::<geom_core::Sym<f64>>(
                        &cd.doc,
                        &read,
                        None,
                        &editor_core::CancelToken::new(),
                        opts,
                        Tol::witness(),
                    );
                },
            );
            t.elapsed()
        });
        let t = std::time::Instant::now();
        let proofs = coincide::prove(
            &cd.doc,
            &nodes,
            None,
            Tol::witness(),
            &editor_core::Stop::default(),
        )
        .expect("an uncanceled door");
        let door = t.elapsed();
        let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
        for ((_, rows), proofs) in nodes.iter().zip(&proofs) {
            for (row, proof) in rows.iter().zip(proofs) {
                *tally
                    .entry(format!("{:?} {}", row.site, proof_words(proof)))
                    .or_default() += 1;
            }
        }
        eprintln!(
            "CENSUS {} door {door:?} replay {replay:?} {tally:?}",
            cd.name
        );
    }
}

#[test]
#[ignore = "a measurement: CORPUS=<name>, release, --nocapture"]
fn measure_a_corpus_document_at_sym() {
    let name = std::env::var("CORPUS").expect("CORPUS names a corpus document");
    let cd = crate::corpus::documents()
        .into_iter()
        .find(|cd| cd.name == name)
        .expect("a corpus document");
    let ev = run(&cd.doc);
    for &node in &ev.order {
        if ev.value(node).is_some_and(|v| !v.coincidences.is_empty()) {
            eprintln!("NODE {node:?}");
            measure_rows(&cd.doc, node);
        }
    }
}

/// **The door's words for a row it did not prove**, each its own: the
/// replay found no identity, the row was not replayed at all, or it
/// stands on a part.
#[test]
fn an_unproven_row_says_why_the_replay_left_it() {
    use coincide::Unreplayed as U;
    assert_eq!(
        [U::Numeric, U::NotReplayed, U::ThroughAPart].map(|u| u.to_string()),
        [
            "with every variable a symbol, neither the carriers' verdict nor the deciding \
             margin is shown identically zero within the door's budget",
            "the row is not replayed with every variable a symbol",
            "the row stands on a part, which the replay with every variable a symbol does not \
             read through",
        ]
    );
}

/// **The composed dies state no coincidence**, so the door has nothing
/// to prove and nothing to report. Each pip's wall is one band (a full
/// revolve), so its rim is one closed edge and its fillet one chain with
/// no joint: no blend joint publishes a
/// `sweep::blend::BlendDecision::ChainG1` margin (where a rim of two
/// seam-split arcs had two joints, which proved).
///
/// The dies' booleans state none either. A pip's ball stands partly in
/// the die, and its seam meridian passes out through the die's face at one
/// point: one crossing for `die_composed`'s one pip, and 21 for the tour's
/// (1, 2, 3, 4, 5 and 6 on the six faces). The cut makes each of those
/// points, and none is a coincidence of the two bodies. Red if a cut
/// states its own crossing: a `Meet` of the die's face and the pip's
/// meridian for each pip, 1 row and 21.
#[test]
fn the_composed_dies_state_no_coincidence_of_a_pips_own_crossing() {
    for name in ["die_composed", "die_composed_tour"] {
        let cd = crate::corpus::documents()
            .into_iter()
            .find(|cd| cd.name == name)
            .unwrap_or_else(|| panic!("{name} is a corpus document"));
        let (rows, _) = door_lines(&cd);
        assert_eq!(rows, Vec::<NamedCoincidence>::new(), "{name}");
    }
}

/// **A symbolic run takes one environment**: asked for symbols and a
/// parameter box too, it refuses every node, typed.
#[test]
fn a_symbolic_run_over_a_box_refuses_every_node() {
    use editor_core::{NodeErrorKind, ParamBox, ParamBoxError};
    let doc = ProfileDoc::empty_derived("coincide-symbols-box", Tol::witness());
    let (doc, _) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let opts = editor_core::EvalOptions {
        symbols: true,
        param_box: Some(std::sync::Arc::new(ParamBox::from_axes(
            std::collections::BTreeMap::new(),
        ))),
        ..editor_core::EvalOptions::default()
    };
    let ev: Evaluation<geom_core::Sym<f64>> = editor_core::test_support::evaluate(
        &doc,
        None,
        &editor_core::CancelToken::new(),
        &opts,
        Tol::witness(),
    );
    assert!(!ev.order.is_empty());
    for id in &ev.order {
        assert!(
            matches!(
                crate::fixture::own_failure(&ev, *id),
                Some(e) if matches!(
                    e.kind,
                    NodeErrorKind::ParamBox { source: ParamBoxError::SymbolsOverABox }
                )
            ),
            "{:?}",
            ev.stand(*id)
        );
    }
}

/// **A part's variables are symbols of its own document version.** Two
/// documents built by the same edits mint the same variable ids, and two
/// versions of one document share them; the door keys each symbol by the
/// document, the version its reference pins and the id, so two
/// documents' widths, or two versions', are two symbols and their
/// difference is no identity, while one version's width read twice (a
/// part instanced twice) is one symbol.
///
/// Red if a symbol is keyed by its id alone, or by its document without
/// the pin: the widths then cancel as a theorem.
#[test]
fn two_documents_variables_are_two_symbols() {
    use editor_core::ContentPin;
    use editor_core::analysis::{var_env_symbolic, var_env_symbolic_pinned};
    use editor_core::expr::ParamValue;
    use geom_core::{Band, Decide, Sym, SymBudget};
    let built = |seed: &str| {
        let doc = ProfileDoc::empty_derived(seed, Tol::witness());
        block(doc, (0.0, 1.0), (0.0, 1.0), 1.0).0
    };
    let (a, b) = (built("coincide-seam-a"), built("coincide-seam-b"));
    let ids: Vec<VarId> = a.free_vars().map(|(id, _)| id).collect();
    assert_eq!(
        ids,
        b.free_vars().map(|(id, _)| id).collect::<Vec<_>>(),
        "the same edits mint the same ids"
    );
    let band = Band::linear(Tol::witness()).expect("a band");
    let budget = SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    };
    let (decided, _) = geom_core::sym::with_session(budget, || {
        let (ea, eb) = (
            var_env_symbolic::<Sym<f64>, _>(&a).expect("every variable binds"),
            var_env_symbolic::<Sym<f64>, _>(&b).expect("every variable binds"),
        );
        let value = |env: &editor_core::VarEnv<Sym<f64>>, &id: &VarId| match env.binding(id) {
            Ok(ParamValue::Continuous { value, .. }) => *value,
            other => panic!("{id:?} binds {other:?}"),
        };
        let proven = |x: Sym<f64>| {
            let d = x.sign_within(band).expect("a difference decides");
            (d.sign, d.margin.marked_proven())
        };
        let pinned = |pin: u8| {
            var_env_symbolic_pinned::<Sym<f64>, _>(&a, Some(&ContentPin([pin; 32])))
                .expect("every variable binds")
        };
        let (v1, v1_again, v2) = (pinned(1), pinned(1), pinned(2));
        (
            proven(value(&ea, &ids[0]) - value(&eb, &ids[0])),
            proven(value(&ea, &ids[0]) - value(&ea, &ids[0])),
            proven(value(&v1, &ids[0]) - value(&v2, &ids[0])),
            proven(value(&v1, &ids[0]) - value(&v1_again, &ids[0])),
            proven(value(&ea, &ids[0]) - value(&v1, &ids[0])),
        )
    });
    assert_eq!(
        decided.0,
        (geom_core::Sign::Zero, false),
        "two documents' variable of one id: Zero at the values, two symbols"
    );
    assert_eq!(
        decided.1,
        (geom_core::Sign::Zero, true),
        "one document's variable read twice is one symbol"
    );
    assert_eq!(
        decided.2,
        (geom_core::Sign::Zero, false),
        "two pinned versions of one document: two symbols"
    );
    assert_eq!(
        decided.3,
        (geom_core::Sign::Zero, true),
        "one pinned version bound twice (a part instanced twice): one symbol"
    );
    assert_eq!(
        decided.4,
        (geom_core::Sign::Zero, false),
        "the document being evaluated and a pinned version of it: two symbols"
    );
}

/// **Two copies of one body are two constructions placed apart, never
/// one** (D10, `Placed::World`). A unit block placed at the identity
/// and again turned half a turn about z and moved 2 along x and 1
/// along y: the copies meet at x = 1, each by the image of the block's
/// own +x wall, and lie flush on four sides, so every row between them
/// names the same face, edge or vertex of the one construction in each
/// cell. The door walks each cell through its copy's placement, so
/// none of those rows is proven `SameConstruction`.
///
/// The seat and the two side walls are reported. Their coincidence
/// holds only because the turned copy's move equals the block's width.
/// The top and bottom walls lie on the planes both copies hold for every
/// value (the turn is about z), which the replay's carrier verdict
/// proves.
///
/// Red if the walk drops the placement: same-cell rows between copies
/// then read as one construction and go silent. And red if an unproven
/// row at rest gives the ball's reason: the ball's margin is past the
/// term budget here, and no budget makes a typed move the block's width,
/// so "raise the budget" would send the reader nowhere.
#[test]
fn two_copies_meeting_by_the_same_face_are_not_one_construction() {
    let doc = ProfileDoc::empty_derived("coincide-copies-same-face", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _) = crate::fixture::place(doc, the_box);
    let turned = editor_core::rotate_then_translate(
        [0.0, 0.0, 1.0],
        std::f64::consts::PI,
        [2.0, 1.0, 0.0],
        crate::fixture::band(),
    )
    .expect("a half-turn about z");
    let (doc, q) = crate::fixture::insert(
        doc,
        crate::fixture::stood(editor_core::BodyRead::plain(the_box)),
    );
    let doc = crate::fixture::pin(doc, q, &turned, &EvalOptions::default());
    let ev = run(&doc);
    // Asked at once, as the check asks them: a copy that a proven row reads
    // is offered no mate, which would stand in the reason's place.
    let rest = at_rest_rows(&doc, &ev);
    let nodes: Vec<_> = rest
        .iter()
        .map(|(node, row)| (*node, std::slice::from_ref(row)))
        .collect();
    let stop = editor_core::Stop::default();
    let proofs = coincide::prove(&doc, &nodes, None, Tol::witness(), &stop).expect("the door runs");
    let mut kinds: Vec<(topo::Relation, String)> = rest
        .iter()
        .zip(&proofs)
        .map(|((_, row), proof)| (row.relation, proof_words(&proof[0])))
        .collect();
    kinds.sort_by_key(|(relation, proof)| (format!("{relation:?}"), proof.clone()));
    let kinds: Vec<_> = kinds
        .iter()
        .map(|(r, proof)| (*r, proof.as_str()))
        .collect();
    let by_value = "unproven/Numeric/OneConstruction";
    assert_eq!(
        kinds,
        vec![
            (topo::Relation::SameOpposite, by_value),
            (topo::Relation::SameOriented, "CarrierVerdict"),
            (topo::Relation::SameOriented, "CarrierVerdict"),
            (topo::Relation::SameOriented, by_value),
            (topo::Relation::SameOriented, by_value),
        ],
        "the seat and the two side walls unproven, the top and bottom proven by their \
         carriers, none one construction"
    );
    let reported = unproven(&doc, &ev)
        .into_iter()
        .filter(|f| matches!(f.subject, FindingSubject::Copies { .. }))
        .count();
    assert_eq!(reported, 3, "and the check reports the three unproven");
}

/// **The door enters a report one way.** On a document whose union leaves
/// four rows unproven
/// (`a_boss_typed_tangent_to_a_cylinder_glues_one_unproven_tangency`),
/// the registry split at rest reads the door pending and holds none of
/// its findings; its job, run and settled, gives back the synchronous
/// report exactly, findings in the same places. A body in more pieces
/// than the document states is a connectedness finding, which the
/// registry runs before the door: it stays first in both reports. Reds
/// if the door's findings go anywhere but after the residents before it.
#[test]
fn a_report_settled_at_rest_is_the_synchronous_report() {
    let cd = crate::corpus::boss_tangent_by_value::document();
    let tol = Tol::witness();
    let (doc, a) = block(cd.doc, (50.0, 51.0), (50.0, 51.0), 1.0);
    let (doc, b) = block_on(doc, a, (60.0, 61.0), (50.0, 51.0), 0.0, 1.0);
    let (doc, apart) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, _) = crate::fixture::place(doc, apart);
    let ev = run(&doc);
    let cfg = ChecksConfig::default();
    let gathered = editor_core::product_recorded(&doc, &ev, tol).expect("the product gathers");
    let sync = editor_core::run_checks_on(
        &doc,
        &ev,
        editor_core::Subject::Product(&gathered),
        &cfg,
        &editor_core::Stop::default(),
        tol,
    )
    .expect("the checks run");
    assert!(
        sync.pending.is_empty(),
        "a synchronous report pends on nothing"
    );
    let mut want = vec![CheckId::Connectedness];
    want.extend([CheckId::UnprovenCoincidence; 4]);
    assert_eq!(
        sync.findings.iter().map(|f| f.check).collect::<Vec<_>>(),
        want,
        "the two blocks apart, then the boss's unproven rows: {sync}"
    );
    let (mut at_rest, job) = editor_core::run_checks_at_rest_on(
        &doc,
        &ev,
        editor_core::Subject::Product(&gathered),
        &cfg,
        tol,
    )
    .expect("the checks run");
    assert_eq!(at_rest.pending, [CheckId::UnprovenCoincidence]);
    assert!(
        at_rest
            .findings
            .iter()
            .all(|f| f.check != CheckId::UnprovenCoincidence),
        "pending is not a finding: {at_rest}"
    );
    let job = job.expect("a row asks for the door");
    at_rest.settle(
        job.run(
            &doc,
            &editor_core::Stop::default(),
            &editor_core::coincide::KeptProofs::default(),
        )
        .expect("an uncanceled door"),
    );
    assert_eq!(at_rest, sync);
}

/// The pinch of `union_pinch_member_order`: a plate and two blocks
/// whose edges touch along the line x = 1.5, y = 1, the second block
/// moved `dx` along x; the plate, the blocks and their union.
fn ring_pinch(dx: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("coincide-ring", Tol::witness());
    let (doc, plate) = block(doc, (0.0, 3.0), (0.0, 2.0), 1.0);
    let (doc, p1) = block_on(doc, plate, (1.0, 1.5), (-1.0, 1.0), 0.5, 1.5);
    let (doc, p2) = block_on(doc, plate, (1.5 + dx, 2.0), (1.0, 3.0), 0.47, 1.23);
    let (doc, blocks) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![p1.into(), p2.into()]),
        },
    );
    (doc, plate, blocks)
}

/// The x offset of `ring_pinch`'s second block for a fusion: 1e-13,
/// or ε/100 where that is smaller, so the blocks' union reads the gap
/// inside its zero band at every ε. The union's sector test reads it
/// about 17 times over (1.7e-12 for 1e-13), which at ε 1e-12 is in the
/// escalate band, and the union refuses.
fn pierce_gap() -> f64 {
    (Tol::witness().eps() / 100.0).min(1e-13)
}

/// The `VertexFusion` rows among `node`'s.
fn fusions(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<NamedCoincidence> {
    rows(ev, node)
        .into_iter()
        .filter(|r| r.site == DecisionSite::VertexFusion)
        .collect()
}

/// **Two pierces one ring serves are an unproven vertex fusion.** The
/// blocks' touching edges pierce the plate's top at (1.5, 1, 1), the
/// second block's [`pierce_gap`] off the first's along x: two vertices of the
/// blocks' union on two point keys, one point by `topo::BooleanOpsRead::OneVertex`
/// and not bit for bit. The plate's top mints one ring for both
/// (`topo` `vtxfac::mint_ring`), and the intersection keeps both pierces
/// as two vertices. It records the decision: one `VertexFusion`
/// `Meet` row, its cells the two blocks' edges as the union names them
/// and the plate's top, whose carriers share the point each pierce was
/// minted at (the two edges alone share a line), its margin the gap. The door leaves it unproven, its residual read whole and not
/// shown zero, and the check reports it: the blocks are copies placed
/// against the plate, and no mate states their edges one. Red if
/// the ring glues the two by a shared point key alone, which records
/// nothing.
///
/// **Two pierces already on one point key are decided onto a face that
/// runs through them.** That intersection keeps the pierces on one key:
/// the ring's copies, the plate's side. A slab whose face runs through
/// (1.5, 1, 1) obliquely, intersected with it, decides the vertices
/// there onto that face, and records each decision, though the copies
/// were already one key's.
#[test]
fn a_ring_serving_two_pierces_records_their_fusion_unproven() {
    let (doc, plate, blocks) = ring_pinch(pierce_gap());
    let (doc, common) = insert(
        doc,
        Node::Intersect {
            members: editor_core::Bodies::spelled(vec![plate.into(), blocks.into()]),
        },
    );
    // The slab: the quadrilateral (0.5, 0), (2.5, 2), (4, 2), (4, 0) in
    // x, z, whose edge from (0.5, 0) to (2.5, 2) runs through (1.5, 1),
    // extruded across the blocks' y range.
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.5, 0.0), (4.0, 0.0), (4.0, 2.0), (2.5, 2.0)]],
    );
    let (doc, slab) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(6.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, slab) = crate::fixture::against(
        doc,
        plate,
        slab,
        &crate::fixture::axes_at([0.0, 4.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    );
    let (doc, cut) = insert(
        doc,
        Node::Intersect {
            members: editor_core::Bodies::spelled(vec![common.into(), slab.into()]),
        },
    );
    let ev = run(&doc);
    let fused = fusions(&ev, common);
    assert_eq!(fused.len(), 1, "one recorded fusion: {fused:?}");
    let row = &fused[0];
    assert_eq!(
        row.relation,
        Relation::Meet,
        "two points minted on edges, decided one, are the edges' meeting"
    );
    let gap = format!("{:?}", row.margin);
    assert!(
        row.margin.kind() == geom_core::MarginKind::Value
            && !gap.starts_with("MarginDiag(Value(0.0"),
        "the margin is the pierces' gap, not bit for bit zero: {gap}"
    );
    let of = |node: RecipeNodeId, kind: EntityKind| {
        row.cells
            .iter()
            .filter(|c| {
                matches!(c, NamedCell::Entity { input, name }
                if *input == out(&doc, node) && name.kind == kind)
            })
            .count()
    };
    assert_eq!(
        (
            of(blocks, EntityKind::Edge),
            of(plate, EntityKind::Face),
            row.cells.len()
        ),
        (2, 1, 3),
        "the blocks' union's two edges and the plate's top: {:?}",
        row.cells
    );
    assert_eq!(
        recourses(&proofs(&doc, common, &fused)),
        vec![Some(coincide::Recourse::OneConstruction)],
        "unproven, its residual read whole and not shown zero"
    );
    let reported: Vec<_> = unproven(&doc, &ev)
        .into_iter()
        .filter(|f| {
            matches!(&f.evidence, CheckEvidence::UnprovenCoincidence { row: r, .. } if **r == *row)
        })
        .collect();
    assert_eq!(reported.len(), 1, "the check reports the fusion");
    assert_eq!(reported[0].subject, FindingSubject::Node(common));
    assert!(
        failure(&ev, cut).is_none(),
        "the slab's intersection builds: {:?}",
        failure(&ev, cut)
    );
    let onto = fusions(&ev, cut);
    let slab_face = |c: &NamedCell| {
        matches!(c, NamedCell::Entity { input, name }
        if *input == out(&doc, slab) && name.kind == EntityKind::Face)
    };
    assert!(
        onto.len() >= 2
            && onto.iter().all(|r| slab_face(&r.cells[1])
                && r.cells[1] == onto[0].cells[1]
                && matches!(&r.cells[0], NamedCell::Entity { input, name }
                    if *input == out(&doc, common) && name.kind == EntityKind::Vertex)),
        "the pierces and the vertices beside them, each on the slab's one face: {onto:?}"
    );
}

/// **An unproven fold row is reported under the judged row decided at
/// its point** (DM4: the judged rows are the union's order-free rows):
/// over orders of `union_pinch_member_order`'s prism crossing one wedge
/// with the plate, each unproven row a fold step logged that names a
/// member vertex an unproven judged row names goes under the least such
/// judged row by its sorted cells, relation and site, and every other
/// one is its own finding. The parent is computed here from the rows and
/// held against the report, and one fold statement must have one parent
/// statement in every order that logs it. Red if a fold row is lost,
/// reported twice, put under a row about another point, or under a
/// parent that follows the order; and the fixture must report some
/// under a judged row, so the rule is not passed on nothing.
#[test]
fn an_unproven_fold_row_is_reported_under_the_judged_row_decided_at_its_point() {
    use editor_core::RowOrigin;
    use std::collections::BTreeMap;
    let mut under = 0;
    let mut parents: BTreeMap<String, String> = BTreeMap::new();
    for order in [[0, 1, 2, 3], [1, 3, 0, 2], [3, 1, 0, 2], [2, 0, 3, 1]] {
        let doc = ProfileDoc::empty_derived("door-fold-rows", Tol::witness());
        let (doc, m) = crate::union_pinch_member_order::crossing_one_wedge(doc);
        let members: Vec<RecipeNodeId> = order.iter().map(|&i| m[i]).collect();
        let (doc, u) = crate::fixture::union_over(doc, &members);
        let ev = run(&doc);
        let logged = rows(&ev, u);
        let unproven: Vec<&NamedCoincidence> = logged
            .iter()
            .zip(proofs(&doc, u, &logged))
            .filter(|(_, p)| matches!(p, Proof::Unproven { .. }))
            .map(|(r, _)| r)
            .collect();
        let key = |r: &NamedCoincidence| {
            let mut cells = r.cells.clone();
            cells.sort();
            (cells, r.relation, r.site)
        };
        // Each cell by its member's fixture index and its name, so a
        // statement reads alike in every order.
        let said = |r: &NamedCoincidence| {
            let mut cells: Vec<String> = r
                .cells
                .iter()
                .map(|c| match c {
                    NamedCell::Entity { input, name } => {
                        let at = (0..m.len()).find(|&i| out(&doc, m[i]) == *input);
                        format!("{at:?} {name:?}")
                    }
                    other => format!("{other:?}"),
                })
                .collect();
            cells.sort();
            format!("{:?} {:?} {cells:?}", r.relation, r.site)
        };
        let vertex_shared = |a: &NamedCoincidence, b: &NamedCoincidence| {
            a.cells.iter().any(|c| {
                matches!(c, NamedCell::Entity { name, .. } if name.kind == EntityKind::Vertex)
                    && b.cells.contains(c)
            })
        };
        let mut want: Vec<(String, Vec<String>)> = Vec::new();
        let mut own: Vec<&NamedCoincidence> = Vec::new();
        let mut placed: Vec<(&NamedCoincidence, &NamedCoincidence)> = Vec::new();
        for f in &unproven {
            let parent = matches!(f.origin, RowOrigin::Fold { .. })
                .then(|| {
                    unproven
                        .iter()
                        .filter(|j| {
                            matches!(j.origin, RowOrigin::Judged { .. }) && vertex_shared(j, f)
                        })
                        .min_by_key(|j| key(j))
                })
                .flatten();
            match parent {
                Some(j) => placed.push((j, f)),
                None => own.push(f),
            }
        }
        for o in &own {
            let mut under: Vec<String> = placed
                .iter()
                .filter(|(j, _)| std::ptr::eq(*j, *o))
                .map(|(_, f)| said(f))
                .collect();
            under.sort();
            want.push((said(o), under));
        }
        let mut got: Vec<(String, Vec<String>)> = unproven_findings(&doc, &ev, u)
            .into_iter()
            .map(|(row, restated)| {
                let mut under: Vec<String> = restated.iter().map(&said).collect();
                under.sort();
                (said(&row), under)
            })
            .collect();
        got.sort();
        want.sort();
        assert_eq!(
            got, want,
            "{order:?}: each fold row under its point's judged row"
        );
        for (j, f) in &placed {
            under += 1;
            let (fold, judged) = (said(f), said(j));
            if let Some(before) = parents.insert(fold.clone(), judged.clone()) {
                assert_eq!(
                    before, judged,
                    "{order:?}: the fold row {fold} has one parent in every order"
                );
            }
        }
    }
    assert!(
        under > 0,
        "the fixture reports a fold row under a judged finding"
    );
}

/// The union `u`'s unproven-coincidence findings, each its row and the
/// fold rows it reports with it.
fn unproven_findings(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    u: RecipeNodeId,
) -> Vec<(NamedCoincidence, Vec<NamedCoincidence>)> {
    unproven(doc, ev)
        .into_iter()
        .filter(|f| f.subject == editor_core::FindingSubject::Node(u))
        .filter_map(|f| match f.evidence {
            CheckEvidence::UnprovenCoincidence { row, restated, .. } => {
                Some((*row, restated.into_iter().map(|(r, _, _)| r).collect()))
            }
            _ => None,
        })
        .collect()
}

// ---- INTENT stage 6's scenes, as the door proves them today ----

/// **Each row the door proves over `cd`**, one line a row in evaluation
/// then decision order (`<relation> <site> <proof>`, the census's
/// words), beside the rows themselves.
fn door_lines(cd: &crate::corpus::CorpusDoc) -> (Vec<NamedCoincidence>, Vec<String>) {
    let ev = run(&cd.doc);
    assert_eq!(
        crate::corpus::failures(&ev),
        Vec::<String>::new(),
        "{} evaluates",
        cd.name
    );
    let mut all = Vec::new();
    let mut lines = Vec::new();
    for (_, rows, proofs) in proved_rows(&cd.doc, &ev) {
        for (row, proof) in rows.iter().zip(&proofs) {
            lines.push(format!(
                "{:?} {:?} {}",
                row.relation,
                row.site,
                proof_words(proof)
            ));
        }
        all.extend(rows);
    }
    (all, lines)
}

/// **`cd`'s union certifies at `Interval`** at the default ε: the ruled
/// region's span (`RuledRegionRead::ArcSpan`) read the arc's parameter
/// about its middle through a floor a whole turn wide at the middle's
/// antipode, and reads it through `Period::near` now
/// (`work/charttail/the-ruled-region-span-holds-two-stage6-scenes-off-the-registry.md`,
/// whose remaining step is moving the scene into the registry). Off the
/// default ε an escalation may still read first (at `1e-12` a crossing's
/// chart residual).
fn certifies_at_interval(cd: &crate::corpus::CorpusDoc) {
    let ev = crate::corpus::eval::<geom_core::Interval>(&cd.doc);
    let union = cd.result.expect("the scene's head is its union");
    match (ev.usable(union), crate::fixture::own_failure(&ev, union)) {
        (Ok(v), _) => matches_f64(cd, v),
        (_, Some(e)) if Tol::witness().eps() != geom_core::tolerance::DEFAULT_EPS => {
            assert!(
                matches!(&e.kind, editor_core::NodeErrorKind::Boolean { error: b, .. } if format!("{b:?}").contains("Escalated")),
                "{}'s union certifies at Interval, or escalates off the default ε: {:?}",
                cd.name,
                e.kind
            );
        }
        (other, _) => panic!("{}'s union certifies at Interval: {other:?}", cd.name),
    }
}

/// **`cd`'s union at `Interval` is its `f64` union**: both bodies pass
/// the at-rest gate (`finished`), they have as many faces, edges and
/// vertices, and the `Interval` volume enclosure, padded by the pinned
/// resolution, brackets the `f64` body's pinned volume, the enclosure
/// itself no wider than `1e-9` of it. A wrong body moves a count or the
/// volume; a widened one fails the width, which the pad does not enter.
fn matches_f64(cd: &crate::corpus::CorpusDoc, iv: &editor_core::NodeValue<geom_core::Interval>) {
    use geom_core::test_support::RawEnds as _;
    let tol = Tol::witness();
    let union = cd.result.expect("the scene's head is its union");
    let ev = run(&cd.doc);
    let Ok(fv) = ev.usable(union) else {
        panic!("{}: the union builds at f64", cd.name);
    };
    fn counts<T: geom_core::Real>(b: &topo::Body<T>) -> (usize, usize, usize) {
        (b.faces().count(), b.edges().count(), b.vertices().count())
    }
    let f = topo::test_support::finished(
        cd.name,
        fv.payload.output_body(0).expect("one body").body().clone(),
        tol,
    );
    let i = topo::test_support::finished(
        cd.name,
        iv.payload.output_body(0).expect("one body").body().clone(),
        tol,
    );
    assert_eq!(
        counts(&i),
        counts(&f),
        "{}: Interval f/e/v against f64",
        cd.name
    );
    let want = topo::test_support::pinned_volume(cd.name, &f, tol).volume;
    let m = topo::mass_properties(&i, tol, topo::test_support::pinned_resolution(tol))
        .expect("interval props");
    let bracket = m.enclosure.volume_bracket();
    let (lo, hi) = (bracket.lo(), bracket.hi());
    assert!(
        lo <= want && want <= hi && hi - lo <= 1e-9 * want.abs().max(1.0),
        "{}: Interval volume [{lo}, {hi}] against f64 {want}, no wider than 1e-9 of it",
        cd.name
    );
}

/// A row's two entity cells, as (input, name).
fn two_cells(row: &NamedCoincidence) -> [(VarId, &StableName); 2] {
    match row.cells.as_slice() {
        [
            NamedCell::Entity { input: a, name: na },
            NamedCell::Entity { input: b, name: nb },
        ] => [(*a, na), (*b, nb)],
        cells => panic!("a row over two entities: {cells:?}"),
    }
}

/// Whether `name` is a face a revolve sweeps.
fn a_band(name: &StableName) -> bool {
    let own = crate::fixture::unmarked(name);
    name.kind == EntityKind::Face && matches!(own.path.as_slice(), [RoleSeg::Band(_)])
}

/// **A pin seated in a bore records its press fit, and the census says
/// it cannot look further** (INTENT stage 6, `pin_in_bore`). Each pin
/// stands on its housing, its shoulder on the top and its shank in the
/// bore. Since PR 11219 the census records the press fit's bore wall and
/// shank wall as the one coincidence (`SameOpposite` at `CensusAtRest`,
/// unproven, `Numeric`), and the world's `⊔` that one at-rest row. Neither
/// shoulder's rest on its housing's top is recorded. The census still names
/// the press fit's walls as a pair it cannot clear (`CensusUndecidable`),
/// and does not pair the clearance fit's, which stand apart; the rest of
/// what it reports is tallied (PR 11219 asks no corners of a round seat,
/// so four undecidable pairs and three unrecorded contacts, where PR 11106
/// had left nine and seven, and the 12-25 nightly eleven and seven). Alike
/// where the press fit's shank reads a second variable typed equal to the
/// bore (`pin_in_bore_two_variables`).
///
/// Red if a pin stops seating, or if the census records or names other
/// pairs.
#[test]
fn a_pin_in_a_bore_is_a_contact_the_census_cannot_look_at() {
    for cd in [
        crate::corpus::pin_in_bore::document(),
        crate::corpus::pin_in_bore::two_variables(),
    ] {
        pin_in_bore_cannot_be_looked_at(&cd);
    }
}

/// [`a_pin_in_a_bore_is_a_contact_the_census_cannot_look_at`] over one
/// of its two scenes.
fn pin_in_bore_cannot_be_looked_at(cd: &crate::corpus::CorpusDoc) {
    let (_, lines) = door_lines(cd);
    assert_eq!(
        lines,
        ["SameOpposite CensusAtRest unproven/Numeric/OneConstruction"],
        "{}: the press fit's walls are the one coincidence, the census's at-rest row",
        cd.name
    );
    let ev = run(&cd.doc);
    let product = editor_core::product_recorded(&cd.doc, &ev, Tol::witness()).expect("gathers");
    let feet: Vec<f64> = product
        .copies
        .iter()
        .map(|copy| {
            let body = &crate::fixture::in_space(&copy.body);
            body.vertices()
                .map(|(_, v)| body.get_point(v.point).unwrap().y)
                .fold(f64::INFINITY, f64::min)
        })
        .collect();
    assert_eq!(
        feet,
        [0.0, 0.25, 0.0, 0.25],
        "each housing stands on its base and each shank's foot is 3/4 under its top"
    );
    assert_eq!(
        product.coincidences.len(),
        1,
        "the census records one at-rest row, the press fit's walls"
    );
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    for finding in &product.census {
        *tally
            .entry(crate::fixture::variant_name(&format!("{finding:?}")))
            .or_default() += 1;
    }
    // The pairs the census cannot clear, each face as its revolve and
    // the step its wall sweeps.
    let wall = |f| {
        let mut name = product.names.name_of(&editor_core::names::EntityRef {
            body: 0,
            key: EntityKey::Face(f),
        })?;
        // A copy's face is said by the read it came in through.
        while let [RoleSeg::From { of, .. }] = name.path.as_slice() {
            name = of;
        }
        match name.path.as_slice() {
            [RoleSeg::Band(run)] => run
                .pieces()
                .first()
                .and_then(|p| p.step())
                .map(|step| (name.node, step)),
            _ => None,
        }
    };
    let undecided: Vec<[(RecipeNodeId, editor_core::StepId); 2]> = product
        .census
        .iter()
        .filter_map(|finding| match finding {
            topo::ValidationError::CensusUndecidable {
                a: topo::EntityId::Face(a),
                b: topo::EntityId::Face(b),
                ..
            } => Some([wall(*a)?, wall(*b)?]),
            _ => None,
        })
        .collect();
    let [press, loose] = crate::corpus::pin_in_bore::walls(&cd.doc);
    let names = |[x, y]: [(RecipeNodeId, editor_core::StepId); 2]| {
        undecided.contains(&[x, y]) || undecided.contains(&[y, x])
    };
    assert!(
        names(press),
        "{}: the census names the press fit's bore and shank walls as a pair it cannot \
         clear: {undecided:?}",
        cd.name
    );
    assert!(
        !names(loose),
        "{}: the clearance fit's walls are apart: {undecided:?}",
        cd.name
    );
    assert_eq!(
        tally,
        // A full revolve's walls are one face each, each with one seam,
        // so no wall touches its neighbour at a second seam.
        [
            ("CensusUndecidable".to_owned(), 4),
            ("UnrecordedContact".to_owned(), 3)
        ]
        .into_iter()
        .collect(),
        "{}: the census could not look: {:?}",
        cd.name,
        product.census
    );
}

/// **Two copies on one housing's axis glue their walls on one axis,
/// unproven while their radii are two variables** (INTENT stage 6,
/// `shaft_and_bearing`). The shaft and the collar are each mated to the
/// housing revolve's `axis` output; the union glues the shaft's wall to
/// the bore's and to the collar's, one `SameOpposite` row at
/// `CarrierLadder` each (the shaft's wall one band), and decides
/// the walls' rims and seams by vertex fusion. Every wall is a band of
/// its revolve, so about that revolve's `axis` output, and the mates
/// make the three outputs one: the door reads each wall pair's axes as
/// one, `housing.axis` read twice. Each wall's radius is its own literal
/// coordinate, so its own symbol, and the row is unproven at its radius,
/// which the finding names. [`shaft_and_bearing::one_radius`] reads one
/// `bore` for the three radii, and its two wall rows are proven by the
/// carrier verdict, the axes as the mates state them; the seams on the
/// walls then prove too.
///
/// At `Interval` the union certifies ([`certifies_at_interval`]).
///
/// Red if a scene's rows change in kind, site or proof, if the walls'
/// axes stop reading as one, or if its union stops certifying at
/// `Interval`.
#[test]
fn two_copies_on_one_axis_glue_their_walls_on_one_axis() {
    use coincide::{Axes, Component};
    let cd = crate::corpus::shaft_and_bearing::document();
    let (rows, lines) = door_lines(&cd);
    let walls = "SameOpposite CarrierLadder unproven/Numeric/OneConstruction";
    let on = "OnCarrier VertexFusion unproven/Numeric/OneConstruction";
    let meet = "Meet VertexFusion unproven/Numeric/OneConstruction";
    assert_eq!(
        lines,
        [
            walls, on, on, meet, meet, walls, meet, meet, on, on, meet, meet, meet, meet,
        ]
    );
    let wall_rows: Vec<&NamedCoincidence> = rows
        .iter()
        .filter(|row| row.site == DecisionSite::CarrierLadder)
        .collect();
    let mut inputs = std::collections::BTreeSet::new();
    for row in &wall_rows {
        let [(a, na), (b, nb)] = two_cells(row);
        assert!(
            a != b && a_band(na) && a_band(nb),
            "a wall pair of two parts: {row:?}"
        );
        inputs.extend([a, b]);
    }
    assert_eq!(inputs.len(), 3, "the housing, the shaft and the collar");
    // The housing is the meridian revolved first.
    let housing_axis = cd
        .doc
        .ids()
        .into_iter()
        .find(|&id| matches!(cd.doc.node(id), Some(Node::Revolve { .. })))
        .map(|revolve| axis_port(&cd.doc, revolve))
        .expect("the housing is revolved");
    let ev = run(&cd.doc);
    for (_, rows, proofs) in proved_rows(&cd.doc, &ev) {
        for (row, proof) in rows.iter().zip(&proofs) {
            let axes = match proof {
                Proof::Unproven { residual, .. } => residual.axes,
                Proof::Structural(_) => None,
            };
            assert_eq!(
                axes.map(|a: Axes| (a.reached, a.left)),
                (row.site == DecisionSite::CarrierLadder)
                    .then_some(([Some(housing_axis); 2], Component::Radius)),
                "a wall pair is one axis, housing.axis read twice, and two radii; no other row \
                 is read for its axes: {row:?}"
            );
        }
    }
    let words: Vec<String> = unproven(&cd.doc, &ev)
        .iter()
        .map(ToString::to_string)
        .filter(|f| f.contains("rests against"))
        .collect();
    assert!(
        !words.is_empty()
            && words.iter().all(|f| f.contains(&format!(
                "the axes are one, both reading {}; the radii are equal only at the current values",
                tag(housing_axis)
            ))),
        "each wall finding names its one axis and its two radii: {words:?}"
    );
    certifies_at_interval(&cd);

    let cd = crate::corpus::shaft_and_bearing::one_radius();
    let (_, lines) = door_lines(&cd);
    let walls = "SameOpposite CarrierLadder CarrierVerdict";
    let on = "OnCarrier VertexFusion MarginIdentity";
    let meet = "Meet VertexFusion unproven/Numeric/OneConstruction";
    assert_eq!(
        lines,
        [
            walls, on, on, meet, meet, walls, meet, meet, on, on, meet, meet, meet, meet,
        ],
        "with one radius the walls are one axis and one radius"
    );
    certifies_at_interval(&cd);
}

/// **Two copies of one bushing, stacked, glue their walls** (INTENT
/// stage 6, `axis_projection`). The revolve and its copy along its own
/// axis meet face to face, and every row is unproven: the two through
/// bores, and the two bodies' outer walls, each pair one piece of the
/// one revolve, whose wall is a cylinder only while its two ends, two
/// literals, agree
/// (`a_bore_glued_to_its_slid_copy_parts_when_one_end_moves` moves one),
/// so each names the edit that reads one for both; the socket's wall
/// and the copy's spigot wall, two pieces of it; the spigot's foot and
/// the shoulder on the socket's floor and the body's top; and every rim
/// the fusion decides. The socket and the spigot are one axis (two
/// bands of the revolve, about its `axis` output, which the copy's mate
/// reads twice); their radii are two literal coordinates, so the wall
/// row is unproven at its radius.
///
/// Red if the scene's rows change in kind, site or proof, or the wall
/// row's axes stop reading as one.
#[test]
fn a_bushing_stacked_on_its_own_axis_glues_its_walls() {
    let cd = crate::corpus::axis_projection::document();
    let (rows, lines) = door_lines(&cd);
    let slid = "SameOriented CarrierLadder unproven/Numeric/OneVariable";
    let rest = "SameOpposite PlaneLadder unproven/Numeric/OneConstruction";
    let walls = "SameOpposite CarrierLadder unproven/Numeric/OneConstruction";
    let on = "OnCarrier VertexFusion unproven/Numeric/OneConstruction";
    let mut want = vec![slid, rest, walls, rest, slid];
    want.extend([on; 8]);
    assert_eq!(lines, want);
    let [(a, na), (b, nb)] = two_cells(&rows[2]);
    assert!(
        a != b && a_band(na) && a_band(nb) && na.node == nb.node && na.path != nb.path,
        "the socket wall and the copy's spigot wall, two pieces of one revolve: {:?}",
        rows[2]
    );
    let axis = axis_port(&cd.doc, na.node);
    let ev = run(&cd.doc);
    let proof = proved_rows(&cd.doc, &ev)
        .into_iter()
        .find_map(|(_, rows_, proofs)| {
            rows_
                .iter()
                .position(|row| *row == rows[2])
                .map(|i| proofs[i].clone())
        })
        .expect("the wall row is proved");
    assert!(
        matches!(
            &proof,
            Proof::Unproven { residual, .. } if residual.axes.is_some_and(|a| {
                a.reached == [Some(axis); 2] && a.left == coincide::Component::Radius
            })
        ),
        "the socket and the spigot are one axis, the revolve's read twice, and two radii: \
         {proof:?}"
    );
}

/// **A bore against its own copy slid up its axis is one cylinder only
/// where the bore is one at both ends.** The two bores of
/// `axis_projection` are one wall read twice, and the slide moves one
/// against the other. With the upper end moved (`0.3` for `0.25`) each
/// is a cone, and the two cones' apexes stand the slide apart: two
/// surfaces. With both ends reading one variable the wall is a cylinder
/// at every value, and the pair is proven, the slide notwithstanding;
/// the scene's outer walls, each typed by two literals, stay unproven.
///
/// Red if the bores of the moved scene are still one carrier, or a wall
/// that reads one variable at both ends stops proving against its copy.
#[test]
fn a_bore_glued_to_its_slid_copy_parts_when_one_end_moves() {
    use crate::corpus::axis_projection;
    let moved = axis_projection::with_the_bore_open_to(0.3);
    let ev = run(&moved.doc);
    let Some(Node::Union { members }) = moved.result.and_then(|u| moved.doc.node(u)) else {
        panic!("the scene is a union");
    };
    let apexes: Vec<_> = members
        .reads()
        .map(|read| {
            let node = moved.doc.operation_of(read.read).expect("a node's body");
            let body = crate::corpus::body_of(&ev, node);
            let mut cones = body.described_surfaces().filter_map(|(_, s)| match s {
                geom::Surface::Cone(cone) => Some(cone.apex()),
                _ => None,
            });
            let apex = cones.next().expect("the opened bore is a cone");
            assert!(cones.next().is_none(), "the bore is the one cone");
            apex
        })
        .collect();
    assert!(
        ((apexes[1] - apexes[0]).norm() - axis_projection::SLIDE).abs() < 1e-9,
        "the two bores' apexes, one slide apart: {apexes:?}"
    );
    let (rows, lines) = door_lines(&axis_projection::one_bore());
    let slid: Vec<_> = lines
        .iter()
        .filter(|l| l.starts_with("SameOriented CarrierLadder"))
        .collect();
    assert_eq!(
        slid,
        [
            "SameOriented CarrierLadder CarrierVerdict",
            "SameOriented CarrierLadder unproven/Numeric/OneVariable",
        ],
        "a bore that reads one variable is a cylinder, and slides on itself; the outer walls, \
         still typed by two literals, do not: {rows:?}"
    );
}

/// **A boss typed tangent to a cylinder glues one unproven tangency**
/// (INTENT stage 6, `boss_tangent_by_value`). The union records one
/// `SurfaceTangent` row at `TangentWitness` over the cylinder's wall and
/// the boss's wall typed onto it, unproven: the witness lane's margin is
/// sampled, and the two walls are two constructions. The flush bases and
/// the corners on them prove as one construction; the corners on the
/// wall do not.
///
/// The boss's back wall `y = -1/4` passes out through the cylinder's
/// wall, and its two long edges state different things there. The bottom
/// one runs in the plane of both bases, so it meets the cylinder's base
/// rim, an edge: two edges meet only because the bases are flush, and
/// that is the one `Meet`. The top one (`z = 1/2`) passes through the
/// inside of the cylinder's wall, at `(√3/4, -1/4, 1/2)`, as any edge
/// passes through a face, and has no row.
///
/// At `Interval` the union certifies ([`certifies_at_interval`]).
///
/// Red if the scene's rows change in kind, site or proof, or if its
/// union stops certifying at `Interval`; INTENT stage 6 PR D proves a
/// tangency the sketch constructs, not this one.
#[test]
fn a_boss_typed_tangent_to_a_cylinder_glues_one_unproven_tangency() {
    let cd = crate::corpus::boss_tangent_by_value::document();
    let (rows, lines) = door_lines(&cd);
    let on = "OnCarrier VertexFusion SameConstruction";
    let off = "OnCarrier VertexFusion unproven/Numeric/OneConstruction";
    let meet = "Meet VertexFusion unproven/Numeric/OneConstruction";
    assert_eq!(
        lines,
        [
            "SameOriented PlaneLadder SameConstruction",
            "SurfaceTangent TangentWitness unproven/Numeric/OneConstruction",
            on,
            off,
            meet,
            on,
            off,
        ]
    );
    let [(_, rim), (_, back)] = two_cells(&rows[4]);
    assert!(
        [rim, back]
            .iter()
            .all(|n| matches!(n.path.as_slice(), [RoleSeg::RimEdge(CapEnd::Start, _)])),
        "the two bases' edges, meeting in the plane of both: {:?}",
        rows[4]
    );
    let [(a, na), (b, nb)] = two_cells(&rows[1]);
    assert!(
        a != b
            && [na, nb]
                .iter()
                .all(|n| matches!(n.path.as_slice(), [RoleSeg::Lateral(_)])),
        "the cylinder's wall and the boss's: {:?}",
        rows[1]
    );
    certifies_at_interval(&cd);
}

/// **Ev's cone on a sphere unions along the circle the two touch on**
/// (INTENT stage 6, `cone_on_sphere`): the boolean glues the cone's wall
/// to the ball's along the cone's base rim, so the union is one body of
/// two walls, at its exact volume, and at `Interval` it certifies as the
/// `f64` body, at every ε. The door reads the walls' tangency there and
/// the base rim's vertex on the ball, each unproven: the four numbers
/// that make them meet were typed.
///
/// At a dual the union refuses `TangencyUnsupported`, as every glued
/// tangency does there: a dual has no lane to certify the witness
/// through. That keeps the scene beside the corpus registry, whose
/// documents are green in every lane.
///
/// Red if the union stops building in either lane, if its volume moves,
/// if a row changes in number, kind or proof, or once a dual builds it:
/// the scene then meets the registry's bar.
#[test]
fn a_cone_typed_tangent_to_a_sphere_unions_along_its_rim() {
    let cd = crate::corpus::cone_on_sphere::document();
    let union = cd.result.expect("a scene's head is its union");
    let ev = run(&cd.doc);
    let Ok(v) = ev.usable(union) else {
        panic!("the union builds at f64: {:?}", failure(&ev, union));
    };
    let body = topo::test_support::finished(
        cd.name,
        v.payload.output_body(0).expect("one body").body().clone(),
        Tol::witness(),
    );
    assert_eq!(
        (
            body.faces().count(),
            body.edges().count(),
            body.vertices().count()
        ),
        (2, 3, 3),
        "two walls, the rim, a seam each; the ball's pole, the apex, the rim's vertex"
    );
    let got = topo::test_support::pinned_volume(cd.name, &body, Tol::witness()).volume;
    let want = crate::corpus::cone_on_sphere::union_volume();
    assert!(
        (got - want).abs() <= 1e-9 * want,
        "the union's volume {got} against {want}"
    );
    assert_eq!(
        door_lines(&cd).1,
        [
            "SurfaceTangent TangentWitness unproven/Numeric/OneConstruction",
            "OnCarrier VertexFusion unproven/Numeric/OneConstruction",
        ],
    );
    let iv = crate::corpus::eval::<geom_core::Interval>(&cd.doc);
    match iv.usable(union) {
        Ok(v) => matches_f64(&cd, v),
        _ => panic!(
            "the union certifies at Interval: {:?}",
            crate::corpus::failures(&iv)
        ),
    }
    let dual = crate::corpus::eval::<geom_core::Dual64>(&cd.doc);
    assert!(
        matches!(
            dual.node_error(union).map(|e| &e.kind),
            Some(editor_core::NodeErrorKind::Boolean { error, .. })
                if error.kind() == topo::BooleanErrorKind::TangencyUnsupported
        ),
        "the union refuses at a dual: {:?}",
        dual.node_error(union)
    );
}

/// **The rounded mouth's union volume**: the housing ring `ρ ∈ [1/2, 1]`,
/// `y ∈ [0, 1]`, less its mouth's fillet (radius `r = 1/8`, centre
/// `(5/8, 7/8)`, the spandrel's area `r²(1 − π/4)` turned about the axis
/// at its centroid, `r(10 − 3π)/(12 − 3π)` off the bore), the shaft of
/// radius `9/16` over `y ∈ [−2, 3/2]`, the collar `ρ ∈ [9/16, 3/4]` over
/// `y ∈ [−1, −1/2]`, less what the shaft shares with the housing: the
/// ring `ρ ∈ [1/2, 9/16]` below the fillet and, beside it, the shaft's
/// slices beyond the fillet's arc, exact through
/// `∫√(r² − u²) du = (u√(r² − u²) + r² asin(u/r))/2`.
fn rounded_mouth_volume() -> f64 {
    use std::f64::consts::PI;
    let (r, c, rs) = (0.125_f64, 0.625_f64, 0.5625_f64);
    let spandrel = r * r * (1.0 - PI / 4.0);
    let centroid = 0.5 + r * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI);
    let housing = PI * 0.75 - 2.0 * PI * centroid * spandrel;
    let shaft = PI * rs * rs * 3.5;
    let collar = PI * (0.75 * 0.75 - rs * rs) * 0.5;
    let u0 = (r * r - (c - rs).powi(2)).sqrt();
    let beside = PI
        * ((rs * rs - c * c - r * r) * u0
            + u0.powi(3) / 3.0
            + c * (u0 * (r * r - u0 * u0).sqrt() + r * r * (u0 / r).asin()));
    housing + shaft + collar - PI * (rs * rs - 0.25) * 0.875 - beside
}

/// **The coaxial stage-6 scenes union green at `f64`, on the door's
/// coaxial rows** (INTENT stage 6):
/// - `shaft_and_bearing_ball`, a sphere on the shaft, its centre on the
///   axis: four `OnCarrier` rows at `CoaxialSphere`, one for each of the
///   ball's two faces against each of the shaft's two wall faces;
/// - `shaft_and_bearing_rounded`, a shaft crossing the torus of the
///   bore's rounded mouth, coaxial with it: two `Coaxial` rows at
///   `CoaxialCylinderTorus`, proven by one construction.
///
/// Each refused at the join, `CurvedBooleanUnsupported` on the shaft's
/// cylinder or on the torus, until the carried lane chorded the pair's
/// circles as the closed forms they are (SECTARMS stage 3b-i). Each
/// union builds at its exact volume: the ball's
/// `0.75π + 0.875π + 0.5625π`, less the lens, and the rounded mouth's
/// ([`rounded_mouth_volume`]). At `Interval` both certify at every ε and
/// build the `f64` body
/// (`the_coaxial_stage6_unions_are_green_at_f64_on_their_coaxial_rows`
/// holds each to it), so both meet the bar of the registry they stand
/// beside, which requires every lane green (whether they join it:
/// `work/ciw/the-rounded-mouth-scene-is-green-at-every-lane-but-stands-beside-the-registry`).
///
/// Red if a union stops building at `f64`, if its volume moves, if its
/// coaxial rows change in number or kind, or if its `Interval` outcome
/// moves at any row.
#[test]
fn the_coaxial_stage6_unions_are_green_at_f64_on_their_coaxial_rows() {
    struct Scene {
        cd: crate::corpus::CorpusDoc,
        row: &'static str,
        count: usize,
        want: f64,
    }
    for Scene {
        cd,
        row,
        count,
        want,
    } in [
        Scene {
            cd: crate::corpus::shaft_and_bearing::with_a_ball(),
            row: "OnCarrier CoaxialSphere unproven/Numeric/OneConstruction",
            count: 1,
            want: 5.836_839_596_566_8,
        },
        Scene {
            cd: crate::corpus::shaft_and_bearing::rounded_mouth(),
            row: "Coaxial CoaxialCylinderTorus SameConstruction",
            count: 1,
            want: rounded_mouth_volume(),
        },
    ] {
        let name = cd.name;
        let union = cd.result.expect("a scene's head is its union");
        let ev = run(&cd.doc);
        let got = match ev.usable(union) {
            Ok(v) => {
                let b = v.payload.output_body(0).expect("one body").body();
                let measured = topo::test_support::finished(name, b.clone(), Tol::witness());
                topo::test_support::pinned_volume(name, &measured, Tol::witness()).volume
            }
            other => panic!("{name}: the union builds at f64: {other:?}"),
        };
        assert!(
            (got - want).abs() <= 1e-9 * want,
            "{name}: the union's volume {got} against {want}"
        );
        let (_, lines) = door_lines(&cd);
        let coaxial: Vec<&String> = lines
            .iter()
            .filter(|l| l.contains(row.split(' ').nth(1).expect("a site")))
            .collect();
        assert_eq!(
            coaxial,
            vec![row; count],
            "{name}: the door's coaxial rows: {lines:?}"
        );
        let ev = crate::corpus::eval::<geom_core::Interval>(&cd.doc);
        match ev.usable(union) {
            Ok(v) => matches_f64(&cd, v),
            other => panic!("{name}: the union certifies at Interval: {other:?}"),
        }
    }
}

/// **The ball's `Interval` union against its closed form** (a reviewer's
/// measurement of `shaft_and_bearing_ball`, kept as a row): the housing
/// ring `0.75π`, the shaft `0.875π` and the ball `0.5625π` (radius `3/4`),
/// less the lens the coaxial shaft of radius `1/2` shares with the ball,
/// `4π/3·(R³ − (R² − a²)^{3/2})`. [`matches_f64`] holds the `Interval`
/// body to the `f64` one through an enclosure widened by its pad, and
/// bounds the enclosure's width but not the pad's; this row holds the
/// closed form inside the widened enclosure and the pad itself to
/// `1e-6` of the volume, so a pad that grows cannot carry the row.
#[test]
fn the_balls_interval_union_encloses_its_closed_form_under_a_bounded_pad() {
    use geom_core::test_support::RawEnds as _;
    use std::f64::consts::PI;
    let tol = Tol::witness();
    let cd = crate::corpus::shaft_and_bearing::with_a_ball();
    let union = cd.result.expect("the scene's head is its union");
    let (r, a) = (0.75_f64, 0.5_f64);
    let lens = 4.0 * PI / 3.0 * (r.powi(3) - (r * r - a * a).powf(1.5));
    let want = (0.75 + 0.875 + 0.5625) * PI - lens;
    let ev = crate::corpus::eval::<geom_core::Interval>(&cd.doc);
    let Ok(iv) = ev.usable(union) else {
        panic!("the ball's union builds at Interval: {:?}", ev.stand(union));
    };
    let i = topo::test_support::finished(
        cd.name,
        iv.payload.output_body(0).expect("one body").body().clone(),
        tol,
    );
    let m = topo::mass_properties(&i, tol, topo::test_support::pinned_resolution(tol))
        .expect("interval props");
    let held = m.enclosure.volume_bracket();
    let (lo, hi, pad) = (held.lo(), held.hi(), m.enclosure.volume_pad);
    println!(
        "ε {:e}: closed form {want}, Interval volume [{lo}, {hi}] (width {:e}), pad {pad:e}, \
         f/e/v {:?}",
        tol.eps(),
        hi - lo,
        (i.faces().count(), i.edges().count(), i.vertices().count()),
    );
    assert!(
        lo <= want && want <= hi,
        "the closed form {want} inside [{lo}, {hi}]"
    );
    assert!(pad <= 1e-6 * want, "the pad {pad:e} against 1e-6 of {want}");
}

/// **Two blocks resting on one floor are one plane at their bases**
/// (INTENT stage 6, `blocks_on_one_floor`). Each block is mated to the
/// floor's top, never to the other block; the two rests generate the
/// bases' equivalence (`[coincidence.structural]`), so the union's flush
/// pair of bases is proven by the first rung. Its tops and side walls
/// flush, and its abutting walls opposed, are flush through the cubes'
/// heights and the slides' values, no mate's statement: the door reads
/// each residual whole, a function of the variables it does not show
/// zero, and names one construction as the recourse. Each pair's
/// residual is the two planes' gap over the faces' boundary points,
/// affine in them, held in lowest terms, and fits the door's budget in
/// either order of the union's members, so no row names the budget (it
/// once did, and followed the order:
/// `work/boxfinish/an-unproven-plane-pairs-recourse-follows-operand-order-under-the-term-budget.md`).
/// With the members named in the other order the same rows are proven
/// and the rows read in another order; the two literal lists pin both.
/// The world's `⊔`
/// records the union's base, which the union mints from the two, on the
/// floor's top at rest, and the carrier verdict proves it: the base and
/// the floor's top are one plane by their stored carriers. That row is
/// the `⊔`'s own, listed on its value after the union's, and its
/// at-rest row.
///
/// Red if either scene's rows change in kind, site or proof, or a row
/// is proven in one order of the union's members and not in the other.
#[test]
fn two_blocks_resting_on_one_floor_are_one_plane_at_their_bases() {
    let cd = crate::corpus::blocks_on_one_floor::document();
    let (_, lines) = door_lines(&cd);
    let flush = "SameOriented PlaneLadder unproven/Numeric/OneConstruction";
    // The tops, each cube's height its own variable typed one metre.
    let tops = "SameOriented PlaneLadder unproven/Numeric/OneVariable";
    let on = "OnCarrier VertexFusion unproven/Numeric/OneConstruction";
    // The world `⊔`'s census row, on its value, read off the copies.
    let census = "SameOpposite CensusAtRest CarrierVerdict";
    assert_eq!(
        lines,
        [
            tops,
            "SameOriented PlaneLadder SameConstruction",
            flush,
            "SameOpposite PlaneLadder unproven/Numeric/OneConstruction",
            flush,
            on,
            on,
            on,
            on,
            census,
        ]
    );
    let ev = run(&cd.doc);
    // The union's members named in the other order.
    let (_, exchanged) = door_lines(&crate::corpus::blocks_on_one_floor::members_exchanged());
    let proven = |lines: &[String]| -> Vec<String> {
        let mut kinds: Vec<String> = lines
            .iter()
            .map(|line| line.split('/').next().expect("a line").to_owned())
            .collect();
        kinds.sort();
        kinds
    };
    assert_eq!(
        proven(&exchanged),
        proven(&lines),
        "the same rows are proven with the members exchanged"
    );
    assert_eq!(
        exchanged,
        [
            tops,
            "SameOriented PlaneLadder SameConstruction",
            flush,
            flush,
            "SameOpposite PlaneLadder unproven/Numeric/OneConstruction",
            on,
            on,
            on,
            on,
            census,
        ],
        "the members exchanged: every residual fits the budget"
    );
    let at_rest: Vec<String> = at_rest_rows(&cd.doc, &ev)
        .iter()
        .map(|(node, row)| {
            format!(
                "{:?} {:?} {}",
                row.relation,
                row.site,
                proof_words(&proof(&cd.doc, *node, row))
            )
        })
        .collect();
    assert_eq!(at_rest, [census], "the union rests on the floor");
}

/// **Two revolves reading one pair of axis variables glue unproven, one
/// axis and two radii** (INTENT stage 6, `revolves_on_one_axis`). Both
/// rings' axis lines slide by `ax` and `ay`; the second stands on
/// the first in its space. The union reads the two bores and the two
/// walls on one carrier each and glues the second's base to the first's
/// top, every row unproven. The two axes are one line in the symbols,
/// each revolve's own `axis` output; each radius is a literal coordinate
/// less `ax`, its own symbol, so the bores and the walls are left at the
/// radius. The second ring is placed by values alone, so the base and the
/// top, two heights typed alike, name its mate onto the first's top
/// before one variable for both heights.
///
/// Red if the scene's rows change in kind, site or proof, or the walls'
/// residual stops naming the radius.
#[test]
fn two_revolves_reading_one_axis_glue_unproven() {
    let cd = crate::corpus::revolves_on_one_axis::document();
    let (_, lines) = door_lines(&cd);
    let carrier = "SameOriented CarrierLadder unproven/Numeric/OneConstruction";
    let on = "OnCarrier VertexFusion unproven/Numeric/OneConstruction";
    assert_eq!(
        lines,
        [
            carrier,
            "SameOpposite PlaneLadder unproven/Numeric/Mate(Plane)",
            carrier,
            on,
            on,
        ]
    );
    let ev = run(&cd.doc);
    let axes: Vec<_> = proved_rows(&cd.doc, &ev)
        .into_iter()
        .flat_map(|(_, _, proofs)| proofs)
        .filter_map(|proof| match proof {
            Proof::Unproven { residual, .. } => residual.axes,
            Proof::Structural(_) => None,
        })
        .collect();
    assert!(
        axes.len() == 2
            && axes
                .iter()
                .all(|a| a.left == coincide::Component::Radius && a.reached == [None, None]),
        "the bores and the walls: two revolves' own axes, which no mate reaches, one line, and \
         two radii: {axes:?}"
    );
}

/// **Two annuli are one plane only where all four of their ends are one
/// height** (`revolves_on_one_axis_seat`). The first ring's top and the
/// second's base are each drawn between two points, a plane while the
/// two heights agree and a cone once either moves; the glued pair's
/// margin reads one end of each. With any three of the four ends or
/// fewer reading one variable the row is unproven, the two the margin
/// reads among them, and with all four it is proven.
///
/// Red if a pair proves while an end is free.
#[test]
fn two_annuli_are_one_plane_only_where_every_end_is_one_height() {
    use crate::corpus::revolves_on_one_axis::with_the_seat_reading_one;
    let seat = |reads| -> String {
        let (_, lines) = door_lines(&with_the_seat_reading_one(reads));
        let mut planes = lines.into_iter().filter(|l| l.contains("PlaneLadder"));
        let row = planes.next().expect("the seat's row");
        assert_eq!(planes.next(), None, "the seat is the one plane pair");
        row
    };
    for reads in [
        [[true, false], [true, false]],
        [[true, false], [false, true]],
        [[false, true], [true, false]],
        [[false, true], [false, true]],
        [[true, true], [true, false]],
        [[false, true], [true, true]],
    ] {
        let row = seat(reads);
        assert!(row.contains("unproven"), "{reads:?}: {row}");
    }
    let row = seat([[true; 2]; 2]);
    assert!(!row.contains("unproven"), "all four: {row}");
}

/// **Two octants of a ball are one sphere only where the arc's centre
/// is on the axis** (`quarter_beside_its_turn`). The copy turns a
/// quarter about the corner both spheres are read to be centred at, and
/// both radii are the one arc's, so nothing the two walls state tells
/// them apart. With the arc's radius moved off the disc's reach (`0.45`
/// for `0.5`) the arc's centre leaves the axis and the walls are two
/// sheets, one axis across the other: two surfaces. So the pair is
/// unproven while the reach and the radius are two variables, and
/// proven where they are one.
///
/// Red if the pair proves while the centre is free of the axis, or
/// stops proving where it is not.
#[test]
fn two_octants_are_one_sphere_only_where_the_arcs_centre_is_on_the_axis() {
    use crate::corpus::quarter_beside_its_turn::{REACH, swept_at};
    let (moved, octants) = swept_at("ball", 0.45);
    let ev = run(&moved.doc);
    let axes = octants.map(|octant| {
        let body = crate::corpus::body_of(&ev, octant);
        let axis = body.described_surfaces().find_map(|(_, s)| match s {
            geom::Surface::Spindle { frame, .. } => Some(frame.axis()),
            _ => None,
        });
        axis.expect("off the axis the arc sweeps a spindle's sheet")
    });
    assert!(
        axes[0].dot(axes[1]).abs() < 1e-9,
        "one sheet's axis lies across the other's: {axes:?}"
    );
    let spheres = |ball| -> Vec<String> {
        let (_, lines) = door_lines(&swept_at(ball, REACH).0);
        lines
            .into_iter()
            .filter(|l| l.contains("CarrierLadder"))
            .collect()
    };
    let free = spheres("ball");
    assert!(
        free.len() == 1 && free[0].contains("unproven"),
        "the centre on the axis by its value alone: {free:?}"
    );
    assert_eq!(
        spheres("reach"),
        ["SameOriented CarrierLadder CarrierVerdict"],
        "one variable for the reach and the radius"
    );
}

/// **Two walls about one axis are one cone, and one torus.** A quarter of
/// a knob, its rim on a torus and its shoulder on a cone, united with its
/// copy turned a quarter about its own axis: each wall and its copy are
/// one surface at every value of the variables, and proven so.
///
/// Red if the pairs are read only over the faces' covers, whose ends are
/// numbers that no symbol shows to be zero.
#[test]
fn a_knobs_walls_and_their_turn_about_its_axis_are_one_cone_and_one_torus() {
    let cd = crate::corpus::quarter_beside_its_turn::knob_beside_its_turn();
    let (_, lines) = door_lines(&cd);
    let walls: Vec<_> = lines
        .iter()
        .filter(|line| line.contains("CarrierLadder"))
        .collect();
    assert_eq!(
        walls, ["SameOriented CarrierLadder CarrierVerdict"; 2],
        "{lines:?}"
    );
    let ev = run(&cd.doc);
    let whole = crate::corpus::body_of(&ev, cd.result.expect("the union"));
    let mut kinds: Vec<_> = whole
        .described_surfaces()
        .map(|(_, s)| s.kind())
        .filter(|kind| *kind != geom::SurfaceKind::Plane)
        .collect();
    kinds.sort_by_key(|kind| format!("{kind:?}"));
    kinds.dedup();
    assert_eq!(
        kinds,
        [geom::SurfaceKind::Cone, geom::SurfaceKind::Torus],
        "the round walls are the two"
    );
}

/// **Two knobs of one shape by value are not one cone and one torus.** The
/// knob and a second one, drawn by variables of its own that hold the same
/// numbers, turned beside it: each round wall and its twin part at another
/// value of a variable the two do not share, so neither pair is proven.
/// Where the second shares all but one, the wall that variable shapes is
/// the unproven one.
#[test]
fn two_knobs_equal_by_value_alone_are_not_proven_one() {
    use crate::corpus::quarter_beside_its_turn::knob_beside_another;
    let unproven = |own: &[&'static str]| {
        let (_, lines) = door_lines(&knob_beside_another(own));
        let walls: Vec<_> = lines
            .into_iter()
            .filter(|l| l.contains("CarrierLadder"))
            .collect();
        assert_eq!(walls.len(), 2, "{own:?}: {walls:?}");
        walls.iter().filter(|l| l.contains("unproven")).count()
    };
    assert_eq!(unproven(&[]), 0, "one set of variables");
    for (own, want) in [("tube", 2), ("neck", 1)] {
        assert_eq!(unproven(&[own]), want, "the second's own {own}");
    }
}

/// **The knob unites with its turn at the bare box scalar as at `f64`**:
/// each round wall and its copy are one carrier, though the box knows
/// their data only to a rounding.
///
/// Red if the two bounds on a wall's distance from its copy
/// (`geom_brep::claim`) are read over their hull where the box cannot
/// order their ends.
#[test]
fn a_knob_unites_with_its_turn_at_the_box_scalar() {
    certifies_at_interval(&crate::corpus::quarter_beside_its_turn::knob_beside_its_turn());
}

/// **The octant unites with its turn at the bare box scalar as at `f64`**,
/// every carrier known only to a rounding.
#[test]
fn an_octant_unites_with_its_turn_at_the_box_scalar() {
    use crate::corpus::quarter_beside_its_turn::{REACH, swept_at};
    certifies_at_interval(&swept_at("reach", REACH).0);
}

/// **A revolve that meets nothing reports nothing.** A ring typed by
/// literals reads each of its legs as a cylinder or a plane on a Zero of
/// two of them, and claims no coincidence until something meets it.
///
/// Red if the reading of a leg becomes a finding of its own.
#[test]
fn a_lone_revolve_reports_nothing() {
    let mut r = crate::corpus::Recorder::new();
    let to = |x, y| ProgramTarget::Point(len2([x, y]));
    let ring = crate::corpus::revolved(
        &mut r,
        vec![
            ProgramStep::Start(len2([0.5, 0.0])),
            ProgramStep::LineTo(to(1.0, 0.0)),
            ProgramStep::LineTo(to(1.0, 1.0)),
            ProgramStep::LineTo(to(0.5, 1.0)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    crate::corpus::PlacePart::place_part(&mut r, ring.body());
    let ev = run(&r.doc);
    assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
    assert_eq!(unproven(&r.doc, &ev), Vec::new());
}

/// **The in-space axis identities of INTENT stage 6's scenes, at
/// `Sym`**, under the door's own replay session: for every mate whose
/// two sides are axes, the copy's axis carried into the target space
/// by the placement's solved motion against the target's axis, as the
/// six residuals of one line on another (`d′ × d` and `(f − f′) × d`);
/// and for a mate side that reads a revolve's wall, that wall's axis
/// against the revolve's own `axis` output carried by the same copy. One
/// line a residual (`AXIS <document> <placement> <identity> <component>
/// <discharge> <dag size>`). A measurement for the designers weighing
/// stage 6's coaxial rung, not a gate.
#[test]
#[ignore = "a measurement: cargo nextest run -p editor-core --cargo-profile release --run-ignored only --no-capture -E 'test(=coincidence_door::measure_the_stage6_axis_identities)'"]
fn measure_the_stage6_axis_identities() {
    use editor_core::pose::PoseValue;
    use geom_core::sym::deferred;
    use geom_core::{Band, Decide, Point3, Sym};
    type S = Sym<f64>;
    let band = Band::linear(Tol::witness()).expect("a band");
    let scenes = crate::corpus::documents()
        .into_iter()
        .chain(crate::corpus::stage6_beside_the_registry())
        .filter(|cd| {
            [
                "pin_in_bore",
                "pin_in_bore_two_variables",
                "shaft_and_bearing",
                "axis_projection",
                "revolves_on_one_axis",
            ]
            .contains(&cd.name)
        });
    for cd in scenes {
        let doc = &cd.doc;
        let opts = editor_core::EvalOptions {
            symbols: true,
            ..editor_core::EvalOptions::default()
        };
        coincide::with_replay_session(opts, |opts| {
            let ev: Evaluation<S> = editor_core::test_support::evaluate(
                doc,
                None,
                &editor_core::CancelToken::new(),
                opts,
                Tol::witness(),
            );
            let solved = editor_core::mate::SolvedPoses::of(doc, &ev);
            let axis_of = |slot, var: VarId| match editor_core::eval::bound_pose(
                doc,
                &ev,
                slot,
                var,
                Tol::witness(),
            ) {
                Ok(PoseValue::Axis(line)) => Some(line),
                _ => None,
            };
            let report = |what: &str, placement: RecipeNodeId, residuals: [S; 6]| {
                for (i, r) in residuals.into_iter().enumerate() {
                    let margin = r.sign_within(band).map(|d| d.margin);
                    let (why, size) = match margin {
                        Ok(m) => (
                            format!("{:?}", deferred::discharge_or_why(m)),
                            format!("{:?}", deferred::dag_size(m)),
                        ),
                        Err(e) => (format!("undecided {e:?}"), String::new()),
                    };
                    println!(
                        "AXIS {} {} {what} {i} {why} {size}",
                        cd.name,
                        placement.0.ordinal()
                    );
                }
            };
            let residuals = |(fa, da): (Point3<S>, geom_core::Vec3<S>),
                             b: &editor_core::pose::AxisLine<S>| {
                let (db, fb) = (b.dir().get(), b.foot());
                let cross = da.cross(db);
                let off = (fb - fa).cross(db);
                [cross.x, cross.y, cross.z, off.x, off.y, off.z]
            };
            for placement in doc.placements() {
                let Some(map) = solved.relative(placement) else {
                    continue;
                };
                let carried = |line: &editor_core::pose::AxisLine<S>| {
                    (
                        map.transform_point(line.foot()),
                        map.transform_vec(line.dir().get()),
                    )
                };
                // The revolve the copy copies, where it copies one.
                let revolve = match doc.node(placement) {
                    Some(Node::Place { source, .. }) => doc
                        .operation_of(source.read)
                        .filter(|&n| matches!(doc.node(n), Some(Node::Revolve { .. }))),
                    _ => None,
                };
                for c in crate::fixture::bundle(doc, placement) {
                    let Some(mate) = c.mate() else { continue };
                    let side = |side| editor_core::OperandSlot::Side {
                        constraint: c.id,
                        side,
                    };
                    let (Some(on), Some(to)) = (
                        axis_of(side(editor_core::MateSide::On), mate.on.read),
                        axis_of(side(editor_core::MateSide::To), mate.to.read),
                    ) else {
                        continue;
                    };
                    report("carried-on≡to", placement, residuals(carried(&on), &to));
                    // The copy's side against its revolve's own axis
                    // output, both in the revolve's coordinates.
                    if let Some(own) = revolve
                        .and_then(|r| doc.output(r, 1))
                        .and_then(|axis| axis_of(side(editor_core::MateSide::On), axis))
                    {
                        report(
                            "on≡revolve-axis",
                            placement,
                            residuals((own.foot(), own.dir().get()), &on),
                        );
                    }
                }
            }
        });
    }
}

// ---- INTENT stage 6 PR B: a coaxiality is one axis read twice ----

/// **The door's proofs of `rows`, decided at `node` of `doc`**, its
/// parts resolved through `opts`'s resolver.
pub(crate) fn proofs_with(
    doc: &ProfileDoc,
    opts: &EvalOptions,
    node: RecipeNodeId,
    rows: &[NamedCoincidence],
) -> Vec<Proof> {
    coincide::prove(
        doc,
        &[(node, rows)],
        opts.resolver.as_ref(),
        Tol::witness(),
        &editor_core::Stop::default(),
    )
    .expect("an uncanceled door")
    .remove(0)
}

/// **An instanced shaft mated onto this document's revolve's `axis` is
/// coaxial with the bore by construction, with no replay**. The shaft
/// is a part (a rectangle on its own axis, revolved); its instance is
/// placed in a housing revolve's space by one mate, the axis of the
/// instance's shaft wall on the housing's `axis` output, and unioned
/// with the housing. The union stands on a part, so the replay reads
/// none of its rows (`Unreplayed::ThroughAPart`): the wall pair it glues
/// is unproven there, which is the premise, and its finding says the
/// axes are one and the radii unread. The same two cells read as
/// a coaxial row are one axis at the first rung: the shaft wall's axis
/// by the mate, the bore wall's by its revolve's own statement (a band
/// is about its revolve's `axis` output), so `housing.axis` read twice.
/// (The kernel's union refuses every coaxial pair it would record as
/// `Coaxial` today, so the row is the wall pair's cells read for their
/// axes alone.)
///
/// Red if the first rung stops reading a band's axis as its revolve's
/// output, or a mate side of an instance's face, or if the union's row
/// on the part is replayed.
#[test]
fn an_instanced_shaft_mated_onto_a_revolves_axis_is_coaxial_by_construction() {
    use crate::corpus::{Recorder, revolved};
    use editor_core::{Coord, Dimension, Operand, TargetAxis};
    let rect = |inner: f64, outer: f64, (lo, hi): (f64, f64)| {
        let to = |x, y| ProgramTarget::Point(len2([x, y]));
        vec![
            ProgramStep::Start(len2([inner, lo])),
            ProgramStep::LineTo(to(outer, lo)),
            ProgramStep::LineTo(to(outer, hi)),
            ProgramStep::LineTo(to(inner, hi)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    let mut part = Recorder::new();
    part.doc = ProfileDoc::empty_derived("s6b-shaft", Tol::witness());
    let shaft = revolved(&mut part, rect(0.0, 0.5, (-2.0, 1.5)));
    let wall = shaft.wall(&part, 2);
    let mut store = crate::fixture::resolver::PartStore::new();
    let (part_ref, _) = store.insert_part((part.doc, shaft.revolve), Tol::witness());
    let opts = crate::fixture::resolver::with_resolver(store);

    let mut r = Recorder::new();
    let housing = revolved(&mut r, rect(0.5, 1.0, (0.0, 1.0)));
    let space = r
        .doc
        .operand_space(&housing.body())
        .expect("the housing is in its space");
    let instance = r.insert(Node::instantiate_part(
        part_ref,
        Operand::Var(space),
        editor_core::stand().bundle(),
    ));
    r.constrain(
        instance,
        crate::fixture::same(
            crate::fixture::axis(Operand::select(
                Operand::output(instance, 0),
                vec![crate::fixture::marked(instance, wall)],
            )),
            housing.axis(),
        ),
        vec![
            (
                Coord::slide(TargetAxis::Y),
                Formula::zero(Dimension::Length),
            ),
            (Coord::SPIN, Formula::turn_over(4).expect("a quarter turn")),
        ],
    );
    let union = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![
            editor_core::BodyRead::plain(housing.body()),
            editor_core::BodyRead::plain(Operand::output(instance, 0)),
        ]),
    });
    let ev = editor_core::test_support::evaluate::<f64>(
        &r.doc,
        None,
        &editor_core::CancelToken::new(),
        &opts,
        Tol::witness(),
    );
    assert_eq!(
        crate::corpus::failures(&ev),
        Vec::<String>::new(),
        "the host evaluates"
    );
    let walls: Vec<NamedCoincidence> = rows(&ev, union)
        .into_iter()
        .filter(|row| row.site == DecisionSite::CarrierLadder)
        .collect();
    assert!(
        !walls.is_empty()
            && walls.iter().all(|row| {
                let [(a, na), (b, nb)] = two_cells(row);
                a != b && a_band(na) && a_band(nb)
            }),
        "the union glues the shaft's wall to the bore: {walls:?}"
    );
    let at_the_door = proofs_with(&r.doc, &opts, union, &walls);
    let housing_axis = axis_port(&r.doc, housing.revolve);
    assert!(
        at_the_door.iter().all(|p| matches!(
            p,
            Proof::Unproven { residual, .. }
                if residual.replay == coincide::Unreplayed::ThroughAPart
                    && residual.axes.is_some_and(|a| {
                        a.reached == [Some(housing_axis); 2]
                            && a.left == coincide::Component::RadiusUnread
                    })
        )),
        "a node's row on a part is not replayed, and its walls are one axis, housing.axis, \
         their radii unread: {at_the_door:?}"
    );
    let coaxial: Vec<NamedCoincidence> = walls
        .iter()
        .map(|row| NamedCoincidence {
            relation: Relation::Coaxial,
            ..row.clone()
        })
        .collect();
    assert_eq!(
        proofs_with(&r.doc, &opts, union, &coaxial),
        vec![Proof::Structural(Rung::SameConstruction); coaxial.len()],
        "the shaft's wall and the bore are housing.axis read twice"
    );
}

/// **A collar placed by values is two axes, and the finding names the
/// mate that would make them one** (INTENT stage 6,
/// `shaft_and_bearing_collar_by_values`). The collar stands where
/// `shaft_and_bearing` mates it, by its six values alone. The union
/// glues the shaft's wall to the collar's as there, unproven: the shaft's
/// axis reads the housing's `axis` output by its mate, the collar's is
/// its own revolve's, and the two do not reduce to one line in the
/// symbols. The finding names both and the edit: mate the collar's copy
/// onto the housing's axis, which the shaft's copy reads. The shaft's
/// wall against the bore is one axis still, left at its radius.
///
/// Red if the door reads a values-placed copy's axis as stated, or the
/// finding stops naming the edit.
#[test]
fn a_collar_placed_by_values_is_two_axes_and_the_finding_names_the_mate() {
    let cd = crate::corpus::shaft_and_bearing::collar_by_values();
    let ev = run(&cd.doc);
    assert_eq!(
        crate::corpus::failures(&ev),
        Vec::<String>::new(),
        "{} evaluates",
        cd.name
    );
    let axes: Vec<coincide::Axes> = proved_rows(&cd.doc, &ev)
        .into_iter()
        .flat_map(|(_, _, proofs)| proofs)
        .filter_map(|proof| match proof {
            Proof::Unproven { residual, .. } => residual.axes,
            Proof::Structural(_) => None,
        })
        .collect();
    use coincide::Component::{Axis, Radius};
    assert_eq!(
        axes.iter().map(|a| a.left).collect::<Vec<_>>(),
        [Radius, Axis],
        "the bore and the shaft one axis, the shaft and the collar two, a row each"
    );
    // The housing, the shaft and the collar are revolved in that order,
    // and the shaft and the collar placed in that order.
    let revolves: Vec<RecipeNodeId> = cd
        .doc
        .ids()
        .into_iter()
        .filter(|&id| matches!(cd.doc.node(id), Some(Node::Revolve { .. })))
        .collect();
    let housing_axis = axis_port(&cd.doc, revolves[0]);
    let copies: Vec<VarId> = cd
        .doc
        .ids()
        .into_iter()
        .filter(|&id| matches!(cd.doc.node(id), Some(Node::Place { .. })))
        .map(|p| cd.doc.output(p, 0).expect("a placement defines its copy"))
        .collect();
    let want = [
        (Some(housing_axis), Some(copies[0])),
        (None, Some(copies[1])),
    ];
    for a in axes.iter().filter(|a| a.left == Axis) {
        let got = [(a.reached[0], a.copies[0]), (a.reached[1], a.copies[1])];
        assert!(
            got == want || got == [want[1], want[0]],
            "the shaft's axis reaches the housing's, no mate reaches the collar's: {a:?}"
        );
    }
    let edit = format!(
        "Recourse: mate {}'s axis onto {}, which {} reads",
        tag(copies[1]),
        tag(housing_axis),
        tag(copies[0])
    );
    let findings: Vec<String> = unproven(&cd.doc, &ev)
        .iter()
        .map(ToString::to_string)
        .filter(|f| f.contains("the axes are two"))
        .collect();
    assert!(
        findings.len() == 1 && findings.iter().all(|f| f.contains(&edit)),
        "each shaft-and-collar wall finding names the edit {edit:?}: {findings:?}"
    );
}

/// **A variable read as a speaker with no document says it**: `read`
/// and its tag.
fn tag(var: VarId) -> String {
    format!("read {:012x}", var.0.digest() >> 16)
}

/// **The edit mates the copy no axis mate reaches, in either cell
/// order**. Two scenes of a housing, a shaft and a collar unioned,
/// each with one of the two copies mated onto the housing's `axis`
/// output and the other placed by values (slides off the axis literal
/// lengths, each its own variable), the union's members in an order
/// that names the two walls' cells the other way round from the
/// corpus scene. Each wall finding between the shaft and the collar
/// names the copy placed by values as the one to mate, onto the
/// housing's axis, which the mated copy reads, whichever cell the row
/// names first.
///
/// Red if the edit is chosen by cell order, or names a pose no mate
/// reaches.
#[test]
fn the_axis_edit_mates_the_copy_no_mate_reaches_in_either_cell_order() {
    use crate::corpus::{Recorder, placed_in, revolved};
    use editor_core::{Coord, Dimension, Operand, TargetAxis};
    let rect = |inner: f64, outer: f64, (lo, hi): (f64, f64)| {
        let to = |x, y| ProgramTarget::Point(len2([x, y]));
        vec![
            ProgramStep::Start(len2([inner, lo])),
            ProgramStep::LineTo(to(outer, lo)),
            ProgramStep::LineTo(to(outer, hi)),
            ProgramStep::LineTo(to(inner, hi)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    let none = || Formula::zero(Dimension::Angle);
    let by_values = |y: f64, spin: Formula| editor_core::Placed {
        mates: Vec::new(),
        values: vec![
            (Coord::slide(TargetAxis::X), len(0.0)),
            (Coord::slide(TargetAxis::Y), len(y)),
            (Coord::slide(TargetAxis::Z), len(0.0)),
            (Coord::Spin(Some(TargetAxis::X)), none()),
            (Coord::Spin(Some(TargetAxis::Y)), spin),
            (Coord::Spin(Some(TargetAxis::Z)), none()),
        ],
    };
    let mut firsts = std::collections::BTreeSet::new();
    for shaft_mated in [true, false] {
        let mut r = Recorder::new();
        let housing = revolved(&mut r, rect(0.5, 1.0, (0.0, 1.0)));
        let shaft = revolved(&mut r, rect(0.0, 0.5, (-2.0, 1.5)));
        let quarter = || Formula::turn_over(4).expect("a quarter turn");
        let shaft_placed = if shaft_mated {
            editor_core::Placed {
                mates: vec![crate::fixture::same(shaft.axis(), housing.axis())],
                values: vec![
                    (
                        Coord::slide(TargetAxis::Y),
                        Formula::zero(Dimension::Length),
                    ),
                    (Coord::SPIN, quarter()),
                ],
            }
        } else {
            by_values(0.0, quarter())
        };
        let shaft_copy = placed_in(&mut r, &housing.body(), shaft.body(), shaft_placed);
        let collar = revolved(&mut r, rect(0.5, 0.75, (0.0, 0.5)));
        let collar_placed = if shaft_mated {
            by_values(-1.0, none())
        } else {
            editor_core::Placed {
                mates: vec![crate::fixture::same(collar.axis(), housing.axis())],
                values: vec![
                    (Coord::slide(TargetAxis::Y), len(-1.0)),
                    (Coord::SPIN, none()),
                ],
            }
        };
        let collar_copy = placed_in(&mut r, &housing.body(), collar.body(), collar_placed);
        let union = r.insert(Node::Union {
            members: editor_core::Bodies::spelled(vec![
                editor_core::BodyRead::plain(housing.body()),
                editor_core::BodyRead::plain(Operand::output(collar_copy, 0)),
                editor_core::BodyRead::plain(Operand::output(shaft_copy, 0)),
            ]),
        });
        let ev = run(&r.doc);
        assert_eq!(
            crate::corpus::failures(&ev),
            Vec::<String>::new(),
            "evaluates"
        );
        let [shaft_copy, collar_copy] = [shaft_copy, collar_copy]
            .map(|p| r.doc.output(p, 0).expect("a placement defines its copy"));
        let (mated, unmated) = if shaft_mated {
            (shaft_copy, collar_copy)
        } else {
            (collar_copy, shaft_copy)
        };
        let housing_axis = axis_port(&r.doc, housing.revolve);
        // The housing's own bore is read where it was built, in no
        // copy: its edit names no reader.
        let onto = format!(
            "Recourse: mate {}'s axis onto {}",
            tag(unmated),
            tag(housing_axis)
        );
        let edit = format!("{onto}, which {} reads", tag(mated));
        let findings: Vec<String> = unproven(&r.doc, &ev)
            .iter()
            .filter(|f| f.subject == editor_core::FindingSubject::Node(union))
            .map(ToString::to_string)
            .filter(|f| f.contains("the axes are two"))
            .collect();
        assert!(
            findings.iter().any(|f| f.contains(&edit))
                && findings
                    .iter()
                    .all(|f| f.contains(&edit) || (f.contains(&onto) && !f.contains(", which "))),
            "shaft mated {shaft_mated}: each finding names {edit:?}: {findings:?}"
        );
        let findings: Vec<&String> = findings.iter().filter(|f| f.contains(&edit)).collect();
        for f in &findings {
            firsts.insert(f.contains(&format!("the first cell's reads {}", tag(housing_axis))));
        }
    }
    assert_eq!(
        firsts.len(),
        2,
        "the two scenes name the mated cell first in one and second in the other"
    );
}

/// **A wall whose two ends are two variables is not one radius**
/// (`shaft_and_bearing_split_bore`). The housing's bore wall reads
/// `bore` at one end and `bore2`, of equal value, at the other; the
/// revolve reads the leg as a cylinder on that Zero, its radius one
/// end's. Against the shaft of radius `bore` the wall is left at the
/// radius whichever end reads `bore2`: where the cylinder's radius is
/// the end that reads `bore` the two radii are one symbol, and the row
/// still rests on the Zero that made the wall a cylinder.
///
/// Red if a proof is taken in either order.
#[test]
fn a_wall_whose_two_ends_are_two_variables_is_not_one_radius() {
    for bore2_at_top in [true, false] {
        let cd = crate::corpus::shaft_and_bearing::split_bore(bore2_at_top);
        let ev = run(&cd.doc);
        assert_eq!(
            crate::corpus::failures(&ev),
            Vec::<String>::new(),
            "evaluates"
        );
        // The housing's band is the first cell of the bore's row.
        let housing = cd
            .doc
            .ids()
            .into_iter()
            .find(|&id| matches!(cd.doc.node(id), Some(Node::Revolve { .. })))
            .expect("the housing is revolved");
        let bore: Vec<Proof> = proved_rows(&cd.doc, &ev)
            .into_iter()
            .flat_map(|(_, rows, proofs)| rows.into_iter().zip(proofs))
            .filter(|(row, _)| {
                row.site == DecisionSite::CarrierLadder
                    && two_cells(row).iter().any(|(_, n)| n.node == housing)
            })
            .map(|(_, p)| p)
            .collect();
        assert_eq!(
            bore.len(),
            1,
            "bore2 at top {bore2_at_top}: the bore's one row"
        );
        for p in &bore {
            assert!(
                matches!(p, Proof::Unproven { residual, .. } if residual
                    .axes
                    .is_some_and(|a| a.left == coincide::Component::Radius)),
                "bore2 at top {bore2_at_top}: {p:?}"
            );
        }
    }
}

/// **A bundle the doors refuse states nothing** (review probe R1). A
/// housing and a shaft placed in it by values (its off-axis slides
/// literal lengths) are unioned. A ghost ring is placed twice beside
/// them, one copy's outer wall mated onto the housing's `axis`, the
/// other's inner wall onto the shaft copy's wall; a load then moves the
/// second mate into the first copy's bundle, which no edit door admits
/// (two axis mates: `Overconstrained`). Read as statements, the two
/// mates would make the housing's axis and the shaft's one through the
/// ghost's, and the bore and the shaft one carrier. The refused bundle
/// places no copy and states nothing, so the union's wall rows stay
/// unproven.
///
/// Red if the first rung reads a bundle the doors refuse.
#[test]
fn a_refused_bundle_states_nothing() {
    use crate::corpus::{Recorder, placed_in, revolved};
    use editor_core::{Coord, Dimension, DocEdit, FreeVar, Operand, TargetAxis, VarDecl, VarName};
    let rect = |inner: &Formula, outer: &Formula, (lo, hi): (f64, f64)| {
        let to = |x: &Formula, y| ProgramTarget::Point([x.clone(), len(y)]);
        vec![
            ProgramStep::Start([inner.clone(), len(lo)]),
            ProgramStep::LineTo(to(outer, lo)),
            ProgramStep::LineTo(to(outer, hi)),
            ProgramStep::LineTo(to(inner, hi)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("bore"),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.5)),
    });
    let bore = Formula::named(VarName::from_static("bore"), Dimension::Length);
    let housing = revolved(&mut r, rect(&bore, &len(1.0), (0.0, 1.0)));
    let shaft = revolved(&mut r, rect(&len(0.0), &bore, (-2.0, 1.5)));
    let shaft_wall = shaft.wall(&r, 2);
    let none = || Formula::zero(Dimension::Angle);
    let shaft_copy = placed_in(
        &mut r,
        &housing.body(),
        shaft.body(),
        editor_core::Placed {
            mates: Vec::new(),
            values: vec![
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Y), len(0.0)),
                (Coord::slide(TargetAxis::Z), len(0.0)),
                (Coord::Spin(Some(TargetAxis::X)), none()),
                (
                    Coord::Spin(Some(TargetAxis::Y)),
                    Formula::turn_over(4).expect("a quarter turn"),
                ),
                (Coord::Spin(Some(TargetAxis::Z)), none()),
            ],
        },
    );
    let union = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![
            editor_core::BodyRead::plain(housing.body()),
            editor_core::BodyRead::plain(Operand::output(shaft_copy, 0)),
        ]),
    });
    let ghost = revolved(&mut r, rect(&len(0.1), &len(0.2), (5.0, 6.0)));
    let (outer, inner) = (ghost.wall(&r, 2), ghost.wall(&r, 4));
    let mut ghost_on = |wall, to| {
        placed_in(
            &mut r,
            &housing.body(),
            ghost.body(),
            editor_core::Placed {
                mates: vec![crate::fixture::same(
                    crate::fixture::axis(Operand::select(ghost.body(), vec![wall])),
                    to,
                )],
                values: vec![
                    (
                        Coord::slide(TargetAxis::Y),
                        Formula::zero(Dimension::Length),
                    ),
                    (Coord::SPIN, Formula::zero(Dimension::Angle)),
                ],
            },
        )
    };
    let first = ghost_on(outer, housing.axis());
    let second = ghost_on(
        inner,
        crate::fixture::axis(Operand::select(
            Operand::output(shaft_copy, 0),
            vec![shaft_wall],
        )),
    );
    let text = editor_core::save(&r.doc, Tol::witness()).expect("saves");
    let doctored = crate::wire::doctored(&text, |w| {
        let nodes = &mut w["snapshot"]["nodes"];
        let moved = nodes[second.0.to_string()]["Place"]["constraints"]
            .as_array_mut()
            .expect("a bundle")
            .remove(0);
        nodes[first.0.to_string()]["Place"]["constraints"]
            .as_array_mut()
            .expect("a bundle")
            .insert(1, moved);
    });
    let doc = editor_core::load(&doctored, Tol::witness())
        .expect("the load door admits each mate on its own");
    let ev = run(&doc);
    assert!(
        crate::corpus::failures(&ev)
            .iter()
            .any(|f| f.contains("Overconstrained")),
        "the doctored bundle is refused: {:?}",
        crate::corpus::failures(&ev)
    );
    let walls: Vec<Proof> = proved_rows(&doc, &ev)
        .into_iter()
        .filter(|(node, _, _)| *node == union)
        .flat_map(|(_, rows, proofs)| rows.into_iter().zip(proofs))
        .filter(|(row, _)| row.site == DecisionSite::CarrierLadder)
        .map(|(_, p)| p)
        .collect();
    assert!(
        !walls.is_empty() && walls.iter().all(|p| matches!(p, Proof::Unproven { .. })),
        "the bore and the shaft are two axes: {walls:?}"
    );
}

/// **The revolve's port named `axis`**.
fn axis_port(doc: &ProfileDoc, revolve: RecipeNodeId) -> VarId {
    let port = doc
        .node(revolve)
        .expect("a revolve")
        .outputs()
        .iter()
        .position(|p| p.name == "axis")
        .expect("a revolve defines an axis");
    doc.output(revolve, u8::try_from(port).expect("a port"))
        .expect("the axis output")
}

/// **Every cell the first rung reads about a revolve's `axis` output is
/// about it**, in the symbols: the arm (`coincide::axis_of`) checked
/// against the symbolic evaluation (`[coincidence.door]`). For every
/// revolve of every corpus document with one, the document is
/// evaluated at `Sym` in the door's replay session, and every face,
/// edge and vertex the revolve mints is handed to the arm as the walk
/// reads it. Each one the arm reads about the revolve's `axis` output
/// has its carrier read against that output's line: a cylinder's, a
/// cone's or a torus's axis, a sphere's centre, a plane's normal, a
/// circle's axis, a line itself, or a point, as the residuals of one
/// line on another (`d′ × d`, `(p − f) × d`) or of a point on it, every
/// one proven zero by the tier. The arm reads every band and nothing
/// else.
///
/// Red if a revolve mints a band off its own axis, or the arm reads a
/// cell about the axis that is not (a meridian edge, a cap), or misses
/// a band.
#[test]
fn every_band_a_revolve_mints_is_about_its_axis_output_at_sym() {
    use coincide::{Construction, Origin};
    use editor_core::pose::PoseValue;
    use geom::{Curve3, Surface};
    use geom_core::sym::deferred;
    use geom_core::{Band, Decide, Sym};
    type S = Sym<f64>;
    let band = Band::linear(Tol::witness()).expect("a band");
    let (mut bands, mut revolves) = (0usize, 0usize);
    let docs = crate::corpus::documents()
        .into_iter()
        .chain(crate::corpus::stage6_beside_the_registry());
    for cd in docs {
        let doc = &cd.doc;
        let revolve_ids: Vec<RecipeNodeId> = doc
            .ids()
            .into_iter()
            .filter(|&id| matches!(doc.node(id), Some(Node::Revolve { .. })))
            .collect();
        if revolve_ids.is_empty() {
            continue;
        }
        let opts = EvalOptions {
            symbols: true,
            ..EvalOptions::default()
        };
        coincide::with_replay_session(opts, |opts| {
            let ev: Evaluation<S> = editor_core::test_support::evaluate(
                doc,
                None,
                &editor_core::CancelToken::new(),
                opts,
                Tol::witness(),
            );
            for &revolve in &revolve_ids {
                let axis_var = axis_port(doc, revolve);
                let body_var = doc.output(revolve, 0).expect("a revolve defines its body");
                let Ok(PoseValue::Axis(line)) = editor_core::eval::bound_pose(
                    doc,
                    &ev,
                    editor_core::OperandSlot::Axis,
                    axis_var,
                    Tol::witness(),
                ) else {
                    assert!(
                        ev.value(revolve).is_none(),
                        "{}: a revolve that built its body reads its axis",
                        cd.name
                    );
                    continue;
                };
                let Some(table) = ev.table(body_var) else {
                    continue;
                };
                revolves += 1;
                let (foot, dir) = (line.foot(), line.dir().get());
                let line_on = |p: Point3<S>, d: Option<geom_core::Vec3<S>>| {
                    let mut r = vec![];
                    if let Some(d) = d {
                        let c = d.cross(dir);
                        r.extend([c.x, c.y, c.z]);
                    }
                    let o = (p - foot).cross(dir);
                    r.extend([o.x, o.y, o.z]);
                    r
                };
                for (name, entry) in table.iter() {
                    if name.node != revolve {
                        continue;
                    }
                    let cell = Construction {
                        origin: Origin::Minted(name.clone()),
                        maps: Vec::new(),
                    };
                    let about =
                        coincide::axis_of(doc, &cell).origin == Origin::Pose(axis_var, None);
                    assert!(
                        about || !a_band(name),
                        "{}: the arm reads every band about its revolve's axis: {name:?}",
                        cd.name
                    );
                    if !about {
                        continue;
                    }
                    let Entry::Unique(editor_core::names::EntityRef { body, key }) = entry else {
                        continue;
                    };
                    let framed = ev
                        .read_body(body_var, *body)
                        .expect("the revolve stands")
                        .expect("its body");
                    let body = framed.body();
                    let residuals = match key {
                        EntityKey::Face(face) => {
                            match body.face_surface(*face).expect("a face has a surface") {
                                Surface::Cylinder { frame, .. } => {
                                    let (origin, axis) = (frame.origin(), frame.axis());
                                    line_on(origin, Some(axis))
                                }
                                Surface::Cone(cone) => {
                                    let (apex, axis) = (cone.apex(), cone.axis());
                                    line_on(apex, Some(axis))
                                }
                                Surface::Torus { frame, .. } => {
                                    let (center, axis) = (frame.origin(), frame.axis());
                                    line_on(center, Some(axis))
                                }
                                Surface::Sphere { frame, .. } => {
                                    let center = frame.origin();
                                    line_on(center, None)
                                }
                                Surface::Plane { frame, .. } => {
                                    let normal = frame.axis();
                                    let c = normal.cross(dir);
                                    vec![c.x, c.y, c.z]
                                }
                                other => panic!("{}: a revolve's band on {other:?}", cd.name),
                            }
                        }
                        EntityKey::Edge(edge) => match body
                            .get_edge(*edge)
                            .and_then(|e| body.get_curve_geom(e.curve))
                            .and_then(topo::CurveGeom::certified)
                            .map(geom_brep::EdgeCurve::carrier)
                            .expect("an edge has a carrier")
                        {
                            Curve3::Circle(the_circle @ geom::Circle { .. }) => {
                                let frame = the_circle.frame();
                                let (center, axis) = (frame.origin(), frame.axis());
                                line_on(center, Some(axis))
                            }
                            Curve3::Line(geom::Line { origin, dir }) => {
                                line_on(*origin, Some(dir.get()))
                            }
                            other => {
                                panic!("{}: an edge read about the axis on {other:?}", cd.name)
                            }
                        },
                        EntityKey::Body => {
                            panic!("{}: the arm reads a body about an axis", cd.name)
                        }
                        EntityKey::Vertex(v) => line_on(
                            *body
                                .get_vertex(*v)
                                .and_then(|v| body.get_point(v.point))
                                .expect("a vertex has a point"),
                            None,
                        ),
                    };
                    for (i, r) in residuals.into_iter().enumerate() {
                        let why = r
                            .sign_within(band)
                            .map(|d| deferred::discharge_or_why(d.margin));
                        assert!(
                            matches!(why, Ok(Ok(()))),
                            "{}: {name:?}'s residual {i} against its revolve's axis: {why:?}",
                            cd.name
                        );
                    }
                    bands += 1;
                }
            }
        });
    }
    assert!(
        revolves >= 6 && bands >= 30,
        "the corpus's revolves and their bands were read: {revolves} revolves, {bands} bands"
    );
}

/// **A stated axis proves a wall pair the fold does not**. A housing
/// is copied into its own space by values (slid, and spun half a
/// radian about its `y`, each a literal variable), and a shaft is mated
/// onto that copy's bore wall's axis, slid and spun by literal
/// variables; the bore and the shaft read one `bore`, and the two are
/// unioned. The kernel's carrier-pair verdict reads the shaft's axis as
/// the fold builds it from the copy's spun axis, which is over the
/// door's budget at `Sym`; the replay reads it as the mate states it,
/// the housing copy's bore axis, and proves the two walls one carrier
/// by their radii (one `bore`, at both ends of each wall) and senses.
///
/// Red if the replay reads a mated copy's axis by its fold.
#[test]
fn a_stated_axis_proves_a_wall_pair_the_fold_does_not() {
    use crate::corpus::{Recorder, placed_in, revolved};
    use editor_core::{Coord, Dimension, DocEdit, FreeVar, Operand, TargetAxis, VarDecl, VarName};
    let bore = Formula::named(VarName::from_static("bore"), Dimension::Length);
    let rect = |inner: &Formula, outer: &Formula, (lo, hi): (f64, f64)| {
        let to = |x: &Formula, y| ProgramTarget::Point([x.clone(), len(y)]);
        vec![
            ProgramStep::Start([inner.clone(), len(lo)]),
            ProgramStep::LineTo(to(outer, lo)),
            ProgramStep::LineTo(to(outer, hi)),
            ProgramStep::LineTo(to(inner, hi)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("bore"),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.5)),
    });
    let housing = revolved(&mut r, rect(&bore, &len(1.0), (0.0, 1.0)));
    let wall = housing.wall(&r, 4);
    let housing_copy = placed_in(
        &mut r,
        &housing.body(),
        housing.body(),
        editor_core::Placed {
            mates: Vec::new(),
            values: vec![
                (Coord::slide(TargetAxis::X), len(3.0)),
                (Coord::slide(TargetAxis::Y), len(0.5)),
                (Coord::slide(TargetAxis::Z), len(0.25)),
                (
                    Coord::Spin(Some(TargetAxis::X)),
                    Formula::zero(Dimension::Angle),
                ),
                (Coord::Spin(Some(TargetAxis::Y)), crate::fixture::ang(0.5)),
                (
                    Coord::Spin(Some(TargetAxis::Z)),
                    Formula::zero(Dimension::Angle),
                ),
            ],
        },
    );
    let shaft = revolved(&mut r, rect(&len(0.0), &bore, (-2.0, 1.5)));
    let shaft_copy = placed_in(
        &mut r,
        &housing.body(),
        shaft.body(),
        editor_core::Placed {
            mates: vec![crate::fixture::same(
                shaft.axis(),
                crate::fixture::axis(Operand::select(
                    Operand::output(housing_copy, 0),
                    vec![wall],
                )),
            )],
            values: vec![
                (Coord::slide(TargetAxis::Y), len(0.0)),
                (Coord::SPIN, crate::fixture::ang(0.7)),
            ],
        },
    );
    let union = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![
            editor_core::BodyRead::plain(Operand::output(housing_copy, 0)),
            editor_core::BodyRead::plain(Operand::output(shaft_copy, 0)),
        ]),
    });
    let ev = run(&r.doc);
    assert_eq!(
        crate::corpus::failures(&ev),
        Vec::<String>::new(),
        "evaluates"
    );
    let walls: Vec<Proof> = proved_rows(&r.doc, &ev)
        .into_iter()
        .filter(|(node, _, _)| *node == union)
        .flat_map(|(_, rows, proofs)| rows.into_iter().zip(proofs))
        .filter(|(row, _)| row.site == DecisionSite::CarrierLadder)
        .map(|(_, p)| p)
        .collect();
    assert_eq!(
        walls,
        vec![Proof::Structural(Rung::CarrierVerdict); 1],
        "the bore and the shaft: one axis by the mate, one bore, one sense"
    );
}

/// **A circle's walls are one carrier and a rectangle's four are four**
/// (`coincide::axis_of`, which reads a wall's carrier): every lateral
/// wall an extrude sweeps over a `circle`'s pieces reads as the loop's
/// first, and each wall over a `rectangle`'s pieces as itself, though
/// both forms name their sides `Piece(k)`.
///
/// *Breaks if* the carrier is read off the role alone, so that two
/// sides of a rectangle read as one wall.
#[test]
fn a_rectangles_walls_are_four_carriers_and_a_circles_two_are_one() {
    use coincide::{Construction, Origin};
    use editor_core::{EntityKind, PieceRole, ProfileEdgeRef};
    let walls = |loop_: LoopProgram<Formula>, pieces: u32| {
        let doc = ProfileDoc::empty_derived("coincide-carriers", Tol::witness());
        let (doc, profile) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![loop_.into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        let (doc, extrude) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        let Some(Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        let step = program.ids[0][0];
        (0..pieces)
            .map(|k| {
                let wall = Construction {
                    origin: Origin::Minted(StableName {
                        kind: EntityKind::Face,
                        node: extrude,
                        path: vec![RoleSeg::Lateral(
                            ProfileEdgeRef::Piece {
                                step,
                                role: PieceRole::Piece(k),
                                member: Vec::new(),
                            }
                            .into(),
                        )],
                    }),
                    maps: Vec::new(),
                };
                coincide::axis_of(&doc, &wall)
            })
            .collect::<Vec<_>>()
    };
    let circle = walls(LoopProgram::circle(0.0, 0.0, 0.5).expect("a circle"), 2);
    assert_eq!(circle[0], circle[1], "a circle's two walls are one carrier");
    let rectangle = walls(
        LoopProgram::rectangle(0.0, 0.0, 2.0, 1.0).expect("a rectangle"),
        4,
    );
    for a in 0..4 {
        for b in a + 1..4 {
            assert_ne!(
                rectangle[a], rectangle[b],
                "a rectangle's walls {a} and {b} are two carriers"
            );
        }
    }
}

/// **A wall read through a part's instance is not merged into one
/// carrier**, even when the name it carries spells a `circle` wall of
/// this document. The walk stops at an instance with the part's own
/// name, whose ids this document does not hold, so a coincidence of
/// ids with a host circle says nothing about the part's loop: the two
/// halves stay two cells, while the same two names read in the host,
/// with no instance on the way, are one carrier.
///
/// *Breaks if* the carrier merge reads a part's names against the
/// host's program.
#[test]
fn a_parts_wall_names_are_not_read_against_the_hosts_circle() {
    use coincide::{Construction, Map, Origin};
    use editor_core::{ContentPin, DocRef, DocumentId, EntityKind, PieceRole, ProfileEdgeRef};
    let doc = ProfileDoc::empty_derived("coincide-part-carrier", Tol::witness());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::circle(0.0, 0.0, 0.5).expect("a circle").into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, instance) = insert(
        doc,
        crate::fixture::mated_instance(DocRef {
            id: DocumentId::derive("coincide-part-carrier-part"),
            pin: ContentPin([0u8; 32]),
        }),
    );
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    let step = program.ids[0][0];
    let half = |k: u32, maps: Vec<Map>| {
        let wall = Construction {
            origin: Origin::Minted(StableName {
                kind: EntityKind::Face,
                node: extrude,
                path: vec![RoleSeg::Lateral(
                    ProfileEdgeRef::Piece {
                        step,
                        role: PieceRole::Piece(k),
                        member: Vec::new(),
                    }
                    .into(),
                )],
            }),
            maps,
        };
        coincide::axis_of(&doc, &wall)
    };
    assert_eq!(
        half(0, Vec::new()),
        half(1, Vec::new()),
        "the host's own circle walls are one carrier"
    );
    let through = vec![Map::World(instance)];
    assert_ne!(
        half(0, through.clone()),
        half(1, through),
        "read through the instance, the halves are the part's, and two"
    );
}

/// **Two arcs that sweep one wall are one cylinder only where their radii
/// are one** (`side_cylinders_cosurface`). A pin's wall is two tangent
/// quarter arcs, of radii `a` and `other`; at equal values the extrude
/// builds one cylinder, on the first arc's carrier. A pad of radius `a`
/// stands against the second quarter alone. With both arcs reading `a`
/// nothing is found; with the second reading `b` the wall is left, and at
/// `b = 0.49` the pad comes off the pin.
#[test]
fn a_wall_swept_by_two_arcs_is_one_cylinder_only_where_their_radii_are_one() {
    use crate::corpus::{PlacePart, Recorder, placed_in};
    use editor_core::{Coord, Dimension, DocEdit, FreeVar, Operand, TargetAxis, VarDecl, VarName};
    let scene = |other: &'static str, value: f64| {
        let mut r = Recorder::new();
        for (name, v) in [("a", 0.5), ("b", value)] {
            r.push(DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, v)),
            });
        }
        let var = |n| Formula::named(VarName::from_static(n), Dimension::Length);
        let zero = || Formula::zero(Dimension::Length);
        let turn = |n| Formula::turn_over(n).unwrap();
        let arc = |r, n| {
            ProgramStep::ArcTo(ProgramArcData::Sweep {
                r,
                side: profile::ArcSide::Left,
                angle: turn(n),
            })
        };
        let to = |p| ProgramStep::LineTo(ProgramTarget::Point(len2(p)));
        let mut swept = |mut steps: Vec<_>, h| {
            steps.push(ProgramStep::LineTo(ProgramTarget::Start));
            let p = r.insert(Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(steps).into()],
                ids: vec![],
                on: None,
            }));
            r.insert(Node::Extrude {
                profile: p.into(),
                distance: len(h),
                slide: editor_core::straight(),
            })
        };
        let pin = swept(
            vec![
                ProgramStep::Start([var("a"), zero()]),
                ProgramStep::Angle(turn(4)),
                arc(var("a"), 4),
                ProgramStep::Tangent,
                arc(var(other), 4),
                to([0.0, -0.2]),
            ],
            2.0,
        );
        let pad = swept(
            vec![
                ProgramStep::Start([zero(), var("a")]),
                ProgramStep::Angle(turn(2)),
                arc(var("a"), 8),
                to([-1.5, 1.5]),
                to([0.0, 1.5]),
            ],
            1.0,
        );
        let axes = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
        let up = editor_core::Placed {
            mates: vec![],
            values: (axes.iter())
                .zip([zero(), zero(), len(0.5)])
                .map(|(&a, by)| (Coord::slide(a), by))
                .chain(axes.map(|a| (Coord::Spin(Some(a)), Formula::zero(Dimension::Angle))))
                .collect(),
        };
        let pin = Operand::output(pin, 0);
        let pad = placed_in(&mut r, &pin, Operand::output(pad, 0), up);
        let union = r.insert(Node::Union {
            members: editor_core::Bodies::spelled(vec![
                editor_core::BodyRead::plain(pin),
                pad.into(),
            ]),
        });
        r.place_part(union);
        let ev = run(&r.doc);
        let solids = crate::corpus::body_of(&ev, union).solids().count();
        (unproven(&r.doc, &ev).len(), solids)
    };
    assert_eq!(scene("b", 0.49).1, 2, "moved, the pad comes off the pin");
    assert_eq!(scene("a", 0.5), (0, 1), "one radius, at every value");
    let (found, solids) = scene("b", 0.5);
    assert_eq!(solids, 1);
    assert!(found > 0, "the wall rests on a == b, and nothing says so");
}

/// The rows of a scene that evaluates, each with the door's proof.
fn scene_lines(doc: &ProfileDoc) -> Vec<String> {
    let ev = run(doc);
    assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
    proved_rows(doc, &ev)
        .into_iter()
        .flat_map(|(_, rows, proofs)| rows.into_iter().zip(proofs))
        .map(|(row, proof)| format!("{:?} {:?} {}", row.relation, row.site, proof_words(&proof)))
        .collect()
}

/// The [`scene_lines`] on two planes.
fn plane_lines(doc: &ProfileDoc) -> Vec<String> {
    let mut lines = scene_lines(doc);
    lines.retain(|line| line.contains(" PlaneLadder "));
    lines
}

/// **A half turn's two caps are one plane only while it is a half turn**
/// (`Body::rest_plane_on`). A half disc that touches the axis is revolved
/// by an angle, and a copy of it is spun an eighth of a turn in the plane
/// its caps share. With the angle typed the two are one plane at its value
/// alone; written `turn/2` they are at every value.
///
/// Red if the kept plane states nothing of the joint that kept it: the
/// typed angle then proves too.
#[test]
fn a_half_turns_kept_plane_is_one_plane_only_at_the_half_turn() {
    use crate::corpus::{PlacePart, Recorder, placed_in};
    use editor_core::{Coord, Dimension, Operand, Placed, TargetAxis};
    for (angle, want) in [
        (crate::fixture::ang(std::f64::consts::PI), "unproven"),
        (Formula::turn_over(2).unwrap(), "CarrierVerdict"),
    ] {
        let mut r = Recorder::new();
        let to = |p| ProgramStep::LineTo(ProgramTarget::Point(len2(p)));
        let half = r.insert(Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start(len2([0.0, 0.0])),
                    to([0.5, 0.0]),
                    to([0.5, 1.0]),
                    to([0.0, 1.0]),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])
                .into(),
            ],
            ids: vec![],
            on: None,
        }));
        let drum = r.insert(crate::fixture::revolve_about(
            half,
            (0.0, 0.0),
            crate::fixture::along_y(),
            angle,
        ));
        let body = Operand::output(drum, 0);
        let axes = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
        let still = || Formula::zero(Dimension::Angle);
        let spun = Placed {
            mates: vec![],
            values: axes
                .map(|a| (Coord::slide(a), Formula::zero(Dimension::Length)))
                .into_iter()
                .chain(
                    (axes.iter())
                        .zip([still(), still(), Formula::turn_over(8).unwrap()])
                        .map(|(&a, by)| (Coord::Spin(Some(a)), by)),
                )
                .collect(),
        };
        let copy = placed_in(&mut r, &body, body.clone(), spun);
        let union = r.insert(Node::Union {
            members: editor_core::Bodies::spelled(vec![
                editor_core::BodyRead::plain(body),
                copy.into(),
            ]),
        });
        r.place_part(union);
        let lines = plane_lines(&r.doc);
        assert_eq!(lines.len(), 1, "{want}: {lines:?}");
        assert!(lines[0].contains(want), "{want}: {lines:?}");
    }
}

/// **A mate onto a face states the face, whatever made it one.** A ring
/// rests by a mate on an annulus drawn between two heights, and the pair
/// is one plane by the mate: the first rung, which rests on no Zero of
/// the annulus. Nothing false follows once the heights part, because the
/// annulus is then a cone and the mate, which reads a plane, refuses.
///
/// Red if the mate's statement stops proving the pair, or a mate takes a
/// face that is no plane.
#[test]
fn a_mate_on_an_annulus_states_its_plane_and_refuses_a_cone() {
    use crate::corpus::{PlacePart, Recorder, Revolved, revolved};
    use crate::fixture::{body_read, opposed, plane, stood};
    use editor_core::{
        BodyRead, Coord, Dimension, DocEdit, FreeVar, Operand, TargetAxis, VarDecl, VarName,
    };
    let scene = |inner: f64| -> (Recorder, Revolved, Revolved, RecipeNodeId) {
        let mut r = Recorder::new();
        for (name, v) in [("inner", inner), ("outer", 1.0)] {
            r.push(DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, v)),
            });
        }
        let var = |n| Formula::named(VarName::from_static(n), Dimension::Length);
        let mut ring = |inner, outer| {
            let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point([len(x), y]));
            revolved(
                &mut r,
                vec![
                    ProgramStep::Start(len2([0.25, 0.0])),
                    to(0.5, len(0.0)),
                    to(0.5, outer),
                    to(0.25, inner),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ],
            )
        };
        let base = ring(var("inner"), var("outer"));
        let rested = ring(len(0.5), len(0.5));
        let placed = r.insert(stood(BodyRead::plain(body_read(&r.doc, rested.body()))));
        (r, base, rested, placed)
    };
    let mate = |r: &Recorder, base: Revolved, rested: Revolved| {
        let face = |on: Revolved, k| plane(Operand::select(on.body(), vec![on.wall(r, k)]));
        opposed(face(rested, 1), face(base, 3))
    };
    let free = || {
        vec![
            (
                Coord::slide(TargetAxis::X),
                Formula::zero(Dimension::Length),
            ),
            (
                Coord::slide(TargetAxis::Z),
                Formula::zero(Dimension::Length),
            ),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ]
    };
    for (inner, holds) in [(1.0, true), (1.1, false)] {
        let (mut r, base, rested, placed) = scene(inner);
        let onto = mate(&r, base, rested);
        r.constrain(placed, onto, free());
        if holds {
            let union = r.insert(Node::Union {
                members: editor_core::Bodies::spelled(vec![
                    BodyRead::plain(base.body()),
                    placed.into(),
                ]),
            });
            r.place_part(union);
            assert_eq!(
                plane_lines(&r.doc),
                ["SameOpposite PlaneLadder SameConstruction"]
            );
        } else {
            let failed = crate::corpus::failures(&run(&r.doc));
            assert!(
                failed.len() == 1 && failed[0].contains("NotPlanar"),
                "the annulus is a cone: {failed:?}"
            );
        }
    }
}

/// **A trace states its face, whatever made it one.** A boss leaves the
/// trace of a wall swept by two tangent arcs, and is tangent to it by the
/// trace: the first rung, which rests on no Zero of the wall. Nothing
/// false follows once the radii part, because the wall is then two and
/// the name the profile traces is neither's.
///
/// Red if the statement stops proving the pair, or the name of a wall
/// swept by a run is read on a wall swept by part of it.
#[test]
fn a_trace_on_a_wall_of_two_arcs_states_it_and_refuses_two_walls() {
    use crate::corpus::{PlacePart, Recorder};
    use editor_core::pose::{PoseDef, RoleRead};
    use editor_core::{
        Dimension, DocEdit, DrawnOn, FreeValue, FreeVar, Operand, VarDecl, VarName, all_vertices,
        vertex_position,
    };
    let mut r = Recorder::new();
    for name in ["a", "b"] {
        r.push(DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.5)),
        });
    }
    let var = |n| Formula::named(VarName::from_static(n), Dimension::Length);
    let arc = |n, over| {
        ProgramStep::ArcTo(ProgramArcData::Sweep {
            r: var(n),
            side: profile::ArcSide::Left,
            angle: Formula::turn_over(over).unwrap(),
        })
    };
    let pin = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start([
                    Formula::zero(Dimension::Length),
                    Formula::neg(var("a")).unwrap(),
                ]),
                ProgramStep::Angle(Formula::zero(Dimension::Angle)),
                arc("a", 4),
                ProgramStep::Tangent,
                arc("b", 2),
                ProgramStep::LineTo(ProgramTarget::Point(len2([-0.75, -0.75]))),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        ids: vec![],
        on: None,
    }));
    let pin = r.insert(Node::Extrude {
        profile: pin.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    let body = Operand::output(pin, 0);
    let ev = run(&r.doc);
    let wall = crate::intent_s6_c_trace::face(&ev, pin, geom::SurfaceKind::Cylinder);
    let traced = Operand::select(body.clone(), vec![wall]);
    let seam = all_vertices(&ev, pin)
        .into_iter()
        .find(|v| {
            let p = vertex_position(&ev, pin, v).expect("a vertex");
            p.x.abs() < 1e-12 && (p.y + 0.5).abs() < 1e-12 && p.z.abs() < 1e-12
        })
        .expect("the vertex both arcs' wall starts at");
    let pose = |def| RoleRead::plain(Operand::Pose(Box::new(def)));
    let frame = Operand::Pose(Box::new(PoseDef::Through {
        axis: pose(PoseDef::Axis { of: traced.clone() }),
        point: pose(PoseDef::Point {
            of: Operand::select(body.clone(), vec![seam]),
        }),
    }));
    let foot = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(crate::intent_s6_c_trace::boss_steps()).into()],
        ids: vec![],
        on: Some(DrawnOn {
            frame,
            faces: vec![traced],
        }),
    }));
    let boss = r.insert(Node::Extrude {
        profile: foot.into(),
        distance: len(0.5),
        slide: editor_core::straight(),
    });
    let union = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![
            editor_core::BodyRead::plain(body),
            editor_core::BodyRead::plain(Operand::output(boss, 0)),
        ]),
    });
    r.place_part(union);
    let lines = scene_lines(&r.doc);
    let tangent = "SurfaceTangent TangentWitness SameConstruction";
    assert!(lines.iter().any(|line| line == tangent), "{lines:?}");

    let (b, _) = r.doc.free_vars().nth(1).expect("`b`");
    r.push(DocEdit::SetVarValue {
        var: b.into(),
        value: FreeValue::Continuous(0.49),
    });
    let failed = crate::corpus::failures(&run(&r.doc));
    assert!(
        failed.iter().any(|f| f.contains("Vanished")),
        "the traced wall is two: {failed:?}"
    );
}
