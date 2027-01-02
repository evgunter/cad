//! The viewport pane: the wgpu surface, the pointer, and the overlays
//! drawn over both.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui;
use pncad::document::{Doc, Evaluation, ProfileProgram, RecipeNodeId};

use crate::app::{OpeningView, ViewerBehavior, chrome};
use crate::camera::{self, Camera, CameraOp};
use crate::display::DisplayView;
use crate::drafts::ProfileDoors;
use crate::frame;
use crate::gpu::{ID_PASS_ASKED, IdQuery, ViewportCallback};
use crate::idpass::{self, IdStep};
use crate::input::{self, PickAction, PointerButton, ViewportEvent, ViewportSize};
use crate::marks;
use crate::narrowing::Narrow;
use crate::pickcache;
use crate::pickindex::{Aim, PickIndex, PictureKey};
use crate::placement::Offered;
use crate::screen::{self, view_of};
use crate::session::SessionOp;
use crate::sketch::{self, PreviewLoop, TIP_MARK_PX, heading};

/// **One sketch-plane segment, placed and offered to an overlay lane**
/// as the line-list pair the edge pass draws.
///
/// This function PLACES and nothing else: whether a leg can be drawn
/// is [`marks::LegLane`]'s answer, which is where the crate keeps it
/// and where a test can ask it with no pane in existence. What is
/// particular here is that this lane is the one with an authored
/// producer: a path whose corner is `7e307` — a number the
/// profile editor takes, because it is a number — replays,
/// flattens, and arrives on its plane with coordinates whose
/// narrowing is an infinity. A path with one such corner and the rest
/// ordinary is drawn as its ordinary legs and a gap, which is
/// `LegLane::undrawn`'s subject.
fn push_segment(
    lane: &mut marks::LegLane,
    plane: &pncad::profile::SketchPlane<f64>,
    a: [f64; 2],
    b: [f64; 2],
) {
    let [from, to] = [a, b].map(|[x, y]| plane.to_world(pncad::geom_core::Point2::new(x, y)));
    lane.leg(from, to);
}

/// How wide the editor's lit step is drawn over its legs, in points:
/// wider than a profile's own line, so it reads over it.
const LIT_STEP_WIDTH: f32 = 3.0;

/// **What an open tool that measures its own picks draws and says for one
/// frame** (`ViewerBehavior::axis_pick`, `ViewerBehavior::loft_pick`), its
/// lanes two positions per segment.
#[derive(Debug, Default)]
pub(crate) struct PickLines {
    /// The lines a click takes, the one the pointer is on left out; and
    /// the corners no strut of a loft reaches.
    pub(super) offered: Vec<[f32; 3]>,
    /// The axes the profile cannot turn about, or is still to be asked of;
    /// and the sections of a loft where they stand.
    pub(super) refused: Vec<[f32; 3]>,
    /// What the tool holds: a loft's struts.
    pub(super) held: Vec<[f32; 3]>,
    /// The line the pointer is on, where a click takes it; and a loft's
    /// strut whose next point is picked, with the point the pointer is on.
    pub(super) lit: Vec<[f32; 3]>,
    /// What the pointer's hover says: the line, or why it is refused.
    pub(super) said: Option<String>,
    /// Whether every click in the picture is this tool's.
    pub(super) takes_clicks: bool,
}

/// **A label of the edited profile's drawing**: the step numbers `said`
/// at one place of a loop of `steps` steps. `first_of` names the loop, on
/// the first label of each loop of a profile that has several.
///
/// The word is what tells the two numbers apart: a loop's always has
/// `loop` before it, as on the loop's header row, and a bare one is a
/// step's. A loop of one step is said by its name alone, since its step
/// has nothing to be told from.
fn step_label(first_of: Option<usize>, steps: usize, said: &[usize]) -> String {
    let numbers = said
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    match first_of.map(super::profile::loop_name) {
        Some(name) if steps == 1 => name,
        Some(name) => format!("{name}: {numbers}"),
        None => numbers,
    }
}

/// **Where a label of `size` for the point `at` stands**, over the picture
/// in `pane`, none of it on one of the labels already `placed`: up and to
/// the right of its point.
///
/// A loop's name (`names`) that would cover one goes to another corner of
/// its point, or further above or below it, the nearest first: loops drawn
/// about one centre have their points together. A step's number is left
/// out instead, `None`, unless it is the lit step's, which always stands.
fn place_label(
    at: egui::Pos2,
    size: egui::Vec2,
    pane: egui::Rect,
    placed: &[egui::Rect],
    names: bool,
    is_lit: bool,
) -> Option<egui::Rect> {
    let right = at.x + 4.0;
    let left = at.x - 4.0 - size.x;
    let above = at.y - 6.0 - size.y;
    let below = at.y + 6.0;
    let stands = |x: f32, y: f32| egui::Rect::from_min_size(egui::pos2(x, y), size);
    let clear = |frame: &egui::Rect| {
        // Touching is not covering.
        let inner = frame.shrink(0.5);
        !placed.iter().any(|other| other.intersects(inner))
    };
    let first = stands(right, above);
    if clear(&first) {
        return Some(first);
    }
    if !names {
        return is_lit.then_some(first);
    }
    #[allow(clippy::cast_precision_loss)]
    let rows = (0..=placed.len()).map(|row| row as f32 * size.y);
    rows.flat_map(|away| {
        [
            stands(right, above - away),
            stands(right, below + away),
            stands(left, above - away),
            stands(left, below + away),
        ]
    })
    .find(|frame| clear(frame) && pane.contains_rect(*frame))
    .or(Some(first))
}

/// How near two step numbers' places on the pane are, in points, to be
/// said as one label.
const LABEL_MERGE_PX: f32 = 4.0;

/// **One drawn loop, placed on its plane and appended to a lane.**
///
/// A loop that closes ([`sketch::LoopEnd::closes`]) wraps — the last
/// point joins the first, which is the same thing `ProfileLoop` means
/// by being closed by construction. One that does not close must not
/// wrap: nobody has written a leg back to the start, so what is drawn
/// is the authored legs exactly. A loop of one vertex has no leg and is
/// held as its point ([`marks::LegLane::point`]), so a fit still frames
/// it. The polyline is [`sketch::PreviewLoop::drawn_on`]'s, which the
/// pick index measures against too.
fn push_loop(
    lane: &mut marks::LegLane,
    plane: &pncad::profile::SketchPlane<f64>,
    polyline: &PreviewLoop,
) {
    push_points(lane, &polyline.drawn_on(plane));
}

/// A world polyline appended to a lane: its legs, or its point when it
/// has one ([`push_loop`]).
pub(super) fn push_points(lane: &mut marks::LegLane, points: &[pncad::geom_core::Point3<f64>]) {
    match points {
        [point] => lane.point(*point),
        points => {
            for leg in points.windows(2) {
                lane.leg(leg[0], leg[1]);
            }
        }
    }
}

/// **A straight line, dashed**: a refused axis, which is no part of the
/// outline it is drawn in the colour of.
fn push_dashes(lane: &mut marks::LegLane, line: &[pncad::geom_core::Point3<f64>]) {
    const DASHES: u32 = 24;
    let &[from, to] = line else {
        return;
    };
    // A dash and a gap as long, ending on a dash.
    let step = (to - from) * (1.0 / f64::from(2 * DASHES - 1));
    for dash in 0..DASHES {
        let at = from + step * f64::from(2 * dash);
        lane.leg(at, at + step);
    }
}

/// **The world box around what the viewport hands the GPU as
/// geometry** ([`crate::narrowing::drawn_box`]): the scene's drawn
/// corners, and the loops of the committed profiles and the previews.
/// `None` when none of them draws anything.
///
/// A preview's step marks are not in either lane, and must not be:
/// they are sized against the view, so a fit that framed them would
/// depend on the camera it is choosing.
fn drawn_extent(
    scene: &[[f32; 3]],
    profiles: &CommittedLanes,
    preview: &marks::LegLane,
) -> Option<bvh::Aabb> {
    crate::narrowing::drawn_box(
        scene
            .iter()
            .chain(profiles.profiles.corners())
            .chain(profiles.stand_ins.corners())
            .chain(preview.corners()),
    )
}

/// **A failing place that is a point** ([`CommittedLanes::lit_points`]):
/// the plane it is drawn on, the point, and the heading its cross is
/// turned to — the chain's own where it is a cut loop's tip, as the edit
/// preview's refused tip is, else `x`.
pub(crate) type LitPoint = (pncad::profile::SketchPlane<f64>, [f64; 2], [f64; 2]);

/// **The lanes the committed outlines are drawn in**
/// ([`push_committed`]): the profiles that validated and the datums,
/// the failed profiles standing in as the loops they wrote
/// (`sketch::StandIn`), and the place on those loops each failure
/// names.
#[derive(Debug, Default)]
pub(crate) struct CommittedLanes {
    /// The validated and the unfinished profiles' loops, and the datums'
    /// origins.
    pub(crate) profiles: marks::LegLane,
    /// The loops of the failed profiles, and of those drawn for a node
    /// built from them that has no value ([`marks::EdgeOverlay::stand_ins`]).
    pub(crate) stand_ins: marks::LegLane,
    /// Their failing places, in the site's lane ([`marks::EdgeOverlay::site`]).
    pub(crate) lit: marks::LegLane,
    /// Their failing places that are a point (where a loop refused by
    /// its replay or its resolve stops: `sketch::StandIn::points`), each
    /// on the plane it is drawn on: marked by a cross once the camera is
    /// settled, at [`sketch::TIP_MARK_PX`] on screen ([`LitPoint`]).
    pub(crate) lit_points: Vec<LitPoint>,
    /// Where the loops of the profiles that are only unfinished stop,
    /// marked as [`Self::lit_points`] are, in the profiles' lane.
    pub(crate) tips: Vec<LitPoint>,
}

/// **A frame's fit of what it draws.**
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Fit {
    #[default]
    No,
    /// Where some of what is drawn is outside the view: the view was fitted
    /// to less of a document that is opening.
    WhereOutside,
    Owed,
}

/// Whether some corner of `extent` is outside the view of `camera`.
fn is_outside(camera: &Camera, extent: Option<bvh::Aabb>, aspect: f64) -> bool {
    let (Some(of), Ok(projector)) = (extent, camera.projector(aspect)) else {
        return false;
    };
    let shows = |corner: usize| {
        let side = |axis: usize, lo, hi| if corner >> axis & 1 == 0 { lo } else { hi };
        let at = projector.project(pncad::geom_core::Point3::new(
            side(0, of.min_x, of.max_x),
            side(1, of.min_y, of.max_y),
            side(2, of.min_z, of.max_z),
        ));
        (at.ok().flatten()).is_some_and(|at| at[0].abs() <= 1.0 && at[1].abs() <= 1.0)
    };
    !(0..8).all(shows)
}

/// What a frame's camera half takes: the camera it starts from, what
/// it draws, whether a fit is owed, and the events it folds.
pub(crate) struct CameraFrame<'a> {
    /// The camera the frame starts from.
    pub(crate) camera: &'a Camera,
    /// The scene's drawn corners ([`crate::scene::SceneMesh::positions`]).
    pub(crate) scene: &'a [[f32; 3]],
    /// The committed outlines' lanes ([`push_committed`]).
    pub(crate) profiles: CommittedLanes,
    /// The datums shown, drawn at their size on screen once the camera
    /// is settled ([`push_committed`]).
    pub(crate) datums: &'a [sketch::ShownDatum],
    /// The doors' previews.
    pub(crate) previews: &'a Previews,
    /// Whether the edit door's preview is drawn in place of its node's
    /// committed drawing ([`DisplayView::previewed_node`]). Where it is
    /// not, nothing in the editor waits and the document's drawing is
    /// the picture: the preview draws its step marks and no loop.
    pub(crate) edit_in_place: bool,
    /// What the doors' fillet steps construct.
    pub(crate) constructions: &'a Constructions,
    /// Whether a fit is owed this frame.
    pub(crate) fit: Fit,
    /// The corners of what was just added, which the frame shows whole;
    /// empty on every other frame.
    pub(crate) added: &'a [pncad::geom_core::Point3<f64>],
    /// The bindings the events fold through.
    pub(crate) input: &'a input::InputMap,
    /// The pane, in physical pixels.
    pub(crate) viewport: ViewportSize,
    /// This frame's pointer events.
    pub(crate) events: &'a [ViewportEvent],
}

/// What [`frame_camera`] settles: the owed fit's fold, the events'
/// fold over the camera the fit left, and the two overlay lanes drawn
/// from the camera both left.
pub(crate) struct FramedCamera {
    /// The fit's fold, when one was owed.
    pub(crate) fit: Option<camera::Folded>,
    /// The camera the events' fold starts from: the fit's, or the
    /// frame's own, drawn back to show what was just added
    /// ([`Camera::drawn_back_to_show`]).
    pub(crate) start: Camera,
    /// The events' fold, started from [`Self::start`].
    pub(crate) events: camera::Folded,
    /// The committed profiles' segments.
    pub(crate) profiles: Vec<[f32; 3]>,
    /// The failed profiles' segments ([`CommittedLanes::stand_ins`]).
    pub(crate) stand_ins: Vec<[f32; 3]>,
    /// Their failing places' segments ([`CommittedLanes::lit`]).
    pub(crate) lit: Vec<[f32; 3]>,
    /// The previews' loops, then their step marks and the split
    /// tool's plane.
    pub(crate) preview: Vec<[f32; 3]>,
    /// The doors' constructions ([`push_constructions`]).
    pub(crate) construction: Vec<[f32; 3]>,
    /// **The view the frame is seen through**: the events' camera, the
    /// one [`land`] settles on, over the viewport; `None` where it has
    /// no view of the window. Everything sized on screen this frame is
    /// sized against it: the step marks and the datums here, and every
    /// reader of the display the viewport sees through it
    /// ([`DisplayView::seen_through`]).
    pub(crate) view: Option<screen::View>,
}

/// **The one order a frame's camera and its overlays are made in**:
/// the geometry lanes, then the extent they and the scene draw, then
/// the owed fit on that extent, then the events' fold, and only then
/// the previews' step marks, sized against the camera all of that
/// settled on. Pure, so the order is a row rather than a reading of
/// `viewport_ui`.
pub(crate) fn frame_camera(frame: CameraFrame<'_>) -> FramedCamera {
    let CameraFrame {
        camera,
        scene,
        mut profiles,
        datums,
        previews,
        edit_in_place,
        constructions,
        fit,
        added,
        input: map,
        viewport,
        events,
    } = frame;
    let mut preview = marks::LegLane::default();
    push_previews(&mut preview, previews, edit_in_place);
    let fit = viewport.aspect().filter(|_| fit != Fit::No);
    let fit = fit.and_then(|aspect| {
        let extent = drawn_extent(scene, &profiles, &preview);
        if frame.fit == Fit::WhereOutside && !is_outside(camera, extent, aspect) {
            return None;
        }
        let op = CameraOp::Frame { extent, aspect };
        Some(camera::fold_recorded(camera, std::slice::from_ref(&op)))
    });
    let start = fit.as_ref().map_or(*camera, |fit| fit.camera);
    // A camera that cannot show what was added stays: the picture is
    // still drawn, and a fit frames it.
    let start = viewport
        .aspect()
        .and_then(|aspect| start.drawn_back_to_show(added, aspect).ok())
        .unwrap_or(start);
    let events = input::fold_events(map, &start, viewport, events);
    // In pixels, read at each vertex's own depth
    // ([`screen::View::screen_metres_at`]). A window this camera has no
    // view of draws the chains and no marks; the projection refusal is
    // what says why.
    let view = view_of(&events.camera, viewport).ok();
    let mut steps = marks::LegLane::default();
    // A refused tip a failed profile's lit point already marks is marked
    // once, by the lit cross: the preview's gives way to it.
    let lit: Vec<_> = (profiles.lit_points.iter().chain(&profiles.tips))
        .map(|(plane, at, _)| plane.to_world(pncad::geom_core::Point2::from_array(*at)))
        .collect();
    push_previews_marks(&mut steps, previews, view, &lit);
    // Outside the fit, for the step marks' reason and one of its own:
    // a carrier is a whole circle, and one large enough to fillet
    // against would frame everything else as a speck.
    let mut construction = marks::LegLane::default();
    push_constructions(&mut construction, constructions, view);
    push_datums(&mut profiles.profiles, datums, view);
    push_lit_points(&mut profiles.lit, &profiles.lit_points, view);
    push_lit_points(&mut profiles.profiles, &profiles.tips, view);
    FramedCamera {
        fit,
        start,
        events,
        profiles: profiles.profiles.into_segments(),
        stand_ins: profiles.stand_ins.into_segments(),
        lit: profiles.lit.into_segments(),
        preview: [preview.into_segments(), steps.into_segments()].concat(),
        construction: construction.into_segments(),
        view,
    }
}

/// **One drawn preview's loops, placed on its plane and appended to a
/// lane** ([`push_loop`]) — its geometry, which a fit frames.
fn push_preview(lane: &mut marks::LegLane, drawn: &sketch::ProfilePreview) {
    for polyline in &drawn.loops {
        push_loop(lane, &drawn.plane, polyline);
    }
}

/// **One drawn preview's step marks, appended to a lane**: the
/// directed point at each of its steps, sized against `view` — or no
/// marks at all without one. Kept out of [`push_preview`]'s lane
/// because a mark's size is the view's, not the profile's.
///
/// **The directed point at each step.** A tip is a position and, once
/// a verb has bound one, a direction — the pair the lattice calls a
/// directed point, and the thing a person composing a chain is
/// actually reasoning about. The polyline alone shows where the chain
/// went and not where its steps ARE: an arc's flattening puts a dozen
/// indistinguishable points along one leg, which is why
/// [`PreviewLoop::vertices`] says which of them the loop owns. Each is
/// a tick through the point, square to the path, with an arrowhead
/// just ahead of it: "here, going that way". The heading is taken from
/// the polyline itself rather than from bulge arithmetic: the next
/// flattened point IS the tangent to within the chord tolerance, and a
/// second derivation of a direction is a second thing to get wrong.
///
/// **A refused loop's tip is a cross instead** ([`sketch::LoopEnd::Refused`]),
/// on the diagonals of the heading there, with no arrowhead: the chain
/// goes nowhere from there, because the step that would have taken it
/// on is the one refused. The tip is the last vertex drawn, or the
/// start where the drawn steps close. An unfinished chain's tip keeps
/// its arrowhead — it goes on from there as soon as the next step is
/// written — so the two ends a reader must tell apart are drawn apart.
fn push_step_marks(
    lane: &mut marks::LegLane,
    drawn: &sketch::ProfilePreview,
    view: Option<screen::View>,
    lit: &[pncad::geom_core::Point3<f64>],
) {
    let plane = drawn.plane;
    for polyline in &drawn.loops {
        let points = &polyline.points;
        let refused_tip = match &polyline.end {
            sketch::LoopEnd::Refused(cut) => polyline.cut_tip(cut.closes),
            sketch::LoopEnd::Closed | sketch::LoopEnd::Open | sketch::LoopEnd::Unfinished(_) => {
                None
            }
        };
        for &at in &polyline.vertices {
            let here = points[at];
            let Some([dx, dy]) = heading(points, at, polyline.end.closes()) else {
                continue;
            };
            let world = plane.to_world(pncad::geom_core::Point2::from_array(here));
            let Some(tick) = view.and_then(|view| view.screen_metres_at(world, TIP_MARK_PX)) else {
                continue;
            };
            if refused_tip == Some(at) {
                let marked = (lit.iter()).any(|p| {
                    (p.x - world.x).abs() + (p.y - world.y).abs() + (p.z - world.z).abs() <= 1.0e-12
                });
                if !marked {
                    push_stop_cross(lane, &plane, here, [dx, dy], tick);
                }
                continue;
            }
            push_heading_mark(lane, &plane, here, [dx, dy], tick);
        }
    }
}

/// The point `along` and `across` mark lengths of `tick` from `here`,
/// in the frame of the unit heading `[dx, dy]`.
fn offsets(here: [f64; 2], [dx, dy]: [f64; 2], tick: f64) -> impl Fn(f64, f64) -> [f64; 2] {
    let (nx, ny) = (-dy, dx);
    move |along, across| {
        [
            here[0] + dx * along * tick + nx * across * tick,
            here[1] + dy * along * tick + ny * across * tick,
        ]
    }
}

/// **"Here, going that way"**: a tick through `here`, square to the
/// unit heading, with an arrowhead just ahead of it
/// ([`sketch::arrowhead`]), each a mark length `tick` across.
fn push_heading_mark(
    lane: &mut marks::LegLane,
    plane: &pncad::profile::SketchPlane<f64>,
    here: [f64; 2],
    [dx, dy]: [f64; 2],
    tick: f64,
) {
    let at_offset = offsets(here, [dx, dy], tick);
    // Across the heading, never along it: a tick along the chain would
    // lie on the leg already drawn there.
    push_segment(lane, plane, at_offset(0.0, -0.5), at_offset(0.0, 0.5));
    let [u, v] = [plane.frame().linear().c0, plane.frame().linear().c1];
    let [tip_x, tip_y] = at_offset(1.0, 0.0);
    let tip = plane.to_world(pncad::geom_core::Point2::new(tip_x, tip_y));
    for [from, to] in sketch::arrowhead(tip, u * dx + v * dy, u * -dy + v * dx, tick) {
        lane.leg(from, to);
    }
}

/// **The committed profiles, placed and appended to a lane**: every
/// loop [`sketch::committed`] draws as `display` shows it
/// ([`DisplayView::outline`]: a hidden one left out, a moved one under
/// its space's frame), leaving out the node the edit door is previewing
/// in its place ([`DisplayView::previewed_node`]). Answers how many
/// profiles could not be drawn, and the datums shown
/// ([`sketch::shown_datum`]): a datum's size is the view's, so it is
/// drawn once the frame's camera is settled ([`frame_camera`]), and only
/// its origin joins this lane, as a point a fit frames.
pub(crate) fn push_committed(
    lanes: &mut CommittedLanes,
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    chord: f64,
    display: &DisplayView,
) -> (usize, Vec<sketch::ShownDatum>) {
    let committed = sketch::committed(doc, evaluation, chord, display.previewed_node());
    let mut datums = Vec::new();
    for profile in &committed.drawn {
        let mark = match &profile.kind {
            sketch::OutlineDrawing::Datum => {
                if let Some(datum) = sketch::shown_datum(profile, display) {
                    lanes.profiles.point(datum.origin);
                    datums.push(datum);
                }
                continue;
            }
            sketch::OutlineDrawing::Whole(_) => None,
            sketch::OutlineDrawing::StandIn(mark) | sketch::OutlineDrawing::Unfinished(mark) => {
                Some(mark)
            }
        };
        let polylines: Vec<_> = profile
            .loops
            .iter()
            .map(|lp| lp.drawn_on(&profile.plane))
            .collect();
        let Some(shown) = display.outline(profile.node, profile.frame, profile.copy, &polylines)
        else {
            continue;
        };
        let lane = match mark {
            Some(mark) => {
                let plane = sketch::carried_plane(
                    profile.plane,
                    display.outline_map(profile.frame, profile.copy),
                );
                // An outline only unfinished is drawn as any profile is,
                // and where it stops is marked as no failure.
                let failed = matches!(profile.kind, sketch::OutlineDrawing::StandIn(_));
                for polyline in &mark.lit {
                    match polyline[..] {
                        // A place with no leg is marked once the
                        // camera is settled, at its size on screen.
                        [at] => {
                            // A point the fit frames now; its cross is
                            // sized once the camera is settled.
                            (if failed {
                                &mut lanes.stand_ins
                            } else {
                                &mut lanes.profiles
                            })
                            .point(plane.to_world(pncad::geom_core::Point2::from_array(at)));
                            // Turned to the chain's heading at the tip it
                            // marks, as the preview's cross there is.
                            let heading = (profile.loops.iter())
                                .find_map(|lp| {
                                    let tip = lp.cut_tip(lp.end.closes())?;
                                    (lp.points[tip] == at)
                                        .then(|| heading(&lp.points, tip, lp.end.closes()))?
                                })
                                .unwrap_or([1.0, 0.0]);
                            let points = if failed {
                                &mut lanes.lit_points
                            } else {
                                &mut lanes.tips
                            };
                            points.push((plane, at, heading));
                        }
                        _ => {
                            let world: Vec<_> = (polyline.iter())
                                .map(|&at| plane.to_world(pncad::geom_core::Point2::from_array(at)))
                                .collect();
                            push_points(&mut lanes.lit, &world);
                        }
                    }
                }
                if failed {
                    &mut lanes.stand_ins
                } else {
                    &mut lanes.profiles
                }
            }
            // A profile drawn for a node built from it that failed stands
            // in for it; one for a node a stopped run did not get to is
            // drawn as itself, since nothing failed.
            None if display
                .outline_stand_ins
                .get(&profile.node)
                .is_some_and(|readers| {
                    !(readers.iter()).all(|&reader| crate::world::is_owed(evaluation, reader))
                }) =>
            {
                &mut lanes.stand_ins
            }
            None => &mut lanes.profiles,
        };
        for polyline in shown.iter() {
            push_points(lane, polyline);
        }
    }
    (committed.undrawn.len(), datums)
}

/// **Each failing place that is a point, marked as a cross** at
/// [`sketch::TIP_MARK_PX`] on screen, on the plane it is drawn on; none
/// without a view.
fn push_lit_points(lane: &mut marks::LegLane, points: &[LitPoint], view: Option<screen::View>) {
    for (plane, here, heading) in points {
        let world = plane.to_world(pncad::geom_core::Point2::from_array(*here));
        lane.point(world);
        let Some(tick) = view.and_then(|view| view.screen_metres_at(world, TIP_MARK_PX)) else {
            continue;
        };
        push_stop_cross(lane, plane, *here, *heading, tick);
    }
}

/// **The cross a place where a loop stops is marked with**, `tick`
/// across, turned to `heading`: the edit preview's refused tip and a
/// failed profile's lit point alike.
fn push_stop_cross(
    lane: &mut marks::LegLane,
    plane: &pncad::profile::SketchPlane<f64>,
    here: [f64; 2],
    heading: [f64; 2],
    tick: f64,
) {
    let at_offset = offsets(here, heading, tick);
    push_segment(lane, plane, at_offset(-0.5, -0.5), at_offset(0.5, 0.5));
    push_segment(lane, plane, at_offset(-0.5, 0.5), at_offset(0.5, -0.5));
}

/// **The shown datums at their size on screen** ([`sketch::ShownDatum::sized`]),
/// appended to a lane; at [`sketch::DATUM_HALF_UNSEEN`] without a view.
fn push_datums(
    lane: &mut marks::LegLane,
    datums: &[sketch::ShownDatum],
    view: Option<screen::View>,
) {
    for polyline in datums.iter().flat_map(|datum| datum.sized(view)) {
        push_points(lane, &polyline);
    }
}

/// **Where the world's axes point on screen**, per axis `x`, `y`, `z`:
/// its direction in points from the triad's centre (screen `y` down),
/// at unit length for an axis square to the view, and whether it points
/// away from the eye — the triad's orientation, read off the camera
/// alone.
pub(crate) fn triad(camera: &Camera) -> [(&'static str, [f64; 2], bool); 3] {
    let (right, up, forward) = (camera.right(), camera.up(), camera.forward());
    let axis = |name, e: pncad::geom_core::Vec3<f64>| {
        (name, [e.dot(right), -e.dot(up)], e.dot(forward) > 0.0)
    };
    [
        axis("x", pncad::geom_core::Vec3::new(1.0, 0.0, 0.0)),
        axis("y", pncad::geom_core::Vec3::new(0.0, 1.0, 0.0)),
        axis("z", pncad::geom_core::Vec3::new(0.0, 0.0, 1.0)),
    ]
}

/// The scale bar's longest span, in points: the bar is the longest
/// round length ([`scale_bar`]) no longer than this.
const SCALE_BAR_POINTS: f64 = 120.0;

/// The least span, in points, a scale bar is drawn at: a bar the room
/// leaves shorter draws none.
const SCALE_BAR_LEAST_POINTS: f64 = 24.0;

/// **The scale bar a view of `metres_per_point` draws in `unit`**: the
/// longest length of one, two or five times a power of ten of the unit
/// spanning at most `room` points (and at most [`SCALE_BAR_POINTS`]),
/// as metres, and its span in points. `None` where the scale is not a
/// positive finite length, the unit cannot write it, or the bar spans
/// less than [`SCALE_BAR_LEAST_POINTS`].
pub(crate) fn scale_bar(
    metres_per_point: f64,
    unit: pncad::quantity::UnitDef,
    room: f64,
) -> Option<(f64, f64)> {
    let span = SCALE_BAR_POINTS.min(room);
    if !(metres_per_point.is_finite() && metres_per_point > 0.0 && span > 0.0) {
        return None;
    }
    let most = crate::props::written(span * metres_per_point, unit).filter(|&most| most > 0.0)?;
    #[allow(clippy::cast_possible_truncation)]
    let exponent = libm::log10(most).floor() as i32;
    // A power of ten divided by, not multiplied by its reciprocal, so a
    // decimal multiple reads back as its shortest spelling.
    let times = |figure: f64| {
        if exponent >= 0 {
            figure * 10_f64.powi(exponent)
        } else {
            figure / 10_f64.powi(-exponent)
        }
    };
    // Ten and a half stand either side of the decade the floor names,
    // for a logarithm rounded across a power of ten.
    let length = [10.0, 5.0, 2.0, 1.0, 0.5]
        .into_iter()
        .map(times)
        .find(|&length| length <= most)?;
    let metres = crate::props::authored_in(Some(unit), length);
    let points = metres / metres_per_point;
    (points >= SCALE_BAR_LEAST_POINTS).then_some((metres, points))
}

/// The widest a failure's callout is drawn.
const CALLOUT_WIDTH: f32 = 420.0;

/// How far above its anchor a callout's foot stands, so the entity it
/// points at stays in view and pickable: also the side of the square
/// about every anchor no callout covers.
const CALLOUT_CLEARANCE: f32 = 48.0;

/// The most of the viewport the callouts take together, unless one alone
/// takes more: they leave most of the picture free, as a picture whose
/// faults hide the thing that is wrong does not help anyone fix it.
const CALLOUT_SHARE: f32 = 1.0 / 3.0;

/// The gap between two callouts, and between one and the viewport's edge.
const CALLOUT_GAP: f32 = 8.0;

/// The widest the overflow line is, its frame included: room for its
/// count and a name or two, and little enough that a callout stands
/// beside it in a viewport of moderate width.
const OVERFLOW_WIDTH: f32 = 240.0;

/// What a corner line's hover leaves of the window on each side: its
/// frame, and a gap.
const HOVER_MARGIN: egui::Vec2 = egui::vec2(16.0, 16.0);

/// The narrowest room a callout or the overflow line is drawn in: under
/// it nothing legible fits, and nothing is drawn.
const CALLOUT_LEAST: f32 = 48.0;

/// Where the copies laid out for their sizes stand ([`laid_out_size`]):
/// farther out than a window is wide, and a power of two, so the sizes
/// egui rounds to parts of a point come out as they do on screen.
const COPIES_AT: egui::Pos2 = egui::pos2(-16384.0, -16384.0);

/// **The size `contents` is drawn at, before it is placed or drawn**:
/// laid out in an invisible copy. The copy stands far outside any
/// window, since an invisible widget still takes the clicks of what is
/// under it. Its id is its own (`id`, distinct for each copy in a
/// frame), and it is hidden from a screen reader. This is not egui's
/// sizing pass, which lays a row out another way than the one drawn.
fn laid_out_size(
    ctx: &egui::Context,
    id: egui::Id,
    contents: impl FnOnce(&mut egui::Ui),
) -> egui::Vec2 {
    let id = id.with("laid out");
    let mut ui = egui::Ui::new(
        ctx.clone(),
        id,
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::new(egui::Order::Foreground, id))
            .max_rect(egui::Rect::from_min_size(
                COPIES_AT,
                ctx.content_rect().size(),
            ))
            .invisible(),
    );
    ctx.accesskit_node_builder(id, |node| node.set_hidden());
    contents(&mut ui);
    ui.min_size()
}

/// **Draw `contents` in an area of its own at `place`**, painting
/// nothing outside `within`. egui draws an area it holds no size for
/// invisibly and shows it a frame late; `place` is the size
/// ([`laid_out_size`]), so the area is given it first.
fn draw_placed<R>(
    ctx: &egui::Context,
    id: egui::Id,
    place: egui::Rect,
    within: egui::Rect,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let area = || {
        egui::Area::new(id)
            .order(CALLOUT_ORDER)
            .fixed_pos(place.min)
            .default_size(place.size())
            .constrain(false)
    };
    if egui::AreaState::load(ctx, id).is_none() {
        area().show(ctx, |ui| ui.allocate_space(place.size()));
    }
    area()
        .show(ctx, |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(within));
            contents(ui)
        })
        .inner
}

/// What a callout says, and what it is drawn with.
struct CalloutWords<'a> {
    title: pncad::document::Sentence,
    headline: pncad::document::Sentence,
    /// What the hover of the control that puts it away says.
    put_away: &'static str,
    offers: &'a [crate::recourse::Offer],
    doc: &'a pncad::document::Doc<pncad::document::ProfileProgram>,
    notation: crate::props::Notation,
    theme: &'a crate::theme::Theme,
}

/// What was clicked in a callout.
struct CalloutClicked {
    followed: Option<crate::session::Selection>,
    taken: Option<crate::widgets::Taken>,
    close: bool,
}

/// A callout's contents, wrapped to `width` in `frame`; `loses` answers
/// a lead's hover ([`crate::widgets::offer_control`]).
fn callout_contents(
    ui: &mut egui::Ui,
    frame: egui::Frame,
    width: f32,
    words: &CalloutWords<'_>,
    loses: crate::widgets::Loses<'_>,
) -> CalloutClicked {
    frame
        .show(ui, |ui| {
            ui.set_max_width(width);
            let (followed, close) = ui
                .horizontal(|ui| {
                    // The title wraps short of the control beside it.
                    let control = egui::WidgetText::from(PUT_AWAY)
                        .into_galley(
                            ui,
                            Some(egui::TextWrapMode::Extend),
                            f32::INFINITY,
                            egui::TextStyle::Button,
                        )
                        .size()
                        .x
                        + 2.0 * ui.spacing().button_padding.x
                        + ui.spacing().item_spacing.x;
                    let title = (ui.available_width() - control).max(0.0);
                    let followed = ui
                        .scope(|ui| {
                            ui.set_max_width(title);
                            crate::widgets::sentence(
                                ui,
                                &words.title,
                                words.doc,
                                Some((words.theme, crate::frame::Tone::Actionable)),
                            )
                        })
                        .inner;
                    let close = ui
                        .small_button(PUT_AWAY)
                        .on_hover_text(words.put_away)
                        .clicked();
                    (followed, close)
                })
                .inner;
            let followed =
                crate::widgets::sentence(ui, &words.headline, words.doc, None).or(followed);
            // Each offer on a line of its own, its bound beside it: one
            // arriving ahead of another moves it down, never sideways
            // under a resting pointer.
            let mut taken = None;
            for offer in words.offers {
                ui.horizontal_wrapped(|ui| {
                    taken = taken.take().or(crate::widgets::offer_control(
                        ui,
                        offer,
                        words.theme,
                        loses,
                    ));
                    if let Some(bound) = offer.bound(words.notation) {
                        ui.label(crate::app::voiced(
                            egui::RichText::new(bound).strong(),
                            words.theme,
                            crate::frame::Tone::Actionable,
                        ));
                    }
                });
            }
            CalloutClicked {
                followed,
                taken,
                close,
            }
        })
        .inner
}

/// **What the overflow line counts**, by which callouts found no place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Uncalled {
    /// Failures alone.
    Failures,
    /// Broken requirements alone.
    Requirements,
    /// Some of each.
    Both,
}

impl Uncalled {
    /// `count` of them, as the line leads with it.
    fn counted(self, count: usize) -> String {
        let plural = if count == 1 { "" } else { "s" };
        match self {
            Self::Failures => format!("and {count} more failure{plural}:"),
            Self::Requirements => format!("and {count} more broken:"),
            Self::Both => format!("and {count} more:"),
        }
    }
}

/// The height of the overflow line inside its frame: one row, whatever
/// its names are written in.
fn overflow_row(style: &egui::Style) -> f32 {
    let text = egui::TextStyle::Body.resolve(style).size;
    (1.5 * text).max(style.spacing.interact_size.y).ceil()
}

