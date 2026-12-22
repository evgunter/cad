//! **What the picture and the row show of a focused mate's seats**:
//! each seat's entity lit on its body, the row's words cut to the seat
//! and a swatch, and the vertices an empty point seat could take, drawn
//! and picked from further off.

use super::*;
use crate::marks::{EdgeLane, PairRole};
use crate::session::Hovered;
use crate::test_support::{CLEARANCE_HEIGHT, CLEARANCE_SIDE, STEP_GAP, two_blocks_apart};
use pncad::document::VarKind;

/// Where the right block starts, along x.
const RIGHT: f64 = CLEARANCE_SIDE + STEP_GAP;

/// The left block's top corner nearest the right one.
const LEFT_CORNER: [f64; 3] = [CLEARANCE_SIDE, 0.0, CLEARANCE_HEIGHT];

/// The right block's top corner furthest from the left one.
const RIGHT_CORNER: [f64; 3] = [RIGHT + CLEARANCE_SIDE, 0.0, CLEARANCE_HEIGHT];

/// The right block's top corner nearest the left one: on the outline of
/// the drawn body, so half of what is round it is empty.
const OUTLINE_CORNER: [f64; 3] = [RIGHT, 0.0, CLEARANCE_HEIGHT];

/// The middle of the right block's top front edge.
const RIGHT_FRONT: [f64; 3] = [RIGHT + CLEARANCE_SIDE / 2.0, 0.0, CLEARANCE_HEIGHT];

/// **The placement editor open on the right block's copy, a fresh mate
/// row of `kind` focused**, over the two blocks side by side.
fn siding(kind: VarKind) -> Driven {
    let (doc, _, [_, copy]) = two_blocks_apart(pncad::tolerance::witness());
    let mut session = crate::session::DocSession::inline(doc, pncad::tolerance::witness());
    session.pump();
    let mut driven = Driven::with_seams(Vec::new(), |app| app.session = session);
    driven.quiet();
    driven.app.tools.open(crate::tools::ToolKind::Place);
    driven.select(Selection::Node(copy));
    editor(&mut driven).add_mate(kind);
    driven.quiet();
    driven
}

fn editor(driven: &mut Driven) -> &mut crate::placement::PlacementEditor {
    driven
        .app
        .tools
        .placement_mut()
        .expect("the placement editor is open")
}

/// Click where `world` is drawn, then settle.
fn click_on(driven: &mut Driven, world: [f64; 3]) {
    let at = window_pos_of(driven, world);
    driven.click_at(at);
    driven.quiet();
}

/// The lanes with a segment end at `world`.
fn lanes_at(driven: &Driven, world: [f64; 3]) -> Vec<EdgeLane> {
    let marks = driven.marks();
    let near = |end: &[f32; 3]| {
        (0..3).all(|axis| (f64::from(end[axis]) - world[axis]).abs() < CLEARANCE_SIDE * 1.0e-4)
    };
    EdgeLane::DRAW_ORDER
        .iter()
        .copied()
        .filter(|&lane| marks.edges().lane(lane).iter().any(near))
        .collect()
}

/// The lanes at `world` with nothing selected, so a mark there is a
/// held pick's and not the click's own.
fn held_at(driven: &mut Driven, world: [f64; 3]) -> Vec<EdgeLane> {
    driven
        .app
        .perform_batch(vec![SessionOp::Select(Selection::None)]);
    driven.quiet();
    lanes_at(driven, world)
}

/// Ten pixels off the right block's `corner`, away from the middle of
/// its top.
fn ten_off(driven: &Driven, corner: [f64; 3]) -> egui::Pos2 {
    let at = window_pos_of(driven, corner);
    let middle = [
        RIGHT + CLEARANCE_SIDE / 2.0,
        CLEARANCE_SIDE / 2.0,
        CLEARANCE_HEIGHT,
    ];
    let inward = window_pos_of(driven, middle) - at;
    at - inward.normalized() * 10.0 / driven.ctx.pixels_per_point()
}

