//! **A split of each member yields each member's halves** (D10
//! `[repetition]`): `{k in xs: split(xs[k])}` is a family of splits, and
//! a reader of a half its binder yields reads that half of every member,
//! a family of bodies, as a reader of one split's half reads that half.

#![allow(clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::fixture::{self, insert};
use editor_core::{
    Bodies, BodyRead, Node, Operand, ProfileDoc, RecipeNodeId, Spell, SplitHalf, TargetAxis, VarId,
};
use geom_core::Tol;

/// A unit box, a row of three of it two apart along x, and each member
/// split a quarter up, the binder yielding both halves. The document and
/// the halves' variables, above then below.
fn split_each() -> (ProfileDoc, [VarId; 2]) {
    let (doc, halves, _) = split_each_along(TargetAxis::X);
    (doc, halves)
}

/// [`split_each`] with the row along `axis`, and the row's index.
fn split_each_along(axis: TargetAxis) -> (ProfileDoc, [VarId; 2], VarId) {
    let (doc, halves, k, _) = split_each_of(axis);
    (doc, halves, k)
}

/// [`split_each_along`], and the box each member copies.
fn split_each_of(axis: TargetAxis) -> (ProfileDoc, [VarId; 2], VarId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("binder-split-halves", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, k, row) = fixture::row(doc, the_box, ("k", 3), axis, 2.0);
    let tool = fixture::plane_on(&doc, the_box, [0.0, 0.0, 0.25], [0.0, 0.0, 1.0]);
    let target = fixture::member_here(&doc, row.into());
    let (doc, split) = insert(doc, Node::Split { target, tool });
    let doc = fixture::yielded(doc, split);
    let half = |half: SplitHalf| {
        doc.output(split, half.port())
            .expect("a split defines a port per half")
    };
    let halves = [half(SplitHalf::Above), half(SplitHalf::Below)];
    (doc, halves, k, the_box)
}

/// The union of every member of the yield `half`, `[…half]`.
fn union_of(doc: ProfileDoc, half: VarId) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Union {
            members: Bodies::Spelled(vec![Spell::all(BodyRead::plain(Operand::Var(half)))]),
        },
    )
}

fn volume(b: &topo::Body<f64>) -> f64 {
    let measured = topo::test_support::finished("the measured body", b.clone(), Tol::witness());
    topo::test_support::pinned_volume("the measured body", &measured, Tol::witness()).volume
}

/// **A yielded half is that half of every member**: a union of the upper
/// halves is three bodies of three quarters each, and of the lower
/// halves three of a quarter each.
///
/// *Breaks if* a reader of a split-of-each-member's half refuses
/// `HalfOfAFamily` (the half read off the family of splits whole), or
/// reads one member's half for the family.
#[test]
fn a_union_of_a_yielded_half_is_that_half_of_every_member() {
    let (doc, [above, below]) = split_each();
    for (half, each) in [(above, 0.75), (below, 0.25)] {
        let (doc, union) = union_of(doc.clone(), half);
        let ev = fixture::run(&doc, &Default::default());
        let body = match ev.usable(union) {
            Ok(v) => v.payload.output_body(0).expect("one body").body().clone(),
            other => panic!("the union of the yielded half evaluates: {other:?}"),
        };
        let got = volume(&body);
        assert!(
            (got - 3.0 * each).abs() < 1e-9,
            "three halves of {each} each, got {got}"
        );
    }
}

/// **One member's half, read by index**: `above[1]` is the second
/// member's upper half, three quarters of a box, as a union of it alone
/// reads it.
///
/// *Breaks if* an indexed read of a yielded half reads the family of
/// splits whole and refuses, or reads another member.
#[test]
fn one_members_yielded_half_reads_by_index() {
    let (doc, [above, _]) = split_each();
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![BodyRead::indexed(
                Operand::Var(above),
                vec![editor_core::Formula::count(1)],
            )]),
        },
    );
    let ev = fixture::run(&doc, &Default::default());
    let framed = match ev.usable(union) {
        Ok(v) => v.payload.output_body(0).expect("one body").clone(),
        other => panic!("the member's half evaluates: {other:?}"),
    };
    let got = volume(framed.body());
    assert!(
        (got - 0.75).abs() < 1e-9,
        "three quarters of a box, got {got}"
    );
    let lo = fixture::in_space(&framed)
        .points()
        .map(|(_, p)| p.to_array()[0])
        .fold(f64::INFINITY, f64::min);
    assert!(
        (lo - 2.0).abs() < 1e-9,
        "the second member, from x = 2: {lo}"
    );
}

