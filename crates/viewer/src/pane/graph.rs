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
//! click on the box is a pick, the one a feature-tree row sends.
//!
//! Around the selection ([`Around`]) the boxes and arrows of its two
//! cones wear the theme's cone marks ([`crate::theme::ConeMarks`]); a
//! selected variable marks the boxes that read it. The [`AROUND`]
//! toggle draws only that neighbourhood, each box where it was. The
//! find field selects the first box after the selection whose name
//! holds what was typed, as a click on it does, and brings it to the
//! middle.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::{RecipeNodeId, VarId};

use crate::app::{ViewerBehavior, chrome, toned};
use crate::frame::Tone;
use crate::graph::{Around, ArrowClass, Cone, GraphBox, LayoutInput, RecipeGraph};
use crate::graph_layout::{Layout, Point, Rect};
use crate::props::Notation;
use crate::session::{Selection, SessionOp};
use crate::theme::Theme;
use crate::tree::{self, RowStatus, TreeRow};

/// What the button that frames the whole graph says.
pub(crate) const FIT: &str = "Fit";

/// What the toggle that draws only the selection's neighbourhood says.
pub(crate) const AROUND: &str = "Around the selection";

/// What the empty find field says.
pub(crate) const FIND_HINT: &str = "Find a node";

/// What the pane says beside a find that matched no box.
pub(crate) const NO_MATCH: &str = "no node matches";

/// How opaque a box nothing uses is drawn.
const UNUSED_OPACITY: f32 = 0.45;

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
    /// Whether the pane draws only around the selection ([`AROUND`]).
    focus: bool,
    /// What the find field holds.
    find: String,
    /// Whether the last find matched no box.
    missed: bool,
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
    /// cones' boxes and arrows alone.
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
            arrows: arrow_cones
                .iter()
                .map(|cone| !only || cone.is_some())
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
    })
}

