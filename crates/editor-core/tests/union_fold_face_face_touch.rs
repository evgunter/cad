//! **A union's fold step records the face–face touch of a given
//! tangency** (`crates/topo/README.md` C7, D1): a rod resting on a
//! plate's side face along a ruling through both faces' interiors, its
//! vertices off the ruling. The union judges the rod and the plate
//! pairwise and hands the fold step that joins them that tangency with
//! the line it was decided along; the step places the line against its
//! own pieces' faces and records the face–face touch, citing the pass's
//! tangency row.
//!
//! The rows, each in several member orders:
//! - a block apart from both;
//! - a block resting flush on the plate's face beside the line, and one
//!   crossing that face, folded in before the rod, so the step reads
//!   the line against a piece of the plate's face;
//! - a slab crossing plate and rod obliquely, before or after the rod;
//! - a neighbour flush with the plate along x, 296 long, whose face
//!   merges with the plate's before the rod is folded, the rod leaning
//!   a tenth of ε rad toward the face: tangent within the band at the pass's
//!   extent, not at the merged face's, which the step must not re-read.
//! - a rod whose carrier's origin stands 300 or 3000 behind the touch,
//!   leaning a tenth of ε: the step must place the pass's own line, not
//!   one rebuilt from the carrier;
//! - two flush plates whose faces merge, the rod touching only the
//!   second: the merged face is named after the first, so the record
//!   cites the pass's row through lineage alone;
//! - one plate 300 long, no merge, the rod leaning up to ε/3.4: the
//!   door reads the pair over the faces' meet and glues it;
//! - a rod 300 long leaning ε/150 on a plate 4 wide or 300 long: the
//!   door reads the touch where both faces are;
//! - a disc 3e-5 thick on the plate, joined directly or through a fold
//!   step: the census confirms the touch over the faces' meet.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, failure, run};
use crate::fixture::{self, against, axes_at, insert, len, slid, union_over};
use editor_core::{
    BooleanValue, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, ValuePayload,
};
use geom::SurfaceKind;
use geom_core::Tol;

/// A rod of radius 0.5 about `(cx, 2.5)` on its own xy, `length` up its
/// own z: a construction.
fn upright_rod(doc: ProfileDoc, cx: f64, length: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::circle_split(cx, 2.5, 0.5, 2, 0.0)
                    .expect("a finite circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(length),
            slide: editor_core::straight(),
        },
    )
}

/// A rod of radius 0.5 about (0, 2.5) from z = 0 to 1, the plate's
/// height, its rim vertices at (±0.5, 2.5): tangent to the plate's
/// y = 2 face along x = 0, its cap circles touching the plate's top and
/// bottom edges at the line's ends. Its copy stands in `plate`'s space.
fn rod(doc: ProfileDoc, plate: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    leaning_rod(doc, plate, 0.0)
}

/// [`rod`], its copy turned by `lean` about x, so its axis leans toward
/// the plate's face.
fn leaning_rod(doc: ProfileDoc, plate: RecipeNodeId, lean: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, body) = upright_rod(doc, 0.0, 1.0);
    against(
        doc,
        plate,
        body,
        &axes_at(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, lean.cos(), lean.sin()],
        ),
    )
}

/// The slab 0.2 thick across the line: `corners` on its own xy,
/// extruded 0.2, its copy standing in `plate`'s space at `origin` with
/// its own y along (0, 0.8, 0.6).
fn slab(
    doc: ProfileDoc,
    plate: RecipeNodeId,
    origin: [f64; 3],
    corners: Vec<(f64, f64)>,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, prof) = insert(doc, Node::Profile(fixture::desc(vec![corners])));
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: prof.into(),
            distance: len(0.2),
            slide: editor_core::straight(),
        },
    );
    against(
        doc,
        plate,
        body,
        &axes_at(origin, [1.0, 0.0, 0.0], [0.0, 0.8, 0.6]),
    )
}

const PI: f64 = core::f64::consts::PI;

/// The plate (−2..2)² × (0..1), and its document.
fn plate() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("fold-ff", Tol::witness());
    block(doc, (-2.0, 2.0), (-2.0, 2.0), 1.0)
}