/// A row of three of a unit box placed in the world, two apart along
/// `axis`, each member split by the world plane a quarter up, the binder
/// yielding both halves and the product set to `half`. The document, its
/// evaluation and the row's index.
fn world_product(
    axis: TargetAxis,
    half: SplitHalf,
) -> (ProfileDoc, editor_core::Evaluation<f64>, VarId) {
    let doc = ProfileDoc::empty_derived("binder-split-halves-product", Tol::witness());
    let (doc, the_box) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, placed) = fixture::in_world(
        doc,
        the_box,
        &editor_core::test_support::shift([0.0, 0.0, 0.0]),
    );
    let (doc, k, row) = fixture::row(doc, placed, ("k", 3), axis, 2.0);
    let tool = fixture::plane_on(&doc, placed, [0.0, 0.0, 0.25], [0.0, 0.0, 1.0]);
    let target = fixture::member_here(&doc, row.into());
    let (doc, split) = insert(doc, Node::Split { target, tool });
    let doc = fixture::yielded(doc, split);
    let read = doc
        .output(split, half.port())
        .expect("a split defines a port per half");
    let doc = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(Operand::Var(read)),
            },
            Tol::witness(),
        )
        .expect("a yielded half is a family of bodies in the world")
        .doc;
    let ev = fixture::run(&doc, &Default::default());
    (doc, ev, k)
}