/// **The overflow line's contents: one row of `size` in `frame`**. It
/// leads with how many have no callout, the `what` of them, then a link to each as
/// far as they fit, the first that does not cut with "…". Its hover
/// names them all. Answers the link clicked, by its place in `names`.
fn overflow_contents(
    ui: &mut egui::Ui,
    frame: egui::Frame,
    size: egui::Vec2,
    what: Uncalled,
    names: &[&String],
) -> Option<usize> {
    frame
        .show(ui, |ui| {
            let (row, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let count = what.counted(names.len());
            let every = names
                .iter()
                .map(|name| name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            let all = format!("{count} {every}");
            let mut line = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(row)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            line.set_clip_rect(line.clip_rect().intersect(row));
            line.add(egui::Label::new(count).truncate());
            let width = |ui: &egui::Ui, text: &str| {
                egui::WidgetText::from(text)
                    .into_galley(
                        ui,
                        Some(egui::TextWrapMode::Extend),
                        f32::INFINITY,
                        egui::TextStyle::Body,
                    )
                    .size()
                    .x
            };
            let cut = width(&line, "…");
            let mut followed = None;
            for (k, name) in names.iter().enumerate() {
                let left = line.available_width();
                if left < cut {
                    break;
                }
                // A name another follows leaves room for the "…" that
                // would say so.
                let more = if k + 1 < names.len() {
                    line.spacing().item_spacing.x + cut
                } else {
                    0.0
                };
                let fits = width(&line, name) + more <= left;
                let text = if fits || more == 0.0 {
                    (*name).clone()
                } else {
                    format!("{name}…")
                };
                let link = egui::RichText::new(text).color(line.visuals().hyperlink_color);
                let link = egui::Label::new(link)
                    .truncate()
                    .show_tooltip_when_elided(false)
                    .sense(egui::Sense::click());
                let link = line
                    .add(link)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if link.clicked() {
                    followed = Some(k);
                }
                if !fits {
                    break;
                }
            }
            ui.interact(row, ui.id().with("every name"), egui::Sense::hover())
                .on_hover_ui(|ui| said_whole(ui, &all));
            followed
        })
        .inner
}

/// **All a corner line stands for, in its hover**: the one place on the
/// picture that says it all, so inside the window, and scrolled where
/// that is too low.
fn said_whole(ui: &mut egui::Ui, all: &str) {
    let window = ui.ctx().content_rect().size() - 2.0 * HOVER_MARGIN;
    ui.set_max_width(ui.spacing().tooltip_width.min(window.x));
    egui::ScrollArea::vertical()
        .max_height(window.y)
        .show(ui, |ui| ui.label(all));
}

/// The rows of the stand-ins' line.
const STAND_IN_ROWS: u8 = 2;

/// The height of a row of the stand-ins' line, whatever its names are
/// written in.
fn stand_in_row() -> f32 {
    (1.5 * label_font().size).ceil()
}

/// **The stand-ins' line's contents: `size` in `frame`**. One stand-in
/// has both rows, two have one each, and of more the first is said and
/// the rest counted. What does not fit is cut with "…", and the hover
/// says them all. `said` is each one's words, and whether it is a body
/// that waits. Answers the one clicked, by its place there.
fn stand_in_contents(
    ui: &mut egui::Ui,
    frame: egui::Frame,
    size: egui::Vec2,
    said: &[(String, bool)],
) -> Option<usize> {
    let all_said = || {
        said.iter()
            .map(|(words, _)| words.as_str())
            .collect::<Vec<_>>()
    };
    let hover = |ui: &mut egui::Ui| said_whole(ui, &all_said().join("\n"));
    frame
        .show(ui, |ui| {
            let (all, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let mut lines = ui.new_child(egui::UiBuilder::new().max_rect(all));
            lines.set_clip_rect(lines.clip_rect().intersect(all));
            lines.spacing_mut().item_spacing.y = 0.0;
            let ink = lines.visuals().text_color();
            let line = |lines: &mut egui::Ui, words: String, rows, sense| {
                let mut job = egui::text::LayoutJob::simple(words, label_font(), ink, all.width());
                job.wrap.max_rows = rows;
                let galley = lines.fonts_mut(|fonts| fonts.layout_job(job));
                lines.add(
                    egui::Label::new(galley)
                        .show_tooltip_when_elided(false)
                        .sense(sense),
                )
            };
            let room = usize::from(STAND_IN_ROWS);
            let whole = if said.len() > room {
                room - 1
            } else {
                said.len()
            };
            let rows = if said.len() == 1 { room } else { 1 };
            let mut followed = None;
            for (k, (words, _)) in said[..whole].iter().enumerate() {
                let one = line(&mut lines, words.clone(), rows, egui::Sense::click());
                if one
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    followed = Some(k);
                }
            }
            if said.len() > whole {
                let waited = said[whole..].iter().filter(|(_, waited)| *waited).count();
                let words = match (said.len() - whole - waited, waited) {
                    (stand_ins, 0) => format!("and {stand_ins} more shown in place of others"),
                    (0, waited) => format!("and {waited} more not up to date"),
                    (stand_ins, waited) => format!(
                        "and {stand_ins} more shown in place of others, {waited} not up to date"
                    ),
                };
                line(&mut lines, words, 1, egui::Sense::hover());
            }
            ui.interact(all, ui.id().with("every stand-in"), egui::Sense::hover())
                .on_hover_ui(hover);
            followed
        })
        .inner
}

/// The area the callout of `node`, a failure or a broken requirement,
/// is drawn in.
pub(crate) fn callout_area(node: RecipeNodeId) -> egui::Id {
    egui::Id::new(("callout", node))
}

/// **The layer callouts and the corner's lines are drawn in**: over the
/// panes, which are egui's background layer itself, and under every
/// floating window and every menu, so an open window is read whole.
pub(crate) const CALLOUT_ORDER: egui::Order = egui::Order::Background;

/// Where what is remembered of a callout put away is kept: a
/// [`PutAway`].
fn put_away_at(node: RecipeNodeId) -> egui::Id {
    egui::Id::new(("callout put away", node))
}

/// **What a callout was put away for**: it stays away while its node says
/// the same.
#[derive(Clone, Debug, PartialEq)]
enum PutAway {
    /// A failure, by its line in the canonical notation, so a change of
    /// units brings nothing back.
    Failure(String),
    /// A broken requirement, by its answer and not its words, so a rename
    /// of what it reads brings nothing back.
    Requirement(crate::nodes::Answer),
}

/// The area the overflow line is drawn in.
pub(crate) fn overflow_area() -> egui::Id {
    egui::Id::new("callouts overflow")
}

/// The area the stand-ins' line is drawn in.
pub(crate) fn stand_in_area() -> egui::Id {
    egui::Id::new("stand-ins with no caption")
}

/// The label of the control that puts a callout away.
const PUT_AWAY: &str = "×";

/// **Whether the segment `leader` passes through `rect`**, read at
/// points a pixel or two apart along it: a leader is a few hundred
/// points long at most, and a callout tens of points across.
fn crosses(leader: [egui::Pos2; 2], rect: egui::Rect) -> bool {
    let [from, to] = leader;
    let steps = ((to - from).length() / 2.0).ceil().max(1.0);
    // Leader lengths are a few hundred points, so the count is small.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let steps = steps as usize;
    (0..=steps).any(|k| {
        #[allow(clippy::cast_precision_loss)]
        let t = k as f32 / steps as f32;
        rect.contains(from + (to - from) * t)
    })
}

/// Where a callout wants to stand.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stands {
    /// A callout with no point in view: the viewport's top left.
    Docked,
    /// A callout over the point on the picture its failure is at.
    Over(egui::Pos2),
}

impl Stands {
    fn anchor(self) -> Option<egui::Pos2> {
        match self {
            Self::Over(at) => Some(at),
            Self::Docked => None,
        }
    }
}

/// **What a callout asks of the layout** ([`place_callouts`]): where it
/// wants to stand.
#[derive(Clone, Copy, Debug)]
struct CalloutWanted {
    stands: Stands,
    /// Whether what it is about has a point on the model, in view or
    /// not.
    sited: bool,
}

/// **The two lines of the viewport's top right corner, drawn or not**:
/// what has no place of its own on the picture is said there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Corner {
    /// The overflow line's place: one row.
    overflow: egui::Rect,
    /// The stand-ins' line, under it: [`STAND_IN_ROWS`] rows. `None`
    /// where the viewport is too low for both.
    stand_ins: Option<egui::Rect>,
}

/// **Where the corner's lines stand**, at sizes only `rect` and the
/// style decide. They say no point of the picture, so nothing about the
/// model, its failures or the camera moves them. The callouts keep clear
/// of the first from the first callout on, and of the second for as long
/// as the picture shows a stand-in, so the arrival of either line moves
/// none of them. `None` where the viewport has no room for the first.
fn corner_places(rect: egui::Rect, style: &egui::Style) -> Option<Corner> {
    let room = rect.shrink(CALLOUT_GAP);
    let margin = egui::Frame::popup(style).total_margin().sum();
    let at = |top: f32, width: f32, height: f32| {
        let size = egui::vec2(width.min(room.width()), height + margin.y);
        egui::Rect::from_min_size(egui::pos2(room.right() - size.x, top), size)
    };
    let overflow = at(room.top(), OVERFLOW_WIDTH, overflow_row(style));
    if room.width() < CALLOUT_LEAST || overflow.bottom() > room.bottom() {
        return None;
    }
    let stand_ins = at(
        overflow.bottom() + CALLOUT_GAP,
        super::captions::WIDTH + margin.x,
        f32::from(STAND_IN_ROWS) * stand_in_row(),
    );
    Some(Corner {
        overflow,
        stand_ins: (stand_ins.bottom() <= room.bottom()).then_some(stand_ins),
    })
}

/// **Which callouts are drawn, and where**. They are tried in one order:
/// those whose failure's site has a point on the model, as a callout is
/// there to show where the fault is, then the rest, each group in the
/// order given. The first that together take at most [`CALLOUT_SHARE`]
/// of `rect` are placed, and the first whatever it takes; where none of
/// those has a place, the first that has one alone is. So which are tried
/// is decided by the callouts and their sizes and not by the camera, and
/// one is drawn wherever one fits. `None` is a callout said in the
/// overflow line instead, whose rect is one of `kept`.
///
/// All stand clear of `kept` and of `yielding`; where no callout then has a
/// place, `yielding` is stood over: in a view that small a failure is worth
/// more than the bearings.
///
/// `size` lays one out ([`laid_out_size`]), and is asked only of those
/// tried: however many there are, no more than the share holds and one
/// over, or, where none of those has a place, as many as it takes to find
/// one that has.
fn place_callouts(
    rect: egui::Rect,
    wanted: &[CalloutWanted],
    (kept, yielding): (&[egui::Rect], &[egui::Rect]),
    mut size: impl FnMut(usize) -> egui::Vec2,
) -> Vec<Option<egui::Rect>> {
    let all_kept = [kept, yielding].concat();
    let mut tried: Vec<usize> = (0..wanted.len()).collect();
    tried.sort_by_key(|&i| !wanted[i].sited);
    let mut left = CALLOUT_SHARE * rect.area();
    let mut sized: Vec<(CalloutWanted, egui::Vec2)> = Vec::new();
    // Whether the last one sized went over the share, and is not tried.
    let mut over = false;
    for &i in &tried {
        let laid = size(i);
        left -= laid.x * laid.y;
        sized.push((wanted[i], laid));
        if left < 0.0 {
            over = sized.len() > 1;
            break;
        }
    }
    let within = sized.len() - usize::from(over);
    let mut places = vec![None; wanted.len()];
    for kept in [&all_kept[..], kept] {
        for (&i, place) in tried.iter().zip(place_each(rect, &sized[..within], kept)) {
            places[i] = place;
        }
        if places.iter().any(Option::is_some) {
            return places;
        }
        for (nth, &i) in tried.iter().enumerate() {
            if nth == sized.len() {
                sized.push((wanted[i], size(i)));
            }
            places[i] = place_each(rect, &sized[nth..=nth], kept).pop().flatten();
            if places[i].is_some() {
                return places;
            }
        }
    }
    places
}

/// **Where each callout stands, none over another**: one pass over the
/// callouts sorted docked first, those with no point on the model before
/// those whose point is out of view, then by where each wants to stand,
/// top to bottom. Each takes the free place nearest the one it wants
/// (above its anchor, or under the docked ones already placed), inside
/// `rect` less a gap, clear by a gap of every callout placed before it
/// and of the square about each of their anchors, so what a callout
/// points at stays pickable, and of what is written at a place of its own
/// (`kept`: the overflow line and the bearings), over an anchor or not.
/// `None` is a callout with no such place.
fn place_each(
    rect: egui::Rect,
    wanted: &[(CalloutWanted, egui::Vec2)],
    kept: &[egui::Rect],
) -> Vec<Option<egui::Rect>> {
    let room = rect.shrink(CALLOUT_GAP);
    // Callouts of one point share its square, which is one rect to stand
    // clear of however many they are.
    let mut taken: Vec<egui::Rect> = Vec::new();
    for at in wanted.iter().filter_map(|(w, _)| w.stands.anchor()) {
        let square = egui::Rect::from_center_size(at, egui::Vec2::splat(CALLOUT_CLEARANCE));
        if !taken.contains(&square) {
            taken.push(square);
        }
    }
    taken.extend(kept.iter().copied());
    let inside = |r: egui::Rect| {
        let dx = (room.left() - r.left()).max(0.0) - (r.right() - room.right()).max(0.0);
        let dy = (room.top() - r.top()).max(0.0) - (r.bottom() - room.bottom()).max(0.0);
        r.translate(egui::vec2(dx, dy))
    };
    let desired: Vec<egui::Rect> = wanted
        .iter()
        .map(|(w, size)| match w.stands {
            Stands::Over(at) => egui::Rect::from_min_size(
                egui::pos2(at.x - size.x / 2.0, at.y - CALLOUT_CLEARANCE - size.y),
                *size,
            ),
            Stands::Docked => egui::Rect::from_min_size(room.min, *size),
        })
        .collect();
    let mut order: Vec<usize> = (0..wanted.len()).collect();
    let rank = |i: usize| match wanted[i].0.stands {
        // One with no point on the model never leaves the edge, so one
        // whose point has left the view docks after it, and moves none.
        Stands::Docked => u8::from(wanted[i].0.sited),
        Stands::Over(_) => 2,
    };
    order.sort_by(|&a, &b| {
        (rank(a), desired[a].top(), desired[a].left())
            .partial_cmp(&(rank(b), desired[b].top(), desired[b].left()))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut placed = vec![None; wanted.len()];
    // The leaders drawn so far, each from its anchor to its callout: a
    // callout placed later stands off them as it stands off a callout.
    let mut leaders: Vec<[egui::Pos2; 2]> = Vec::new();
    for i in order {
        let want = desired[i];
        let anchor = wanted[i].0.stands.anchor();
        let free = |r: &egui::Rect, taken: &[egui::Rect]| {
            room.contains_rect(*r)
                && !taken
                    .iter()
                    .any(|t| t.expand(CALLOUT_GAP / 2.0).intersects(r.shrink(0.5)))
                && !leaders
                    .iter()
                    .any(|leader| crosses(*leader, r.expand(CALLOUT_GAP / 2.0)))
                // Its own leader passes under no rect taken but its own
                // anchor's square, where it starts.
                && anchor.is_none_or(|at| {
                    taken
                        .iter()
                        .filter(|t| !t.contains(at))
                        .all(|t| !crosses([at, r.clamp(at)], *t))
                })
        };
        // Beside every rect taken, on each of its four sides, from the
        // place wanted and from each of those once more: two moves reach
        // a corner between two taken rects.
        let beside = |from: egui::Rect, taken: &[egui::Rect]| -> Vec<egui::Rect> {
            let size = from.size();
            let mut out = Vec::with_capacity(4 * taken.len());
            for t in taken {
                out.push(egui::Rect::from_min_size(
                    egui::pos2(from.left(), t.top() - CALLOUT_GAP - size.y),
                    size,
                ));
                out.push(egui::Rect::from_min_size(
                    egui::pos2(from.left(), t.bottom() + CALLOUT_GAP),
                    size,
                ));
                out.push(egui::Rect::from_min_size(
                    egui::pos2(t.left() - CALLOUT_GAP - size.x, from.top()),
                    size,
                ));
                out.push(egui::Rect::from_min_size(
                    egui::pos2(t.right() + CALLOUT_GAP, from.top()),
                    size,
                ));
            }
            out.into_iter().map(inside).collect()
        };
        let first = inside(want);
        let mut candidates = vec![first];
        let once = beside(first, &taken);
        for c in &once {
            if !free(c, &taken) {
                candidates.extend(beside(*c, &taken));
            }
        }
        candidates.extend(once);
        let away = |r: &egui::Rect| {
            let d = r.min - want.min;
            d.x.abs() + d.y.abs()
        };
        // Nearest first, so the first that is free is the one: whether a
        // place is free is the dear question.
        candidates.sort_by(|a, b| away(a).total_cmp(&away(b)));
        let best = candidates.into_iter().find(|c| free(c, &taken));
        if let Some(best) = best {
            taken.push(best);
            if let Some(at) = anchor {
                leaders.push([at, best.clamp(at)]);
            }
            placed[i] = Some(best);
        }
    }
    placed
}

/// The type the picture's own labels are written in: the bearings' and
/// the captions'.
pub(super) fn label_font() -> egui::FontId {
    egui::FontId::proportional(12.0)
}

/// The corner the bearings' triad is drawn in, from the view's lower
/// left.
const TRIAD_CORNER: egui::Vec2 = egui::vec2(88.0, 88.0);

/// Half the height of the ticks at the scale bar's ends.
const SCALE_TICK: f32 = 4.0;

/// **The scale bar as it is drawn**, from end to end, its figure over it.
struct ScaleDrawn {
    ends: [egui::Pos2; 2],
    figure: std::sync::Arc<egui::Galley>,
    /// The figure's upper left corner.
    figure_at: egui::Pos2,
}

impl ScaleDrawn {
    /// The bar with its ticks and its figure.
    fn place(&self) -> egui::Rect {
        let bar = egui::Rect::from_two_pos(self.ends[0], self.ends[1]);
        let figure = egui::Rect::from_min_size(self.figure_at, self.figure.size());
        bar.expand2(egui::vec2(0.0, SCALE_TICK)).union(figure)
    }
}

/// Where the bearings stand in the viewport `rect`: the triad's corner,
/// and the scale bar where there is one.
fn bearings_places(rect: egui::Rect, scale: Option<&ScaleDrawn>) -> Vec<egui::Rect> {
    let triad = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.bottom() - TRIAD_CORNER.y),
        TRIAD_CORNER,
    );
    [triad]
        .into_iter()
        .chain(scale.map(ScaleDrawn::place))
        .collect()
}

/// **The viewport's bearings**, painted over the picture: an
/// orientation triad in the lower-left corner — each world axis drawn
/// from one centre the way it points on screen, labelled, the ones
/// pointing away dimmed — and a scale bar in the lower-right, the
/// length it spans at the orbit's target said in `notation`'s unit.
/// The picture is fitted to whatever is drawn, so without these a small
/// part and a large one look the same. The bar is measured through
/// `view`, the pane's ([`DisplayView::screen`]); none without one. Answers
/// where they stand ([`bearings_places`]).
fn paint_bearings(
    ui: &egui::Ui,
    rect: egui::Rect,
    (camera, view): (&Camera, Option<screen::View>),
    pixels_per_point: f64,
    notation: crate::props::Notation,
) -> Vec<egui::Rect> {
    let painter = ui.painter_at(rect);
    let ink = ui.visuals().text_color();
    let dim = ui.visuals().weak_text_color();
    let font = label_font();
    let reach = 26.0_f32;
    let centre = rect.left_bottom() + egui::vec2(reach + 18.0, -(reach + 18.0));
    let mut axes = triad(camera);
    // The far ones first, so the near ones are drawn over them.
    axes.sort_by_key(|&(_, _, away)| !away);
    for (name, [dx, dy], away) in axes {
        let tip = centre + egui::vec2(dx as f32, dy as f32) * reach;
        let colour = if away { dim } else { ink };
        painter.line_segment([centre, tip], egui::Stroke::new(1.5, colour));
        let label = centre + egui::vec2(dx as f32, dy as f32) * (reach + 9.0);
        painter.text(
            label,
            egui::Align2::CENTER_CENTER,
            name,
            font.clone(),
            colour,
        );
    }
    // The bar's room: the pane's width less the triad's corner and the
    // margins, so a narrow pane keeps it inside.
    let room = f64::from(rect.width()) - f64::from(2.0 * (reach + 18.0)) - 18.0 - 8.0;
    let unit = notation.length.def();
    let scale = view
        .and_then(|view| view.screen_metres_at(camera.target(), pixels_per_point))
        .and_then(|metres_per_point| scale_bar(metres_per_point, unit, room))
        .map(|(metres, points)| {
            let right = rect.right_bottom() + egui::vec2(-18.0, -22.0);
            let left = right - egui::vec2(points as f32, 0.0);
            let said =
                crate::props::computed_text(pncad::document::Dimension::Length, metres, notation);
            let figure = painter.layout_no_wrap(said, font, ink);
            let over = egui::pos2((left.x + right.x) * 0.5, left.y - 6.0);
            ScaleDrawn {
                ends: [left, right],
                figure_at: over - egui::vec2(figure.size().x * 0.5, figure.size().y),
                figure,
            }
        });
    if let Some(scale) = &scale {
        let stroke = egui::Stroke::new(1.5, ink);
        painter.line_segment(scale.ends, stroke);
        for end in scale.ends {
            let tick = egui::vec2(0.0, SCALE_TICK);
            painter.line_segment([end - tick, end + tick], stroke);
        }
        painter.galley(scale.figure_at, scale.figure.clone(), ink);
    }
    bearings_places(rect, scale.as_ref())
}

/// The doors' profile previews, as each door holds one.
type Previews = ProfileDoors<Option<Result<sketch::ProfilePreview, sketch::PreviewError>>>;

/// What each door's fillet steps construct, taken with its preview.
type Constructions = ProfileDoors<Option<sketch::Construction>>;

/// How many legs a full turn of a construction circle is drawn with.
const CONSTRUCTION_LEGS_PER_TURN: u32 = 96;

/// **Each door's construction, appended to a lane**: per fillet step
/// ([`sketch::Construction`]), the sides its fit was handed and its
/// answer — the fillet circle where it resolved, the circle that
/// overran where the anchor fit refused it — and a mark at each corner
/// a refusal names: the geometry the kept pieces were cut from, drawn
/// whether or not the step's fit refused, since a refusal is when it is
/// needed.
///
/// A circle is drawn as a full turn. A line side is drawn on the side
/// of its anchor the fit reads it from — ahead of an incoming side's,
/// behind an arrival's — as far as the step's circles reach from the
/// anchor, or four fillet radii where the step has none. Each side
/// carries a heading mark at its anchor, sized against `view` (none
/// without one): the point the fit anchors it at and the way the path
/// travels it, which is what a refusal about the wrong side names. A
/// refused corner is a cross on its diagonals, and an overrunning
/// circle's tangent points a cross square to the plane, at the same
/// size.
fn push_constructions(
    lane: &mut marks::LegLane,
    constructions: &Constructions,
    view: Option<screen::View>,
) {
    use pncad::profile::path::program::{Carrier, FilletFit};
    for built in constructions.as_ref().into_array().into_iter().flatten() {
        let plane = &built.plane;
        let tick_at = |at: pncad::geom_core::Point2<f64>| {
            view.and_then(|view| view.screen_metres_at(plane.to_world(at), TIP_MARK_PX))
        };
        for step in &built.steps {
            let (answer, tangents): (Vec<Carrier<f64>>, Vec<_>) = match &step.fit {
                Some(FilletFit::Fillet(fillet)) => (vec![*fillet], Vec::new()),
                Some(FilletFit::Overrun(overruns)) => (
                    overruns.iter().map(|o| o.circle).collect(),
                    overruns.iter().flat_map(|o| o.tangents).collect(),
                ),
                None => (Vec::new(), Vec::new()),
            };
            let sides: Vec<(Carrier<f64>, bool)> = core::iter::once((step.incoming, true))
                .chain(step.arrival.map(|arrival| (arrival, false)))
                .collect();
            let carriers: Vec<Carrier<f64>> = sides
                .iter()
                .map(|(carrier, _)| *carrier)
                .chain(answer.iter().copied())
                .collect();
            let reach = |from: pncad::geom_core::Point2<f64>| {
                carriers
                    .iter()
                    .filter_map(|other| match *other {
                        Carrier::Circle { centre, radius, .. } => {
                            Some(from.distance(centre) + radius)
                        }
                        Carrier::Line { .. } => None,
                    })
                    .reduce(f64::max)
                    .unwrap_or(4.0 * step.radius.abs())
            };
            for carrier in &carriers {
                if let Carrier::Circle { centre, radius, .. } = *carrier {
                    push_circle(lane, plane, centre, radius);
                }
            }
            for &(carrier, ahead) in &sides {
                let (anchor, heading) = match carrier {
                    Carrier::Circle {
                        centre,
                        anchor,
                        winding,
                        ..
                    } => {
                        let out = (anchor - centre).normalize();
                        let ccw = [-out.y, out.x];
                        let heading = match winding {
                            pncad::profile::ArcSweep::Ccw => ccw,
                            pncad::profile::ArcSweep::Cw => [-ccw[0], -ccw[1]],
                        };
                        (anchor, heading)
                    }
                    Carrier::Line { anchor, dir } => {
                        let dir = dir.get();
                        let length = if ahead { reach(anchor) } else { -reach(anchor) };
                        push_segment(
                            lane,
                            plane,
                            [anchor.x, anchor.y],
                            [anchor.x + dir.x * length, anchor.y + dir.y * length],
                        );
                        (anchor, [dir.x, dir.y])
                    }
                };
                if let Some(tick) = tick_at(anchor) {
                    push_heading_mark(lane, plane, [anchor.x, anchor.y], heading, tick);
                }
            }
            for at in tangents {
                if let Some(tick) = tick_at(at) {
                    push_cross(lane, plane, [at.x, at.y], [1.0, 0.0], tick);
                }
            }
        }
        for &at in &built.refused_corners {
            if let Some(tick) = tick_at(at) {
                let diagonal = core::f64::consts::FRAC_1_SQRT_2;
                push_cross(lane, plane, [at.x, at.y], [diagonal, diagonal], tick);
            }
        }
    }
}

/// A cross through `here`, its arms along the unit `heading` and square
/// to it, each a mark length `tick` across.
fn push_cross(
    lane: &mut marks::LegLane,
    plane: &pncad::profile::SketchPlane<f64>,
    here: [f64; 2],
    heading: [f64; 2],
    tick: f64,
) {
    let at_offset = offsets(here, heading, tick);
    push_segment(lane, plane, at_offset(-0.5, 0.0), at_offset(0.5, 0.0));
    push_segment(lane, plane, at_offset(0.0, -0.5), at_offset(0.0, 0.5));
}

/// A full turn of the circle about `centre` of `radius`, in
/// [`CONSTRUCTION_LEGS_PER_TURN`] legs.
fn push_circle(
    lane: &mut marks::LegLane,
    plane: &pncad::profile::SketchPlane<f64>,
    centre: pncad::geom_core::Point2<f64>,
    radius: f64,
) {
    let at = |k: u32| {
        // period: angle — an angle by construction at f64, where Period::angle() would read the
        // same τ
        let turn = std::f64::consts::TAU * f64::from(k) / f64::from(CONSTRUCTION_LEGS_PER_TURN);
        [
            centre.x + radius * pncad::geom_core::Real::cos(turn),
            centre.y + radius * pncad::geom_core::Real::sin(turn),
        ]
    };
    for k in 0..CONSTRUCTION_LEGS_PER_TURN {
        push_segment(lane, plane, at(k), at(k + 1));
    }
}

/// Each door's preview that drew. A door with no preview taken, or
/// whose preview failed to replay, draws nothing; the form says why.
fn drawn_previews(previews: &Previews) -> impl Iterator<Item = &sketch::ProfilePreview> {
    previews
        .as_ref()
        .into_array()
        .into_iter()
        .filter_map(|preview| preview.as_ref()?.as_ref().ok())
}

/// **Each drawn preview's loops, appended to a lane**
/// ([`push_preview`]): the profile being authored, drawn where it
/// would land.
///
/// The form's loops are on a sketch plane, so they HAVE a place: the
/// wireframe goes in the viewport, at that place, rather than into a
/// pane of its own — a preview beside the model cannot show whether
/// the shape is the right size and in the right spot relative to what
/// is already there. Both doors of the one profile editor draw the same
/// way, in the probe mark, never the selection mark, because a preview
/// is not in the document (`EdgeOverlay::preview`). A loop whose replay
/// refused a step draws the prefix before it, and one that replayed
/// but does not VALIDATE draws whole: both are cases where looking at
/// it is the whole point. The edit door's preview draws only while it
/// stands `edit_in_place` ([`CameraFrame::edit_in_place`]): otherwise
/// its node is drawn as the document has it.
pub(crate) fn push_previews(lane: &mut marks::LegLane, previews: &Previews, edit_in_place: bool) {
    let loops = ProfileDoors {
        create: previews.create.as_ref(),
        edit: previews.edit.as_ref().filter(|_| edit_in_place),
    };
    for drawn in (loops.into_array().into_iter()).filter_map(|p| p?.as_ref().ok()) {
        push_preview(lane, drawn);
    }
}

/// **Each drawn preview's step marks, appended to a lane**
/// ([`push_step_marks`]).
pub(crate) fn push_previews_marks(
    lane: &mut marks::LegLane,
    previews: &Previews,
    view: Option<screen::View>,
    lit: &[pncad::geom_core::Point3<f64>],
) {
    for drawn in drawn_previews(previews) {
        push_step_marks(lane, drawn, view, lit);
    }
}

/// Land a fold: take the camera it reached, and show the refusal that
/// stopped it.
///
/// **The one place a camera event becomes application state** — the
/// camera a fold reached and the refusal that stopped it. Both the
/// toolbar's single operations and the viewport's event stream come
/// through here, so what a fold says has one implementation.
///
/// What it says is [`frame::fold_status`]'s to decide, and a clean fold
/// says NOTHING: a camera is the fastest-moving writer the status line
/// has, and one that assigned the line on every clean fold would erase
/// the news of whichever writer shares its frame — including, on the
/// frame a document lands, the landing's own.
pub(crate) fn land(
    camera: &mut Camera,
    notices: &mut Vec<frame::Message>,
    status: &mut Option<frame::Message>,
    folded: &camera::Folded,
) {
    *camera = folded.camera;
    // Both halves of the verdict, each by its own route
    // ([`frame::deliver`]): a refused fold is NEWS and joins this
    // frame's notices, where the ranking can weigh it against whatever
    // else the frame produced; a clean fold RETIRES the camera
    // sentence and reaches the field directly, because a notice cannot
    // un-say anything.
    frame::deliver(notices, status, frame::fold_status(folded));
}

pub(crate) use composed::{Composed, frame_marks};

/// **The marks a frame draws, and the one door that makes them.** A
/// module of its own so that its fields are private even to the rest
/// of this pane: [`Composed`] has no public constructor and no
/// `Default`, so a frame cannot hand the renderer marks it did not
/// gather held picks for.
mod composed {
    use super::{Across, PlaneDrawn};
    use crate::display::DisplayView;
    use crate::marks::{self, EdgeOverlay, Highlight};
    use crate::pickindex::PickIndex;
    use crate::placement::Offered;
    use crate::session::DocSession;
    use crate::tools::Tools;

    /// **What a frame marks, as the renderer takes it** — minted only by
    /// [`frame_marks`]. A value per frame, never kept.
    #[derive(Debug)]
    pub(crate) struct Composed {
        highlight: Highlight,
        edges: EdgeOverlay,
    }

    impl Composed {
        /// The patch marks.
        pub(crate) fn highlight(&self) -> &Highlight {
            &self.highlight
        }

        /// The edge marks and the other world-space lanes.
        pub(crate) fn edges(&self) -> &EdgeOverlay {
            &self.edges
        }

        /// Add a failure's site lane: the lit edges' and vertices' legs
        /// under this frame's display (`marks::SiteMark::segments`), the
        /// faces being in the scene's corners (`ViewerApp::sync_scene`,
        /// which took the mark once for the frame).
        pub(crate) fn with_site(mut self, site: Vec<[f32; 3]>) -> Self {
            self.edges.site = site;
            self
        }

        /// Add the lines of a tool that measures its own picks, over the
        /// lanes ([`Self::with_lanes`]): those a click takes as an offer, the
        /// axes it does not in the profile's own colour, as the pieces it
        /// does not take are, and the one the pointer is on lit, shown
        /// through whatever is in front of it since a click there takes it
        /// all the same.
        pub(crate) fn with_picks(mut self, picks: Option<&super::PickLines>) -> Self {
            if let Some(picks) = picks {
                let first = marks::PairRole::First as usize;
                self.edges.offered[first].extend(&picks.offered);
                self.edges.profiles.extend(&picks.refused);
                self.edges.given[first].extend(&picks.held);
                self.edges.given[first].extend(&picks.lit);
                self.edges.hovered.extend(&picks.lit);
            }
            self
        }

        /// Add the lanes a pick implies nothing about — the committed
        /// profiles, the preview and its construction — which the pane
        /// composes itself.
        pub(crate) fn with_lanes(
            mut self,
            profiles: Vec<[f32; 3]>,
            preview: Vec<[f32; 3]>,
            construction: Vec<[f32; 3]>,
        ) -> Self {
            self.edges.profiles = profiles;
            self.edges.preview = preview;
            self.edges.construction = construction;
            self
        }

        /// Add the failed profiles' lanes: the loops they wrote, and
        /// the place on them each failure names ([`super::CommittedLanes`]).
        pub(crate) fn with_stand_ins(mut self, loops: Vec<[f32; 3]>, lit: Vec<[f32; 3]>) -> Self {
            self.edges.stand_ins = loops;
            self.edges.site.extend(lit);
            self
        }

        /// `edges` alone, for the renderer's own rows — a test door, so a
        /// frame cannot reach it.
        #[cfg(test)]
        pub(crate) fn of_edges(edges: EdgeOverlay) -> Self {
            Self {
                highlight: Highlight::default(),
                edges,
            }
        }

        /// Nothing marked and no lanes, for the renderer's own rows —
        /// a test door, so a frame cannot reach it.
        #[cfg(test)]
        pub(crate) fn nothing() -> Self {
            Self {
                highlight: Highlight::default(),
                edges: EdgeOverlay::default(),
            }
        }
    }

    /// **Everything this frame marks about picks**: [`marks::compose`]
    /// over the session's selection and hover, and every pick a form or
    /// a tool holds — gathered here and nowhere else.
    ///
    /// With no index for the picture on screen there is nothing to mark
    /// against, and nothing is lit.
    ///
    /// The seated tools hold NODES, and no mark draws a held node
    /// (`work/doors/a-seated-tools-held-node-is-drawn-nowhere`).
    ///
    /// A clearance row's witness pair is marked while the row is the
    /// selection or `row_hovered` names it ([`marks::witness`]).
    /// `candidates` are the corners the pick asks for ([`super::asked_corners`]).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn frame_marks(
        on_screen: Option<&PickIndex>,
        display: &DisplayView,
        session: &DocSession,
        tools: &Tools,
        create_drawn: bool,
        row_hovered: Option<pncad::document::RecipeNodeId>,
        candidates: &[crate::session::VertexSelection],
        planes: &super::PlanesDrawn,
    ) -> Composed {
        let Some(index) = on_screen else {
            return Composed {
                highlight: Highlight::default(),
                edges: EdgeOverlay::default(),
            };
        };
        // One tool is open at a time, so the mirror's or the split's
        // plane, the re-pick tool's one face and the assertion tool's
        // face seats share these two slots.
        let cutting = tools.plane_seats();
        let plane = cutting
            .and_then(crate::combine::PlaneSeats::face)
            .or_else(|| tools.repick().and_then(crate::combine::RepickTool::face));
        let [a, b] = match (plane, tools.assertion()) {
            (Some(plane), _) => [Some(plane), None],
            (None, Some(tool)) if tool.mould().is_none() => [tool.face(0), tool.face(1)],
            (None, _) => [None, None],
        };
        let editor = tools.placement();
        let pairs = editor
            .map(crate::placement::PlacementEditor::lit_pairs)
            .unwrap_or_default();
        let mut faces = [
            tools
                .on_face()
                .filter(|_| create_drawn)
                .and_then(crate::onface::OnFaceTool::face)
                .map(crate::nodes::HeldPick::face),
            a,
            b,
        ];
        // A tool that holds a list of faces holds nothing else but a
        // draft's neutral plane or a mould's pull, which goes first: the
        // list's take the slots left, and the scene's focus lights the
        // whole of it.
        if let Some(list) = tools.faces() {
            let neutral = tools
                .draft()
                .and_then(crate::drafttool::DraftTool::neutral_face)
                .or_else(|| tools.mould()?.pull_face());
            for (slot, face) in faces
                .iter_mut()
                .zip(neutral.into_iter().chain(list.picks()))
            {
                *slot = Some(face);
            }
        }
        let held = marks::Held {
            faces,
            edges: tools.edges().and_then(crate::blend::BlendTool::held_edges),
            pairs: &pairs,
            candidates,
        };
        // The axis tool's lines run along the outline of the profile that is
        // selected, and are what is asked about: nothing is marked under
        // them.
        let selection = match tools.axis() {
            Some(_) => &crate::session::Selection::None,
            None => session.selection(),
        };
        let (mut highlight, mut edges) =
            marks::compose(index, display, selection, session.hover(), &held);
        let selected = match selection {
            crate::session::Selection::Node(node) => Some(*node),
            _ => None,
        };
        if let Some(node) = selected {
            edges
                .selected_outline
                .extend(planes.slant.of(index, display, session, node));
        }
        let rows = [
            (selected, marks::WitnessLit::Selected),
            (
                row_hovered.filter(|&row| Some(row) != selected),
                marks::WitnessLit::Hovered,
            ),
        ];
        for (row, lit) in rows {
            if let Some(witnessed) = row.and_then(|row| session.witness(row)) {
                marks::witness(
                    index,
                    display,
                    &witnessed,
                    lit,
                    (&mut highlight, &mut edges),
                );
            }
            if let (Some(failure), Some(landed)) = (
                row.and_then(|row| session.mould_failure(row)),
                session.landed_pair(),
            ) {
                marks::undercut(
                    index,
                    display,
                    landed,
                    &failure,
                    lit,
                    (&mut highlight, &mut edges),
                );
            }
        }
        if let (Some(editor), Some(landed)) = (editor, session.landed_pair()) {
            let legs = |pair: &marks::Paired, gives: &marks::Gives| {
                marks::given(index, display, landed.1, session.tol(), &pair.what, gives)
            };
            for pair in &pairs {
                if let Some(gives) = &pair.gives {
                    edges.given[pair.role as usize].extend(legs(pair, gives));
                }
            }
            // One held already is drawn as held.
            if let Some(Offered::Seats(pair)) = session
                .hover()
                .and_then(|over| editor.offered(Some(landed), over))
                && !pairs.contains(&pair)
            {
                edges.offered[pair.role as usize] = match &pair.gives {
                    Some(gives) => legs(&pair, gives),
                    None => marks::drawn_legs(index, display, &pair.what),
                };
            }
        }
        // No placement editor is open beside a tool that takes a plane, so
        // its plane takes the first role's lanes.
        if let Some(landed) = session.landed_pair() {
            let role = marks::PairRole::First as usize;
            // The hover is a pick of the picture, so it is read of the
            // document the picture is of.
            let hovered = session.hover().map(|over| over.selection());
            let (held, clicked) = match (cutting, tools.draft()) {
                (Some(seats), _) => (
                    Across::cutting(seats),
                    hovered.and_then(|over| Across::cutting(&seats.clicked(landed.0, &over))),
                ),
                (None, Some(tool)) => (
                    Across::drafting(landed.0, tool),
                    hovered.and_then(|over| {
                        let clicked = tool.clicked(landed.0, &over, Some(landed.1));
                        Across::drafting(landed.0, &clicked)
                    }),
                ),
                (None, None) => match tools.mould() {
                    Some(mould) => (
                        Across::releasing(landed.0, mould),
                        hovered.and_then(|over| {
                            let clicked = mould.clicked(landed.0, &over, Some(landed.1));
                            Across::releasing(landed.0, &clicked)
                        }),
                    ),
                    None => (
                        tools
                            .repick()
                            .and_then(|tool| Across::pulling(landed, tool)),
                        None,
                    ),
                },
            };
            // The plane held already is drawn as held, unless the click would
            // turn its arrow round: then it is drawn as the click leaves it.
            let plane = |across: &Option<Across>| across.as_ref().map(|at| at.plane.clone());
            let arrow = |across: &Option<Across>| across.as_ref().map(|at| at.arrow);
            let turns = clicked.is_some()
                && plane(&clicked) == plane(&held)
                && arrow(&clicked) != arrow(&held);
            let held = held.filter(|_| !turns);
            let clicked = clicked.filter(|clicked| plane(&held).as_ref() != Some(&clicked.plane));
            let legs = |drawn: &PlaneDrawn, across: Option<Across>| {
                across.map_or_else(Vec::new, |across| {
                    drawn.legs(index, display, session, across)
                })
            };
            edges.given[role].extend(legs(&planes.held, held));
            if let Some(clicked) = clicked {
                edges.offered[role] = legs(&planes.hovered, Some(clicked));
            }
        }
        Composed { highlight, edges }
    }
}