/// **Every seat of a focused frame mate is marked on its body**, its
/// points as well as its axes.
///
/// *Red if* the marks gather a side's first seat alone (the corner is
/// then in the axis's lane only), or light both seats in one role.
#[test]
fn a_frame_mates_point_seat_is_marked_as_its_axis_is() {
    let mut driven = siding(VarKind::Frame);
    click_on(&mut driven, RIGHT_FRONT);
    click_on(&mut driven, RIGHT_CORNER);
    let rows = editor(&mut driven).rows().to_vec();
    let on = rows[0].side(pncad::document::MateSide::On);
    for seat in [
        crate::placement::MateSeat::Axis,
        crate::placement::MateSeat::Point,
    ] {
        assert!(on.pick(seat).is_some(), "the premise: {seat:?} is picked");
    }
    // The front edge's other end is the axis's alone.
    assert_eq!(
        held_at(&mut driven, OUTLINE_CORNER),
        [EdgeLane::PairFirst],
        "the axis's end is in the axis's role"
    );
    assert_eq!(
        held_at(&mut driven, RIGHT_CORNER),
        [EdgeLane::PairFirst, EdgeLane::PairSecond],
        "the corner is in the point's role, over the axis ending on it"
    );
}

/// **A mate the placement already holds lights its seats too**, once
/// its row is focused: every landed mate is loaded again as written.
///
/// *Red if* only a seat picked in this session is marked.
#[test]
fn a_landed_mates_seats_are_marked_when_its_row_is_focused() {
    let mut driven = siding(VarKind::Point);
    click_on(&mut driven, RIGHT_CORNER);
    click_on(&mut driven, LEFT_CORNER);
    driven.settle();
    assert!(
        editor(&mut driven)
            .rows()
            .iter()
            .all(|row| row.loaded().is_some()),
        "the premise: the mate landed"
    );
    editor(&mut driven).focus(0);
    // The mate brought the two corners together at the left one.
    assert!(
        !held_at(&mut driven, LEFT_CORNER).is_empty(),
        "the two corners are marked where they meet"
    );
}

/// **The row says which seat a pick fills, not the pick's whole
/// address**, which its hover says; and an empty seat says what fills
/// it.
///
/// *Red if* the row's text is the address, if nothing says it any more,
/// or if an empty point reads as nothing but empty.
#[test]
fn a_mate_row_does_not_spell_the_address_of_what_it_holds() {
    const ADDRESS: &str = "end rim edge over";
    let mut driven = siding(VarKind::Frame);
    click_on(&mut driven, RIGHT_FRONT);
    driven.select(Selection::None);
    let quiet = driven.quiet();
    let spelled = |painted: &[(String, egui::Rect)]| {
        painted
            .iter()
            .filter(|(run, _)| run.contains(ADDRESS))
            .count()
    };
    assert_eq!(spelled(&quiet), 0, "the address is not in the row");
    let at = |text: &str| {
        quiet
            .iter()
            .filter(|(run, _)| run == text)
            .map(|(_, rect)| *rect)
            .max_by(|a, b| a.top().total_cmp(&b.top()))
            .unwrap_or_else(|| panic!("the row says {text:?}"))
    };
    at("point: pick a corner or the end of an edge");
    // The kind's own button reads `axis` as well, above the row.
    let seat = at("axis");
    let hovered = driven.hovered(seat.center());
    assert_eq!(spelled(&hovered), 1, "the seat's hover says the address");
}

/// **The two faces of a plane mate are lit in one role**, and nothing
/// is lit in the other.
///
/// *Red if* the sides of one seat are marked apart, as two held picks.
#[test]
fn a_plane_mates_two_faces_are_lit_in_one_role() {
    let mut driven = siding(VarKind::Plane);
    // The top and the front of the right block, then of the left one.
    click_on(
        &mut driven,
        [
            RIGHT + CLEARANCE_SIDE / 2.0,
            CLEARANCE_SIDE / 2.0,
            CLEARANCE_HEIGHT,
        ],
    );
    click_on(
        &mut driven,
        [CLEARANCE_SIDE / 2.0, CLEARANCE_SIDE / 2.0, CLEARANCE_HEIGHT],
    );
    driven.settle();
    editor(&mut driven).focus(0);
    let composed = driven.marks();
    let lit = |role: PairRole| {
        let mut ids: Vec<u32> = composed.highlight().pairs[role as usize]
            .iter()
            .copied()
            .filter(|&id| id != crate::pickindex::IdMap::NOTHING)
            .collect();
        ids.dedup();
        ids.len()
    };
    assert_eq!(lit(PairRole::First), 2, "both tops, one role");
    assert_eq!(lit(PairRole::Second), 0);
}

