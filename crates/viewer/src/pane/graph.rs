//! **The Recipe graph pane** (`crates/viewer/GUI-DESIGN.md` G6): the
//! document's [`RecipeGraph`] drawn where [`crate::graph_layout`] puts
//! it, panned and zoomed by the pointer.
//!
//! A box draws its node's status indicator, its kind glyph and its
//! name, and under them its readout and placed badge, each elided to
//! the box: the box's size is [`crate::graph::BOX`] whatever it says,
//! so the layout never moves for a value. The indicator is a glyph in
//! the row's tone and never a word; a click on it follows the link to
//! the node, whose status in Properties says what the failure is. A
//! click on the box is a pick, the one a viewport click on its body
//! sends.
//!
//! Around the selection ([`Around`]) the boxes and arrows of its two
//! cones wear the theme's cone marks ([`crate::theme::ConeMarks`]); a
//! selected variable marks the boxes that read it. The [`AROUND`]
//! toggle draws only that neighbourhood and the reads between its
//! boxes, each box where it was, fitted to the pane. The
//! find field selects the first box after the selection whose name
//! holds what was typed, as a click on it does, and brings it to the
//! middle.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::{Doc, ProfileProgram, RecipeNodeId};

use crate::app::{GLYPH_WORLD, ViewerBehavior, chrome, toned};
use crate::frame::Tone;
use crate::graph::{Around, ArrowClass, Cone, GraphBox, LayoutInput, RecipeGraph, UNUSED_OPACITY};
use crate::graph_layout::{Layout, Point, Rect};
use crate::narrowing::Narrow;
use crate::nodes::{self, NodeRow, RowStatus};
use crate::props::Notation;
use crate::session::{DocSession, Selection, SessionOp};
use crate::theme::Theme;

/// What the button that frames the whole graph says.
pub(crate) const FIT: &str = "Fit";

/// What the toggle that draws only the selection's neighbourhood says.
pub(crate) const AROUND: &str = "Around the selection";

/// What the empty find field says.
pub(crate) const FIND_HINT: &str = "Find a node";

/// What the pane says beside a find that matched no box.
pub(crate) const NO_MATCH: &str = "no node matches";

/// The closest and furthest the pane zooms; a fit never zooms past 1.
const ZOOM: (f32, f32) = (0.1, 4.0);

/// The furthest the pane zooms out by itself: a box's name is about ten
/// points tall there.
const READABLE: f32 = 0.75;

/// **The narrowest pane whose tools stand in one line**, in points: a
/// narrower one lays them in as many as they take, the count last.
/// Decided by the pane's width alone, so nothing said among the tools
/// moves the canvas under them.
const TOOLS_IN_A_LINE: f32 = 390.0;

/// How wide the find field is where the tools stand in one line, and in a
/// narrower pane, in points.
const FIND_WIDE: f32 = 140.0;
/// [`FIND_WIDE`]'s, in a narrower pane.
const FIND_NARROW: f32 = 120.0;

/// The place kept in a narrow pane for the count, or for [`NO_MATCH`].
const COUNT_WIDTH: f32 = 100.0;

/// The margin a fit leaves around the graph, in points.
const FIT_MARGIN: f32 = 16.0;

/// A box's inner margin and the text size at zoom 1, in layout units.
const PAD: f32 = 6.0;
/// The text size at zoom 1.
const TEXT: f32 = 13.0;
/// Where a box's second line starts below its first, in layout units.
const LINE: f32 = 18.0;

/// **What the pane holds between frames**: where it looks, the layout
/// it last drew, the selection it last drew, whether it draws only
/// around the selection, and the find field.
#[derive(Default)]
pub(crate) struct GraphView {
    /// Where the pane looks; `None` until the first frame fits it.
    camera: Option<Camera>,
    /// The layout and what it was laid out from: answered while the
    /// graph's [`LayoutInput`] is the same and laid out again
    /// otherwise, so it is current or absent and never another
    /// graph's.
    laid: Option<(LayoutInput, Layout)>,
    /// The selection the pane last drew and the one a click in it asked
    /// for that frame, so the next frame tells a selection made
    /// elsewhere from its own.
    saw: Option<(Selection, Option<Selection>)>,
    /// A selection made outside the pane whose box is not brought into
    /// view yet ([`draw_graph`]).
    owed: Option<RecipeNodeId>,
    /// Whether the pane draws only around the selection ([`AROUND`]).
    around: bool,
    /// What the find field holds.
    find: String,
    /// Whether the last find matched no box.
    missed: bool,
    /// The canvas size the camera was fitted to and how, while nothing
    /// has moved it since: a canvas resized is fitted again, and a
    /// camera a drag, a zoom or a pan to a selection moved is kept.
    fitted_for: Option<(egui::Vec2, Fitted)>,
}

/// **How the camera was fitted.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fitted {
    /// By the pane itself: at a size whose names can be read, all of it
    /// or not ([`Camera::readable`]).
    Readable,
    /// By a person's press: all of it, however small ([`Camera::fit`]).
    Whole,
}

/// **Where the pane looks**: the screen offset of the layout's origin
/// from the canvas's corner, and points per layout unit.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Camera {
    pan: egui::Vec2,
    zoom: f32,
}

impl Camera {
    /// **What `layout` draws of `shown` in `canvas`**, centred, at
    /// zoom 1 or below.
    fn fit(layout: &Layout, shown: &Shown, canvas: egui::Vec2) -> Self {
        let Some((min, max)) = extent(layout, shown) else {
            return Self {
                pan: egui::Vec2::splat(FIT_MARGIN),
                zoom: 1.0,
            };
        };
        let size = max - min;
        let room = (canvas - egui::Vec2::splat(2.0 * FIT_MARGIN)).max(egui::Vec2::splat(1.0));
        let zoom = (room.x / size.x.max(1.0))
            .min(room.y / size.y.max(1.0))
            .clamp(ZOOM.0, 1.0);
        let centre = (min + max) / 2.0;
        Self {
            pan: canvas / 2.0 - centre * zoom,
            zoom,
        }
    }

    /// **[`Self::fit`], but no further out than [`READABLE`]**: where
    /// that leaves some of the drawing off the canvas, `toward` is on it,
    /// or with none the last box made of the lowest ones, which is what
    /// the document has come to.
    fn readable(layout: &Layout, shown: &Shown, canvas: egui::Vec2, toward: Option<Rect>) -> Self {
        let whole = Self::fit(layout, shown, canvas);
        if whole.zoom >= READABLE {
            return whole;
        }
        let near = whole.zoomed(READABLE / whole.zoom, canvas / 2.0);
        let lowest = || {
            let drawn = layout.boxes.iter().zip(&shown.boxes);
            drawn
                .filter_map(|(at, &drawn)| drawn.then_some(*at))
                .max_by_key(|at| at.max.y)
        };
        match toward.or_else(lowest) {
            Some(at) => near.brought_into_view(at, canvas),
            None => near,
        }
    }

    /// The camera with `at`, a point of the layout, at the canvas's
    /// centre.
    fn centred_on(self, at: egui::Vec2, canvas: egui::Vec2) -> Self {
        Self {
            pan: canvas / 2.0 - at * self.zoom,
            ..self
        }
    }

    /// **The least pan that brings the layout rectangle `at` wholly
    /// onto a canvas of size `canvas`**: the camera as it is when the
    /// rectangle is already on it, and along each axis only as far as
    /// its nearer edge needs otherwise. A rectangle wider than the
    /// canvas has its leading edge brought on.
    fn brought_into_view(self, at: Rect, canvas: egui::Vec2) -> Self {
        let min = self.pan + vec(at.min) * self.zoom;
        let max = self.pan + vec(at.max) * self.zoom;
        let shift = |min: f32, max: f32, room: f32| {
            if min < 0.0 || max - min > room {
                -min
            } else if max > room {
                room - max
            } else {
                0.0
            }
        };
        Self {
            pan: self.pan
                + egui::vec2(shift(min.x, max.x, canvas.x), shift(min.y, max.y, canvas.y)),
            ..self
        }
    }

    /// The camera zoomed by `factor` about `at`, a point of the canvas,
    /// which stays where it is.
    fn zoomed(self, factor: f32, at: egui::Vec2) -> Self {
        let zoom = (self.zoom * factor).clamp(ZOOM.0, ZOOM.1);
        let applied = zoom / self.zoom;
        Self {
            pan: at - (at - self.pan) * applied,
            zoom,
        }
    }

    /// Where the layout point `at` is drawn on a canvas whose corner is
    /// `origin`.
    fn screen(self, origin: egui::Pos2, at: Point) -> egui::Pos2 {
        origin + self.pan + vec(at) * self.zoom
    }

    /// Where the layout rectangle `at` is drawn.
    fn rect(self, origin: egui::Pos2, at: Rect) -> egui::Rect {
        egui::Rect::from_min_max(self.screen(origin, at.min), self.screen(origin, at.max))
    }
}

/// A layout point as a vector from the layout's origin.
fn vec(at: Point) -> egui::Vec2 {
    egui::vec2(at.x as f32, at.y as f32)
}

/// The corners of what `layout` draws of `shown`, its boxes and its
/// arrows; `None` when it draws nothing.
fn extent(layout: &Layout, shown: &Shown) -> Option<(egui::Vec2, egui::Vec2)> {
    let boxes = layout
        .boxes
        .iter()
        .zip(&shown.boxes)
        .filter(|&(_, &drawn)| drawn)
        .flat_map(|(rect, _)| [rect.min, rect.max]);
    let paths = layout
        .paths
        .iter()
        .zip(&shown.arrows)
        .filter(|&(_, &drawn)| drawn)
        .flat_map(|(path, _)| path.iter().copied());
    let points = boxes.chain(paths).map(vec);
    points.fold(None, |held, at| match held {
        None => Some((at, at)),
        Some((min, max)) => Some((min.min(at), max.max(at))),
    })
}

/// **What the pane draws**: whether each box and each arrow is
/// drawn, in layout order, and the cone each wears.
struct Shown {
    boxes: Vec<bool>,
    arrows: Vec<bool>,
    box_cones: Vec<Option<Cone>>,
    arrow_cones: Vec<Option<Cone>>,
}

impl Shown {
    /// What `graph` draws around `around`: everything, or with `only`
    /// set and a selection anchoring `around`, the selected box and its
    /// cones' boxes alone, and every arrow between two of them: one
    /// that skips the centre is drawn unmarked, since it is a read
    /// between two boxes drawn.
    fn of(graph: &RecipeGraph, input: &LayoutInput, around: &Around, only: bool) -> Self {
        let only = only && around.anchored;
        let box_cones: Vec<Option<Cone>> = graph
            .boxes()
            .iter()
            .map(|held| around.cone_of(held.id()))
            .collect();
        let arrow_cones: Vec<Option<Cone>> = input
            .drawn
            .iter()
            .map(|arrow| around.cone_of_arrow(arrow))
            .collect();
        Self {
            boxes: graph
                .boxes()
                .iter()
                .map(|held| !only || around.holds(held.id()))
                .collect(),
            arrows: input
                .drawn
                .iter()
                .map(|arrow| !only || (around.holds(arrow.from) && around.holds(arrow.to)))
                .collect(),
            box_cones,
            arrow_cones,
        }
    }
}

/// The colour `cone` is drawn in.
fn cone_colour(cone: Cone, theme: &Theme) -> egui::Color32 {
    chrome(match cone {
        Cone::Upstream => theme.cones.upstream,
        Cone::Downstream => theme.cones.downstream,
        Cone::Reader => theme.cones.reader,
        Cone::Space => theme.cones.space,
    })
}

/// **What a box says it is**: its name, as it is drawn and as the find
/// field matches it.
fn label(row: &NodeRow) -> String {
    let nodes::Headline { lead, muted } = nodes::headline(row.name.clone(), row.which.as_deref());
    match muted {
        Some(muted) => format!("{lead} {muted}"),
        None => lead,
    }
}

/// **The box the find field answers for `query`**: the first after
/// `after` in box order, wrapping, whose [`label`] holds it, case
/// aside. `None` for an empty query or no match.
fn find_box(graph: &RecipeGraph, query: &str, after: Option<RecipeNodeId>) -> Option<RecipeNodeId> {
    let query = query.trim().to_lowercase();
    let boxes = graph.boxes();
    if query.is_empty() || boxes.is_empty() {
        return None;
    }
    let start = after
        .and_then(|id| boxes.iter().position(|held| held.id() == id))
        .map_or(0, |at| at + 1);
    (0..boxes.len())
        .map(|step| &boxes[(start + step) % boxes.len()])
        .find(|held| label(&held.row).to_lowercase().contains(&query))
        .map(GraphBox::id)
}