/// **The product of a yielded half is that half of every member**, as a
/// reader of it reads it: a world product set to the upper halves is
/// three bodies of three quarters each, each named at its member's
/// place.
///
/// *Breaks if* the gather reads the family of splits as no value and
/// refuses, reads one member's half for the family, or names the halves
/// other than per member.
#[test]
fn the_product_of_a_yielded_half_is_that_half_of_every_member() {
    let (doc, ev, _) = world_product(TargetAxis::X, SplitHalf::Above);
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness())
        .unwrap_or_else(|e| panic!("the product of the yielded half gathers: {e}"));
    let body = product.body.clone().into_body();
    assert_eq!(body.solids().count(), 3, "one half-body per member");
    let got = volume(&body);
    assert!(
        (got - 3.0 * 0.75).abs() < 1e-9,
        "three halves of three quarters each, got {got}"
    );
    let mut places: Vec<String> = product
        .names
        .iter()
        .filter_map(|(name, _)| {
            let said = format!("{name:?}");
            let at = said.find("Member")?;
            Some(
                said[at..]
                    .split(" of")
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect();
    places.sort();
    places.dedup();
    assert_eq!(
        places.len(),
        3,
        "every name is a member's, one place per member: {places:?}"
    );
}

/// **A yielded half one member of which is empty is the product of the
/// others' halves** (Ev, PR 7938, 2026-12-02: an empty member contributes
/// no body): a row stacked along z above the plane a quarter up leaves
/// the lower half of members 1 and 2 empty, so the product of the lower
/// halves is member 0's alone, a quarter of the box, named at its own
/// place `k = 0`.
///
/// *Breaks if* the gather refuses an empty member's half, or shifts a
/// later member into an empty member's place.
#[test]
fn a_yielded_half_with_an_empty_member_is_the_product_of_the_others() {
    let (doc, ev, k) = world_product(TargetAxis::Z, SplitHalf::Below);
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness())
        .unwrap_or_else(|e| panic!("an empty member's half contributes nothing: {e}"));
    let body = product.body.clone().into_body();
    assert_eq!(body.solids().count(), 1, "member 0's lower half alone");
    let got = volume(&body);
    assert!((got - 0.25).abs() < 1e-9, "a quarter of the box, got {got}");
    let places: std::collections::BTreeSet<Vec<(VarId, u32)>> = product
        .names
        .iter()
        .filter_map(|(name, _)| match name.path.as_slice() {
            [editor_core::RoleSeg::Member { at, .. }] => Some(at.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        places,
        std::collections::BTreeSet::from([vec![(k, 0)]]),
        "every member name is member 0's, at its own place"
    );
}

/// **A union of a yielded half one member of which is empty is the union
/// of the others' halves** (∅ is the identity of `∪`, `docs/DESIGN.md`
/// `[topology.conventions]`): a row stacked along z above the plane a
/// quarter up leaves the lower half of members 1 and 2 empty, so the
/// union over the lower halves is member 0's, a quarter of the box, as
/// the product of the same halves is.
///
/// *Breaks if* a reader of a yielded half refuses an empty member's half,
/// or reads another member into its place.
#[test]
fn a_union_of_a_yielded_half_with_an_empty_member_is_the_union_of_the_others() {
    let (doc, [_, below], _) = split_each_along(TargetAxis::Z);
    let (doc, union) = union_of(doc, below);
    let ev = fixture::run(&doc, &Default::default());
    let body = match ev.value(union).map(|v| v.payload.one_body()) {
        Some(Some(Some(body))) => body.body().clone(),
        _ => panic!("the union is a body: {:?}", ev.stand(union)),
    };
    assert_eq!(body.solids().count(), 1, "member 0's lower half alone");
    let got = volume(&body);
    assert!((got - 0.25).abs() < 1e-9, "a quarter of the box, got {got}");
}

/// **One member's half answers its own table from outside the binder**:
/// `member_table(below, [0])`, the lower half of member 0 of a split of
/// each member, is that half's own names, as a selection of `below[0]`
/// reads them.
///
/// *Breaks if* a member read of a yielded half finds no table because
/// the family of splits is no one value, or reads the split's other
/// half.
#[test]
fn one_members_yielded_half_answers_its_own_table() {
    let (doc, [above, below]) = split_each();
    let ev = fixture::run(&doc, &Default::default());
    for (read, half) in [(above, "above"), (below, "below")] {
        let (var, place, table) = editor_core::member_table(&ev, read, &[1])
            .unwrap_or_else(|| panic!("the {half} half of member 1 has its own table"));
        assert_eq!(var, read, "{half}: the yield read");
        assert_eq!(place, 1, "{half}: member 1's place");
        assert!(table.iter().count() > 0, "{half}: the half's names");
    }
}

/// **`below[0]` reads member 0's lower half whatever another member's
/// half is**: a row stacked along z above the plane a quarter up leaves
/// the lower half of members 1 and 2 empty, and member 0's lower half,
/// a quarter of a box, is read alone.
///
/// *Breaks if* a member read of a yielded half gathers every member's
/// half and so refuses at another member's empty one.
#[test]
fn a_members_yielded_half_reads_whatever_another_members_half_is() {
    let (doc, [_, below], _) = split_each_along(TargetAxis::Z);
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![BodyRead::indexed(
                Operand::Var(below),
                vec![editor_core::Formula::count(0)],
            )]),
        },
    );
    let ev = fixture::run(&doc, &Default::default());
    let body = match ev.usable(union) {
        Ok(v) => v.payload.output_body(0).expect("one body").body().clone(),
        other => panic!("member 0's lower half is read alone: {other:?}"),
    };
    let got = volume(&body);
    assert!((got - 0.25).abs() < 1e-9, "a quarter of a box, got {got}");
}

/// **A leaf's keys read every node that evaluated, a family of splits
/// among them**: a numeric leaf replay (`eval::replay_leaf`) keys each
/// node whose result has a content key, a value's or a family's, as the
/// drive's certified leaf does (`drive::LeafResults::node_keys`) — the
/// split of each member included, though it is no one value. Red if the
/// replay keys only nodes with one value.
#[test]
fn a_leafs_keys_read_a_family_of_splits() {
    let (doc, [above, _]) = split_each();
    let split = doc.operation_of(above).expect("the halves are the split's");
    let keys = editor_core::test_support::leaf_keys(&doc, Tol::witness());
    let keyed: Vec<RecipeNodeId> = keys.iter().map(|&(id, _)| id).collect();
    assert!(
        keyed.contains(&split),
        "the family of splits is keyed: {keyed:?}"
    );
    let ev = fixture::run(&doc, &Default::default());
    let evaluated: Vec<RecipeNodeId> = ev
        .order
        .iter()
        .copied()
        .filter(|&id| ev.stand(id).is_ok())
        .collect();
    assert_eq!(keyed, evaluated, "every node that evaluated, in order");
}

/// The extent along `z` of `body`'s vertices.
fn z_range(body: &topo::Body<f64>) -> (f64, f64) {
    body.vertices()
        .filter_map(|(v, _)| topo::readback::vertex_point(body, v).ok())
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.z), hi.max(p.z))
        })
}