/// **While a point seat is empty, every vertex that could fill it is
/// drawn**, on the side the seat is on.
///
/// *Red if* nothing marks a corner before it is hovered.
#[test]
fn an_empty_point_seats_vertices_are_drawn() {
    let mut driven = siding(VarKind::Point);
    for corner in [LEFT_CORNER, RIGHT_CORNER] {
        assert!(
            !held_at(&mut driven, corner).is_empty(),
            "{corner:?} is drawn while its side's point is empty"
        );
    }
}

/// **A vertex is found from ten pixels off while a point seat is
/// empty, and lights before the click.**
///
/// *Red if* a vertex is only the end of an edge already won within the
/// edge radius.
#[test]
fn a_vertex_is_found_from_further_off_while_a_point_seat_is_empty() {
    let mut driven = siding(VarKind::Point);
    let off = ten_off(&driven, RIGHT_CORNER);
    driven.hovered(off);
    assert!(
        matches!(driven.app.session.hover(), Some(Hovered::Vertex(_))),
        "{:?}",
        driven.app.session.hover()
    );
    assert!(
        lanes_at(&driven, RIGHT_CORNER).contains(&EdgeLane::Hovered),
        "the corner under the cursor is lit"
    );
}

/// **A corner on the body's outline is found with the pointer on it**,
/// where half the pixels round it have no body behind them.
///
/// *Red if* a vertex needs a face or an edge under the cursor first.
#[test]
fn a_corner_on_the_outline_is_found_with_the_pointer_on_it() {
    let mut driven = siding(VarKind::Point);
    let on = window_pos_of(&driven, OUTLINE_CORNER);
    driven.hovered(on);
    assert!(
        matches!(driven.app.session.hover(), Some(Hovered::Vertex(_))),
        "{:?}",
        driven.app.session.hover()
    );
}

/// **Nowhere else**: the same pixel hovers no vertex under a mate that
/// reads no point.
///
/// *Red if* the wide radius is the cursor's under every row.
#[test]
fn a_vertex_is_not_found_from_further_off_under_a_plane_mate() {
    let mut driven = siding(VarKind::Plane);
    let off = ten_off(&driven, RIGHT_CORNER);
    driven.hovered(off);
    assert!(
        !matches!(driven.app.session.hover(), Some(Hovered::Vertex(_))),
        "{:?}",
        driven.app.session.hover()
    );
}

/// **An edge keeps its middle however short it is drawn**: with the two
/// blocks zoomed far out and both seats of a frame empty, the pointer on
/// the middle of an edge hovers the edge, though a corner of it is
/// within the wide radius.
///
/// *Red if* the wide radius is not narrowed on a short edge.
#[test]
fn a_short_edge_keeps_its_middle_while_a_point_seat_is_empty() {
    let mut driven = siding(VarKind::Frame);
    let near = driven.app.camera;
    driven.app.camera = crate::camera::Camera::new(
        near.target(),
        near.distance() * 12.0,
        near.yaw(),
        near.pitch(),
        near.fov_y(),
        CLEARANCE_SIDE * 6.0,
    )
    .expect("a camera backed off inside the zoom band");
    driven.quiet();
    let middle = window_pos_of(&driven, RIGHT_FRONT);
    let corner = window_pos_of(&driven, RIGHT_CORNER);
    let off = f64::from((corner - middle).length() * driven.ctx.pixels_per_point());
    assert!(
        off > crate::pickindex::VERTEX_PICK_RADIUS_PX
            && off < crate::pickindex::SEAT_VERTEX_PICK_RADIUS_PX,
        "the premise: the corner is {off} px off, inside the wide radius alone"
    );
    driven.hovered(middle);
    assert!(
        matches!(driven.app.session.hover(), Some(Hovered::Edge(_))),
        "{:?}",
        driven.app.session.hover()
    );
}

/// **A corner the solid hides is not taken through it.**
///
/// *Red if* an asked-for vertex is weighed by its distance on the
/// picture alone.
#[test]
fn a_hidden_corner_is_not_taken_through_the_solid() {
    let mut driven = siding(VarKind::Point);
    // The far bottom corner of the right block, seen through its top.
    let hidden = [RIGHT, CLEARANCE_SIDE, 0.0];
    let at = window_pos_of(&driven, hidden);
    driven.hovered(at);
    assert!(
        !matches!(driven.app.session.hover(), Some(Hovered::Vertex(_))),
        "{:?}",
        driven.app.session.hover()
    );
}