/// Asserts the union of `members` answers with `solids` solids of
/// `volume`, and carries `records` face–face records, each a face of
/// the plate and a piece of the rod's wall, each citing the pass's one
/// tangency row: a row of the node's own list, decided by the tangency
/// witness between a face of `plate`'s read and a face of `rod`'s.
#[allow(clippy::too_many_arguments)]
fn touches(
    doc: &ProfileDoc,
    what: &str,
    members: &[RecipeNodeId],
    (plate, rod): (RecipeNodeId, RecipeNodeId),
    solids: usize,
    volume: f64,
    records: usize,
) {
    let (doc, u) = union_over(doc.clone(), members);
    let ev = run(&doc);
    if let Some(e) = failure(&ev, u) {
        panic!("{what}: refused: {e:?}");
    }
    let Some(value) = ev.value(u) else {
        let failed: Vec<_> = members.iter().filter_map(|&m| failure(&ev, m)).collect();
        panic!("{what}: the union did not evaluate; a member refused: {failed:?}");
    };
    let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
        panic!("{what}: not a boolean body");
    };
    let contacts = &value.contacts();
    assert_eq!(body.body().solids().count(), solids, "{what}: solids");
    let v = topo::test_support::pinned_volume(
        "the measured body",
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(body.body()),
            Tol::witness(),
        ),
        Tol::witness(),
    )
    .volume;
    assert!(
        (v - volume).abs() < 1e-9,
        "{what}: volume {v}, want {volume}"
    );
    let kind = |f: topo::FaceKey| body.body().face_surface(f).unwrap().kind();
    let ff: Vec<_> = contacts
        .rows()
        .iter()
        .filter_map(|c| match c.record.kind() {
            topo::ContactKind::FaceFace(x, y) => Some((x, y, c.cites.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        ff.len(),
        records,
        "{what}: the face–face records of the plate's face and the rod's wall: {ff:?}"
    );
    let reads = [doc.output(plate, 0).unwrap(), doc.output(rod, 0).unwrap()];
    for (x, y, cites) in &ff {
        let mut kinds = [kind(*x), kind(*y)];
        kinds.sort_by_key(|k| *k != SurfaceKind::Plane);
        assert_eq!(
            kinds,
            [SurfaceKind::Plane, SurfaceKind::Cylinder],
            "{what}: a face–face record's faces"
        );
        let cited: Vec<_> = cites.iter().collect();
        assert_eq!(
            cited.len(),
            1,
            "{what}: one decision backs the touch: {cited:?}"
        );
        let topo::Backing::Decided(row) = cited[0] else {
            panic!("{what}: the touch cites a carried record: {cited:?}");
        };
        let row = &value.coincidences[row as usize];
        assert_eq!(
            (row.relation, row.site),
            (
                topo::Relation::SurfaceTangent,
                topo::DecisionSite::TangentWitness
            ),
            "{what}: the cited row is a tangency: {row:?}"
        );
        let mut inputs: Vec<_> = row
            .cells
            .iter()
            .map(|c| match c {
                editor_core::coincide::NamedCell::Entity { input, .. } => *input,
                other => panic!("{what}: a cited cell off the members: {other:?}"),
            })
            .collect();
        inputs.sort();
        let mut want = reads.to_vec();
        want.sort();
        assert_eq!(
            inputs, want,
            "{what}: the cited row is the pass's, in the members' reads"
        );
    }
}

/// The plate's volume and the rod's.
const PLATE_AND_ROD: f64 = 16.0 + PI / 4.0;

#[test]
fn a_fold_step_records_a_given_tangency_through_both_interiors_in_every_order() {
    let (doc, plate) = plate();
    let (doc, rod) = rod(doc, plate);
    let (doc, apart) = block_on(doc, plate, (5.0, 6.0), (5.0, 6.0), 0.0, 1.0);
    for (what, members) in [
        ("plate, rod, block", [plate, rod, apart]),
        ("block, plate, rod", [apart, plate, rod]),
        ("rod, block, plate", [rod, apart, plate]),
    ] {
        touches(
            &doc,
            what,
            &members,
            (plate, rod),
            3,
            PLATE_AND_ROD + 1.0,
            1,
        );
    }
}

/// A block flush on the plate's y = 2 face beside the line (x 1..1.8),
/// and one crossing it (x 1..1.5, through the plate's height): folded
/// in before the rod, the step reads the line against a piece of the
/// plate's face; after it, the record is carried onto one.
#[test]
fn a_piece_of_the_plates_face_still_holds_the_line() {
    let (doc, plate) = plate();
    let (doc, rod) = rod(doc, plate);
    let (doc, flush) = block_on(doc, plate, (1.0, 1.8), (2.0, 2.6), 0.0, 1.0);
    let (doc, across) = block_on(doc, plate, (1.0, 1.5), (1.5, 2.5), -0.5, 2.0);
    let flush_v = PLATE_AND_ROD + 0.8 * 0.6;
    let across_v = PLATE_AND_ROD + 0.5 * 2.0 - 0.5 * 0.5;
    for (what, members, volume) in [
        ("plate, flush, rod", vec![plate, flush, rod], flush_v),
        ("flush, plate, rod", vec![flush, plate, rod], flush_v),
        ("rod, flush, plate", vec![rod, flush, plate], flush_v),
        ("plate, across, rod", vec![plate, across, rod], across_v),
        ("across, plate, rod", vec![across, plate, rod], across_v),
        ("across, rod, plate", vec![across, rod, plate], across_v),
        ("rod, plate, across", vec![rod, plate, across], across_v),
    ] {
        touches(&doc, what, &members, (plate, rod), 2, volume, 1);
    }
}

/// A slab 0.2 thick crossing the plate and the rod obliquely over the
/// line's upper part, folded in after the rod (the record carried onto
/// the pieces) or before it (the step places the line against them).
/// The slab cuts the rod's wall in two along the line and leaves the
/// plate's face one face around it: both pieces of the wall touch it,
/// two records in every order.
#[test]
fn a_slab_across_the_line_leaves_the_touch_on_its_pieces() {
    let (doc, plate) = plate();
    let (doc, rod) = rod(doc, plate);
    let (doc, slab) = slab(
        doc,
        plate,
        [-1.0, 2.0, 0.7],
        vec![(0.0, -1.0), (2.0, -1.0), (2.0, 1.5), (0.0, 1.5)],
    );
    // 16 + π/4 + 1, less the slab's overlaps with the plate (2 · 0.215)
    // and with the rod (0.036332617555440, by quadrature of its
    // piecewise-quadratic cross-section).
    let closed = 17.319_065_545_842;
    for (what, members) in [
        ("plate, rod, slab", [plate, rod, slab]),
        ("rod, slab, plate", [rod, slab, plate]),
        ("slab, rod, plate", [slab, rod, plate]),
    ] {
        let v = volume_holds(&doc, what, &members, closed);
        touches(&doc, what, &members, (plate, rod), 1, v, 2);
    }
}

/// A rod leaning a tenth of ε rad toward the plate's face, tangent within the
/// band over the pair's own extent, and a neighbour (2..300) × (−2..2)
/// × (0..1) whose y = 2 face merges with the plate's before the rod is
/// folded. Read again over the merged face's extent the carriers decide
/// otherwise; the step places the pass's line and decides nothing of
/// them, so the union answers as the pair does. Folded after the rod,
/// the neighbour merges the record's face, and the record lands on the
/// merged face by lineage.
#[test]
fn a_merged_face_far_longer_than_the_pair_holds_the_pass_s_line() {
    let (doc, plate) = plate();
    let (doc, rod) = leaning_rod(doc, plate, 0.1 * Tol::witness().eps());
    let (doc, long) = block_on(doc, plate, (2.0, 300.0), (-2.0, 2.0), 0.0, 1.0);
    for (what, members) in [
        ("plate, long, rod", [plate, long, rod]),
        ("long, plate, rod", [long, plate, rod]),
        ("rod, plate, long", [rod, plate, long]),
        ("plate, rod, long", [plate, rod, long]),
    ] {
        touches(
            &doc,
            what,
            &members,
            (plate, rod),
            2,
            1192.0 + PLATE_AND_ROD,
            1,
        );
    }
}

/// A rod of radius 0.5 about (0, 2.5), turned by `lean` about x,
/// occupying stations 0..1 along its axis, whose cylinder carrier's
/// origin stands `back` behind station 0: extruded from station −`back`
/// to 1 in its own coordinates, the part below station 0 cut away by a
/// block slid down its own z, and the result's copy standing in
/// `plate`'s space with station 0 on the plate's xy.
fn far_origin_rod(
    doc: ProfileDoc,
    plate: RecipeNodeId,
    lean: f64,
    back: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (s, c) = (lean.sin(), lean.cos());
    let (doc, long) = upright_rod(doc, 0.0, back + 1.0);
    let (doc, tool_profile) = insert(
        doc,
        Node::Profile(fixture::desc(vec![vec![
            (-10.0, -10.0),
            (10.0, -10.0),
            (10.0, 10.0),
            (-10.0, 10.0),
        ]])),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude {
            profile: tool_profile.into(),
            distance: len(back + 5.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, tool) = slid(doc, long, tool, [0.0, 0.0, -5.0]);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: long.into(),
            tool: tool.into(),
        },
    );
    against(
        doc,
        plate,
        cut,
        &axes_at([0.0, back * s, -back * c], [1.0, 0.0, 0.0], [0.0, c, s]),
    )
}

/// The rod's carrier origin 300 and 900 behind the touch, leaning a
/// tenth of ε: a line rebuilt from the carrier's origin would stand
/// tens of ε off the plate's face at the touch. Every order carries the
/// pair's one record.
#[test]
fn a_carrier_whose_origin_stands_far_off_hands_on_the_pass_s_line() {
    let eps = Tol::witness().eps();
    let lean = 0.1 * eps;
    // The far row stays in the session box, which admits no coordinate
    // past 1 km (`[tolerance.units]`); 900 behind, the lean still puts a
    // line rebuilt from the origin 90 ε off the face.
    let far = 900.0;
    for back in [300.0, far] {
        let (doc, plate) = plate();
        let (doc, rod) = far_origin_rod(doc, plate, lean, back);
        let (doc, apart) = block_on(doc, plate, (5.0, 6.0), (5.0, 6.0), 0.0, 1.0);
        for (order, members) in [
            ("plate, rod, block", [plate, rod, apart]),
            ("block, plate, rod", [apart, plate, rod]),
            ("rod, block, plate", [rod, apart, plate]),
            ("plate, block, rod", [plate, apart, rod]),
        ] {
            let what = format!("back {back}: {order}");
            touches(
                &doc,
                &what,
                &members,
                (plate, rod),
                3,
                PLATE_AND_ROD + 1.0,
                1,
            );
        }
    }
}

/// Two flush plates, x −2..0 and 0..2, whose y = 2 faces merge, and the
/// rod about (0.25, 2.5), touching the second plate's face only.
#[test]
fn a_merged_face_cites_the_verdict_of_the_member_face_it_holds() {
    let doc = ProfileDoc::empty_derived("fold-ff-merged", Tol::witness());
    let (doc, first) = block(doc, (-2.0, 0.0), (-2.0, 2.0), 1.0);
    let (doc, second) = block_on(doc, first, (0.0, 2.0), (-2.0, 2.0), 0.0, 1.0);
    let (doc, rod) = upright_rod(doc, 0.25, 1.0);
    let (doc, rod) = slid(doc, first, rod, [0.0; 3]);
    for (order, members) in [
        ("first, second, rod", [first, second, rod]),
        ("second, first, rod", [second, first, rod]),
        ("first, rod, second", [first, rod, second]),
    ] {
        touches(&doc, order, &members, (second, rod), 2, PLATE_AND_ROD, 1);
    }
}

/// The slab of [`a_slab_across_the_line_leaves_the_touch_on_its_pieces`]
/// run across the plate's whole width (x −3..3): it cuts the plate's
/// face in two as well, so each piece of the face touches only the
/// piece of the wall on its side of the slab, and the cross pairs of
/// pieces, whose extents along the line are disjoint, are no touch.
/// The orders folding the slab into the plate before the rod refuse
/// `CurvedPierceUnsupported`, as on main.
#[test]
fn a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side() {
    let (doc, plate) = plate();
    let (doc, rod) = rod(doc, plate);
    let (doc, slab) = slab(
        doc,
        plate,
        [-3.0, 2.0, 0.7],
        vec![(0.0, -1.0), (6.0, -1.0), (6.0, 1.5), (0.0, 1.5)],
    );
    // 16 + π/4 + 3, less the slab's overlaps with the plate (4 · 0.215)
    // and with the rod (as the narrower slab's).
    let closed = 18.889_065_545_842;
    for (what, members) in [
        ("plate, rod, slab", [plate, rod, slab]),
        ("rod, slab, plate", [rod, slab, plate]),
        ("slab, rod, plate", [slab, rod, plate]),
    ] {
        let v = volume_holds(&doc, what, &members, closed);
        touches(&doc, what, &members, (plate, rod), 1, v, 2);
    }
}

/// **Every face, edge and vertex has one name in every order.** A level slab
/// across the line, narrower than the plate and wider: the edge that gains a
/// vertex where the rod's section touches the plate's is two pieces, and each
/// is named as the orders name it that never divide it so.
#[test]
fn a_slab_across_the_line_names_alike_in_every_order() {
    use crate::emit_union_borders::{names_modulo, one_table};
    for (what, x) in [("narrow", (-1.0, 1.0)), ("wide", (-3.0, 3.0))] {
        let (doc, plate) = plate();
        let (doc, rod) = rod(doc, plate);
        let (doc, slab) = block_on(doc, plate, x, (1.0, 3.5), 0.3, 0.3);
        let orders = [
            [plate, rod, slab],
            [rod, plate, slab],
            [plate, slab, rod],
            [slab, plate, rod],
            [rod, slab, plate],
            [slab, rod, plate],
        ];
        let tables = orders.map(|members| {
            let (doc, u) = union_over(doc.clone(), &members);
            let ev = run(&doc);
            assert!(
                failure(&ev, u).is_none(),
                "{what}, {members:?}: {:?}",
                failure(&ev, u)
            );
            names_modulo(&ev, u)
        });
        one_table(what, &orders, &tables);
    }
}

/// **A circle that gets its vertex at a touch keeps its name.** Two balls that
/// touch at a point of a leaned slab's top: each ball's section is one circle,
/// whose vertex the touch takes over from the one the step put there. The
/// union names alike with the balls folded in either order.
#[test]
fn two_balls_that_touch_on_a_slab_name_alike_in_either_order() {
    use crate::emit_union_borders::{names_modulo, one_table};
    let doc = ProfileDoc::empty_derived("fold-ff-balls", Tol::witness());
    let (doc, slab) = block(doc, (-1.6, 1.6), (-1.5, 1.7), 0.2);
    let (sin, cos) = f64::sin_cos(0.3);
    let (seam_sin, seam_cos) = f64::sin_cos(0.1);
    // The ball about `y` along a line leaned from the slab's top, through the
    // middle of it. Its poles lie along x and its seams near level, so that
    // the top cuts it in a circle that crosses neither.
    let placed = |doc, r: f64, y: f64| {
        let (doc, ball) = crate::emit_sphere_cut_in_cap::ball(doc, r, 0.0);
        against(
            doc,
            slab,
            editor_core::Operand::output(ball, 0),
            &axes_at(
                [0.0, y * cos, 0.2 - y * sin],
                [0.0, seam_cos, seam_sin],
                [1.0, 0.0, 0.0],
            ),
        )
    };
    let (doc, near) = placed(doc, 0.4, -0.4);
    let (doc, far) = placed(doc, 0.5, 0.5);
    let orders = [[near, far, slab], [far, near, slab]];
    let tables = orders.map(|members| {
        let (doc, u) = union_over(doc.clone(), &members);
        let ev = run(&doc);
        assert!(
            failure(&ev, u).is_none(),
            "{members:?}: {:?}",
            failure(&ev, u)
        );
        names_modulo(&ev, u)
    });
    one_table("two balls and a slab", &orders, &tables);
}

/// **The union of `members` holds the volume `closed`**, asked as the
/// comparison (`[tolerance.measure]`): a [`topo::Settle::Contains`] of
/// `closed` within `2·ε` over the body's area, twice what a move of its
/// faces by less than ε changes, settled true. Answers
/// the volume [`topo::test_support::pinned_volume`] reads, for
/// [`touches`].
fn volume_holds(doc: &ProfileDoc, what: &str, members: &[RecipeNodeId], closed: f64) -> f64 {
    let (d, u) = union_over(doc.clone(), members);
    let ev = run(&d);
    if let Some(e) = failure(&ev, u) {
        panic!("{what}: refused: {e:?}");
    }
    let body = topo::test_support::finished(
        "the measured body",
        topo::Body::clone(&(crate::corpus::body_of(&ev, u))),
        Tol::witness(),
    );
    let read = topo::test_support::pinned_volume("the measured body", &body, Tol::witness());
    let within = 2.0 * Tol::witness().eps() * read.surface_area;
    let near = topo::Settle::Contains {
        lo: closed - within,
        hi: closed + within,
        name: geom_core::test_support::StandIn::Reading.erased(),
    };
    let asked = topo::mass_properties(
        &body,
        Tol::witness(),
        near.within(topo::test_support::pinned_budget()),
    )
    .unwrap_or_else(|e| panic!("{what}: the volume's nearness is not decided: {e}"));
    assert_eq!(
        asked.stop,
        topo::Stop::Settled(topo::SettleVerdict::Holds(true)),
        "{what}: the volume is not certified within {within:e} of {closed}: {asked:?}"
    );
    read.volume
}

/// **A document's cut refuses the cusp edges it does not build.** A
/// pocket of radius 0.5 about (0, 1.5), half the plate's height, tangent
/// to the plate's y = 2 face from inside: the crescents between the
/// pocket's wall and that face are material, which owes two cusp edges
/// and no record (D1 tier 3), and the node refuses on that one pair as
/// missing them. Red where the cut hands the pair to its finish as a
/// contact, or evaluates.
#[test]
fn a_cut_whose_crescent_is_material_refuses_its_missing_cusp_edges_at_the_node() {
    let (doc, plate) = plate();
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::circle_split(0.0, 1.5, 0.5, 2, 0.0)
                    .expect("a finite circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, pocket) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.5),
            slide: editor_core::straight(),
        },
    );
    let (doc, pocket) = against(
        doc,
        plate,
        pocket,
        &axes_at([0.0, 0.0, 0.25], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    );
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: plate.into(),
            tool: pocket.into(),
        },
    );
    let ev = run(&doc);
    let refused = failure(&ev, cut).expect("the cut refuses");
    let text = format!("{refused:?}");
    assert!(
        text.contains("ResultInvalid")
            && text.matches("CuspEdgesMissing").count() == 1
            && !text.contains("ContactContradicted"),
        "the cut refuses on its one pair missing its cusp edges: {text}"
    );
}