/// The one body `node` evaluated to at output `port`.
fn body_at(ev: &editor_core::Evaluation<f64>, node: RecipeNodeId, port: u32) -> topo::Body<f64> {
    match ev.usable(node) {
        Ok(v) => v
            .payload
            .output_body(port)
            .expect("a body at the port")
            .body()
            .clone(),
        other => panic!("{node:?} evaluated to one value: {other:?}"),
    }
}

/// **A mirror of one member's upper half across its lower half's cap
/// mirrors the upper half**: `mirror(above[0], plane(below[0].Cap(Start)))`
/// over a yielded family of splits (the box `z` 0..1, cut at 0.25), its
/// plane `z = 0`, is the upper half reflected, `z` −1..−0.25. Before each
/// read was projected alone, the two reads of one family of splits shared
/// one map and the mirror read the lower half for its body, `z`
/// −0.25..0: a wrong body, built silently (the class of PR 4618's M1).
#[test]
fn a_mirror_of_one_members_upper_half_across_its_lower_halfs_cap_is_the_upper_half() {
    use editor_core::{CapEnd, Formula};
    let (doc, [above, below], _, the_box) = split_each_of(TargetAxis::X);
    let at0 = || vec![Formula::count(0)];
    let plane = fixture::plane(Operand::select(
        BodyRead::indexed(below, at0()),
        vec![fixture::fname(
            the_box,
            editor_core::test_support::cap_role(
                &doc,
                the_box,
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    ));
    let (doc, mirror) = insert(
        doc,
        Node::Mirror {
            body: BodyRead::indexed(above, at0()),
            plane: editor_core::pose::RoleRead::plain(plane),
        },
    );
    let ev = fixture::run(&doc, &Default::default());
    let (lo, hi) = z_range(&body_at(&ev, mirror, 0));
    assert!(
        (lo + 1.0).abs() < 1e-9 && (hi + 0.25).abs() < 1e-9,
        "the upper half mirrored, z -1..-0.25: z {lo}..{hi}"
    );
}

/// **A split of one member's upper half by its lower half's cap is the
/// upper half**: `split(above[0], plane(below[0].Cap(Start)))`, the plane
/// `z = 0` below all of it, facing down, leaves the upper half whole on
/// the plane's `Below` side, `z` 0.25..1, and nothing on its `Above`. Red if the two reads of one family of
/// splits share one map and the split reads the lower half, `z` 0..0.25.
#[test]
fn a_split_of_one_members_upper_half_by_its_lower_halfs_cap_is_the_upper_half() {
    use editor_core::{CapEnd, Formula};
    let (doc, [above, below], _, the_box) = split_each_of(TargetAxis::X);
    let at0 = || vec![Formula::count(0)];
    let plane = fixture::plane(Operand::select(
        BodyRead::indexed(below, at0()),
        vec![fixture::fname(
            the_box,
            editor_core::test_support::cap_role(
                &doc,
                the_box,
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    ));
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: BodyRead::indexed(above, at0()),
            tool: editor_core::pose::RoleRead::plain(plane),
        },
    );
    let ev = fixture::run(&doc, &Default::default());
    // The cap's plane faces out of the box, down `z`: the whole upper half
    // lies on its `Below` side, and its `Above` side holds nothing.
    let Ok(value) = ev.usable(split) else {
        panic!("the split evaluated: {:?}", ev.stand(split))
    };
    assert!(
        value
            .payload
            .output_body(u32::from(SplitHalf::Above.port()))
            .is_err(),
        "nothing of the upper half is above its own cap's plane"
    );
    let (lo, hi) = z_range(&body_at(&ev, split, u32::from(SplitHalf::Below.port())));
    assert!(
        (lo - 0.25).abs() < 1e-9 && (hi - 1.0).abs() < 1e-9,
        "the upper half whole on one side of the plane, z 0.25..1: z {lo}..{hi}"
    );
}

/// **A datum mated to two members of one family of splits evaluates**:
/// its frame's `z` along the axis `above[0]`'s end cap and a wall of
/// `above[1]` meet in, one mate reading both members, the datum in the
/// box's space. It builds or refuses typed.
///
/// A floor, not a pin of `wire::run_op`'s `per_operand` entry for a
/// datum: a datum's two reads of one family are both inside one
/// constructed pose here, which no map projects, and the door admits no
/// datum with two mates reading two members directly (its `on` is its
/// `xy`, `z` or origin, and any two of those mates fix one equation
/// twice). See the comment at `per_operand`.
#[test]
fn a_datum_mated_to_two_members_of_one_family_of_splits_evaluates() {
    use editor_core::pose::{PoseRole, RoleRead};
    use editor_core::{CapEnd, Coord, Formula, RoleSeg};
    let (doc, [above, _], _, the_box) = split_each_of(TargetAxis::X);
    let space = doc
        .output(the_box, 1)
        .expect("an extrude defines its space");
    let (doc, datum) = insert(
        doc,
        Node::datum(Operand::Var(space), editor_core::stand().bundle()),
    );
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    let face_of = |member: i64, name: editor_core::StableName| {
        fixture::plane(Operand::select(
            BodyRead::indexed(above, vec![Formula::count(member)]),
            vec![name],
        ))
    };
    // A wall of member 1's upper half, by its own name there: a
    // fragment of the box's wall the split cut.
    let ev = fixture::run(&doc, &Default::default());
    let (_, _, own_table) =
        editor_core::member_table(&ev, above, &[1]).expect("member 1's upper half");
    let wall = own_table
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| {
            name.kind == editor_core::EntityKind::Face
                && matches!(name.path.as_slice(), [RoleSeg::SplitFragment { .. }])
        })
        .expect("a wall of the box, cut by the split");
    // One mate reading both members: the datum's `z` along the axis
    // `above[0]`'s end cap and a wall of `above[1]` meet in.
    let meet = Operand::Pose(Box::new(editor_core::pose::PoseDef::Cut {
        pose: RoleRead::plain(face_of(
            0,
            fixture::fname(
                the_box,
                editor_core::test_support::cap_role(
                    &doc,
                    the_box,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                ),
            ),
        )),
        by: RoleRead::plain(face_of(1, wall)),
    }));
    let mates = vec![editor_core::Mate {
        on: RoleRead::through(Operand::Var(own), PoseRole::Z),
        to: RoleRead::through(meet, PoseRole::Line),
        sensed: Some(editor_core::Sensed::new(editor_core::MateSense::Same)),
    }];
    let placed = editor_core::Placed::of(&doc, mates, Vec::<(Coord<Operand>, Formula)>::new());
    let (doc, _) = fixture::write_bundle(doc, datum, placed.bundle());
    let ev = fixture::run(&doc, &Default::default());
    assert!(
        matches!(
            ev.usable(datum),
            Ok(_) | Err(editor_core::NodeStanding::Failed { .. })
        ),
        "the datum builds or refuses typed: {:?}",
        ev.stand(datum)
    );
}

/// A resolver answering every reference with one part document.
#[derive(Debug)]
struct OnePart(ProfileDoc);

impl editor_core::PartResolver for OnePart {
    fn resolve(
        &self,
        _doc_ref: &editor_core::DocRef,
        _tol: Tol,
    ) -> Result<ProfileDoc, editor_core::ResolveFailure> {
        Ok(self.0.clone())
    }
}

/// **An instance mated to two members of one family of splits
/// evaluates**: a unit cube part, instanced in the box's space, puts a
/// corner on a corner of `above[0]` and a wall's normal along a wall's of
/// `above[1]` (a ball and a direction, the one pair of mates the door
/// admits together). Each mate reads one member directly, two members of
/// one family. An instance's mates are evaluated off the results as they
/// stand, so its reads are projected into no map (`wire::run_op`'s
/// `per_operand`), and it builds. Red if the two members' reads share
/// one map, where the kernel's `unreachable!` (two bodies of one
/// operation) is reached.
#[test]
fn an_instance_mated_to_two_members_of_one_family_of_splits_evaluates() {
    use editor_core::pose::{PoseRole, RoleRead};
    use editor_core::{EntityKind, Formula, RoleSeg, StableName};
    let tol = Tol::witness();
    // The part: a unit cube, placed in its world.
    let part = ProfileDoc::empty(editor_core::DocumentId::derive("split-halves-part"), tol);
    let (part, cube) = block(part, (0.0, 1.0), (0.0, 1.0), 1.0);
    let part = fixture::place(part, cube).0;
    let doc_ref = editor_core::DocRef {
        id: part.id(),
        pin: editor_core::content_pin(&part, tol).expect("the pin computes"),
    };
    let opts = editor_core::EvalOptions {
        resolver: Some(std::sync::Arc::new(OnePart(part))),
        ..editor_core::EvalOptions::default()
    };

    let (doc, [above, _], _, the_box) = split_each_of(TargetAxis::X);
    let space = doc
        .output(the_box, 1)
        .expect("an extrude defines its space");
    let (doc, instance) = insert(
        doc,
        Node::instantiate_part(doc_ref, Operand::Var(space), editor_core::stand().bundle()),
    );
    let ev = fixture::run(&doc, &opts);
    let of_kind = |table: &editor_core::NameTable, kind: EntityKind| -> Vec<StableName> {
        table
            .iter()
            .map(|(name, _)| name.clone())
            .filter(|name| name.kind == kind)
            .collect()
    };
    let instance_table = fixture::table(&ev, instance);
    let (_, _, member_0) =
        editor_core::member_table(&ev, above, &[0]).expect("member 0's upper half");
    let (_, _, member_1) =
        editor_core::member_table(&ev, above, &[1]).expect("member 1's upper half");
    let first = |names: Vec<StableName>, what: &str| {
        names.into_iter().next().unwrap_or_else(|| panic!("{what}"))
    };
    let instance_vertex = first(of_kind(instance_table, EntityKind::Vertex), "a cube corner");
    let instance_wall = first(
        of_kind(instance_table, EntityKind::Face)
            .into_iter()
            .filter(|name| {
                matches!(
                    crate::fixture::unmarked(name).path.last(),
                    Some(RoleSeg::Lateral(_))
                )
            })
            .collect(),
        "a wall of the cube",
    );
    let member_vertex = first(
        of_kind(member_0, EntityKind::Vertex),
        "a corner of member 0",
    );
    let member_wall = first(
        of_kind(member_1, EntityKind::Face)
            .into_iter()
            .filter(|name| matches!(name.path.as_slice(), [RoleSeg::SplitFragment { .. }]))
            .collect(),
        "a wall of the box, cut by the split",
    );

    let member = |at: i64, name: StableName| {
        Operand::select(
            BodyRead::indexed(above, vec![Formula::count(at)]),
            vec![name],
        )
    };
    let own = |name: StableName| Operand::select(Operand::output(instance, 0), vec![name]);
    let normal = |face: Operand| RoleRead::through(fixture::plane(face), PoseRole::Normal);
    // A ball and a direction, the one pair of mates that meet
    // transversely: a corner of the cube on a corner of member 0, and a
    // wall's normal along a wall's of member 1.
    let mates = vec![
        editor_core::Mate {
            on: fixture::point_of(own(instance_vertex)).into(),
            to: fixture::point_of(member(0, member_vertex)).into(),
            sensed: None,
        },
        editor_core::Mate {
            on: normal(own(instance_wall)),
            to: normal(member(1, member_wall)),
            sensed: Some(editor_core::Sensed::new(editor_core::MateSense::Same)),
        },
    ];
    let placed = editor_core::Placed::of(
        &doc,
        mates,
        Vec::<(editor_core::Coord<Operand>, Formula)>::new(),
    );
    let (doc, _) = fixture::write_bundle(doc, instance, placed.bundle());
    let ev = fixture::run(&doc, &opts);
    assert!(
        ev.usable(instance).is_ok(),
        "the instance builds: {:?}",
        ev.stand(instance)
    );
}

/// **A family of splits answers a body address**, as the picks and the
/// picture ask it: `(split, 2·member + port)` is that member's half, drawn
/// with its own shape and picked by its own names; and an empty half has
/// no address and shifts no other's. A row along x holds both halves of
/// all three, and one stacked along z above the plane the upper half of
/// each and the lower half of the first.
///
/// *Breaks if* the family of splits draws nothing, if two halves share an
/// address, or if a half is picked by another's names.
#[test]
fn a_family_of_splits_draws_and_picks_each_half() {
    let tol = Tol::witness();
    let cases = [
        (TargetAxis::X, vec![0, 1, 2, 3, 4, 5]),
        (TargetAxis::Z, vec![0, 1, 2, 4]),
    ];
    for (axis, held) in cases {
        let (doc, halves, k) = split_each_along(axis);
        let split = doc.operation_of(halves[0]).expect("the split");
        let ev = fixture::run(&doc, &Default::default());
        let picks = editor_core::NodePick::build_all(&ev, split, 1e-3, tol)
            .unwrap_or_else(|e| panic!("{axis:?}: each half is drawn: {e}"));
        let bodies: Vec<u32> = picks.iter().map(editor_core::NodePick::body).collect();
        assert_eq!(bodies, held, "{axis:?}: the halves held, in order");
        let each = |of: &[u32]| editor_core::NodePick::build_each(&ev, split, of, 1e-3, tol);
        let named = each(&[0, 1, 2, 3, 4, 5]).expect("an empty half is passed over");
        let named: Vec<u32> = named.iter().map(editor_core::NodePick::body).collect();
        assert_eq!(named, held, "{axis:?}: the halves named");
        assert!(
            matches!(
                each(&[1, 6]),
                Err(editor_core::NodePickError::NoSuchBody { body: 6, .. })
            ),
            "{axis:?}: there is no fourth member"
        );
        for pick in &picks {
            let what = format!("{axis:?}: body {}", pick.body());
            let (member, half) = SplitHalf::of_member_body(pick.body());
            assert_eq!(half.member_body(member), pick.body(), "{what}: an inverse");
            let (var, at) = ev.body_read_of(split, pick.body()).expect("a read");
            assert_eq!(
                (var, at),
                (halves[usize::from(half.port())], member),
                "{what}"
            );
            let framed = ev.read_body(var, at).expect("it stands").expect("a body");
            let points: Vec<[f64; 3]> = fixture::in_space(framed)
                .points()
                .map(|(_, p)| p.to_array())
                .collect();
            let least = |i: usize| points.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
            let most = |i: usize| {
                points
                    .iter()
                    .map(|p| p[i])
                    .fold(f64::NEG_INFINITY, f64::max)
            };
            let step = 2.0 * f64::from(member);
            let want = match (axis, half) {
                (TargetAxis::X, SplitHalf::Above) => [step, 0.25, 1.0],
                (TargetAxis::X, SplitHalf::Below) => [step, 0.0, 0.25],
                (_, SplitHalf::Above) => [0.0, if member == 0 { 0.25 } else { step }, step + 1.0],
                (_, SplitHalf::Below) => [0.0, 0.0, 0.25],
            };
            for (got, want) in [least(0), least(2), most(2)].into_iter().zip(want) {
                assert!((got - want).abs() < 1e-9, "{what}: {got}, not {want}");
            }
            let names = pick.patch_names(&ev).expect("the names are read");
            assert_eq!(names.len(), 6, "{what}: a box");
            for name in names {
                let name = name.unwrap_or_else(|e| panic!("{what}: each face is named: {e}"));
                assert!(
                    matches!(name.path.as_slice(),
                        [editor_core::RoleSeg::Member { at, .. }] if *at == vec![(k, member)]),
                    "{what}: named in its own member: {name:?}"
                );
                assert!(
                    ev.table(var).expect("a table").lookup(&name).is_some(),
                    "{what}"
                );
            }
        }
    }
}

/// **A clearance refuses a face of another half by the half it is on**: a
/// selection of member 1's upper half given a face of member 2's says body
/// 4 of the split, the index a selection of that half is made by.
///
/// *Breaks if* the refusal says the member's place in its port's family.
#[test]
fn a_clearance_names_another_members_half_by_its_index() {
    use editor_core::clearance::{
        ClearanceBound, ClearanceRefusal, ClearanceVerdict, FaceScope, Selection, SelectionRefusal,
    };
    let (doc, halves) = split_each();
    let split = doc.operation_of(halves[0]).expect("the split");
    let ev = fixture::run(&doc, &Default::default());
    let other = SplitHalf::Above.member_body(2);
    let elsewhere = ev
        .table(halves[0])
        .expect("the upper halves are named")
        .iter()
        .find_map(|(name, entry)| match entry {
            editor_core::names::Entry::Unique(ent)
                if name.kind == editor_core::EntityKind::Face && ent.body == 2 =>
            {
                Some(name.clone())
            }
            _ => None,
        })
        .expect("member 2's faces are named");
    let scope = Selection {
        at: split,
        body: SplitHalf::Above.member_body(1),
        faces: FaceScope::Named(vec![elsewhere.clone()]),
    };
    let report = fixture::dials_clearance(
        &doc,
        &editor_core::analysis::ParamBox::from_axes(Default::default()),
        &scope,
        &Selection::body_of(split),
        ClearanceBound::at_least(0.1),
        Tol::witness(),
    );
    let ClearanceVerdict::Refused(ClearanceRefusal::Selection(refusal)) = report.verdict() else {
        panic!("a selection refusal: {:?}", report.verdict());
    };
    let named = SelectionRefusal::OtherBody {
        name: Box::new(elsewhere),
        body: other,
    };
    assert_eq!(*refusal, named);
}

/// **A name of one half is read, painted and lost on that half's own
/// body**: every face of every half resolves to `2·member + port`, a
/// colour put on it is held there and nowhere else, and one gone with its
/// member was last seen there.
///
/// *Breaks if* a reader adds the port to the member, so that one half
/// answers for another.
#[test]
fn a_half_is_resolved_and_painted_at_its_own_body() {
    use editor_core::appearance::{Attr, AttrKind, Rgba8};
    use editor_core::{Resolution, RunCtx};
    let (doc, halves, k) = split_each_along(TargetAxis::X);
    let split = doc.operation_of(halves[0]).expect("the split");
    let ev = fixture::run(&doc, &Default::default());
    let mut painted = doc.clone();
    let mut lost = Vec::new();
    for (half, var) in [SplitHalf::Above, SplitHalf::Below].into_iter().zip(halves) {
        let faces: Vec<_> = (ev.table(var).expect("named").iter())
            .filter(|(name, _)| name.kind == editor_core::EntityKind::Face)
            .filter_map(|(name, entry)| match entry {
                editor_core::names::Entry::Unique(ent) => Some((name.clone(), ent.body)),
                editor_core::names::Entry::Tied(_) => None,
            })
            .collect();
        assert_eq!(faces.len(), 18, "six for each member");
        for member in 0..3 {
            let mut of_it = faces.iter().filter(|(_, at)| *at == member);
            let on = half.member_body(member);
            for (name, _) in of_it.clone() {
                let ctx = RunCtx {
                    doc: &doc,
                    eval: &ev,
                };
                match editor_core::resolve(ctx, var, name).expect("a body's read") {
                    Resolution::Resolved(found) => {
                        assert_eq!((found.node, found.entity.body), (split, on), "{name:?}");
                    }
                    other => panic!("{name:?}: {other:?}"),
                }
            }
            let (name, _) = of_it.next().expect("a face");
            let colour = u8::try_from(on).expect("one of six");
            painted = fixture::step(
                painted,
                editor_core::DocEdit::SetAppearance {
                    body: var,
                    name: name.clone(),
                    attr: Attr::Color(Rgba8::opaque(colour, 0, 0)),
                },
            )
            .0;
            if member == 2 {
                lost.push((var, name.clone(), on));
            }
        }
    }
    let shown = fixture::run(&painted, &Default::default());
    assert!(shown.appearance.is_lossless());
    let on: Vec<(u32, Option<Attr>)> = (shown.appearance.resolved.get(&split))
        .expect("the split is painted")
        .iter()
        .map(|(ent, attrs)| (ent.body, attrs.get(&AttrKind::Color).cloned()))
        .collect();
    let want: Vec<_> = (0..6u8)
        .map(|body| {
            (
                u32::from(body),
                Some(Attr::Color(Rgba8::opaque(body, 0, 0))),
            )
        })
        .collect();
    assert_eq!(on, want, "each colour on the half it was put on");

    let fewer = fixture::recount(doc.clone(), k, editor_core::Formula::count(2));
    let after = fixture::run(&fewer, &Default::default());
    for (var, name, on) in lost {
        let new = RunCtx {
            doc: &fewer,
            eval: &after,
        };
        let prior = RunCtx {
            doc: &doc,
            eval: &ev,
        };
        let found =
            editor_core::resolve::resolve_with_prior(new, prior, var, &name).expect("a read");
        let said = format!("{found:?}");
        let Resolution::Failed(failure) = found else {
            panic!("{said}");
        };
        let editor_core::ResolveError::Vanished {
            last_good: Some(last),
            ..
        } = failure.error
        else {
            panic!("{said}");
        };
        assert_eq!(last.patch.entity.body, on, "{name:?}: where it was last");
    }
}
