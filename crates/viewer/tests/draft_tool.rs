//! **The draft tool** (`viewer::drafttool`, `docs/DRAFT-DESIGN.md`): its
//! picks, the draft that they commit, which way its walls lean, what a
//! refused one lights, and the re-pick of each of its reads.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use common::{ang, body_volume, near, session_insert};
use pncad::document::{Doc, OperandSlot, RecipeNodeId, SlotId};
use pncad::geom_core::Tol;
use viewer::drafttool::{DraftEvent, DraftTool, PickedAs};
use viewer::props;
use viewer::seats::{FaceRole, PlaneRole, Seat, SeatError};
use viewer::session::{DocSession, FaceSelection, PullSense, Selection, SessionOp};
use viewer::tools::{ToolKind, ToolNotice, Tools};

/// The box: 20 mm square, 10 mm tall, centred over the origin.
const SIDE: f64 = 0.02;
const HEIGHT: f64 = 0.01;
/// The angle the rows commit at.
const LEAN: f64 = 0.05;

fn session(tol: Tol) -> DocSession {
    DocSession::inline(Doc::empty_derived("draft-tool", tol), tol)
}

fn block(session: &mut DocSession) -> RecipeNodeId {
    let block = common::xy_box_in(session, [SIDE, SIDE, HEIGHT]);
    session.pump();
    block
}

/// The face under `ray` in the picture as it stands.
fn under(session: &DocSession, ray: &pncad::select::Ray) -> FaceSelection {
    common::displayed_face_at(session, &common::plate_index(session), ray)
}

/// The box's four sides, `+x` first.
fn sides(session: &DocSession) -> [FaceSelection; 4] {
    let mid = HEIGHT / 2.0;
    [
        common::along_x(-1.0, 0.0, mid),
        common::along_x(1.0, 0.0, mid),
        common::along_y(-1.0, 0.0, mid),
        common::along_y(1.0, 0.0, mid),
    ]
    .map(|ray| under(session, &ray))
}

/// Feed `tools` a pick, against the landed run.
fn pick(session: &DocSession, tools: &mut Tools, selection: Selection) -> Vec<ToolNotice> {
    tools.feed_drawn(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        session.landed_pair(),
        &[SessionOp::Select(selection)],
    )
}

/// The draft tool holding `picks`, each taken without a word.
fn holding(session: &DocSession, picks: impl IntoIterator<Item = Selection>) -> Tools {
    let mut tools = Tools::new();
    tools.open(ToolKind::Draft);
    for selection in picks {
        let said = pick(session, &mut tools, selection);
        assert!(said.is_empty(), "{said:?}");
    }
    tools
}

fn draft(tools: &Tools) -> &DraftTool {
    tools.draft().expect("the draft tool is open")
}

/// The volume of the box with its four sides leaned by `angle`, square to
/// `z` at the end that keeps its size: they close in for a positive one.
fn leaned(angle: f64) -> f64 {
    let t = angle.tan();
    HEIGHT * SIDE * SIDE - 2.0 * SIDE * t * HEIGHT.powi(2) + 4.0 / 3.0 * t * t * HEIGHT.powi(3)
}

/// **The first face is the neutral plane and the later ones the walls**,
/// and a second click lets go of either. A wall on another body is
/// declined and what is held stands. Breaks if the order is not what says
/// which is which, or if a neutral plane let go of takes the walls along.
#[test]
fn the_first_face_is_the_neutral_plane_and_later_ones_are_walls() {
    let mut session = session(Tol::witness());
    block(&mut session);
    let floor = under(&session, &common::up_at(0.0, 0.0));
    let [east, west, ..] = sides(&session);
    let other = {
        // Off to the side of nothing the rays above meet: its name is all
        // this row reads.
        let node = common::xy_box_in(&mut session, [SIDE, SIDE, HEIGHT]);
        let mut face = east.clone();
        (face.node, face.name.node) = (node, node);
        face
    };
    let mut tools = holding(&session, []);
    assert_eq!(
        draft(&tools).op(ang(LEAN), None).err(),
        Some(SeatError::NoPlane {
            role: PlaneRole::Neutral
        })
    );
    assert!(pick(&session, &mut tools, Selection::Face(floor.clone())).is_empty());
    assert_eq!(draft(&tools).neutral_face(), Some(&floor));
    assert_eq!(
        draft(&tools).op(ang(LEAN), None).err(),
        Some(SeatError::NoFace {
            role: FaceRole::Drafted
        })
    );
    for wall in [&east, &west] {
        assert!(pick(&session, &mut tools, Selection::Face(wall.clone())).is_empty());
    }
    assert_eq!(
        draft(&tools).walls().faces(),
        [east.name.clone(), west.name.clone()]
    );
    let said = pick(&session, &mut tools, Selection::Face(other));
    assert!(
        matches!(
            &said[..],
            [ToolNotice::Draft(DraftEvent::Walls(
                viewer::facelist::FaceListEvent::OtherTarget {
                    seat: Seat::DraftedBody,
                    ..
                }
            ))]
        ),
        "{said:?}"
    );
    assert!(pick(&session, &mut tools, Selection::Face(east)).is_empty());
    assert!(pick(&session, &mut tools, Selection::Face(floor)).is_empty());
    assert_eq!(draft(&tools).neutral(), None, "a second click lets go");
    assert_eq!(draft(&tools).walls().faces(), [west.name]);
}

