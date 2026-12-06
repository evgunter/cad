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
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::RecipeNodeId;

use crate::app::{GLYPH_WORLD, ViewerBehavior, chrome, toned};
use crate::frame::Tone;
use crate::graph::{ArrowClass, GraphBox, LayoutInput, RecipeGraph};
use crate::graph_layout::{Layout, Point, Rect};
use crate::props::Notation;
use crate::session::{Selection, SessionOp};
use crate::theme::Theme;
use crate::tree::{self, RowStatus, TreeRow};

/// What the button that frames the whole graph says.
pub(crate) const FIT: &str = "Fit";

/// The closest and furthest the pane zooms; a fit never zooms past 1.
const ZOOM: (f32, f32) = (0.1, 4.0);

/// The margin a fit leaves around the graph, in points.
const FIT_MARGIN: f32 = 16.0;

/// A box's inner margin and the text size at zoom 1, in layout units.
const PAD: f32 = 6.0;
/// The text size at zoom 1.
const TEXT: f32 = 13.0;
/// Where a box's second line starts below its first, in layout units.
const LINE: f32 = 18.0;

/// **What the pane holds between frames**: where it looks, the layout
/// it last drew, and the selection it last drew.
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
    /// The canvas size the camera was fitted to, while nothing has
    /// moved it since: a canvas the stack resized is fitted again, and
    /// a camera a drag, a zoom or a centring moved is kept.
    fitted_for: Option<egui::Vec2>,
}

/// **Where the pane looks**: the screen offset of the layout's origin
/// from the canvas's corner, and points per layout unit.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Camera {
    pan: egui::Vec2,
    zoom: f32,
}