/// **The neighbourhood `selection` marks on `graph`**: a node's cones,
/// or the boxes reading a variable, as `doc`, which `graph` is drawn
/// from, holds them.
pub(crate) fn around(
    graph: &RecipeGraph,
    selection: &Selection,
    doc: &Doc<ProfileProgram>,
) -> Around {
    match selection {
        Selection::Variable(var) => graph.around_readers(doc.var_readers(*var)),
        _ => {
            let selected = selection.node(doc);
            Around {
                selected,
                ..selected.map_or_else(Around::default, |id| graph.around_node(id))
            }
        }
    }
}

/// [`graph_around_sharing`] with no row built already.
#[cfg(test)]
pub(crate) fn graph_around(session: &DocSession) -> (RecipeGraph, Around) {
    graph_around_sharing(session, &[])
}

/// **The session's recipe graph and its selection's neighbourhood**,
/// a variable's readers read off the document the graph is drawn from
/// ([`DocSession::graph_doc`]), so the marks agree with the arrows; the
/// boxes of `built` wear the rows the frame already built
/// ([`DocSession::recipe_graph_sharing`]).
pub(crate) fn graph_around_sharing(
    session: &DocSession,
    built: &[(pncad::document::RecipeNodeId, crate::nodes::NodeRow)],
) -> (RecipeGraph, Around) {
    let graph = session.recipe_graph_sharing(built);
    let around = around(&graph, session.selection(), session.graph_doc());
    (graph, around)
}

/// **How an arrow is drawn**, by how its reader reads what it points
/// from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Line {
    /// Built from: material and shape.
    Solid,
    /// Looked at: a reference seat.
    Dashed,
    /// Read through the reader's expressions: an observed value.
    Dotted,
}

impl Line {
    /// The line an arrow of `class` is drawn in.
    pub(crate) fn of(class: ArrowClass) -> Self {
        match class {
            _ if class.builds() => Self::Solid,
            ArrowClass::Seat(_) => Self::Dashed,
            ArrowClass::Observed => Self::Dotted,
        }
    }
}

/// **An arrow along `points`, drawn where `seen` shows it**: its line in
/// the style its class reads in ([`Line::of`]), and a head at the
/// reader's end. A dash or a dot is a shape of its own, so a line has
/// only those that `seen` meets, each where the whole line has it: what
/// an arrow costs is what of it is on the canvas, however long it is.
pub(crate) fn arrow_shapes(
    points: &[egui::Pos2],
    class: ArrowClass,
    stroke: egui::Stroke,
    zoom: f32,
    seen: egui::Rect,
) -> Vec<egui::Shape> {
    // The widest a mark reaches from the line it is on: the head's side.
    let seen = seen.expand(7.0 * zoom + stroke.width);
    if !egui::Rect::from_points(points).intersects(seen) {
        return Vec::new();
    }
    let mut shapes = match Line::of(class) {
        Line::Solid => vec![egui::Shape::line(points.to_vec(), stroke)],
        Line::Dashed => marks_along(points, seen, 10.0 * zoom, 6.0 * zoom)
            .map(|dash| egui::Shape::line_segment(dash, stroke))
            .collect(),
        Line::Dotted => marks_along(points, seen, 5.0 * zoom, 0.0)
            .map(|[dot, _]| egui::Shape::circle_filled(dot, stroke.width, stroke.color))
            .collect(),
    };
    if let [.., from, to] = points {
        let along = (*to - *from).normalized();
        let across = along.rot90();
        let (length, half) = (7.0 * zoom, 3.5 * zoom);
        let back = *to - along * length;
        shapes.push(egui::Shape::convex_polygon(
            vec![*to, back + across * half, back - across * half],
            stroke.color,
            egui::Stroke::NONE,
        ));
    }
    shapes
}

/// **The marks along `path` that `seen` meets**: a mark `length` long at
/// every `period` from the path's start, cut in two where it turns a
/// corner. Where a mark sits is counted from the path's start, whatever
/// of the path is seen, so no mark moves along its line as the canvas
/// moves over it.
fn marks_along(
    path: &[egui::Pos2],
    seen: egui::Rect,
    period: f32,
    length: f32,
) -> impl Iterator<Item = [egui::Pos2; 2]> {
    let mut walked = 0.0;
    path.array_windows().flat_map(move |&[start, end]| {
        let (from, along) = (walked, (end - start).length());
        walked += along;
        let seen = part_in(start, end, seen).filter(|_| along > 0.0);
        let (first, last) = seen.map_or((0.0, -1.0), |(enters, leaves)| {
            (
                ((from + enters * along - length) / period).ceil().max(0.0),
                ((from + leaves * along) / period).floor(),
            )
        });
        let at = move |walked: f32| start + (end - start) * ((walked - from) / along);
        core::iter::successors(Some(first), |mark| Some(mark + 1.0))
            .take_while(move |&mark| mark <= last)
            .map(move |mark| {
                let begins = mark * period;
                [begins.max(from), (begins + length).min(from + along)]
            })
            // A mark at the corner itself is the next stretch's.
            .filter(move |[begins, _]| *begins < from + along)
            .map(move |[begins, ends]| [at(begins), at(ends)])
    })
}

/// The part of the segment from `start` to `end` inside `rect`, as the
/// fractions of it where it enters and leaves; `None` where it misses.
fn part_in(start: egui::Pos2, end: egui::Pos2, rect: egui::Rect) -> Option<(f32, f32)> {
    let mut part = (0.0_f32, 1.0_f32);
    for (from, to, least, most) in [
        (start.x, end.x, rect.min.x, rect.max.x),
        (start.y, end.y, rect.min.y, rect.max.y),
    ] {
        if from == to {
            if !(least..=most).contains(&from) {
                return None;
            }
            continue;
        }
        let (a, b) = ((least - from) / (to - from), (most - from) / (to - from));
        part = (part.0.max(a.min(b)), part.1.min(a.max(b)));
    }
    (part.0 <= part.1).then_some(part)
}

/// **A status indicator's glyph**: filled for a node with a value,
/// crossed for one whose own operation failed, half filled for one
/// poisoned upstream, a quarter filled for an outline only unfinished,
/// hollow for one never run, an hourglass for one being worked out and a
/// dotted ring for one that waits for another; none for one with no
/// result to wear (a `new_space()`). The shape says which;
/// the row's tone says how loud (G5), and the words are the node's
/// status's.
pub(crate) fn status_glyph(status: &RowStatus) -> Option<&'static str> {
    match status {
        RowStatus::Ok => Some("⏺"),
        // failure-read: admitted — `status_glyph` reads which glyph a box's indicator is; it says
        // no word
        RowStatus::Failed { .. } => Some("⊗"),
        RowStatus::Poisoned { .. } => Some("◑"),
        RowStatus::Unfinished { .. } => Some("◔"),
        RowStatus::Unevaluated => Some("○"),
        RowStatus::Underway { owed, .. } => Some(match owed {
            pncad::document::Owed::Running => "⏳",
            _ => "◌",
        }),
        RowStatus::NoResult => None,
    }
}

/// **The placed badge for a body `copies` placements copy**: the world
/// glyph, with the count beside it once there is more than one; nothing
/// for a body nothing places.
pub(crate) fn placed_badge(copies: usize) -> Option<String> {
    match copies {
        0 => None,
        1 => Some(GLYPH_WORLD.to_owned()),
        n => Some(format!("{GLYPH_WORLD}{n}")),
    }
}

/// The glyph beside an instance whose part's file holds another
/// version; the box says the badge's words on hover.
pub(crate) const BEHIND_GLYPH: &str = "↻";

/// **What a box's second line says of its value**: a measure's value,
/// an assertion's or a clearance's verdict in its tone, or which part
/// of the value is empty, whose why is the status line's. `None` on a node whose status says why it
/// has no value, which the indicator shows.
fn readout(row: &NodeRow, theme: &Theme, notation: Notation) -> Option<egui::RichText> {
    if !matches!(row.status, RowStatus::Ok) {
        return None;
    }
    let readout = row.readout.as_ref()?;
    if let crate::nodes::Readout::Empty(emptiness) = readout {
        return Some(egui::RichText::new(emptiness.short()));
    }
    Some(crate::pane::status::readout_said(
        row, readout, theme, notation,
    ))
}

/// What a click in the graph asked for, and where the pointer is.
#[derive(Debug, Default)]
pub(crate) struct GraphClicks {
    /// A box clicked: a pick of its node, which an open tool takes.
    pub(crate) select: Option<RecipeNodeId>,
    /// A status indicator clicked: a link followed to its node, which
    /// no open tool takes.
    pub(crate) followed: Option<RecipeNodeId>,
    /// The box the pointer is over.
    pub(crate) hovered: Option<RecipeNodeId>,
}