/// **From a face of its own body a draft closes in going away from it**,
/// whichever end that is, and a negative angle opens out. The commit is
/// the tool's one edit, selects the draft, and an undo takes it back.
/// Breaks if the pull runs along the face's outward normal, which would
/// widen the part.
#[test]
fn a_draft_from_an_end_face_narrows_away_from_it() {
    let tol = Tol::witness();
    let mut session = session(tol);
    block(&mut session);
    let before = session.committed_doc().clone();
    for end in [common::up_at(0.0, 0.0), common::down_at(0.0, 0.0)] {
        let end = under(&session, &end);
        let picks = core::iter::once(end).chain(sides(&session));
        let tools = holding(&session, picks.map(Selection::Face));
        assert_eq!(draft(&tools).sense(), PullSense::AgainstTheNormal);
        let op = draft(&tools)
            .op(ang(LEAN), session.evaluation())
            .expect("a neutral plane and walls are held");
        assert!(tools.commits_open_tool(&op) && op.selects_what_it_makes());
        let made = session_insert(&mut session, op);
        let volume = body_volume(&mut session, made, tol);
        assert!(near(volume, leaned(LEAN)), "{volume}");
        let edited = session.perform(SessionOp::SetSlot {
            node: made,
            slot: SlotId::DraftAngle,
            value: props::SlotValue::of(pncad::document::Dimension::Angle, -LEAN)
                .expect("an angle"),
        });
        assert!(edited.refusal.is_none(), "{:?}", edited.refusal);
        let volume = body_volume(&mut session, made, tol);
        assert!(near(volume, leaned(-LEAN)), "{volume}");
        for _ in 0..2 {
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
        }
        session.pump();
        assert_eq!(*session.committed_doc(), before, "one undo each");
    }
}

/// **A datum is the neutral plane whenever it is picked**, and its pull
/// runs along its own normal, so the walls close in up `z` off the ground
/// of the box's space. Breaks if a datum's normal is turned round as a face's is.
#[test]
fn a_draft_from_a_datum_narrows_along_its_normal() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let block = block(&mut session);
    let space = session.committed_doc().operand_space(&block.into());
    let datum = session_insert(
        &mut session,
        SessionOp::AddDatum {
            space: space.expect("the box is in a space"),
            seat: None,
        },
    );
    session.pump();
    // A face first, which is the neutral plane till the datum takes its
    // place.
    let [east, ..] = sides(&session);
    let picks = core::iter::once(Selection::Face(east))
        .chain([Selection::Node(datum)])
        .chain(sides(&session).map(Selection::Face));
    let tools = holding(&session, picks);
    assert_eq!(draft(&tools).sense(), PullSense::AlongTheNormal);
    assert_eq!(draft(&tools).walls().faces().len(), 4);
    let op = draft(&tools)
        .op(ang(LEAN), session.evaluation())
        .expect("a neutral plane and walls are held");
    let made = session_insert(&mut session, op);
    let volume = body_volume(&mut session, made, tol);
    assert!(near(volume, leaned(LEAN)), "{volume}");
    crate::re_pick_holds_its_read::assert_opens_on_what_it_reads(
        &session,
        &["faces", "plane", "pull"],
    );

    // A second click on it lets go of it, as one on a face does.
    let mut tools = holding(&session, [Selection::Node(datum)]);
    assert!(draft(&tools).neutral().is_some());
    assert!(pick(&session, &mut tools, Selection::Node(datum)).is_empty());
    assert_eq!(draft(&tools).neutral(), None);
}