/// **A tangency recorded over a merged face confirms where it lies,
/// and the union names tier 3′** (`[topology.tiers]`). The leaning rod
/// on the plate alone, and with the 298-long neighbour merged into the
/// plate's face: the census reads the two carriers where both faces
/// can meet, a ball about their covers' meet's box centre out to the
/// nearer face's far point, which the neighbour does not lengthen, so the tangency it confirms over the pair's own extent
/// it confirms over the merged face too. Red where the carriers are read
/// across the merged face's whole length: there the rod's lean reads as
/// a definite tilt and the record is contradicted.
#[test]
fn a_tangency_recorded_over_a_merged_face_confirms_at_tier_3_prime() {
    let (doc, plate) = plate();
    let (doc, rod) = leaning_rod(doc, plate, 0.1 * Tol::witness().eps());
    let (doc, long) = block_on(doc, plate, (2.0, 300.0), (-2.0, 2.0), 0.0, 1.0);
    for (what, members, bar) in [
        ("plate, rod", vec![plate, rod], topo::Bar::Tier3Prime),
        (
            "plate, long, rod",
            vec![plate, long, rod],
            topo::Bar::Tier3Prime,
        ),
        (
            "rod, plate, long",
            vec![rod, plate, long],
            topo::Bar::Tier3Prime,
        ),
    ] {
        let (doc, u) = union_over(doc.clone(), &members);
        let ev = run(&doc);
        if let Some(e) = failure(&ev, u) {
            panic!("{what}: refused: {e:?}");
        }
        let value = ev.value(u).expect("the union evaluated");
        let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
            panic!("{what}: not a boolean body");
        };
        let finished = body
            .holding()
            .finished(Tol::witness())
            .unwrap_or_else(|e| panic!("{what}: a union's body is finished: {e:?}"));
        assert_eq!(finished.bar(), bar, "{what}");
    }
}