/// **The graph, drawn into the rest of `ui`**, and what a click in it
/// asked for. A free function over the `Ui` so a headless drive can
/// reach it (`crate::pane::headless`).
///
/// The first frame fits the graph as far as its names can be read
/// ([`Camera::readable`]), and [`FIT`] fits all of it; after that a
/// drag pans and the wheel zooms about the pointer, at the viewport's
/// rate per notch (`zoom_rate_per_notch`, [`crate::input::InputMap`]). A selection made
/// outside the pane — a viewport pick, a link, what a commit made —
/// brings its node's box into view by the least pan
/// ([`Camera::brought_into_view`]), and not
/// at all when it is already wholly on the canvas. It does so once the
/// box is there, which for a node just made is when the run holding it
/// lands, and once the pointer is off the canvas, so no box moves out
/// from under a pointer resting on it. One made by a click
/// in the pane leaves the box under the pointer, and one made by the
/// find field centres its box at once. Keyboard focus landing on a box
/// brings it into view the same way, a frame later.
/// `around` is the selection's neighbourhood ([`around`]); the
/// [`AROUND`] toggle fits what it draws.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_graph(
    ui: &mut egui::Ui,
    graph: &RecipeGraph,
    view: &mut GraphView,
    selection: &Selection,
    around: &Around,
    theme: &Theme,
    notation: Notation,
    zoom_rate_per_notch: f64,
) -> GraphClicks {
    let GraphView {
        camera,
        laid,
        saw,
        owed,
        around: only_around,
        find,
        missed,
        fitted_for,
    } = view;
    let counted = match graph.boxes().len() {
        1 => "1 node".to_owned(),
        n => format!("{n} nodes"),
    };
    let mut tools = |ui: &mut egui::Ui, field: f32| {
        let fit = ui.button(FIT).clicked();
        let toggled = ui.toggle_value(&mut *only_around, AROUND).changed();
        let field = ui.add(
            egui::TextEdit::singleline(&mut *find)
                .hint_text(FIND_HINT)
                .desired_width(field),
        );
        if field.changed() {
            *missed = false;
        }
        let submitted = field.lost_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter))
            && !find.trim().is_empty();
        (fit, toggled, submitted, *missed)
    };
    let (asked, toggled, submitted) = if ui.available_width() < TOOLS_IN_A_LINE {
        crate::widgets::row(ui, |ui| {
            let field = FIND_NARROW.min(ui.available_width() - 2.0 * ui.spacing().button_padding.x);
            let (fit, toggled, submitted, missed) = tools(ui, field);
            // A place of one width, so no word in it moves the canvas.
            let place = egui::vec2(COUNT_WIDTH, ui.spacing().interact_size.y);
            let beside = egui::Layout::left_to_right(egui::Align::Center);
            ui.allocate_ui_with_layout(place, beside, |ui| {
                ui.set_width(COUNT_WIDTH);
                let said = if missed { NO_MATCH } else { &counted };
                ui.add(egui::Label::new(said).truncate());
            });
            (fit, toggled, submitted)
        })
        .inner
    } else {
        ui.horizontal(|ui| {
            ui.label(&counted);
            let (fit, toggled, submitted, missed) = tools(ui, FIND_WIDE);
            if missed {
                ui.weak(NO_MATCH);
            }
            (fit, toggled, submitted)
        })
        .inner
    };
    let input = graph.layout_input();
    if laid.as_ref().is_some_and(|(held, _)| *held != input) {
        *laid = None;
    }
    let (input, layout) = laid.get_or_insert_with(|| {
        let layout = input.layout();
        (input, layout)
    });
    let shown = Shown::of(graph, input, around, *only_around);
    // Drawn around the selection, a new selection is a new
    // neighbourhood: the pane fits it rather than centring one box.
    let changed = saw.as_ref().is_some_and(|(drawn, _)| drawn != selection);
    if changed {
        let inside = saw
            .as_ref()
            .is_some_and(|(_, asked)| asked.as_ref() == Some(selection));
        *owed = around.selected.filter(|_| !inside);
    }
    let boxed = |id: RecipeNodeId| graph.boxes().iter().any(|held| held.id() == id);
    // So no box moves from under the pointer.
    let pointed = ui.rect_contains_pointer(ui.available_rect_before_wrap());
    let arrived = !pointed && owed.is_some_and(boxed);
    let refit = asked || toggled || (*only_around && (changed || arrived));
    let (canvas, response) =
        ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
    let named =
        || egui::WidgetInfo::labeled(egui::WidgetType::Other, true, crate::app::GRAPH_TAB_TITLE);
    response.widget_info(named);
    let selected = around.selected;
    let position = |id: RecipeNodeId| graph.boxes().iter().position(|held| held.id() == id);
    let laid_at = |id: RecipeNodeId| position(id).and_then(|at| layout.boxes.get(at)).copied();
    let size = canvas.size();
    let refits = if asked {
        Some(Fitted::Whole)
    } else if refit {
        Some(Fitted::Readable)
    } else {
        fitted_for.and_then(|(before, how)| (before != size).then_some(how))
    };
    let mut cam = match (*camera, refits) {
        (Some(cam), None) => cam,
        (_, how) => {
            let how = how.unwrap_or(Fitted::Readable);
            *fitted_for = Some((size, how));
            match how {
                Fitted::Whole => Camera::fit(layout, &shown, size),
                Fitted::Readable => {
                    Camera::readable(layout, &shown, size, selected.and_then(laid_at))
                }
            }
        }
    };
    let fitted = cam;
    let centre_of =
        |id: RecipeNodeId| laid_at(id).map(|rect| (vec(rect.min) + vec(rect.max)) / 2.0);
    if refit {
        owed.take_if(|id| boxed(*id));
    } else if let Some(rect) = owed.filter(|_| !pointed).and_then(laid_at) {
        cam = cam.brought_into_view(rect, canvas.size());
        *owed = None;
    }
    let focused = graph.boxes().iter().map(GraphBox::id).find(|&id| {
        let widget = box_id(ui, id);
        ui.memory(|memory| memory.has_focus(widget))
    });
    if let Some(rect) = focused.and_then(laid_at) {
        cam = cam.brought_into_view(rect, canvas.size());
    }
    let found = if submitted {
        let hit = find_box(graph, find, selected);
        *missed = hit.is_none();
        hit
    } else {
        None
    };
    if let Some(at) = found.and_then(centre_of) {
        cam = cam.centred_on(at, canvas.size());
    }
    if response.dragged() {
        cam.pan += response.drag_delta();
        // Where the person puts the strip is the last word.
        *owed = None;
    }
    // Layer-aware: a window or popup over the pane takes its own wheel.
    if let Some(pointer) = ui
        .input(|input| input.pointer.hover_pos())
        .filter(|_| ui.rect_contains_pointer(canvas))
    {
        let (scroll, pinch) = ui.input(|input| (input.smooth_scroll_delta, input.zoom_delta()));
        let notches = match crate::pane::viewport::scroll_event(scroll) {
            Some(crate::input::ViewportEvent::Scroll { units }) => units,
            _ => 0.0,
        };
        // A rate no `f32` holds zooms nothing (`crate::narrowing`).
        let factor = pinch
            * libm::exp(notches * zoom_rate_per_notch)
                .narrow()
                .unwrap_or(1.0);
        if factor != 1.0 {
            cam = cam.zoomed(factor, pointer - canvas.min);
            *owed = None;
        }
    }
    if cam != fitted {
        *fitted_for = None;
    }
    *camera = Some(cam);

    let painter = ui.painter_at(canvas);
    let visuals = ui.visuals().clone();
    painter.rect_filled(canvas, 0.0, visuals.extreme_bg_color);
    let width = 1.2 * cam.zoom.max(0.5);
    // The marked arrows last, so a cone reads over the arrows it crosses.
    for marked in [false, true] {
        for (at, (arrow, path)) in input.drawn.iter().zip(&layout.paths).enumerate() {
            let cone = shown.arrow_cones[at];
            if !shown.arrows[at] || cone.is_some() != marked {
                continue;
            }
            let stroke = match cone {
                Some(cone) => egui::Stroke::new(1.6 * width, cone_colour(cone, theme)),
                None => egui::Stroke::new(width, visuals.weak_text_color()),
            };
            let points: Vec<egui::Pos2> = path
                .iter()
                .map(|&point| cam.screen(canvas.min, point))
                .collect();
            painter.extend(arrow_shapes(
                &points,
                arrow.class(),
                stroke,
                cam.zoom,
                canvas,
            ));
        }
    }

    let mut clicks = GraphClicks::default();
    // A box partly on the canvas takes clicks only there, and never those
    // of the header or of the pane under it.
    let clip = ui.clip_rect();
    ui.set_clip_rect(clip.intersect(canvas));
    for (at, (held, laid_at)) in graph.boxes().iter().zip(&layout.boxes).enumerate() {
        let rect = cam.rect(canvas.min, *laid_at);
        if !shown.boxes[at] {
            continue;
        }
        if !canvas.intersects(rect) {
            // Not drawn, but reachable: the keyboard can focus it, and
            // focus brings it into view. Its rectangle is cut to the
            // canvas, which leaves nothing a pointer can land on, so a
            // box laid out under the header never takes its clicks.
            box_response(ui, held, rect.intersect(canvas));
            continue;
        }
        let mark = if selected == Some(held.id()) {
            BoxMark::Selected
        } else {
            shown.box_cones[at].map_or(BoxMark::Plain, BoxMark::Cone)
        };
        let drawn = draw_box(ui, &painter, held, rect, cam.zoom, mark, theme, notation);
        if drawn.hovered {
            clicks.hovered = Some(held.id());
        }
        clicks.select = clicks.select.or(drawn.clicked.then_some(held.id()));
        clicks.followed = clicks
            .followed
            .or(drawn.followed.then_some(followed_to(held)));
    }
    ui.set_clip_rect(clip);
    clicks.select = found.or(clicks.select);
    let asked = clicks.select.or(clicks.followed).map(Selection::Node);
    *saw = Some((selection.clone(), asked));
    clicks
}

/// **What a box's border says**: selected, in a cone, or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoxMark {
    Selected,
    Cone(Cone),
    Plain,
}

/// **Where a box's status indicator follows**: a poisoned node to the
/// node that carries the cause, as its status's pointer does (G4: the
/// failure is marked, pointing at that box); any other node to itself.
fn followed_to(held: &GraphBox) -> RecipeNodeId {
    match held.row.status {
        RowStatus::Poisoned { through, .. } => through,
        _ => held.id(),
    }
}

/// The id a box's response has: its node's, under the pane's.
fn box_id(ui: &egui::Ui, node: RecipeNodeId) -> egui::Id {
    ui.id().with(("graph box", node))
}

/// **A box's response**: a click on `rect`, focusable, telling a
/// screen reader the node's name and status.
fn box_response(ui: &egui::Ui, held: &GraphBox, rect: egui::Rect) -> egui::Response {
    let response = ui.interact(rect, box_id(ui, held.id()), egui::Sense::click());
    let said = format!("{}, {}", label(&held.row), held.row.status_word());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &said));
    response
}

/// What one box's pointer did.
struct BoxDrawn {
    clicked: bool,
    followed: bool,
    hovered: bool,
}

/// **One box, drawn at `rect`**: frame, indicator, glyph and name on
/// its first line, readout and badges on its second, each elided to the
/// box; its border in its [`BoxMark`]'s colour, a hovered box's in the
/// hover colour unless selected; dimmed when nothing uses the node.
#[allow(clippy::too_many_arguments)]
fn draw_box(
    ui: &egui::Ui,
    painter: &egui::Painter,
    held: &GraphBox,
    rect: egui::Rect,
    zoom: f32,
    mark: BoxMark,
    theme: &Theme,
    notation: Notation,
) -> BoxDrawn {
    let row = &held.row;
    let id = box_id(ui, row.id);
    let response = box_response(ui, held, rect);
    let mut painter = painter.clone();
    if held.unused {
        painter.multiply_opacity(UNUSED_OPACITY);
    }
    let visuals = ui.visuals();
    let border = match mark {
        BoxMark::Selected => egui::Stroke::new(2.0, chrome(theme.selected.tint)),
        _ if response.hovered() => egui::Stroke::new(1.5, chrome(theme.hovered.tint)),
        BoxMark::Cone(cone) => egui::Stroke::new(2.0, cone_colour(cone, theme)),
        BoxMark::Plain => visuals.widgets.noninteractive.bg_stroke,
    };
    let rounding = 4.0 * zoom;
    painter.rect(
        rect,
        rounding,
        visuals.panel_fill,
        border,
        egui::StrokeKind::Inside,
    );

    let size = TEXT * zoom;
    let pad = PAD * zoom;
    let galley = |text: egui::RichText, width: f32| {
        egui::WidgetText::from(text.size(size)).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            width.max(0.0),
            egui::TextStyle::Body,
        )
    };
    let right = rect.right() - pad;
    let first = rect.top() + pad;
    let second = first + LINE * zoom;

    let mut x = rect.left() + pad;
    let indicator_rect = status_glyph(&row.status).map(|glyph| {
        let indicator = galley(toned(glyph, theme, row.tone()), f32::INFINITY);
        let at = egui::pos2(x, first);
        let drawn = egui::Rect::from_min_size(at, indicator.size());
        painter.galley(at, indicator, visuals.text_color());
        drawn
    });
    if let Some(drawn) = indicator_rect {
        x = drawn.right() + 4.0 * zoom;
    }
    let glyph = galley(egui::RichText::new(held.glyph).weak(), f32::INFINITY);
    let glyph_width = glyph.size().x;
    painter.galley(egui::pos2(x, first), glyph, visuals.text_color());
    x += glyph_width + 4.0 * zoom;
    painter.galley(
        egui::pos2(x, first),
        galley(egui::RichText::new(label(row)), right - x),
        visuals.text_color(),
    );

    let mut badges = String::new();
    if let Some(badge) = placed_badge(row.placements.len()) {
        badges.push_str(&badge);
    }
    let standing = row.standing.and_then(crate::parts::Standing::badge);
    if row.standing == Some(crate::parts::Standing::Behind) {
        if !badges.is_empty() {
            badges.push(' ');
        }
        badges.push_str(BEHIND_GLYPH);
    }
    let mut readout_right = right;
    if !badges.is_empty() {
        let badges = galley(toned(badges, theme, Tone::Advisory), f32::INFINITY);
        readout_right -= badges.size().x + 4.0 * zoom;
        painter.galley(
            egui::pos2(right - badges.size().x, second),
            badges,
            visuals.text_color(),
        );
    }
    if let Some(said) = readout(row, theme, notation) {
        painter.galley(
            egui::pos2(rect.left() + pad, second),
            galley(said, readout_right - rect.left() - pad),
            visuals.text_color(),
        );
    }

    let status = indicator_rect.map(|drawn| {
        ui.interact(
            drawn.expand(2.0 * zoom),
            id.with("status"),
            egui::Sense::click(),
        )
    });
    let response = match standing {
        Some(words) => response.on_hover_text(words),
        None => response,
    };
    BoxDrawn {
        clicked: response.clicked(),
        followed: status.as_ref().is_some_and(egui::Response::clicked),
        hovered: response.hovered() || status.as_ref().is_some_and(egui::Response::hovered),
    }
}

impl ViewerBehavior<'_> {
    /// The Recipe graph pane: the shown document's graph
    /// ([`crate::session::DocSession::recipe_graph`]), each box
    /// wearing its node's row ([`draw_graph`]),
    /// and the ops its clicks name.
    pub(crate) fn graph_ui(&mut self, ui: &mut egui::Ui) {
        let (graph, around) = graph_around_sharing(self.session, self.failed_rows);
        let clicks = draw_graph(
            ui,
            &graph,
            self.graph,
            self.session.selection(),
            &around,
            &self.theme,
            *self.notation,
            self.input.zoom_rate_per_notch,
        );
        if clicks.hovered.is_some() {
            *self.row_hovered = clicks.hovered;
        }
        if let Some(to) = clicks.select {
            // select-pick: admitted — a recipe graph's box clicked: the pick of its node
            self.ops.push(SessionOp::Select(Selection::Node(to)));
        }
        if let Some(to) = clicks.followed {
            self.ops.push(SessionOp::Follow(Selection::Node(to)));
        }
    }
}