/// The radius [`rounded`] rounds by.
const ROUND: f64 = 0.004;

/// The box with its edges rounded, the four upright ones or `all` of them:
/// the sides between them stand.
fn rounded(session: &mut DocSession, all: bool) -> RecipeNodeId {
    let block = block(session);
    let wanted = |edge: &pncad::prelude::StableName| {
        all || matches!(edge.path[..], [pncad::select::RoleSeg::LateralEdge(_)])
    };
    let edges = pncad::select::all_edges(session.evaluation().expect("landed"), block);
    let selection: Vec<_> = edges.into_iter().filter(wanted).collect();
    assert_eq!(selection.len(), if all { 12 } else { 4 }, "the premise");
    let fillet = session_insert(
        session,
        SessionOp::AddFillet {
            target: block,
            radius: common::len(ROUND),
            selection,
        },
    );
    session.pump();
    fillet
}

/// The faces of `node` of one kind.
fn of_kind(
    session: &DocSession,
    node: RecipeNodeId,
    kind: pncad::prelude::SurfaceKind,
) -> Vec<FaceSelection> {
    let eval = session.evaluation().expect("landed");
    pncad::select::all_faces(eval, node)
        .into_iter()
        // standing-read: admitted — a test names a face by its kind
        .filter(|name| {
            pncad::select::face_carrier_kind(eval, node, name).is_ok_and(|its| its == kind)
        })
        .map(|name| FaceSelection {
            name,
            node,
            body: 0,
        })
        .collect()
}

/// **The rounds on a box's upright edges are drafted with its walls**: a
/// round is taken as a wall, and each section is the rounded square moved
/// in all round. Breaks if a cylinder is declined at the pick.
#[test]
fn a_rounded_box_is_drafted_with_its_rounds() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = rounded(&mut session, false);
    let floor = under(&session, &common::up_at(0.0, 0.0));
    let rounds = of_kind(&session, body, pncad::prelude::SurfaceKind::Cylinder);
    assert_eq!(rounds.len(), 4, "the premise");
    let picks = core::iter::once(floor).chain(sides(&session)).chain(rounds);
    let tools = holding(&session, picks.map(Selection::Face));
    assert_eq!(draft(&tools).walls().faces().len(), 8);
    let op = draft(&tools)
        .op(ang(LEAN), session.evaluation())
        .expect("a neutral plane and walls are held");
    let made = session_insert(&mut session, op);
    let volume = body_volume(&mut session, made, tol);
    // What the rounds take off the four corners at each height.
    let corners = |z: f64| (4.0 - core::f64::consts::PI) * (ROUND - z * LEAN.tan()).powi(2);
    let off = HEIGHT / 6.0 * (corners(0.0) + 4.0 * corners(HEIGHT / 2.0) + corners(HEIGHT));
    assert!(near(volume, leaned(LEAN) - off), "{volume}");
}

/// **A face that is no plane is declined as the neutral plane, and one
/// that is no plane or cylinder as a wall, by name**, and what is held stands. One taken while nothing was landed is
/// refused at the commit. Breaks if it is taken and only the commit fails,
/// or if that commit then goes through.
#[test]
fn a_curved_face_is_declined() {
    let mut session = session(Tol::witness());
    let body = rounded(&mut session, true);
    let floor = under(&session, &common::up_at(0.0, 0.0));
    let [east, ..] = sides(&session);
    let [round, ball] = [
        pncad::prelude::SurfaceKind::Cylinder,
        pncad::prelude::SurfaceKind::Sphere,
    ]
    .map(|kind| Selection::Face(of_kind(&session, body, kind)[0].clone()));
    for (held, picked, picked_as, why) in [
        (
            None,
            &round,
            PickedAs::Neutral,
            "only a flat face can be the neutral plane",
        ),
        (
            Some(floor),
            &ball,
            PickedAs::Wall,
            "only a flat or a cylindrical wall can be drafted",
        ),
    ] {
        let mut tools = holding(&session, held.map(Selection::Face));
        let count = draft(&tools).count();
        let said = pick(&session, &mut tools, picked.clone());
        let [ToolNotice::Draft(event @ DraftEvent::Curved { picked_as: at, .. })] = &said[..]
        else {
            panic!("{said:?}")
        };
        assert_eq!(*at, picked_as);
        let by = pncad::document::Speaker::of(session.committed_doc());
        let words = pncad::document::Said(event, by).sentence().to_string();
        assert!(
            words.contains(why) && words.contains("is curved"),
            "{words}"
        );
        assert_eq!(draft(&tools).count(), count, "nothing is taken");
    }

    let mut unlanded = DraftTool::default();
    for pick in [round, Selection::Face(east)] {
        assert!(
            unlanded
                .feed(session.committed_doc(), &pick, None)
                .is_none()
        );
    }
    assert_eq!(
        unlanded.op(ang(LEAN), session.evaluation()).err(),
        Some(SeatError::CurvedPlane {
            role: PlaneRole::Neutral
        })
    );
}