/// **The glue door reads a touch over the two faces' meet**
/// (`crates/topo/README.md`, tier 3′): one plate 300 long along x, with
/// no merge, and the rod leaning toward its y = 2 face. Across the ball
/// holding both faces whole the lean is levered over the plate's length
/// and reads a tilt from about ε/300; across what both faces share it
/// is levered over the rod's own reach, so the door glues it, and the
/// union mints the touch and confirms it at rest, through ε/3.4. Past
/// that the rod's cap edges against the plate's, which no tangency
/// verdict covers, are in band, and the union refuses typed. Red where
/// the door reads the pair across the union: there ε/150 refuses.
#[test]
fn a_rod_leaning_on_one_long_plate_is_glued_over_the_faces_meet() {
    let eps = Tol::witness().eps();
    let long_plate = |lean: f64| {
        let doc = ProfileDoc::empty_derived("fold-ff", Tol::witness());
        let (doc, plate) = block(doc, (-2.0, 298.0), (-2.0, 2.0), 1.0);
        let (doc, rod) = leaning_rod(doc, plate, lean);
        (doc, plate, rod)
    };
    for (what, lean) in [("ε/150", eps / 150.0), ("ε/3.4", eps / 3.4)] {
        let (doc, plate, rod) = long_plate(lean);
        touches(
            &doc,
            what,
            &[plate, rod],
            (plate, rod),
            2,
            1200.0 + PI / 4.0,
            1,
        );
        confirmed_at_tier_3_prime(doc, what, &[plate, rod]);
    }
    let (doc, plate, rod) = long_plate(eps / 2.4);
    let (doc, u) = union_over(doc, &[plate, rod]);
    let ev = run(&doc);
    let refused = failure(&ev, u);
    assert!(
        matches!(
            refused,
            Some(editor_core::NodeErrorKind::Boolean { error, .. })
                if matches!(
                    error.escalated(),
                    Some((
                        topo::BooleanDecision::Coincidence(
                            topo::Coincide::VertexOnFace | topo::Coincide::EdgeOnPlane,
                            _,
                        ),
                        _
                    ))
                )
        ),
        "ε/2.4: the cap edges in band refuse typed: {refused:?}"
    );
}