/// **The graph, driven** — `crate::pane::headless` carries the harness.
#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use std::collections::BTreeSet;

    use eframe::egui;
    use pncad::document::{
        Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, Node, Operand, RecipeNodeId,
        VarDecl, VarId, VarName,
    };

    use super::{
        AROUND, FIND_HINT, GraphClicks, GraphView, Line, NO_MATCH, UNUSED_OPACITY, arrow_shapes,
        cone_colour, draw_graph, label, status_glyph,
    };
    use crate::graph::{ArrowClass, Cone, RecipeGraph};
    use crate::nodes::{self, RowStatus};
    use crate::pane::headless::{Landed, landed_after, ops_after_clicking_at};
    use crate::parts::PartFiles;
    use crate::props::Notation;
    use crate::seatclass::SeatClass;
    use crate::session::{DocSession, Selection, SessionOp};
    use crate::theme::Theme;

    /// The viewport's wheel rate, which the graph zooms at.
    const RATE: f64 = crate::input::InputMap::DEFAULT.zoom_rate_per_notch;

    /// A failure's words, of the shape a refusal has.
    const FAILURE: &str = "the offset is 0.30000000000000004 mm, which the solver refused";

    /// The plate fixture's graph, unevaluated: a profile, the extrude
    /// built from it, the placement copying that.
    fn plate() -> RecipeGraph {
        let (doc, _) =
            crate::scene::plate_with_hole(pncad::tolerance::witness()).expect("the plate fixture");
        RecipeGraph::of(&doc, None, &crate::parts::PartFiles::Unscanned)
    }

    /// A failed status, its words [`FAILURE`].
    fn failed() -> RowStatus {
        RowStatus::Failed {
            failure: Box::new(pncad::document::Failure::said(
                pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                FAILURE.into(),
            )),
            carried: Vec::new(),
            site: Vec::new(),
        }
    }

    /// A document for a selection no document need be asked of: a node,
    /// or none.
    fn no_doc() -> pncad::document::Doc<pncad::document::ProfileProgram> {
        pncad::document::Doc::empty_derived("no doc", pncad::geom_core::Tol::witness())
    }

    /// [`super::around`], a selected variable read by `readers`.
    fn around_reading(
        graph: &RecipeGraph,
        selection: &Selection,
        readers: &[RecipeNodeId],
    ) -> super::Around {
        match selection {
            Selection::Variable(_) => graph.around_readers(readers.iter().copied()),
            _ => super::around(graph, selection, &no_doc()),
        }
    }

    /// The graph drawn for `frames` frames on one context, every one
    /// with `selection` the session's; what the last painted.
    fn painted(graph: &RecipeGraph, frames: usize, selection: &Selection) -> Vec<Landed> {
        let mut view = GraphView::default();
        landed_after(frames, |ui| {
            draw_graph(
                ui,
                graph,
                &mut view,
                selection,
                &super::around(graph, selection, &no_doc()),
                &Theme::DEFAULT,
                Notation::DEFAULT,
                RATE,
            );
        })
    }

    /// Where the one run reading `text` was painted.
    fn at(painted: &[Landed], text: &str) -> egui::Pos2 {
        let hits: Vec<&Landed> = painted.iter().filter(|l| l.text == text).collect();
        assert_eq!(hits.len(), 1, "one run reads {text:?}: {painted:?}");
        hits[0].allocated.center()
    }

    /// **Each arrow class paints its line**: material and shape solid,
    /// one open path; a reference dashed, as segments; an observed read
    /// dotted, as dots. Every arrow ends in a head.
    #[test]
    fn each_arrow_class_paints_its_style() {
        let points = [
            egui::pos2(0.0, 0.0),
            egui::pos2(0.0, 60.0),
            egui::pos2(30.0, 120.0),
        ];
        let stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
        for (class, line) in [
            (ArrowClass::Seat(SeatClass::Material), Line::Solid),
            (ArrowClass::Seat(SeatClass::Shape), Line::Solid),
            (ArrowClass::Seat(SeatClass::Reference), Line::Dashed),
            (ArrowClass::Observed, Line::Dotted),
        ] {
            assert_eq!(Line::of(class), line, "{class:?}");
            let shapes = arrow_shapes(&points, class, stroke, 1.0, egui::Rect::EVERYTHING);
            let open = shapes
                .iter()
                .filter(|s| matches!(s, egui::Shape::Path(p) if !p.closed))
                .count();
            let segments = shapes
                .iter()
                .filter(|s| matches!(s, egui::Shape::LineSegment { .. }))
                .count();
            let dots = shapes
                .iter()
                .filter(|s| matches!(s, egui::Shape::Circle(_)))
                .count();
            let heads = shapes
                .iter()
                .filter(|s| matches!(s, egui::Shape::Path(p) if p.closed))
                .count();
            let drawn = match line {
                Line::Solid => (1, 0, 0),
                Line::Dashed => (0, segments.max(2), 0),
                Line::Dotted => (0, 0, dots.max(2)),
            };
            assert_eq!((open, segments, dots), drawn, "{class:?} draws as {line:?}");
            assert_eq!(heads, 1, "{class:?} ends in one head");
        }
    }

    /// **A line's dashes and dots are the whole line's, less those off
    /// the canvas**: everything `epaint` draws of the line that the
    /// canvas shows is drawn at the same place, on a canvas anywhere
    /// over it. Red if a mark is counted from where the line enters the
    /// canvas, or if the last mark before the edge is dropped.
    #[test]
    fn a_line_partly_on_the_canvas_keeps_its_marks_in_place() {
        let points = [
            egui::pos2(0.0, 0.0),
            egui::pos2(0.0, 63.0),
            egui::pos2(63.0, 120.0),
            egui::pos2(63.0, 120.0),
            egui::pos2(63.0, 400.0),
        ];
        let stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
        let marks = |shapes: &[egui::Shape]| -> Vec<[egui::Pos2; 2]> {
            shapes
                .iter()
                .filter_map(|shape| match shape {
                    egui::Shape::LineSegment { points, .. } => Some(*points),
                    egui::Shape::Circle(dot) => Some([dot.center; 2]),
                    _ => None,
                })
                .collect()
        };
        let near = |a: &[egui::Pos2; 2], b: &[egui::Pos2; 2]| {
            a.iter().zip(b).all(|(a, b)| a.distance(*b) < 1e-3)
        };
        for class in [ArrowClass::Seat(SeatClass::Reference), ArrowClass::Observed] {
            let whole = marks(&match Line::of(class) {
                Line::Dashed => egui::Shape::dashed_line(&points, stroke, 6.0, 4.0),
                _ => egui::Shape::dotted_line(&points, stroke.color, 5.0, stroke.width),
            });
            let mut cut = 0;
            for top in -8_i16..45 {
                let top = 10.0 * f32::from(top);
                let canvas =
                    egui::Rect::from_min_size(egui::pos2(-20.0, top), egui::vec2(100.0, 70.0));
                let drawn = marks(&arrow_shapes(&points, class, stroke, 1.0, canvas));
                for mark in &whole {
                    let on = egui::Rect::from_two_pos(mark[0], mark[1]).intersects(canvas);
                    assert!(
                        !on || drawn.iter().any(|drawn| near(drawn, mark)),
                        "{class:?} from {top}: {mark:?} is not drawn"
                    );
                }
                for mark in &drawn {
                    assert!(
                        whole.iter().any(|whole| near(whole, mark)),
                        "{class:?} from {top}: {mark:?} is no mark of the line"
                    );
                }
                cut += usize::from(!drawn.is_empty() && drawn.len() < whole.len());
            }
            assert!(cut > 10, "the canvas cut {class:?} only {cut} times");
        }
    }

    /// **An arrow costs what of it the canvas shows**: made ten times as
    /// long, past the canvas's edge, it is no more shapes; and one wholly
    /// off the canvas is none. Red if a line is dashed over its whole
    /// length, which is a frame that grows with the square of the
    /// document (each arrow of a chain of requirements is as long as the
    /// graph is tall).
    #[test]
    fn an_arrow_past_the_canvas_draws_no_more_shapes() {
        let canvas = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0));
        let stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
        for class in [
            ArrowClass::Seat(SeatClass::Material),
            ArrowClass::Seat(SeatClass::Reference),
            ArrowClass::Observed,
        ] {
            let shapes = |x: f32, to: f32| {
                let points = [egui::pos2(x, 100.0), egui::pos2(x, to)];
                arrow_shapes(&points, class, stroke, 1.0, canvas).len()
            };
            assert!(shapes(50.0, 1_000.0) > 1, "{class:?} is drawn");
            assert_eq!(shapes(50.0, 10_000.0), shapes(50.0, 1_000.0), "{class:?}");
            assert_eq!(shapes(400.0, 10_000.0), 0, "{class:?} off the canvas");
        }
    }

    /// **Every box draws its name, and no failure is said in words**:
    /// the failed box and the poisoned one draw only their indicators,
    /// the glyph in the row's tone, and the badges' words are the
    /// status section's (G4, G6).
    #[test]
    fn every_box_is_named_and_no_failure_is_said() {
        let mut graph = plate();
        let mut rows = graph.rows_mut();
        let failed = rows.next().expect("the profile");
        failed.status = RowStatus::Failed {
            failure: Box::new(pncad::document::Failure::said(
                pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                FAILURE.into(),
            )),
            carried: Vec::new(),
            site: Vec::new(),
        };
        let through = failed.id;
        let poisoned = rows.next().expect("the extrude");
        poisoned.status = RowStatus::Poisoned {
            through,
            message: Some(nodes::downstream_wording("Profile")),
        };
        drop(rows);
        let drawn = painted(&graph, 2, &Selection::None);
        for held in graph.boxes() {
            at(&drawn, &label(&held.row));
        }
        let said: Vec<&str> = drawn.iter().map(|l| l.text.as_str()).collect();
        for words in [
            FAILURE,
            RowStatus::Unevaluated.badge(),
            "FAILED",
            "POISONED",
            "failed",
        ] {
            assert!(
                !said.iter().any(|text| text.contains(words)),
                "the graph says {words:?}: {said:?}"
            );
        }
        assert!(
            !said.iter().any(|text| text.contains("upstream failure")),
            "nor a poisoned row's pointer: {said:?}"
        );
        assert!(
            said.contains(&"◑"),
            "the poisoned box's indicator: {said:?}"
        );
    }

    /// **A box says which one of its kind its node is, and how many
    /// placements copy it**: an instance's part file muted beside its
    /// kind, the placed badge with no count for one placement and with
    /// the count for two, and nothing for none.
    ///
    /// Red if the box drops `NodeRow::which` (two instances of two parts
    /// would read alike) or the badge stops counting its placements.
    #[test]
    fn a_box_says_which_part_it_is_and_counts_its_placements() {
        let mut graph = plate();
        let mut rows = graph.rows_mut();
        let profile = rows.next().expect("the profile");
        profile.placements = Vec::new();
        let instance = rows.next().expect("the extrude");
        instance.spoken = crate::test_support::spoken(instance.id, Some("Instance"));
        instance.name = crate::nodes::spelled(&instance.spoken);
        instance.which = Some("bracket.pncad".to_owned());
        drop(rows);
        let copies = |n: u64| -> Vec<RecipeNodeId> {
            (0..n).map(|k| RecipeNodeId::new(0, 90 + k)).collect()
        };
        for (placements, badge) in [
            (copies(1), Some(crate::app::GLYPH_WORLD.to_owned())),
            (copies(2), Some(format!("{}2", crate::app::GLYPH_WORLD))),
        ] {
            let mut graph = graph.clone();
            let mut rows = graph.rows_mut();
            rows.nth(1).expect("the instance").placements = placements;
            drop(rows);
            let drawn = painted(&graph, 1, &Selection::None);
            let said: Vec<&str> = drawn.iter().map(|l| l.text.as_str()).collect();
            let named = "Instance — bracket.pncad";
            assert!(said.contains(&named), "{named:?} among {said:?}");
            assert_eq!(
                said.iter()
                    .filter(|text| text.contains(crate::app::GLYPH_WORLD))
                    .copied()
                    .collect::<Vec<_>>(),
                badge.as_deref().into_iter().collect::<Vec<_>>(),
                "one badge, on the instance's box"
            );
        }
    }

    /// The clicks one frame of the graph answered, as `(what, node)`.
    fn named(clicks: GraphClicks) -> Vec<(&'static str, RecipeNodeId)> {
        [
            ("select", clicks.select),
            ("follow", clicks.followed),
            ("hover", clicks.hovered),
        ]
        .into_iter()
        .filter_map(|(what, id)| id.map(|id| (what, id)))
        .collect()
    }

    /// **A click on a box picks its node, and one on its indicator
    /// follows the link to it**; the pointer resting on either is the
    /// box hovered. The pick is what a viewport click hands the frame
    /// (`SessionOp::Select`), the link what every pointer and
    /// badge does (`SessionOp::Follow`), by [`super::ViewerBehavior`]'s
    /// method.
    #[test]
    fn a_click_on_a_box_picks_it_and_on_its_indicator_follows() {
        let graph = plate();
        let extrude = &graph.boxes()[1].row;
        let drawn = painted(&graph, 1, &Selection::None);
        let spot = at(&drawn, &label(extrude));
        let mut view = GraphView::default();
        let ops = ops_after_clicking_at(spot, |ui| {
            named(draw_graph(
                ui,
                &graph,
                &mut view,
                &Selection::None,
                &super::around(&graph, &Selection::None, &no_doc()),
                &Theme::DEFAULT,
                Notation::DEFAULT,
                RATE,
            ))
        });
        assert!(ops.contains(&("hover", extrude.id)), "{ops:?}");
        assert!(ops.contains(&("select", extrude.id)), "{ops:?}");
        assert!(!ops.iter().any(|(what, _)| *what == "follow"), "{ops:?}");

        let indicator = drawn
            .iter()
            .filter(|l| Some(l.text.as_str()) == status_glyph(&extrude.status))
            .map(|l| l.allocated.center())
            .find(|centre| (centre.y - spot.y).abs() < 4.0)
            .expect("the extrude's indicator is on its name's line");
        let mut view = GraphView::default();
        let ops = ops_after_clicking_at(indicator, |ui| {
            named(draw_graph(
                ui,
                &graph,
                &mut view,
                &Selection::None,
                &super::around(&graph, &Selection::None, &no_doc()),
                &Theme::DEFAULT,
                Notation::DEFAULT,
                RATE,
            ))
        });
        assert!(ops.contains(&("follow", extrude.id)), "{ops:?}");
        assert!(!ops.iter().any(|(what, _)| *what == "select"), "{ops:?}");
    }

    /// **A space nothing reads is a box the pane reaches**: on the
    /// plate fixture beside a `new_space()`, the count says every node
    /// but the world, the space's box wears no status indicator, a
    /// click on it picks it, and the find field answers it by name.
    ///
    /// *Breaks if* a space is drawn as no box, the count is not of what
    /// is drawn, the space wears an indicator, or its box cannot be
    /// picked or found.
    #[test]
    fn an_orphan_space_is_a_box_picked_and_found() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let (doc, space) = crate::test_support::inserted(&doc, Node::Space, tol);
        let graph = RecipeGraph::of(&doc, None, &PartFiles::Unscanned);
        let held = graph.node_box(space).expect("the space is a box");
        let drawn = painted(&graph, 1, &Selection::None);
        let rows = doc
            .ids()
            .into_iter()
            .filter(|&id| doc.node(id).is_some_and(nodes::has_row))
            .count();
        at(&drawn, &format!("{rows} nodes"));
        let name = label(&held.row);
        let spot = at(&drawn, &name);
        let name_rect = drawn
            .iter()
            .find(|l| l.text == name)
            .expect("the space's name is painted")
            .allocated;
        let glyphs: Vec<&str> = [
            RowStatus::Ok,
            failed(),
            RowStatus::Unevaluated,
            RowStatus::Poisoned {
                through: RecipeNodeId::new(0, 1),
                message: None,
            },
        ]
        .iter()
        .filter_map(status_glyph)
        .collect();
        assert!(
            !drawn.iter().any(|l| glyphs.contains(&l.text.as_str())
                && (l.allocated.center().y - spot.y).abs() < 4.0
                && l.allocated.right() <= name_rect.left()
                && name_rect.left() - l.allocated.left() < 60.0),
            "the space's box wears no indicator: {drawn:?}"
        );
        let mut view = GraphView::default();
        let ops = ops_after_clicking_at(spot, |ui| {
            named(draw_graph(
                ui,
                &graph,
                &mut view,
                &Selection::None,
                &super::around(&graph, &Selection::None, &no_doc()),
                &Theme::DEFAULT,
                Notation::DEFAULT,
                RATE,
            ))
        });
        assert!(ops.contains(&("select", space)), "{name}: {ops:?}");
        assert_eq!(super::find_box(&graph, &name, None), Some(space), "{name}");
    }

    /// **A space's membership is painted in its own mark, both ways**:
    /// the startup extrude placed into a `new_space()`; selecting the
    /// space frames the placement in the space mark, selecting the
    /// placement frames the space, and no arrowhead wears it.
    ///
    /// *Breaks if* the membership is not painted, painted in another
    /// cone's colour, or painted on an arrow.
    #[test]
    fn a_spaces_membership_is_painted_both_ways() {
        use pncad::document::stand;
        let tol = pncad::tolerance::witness();
        let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let extrude = plate().boxes()[1].id();
        let (doc, room) = crate::test_support::inserted(&doc, Node::Space, tol);
        let room_space = doc.output(room, 0).expect("a new space defines its space");
        let (doc, placed) = crate::test_support::inserted(
            &doc,
            Node::place(
                BodyRead::plain(Operand::Node(extrude)),
                Operand::Var(room_space),
                stand().bundle(),
            ),
            tol,
        );
        let doc = distinctly_labelled(doc);
        let graph = RecipeGraph::of(&doc, None, &PartFiles::Unscanned);
        let ctx = egui::Context::default();
        for (selected, marked) in [(room, placed), (placed, room)] {
            let selection = Selection::Node(selected);
            let drawn = painted_on(
                &ctx,
                Vec::new(),
                &graph,
                &mut GraphView::default(),
                &selection,
                None,
            );
            assert_eq!(
                framed(&drawn, &graph, Cone::Space),
                BTreeSet::from([marked]),
                "{selection:?}: the space mark"
            );
            assert!(
                !drawn
                    .heads(&graph)
                    .iter()
                    .any(|(fill, _)| wears(*fill, Cone::Space)),
                "{selection:?}: no arrow wears the space mark"
            );
        }
    }

    /// One frame of the graph in a `size` window on `ctx`, fed
    /// `events`, with `selection` the session's.
    fn sized(
        ctx: &egui::Context,
        size: egui::Vec2,
        events: Vec<egui::Event>,
        graph: &RecipeGraph,
        view: &mut GraphView,
        selection: &Selection,
    ) -> Painted {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            events,
            ..Default::default()
        };
        let around = super::around(graph, selection, &no_doc());
        let mut clicks = GraphClicks::default();
        let mut output = ctx.run_ui(input, |ui| {
            clicks = draw_graph(
                ui,
                graph,
                view,
                selection,
                &around,
                &Theme::DEFAULT,
                Notation::DEFAULT,
                RATE,
            );
        });
        let landed = crate::pane::headless::landed_in(&output.shapes);
        output.textures_delta.clear();
        let mut open: Vec<egui::Shape> = output.shapes.into_iter().map(|c| c.shape).collect();
        let mut shapes = Vec::new();
        while let Some(shape) = open.pop() {
            match shape {
                egui::Shape::Vec(inner) => open.extend(inner),
                shape => shapes.push(shape),
            }
        }
        Painted {
            clicks,
            landed,
            shapes,
        }
    }

    /// The window the camera rows draw in.
    const SIZE: egui::Vec2 = egui::vec2(700.0, 420.0);

    /// **A selection made elsewhere brings its box into view by the
    /// least pan, and only when it is not already on the canvas.** A
    /// fitted graph with its last box selected from outside keeps its
    /// camera and every box on the canvas; a box panned off the
    /// canvas's left, selected from outside, comes back wholly on with
    /// its left edge at the canvas's.
    ///
    /// *Breaks if* a follow centres a box that was already in view, or
    /// pans further than the box needs.
    #[test]
    fn a_selection_made_elsewhere_brings_its_box_into_view() {
        let graph = plate();
        let ctx = egui::Context::default();
        let mut view = GraphView::default();
        let first = sized(&ctx, SIZE, Vec::new(), &graph, &mut view, &Selection::None);
        let canvas = canvas_of(&first, &ctx);
        let fitted = view.camera.expect("drawn");
        let last = graph.boxes().last().expect("a box").id();
        let drawn = sized(
            &ctx,
            SIZE,
            Vec::new(),
            &graph,
            &mut view,
            &Selection::Node(last),
        );
        assert_eq!(view.camera, Some(fitted), "a box in view moves nothing");
        let frames = drawn.frames(&graph);
        assert_eq!(frames.len(), graph.boxes().len(), "every box is drawn");
        for (id, frame) in &frames {
            assert!(
                canvas.contains_rect(frame.rect),
                "{id:?} is still on the canvas: {:?} in {canvas:?}",
                frame.rect
            );
        }

        let profile = graph.boxes()[0].id();
        let camera = view.camera.as_mut().expect("drawn");
        camera.pan.x -= canvas.width();
        let off = sized(
            &ctx,
            SIZE,
            Vec::new(),
            &graph,
            &mut view,
            &Selection::Node(last),
        );
        assert!(
            !off.frames(&graph).iter().any(|(id, _)| *id == profile),
            "the premise: the profile is off the canvas"
        );
        let followed = sized(
            &ctx,
            SIZE,
            Vec::new(),
            &graph,
            &mut view,
            &Selection::Node(profile),
        );
        let frame = followed
            .frames(&graph)
            .into_iter()
            .find(|(id, _)| *id == profile)
            .expect("the profile is drawn")
            .1
            .rect;
        assert!(canvas.contains_rect(frame), "{frame:?} in {canvas:?}");
        assert!(
            (frame.left() - canvas.left()).abs() < 1.0,
            "the least pan: the box's left edge at the canvas's ({frame:?} in {canvas:?})"
        );
    }

    /// **A fitted camera is fitted again when the canvas is resized**, as
    /// a window or a divider resizes it; **a camera the user moved
    /// is kept** through a resize.
    ///
    /// *Breaks if* a resize leaves the first fit's camera on a canvas it
    /// no longer frames, or undoes a zoom.
    #[test]
    fn a_resize_refits_an_unmoved_camera_and_keeps_a_moved_one() {
        let graph = plate();
        let short = egui::vec2(SIZE.x, SIZE.y / 2.0);
        let ctx = egui::Context::default();
        let mut view = GraphView::default();
        sized(&ctx, SIZE, Vec::new(), &graph, &mut view, &Selection::None);
        let tall = view.camera.expect("drawn");
        let resized = sized(&ctx, short, Vec::new(), &graph, &mut view, &Selection::None);
        let canvas = canvas_of(&resized, &ctx);
        let laid = &view.laid.as_ref().expect("laid out").1;
        let shown = super::Shown::of(
            &graph,
            &graph.layout_input(),
            &super::around(&graph, &Selection::None, &no_doc()),
            false,
        );
        assert_ne!(view.camera, Some(tall), "the resize refitted");
        assert_eq!(
            view.camera,
            Some(super::Camera::readable(laid, &shown, canvas.size(), None)),
            "to the new canvas"
        );

        let ctx = egui::Context::default();
        let mut view = GraphView::default();
        let first = sized(&ctx, SIZE, Vec::new(), &graph, &mut view, &Selection::None);
        let middle = canvas_of(&first, &ctx).center();
        let zoom = vec![egui::Event::PointerMoved(middle), egui::Event::Zoom(1.5)];
        sized(&ctx, SIZE, zoom, &graph, &mut view, &Selection::None);
        let moved = view.camera.expect("drawn");
        assert_ne!(
            moved.zoom, tall.zoom,
            "the premise: the zoom moved the camera"
        );
        sized(&ctx, short, Vec::new(), &graph, &mut view, &Selection::None);
        assert_eq!(
            view.camera,
            Some(moved),
            "a moved camera survives the resize"
        );
    }

    /// **The pane never shrinks the graph past reading by itself**: on a
    /// canvas too low for the plate's three boxes, it opens at
    /// [`super::READABLE`] with the last of them wholly on it, or with the
    /// selected one. [`super::FIT`] shows them all, smaller. A resize fits
    /// again in the way that was fitted last.
    ///
    /// *Breaks if* the first fit is the whole graph's, `Fit` stops at the
    /// readable size, or a resize turns the one into the other.
    #[test]
    fn a_graph_too_tall_opens_readable_and_fit_shows_it_whole() {
        let graph = plate();
        let low = egui::vec2(SIZE.x, 180.0);
        let ids: Vec<RecipeNodeId> = graph.boxes().iter().map(|held| held.id()).collect();
        let last = *ids.last().expect("the placement");
        let on = |painted: &Painted, ctx: &egui::Context| -> Vec<RecipeNodeId> {
            let canvas = canvas_of(painted, ctx);
            let frames = painted.frames(&graph).into_iter();
            frames
                .filter(|(_, frame)| canvas.expand(0.5).contains_rect(frame.rect))
                .map(|(id, _)| id)
                .collect()
        };
        for (selection, shown) in [(Selection::None, last), (Selection::Node(ids[0]), ids[0])] {
            let ctx = egui::Context::default();
            let mut view = GraphView::default();
            let opened = sized(&ctx, low, Vec::new(), &graph, &mut view, &selection);
            assert_eq!(view.camera.expect("drawn").zoom, super::READABLE);
            let seen = on(&opened, &ctx);
            assert!(seen.contains(&shown), "{selection:?}: {seen:?}");
            assert_ne!(seen.len(), ids.len(), "the premise: not all fit");
            sized(&ctx, SIZE, Vec::new(), &graph, &mut view, &selection);
            assert_eq!(view.camera.expect("drawn").zoom, 1.0, "room for all");
            sized(&ctx, low, Vec::new(), &graph, &mut view, &selection);
            assert_eq!(view.camera.expect("drawn").zoom, super::READABLE);

            let fit = crate::pane::headless::find(&opened.landed, super::FIT);
            sized(
                &ctx,
                low,
                click_at(fit.allocated.center()),
                &graph,
                &mut view,
                &selection,
            );
            for size in [low, low + egui::vec2(0.0, 5.0)] {
                let whole = sized(&ctx, size, Vec::new(), &graph, &mut view, &selection);
                assert_eq!(on(&whole, &ctx).len(), ids.len(), "{selection:?}: all");
                let zoom = view.camera.expect("drawn").zoom;
                assert!(zoom < super::READABLE, "{selection:?}: at {zoom}");
            }
        }
    }

    /// **The keyboard reaches every box, and focus brings an off-canvas
    /// box into view**: zoomed in until boxes leave the canvas, a walk
    /// of Tab presses draws every box at some step.
    ///
    /// *Breaks if* a box off the canvas is not focusable, or focus on it
    /// leaves it off the canvas.
    #[test]
    fn tab_reaches_every_box_and_brings_it_into_view() {
        let graph = plate();
        let ctx = egui::Context::default();
        let mut view = GraphView::default();
        let first = sized(&ctx, SIZE, Vec::new(), &graph, &mut view, &Selection::None);
        let middle = canvas_of(&first, &ctx).center();
        let zoom = vec![egui::Event::PointerMoved(middle), egui::Event::Zoom(4.0)];
        let zoomed = sized(&ctx, SIZE, zoom, &graph, &mut view, &Selection::None);
        let mut seen =
            sized(&ctx, SIZE, Vec::new(), &graph, &mut view, &Selection::None).named(&graph);
        assert!(
            seen.len() < graph.boxes().len(),
            "the premise: zoomed in, a box is off the canvas ({:?})",
            zoomed.named(&graph)
        );
        let tab = egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for _ in 0..20 {
            sized(
                &ctx,
                SIZE,
                vec![tab.clone()],
                &graph,
                &mut view,
                &Selection::None,
            );
            seen.extend(
                sized(&ctx, SIZE, Vec::new(), &graph, &mut view, &Selection::None).named(&graph),
            );
        }
        let every: BTreeSet<RecipeNodeId> = graph.boxes().iter().map(|held| held.id()).collect();
        assert_eq!(seen, every, "focus brought every box on");
    }

    /// **A poisoned box's indicator follows to the node that carries
    /// the cause**, as its status's pointer does; a failed box's
    /// follows to itself.
    ///
    /// *Breaks if* the poisoned indicator links to its own box, where
    /// the status only points on.
    #[test]
    fn a_poisoned_indicator_follows_to_the_cause() {
        let mut graph = plate();
        let profile = graph.boxes()[0].id();
        let extrude = graph.boxes()[1].id();
        let mut rows = graph.rows_mut();
        let first = rows.next().expect("the profile");
        first.status = failed();
        let second = rows.next().expect("the extrude");
        second.status = RowStatus::Poisoned {
            through: profile,
            message: Some("the profile failed".into()),
        };
        drop(rows);
        for (id, to) in [(extrude, profile), (profile, profile)] {
            let row = &graph.node_box(id).expect("a box").row;
            let drawn = painted(&graph, 1, &Selection::None);
            let name = at(&drawn, &label(row));
            let indicator = drawn
                .iter()
                .filter(|l| Some(l.text.as_str()) == status_glyph(&row.status))
                .map(|l| l.allocated.center())
                .find(|centre| (centre.y - name.y).abs() < 4.0)
                .expect("the indicator is on its name's line");
            let mut view = GraphView::default();
            let ops = ops_after_clicking_at(indicator, |ui| {
                named(draw_graph(
                    ui,
                    &graph,
                    &mut view,
                    &Selection::None,
                    &super::around(&graph, &Selection::None, &no_doc()),
                    &Theme::DEFAULT,
                    Notation::DEFAULT,
                    RATE,
                ))
            });
            assert!(ops.contains(&("follow", to)), "{id:?}: {ops:?}");
        }
    }

    /// **A pan after a followed selection is kept**: the follow centres
    /// the box once, on the frame the selection changed, and never undoes
    /// a pan made after it.
    #[test]
    fn a_pan_after_a_followed_selection_is_kept() {
        let graph = plate();
        let profile = graph.boxes()[0].row.id;
        let ctx = egui::Context::default();
        let mut view = GraphView::default();
        painted_on(&ctx, Vec::new(), &graph, &mut view, &Selection::None, None);
        let selection = Selection::Node(profile);
        painted_on(&ctx, Vec::new(), &graph, &mut view, &selection, None);
        let camera = view.camera.as_mut().expect("drawn");
        camera.pan += egui::vec2(40.0, 25.0);
        let panned = camera.pan;
        painted_on(&ctx, Vec::new(), &graph, &mut view, &selection, None);
        assert_eq!(
            view.camera.expect("drawn").pan,
            panned,
            "the follow does not undo a pan"
        );
    }

    /// **A box clicked in the pane is not centred**: the selection the
    /// click made is the pane's own, so the box stays under the pointer.
    #[test]
    fn a_box_clicked_in_the_pane_is_not_centred() {
        let graph = plate();
        let profile = &graph.boxes()[0].row;
        let ctx = egui::Context::default();
        let mut view = GraphView::default();
        let laid = painted_on(&ctx, Vec::new(), &graph, &mut view, &Selection::None, None).landed;
        let spot = at(&laid, &label(profile));
        let press = |pressed| egui::Event::PointerButton {
            pos: spot,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        painted_on(
            &ctx,
            vec![egui::Event::PointerMoved(spot)],
            &graph,
            &mut view,
            &Selection::None,
            None,
        );
        let clicks = painted_on(
            &ctx,
            vec![press(true), press(false)],
            &graph,
            &mut view,
            &Selection::None,
            None,
        )
        .clicks;
        assert_eq!(clicks.select, Some(profile.id), "the click picks the box");
        let before = view.camera.expect("drawn").pan;
        let after = painted_on(
            &ctx,
            Vec::new(),
            &graph,
            &mut view,
            &Selection::Node(profile.id),
            None,
        )
        .landed;
        assert_eq!(view.camera.expect("drawn").pan, before, "nothing pans");
        assert_eq!(at(&after, &label(profile)), spot, "the box stays put");
    }

    /// **The indicator wears the row's tone**: a failed box's glyph is
    /// painted in the theme's actionable colour, a healthy box's in the
    /// weak voice.
    #[test]
    fn a_failed_boxs_indicator_is_actionable_and_a_healthy_ones_is_not() {
        let mut graph = plate();
        let mut rows = graph.rows_mut();
        rows.next().expect("the profile").status = failed();
        rows.next().expect("the extrude").status = RowStatus::Ok;
        drop(rows);
        for theme in Theme::ALL {
            let (painted, voices) = crate::pane::headless::landed_voiced(theme, |ui, theme| {
                draw_graph(
                    ui,
                    &graph,
                    &mut GraphView::default(),
                    &Selection::None,
                    &super::around(&graph, &Selection::None, &no_doc()),
                    theme,
                    Notation::DEFAULT,
                    RATE,
                );
            });
            let ink = |glyph: &str| {
                painted
                    .iter()
                    .find(|l| l.text == glyph)
                    .unwrap_or_else(|| panic!("{glyph} is painted"))
                    .ink
            };
            assert_eq!(
                ink(status_glyph(&failed()).expect("a failure wears one")),
                Some(voices.actionable),
                "{}: the failed indicator is actionable",
                theme.name
            );
            assert_eq!(
                ink(status_glyph(&RowStatus::Ok).expect("a value wears one")),
                Some(voices.weak),
                "{}: the healthy indicator is weak",
                theme.name
            );
        }
    }

    /// The document of the plate with a second branch: the profile,
    /// the plate's extrude and its placement, and a second extrude of
    /// the profile whose depth reads a variable, placed in turn. The
    /// document, the variable and the five nodes in that order.
    fn two_branches() -> (
        pncad::document::Doc<pncad::document::ProfileProgram>,
        VarId,
        [RecipeNodeId; 5],
    ) {
        let tol = pncad::tolerance::witness();
        let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let doc = crate::test_support::edited(
            &doc,
            DocEdit::DeclareVar {
                name: VarName::from_static("depth"),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.004)),
            },
            tol,
        )
        .0;
        let depth = doc.var_named("depth").expect("declared");
        let plate: Vec<RecipeNodeId> = RecipeGraph::of(&doc, None, &PartFiles::Unscanned)
            .boxes()
            .iter()
            .map(|held| held.id())
            .collect();
        let [profile, extrude, placed] = plate[..] else {
            panic!("the plate is a profile, an extrude and a placement: {plate:?}")
        };
        let (doc, tip) = crate::test_support::inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: Formula::var(depth, Dimension::Length),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (doc, tip_placed) = crate::test_support::inserted(
            &doc,
            Node::place(
                BodyRead::plain(Operand::from(tip)),
                Operand::Var(VarId::WORLD),
                editor_core::stand().bundle(),
            ),
            tol,
        );
        (doc, depth, [profile, extrude, placed, tip, tip_placed])
    }

    /// **[`two_branches`] with a diamond**: a copy of the plate's
    /// placement, and the union of that placement and its copy, whose
    /// read of the placement skips the copy. The graph, the document,
    /// the variable and the seven boxes in that order.
    fn branched() -> (
        RecipeGraph,
        pncad::document::Doc<pncad::document::ProfileProgram>,
        VarId,
        [RecipeNodeId; 7],
    ) {
        let tol = pncad::tolerance::witness();
        let (doc, depth, [profile, extrude, placed, tip, tip_placed]) = two_branches();
        let read = |node| BodyRead::plain(Operand::from(node));
        let (doc, again) = crate::test_support::inserted(
            &doc,
            Node::place(
                read(placed),
                Operand::Var(VarId::WORLD),
                editor_core::stand().bundle(),
            ),
            tol,
        );
        let (doc, joined) = crate::test_support::inserted(
            &doc,
            Node::Union {
                members: Bodies::spelled(vec![read(placed), read(again)]),
            },
            tol,
        );
        let doc = distinctly_labelled(doc);
        let graph = RecipeGraph::of(&doc, None, &PartFiles::Unscanned);
        (
            graph,
            doc,
            depth,
            [profile, extrude, placed, tip, tip_placed, again, joined],
        )
    }

    /// **`doc` with every unlabelled node labelled apart**, by its kind
    /// and a count (`Extrude 1`, `Extrude 2`, …), as a creation labels
    /// it: a box is named by its label or its kind alone
    /// (GUI-DESIGN G4), so two unlabelled boxes of one kind read alike,
    /// and a row that finds a box by its painted name needs them apart.
    fn distinctly_labelled(
        doc: pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> pncad::document::Doc<pncad::document::ProfileProgram> {
        let tol = pncad::tolerance::witness();
        let unlabelled: Vec<RecipeNodeId> = doc
            .ids()
            .into_iter()
            .filter(|&id| doc.label(id).is_none())
            .collect();
        unlabelled
            .into_iter()
            .enumerate()
            .fold(doc, |doc, (i, node)| {
                crate::test_support::edited(
                    &doc,
                    pncad::document::DocEdit::SetLabel {
                        node,
                        label: Some(
                            pncad::document::Label::new(format!(
                                "{} {}",
                                doc.spoken(node).kind().unwrap_or("node"),
                                i + 1
                            ))
                            .expect("a label"),
                        ),
                    },
                    tol,
                )
                .0
            })
    }

    /// What one frame painted: its clicks, its text and its shapes,
    /// every nested list opened.
    struct Painted {
        clicks: GraphClicks,
        landed: Vec<Landed>,
        shapes: Vec<egui::Shape>,
    }

    /// One frame of the graph on `ctx`, fed `events`, around
    /// `selection` as the pane reads it.
    fn painted_on(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        graph: &RecipeGraph,
        view: &mut GraphView,
        selection: &Selection,
        readers: Option<&[RecipeNodeId]>,
    ) -> Painted {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let around = around_reading(graph, selection, readers.unwrap_or_default());
        let mut clicks = GraphClicks::default();
        let mut output = ctx.run_ui(input, |ui| {
            clicks = draw_graph(
                ui,
                graph,
                view,
                selection,
                &around,
                &Theme::DEFAULT,
                Notation::DEFAULT,
                RATE,
            );
        });
        let landed = crate::pane::headless::landed_in(&output.shapes);
        output.textures_delta.clear();
        let mut open: Vec<egui::Shape> = output.shapes.into_iter().map(|c| c.shape).collect();
        let mut shapes = Vec::new();
        while let Some(shape) = open.pop() {
            match shape {
                egui::Shape::Vec(inner) => open.extend(inner),
                shape => shapes.push(shape),
            }
        }
        Painted {
            clicks,
            landed,
            shapes,
        }
    }

    impl Painted {
        /// Where the box of `id`'s name was painted, if it was.
        fn name_at(&self, graph: &RecipeGraph, id: RecipeNodeId) -> Option<egui::Pos2> {
            let text = label(&graph.node_box(id).expect("a box").row);
            let hits: Vec<&Landed> = self.landed.iter().filter(|l| l.text == text).collect();
            assert!(hits.len() <= 1, "one run reads {text:?}: {hits:?}");
            hits.first().map(|l| l.allocated.center())
        }

        /// The boxes whose names were painted.
        fn named(&self, graph: &RecipeGraph) -> BTreeSet<RecipeNodeId> {
            graph
                .boxes()
                .iter()
                .map(|held| held.id())
                .filter(|&id| self.name_at(graph, id).is_some())
                .collect()
        }

        /// The box whose painted name lies in `rect`.
        fn box_in(&self, graph: &RecipeGraph, rect: egui::Rect) -> Option<RecipeNodeId> {
            graph
                .boxes()
                .iter()
                .map(|held| held.id())
                .find(|&id| self.name_at(graph, id).is_some_and(|at| rect.contains(at)))
        }

        /// Every box frame painted: a rectangle holding a box's name.
        fn frames(&self, graph: &RecipeGraph) -> Vec<(RecipeNodeId, egui::epaint::RectShape)> {
            self.shapes
                .iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Rect(rect) => Some(rect.clone()),
                    _ => None,
                })
                .filter_map(|rect| Some((self.box_in(graph, rect.rect)?, rect)))
                .filter(|(_, rect)| rect.rect.width() < 400.0)
                .collect()
        }

        /// Every arrowhead painted (a closed triangle), by its colour and the box its tip
        /// touches.
        fn heads(&self, graph: &RecipeGraph) -> Vec<(egui::Color32, Option<RecipeNodeId>)> {
            let frames = self.frames(graph);
            self.shapes
                .iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Path(path) if path.closed && path.points.len() == 3 => Some(path),
                    _ => None,
                })
                .map(|head| {
                    let tip = head.points[0];
                    let touched = frames
                        .iter()
                        .find(|(_, frame)| frame.rect.expand(2.0).contains(tip))
                        .map(|(id, _)| *id);
                    (head.fill, touched)
                })
                .collect()
        }
    }

    /// Whether `painted` is `cone`'s colour, on a box drawn at full
    /// opacity or dimmed as unused.
    fn wears(painted: egui::Color32, cone: Cone) -> bool {
        let colour = cone_colour(cone, &Theme::DEFAULT);
        painted == colour || painted == colour.gamma_multiply(UNUSED_OPACITY)
    }

    /// The boxes whose frames wear `cone`'s colour.
    fn framed(painted: &Painted, graph: &RecipeGraph, cone: Cone) -> BTreeSet<RecipeNodeId> {
        painted
            .frames(graph)
            .into_iter()
            .filter(|(_, frame)| wears(frame.stroke.color, cone))
            .map(|(id, _)| id)
            .collect()
    }

    /// **The cones painted are the graph's cones**: around a selected
    /// box, the frames wearing the upstream mark are exactly
    /// [`RecipeGraph::upstream_cone`]'s boxes and those wearing the
    /// downstream mark exactly [`RecipeGraph::downstream_cone`]'s; a
    /// selected variable's readers ([`pncad::document::Doc::var_readers`])
    /// wear the reader mark and what reads them the downstream mark.
    /// The arrowheads in each mark's colour are one per arrow within
    /// that cone, each on a box of it: into the centre or an upstream
    /// box, out of the centre, a reader or a downstream box.
    ///
    /// *Breaks if* a cone is painted one step deep, the two cones are
    /// swapped, a box outside them is marked, or an arrow leaving a
    /// cone is drawn as within it.
    #[test]
    fn the_cones_painted_are_the_graphs_cones() {
        let (graph, doc, depth, [profile, extrude, placed, tip, tip_placed, again, joined]) =
            branched();
        let readers = doc.var_readers(depth);
        assert_eq!(
            readers,
            vec![tip],
            "the premise: only the second extrude reads it"
        );
        let mut selections: Vec<_> = [profile, extrude, placed, tip, tip_placed, again, joined]
            .into_iter()
            .map(|id| {
                (
                    Selection::Node(id),
                    graph.upstream_cone(id),
                    graph.downstream_cone(id),
                    BTreeSet::new(),
                    Some(id),
                )
            })
            .collect();
        selections.push((
            Selection::Variable(depth),
            BTreeSet::new(),
            graph.downstream_cone(tip),
            BTreeSet::from([tip]),
            None,
        ));
        assert!(
            selections
                .iter()
                .any(|(_, up, down, _, _)| !up.is_empty() && !down.is_empty()),
            "the premise: some selection has both cones"
        );
        let ctx = egui::Context::default();
        for (selection, up, down, read, centre) in selections {
            let drawn = painted_on(
                &ctx,
                Vec::new(),
                &graph,
                &mut GraphView::default(),
                &selection,
                Some(&readers),
            );
            assert_eq!(
                drawn.named(&graph).len(),
                graph.boxes().len(),
                "{selection:?}: every box is drawn"
            );
            assert_eq!(
                framed(&drawn, &graph, Cone::Upstream),
                up,
                "{selection:?}: upstream"
            );
            assert_eq!(
                framed(&drawn, &graph, Cone::Downstream),
                down,
                "{selection:?}: downstream"
            );
            assert_eq!(
                framed(&drawn, &graph, Cone::Reader),
                read,
                "{selection:?}: readers"
            );

            let into_up: Vec<_> = graph
                .arrows()
                .filter(|a| up.contains(&a.from) && (up.contains(&a.to) || Some(a.to) == centre))
                .map(|a| a.to)
                .collect();
            let sources: BTreeSet<RecipeNodeId> =
                down.iter().chain(&read).copied().chain(centre).collect();
            let out_of_down: Vec<_> = graph
                .arrows()
                .filter(|a| {
                    sources.contains(&a.from) && (down.contains(&a.to) || read.contains(&a.to))
                })
                .map(|a| a.to)
                .collect();
            let heads = drawn.heads(&graph);
            assert_eq!(
                heads.len(),
                graph.arrows().count(),
                "{selection:?}: every arrow has a head"
            );
            for (cone, expected) in [(Cone::Upstream, into_up), (Cone::Downstream, out_of_down)] {
                let mut painted: Vec<RecipeNodeId> = heads
                    .iter()
                    .filter(|(fill, _)| wears(*fill, cone))
                    .map(|(_, on)| {
                        on.unwrap_or_else(|| panic!("{selection:?}: a {cone:?} head on no box"))
                    })
                    .collect();
                let mut expected = expected;
                painted.sort();
                expected.sort();
                assert_eq!(painted, expected, "{selection:?}: the {cone:?} arrows");
            }
            assert!(
                !heads.iter().any(|(fill, _)| wears(*fill, Cone::Reader)),
                "{selection:?}: no arrow wears the reader mark"
            );
        }
    }

    /// The canvas `painted` drew: the largest rectangle filled in the
    /// canvas colour of `ctx`'s style.
    fn canvas_of(painted: &Painted, ctx: &egui::Context) -> egui::Rect {
        let ground = ctx.global_style().visuals.extreme_bg_color;
        painted
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect) if rect.fill == ground => Some(rect.rect),
                _ => None,
            })
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("the canvas is painted")
    }

    /// A press and a release of the primary button at `at`.
    fn click_at(at: egui::Pos2) -> Vec<egui::Event> {
        [true, false]
            .into_iter()
            .map(|pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            })
            .collect()
    }

    /// **Around the selection draws its neighbourhood and hides exactly
    /// the rest**, from a click on the toggle: the names drawn are the
    /// centre's and its cones' (a variable's readers and theirs), and
    /// the heads drawn are every arrow between two of them, an arrow
    /// that skips the centre unmarked and every other in a cone's
    /// colour. The click refits the camera to what is drawn. With
    /// nothing selected the toggle hides nothing.
    ///
    /// *Breaks if* the toggle hides a box of a cone or a read between
    /// two drawn boxes, keeps a box or an arrow outside them, marks the
    /// skip arrow, does not refit, or blanks the pane when nothing
    /// anchors it.
    #[test]
    fn around_the_selection_hides_exactly_the_rest() {
        let (graph, doc, depth, [_, _, placed, tip, _, again, joined]) = branched();
        let readers = doc.var_readers(depth);
        let all: BTreeSet<RecipeNodeId> = graph.boxes().iter().map(|held| held.id()).collect();
        let neighbourhood = |centre: RecipeNodeId| -> BTreeSet<RecipeNodeId> {
            graph
                .upstream_cone(centre)
                .into_iter()
                .chain(graph.downstream_cone(centre))
                .chain([centre])
                .collect()
        };
        let skips_of_again: Vec<RecipeNodeId> = graph
            .arrows()
            .filter(|a| {
                graph.upstream_cone(again).contains(&a.from)
                    && graph.downstream_cone(again).contains(&a.to)
            })
            .map(|a| a.to)
            .collect();
        assert_eq!(
            (
                skips_of_again.clone(),
                graph.upstream_cone(again).contains(&placed)
            ),
            (vec![joined], true),
            "the premise: the union's read of the placement skips its copy"
        );
        for (selection, kept, skips) in [
            (Selection::Node(again), neighbourhood(again), skips_of_again),
            (
                Selection::Variable(depth),
                graph
                    .downstream_cone(tip)
                    .into_iter()
                    .chain([tip])
                    .collect(),
                Vec::new(),
            ),
            (Selection::None, all.clone(), Vec::new()),
        ] {
            let anchored = selection != Selection::None;
            assert!(
                !anchored || kept != all,
                "the premise: {selection:?} leaves boxes out"
            );
            let ctx = egui::Context::default();
            let mut view = GraphView::default();
            let frame = |events: Vec<egui::Event>, view: &mut GraphView| {
                painted_on(&ctx, events, &graph, view, &selection, Some(&readers))
            };
            let before = frame(Vec::new(), &mut view);
            assert_eq!(
                before.named(&graph),
                all,
                "{selection:?}: every box, toggle off"
            );
            assert_eq!(
                before.heads(&graph).len(),
                graph.arrows().count(),
                "{selection:?}: every arrow, toggle off"
            );
            let toggle = crate::pane::headless::find(&before.landed, AROUND)
                .allocated
                .center();
            let unfocused = view.camera.expect("drawn");
            frame(vec![egui::Event::PointerMoved(toggle)], &mut view);
            frame(click_at(toggle), &mut view);
            assert!(view.around, "{selection:?}: the click turns the toggle on");
            let drawn = frame(Vec::new(), &mut view);

            let between: Vec<_> = graph
                .arrows()
                .filter(|a| kept.contains(&a.from) && kept.contains(&a.to))
                .collect();
            let heads = drawn.heads(&graph);
            assert_eq!(drawn.named(&graph), kept, "{selection:?}: the boxes kept");
            assert_eq!(heads.len(), between.len(), "{selection:?}: the arrows kept");
            assert!(
                heads
                    .iter()
                    .all(|(_, on)| on.is_some_and(|id| kept.contains(&id))),
                "{selection:?}: every head kept is on a box kept: {heads:?}"
            );
            let mut plain: Vec<RecipeNodeId> = heads
                .iter()
                .filter(|(fill, _)| {
                    ![Cone::Upstream, Cone::Downstream]
                        .into_iter()
                        .any(|cone| wears(*fill, cone))
                })
                .filter_map(|(_, on)| *on)
                .collect();
            plain.sort();
            let mut unmarked = if anchored {
                skips
            } else {
                between.iter().map(|a| a.to).collect()
            };
            unmarked.sort();
            assert_eq!(plain, unmarked, "{selection:?}: the arrows drawn unmarked");

            let around = around_reading(&graph, &selection, &readers);
            let (input, layout) = view.laid.as_ref().expect("laid out");
            let shown = super::Shown::of(&graph, input, &around, true);
            let fitted = super::Camera::fit(layout, &shown, canvas_of(&drawn, &ctx).size());
            assert_eq!(
                view.camera,
                Some(fitted),
                "{selection:?}: the toggle fits what it draws"
            );
            if anchored {
                assert_ne!(
                    view.camera,
                    Some(unfocused),
                    "{selection:?}: the toggle refits"
                );
            }
        }
    }

    /// **Find selects, centres and wraps**: the find field, given a
    /// query two boxes' names hold and Enter, picks the next of them
    /// after the selection (the `SessionOp::Select` a box click sends)
    /// and draws it at the canvas's middle on that frame; the next
    /// frame, with it selected, moves nothing; from the last of them
    /// it wraps to the first. A query no name holds picks nothing and
    /// says so until the query is edited; an empty query does nothing.
    ///
    /// *Breaks if* find matches the wrong box, ignores the selection,
    /// does not wrap, is case-sensitive, sends no pick, leaves the
    /// camera, or a miss selects something or keeps saying so.
    #[test]
    fn find_selects_centres_and_wraps() {
        let (graph, _, _, ids) = branched();
        let [_, extrude, _, tip, _, _, _] = ids;
        let holding: Vec<RecipeNodeId> = ids
            .into_iter()
            .filter(|&id| {
                label(&graph.node_box(id).expect("a box").row)
                    .to_lowercase()
                    .contains("extrude")
            })
            .collect();
        assert_eq!(
            holding,
            vec![extrude, tip],
            "the premise: the two extrudes, and only they, are named so"
        );

        let ctx = egui::Context::default();
        let mut view = GraphView::default();
        let first = painted_on(
            &ctx,
            Vec::new(),
            &graph,
            &mut view,
            &Selection::Node(extrude),
            None,
        );
        let field = crate::pane::headless::find(&first.landed, FIND_HINT)
            .allocated
            .center();
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };
        let drive = |events: Vec<egui::Event>, view: &mut GraphView, selection: &Selection| {
            painted_on(&ctx, events, &graph, view, selection, None)
        };
        let type_into = |typed: &str, view: &mut GraphView, selection: &Selection| {
            drive(vec![egui::Event::PointerMoved(field)], view, selection);
            drive(click_at(field), view, selection);
            if !typed.is_empty() {
                drive(vec![egui::Event::Text(typed.to_owned())], view, selection);
            }
        };
        let submit = |typed: &str, view: &mut GraphView, selection: &Selection| {
            type_into(typed, view, selection);
            drive(vec![enter.clone()], view, selection)
        };

        let from = Selection::Node(extrude);
        let before = view.camera.expect("drawn").pan;
        let found = submit("EXTRUDE", &mut view, &from);
        assert_eq!(found.clicks.select, Some(tip), "from the first, the second");
        assert!(
            found.clicks.followed.is_none(),
            "a pick, not a link followed"
        );
        let canvas = canvas_of(&found, &ctx);
        let (_, frame) = found
            .frames(&graph)
            .into_iter()
            .find(|(id, _)| *id == tip)
            .expect("the found box is drawn");
        assert!(
            (frame.rect.center() - canvas.center()).length() < 1.0,
            "the found box is at the middle: {:?} against {:?}",
            frame.rect.center(),
            canvas.center()
        );
        assert_ne!(
            view.camera.expect("drawn").pan,
            before,
            "the premise: find moved the camera"
        );
        let centred = view.camera.expect("drawn").pan;
        let at_tip = Selection::Node(tip);
        drive(Vec::new(), &mut view, &at_tip);
        assert_eq!(
            view.camera.expect("drawn").pan,
            centred,
            "the pick made by find is not re-centred"
        );
        let wrapped = submit("", &mut view, &at_tip);
        assert_eq!(
            wrapped.clicks.select,
            Some(extrude),
            "from the second, back to the first"
        );
        assert!(!view.missed, "a find that matched says nothing");

        view.find = "no box is called this".to_owned();
        let missed = submit("", &mut view, &from);
        assert_eq!(missed.clicks.select, None, "a miss picks nothing");
        let said = |painted: &Painted| painted.landed.iter().any(|l| l.text == NO_MATCH);
        assert!(said(&drive(Vec::new(), &mut view, &from)), "a miss says so");
        type_into("x", &mut view, &from);
        assert!(
            !said(&drive(Vec::new(), &mut view, &from)),
            "an edit clears it"
        );

        view.find.clear();
        let empty = submit("", &mut view, &from);
        assert_eq!(empty.clicks.select, None, "an empty find picks nothing");
        assert!(
            !said(&drive(Vec::new(), &mut view, &from)),
            "an empty find is no miss"
        );
    }

    /// **The pane marks the readers in the document it draws**: the
    /// session's own variable selection marks its reader through the
    /// pane's wiring ([`super::graph_around`]), and while an edit that
    /// deleted the reader has not landed, the graph still draws the
    /// landed document and the mark stays on its reader there.
    ///
    /// *Breaks if* the wiring reads the readers of another variable,
    /// none, or the committed document's rather than the drawn one's.
    #[test]
    fn the_pane_marks_the_readers_in_the_document_it_draws() {
        let (doc, depth, [_, _, _, tip, tip_placed]) = two_branches();
        let mut session = DocSession::inline(doc, pncad::tolerance::witness());
        let landed = session.pump();
        assert!(!landed.is_empty(), "the premise: the run lands");
        let selected = session.perform(SessionOp::Select(Selection::Variable(depth)));
        assert!(selected.refusal.is_none(), "{:?}", selected.refusal);
        let (_, around) = super::graph_around(&session);
        assert_eq!(
            around.readers,
            BTreeSet::from([tip]),
            "the reader is marked"
        );
        assert_eq!(
            around.downstream,
            BTreeSet::from([tip_placed]),
            "and what reads it"
        );

        let outcome = session.perform(SessionOp::DeleteNode { node: tip });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        assert!(
            session.doc().node(tip).is_none(),
            "the premise: the committed document no longer holds the reader"
        );
        let (graph, around) = super::graph_around(&session);
        assert!(
            graph.node_box(tip).is_some(),
            "the premise: the graph still draws the landed document"
        );
        assert_eq!(
            around.readers,
            BTreeSet::from([tip]),
            "the mark is on the reader the graph draws"
        );
    }
}