/// **With every wall let go of there is no body held and nothing to
/// commit**, in the tool and at the walls' re-pick, and a wall of any body
/// can be picked next. Breaks if an emptied list keeps its body.
#[test]
fn an_emptied_list_of_walls_commits_nothing() {
    let mut session = session(Tol::witness());
    block(&mut session);
    let floor = under(&session, &common::up_at(0.0, 0.0));
    let [east, ..] = sides(&session).map(Selection::Face);
    let no_wall = Some(SeatError::NoFace {
        role: FaceRole::Drafted,
    });
    let mut tools = holding(&session, [Selection::Face(floor), east.clone()]);
    let op = draft(&tools)
        .op(ang(LEAN), session.evaluation())
        .expect("both are held");
    assert!(pick(&session, &mut tools, east.clone()).is_empty());
    assert_eq!(draft(&tools).walls().target(), None);
    assert_eq!(
        draft(&tools).op(ang(LEAN), session.evaluation()).err(),
        no_wall
    );

    let made = session_insert(&mut session, op);
    let mut tools = re_picking(&mut session, made, OperandSlot::Walls);
    assert!(pick(&session, &mut tools, east).is_empty());
    let tool = tools.repick().expect("open");
    assert_eq!(tool.faces().expect("a list").target(), None);
    assert_eq!(
        tool.op(session.committed_doc(), session.evaluation()).err(),
        no_wall
    );
}

/// **What the kernel refuses lights the wall it is about**: a wall beside
/// two rounds, and a lean that would carry a wall past the one across from
/// it. The draft stands in the document, failed, and the lit faces are
/// among them the wall picked. Breaks if a draft's failure has no site.
#[test]
fn a_refused_draft_lights_its_wall() {
    let tol = Tol::witness();
    for steep in [false, true] {
        let mut session = session(tol);
        let body = if steep {
            block(&mut session)
        } else {
            rounded(&mut session, false)
        };
        let floor = under(&session, &common::up_at(0.0, 0.0));
        let [east, ..] = sides(&session);
        assert_eq!(east.node, body, "the premise: the side is the body's");
        let tools = holding(&session, [floor, east.clone()].map(Selection::Face));
        let angle = if steep { 1.4 } else { LEAN };
        let op = draft(&tools)
            .op(ang(angle), session.evaluation())
            .expect("both are held");
        let made = session_insert(&mut session, op);
        session.pump();
        let (doc, run) = session.landed_pair().expect("landed");
        let error = run.node_error(made);
        let Some(pncad::document::NodeErrorKind::Draft { error, .. }) =
            error.map(|error| &error.kind)
        else {
            panic!("{error:?}")
        };
        let why = if steep {
            "SweptPast"
        } else {
            "NeighbourTangent"
        };
        assert!(format!("{error:?}").starts_with(why), "{error:?}");
        let index = common::plate_index(&session);
        let broken = session.broken_sites(&session.requirement_rows());
        let mark = viewer::marks::site(&index, doc, run, &broken, &session.display_view());
        let wall = index.ids_of_target(&east);
        assert!(!wall.is_empty(), "the premise: the wall is drawn");
        assert!(
            wall.iter().all(|id| mark.faces.contains(id)),
            "{error:?}: {mark:?}"
        );
    }
}