/// **What a box says it is**: its name, as it is drawn and as the find
/// field matches it.
fn label(row: &TreeRow) -> String {
    let tree::Headline { lead, muted } = tree::headline(&row.spoken, row.which.as_deref());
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
/// or the boxes reading a variable, which `var_readers` answers.
pub(crate) fn around(
    graph: &RecipeGraph,
    selection: &Selection,
    var_readers: impl FnOnce(VarId) -> Vec<RecipeNodeId>,
) -> Around {
    match selection {
        Selection::Variable(var) => graph.around_readers(var_readers(*var)),
        _ => selection
            .node()
            .map_or_else(Around::default, |id| graph.around_node(id)),
    }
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
    /// A box clicked: the pick a feature-tree row's click is, which an
    /// open tool takes.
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
/// outside the pane — a viewport pick, a tree row, a link — centres its
/// node's box; one made by a click in the pane leaves the box under the
/// pointer, and one made by the find field centres its box at once.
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
        focus,
        find,
        missed,
    } = view;
    let (refit, submitted) = ui
        .horizontal(|ui| {
            ui.label(match graph.boxes().len() {
                1 => "1 node".to_owned(),
                n => format!("{n} nodes"),
            });
            let fit = ui.button(FIT).clicked();
            let toggled = ui.toggle_value(&mut *focus, AROUND).changed();
            let field = ui.add(
                egui::TextEdit::singleline(&mut *find)
                    .hint_text(FIND_HINT)
                    .desired_width(140.0),
            );
            let submitted = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if *missed {
                ui.weak(NO_MATCH);
            }
            (fit || toggled, submitted)
        })
        .inner;
    let input = graph.layout_input();
    if laid.as_ref().is_some_and(|(held, _)| *held != input) {
        *laid = None;
    }
    let (input, layout) = laid.get_or_insert_with(|| {
        let layout = input.layout();
        (input, layout)
    });
    let shown = Shown::of(graph, input, around, *focus);
    let (canvas, response) =
        ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
    let mut cam = match *camera {
        Some(cam) if !refit => cam,
        _ => Camera::fit(layout, &shown, canvas.size()),
    };
    let selected = selection.node();
    let position = |id: RecipeNodeId| graph.boxes().iter().position(|held| held.id() == id);
    let centre_of = |id: RecipeNodeId| {
        position(id)
            .and_then(|at| layout.boxes.get(at))
            .map(|rect| (vec(rect.min) + vec(rect.max)) / 2.0)
    };
    let outside = saw
        .as_ref()
        .is_some_and(|(drawn, asked)| drawn != selection && asked.as_ref() != Some(selection));
    if let Some(at) = selected.filter(|_| outside).and_then(centre_of) {
        cam = cam.centred_on(at, canvas.size());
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
            painter.extend(arrow_shapes(&points, arrow.class(), stroke, cam.zoom));
        }
    }

    let mut clicks = GraphClicks::default();
    for (at, (held, laid_at)) in graph.boxes().iter().zip(&layout.boxes).enumerate() {
        let rect = cam.rect(canvas.min, *laid_at);
        if !shown.boxes[at] || !canvas.intersects(rect) {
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
        clicks.followed = clicks.followed.or(drawn.followed.then_some(held.id()));
    }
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
    let id = ui.id().with(("graph box", row.id));
    let response = ui.interact(rect, id, egui::Sense::click());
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
    painter.galley(
        egui::pos2(x, first),
        galley(egui::RichText::new(label(row)), right - x),
        visuals.text_color(),
    );

    let mut badges = String::new();
    if let Some(badge) = crate::pane::features::placed_badge(row.placements.len()) {
        badges.push_str(badge.trim_start());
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
    /// wearing the feature tree's row for its node ([`draw_graph`]),
    /// and the ops its clicks name.
    pub(crate) fn graph_ui(&mut self, ui: &mut egui::Ui) {
        let graph = self.session.recipe_graph();
        let around = around(&graph, self.session.selection(), |var| {
            self.session.doc().var_readers(var)
        });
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
        BodyRead, Dimension, DocEdit, Formula, FreeVar, Node, Operand, RecipeNodeId, VarDecl,
        VarId, VarName,
    };

    use super::{
        BEHIND_GLYPH, FIND_HINT, GraphClicks, GraphView, Line, NO_MATCH, UNUSED_OPACITY,
        arrow_shapes, cone_colour, draw_graph, label, status_glyph,
    };
    use crate::graph::{ArrowClass, Cone, KIND_GLYPHS, RecipeGraph};
    use crate::pane::headless::{Landed, landed_after, ops_after_clicking_at};
    use crate::parts::PartFiles;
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
                &super::around(graph, selection, |_| Vec::new()),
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
                &super::around(graph, selection, |_| Vec::new()),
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
    /// box hovered. The pick is what a feature-tree row's click hands
    /// the frame (`SessionOp::Select`), the link what every pointer and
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
                &super::around(&graph, &Selection::None, |_| Vec::new()),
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
                &super::around(&graph, &Selection::None, |_| Vec::new()),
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
                    &super::around(&graph, selection, |_| Vec::new()),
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
                    &super::around(&graph, &Selection::None, |_| Vec::new()),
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

    /// **The plate with a second branch**: the profile, the plate's
    /// extrude and its placement, and a second extrude of the profile
    /// whose depth reads a variable, placed in turn. The graph, the
    /// document, the variable and the five boxes in that order.
    fn branched() -> (
        RecipeGraph,
        pncad::document::Doc<pncad::document::ProfileProgram>,
        VarId,
        [RecipeNodeId; 5],
    ) {
        let tol = pncad::tolerance::witness();
        let (doc, _) = crate::scene::plate_with_hole(tol).expect("the startup document");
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
        let graph = RecipeGraph::of(&doc, None, &PartFiles::Unscanned);
        (
            graph,
            doc,
            depth,
            [profile, extrude, placed, tip, tip_placed],
        )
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
        readers: &[RecipeNodeId],
    ) -> Painted {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let around = super::around(graph, selection, |_| readers.to_vec());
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
        let (graph, doc, depth, [profile, extrude, placed, tip, tip_placed]) = branched();
        let readers = doc.var_readers(depth);
        assert_eq!(
            readers,
            vec![tip],
            "the premise: only the second extrude reads it"
        );
        let mut selections: Vec<(
            Selection,
            BTreeSet<RecipeNodeId>,
            BTreeSet<RecipeNodeId>,
            BTreeSet<RecipeNodeId>,
            Option<RecipeNodeId>,
        )> = [profile, extrude, placed, tip, tip_placed]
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
        for (selection, up, down, read, centre) in selections {
            let ctx = egui::Context::default();
            let drawn = painted_on(
                &ctx,
                Vec::new(),
                &graph,
                &mut GraphView::default(),
                &selection,
                &readers,
            );
            assert_eq!(
                drawn.named(&graph).len(),
                5,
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

    /// **Around the selection draws its neighbourhood and hides exactly
    /// the rest**: with the toggle on, the names drawn are the centre's
    /// and its cones' (a variable's readers and theirs) and the heads
    /// drawn are those of the arrows within the cones, every one in a
    /// cone's colour; with it off, everything. With nothing selected the
    /// toggle hides nothing.
    ///
    /// *Breaks if* the toggle hides a box of a cone, keeps a box or an
    /// arrow outside them, or blanks the pane when nothing anchors it.
    #[test]
    fn around_the_selection_hides_exactly_the_rest() {
        let (graph, doc, depth, [_, extrude, _, tip, _]) = branched();
        let readers = doc.var_readers(depth);
        let all: BTreeSet<RecipeNodeId> = graph.boxes().iter().map(|held| held.id()).collect();
        for (selection, kept) in [
            (
                Selection::Node(extrude),
                graph
                    .upstream_cone(extrude)
                    .into_iter()
                    .chain(graph.downstream_cone(extrude))
                    .chain([extrude])
                    .collect::<BTreeSet<_>>(),
            ),
            (
                Selection::Variable(depth),
                graph
                    .downstream_cone(tip)
                    .into_iter()
                    .chain([tip])
                    .collect(),
            ),
            (Selection::None, all.clone()),
        ] {
            assert!(
                selection == Selection::None || kept != all,
                "the premise: {selection:?} leaves boxes out"
            );
            let around = super::around(&graph, &selection, |_| readers.clone());
            let within = graph
                .arrows()
                .filter(|a| around.cone_of_arrow(a).is_some())
                .count();
            for focus in [true, false] {
                let ctx = egui::Context::default();
                let mut view = GraphView {
                    focus,
                    ..GraphView::default()
                };
                let drawn = painted_on(&ctx, Vec::new(), &graph, &mut view, &selection, &readers);
                let heads = drawn.heads(&graph);
                if focus && selection != Selection::None {
                    assert_eq!(drawn.named(&graph), kept, "{selection:?}: the boxes kept");
                    assert_eq!(heads.len(), within, "{selection:?}: the arrows kept");
                    assert!(
                        heads.iter().all(|(fill, on)| {
                            on.is_some_and(|id| kept.contains(&id))
                                && [Cone::Upstream, Cone::Downstream]
                                    .into_iter()
                                    .any(|cone| wears(*fill, cone))
                        }),
                        "{selection:?}: every arrow kept is in a cone: {heads:?}"
                    );
                } else {
                    assert_eq!(
                        drawn.named(&graph),
                        all,
                        "{selection:?}, focus {focus}: every box"
                    );
                    assert_eq!(
                        heads.len(),
                        graph.arrows().count(),
                        "{selection:?}, focus {focus}: every arrow"
                    );
                }
            }
        }
    }

    /// **Find selects and centres**: the find field, given a box's name
    /// and Enter, answers that box as the pane's pick (the
    /// `SessionOp::Select` a box click sends) and draws it at the
    /// canvas's middle on that frame; the next frame, with the box
    /// selected, moves nothing. A name no box has selects nothing and
    /// says so.
    ///
    /// *Breaks if* find matches the wrong box, sends no pick, leaves
    /// the camera, or a miss selects something.
    #[test]
    fn find_selects_and_centres() {
        let (graph, _, _, ids) = branched();
        let labels: Vec<String> = ids
            .iter()
            .map(|&id| label(&graph.node_box(id).expect("a box").row).to_lowercase())
            .collect();
        let target = ids
            .iter()
            .zip(&labels)
            .rev()
            .find(|(_, own)| {
                labels
                    .iter()
                    .filter(|other| other.contains(own.as_str()))
                    .count()
                    == 1
            })
            .map(|(&id, own)| (id, own.clone()));
        let (target, query) = target.expect("the premise: some box's name is in no other's");

        let ctx = egui::Context::default();
        let mut view = GraphView::default();
        let first = painted_on(&ctx, Vec::new(), &graph, &mut view, &Selection::None, &[]);
        let field = crate::pane::headless::find(&first.landed, FIND_HINT)
            .allocated
            .center();
        let press = |pressed| egui::Event::PointerButton {
            pos: field,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };
        let drive = |events: Vec<egui::Event>, view: &mut GraphView, selection: &Selection| {
            painted_on(&ctx, events, &graph, view, selection, &[])
        };
        drive(
            vec![egui::Event::PointerMoved(field)],
            &mut view,
            &Selection::None,
        );
        drive(vec![press(true), press(false)], &mut view, &Selection::None);
        drive(
            vec![egui::Event::Text(query.to_uppercase())],
            &mut view,
            &Selection::None,
        );
        let before = view.camera.expect("drawn").pan;
        let found = drive(vec![enter.clone()], &mut view, &Selection::None);
        assert_eq!(found.clicks.select, Some(target), "find picks {query:?}");
        assert!(
            found.clicks.followed.is_none(),
            "a pick, not a link followed"
        );
        let ground = ctx.global_style().visuals.extreme_bg_color;
        let canvas = found
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect) if rect.fill == ground => Some(rect.rect),
                _ => None,
            })
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("the canvas is painted");
        let (_, frame) = found
            .frames(&graph)
            .into_iter()
            .find(|(id, _)| *id == target)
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
        drive(Vec::new(), &mut view, &Selection::Node(target));
        assert_eq!(
            view.camera.expect("drawn").pan,
            centred,
            "the pick made by find is not re-centred"
        );
        assert!(!view.missed, "a find that matched says nothing");

        view.find = "no box is called this".to_owned();
        drive(
            vec![egui::Event::PointerMoved(field)],
            &mut view,
            &Selection::Node(target),
        );
        drive(
            vec![press(true), press(false)],
            &mut view,
            &Selection::Node(target),
        );
        let missed = drive(vec![enter], &mut view, &Selection::Node(target));
        assert_eq!(missed.clicks.select, None, "a miss picks nothing");
        let said = drive(Vec::new(), &mut view, &Selection::Node(target));
        assert!(
            said.landed.iter().any(|l| l.text == NO_MATCH),
            "a miss says so"
        );
    }
}