/// Review of PR 10171: an arrow against the drawing it replaced.
#[cfg(test)]
#[allow(clippy::panic)]
mod review_10171 {
    use super::{Line, arrow_shapes};
    use crate::graph::ArrowClass;
    use crate::seatclass::SeatClass;
    use test_utils::fuzz::Rng;

    /// The line as it was drawn whole, by `epaint`, without its head.
    fn whole(points: &[egui::Pos2], class: ArrowClass, zoom: f32, width: f32) -> Vec<egui::Shape> {
        let stroke = egui::Stroke::new(width, egui::Color32::WHITE);
        match Line::of(class) {
            Line::Solid => vec![egui::Shape::line(points.to_vec(), stroke)],
            Line::Dashed => egui::Shape::dashed_line(points, stroke, 6.0 * zoom, 4.0 * zoom),
            Line::Dotted => egui::Shape::dotted_line(points, stroke.color, 5.0 * zoom, width),
        }
    }

    fn ends(shapes: &[egui::Shape]) -> Vec<[egui::Pos2; 2]> {
        shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::LineSegment { points, .. } => Some(*points),
                egui::Shape::Circle(dot) => Some([dot.center; 2]),
                _ => None,
            })
            .collect()
    }

    /// **Every mark the canvas shows is where it was**, over random
    /// arrows: vertical, horizontal, slanted, bent, a stretch shorter
    /// than a gap, at the pane's zooms, on canvases that cut them. Within
    /// a tenth of a point: `epaint` adds up thousands of dashes in `f32`,
    /// and this counts them, so the two part by a rounding.
    #[test]
    fn review_an_arrow_shows_what_the_whole_line_shows() {
        let mut rng = Rng::from_seed(10_171);
        let mut in_range = |lo: f64, hi: f64| {
            #[allow(clippy::cast_possible_truncation, reason = "a test's coordinate")]
            let at = rng.range(lo, hi) as f32;
            at
        };
        let (mut checked, mut worst) = (0, 0.0_f32);
        for case in 0..800 {
            let zoom = in_range(0.1, 4.0);
            let width = 1.2 * zoom.max(0.5) * if case % 3 == 0 { 1.6 } else { 1.0 };
            let mut at = egui::pos2(in_range(-900.0, 900.0), in_range(-900.0, 900.0));
            let mut points = vec![at];
            for _ in 0..1 + case % 4 {
                let reach = f64::from(case % 7) * 300.0 + 2.0;
                let (x, y) = (in_range(-reach, reach), in_range(-reach, reach));
                at += match case % 5 {
                    0 => egui::vec2(0.0, y),
                    1 => egui::vec2(x, 0.0),
                    2 => egui::vec2(x / 200.0, y / 200.0),
                    _ => egui::vec2(x, y),
                };
                points.push(at);
            }
            let canvas = egui::Rect::from_min_size(
                egui::pos2(in_range(-400.0, 200.0), in_range(-400.0, 200.0)),
                egui::vec2(in_range(1.0, 700.0), in_range(1.0, 500.0)),
            );
            for class in [ArrowClass::Seat(SeatClass::Reference), ArrowClass::Observed] {
                let stroke = egui::Stroke::new(width, egui::Color32::WHITE);
                let drawn = ends(&arrow_shapes(&points, class, stroke, zoom, canvas));
                let was = ends(&whole(&points, class, zoom, width));
                let off = |a: &[egui::Pos2; 2], b: &[egui::Pos2; 2]| {
                    a[0].distance(b[0]).max(a[1].distance(b[1]))
                };
                let nearest = |mark, of: &[[egui::Pos2; 2]]| {
                    of.iter()
                        .map(|o| off(o, mark))
                        .fold(f32::INFINITY, f32::min)
                };
                for mark in &was {
                    let shown = egui::Rect::from_two_pos(mark[0], mark[1]).expand(width);
                    // A sliver a rounding error long shows nothing.
                    let sliver = mark[0] != mark[1] && mark[0].distance(mark[1]) < 0.02;
                    if shown.intersects(canvas) && !sliver {
                        let off = nearest(mark, &drawn);
                        assert!(off < 0.1, "case {case} {class:?}: {mark:?} is off by {off}");
                        worst = worst.max(off);
                        checked += 1;
                    }
                }
                for mark in &drawn {
                    let sliver = mark[0] != mark[1] && mark[0].distance(mark[1]) < 0.02;
                    if !sliver {
                        let off = nearest(mark, &was);
                        assert!(off < 0.1, "case {case} {class:?}: {mark:?} is new, {off}");
                    }
                }
            }
        }
        println!("{checked} marks, the furthest off {worst}");
        assert!(checked > 4_000, "{checked}");
    }

    /// **The dashes stay still on their arrow while the strip pans.**
    #[test]
    fn review_dashes_stay_on_their_arrow_as_the_strip_pans() {
        let path = [
            egui::pos2(40.0, -3_000.0),
            egui::pos2(40.0, 200.0),
            egui::pos2(260.0, 330.0),
            egui::pos2(260.0, 5_000.0),
        ];
        let canvas = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 400.0));
        let stroke = egui::Stroke::new(1.2, egui::Color32::WHITE);
        let class = ArrowClass::Seat(SeatClass::Reference);
        let still = ends(&arrow_shapes(&path, class, stroke, 1.0, canvas));
        for step in 1..200_u8 {
            let pan = egui::vec2(0.37 * f32::from(step), -1.13 * f32::from(step));
            let panned = path.map(|at| at + pan);
            let drawn = ends(&arrow_shapes(&panned, class, stroke, 1.0, canvas));
            for mark in &still {
                let moved = mark.map(|at| at + pan);
                if egui::Rect::from_two_pos(moved[0], moved[1]).intersects(canvas) {
                    let there = drawn
                        .iter()
                        .any(|d| d[0].distance(moved[0]) < 0.01 && d[1].distance(moved[1]) < 0.01);
                    assert!(there, "panned by {pan:?}: {moved:?} moved");
                }
            }
        }
    }
}