/// **The planes drawn for a split, a mirror or a draft**, the held one and
/// the one that a click would give, and the line of a selected leaning
/// extrude, each kept while nothing that it is drawn by changes: drawing
/// one maps every vertex of the bodies it is drawn across.
#[derive(Default)]
pub(crate) struct PlanesDrawn {
    held: PlaneDrawn,
    hovered: PlaneDrawn,
    slant: SlantDrawn,
}

/// A selected extrude's line ([`marks::slant_line`]), by the landed run
/// and what it is drawn by: the picture's meshes, where the view draws
/// them, and the extrude.
#[derive(Default)]
struct SlantDrawn(
    crate::generation::GenerationMemo<
        (PictureKey, crate::display::BodiesView, RecipeNodeId),
        Vec<[f32; 3]>,
        crate::generation::Landed,
    >,
);

impl SlantDrawn {
    /// The line `node` runs along, where it is a leaning extrude; none
    /// while the run has no result for it, whose body it is drawn across.
    fn of(
        &self,
        index: &PickIndex,
        display: &DisplayView,
        session: &crate::session::DocSession,
        node: RecipeNodeId,
    ) -> Vec<[f32; 3]> {
        let (Some(landed), Some(run)) = (session.landed_pair(), session.landed()) else {
            return Vec::new();
        };
        if session.waits_for(node).is_some() {
            return Vec::new();
        }
        let key = (index.key(), display.of_bodies(), node);
        self.0.get_or(run, &key, || {
            marks::slant_line(index, display, landed, node)
        })
    }
}

/// One such plane's legs, by the landed run and [`PlaneKey`].
#[derive(Default)]
struct PlaneDrawn(
    crate::generation::GenerationMemo<PlaneKey, Vec<[f32; 3]>, crate::generation::Landed>,
);

/// **What a plane is drawn by**, beside the landed run: the picture's
/// meshes, where the view draws them, and what is held.
#[derive(Clone, PartialEq)]
struct PlaneKey {
    picture: PictureKey,
    bodies: crate::display::BodiesView,
    across: Across,
}

/// **A plane a tool holds, and the body it is drawn across.**
#[derive(Clone, PartialEq)]
struct Across {
    plane: crate::session::ToolPlane,
    /// Which way the arrow on it points: along its normal, but for a
    /// draft's, which is the pull.
    arrow: crate::session::PullSense,
    body: Option<(RecipeNodeId, pncad::document::Operand)>,
}

impl Across {
    /// The plane of a split or a mirror; `None` while it holds none.
    fn cutting(seats: &crate::combine::PlaneSeats) -> Option<Self> {
        Some(Self {
            plane: seats.taken()?,
            arrow: crate::session::PullSense::AlongTheNormal,
            body: seats.body(),
        })
    }

    /// The neutral plane of a draft, across the body it drafts; `None`
    /// while it holds none.
    fn drafting(doc: &Doc<ProfileProgram>, tool: &crate::drafttool::DraftTool) -> Option<Self> {
        Some(Self {
            plane: tool.neutral()?,
            arrow: tool.sense(),
            body: tool.on().map(|on| Self::whole(doc, on)),
        })
    }

    /// The plane that the pull of a claim about a mould is square to,
    /// across the body it is of; `None` while it holds none.
    fn releasing(doc: &Doc<ProfileProgram>, mould: &crate::mouldtool::MouldSeats) -> Option<Self> {
        Some(Self {
            plane: mould.pull()?,
            arrow: crate::session::PullSense::AlongTheNormal,
            body: mould.on().map(|on| Self::whole(doc, on)),
        })
    }

    /// The pull of a draft whose pull or neutral plane is re-picked
    /// ([`crate::combine::RepickTool::pull`]), on the plane it is square to.
    fn pulling(
        (doc, eval): (&Doc<ProfileProgram>, &pncad::document::Evaluation<f64>),
        tool: &crate::combine::RepickTool,
    ) -> Option<Self> {
        let (plane, arrow, drafted) = tool.pull(doc, eval)?;
        Some(Self {
            plane,
            arrow,
            body: drafted.map(|on| Self::whole(doc, on)),
        })
    }

    /// The drawn body `on` as [`marks::plane_across`] takes one.
    fn whole(
        doc: &Doc<ProfileProgram>,
        on: crate::nodes::DrawnBody,
    ) -> (RecipeNodeId, pncad::document::Operand) {
        let (at, port) = crate::world::seat_read(doc, on.node(), Some(on.body()));
        (on.node(), crate::seats::Output::named(port).read(at))
    }
}

impl PlaneDrawn {
    /// `across`, drawn ([`marks::plane_across`]); empty where it is not
    /// drawn.
    fn legs(
        &self,
        index: &PickIndex,
        display: &DisplayView,
        session: &crate::session::DocSession,
        across: Across,
    ) -> Vec<[f32; 3]> {
        let (Some(landed), Some(run)) = (session.landed_pair(), session.landed()) else {
            return Vec::new();
        };
        let key = PlaneKey {
            picture: index.key(),
            bodies: display.of_bodies(),
            across,
        };
        self.0.get_or(run, &key, || {
            let Across { plane, arrow, body } = &key.across;
            session
                .plane_taken(plane)
                .map_or_else(Vec::new, |mut taken| {
                    if *arrow == crate::session::PullSense::AgainstTheNormal {
                        taken.normal = -taken.normal;
                    }
                    marks::plane_across(index, display, landed, &taken, body.as_ref())
                })
        })
    }
}

/// **The vertices the focused mate's empty point seats ask for**, gathered
/// once a frame: the pick reaches further for them, and the marks draw
/// them. Each corner on a side with such a seat
/// ([`PlacementEditor::point_candidates`]), and, where the side has its
/// rim and no corner is on that, the rim's joints
/// ([`PlacementEditor::rims_without_a_point`], [`PickIndex::rim_joints`]).
///
/// [`PlacementEditor::point_candidates`]: crate::placement::PlacementEditor::point_candidates
/// [`PlacementEditor::rims_without_a_point`]: crate::placement::PlacementEditor::rims_without_a_point
pub(crate) fn asked_corners(
    on_screen: Option<&PickIndex>,
    display: &DisplayView,
    session: &crate::session::DocSession,
    tools: &crate::tools::Tools,
) -> Vec<crate::session::VertexSelection> {
    match (on_screen, tools.placement()) {
        (Some(index), Some(editor)) => {
            let eval = session.evaluation();
            let corners = index.drawn_corners(display);
            let mut asked = editor.point_candidates(session.doc(), eval, corners);
            if let Some(eval) = eval {
                for rim in editor.rims_without_a_point() {
                    asked.extend(index.rim_joints(eval, &rim));
                }
            }
            asked
        }
        _ => Vec::new(),
    }
}

/// The index the picture on screen was drawn FROM, or `None` when the
/// index in hand describes some other picture.
///
/// # Why a read of the index can need this and not the evaluation
///
/// `ViewerBehavior::index` is the index for the document the session
/// has landed. `ViewerBehavior::scene` is the mesh on screen, which is
/// that index's picture on almost every frame and is NOT whenever a
/// scene rebuild refused: `ViewerApp::sync_scene` then draws nothing
/// and keys the scene to no index, so a landed index over a refused
/// rebuild stands beside a picture no index minted, and nothing retries
/// while the display and the focus hold still. The startup mesh is the
/// same shape: no index minted its corners.
///
/// Three reads care. Two of them have a pick **id** for their
/// currency:
///
/// - resolving an id the id pass produced, which is a word of the id
///   map of whichever index minted the picture's corners; and
/// - minting ids or world-space segments for the picture to draw over
///   itself, where the shader compares them against those same
///   corners.
///
/// Both are false-by-construction across two pictures, and the first
/// writes its falsehood to the status line as *the two picking paths
/// disagree* — a sentence issue #1097 §4 tells an operator to read as
/// an `R32Uint` clear fault, so a wrong subsystem gets named.
///
/// The third is the **pick**, and it asks for a different reason.
///
/// **The whole key, not the generation.** An index is keyed by a
/// [`PictureKey`] and so is its id map: a δ typed while the picture
/// stands rebuilds the index at the same generation, over a different
/// tessellation, with a different alphabet. A generation-only check
/// reads as co-identity and is not it, so the question goes to
/// [`PickIndex::current_for`], the one door that answers *does this
/// index describe this picture* — and the key is one value, so that
/// door cannot be handed half of it.
///
/// **The pick path asks too, and what it does on `None` is
/// different.** A click asks what is under the cursor in the
/// DOCUMENT, and resolves it through the index and the evaluation
/// with no id and no mesh in sight — so nothing about it is false by
/// construction, and the reason it is gated is a product ruling
/// rather than a correctness one: an answer about geometry the screen
/// is not showing selects something the user cannot see, and Ev ruled
/// on 2026-09-15 that the click is refused instead. The picture-side
/// reads skip silently on `None`, because a mark nobody can draw is
/// nothing to say; the pick path refuses TYPED, because a click is an
/// act the user made and got nothing for
/// ([`crate::pickcache::NotIndexed::AnotherPicture`]).
pub(crate) fn drawn_index(
    index: Option<&PickIndex>,
    scene_key: Option<PictureKey>,
) -> Option<&PickIndex> {
    index.filter(|index| index.current_for(scene_key))
}

/// **Whether a pick action is skipped this frame**: a hover over an
/// unchanged picture at an unmoved cursor, whose answer the session is
/// taken to hold already. A click never skips: it is an ACTION, not an
/// observation.
fn skips_the_ray(action: PickAction, step: IdStep) -> bool {
    step == IdStep::Hold && matches!(action, PickAction::Hover(_))
}

/// **Whether this frame's pick actions ask the ray at `cursor`**, and
/// so say what it refuses there through [`frame::pick_refusal`].
///
/// The loop that performs the actions skips by [`skips_the_ray`] and
/// this reads the same rule, so the two cannot disagree about which
/// frames the pick path spoke on.
fn ray_asked_at(actions: &[PickAction], step: IdStep, cursor: [f64; 2]) -> bool {
    actions.iter().any(|&action| {
        !skips_the_ray(action, step)
            && match action {
                PickAction::Hover(at) | PickAction::Select(at) => at == cursor,
                // Clearing the hover asks the ray nothing.
                PickAction::ClearHover => false,
            }
    })
}

/// Everything the ray path is asked beside the index: one cursor over
/// one evaluation, through one camera, under one display view.
#[derive(Clone, Copy)]
struct RayQuestion<'a> {
    /// The landed document `eval` answers, which the news speaks from.
    doc: &'a Doc<ProfileProgram>,
    eval: &'a Evaluation<f64>,
    camera: &'a Camera,
    viewport: ViewportSize,
    cursor: [f64; 2],
    display: &'a DisplayView,
}

/// **What the cursor comparison says this frame**, in the order it
/// happened: the ray path's refusal when nobody else said it, then
/// what the id answer amounts to ([`idpass::IdNews`]) — the two
/// picking paths' disagreement, an id the picture does not draw said
/// beside a refusal, or a readback that answered nothing, said beside
/// whatever the ray answered. Empty when there is nothing to say.
///
/// The ray answer travels to [`idpass::compare`] typed, because a
/// refusal is not a miss: that function compares nothing against a
/// refused ray path rather than reading it as "the ray named nothing".
///
/// **A refusal no pick action said this frame is said here.** The
/// refusal is the ray path's news, and it has words already
/// ([`frame::pick_refusal`]); the pick loop says them whenever it asks
/// the ray at this cursor, because `hovered_for` seeds through the
/// same un-projection and hit test as `faces_under_cursor`. It does
/// not ask on a frame it skips ([`skips_the_ray`]), and the skip reads
/// only the cursor and the picture — so a camera that moved under a
/// still cursor gets a ray nobody else asked. `ray_asked` is the pick
/// loop's own record of that ([`ray_asked_at`]), which is what keeps
/// the refusal said exactly once a frame: by the pick path when it
/// asked, here when it did not.
///
/// **The refusal does not take the id's place.** Both are news, about
/// different paths, and the frame joins its notices into one line, so
/// an id the picture has no name for rides after the refusal whoever
/// said it.
fn cursor_news(
    index: &PickIndex,
    question: RayQuestion<'_>,
    answer: Option<&idpass::IdReply>,
    outstanding: Option<u32>,
    ray_asked: bool,
) -> Vec<frame::Message> {
    let RayQuestion {
        doc,
        eval,
        camera,
        viewport,
        cursor,
        display,
    } = question;
    let from_ray = index.faces_under_cursor(eval, camera, viewport, cursor, display);
    let refusal = match &from_ray {
        Err(refusal) if !ray_asked => Some(frame::pick_refusal(refusal, (doc, eval))),
        _ => None,
    };
    let id_news = idpass::compare(index, display, answer, outstanding, from_ray.as_deref())
        .map(|news| news.notice((doc, eval)));
    refusal.into_iter().chain(id_news).collect()
}

/// Direction the light travels, world space; a unit vector over the
/// viewer's left shoulder.
const LIGHT_DIRECTION: [f32; 3] = [0.408_248_3, 0.408_248_3, -0.816_496_6];

/// Where the id of the picture's own widget is kept.
fn picture() -> egui::Id {
    egui::Id::new("viewer::pane::viewport::picture")
}

/// **Whether a press of `button` on the widget `on` can only move the
/// camera** by `map`: it is on the picture, with a button whose click
/// selects nothing.
pub(crate) fn only_moves_the_camera(
    ctx: &egui::Context,
    map: &input::InputMap,
    on: egui::Id,
    button: egui::PointerButton,
) -> bool {
    ctx.data(|data| data.get_temp::<egui::Id>(picture())) == Some(on)
        && viewer_button(button)
            .is_none_or(|button| !map.bindings.contains(&input::Binding::Click { button }))
}

/// Which button of the viewer's vocabulary an `egui` button denotes,
/// or `None` for one the viewer binds nothing to.
///
/// **The one place the toolkit's button set meets the viewer's**, and
/// the two are deliberately not the same set. [`input::PointerButton`]
/// names the buttons this viewer BINDS; `egui::PointerButton` names
/// the buttons a mouse can report, side buttons included.
///
/// **A side button gets `None` because there is nothing for it to
/// be.** [`input::InputMap::bindings`] names buttons from the three
/// main ones; no preset, preferences key or API call can name a
/// fourth; and the bindings follow mainstream CAD
/// ([`input::InputMap::DEFAULT`]), which has no side-button gesture. A variant for one would
/// be a word of the vocabulary that no sentence could use — and on
/// the web backend these two are the browser's back and forward.
/// Binding them is a product decision, and it arrives as a variant on
/// `input::PointerButton`, a binding field or preset that can name it,
/// and an arm here that stops saying `None`.
///
/// **The compiler holds the SET, and nothing more.** This match names
/// every `egui::PointerButton` and the enum is not `#[non_exhaustive]`,
/// so an egui that grows a sixth button makes it non-exhaustive;
/// [`egui_buttons`] is `NUM_POINTER_BUTTONS` long, so the same upgrade
/// fails its length. A version bump is the only moment the toolkit's
/// set can change, and it is the moment both of these fire. (Were egui
/// to become `#[non_exhaustive]`, the match half dies — `_ => None` is
/// then the only shape available — and the array's length is the whole
/// hold. Say so here on the day it happens.)
///
/// **Which button pairs with which is held by a ROW, not by the
/// compiler**, and it could not be otherwise: the pairing is a naming
/// decision with nothing to derive it from. Swapping two arms here
/// type-checks and changes what every mouse does.
/// `tests::the_pairing_is_the_one_this_module_intends` is the second
/// statement of the table that makes such an edit red, and the only
/// thing in the tree that can.
fn viewer_button(button: egui::PointerButton) -> Option<PointerButton> {
    match button {
        egui::PointerButton::Primary => Some(PointerButton::Primary),
        egui::PointerButton::Secondary => Some(PointerButton::Secondary),
        egui::PointerButton::Middle => Some(PointerButton::Middle),
        egui::PointerButton::Extra1 | egui::PointerButton::Extra2 => None,
    }
}

/// Every button `egui` can report.
///
/// A function rather than a `const` item, and its length is the
/// toolkit's own `NUM_POINTER_BUTTONS`: the compiler counts this list
/// against the declaration it mirrors, so it is not a hand-maintained
/// membership list and wants no row on
/// `crates/viewer/README.md`'s roster of those.
fn egui_buttons() -> [egui::PointerButton; egui::NUM_POINTER_BUTTONS] {
    [
        egui::PointerButton::Primary,
        egui::PointerButton::Secondary,
        egui::PointerButton::Middle,
        egui::PointerButton::Extra1,
        egui::PointerButton::Extra2,
    ]
}

/// Which modifier keys this viewport binds, in the order
/// [`ViewportEvent::Drag`] carries them: shift, then alt.
///
/// **The one place the toolkit's modifier state meets the viewer's.**
/// With [`scroll_event`] and [`pinch_event`] it says what this adapter
/// reads of a frame's modifier, wheel and magnification state and what
/// it drops, and [`pointer_events`] is where the three are read. The
/// toolkit offers five modifier fields and two scroll axes; this
/// viewport binds two of the five and one of the two, and the parts it
/// does not bind are named here and discarded rather than never
/// mentioned, because a part an adapter leaves out is
/// indistinguishable downstream from a part nobody touched.
///
/// **Two, because [`input::Held`] has two a binding can require**:
/// `shift` and `alt`. `ctrl`, `command` and `mac_cmd` are not
/// gestures in this viewport — no binding row, preset or preferences
/// key names one, and [`ViewportEvent::Drag`] carries a bare `shift`
/// and a bare `alt` and nothing else, so a ctrl-drag is a plain drag at every
/// reader downstream. Binding one arrives the way a side button's
/// would ([`viewer_button`]): a field on [`ViewportEvent::Drag`] that
/// can carry it, a binding that can name it, and a pattern here that
/// stops discarding it.
///
/// **The compiler holds the SET.** `egui::Modifiers` is a plain struct
/// and not `#[non_exhaustive]`, so a pattern over it must mention
/// every field the toolkit declares: the day egui grows a sixth
/// modifier this stops compiling, and someone answers for it in
/// writing. **A stop rather than a wall** — the error names the
/// missing field and offers `..` among its repairs, so what it buys is
/// that the answer is given HERE, on the day the field appears,
/// instead of being given by omission. It is the struct's form of the
/// exhaustive match
/// [`viewer_button`] makes over the toolkit's button enum, and it
/// fires at the same moment — a version bump, the only moment either
/// set can change. **It holds the set and nothing else**: which field
/// lands in which half of the returned pair is a naming decision with
/// nothing to derive it from, and swapping the two type-checks while
/// inverting every modified drag in the viewer.
/// `tests::a_drag_carries_the_two_modifiers_this_viewport_binds` is
/// what makes that edit red.
fn viewer_modifiers(modifiers: egui::Modifiers) -> (bool, bool) {
    let egui::Modifiers {
        shift,
        alt,
        ctrl: _,
        mac_cmd: _,
        command: _,
    } = modifiers;
    (shift, alt)
}

/// The scroll event this frame's wheel denotes, or `None` when the
/// wheel turned in no direction this viewport binds.
///
/// The other half of [`viewer_modifiers`]' decision: of the toolkit's
/// two scroll axes this viewport reads `y`, which
/// [`input::InputMap::map`] reads as the one binding a scroll has —
/// zoom.
///
/// **`x` is dropped because the viewer has no horizontal gesture.** A
/// positive `x` is content moving right: a trackpad's sideways swipe,
/// a tilt wheel, and shift+wheel on an ordinary mouse, which the
/// toolkit folds onto that axis itself (`InputOptions`'
/// `horizontal_scroll_modifier`, SHIFT by default). Zoom being the
/// only binding a scroll has, an `x` passed on would have to zoom, and
/// a sideways swipe that zooms is a worse answer than one that does
/// nothing.
///
/// **A ctrl/⌘+wheel reaches this function as a plain wheel**, because
/// [`configure_input`] turns the toolkit's wheel-zoom routing off; it
/// zooms at the one wheel rate, [`input::InputMap::zoom_rate_per_notch`].
/// An alt+wheel arrives the same way by the toolkit's own folding
/// (`vertical_scroll_modifier` puts it on `y`).
///
/// **The compiler holds both axes** the way [`viewer_modifiers`] holds
/// the five fields — `egui::Vec2` is a plain struct, so the pattern
/// names `x` in order to drop it. That upgrade hold is nominal, a
/// two-axis vector being unlikely to grow a third; what the pattern
/// buys here is that the drop is written at the site rather than
/// implied by a field access.
pub(crate) fn scroll_event(delta: egui::Vec2) -> Option<ViewportEvent> {
    let egui::Vec2 { y: points, x: _ } = delta;
    (points != 0.0).then(|| ViewportEvent::Scroll {
        // egui reports scroll in points; a wheel notch is
        // conventionally 50 of them.
        units: f64::from(points) / 50.0,
    })
}

/// The pinch event this frame's magnification denotes, or `None` when
/// the factor is exactly 1.
///
/// `factor` is `InputState::zoom_delta()`. Under [`configure_input`] it
/// carries only real magnifications and no wheel: `Event::Zoom`, which
/// egui-winit emits for winit's `PinchGesture` (macOS and iOS only) and
/// the web backend emits for a trackpad's pinch. In a page it
/// is not asked while a finger is down, whose pinch is [`finger_events`]'. A platform that synthesises a pinch
/// as a ctrl+wheel instead — which, by this mechanism, is what a
/// Windows precision touchpad's pinch would reach egui as — arrives as
/// a wheel and so as a [`ViewportEvent::Scroll`]. The factor is passed
/// on unfiltered: one that is not a positive number is
/// [`crate::camera::apply`]'s to refuse.
fn pinch_event(factor: f32) -> Option<ViewportEvent> {
    (factor != 1.0).then(|| ViewportEvent::Pinch {
        factor: f64::from(factor),
    })
}

/// Read this frame's touches, and keep where the fingers are for the
/// next frame: the events that their motion denotes, and whether their
/// lift can be a tap. `None` where no finger was down in this frame.
///
/// **From the touches themselves**, and not from the toolkit's
/// `multi_touch`, which gives each frame's change and not what it adds
/// up to, nor from the pointer: the web backend makes the first finger a
/// primary button, presses it again at the second finger, and lets it go
/// when either lifts.
fn finger_events(
    response: &egui::Response,
    pixels_per_point: f64,
) -> Option<(Vec<ViewportEvent>, bool)> {
    let kept = response.id.with("fingers");
    let (touches, still_down) = response.ctx.input(|i| {
        let touches: Vec<input::Touch> = i.events.iter().filter_map(touch).collect();
        (touches, i.any_touches())
    });
    let before: input::Touches = response
        .ctx
        .data(|data| data.get_temp(kept))
        .unwrap_or_default();
    if !before.any() && touches.is_empty() {
        return None;
    }
    // The pointer alone does not say where a finger came down: a touch
    // that the browser cancels leaves its button held, and the next
    // press, wherever it is, still counts as the picture's.
    let pressed = response.is_pointer_button_down_on() || response.clicked();
    let on_viewport = |[x, y]: [f64; 2]| {
        #[allow(clippy::cast_possible_truncation)]
        let at = egui::pos2(x as f32, y as f32);
        let layer = response.ctx.layer_id_at(at);
        pressed
            && response.rect.contains(at)
            && layer.is_none_or(|layer| layer == response.layer_id)
    };
    let middle = response.rect.center();
    let view = input::TouchView {
        middle: [f64::from(middle.x), f64::from(middle.y)],
        pixels_per_point,
    };
    let least = input::TouchThresholds::DEFAULT;
    let (after, events) = before.step(touches, on_viewport, view, &least);
    let may_tap = after.may_tap();
    // A lift that came while the pane was not drawn was not read.
    let after = if still_down {
        after
    } else {
        input::Touches::default()
    };
    response.ctx.data_mut(|data| data.insert_temp(kept, after));
    Some((events, may_tap))
}

/// What a toolkit event says that a finger did, if it is a touch.
fn touch(event: &egui::Event) -> Option<input::Touch> {
    let egui::Event::Touch { id, phase, pos, .. } = event else {
        return None;
    };
    Some(input::Touch {
        finger: id.0,
        phase: match phase {
            egui::TouchPhase::Start => input::TouchPhase::Down,
            egui::TouchPhase::Move => input::TouchPhase::Moved,
            egui::TouchPhase::End | egui::TouchPhase::Cancel => input::TouchPhase::Up,
        },
        at: [f64::from(pos.x), f64::from(pos.y)],
    })
}

/// The cursor position and the pointer events one frame of the pane
/// denotes — **the one composition the viewport runs and its test
/// probe reads**.
///
/// The cursor is in physical pixels from the pane's top-left corner
/// (`hover_pos` is in screen points, so both conversions happen here
/// and everything downstream sees one convention). The events are the
/// drags and clicks [`button_events`] reads under
/// [`viewer_modifiers`]' modifiers, then — only while the pointer is
/// over the pane — the wheel's [`scroll_event`] and the
/// magnification's [`pinch_event`].
///
/// **In a browser's page** (`in_page`), while a finger is down the drags
/// and the pinch are the fingers' ([`finger_events`]) and not the
/// pointer's, and a click is a tap only if one finger made it on the
/// pane. Elsewhere a touch, a finger's or a pen's, is only the pointer that
/// the toolkit makes of it.
fn pointer_events(
    response: &egui::Response,
    in_page: bool,
    pixels_per_point: f64,
) -> (Option<[f64; 2]>, Vec<ViewportEvent>) {
    let rect = response.rect;
    let in_px = |pos: egui::Pos2| {
        [
            f64::from(pos.x - rect.min.x) * pixels_per_point,
            f64::from(pos.y - rect.min.y) * pixels_per_point,
        ]
    };
    let cursor_px = response.hover_pos().map(in_px);
    let fingers = in_page
        .then(|| finger_events(response, pixels_per_point))
        .flatten();
    let touched = fingers.is_some();
    // A lifted finger takes the pointer with it in the frame of the
    // tap, which is still somewhere.
    let click_px = if touched {
        response.interact_pointer_pos().map(in_px)
    } else {
        cursor_px
    };
    let (shift, alt) = response.ctx.input(|i| viewer_modifiers(i.modifiers));
    let mut events = button_events(response, shift, alt, pixels_per_point, click_px);
    if let Some((moved, may_tap)) = fingers {
        events.retain(|event| match event {
            ViewportEvent::Drag {
                button: PointerButton::Primary,
                ..
            } => false,
            ViewportEvent::Click { .. } => may_tap,
            _ => true,
        });
        events.extend(moved);
    }
    if response.hovered() {
        response.ctx.input(|i| {
            events.extend(scroll_event(i.smooth_scroll_delta));
            if !touched {
                events.extend(pinch_event(i.zoom_delta()));
            }
        });
    }
    (cursor_px, events)
}

/// The toolkit input options this viewer runs with: **a wheel is
/// always a scroll**, whatever modifier is held.
///
/// egui by default routes a wheel turned with ctrl, ⌘ or `command` into
/// its zoom accumulator instead of the scroll delta, so a ctrl+wheel
/// would reach [`scroll_event`] as nothing. The viewer owns how a wheel
/// is read — a scroll is zoom here, at its own rate — so the routing is
/// switched off. egui's advice not to change `zoom_modifier` concerns
/// its own zooming widgets (`egui::Scene`, plots), and this crate uses
/// none. The option is context-wide, so its one other visible effect is
/// that a ctrl+wheel over an egui `ScrollArea` (a panel) scrolls it.
/// The application and the viewport's test probe both call this, so
/// the shipped and the tested input options are one.
pub(crate) fn configure_input(ctx: &egui::Context) {
    ctx.options_mut(|options| options.input_options.zoom_modifier = egui::Modifiers::NONE);
}

/// The drag and click events this frame's pointer denotes.
///
/// **Every button the toolkit can report is asked**, and the ones the
/// viewer binds nothing to are dropped by [`viewer_button`] rather
/// than by omission: a button missing from this loop produces no
/// event at all, which every reader downstream cannot tell from a
/// button nobody pressed.
///
/// **Which click selects is [`input::InputMap::bindings`]' to
/// decide**, so a click of any button of the vocabulary is produced
/// and `pick` reads the table. A click carries where it was, so one
/// with no position is not an event.
///
/// Drags come before clicks: [`input::fold_events`] applies the camera
/// in stream order and [`input::pick_stream`] reads the cursor in
/// stream order.
fn button_events(
    response: &egui::Response,
    shift: bool,
    alt: bool,
    pixels_per_point: f64,
    click_px: Option<[f64; 2]>,
) -> Vec<ViewportEvent> {
    let mut drags = Vec::new();
    let mut clicks = Vec::new();
    for egui_button in egui_buttons() {
        let Some(button) = viewer_button(egui_button) else {
            continue;
        };
        if response.dragged_by(egui_button) {
            let delta = response.drag_delta();
            drags.push(ViewportEvent::Drag {
                button,
                shift,
                alt,
                delta_px: [
                    f64::from(delta.x) * pixels_per_point,
                    f64::from(delta.y) * pixels_per_point,
                ],
            });
        }
        if let Some(pos_px) = click_px
            && response.clicked_by(egui_button)
        {
            clicks.push(ViewportEvent::Click { button, pos_px });
        }
    }
    drags.append(&mut clicks);
    drags
}