/// The union of `members` is finished at `Bar::Tier3Prime`: the census
/// read every record it holds and confirmed each.
fn confirmed_at_tier_3_prime(doc: ProfileDoc, what: &str, members: &[RecipeNodeId]) {
    let (doc, u) = union_over(doc, members);
    let ev = run(&doc);
    let value = ev.value(u).expect("the union evaluated");
    let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
        panic!("{what}: not a boolean body");
    };
    let finished = body
        .holding()
        .finished(Tol::witness())
        .unwrap_or_else(|e| panic!("{what}: a union's body is finished: {e:?}"));
    assert_eq!(finished.bar(), topo::Bar::Tier3Prime, "{what}");
}

/// A rod 300 long, radius 0.5, about (0, 2.5) from z = 0, turned by
/// `lean` about x toward the plate's y = 2 face: [`leaning_rod`] three
/// hundred times its length.
fn tall_rod(doc: ProfileDoc, plate: RecipeNodeId, lean: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, body) = upright_rod(doc, 0.0, 300.0);
    against(
        doc,
        plate,
        body,
        &axes_at(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, lean.cos(), lean.sin()],
        ),
    )
}

/// **The touch is read over the meet however long either face runs**
/// (`crates/topo/README.md`, tier 3′): a rod 300 long leaning ε/150 on a
/// plate 4 wide, and on one 300 long, touching along the plate's height.
/// The glue door's table reads the touch where both faces' extents along
/// the line meet, not across the rod's whole length, where only the rod
/// is: red there, refusing `Escalated(Coincidence(Contact))` on the gap
/// 150 up the rod. The carriers are levered across the box both faces
/// share, not out to the nearer face's far point, which two faces 300
/// long reach at their length: red there, refusing on the tangent locus.
///
/// On the plate 4 wide the glue door reads the rod's bottom cap one
/// carrier with the plate's bottom face and moves it onto that record,
/// `z = 0`, off which the cap's vertices stand `2.5·lean`, the lean over
/// their reach from the turn's axis. A plane face reads its flux through
/// its record (`[geom-brep.face-anchored.plane]`), so the union's volume
/// is a third of that stand-off times the cap's area over the two
/// bodies' closed forms: `4.4e-9` at ε 1e-6, inside the stand-off times
/// the area that the coincidence leaves open. Across a plate 300 long
/// the two planes part past the band, and the cap keeps its own record.
#[test]
fn a_tall_rod_leaning_on_a_plate_is_read_where_both_faces_are() {
    let eps = Tol::witness().eps();
    let lean = eps / 150.0;
    let cap_area = 0.25 * PI;
    for (what, xs, plate_volume, cap_off_its_record) in [
        ("a plate 4 wide", (-2.0, 2.0), 16.0, 2.5 * lean),
        ("a plate 300 long", (-2.0, 298.0), 1200.0, 0.0),
    ] {
        let doc = ProfileDoc::empty_derived("fold-ff", Tol::witness());
        let (doc, plate) = block(doc, xs, (-2.0, 2.0), 1.0);
        let (doc, rod) = tall_rod(doc, plate, lean);
        touches(
            &doc,
            what,
            &[plate, rod],
            (plate, rod),
            2,
            plate_volume + 75.0 * PI + cap_off_its_record * cap_area / 3.0,
            1,
        );
        confirmed_at_tier_3_prime(doc, what, &[plate, rod]);
    }
}