/// The re-pick tool open on what `slot` of `node` reads, and the picture
/// standing as it does under it.
fn re_picking(session: &mut DocSession, node: RecipeNodeId, slot: OperandSlot) -> Tools {
    session.pump();
    let mut tools = Tools::new();
    tools.open_repick(
        viewer::combine::RepickTool::aimed(session.committed_doc(), node, slot, session.tol())
            .expect("the slot re-picks")
            .reading(session.committed_doc(), session.evaluation()),
    );
    common::stand_as_the_tool_does(session, &tools);
    tools
}

/// Re-pick `slot` of `node` by clicking what `ray` meets on its input as
/// it stood, the tool open on what the slot reads.
fn re_pick(
    session: &mut DocSession,
    node: RecipeNodeId,
    slot: OperandSlot,
    ray: &pncad::select::Ray,
) {
    let mut tools = re_picking(session, node, slot);
    let face = under(session, ray);
    let said = pick(session, &mut tools, Selection::Face(face));
    assert!(said.is_empty(), "{said:?}");
    let op = tools
        .repick()
        .expect("the re-pick tool is open")
        .op(session.committed_doc(), session.evaluation())
        .expect("a face is held");
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{slot:?}: {:?}", out.refusal);
    assert!(
        matches!(
            &out.committed[..],
            [pncad::document::DocEdit::SetParam { node: on, slot: SlotId::Operand(wrote), .. }]
                if *on == node && *wrote == slot
        ),
        "{:?}",
        out.committed
    );
}

/// **A draft's walls, neutral plane and pull each re-pick**, one write
/// apiece, and open on what the draft reads. Leaning one wall, then
/// two, takes twice as much; the neutral plane and the pull moved to the
/// other end take the same again, once both are moved. Breaks if a pull is
/// written along the face's outward normal, or read back as nothing.
#[test]
fn a_drafts_reads_re_pick() {
    let tol = Tol::witness();
    let mut session = session(tol);
    block(&mut session);
    let floor = under(&session, &common::up_at(0.0, 0.0));
    let [east, ..] = sides(&session);
    let tools = holding(&session, [floor, east].map(Selection::Face));
    let op = draft(&tools)
        .op(ang(LEAN), session.evaluation())
        .expect("both are held");
    let made = session_insert(&mut session, op);
    let whole = SIDE * SIDE * HEIGHT;
    let wedge = SIDE * HEIGHT * HEIGHT * LEAN.tan() / 2.0;
    let volume = body_volume(&mut session, made, tol);
    assert!(near(volume, whole - wedge), "{volume}");
    crate::re_pick_holds_its_read::assert_opens_on_what_it_reads(
        &session,
        &["faces", "plane", "pull"],
    );

    let west = common::along_x(1.0, 0.0, HEIGHT / 2.0);
    re_pick(&mut session, made, OperandSlot::Walls, &west);
    let volume = body_volume(&mut session, made, tol);
    assert!(near(volume, whole - 2.0 * wedge), "{volume}");

    let top = common::down_at(0.0, 0.0);
    // The pull still runs up from the floor, so the walls open downward.
    re_pick(&mut session, made, OperandSlot::Neutral, &top);
    let volume = body_volume(&mut session, made, tol);
    assert!(near(volume, whole + 2.0 * wedge), "{volume}");
    re_pick(&mut session, made, OperandSlot::Pull, &top);
    let volume = body_volume(&mut session, made, tol);
    assert!(near(volume, whole - 2.0 * wedge), "{volume}");
}

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use pncad::document::SlotId;
    use viewer::app::drive::Driver;

    /// **`Flip` leans the walls the other way in one press, and back in
    /// another**: the angle is negated each time. Breaks if
    /// the draft's rows have no such button, or it writes another slot.
    #[test]
    fn flip_negates_a_drafts_angle_and_back() {
        let tol = pncad::tolerance::witness();
        let mut session = super::session(tol);
        super::block(&mut session);
        let floor = super::under(&session, &common::up_at(0.0, 0.0));
        let [east, ..] = super::sides(&session);
        let tools = super::holding(
            &session,
            [floor, east].map(viewer::session::Selection::Face),
        );
        let op = super::draft(&tools)
            .op(common::ang(super::LEAN), session.evaluation())
            .expect("both are held");
        let made = common::session_insert(&mut session, op);
        let doc = session.committed_doc().clone();
        let dir = common::tempdir("draft-flip");
        let file = dir.join("draft.pncad");
        let saved = session.perform(viewer::session::SessionOp::Save(file.clone()));
        assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
        let mut d = Driver::start(dir.join("prefs.toml"), tol).expect("the app starts");
        d.resize(egui::Vec2::new(1280.0, 800.0));
        d.open(&file).expect("opens");
        d.settle().expect("settles");
        let mut press = |label: &str| {
            d.click(label, 0)
                .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
            d.settle().expect("settles");
            d.session().committed_doc().clone()
        };
        press("Fit");
        press("Draft");
        let turned = press("Flip");
        let angle = |of: &pncad::document::Doc<_>| {
            let read = of
                .slot_expansion(made, SlotId::DraftAngle)
                .expect("an angle");
            read.literal_value()
        };
        assert_eq!(angle(&turned), angle(&doc).map(|was| -was));
        assert_eq!(angle(&press("Flip")), angle(&doc), "and back");
    }
}