impl ViewerBehavior<'_> {
    /// The viewport pane: read the pointer, fold it into camera
    /// operations, then queue the paint callback.
    pub(crate) fn viewport_ui(&mut self, ui: &mut egui::Ui) {
        let (rect, response) =
            ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
        ui.ctx()
            .data_mut(|data| data.insert_temp(picture(), response.id));
        let pixels_per_point = f64::from(ui.ctx().pixels_per_point());
        let viewport = ViewportSize {
            width_px: f64::from(rect.width()) * pixels_per_point,
            height_px: f64::from(rect.height()) * pixels_per_point,
        };
        let Some(aspect) = viewport.aspect() else {
            // **A pane with no extent projects nothing, so it holds no
            // projection refusal.** `view_projection` is not reached
            // below, so the fault would otherwise be a claim about a
            // camera nobody is asking to project — and unlike the
            // sentence this replaced, a badge has no `Clear` to sweep
            // it. Dragging a splitter to zero is an ordinary gesture.
            //
            // This closes that arm and NOT the one where the pane is
            // not drawn at all, which needs a "the viewport did not
            // draw this frame" latch and is
            // `work/vseam/projection-fault-has-no-sweeper.md`.
            *self.projection_fault = None;
            return;
        };

        let (cursor_px, mut events) = pointer_events(&response, self.in_page, pixels_per_point);
        match cursor_px {
            Some(pos_px) => {
                events.push(ViewportEvent::Hover { pos_px });
            }
            // Only when there is a hover to clear — the session's own
            // state answers that, so nothing here shadows it.
            None if self.session.hover().is_some() => events.push(ViewportEvent::Leave),
            None => {}
        }
        // The geometry, the owed fit on what it draws, the events' fold
        // and the step marks, in that order (`frame_camera`). An owed
        // fit is taken here and nowhere else: this is the only place
        // with a real aspect to fit against.
        let (profiles, datums) = self.committed_lane();
        let framed = frame_camera(CameraFrame {
            camera: self.camera,
            scene: self.scene.positions(),
            profiles,
            datums: &datums,
            previews: self.profile_previews,
            edit_in_place: self.unseen_display.previewed_node().is_some(),
            constructions: self.profile_constructions,
            fit: std::mem::take(self.pending_fit),
            added: &std::mem::take(self.pending_added),
            input: &self.input,
            viewport,
            events: &events,
        });
        if let Some(fit) = &framed.fit {
            land(self.camera, self.notices, self.status, fit);
            if !matches!(self.opening_view, OpeningView::No) {
                *self.opening_view = OpeningView::Fitted(fit.camera);
            }
        }
        *self.camera = framed.start;
        // ONE fold, the same one `map_stream` gives the tests.
        //
        // Landed only when the fold is a camera event — it applied a
        // camera operation, refused one, or both: the stream carries
        // cursor events too, and a stream that denotes no camera
        // operation is not a camera event. `land` is where a camera
        // event becomes application state, so running it on a frame
        // with none would make that sentence false — see
        // `frame::folded_is_a_camera_event`, which owns the rule and
        // states what it does and does not buy now that a clean fold
        // clears nothing.
        if frame::folded_is_a_camera_event(&framed.events) {
            land(self.camera, self.notices, self.status, &framed.events);
        }
        // The picture is seen through the camera it settled on, the view
        // the step marks and the datums were just sized against: every
        // reader below reads this binding, so what it sizes on screen (a
        // datum's lit square, the revolve axis, the bearings) is sized
        // against that one view.
        let display = self.unseen_display.clone().seen_through(framed.view);

        // **One movement verdict for both picking paths.** The id
        // query's bookkeeping answers "has anything changed under this
        // cursor since the last question", and the CPU ray obeys the
        // same answer: a still cursor over an unchanged picture is a
        // ray cast whose result is already known. Without it an orbit
        // drag ran a full ray cast AND a blocking GPU readback on every
        // frame, because the app pushes a `Hover` whenever the pointer
        // is inside the pane — true of every frame of a drag.
        //
        // **The subject is the pair.** What is under this cursor
        // depends on the picture the id pass reads — which a hidden
        // part changes without moving the generation — and on the
        // index that resolves its ids, which a landing over a refused
        // rebuild changes without moving the picture. `idpass::IdSubject`
        // carries the argument for both.
        let subject = idpass::IdSubject {
            revision: self.revision,
            generation: self.index.map(PickIndex::generation),
        };
        let step = self.id_log.step(cursor_px, subject);
        // **A cursor event retires what the cursor last said.** The id
        // log has just judged whether the outstanding pick question
        // still describes this cursor and this picture; a message
        // about what was under the cursor is stale on exactly that
        // judgement, so `frame::cursor_status` reads it. It only ever
        // expires today — what the cursor has to SAY is raised below,
        // where the two picking paths are compared — and it goes
        // through the policies' door all the same, because that is the
        // only door a policy's verdict fits.
        frame::deliver(self.notices, self.status, frame::cursor_status(step));

        // The cursor path: actions in, session operations out. Every
        // step of it — the un-projection, the ray service, the miss
        // rule — lives in `pickindex::PickIndex::op_for`, so this is the
        // same path a headless test drives.
        let actions = input::pick_stream(&self.input, &events);
        // **An open tool narrows the priority rule, it does not
        // re-decide it** — which tool narrows what is
        // `ToolKind::pick_kinds`, an exhaustive match beside the tool
        // vocabulary, and the narrowing travels through `hovered_for`,
        // the one door that answers what a cursor means, so a tool
        // cannot end up on a different rule.
        let kinds = self.tools.pick_kinds();
        // **The index the PICTURE was drawn from**, which is the index
        // in hand on every frame but the ones `drawn_index` exists for.
        // Every read of an index below this line asks this one:
        // the marks composited against the drawn corners' ids, the id
        // pass's answer read back through an id map, and — since Ev's
        // 2026-09-15 ruling — the pick itself, which would otherwise
        // answer about geometry the screen is not showing.
        let on_screen = drawn_index(self.index, self.scene_key.clone());
        let asked = asked_corners(on_screen, &display, self.session, self.tools);
        let aim = Aim::asking(kinds, &asked);
        // Read before the loop spends `actions`: whether a pick action
        // below asks the ray at this frame's cursor, and so words its
        // refusal itself ([`cursor_news`] reads it).
        let ray_asked = cursor_px.is_some_and(|cursor| ray_asked_at(&actions, step, cursor));
        let picked = self
            .axis_pick(&actions, cursor_px, viewport, &display)
            .or_else(|| self.loft_pick(&actions, cursor_px, viewport, &display));
        if picked.as_ref().is_some_and(|picked| picked.takes_clicks) {
            // The tool measures its own lines, and nothing else on screen
            // is a pick while it does.
            if self.session.hover().is_some() {
                self.ops.push(SessionOp::Hover(None));
            }
        } else if let (Some(index), Some((doc, eval))) = (on_screen, self.session.landed_pair()) {
            for action in actions {
                if skips_the_ray(action, step) {
                    continue;
                }
                let mut op = index.op_under(eval, self.camera, viewport, action, &display, aim);
                // A tool is given nothing drawn in the place of a node that
                // is still being worked out: it would be let go of when the
                // node's own body comes. With no tool open the click selects.
                // select-pick: admitted — reads which node the viewport's own pick is of
                if let Ok(SessionOp::Select(selection)) = &op
                    && self.tools.open_kind().is_some()
                    && let Some(node) = index.in_place_of_one_awaited(selection)
                {
                    op = Err(crate::pickindex::PickError::NotYet { node });
                }
                // **A click on the edited profile is also a click on one
                // of its steps**, read on the frame it is made from the
                // segment the pick chose, or not at all: the editor
                // brings that step's row into view
                // ([`crate::drafts::Drafts::step_focus`]).
                // select-pick: admitted — reads the viewport's own deselect, to say a miss; and
                // reads a pick of a profile, to open the step clicked
                if let (input::PickAction::Select(cursor), Ok(SessionOp::Select(selection))) =
                    (action, &op)
                    && let Some(node) = selection.node(self.session.doc())
                    && let Some((drawn, _)) = self.edited_drawing(node)
                    && let Ok(Some(pick)) =
                        index.profile_pick_for(eval, self.camera, viewport, cursor, &display, kinds)
                    && pick.node == node
                    && let Some(polyline) = drawn.loops.get(pick.loop_)
                    && let Some(step) = sketch::step_of_segment(polyline, pick.segment)
                {
                    self.drafts.step_focus = Some((pick.loop_, step));
                    ui.ctx().request_repaint();
                }
                match op {
                    // A hover that changes nothing is not queued: an
                    // operation per frame that performs no transition
                    // is churn in the one log a test reads.
                    Ok(SessionOp::Hover(face)) if face.as_ref() == self.session.hover() => {}
                    Ok(op) => {
                        // **A click aimed at an open tool that met
                        // nothing says so**: the tool takes no pick
                        // from it, and a panel still reading `no picks
                        // yet` would otherwise be the only answer.
                        // Said here, where the click is known to be a
                        // viewport pick; a deselect in the graph is
                        // no attempt to seat anything and stays quiet.
                        // select-pick: admitted — reads the viewport's own deselect, to say a miss;
                        // and reads a pick of a profile, to open the step clicked
                        if matches!(op, SessionOp::Select(crate::session::Selection::None))
                            && let Some(kind) = self.tools.open_kind()
                        {
                            self.notices.push(frame::tool_notice(
                                &crate::tools::ToolNotice::Missed { tool: kind, kinds },
                                Some((doc, eval)),
                            ));
                        }
                        self.ops.push(op);
                    }
                    Err(error) => self.notices.push(frame::pick_refusal(&error, (doc, eval))),
                }
            }
        } else if let Some(refusal) = pickcache::unindexed(&actions, self.index, self.indexing) {
            // **Not indexed yet is not a miss.** There is nobody to
            // ask about the picture on screen — no index at all while
            // one is built on its own seam, or an index in hand that
            // describes a rebuild nobody has seen — and a click that
            // quietly did nothing here is the fail-quiet this window's
            // indexing indicator would otherwise be painted over.
            //
            // `self.index` rather than `on_screen`: this arm is the
            // `else` of the currency read above, so an index reaching
            // the door is by construction one for another picture,
            // which is the fact `pickcache::unindexed` reads the
            // sentence from.
            self.notices.push(frame::unindexed_refusal(&refusal));
        }

        // What to mark, as a pure function of what is drawn, what is
        // selected and what is held. Recomputed every frame; nothing
        // retains it.
        let composed = frame_marks(
            on_screen,
            &display,
            self.session,
            self.tools,
            self.profile_was_drawn.create,
            self.row_was_hovered,
            &asked,
            self.planes,
        )
        .with_site(
            on_screen
                .map(|index| self.site.segments(index, &display))
                .unwrap_or_default(),
        );
        if let Some(said) = picked.as_ref().and_then(|picked| picked.said.as_ref()) {
            response.clone().on_hover_text_at_pointer(said);
        }
        let landed = self.session.landed_pair().map(|(doc, _)| doc);
        // A hover on a stand-in names the node it stands in for, and one
        // on a lit site entity the failure that names it.
        if let Some(said) = on_screen
            .zip(landed)
            .and_then(|(index, doc)| marks::stand_in_said(index, doc, self.session.hover()))
        {
            let site =
                landed.and_then(|doc| marks::site_said(self.site, doc, self.session.hover()));
            response.clone().on_hover_text_at_pointer(match site {
                Some(site) => format!("{said}; {site}"),
                None => said,
            });
        }
        // A click that would seat what the row's kind reads nothing off
        // draws nothing, so the hover says what to pick instead.
        if let Some(Offered::Unread(said)) = self
            .tools
            .placement()
            .zip(self.session.hover())
            .and_then(|(editor, over)| editor.offered(self.session.landed_pair(), over))
        {
            response.clone().on_hover_text_at_pointer(said);
        }
        // Held names are mapped onto the drawn picture; while they are
        // judged by a newer run (`DocSession::name_run`), one that
        // followed a takeover is not drawn yet, and is not refused.
        self.viewport_reads.held_edges_refused = composed
            .edges()
            .held_refused
            .clone()
            .filter(|_| !self.session.names_ahead_of_the_picture())
            .map(|refused| frame::Spelled::in_landed(refused, landed));
        // What a caption stands clear of, read only where one is drawn;
        // not what a hover marks, which comes and goes with the pointer.
        let captioned = self
            .pictured
            .is_some_and(|index| super::captions::any(index, &display, self.waiting));
        let outlines = if captioned {
            [
                &framed.profiles,
                &framed.stand_ins,
                &framed.lit,
                &framed.preview,
                &framed.construction,
            ]
            .into_iter()
            .flatten()
            .copied()
            .collect()
        } else {
            Vec::new()
        };
        let mut construction = framed.construction;
        construction.extend(self.revolve_axes_lane(&display));
        let marks = composed
            .with_lanes(framed.profiles, framed.preview, construction)
            .with_stand_ins(framed.stand_ins, framed.lit)
            .with_picks(picked.as_ref());

        // **Held, not said.** A view matrix that cannot be formed is
        // true of this camera on every frame until it moves somewhere
        // one can be, so it is a read the toolbar badges
        // (`frame::projection_badge`) rather than a sentence. As a
        // sentence it was written here, AFTER the toolbar had already
        // painted the line, and `perform_batch` then ran after this
        // pane — so on every frame whose batch acted cleanly the
        // `Clear` took it before any frame drew it.
        // **The matrix the GPU will actually hold**, not the algebra's
        // own: `Camera::view_projection_f32` is the camera's door at
        // the display seam, and a projection this module can form and
        // a GPU cannot hold refuses here by the same route and into
        // the same badge as one the camera could not form at all.
        let matrix = match self.camera.view_projection_f32(aspect) {
            Ok(matrix) => {
                *self.projection_fault = None;
                matrix
            }
            Err(error) => {
                *self.projection_fault = Some(error);
                return;
            }
        };

        // The two paths' agreement, compared BY NAME
        // (`idpass::compare` says why ids are the wrong currency,
        // and records the ray-authoritative role inversion against
        // GQ6-RESURVEY §3). Reported, never resolved.
        //
        // **The ray side of this comparison is the FACE under the
        // cursor, not the hover.** An id buffer can answer with a
        // patch and nothing else, so the question both sides must
        // answer is "which patch is here"; the hover answers a
        // different one as soon as the priority rule picks an edge,
        // and feeding it would report a disagreement between two
        // questions on every frame the cursor came within
        // `EDGE_PICK_RADIUS_PX` of an edge. So the faces are re-derived
        // through `faces_under_cursor`, and only where there is a fresh
        // answer waiting for them — `compare` still owns the
        // freshness rule, this only declines to do the work when no
        // question is outstanding at all. A ray path that could not be
        // asked — no evaluation to ask it of — is no comparison either.
        // A build that asks the id pass nothing has no answer coming
        // to compare, so it casts no ray for one ([`ID_PASS_ASKED`]).
        let outstanding = self.id_log.outstanding().filter(|_| ID_PASS_ASKED);
        let said = outstanding.and_then(|_| {
            let (doc, eval) = self.session.landed_pair()?;
            let question = RayQuestion {
                doc,
                eval,
                camera: self.camera,
                viewport,
                cursor: cursor_px?,
                display: &display,
            };
            Some(cursor_news(
                on_screen?,
                question,
                self.id_answer.latest().as_ref(),
                outstanding,
                ray_asked,
            ))
        });
        self.notices.extend(said.into_iter().flatten());

        // **The pane's own numbers at the same seam the matrix just
        // crossed.** The size the renderer is told and the point
        // scale the edge pass sizes marks with are the last two `f64`
        // the GPU sees, and they cross the one narrowing rather than
        // a cast written twice here. What this arm buys is that the
        // seam has ONE disposition, not a door that refuses over
        // there and a cast that cannot fail over here.
        //
        // **It drops the frame and says nothing, and that is the
        // whole of what it should do.** The other two dispositions of
        // this seam reach a reader — a scene refuses as a whole and a
        // projection that will not narrow badges — and this one does
        // not, deliberately: no input can reach it. `aspect()` above
        // has already declined an extent that is not positive and
        // finite, and what is left is an extent in physical pixels
        // above `f32::MAX`, about `3.4e38`, which is not a window and
        // not a scale factor. A badge here would name a state no
        // person can put the pane into, on a frame no person can see,
        // so the refusal is spent on not drawing an infinity and on
        // nothing else. An overlay LEG past the seam is the opposite
        // case, counted at `marks::LegLane::undrawn`: that one is authorable, and it leaves a
        // picture a person is looking at.
        let (Some(viewport_px), Some(point_scale)) = (
            [viewport.width_px, viewport.height_px].narrow(),
            pixels_per_point.narrow(),
        ) else {
            return;
        };
        let id_query = match (step, cursor_px) {
            (IdStep::Ask { serial }, Some(cursor)) if ID_PASS_ASKED => viewport
                .ndc_of(cursor)
                .and_then(|ndc| ndc.narrow())
                .map(|cursor_ndc| IdQuery {
                    cursor_ndc,
                    viewport_px,
                    serial,
                    answer: self.id_answer.clone(),
                }),
            _ => None,
        };

        // **The ground first, then the picture on it.** The pane
        // allocates its rectangle and the paint callback fills only
        // what the model covers, so without this the pixels around a
        // part are whatever the window happened to be cleared to —
        // the toolkit's colour, not the palette's. The palette states
        // it (`Theme::ground`) and this is the one place it is drawn.
        ui.painter()
            .rect_filled(rect, 0.0, chrome(self.theme.ground));
        ui.painter().add(egui_wgpu::Callback::new_paint_callback(
            rect,
            ViewportCallback {
                scene: Arc::clone(self.scene),
                revision: self.revision,
                view_projection: matrix,
                light_direction: LIGHT_DIRECTION,
                theme: self.theme,
                viewport_px,
                pixels_per_point: point_scale,
                marks,
                id_query,
            },
        ));
        let bearings = paint_bearings(
            ui,
            rect,
            (self.camera, display.screen),
            pixels_per_point,
            *self.notation,
        );
        let steps = self.step_overlay(ui, rect, viewport, pixels_per_point);
        let index = self.pictured.filter(|_| captioned);
        let stand_ins = index.map_or_else(BTreeSet::new, |index| {
            super::captions::standing(index, &display, self.waiting)
        });
        let line = corner_places(rect, ui.style())
            .and_then(|places| places.stand_ins)
            .filter(|_| !stand_ins.is_empty());
        let mut overlays = self.callouts(ui, rect, (line, &bearings), viewport, pixels_per_point);
        let Some(index) = index else {
            return;
        };
        let mut said = BTreeSet::new();
        if let Some(eye) = super::captions::Eye::new(self.camera, rect, viewport, pixels_per_point)
        {
            overlays.boxes.extend(bearings);
            overlays.boxes.extend(steps);
            // Drawn or not, so no caption decides whether the line is.
            overlays.boxes.extend(line);
            said = self.captions(ui, eye, index, &display, &outlines, overlays);
        }
        if let Some(place) = line {
            self.stand_in_line(ui, rect, place, stand_ins.difference(&said).copied());
        }
    }

    /// **The stand-ins with no caption, said in their line** at `place`
    /// ([`Corner::stand_ins`]), so a stand-in the picture shows is always
    /// said on it. A click on one's words selects it.
    fn stand_in_line<'i>(
        &mut self,
        ui: &egui::Ui,
        rect: egui::Rect,
        place: egui::Rect,
        stand_ins: impl Iterator<Item = super::captions::About<'i>>,
    ) {
        let Some(run) = self.session.landed_run() else {
            return;
        };
        let (doc, _) = run.pair();
        let (nodes, said): (Vec<RecipeNodeId>, Vec<(String, bool)>) = stand_ins
            .filter_map(|one| {
                let waited = matches!(one, super::captions::About::Waited(_));
                let words = crate::nodes::said_in(doc, &one.said(run)?);
                Some((one.node()?, (words, waited)))
            })
            .unzip();
        if said.is_empty() {
            return;
        }
        let popup = egui::Frame::popup(ui.style());
        ui.painter_at(rect)
            .add(popup.shadow.as_shape(place, popup.corner_radius));
        let frame = popup.shadow(egui::Shadow::NONE);
        let size = place.size() - frame.total_margin().sum();
        let followed = draw_placed(ui.ctx(), stand_in_area(), place, rect, |ui| {
            stand_in_contents(ui, frame, size, &said)
        });
        if let Some(k) = followed {
            self.ops.push(crate::session::SessionOp::Follow(
                crate::session::Selection::Node(nodes[k]),
            ));
        }
    }

    /// **The edited profile's drawing, and the loops it draws**, where
    /// `node` is the profile the editor holds and its preview is drawn:
    /// one read of the held draft for the frame. The drawing carries
    /// which step drew each of its legs ([`sketch::PreviewLoop::legs`]).
    fn edited_drawing(
        &self,
        node: pncad::document::RecipeNodeId,
    ) -> Option<(&sketch::ProfilePreview, Vec<Vec<pncad::profile::Step<f64>>>)> {
        if self.drafts.steps_edit.as_ref().map(|edit| edit.node) != Some(node)
            || !self.profile_was_drawn.edit
        {
            return None;
        }
        let Some(Ok(drawn)) = &self.profile_previews.edit else {
            return None;
        };
        let loops = self
            .drafts
            .door_loops(self.session.doc(), self.session.tol())?
            .loops;
        Some((drawn, loops))
    }

    /// **The edited profile's steps, over the picture**: each step's
    /// number at its own point ([`sketch::step_points`]), and the step
    /// the editor lights ([`crate::drafts::Drafts::step_lit`]) drawn
    /// over its legs. Drawn from the editor's own preview and the
    /// replay's record of which step drew each leg, so the number at a
    /// point is the one its row carries and the refusals use.
    ///
    /// Of several loops each says which it is, once ([`step_label`]), and
    /// is placed so that it can be read ([`place_label`]).
    ///
    /// A refused chain is numbered over the prefix it draws, from that
    /// prefix's own replay. A loop the record does not map — one with a
    /// step that lowers against the pen, whose row is shown as written —
    /// is neither numbered nor lit, and a click on it opens no row. The
    /// steps are drawn on the edited drawing's own plane: a profile also
    /// shown through a copy is numbered where the editor draws it.
    fn step_overlay(
        &mut self,
        ui: &egui::Ui,
        rect: egui::Rect,
        viewport: ViewportSize,
        pixels_per_point: f64,
    ) -> Vec<egui::Rect> {
        let mut written = Vec::new();
        let Some(node) = self.drafts.steps_edit.as_ref().map(|edit| edit.node) else {
            return written;
        };
        let Some((drawn, loops)) = self.edited_drawing(node) else {
            return written;
        };
        let Some(aspect) = viewport.aspect() else {
            return written;
        };
        #[allow(clippy::cast_possible_truncation)]
        let scale = pixels_per_point as f32;
        // A drawn point's place on the pane, in points.
        #[allow(clippy::cast_possible_truncation)]
        let on_pane = |point: [f64; 2]| -> Option<egui::Pos2> {
            let world = drawn
                .plane
                .to_world(pncad::geom_core::Point2::from_array(point));
            let ndc = self.camera.project(world, aspect).ok()??;
            let px = viewport.cursor_of([ndc[0], ndc[1]])?;
            Some(rect.min + egui::vec2(px[0] as f32, px[1] as f32) / scale)
        };
        let painter = ui.painter_at(rect);
        let lit = self.drafts.step_lit;
        // Each label, its loop's name first: whether it names its loop,
        // whether it says the lit step, where it points, and its words.
        let mut labels: Vec<(bool, bool, egui::Pos2, String)> = Vec::new();
        for (index, (polyline, steps)) in drawn.loops.iter().zip(&loops).enumerate() {
            let Some(owners) = polyline.legs() else {
                continue;
            };
            // Numbers sharing a place on the pane are said once, together.
            let mut places: Vec<(egui::Pos2, Vec<usize>)> = Vec::new();
            for (step, point) in sketch::step_points(steps, polyline) {
                let Some(at) = on_pane(point) else {
                    continue;
                };
                match places
                    .iter_mut()
                    .find(|(place, _)| place.distance(at) < LABEL_MERGE_PX)
                {
                    Some((_, said)) => said.push(step),
                    None => places.push((at, vec![step])),
                }
            }
            let lit = lit.filter(|(at, _)| *at == index).map(|(_, step)| step);
            for (nth, (at, said)) in places.into_iter().enumerate() {
                let names = loops.len() > 1 && nth == 0;
                let text = step_label(names.then_some(index), steps.len(), &said);
                let is_lit = lit.is_some_and(|step| said.contains(&step));
                labels.push((names, is_lit, at, text));
            }
            for leg in owners
                .iter()
                .enumerate()
                .filter(|(_, owner)| Some(**owner) == lit)
                .map(|(leg, _)| leg)
            {
                let line: Vec<egui::Pos2> = sketch::leg_points(polyline, leg)
                    .into_iter()
                    .filter_map(&on_pane)
                    .collect();
                painter.add(egui::Shape::line(
                    line,
                    egui::Stroke::new(LIT_STEP_WIDTH, ui.visuals().selection.bg_fill),
                ));
            }
        }
        // The loops' names, then the lit step, then the rest: what is
        // placed first is what can always be read.
        labels.sort_by_key(|(names, is_lit, ..)| (!names, !is_lit));
        for (names, is_lit, at, text) in labels {
            let galley = painter.layout_no_wrap(
                text,
                egui::FontId::proportional(11.0),
                ui.visuals().strong_text_color(),
            );
            let size = galley.size() + egui::vec2(4.0, 0.0);
            let Some(frame) = place_label(at, size, rect, &written, names, is_lit) else {
                continue;
            };
            written.push(frame);
            painter.rect_filled(
                frame,
                2.0,
                ui.visuals().extreme_bg_color.gamma_multiply(0.8),
            );
            painter.galley(
                frame.min + egui::vec2(2.0, 0.0),
                galley,
                egui::Color32::PLACEHOLDER,
            );
        }
        written
    }

    /// **Each failure drawn at its site** (GUI-DESIGN G6): a callout
    /// with the failure value's title, its headline in the failure's
    /// notation and the row's offers with the bound a lead states, on a
    /// leader from the entity its site lights
    /// ([`crate::marks::SiteMark::anchors`]) to the callout as drawn; a
    /// failure whose site lights nothing, or stands out of view, docks at
    /// the viewport's top edge. Every callout tried is laid out before any
    /// is placed ([`laid_out_size`], [`place_callouts`]),
    /// none over another, over the anchor of one drawn or, but where none
    /// would then be drawn, over the bearings ([`bearings_places`]), and together
    /// they leave most of the picture free; the rest are said in one row in
    /// the top right corner, "and 2 more failures:", naming the failed
    /// nodes as links to them ([`overflow_contents`]), and that corner is
    /// kept clear whether the row is drawn or not. Nothing is kept between
    /// frames but which are put away.
    /// Each can be put away until its failure, or the requirement's answer,
    /// changes ([`PutAway`]). Every word is the
    /// failure value's, its offers the frame's failed row's
    /// ([`ViewerBehavior::failed_rows`]).
    ///
    /// **A broken requirement has a callout of the same kind**, after the
    /// failures': its name and "is broken", what was asked and what was
    /// found ([`crate::nodes::Requirement::said`]), and no offer.
    ///
    /// `stand_in_line` is the place kept for the stand-ins' line, where
    /// the picture shows one, and `bearings` where those stand. Answers where it drew them, the leaders and
    /// the row, which the captions stand clear of ([`super::captions`]).
    fn callouts(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        (stand_in_line, bearings): (Option<egui::Rect>, &[egui::Rect]),
        viewport: ViewportSize,
        pixels_per_point: f64,
    ) -> super::captions::Overlays {
        let mut drawn = super::captions::Overlays::default();
        let Some((doc, _)) = self.session.landed_pair() else {
            return drawn;
        };
        let notation = *self.notation;
        let theme = self.theme;
        let ink = crate::app::chrome(theme.site.tint);
        let ctx = ui.ctx().clone();
        // The shadows are painted on the picture, under every callout: egui
        // stacks areas by when each was first drawn, and a shadow is all
        // of one callout that reaches another.
        let popup = egui::Frame::popup(ui.style()).stroke(egui::Stroke::new(1.5, ink));
        let frame = popup.shadow(egui::Shadow::NONE);
        let Some(Corner {
            overflow: line_place,
            ..
        }) = corner_places(rect, ui.style())
        else {
            return drawn;
        };
        // The width a callout's words wrap to.
        let room = rect.shrink(CALLOUT_GAP).width();
        let width = (room - frame.total_margin().sum().x).clamp(0.0, CALLOUT_WIDTH);
        // Gather: each failure and broken requirement not put away, its
        // words and its anchor on the picture.
        let mut called: Vec<(RecipeNodeId, CalloutWords<'_>, PutAway)> = Vec::new();
        for (node, row) in self.failed_rows {
            // failure-read: admitted — `callouts` draws the failure value's title and
            // headline and the row's offers at the site (GUI-DESIGN G6), never words of its own;
            // what this count cannot see there is the title's words
            let crate::nodes::RowStatus::Failed { failure, .. } = &row.status else {
                continue;
            };
            // The failure's identity, the same in every notation: a
            // callout put away stays away when the reader changes units,
            // and comes back when the failure itself changes.
            let line = failure
                .line(pncad::geom_core::Notation::CANONICAL)
                .to_string();
            let words = CalloutWords {
                title: failure.title.clone(),
                headline: failure.headline(notation),
                put_away: "put this callout away until the failure changes",
                offers: &row.offers,
                doc,
                notation,
                theme: &theme,
            };
            called.push((*node, words, PutAway::Failure(line)));
        }
        let by = pncad::document::Speaker::of(doc);
        for (node, row) in self.requirements {
            let Some(held) = row.requirement() else {
                continue;
            };
            match held.judged() {
                crate::nodes::Judged::Broken => {}
                // Met again, so a later break is said again, the same
                // number or not.
                crate::nodes::Judged::Holds => {
                    ctx.data_mut(|data| data.remove::<PutAway>(put_away_at(*node)));
                    continue;
                }
                crate::nodes::Judged::Undecided | crate::nodes::Judged::Pending => continue,
            }
            let words = CalloutWords {
                title: pncad::document::sentence!(
                    by.node(*node),
                    format_args!(" is {}", held.judged().word())
                ),
                headline: held.said(notation).into(),
                put_away: "put this callout away until the requirement's answer changes",
                offers: &[],
                doc,
                notation,
                theme: &theme,
            };
            called.push((*node, words, PutAway::Requirement(held.answer())));
        }
        let mut shown: Vec<(RecipeNodeId, CalloutWords<'_>, PutAway)> = Vec::new();
        let mut wanted: Vec<CalloutWanted> = Vec::new();
        for (node, words, said) in called {
            if ctx.data(|data| data.get_temp::<PutAway>(put_away_at(node))) == Some(said.clone()) {
                continue;
            }
            let anchor = match self.site.anchors.get(&node) {
                Some(&[x, y, z]) => match viewport.aspect().map(|aspect| {
                    self.camera
                        .project(pncad::geom_core::Point3::new(x, y, z), aspect)
                }) {
                    // In view, or behind the eye or past the screen's edge:
                    // the latter docks.
                    Some(Ok(ndc)) => ndc
                        .and_then(|ndc| viewport.cursor_of([ndc[0], ndc[1]]))
                        .map(|px| {
                            egui::pos2(
                                rect.min.x + (px[0] / pixels_per_point) as f32,
                                rect.min.y + (px[1] / pixels_per_point) as f32,
                            )
                        })
                        .filter(|at| rect.contains(*at)),
                    // A projection the camera refuses is told, not folded
                    // into "off screen".
                    Some(Err(refused)) => {
                        self.notices.push(crate::frame::Message::new(
                            crate::frame::Subject::Document,
                            format!("a callout could not be placed: {refused}"),
                            crate::frame::Retold::Never,
                        ));
                        None
                    }
                    None => None,
                },
                None => None,
            };
            wanted.push(CalloutWanted {
                stands: anchor.map_or(Stands::Docked, Stands::Over),
                sited: self.site.anchors.contains_key(&node),
            });
            shown.push((node, words, said));
        }
        if shown.is_empty() {
            return drawn;
        }
        let names: Vec<String> = shown
            .iter()
            .map(|(node, ..)| crate::nodes::name_of(doc, *node))
            .collect();
        // The row's corner and the axes' are fixed to the viewport, and the
        // scale bar changes only as the view nears or leaves the model, so
        // no callout moves for them as the camera turns.
        let corner = stand_in_line.map_or(line_place, |line| line.union(line_place));
        let places = place_callouts(rect, &wanted, (&[corner], bearings), |i| {
            let (node, words, _) = &shown[i];
            laid_out_size(&ctx, callout_area(*node), |ui| {
                callout_contents(ui, frame, width, words, &|_| None);
            })
        });
        let said: Vec<usize> = (0..places.len()).filter(|&i| places[i].is_none()).collect();
        // Draw: each callout where it was placed, its leader to it.
        let nodes: Vec<RecipeNodeId> = shown.iter().map(|(node, ..)| *node).collect();
        let painter = ui.painter_at(rect);
        let line_drawn = (!said.is_empty()).then_some(line_place);
        for place in places.iter().flatten().chain(&line_drawn) {
            painter.add(popup.shadow.as_shape(*place, popup.corner_radius));
            drawn.boxes.push(*place);
        }
        for ((node, words, kept), (place, want)) in
            shown.into_iter().zip(places.into_iter().zip(&wanted))
        {
            let Some(place) = place else {
                continue;
            };
            let clicked = draw_placed(&ctx, callout_area(node), place, rect, |ui| {
                callout_contents(ui, frame, width, &words, &|lead| {
                    self.leaving_loses(lead.way())
                })
            });
            if let Some(on) = want.stands.anchor() {
                let leader = [on, place.clamp(on)];
                painter.line_segment(leader, egui::Stroke::new(1.5, ink));
                drawn.lines.push(leader);
                painter.circle_filled(on, 4.0, ink);
            }
            if clicked.close {
                ctx.data_mut(|data| {
                    data.insert_temp(put_away_at(node), kept);
                });
            }
            if let Some(followed) = clicked.followed {
                self.ops.push(crate::session::SessionOp::Follow(followed));
            }
            self.take_callout_offer(node, clicked.taken);
        }
        if !said.is_empty() {
            let named: Vec<&String> = said.iter().map(|&i| &names[i]).collect();
            let size = line_place.size() - frame.total_margin().sum();
            let broken = said
                .iter()
                .filter(|&&i| self.site.broken.contains(&nodes[i]))
                .count();
            let what = match broken {
                0 => Uncalled::Failures,
                all if all == said.len() => Uncalled::Requirements,
                _ => Uncalled::Both,
            };
            let followed = draw_placed(&ctx, overflow_area(), line_place, rect, |ui| {
                overflow_contents(ui, frame, size, what, &named)
            });
            if let Some(k) = followed {
                self.ops.push(crate::session::SessionOp::Follow(
                    crate::session::Selection::Node(nodes[said[k]]),
                ));
            }
        }
        drawn
    }

    /// What a callout's offer control answered: an op offered, or a lead
    /// opening a field on the failed node's own rows, so the node is
    /// selected first.
    fn take_callout_offer(&mut self, node: RecipeNodeId, taken: Option<crate::widgets::Taken>) {
        match taken {
            Some(crate::widgets::Taken::Op(op)) => self.offered.push(op),
            Some(crate::widgets::Taken::Lead(lead)) => {
                self.ops.push(crate::session::SessionOp::Follow(
                    crate::session::Selection::Node(node),
                ));
                if let Some(notice) =
                    self.drafts
                        .take_lead(lead, self.tools, self.session.committed_doc())
                {
                    self.notices.push(notice);
                }
            }
            None => {}
        }
    }

    /// **The open axis tool's lines, picked and drawn**: the line under the
    /// pointer, what it says, and the click's commit
    /// ([`Self::axis_clicked`]) or why there is none. `None` with no axis
    /// tool open.
    fn axis_pick(
        &mut self,
        actions: &[input::PickAction],
        cursor: Option<[f64; 2]>,
        viewport: ViewportSize,
        display: &DisplayView,
    ) -> Option<PickLines> {
        let tool = self.tools.axis()?.clone();
        let profile = tool.profile();
        let lines = self.session.axis_lines(profile, tool.revolve());
        let Some((doc, evaluation)) = self.session.landed_pair() else {
            return Some(PickLines {
                takes_clicks: true,
                ..PickLines::default()
            });
        };
        let places = sketch::profile_lines(doc, evaluation, profile, display, self.delta.get());
        let under = |at| crate::axispick::under(&places, self.camera, viewport, at);
        let hovered = cursor.and_then(under);
        let clicked = actions.iter().find_map(|action| match action {
            input::PickAction::Select(at) => Some(under(*at)),
            input::PickAction::Hover(_) | input::PickAction::ClearHover => None,
        });
        let mut offered = marks::LegLane::default();
        let mut refused = marks::LegLane::default();
        let mut lit = marks::LegLane::default();
        for drawn in &places {
            for (at, polyline) in drawn.iter().enumerate() {
                // With no answer about it, no line is on offer.
                let taken = (lines.as_ref())
                    .is_ok_and(|lines| lines.get(at).is_some_and(|line| line.refused.is_none()));
                match (taken, crate::axispick::is_axis(at, drawn.len())) {
                    (true, _) if hovered == Some(at) => push_points(&mut lit, polyline),
                    (true, _) => push_points(&mut offered, polyline),
                    // A piece is drawn as the profile's outline already.
                    (false, true) => push_dashes(&mut refused, polyline),
                    (false, false) => {}
                }
            }
        }
        let line = |at: usize| lines.as_ref().ok()?.get(at);
        let waits = match &lines {
            Err(crate::session::NoLines::Waits(waits)) => Some(*waits),
            Ok(_)
            | Err(crate::session::NoLines::NoValue | crate::session::NoLines::Unfinished(_)) => {
                None
            }
        };
        let said = hovered.and_then(|at| match waits {
            Some(waits) => Some(waits.said(doc)),
            None => line(at).map(|line| line.said(doc, profile)),
        });
        let missed = clicked.and_then(|under| match (waits, under.and_then(line)) {
            (Some(waits), _) => Some(crate::axispick::AxisEvent::Waits(waits)),
            (None, None) => Some(tool.missed()),
            (None, Some(line)) => line
                .refused
                .is_some()
                .then(|| crate::axispick::AxisEvent::Refused(line.said(doc, profile))),
        });
        if let Some(missed) = missed {
            self.notices.push(frame::tool_notice(
                &crate::tools::ToolNotice::Axis(missed),
                Some((doc, evaluation)),
            ));
        } else if let Some(line) = clicked.flatten().and_then(line) {
            self.axis_clicked(&line.line);
        }
        Some(PickLines {
            offered: offered.into_segments(),
            refused: refused.into_segments(),
            lit: lit.into_segments(),
            said,
            takes_clicks: true,
            ..PickLines::default()
        })
    }

    /// **The selected revolve's axis, or the axes of the revolves that
    /// read the selected profile** ([`sketch::revolve_axes`]), drawn in
    /// the construction lane as `display` is seen
    /// ([`DisplayView::screen`]): a display aid sized on screen, so
    /// outside every fit.
    ///
    /// While an axis is picked, that of the revolve it is picked for, or
    /// none for a new one: the profile's lines are on offer then, and
    /// another revolve's axis would read as one of them.
    fn revolve_axes_lane(&self, display: &DisplayView) -> Vec<[f32; 3]> {
        let selected = match (self.tools.axis(), self.session.selection()) {
            (Some(tool), _) => tool.revolve(),
            (None, crate::session::Selection::Node(node)) => Some(*node),
            (None, _) => None,
        };
        let Some(selected) = selected else {
            return Vec::new();
        };
        let Some((doc, evaluation)) = self.session.landed_pair() else {
            return Vec::new();
        };
        let mut lane = marks::LegLane::default();
        let axes = sketch::revolve_axes(
            doc,
            evaluation,
            selected,
            display,
            self.delta.get(),
            self.session.tol(),
        );
        for polyline in axes.iter().flat_map(|axis| axis.polylines(display.screen)) {
            push_points(&mut lane, &polyline);
        }
        lane.into_segments()
    }

    /// **The committed profiles' lane** — the value that owns the
    /// display seam's rule ([`marks::LegLane`]) rather than a bare
    /// `Vec`. What it carries beyond the segments is `undrawn()` — how
    /// many legs the seam refused — and `extent()`, what a fit frames.
    /// Nothing here holds `undrawn()`: the badge that would say so is
    /// the CHROME row `an-overlay-leg-past-the-display-seam-is-not-badged`.
    ///
    /// From the landed evaluation, every frame, because a profile node
    /// has no body until something extrudes it and so nothing else
    /// would draw it. Left out: the profile the edit door is
    /// previewing, if any ([`DisplayView::previewed_profile`]) — drawn
    /// by its live preview, or by nothing while that preview has
    /// nothing to draw, and never also as it was committed. The create
    /// door's profile is not a node while it is composed, and comes to
    /// rest when its add is accepted (`Drafts::accepted`), so it has
    /// nothing to leave out.
    fn committed_lane(&mut self) -> (CommittedLanes, Vec<sketch::ShownDatum>) {
        let mut profiles = CommittedLanes::default();
        let mut datums = Vec::new();
        if let Some((doc, evaluation)) = self.session.landed_pair() {
            (self.viewport_reads.outlines_undrawn, datums) = push_committed(
                &mut profiles,
                doc,
                evaluation,
                self.delta.get(),
                self.unseen_display,
            );
        }
        (profiles, datums)
    }
}

/// **Where a real fold meets a real landing.**
///
/// The rules [`land`] obeys are values in [`crate::frame`] and are
/// asserted there over hand-built values, because `frame` is a
/// vocabulary and has to be testable with no session in existence.
/// This module is the driver, so the rows that need one are here: the
/// wiring — does `land` still ASK — and the composition the issue
/// reproduces, a document landing with a fault on the same frame it
/// books its own re-frame.
#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use eframe::egui;

    use super::{
        CommittedLanes, RayQuestion, configure_input, cursor_news, drawn_extent, drawn_index,
        egui_buttons, frame_camera, land, pointer_events, push_committed, push_loop, push_preview,
        push_previews, push_segment, push_step_marks, ray_asked_at, viewer_button,
    };
    use crate::camera::{self, Camera, CameraOp, fold_recorded};
    use crate::display::DisplayView;
    use crate::frame::{self, product_badge};
    use crate::idpass::{self, IdStep};
    use crate::input::{self, InputMap, PointerButton, ViewportEvent, ViewportSize};
    use crate::marks;
    use crate::pickcache::{self, NotIndexed};
    use crate::pickindex::{IdMap, PatchNameFault, PickError, PickIndex, PictureKey};
    use crate::props::SlotValue;
    use crate::scene::{self, DisplayTolerance};
    use crate::session::{DocSession, FaceSelection, SessionOp};
    use crate::sketch::{self, PreviewLoop, ProfilePreview, TIP_MARK_PX};
    use pncad::document::{Doc, ProfileProgram, SlotId};
    use pncad::geom_core::Tol;
    use pncad::select::HitTestError;

    /// **The scale bar is the longest round length under its span, in
    /// the working unit**: one, two or five times a power of ten of the
    /// unit, so a 2.5 mm part and an 80 mm one framed alike read
    /// different lengths, and an inch notation reads whole inches; a
    /// pane too narrow for the full span gets a shorter bar, and one too
    /// narrow for any, none.
    #[test]
    fn the_scale_bar_is_a_round_length_under_its_span() {
        use pncad::quantity::{IN, M, MM};
        let wide = 1.0e4;
        let bar = |metres_per_point: f64, unit: pncad::quantity::LengthUnit, room: f64| {
            super::scale_bar(metres_per_point, unit.def(), room).expect("a bar")
        };
        // 120 pt at 0.1 mm a point is 12 mm: the bar is 10 mm.
        let (metres, points) = bar(1.0e-4, M, wide);
        assert!((metres - 0.01).abs() < 1e-15, "{metres}");
        assert!((points - 100.0).abs() < 1e-9, "{points}");
        // 120 pt at 1 mm a point is 120 mm: the bar is 100 mm.
        assert!((bar(1.0e-3, MM, wide).0 - 0.1).abs() < 1e-15);
        // 120 pt at 3 mm a point is 360 mm: the bar is 200 mm.
        assert!((bar(3.0e-3, M, wide).0 - 0.2).abs() < 1e-15);
        // 120 pt at 5 mm a point is 600 mm: the bar is 500 mm.
        assert!((bar(5.0e-3, M, wide).0 - 0.5).abs() < 1e-15);
        // 120 pt at 1 mm a point is 4.72 in: the bar is 2 in, 50.8 mm.
        let (metres, _) = bar(1.0e-3, IN, wide);
        assert!((metres - 0.0508).abs() < 1e-15, "{metres}");
        // 120 pt at 0.5 mm a point is 2.36 in: the bar is 2 in too, and
        // 0.1 mm a point, 0.47 in: the bar is 0.2 in.
        assert!((bar(5.0e-4, IN, wide).0 - 0.0508).abs() < 1e-15);
        assert!((bar(1.0e-4, IN, wide).0 - 0.00508).abs() < 1e-15);
        // A pane with room for 60 pt at 1 mm a point: 50 mm, not 100.
        let (metres, points) = bar(1.0e-3, MM, 60.0);
        assert!(
            (metres - 0.05).abs() < 1e-15 && points <= 60.0,
            "{metres} {points}"
        );
        assert!(super::scale_bar(1.0e-3, MM.def(), 10.0).is_none());
        // Room for 30 pt at 1 mm a point holds a 20 mm bar, 20 pt: under
        // the floor, so none, though the room is over it.
        assert!(super::scale_bar(1.0e-3, MM.def(), 30.0).is_none());
        // Room for 26 pt at 0.1 mm a point reaches 2.6 mm: the bar is
        // 2 mm, 20 pt, and none is drawn.
        assert!(super::scale_bar(1.0e-4, MM.def(), 26.0).is_none());
        assert!(
            super::scale_bar(0.0, M.def(), wide).is_none()
                && super::scale_bar(f64::NAN, M.def(), wide).is_none()
        );
    }

    /// **The triad reads the camera**: from the default three-quarter
    /// view `z` points up the screen and toward the eye, and turning the
    /// camera a quarter turn about `z` turns `x` and `y` on screen.
    #[test]
    fn the_triad_points_each_axis_the_way_the_camera_sees_it() {
        let at = |yaw: f64| {
            Camera::new(
                pncad::geom_core::Point3::new(0.0, 0.0, 0.0),
                1.0,
                yaw,
                0.3,
                0.8,
                1.0,
            )
            .expect("a camera")
        };
        let [(x, xd, _), (y, yd, _), (z, zd, z_away)] = super::triad(&at(0.0));
        assert_eq!([x, y, z], ["x", "y", "z"]);
        assert!(
            zd[1] < 0.0 && zd[0].abs() < 1e-12 && !z_away,
            "z is up: {zd:?}"
        );
        // At yaw 0 the eye is on +x: y runs to the right, x toward the eye.
        assert!(yd[0] > 0.99, "y to the right: {yd:?}");
        assert!(xd[0].abs() < 1e-12, "x along the view: {xd:?}");
        let [(_, xq, _), (_, yq, _), _] = super::triad(&at(std::f64::consts::FRAC_PI_2));
        assert!(
            xq[0] < -0.99 && yq[0].abs() < 1e-12,
            "turned: x {xq:?}, y {yq:?}"
        );
    }

    fn framed() -> Camera {
        Camera::framing(Some(scene::plate_bounds()), 16.0 / 9.0).expect("the plate frames")
    }

    /// The re-frame `DocumentDerived::fit_camera` books when a document
    /// lands — the operation the viewport folds and lands on that very
    /// frame.
    fn the_re_frame_an_open_books() -> CameraOp {
        CameraOp::Frame {
            extent: Some(scene::plate_bounds()),
            aspect: 16.0 / 9.0,
        }
    }

    #[test]
    fn landing_a_clean_fold_does_not_clear_a_message_it_did_not_write() {
        let fit = the_re_frame_an_open_books();
        let mut camera = framed();
        let folded = fold_recorded(&camera, std::slice::from_ref(&fit));
        assert!(folded.refused.is_none(), "the re-frame applies");

        // A message about the DOCUMENT: a clean fold retires what the
        // camera said and nothing else, so this row goes red if the
        // expiry reaches past its own subject.
        let landing = frame::Message::new(
            frame::Subject::Document,
            "product: the landing's own news",
            frame::Retold::Again,
        );
        let mut status = Some(landing.clone());
        let mut notices = Vec::new();
        land(&mut camera, &mut notices, &mut status, &folded);
        assert_eq!(camera, folded.camera, "the camera still lands");
        assert_eq!(
            status,
            Some(landing),
            "and the line is not the fold's to clear"
        );
    }

    /// **A refused fold is NEWS, so it joins the frame rather than
    /// writing the line.**
    ///
    /// It used to assign the field here, which is what this sweep
    /// removed: `perform_batch` runs after the panes have drawn, so a
    /// sentence written straight to the field was erased by the same
    /// frame's accepted batch before the toolbar painted it. Going
    /// through `notices` puts it in `frame::frame_status`'s rank 2,
    /// where the batch's verdict can no longer outrank it.
    ///
    /// The older sentence on the line is left ALONE — a notice adds to
    /// what the frame has to say and takes nothing away — and the
    /// ranking is what decides between them.
    #[test]
    fn landing_a_refused_fold_is_news_and_joins_the_frames_notices() {
        let mut camera = framed();
        let refuses = CameraOp::Dolly { factor: 0.0 };
        let folded = fold_recorded(&camera, std::slice::from_ref(&refuses));
        let older =
            frame::Message::new(frame::Subject::Document, "older news", frame::Retold::Again);
        let mut status = Some(older.clone());
        let mut notices = Vec::new();
        land(&mut camera, &mut notices, &mut status, &folded);

        assert_eq!(
            notices.len(),
            1,
            "a refused fold is one notice: {notices:?}"
        );
        let raised = notices.first().expect("the notice just asserted");
        assert!(
            raised.text().contains("camera:") && raised.text().contains("dolly by a factor"),
            "{raised}"
        );
        assert_eq!(raised.subject(), frame::Subject::Camera);
        assert_eq!(
            status,
            Some(older),
            "and it writes nothing: the ranking decides, not the writer"
        );
    }

    /// **The refusal is put on the line by the RANKING, not by hand.**
    ///
    /// The two frames are composed the way the frame loop composes
    /// them: `land` on the first, then `frame::frame_status` over the
    /// notices it produced and `frame::apply` for the verdict — which
    /// is `perform_batch`'s own pair, with an empty batch because
    /// navigating acts on nothing. Reaching into `notices` for the
    /// message would assert the retirement against a sentence this row
    /// placed rather than one the frame landed, and the subject is
    /// exactly what the ranking decides: `frame::joined_subject`
    /// answers `Document` for two notices that disagree, and the
    /// `Expire(Camera)` below would then retire nothing. One notice is
    /// the case where the two answers coincide, and that coincidence
    /// is the row's premise rather than a step it skips.
    #[test]
    fn landing_a_clean_fold_retires_the_camera_refusal_it_landed_before() {
        // The item's own reproduction, through the driver: refuse a
        // camera operation, then navigate. Nothing acts, so nothing
        // clears the line, and before the subject rule the refusal
        // stayed for as long as the user orbited.
        let mut camera = framed();
        let refuses = CameraOp::Dolly { factor: 0.0 };
        let mut status = None;
        let folded = fold_recorded(&camera, std::slice::from_ref(&refuses));
        let mut notices = Vec::new();
        land(&mut camera, &mut notices, &mut status, &folded);
        assert_eq!(notices.len(), 1, "the refusal is news the frame carries");

        // The end of that frame: the ranking weighs what the frame
        // said against a batch that did nothing, and the winner
        // becomes the line.
        frame::apply(
            &mut status,
            frame::frame_status_untargeted(&notices, &[], None),
        );
        let landed = status.clone().expect("the ranking put the refusal up");
        assert_eq!(
            landed.subject(),
            frame::Subject::Camera,
            "and it is the RANKING that says what the line is about: {landed}"
        );

        let orbit = CameraOp::Orbit {
            yaw: 0.2,
            pitch: 0.1,
        };
        let folded = fold_recorded(&camera, std::slice::from_ref(&orbit));
        assert!(folded.refused.is_none(), "the orbit applies");
        let mut notices = Vec::new();
        land(&mut camera, &mut notices, &mut status, &folded);
        assert!(
            notices.is_empty(),
            "a clean fold has nothing to say: {notices:?}"
        );
        assert_eq!(
            status, None,
            "and the next camera event retires it, whatever that event says"
        );
    }

    #[test]
    fn a_gather_fault_the_tree_cannot_badge_outlives_the_open_that_raised_it() {
        // The composition the issue reproduces, end to end and through
        // the real doors: a landed pair whose product does not gather,
        // and the re-frame that landing books, on one frame.
        //
        // The fault is built by hand rather than provoked, and that is
        // the honest way round. A fault a document can REACH by an
        // ordinary edit — a placed body driven to a zero distance — is
        // a failed placement, which `frame::badge_site` sends to the node's
        // status. The ones it keeps for this channel are not authorable
        // from the panels.
        let tol = Tol::witness();
        let (doc, extrude) = scene::plate_with_hole(tol).expect("the plate authors");
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        assert!(
            session.product_fault().is_none(),
            "the plate's own product gathers: {:?}",
            session.product_fault()
        );

        // A landing that DOES fault, reached the way a user reaches it.
        let outcome = session.perform(SessionOp::SetSlot {
            node: extrude,
            slot: SlotId::Distance,
            value: SlotValue::Continuous(0.0),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        let fault = session.product_fault().expect("the gather refuses");
        // …and it is one a node's status carries, so the badge stays silent
        // and the node row is the channel. Both halves asserted, since
        // silence is only correct while the other channel speaks.
        assert!(
            product_badge(Some(fault), session.committed_doc()).is_none(),
            "a failed placement is its status's to badge: {fault}"
        );
        assert!(
            session
                .node_rows()
                .iter()
                .any(|row| matches!(row.status, crate::nodes::RowStatus::Failed { .. })),
            "and its status does badge it"
        );

        // Now the frame the issue is about: the message the landing
        // raised, and the re-frame the same landing booked. Whatever
        // the line holds when the fit is landed, the fit is not what
        // takes it away.
        let mut camera = framed();
        let fit = the_re_frame_an_open_books();
        let folded = fold_recorded(&camera, std::slice::from_ref(&fit));
        let raised = frame::Message::new(
            frame::Subject::Document,
            "product: a declared contact has no image in the graft",
            frame::Retold::Again,
        );
        let mut status = Some(raised.clone());
        let mut notices = Vec::new();
        land(&mut camera, &mut notices, &mut status, &folded);
        assert_eq!(
            status,
            Some(raised),
            "the re-frame an Open books is not news and erases none"
        );
    }

    /// A pane that senses what the viewport's does, driven by raw
    /// `egui` events.
    ///
    /// The viewport pane itself needs a GPU, a session and a scene;
    /// what the rows below are about is one part of it — the
    /// translation from what the toolkit says the pointer did to the
    /// vocabulary `input` consumes — so the probe allocates the same
    /// [`egui::Sense`] over a bare `Ui`, under the same
    /// [`configure_input`], and calls the same [`pointer_events`]
    /// [`ViewerBehavior::viewport_ui`] does.
    struct Pane {
        ctx: egui::Context,
        /// Whether the pane is a browser's page's.
        in_page: bool,
        /// How much of the screen's left the pane fills, in points.
        width: f32,
    }

    /// Where the probe's pointer aims: the middle of its 800x600
    /// screen, which is inside the pane the probe allocates.
    const AIM: egui::Pos2 = egui::pos2(400.0, 300.0);

    /// [`AIM`] in the pane's own physical pixels — the pane fills the
    /// screen from its origin and the probe runs at one pixel per
    /// point, so the two agree.
    const AIM_PX: [f64; 2] = [400.0, 300.0];

    impl Pane {
        fn new() -> Self {
            let ctx = egui::Context::default();
            configure_input(&ctx);
            Self {
                ctx,
                in_page: false,
                width: 800.0,
            }
        }

        fn in_page() -> Self {
            Self {
                in_page: true,
                ..Self::new()
            }
        }

        /// Run one frame and hand back the pointer events the viewport
        /// would read from it.
        fn frame(&self, events: Vec<egui::Event>) -> Vec<ViewportEvent> {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events,
                ..Default::default()
            };
            let mut read = Vec::new();
            let out = &mut read;
            let mut output = self.ctx.clone().run_ui(input, |ui| {
                let (_, response) = ui.allocate_exact_size(
                    egui::vec2(self.width, 600.0),
                    egui::Sense::click_and_drag(),
                );
                let (_, events) = pointer_events(&response, self.in_page, 1.0);
                *out = events;
            });
            // A frame's texture upload is the caller's to apply; this
            // probe paints nothing, and dropping it unapplied panics.
            output.textures_delta.clear();
            read
        }

        /// Lay the pane out and put the pointer on it. Two empty
        /// frames first: egui interacts against the PREVIOUS frame's
        /// widget rects, so nothing is hittable until one has been
        /// laid out.
        fn reach(&self) {
            self.frame(Vec::new());
            self.frame(Vec::new());
            self.frame(vec![egui::Event::PointerMoved(AIM)]);
        }
    }

    fn button(button: egui::PointerButton, pressed: bool, pos: egui::Pos2) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// Press and release without moving: what the toolkit calls a
    /// click. The release frame is the one that reports it.
    fn click(pane: &Pane, egui_button: egui::PointerButton) -> Vec<ViewportEvent> {
        pane.reach();
        pane.frame(vec![button(egui_button, true, AIM)]);
        pane.frame(vec![button(egui_button, false, AIM)])
    }

    /// Press and move: what the toolkit calls a drag. The moving frame
    /// is the one that reports it.
    fn drag(pane: &Pane, egui_button: egui::PointerButton) -> Vec<ViewportEvent> {
        drag_modified(pane, egui_button, egui::Modifiers::NONE)
    }

    /// The same drag with `modifiers` held.
    ///
    /// The modifier change is its own event because that is how the
    /// toolkit carries one: `InputState` keeps the modifier state
    /// across frames and only `ModifiersChanged` moves it, so a
    /// modifier named on a pointer event alone never reaches
    /// `i.modifiers`.
    fn drag_modified(
        pane: &Pane,
        egui_button: egui::PointerButton,
        modifiers: egui::Modifiers,
    ) -> Vec<ViewportEvent> {
        pane.reach();
        pane.frame(vec![
            egui::Event::ModifiersChanged(modifiers),
            egui::Event::PointerButton {
                pos: AIM,
                button: egui_button,
                pressed: true,
                modifiers,
            },
        ]);
        pane.frame(vec![egui::Event::PointerMoved(AIM + egui::vec2(40.0, 0.0))])
    }

    /// A wheel turn small enough that the toolkit hands it straight
    /// over: `InputState` smooths a wheel of eight points or more
    /// across several frames, and this probe reads one frame.
    const WHEEL_POINTS: f32 = 4.0;

    /// Turn the wheel over the pane with `modifiers` held, and hand
    /// back what the viewport read from that frame.
    fn turn_wheel(pane: &Pane, modifiers: egui::Modifiers) -> Vec<ViewportEvent> {
        pane.reach();
        pane.frame(vec![
            egui::Event::ModifiersChanged(modifiers),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, WHEEL_POINTS),
                phase: egui::TouchPhase::Move,
                modifiers,
            },
        ])
    }

    /// The scroll a plain [`turn_wheel`] denotes.
    fn a_wheels_scroll() -> ViewportEvent {
        ViewportEvent::Scroll {
            units: f64::from(WHEEL_POINTS) / 50.0,
        }
    }

    /// A δ, coarse enough to index the plate quickly.
    fn a_delta(mm: f64) -> DisplayTolerance {
        DisplayTolerance::new(mm * 1.0e-3).expect("a positive δ")
    }

    /// The plate, landed, plus the index of its landed evaluation at
    /// `delta`.
    fn plate_index(session: &DocSession, delta: DisplayTolerance) -> PickIndex {
        let (doc, eval) = session.landed_pair().expect("the inline seam lands");
        let generation = session
            .landed_generation()
            .expect("a landed evaluation has a generation");
        PickIndex::build(
            doc,
            eval,
            PictureKey::of(generation, delta, crate::world::Shown::none()),
            session.tol(),
        )
        .expect("the plate indexes")
    }

    /// **The picture's alphabet is its whole key — generation, δ and
    /// the shows — and the guard holds the δ part a generation-only
    /// check would drop.**
    ///
    /// The half a generation-only check would drop is δ: a δ typed
    /// while the document stands rebuilds the index at the SAME
    /// generation over a different tessellation, so the id map is a
    /// different alphabet under an identical generation. A guard that
    /// compared generations would pass the cross pairing below and read
    /// as co-identity while checking something else — which is the
    /// shape this unit was sent to remove, not to re-mint.
    #[test]
    fn the_drawn_index_is_the_one_whose_generation_and_delta_the_picture_carries() {
        let tol = Tol::witness();
        let (doc, extrude) = scene::plate_with_hole(tol).expect("the plate authors");
        let mut session = DocSession::inline(doc, tol);
        session.pump();

        let coarse = plate_index(&session, a_delta(0.5));
        let fine = plate_index(&session, a_delta(0.05));
        let key = PickIndex::key;
        assert_eq!(
            coarse.generation(),
            fine.generation(),
            "both index the same landed evaluation, so only δ separates them"
        );
        assert_ne!(
            coarse.key().delta(),
            fine.key().delta(),
            "and δ does separate them"
        );

        assert!(
            drawn_index(Some(&coarse), Some(key(&coarse))).is_some(),
            "the index the picture was built from IS the drawn index"
        );
        assert!(
            drawn_index(Some(&fine), Some(key(&coarse))).is_none(),
            "an index at another δ did not mint this picture's ids"
        );

        // The other half, over the same predicate: an edit lands a new
        // generation, and the index of it is not the index of the
        // picture still on screen.
        let outcome = session.perform(SessionOp::SetSlot {
            node: extrude,
            slot: SlotId::Distance,
            value: SlotValue::Continuous(0.004),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        let edited = plate_index(&session, a_delta(0.5));
        assert_ne!(
            edited.generation(),
            coarse.generation(),
            "the edit landed a new generation"
        );
        assert!(
            drawn_index(Some(&edited), Some(key(&coarse))).is_none(),
            "an index of the edited document did not mint the old picture's ids"
        );
    }

    /// **The false diagnosis this guard exists to stop, shown to be a
    /// real sentence, and shown to be unreachable through the guard.**
    ///
    /// A picture no index minted ids for — the startup mesh, whose
    /// corners all carry [`IdMap::NOTHING`] — makes the id pass answer
    /// *nothing* everywhere. Compared against a ray that names a face,
    /// that is a disagreement, and [`idpass::Disagreement`] writes it to
    /// the status line as *the two picking paths disagree*, which issue
    /// #1097 §4 tells an operator to read as an `R32Uint` clear fault.
    ///
    /// So the first assertion is that the sentence really is produced
    /// by the pairing, and the second is that `drawn_index` never hands
    /// the comparison that pairing.
    #[test]
    fn a_picture_no_index_minted_ids_for_is_not_compared_against_one() {
        let tol = Tol::witness();
        let (doc, _extrude) = scene::plate_with_hole(tol).expect("the plate authors");
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let index = plate_index(&session, a_delta(0.5));

        let id = index.ids().ids().next().expect("the plate draws patches");
        let named = index
            .face_of(id)
            .expect("an id of this index names its patch cleanly");

        let serial = 7u32;
        let nothing = idpass::IdReply {
            serial,
            read: Ok(IdMap::NOTHING),
        };
        assert_eq!(
            idpass::compare(
                &index,
                &DisplayView::none(),
                Some(&nothing),
                Some(serial),
                Ok(std::slice::from_ref(&named)),
            ),
            Some(idpass::IdNews::Disagreement(idpass::Disagreement {
                from_gpu: idpass::IdAnswer::Refused(PatchNameFault::Nothing),
                from_ray: vec![named],
            })),
            "nothing-under-the-cursor against a named face is a disagreement"
        );

        assert!(
            drawn_index(Some(&index), None).is_none(),
            "a picture with no index behind it is compared against no index"
        );
    }

    /// **A refused ray beside an id-pass face**: the plate's index, an
    /// evaluation of ANOTHER document its hit test refuses before
    /// reading a table (a distinct identity; a twin recipe derives the
    /// same one), a framed cursor, and an id-pass reply naming a face
    /// the plate really draws.
    struct RefusedRay {
        index: PickIndex,
        foreign: DocSession,
        camera: Camera,
        pane: ViewportSize,
        cursor: [f64; 2],
        named: FaceSelection,
        /// The id the named face is drawn under.
        id: u32,
        serial: u32,
        answer: idpass::IdReply,
    }

    fn refused_ray() -> RefusedRay {
        let tol = Tol::witness();
        let (doc, _extrude) = scene::plate_with_hole(tol).expect("the plate authors");
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let index = plate_index(&session, a_delta(0.5));
        let mut foreign =
            DocSession::inline(Doc::<ProfileProgram>::empty_derived("another", tol), tol);
        foreign.pump();
        let id = index.ids().ids().next().expect("the plate draws patches");
        let named = index
            .face_of(id)
            .expect("an id of this index names its patch cleanly");
        let serial = 7u32;
        RefusedRay {
            index,
            foreign,
            camera: framed(),
            pane: ViewportSize {
                width_px: 1600.0,
                height_px: 900.0,
            },
            cursor: [800.0, 450.0],
            named,
            id,
            serial,
            answer: idpass::IdReply {
                serial,
                read: Ok(id),
            },
        }
    }

    /// **A ray path that REFUSED is not a ray path that named
    /// nothing**, at the comparison itself: the same id-pass face is no
    /// verdict against the refusal and a disagreement against an empty
    /// answer, so the type tells the two apart.
    #[test]
    fn a_refused_ray_path_is_no_verdict_against_a_named_face() {
        let fixture = refused_ray();
        let foreign = fixture
            .foreign
            .evaluation()
            .expect("the other document lands");
        let refusal = fixture
            .index
            .faces_under_cursor(
                foreign,
                &fixture.camera,
                fixture.pane,
                fixture.cursor,
                &DisplayView::none(),
            )
            .expect_err("an evaluation of another document is refused");
        assert!(
            matches!(
                refusal,
                PickError::HitTest(HitTestError::EvaluationOfAnotherDocument { .. })
            ),
            "the planted refusal is the kernel declining: {refusal:?}"
        );
        let (index, answer, serial) = (&fixture.index, Some(&fixture.answer), Some(fixture.serial));
        let view = &DisplayView::none();
        assert_eq!(
            idpass::compare(index, view, answer, serial, Err(&refusal)),
            None,
            "a refused ray path is compared against nothing"
        );
        assert_eq!(
            idpass::compare(index, view, answer, serial, Ok(&[])),
            Some(idpass::IdNews::Disagreement(idpass::Disagreement {
                from_gpu: idpass::IdAnswer::Named(fixture.named),
                from_ray: Vec::new(),
            })),
            "while a ray path that answered nothing is contradicted by the face"
        );
    }

    /// **A failed readback is said as the device's fault, beside every
    /// ray answer, and never as the two paths disagreeing.** The rows
    /// the fault would have produced folded into [`IdMap::NOTHING`] sit
    /// beside it: a disagreement over a named face, silence over empty
    /// space, and no verdict beside a refusal.
    #[test]
    fn a_failed_readback_is_the_devices_fault_beside_any_ray_answer() {
        let fixture = refused_ray();
        let foreign = fixture
            .foreign
            .evaluation()
            .expect("the other document lands");
        let display = DisplayView::none();
        let refusal = fixture
            .index
            .faces_under_cursor(
                foreign,
                &fixture.camera,
                fixture.pane,
                fixture.cursor,
                &display,
            )
            .expect_err("an evaluation of another document is refused");
        let (index, serial) = (&fixture.index, fixture.serial);
        let named = std::slice::from_ref(&fixture.named);
        let fault = idpass::ReadbackFault::Wait("Timeout".to_owned());
        let failed = idpass::IdReply {
            serial,
            read: Err(fault.clone()),
        };
        let folded = idpass::IdReply {
            serial,
            read: Ok(IdMap::NOTHING),
        };
        let none: &[FaceSelection] = &[];
        let rays = [
            (
                "a ray that names a face",
                Ok(named),
                Some(idpass::IdNews::Disagreement(idpass::Disagreement {
                    from_gpu: idpass::IdAnswer::Refused(PatchNameFault::Nothing),
                    from_ray: named.to_vec(),
                })),
            ),
            ("a ray that names nothing", Ok(none), None),
            ("a ray that refused", Err(&refusal), None),
        ];
        for (ray, from_ray, as_nothing) in rays {
            assert_eq!(
                idpass::compare(index, &display, Some(&failed), Some(serial), from_ray),
                Some(idpass::IdNews::NoReadback(fault.clone())),
                "beside {ray}, a failed readback is the device's fault"
            );
            assert_eq!(
                idpass::compare(index, &display, Some(&folded), Some(serial), from_ray),
                as_nothing,
                "beside {ray}, the same fault read as the clear value says something else"
            );
        }
        for (ray, from_ray) in [
            ("a ray that names a face", Ok(named)),
            ("a refusal", Err(&refusal)),
        ] {
            assert_eq!(
                idpass::compare(index, &display, Some(&failed), Some(serial + 1), from_ray),
                None,
                "beside {ray}, a fault answering another query is stale like any reply"
            );
        }
        let said = idpass::IdNews::NoReadback(fault).to_string();
        assert!(
            said.contains("no answer") && said.contains("Timeout") && !said.contains("disagree"),
            "the sentence names the device's fault and no disagreement: {said}"
        );
    }

    /// **A ray refusal is said exactly once a frame — by the pick path
    /// when it asked, by the comparison when it did not — and never as
    /// a disagreement.** This drives the pane's own wiring
    /// (`ray_asked_at`, `cursor_news`) across the two frames the id
    /// log distinguishes.
    ///
    /// The second frame is the one the pick path skips: the camera
    /// orbits under a still cursor, which the id log reads as `Hold`,
    /// so no hover asks the ray, while the comparison asks it through
    /// the moved camera. The refusal a camera move ALONE can bring on
    /// is the hit test's unnamed-entity arm, which nothing in this
    /// crate can plant; the evaluation of another document stands in
    /// for it, and what this row pins is who says a refusal on a frame
    /// nobody else asked the ray, not which refusal it is.
    #[test]
    fn a_ray_refusal_the_pick_path_did_not_ask_for_is_said_by_the_comparison() {
        let fixture = refused_ray();
        let (foreign_doc, foreign) = fixture
            .foreign
            .landed_pair()
            .expect("the other document lands");
        let display = DisplayView::none();
        let at = fixture.cursor;
        let actions = [input::PickAction::Hover(at)];
        let subject = idpass::IdSubject {
            revision: 1,
            generation: Some(fixture.index.generation()),
        };
        let mut log = idpass::IdQueryLog::new();

        // The cursor arrives: a new question, and the pick path asks
        // the ray there — so it says the refusal, and the comparison
        // says nothing.
        let arrived = log.step(Some(at), subject);
        let serial = match arrived {
            IdStep::Ask { serial } => Some(serial),
            IdStep::Hold | IdStep::Void => None,
        }
        .expect("a cursor arriving is a new question");
        // The id pass's answer to THIS question, naming a face: fresh,
        // so a ray answer read as empty would be a disagreement.
        let answer = idpass::IdReply {
            serial,
            read: Ok(fixture.id),
        };
        assert!(
            ray_asked_at(&actions, arrived, at),
            "the hover asks the ray"
        );
        let asked = RayQuestion {
            doc: foreign_doc,
            eval: foreign,
            camera: &fixture.camera,
            viewport: fixture.pane,
            cursor: at,
            display: &display,
        };
        assert_eq!(
            cursor_news(
                &fixture.index,
                asked,
                Some(&answer),
                log.outstanding(),
                true
            ),
            Vec::new(),
            "the pick path said this refusal; the comparison adds nothing"
        );

        // The camera orbits; the cursor does not move.
        let moved = camera::apply(
            &fixture.camera,
            &CameraOp::Orbit {
                yaw: 0.3,
                pitch: 0.1,
            },
        )
        .expect("the orbit applies");
        let held = log.step(Some(at), subject);
        assert_eq!(held, IdStep::Hold, "the id log does not read the camera");
        assert!(
            !ray_asked_at(&actions, held, at),
            "so the hover skips the frame and nobody on the pick path asks the ray"
        );
        let unasked = RayQuestion {
            camera: &moved,
            ..asked
        };
        let refusal = fixture
            .index
            .faces_under_cursor(foreign, &moved, fixture.pane, at, &display)
            .expect_err("the moved ray is refused");
        assert_eq!(
            cursor_news(
                &fixture.index,
                unasked,
                Some(&answer),
                log.outstanding(),
                false
            ),
            vec![frame::pick_refusal(&refusal, (foreign_doc, foreign))],
            "the comparison says the refusal in the pick path's own words"
        );
    }

    /// **What the pane says about an id the drawn index never
    /// assigned**, through its own wiring (`cursor_news`) over a real
    /// plate: the id, the ray's answer at the first cursor whose ray
    /// answer `wanted` accepts, and the news.
    ///
    /// An unassigned id is what a corrupt readback looks like. Read as
    /// the clear value, it was misreported both ways: as *id buffer
    /// nothing* against a ray that named a face, and as silent
    /// agreement against a ray that named nothing. The two rows below
    /// each ask one of those cursors. The ray's faces come back in
    /// words, as the landed document speaks them within its evaluation.
    fn unassigned_id_news(
        wanted: impl Fn(&[FaceSelection]) -> bool,
    ) -> (u32, Vec<FaceSelection>, Vec<String>, Vec<frame::Message>) {
        let tol = Tol::witness();
        let (doc, _extrude) = scene::plate_with_hole(tol).expect("the plate authors");
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let index = plate_index(&session, a_delta(0.5));
        let (landed, eval) = session.landed_pair().expect("the plate lands");
        let unassigned = index.ids().ids().max().expect("the plate draws patches") + 1;
        assert!(
            index.name_of(unassigned) == Err(PatchNameFault::Unassigned { id: unassigned }),
            "an id past the last assigned one is no entry of this index"
        );
        let camera = framed();
        let pane = ViewportSize {
            width_px: 1600.0,
            height_px: 900.0,
        };
        let display = DisplayView::none();
        // The pane's corner, then out from the plate's centre (its
        // hole) along the horizontal.
        let (cursor, from_ray) = std::iter::once([1.0, 1.0])
            .chain((0..16).map(|step| [800.0 - 40.0 * f64::from(step), 450.0]))
            .map(|cursor| {
                let faces = index
                    .faces_under_cursor(eval, &camera, pane, cursor, &display)
                    .expect("the plate's ray path answers");
                (cursor, faces)
            })
            .find(|(_, faces)| wanted(faces))
            .expect("some cursor's ray answer is the one asked for");

        let mut log = idpass::IdQueryLog::new();
        let subject = idpass::IdSubject {
            revision: 1,
            generation: Some(index.generation()),
        };
        let serial = match log.step(Some(cursor), subject) {
            IdStep::Ask { serial } => Some(serial),
            IdStep::Hold | IdStep::Void => None,
        }
        .expect("a cursor arriving is a new question");
        let question = RayQuestion {
            doc: landed,
            eval,
            camera: &camera,
            viewport: pane,
            cursor,
            display: &display,
        };
        let answer = idpass::IdReply {
            serial,
            read: Ok(unassigned),
        };
        let news = cursor_news(&index, question, Some(&answer), log.outstanding(), true);
        let spoken = from_ray
            .iter()
            .map(|face| {
                let by = pncad::document::Speaker::of(landed).within(eval);
                crate::nodes::said_in(
                    landed,
                    &pncad::document::Said(&crate::nodes::PickedName::face(face), by).sentence(),
                )
            })
            .collect();
        (unassigned, from_ray, spoken, news)
    }

    /// Over what the ray calls empty space, an unassigned id is said,
    /// not agreed with.
    #[test]
    fn an_unassigned_id_over_empty_space_is_said_as_that_id() {
        let (id, _, _, news) = unassigned_id_news(<[FaceSelection]>::is_empty);
        assert_eq!(
            news,
            vec![frame::Message::new(
                frame::Subject::Cursor,
                format!(
                    "picking paths disagree at the cursor: id buffer id {id}, \
                     which this index never assigned, ray nothing"
                ),
                frame::Retold::Again,
            )],
        );
    }

    /// Against a ray that named a face, an unassigned id is said as the
    /// id, not as the id buffer naming nothing.
    #[test]
    fn an_unassigned_id_against_a_named_face_is_said_as_that_id() {
        let (id, from_ray, spoken, news) = unassigned_id_news(|faces| faces.len() == 1);
        let (face, said) = from_ray
            .first()
            .zip(spoken.first())
            .expect("the helper returns the one-face answer it was asked for");
        assert!(
            said.contains("Extrude") && !said.contains(&format!("{:?}", face.name.path)),
            "the face's minter is said as the landed document holds it, and no path: {said}"
        );
        let texts: Vec<String> = news.iter().map(frame::Message::text).collect();
        assert_eq!(
            texts,
            [format!(
                "picking paths disagree at the cursor: id buffer id {id}, \
                 which this index never assigned, ray {said}"
            )],
            "an unassigned id against a named face is a disagreement, said once"
        );
    }

    /// **An id the index never assigned is said beside a refused ray**,
    /// through the pane's wiring, on both frames the refusal can be
    /// said on: after the pick path's own refusal when it asked the
    /// ray, and after the comparison's when it did not. A refused ray
    /// makes no claim for the id to contradict, and the id needs none:
    /// no patch of this picture is drawn under it.
    #[test]
    fn an_unassigned_id_beside_a_refused_ray_is_said_as_that_id() {
        let fixture = refused_ray();
        let (foreign_doc, foreign) = fixture
            .foreign
            .landed_pair()
            .expect("the other document lands");
        let display = DisplayView::none();
        let unassigned = fixture
            .index
            .ids()
            .ids()
            .max()
            .expect("the plate draws patches")
            + 1;
        assert!(
            fixture.index.name_of(unassigned) == Err(PatchNameFault::Unassigned { id: unassigned }),
            "an id past the last assigned one is no entry of this index"
        );
        let refusal = fixture
            .index
            .faces_under_cursor(
                foreign,
                &fixture.camera,
                fixture.pane,
                fixture.cursor,
                &display,
            )
            .expect_err("an evaluation of another document is refused");
        let mut log = idpass::IdQueryLog::new();
        let subject = idpass::IdSubject {
            revision: 1,
            generation: Some(fixture.index.generation()),
        };
        let serial = match log.step(Some(fixture.cursor), subject) {
            IdStep::Ask { serial } => Some(serial),
            IdStep::Hold | IdStep::Void => None,
        }
        .expect("a cursor arriving is a new question");
        let answer = idpass::IdReply {
            serial,
            read: Ok(unassigned),
        };
        let question = RayQuestion {
            doc: foreign_doc,
            eval: foreign,
            camera: &fixture.camera,
            viewport: fixture.pane,
            cursor: fixture.cursor,
            display: &display,
        };
        let said = frame::Message::new(
            frame::Subject::Cursor,
            format!(
                "id buffer at the cursor: id {unassigned}, which no patch of this picture draws"
            ),
            frame::Retold::Again,
        );
        assert_eq!(
            cursor_news(
                &fixture.index,
                question,
                Some(&answer),
                log.outstanding(),
                true
            ),
            vec![said.clone()],
            "the pick path said the refusal; the comparison says the id"
        );
        assert_eq!(
            cursor_news(
                &fixture.index,
                question,
                Some(&answer),
                log.outstanding(),
                false
            ),
            vec![frame::pick_refusal(&refusal, (foreign_doc, foreign)), said],
            "nobody else said the refusal, so the comparison says it, and the id after it"
        );
    }

    /// **The id buffer's clear value beside a refused ray is no
    /// verdict**: *nothing* is a claim only a ray answer could
    /// contradict, so on the frame the pick path asked the comparison
    /// adds nothing, and on the frame it did not it says the refusal
    /// alone.
    #[test]
    fn nothing_beside_a_refused_ray_is_no_verdict() {
        let fixture = refused_ray();
        let (foreign_doc, foreign) = fixture
            .foreign
            .landed_pair()
            .expect("the other document lands");
        let display = DisplayView::none();
        let refusal = fixture
            .index
            .faces_under_cursor(
                foreign,
                &fixture.camera,
                fixture.pane,
                fixture.cursor,
                &display,
            )
            .expect_err("an evaluation of another document is refused");
        let answer = idpass::IdReply {
            serial: fixture.serial,
            read: Ok(IdMap::NOTHING),
        };
        let question = RayQuestion {
            doc: foreign_doc,
            eval: foreign,
            camera: &fixture.camera,
            viewport: fixture.pane,
            cursor: fixture.cursor,
            display: &display,
        };
        let serial = Some(fixture.serial);
        assert_eq!(
            cursor_news(&fixture.index, question, Some(&answer), serial, true),
            Vec::new(),
            "the pick path said the refusal, and nothing beside it is no news"
        );
        assert_eq!(
            cursor_news(&fixture.index, question, Some(&answer), serial, false),
            vec![frame::pick_refusal(&refusal, (foreign_doc, foreign))],
            "the comparison says the refusal alone"
        );
    }

    /// **An id-buffer word that lands on a hidden placement's patch is an
    /// id this picture does not draw**, not the face the index names it:
    /// the index keeps a hidden part's ids and names them, and the
    /// picture draws none of them, so reading the word as that name
    /// would say the id buffer saw a face that is not on screen. Driven
    /// through the pane's wiring beside a ray that answered, and at the
    /// comparison beside one that refused.
    #[test]
    fn a_hidden_roots_patch_id_is_said_as_an_id_this_picture_does_not_draw() {
        let tol = Tol::witness();
        let (doc, _extrude) = scene::plate_with_hole(tol).expect("the plate authors");
        assert_eq!(doc.placements().len(), 1, "the plate is placed once");
        let copy = *doc.placements().first().expect("the plate is placed");
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let index = plate_index(&session, a_delta(0.5));
        let (landed, eval) = session.landed_pair().expect("the plate lands");
        let id = *index
            .ids_of_node(copy)
            .first()
            .expect("the plate's placement draws patches");
        let named = index
            .face_of(id)
            .expect("an id of this index names its patch cleanly");
        let hidden = DisplayView {
            hidden_drawn: vec![crate::world::Drawn::whole(copy)],
            ..DisplayView::none()
        };
        let camera = framed();
        let pane = ViewportSize {
            width_px: 1600.0,
            height_px: 900.0,
        };
        let cursor = [800.0, 450.0];
        assert!(
            index
                .faces_under_cursor(eval, &camera, pane, cursor, &hidden)
                .expect("the plate's ray path answers")
                .is_empty(),
            "with its only placement hidden the plate is out of the ray path's answer"
        );

        let serial = 7u32;
        let answer = idpass::IdReply {
            serial,
            read: Ok(id),
        };
        assert_eq!(
            idpass::compare(
                &index,
                &DisplayView::none(),
                Some(&answer),
                Some(serial),
                Ok(&[])
            ),
            Some(idpass::IdNews::Disagreement(idpass::Disagreement {
                from_gpu: idpass::IdAnswer::Named(named),
                from_ray: Vec::new(),
            })),
            "shown, the same word is the face the index names"
        );

        let question = RayQuestion {
            doc: landed,
            eval,
            camera: &camera,
            viewport: pane,
            cursor,
            display: &hidden,
        };
        assert_eq!(
            cursor_news(&index, question, Some(&answer), Some(serial), true),
            vec![frame::Message::new(
                frame::Subject::Cursor,
                format!(
                    "picking paths disagree at the cursor: id buffer id {id}, \
                     which no patch of this picture draws, ray nothing"
                ),
                frame::Retold::Again,
            )],
            "hidden, it is an id this picture does not draw"
        );

        let fixture = refused_ray();
        let foreign = fixture
            .foreign
            .evaluation()
            .expect("the other document lands");
        // The refusal is planted where a ray is still asked of a drawn
        // part: `compare` reads only that the ray refused.
        let refusal = fixture
            .index
            .faces_under_cursor(foreign, &camera, pane, cursor, &DisplayView::none())
            .expect_err("an evaluation of another document is refused");
        assert_eq!(
            idpass::compare(&index, &hidden, Some(&answer), Some(serial), Err(&refusal)),
            Some(idpass::IdNews::BesideRefusal { id }),
            "and beside a refused ray it is still said"
        );
    }

    /// **A click over a picture the index in hand did not draw is
    /// refused, typed** — Ev's ruling, 2026-09-15.
    ///
    /// This row is the PAIR of predicates the pick path composes, over
    /// a real session: `drawn_index` answers `None` for an index that
    /// did not mint the picture's corners, and the index it declined
    /// is what `pickcache::unindexed` reads
    /// [`NotIndexed::AnotherPicture`] from. Each assertion can fail for
    /// the reason the rule exists: a generation-only guard passes the
    /// cross pairing, and a door that ignored the held index says *the
    /// picture has no pick index* over one that plainly has.
    ///
    /// **What it does not assert is the wiring**, and no row in this
    /// crate can. `ViewerBehavior::viewport_ui` is a private method
    /// over an `egui::Ui` that paints through a wgpu callback and
    /// borrows twenty-odd fields of the application, so it is driven by
    /// nothing headless — the probe below reaches only the event
    /// translation, for the same reason. That the pick path asks
    /// `drawn_index` rather than the index in hand is held by its one
    /// call site being one line, the way
    /// `crates/viewer/tests/panel_display.rs` records for the
    /// parameter field's widget.
    #[test]
    fn a_click_over_a_picture_the_index_did_not_draw_is_refused_typed() {
        let tol = Tol::witness();
        let (doc, _extrude) = scene::plate_with_hole(tol).expect("the plate authors");
        let mut session = DocSession::inline(doc, tol);
        session.pump();

        let drawn = plate_index(&session, a_delta(0.5));
        let landed = plate_index(&session, a_delta(0.05));
        let picture = drawn.key();
        assert!(
            drawn_index(Some(&landed), Some(picture.clone())).is_none(),
            "the index in hand describes a rebuild the picture is not"
        );

        let click = [input::PickAction::Select([10.0, 10.0])];
        assert_eq!(
            pickcache::unindexed(&click, Some(&landed), pickcache::IndexSeam::Idle),
            Some(NotIndexed::AnotherPicture),
            "so the click gets the picture's answer, which is a refusal",
        );
        assert_eq!(
            pickcache::unindexed(
                &[
                    input::PickAction::Hover([10.0, 10.0]),
                    input::PickAction::ClearHover,
                ],
                Some(&landed),
                pickcache::IndexSeam::Idle,
            ),
            None,
            "and a hover, pushed every frame the pointer is inside the \
             pane, is not news",
        );

        // The other side of the same door: the index that DID draw the
        // picture answers, so nothing is refused over it.
        assert!(
            drawn_index(Some(&drawn), Some(picture)).is_some(),
            "the index that minted the picture's corners still answers",
        );
    }

    /// **[`egui_buttons`] is every toolkit button exactly once, and
    /// that is a THEOREM rather than a reading of the list.**
    ///
    /// Three facts compose to it. The array's length is
    /// `egui::NUM_POINTER_BUTTONS`, which the compiler checks against
    /// the declaration. [`viewer_button`]'s exhaustive match means the
    /// enum has exactly that many variants — an egui that adds one
    /// without raising the constant reds there. And this row says the
    /// entries are pairwise distinct. `n` distinct members of an
    /// `n`-member set are all of them, so the array is a permutation
    /// of the enum: nothing missing, nothing doubled.
    ///
    /// **Without this row the length is the only hold, and length
    /// alone is not membership.** `[Primary; NUM_POINTER_BUTTONS]`
    /// compiles, and the rows below derive their expectations from
    /// [`egui_buttons`] itself, so a doubled entry asks one button
    /// twice and another never — silently, for any pair the viewer
    /// binds nothing to. A complete list held only by its length is
    /// the class this fix was sent to close, and it would have been
    /// re-minted here.
    #[test]
    fn the_toolkits_buttons_are_each_asked_exactly_once() {
        let buttons = egui_buttons();
        for (index, button) in buttons.iter().enumerate() {
            for other in &buttons[index + 1..] {
                assert_ne!(button, other, "{buttons:?} asks a button twice");
            }
        }
    }

    /// **Every button the toolkit can report reaches the pane, and
    /// what [`viewer_button`] says of it is what comes out.**
    ///
    /// This row is over the PLUMBING, and its reach is exactly that.
    /// Buttons come from [`egui_buttons`] and the expectation from
    /// [`viewer_button`], so a button the loop stopped polling fails
    /// here — the defect this row was written for, where a button
    /// produced no event and no reader could tell that from a button
    /// nobody pressed.
    ///
    /// **What it cannot catch is a change to `viewer_button` itself**,
    /// because both sides of the assertion move with it: give `Extra1`
    /// an arm and this row stays green, having asked for the new
    /// answer and got it. The decision that function encodes is held
    /// by [`the_pairing_is_the_one_this_module_intends`] instead, and
    /// the two rows are complementary rather than overlapping.
    #[test]
    fn every_toolkit_button_the_adapter_binds_produces_its_click() {
        for egui_button in egui_buttons() {
            let events = click(&Pane::new(), egui_button);
            let expected: Vec<ViewportEvent> = viewer_button(egui_button)
                .map(|button| ViewportEvent::Click {
                    button,
                    pos_px: AIM_PX,
                })
                .into_iter()
                .collect();
            assert_eq!(events, expected, "clicking {egui_button:?}");
        }
    }

    /// The same plumbing over drags, with the same reach and the same
    /// blind spot: the three main buttons already dragged before this
    /// unit, so what it adds is the side buttons, whose events stop at
    /// [`viewer_button`]'s `None` rather than at a loop that never
    /// asked. Whether `None` is the right answer for them is
    /// [`the_pairing_is_the_one_this_module_intends`]'s to say.
    #[test]
    fn every_toolkit_button_the_adapter_binds_produces_its_drag() {
        for egui_button in egui_buttons() {
            let events = drag(&Pane::new(), egui_button);
            let expected: Vec<ViewportEvent> = viewer_button(egui_button)
                .map(|button| ViewportEvent::Drag {
                    button,
                    shift: false,
                    alt: false,
                    delta_px: [40.0, 0.0],
                })
                .into_iter()
                .collect();
            assert_eq!(events, expected, "dragging {egui_button:?}");
        }
    }

    /// **The table decides which click selects, and the pane produces
    /// the click it names.**
    ///
    /// [`input::Binding::Click`] may name any button of the
    /// vocabulary, and `InputMap::pick` reads the table rather than a
    /// fixed button. `InputMap` is `pub` with `pub` fields and
    /// re-exported from the crate root, so an embedder can bind the
    /// middle click — which selects only if the pane produces a click
    /// for every button, not for `Primary` alone.
    ///
    /// **The bound buttons are DERIVED, not listed.** Filtering
    /// [`egui_buttons`] through [`viewer_button`] is every button the
    /// viewer binds, by construction: a hand-written
    /// `[Primary, Secondary, Middle]` here would be a complete list of
    /// [`input::PointerButton`] that nothing forces — the shape
    /// `work/chrome/viewer-suites-hold-hand-written-complete-variant-lists.md`
    /// catalogues, and one `viewer-vocab-declared-once.sh` names as a
    /// blind spot it cannot see. Derived, the row also widens itself
    /// on the day a side button gains a binding.
    #[test]
    fn a_click_selects_through_whichever_button_the_map_binds() {
        for egui_button in egui_buttons() {
            let Some(select_button) = viewer_button(egui_button) else {
                continue;
            };
            let map = InputMap {
                bindings: Box::leak(Box::new([input::Binding::Click {
                    button: select_button,
                }])),
                ..InputMap::DEFAULT
            };
            assert_eq!(
                input::pick_stream(&map, &click(&Pane::new(), egui_button)),
                vec![input::PickAction::Select(AIM_PX)],
                "a click of {select_button:?}, the button this map binds, selects"
            );
        }
    }

    /// **The pairing itself, written a second time so that changing it
    /// by accident is red.**
    ///
    /// Everything else about the adapter is derivable and so is
    /// derived. This is not: which toolkit button denotes which of the
    /// viewer's is a naming decision, with nothing in the tree to
    /// check it against. Swapping two arms of [`viewer_button`]
    /// type-checks, keeps the set complete and the list a permutation,
    /// and leaves every other row here green — because they all ask
    /// that function what to expect. The mouse would simply behave
    /// wrongly.
    ///
    /// So the table is stated twice on purpose, and the second copy
    /// costs an edit that has to be made deliberately in two places.
    /// **That cost is the guard, not a defect in it.** Both copies are
    /// exhaustive matches over a closed enum, so neither can fall
    /// behind the toolkit while the other moves: a sixth
    /// `egui::PointerButton` reds them together.
    /// **A drag carries the two modifiers this viewport binds, and the
    /// other three leave no trace on it.**
    ///
    /// Two claims, and the second is the one nothing else can make.
    /// [`viewer_modifiers`]'s pattern holds the SET of fields it reads;
    /// the PAIRING — shift into the first half of the returned pair,
    /// alt into the second — is a naming decision with nothing to
    /// derive it from, and swapping the two type-checks while turning
    /// every constrain into an orbit and back. That is the same gap
    /// [`viewer_button`]'s doc names for the button table, answered the
    /// same way: a second statement of the table, here at the far end
    /// of a real toolkit frame.
    #[test]
    fn a_drag_carries_the_two_modifiers_this_viewport_binds() {
        for (modifiers, expected) in [
            (egui::Modifiers::NONE, (false, false)),
            (egui::Modifiers::SHIFT, (true, false)),
            (egui::Modifiers::ALT, (false, true)),
            (egui::Modifiers::CTRL, (false, false)),
            (egui::Modifiers::COMMAND, (false, false)),
            (egui::Modifiers::MAC_CMD, (false, false)),
        ] {
            let pane = Pane::new();
            let events = drag_modified(&pane, egui::PointerButton::Middle, modifiers);
            let (shift, alt) = expected;
            assert_eq!(
                events,
                vec![ViewportEvent::Drag {
                    button: PointerButton::Middle,
                    shift,
                    alt,
                    delta_px: [40.0, 0.0],
                }],
                "what a middle drag carries with {modifiers:?} held"
            );
        }
    }

    /// **A plain wheel is the one scroll this viewport binds.**
    ///
    /// The control the shift row below needs: it asserts that a
    /// modified wheel produces NO scroll, and a probe that never
    /// delivered a wheel event at all would satisfy it.
    #[test]
    fn a_plain_wheel_is_the_one_scroll_this_viewport_binds() {
        let pane = Pane::new();
        assert_eq!(
            turn_wheel(&pane, egui::Modifiers::NONE),
            vec![a_wheels_scroll()]
        );
    }

    /// **A ctrl/⌘+wheel is a wheel**: the same scroll a plain wheel
    /// produces, and nothing in the toolkit's zoom accumulator. Both
    /// halves fail if the probe's [`configure_input`] is dropped — the
    /// toolkit then spends the wheel as a zoom and the viewport reads
    /// nothing. That the application calls it too is
    /// `app::tests::startup_reads_every_wheel_as_a_scroll`'s claim.
    #[test]
    fn a_ctrl_wheel_is_the_same_scroll_as_a_plain_wheel() {
        for modifiers in [
            egui::Modifiers::CTRL,
            egui::Modifiers::MAC_CMD,
            egui::Modifiers::COMMAND,
        ] {
            let pane = Pane::new();
            assert_eq!(
                turn_wheel(&pane, modifiers),
                vec![a_wheels_scroll()],
                "a wheel with {modifiers:?} held zooms as a plain wheel does"
            );
            assert_eq!(
                pane.ctx.input(|i| i.zoom_delta()),
                1.0,
                "a wheel with {modifiers:?} held is no magnification"
            );
        }
    }

    /// **A pinch is read as the ratio the toolkit reports**: a
    /// trackpad's `Event::Zoom` arrives as [`ViewportEvent::Pinch`]
    /// carrying the same factor, and nothing else.
    #[test]
    fn a_trackpad_pinch_is_a_pinch_event_with_its_factor() {
        let pane = Pane::new();
        pane.reach();
        assert_eq!(
            pane.frame(vec![egui::Event::Zoom(1.1)]),
            vec![ViewportEvent::Pinch {
                factor: f64::from(1.1_f32)
            }]
        );
    }

    /// The events that `eframe`'s web backend makes of `finger` doing
    /// `phase` at `at`, where the first finger is at `first`: it presses
    /// the button again at the second finger, releases it when either
    /// lifts, and says nothing to the pointer of a cancelled touch.
    fn finger(
        phase: egui::TouchPhase,
        finger: u64,
        at: egui::Pos2,
        first: egui::Pos2,
    ) -> Vec<egui::Event> {
        let mut events = match phase {
            egui::TouchPhase::Start => vec![button(egui::PointerButton::Primary, true, first)],
            egui::TouchPhase::Move => vec![egui::Event::PointerMoved(first)],
            egui::TouchPhase::End => vec![
                button(egui::PointerButton::Primary, false, first),
                egui::Event::PointerGone,
            ],
            egui::TouchPhase::Cancel => vec![],
        };
        events.push(egui::Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(finger),
            phase,
            pos: at,
            force: None,
        });
        events
    }

    /// **In a page a tap selects, and one finger dragged pans by its
    /// whole travel** and selects nothing.
    #[test]
    fn one_finger_taps_and_pans() {
        use egui::TouchPhase::{End, Move, Start};
        let pane = Pane::in_page();
        pane.reach();
        let there = AIM + egui::vec2(40.0, -20.0);
        assert_eq!(pane.frame(finger(Start, 0, AIM, AIM)), vec![]);
        assert_eq!(
            input::pick_stream(&InputMap::DEFAULT, &pane.frame(finger(End, 0, AIM, AIM))),
            vec![input::PickAction::Select(AIM_PX)],
            "a tap"
        );
        pane.frame(finger(Start, 0, AIM, AIM));
        assert_eq!(
            pane.frame(finger(Move, 0, there, there)),
            vec![ViewportEvent::TouchDrag {
                delta_px: [40.0, -20.0]
            }],
            "a drag"
        );
        let lifted = pane.frame(finger(End, 0, there, there));
        assert_eq!(lifted, vec![], "the lift after a drag");
    }

    /// **Elsewhere a touch is the pointer that the toolkit makes of it**:
    /// one finger, or a pen, drags the primary button.
    #[test]
    fn outside_a_page_a_touch_drags_the_primary_button() {
        let pane = Pane::new();
        pane.reach();
        pane.frame(finger(egui::TouchPhase::Start, 0, AIM, AIM));
        let there = AIM + egui::vec2(40.0, 0.0);
        assert_eq!(
            pane.frame(finger(egui::TouchPhase::Move, 0, there, there)),
            vec![ViewportEvent::Drag {
                button: PointerButton::Primary,
                shift: false,
                alt: false,
                delta_px: [40.0, 0.0],
            }]
        );
    }

    /// **A click whose release comes with the pointer's leaving is none
    /// for a mouse**, in a page or out of it: the cure is a finger's.
    #[test]
    fn a_mouse_that_leaves_as_it_lets_go_clicks_nothing() {
        for pane in [Pane::new(), Pane::in_page()] {
            pane.reach();
            pane.frame(vec![button(egui::PointerButton::Primary, true, AIM)]);
            let left = vec![
                button(egui::PointerButton::Primary, false, AIM),
                egui::Event::PointerGone,
            ];
            assert_eq!(pane.frame(left), vec![], "in a page: {}", pane.in_page);
        }
    }

    /// **After a touch that the browser cancels, a tap or a drag beside
    /// the pane is not the pane's**, and one on it is.
    #[test]
    fn a_touch_beside_the_pane_after_a_cancelled_one_is_not_its_own() {
        use egui::TouchPhase::{Cancel, End, Move, Start};
        let pane = Pane {
            width: 500.0,
            ..Pane::in_page()
        };
        pane.reach();
        let beside = egui::pos2(700.0, 300.0);
        let dragged = beside + egui::vec2(0.0, 40.0);
        for then in [(End, beside), (Move, dragged)] {
            pane.frame(finger(Start, 0, AIM, AIM));
            pane.frame(finger(Cancel, 0, AIM, AIM));
            pane.frame(Vec::new());
            pane.frame(finger(Start, 1, beside, beside));
            let (phase, at) = then;
            assert_eq!(pane.frame(finger(phase, 1, at, at)), vec![], "{phase:?}");
            pane.frame(finger(End, 1, at, at));
            pane.frame(finger(Start, 2, AIM, AIM));
            assert_eq!(
                input::pick_stream(&InputMap::DEFAULT, &pane.frame(finger(End, 2, AIM, AIM))),
                vec![input::PickAction::Select(AIM_PX)],
                "a tap on the pane, after {phase:?}"
            );
        }
    }

    /// **Two fingers never drag by the first alone, and the lift of
    /// either neither moves nor selects.**
    #[test]
    fn two_fingers_tilt_and_pinch_and_lift_without_a_click() {
        use egui::TouchPhase::{End, Move, Start};
        let (a, b) = (AIM - egui::vec2(100.0, 0.0), AIM + egui::vec2(100.0, 0.0));
        let (down, out) = (egui::vec2(0.0, 40.0), egui::vec2(50.0, 0.0));
        for (to, expected) in [
            (
                [a + down, b + down],
                vec![ViewportEvent::TouchTilt { down: 40.0 }],
            ),
            // About the pane's middle, which a pinch need not move to.
            (
                [a - out, b + out],
                vec![
                    ViewportEvent::TouchDrag { delta_px: [0.0; 2] },
                    ViewportEvent::Pinch { factor: 1.5 },
                    ViewportEvent::TouchDrag { delta_px: [0.0; 2] },
                ],
            ),
            // Two fingers that only touch.
            ([a, b], vec![]),
        ] {
            for order in [[0, 1], [1, 0]] {
                let pane = Pane::in_page();
                pane.reach();
                pane.frame(finger(Start, 0, a, a));
                assert_eq!(pane.frame(finger(Start, 1, b, a)), vec![]);
                let mut moves = finger(Move, 0, to[0], to[0]);
                moves.extend(finger(Move, 1, to[1], to[0]));
                assert_eq!(pane.frame(moves), expected, "{to:?}");
                for (id, at) in order.map(|i| (i, to[usize::from(i == 1)])) {
                    assert_eq!(
                        pane.frame(finger(End, id, at, to[0])),
                        vec![],
                        "finger {id} lifts after {expected:?}"
                    );
                }
            }
        }
    }

    /// **A shift+wheel is folded onto the axis this viewport drops.**
    ///
    /// `horizontal_scroll_modifier` is SHIFT, so the toolkit moves the
    /// whole delta onto `x` before the adapter sees it — the axis
    /// [`scroll_event`] names in order to drop. Shift is a modifier
    /// this viewport DOES bind on a drag, which is why the row is worth
    /// having: the two halves of the decision are independent.
    #[test]
    fn a_shift_wheel_is_folded_onto_the_axis_this_viewport_drops() {
        let pane = Pane::new();
        assert_eq!(
            turn_wheel(&pane, egui::Modifiers::SHIFT),
            Vec::<ViewportEvent>::new()
        );
        assert_ne!(
            pane.ctx.input(|i| i.smooth_scroll_delta.x),
            0.0,
            "the wheel did arrive, on the axis the viewer has no gesture for"
        );
    }

    /// **An alt+wheel is folded onto the axis this viewport binds**, so
    /// it zooms exactly as a plain wheel does. The same toolkit
    /// mechanism as the shift row above, pointing the other way:
    /// `vertical_scroll_modifier` is ALT.
    #[test]
    fn an_alt_wheel_is_folded_onto_the_axis_this_viewport_binds() {
        let pane = Pane::new();
        assert_eq!(
            turn_wheel(&pane, egui::Modifiers::ALT),
            vec![a_wheels_scroll()]
        );
    }

    #[test]
    fn the_pairing_is_the_one_this_module_intends() {
        for egui_button in egui_buttons() {
            let intended = match egui_button {
                egui::PointerButton::Primary => Some(PointerButton::Primary),
                egui::PointerButton::Secondary => Some(PointerButton::Secondary),
                egui::PointerButton::Middle => Some(PointerButton::Middle),
                egui::PointerButton::Extra1 | egui::PointerButton::Extra2 => None,
            };
            assert_eq!(
                viewer_button(egui_button),
                intended,
                "{egui_button:?} denotes the wrong button of the viewer's vocabulary"
            );
        }
    }
    /// **The pane's own producer reaches the display seam's rule**,
    /// and a leg it refuses does not reach the lane.
    ///
    /// `push_segment` PLACES a sketch-plane pair and offers it; what
    /// happens to a leg the seam cannot carry is
    /// [`marks::LegLane`]'s, asserted there over the arithmetic. What
    /// is asserted here is the wiring: that this producer goes
    /// through that value at all, so a corner past `f32::MAX` reaches
    /// the vertex buffer as an absence rather than as an infinity.
    #[test]
    fn a_placed_leg_past_the_display_seam_is_offered_and_refused() {
        let plane = pncad::profile::SketchPlane::xy();
        let mut lane = marks::LegLane::default();
        push_segment(&mut lane, &plane, [0.0, 0.0], [1.0, 0.0]);
        assert_eq!(lane.undrawn(), 0);
        assert_eq!(lane.segments().len(), 2, "one leg is two positions");
        push_segment(&mut lane, &plane, [1.0, 0.0], [7.0e307, 0.0]);
        assert_eq!(
            lane.segments().len(),
            2,
            "the refused leg added no position to the lane"
        );
        assert_eq!(lane.undrawn(), 1);
        assert!(
            lane.segments().iter().flatten().all(|c| c.is_finite()),
            "no infinity reaches the vertex buffer"
        );
    }

    /// **An authored outline with one far corner draws as a gap**, not
    /// as nothing and not as a smear.
    ///
    /// The loop a person could compose in the profile editor:
    /// ordinary corners and one at `7e307`, a number the form takes
    /// because it is a number. Four legs are authored, two of them
    /// reach the far corner, and what the lane holds afterwards is the
    /// other two plus a count of what it lost — which is the evidence
    /// that the drop is visible in a picture a person is looking at
    /// rather than only in one that is nowhere.
    #[test]
    fn an_authored_loop_with_one_far_corner_draws_its_other_legs() {
        let plane = pncad::profile::SketchPlane::xy();
        let polyline = PreviewLoop::unmapped(
            vec![[0.0, 0.0], [1.0, 0.0], [7.0e307, 0.0], [0.0, 1.0]],
            vec![0, 1, 2, 3],
            sketch::LoopEnd::Closed,
        );
        let mut lane = marks::LegLane::default();
        push_loop(&mut lane, &plane, &polyline);
        assert_eq!(lane.undrawn(), 2, "the two legs that reach the far corner");
        assert_eq!(
            lane.segments().len(),
            4,
            "the two legs between ordinary corners are drawn"
        );
        let extent = lane.extent().expect("the drawn legs frame");
        assert_eq!(
            (extent.max_x, extent.max_y),
            (1.0, 1.0),
            "a corner no drawn leg reaches frames nothing"
        );
    }

    /// **The fit frames the loops, the scene and nothing sized by the
    /// view.** A preview's step marks are drawn beside its loops and
    /// reach past them; the extent is the loops' alone, joined to the
    /// scene's box, and `None` when nothing draws. A loop of one vertex
    /// has no leg and still frames its point.
    #[test]
    fn the_drawn_extent_is_the_loops_and_the_scene_and_not_the_step_marks() {
        let nothing = marks::LegLane::default();
        let no_outline = CommittedLanes::default();
        assert_eq!(drawn_extent(&[], &no_outline, &nothing), None);

        let drawn = chain(Vec::new());
        let mut loops = marks::LegLane::default();
        push_preview(&mut loops, &drawn);
        let mut steps = marks::LegLane::default();
        push_step_marks(&mut steps, &drawn, Some(a_view()), &[]);
        let extent = drawn_extent(&[], &no_outline, &loops).expect("the chain draws");
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for [x, y] in drawn.loops.iter().flat_map(|l| l.points.iter().copied()) {
            lo = [lo[0].min(x), lo[1].min(y)];
            hi = [hi[0].max(x), hi[1].max(y)];
        }
        let near = |a: f64, b: f64| (a - b).abs() < 1.0e-9;
        assert!(
            near(extent.min_x, lo[0])
                && near(extent.min_y, lo[1])
                && near(extent.max_x, hi[0])
                && near(extent.max_y, hi[1]),
            "the extent {extent:?} is the loops' box {lo:?}..{hi:?}"
        );
        let marked = steps.extent().expect("the fixture has marks");
        assert!(
            marked.max_x > extent.max_x + 1.0e-6 || marked.max_y > extent.max_y + 1.0e-6,
            "the marks reach past the loops ({marked:?} vs {extent:?}), so leaving them \
             out is what keeps the fit off the view"
        );

        let scene = [[0.5, 0.5, 0.5], [2.0, 2.0, 2.0], [1.0, 1.0, 1.0]];
        let joined = drawn_extent(&scene, &no_outline, &loops).expect("both draw");
        assert!(
            near(joined.min_x, lo[0]) && joined.max_x == 2.0 && joined.max_z == 2.0,
            "the scene's box joins the loops': {joined:?}"
        );

        let lone = PreviewLoop::unmapped(
            vec![[0.02, -0.03]],
            vec![0],
            sketch::LoopEnd::Unfinished(None),
        );
        let mut point = marks::LegLane::default();
        push_loop(&mut point, &pncad::profile::SketchPlane::xy(), &lone);
        assert!(point.segments().is_empty(), "one vertex is no leg");
        let point = CommittedLanes {
            profiles: point,
            ..CommittedLanes::default()
        };
        let at = drawn_extent(&[], &point, &nothing).expect("the vertex frames");
        assert!(
            near(at.min_x, 0.02) && near(at.max_y, -0.03) && at.min_x == at.max_x,
            "a lone vertex frames its point: {at:?}"
        );
    }

    /// **The frame's order, held as a row**: geometry, extent, fit,
    /// marks. From a camera far from a centimetre preview, an owed fit
    /// must frame the preview's loops alone — red if its marks join the
    /// geometry lane or the extent, since marks sized from out here are
    /// metres long — must centre on them — red if the geometry is built
    /// after the fit, which would then frame nothing and centre on the
    /// origin — and the marks drawn must be the ones the FITTED camera
    /// sizes — red if they are sized before the fit.
    #[test]
    fn a_fit_frames_the_loops_and_the_marks_are_sized_after_it() {
        let drawn = chain(Vec::new());
        let previews = crate::drafts::ProfileDoors {
            create: Some(Ok(drawn.clone())),
            edit: None,
        };
        let far = Camera::new(
            pncad::geom_core::Point3::new(5.0, -4.0, 3.0),
            40.0,
            0.3,
            0.4,
            0.8,
            10.0,
        )
        .expect("a camera");
        let viewport = ViewportSize {
            width_px: 800.0,
            height_px: 600.0,
        };
        let map = crate::input::InputMap::default();
        let framed = frame_camera(super::CameraFrame {
            camera: &far,
            scene: &[],
            profiles: CommittedLanes::default(),
            datums: &[],
            previews: &previews,
            edit_in_place: true,
            constructions: &super::Constructions::default(),
            fit: super::Fit::Owed,
            added: &[],
            input: &map,
            viewport,
            events: &[],
        });
        let fit = framed.fit.expect("the owed fit was taken");
        let extent = fit
            .applied
            .first()
            .and_then(|op| match op {
                CameraOp::Frame { extent, .. } => *extent,
                _ => None,
            })
            .expect("the fit framed an extent");
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for [x, y] in drawn.loops.iter().flat_map(|l| l.points.iter().copied()) {
            lo = [lo[0].min(x), lo[1].min(y)];
            hi = [hi[0].max(x), hi[1].max(y)];
        }
        let near = |a: f64, b: f64| (a - b).abs() < 1.0e-9;
        assert!(
            near(extent.min_x, lo[0])
                && near(extent.min_y, lo[1])
                && near(extent.max_x, hi[0])
                && near(extent.max_y, hi[1]),
            "the fit framed {extent:?}, not the loops' box {lo:?}..{hi:?}"
        );
        let target = fit.camera.target();
        assert!(
            near(target.x, 0.5 * (lo[0] + hi[0])) && near(target.y, 0.5 * (lo[1] + hi[1])),
            "the fit centred on {target:?}, not on the loops"
        );
        let mut expected = marks::LegLane::default();
        push_preview(&mut expected, &drawn);
        push_step_marks(
            &mut expected,
            &drawn,
            Some(
                crate::screen::view_of(&fit.camera, viewport)
                    .expect("the fitted camera has a view"),
            ),
            &[],
        );
        assert_eq!(
            framed.preview,
            expected.segments(),
            "the preview lane is its loops, then the marks the fitted camera sizes"
        );
    }

    fn legs(lane: &marks::LegLane) -> Vec<[[f32; 3]; 2]> {
        lane.segments()
            .chunks_exact(2)
            .map(|pair| [pair[0], pair[1]])
            .collect()
    }

    fn near3(a: [f32; 3], b: [f64; 3]) -> bool {
        a.iter()
            .zip(b)
            .all(|(&a, b)| (f64::from(a) - b).abs() < 1.0e-5)
    }

    /// A view of the xy plane from a tenth of a metre, looking at the
    /// centimetre square the preview rows below draw in.
    fn a_view() -> crate::screen::View {
        let camera = Camera::new(
            pncad::geom_core::Point3::new(0.005, 0.005, 0.0),
            0.1,
            0.0,
            1.0,
            0.8,
            0.05,
        )
        .expect("a camera");
        crate::screen::view_of(
            &camera,
            ViewportSize {
                width_px: 800.0,
                height_px: 600.0,
            },
        )
        .expect("a view")
    }

    /// Every segment [`push_preview`] and [`push_step_marks`] put in a
    /// lane for `drawn`, as sketch-plane pairs (the plane is xy, so
    /// world x and y).
    fn painted_preview(drawn: &ProfilePreview) -> Vec<[[f64; 2]; 2]> {
        let mut lane = marks::LegLane::default();
        push_preview(&mut lane, drawn);
        push_step_marks(&mut lane, drawn, Some(a_view()), &[]);
        lane.segments()
            .chunks_exact(2)
            .map(|pair| pair_2d([pair[0], pair[1]]))
            .collect()
    }

    fn pair_2d(pair: [[f32; 3]; 2]) -> [[f64; 2]; 2] {
        pair.map(|[x, y, _]| [f64::from(x), f64::from(y)])
    }

    /// Two plane points within what an `f32` vertex buffer keeps of
    /// centimetre-scale coordinates.
    fn near(a: [f64; 2], b: [f64; 2]) -> bool {
        (a[0] - b[0]).hypot(a[1] - b[1]) < 1.0e-7
    }

    /// **What is marked at the tip `at`, arriving along `heading`**:
    /// the strokes centred on it, each as its |cosine| to the heading
    /// (a tick across the path is 0; a cross on its diagonals is
    /// ~0.707), and how many segments end at the arrowhead point a
    /// tick-length ahead of it.
    fn tip_marks(painted: &[[[f64; 2]; 2]], at: [f64; 2], heading: [f64; 2]) -> (Vec<f64>, usize) {
        let world = pncad::geom_core::Point3::new(at[0], at[1], 0.0);
        let tick = a_view()
            .screen_metres_at(world, TIP_MARK_PX)
            .expect("a mark size at the tip");
        let ahead = [at[0] + heading[0] * tick, at[1] + heading[1] * tick];
        let centred = painted
            .iter()
            .filter(|[a, b]| near([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], at))
            .map(|[a, b]| {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                ((dx * heading[0] + dy * heading[1]) / dx.hypot(dy)).abs()
            })
            .collect();
        let arrow = painted
            .iter()
            .filter(|[a, b]| near(*a, ahead) || near(*b, ahead))
            .count();
        (centred, arrow)
    }

    /// Whether a leg joins `a` and `b`, either way round.
    fn joins(painted: &[[[f64; 2]; 2]], a: [f64; 2], b: [f64; 2]) -> bool {
        painted
            .iter()
            .any(|[p, q]| near(*p, a) && near(*q, b) || near(*p, b) && near(*q, a))
    }

    /// `test_support::two_legs` from the origin, to [`TIP`] arriving
    /// along `+y`, then `tail`.
    fn chain(tail: Vec<pncad::profile::Step<f64>>) -> ProfilePreview {
        let mut steps = crate::test_support::two_legs(0.0, 0.0);
        steps.extend(tail);
        path(steps)
    }

    /// The preview of one path loop on the xy plane, which draws.
    fn path(steps: Vec<pncad::profile::Step<f64>>) -> ProfilePreview {
        sketch::preview(
            pncad::profile::SketchPlane::xy(),
            &[steps],
            Tol::witness(),
            1.0e-4,
        )
        .expect("the chain draws")
    }

    const TIP: [f64; 2] = [0.01, 0.01];
    const ARRIVING: [f64; 2] = [0.0, 1.0];

    /// **A step the author picked that refuses still leaves the chain
    /// before it on screen, with a cross where it stops.** The
    /// `arc_fillet_arc` the form hands an author who picks that verb
    /// at this tip is refused on arrival; what is painted is the two
    /// legs before it, not a leg back to the start, and at the tip a
    /// cross on the heading's diagonals with no arrowhead.
    ///
    /// Red if the refused loop draws nothing (the `expect` panics), if
    /// it draws a leg back to the start, or if its tip is marked like any
    /// other vertex.
    #[test]
    fn a_refused_step_paints_the_chain_before_it_and_a_cross_at_its_tip() {
        use pncad::profile::{Step, Target, TipState, Verb};
        let picked = sketch::fresh_step_at(Verb::ArcFilletArc, Some(TipState::DirectedPoint));
        let drawn = chain(vec![picked, Step::LineTo(Target::Start)]);
        assert!(
            drawn.loops[0].end.refusal().is_some(),
            "a fixture whose picked step refuses: {drawn:?}"
        );
        let painted = painted_preview(&drawn);
        assert!(joins(&painted, [0.0, 0.0], [0.01, 0.0]), "{painted:?}");
        assert!(joins(&painted, [0.01, 0.0], TIP), "{painted:?}");
        assert!(
            !joins(&painted, TIP, [0.0, 0.0]),
            "no leg back to the start is painted: {painted:?}"
        );
        let (centred, arrow) = tip_marks(&painted, TIP, ARRIVING);
        assert_eq!(
            centred.len(),
            2,
            "two strokes cross at the tip: {centred:?}"
        );
        assert!(
            centred
                .iter()
                .all(|cos| (cos - core::f64::consts::FRAC_1_SQRT_2).abs() < 1.0e-3),
            "both on the heading's diagonals: {centred:?}"
        );
        assert_eq!(arrow, 0, "no arrowhead: the chain goes nowhere from here");
    }

    /// **An unfinished chain's tip keeps its arrowhead and no cross** —
    /// the same two legs as the row above with nothing after them, so
    /// the only difference painted is the tip's.
    ///
    /// Red if the cross is drawn at every open tip rather than only a
    /// refused one.
    #[test]
    fn an_unfinished_chains_tip_is_painted_going_on() {
        let drawn = chain(Vec::new());
        assert!(
            drawn.loops[0].end.is_unfinished(),
            "a fixture that is merely unfinished: {drawn:?}"
        );
        let painted = painted_preview(&drawn);
        let (centred, arrow) = tip_marks(&painted, TIP, ARRIVING);
        assert_eq!(centred.len(), 1, "one tick through the tip: {centred:?}");
        assert!(centred[0] < 1.0e-3, "square to the path: {centred:?}");
        assert_eq!(arrow, 2, "an arrowhead ahead of it");
    }

    /// **The vesica of the radius-2 circles about (±1, 0)**, its top
    /// corner rounded at `radius` by one `arc_fillet_arc` from the entry
    /// and closed straight along the diameter.
    fn vesica(radius: f64) -> Vec<Vec<pncad::profile::Step<f64>>> {
        vesica_wound(radius, pncad::profile::ArcSweep::Ccw)
    }

    /// [`vesica`] with its incoming arc travelled `incoming`.
    fn vesica_wound(
        radius: f64,
        incoming: pncad::profile::ArcSweep,
    ) -> Vec<Vec<pncad::profile::Step<f64>>> {
        use pncad::geom_core::Point2;
        use pncad::profile::{ArcData, ArcSweep, Step, Target};
        let about = |x: f64, to: f64, winding| ArcData::Center {
            c: Point2::new(x, 0.0),
            winding,
            target: Target::Point(Point2::new(to, 0.0)),
        };
        vec![vec![
            Step::ArcFilletArc {
                spec: about(-1.0, 1.0, incoming),
                radius,
                spec2: about(1.0, -1.0, ArcSweep::Ccw),
            },
            Step::LineTo(Target::Start),
        ]]
    }

    /// The editor's preview of `loops` and its construction, as the
    /// frame takes them.
    fn door(loops: &[Vec<pncad::profile::Step<f64>>]) -> (super::Previews, super::Constructions) {
        let (preview, built) = sketch::drawn(
            (pncad::profile::SketchPlane::xy(), sketch::ReadAs::Loops),
            loops,
            Tol::witness(),
            1.0e-4,
        );
        (
            crate::drafts::ProfileDoors {
                create: None,
                edit: Some(preview),
            },
            crate::drafts::ProfileDoors {
                create: None,
                edit: Some(built),
            },
        )
    }

    /// How many of `legs` have both ends on the circle about `centre`
    /// of `radius` (on the xy plane).
    fn legs_on(legs: &[[[f32; 3]; 2]], centre: [f64; 2], radius: f64) -> usize {
        let on = |p: [f32; 3]| {
            let (dx, dy) = (f64::from(p[0]) - centre[0], f64::from(p[1]) - centre[1]);
            ((dx * dx + dy * dy).sqrt() - radius).abs() < 1.0e-5 && p[2].abs() < 1.0e-6
        };
        legs.iter().filter(|leg| on(leg[0]) && on(leg[1])).count()
    }

    /// The construction lane's legs as drawn without a view: the sides
    /// and the fillet circle, and no heading marks.
    fn construction_legs(constructions: &super::Constructions) -> Vec<[[f32; 3]; 2]> {
        seen_construction_legs(constructions, None)
    }

    fn seen_construction_legs(
        constructions: &super::Constructions,
        view: Option<crate::screen::View>,
    ) -> Vec<[[f32; 3]; 2]> {
        let mut lane = marks::LegLane::default();
        super::push_constructions(&mut lane, constructions, view);
        legs(&lane)
    }

    /// **A fused step that resolves draws both carriers whole and its
    /// fillet circle** in the construction lane: the two radius-2
    /// circles it fillets between, and the radius-½ circle tangent to
    /// both inside them, centred at (0, √1.25).
    ///
    /// Red if the replay's construction is not carried to the frame, or
    /// any of the three circles is missing or drawn on the wrong
    /// carrier.
    #[test]
    fn a_resolved_fused_fillet_draws_its_carriers_and_its_fillet_circle() {
        let (previews, constructions) = door(&vesica(0.5));
        assert!(
            matches!(&previews.edit, Some(Ok(_))),
            "a fixture whose fillet resolves: {previews:?}"
        );
        let drawn = construction_legs(&constructions);
        let turn = super::CONSTRUCTION_LEGS_PER_TURN as usize;
        assert_eq!(
            legs_on(&drawn, [-1.0, 0.0], 2.0),
            turn,
            "the incoming carrier, whole"
        );
        assert_eq!(
            legs_on(&drawn, [1.0, 0.0], 2.0),
            turn,
            "the arrival carrier, whole"
        );
        assert_eq!(
            legs_on(&drawn, [0.0, 1.25f64.sqrt()], 0.5),
            turn,
            "the fillet circle"
        );
        assert_eq!(drawn.len(), 3 * turn, "nothing else: {drawn:?}");
    }

    /// **A fused step whose fit refuses still draws its two carriers**:
    /// at radius 5 no circle fits inside both, so the chain draws no
    /// piece at all — the preview is refused whole — and the carriers
    /// are the only thing on screen to say what the refusal is about.
    ///
    /// Red if the construction is taken from the preview (which has
    /// nothing to give here) rather than beside it, or if a fillet
    /// circle is drawn that the fit never found.
    #[test]
    fn a_refused_fused_fillet_still_draws_its_carriers() {
        let (previews, constructions) = door(&vesica(5.0));
        assert!(
            matches!(&previews.edit, Some(Err(_))),
            "a fixture whose fillet refuses with nothing before it: {previews:?}"
        );
        let drawn = construction_legs(&constructions);
        let turn = super::CONSTRUCTION_LEGS_PER_TURN as usize;
        assert_eq!(
            legs_on(&drawn, [-1.0, 0.0], 2.0),
            turn,
            "the incoming carrier, whole"
        );
        assert_eq!(
            legs_on(&drawn, [1.0, 0.0], 2.0),
            turn,
            "the arrival carrier, whole"
        );
        assert_eq!(drawn.len(), 2 * turn, "and no fillet circle: {drawn:?}");
    }

    /// **A `fillet_arc` draws its line side as the ray it fillets
    /// along**: from the leg end the fillet consumes, heading on, as far
    /// as the arrival circle reaches — here with a radius no corner of
    /// the two carriers takes, so the fit refuses and the ray and the
    /// circle are all there is.
    ///
    /// Red if a line side is dropped, or drawn from anywhere but the tip.
    #[test]
    fn a_refused_fillet_arc_draws_its_ray_and_its_arrival_circle() {
        use pncad::geom_core::Point2;
        use pncad::profile::{ArcData, ArcSweep, Step, Target};
        let mut steps = crate::test_support::two_legs(0.0, 0.0);
        steps.push(Step::Tangent);
        steps.push(Step::FilletArc {
            radius: 1.0,
            spec: ArcData::Center {
                c: Point2::new(0.03, 0.03),
                winding: ArcSweep::Ccw,
                target: Target::Point(Point2::new(0.03, 0.02)),
            },
        });
        steps.push(Step::LineTo(Target::Start));
        let (_, constructions) = door(&[steps]);
        let drawn = construction_legs(&constructions);
        let turn = super::CONSTRUCTION_LEGS_PER_TURN as usize;
        assert_eq!(
            legs_on(&drawn, [0.03, 0.03], 0.01),
            turn,
            "the arrival circle: {drawn:?}"
        );
        let reach = 0.02f64.hypot(0.02) + 0.01;
        let ray = drawn
            .iter()
            .filter(|leg| {
                near3(leg[0], [0.01, 0.01, 0.0]) && near3(leg[1], [0.01, 0.01 + reach, 0.0])
            })
            .count();
        assert_eq!(ray, 1, "the ray, from the tip heading on: {drawn:?}");
        assert_eq!(drawn.len(), turn + 1, "and no fillet circle: {drawn:?}");
    }

    /// **The kept pieces are drawn as before, and the construction is
    /// not among them**: the frame's preview lane is the same with the
    /// construction as without it, and the construction arrives in its
    /// own lane.
    ///
    /// Red if the construction is pushed into the preview lane, where it
    /// would wear the preview's mark and be framed by a fit.
    #[test]
    fn the_construction_leaves_the_kept_pieces_alone() {
        let (previews, constructions) = door(&vesica(0.5));
        let map = crate::input::InputMap::default();
        let camera = framed();
        let frame = |constructions: &super::Constructions| {
            frame_camera(super::CameraFrame {
                camera: &camera,
                scene: &[],
                profiles: CommittedLanes::default(),
                datums: &[],
                previews: &previews,
                edit_in_place: true,
                constructions,
                fit: super::Fit::No,
                added: &[],
                input: &map,
                viewport: ViewportSize {
                    width_px: 800.0,
                    height_px: 600.0,
                },
                events: &[],
            })
        };
        let with = frame(&constructions);
        let without = frame(&super::Constructions::default());
        assert!(!with.preview.is_empty(), "the kept pieces are drawn");
        assert_eq!(
            with.preview, without.preview,
            "the kept pieces are unchanged"
        );
        assert!(!with.construction.is_empty(), "the construction is drawn");
        assert!(without.construction.is_empty());
        let view = crate::screen::view_of(
            &camera,
            ViewportSize {
                width_px: 800.0,
                height_px: 600.0,
            },
        )
        .ok();
        assert_eq!(
            with.construction,
            seen_construction_legs(&constructions, view).concat(),
            "the construction is in its own lane"
        );
    }

    /// **Zoom to fit frames the same camera with the construction as
    /// without it**, on the vesica, whose carriers reach past its kept
    /// pieces.
    ///
    /// Red if the construction lane feeds `drawn_extent`.
    #[test]
    fn the_fit_is_blind_to_the_construction() {
        let (previews, constructions) = door(&vesica(0.5));
        let map = crate::input::InputMap::default();
        let camera = framed();
        let frame = |constructions: &super::Constructions| {
            frame_camera(super::CameraFrame {
                camera: &camera,
                scene: &[],
                profiles: CommittedLanes::default(),
                datums: &[],
                previews: &previews,
                edit_in_place: true,
                constructions,
                fit: super::Fit::Owed,
                added: &[],
                input: &map,
                viewport: ViewportSize {
                    width_px: 800.0,
                    height_px: 600.0,
                },
                events: &[],
            })
        };
        let with = frame(&constructions);
        let without = frame(&super::Constructions::default());
        assert!(with.fit.is_some());
        assert_eq!(
            format!("{:?}", with.fit.as_ref().map(|f| f.camera)),
            format!("{:?}", without.fit.as_ref().map(|f| f.camera)),
        );
        // And the construction does reach past what was framed: the
        // row is not vacuous.
        let mut lane = marks::LegLane::default();
        super::push_constructions(&mut lane, &constructions, None);
        let built = lane.extent().expect("constructed");
        let mut kept = marks::LegLane::default();
        super::push_previews(&mut kept, &previews, true);
        let kept = kept.extent().expect("kept");
        assert!(
            built.max_x > kept.max_x + 0.5 && built.min_y < kept.min_y - 0.5,
            "{built:?} vs {kept:?}"
        );
    }

    /// **An anchor-fit refusal draws the circle that overran, and marks
    /// its corner**: the ray east from the origin, filleted at 2.5 and
    /// arriving north at (3, 2), refuses — the setback 2.5 outruns the
    /// arrival's 2 m — and the construction holds the two lines, the
    /// radius-2.5 circle about (0.5, 2.5) its trim would cut, a cross on
    /// the diagonals at the corner (3, 0), and a square cross at each
    /// tangent point, (0.5, 0) and (3, 2.5).
    ///
    /// Red if a refused line fillet draws no circle, or its refusal's
    /// corner is not marked.
    #[test]
    fn an_anchor_fit_refusal_draws_its_overrun_and_marks_its_corner() {
        use pncad::geom_core::Point2;
        use pncad::profile::{Step, Target};
        let steps = vec![
            Step::Start(Point2::new(0.0, 0.0)),
            Step::Toward { dx: 1.0, dy: 0.0 },
            Step::Fillet { radius: 2.5 },
            Step::Toward { dx: 0.0, dy: 1.0 },
            Step::FarEndTo(Point2::new(3.0, 2.0)),
            Step::LineTo(Target::Start),
        ];
        let (previews, constructions) = door(&[steps]);
        assert!(
            matches!(&previews.edit, Some(Err(_))),
            "a fixture whose fillet refuses: {previews:?}"
        );
        let drawn = construction_legs(&constructions);
        let turn = super::CONSTRUCTION_LEGS_PER_TURN as usize;
        assert_eq!(
            legs_on(&drawn, [0.5, 2.5], 2.5),
            turn,
            "the overrunning circle: {drawn:?}"
        );
        assert_eq!(drawn.len(), turn + 2, "two lines beside it: {drawn:?}");
        let viewport = ViewportSize {
            width_px: 800.0,
            height_px: 600.0,
        };
        let view = crate::screen::view_of(&framed(), viewport).ok();
        let marked = seen_construction_legs(&constructions, view);
        let crossed = |at: [f64; 2], diagonal: bool| {
            marked
                .iter()
                .filter(|leg| {
                    let mid = [
                        0.5 * (f64::from(leg[0][0]) + f64::from(leg[1][0])),
                        0.5 * (f64::from(leg[0][1]) + f64::from(leg[1][1])),
                    ];
                    let (dx, dy) = (
                        f64::from(leg[1][0] - leg[0][0]),
                        f64::from(leg[1][1] - leg[0][1]),
                    );
                    let square = dx.abs() < 1.0e-6 || dy.abs() < 1.0e-6;
                    (mid[0] - at[0]).hypot(mid[1] - at[1]) < 1.0e-6 && square != diagonal
                })
                .count()
        };
        assert_eq!(crossed([3.0, 0.0], true), 2, "the corner's cross");
        assert_eq!(
            crossed([0.5, 0.0], false),
            2,
            "the incoming tangent point's"
        );
        assert_eq!(crossed([3.0, 2.5], false), 2, "the arrival tangent point's");
    }

    /// **A turn refusal marks the corner it names**: the ray east at
    /// height `y = 2 − 10⁻⁴`, starting 50 ε short of where it crosses
    /// the circle of radius 2 about the origin, filleted onto that
    /// circle. The arc door derives the corner (the crossing) before its
    /// turn gate, whose levered margin is below the band, so the refusal
    /// is the turn at tolerance at that corner, and the construction
    /// marks it.
    ///
    /// Red if a turn refusal's corner is not marked.
    #[test]
    fn a_turn_refusal_marks_its_corner() {
        use pncad::geom_core::Point2;
        use pncad::profile::{ArcData, ArcSweep, Step, Target};
        let y = 2.0_f64 - 1e-4;
        let cx = -(4.0 - y * y).sqrt();
        let steps = vec![
            Step::Start(Point2::new(cx - 50.0 * Tol::witness().eps(), y)),
            Step::Toward { dx: 1.0, dy: 0.0 },
            Step::FilletArc {
                radius: 0.05,
                spec: ArcData::Center {
                    c: Point2::new(0.0, 0.0),
                    winding: ArcSweep::Ccw,
                    target: Target::Point(Point2::new(0.0, -2.0)),
                },
            },
            Step::LineTo(Target::Point(Point2::new(-3.0, -3.0))),
            Step::LineTo(Target::Point(Point2::new(-3.0, 3.0))),
            Step::LineTo(Target::Start),
        ];
        let (previews, constructions) = door(&[steps]);
        assert!(
            matches!(&previews.edit, Some(Err(_))),
            "a fixture whose fillet refuses: {previews:?}"
        );
        let built = constructions
            .edit
            .as_ref()
            .expect("the edit door drew its construction");
        assert_eq!(built.refused_corners.len(), 1, "{built:?}");
        assert!(
            built.refused_corners[0].distance(Point2::new(cx, y)) < 1e-9,
            "the crossing: {built:?}"
        );
    }

    /// **A wrong-side refusal draws the side it names**: the vesica
    /// with its incoming arc wound the other way refuses ("this corner
    /// lies behind the incoming ray's start"), and the heading mark at
    /// the incoming side's anchor, (1, 0), points the way that arc
    /// travels — down for the refused winding, up for the one that
    /// resolves — so the two are told apart by more than the missing
    /// fillet circle.
    ///
    /// Red if a side's anchor or direction of travel is not drawn.
    #[test]
    fn a_wrong_side_refusal_draws_the_side_it_names() {
        use pncad::profile::ArcSweep;
        let viewport = ViewportSize {
            width_px: 800.0,
            height_px: 600.0,
        };
        let view = crate::screen::view_of(&framed(), viewport).ok();
        let anchor = pncad::geom_core::Point3::new(1.0, 0.0, 0.0);
        let tick = view
            .and_then(|view| view.screen_metres_at(anchor, crate::sketch::TIP_MARK_PX))
            .expect("the anchor is in view");
        // The heading of the mark at the anchor: the mean height of the
        // legs drawn within a mark's length of it, which only the
        // arrowhead lifts off the anchor's own height.
        let heading = |incoming| {
            let (previews, constructions) = door(&vesica_wound(0.5, incoming));
            let near = |p: [f32; 3]| {
                (f64::from(p[0]) - 1.0).hypot(f64::from(p[1])) < 1.5 * tick
                    && legs_on(&[[p, p]], [-1.0, 0.0], 2.0) == 0
                    && legs_on(&[[p, p]], [1.0, 0.0], 2.0) == 0
            };
            let mark: Vec<_> = seen_construction_legs(&constructions, view)
                .into_iter()
                .filter(|leg| near(leg[0]) && near(leg[1]))
                .collect();
            assert_eq!(mark.len(), 3, "one heading mark at the anchor: {mark:?}");
            let lift: f64 = mark.iter().flatten().map(|p| f64::from(p[1])).sum();
            (previews.edit.is_some_and(|p| p.is_ok()), lift)
        };
        let (resolves, up) = heading(ArcSweep::Ccw);
        let (refused, down) = heading(ArcSweep::Cw);
        assert!(
            resolves && !refused,
            "the fixtures: one resolves, one refuses"
        );
        assert!(up > 0.0, "the counter-clockwise arc travels up there: {up}");
        assert!(down < 0.0, "the clockwise one travels down: {down}");
    }

    /// **A chain with an unclosable tip is painted as the legs before
    /// it, going on** — at every state no straight close is aimed from
    /// ([`crate::test_support::tips_no_close_is_aimed_from`]). The steps
    /// that put the tip there are not a leg anybody can draw yet, so what is painted is the two
    /// legs, not a leg back to the start, and the tip keeps its
    /// arrowhead: the chain is unfinished, not refused.
    ///
    /// Red if such a chain draws nothing (the `expect` panics), if its
    /// leg back to the start is painted, or if its tip is crossed.
    #[test]
    fn an_unclosable_tip_is_painted_as_the_legs_before_it_going_on() {
        let mut walked = Vec::new();
        for state in crate::test_support::tips_no_close_is_aimed_from() {
            let Some(way_in) = ::profile::test_support::way_in(state) else {
                assert_eq!(
                    state,
                    pncad::profile::TipState::Entry,
                    "only the entry has no way in"
                );
                continue;
            };
            let drawn = chain(way_in);
            assert!(
                matches!(
                    drawn.loops[0].end.unfinished_refusal(),
                    Some(sketch::PreviewError::Transition { state: at, verb: None, .. }) if *at == state
                ),
                "{state:?}: a fixture whose tip is unclosable: {drawn:?}"
            );
            let painted = painted_preview(&drawn);
            assert!(joins(&painted, [0.0, 0.0], [0.01, 0.0]), "{state:?}");
            assert!(joins(&painted, [0.01, 0.0], TIP), "{state:?}");
            assert!(
                !joins(&painted, TIP, [0.0, 0.0]),
                "{state:?}: no leg back to the start is painted"
            );
            let (centred, arrow) = tip_marks(&painted, TIP, ARRIVING);
            assert_eq!(centred.len(), 1, "{state:?}: one tick: {centred:?}");
            assert_eq!(arrow, 2, "{state:?}: an arrowhead ahead of it");
            walked.push(state);
        }
        for state in [
            pncad::profile::TipState::RadiusArrival,
            pncad::profile::TipState::DirectedPlain,
            pncad::profile::TipState::DirectedIncoming,
        ] {
            assert!(walked.contains(&state), "{state:?} is walked: {walked:?}");
        }
    }

    /// **A chain cut at an unclosable tip whose last leg lands on its
    /// start is painted closed.** The walked-back prefix is the square
    /// the author's own legs close; its last leg is authored, not
    /// invented, so it is painted.
    ///
    /// Red if an unfinished loop is read as never closing.
    #[test]
    fn a_prefix_cut_at_an_unclosable_tip_that_lands_on_its_start_is_painted_closed() {
        use pncad::geom_core::Point2;
        use pncad::profile::{Step, Target};
        let drawn = chain(vec![
            Step::LineTo(Target::Point(Point2::new(0.0, 0.01))),
            Step::LineTo(Target::Point(Point2::new(0.0, 0.0))),
            Step::Turn(0.5),
        ]);
        assert!(
            matches!(&drawn.loops[0].end, sketch::LoopEnd::Unfinished(Some(cut)) if cut.closes),
            "a fixture whose drawn prefix closes: {drawn:?}"
        );
        let painted = painted_preview(&drawn);
        assert!(
            joins(&painted, [0.0, 0.01], [0.0, 0.0]),
            "the authored last leg is painted: {painted:?}"
        );
    }

    /// **A chain that closed and then went on is painted closed, with
    /// the cross at its start.** A square closed by `line_to Start`,
    /// then one more `line_to`, which no closed loop takes: the four
    /// authored legs are painted, the closing one included, and the
    /// start — where the drawn steps end — carries the cross and no
    /// arrowhead.
    ///
    /// Red if the drawn prefix is read only as an open path (the closing
    /// leg goes unpainted and the cross lands on `(0, 0.01)`).
    #[test]
    fn a_chain_that_closed_and_went_on_is_painted_closed() {
        use pncad::geom_core::Point2;
        use pncad::profile::{Step, Target};
        let drawn = chain(vec![
            Step::LineTo(Target::Point(Point2::new(0.0, 0.01))),
            Step::LineTo(Target::Start),
            Step::LineTo(Target::Point(Point2::new(0.005, 0.005))),
        ]);
        assert!(
            drawn.loops[0].end.refusal().is_some(),
            "a fixture whose last step refuses: {drawn:?}"
        );
        let painted = painted_preview(&drawn);
        assert!(
            joins(&painted, [0.0, 0.01], [0.0, 0.0]),
            "the authored close is painted: {painted:?}"
        );
        let (centred, arrow) = tip_marks(&painted, [0.0, 0.0], [1.0, 0.0]);
        assert_eq!(centred.len(), 2, "the cross at the start: {centred:?}");
        assert_eq!(arrow, 0, "no arrowhead at the start");
    }

    /// **A chain whose close is refused on its geometry is painted as
    /// the legs written and no more** — at every shape of such a close
    /// ([`crate::test_support::geometry_refused_closes`]). Every painted
    /// stroke longer than a tip mark is one of those legs; the leg back
    /// to the start is painted where the author's last leg lands there,
    /// and nowhere else; and the tip keeps its arrowhead, since the
    /// chain is unfinished: at the last leg's end, or at the start
    /// where the loop closes.
    ///
    /// Red if such a chain paints nothing (the `expect` panics), if it
    /// paints the close nobody wrote, or if its tip is crossed.
    #[test]
    fn a_close_refused_on_its_geometry_is_painted_as_the_legs_written() {
        for fixture in crate::test_support::geometry_refused_closes() {
            let drawn = path(fixture.steps.clone());
            let painted = painted_preview(&drawn);
            let vertices = &fixture.vertices;
            let mut written: Vec<[[f64; 2]; 2]> =
                vertices.windows(2).map(|w| [w[0], w[1]]).collect();
            let back = [vertices[vertices.len() - 1], vertices[0]];
            if fixture.closes {
                written.push(back);
            } else {
                assert!(!joins(&painted, back[0], back[1]), "{:?}", fixture.steps);
            }
            for [a, b] in &written {
                assert!(joins(&painted, *a, *b), "{:?}: {a:?}-{b:?}", fixture.steps);
            }
            let tick = a_view()
                .screen_metres_at(pncad::geom_core::Point3::new(0.0, 0.0, 0.0), TIP_MARK_PX)
                .expect("a mark size");
            for [p, q] in &painted {
                let long = (q[0] - p[0]).hypot(q[1] - p[1]) > 2.0 * tick;
                assert!(
                    !long || written.iter().any(|[a, b]| joins(&[[*p, *q]], *a, *b)),
                    "{:?}: a stroke nobody wrote, {p:?}-{q:?}",
                    fixture.steps
                );
            }
            let (tip, heading) = fixture.tip;
            let (centred, arrow) = tip_marks(&painted, tip, heading);
            assert_eq!(centred.len(), 1, "{:?}: {centred:?}", fixture.steps);
            assert_eq!(arrow, 2, "{:?}: an arrowhead", fixture.steps);
        }
    }

    /// **The cross sits on the step that refused**, after a last leg a
    /// close would run tangent to, after a last leg onto the start by
    /// an entry that opens with a direction, and after a fused entry's
    /// last leg. Each is painted to the last leg's end and crossed
    /// there — at the start where the leg lands on it.
    ///
    /// Red if any last leg is dropped (the cross then lands one vertex
    /// early, on a step that is fine), or if a close nobody wrote is
    /// painted closed.
    #[test]
    fn the_cross_sits_on_the_step_that_refused() {
        use crate::test_support::{self, ill_typed};
        let mut cases = test_support::tangent_closes();
        let headed = test_support::geometry_refused_closes()
            .into_iter()
            .map(|fixture| fixture.steps)
            .find(|steps| matches!(steps[1], pncad::profile::Step::Angle(_)))
            .expect("a chain with a heading before its first leg");
        cases.push((headed, [0.0, 0.0]));
        let fused = test_support::fused_entry_then(test_support::line_to(0.01, 0.003));
        cases.push((fused, [0.01, 0.003]));
        for (mut steps, tip) in cases {
            steps.push(ill_typed());
            let drawn = path(steps.clone());
            let only = &drawn.loops[0];
            assert!(only.end.refusal().is_some(), "{steps:?}");
            let at = only
                .vertices
                .iter()
                .copied()
                .find(|&at| near(only.points[at], tip))
                .expect("the tip is a vertex drawn");
            let heading = sketch::heading(&only.points, at, only.end.closes()).expect("a heading");
            let (centred, arrow) = tip_marks(&painted_preview(&drawn), tip, heading);
            assert_eq!(centred.len(), 2, "{steps:?}: the cross: {centred:?}");
            assert_eq!(arrow, 0, "{steps:?}: no arrowhead");
        }
    }

    /// **An edit of a committed profile that a step refuses hides the
    /// committed shape, whether or not anything before the refusal
    /// draws** — Ev's ruling of 2026-09-30. A square on the xy frame,
    /// held by the edit door; the drive is the frame's own, in order:
    /// the edit door's preview, [`crate::drafts::Drafts::edited_in_place`]
    /// on it, then the two lanes the viewport paints
    /// ([`push_committed`], [`push_previews`]) and the form's sentence
    /// ([`crate::pane::profile::preview_verdict`], headless).
    ///
    /// - Refused at step 1, nothing before it draws: no committed leg
    ///   and no preview leg is painted, and the form says the refusal.
    ///   Red if a preview with nothing to draw leaves the committed
    ///   drawing up (the flip the ruling fixed).
    /// - Refused at step 3, after two legs: no committed leg; the two
    ///   legs are painted. Red if a refused preview stops standing in
    ///   for the node.
    #[test]
    fn a_refused_edit_hides_the_committed_profile_with_or_without_a_prefix() {
        use editor_core::test_support::evaluate;
        use pncad::document::{CancelToken, Doc, EvalOptions};
        use pncad::geom_core::Point2;
        use pncad::profile::{Step, TipState, Verb};

        use crate::drafts::{Drafts, ProfileDoors, RowEdit};

        let tol = Tol::witness();
        let chord = 1.0e-4;
        let side = 0.02;
        let (doc, profile) = crate::test_support::square_profile(
            &Doc::empty_derived("c5-refused-edit", tol),
            side,
            tol,
        );
        let evaluation = evaluate(
            &doc,
            None,
            &CancelToken::default(),
            &EvalOptions::default(),
            tol,
        );
        let mut drafts = Drafts::default();
        drafts
            .steps_edit(&doc, profile)
            .expect("the square is held");
        assert!(
            drafts.door_loops(&doc, tol).is_some(),
            "the edit door holds the square"
        );
        let placement = sketch::profile_plane();
        let segments = |lane: &marks::LegLane| -> Vec<[[f64; 2]; 2]> {
            lane.segments()
                .chunks_exact(2)
                .map(|pair| pair_2d([pair[0], pair[1]]))
                .collect()
        };
        // One frame with `loops` held by the edit door: its preview,
        // the committed lane, the preview lane.
        let mut frame_with = |loops: Vec<Step<f64>>| {
            let edit = drafts.steps_edit.as_mut().expect("held");
            let notation = crate::props::Notation::CANONICAL;
            edit.edit_row(0, RowEdit::Clear, notation)
                .expect("a clear makes no row");
            for (at, step) in loops.into_iter().enumerate() {
                edit.edit_row(0, RowEdit::Insert { at, step }, notation)
                    .expect("finite");
            }
            let held = drafts.door_loops(&doc, tol).expect("held");
            let preview = sketch::preview(placement, &held.loops, tol, chord);
            let previews = ProfileDoors {
                create: None,
                edit: Some(preview.clone()),
            };
            let edited = drafts.edited_in_place(previews.edit.as_ref(), &doc, Some(&doc));
            let mut committed = CommittedLanes::default();
            let display = DisplayView::none()
                .previewing(edited.map(|node| crate::display::PreviewedProfile::of(node, None)));
            let (undrawn, _) = push_committed(&mut committed, &doc, &evaluation, chord, &display);
            let committed = committed.profiles;
            assert_eq!(undrawn, 0, "the square draws when it is drawn at all");
            let mut drawn = marks::LegLane::default();
            push_previews(&mut drawn, &previews, true);
            (preview, segments(&committed), segments(&drawn))
        };

        let mut control = CommittedLanes::default();
        push_committed(&mut control, &doc, &evaluation, chord, &DisplayView::none());
        let control = segments(&control.profiles);
        assert!(
            joins(&control, [0.0, 0.0], [side, 0.0]),
            "the control: the square is painted when nothing edits it: {control:?}"
        );

        let fused = |state| sketch::fresh_step_at(Verb::ArcFilletArc, state);
        let (preview, committed, drawn) = frame_with(vec![
            Step::Start(Point2::origin()),
            fused(Some(TipState::PlainPoint)),
        ]);
        let refusal = preview
            .as_ref()
            .expect_err("a fixture refused at step 1 with nothing to draw");
        assert!(
            committed.is_empty(),
            "refused at step 1: the committed square is hidden: {committed:?}"
        );
        assert!(
            drawn.is_empty(),
            "refused at step 1: nothing is drawn: {drawn:?}"
        );
        let said = crate::pane::headless::painted_text(|ui| {
            crate::pane::profile::preview_verdict(
                ui,
                (
                    crate::theme::Theme::DEFAULT,
                    crate::props::Notation::DEFAULT,
                ),
                &preview,
            );
        });
        assert!(
            said.contains(&refusal.to_string()),
            "refused at step 1: the form says the refusal: {said:?}"
        );

        let mut steps = crate::test_support::two_legs(0.0, 0.0);
        steps.push(fused(Some(TipState::DirectedPoint)));
        let (preview, committed, drawn) = frame_with(steps);
        assert!(
            matches!(&preview, Ok(p) if p.loops[0].end.refusal().is_some()),
            "a fixture refused at step 3 with two legs before it: {preview:?}"
        );
        assert!(
            committed.is_empty(),
            "refused at step 3: the committed square is hidden: {committed:?}"
        );
        assert!(
            joins(&drawn, [0.0, 0.0], [0.01, 0.0]) && joins(&drawn, [0.01, 0.0], [0.01, 0.01]),
            "refused at step 3: the legs before it are painted: {drawn:?}"
        );
    }

    /// **Two blocks placed side by side, 10 mm apart, and a requirement
    /// that they clear each other by 20 mm**, landed and certified:
    /// answering the session, the violated requirement, and the index
    /// the picture is drawn from.
    fn violated_clearance(tol: Tol) -> (DocSession, pncad::document::RecipeNodeId, PickIndex) {
        use crate::session::AssertedSeat;
        use crate::test_support::len;
        use pncad::document::ClearanceBounds;
        let (doc, blocks, _) = crate::test_support::two_blocks_apart(tol);
        let mut session = DocSession::inline(doc, tol);
        let added = session.perform(SessionOp::AddAssertion {
            a: AssertedSeat::Body(blocks[0].into()),
            b: AssertedSeat::Body(blocks[1].into()),
            claim: crate::session::AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.02))),
        });
        assert!(added.refusal.is_none(), "{:?}", added.refusal);
        let violated = added.made.expect("the requirement is a node");
        session.pump();
        let (doc, eval) = session.landed_pair().expect("landed");
        let index = PickIndex::build(
            doc,
            eval,
            PictureKey::of(
                session.generation(),
                crate::test_support::plate_delta(),
                crate::world::Shown::none(),
            ),
            tol,
        )
        .expect("the blocks index");
        (session, violated, index)
    }

    /// The marks a frame draws over `session` with `row` hovered in the
    /// graph.
    fn marks_with(
        session: &DocSession,
        index: &PickIndex,
        row: Option<pncad::document::RecipeNodeId>,
    ) -> super::Composed {
        super::frame_marks(
            Some(index),
            &session.display_view(),
            session,
            &crate::tools::Tools::new(),
            false,
            row,
            &[],
            &super::PlanesDrawn::default(),
        )
    }

    /// **A clearance row's witness is marked only while the row is
    /// selected or hovered, and only from the picture's own run**: its
    /// two faces lit in the selection's lanes and its leg in the selected
    /// edge lane while the row is the selection; in the hover's while
    /// the pointer is over it; and nothing at all once the shown document
    /// moves past the landing the pair was certified for.
    ///
    /// Red if `frame_marks` marks a witness for a row that is neither, or
    /// `DocSession::witness` answers off a landing that no longer answers
    /// the shown document.
    #[test]
    fn a_clearance_witness_is_marked_only_while_its_row_is_selected_or_hovered_over_its_landing() {
        let tol = Tol::witness();
        let (mut session, violated, index) = violated_clearance(tol);
        let quiet = marks_with(&session, &index, None);
        let lit = |marks: &super::Composed| {
            let h = marks.highlight();
            (
                [h.selected, h.selected_second],
                [h.hovered, h.hovered_second],
                marks.edges().selected.len(),
                marks.edges().hovered.len(),
            )
        };
        let none = [IdMap::NOTHING; 2];
        assert_eq!(
            lit(&quiet),
            (none, none, 0, 0),
            "an unselected row marks nothing"
        );

        let hovered = marks_with(&session, &index, Some(violated));
        let (selected, faces, sel_leg, hov_leg) = lit(&hovered);
        assert_eq!((selected, sel_leg), (none, 0), "a hover is not a selection");
        assert!(
            faces.iter().all(|&id| id != IdMap::NOTHING) && faces[0] != faces[1],
            "both witness faces are lit as hovered: {faces:?}"
        );
        assert_eq!(hov_leg, 2, "one leg, two ends, in the hover's lane");
        let leg = &hovered.edges().hovered;
        assert!(
            (leg[0][0] - 0.02).abs() < 1e-6 && (leg[1][0] - 0.03).abs() < 1e-6,
            "the leg spans the gap between the facing walls: {leg:?}"
        );

        session.perform(SessionOp::Select(crate::session::Selection::Node(violated)));
        let selected = marks_with(&session, &index, None);
        let (faces, hovered_faces, sel_leg, hov_leg) = lit(&selected);
        assert!(
            faces.iter().all(|&id| id != IdMap::NOTHING),
            "both witness faces are lit as selected: {faces:?}"
        );
        assert_eq!((hovered_faces, sel_leg, hov_leg), (none, 2, 0));

        // The next edit's request: the shown document moves past the
        // landing whose pair this is.
        let label = pncad::document::Label::new("gap").expect("a label");
        let edit = session.perform(SessionOp::SetLabel {
            node: violated,
            label: Some(label),
        });
        assert!(edit.refusal.is_none(), "{:?}", edit.refusal);
        assert_eq!(
            lit(&marks_with(&session, &index, Some(violated))),
            (none, none, 0, 0),
            "no witness of an older document is drawn over a newer one"
        );
    }

    /// **A committed outline goes through the display state**: its
    /// toggle and its space's hide drop it from the outline lane
    /// ([`push_committed`]) and from the pick, and its space's free-move
    /// frame carries both, so it is picked where it is drawn and nowhere
    /// it is not. Each row reads the lane the viewport draws and the
    /// cursor walk the viewport picks with, over one display view.
    mod outline_display {
        use super::{DisplayView, DocSession, FaceSelection, PickIndex, PictureKey, SessionOp};
        use super::{a_delta, push_committed};
        use crate::display::{AdmissionFault, DisplayFault, FrameKey, Withdrawn};
        use crate::input::ViewportSize;
        use crate::pickindex::PickKinds;
        use crate::session::{Hovered, Refusal};
        use pncad::document::{Doc, RecipeNodeId, VarId};
        use pncad::geom_core::{Point3, Tol};
        use pncad::prelude::{CapEnd, EntityKind, StableName};

        /// How far the free-move carries the drawn-on space, along `+x`:
        /// clear of every other drawing.
        const SHIFT: f64 = 0.2;
        const ASPECT: f64 = 16.0 / 9.0;
        const PANE: ViewportSize = ViewportSize {
            width_px: 1600.0,
            height_px: 900.0,
        };

        /// A 20 mm box extruded off a free square (in the extrude's own
        /// space), a profile drawn on its top cap (in that space), and a
        /// free profile off to the side (in no space).
        struct Bench {
            session: DocSession,
            base: RecipeNodeId,
            cube: RecipeNodeId,
            drawn: RecipeNodeId,
            lone: RecipeNodeId,
        }

        fn made(session: &mut DocSession, op: SessionOp) -> RecipeNodeId {
            let outcome = session.perform(op);
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            outcome.made.expect("an authoring op makes a node")
        }

        fn bench() -> Bench {
            let tol = Tol::witness();
            let mut session = DocSession::inline(Doc::empty_derived("outline-display", tol), tol);
            let base = made(
                &mut session,
                SessionOp::AddProfile {
                    loops: vec![crate::test_support::rectangle_loop([0.0, 0.0], 0.02, 0.02).into()],
                },
            );
            let cube = made(
                &mut session,
                SessionOp::AddExtrude {
                    profile: base,
                    distance: crate::test_support::len(0.01),
                },
            );
            session.pump();
            let top = FaceSelection {
                name: StableName {
                    kind: EntityKind::Face,
                    node: cube,
                    path: vec![editor_core::test_support::cap_role(
                        session.committed_doc(),
                        cube,
                        CapEnd::End,
                        geom_core::Tol::witness(),
                    )],
                },
                node: cube,
                body: 0,
            };
            let drawn = made(
                &mut session,
                SessionOp::DrawOnFace {
                    face: top,
                    traced: Vec::new(),
                    chains: vec![crate::test_support::rectangle_chain(
                        [0.004, 0.004],
                        0.006,
                        0.004,
                    )],
                },
            );
            let lone = made(
                &mut session,
                SessionOp::AddProfile {
                    loops: vec![
                        crate::test_support::rectangle_loop([-0.06, 0.0], 0.01, 0.01).into(),
                    ],
                },
            );
            session.pump();
            Bench {
                session,
                base,
                cube,
                drawn,
                lone,
            }
        }

        fn chord() -> f64 {
            a_delta(0.05).get()
        }

        fn index(session: &DocSession) -> PickIndex {
            let (doc, eval) = session.landed_pair().expect("the bench lands");
            let generation = session.landed_generation().expect("landed");
            PickIndex::build(
                doc,
                eval,
                PictureKey::of(generation, a_delta(0.05), crate::world::Shown::none()),
                session.tol(),
            )
            .expect("the bench indexes")
        }

        /// The legs the viewport's outline lane draws under `view`.
        fn lane(session: &DocSession, view: &DisplayView) -> Vec<[[f32; 3]; 2]> {
            let (doc, eval) = session.landed_pair().expect("the bench lands");
            let mut lanes = super::CommittedLanes::default();
            push_committed(&mut lanes, doc, eval, chord(), view);
            lanes
                .profiles
                .segments()
                .chunks_exact(2)
                .map(|pair| [pair[0], pair[1]])
                .collect()
        }

        /// `node`'s committed outline where its value puts it, unmoved.
        fn outline_of(session: &DocSession, node: RecipeNodeId) -> Vec<Point3<f64>> {
            let (doc, eval) = session.landed_pair().expect("the bench lands");
            let drawn = crate::sketch::committed(doc, eval, chord(), None)
                .drawn
                .into_iter()
                .find(|profile| profile.node == node)
                .expect("the node draws an outline");
            drawn.loops[0].drawn_on(&drawn.plane)
        }

        fn shifted(points: &[Point3<f64>], by: f64) -> Vec<Point3<f64>> {
            points
                .iter()
                .map(|p| Point3::new(p.x + by, p.y, p.z))
                .collect()
        }

        /// Whether `legs` draws the leg from `a` to `b`.
        fn draws(legs: &[[[f32; 3]; 2]], a: Point3<f64>, b: Point3<f64>) -> bool {
            let near = |p: [f32; 3], q: Point3<f64>| {
                (f64::from(p[0]) - q.x).abs() < 1e-6
                    && (f64::from(p[1]) - q.y).abs() < 1e-6
                    && (f64::from(p[2]) - q.z).abs() < 1e-6
            };
            legs.iter()
                .any(|&[p, q]| near(p, a) && near(q, b) || near(p, b) && near(q, a))
        }

        fn draws_any(legs: &[[[f32; 3]; 2]], outline: &[Point3<f64>]) -> bool {
            outline.windows(2).any(|leg| draws(legs, leg[0], leg[1]))
        }

        fn draws_all(legs: &[[[f32; 3]; 2]], outline: &[Point3<f64>]) -> bool {
            outline.windows(2).all(|leg| draws(legs, leg[0], leg[1]))
        }

        /// What the cursor walk answers over the midpoint of `outline`'s
        /// first leg.
        fn hovered_at(
            session: &DocSession,
            index: &PickIndex,
            view: &DisplayView,
            outline: &[Point3<f64>],
        ) -> Option<Hovered> {
            let (_, eval) = session.landed_pair().expect("the bench lands");
            let camera = crate::camera::Camera::framing(
                Some(bvh::Aabb {
                    min_x: -0.07,
                    min_y: -0.01,
                    min_z: 0.0,
                    max_x: SHIFT + 0.03,
                    max_y: 0.03,
                    max_z: 0.02,
                }),
                ASPECT,
            )
            .expect("the bench frames");
            let [a, b] = [outline[0], outline[1]];
            let at = Point3::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, (a.z + b.z) / 2.0);
            let ndc = camera
                .project(at, ASPECT)
                .expect("projects")
                .expect("in front of the eye");
            let cursor = PANE.cursor_of([ndc[0], ndc[1]]).expect("the pane has area");
            index
                .hovered_for(eval, &camera, PANE, cursor, view, PickKinds::Any)
                .expect("the cursor walk answers")
        }

        /// **A profile a node with a value is built from is in no lane,
        /// and one a failed node is built from is in the stand-in lane**,
        /// not the profiles'.
        #[test]
        fn a_read_profile_is_left_out_and_one_a_failure_reads_stands_in() {
            let bench = bench();
            let base = outline_of(&bench.session, bench.base);
            assert!(
                !draws_any(&lane(&bench.session, &bench.session.display_view()), &base),
                "the profile the box is extruded from is left out"
            );
            let tol = Tol::witness();
            let mut session = DocSession::inline(Doc::empty_derived("outline-stand-in", tol), tol);
            let profile = made(
                &mut session,
                SessionOp::AddProfile {
                    loops: vec![crate::test_support::rectangle_loop([0.0, 0.0], 0.02, 0.02).into()],
                },
            );
            let extrude = made(
                &mut session,
                SessionOp::AddExtrude {
                    profile,
                    distance: crate::test_support::len(0.0),
                },
            );
            session.pump();
            assert!(
                session.run_standing().lacks(extrude),
                "the premise: an extrude of no distance has no value"
            );
            let outline = outline_of(&session, profile);
            let (doc, eval) = session.landed_pair().expect("lands");
            let mut lanes = super::CommittedLanes::default();
            push_committed(&mut lanes, doc, eval, chord(), &session.display_view());
            let legs = |lane: &crate::marks::LegLane| -> Vec<[[f32; 3]; 2]> {
                (lane.segments().chunks_exact(2))
                    .map(|pair| [pair[0], pair[1]])
                    .collect()
            };
            assert!(
                draws_all(&legs(&lanes.stand_ins), &outline),
                "the profile stands in for the failed extrude"
            );
            assert!(
                !draws_any(&legs(&lanes.profiles), &outline),
                "and is not drawn as a plain profile"
            );
        }

        /// **A hidden profile is drawn and picked nowhere**, by its own
        /// toggle and by its space's hide; turned back on, it holds
        /// nothing and is drawn and picked again.
        #[test]
        fn a_hidden_profile_is_neither_drawn_nor_picked() {
            let mut bench = bench();
            let index = index(&bench.session);
            let lone = outline_of(&bench.session, bench.lone);
            let shown = bench.session.display_view();
            assert!(
                draws_all(&lane(&bench.session, &shown), &lone),
                "the premise: the lone profile is drawn"
            );
            assert_eq!(
                hovered_at(&bench.session, &index, &shown, &lone),
                Some(Hovered::Outline(bench.lone)),
                "the premise: the lone profile is picked on its outline"
            );
            let toggle = bench.session.toggles();
            let listed = toggle
                .body(bench.lone)
                .expect("the View pane lists the profile");
            assert!(listed.on && listed.drawn_by_default, "{listed:?}");
            let in_no_space = toggle
                .groups
                .iter()
                .find(|group| group.space.is_none())
                .expect("a group for what is in no space");
            assert!(
                in_no_space
                    .bodies
                    .iter()
                    .any(|body| body.node == bench.lone),
                "a free profile is listed in no space: {in_no_space:?}"
            );

            let off = bench.session.perform(SessionOp::SetBodyOn {
                node: bench.lone,
                on: false,
            });
            assert!(off.refusal.is_none(), "{:?}", off.refusal);
            assert!(!bench.session.toggles().body_on(bench.lone), "it reads off");
            let hidden = bench.session.display_view();
            assert!(
                !draws_any(&lane(&bench.session, &hidden), &lone),
                "a hidden profile is not drawn"
            );
            assert_ne!(
                hovered_at(&bench.session, &index, &hidden, &lone),
                Some(Hovered::Outline(bench.lone)),
                "a hidden profile is not picked"
            );

            let on = bench.session.perform(SessionOp::SetBodyOn {
                node: bench.lone,
                on: true,
            });
            assert!(on.refusal.is_none(), "{:?}", on.refusal);
            assert!(
                bench.session.display().toggled().is_empty(),
                "turned back on, the toggle holds nothing"
            );
            assert!(
                draws_all(&lane(&bench.session, &bench.session.display_view()), &lone),
                "and the profile is drawn again"
            );

            // The space the drawn-on profile is in, hidden, drops it.
            let (doc, _) = bench.session.landed_pair().expect("landed");
            let space = doc
                .node_space(bench.drawn)
                .expect("drawn on the box, in its space");
            let drawn = outline_of(&bench.session, bench.drawn);
            let hide = bench.session.perform(SessionOp::SetSpaceHidden {
                space,
                hidden: true,
            });
            assert!(hide.refusal.is_none(), "{:?}", hide.refusal);
            let hidden = bench.session.display_view();
            assert!(
                !draws_any(&lane(&bench.session, &hidden), &drawn),
                "a profile in a hidden space is not drawn"
            );
            assert_ne!(
                hovered_at(&bench.session, &index, &hidden, &drawn),
                Some(Hovered::Outline(bench.drawn)),
                "a profile in a hidden space is not picked"
            );
        }

        /// **A free-moved profile is drawn and picked at the moved
        /// place, and at the old place neither.** The probe is opened on
        /// the profile itself, a handle on the space it is drawn in. The
        /// box under it is hidden so that only the outline is under the
        /// cursor at either place: the claim is the outline's.
        #[test]
        fn a_free_moved_profile_is_picked_where_it_is_drawn() {
            let mut bench = bench();
            let index = index(&bench.session);
            let (doc, _) = bench.session.landed_pair().expect("landed");
            let space = doc.node_space(bench.drawn);
            assert!(
                space.is_some()
                    && space == doc.node_space(bench.cube)
                    && space != Some(VarId::WORLD),
                "the premise: drawn on the box, in the box's own space: {space:?}"
            );
            let off = bench.session.perform(SessionOp::SetBodyOn {
                node: bench.cube,
                on: false,
            });
            assert!(off.refusal.is_none(), "{:?}", off.refusal);
            let here = outline_of(&bench.session, bench.drawn);
            let there = shifted(&here, SHIFT);
            let unmoved = bench.session.display_view();
            assert!(
                draws_all(&lane(&bench.session, &unmoved), &here),
                "the premise"
            );
            assert_ne!(
                hovered_at(&bench.session, &index, &unmoved, &there),
                Some(Hovered::Outline(bench.drawn)),
                "the premise: nothing is picked where the move will put it"
            );

            let frame = editor_core::test_support::shift([SHIFT, 0.0, 0.0]);
            for op in [
                SessionOp::BeginFreeMove { node: bench.drawn },
                SessionOp::PreviewFreeMove {
                    node: bench.drawn,
                    frame: frame.into(),
                },
                SessionOp::CommitFreeMove { node: bench.drawn },
            ] {
                let outcome = bench.session.perform(op);
                assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            }
            let moved = bench.session.display_view();
            let legs = lane(&bench.session, &moved);
            assert!(draws_all(&legs, &there), "drawn where the move put it");
            assert!(!draws_any(&legs, &here), "and not where it was");
            assert_eq!(
                hovered_at(&bench.session, &index, &moved, &there),
                Some(Hovered::Outline(bench.drawn)),
                "picked where it is drawn"
            );
            assert_ne!(
                hovered_at(&bench.session, &index, &moved, &here),
                Some(Hovered::Outline(bench.drawn)),
                "and not where it is no longer drawn"
            );
        }

        /// Every op of a free-move of the picture `node` is drawn in to
        /// `frame`, each accepted.
        fn free_move(
            session: &mut DocSession,
            node: RecipeNodeId,
            frame: pncad::geom_core::RigidMotion<f64>,
        ) {
            for op in [
                SessionOp::BeginFreeMove { node },
                SessionOp::PreviewFreeMove {
                    node,
                    frame: frame.into(),
                },
                SessionOp::CommitFreeMove { node },
            ] {
                let outcome = session.perform(op.clone());
                assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
            }
        }

        /// **A free profile under its extrude is a picture of its own**
        /// (IDENTITY DI5): the square the box is extruded from, at the
        /// origin under the box, is free-moved `SHIFT` along `+x`, drawn
        /// and picked there and not where it stood; the move moves no
        /// body, and a move of the extrude's space leaves it where it
        /// was moved to.
        #[test]
        fn a_free_profile_under_its_extrude_is_free_moved_alone() {
            let mut bench = bench();
            let index = index(&bench.session);
            let doc = bench.session.committed_doc();
            assert!(
                crate::world::is_free_outline(doc, bench.base),
                "the premise: the base is drawn on no frame"
            );
            let cube_space = doc.node_space(bench.cube).expect("the extrude's own space");
            let here = outline_of(&bench.session, bench.base);
            let there = shifted(&here, SHIFT);

            free_move(
                &mut bench.session,
                bench.base,
                editor_core::test_support::shift([SHIFT, 0.0, 0.0]),
            );
            let display = bench.session.display();
            assert!(
                display
                    .free_move_of(FrameKey::Outline(bench.base))
                    .is_some(),
                "the profile holds a frame of its own"
            );
            assert!(
                display.free_move_of(cube_space).is_none(),
                "and its extrude's space none"
            );
            let moved = bench.session.display_view();
            assert!(moved.moved_nodes.is_empty(), "no body moved");
            let legs = lane(&bench.session, &moved);
            assert!(draws_all(&legs, &there), "drawn where the move put it");
            assert!(!draws_any(&legs, &here), "and not where it was");
            assert_eq!(
                hovered_at(&bench.session, &index, &moved, &there),
                Some(Hovered::Outline(bench.base)),
                "picked where it is drawn"
            );
            assert_ne!(
                hovered_at(&bench.session, &index, &moved, &here),
                Some(Hovered::Outline(bench.base)),
                "and not where it is no longer drawn"
            );

            // The extrude's edit preview of it is carried by the same
            // map, so opening its edit leaves it where it is drawn.
            let (doc, eval) = bench.session.landed_pair().expect("landed");
            let committed = crate::sketch::committed(doc, eval, chord(), None)
                .drawn
                .into_iter()
                .find(|drawing| drawing.node == bench.base)
                .expect("drawn");
            let edited = crate::sketch::carried_plane(
                crate::sketch::profile_plane(),
                moved.outline_map(crate::sketch::edited_frame(doc, bench.base), None),
            );
            let previewed = committed.loops[0].drawn_on(&edited);
            assert!(
                previewed
                    .iter()
                    .zip(&there)
                    .all(|(p, q)| (*p - *q).norm() < 1e-12),
                "the edit preview stands where the outline is drawn: {previewed:?}"
            );

            // The extrude's space moved along `+y`: the profile stays.
            free_move(
                &mut bench.session,
                bench.cube,
                editor_core::test_support::shift([0.0, SHIFT, 0.0]),
            );
            let both = bench.session.display_view();
            assert!(
                both.moved_nodes.contains_key(&bench.cube),
                "the premise: the box is moved"
            );
            let legs = lane(&bench.session, &both);
            assert!(
                draws_all(&legs, &there),
                "the profile is where its own move put it"
            );
        }

        /// **A free profile's frame is dropped, and said, when its key
        /// stops naming a free profile** (DI5; `DisplayState::prune`):
        /// the node deleted, or undone past.
        #[test]
        fn a_free_profiles_frame_goes_with_the_profile() {
            let mut bench = bench();
            let key = FrameKey::Outline(bench.lone);
            free_move(
                &mut bench.session,
                bench.lone,
                editor_core::test_support::shift([0.0, SHIFT, 0.0]),
            );
            let deleted = bench
                .session
                .perform(SessionOp::DeleteNode { node: bench.lone });
            assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
            assert!(bench.session.display().free_move_of(key).is_none());
            assert!(
                matches!(
                    &deleted.withdrawn.superseded[..],
                    [Withdrawn { cause: AdmissionFault::NoSuchNode { node }, .. }]
                        if node.id() == bench.lone
                ),
                "deleted, said: {:?}",
                deleted.withdrawn
            );

            let undone = bench.session.perform(SessionOp::Undo);
            assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
            bench.session.pump();
            assert!(
                bench.session.display().free_move_of(key).is_none(),
                "an undo of the delete brings back no frame: frames are outside history"
            );
            free_move(
                &mut bench.session,
                bench.lone,
                editor_core::test_support::shift([0.0, SHIFT, 0.0]),
            );
            let undone = bench.session.perform(SessionOp::Undo);
            assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
            assert!(
                bench.session.committed_doc().node(bench.lone).is_none(),
                "the premise: undone past the profile's insert"
            );
            assert!(bench.session.display().free_move_of(key).is_none());
            assert!(
                matches!(
                    &undone.withdrawn.superseded[..],
                    [Withdrawn { cause: AdmissionFault::NoSuchNode { node }, .. }]
                        if node.id() == bench.lone
                ),
                "undone past, said: {:?}",
                undone.withdrawn
            );
        }

        /// **A profile drawn on a frame stands in its frame's space**, so
        /// a frame keyed by it as a free profile no longer stands: the
        /// rule the prune and a restore ask (`display::frame_check`)
        /// drops it saying where it moves with now.
        #[test]
        fn a_profile_drawn_on_a_frame_holds_no_frame_of_its_own() {
            let bench = bench();
            let standing = bench.session.run_standing();
            let doc = bench.session.committed_doc();
            let cube_space = doc.node_space(bench.cube).expect("the extrude's space");
            assert!(
                matches!(
                    crate::display::frame_check(
                        doc,
                        &standing,
                        FrameKey::Outline(bench.drawn),
                        bench.drawn
                    ),
                    Err(AdmissionFault::DrawnOnAFrame { node, into })
                        if node.id() == bench.drawn
                            && into.as_ref().map(|into| into.id()) == Some(cube_space)
                ),
                "a profile drawn on the box's cap is the box's space's"
            );
            assert_eq!(
                crate::display::frame_check(
                    doc,
                    &standing,
                    FrameKey::Outline(bench.lone),
                    bench.lone
                ),
                Ok(()),
                "a free one stands"
            );

            // A saved layout is asked the same rule at an open.
            let saved = |node: RecipeNodeId| crate::layout::SavedFrame {
                key: crate::layout::SavedKey::Outline(node),
                frame: editor_core::test_support::shift([0.0, SHIFT, 0.0]),
                said: format!("{node:?}"),
                by: crate::display::MovedBy::Person,
            };
            let mut display = crate::display::DisplayState::new();
            let dropped = display.restore(
                doc,
                &standing,
                &[saved(bench.lone), saved(bench.drawn), saved(bench.cube)],
            );
            let why: Vec<_> = dropped.iter().map(|d| (d.key, d.why.clone())).collect();
            assert!(
                matches!(
                    &why[..],
                    [
                        (FrameKey::Outline(drawn), crate::display::Unheld::Framed { .. }),
                        (FrameKey::Outline(cube), crate::display::Unheld::NotAnOutline),
                    ] if *drawn == bench.drawn && *cube == bench.cube
                ),
                "{why:?}"
            );
            assert!(
                display
                    .free_move_of(FrameKey::Outline(bench.lone))
                    .is_some(),
                "the free one is restored"
            );
        }

        /// **Nothing is free-moved outside the session box** (IDENTITY
        /// DI5, Ev on PR 7793): a preview that would carry a picture past
        /// it is refused, typed, for a free profile's picture and a
        /// space's alike, and the picture stays where it was.
        #[test]
        fn a_free_move_past_the_session_box_is_refused() {
            let mut bench = bench();
            let past =
                editor_core::test_support::shift([pncad::tolerance::SESSION_BOX_EXTENT, 0.0, 0.0]);
            for node in [bench.base, bench.cube] {
                let begun = bench.session.perform(SessionOp::BeginFreeMove { node });
                assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
                let refused = bench.session.perform(SessionOp::PreviewFreeMove {
                    node,
                    frame: past.into(),
                });
                assert!(
                    matches!(
                        &refused.refusal,
                        Some(Refusal::Display(DisplayFault::PastSessionBox { .. }))
                    ),
                    "{node:?}: {:?}",
                    refused.refusal
                );
                assert!(
                    bench.session.display_view().moved.is_empty(),
                    "{node:?}: nothing is drawn past the box"
                );
                let within = bench.session.perform(SessionOp::PreviewFreeMove {
                    node,
                    frame: editor_core::test_support::shift([SHIFT, 0.0, 0.0]).into(),
                });
                assert!(within.refusal.is_none(), "{:?}", within.refusal);
                let cancelled = bench.session.perform(SessionOp::CancelFreeMove);
                assert!(cancelled.refusal.is_none(), "{:?}", cancelled.refusal);
            }
        }

        /// **A commit asks the session box again** of the document it
        /// lands over: the box's space is previewed to just under the
        /// box, an edit mid-gesture grows the box past it, and the
        /// commit refuses rather than land the stale preview.
        #[test]
        fn a_commit_after_an_edit_grows_the_picture_past_the_box_is_refused() {
            let mut bench = bench();
            let node = bench.cube;
            let space = bench
                .session
                .committed_doc()
                .node_space(node)
                .expect("a space");
            let near = editor_core::test_support::shift([
                0.0,
                0.0,
                pncad::tolerance::SESSION_BOX_EXTENT - 0.015,
            ]);
            for op in [
                SessionOp::BeginFreeMove { node },
                SessionOp::PreviewFreeMove {
                    node,
                    frame: near.into(),
                },
            ] {
                let outcome = bench.session.perform(op);
                assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            }
            let grown = bench.session.perform(SessionOp::SetSlot {
                node,
                slot: pncad::document::SlotId::Distance,
                value: crate::props::SlotValue::Continuous(0.05),
            });
            assert!(grown.refusal.is_none(), "{:?}", grown.refusal);
            bench.session.pump();
            let refused = bench.session.perform(SessionOp::CommitFreeMove { node });
            assert!(
                matches!(
                    &refused.refusal,
                    Some(Refusal::Display(DisplayFault::PastSessionBox { .. }))
                ),
                "the grown box stands 35 mm past the box: {:?}",
                refused.refusal
            );
            assert!(
                bench.session.display().free_move_of(space).is_none(),
                "no frame is held past the box"
            );
            assert_eq!(
                bench.session.display().probing(),
                Some(node),
                "the gesture is still in flight, to be previewed again or cancelled"
            );
        }

        /// **An outline shown through a copy rides the placement
        /// editor's carry of that copy**, as the copy's body does
        /// ([`DisplayView::display_map`]): the box is placed into a
        /// second box's space, so the profile drawn on its cap is drawn
        /// there through the copy, and a draft standing the copy
        /// `SHIFT` along `+x` draws and picks the outline there and
        /// not where the copy stood. The bodies are hidden so that only
        /// the outline is under the cursor.
        #[test]
        fn an_outline_through_a_copy_rides_the_placement_preview() {
            let mut bench = bench();
            let other = made(
                &mut bench.session,
                SessionOp::AddExtrude {
                    profile: bench.lone,
                    distance: crate::test_support::len(0.01),
                },
            );
            bench.session.pump();
            let there_space = bench
                .session
                .committed_doc()
                .node_space(other)
                .expect("the extrude's own space");
            let copy = made(
                &mut bench.session,
                SessionOp::Place {
                    body: bench.cube.into(),
                    target: pncad::document::Operand::Var(there_space),
                    name: None,
                },
            );
            bench.session.pump();
            for node in [copy, other] {
                let off = bench
                    .session
                    .perform(SessionOp::SetBodyOn { node, on: false });
                assert!(off.refusal.is_none(), "{:?}", off.refusal);
            }
            let index = index(&bench.session);
            let (doc, eval) = bench.session.landed_pair().expect("landed");
            let through = crate::sketch::committed(doc, eval, chord(), None)
                .drawn
                .into_iter()
                .find(|profile| profile.node == bench.drawn)
                .expect("the drawn-on profile is drawn");
            assert_eq!(
                (through.frame, through.copy),
                (FrameKey::Space(there_space), Some(copy)),
                "the premise: drawn through the copy, in the second space"
            );
            let here = outline_of(&bench.session, bench.drawn);
            let there = shifted(&here, SHIFT);
            let carried =
                bench
                    .session
                    .display_view()
                    .placing(Some(crate::display::PreviewedPlacement {
                        copies: std::collections::BTreeMap::from([(
                            copy,
                            crate::display::PreviewedCopy::of(
                                there_space,
                                pncad::geom_core::RigidMotion::identity(),
                                editor_core::test_support::shift([SHIFT, 0.0, 0.0]),
                            )
                            .expect("the identity inverts"),
                        )]),
                    }));
            assert!(
                carried.display_map(copy).is_some(),
                "the premise: the copy's body is carried"
            );
            let legs = lane(&bench.session, &carried);
            assert!(
                draws_all(&legs, &there),
                "drawn where the draft stands the copy"
            );
            assert!(!draws_any(&legs, &here), "and not where the copy stood");
            assert_eq!(
                hovered_at(&bench.session, &index, &carried, &there),
                Some(Hovered::Outline(bench.drawn)),
                "picked where it is drawn"
            );
            assert_ne!(
                hovered_at(&bench.session, &index, &carried, &here),
                Some(Hovered::Outline(bench.drawn)),
                "and not where it is no longer drawn"
            );
        }
    }
}