impl Camera {
    /// **The whole layout in `canvas`**, centred, at zoom 1 or below.
    fn fit(layout: &Layout, canvas: egui::Vec2) -> Self {
        let Some((min, max)) = extent(layout) else {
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

    /// The camera with `at`, a point of the layout, at the canvas's
    /// centre.
    fn centred_on(self, at: egui::Vec2, canvas: egui::Vec2) -> Self {
        Self {
            pan: canvas / 2.0 - at * self.zoom,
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

/// The corners of what `layout` draws, its boxes and its arrows; `None`
/// when it draws nothing.
fn extent(layout: &Layout) -> Option<(egui::Vec2, egui::Vec2)> {
    let points = layout
        .boxes
        .iter()
        .flat_map(|rect| [rect.min, rect.max])
        .chain(layout.paths.iter().flatten().copied())
        .map(vec);
    points.fold(None, |held, at| match held {
        None => Some((at, at)),
        Some((min, max)) => Some((min.min(at), max.max(at))),
    })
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

/// **An arrow along `points`, drawn**: its line in the style its class
/// reads in ([`Line::of`]), and a head at the reader's end.
pub(crate) fn arrow_shapes(
    points: &[egui::Pos2],
    class: ArrowClass,
    stroke: egui::Stroke,
    zoom: f32,
) -> Vec<egui::Shape> {
    let mut shapes = match Line::of(class) {
        Line::Solid => vec![egui::Shape::line(points.to_vec(), stroke)],
        Line::Dashed => egui::Shape::dashed_line(points, stroke, 6.0 * zoom, 4.0 * zoom),
        Line::Dotted => egui::Shape::dotted_line(points, stroke.color, 5.0 * zoom, stroke.width),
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

/// **A status indicator's glyph**: filled for a node with a value,
/// crossed for one whose own operation failed, half filled for one
/// poisoned upstream, hollow for one never run. The shape says which;
/// the row's tone says how loud (G5), and the words are the node's
/// status's.
pub(crate) fn status_glyph(status: &RowStatus) -> &'static str {
    match status {
        RowStatus::Ok => "⏺",
        RowStatus::Failed { .. } => "⊗",
        RowStatus::Poisoned { .. } => "◑",
        RowStatus::Unevaluated => "○",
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
/// of the value is empty. `None` on a node whose status says why it
/// has no value, which the indicator shows.
fn readout(row: &TreeRow, theme: &Theme, notation: Notation) -> Option<egui::RichText> {
    if !matches!(row.status, RowStatus::Ok) {
        return None;
    }
    let readout = row.readout.as_ref()?;
    Some(crate::pane::status::readout_said(
        readout,
        row.tone(),
        theme,
        notation,
    ))
}

/// What a click in the graph asked for, and where the pointer is.
#[derive(Debug, Default)]
pub(crate) struct GraphClicks {
    /// The height, in points, the pane draws the whole graph in at
    /// zoom 1: its header, the layout and the fit's margins. The app
    /// sizes the graph's tile from it.
    pub(crate) wanted: f32,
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
/// The first frame fits the whole graph, as [`FIT`] does; after that a
/// drag pans and the wheel zooms about the pointer, at the viewport's
/// rate per notch (`zoom_rate_per_notch`, [`crate::input::InputMap`]). A selection made
/// outside the pane — a viewport pick, a link — centres its
/// node's box; one made by a click in the pane leaves the box under the
/// pointer.
pub(crate) fn draw_graph(
    ui: &mut egui::Ui,
    graph: &RecipeGraph,
    view: &mut GraphView,
    selection: &Selection,
    theme: &Theme,
    notation: Notation,
    zoom_rate_per_notch: f64,
) -> GraphClicks {
    let top = ui.cursor().top();
    let refit = ui
        .horizontal(|ui| {
            ui.label(match graph.boxes().len() {
                1 => "1 node".to_owned(),
                n => format!("{n} nodes"),
            });
            ui.button(FIT).clicked()
        })
        .inner;
    let GraphView {
        camera,
        laid,
        saw,
        fitted_for,
    } = view;
    let input = graph.layout_input();
    if laid.as_ref().is_some_and(|(held, _)| *held != input) {
        *laid = None;
    }
    let (input, layout) = laid.get_or_insert_with(|| {
        let layout = input.layout();
        (input, layout)
    });
    let (canvas, response) =
        ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
    let resized = fitted_for.is_some_and(|size| size != canvas.size());
    let mut cam = match *camera {
        Some(cam) if !refit && !resized => cam,
        _ => {
            *fitted_for = Some(canvas.size());
            Camera::fit(layout, canvas.size())
        }
    };
    let fitted = cam;
    let selected = selection.node();
    let position = |id: RecipeNodeId| graph.boxes().iter().position(|held| held.id() == id);
    let outside = saw
        .as_ref()
        .is_some_and(|(drawn, asked)| drawn != selection && asked.as_ref() != Some(selection));
    if let Some(rect) = selected
        .filter(|_| outside)
        .and_then(position)
        .and_then(|at| layout.boxes.get(at))
    {
        cam = cam.centred_on((vec(rect.min) + vec(rect.max)) / 2.0, canvas.size());
    }
    if response.dragged() {
        cam.pan += response.drag_delta();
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
        let factor = pinch * libm::exp(notches * zoom_rate_per_notch) as f32;
        if factor != 1.0 {
            cam = cam.zoomed(factor, pointer - canvas.min);
        }
    }
    if cam != fitted {
        *fitted_for = None;
    }
    *camera = Some(cam);

    let painter = ui.painter_at(canvas);
    let visuals = ui.visuals().clone();
    painter.rect_filled(canvas, 0.0, visuals.extreme_bg_color);
    let stroke = egui::Stroke::new(1.2 * cam.zoom.max(0.5), visuals.weak_text_color());
    for (arrow, path) in input.drawn.iter().zip(&layout.paths) {
        let points: Vec<egui::Pos2> = path.iter().map(|&at| cam.screen(canvas.min, at)).collect();
        painter.extend(arrow_shapes(&points, arrow.class(), stroke, cam.zoom));
    }

    let drawn_at_one = extent(layout).map_or(0.0, |(min, max)| max.y - min.y);
    let mut clicks = GraphClicks {
        wanted: canvas.min.y - top + drawn_at_one + 2.0 * FIT_MARGIN,
        ..GraphClicks::default()
    };
    for (held, at) in graph.boxes().iter().zip(&layout.boxes) {
        let rect = cam.rect(canvas.min, *at);
        if !canvas.intersects(rect) {
            continue;
        }
        let drawn = draw_box(
            ui,
            &painter,
            held,
            rect,
            cam.zoom,
            selected == Some(held.id()),
            theme,
            notation,
        );
        if drawn.hovered {
            clicks.hovered = Some(held.id());
        }
        clicks.select = clicks.select.or(drawn.clicked.then_some(held.id()));
        clicks.followed = clicks.followed.or(drawn.followed.then_some(held.id()));
    }
    let asked = clicks.select.or(clicks.followed).map(Selection::Node);
    *saw = Some((selection.clone(), asked));
    clicks
}

/// What one box's pointer did.
struct BoxDrawn {
    clicked: bool,
    followed: bool,
    hovered: bool,
}

/// **One box, drawn at `rect`**: frame, indicator, glyph and name on
/// its first line, readout and badges on its second, each elided to the
/// box; dimmed when nothing uses the node.
#[allow(clippy::too_many_arguments)]
fn draw_box(
    ui: &egui::Ui,
    painter: &egui::Painter,
    held: &GraphBox,
    rect: egui::Rect,
    zoom: f32,
    selected: bool,
    theme: &Theme,
    notation: Notation,
) -> BoxDrawn {
    let row = &held.row;
    let id = ui.id().with(("graph box", row.id));
    let response = ui.interact(rect, id, egui::Sense::click());
    let mut painter = painter.clone();
    if held.unused {
        painter.multiply_opacity(0.45);
    }
    let visuals = ui.visuals();
    let border = if selected {
        egui::Stroke::new(2.0, chrome(theme.selected.tint))
    } else if response.hovered() {
        egui::Stroke::new(1.5, chrome(theme.hovered.tint))
    } else {
        visuals.widgets.noninteractive.bg_stroke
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

    let indicator = galley(
        toned(status_glyph(&row.status), theme, row.tone()),
        f32::INFINITY,
    );
    let indicator_at = egui::pos2(rect.left() + pad, first);
    let indicator_rect = egui::Rect::from_min_size(indicator_at, indicator.size());
    painter.galley(indicator_at, indicator, visuals.text_color());
    let mut x = indicator_rect.right() + 4.0 * zoom;
    let glyph = galley(egui::RichText::new(held.glyph).weak(), f32::INFINITY);
    let glyph_width = glyph.size().x;
    painter.galley(egui::pos2(x, first), glyph, visuals.text_color());
    x += glyph_width + 4.0 * zoom;
    let tree::Headline { lead, muted } = tree::headline(&row.spoken, row.which.as_deref());
    let name = match muted {
        Some(muted) => format!("{lead} {muted}"),
        None => lead,
    };
    painter.galley(
        egui::pos2(x, first),
        galley(egui::RichText::new(name), right - x),
        visuals.text_color(),
    );

    let mut badges = String::new();
    if let Some(badge) = placed_badge(row.placements.len()) {
        badges.push_str(&badge);
    }
    let behind = row.standing.and_then(crate::parts::Standing::badge);
    if behind.is_some() {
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

    let status = ui.interact(
        indicator_rect.expand(2.0 * zoom),
        id.with("status"),
        egui::Sense::click(),
    );
    let response = match behind {
        Some(words) => response.on_hover_text(words),
        None => response,
    };
    BoxDrawn {
        clicked: response.clicked(),
        followed: status.clicked(),
        hovered: response.hovered() || status.hovered(),
    }
}

impl ViewerBehavior<'_> {
    /// The Recipe graph pane: the shown document's graph
    /// ([`crate::session::DocSession::recipe_graph`]), each box
    /// wearing its node's row ([`draw_graph`]),
    /// and the ops its clicks name.
    /// Answers the height the graph wants ([`GraphClicks::wanted`]).
    pub(crate) fn graph_ui(&mut self, ui: &mut egui::Ui) -> f32 {
        let graph = self.session.recipe_graph();
        let clicks = draw_graph(
            ui,
            &graph,
            self.graph,
            self.session.selection(),
            &self.theme,
            *self.notation,
            self.input.zoom_rate_per_notch,
        );
        if clicks.hovered.is_some() {
            *self.row_hovered = clicks.hovered;
        }
        if let Some(to) = clicks.select {
            self.ops.push(SessionOp::Select(Selection::Node(to)));
        }
        if let Some(to) = clicks.followed {
            self.ops.push(SessionOp::Follow(Selection::Node(to)));
        }
        clicks.wanted
    }
}

/// **The graph, driven** — `crate::pane::headless` carries the harness.
#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use eframe::egui;
    use pncad::document::RecipeNodeId;

    use super::{
        BEHIND_GLYPH, GraphClicks, GraphView, Line, arrow_shapes, draw_graph, status_glyph,
    };
    use crate::graph::{ArrowClass, KIND_GLYPHS, RecipeGraph};
    use crate::pane::headless::{Landed, landed_after, ops_after_clicking_at};
    use crate::props::Notation;
    use crate::seatclass::SeatClass;
    use crate::session::Selection;
    use crate::theme::Theme;
    use crate::tree::{self, RowStatus, TreeRow};

    /// The viewport's wheel rate, which the graph zooms at.
    const RATE: f64 = crate::input::InputMap::DEFAULT.zoom_rate_per_notch;

    /// A failure's words, of the shape a refusal has.
    const FAILURE: &str = "the offset is 0.30000000000000004 mm, which the solver refused";

    /// The startup plate's graph, unevaluated: a profile, the extrude
    /// built from it, the placement copying that.
    fn plate() -> RecipeGraph {
        let (doc, _) = crate::scene::plate_with_hole(pncad::tolerance::witness())
            .expect("the startup document");
        RecipeGraph::of(&doc, None, &crate::parts::PartFiles::Unscanned)
    }

    /// A failed status, its words [`FAILURE`].
    fn failed() -> RowStatus {
        RowStatus::Failed {
            message: FAILURE.into(),
            carried: Vec::new(),
            site: Vec::new(),
        }
    }

    /// One frame of the graph on `ctx`, fed `events`: what it answered
    /// and what it painted.
    fn frame_on(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        graph: &RecipeGraph,
        view: &mut GraphView,
        selection: &Selection,
    ) -> (GraphClicks, Vec<Landed>) {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut clicks = GraphClicks::default();
        let mut output = ctx.run_ui(input, |ui| {
            clicks = draw_graph(
                ui,
                graph,
                view,
                selection,
                &Theme::DEFAULT,
                Notation::DEFAULT,
                RATE,
            );
        });
        let landed = crate::pane::headless::landed_in(&output.shapes);
        output.textures_delta.clear();
        (clicks, landed)
    }

    /// The name a box draws for its row.
    fn name(row: &TreeRow) -> String {
        tree::headline(&row.spoken, row.which.as_deref()).lead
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

    /// **Every glyph the graph draws is in egui's bundled fonts**, the
    /// rule beside `crate::app::GLYPH_REMOVE`: a glyph in none of them
    /// is drawn as the missing-glyph box, and nothing reports it.
    #[test]
    fn every_glyph_the_graph_draws_is_in_the_bundled_fonts() {
        let statuses = [
            status_glyph(&RowStatus::Ok),
            status_glyph(&failed()),
            status_glyph(&RowStatus::Unevaluated),
            status_glyph(&RowStatus::Poisoned {
                through: RecipeNodeId::new(0, 1),
                message: None,
            }),
        ];
        let glyphs: Vec<&str> = KIND_GLYPHS
            .into_iter()
            .chain(statuses)
            .chain([BEHIND_GLYPH, crate::app::GLYPH_WORLD])
            .collect();
        let mut missing = Vec::new();
        landed_after(1, |ui| {
            let font = egui::TextStyle::Body.resolve(ui.style());
            missing = glyphs
                .iter()
                .filter(|glyph| !ui.fonts_mut(|fonts| fonts.has_glyphs(&font, glyph)))
                .copied()
                .collect();
        });
        assert!(missing.is_empty(), "no font holds {missing:?}");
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
            let shapes = arrow_shapes(&points, class, stroke, 1.0);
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
            message: FAILURE.into(),
            carried: Vec::new(),
            site: Vec::new(),
        };
        let through = failed.id;
        let poisoned = rows.next().expect("the extrude");
        poisoned.status = RowStatus::Poisoned {
            through,
            message: Some(tree::downstream_wording(&crate::test_support::spoken(
                through,
                Some("Profile"),
            ))),
        };
        drop(rows);
        let drawn = painted(&graph, 2, &Selection::None);
        for held in graph.boxes() {
            at(&drawn, &name(&held.row));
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
    /// Red if the box drops `TreeRow::which` (two instances of two parts
    /// would read alike) or the badge stops counting its placements.
    #[test]
    fn a_box_says_which_part_it_is_and_counts_its_placements() {
        let mut graph = plate();
        let mut rows = graph.rows_mut();
        let profile = rows.next().expect("the profile");
        profile.placements = Vec::new();
        let instance = rows.next().expect("the extrude");
        instance.spoken = crate::test_support::spoken(instance.id, Some("InstantiatePart"));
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
            let named = format!(
                "InstantiatePart {} — bracket.pncad",
                test_utils::refusal::tag(graph.boxes()[1].id().0.digest())
            );
            assert!(said.contains(&named.as_str()), "{named:?} among {said:?}");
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
        let label = at(&drawn, &name(extrude));
        let mut view = GraphView::default();
        let ops = ops_after_clicking_at(label, |ui| {
            named(draw_graph(
                ui,
                &graph,
                &mut view,
                &Selection::None,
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
            .filter(|l| l.text == status_glyph(&extrude.status))
            .map(|l| l.allocated.center())
            .find(|centre| (centre.y - label.y).abs() < 4.0)
            .expect("the extrude's indicator is on its name's line");
        let mut view = GraphView::default();
        let ops = ops_after_clicking_at(indicator, |ui| {
            named(draw_graph(
                ui,
                &graph,
                &mut view,
                &Selection::None,
                &Theme::DEFAULT,
                Notation::DEFAULT,
                RATE,
            ))
        });
        assert!(ops.contains(&("follow", extrude.id)), "{ops:?}");
        assert!(!ops.iter().any(|(what, _)| *what == "select"), "{ops:?}");
    }

    /// **A selection made elsewhere brings its box to the middle**, and
    /// the same selection drawn again leaves the pane where it is.
    #[test]
    fn a_selection_made_elsewhere_centres_its_box() {
        let graph = plate();
        let profile = &graph.boxes()[0].row;
        let mut view = GraphView::default();
        let mut selection = Selection::None;
        let mut canvas = egui::Rect::NOTHING;
        let mut frame = |selection: &Selection, view: &mut GraphView| {
            landed_after(1, |ui| {
                draw_graph(
                    ui,
                    &graph,
                    view,
                    selection,
                    &Theme::DEFAULT,
                    Notation::DEFAULT,
                    RATE,
                );
                canvas = ui.min_rect();
            })
        };
        let fitted = at(&frame(&selection, &mut view), &name(profile));
        selection = Selection::Node(profile.id);
        let followed = at(&frame(&selection, &mut view), &name(profile));
        let still = at(&frame(&selection, &mut view), &name(profile));
        let middle = canvas.center();
        assert!(
            (fitted.y - middle.y).abs() > 20.0,
            "the premise: the fitted profile is off the middle ({fitted:?} against {middle:?})"
        );
        assert!(
            (followed.y - middle.y).abs() < (fitted.y - middle.y).abs(),
            "the selected box moved toward the middle ({fitted:?} to {followed:?}, middle {middle:?})"
        );
        assert_eq!(followed, still, "a selection drawn twice moves nothing");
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
        frame_on(&ctx, Vec::new(), &graph, &mut view, &Selection::None);
        let selection = Selection::Node(profile);
        frame_on(&ctx, Vec::new(), &graph, &mut view, &selection);
        let camera = view.camera.as_mut().expect("drawn");
        camera.pan += egui::vec2(40.0, 25.0);
        let panned = camera.pan;
        frame_on(&ctx, Vec::new(), &graph, &mut view, &selection);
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
        let (_, laid) = frame_on(&ctx, Vec::new(), &graph, &mut view, &Selection::None);
        let label = at(&laid, &name(profile));
        let press = |pressed| egui::Event::PointerButton {
            pos: label,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        frame_on(
            &ctx,
            vec![egui::Event::PointerMoved(label)],
            &graph,
            &mut view,
            &Selection::None,
        );
        let (clicks, _) = frame_on(
            &ctx,
            vec![press(true), press(false)],
            &graph,
            &mut view,
            &Selection::None,
        );
        assert_eq!(clicks.select, Some(profile.id), "the click picks the box");
        let before = view.camera.expect("drawn").pan;
        let (_, after) = frame_on(
            &ctx,
            Vec::new(),
            &graph,
            &mut view,
            &Selection::Node(profile.id),
        );
        assert_eq!(view.camera.expect("drawn").pan, before, "nothing pans");
        assert_eq!(at(&after, &name(profile)), label, "the box stays put");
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
                ink(status_glyph(&failed())),
                Some(voices.actionable),
                "{}: the failed indicator is actionable",
                theme.name
            );
            assert_eq!(
                ink(status_glyph(&RowStatus::Ok)),
                Some(voices.weak),
                "{}: the healthy indicator is weak",
                theme.name
            );
        }
    }
}