/// **A deleted body takes the tool's picks with it, said**: the walls and
/// the neutral plane on it both. Breaks if either is carried to a commit.
#[test]
fn a_deleted_body_leaves_the_tool_loudly() {
    let mut session = session(Tol::witness());
    let block = block(&mut session);
    let floor = under(&session, &common::up_at(0.0, 0.0));
    let [east, ..] = sides(&session);
    let mut tools = holding(&session, [floor, east].map(Selection::Face));
    assert!(
        session
            .perform(SessionOp::DeleteNode { node: block })
            .refusal
            .is_none()
    );
    session.pump();
    let said = tools.reconcile(session.committed_doc(), session.landed_pair());
    assert!(
        matches!(
            &said[..],
            [
                ToolNotice::Draft(DraftEvent::Neutral(_)),
                ToolNotice::Draft(DraftEvent::Walls(
                    viewer::facelist::FaceListEvent::TargetLost { faces: 1, .. }
                )),
            ]
        ),
        "{said:?}"
    );
    assert_eq!(draft(&tools).count(), 0);
}

/// Two copies of the box in the world, the second well clear along `x`:
/// the first's sides and floor, then the second and its floor and top.
fn copies(
    session: &mut DocSession,
) -> (
    [FaceSelection; 4],
    FaceSelection,
    RecipeNodeId,
    [FaceSelection; 2],
) {
    let block = block(session);
    let [_, second] = [(); 2].map(|()| {
        let place = common::place_named(session.committed_doc(), block, "bracket");
        common::placed_by(session, place)
    });
    let far = 8.0 * SIDE;
    let slide = common::placed_with(session, second, &common::slides([far, 0.0, 0.0]));
    let slid = session.perform(slide);
    assert!(slid.refusal.is_none(), "{:?}", slid.refusal);
    session.pump();
    let floor = under(session, &common::up_at(0.0, 0.0));
    let theirs =
        [common::up_at(far, 0.0), common::down_at(far, 0.0)].map(|ray| under(session, &ray));
    assert!(theirs.iter().all(|face| face.node == second), "the premise");
    // The second is in the way of a ray from `+x`, so the sides are the
    // block's names on the first.
    let run = session.evaluation().expect("landed");
    let sides: Vec<_> = pncad::select::all_faces(run, floor.node)
        .into_iter()
        .filter(|name| matches!(name.path[..], [pncad::select::RoleSeg::Lateral(_)]))
        .map(|name| FaceSelection {
            name,
            ..floor.clone()
        })
        .collect();
    let sides = <[_; 4]>::try_from(sides).expect("a box has four sides");
    (sides, floor, second, theirs)
}