/// **A callout's leader passes under no other callout** (PR 9168, delta
/// review 3): `place_callouts` over seeded anchors and sizes, at the
/// three window sizes the claim names and up to eight failures.
#[cfg(test)]
mod callout_leader_tests {
    #![allow(clippy::expect_used)]

    use eframe::egui;

    use super::{CALLOUT_WIDTH, CalloutWanted, Stands, place_callouts};

    /// The places of callouts of known sizes.
    fn placed(
        rect: egui::Rect,
        wanted: &[(CalloutWanted, egui::Vec2)],
        line: egui::Rect,
    ) -> Vec<Option<egui::Rect>> {
        let asked: Vec<CalloutWanted> = wanted.iter().map(|(wanted, _)| *wanted).collect();
        place_callouts(rect, &asked, (&[line], &[]), |i| wanted[i].1)
    }

    /// **Callouts are laid out only as far as they can be placed**: of two
    /// hundred, those the share holds and the one that goes over it.
    ///
    /// Red if every one is laid out before any is placed: 200.
    #[test]
    fn no_more_callouts_are_laid_out_than_are_tried() {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 500.0));
        let docked = CalloutWanted {
            stands: Stands::Docked,
            sited: false,
        };
        let mut laid = 0;
        let places = place_callouts(rect, &[docked; 200], (&[line_in(rect)], &[]), |_| {
            laid += 1;
            egui::vec2(200.0, 50.0)
        });
        // A third of the viewport is 116666 square points, and one takes
        // 10000.
        assert_eq!(laid, 12);
        assert_eq!(places.iter().flatten().count(), 11);
    }

    /// **What a callout stands clear of only while it can takes no
    /// callout's place**: wherever one alone, or one of three, is placed
    /// with nothing of the kind, one is with it, clear of it where another
    /// place is free.
    ///
    /// *Red if* such a place is kept as the overflow line's is.
    #[test]
    fn a_yielding_place_costs_no_callout() {
        let mut seed = 7_u64;
        let mut next = move |below: f32| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            #[allow(clippy::cast_precision_loss)]
            let share = (seed >> 40) as f32 / (1_u64 << 24) as f32;
            share * below
        };
        let (mut clear, mut over) = (0, 0);
        for turn in 0..160 {
            let across = egui::vec2(230.0 + next(500.0), 90.0 + next(400.0));
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, across);
            let line = line_in(rect);
            let corner = egui::Rect::from_min_max(
                egui::pos2(0.0, rect.bottom() - 88.0),
                egui::pos2(88.0, rect.bottom()),
            );
            let wanted: Vec<_> = (0..[1, 3][turn % 2])
                .map(|_| {
                    let at = egui::pos2(next(across.x), next(across.y));
                    let stands = Stands::Over(at);
                    let sited = true;
                    let size = egui::vec2(150.0 + next(100.0), 30.0 + next(60.0));
                    (CalloutWanted { stands, sited }, size)
                })
                .collect();
            let asked: Vec<_> = wanted.iter().map(|(wanted, _)| *wanted).collect();
            let without = placed(rect, &wanted, line);
            let with = place_callouts(rect, &asked, (&[line], &[corner]), |i| wanted[i].1);
            let some = |places: &[Option<egui::Rect>]| places.iter().any(Option::is_some);
            assert_eq!(some(&with), some(&without), "{rect:?} {wanted:?}");
            if with.iter().flatten().any(|at| at.intersects(corner)) {
                assert_eq!(with, without, "placed as with no such place");
                over += 1;
            } else {
                clear += usize::from(some(&with));
            }
        }
        assert!(clear > 40 && over > 2, "the premise: {clear}, {over}");
    }

    /// A row in the top right corner of `rect`, as the overflow line's.
    fn line_in(rect: egui::Rect) -> egui::Rect {
        let size = egui::vec2(240.0, 36.0);
        egui::Rect::from_min_size(
            egui::pos2(rect.right() - 8.0 - size.x, rect.top() + 8.0),
            size,
        )
    }

    /// **A callout whose point the overflow line covers stands beside
    /// the line, or, with no room there, has no place.**
    #[test]
    fn a_callout_whose_point_the_line_covers_stands_clear_of_the_line() {
        let wanted = [(
            CalloutWanted {
                stands: Stands::Over(egui::pos2(150.0, 20.0)),
                sited: true,
            },
            egui::vec2(60.0, 30.0),
        )];
        for (height, fits) in [(200.0, true), (60.0, false)] {
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(256.0, height));
            let line = line_in(rect);
            assert!(line.contains(egui::pos2(150.0, 20.0)), "the premise");
            let places = placed(rect, &wanted, line);
            assert_eq!(places[0].is_some(), fits, "{height} high: {places:?}");
            assert!(places[0].is_none_or(|at| !at.intersects(line)));
        }
    }

    /// **One callout is drawn wherever one fits**, though the first has no
    /// place, and though the one that fits takes more than its share.
    #[test]
    fn one_callout_is_drawn_wherever_one_fits() {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0));
        let docked = |width: f32, height: f32| {
            let wanted = CalloutWanted {
                stands: Stands::Docked,
                sited: false,
            };
            (wanted, egui::vec2(width, height))
        };
        let (wide, large) = (docked(400.0, 30.0), docked(280.0, 130.0));
        let drawn = |wanted: &[(CalloutWanted, egui::Vec2)]| -> Vec<bool> {
            placed(rect, wanted, line_in(rect))
                .iter()
                .map(Option::is_some)
                .collect()
        };
        assert_eq!(drawn(&[large, large]), [true, false]);
        assert_eq!(
            drawn(&[wide, wide, large, large]),
            [false, false, true, false]
        );
        assert_eq!(drawn(&[]), [false; 0]);
    }

    /// **A failure with a point on the model is drawn before one with
    /// none**, though it is later in the list and its point is out of
    /// view, so its callout is docked as the others are.
    #[test]
    fn a_failure_with_a_point_on_the_model_is_drawn_first() {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0));
        let wanted = [false, false, true, true].map(|sited| {
            let wanted = CalloutWanted {
                stands: Stands::Docked,
                sited,
            };
            (wanted, egui::vec2(200.0, 50.0))
        });
        let places = placed(rect, &wanted, line_in(rect));
        let drawn: Vec<bool> = places.iter().map(Option::is_some).collect();
        assert_eq!(drawn, [false, false, true, true]);
    }

    /// **A callout whose point leaves the view moves no docked one**: it
    /// docks after those that have no point on the model, though it is
    /// tried before them.
    #[test]
    fn a_callout_whose_point_leaves_the_view_moves_no_docked_one() {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 500.0));
        let at = |stands: Stands, sited: bool| {
            (CalloutWanted { stands, sited }, egui::vec2(200.0, 50.0))
        };
        let docked = [at(Stands::Docked, false), at(Stands::Docked, false)];
        let places = |stands: Stands| {
            let wanted = [at(stands, true), docked[0], docked[1]];
            placed(rect, &wanted, line_in(rect))
        };
        let in_view = places(Stands::Over(egui::pos2(350.0, 400.0)));
        let out_of_view = places(Stands::Docked);
        assert!(in_view.iter().chain(&out_of_view).all(Option::is_some));
        assert_eq!(in_view[1..], out_of_view[1..]);
    }

    /// **Nothing an area draws is painted outside the viewport**, though
    /// its place reaches past it.
    #[test]
    fn an_area_reaching_past_the_viewport_is_cut_to_it() {
        let ctx = egui::Context::default();
        let within = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0));
        let place = egui::Rect::from_min_size(egui::pos2(60.0, 10.0), egui::vec2(80.0, 30.0));
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            super::draw_placed(ui.ctx(), egui::Id::new("a callout"), place, within, |ui| {
                ui.painter().rect_filled(place, 0.0, egui::Color32::RED);
            });
        });
        output.textures_delta.clear();
        let cuts: Vec<egui::Rect> = output
            .shapes
            .iter()
            .filter(|drawn| drawn.shape.visual_bounding_rect() == place)
            .map(|drawn| drawn.clip_rect)
            .collect();
        assert_eq!(cuts.len(), 1, "the premise: the area's one shape");
        assert!(within.contains_rect(cuts[0]), "{cuts:?}");
    }

    /// Whether the segment `a`–`b` meets `rect`, exactly (Liang–Barsky).
    fn meets(a: egui::Pos2, b: egui::Pos2, rect: egui::Rect) -> bool {
        let d = b - a;
        let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
        for (p, q) in [
            (-d.x, a.x - rect.left()),
            (d.x, rect.right() - a.x),
            (-d.y, a.y - rect.top()),
            (d.y, rect.bottom() - a.y),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    return false;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    t0 = t0.max(r);
                } else {
                    t1 = t1.min(r);
                }
            }
        }
        t0 <= t1
    }

    /// A seeded stream in `[0, 1)`.
    struct Seeded(u64);

    impl Seeded {
        fn next(&mut self) -> f32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            #[allow(clippy::cast_precision_loss)]
            let unit = ((self.0 >> 40) as f32) / ((1_u64 << 24) as f32);
            unit
        }
    }

    /// How many leaders pass under another callout, shrunk by two points
    /// so a graze at a corner is not counted, with the first few named.
    fn crossings(window: egui::Vec2, failures: u32, trials: u64) -> (usize, usize, Vec<String>) {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, window);
        let mut seeded =
            Seeded(0x9168 ^ (u64::from(failures) << 32) ^ u64::from(window.x.to_bits()));
        let (mut placed_count, mut crossed) = (0, 0);
        let mut named = Vec::new();
        for trial in 0..trials {
            let wanted: Vec<(CalloutWanted, egui::Vec2)> = (0..failures)
                .map(|_| {
                    let size = egui::vec2(
                        CALLOUT_WIDTH.min(window.x - 40.0),
                        80.0 + 90.0 * seeded.next(),
                    );
                    let stands = if seeded.next() > 0.15 {
                        Stands::Over(egui::pos2(
                            20.0 + (window.x - 40.0) * seeded.next(),
                            20.0 + (window.y - 40.0) * seeded.next(),
                        ))
                    } else {
                        Stands::Docked
                    };
                    (
                        CalloutWanted {
                            sited: true,
                            stands,
                        },
                        size,
                    )
                })
                .collect();
            let places = placed(rect, &wanted, line_in(rect));
            for (i, (place, (want, _))) in places.iter().zip(&wanted).enumerate() {
                let (Some(place), Some(at)) = (place, want.stands.anchor()) else {
                    continue;
                };
                placed_count += 1;
                for (j, other) in places.iter().enumerate() {
                    let Some(other) = other else { continue };
                    if i == j {
                        continue;
                    }
                    if meets(at, place.clamp(at), other.shrink(2.0)) {
                        crossed += 1;
                        if named.len() < 3 {
                            named.push(format!(
                                "{window:?} n={failures} trial {trial}: the leader of callout \
                                 {i} ({at:?} to {:?}) passes under callout {j} at {other:?}",
                                place.clamp(at)
                            ));
                        }
                    }
                }
            }
        }
        (placed_count, crossed, named)
    }

    #[test]
    fn no_leader_passes_under_another_callout_at_three_window_sizes() {
        let mut broken = Vec::new();
        let mut total = (0, 0);
        for window in [
            egui::vec2(1600.0, 1200.0),
            egui::vec2(1000.0, 600.0),
            egui::vec2(800.0, 500.0),
        ] {
            for failures in 2..=8 {
                let (placed, crossed, named) = crossings(window, failures, 300);
                total = (total.0 + placed, total.1 + crossed);
                if crossed > 0 {
                    broken.push(format!(
                        "{window:?} n={failures}: {crossed} crossings over {placed} leaders\n  {}",
                        named.join("\n  ")
                    ));
                }
            }
        }
        println!("leaders placed={} crossed={}", total.0, total.1);
        assert!(total.0 > 0, "the premise: some anchored callout is placed");
        assert!(broken.is_empty(), "{}", broken.join("\n"));
    }
}