/// **A record is confirmed at rest over the faces' meet, whatever route
/// it took there** (`crates/topo/README.md`, tier 3′): a disc of radius
/// 0.5 and height 3e-5 on the plate's y = 2 face, touching it along a
/// ruling 3e-5 long, its seams off the ruling. The plane and the wall
/// part across the half-metre both share, so the census reads the
/// touch's second order over that meet, as the glue door decided it.
/// Joined directly, and handed to a fold step past a block apart from
/// both, the union mints the record and confirms it. Red where the
/// census levers at the ruling's own length: there the second order is
/// in band and the union refuses `Census(Touch)`.
#[test]
fn a_disc_on_the_plate_is_confirmed_at_rest_over_the_faces_meet() {
    let h = 3e-5;
    let (doc, plate) = plate();
    let (doc, disc) = upright_rod(doc, 0.0, h);
    let (doc, disc) = against(
        doc,
        plate,
        disc,
        &axes_at([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    );
    let (doc, apart) = block_on(doc, plate, (10.0, 11.0), (10.0, 11.0), 0.0, 1.0);
    for (what, members, solids, volume) in [
        ("plate, disc", vec![plate, disc], 2, 16.0 + PI * 0.25 * h),
        (
            "plate, block, disc",
            vec![plate, apart, disc],
            3,
            17.0 + PI * 0.25 * h,
        ),
        (
            "disc, block, plate",
            vec![disc, apart, plate],
            3,
            17.0 + PI * 0.25 * h,
        ),
    ] {
        touches(&doc, what, &members, (plate, disc), solids, volume, 1);
        confirmed_at_tier_3_prime(doc.clone(), what, &members);
    }
}

/// **Two rods touching along a ruling build at every seam phase**
/// (`crates/topo/README.md`, tier 3′;
/// the closed row `heldrecords/two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase`).
/// Rods of radius 0.5 about (0, 2.5) and (1, 2.5), each profile split in
/// two at its own phase, so its seams lie at that phase and half a turn
/// on. At phase 0 every half-wall of either rod ends on the ruling at
/// (0.5, 2.5), and the pair of half-walls on opposite sides of it meets
/// only on the line: their shared run off it is Zero, so no second order
/// is read and the pair holds its tangency on the first order. The pairs
/// whose half-walls run beside each other lever the second order at that
/// run, a quarter turn of either wall, wherever it is read: at the glue
/// door, at rest and at the sectors. So the union is the two solids at
/// every phase, as the pose is one exact external tangency, the second
/// rod 1 tall or 3e-5, whose strip along the ruling is no arm of the
/// sagitta across it. Each phase confirms at tier 3′ the face–face
/// records its half-walls' runs make, at every ε row: at 1e-6 the 3e-5
/// strip is thirty ε long.
#[test]
fn two_rods_touching_along_a_ruling_build_at_every_seam_phase() {
    // Pinned red since SECTARMS's PR 10478: the short rod's union is refused as
    // a kernel fault at the default ε and at 1e-6
    // (`work/sectarms/two-rods-touching-along-a-ruling-one-very-short-refuse-as-a-kernel-fault-since-pr-10478.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[geom_core::tolerance::DEFAULT_EPS, 1e-6],
        "two rods touching along a ruling build at every seam phase",
        &[
            "seam phases (0, 0)",
            "odd number of surviving crossing records at a vertex pair",
        ],
        two_rods_touching_along_a_ruling_build_at_every_seam_phase_row,
    );
}

/// The row [`two_rods_touching_along_a_ruling_build_at_every_seam_phase`] runs, under its pin.
fn two_rods_touching_along_a_ruling_build_at_every_seam_phase_row() {
    use core::f64::consts::FRAC_PI_2;
    let band = geom_core::Band::linear(Tol::witness()).expect("the witness band");
    // `(h, phases, face–face records)`: a touch through both walls'
    // interiors is a face–face record only where neither rod's seam lies
    // on the ruling.
    let cases = [
        (1.0, (0.0, 0.0), 0),
        (1.0, (0.0, FRAC_PI_2), 0),
        (1.0, (FRAC_PI_2, FRAC_PI_2), 1),
        (3e-5, (0.0, 0.0), 0),
        (3e-5, (0.0, FRAC_PI_2), 0),
        (3e-5, (FRAC_PI_2, 0.0), 0),
        (3e-5, (FRAC_PI_2, FRAC_PI_2), 1),
    ];
    for (h, (pa, pb), records) in cases {
        let what = format!("h {h}, seam phases ({pa}, {pb})");
        let doc = ProfileDoc::empty_derived("seamed-rods", Tol::witness());
        let rod_at = |doc: ProfileDoc, cx: f64, phase: f64, length: f64| {
            let (doc, profile) = insert(
                doc,
                Node::Profile(ProfileProgram {
                    loops: vec![
                        LoopProgram::circle_split(cx, 2.5, 0.5, 2, phase)
                            .expect("a finite circle")
                            .into(),
                    ],
                    ids: Vec::new(),
                    on: None,
                }),
            );
            insert(
                doc,
                Node::Extrude {
                    profile: profile.into(),
                    distance: len(length),
                    slide: editor_core::straight(),
                },
            )
        };
        let (doc, a) = rod_at(doc, 0.0, pa, 1.0);
        let (doc, b) = rod_at(doc, 1.0, pb, h);
        let (doc, b) = against(
            doc,
            a,
            b,
            &axes_at([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        );
        let (doc, u) = union_over(doc, &[a, b]);
        let ev = run(&doc);
        let eps = band.zero();
        if let Some(e) = failure(&ev, u) {
            panic!("{what}: at ε {eps} refused: {e:?}");
        }
        let value = ev
            .value(u)
            .unwrap_or_else(|| panic!("{what}: a member refused"));
        let ff = value
            .contacts()
            .rows()
            .iter()
            .filter(|c| matches!(c.record.kind(), topo::ContactKind::FaceFace(..)))
            .count();
        assert_eq!(ff, records, "{what}: the face–face records");
        let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
            panic!("{what}: not a boolean body");
        };
        assert_eq!(body.body().solids().count(), 2, "{what}: two solids");
        let bar = body
            .holding()
            .finished(Tol::witness())
            .unwrap_or_else(|e| panic!("{what}: the union's body is finished: {e:?}"))
            .bar();
        assert_eq!(bar, topo::Bar::Tier3Prime, "{what}: the census confirms");
        let finished = topo::test_support::finished(
            "the rods' union",
            topo::Body::clone(body.body()),
            Tol::witness(),
        );
        let v =
            topo::test_support::pinned_volume("the rods' union", &finished, Tol::witness()).volume;
        let want = PI / 4.0 * (1.0 + h);
        assert!((v - want).abs() < 1e-9, "{what}: volume {v}, want {want}");
    }
}