/// **From a face of another body a draft runs along that face's normal**,
/// and the pull's re-pick opens on that and keeps it. Off a floor whose
/// normal is down the sides close in going down, so they open out going up
/// from it. The pull re-picks onto another body's face or a datum, and runs
/// along that normal, or onto a face of the drafted body, and runs into it;
/// the neutral plane re-picks onto the datum too. Breaks if the re-pick
/// turns the pull it opened on, or refuses one that runs along a normal.
#[test]
fn a_draft_from_another_bodys_face_runs_along_its_normal() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("draft-tool", tol), tol);
    let (sides, floor, _, [foreign, foreign_top]) = copies(&mut session);
    let picks = core::iter::once(foreign.clone()).chain(sides);
    let tools = holding(&session, picks.map(Selection::Face));
    assert_eq!(draft(&tools).sense(), PullSense::AlongTheNormal);
    let op = draft(&tools)
        .op(ang(LEAN), session.evaluation())
        .expect("a neutral plane and walls are held");
    let made = session_insert(&mut session, op);
    let volume = body_volume(&mut session, made, tol);
    assert!(near(volume, leaned(-LEAN)), "{volume}");
    let opens = |session: &DocSession| {
        crate::re_pick_holds_its_read::assert_opens_on_what_it_reads(
            session,
            &["faces", "plane", "pull"],
        );
    };
    opens(&session);
    let space = (session.committed_doc().node_space(made)).expect("the draft's space");
    let datum = SessionOp::AddDatum { space, seat: None };
    let datum = session_insert(&mut session, datum);

    let as_read = |session: &DocSession, tools: &Tools| {
        let tool = tools.repick().expect("open");
        tool.op(session.committed_doc(), session.evaluation()).err()
    };
    // What is picked, and which way the pull then runs from the floor.
    for (slot, onto, lean) in [
        (OperandSlot::Pull, Selection::Face(foreign_top), LEAN),
        (OperandSlot::Pull, Selection::Face(foreign), -LEAN),
        (OperandSlot::Pull, Selection::Node(datum), LEAN),
        (OperandSlot::Neutral, Selection::Node(datum), LEAN),
        (OperandSlot::Pull, Selection::Face(floor), LEAN),
    ] {
        let mut tools = re_picking(&mut session, made, slot);
        assert_eq!(as_read(&session, &tools), Some(SeatError::AsRead));
        let said = pick(&session, &mut tools, onto.clone());
        assert!(said.is_empty(), "{onto:?}: {said:?}");
        let op = tools
            .repick()
            .expect("open")
            .op(session.committed_doc(), session.evaluation())
            .unwrap_or_else(|error| panic!("{onto:?} is held: {error:?}"));
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{onto:?}: {:?}", out.refusal);
        let volume = body_volume(&mut session, made, tol);
        assert!(near(volume, leaned(lean)), "{onto:?}: {volume}");
        opens(&session);
    }
}

/// **A neutral plane lost to an edit leaves the walls, and the tool says
/// that the next face is the plane**, which it then is. Breaks if a wall
/// clicked next becomes the neutral plane in silence.
#[test]
fn a_neutral_plane_lost_leaves_the_walls_and_says_what_is_next() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("draft-tool", tol), tol);
    let ([wall, ..], floor, second, [foreign, _]) = copies(&mut session);
    let mut tools = holding(&session, [foreign, wall.clone()].map(Selection::Face));
    let gone = session.perform(SessionOp::DeleteNode { node: second });
    assert!(gone.refusal.is_none(), "{:?}", gone.refusal);
    session.pump();
    let said = tools.reconcile(session.committed_doc(), session.landed_pair());
    let [ToolNotice::Draft(event @ DraftEvent::NeutralLost(_))] = &said[..] else {
        panic!("{said:?}")
    };
    let by = pncad::document::Speaker::of(session.committed_doc());
    let words = pncad::document::Said(event, by).sentence().to_string();
    assert!(words.contains("pick the neutral plane again"), "{words}");
    assert_eq!(draft(&tools).walls().faces(), [wall.name]);
    assert!(pick(&session, &mut tools, Selection::Face(floor.clone())).is_empty());
    assert_eq!(draft(&tools).neutral_face(), Some(&floor));
}

/// **The angle a draft is made at is two degrees at one figure of the
/// notation**, so 1.8 degrees in half-turns. Breaks if the figure is of
/// another unit, or is not rounded.
#[test]
fn the_default_angle_is_two_degrees_at_one_figure() {
    use pncad::quantity::{DEG, PI, RAD};
    for (unit, degrees) in [(DEG, 2.0), (PI, 1.8), (RAD, 0.03_f64.to_degrees())] {
        let got = viewer::drafttool::default_angle(unit)
            .expect("finite")
            .literal_value()
            .expect("a number")
            .to_degrees();
        assert!((got - degrees).abs() < 1e-9, "{got}, not {degrees}");
    }
}

/// **The panel says that a pocket leaned from its mouth wants the angle
/// negative**, which is what the arrow does to one: the solid narrows
/// along it and a pocket widens. Breaks if the words promise release.
#[test]
fn the_words_say_what_the_arrow_does_to_a_pocket() {
    let words = viewer::drafttool::LEANS;
    for part in ["solid narrows", "pocket widens", "angle negative"] {
        assert!(words.contains(part), "{words}");
    }
}