/// Review of PR 10171: a callout's place against the search it replaced.
#[cfg(test)]
mod review_10171 {
    use super::{CALLOUT_CLEARANCE, CALLOUT_GAP, CalloutWanted, Stands, crosses, place_each};
    use test_utils::fuzz::Rng;

    /// The search as it was at `111c03afe`.
    fn place_each_was(
        rect: egui::Rect,
        wanted: &[(CalloutWanted, egui::Vec2)],
        line: egui::Rect,
    ) -> Vec<Option<egui::Rect>> {
        let room = rect.shrink(CALLOUT_GAP);
        let mut taken: Vec<egui::Rect> = wanted
            .iter()
            .filter_map(|(w, _)| w.stands.anchor())
            .map(|at| egui::Rect::from_center_size(at, egui::Vec2::splat(CALLOUT_CLEARANCE)))
            .chain([line])
            .collect();
        let inside = |r: egui::Rect| {
            let dx = (room.left() - r.left()).max(0.0) - (r.right() - room.right()).max(0.0);
            let dy = (room.top() - r.top()).max(0.0) - (r.bottom() - room.bottom()).max(0.0);
            r.translate(egui::vec2(dx, dy))
        };
        let desired: Vec<egui::Rect> = wanted
            .iter()
            .map(|(w, size)| match w.stands {
                Stands::Over(at) => egui::Rect::from_min_size(
                    egui::pos2(at.x - size.x / 2.0, at.y - CALLOUT_CLEARANCE - size.y),
                    *size,
                ),
                Stands::Docked => egui::Rect::from_min_size(room.min, *size),
            })
            .collect();
        let mut order: Vec<usize> = (0..wanted.len()).collect();
        let rank = |i: usize| match wanted[i].0.stands {
            // One with no point on the model never leaves the edge, so one
            // whose point has left the view docks after it, and moves none.
            Stands::Docked => u8::from(wanted[i].0.sited),
            Stands::Over(_) => 2,
        };
        order.sort_by(|&a, &b| {
            (rank(a), desired[a].top(), desired[a].left())
                .partial_cmp(&(rank(b), desired[b].top(), desired[b].left()))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut placed = vec![None; wanted.len()];
        // The leaders drawn so far, each from its anchor to its callout: a
        // callout placed later stands off them as it stands off a callout.
        let mut leaders: Vec<[egui::Pos2; 2]> = Vec::new();
        for i in order {
            let want = desired[i];
            let anchor = wanted[i].0.stands.anchor();
            let free = |r: &egui::Rect, taken: &[egui::Rect]| {
                room.contains_rect(*r)
                    && !taken
                        .iter()
                        .any(|t| t.expand(CALLOUT_GAP / 2.0).intersects(r.shrink(0.5)))
                    && !leaders
                        .iter()
                        .any(|leader| crosses(*leader, r.expand(CALLOUT_GAP / 2.0)))
                    // Its own leader passes under no rect taken but its own
                    // anchor's square, where it starts.
                    && anchor.is_none_or(|at| {
                        taken
                            .iter()
                            .filter(|t| !t.contains(at))
                            .all(|t| !crosses([at, r.clamp(at)], *t))
                    })
            };
            // Beside every rect taken, on each of its four sides, from the
            // place wanted and from each of those once more: two moves reach
            // a corner between two taken rects.
            let beside = |from: egui::Rect, taken: &[egui::Rect]| -> Vec<egui::Rect> {
                let size = from.size();
                let mut out = Vec::with_capacity(4 * taken.len());
                for t in taken {
                    out.push(egui::Rect::from_min_size(
                        egui::pos2(from.left(), t.top() - CALLOUT_GAP - size.y),
                        size,
                    ));
                    out.push(egui::Rect::from_min_size(
                        egui::pos2(from.left(), t.bottom() + CALLOUT_GAP),
                        size,
                    ));
                    out.push(egui::Rect::from_min_size(
                        egui::pos2(t.left() - CALLOUT_GAP - size.x, from.top()),
                        size,
                    ));
                    out.push(egui::Rect::from_min_size(
                        egui::pos2(t.right() + CALLOUT_GAP, from.top()),
                        size,
                    ));
                }
                out.into_iter().map(inside).collect()
            };
            let first = inside(want);
            let mut candidates = vec![first];
            let once = beside(first, &taken);
            for c in &once {
                if !free(c, &taken) {
                    candidates.extend(beside(*c, &taken));
                }
            }
            candidates.extend(once);
            let away = |r: &egui::Rect| {
                let d = r.min - want.min;
                d.x.abs() + d.y.abs()
            };
            let best = candidates
                .into_iter()
                .filter(|c| free(c, &taken))
                .min_by(|a, b| {
                    away(a)
                        .partial_cmp(&away(b))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            if let Some(best) = best {
                taken.push(best);
                if let Some(at) = anchor {
                    leaders.push([at, best.clamp(at)]);
                }
                placed[i] = Some(best);
            }
        }
        placed
    }

    /// **Every callout stands where it did**, over random callouts, many
    /// of one point and many alike, in viewports down to none at all.
    #[test]
    fn review_every_callout_stands_where_it_did() {
        let mut rng = Rng::from_seed(10_171);
        let (mut placed, mut none) = (0, 0);
        for case in 0..600_usize {
            // On a coarse grid, so that places tie.
            let mut on_grid = |n: usize, step: f32| {
                let at = u16::try_from(rng.below(n)).unwrap_or(0);
                f32::from(at) * step
            };
            let size = match case % 10 {
                0 => egui::Vec2::ZERO,
                1 => egui::vec2(60.0, 40.0),
                _ => egui::vec2(200.0 + on_grid(9, 100.0), 150.0 + on_grid(7, 100.0)),
            };
            let rect = egui::Rect::from_min_size(egui::pos2(on_grid(3, 50.0), 10.0), size);
            let line = egui::Rect::from_min_size(
                egui::pos2(rect.right() - 120.0, rect.top() + 5.0),
                egui::vec2(110.0, 20.0),
            );
            let step = if case % 2 == 0 { 50.0 } else { 7.3 };
            let wanted: Vec<(CalloutWanted, egui::Vec2)> = (0..1 + case % 9)
                .map(|i| {
                    let at = egui::pos2(
                        rect.left() - 50.0 + on_grid(14, step),
                        rect.top() - 50.0 + on_grid(10, step),
                    );
                    let stands = if on_grid(4, 1.0) < 1.0 {
                        Stands::Docked
                    } else {
                        Stands::Over(at)
                    };
                    let size = egui::vec2(60.0 + on_grid(3, 40.0), 20.0 + on_grid(2, 20.0));
                    let sited = i % 2 == 0;
                    (CalloutWanted { stands, sited }, size)
                })
                .collect();
            let now = place_each(rect, &wanted, &[line]);
            assert_eq!(now, place_each_was(rect, &wanted, line), "case {case}");
            placed += now.iter().flatten().count();
            none += now.iter().filter(|place| place.is_none()).count();
        }
        assert!(placed > 600 && none > 100, "{placed} placed, {none} not");
    }
}
