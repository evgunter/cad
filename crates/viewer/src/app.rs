//! The eframe application: docked chrome around the wgpu viewport,
//! with the document panels beside it.
//!
//! # What this module is allowed to contain
//!
//! Toolkit adaptation, and nothing else. It turns egui pointer state
//! into [`ViewportEvent`](crate::input::ViewportEvent)s and into
//! [`SessionOp`]s, hands both to the renderer-free half of this crate,
//! and paints what comes back. Every decision it takes is a call into
//! that half, which is what makes the navigation and the editing
//! testable without a window (G1) — and what makes the seam reading in
//! the PR body a statement about egui rather than about our code.
//!
//! What the panels OFFER is not toolkit adaptation and is not here:
//! the authoring vocabularies are [`crate::forms`], the in-flight form
//! state is [`crate::drafts`], the free helpers over `egui::Ui` are
//! [`crate::widgets`], and the pane bodies are [`crate::pane`]
//! (`crates/viewer/README.md`, Module boundaries). What stays is
//! [`ViewerApp`], [`ViewerBehavior`], the frame loop and the entry
//! points.
//!
//! # Panes name operations; the application performs them
//!
//! A pane never mutates the session. It reads the session as a value
//! and pushes [`SessionOp`]s into a queue, which the application
//! drains after the layout has been walked. That is the toolkit-side
//! shape of `handle(event, ui_state) → (ui_state′, edits, overlay)`,
//! and it is also what makes the borrows work out: the layout needs a
//! shared view of everything and a mutable hold on nothing.
//!
//! # OQ-b: the docking crate is `egui_tiles`
//!
//! The layout is a `Tree<Pane>` the application **owns**: panes are
//! our enum, the tree is our field, and rendering is a `Behavior` impl
//! that reads it — the same discipline the rest of this crate runs on,
//! one level up.
//!
//! # Evaluation is not on this thread
//!
//! The application drives [`DocSession`] over a
//! [`crate::evalseam::ThreadEvaluator`]: edits submit
//! a document and the frame loop polls for results. The busy indicator
//! and the Cancel button are the two things that makes visible. What
//! this module knows about threads is one constructor call; everything
//! else is the seam's vocabulary, which the wasm build satisfies with
//! no thread at all.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use std::collections::BTreeSet;
use std::sync::Arc;

use editor_core::appearance::Rgba8;
use eframe::egui;
use egui_tiles::{ContainerKind, EditAction, Tile, TileId, Tiles, Tree, UiResponse};
use pncad::geom_core::Tol;

use crate::camera::{Camera, CameraError};
use crate::display::DisplayView;
use crate::drafts::{Drafts, ProfileDoors};
use crate::evalseam::FitService;
#[cfg(not(target_family = "wasm"))]
use crate::evalseam::ThreadEvaluator;
use crate::frame::{self, RankedVerdict, StartupNotice};
use crate::gpu::{DEPTH_BITS, ViewportRenderer};
use crate::idpass::{IdChannel, IdQueryLog};
use crate::input::InputMap;
use crate::marks;
use crate::parts::PartChooser;
use crate::pickcache::{self, IndexSeam, PickCache};
use crate::pickindex::{EdgeNamesRefused, PickIndex, PictureKey};
use crate::platform;
use crate::prefs::{self, Prefs, PrefsStore};
use crate::scene::{self, DisplayTolerance, SceneError, SceneMesh};
use crate::session::{Backing, DocSession, Refusal, SessionOp, Step};
use crate::sketch::{self, PreviewError, ProfilePreview};
use crate::theme::{Polarity, Theme};
use crate::tools::Tools;

// The one re-export this module carries: `tests/panel_display.rs`
// reaches the field-writing value by the `viewer::app::FieldWriting`
// path to assert the unit/tick pair on it.
pub use crate::forms::FieldWriting;

#[cfg(all(any(test, feature = "test-support"), not(target_family = "wasm")))]
#[doc(hidden)]
pub mod drive;

/// Where this build keeps preferences.
///
/// One `cfg` alias rather than a trait object: there is exactly one
/// store per target, chosen at compile time, and a `Box<dyn>` would
/// buy a choice nothing makes. The browser's arm is [`prefs::Absent`]
/// until a `web_sys::Storage` store is written.
///
/// **The `cfg` decides which store answers, never whether it can keep
/// anything.** Both arms can answer [`prefs::PrefsStore::unusable`]
/// with `Some`: `Absent` always does, and the native `FileStore` does
/// in an environment that names no config directory, which is
/// [`platform::prefs_path`]'s `None`. So everything the chrome does about
/// a store that keeps nothing keys on that read and not on the target
/// — which is what makes the browser and a desktop launched from a
/// stripped environment one case, and what leaves a future
/// `web_sys::Storage` store out of the case on its own.
#[cfg(not(target_family = "wasm"))]
type Store = prefs::file::FileStore;
#[cfg(target_family = "wasm")]
type Store = prefs::Absent;

/// This build's store.
fn prefs_store() -> Store {
    #[cfg(not(target_family = "wasm"))]
    {
        // The path comes from `frame`, the crate's one ambient door.
        prefs::file::FileStore::new(platform::prefs_path())
    }
    #[cfg(target_family = "wasm")]
    {
        prefs::Absent
    }
}

/// The OS window title: the project's displayed name, which is a
/// PLACEHOLDER until Q9 settles a real one. It is not the crate name
/// — the crate, the binary and the canvas element stay `viewer`, and
/// only what a user reads says `pncad`.
///
/// **Native only**, `cfg`-ed to match its one reader: [`run`] hands it
/// to `eframe::run_native` as the window's name, and a browser has no
/// window to name — the page's `<title>` is what a user reads there,
/// and `run_web` — absent from this configuration, so named rather
/// than linked — is handed a canvas rather than a title.
#[cfg(not(target_family = "wasm"))]
const WINDOW_TITLE: &str = "pncad";

/// What the toolbar calls a document with no path of its own.
const UNTITLED: &str = "untitled";

/// What the New… form's commit button says: what it makes, so it reads
/// apart from every other commit on screen.
const NEW_DOCUMENT_COMMIT: &str = "Create document";

/// The New… form's name field.
const NEW_DOCUMENT_FIELD: &str = "new-document-name";

/// The controls guide's toolbar button and its window's title.
const CONTROLS: &str = "Controls";

/// The tab name of the container holding the recipe graph and the
/// properties — the document's model, as against the View pane's
/// display settings.
const MODEL_TAB_TITLE: &str = "Model";

/// The Recipe graph pane's tab.
pub(crate) const GRAPH_TAB_TITLE: &str = "Recipe graph";

/// The Variables pane's tab title.
pub(crate) const VARIABLES_TAB_TITLE: &str = "Variables";

/// A container's tab title, in words.
///
/// A tab title is prose a person reads, so the layout vocabulary is
/// spelled here rather than taken from `ContainerKind`'s `Debug`,
/// which would show a user a kind added upstream as a type
/// identifier.
fn container_kind_title(kind: ContainerKind) -> &'static str {
    match kind {
        ContainerKind::Tabs => "Tabs",
        ContainerKind::Horizontal => "Columns",
        ContainerKind::Vertical => "Rows",
        ContainerKind::Grid => "Grid",
    }
}

/// **The most of the graph/Properties stack the recipe graph is
/// auto-given**: about what a four-row feature tree took at the real
/// window's size, so Properties keeps the room it had. Past this the
/// graph is fitted into what it has, zoomed out, and pans and zooms
/// there; a divider the user drags gives it more.
const GRAPH_SHARE_CAP: f32 = 0.14;

/// **The most of the model stack the Variables pane is auto-given**:
/// sized to its rows up to this, as the graph is to its boxes; past it
/// the pane scrolls its own rows.
const VARIABLES_SHARE_CAP: f32 = 0.3;

/// What the toolbar says while a canceled run leaves an older picture
/// on screen (`frame::Progress::Canceled`).
const CANCELED_LINE: &str = "canceled — showing an older result";

/// What the toolbar says while a run that ran out of its member budget
/// leaves an older picture on screen (`frame::Progress::Exhausted`),
/// spoken from `doc`.
fn exhausted_line(
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    out: crate::session::OutOfBudget,
) -> String {
    format!("showing an older result: the run {}", out.said(doc))
}

/// `color` as the toolkit's own colour type.
///
/// The one place a [`Rgba8`] becomes an `egui::Color32`, matching
/// [`crate::theme::linear`]'s role on the viewport side: a palette states sRGB
/// and each renderer converts once, at its own door.
pub(crate) fn chrome(color: Rgba8) -> egui::Color32 {
    egui::Color32::from_rgb(color.r, color.g, color.b)
}

/// `text` in the weight or colour its [`frame::Tone`] asks for.
///
/// **The one place the tone-to-chrome mapping is made**: anything drawn
/// in a [`frame::Tone`] is drawn through this, directly or through
/// `widgets::message_toned`, so what `Advisory` looks like is changed
/// here or nowhere. Its callers are whatever `rg 'toned\('` lists; they
/// are not listed here, because a list is what falls behind.
///
/// Everything wearing [`crate::theme::Theme::actionable`] says its own
/// words, so this decides salience and never meaning.
pub(crate) fn toned(
    text: impl crate::tree::Plain,
    theme: &Theme,
    tone: frame::Tone,
) -> egui::RichText {
    voiced(egui::RichText::new(text.to_string()), theme, tone)
}

/// [`toned`]'s voice, on text already rich: a run of a sentence
/// (`widgets::sentence`).
pub(crate) fn voiced(text: egui::RichText, theme: &Theme, tone: frame::Tone) -> egui::RichText {
    match tone {
        frame::Tone::Advisory => text.weak(),
        frame::Tone::Actionable => text.color(chrome(theme.actionable)),
    }
}

/// **Which document the session commits to, as a key**
/// ([`ViewerApp::document_key`]).
type DocumentKey = (
    pncad::document::DocumentId,
    crate::history::HistoryId,
    usize,
);

/// **A refusal whose drawn offers stand**, and the document it was
/// raised over: its offers were read off that document, so it stands
/// only while the session commits to it.
struct Standing {
    refusal: Refusal,
    over: DocumentKey,
}

/// **`next` kept as the batch's refusal** where it outranks the one kept
/// ([`Refusal::preferred`]), with `over`, the document it was raised
/// over, kept beside it.
fn keep_refusal(
    kept: &mut Option<Refusal>,
    kept_over: &mut Option<DocumentKey>,
    next: Refusal,
    over: DocumentKey,
) {
    if kept.as_ref().is_none_or(|shown| shown.rank() > next.rank()) {
        *kept_over = Some(over);
    }
    *kept = Refusal::preferred(kept.take(), next);
}

/// **A standing refusal's offers and its Dismiss**, drawn on the
/// toolbar. A taken offer joins the frame's `offered`, so it runs only
/// while the document is the one it was drawn over
/// ([`ViewerApp::perform_batch`]'s batch rule).
fn standing_controls(
    ui: &mut egui::Ui,
    slot: &mut Option<Standing>,
    theme: &Theme,
    offered: &mut Vec<SessionOp>,
) {
    let Some(standing) = slot.as_ref() else {
        return;
    };
    ui.separator();
    let offers =
        crate::recourse::offers(crate::recourse::Failure::Refused(&standing.refusal)).drawn;
    if let Some(crate::widgets::Taken::Op(op)) = crate::widgets::offer_controls(ui, &offers, theme)
    {
        offered.push(op);
    }
    if ui.button("Dismiss").clicked() {
        *slot = None;
    }
}

/// **Draw a control whose refusal decides both halves of it**: live
/// exactly while `blocked` is `None`, and out of it carrying that
/// refusal's own words as the reason it cannot be used. Answers
/// whether it was clicked.
///
/// The composition, for a BUTTON, of the rule *a control a reader
/// cannot use owes the sentence a click would have been answered with*
/// (`crates/viewer/README.md`). Its callers are whatever
/// `rg 'refusable_button\('` lists, and they spelled the same three
/// lines until they were one call. The caller keeps what a click
/// MEANS, because they push different things. A control of another
/// shape obeys the rule in its own body: a value's unit door is a
/// submenu over up to three components and composes the same two hooks
/// itself (`widgets::doors_list`).
pub(crate) fn refusable_button(
    ui: &mut egui::Ui,
    label: impl Into<egui::WidgetText>,
    blocked: Option<&Refusal>,
) -> bool {
    let blocked = blocked.map(crate::shown);
    crate::widgets::gated_button(ui, egui::Button::new(label), blocked.as_deref(), None)
}

/// **Draw one standing-fact badge**, and hand the response back.
///
/// The one draw the badge family has. What a badge SAYS, how loud it
/// is, whether it has more to say on hover and whether it is a control
/// are all the value's ([`crate::frame::Badge`]); what a click on a control
/// MEANS is the caller's, which is why this returns the response
/// instead of naming a window. A read badge's words are a sentence
/// drawn against `on_screen` ([`crate::widgets::sentence`]), so a node
/// it names is a link, and a link clicked is pushed onto `ops` as a
/// link followed ([`SessionOp::Follow`]).
///
/// The separator rides here too: a badge that is drawn is a badge that
/// is separated from what precedes it, and a badge that is silent
/// leaves no gap behind.
fn draw_badge(
    ui: &mut egui::Ui,
    theme: &Theme,
    badge: &frame::Badge,
    on_screen: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ops: &mut Vec<SessionOp>,
) -> egui::Response {
    ui.separator();
    let response = match badge.affordance() {
        frame::Affordance::Read => {
            let (response, followed) = crate::widgets::sentence_drawn(
                ui,
                badge.said(),
                on_screen,
                Some((theme, badge.tone())),
            );
            ops.extend(followed.map(SessionOp::Follow));
            response
        }
        // Frameless, so a control the reader can open still reads as a
        // badge in a row of badges.
        frame::Affordance::Opens => {
            ui.add(egui::Button::new(toned(badge.label(), theme, badge.tone())).frame(false))
        }
    };
    match badge.detail() {
        Some(detail) => response.on_hover_text(detail),
        None => response,
    }
}

/// **The height of one toolbar row**: the tallest one-line control it
/// holds — a button, or the single-line field New… opens, whose text
/// stands inside a margin — so no control is cut by the row.
fn toolbar_line_height(ui: &egui::Ui) -> f32 {
    let text = ui.text_style_height(&egui::TextStyle::Body);
    let field = text + 2.0 * ui.spacing().button_padding.y.max(2.0) + 2.0;
    ui.spacing().interact_size.y.max(field)
}

/// **The narrowest field the New… form shrinks its name field to**,
/// in points: a few letters of the name, enough to see one is typed.
const NAME_FIELD_MIN: f32 = 40.0;

/// **How wide a button labelled `text` is laid out**, its item spacing
/// included: the label in the button font, inside the button's padding.
fn button_width(ui: &egui::Ui, text: &str) -> f32 {
    let galley = egui::WidgetText::from(text).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    galley.size().x + 2.0 * ui.spacing().button_padding.x + ui.spacing().item_spacing.x
}

/// **One toolbar row: a rect `width` by `height`, whatever it holds**,
/// its content laid left to right and centred on the line.
///
/// The rect is taken first and the row drawn in a child the parent does
/// not grow by, so nothing a row holds — a field, a sentence placed on a
/// whole pixel — makes it a fraction of a point taller.
fn fixed_row<R>(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    row.set_clip_rect(rect.intersect(ui.clip_rect()));
    content(&mut row)
}

/// **A region that scrolls sideways and nothing else**, `height` tall
/// where it is given one: the wheel scrolls it whichever way it turns
/// (`egui::Style::always_scroll_the_only_direction`), and it has no
/// scroll bar, so no bar lies over a control to take its click. What it
/// holds past an edge is said by a cue drawn at that edge
/// ([`edge_cues`]) instead.
fn sideways<R>(
    ui: &mut egui::Ui,
    id: &str,
    height: Option<f32>,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    sideways_within(ui, id, height, None, content)
}

/// [`sideways`], as wide as what it holds up to `cap` where it is given
/// one, rather than as wide as what is left of the row.
fn sideways_within<R>(
    ui: &mut egui::Ui,
    id: &str,
    height: Option<f32>,
    cap: Option<f32>,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let shown = ui
        .scope(|ui| {
            ui.style_mut().always_scroll_the_only_direction = true;
            let area = egui::ScrollArea::horizontal()
                .id_salt(id)
                .auto_shrink([cap.is_some(), height.is_none()])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
            let area = match height {
                Some(height) => area.max_height(height),
                None => area,
            };
            let area = match cap {
                Some(cap) => area.max_width(cap),
                None => area,
            };
            area.show(ui, |ui| {
                if let Some(height) = height {
                    ui.set_min_height(height);
                }
                content(ui)
            })
        })
        .inner;
    edge_cues(
        ui,
        shown.inner_rect,
        shown.state.offset.x,
        shown.content_size.x,
    );
    shown.inner
}

/// **The cue at each edge of a [`sideways`] region past which it holds
/// more**: the content fading into the panel, and a small arrow pointing
/// the way the rest lies. Painted only — it takes no click.
fn edge_cues(ui: &egui::Ui, inner: egui::Rect, offset: f32, content: f32) {
    const FADE: f32 = 14.0;
    let painter = ui.painter().with_clip_rect(inner.intersect(ui.clip_rect()));
    let fill = ui.visuals().panel_fill;
    let ink = ui.visuals().weak_text_color();
    let (top, bottom, mid) = (inner.top(), inner.bottom(), inner.center().y);
    for (clipped, edge, inward) in [
        (offset > 0.5, inner.left(), 1.0),
        (offset + inner.width() < content - 0.5, inner.right(), -1.0),
    ] {
        if !clipped {
            continue;
        }
        let faded = edge + inward * FADE;
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(egui::pos2(edge, top), fill);
        mesh.colored_vertex(egui::pos2(edge, bottom), fill);
        mesh.colored_vertex(egui::pos2(faded, top), egui::Color32::TRANSPARENT);
        mesh.colored_vertex(egui::pos2(faded, bottom), egui::Color32::TRANSPARENT);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 2, 3);
        painter.add(mesh);
        let (tip, base) = (edge + inward * 2.0, edge + inward * 7.0);
        let (upper, lower) = (egui::pos2(base, mid - 4.0), egui::pos2(base, mid + 4.0));
        let points = if inward > 0.0 {
            vec![egui::pos2(tip, mid), upper, lower]
        } else {
            vec![egui::pos2(tip, mid), lower, upper]
        };
        painter.add(egui::Shape::convex_polygon(points, ink, egui::Stroke::NONE));
    }
}

crate::vocab::vocabulary! {
    /// **The toolbar's controls**, each a button on its first row or,
    /// where the row is too narrow for all of them, an entry in the menu
    /// at its end ([`Control::fold_rank`]).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Control {
        New,
        Open,
        Save,
        SaveAs,
        Undo,
        Redo,
        ZoomToFit,
        Controls,
    }

    /// The row's order.
    const ROW;
}

impl Control {
    /// **When it leaves a row too narrow for all of them**: the least
    /// used first, so the history and Save stay on the row the longest.
    fn fold_rank(self) -> u8 {
        match self {
            Self::Controls => 0,
            Self::ZoomToFit => 1,
            Self::SaveAs => 2,
            Self::Open => 3,
            Self::New => 4,
            Self::Redo => 5,
            Self::Save => 6,
            Self::Undo => 7,
        }
    }

    /// What the button says.
    fn label(self) -> &'static str {
        match self {
            Self::New => "New…",
            Self::Open => "Open…",
            Self::Save => "Save",
            Self::SaveAs => "Save As…",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::ZoomToFit => "Zoom to fit",
            Self::Controls => CONTROLS,
        }
    }
}

/// The label of the menu a narrow toolbar folds its controls into.
const MORE_CONTROLS: &str = "…";

/// Put the toolkit's chrome on `polarity`'s ground.
///
/// **The one place a [`Polarity`] meets `egui`**, and the reason
/// `crate::theme` can stay a non-`app` module: the palette states
/// which ground it is built on, and the mapping onto a toolkit's own
/// light and dark visuals lives here, where the toolkit already does.
///
/// `set_theme` rather than `set_visuals`: the preference is what the
/// context should be asked to follow, and stating it that way leaves
/// the toolkit's own per-theme visuals intact underneath — a
/// `set_visuals` would freeze one snapshot of them into the style.
pub(crate) fn apply_polarity(ctx: &egui::Context, polarity: Polarity) {
    ctx.set_theme(match polarity {
        Polarity::Light => egui::ThemePreference::Light,
        Polarity::Dark => egui::ThemePreference::Dark,
    });
}

/// **The glyphs the chrome draws, and the rule they all obey.**
///
/// egui bundles its own fonts, and the PROPORTIONAL family is exactly
/// three: `Ubuntu-Light`, `NotoEmoji-Regular` and `emoji-icon-font`.
/// A character in none of them is not approximated — it is drawn as
/// the missing-glyph box, on the user's screen, with nothing anywhere
/// reporting it. That is what these four used to be: `✕`, `▲`, `▼`
/// and `▸` are all absent from that stack (`▲`/`▼` exist only in
/// `Hack-Regular`, which is the MONOSPACE family and never reached by
/// a button label), so every row of the step list carried three empty
/// boxes and every placed body's row carried a fourth.
///
/// They are named here rather than spelled at each use so the rule has
/// somewhere to be written down: **a glyph added to this list must
/// exist in that stack**, which the graph pane's
/// `every_glyph_the_graph_draws_is_in_the_bundled_fonts` checks. `☰`
/// and `»` are in the emoji-icon font and Ubuntu-Light respectively.
///
/// A step row's handle: drag it to move the step, click it for the
/// row's menu (`pane::profile`'s `step_rows_ui`).
pub(crate) const GLYPH_HANDLE: &str = "☰";
/// The world badge: marks a body the world places, on its recipe graph
/// box — see [`GLYPH_HANDLE`].
pub(crate) const GLYPH_WORLD: &str = "»";

/// One docked pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    /// The 3D viewport.
    Viewport,
    /// The recipe graph over the evaluation's result DAG
    /// (`crate::pane::graph`).
    Graph,
    /// The inspector: the open tool and the selected node's (or
    /// variable's) properties.
    Properties,
    /// The document's variables (`pane::properties`'
    /// `variables_pane_ui`), docked under the inspector.
    Variables,
    /// View settings: display δ and the camera's state.
    View,
}

/// Everything the application knows.
pub struct ViewerApp {
    session: DocSession,
    delta: DisplayTolerance,
    scene: Arc<SceneMesh>,
    /// What the cursor picks against, and the rebuild-on-stale loop
    /// that keeps it current — one attempt per (generation, δ), so a
    /// document with a failed placement does not re-tessellate every
    /// healthy copy on every repainted frame.
    picks: PickCache,
    /// Where the id pass leaves its reply.
    id_answer: IdChannel,
    /// Which id query is outstanding and what it was asked about.
    id_log: IdQueryLog,
    /// Bumped on every rebuild; the GPU uploads when it disagrees.
    revision: u64,
    /// **The index identity `scene` carries**: the
    /// [`crate::pickindex::PictureKey`] of the [`PickIndex`] whose id
    /// map minted the per-corner ids in the mesh on screen, as
    /// [`PickIndex::current_for`] takes it.
    ///
    /// A pick id is a word of ONE index's alphabet. Anything that
    /// resolves an id the picture produced, or mints one for the
    /// picture to compare against, is reading that alphabet, so it owes
    /// a check that the index in hand is the index this pair names —
    /// `pane::viewport::drawn_index` is where that check lives.
    ///
    /// `None` is a picture no index minted ids for: the startup mesh
    /// comes from [`scene::scene_of`], whose corners all carry
    /// [`crate::pickindex::IdMap::NOTHING`].
    scene_key: Option<PictureKey>,
    /// The display-state revision `scene` was built under — hide and
    /// free-move are scene inputs too, so a display change owes a
    /// rebuild exactly as a new evaluation does.
    scene_display: Option<u64>,
    /// The focus set `scene` was built under — the ids of what the side
    /// panel is showing ([`crate::marks::focus`]), which the scene carries as a
    /// per-corner flag and therefore has to be rebuilt for.
    ///
    /// Compared as a SET rather than counted by a revision, because
    /// unlike hide and free-move the focus is DERIVED (from the
    /// selection and the index), so there is no mutation to hang a
    /// counter off and no owner to bump one. Moving the selection
    /// between two faces of the same feature leaves the set equal and
    /// correctly rebuilds nothing.
    scene_focus: BTreeSet<u32>,
    /// The failure-site patches the scene on screen was built with
    /// (`marks::site`): a scene is a function of these too.
    scene_site: BTreeSet<u32>,
    /// **Where every failure's site is lit, this frame** (`marks::site`):
    /// computed once, in [`ViewerApp::sync_scene`], and handed to the
    /// scene, the edge lane, the hover and the failed rows.
    site: marks::SiteMark,
    /// The placement preview `scene` was built under
    /// ([`ViewerApp::placement_preview`]), derived as the focus is.
    scene_placing: Option<crate::display::PreviewedPlacement>,
    /// **What the last scene rebuild refused**, held until one
    /// succeeds — the state [`crate::frame::scene_badge`] reads.
    ///
    /// Held rather than announced: the viewport draws nothing under it,
    /// so "the picture is missing and the rebuild will not run" is true
    /// on every frame until a rebuild lands, and a badge is a read of
    /// exactly this.
    scene_fault: Option<SceneError>,
    /// **What the last projection refused**, written by the viewport
    /// as it paints and read by [`crate::frame::projection_badge`].
    ///
    /// The toolbar draws before the panes, so the badge appears on the
    /// frame after the refusal. A view matrix that cannot be formed is
    /// not a one-frame condition — nothing is drawn until the camera
    /// moves somewhere it can be — so a badge one frame behind is a
    /// badge that appears.
    projection_fault: Option<CameraError>,
    /// **What the viewport found on the last frame**, read by the
    /// per-read badges in [`crate::frame`]. One frame behind for the
    /// reason above, and unlike the fault above never held past the
    /// frame that made it ([`ViewportReads`]).
    viewport_reads: ViewportReads,
    /// What the incoming document is owed when its scene lands, and the
    /// budget's verdict about it ([`DocumentDerived`]).
    derived: DocumentDerived,
    /// **The display budget's seam** — where the probe tessellations
    /// that price a document run, which is not this thread.
    ///
    /// State ABOUT WORK IN FLIGHT rather than a second opinion about
    /// the document, which is the same standing `PickCache`'s record
    /// of what it has asked for has (`crates/viewer/GUI-DESIGN.md`,
    /// *What that does to the frame-state inventory*). Nothing here is
    /// derived from the document and nothing here can be WRONG about
    /// it: what the seam holds is a request, and the δ it answers with
    /// is compared against the δ in force before it is taken.
    fit: Box<dyn FitService>,
    /// **The modal tools, at most one open** — every tool
    /// [`crate::tools::ToolKind`] names, as one value, with
    /// the exclusivity rule inside it rather than spread across the
    /// activation sites ([`crate::tools::Tools`]).
    tools: Tools,
    /// The `Add part…` chooser, when open. `None` is "no chooser"; the
    /// scanned catalogue it is showing lives inside it, taken once when
    /// it opened.
    ///
    /// NOT one of [`Tools`]: the exclusivity rule there is about the
    /// selection stream, and a chooser consumes none — it picks a
    /// document out of a list.
    part_chooser: Option<PartChooser>,
    camera: Camera,
    input: InputMap,
    /// The palette in force — a USER preference, held in the
    /// application rather than in the document (`crate::theme`), so
    /// switching it can never touch what a file says.
    ///
    /// **It is persisted where the store can keep it.**
    /// [`Self::remember_prefs`] writes it on every switch and
    /// `Prefs::resolve_theme` reads it back at startup, so a viewer
    /// reopened remembers. Where the store keeps nothing the switch
    /// still applies to the screen and only the memory is lost, which
    /// the toolbar says beside the picker rather than leaving a reader
    /// to discover next session.
    theme: Theme,
    tree: Tree<Pane>,
    /// Whether the user has resized a tile themselves. From the first
    /// drag the layout is theirs and nothing here sizes it again.
    split_dragged: bool,
    drafts: Drafts,
    /// Whether each profile panel was DRAWN last frame — the latch
    /// that decides whether its preview is computed and drawn at all.
    ///
    /// A latch and not a question asked directly, because the form is
    /// inside a collapsing section inside a pane inside a tiled
    /// layout, and whether it is on screen is a fact only the frame
    /// that drew it knows. It costs one frame at each end: the
    /// wireframe appears the frame after the section is opened and
    /// leaves the frame after it is closed, which is the same
    /// staleness the preview itself carries and for the same reason.
    ///
    /// One latch per panel: the profile-on-a-face form, which shows its
    /// trace, and the profile editor (`ViewerBehavior::edit_profile_ui`).
    profile_drawn: ProfileDoors<bool>,
    /// **The node whose recipe graph box the pointer was over on the
    /// last frame**, set by the graph while it draws: the viewport
    /// marks a clearance's witness while it is
    /// ([`crate::marks::witness`]).
    row_hovered: Option<pncad::document::RecipeNodeId>,
    /// **Where the Recipe graph pane looks, and the layout it drew**
    /// ([`crate::pane::graph::GraphView`]). Chrome state, as the tile
    /// layout is: a pan and zoom the person set, and the selection the
    /// pane last drew. The layout it keeps is held beside the input it
    /// was laid out from and laid out again when the graph's differs,
    /// so it is current or absent and is never a second opinion about
    /// the document.
    graph: crate::pane::graph::GraphView,
    /// The profile step the editor held on the last frame
    /// ([`ViewerBehavior::step_edited`]).
    step_edited: Option<marks::EditedStep>,
    /// What the profile editor says under the step it holds, as the
    /// last focus built found it ([`marks::PanelFocus::note`]); nothing
    /// while no focus is built over a current index.
    step_note: Option<marks::HeldNote>,
    /// Whether the advisory-check findings window is open.
    ///
    /// Application chrome state, not a draft: nothing is being
    /// composed, and closing the window abandons nothing. It survives
    /// re-evaluation on purpose — a window opened to read a finding
    /// should still be open when the edit made to answer it lands, so
    /// the reader can see whether the finding went away. It is one of
    /// the [`Floating`] windows.
    checks_shown: bool,
    /// Whether the controls guide window is open. Chrome state, as
    /// [`Self::checks_shown`] is.
    controls_shown: bool,
    /// A fit is owed, and will be taken by the viewport pane on the
    /// next frame — the only place that knows the real aspect.
    pending_fit: bool,
    /// The last thing that went wrong, kept so a refused operation is
    /// visible instead of silently dropped — with what it is ABOUT, so
    /// the next event about that subject can retire it
    /// ([`crate::frame::Subject`]).
    status: Option<frame::Message>,
    /// The tool that was open at the last batch — what a change of the
    /// open tool is measured against, so the line's
    /// [`frame::Subject::Tool`] messages retire with the tool they are
    /// about ([`frame::tool_status`]).
    line_tool: Option<crate::tools::ToolKind>,
    /// **Everything THIS frame has to say**, collected as it happens
    /// and ranked with the batch verdict rather than before it. It was
    /// the open tool's declined picks and survival drops plus the
    /// display state the frame's own operations withdrew; the sweep
    /// that routed every writer through the ranking made it the whole
    /// list, refusals included — the δ the display budget declined,
    /// the preferences store that would not write, the δ field's
    /// unparseable text, ten tool refusals from the create pane, the
    /// pick refusal, the unindexed-click refusal, the two picking
    /// paths' disagreement, and a camera fold's refusal through
    /// [`frame::deliver`].
    ///
    /// A refusal is not a special case here and never was: what makes
    /// it belong is that it HAPPENED on this frame, which is the whole
    /// test. What it is not is a RETIREMENT — nothing on this list
    /// takes a sentence away — which is why [`ViewerApp::status`]
    /// survives beside it.
    ///
    /// They cannot be written straight to [`ViewerApp::status`] —
    /// [`crate::frame::frame_status`] carries that argument, and it is the one
    /// place it is made. Drained every frame by `perform_batch`, so
    /// nothing here survives into the next one.
    notices: Vec<frame::Message>,
    /// Whether the environment can show a file dialog at all — probed
    /// once at startup ([`platform::chooser_backend`]); the Open, Save
    /// and Save As controls read it every frame.
    chooser: platform::ChooserBackend,
    /// **The refused save whose choice stands** — the event its two
    /// saves are read off ([`crate::recourse::offers`]), held here and
    /// only here: drawn on the toolbar until the person picks one of
    /// them, dismisses it, a later save answers it, or the document
    /// moves ([`Standing`]).
    standing_save: Option<Standing>,
    /// **A refused edit whose offers stand** — any refusal but a save's
    /// that draws an offer ([`crate::recourse::offers`]), such as a
    /// family handed to a seat for one body, which offers each member:
    /// drawn on the toolbar until the person takes one, dismisses it, a
    /// later refusal replaces it, or the document moves ([`Standing`]).
    standing_offer: Option<Standing>,
    /// **The document-editing offers taken this frame** (a finding's,
    /// the product fault's, a node status's): performed after the frame's
    /// other ops, and only while the document is still the one they were
    /// read off ([`ViewerApp::perform_batch`]'s batch rule).
    offered: Vec<SessionOp>,
    /// Where the theme choice is remembered. Held rather than
    /// rediscovered per save: the path is an environment read, and a
    /// viewer whose config directory moved mid-session would be
    /// stranger than one that kept writing where it started.
    store: Store,
    /// The input preset the loaded file named, carried so that saving
    /// a theme change writes it back rather than dropping it.
    ///
    /// **The name as WRITTEN, not the resolved [`InputMap`]** — a
    /// preset this viewer does not recognise falls back for the
    /// session ([`crate::prefs::Notice::UnknownPreset`]) but must survive in
    /// the file, or opening an older viewer once would silently
    /// delete a newer one's choice. Kept as a field rather than
    /// re-read at save time because the save happens on a UI event
    /// and reading the file there would race the very write it is
    /// about to do.
    keys_pref: Option<String>,
    /// The directory the last file dialog opened from or saved to —
    /// the second of the three places a dialog can open
    /// ([`frame::dialog_dir`]). Loaded from the preferences at startup
    /// and written back by [`Self::remember_prefs`] on every dialog
    /// that returns a path, so it outlives the session where the store
    /// keeps anything and lasts the session where it does not.
    ///
    /// Loaded and carried on every target, wasm included, so a write of
    /// the preferences never drops it; only the native dialogs read it.
    last_dir: Option<std::path::PathBuf>,
    /// The directory the viewer was launched from — the last of the
    /// three places, read once ([`platform::launch_dir`]) because a
    /// working directory is an environment reading. `None` when it
    /// could not be read, which the startup notices said.
    #[cfg(not(target_family = "wasm"))]
    launch_dir: Option<std::path::PathBuf>,
}

/// Why the application could not start (closed enum, D4 ¶3).
#[derive(Debug)]
pub enum StartupError {
    /// The document did not produce a drawable scene.
    Scene(scene::SceneError),
    /// The OS entropy source refused the starting document's id
    /// (`WorkspaceError::RandomnessUnavailable`).
    Identity(pncad::workspace::WorkspaceError),
    /// `eframe` handed the application no wgpu render state — the
    /// application was built against a renderer it does not have.
    NoWgpuRenderState,
    /// A seam's worker thread could not be started — the evaluation
    /// worker or the index one; [`crate::evalseam::Worker`] names
    /// which, inside the payload, which is where a set of two belongs
    /// rather than as two arms here. Fatal on purpose: a seam with no
    /// worker accepts every submit and answers none, so the
    /// application would open onto a permanent "evaluating…" or a
    /// permanent "indexing…".
    ///
    /// Absent on wasm, where the seams are
    /// [`crate::evalseam::InlineEvaluator`] and
    /// [`crate::evalseam::InlineIndexer`] — nothing is spawned, so
    /// nothing can refuse to spawn. The arm
    /// is `cfg`-ed away rather than kept and never constructed,
    /// because a closed enum (D4 ¶3) whose reader must ask which arms
    /// are reachable is no longer telling the truth about its states.
    #[cfg(not(target_family = "wasm"))]
    Worker(crate::evalseam::SpawnError),
}

impl StartupError {
    /// Every payload arm forwards to the refusing layer's own
    /// `Display`; the prefix is only which startup step was standing
    /// when it refused.
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<pncad::geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Scene(error) => {
                write!(
                    f,
                    "the starting document draws no scene: {}",
                    pncad::geom_brep::recourse::read_at(error, at)
                )
            }
            Self::Identity(error) => {
                write!(f, "the starting document has no id: {error}")
            }
            Self::NoWgpuRenderState => f.write_str(
                "eframe handed the viewer no wgpu render state: this build was linked \
                 against a renderer it does not have",
            ),
            #[cfg(not(target_family = "wasm"))]
            Self::Worker(error) => write!(f, "{error}"),
        }
    }
}

pncad::geom_brep::ended_by_write!(StartupError);

impl core::error::Error for StartupError {}

/// The evaluation seam this build gets, and the ONE place the two
/// platforms differ about it.
///
/// `evalseam` already carried both arms — [`ThreadEvaluator`] behind
/// `cfg(not(target_family = "wasm"))` and
/// [`crate::evalseam::InlineEvaluator`] unconditionally, both
/// implementing one `EvalService` — because GUI-PLAN's platform
/// section made "the interaction layer never assumes threads" a
/// constraint on every GUI unit. This function is that constraint
/// finally being *spent*: the browser takes the inline arm, and
/// nothing else in the application knows which it got.
///
/// **What the inline arm costs, stated rather than discovered.**
/// It evaluates on the calling thread, so a rebuild blocks the frame
/// that submitted it and the browser tab stops painting until the
/// kernel returns. The busy indicator cannot help — it would need an
/// in-op yield point, and GUI-PLAN rules those absent for v1. This is
/// the honest price of not taking the threaded lane (GUI-5's pinned
/// nightly + `wasm-bindgen-rayon` + cross-origin isolation), and it
/// is a spike's price to pay.
///
/// # Errors
///
/// [`StartupError::Worker`] if the OS refuses the worker thread.
/// The wasm arm is infallible — it spawns nothing — and returns
/// `Ok` unconditionally.
fn evaluator() -> Result<Box<dyn crate::evalseam::EvalService>, StartupError> {
    #[cfg(not(target_family = "wasm"))]
    {
        Ok(Box::new(
            ThreadEvaluator::spawn().map_err(StartupError::Worker)?,
        ))
    }
    #[cfg(target_family = "wasm")]
    {
        Ok(Box::new(crate::evalseam::InlineEvaluator::new()))
    }
}

/// The index seam this build runs on — the same choice
/// [`evaluator`] makes, for the same reason.
///
/// # Errors
///
/// [`StartupError::Worker`] if the OS refuses the thread; the wasm arm
/// is infallible. A viewer whose index seam never started would draw
/// its opening picture and refuse every pick on every document
/// forever — a failure to meet at startup, not to discover by clicking.
fn indexer() -> Result<Box<dyn crate::evalseam::IndexService>, StartupError> {
    #[cfg(not(target_family = "wasm"))]
    {
        Ok(Box::new(
            crate::evalseam::ThreadIndexer::spawn().map_err(StartupError::Worker)?,
        ))
    }
    #[cfg(target_family = "wasm")]
    {
        Ok(Box::new(crate::evalseam::InlineIndexer::new()))
    }
}

/// The display budget's fit seam this build runs on — [`evaluator`]'s
/// choice again, for its reason.
///
/// # Errors
///
/// [`StartupError::Worker`] if the OS refuses the thread; the wasm arm
/// is infallible. The index build waits on this seam's answer, so a
/// viewer whose fit worker never started would open every document to
/// a picture that never arrives — a failure to meet at startup, not to
/// discover by opening a file.
fn fitter() -> Result<Box<dyn FitService>, StartupError> {
    #[cfg(not(target_family = "wasm"))]
    {
        Ok(Box::new(
            crate::evalseam::ThreadFitter::spawn().map_err(StartupError::Worker)?,
        ))
    }
    #[cfg(target_family = "wasm")]
    {
        Ok(Box::new(crate::evalseam::InlineFitter::new()))
    }
}

/// The coincidence door's seam this build runs on — [`evaluator`]'s
/// choice again, for its reason.
///
/// # Errors
///
/// [`StartupError::Worker`] if the OS refuses the thread; the wasm arm
/// is infallible. Every landing's checks would otherwise read their
/// door pending forever.
fn prover() -> Result<Box<dyn crate::evalseam::DoorService>, StartupError> {
    #[cfg(not(target_family = "wasm"))]
    {
        Ok(Box::new(
            crate::evalseam::ThreadProver::spawn().map_err(StartupError::Worker)?,
        ))
    }
    #[cfg(target_family = "wasm")]
    {
        Ok(Box::new(crate::evalseam::InlineProver::new()))
    }
}

/// The certify seam: [`prover`]'s shape over a landing's clearance
/// requirements at the certifying scalar.
///
/// # Errors
///
/// [`StartupError::Worker`] if the OS refuses the thread; the wasm arm
/// is infallible. Every clearance row would otherwise read certifying
/// forever.
fn certifier() -> Result<Box<dyn crate::evalseam::CertifyService>, StartupError> {
    #[cfg(not(target_family = "wasm"))]
    {
        Ok(Box::new(
            crate::evalseam::ThreadCertifier::spawn().map_err(StartupError::Worker)?,
        ))
    }
    #[cfg(target_family = "wasm")]
    {
        Ok(Box::new(crate::evalseam::InlineCertifier::new()))
    }
}

/// The range seam: a `range?` run, stepped on its own worker.
///
/// # Errors
///
/// [`StartupError::Worker`] if the OS refuses the thread; the wasm arm
/// is infallible. Every `range?` would otherwise read proving forever.
fn ranger() -> Result<Box<dyn crate::evalseam::RangeService>, StartupError> {
    #[cfg(not(target_family = "wasm"))]
    {
        Ok(Box::new(
            crate::evalseam::ThreadRanger::spawn().map_err(StartupError::Worker)?,
        ))
    }
    #[cfg(target_family = "wasm")]
    {
        Ok(Box::new(crate::evalseam::InlineRanger::new()))
    }
}

/// **What the viewer owes the document under the session when its
/// first scene lands, and what the budget said about it.**
///
/// **One value, because replacing the document invalidates all of it
/// at once** — the session's own [`crate::session`] `Derived` move,
/// one layer up. [`DocumentDerived::owed`] is the one spelling of "a
/// document has just arrived": the value [`ViewerApp::document_replaced`]
/// installs for every operation [`SessionOp::replaces_the_document`]
/// names, and the base [`DocumentDerived::at_startup`] is built from. A
/// field added here is reset by being declared.
///
/// **A field belongs here when a replacement must reset it and nothing
/// else would.** A value keyed on the landed generation, δ or picture
/// revision is retired by the next landing, a per-frame value is
/// rewritten every frame, and session chrome must survive; none of
/// those belongs here. The drafts and the open tool hold ids of the
/// document alongside chrome, so each drops its own half in the same
/// door.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DocumentDerived {
    /// A camera fit is owed until a rebuilt scene with bounds lands.
    /// The document arrives asynchronously, so fitting at the door
    /// would frame the outgoing picture.
    fit_camera: bool,
    /// Whether the first landing with a body to price should have its
    /// δ CHOSEN by the triangle budget, rather than drawn at the δ
    /// already in force.
    ///
    /// Cleared the moment it is spent, or when the user sets δ. It is what makes the budget a
    /// DEFAULT: a document arrives, the budget picks a δ that draws it
    /// in a reasonable time, and from then on δ is whatever the user
    /// asked for. Anything stronger — clamping every rebuild — would
    /// make the View pane's δ field a control that does nothing on
    /// exactly the documents someone would want it for. The δ the last
    /// document was read at says nothing about this one: it is a
    /// length, and the new document may be a different size.
    fit_delta: bool,
    /// The budget's verdict, while the δ it chose is still the δ in
    /// force. `None` once the user has moved δ themselves
    /// ([`ViewerApp::set_delta`] clears it), because from there the
    /// number on screen is theirs and the badge would be claiming a
    /// choice it did not make.
    budget_delta: Option<crate::scene::FittedDelta>,
    /// A field focused over the outgoing document is let go of,
    /// unwritten, on the next frame
    /// ([`crate::widgets::let_go_of_the_focused_edit`]): its typed text
    /// was typed against that document, and the incoming one may hold
    /// the same node and slot. Owed to the frame because the focus is
    /// egui's, reached through the context a frame hands in.
    release_focus: bool,
}

impl DocumentDerived {
    /// A document has just arrived: both fits owed, no verdict yet, and
    /// the focused field let go of.
    fn owed() -> Self {
        Self {
            fit_camera: true,
            fit_delta: true,
            budget_delta: None,
            release_focus: true,
        }
    }

    /// The document the viewer starts on: [`Self::owed`] except the
    /// camera fit, which `pending_fit` takes on the first frame over the
    /// startup mesh already drawn. Owing it again at the first landing would
    /// re-frame a camera the user moved in between. No field has been
    /// focused yet, so none is owed a release.
    fn at_startup() -> Self {
        Self {
            fit_camera: false,
            release_focus: false,
            ..Self::owed()
        }
    }
}

/// **The chrome's held picks, as one holder** (`Holds`): the forms'
/// latched faces and the open tool's picks, handed to an operation so a
/// takeover reads where their names go and they follow it at the
/// commit (`DocSession::perform_with`).
struct ChromeHolds<'a> {
    drafts: &'a mut Drafts,
    tools: &'a mut crate::tools::Tools,
}

impl crate::session::Holds for ChromeHolds<'_> {
    fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        let mut held = self.drafts.held();
        held.extend(self.tools.held());
        held
    }
}

impl ViewerApp {
    /// Build the application: author the starting document, evaluate
    /// it, tessellate at the initial δ, frame a camera on the result,
    /// and install the viewport pipeline into the render state.
    ///
    /// # Errors
    ///
    /// Every arm of [`StartupError`]. Startup refuses loudly rather
    /// than opening an empty window — an empty viewport is the one
    /// failure mode a user cannot diagnose.
    pub fn new(cc: &eframe::CreationContext<'_>, tol: Tol) -> Result<Self, StartupError> {
        let app = Self::assemble(&cc.egui_ctx, tol)?;

        // The half of startup that needs a device: the viewport's
        // pipeline, installed into the frame's render state. It is
        // the only half, which is why the rest is `assemble` and a
        // context with no device can still run the chrome.
        let render_state = cc
            .wgpu_render_state
            .as_ref()
            .ok_or(StartupError::NoWgpuRenderState)?;
        let renderer = ViewportRenderer::new(&render_state.device, render_state.target_format);
        render_state
            .renderer
            .write()
            .callback_resources
            .insert(renderer);

        Ok(app)
    }

    /// Everything startup does that does not need a graphics device:
    /// the document, its evaluation and tessellation, the camera,
    /// the preferences and the two context-wide styles they set.
    ///
    /// # Errors
    ///
    /// Every arm of [`StartupError`] except
    /// [`StartupError::NoWgpuRenderState`], which is [`Self::new`]'s.
    fn assemble(egui_ctx: &egui::Context, tol: Tol) -> Result<Self, StartupError> {
        Self::assemble_with(egui_ctx, tol, prefs_store(), None)
    }

    /// [`Self::assemble`] on the plate fixture ([`scene::plate_with_hole`])
    /// rather than an empty document: the part most rows here act on.
    #[cfg(test)]
    #[allow(clippy::expect_used)]
    fn assemble_on_plate(egui_ctx: &egui::Context, tol: Tol) -> Result<Self, StartupError> {
        let (plate, _) = scene::plate_with_hole(tol).expect("the plate authors");
        Self::assemble_with(egui_ctx, tol, prefs_store(), Some(plate))
    }

    /// [`Self::assemble`] over the preferences `store` it reads and
    /// writes, starting on `document` where one is given and otherwise
    /// on an empty untitled document — what **New…** gives.
    fn assemble_with(
        egui_ctx: &egui::Context,
        tol: Tol,
        store: Store,
        document: Option<pncad::document::Doc<pncad::document::ProfileProgram>>,
    ) -> Result<Self, StartupError> {
        let delta = DisplayTolerance::new(scene::INITIAL_DELTA).map_err(StartupError::Scene)?;
        // The document the viewer starts on is a new one, so it mints its id as
        // `SessionOp::NewDocument` does. The `Identity` arm is
        // UNTESTED, and labelled as such: `getrandom` has no injection
        // seam.
        let id = pncad::workspace::random_document_id().map_err(StartupError::Identity)?;
        // An empty document draws nothing yet, which is a picture and
        // not a refusal: the product slot reads nothing until a body is
        // made.
        let (document, mesh) = match document {
            Some(document) => {
                let document = document.under_identity(id);
                let mesh = scene::scene_of(&document, delta, tol).map_err(StartupError::Scene)?;
                (document, mesh)
            }
            None => (
                pncad::document::Doc::empty(id, tol),
                SceneMesh::nothing(delta),
            ),
        };
        // A provisional camera, because no pane has been laid out yet
        // and there is no aspect to fit against. It is provisional for
        // exactly one frame: `pending_fit` below makes the viewport fit
        // what it draws at its true aspect the first time it runs — the
        // fit a replaced document books when its scene lands, taken at
        // once here because the startup mesh is already drawn — so what
        // a user sees is never this.
        let camera = Camera::default();

        // Preferences, before anything is drawn. A refusal here is
        // never fatal: a viewer that would not open because its
        // colour scheme was unreadable would be trading the whole
        // product for a preference, so every arm ends in a message
        // and the defaults.
        let (saved, mut notices) = match store.load() {
            Ok(Some(text)) => match Prefs::from_toml(&text) {
                Ok((prefs, notices)) => (
                    prefs,
                    notices
                        .into_iter()
                        .map(StartupNotice::Preferences)
                        .collect(),
                ),
                Err(error) => (Prefs::default(), vec![StartupNotice::PrefsUnparsed(error)]),
            },
            Ok(None) => (Prefs::default(), Vec::new()),
            Err(error) => (Prefs::default(), vec![StartupNotice::PrefsUnread(error)]),
        };
        let (theme, theme_notice) = saved.resolve_theme();
        let (input, keys_notice) = saved.resolve_keys();
        let (notation, notation_notices) = saved.resolve_notation();
        notices.extend(
            [theme_notice, keys_notice]
                .into_iter()
                .flatten()
                .chain(notation_notices)
                .map(StartupNotice::Preferences),
        );
        // The launch directory, read once for the same reason the
        // preferences path is: an environment reading belongs to the
        // process's start, not to the frame that happens to need it.
        // A directory that cannot be read is said here, once, and the
        // dialogs fall through it — nothing is invented in its place.
        #[cfg(not(target_family = "wasm"))]
        let launch_dir = match platform::launch_dir() {
            Ok(dir) => Some(dir),
            Err(error) => {
                notices.push(StartupNotice::LaunchDirUnreadable(error));
                None
            }
        };

        // The startup palette reaches the chrome here, not on the
        // first frame: a window that opened dark and turned light one
        // frame later would flash, and the flash would be the honest
        // report of a theme applied too late.
        apply_polarity(egui_ctx, theme.polarity);

        // And the numeric rule onto both of the context's styles, so a
        // field that never reached `widgets::number_field` still says
        // what it holds. See that function's neighbour for why this is
        // a default rather than a check.
        crate::widgets::install_number_formatter(egui_ctx);

        // And the toolkit's input options: a wheel is a scroll whatever
        // modifier is held (`configure_input`'s doc says why).
        crate::pane::viewport::configure_input(egui_ctx);

        // And the passes a frame may take ([`crate::pane::hold::PASSES`]).
        egui_ctx.options_mut(|options| options.max_passes = crate::pane::hold::PASSES);

        let mut session = DocSession::new(document, tol, evaluator()?)
            .with_door(prover()?)
            .with_certifier(certifier()?)
            .with_ranger(ranger()?);
        session.set_notation(notation);

        Ok(Self {
            session,
            delta,
            scene: Arc::new(mesh),
            picks: PickCache::new(indexer()?),
            id_answer: IdChannel::new(),
            id_log: IdQueryLog::new(),
            revision: 1,
            scene_key: None,
            scene_display: None,
            scene_focus: BTreeSet::new(),
            scene_site: BTreeSet::new(),
            site: marks::SiteMark::default(),
            scene_placing: None,
            scene_fault: None,
            projection_fault: None,
            viewport_reads: ViewportReads::default(),
            // The starting document's δ goes through the same budget an
            // opened one's does: it is small enough that the budget
            // will not move it, and a first picture that took a
            // different path from every later one is a difference
            // waiting to be a bug.
            derived: DocumentDerived::at_startup(),
            fit: fitter()?,
            tools: Tools::new(),
            part_chooser: None,
            profile_drawn: ProfileDoors::default(),
            row_hovered: None,
            graph: crate::pane::graph::GraphView::default(),
            step_edited: None,
            step_note: None,
            checks_shown: false,
            controls_shown: false,
            camera,
            input,
            theme,
            tree: initial_layout(),
            split_dragged: false,
            drafts: Drafts::default(),
            pending_fit: true,
            // Whatever the preferences file had to say, in the one
            // place this crate puts a thing that went wrong.
            status: frame::startup_notices(&notices),
            line_tool: None,
            notices: Vec::new(),
            chooser: platform::chooser_backend(),
            standing_save: None,
            standing_offer: None,
            offered: Vec::new(),
            store,
            keys_pref: saved.keys,
            last_dir: saved.last_dir,
            #[cfg(not(target_family = "wasm"))]
            launch_dir,
        })
    }

    /// Take the display budget's answer, if one is ready.
    ///
    /// **Dropped rather than applied on either half of a mismatched
    /// key.** An answer for a generation the session has moved past
    /// prices a document nobody is looking at. One for a δ the View
    /// pane has moved off prices a number the user has replaced, and
    /// the budget's authority stops at the δ a document OPENS at
    /// ([`DocumentDerived::fit_delta`]) — so the typed number wins,
    /// silently, because nothing was taken away from anyone.
    ///
    /// A fit that REFUSED leaves δ alone: the document is one whose
    /// placements do not gather, or one that tessellates at NEITHER of the
    /// two δ the fit can fall back between (`scene::fit_delta`'s scale
    /// probe and the rung that prices the request — a refusal at one of
    /// them is answered by the other, so only a body that refuses at
    /// both gets here). The index build is about to say so with its own
    /// typed refusal, and two opinions about that would be one too many.
    fn take_fit(&mut self) {
        while let Some(done) = self.fit.poll() {
            if Some(done.generation) != self.session.landed_generation()
                || done.requested != self.delta
            {
                continue;
            }
            if let Ok(fitted) = done.fit {
                self.delta = fitted.delta;
                self.derived.budget_delta = fitted.requested_cost.map(|_| fitted);
            }
        }
    }

    /// **The one wait the toolbar names**, read from the session and
    /// the index seam ([`PickCache::index_seam`], which reads the fit
    /// the build waits on as well as the build).
    ///
    /// **The spinner follows the work, never the name**
    /// (`frame::Progress::Canceled`).
    fn progress(&self) -> Option<frame::Progress> {
        frame::progress(
            self.session.outstanding(),
            self.picks.index_seam(self.fit.as_ref()),
        )
    }

    /// Take whatever the seam finished and, if the picture is behind
    /// the document, rebuild it.
    ///
    /// The one place a document becomes a scene. Gated on the
    /// generation so a frame that changed nothing re-tessellates
    /// nothing.
    fn sync_scene(&mut self) {
        // Found again below wherever a focus is built: a frame that
        // builds none over a current index has nothing to say about it.
        self.step_note = None;
        self.session.pump();
        // What the landings' prunes withdrew (DI5: a placement that pins
        // a free-moved space takes effect when its solve lands), said as
        // an operation's withdrawals are.
        let withdrawn = self.session.take_landed_withdrawals();
        self.notices
            .extend(withdrawn.iter().flat_map(frame::withdrawal_notices));
        let unrestored = self.session.take_landed_layout();
        self.notices
            .extend(unrestored.iter().flat_map(frame::layout_notices));
        self.survive_tools();
        // **The budget picks the δ a document opens at**, once, before
        // anything is built at the δ in force — so the un-budgeted
        // build is never paid for, only avoided. `scene::fit_delta`
        // carries the method and the numbers; `TRIANGLE_BUDGET` says
        // why there is a budget at all.
        //
        // **It runs on its own worker** (`crate::evalseam::FitService`).
        // The ladder is a run of probe tessellations costing about an
        // eighth of a full one, which on a document dense enough to
        // want a budget is the better part of a second, and a window
        // that stops repainting for it is the defect the index seam was
        // cut to remove — one step earlier, and on the very documents
        // the seam was cut for. So the shape is the index seam's:
        // submit, keep painting, take the answer when it comes.
        self.take_fit();
        // Spent on the first landing with a body to price. A landing
        // with none (an empty new document, a product that refuses) has
        // no size to fit a δ to, so the budget waits for the edit that
        // gives the document one: until then the δ in force is the
        // outgoing document's, which says nothing about this one. A δ
        // the user types in the meantime disarms it
        // ([`ViewerApp::set_delta`]), so it stays a default.
        if self.derived.fit_delta
            && let Some(request) = self.session.fit_request(self.delta)
        {
            self.derived.fit_delta = false;
            self.fit.submit(request);
        }
        // **The index seam answers here.** A build that finished is
        // installed or refused now, before the currency check below
        // reads the cache — so an index that landed for the picture on
        // screen is used on the frame it arrives rather than the next
        // one. A refusal is held by the cache and badged, not
        // announced; a superseded answer is nothing to say
        // (`pickcache::IndexLanding::Stale` is what restart-without-cancel
        // produces, once per δ changed mid-build). A copy the index
        // could not draw is not a refusal: the index draws the rest and
        // holds the copy's reason (`PickIndex::undrawn`).
        let mut rebuilt = false;
        for landing in self.picks.pump() {
            match landing {
                pickcache::IndexLanding::Built => rebuilt = true,
                // Nothing to say here: the cache HOLDS the refusal
                // under its one-attempt-per (generation, δ) policy,
                // and `frame::index_badge` reads it every frame the
                // toolbar draws. Announcing it once put a read on a
                // line the next acting batch sweeps.
                pickcache::IndexLanding::Refused => {}
                pickcache::IndexLanding::Stale => {}
            }
        }
        // The cache owns the retry policy: one attempt per (landed
        // generation, δ). A refused build is reported and held, not
        // re-attempted every frame.
        //
        // **A held refusal draws nothing**, never the picture from
        // before it: that picture is of a run the index no longer
        // describes, and every pick against it is refused. The arms that
        // wait for a build (`Submitted`, `Indexing`) and the one with
        // nothing settled to build (`Nothing`) leave the viewport
        // drawing the mesh it already has — an older picture, which the
        // indexing indicator names and `pickcache::unindexed` refuses
        // picks against (a canceled run is the other, `CANCELED_LINE`).
        // **The index waits for the budget's answer.** A build
        // submitted at the δ in force while the fit is still pricing
        // the document IS the un-budgeted build the budget exists to
        // avoid, so there is no δ to offer until the fit is done and
        // `None` is how the cache is told. It forgets: the previous
        // document's index stops answering picks the moment this one
        // lands, exactly as it would have on a submit.
        //
        // A δ typed while a fit is outstanding waits for it too, then
        // discards it (`ViewerApp::take_fit`) and builds verbatim. The
        // wait is the fit's own length and buys nothing, and is
        // accepted rather than tracked: the alternative is a second
        // record of what the seam already holds, for a window under a
        // second on the frames just after a document opens.
        let settled = (!self.fit.busy()).then_some(self.delta);
        match self.picks.sync(self.session.index_inputs(), settled) {
            pickcache::CacheStep::Held => {
                // The index's badge says it; a scene fault about the
                // picture this replaces is no longer true of any.
                self.draw_nothing();
                self.scene_fault = None;
                return;
            }
            pickcache::CacheStep::Nothing
            | pickcache::CacheStep::Submitted
            | pickcache::CacheStep::Indexing => return,
            pickcache::CacheStep::Current => {}
        }
        // The scene is a function of (index, display state, focus): a
        // display or selection change over a current index still owes
        // exactly one rebuild.
        let display_revision = self.session.display().revision();
        let placing = self.placement_preview();
        let Some(index) = self.picks.index() else {
            self.site = marks::SiteMark::default();
            return;
        };
        let marks::PanelFocus { lit: focus, note } = marks::panel_focus(
            index,
            self.session.doc(),
            self.session.selection(),
            self.step_edited,
        );
        self.step_note = note;
        // Where each failure stands, lit on the parts carrying the
        // bodies it reads: a function of the landed pair, which the index
        // draws, taken once for the frame.
        let view = self.session.display_view().placing(placing.clone());
        self.site = self
            .session
            .landed_pair()
            .map(|(doc, run)| marks::site(index, doc, run, &view))
            .unwrap_or_default();
        let site = self.site.faces.clone();
        if !rebuilt
            && self.scene_display == Some(display_revision)
            && self.scene_focus == focus
            && self.scene_site == site
            && self.scene_placing == placing
        {
            return;
        }
        match index.scene_marked(&view, &focus, &site) {
            Ok(mesh) => {
                // The key is set ONLY on success: a refused build
                // leaves the empty picture on screen with no key, so
                // nothing reads its ids as this index's.
                // Taken from the INDEX, not from the session: the
                // pair that matters is the one whose id map is in this
                // mesh, and reading the session's generation here would
                // be a second derivation of it that nothing holds to
                // the first.
                self.scene_key = Some(index.key());
                self.scene_display = Some(display_revision);
                self.scene_focus = focus;
                self.scene_site = site;
                self.scene_placing = placing;
                self.scene = Arc::new(mesh);
                self.revision = self.revision.wrapping_add(1);
                // The badge's read, ended by the rebuild it was
                // waiting for.
                self.scene_fault = None;
                // A boundless scene is framed (the origin) but does not
                // spend the fit: the document's first body is what it
                // is owed for.
                if self.derived.fit_camera {
                    self.derived.fit_camera = self.scene.bounds().is_none();
                    self.pending_fit = true;
                }
                // The gather's own verdict is NOT written here: it is
                // a standing fact about the landed pair, not this
                // frame's news, and the status line carries news
                // (`frame`'s header). It badges beside the at-rest and
                // checks reads, off `frame::product_badge`, which is a
                // read of held state and so cannot be stale here or
                // erased by anything the rest of the frame does.
            }
            // Held, not announced: the fault is true of the empty
            // picture on screen until a rebuild succeeds — never of the
            // picture from before it.
            Err(error) => {
                self.draw_nothing();
                // Tried under these inputs: the next index, display or
                // focus change retries it, and an unchanged frame does not.
                self.scene_display = Some(display_revision);
                self.scene_focus = focus;
                self.scene_site = site;
                self.scene_placing = placing;
                self.scene_fault = Some(error);
            }
        }
    }

    /// **The copies the picture draws where a placement change stands
    /// them** (`crates/viewer/README.md`, *The placement editor commits a
    /// placement's whole bundle*), from one of two sources:
    /// - the placement editor's draft, where it waits for the picture and
    ///   its bundle solves ([`crate::placement::HeldDraft::Waits`] — the
    ///   value the panel's line reads, asked with the session's own busy
    ///   state as the panel asks it);
    /// - otherwise the last committed `SetBundle` whose run has not
    ///   landed ([`DocSession::bundle_landing`]), the committed
    ///   document's pose, with or without an editor open.
    ///
    /// Each single-body copy the source stands elsewhere than the picture
    /// draws it is carried there ([`crate::pickindex::preview_copies`]);
    /// `None` draws every copy where it is.
    fn placement_preview(&self) -> Option<crate::display::PreviewedPlacement> {
        let session = &self.session;
        let held = self.tools.placement().map(|tool| {
            tool.draft_standing(
                session.busy(),
                |tool| {
                    session
                        .placement_proposal(tool)
                        .map(|landed| landed.proposed)
                },
                |op| session.bundle_judgement(op),
            )
        });
        let stood = match held {
            Some(crate::placement::HeldDraft::Waits(stood)) => stood,
            _ => session.bundle_landing()?,
        };
        let (landed, _) = session.landed_pair()?;
        let copies = crate::pickindex::preview_copies(&stood, self.picks.index()?, landed);
        (!copies.is_empty()).then_some(crate::display::PreviewedPlacement { copies })
    }

    /// **The display view the frame draws and picks under**: the
    /// session's, with the copies the placement editor previews
    /// ([`Self::placement_preview`]).
    fn display_view(&self) -> DisplayView {
        self.session
            .display_view()
            .placing(self.placement_preview())
    }

    /// **The plane the profile editor draws its preview of `node` on**:
    /// the plane the profile's loops are drawn on in its space
    /// ([`sketch::drawn_plane`]), carried as its committed drawing is
    /// ([`DisplayView::outline_map`]), so opening the edit of a moved
    /// profile leaves it where it was. `None` where that plane is not
    /// known, and no preview is drawn.
    fn edited_plane(
        &self,
        node: pncad::document::RecipeNodeId,
        display: &DisplayView,
    ) -> Option<pncad::profile::SketchPlane<f64>> {
        let doc = self.session.committed_doc();
        let plane = sketch::drawn_plane(doc, self.session.evaluation_arc().map(|e| &**e), node)?;
        Some(sketch::carried_plane(
            plane,
            display.outline_map(sketch::edited_frame(doc, node), None),
        ))
    }

    /// **The trace the profile-on-a-face form shows**, while the form
    /// was drawn on the last frame: drawn on the plane its profile will
    /// stand on ([`crate::session::SketchTrace::plane`]), carried as that
    /// profile's drawing will be ([`DisplayView::outline_map`]). None
    /// where the trace was refused or stands on no known plane.
    fn traced_preview(&self, display: &DisplayView) -> Option<ProfilePreview> {
        let shown = self
            .drafts
            .trace_shown
            .as_ref()
            .filter(|_| self.profile_drawn.create && self.drafts.traces())?;
        let trace = shown.read.as_ref().ok()?;
        let (plane, frame) = trace.plane?;
        Some(sketch::trace_preview(
            &trace.marks,
            sketch::carried_plane(plane, display.outline_map(frame, None)),
        ))
    }

    /// Put the empty picture on screen, once: the scene under a pick
    /// index or a scene rebuild refused as a whole. No index minted its
    /// ids, so it carries no key.
    fn draw_nothing(&mut self) {
        if self.scene_key.is_none() && self.scene.positions().is_empty() {
            return;
        }
        self.scene = Arc::new(SceneMesh::nothing(self.delta));
        self.scene_key = None;
        self.scene_display = None;
        self.scene_focus = BTreeSet::new();
        self.scene_site = BTreeSet::new();
        self.revision = self.revision.wrapping_add(1);
    }

    /// Change δ to `delta`, rebuilding the picture from the evaluation
    /// already in hand — a display change is not a document change and
    /// re-runs no geometry above the tessellator.
    fn set_delta(&mut self, delta: DisplayTolerance) {
        self.delta = delta;
        // From here the number is the user's. The budget chose an
        // opening δ and has no further say — including no say over a δ
        // finer than it would have picked, which is the whole
        // difference between a default and a cap.
        self.derived.budget_delta = None;
        self.derived.fit_delta = false;
        self.sync_scene();
    }

    /// **Fit the model stack's panes to what they drew**: the recipe
    /// graph to the height it would draw in at zoom 1, up to
    /// [`GRAPH_SHARE_CAP`] of the stack, and the Variables pane to its
    /// rows, up to [`VARIABLES_SHARE_CAP`]; the inspector has the rest.
    /// A pane that did not draw this frame (`None`) keeps its height.
    ///
    /// The graph and the inspector are read TOGETHER — a click on a box
    /// is what fills the inspector — and the inspector is where the
    /// work is typed, so the graph takes a modest strip: a one-node
    /// graph takes less, and a larger one is fitted, zoomed out, into
    /// the cap (`Fit` refits it to whatever the tile has).
    ///
    /// Both are fitted in one pass over the tiles' last layout, so one
    /// fit cannot write back the other's old height. Heights are in
    /// points; this is a no-op on the very first frame, before there are
    /// rectangles to read. The caller owns the check that the user has
    /// not taken a divider over.
    fn fit_model_stack(&mut self, graph: Option<f32>, variables: Option<f32>) {
        let tiles = &mut self.tree.tiles;
        let (Some(properties), Some(stacked)) =
            (tiles.find_pane(&Pane::Properties), model_stack(tiles))
        else {
            return;
        };
        let Some(Tile::Container(egui_tiles::Container::Linear(linear))) = tiles.get(stacked)
        else {
            return;
        };
        let heights: Vec<(TileId, f32)> = linear
            .children
            .iter()
            .filter_map(|&child| tiles.rect(child).map(|rect| (child, rect.height())))
            .collect();
        let stack: f32 = heights.iter().map(|(_, height)| height).sum();
        if stack <= 0.0 {
            return;
        }
        // Each fitted pane's fraction, where it drew this frame; every
        // other tile but the inspector keeps the height it has.
        let wanted = |tile: TileId| -> Option<f32> {
            let (wanted, cap) = match tiles.get(tile) {
                Some(Tile::Pane(Pane::Graph)) => (graph?, GRAPH_SHARE_CAP),
                Some(Tile::Pane(Pane::Variables)) => (variables?, VARIABLES_SHARE_CAP),
                _ => return None,
            };
            stack_fraction(wanted, stack, cap)
        };
        let fractions: Vec<(TileId, f32)> = heights
            .iter()
            .filter(|(child, _)| *child != properties)
            .map(|&(child, height)| (child, wanted(child).unwrap_or(height / stack)))
            .collect();
        let rest = (1.0 - fractions.iter().map(|(_, share)| share).sum::<f32>()).max(0.0);
        if let Some(Tile::Container(egui_tiles::Container::Linear(linear))) = tiles.get_mut(stacked)
        {
            // Shares are relative: written as fractions of the whole.
            for (child, share) in fractions {
                linear.shares.set_share(child, share);
            }
            linear.shares.set_share(properties, rest);
        }
    }

    /// **Every held node, spoken again from the shown document** after
    /// an operation (`SpokenNode::respoken`'s rule): the form's held face
    /// and the open tool's picks, each saying a node the document no
    /// longer holds by the last label it had.
    fn respeak_held(&mut self) {
        let doc = self.session.doc();
        self.drafts.respeak(doc);
        self.tools.respeak(doc);
    }

    /// **The survival step, once per frame, for whichever tool is
    /// open** — the obligation every tool's module docs put on its
    /// consumer, discharged in the one place that holds them all. Each
    /// notice already names its tool.
    ///
    /// A face pick is a name, judged only by a run that answers the
    /// document it lives in (`DocSession::name_run`, the one gate).
    fn survive_tools(&mut self) {
        let dropped = self
            .tools
            .reconcile(self.session.committed_doc(), self.session.name_run());
        // A tool's survival drop is provoked by the document transition
        // it did not survive, so the act that accepts the next one is
        // what retires it; `frame::tool_notice` reads from the event
        // whether the pick is lost for good.
        let landed = self.session.landed_pair();
        self.notices.extend(
            dropped
                .iter()
                .map(|notice| frame::tool_notice(notice, landed)),
        );
        // The profile-on-a-face form's datum, judged the same way.
        if let Some(said) = self.drafts.survive(self.session.committed_doc()) {
            self.notices.push(frame::Message::new(
                frame::Subject::Document,
                said,
                frame::Retold::Never,
            ));
        }
    }

    /// **A document replaced this one**: everything held about it is
    /// dropped, here and nowhere else — [`DocumentDerived`] whole, and
    /// the held ids inside the drafts and the open tool, whose values
    /// keep their chrome (typed text, which tool is open) across it.
    fn document_replaced(&mut self) {
        self.derived = DocumentDerived::owed();
        // Another document's graph is fitted afresh, as its picture is.
        self.graph = crate::pane::graph::GraphView::default();
        self.drafts.document_replaced();
        self.tools.document_replaced();
    }

    /// **Undo takes back the placement editor's held draft first**
    /// (`Tools::undo_pending`), said with the profile editor's drops.
    /// Answers whether it did.
    fn undo_placement_draft(&mut self) -> bool {
        let doc = self.session.committed_doc();
        let Some(placement) = self.tools.undo_pending(doc) else {
            return false;
        };
        let said = crate::tree::spelled(&doc.spoken(placement));
        self.drafts.placement_undone(said);
        true
    }

    /// **Which document the session commits to, as a key**: its identity
    /// and where its history stands. Two keys differ when any op
    /// committed, stepped the history or replaced the document.
    fn document_key(&self) -> DocumentKey {
        let history = self.session.history();
        (
            self.session.committed_doc().id(),
            history.current(),
            history.len(),
        )
    }

    /// Perform one frame's whole batch of operations, keeping the
    /// refusal worth showing.
    ///
    /// **Not one assignment per op.** A frame queues several ops and
    /// several of them can refuse; assigning `status` from each in turn
    /// keeps the LAST, which is how dragging a driven slot came to
    /// display `NoGesture` instead of the ratified affordance (G4) —
    /// `BeginGesture` refuses with the affordance and the same frame's
    /// `PreviewGesture` refuses `NoGesture` on top of it. `Refusal`
    /// ranks itself; this keeps the best-ranked, first-seen one, and
    /// clears the line only when a batch refuses nothing at all.
    fn perform_batch(&mut self, mut ops: Vec<SessionOp>) {
        // **No early return on an empty batch.** The frame's tool
        // notices are applied here, and a frame that produced one
        // without queueing an op — a survival drop on a document the
        // seam just landed — is exactly the frame that needs its
        // notice shown.
        let mut notices = core::mem::take(&mut self.notices);
        // A tool opened, closed or swapped since the last batch — a
        // Cancel in its panel, the previous batch's commit — retires
        // what the line says about the tool that was open. Before the
        // early return: a Cancel is a frame with nothing else to say.
        let open = self.tools.open_kind();
        frame::deliver(
            &mut Vec::new(),
            &mut self.status,
            frame::tool_status(self.line_tool, open),
        );
        self.line_tool = open;
        // **The picture stands before the node the re-pick tool is open
        // on**, and at the document's end otherwise: a pick on the
        // drawn picture then names only what stands upstream of the
        // node whose read it re-points (`world::Picture::before`).
        // Followed here, first in the batch, so the tool opening or
        // closing — by its button, a commit, a node undone away — is
        // what moves it, and nothing else need remember to.
        if let Some(stand) = self.tools.standing(self.session.display().before()) {
            ops.insert(0, stand);
        }
        let offered = core::mem::take(&mut self.offered);
        if ops.is_empty() && offered.is_empty() && notices.is_empty() && !self.drafts.has_dropped()
        {
            return;
        }
        // **An undo after a profile edit this frame formed takes that
        // edit back before it lands**: the person's last change is the
        // field they left by clicking Undo. The draft takes that change
        // back (`Drafts::undo_pending`), said when it was its last, and
        // the undo is spent on it.
        if let Some(landing) = self.drafts.landing().cloned()
            && let Some(undo) = ops.iter().position(|op| matches!(op, SessionOp::Undo))
            && let Some(edit) = ops.iter().position(|op| *op == landing)
            && self.drafts.undo_pending()
        {
            for at in [undo.max(edit), undo.min(edit)] {
                ops.remove(at);
            }
        }
        // The placement editor's change, the same way.
        if let Some(landing) = self.tools.placement_landing().cloned()
            && let Some(undo) = ops.iter().position(|op| matches!(op, SessionOp::Undo))
            && let Some(edit) = ops.iter().position(|op| *op == landing)
            && self.undo_placement_draft()
        {
            for at in [undo.max(edit), undo.min(edit)] {
                ops.remove(at);
            }
        }
        // **The batch rule**: an offer was read off the document as the
        // frame drew it, so it runs after the frame's other ops and only
        // while none of them has moved the document; one that has is
        // dropped, said, and offered again once the new document's run
        // lands.
        let first_offer = ops.len();
        ops.extend(offered);
        let drawn_over = self.document_key();
        let mut refusal: Option<Refusal> = None;
        // The VERDICTS are `frame`'s, computed from the ops and the
        // refusal; this loop only performs and collects (`frame`'s
        // module docs).
        let mut performed: Vec<SessionOp> = Vec::with_capacity(ops.len());
        let mut answered_save_choice = false;
        // The document the kept refusal was raised over.
        let mut refused_over = None;
        for (i, op) in ops.into_iter().enumerate() {
            if i >= first_offer && self.document_key() != drawn_over {
                notices.push(frame::Message::new(
                    frame::Subject::Document,
                    OFFER_OUTRUN,
                    frame::Retold::Never,
                ));
                continue;
            }
            // Undo takes back a pending profile draft first, and says
            // so; the next undo steps the history.
            if matches!(op, SessionOp::Undo)
                && (self.drafts.undo_pending() || self.undo_placement_draft())
            {
                continue;
            }
            performed.push(op.clone());
            let replaced = op.replaces_the_document();
            let tool_edit = self.tools.commits_open_tool(&op);
            let accepted_op = op.clone();
            let answers = answers_a_save_choice(&op);
            let selects = op.selects_what_it_makes();
            // The forms' and the open tool's picks are held outside the
            // document: a takeover reads where they go, and they follow
            // it at the commit, with the session's selection.
            let outcome = self.session.perform_with(
                op,
                &mut ChromeHolds {
                    drafts: &mut self.drafts,
                    tools: &mut self.tools,
                },
            );
            answered_save_choice |= answers && outcome.refusal.is_none();
            // **Where an outcome's news reaches the user**: what this
            // operation's document transition took out of the display
            // state, and what its committed edits did that nobody
            // asked for by name, onto the frame's notices like every
            // other one (`frame::frame_status` carries the argument).
            //
            // ONE call: `frame::outcome_notices` destructures the
            // outcome, so a new field reds there rather than going
            // unsaid here.
            notices.extend(frame::outcome_notices(&outcome));
            // The profile editor's draft waits on the edit it formed.
            if matches!(accepted_op, SessionOp::EditProfile { .. }) {
                let doc = outcome
                    .refusal
                    .is_none()
                    .then(|| self.session.committed_doc());
                self.drafts.landed(&accepted_op, doc);
            }
            // Read before the match below moves the refusal out: a
            // form that just committed a node it will go on referring
            // to learns its id here and nowhere else.
            let made = outcome.made;
            let committed = outcome.refusal.is_none();
            // A face selected while the profile-on-a-face form is open
            // is the face it draws on: latched here, where the selection
            // lands, so each pick re-points it once.
            if committed
                && let Some(said) = self.drafts.selection_landed(
                    &accepted_op,
                    self.session.committed_doc(),
                    self.session
                        .evaluation_arc()
                        .map(|evaluation| &**evaluation),
                )
            {
                notices.push(frame::Message::new(
                    frame::Subject::Document,
                    said,
                    frame::Retold::Again,
                ));
            }
            // A refusal's leads are taken as it is heard: a door's target
            // change held over the copy's own constraints opens the
            // placement editor holding it, and an expression's unknown
            // name opens the add-variable form on it.
            for heard in outcome.refusal.iter().flat_map(|refused| {
                crate::recourse::offers(crate::recourse::Failure::Refused(refused)).heard
            }) {
                notices.extend(self.drafts.take_heard(
                    heard,
                    &mut self.tools,
                    self.session.committed_doc(),
                ));
            }
            // The placement editor opens on the placement a Place made,
            // and settles the draft whose change landed or was refused.
            if matches!(
                accepted_op,
                SessionOp::Place { .. } | SessionOp::SetBundle { .. }
            ) {
                let answered = self.tools.answered(
                    &accepted_op,
                    made,
                    committed,
                    self.session.committed_doc(),
                );
                let landed = self.session.landed_pair();
                notices.extend(
                    answered
                        .iter()
                        .map(|notice| frame::tool_notice(notice, landed)),
                );
            }
            self.tools.datum_made(
                &accepted_op,
                made.filter(|_| committed),
                self.session.committed_doc(),
            );
            match outcome.refusal {
                Some(next) => {
                    let over = self.document_key();
                    keep_refusal(&mut refusal, &mut refused_over, next, over);
                }
                None if replaced => self.document_replaced(),
                // A modal tool closes when its edit actually
                // COMMITS, not when its button is clicked — a refusal
                // leaves the tool open with its picks held, to be
                // corrected (each tool panel's commit arm carries the
                // other half of this rule). One open tool at a time is
                // what lets this close "the" tool without asking which
                // op came from which panel.
                None if tool_edit => {
                    self.tools.close();
                    self.drafts.accepted(&accepted_op);
                    self.drafts
                        .creation_landed(self.session.committed_doc(), made);
                }
                // A form whose op committed comes to rest, for the
                // tool's reason: a refusal leaves it holding its draft.
                None => {
                    self.drafts.accepted(&accepted_op);
                    self.drafts
                        .creation_landed(self.session.committed_doc(), made);
                }
            }
            // A creation under the create rule selects what it made,
            // which opens that node's edit surface. Its outcome is
            // heard like the op's: a selection that refuses (a gesture
            // in flight) is said, never dropped.
            if let Some(node) = made.filter(|_| selects && committed) {
                let selected = self
                    .session
                    // select-pick: admitted — a creation selects what it made, performed at once;
                    // never fed to a tool
                    .perform(SessionOp::Select(crate::session::Selection::Node(node)));
                notices.extend(frame::outcome_notices(&selected));
                if let Some(next) = selected.refusal {
                    let over = self.document_key();
                    keep_refusal(&mut refusal, &mut refused_over, next, over);
                }
            }
            // After the match, so a replaced document's held picks are
            // dropped before anything is spoken from it.
            self.respeak_held();
        }
        // Every pending draft let go of — before the batch (the
        // selection left it, the document moved under it) or in it (an
        // undo, a replaced document) — is said, here and only here.
        notices.extend(
            self.drafts
                .take_dropped()
                .iter()
                .map(crate::drafts::Dropped::notice),
        );
        let refusal = frame::batch_refusal(refusal, &performed, self.session.committed_doc());
        let retyped = frame::retype_draft(&performed, refusal.as_ref());
        // A parse refusal held in its field is said under the field
        // (`pane::properties::refused_words`), and not again here.
        let verdict = frame::frame_status(
            &notices,
            &performed,
            refusal.as_ref().filter(|_| retyped.is_none()),
            frame::refusal_speaker(&performed, self.session.committed_doc()),
        );
        // The refuse-then-offer pair for a parse refusal: hold the
        // refused text in the field it was typed into so acting on the
        // refusal does not cost it, and — for an unknown variable
        // name — prefill the add-variable affordance with the name it
        // offers to create (dimension deliberately left unpicked). Any
        // other entry at the field holding the text — a number or a
        // text, landed or refused for any reason but its parse —
        // releases it back to the document, which now says what became
        // of what the user asked for. An entry at another field leaves
        // it standing.
        match retyped {
            Some((node, slot, text)) => {
                self.drafts.expr_target = Some((node, slot));
                self.drafts.expr_text = text;
            }
            None if self.drafts.expr_target.is_some_and(|target| {
                performed.iter().any(|op| op.field_entry() == Some(target))
            }) =>
            {
                self.drafts.expr_target = None;
                self.drafts.expr_text.clear();
            }
            None => {}
        }
        // A refusal that offers a save stands it up; a save, fork or
        // replacement that LANDED answers it; any other refusal leaves
        // the standing one where it is. Its leads were taken as each
        // op's refusal was heard. Any other refusal that draws an offer
        // stands it up in its own slot. A standing refusal is read off
        // the document it was raised over, so any move of the document
        // since — an edit, an undo or redo, a replacement — takes it
        // down, and a refusal an op later in its batch outran stands
        // nothing up.
        let now = self.document_key();
        for slot in [&mut self.standing_save, &mut self.standing_offer] {
            if slot.as_ref().is_some_and(|standing| standing.over != now) {
                *slot = None;
            }
        }
        let refusal = refusal.filter(|_| refused_over == Some(now));
        if matches!(
            &refusal,
            Some(Refusal::Workspace(error))
                if matches!(
                    **error,
                    pncad::workspace::WorkspaceError::SaveWouldDuplicateId { .. }
                        | pncad::workspace::WorkspaceError::HeadMoved { .. }
                )
        ) {
            self.standing_save = refusal.map(|refusal| Standing { refusal, over: now });
        } else {
            if answered_save_choice {
                self.standing_save = None;
            }
            if let Some(refused) = refusal.filter(|refused| {
                !crate::recourse::offers(crate::recourse::Failure::Refused(refused))
                    .drawn
                    .is_empty()
            }) {
                self.standing_offer = Some(Standing {
                    refusal: refused,
                    over: now,
                });
            }
        }
        self.apply_status(verdict);
    }

    /// Write everything the viewer remembers — the theme, the key
    /// preset, the last dialog directory — to the preferences store.
    /// Called when the theme changes and when a dialog returns a path
    /// in a new directory.
    ///
    /// **Best-effort, and it reports.** A write that FAILED — a store
    /// with somewhere to write that could not — is worth one line in
    /// the status area and nothing more: the theme is already applied
    /// on screen and the path already chosen, so a failure here costs
    /// the next session's memory of them, never this session's work. A store that can never be
    /// written is not that case and is not reported here at all; it is
    /// a standing fact the toolbar badges, per the guard below.
    /// Refusing the switch or the path because it could not be
    /// recorded would be the worse trade.
    ///
    /// The whole document is rewritten rather than patched, so every
    /// setting this viewer understands has to be carried across —
    /// which is why [`Self::keys_pref`] exists. A key it does NOT
    /// understand is lost, and that is stated rather than hidden: it
    /// is the price of a hand-written renderer that keeps its
    /// comments, and such a key was already reported on load.
    fn remember_prefs(&mut self) {
        // **A store that keeps nothing is not asked**, and what it
        // would have said is already said: `frame::prefs_badge` reads
        // the same value on the toolbar beside the picker, for as long
        // as it is true. Asking anyway would hand back
        // `prefs::Unusable::refusal` — the same sentence, once per
        // switch, on the channel that carries one frame's news, which
        // is the misclassification Ev ruled on for the absent file
        // chooser (#2275, 2026-09-10). Nothing is discarded here because nothing is
        // attempted.
        if self.store.unusable().is_some() {
            return;
        }
        let notation = self.session.notation();
        let prefs = Prefs {
            theme: Some(self.theme.name.to_owned()),
            keys: self.keys_pref.clone(),
            last_dir: self.last_dir.clone(),
            length_unit: Some(notation.length.def().symbol().to_owned()),
            angle_unit: Some(notation.angle.def().symbol().to_owned()),
        };
        if let Err(error) = self.store.save(&prefs.to_toml()) {
            self.notices.push(frame::store_refusal(&error));
        }
    }

    /// Remember the directory a dialog just returned a path in: the
    /// next dialog opens there when no document says otherwise
    /// ([`frame::dialog_dir`]), and so does the next run's, where the
    /// store keeps anything. An unchanged directory writes nothing: the
    /// file already says it.
    #[cfg(not(target_family = "wasm"))]
    fn remember_dir(&mut self, path: &std::path::Path) {
        let Some(dir) = frame::containing_dir(path) else {
            return;
        };
        if self.last_dir.as_deref() == Some(dir) {
            return;
        }
        self.last_dir = Some(dir.to_owned());
        self.remember_prefs();
    }

    /// **The one door both file dialogs go through**, so Open… and
    /// Save As… cannot disagree about where they start and neither can
    /// forget to remember where it ended. It opens where
    /// [`frame::dialog_dir`] says, with `Path::is_dir` as the witness
    /// that a candidate still exists; offers Save As… the file name
    /// [`save_as_file_name`] gives; and remembers the directory of the path
    /// it returns ([`Self::remember_dir`]). A THIN veneer over
    /// `SessionOp::Open` and `SessionOp::Save`: everything it does is
    /// choose a `Path`.
    ///
    /// **It blocks, deliberately.** A modal file chooser is the
    /// platform's own idea of a modal file chooser, and the alternative
    /// (an async handle polled across frames) would buy responsiveness
    /// during an interaction that is already modal, at the cost of a
    /// second state machine.
    ///
    /// **The starting directory reaches the portal and nothing else.**
    /// `rfd` hands `set_directory` to the portal as `current_folder`;
    /// its zenity fallback drops it and forwards only the file name, so
    /// a zenity dialog opens at zenity's own default (the process's
    /// working directory, which is the launch directory). The directory
    /// is not spelled into the file name for zenity's sake: which
    /// backend answers cannot be known from here — with no session-bus
    /// address in the environment `rfd` still reaches a portal through
    /// D-Bus autolaunch where one runs — and a portal handed that name
    /// shows the whole directory path in its name field. A portal that
    /// lacks `current_folder` on its open dialog shows its own default
    /// there; its save dialog honours it.
    ///
    /// **Absent on wasm**, and so are the bodies of the two button arms
    /// that call it. That second state machine is exactly what the
    /// browser would force — `rfd`'s wasm backend offers only the async
    /// dialog, and there are no paths behind it either — so the browser
    /// build has no door here, and [`platform::chooser_backend`] says so
    /// to the chrome by disabling both buttons.
    #[cfg(not(target_family = "wasm"))]
    fn file_dialog(&mut self, kind: FileDialog) -> Option<std::path::PathBuf> {
        let mut dialog =
            rfd::FileDialog::new().add_filter("document", &[pncad::workspace::DOC_EXTENSION]);
        if let Some(dir) = frame::dialog_dir(
            self.session.path(),
            self.last_dir.as_deref(),
            self.launch_dir.as_deref(),
            std::path::Path::is_dir,
        ) {
            dialog = dialog.set_directory(dir);
        }
        let path = match kind {
            FileDialog::Open => dialog.pick_file(),
            FileDialog::SaveAs => {
                if let Some(name) = save_as_file_name(self.session.backing()) {
                    dialog = dialog.set_file_name(name);
                }
                dialog.save_file().map(with_doc_extension)
            }
        }?;
        self.remember_dir(&path);
        Some(path)
    }

    /// This application's door onto [`frame::apply`], for the verdict
    /// the ranking has ALREADY WEIGHED: `perform_batch` hands
    /// [`crate::frame::frame_status`]'s answer here rather than assigning the
    /// field. Its one live caller, and deliberately so — a `Show` that
    /// has been through the ranking must reach the field and must not
    /// be ranked a second time. The types hold both halves:
    /// [`frame::deliver`], which would push it back onto `notices`,
    /// does not take a [`RankedVerdict`], and this does not take a
    /// policy's `frame::StatusUpdate`.
    ///
    /// This is the `&mut self` shorthand for [`crate::frame::apply`],
    /// nothing more. [`crate::pane::viewport`]'s policies reach the
    /// field through [`frame::deliver`], with the `&mut
    /// Option<frame::Message>` it lends them.
    fn apply_status(&mut self, verdict: RankedVerdict) {
        frame::apply(&mut self.status, verdict);
    }

    /// **Every [`Floating`] window, closed**: what an Escape nothing
    /// else took does.
    fn close_floating_windows(&mut self) {
        for window in Floating::ALL {
            match window {
                Floating::Checks => self.checks_shown = false,
                Floating::Controls => self.controls_shown = false,
                Floating::AddPart => self.part_chooser = None,
            }
        }
    }

    /// **The advisory-check findings, in a window a reader can keep
    /// open.**
    ///
    /// The badge in the toolbar says how many there are; this says
    /// what they are. Each finding renders through its OWN `Display`
    /// — one composed sentence carrying its subject, its story and
    /// its recourse (`editor_core::finding`) — so the window states
    /// no vocabulary of its own, and beside it sits the one thing
    /// chrome can add: a jump to the body the finding is about, which
    /// is the feature a reader would otherwise have to find by
    /// counting rows.
    ///
    /// The report's SKIPPED checks are shown too, for the reason the
    /// report carries them: "checked and fine" and "not checked" are
    /// different answers, and a window that showed only findings
    /// would let the second read as the first.
    ///
    /// The window is drawn while it is open even when the findings
    /// have gone — an edit answering a finding is exactly when
    /// somebody is looking — so it says so rather than emptying
    /// silently.
    fn checks_window(&mut self, ctx: &egui::Context, room: egui::Rect, ops: &mut Vec<SessionOp>) {
        if !self.checks_shown {
            return;
        }
        let mut open = true;
        let mut taken = None;
        Floating::Checks
            .window(room)
            .open(&mut open)
            .vscroll(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                match self.session.checks().zip(self.session.landed_pair()) {
                    None => match self
                        .session
                        .checks_refusal()
                        .zip(self.session.landed_pair())
                    {
                        // The registry's own refusal, in its own words.
                        Some((refusal, (landed, _))) => {
                            crate::widgets::message(
                                ui,
                                format!("the checks could not run: {}", refusal.spoken(landed)),
                            );
                        }
                        None => {
                            ui.label("nothing has been checked yet");
                        }
                    },
                    Some((report, (landed, _))) => {
                        if report.findings.is_empty() && report.pending.is_empty() {
                            ui.label("no findings");
                        }
                        // The offers are read off the run only while it
                        // is the committed document's.
                        let current = self.session.current();
                        for row in frame::check_rows(report, landed, current) {
                            ui.horizontal_top(|ui| {
                                ui.weak(row.severity.word());
                                if ui
                                    .button(row.button)
                                    .on_hover_text("select what this finding is about")
                                    .clicked()
                                {
                                    ops.push(SessionOp::Follow(row.select));
                                }
                                let said = crate::widgets::sentence(
                                    ui,
                                    &row.sentence,
                                    self.session.doc(),
                                    None,
                                );
                                ops.extend(said.map(SessionOp::Follow));
                            });
                            if let Some(offer) =
                                crate::widgets::offer_controls(ui, &row.offers, &self.theme)
                            {
                                taken = Some(offer);
                            }
                            for (label, select) in row.cells {
                                if ui
                                    .button(label)
                                    .on_hover_text("select this cell of the coincidence")
                                    .clicked()
                                {
                                    ops.push(SessionOp::Follow(select));
                                }
                            }
                        }
                        if let Some(line) = frame::pending_line(report) {
                            ui.separator();
                            crate::widgets::message_toned(
                                ui,
                                line,
                                &self.theme,
                                frame::Tone::Advisory,
                            );
                        }
                        if !report.skipped.is_empty() {
                            ui.separator();
                            // A sentence too, and one whose length grows
                            // with the number of checks turned off.
                            crate::widgets::message_toned(
                                ui,
                                format!(
                                    "not run (severity Off): {}",
                                    report
                                        .skipped
                                        .iter()
                                        .map(ToString::to_string)
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                ),
                                &self.theme,
                                frame::Tone::Advisory,
                            );
                        }
                    }
                }
            });
        match taken {
            Some(crate::widgets::Taken::Op(op)) => self.offered.push(op),
            Some(crate::widgets::Taken::Lead(lead)) => {
                if let Some(notice) =
                    self.drafts
                        .take_lead(lead, &mut self.tools, self.session.committed_doc())
                {
                    self.notices.push(notice);
                }
            }
            None => {}
        }
        self.checks_shown = open;
    }

    /// The controls guide: every gesture the viewport honours and
    /// what it does.
    ///
    /// **The rows are [`InputMap::bindings`]** — the table
    /// [`InputMap::map`] and [`InputMap::pick`] read, of the map this
    /// session resolved from its preferences — so the window lists
    /// what the viewport in front of the reader does, and nothing
    /// here words a binding.
    fn controls_window(&mut self, ctx: &egui::Context, room: egui::Rect) {
        if !self.controls_shown {
            return;
        }
        let mut open = true;
        Floating::Controls
            .window(room)
            .open(&mut open)
            .vscroll(true)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("viewer_controls_guide")
                    .num_columns(2)
                    .striped(true)
                    .show(ui, |ui| {
                        for binding in self.input.bindings {
                            ui.label(binding.gesture());
                            ui.label(binding.action());
                            ui.end_row();
                        }
                    });
            });
        self.controls_shown = open;
    }

    /// The toolbar: a row of the document's controls, and under it a row
    /// of the reads that badge its state followed by the status line.
    ///
    /// **Its height never changes**, and that is what holds the
    /// viewport still under the pointer: everything below the toolbar
    /// is laid out from where it ends, so a toolbar that grew a line
    /// when a tool said something, a badge appeared or a window
    /// narrowed would move the picture between two clicks aimed at it.
    /// So both rows are one line of one fixed height
    /// ([`toolbar_line_height`], which nothing either row holds is
    /// taller than), and the second is drawn whether or not it has
    /// anything to show.
    ///
    /// **The width contract is [`crate::widgets::message_floor`]**
    /// (CHROME, `work/chrome/the-toolbars-controls-run-past-the-panel-
    /// below-a-phone-wide-window.md`). At or above it every control is
    /// inside the panel: the controls a row too narrow for all of them
    /// cannot hold fold into the menu at its end, the least used first
    /// ([`Control::fold_rank`]), and the document's name takes at
    /// most a third of the row. Below it the toolbar is laid out at the
    /// floor and scrolls sideways as one unit. Each row also scrolls on
    /// its own, for what is wider than any folding: the New… form, whose
    /// field and two buttons need more than the floor, and the second
    /// row's sentences. The reads come first on the second row, at its
    /// left, so a red badge is in sight whatever the status line says
    /// after them.
    ///
    /// **No scroll bar**: a bar over a row of controls would take the
    /// clicks aimed at them, so the regions have none and the wheel
    /// scrolls them whichever way it turns; a cue at a clipped edge
    /// says there is more ([`sideways`]). A cancel door in flight sits
    /// in the first row, and it is the ONE exit from a state in which
    /// every other operation refuses [`Refusal::GestureInFlight`],
    /// which is why it is in the panel that is always drawn and never
    /// folds.
    ///
    /// [`Refusal::GestureInFlight`]: crate::session::Refusal::GestureInFlight
    fn toolbar_ui(&mut self, ui: &mut egui::Ui, ops: &mut Vec<SessionOp>, chosen: &mut Theme) {
        let line = toolbar_line_height(ui);
        let laid = ui.available_width().max(crate::widgets::message_floor(ui));
        sideways(ui, "viewer_toolbar", None, |ui| {
            ui.set_min_width(laid);
            fixed_row(ui, laid, line, |ui| {
                sideways(ui, "viewer_toolbar_controls", Some(line), |ui| {
                    ui.set_max_width(f32::INFINITY);
                    ui.horizontal_centered(|ui| self.controls_row(ui, ops, laid));
                });
            });
            // The rule between the rows, across the row and no further.
            let gap = ui.spacing().item_spacing.y.max(6.0);
            let (rule, _) = ui.allocate_exact_size(egui::vec2(laid, gap), egui::Sense::hover());
            ui.painter().hline(
                rule.x_range(),
                rule.center().y,
                ui.visuals().widgets.noninteractive.bg_stroke,
            );
            // The second row: the reads at its left, then the status
            // line. While there is a status the reads take at most half
            // the row, so the line always has room to begin in; each
            // half scrolls on its own.
            fixed_row(ui, laid, line, |ui| {
                let cap = if self.status.is_some() {
                    laid / 2.0
                } else {
                    laid
                };
                sideways_within(ui, "viewer_reads", Some(line), Some(cap), |ui| {
                    ui.set_max_width(f32::INFINITY);
                    ui.horizontal_centered(|ui| self.reads_row(ui, ops, chosen));
                });
                // The status line, after the reads; the row is drawn
                // whether or not there is one, as a row that came and
                // went with the status would move the viewport under the
                // click that put it there.
                if let Some(status) = &self.status {
                    ui.separator();
                    sideways(ui, "viewer_status_line", Some(line), |ui| {
                        ui.set_max_width(f32::INFINITY);
                        ui.horizontal_centered(|ui| {
                            let said = crate::widgets::sentence(
                                ui,
                                status.said(),
                                self.session.doc(),
                                None,
                            );
                            ops.extend(said.map(SessionOp::Follow));
                        });
                    });
                }
            });
        });
    }

    /// **The toolbar's first row**: the document's name and its
    /// controls, `laid` points wide. What the row cannot hold folds
    /// into the menu at its end, in [`Control::fold_rank`]'s order; a
    /// cancel door in flight and the New… form while it is open never
    /// fold, and the name has what is left, a third of the row at most.
    fn controls_row(&mut self, ui: &mut egui::Ui, ops: &mut Vec<SessionOp>, laid: f32) {
        // **The cancel doors**, on this row because that is where a
        // reader whose every edit is being refused already is. They are
        // HERE and not on the field that opened the gesture: the field
        // is what can stop being drawn mid-drag, and a cancel sited on
        // it would vanish with the exit it exists to replace
        // (`session::CancelDoor`). This panel is drawn on every frame
        // whatever the selection, the standing and the layout are.
        //
        // Drawn exactly while the door's own gesture is in flight — the
        // door's `blocked`, the refusal its operation gives with no
        // gesture, is the one test — so the toolbar at rest carries no
        // cancel with nothing to cancel.
        let doors: Vec<_> = self
            .session
            .cancel_doors()
            .into_iter()
            .filter(|door| door.blocked.is_none())
            .collect();
        let form = self.drafts.new_doc_name.is_some();
        let fixed: f32 = doors
            .iter()
            .map(|door| button_width(ui, door.label))
            .sum::<f32>()
            + if form {
                button_width(ui, NEW_DOCUMENT_COMMIT)
                    + button_width(ui, crate::widgets::CANCEL)
                    + NAME_FIELD_MIN
                    + ui.spacing().item_spacing.x
                    // The field's own margin, either side of its text.
                    + 2.0 * ui.spacing().button_padding.x
            } else {
                0.0
            };
        let mut inline: Vec<Control> = Control::ROW
            .into_iter()
            .filter(|&control| !(form && control == Control::New))
            .collect();
        let mut folded: Vec<Control> = Vec::new();
        let needs = |inline: &[Control], folded: &[Control]| {
            fixed
                + inline
                    .iter()
                    .map(|control| button_width(ui, control.label()))
                    .sum::<f32>()
                + if folded.is_empty() {
                    0.0
                } else {
                    button_width(ui, MORE_CONTROLS)
                }
        };
        let mut folding = Control::ROW;
        folding.sort_by_key(|control| control.fold_rank());
        for control in folding {
            if needs(&inline, &folded) <= laid {
                break;
            }
            if let Some(at) = inline.iter().position(|&held| held == control) {
                inline.remove(at);
                folded.push(control);
            }
        }
        folded.sort_by_key(|control| Control::ROW.iter().position(|held| held == control));
        let spare = (laid - needs(&inline, &folded)).max(0.0);
        // The New… form's field takes what is spare, up to its own width;
        // the name has what is left after it.
        let field = if form {
            NAME_FIELD_MIN + (spare).min(120.0 - NAME_FIELD_MIN)
        } else {
            0.0
        };
        let named =
            (spare - (field - NAME_FIELD_MIN) - ui.spacing().item_spacing.x).min(laid / 3.0);
        // What is OPEN, not what the program is called: the window title
        // already carries the application's name, and a toolbar that
        // repeats it tells a user nothing they cannot see in their own
        // title bar. The user chose it, so it is cut short, whole on
        // hover.
        if named >= ui.spacing().interact_size.y {
            let height = ui.available_height();
            ui.allocate_ui(egui::vec2(named, height), |ui| {
                ui.add(egui::Label::new(document_name(self.session.backing())).truncate());
            });
        }
        if form {
            self.new_document_form(ui, ops, field);
        }
        for door in doors {
            if ui.button(door.label).clicked() {
                ops.push(door.op);
            }
        }
        for control in inline {
            self.control_ui(ui, ops, control);
        }
        if !folded.is_empty() {
            ui.menu_button(MORE_CONTROLS, |ui| {
                for control in folded {
                    self.control_ui(ui, ops, control);
                }
            })
            .response
            .on_hover_text("more controls");
        }
    }

    /// **The New… form**: one name field, `width` points wide. The field
    /// is a draft; the op is emitted only by its commit, gated on
    /// `Refusal::new_document_name`, the door's own name check, so the
    /// button cannot offer a click the door refuses. Out of it the
    /// button shows that refusal's own words.
    fn new_document_form(&mut self, ui: &mut egui::Ui, ops: &mut Vec<SessionOp>, width: f32) {
        let Some(name) = self.drafts.new_doc_name.as_mut() else {
            return;
        };
        crate::widgets::door_field(
            ui,
            egui::TextEdit::singleline(name)
                .hint_text("document name")
                .desired_width(width),
            egui::Id::new(NEW_DOCUMENT_FIELD),
        );
        let named = Refusal::new_document_name(name).map(|named| named.as_str().to_owned());
        let blocked = named.as_ref().err().map(crate::shown);
        let closing =
            crate::widgets::commit_row(ui, NEW_DOCUMENT_COMMIT, blocked.as_deref(), |_| {});
        if closing.commit
            && let Ok(name) = named
        {
            ops.push(SessionOp::NewDocument { name });
        }
        if closing.commit || closing.cancel {
            self.drafts.new_doc_name = None;
        }
    }

    /// **One of the toolbar's controls**, on its row or in the menu a
    /// narrow row folds it into: the same control either way.
    fn control_ui(&mut self, ui: &mut egui::Ui, ops: &mut Vec<SessionOp>, control: Control) {
        // With confidently NO backend the dialogs are disabled UP FRONT
        // with the reason as their tooltip, because a dead click is
        // exactly the silent failure #1097 reported. **That tooltip is
        // the whole surface** — why it is the only one is the viewer
        // README's, under *"A missing file-chooser backend is not on the
        // line at all"*. Under a plausibly-present backend a dialog
        // handing back `None` is a genuine cancel, which says nothing.
        let no_chooser = self.chooser.unusable();
        let dialog = |ui: &mut egui::Ui, label: &str| match no_chooser {
            Some(reason) => ui
                .add_enabled(false, egui::Button::new(label))
                .on_disabled_hover_text(reason),
            None => ui.button(label),
        };
        match control {
            Control::New => {
                if crate::widgets::door(ui, control.label()).clicked() {
                    self.drafts.new_doc_name = Some(String::new());
                    crate::widgets::open_door(ui.ctx(), egui::Id::new(NEW_DOCUMENT_FIELD));
                }
            }
            Control::Open => {
                if dialog(ui, control.label()).clicked() {
                    // Unreachable on wasm — `chooser` is `Absent` there,
                    // so the button is disabled and never reports a
                    // click — but unreachable code still has to compile,
                    // and `Self::file_dialog` does not exist on that
                    // target. The `cfg` is on the BODY rather than the
                    // button so the browser build still shows the
                    // control and its disabled reason, which is the
                    // #1125 posture: a door that cannot open says so, it
                    // does not vanish.
                    #[cfg(not(target_family = "wasm"))]
                    if let Some(path) = self.file_dialog(FileDialog::Open) {
                        ops.push(SessionOp::Open(path));
                    }
                }
            }
            // Save writes at the session's own path and needs no dialog;
            // with no path it is Save As….
            Control::Save => {
                let save = match self.session.path() {
                    None => dialog(ui, control.label()),
                    Some(_) => ui.button(control.label()),
                };
                if save.clicked() {
                    let path = self.session.path().map(std::path::Path::to_path_buf);
                    // The dialog is unreachable on wasm, for the reason
                    // the Open… arm above states.
                    #[cfg(not(target_family = "wasm"))]
                    let path = path.or_else(|| self.file_dialog(FileDialog::SaveAs));
                    if let Some(path) = path {
                        ops.push(SessionOp::Save(path));
                    }
                }
            }
            Control::SaveAs => {
                if dialog(ui, control.label()).clicked() {
                    // Unreachable on wasm, for the reason the Open… arm
                    // above states.
                    #[cfg(not(target_family = "wasm"))]
                    if let Some(path) = self.file_dialog(FileDialog::SaveAs) {
                        ops.push(SessionOp::Save(path));
                    }
                }
            }
            // **The history controls**, drawn at rest as well, and
            // disabled rather than absent when they can do nothing: the
            // refusal the step would be answered with decides both
            // whether the button is live and what it says while it is
            // not (`Refusal::nothing_to_step`). These two buttons are the
            // only hand that pushes `SessionOp::Undo` or
            // `SessionOp::Redo`, so a sentence they do not show is one no
            // reader ever meets — and the refusal names ITS OWN
            // direction, because a redo waiting on the branch the cursor
            // just left makes a sentence about both false of the half
            // that is live.
            Control::Undo | Control::Redo => {
                let (direction, op) = if control == Control::Undo {
                    (Step::Undo, SessionOp::Undo)
                } else {
                    (Step::Redo, SessionOp::Redo)
                };
                let blocked = Refusal::nothing_to_step(self.session.history(), direction);
                if refusable_button(ui, control.label(), blocked.as_ref()) {
                    ops.push(op);
                }
            }
            Control::ZoomToFit => {
                if ui
                    .button(control.label())
                    .on_hover_text("frame the whole model in the viewport")
                    .clicked()
                {
                    // The toolbar has no pane rectangle, so it asks for a
                    // fit rather than performing one; the viewport takes
                    // it at the real aspect.
                    self.pending_fit = true;
                }
            }
            Control::Controls => {
                if ui
                    .button(control.label())
                    .on_hover_text("what each pointer gesture does in the viewport")
                    .clicked()
                {
                    self.controls_shown = !self.controls_shown;
                }
            }
        }
    }

    /// **The toolbar's second row, before its status line**: the reads
    /// that badge the document's state, the reddest at the left — the
    /// nodes that failed, the product's verdict and its recourse — then
    /// the evaluation's progress, the standing choices, the at-rest
    /// verdict and the checks, the display budget's δ, the palette
    /// picker and what it says about the preferences, and the display
    /// seams' badges.
    fn reads_row(&mut self, ui: &mut egui::Ui, ops: &mut Vec<SessionOp>, chosen: &mut Theme) {
        // **The reads, one draw each.** Each is a function of
        // the typed value it reads — including its silence,
        // which is what lets a row assert the `None`
        // — and each states its own tone and affordance, so
        // nothing about how a badge looks is decided here
        // (`frame::Badge`).
        //
        // The nodes the landed run failed, each a link that selects
        // the node and so opens its status: the row can be scrolled
        // away while the picture loses the geometry, and this
        // stands until a run lands without them.
        if let Some(badge) = frame::failed_badge(self.session.landed_pair()) {
            draw_badge(ui, &self.theme, &badge, self.session.doc(), ops);
        }
        // The gather's verdict, for the landed pair. **A read
        // a reader consults, so a badge** — the line beside it
        // carries what just happened and is cleared by the next
        // acting batch, while "the product on screen does not
        // gather" is true until another pair lands.
        //
        // Which faults reach it is `frame::badge_site`'s.
        if let Some((landed, _)) = self.session.landed_pair()
            && let Some(badge) = frame::product_badge(self.session.product_fault(), landed)
        {
            draw_badge(ui, &self.theme, &badge, self.session.doc(), ops);
            // Its recourse beside it, read off the run only while it
            // is the committed document's. A product that reads
            // nothing yet is no fault and has no badge, so the
            // bodies a new document has made are offered to the
            // product in the Checks window and their own Properties,
            // never as a row of buttons here.
            if let Some(ran) = self
                .session
                .current()
                .and_then(|current| current.gather_refusal())
            {
                let offers = crate::recourse::offers(crate::recourse::Failure::Run(ran)).drawn;
                if let Some(crate::widgets::Taken::Op(op)) =
                    crate::widgets::offer_controls(ui, &offers, &self.theme)
                {
                    self.offered.push(op);
                }
            }
        }
        // The indicator is a READ of session state, and the
        // buttons beside it are the shipped token and its pair.
        // Neither knows whether a thread is involved.
        //
        // ONE indicator for one wait: `progress` ranks what
        // the session owes against what the index seam is
        // doing, so the toolbar never lights two spinners for
        // the same moment.
        match self.progress() {
            Some(frame::Progress::Evaluating) => {
                ui.separator();
                ui.spinner();
                ui.label("evaluating…");
                if ui.button(crate::widgets::CANCEL).clicked() {
                    ops.push(SessionOp::CancelEvaluation);
                }
                // A background result is not a user event, so
                // nothing else would wake the frame loop to
                // collect it.
                ui.ctx().request_repaint();
            }
            Some(frame::Progress::Canceled { index }) => {
                let indexing = index == IndexSeam::Building;
                ui.separator();
                // The recourse is UNCONDITIONAL: the cancel is
                // what the reader has to act on, and an index
                // build behind it must not take the button
                // away for the seconds it runs. The spinner
                // reads left of the label because that is
                // where the other two arms put theirs.
                if indexing {
                    ui.spinner();
                }
                // Two clauses in a wrapping row, so a sentence:
                // `widgets::message`.
                crate::widgets::message(ui, CANCELED_LINE);
                let offers = crate::recourse::offers(crate::recourse::Failure::Canceled).drawn;
                if let Some(crate::widgets::Taken::Op(op)) =
                    crate::widgets::offer_controls(ui, &offers, &self.theme)
                {
                    ops.push(op);
                }
                if indexing {
                    ui.weak("indexing…")
                        .on_hover_text(crate::pickcache::NotIndexed::Building.to_string());
                    ui.ctx().request_repaint();
                }
            }
            // No Re-evaluate beside it: the same document runs out
            // at the same family again.
            Some(frame::Progress::Exhausted { index, out }) => {
                ui.separator();
                if index == IndexSeam::Building {
                    ui.spinner();
                    ui.ctx().request_repaint();
                }
                crate::widgets::message(ui, exhausted_line(self.session.doc(), out));
            }
            // No Cancel button beside it, and that is the
            // seam's promise showing through the chrome: the
            // build cannot be stopped, only outrun by a newer
            // one (`evalseam`, the index seam).
            Some(frame::Progress::Indexing) => {
                ui.separator();
                ui.spinner();
                ui.label("indexing…")
                    .on_hover_text(crate::pickcache::NotIndexed::Building.to_string());
                ui.ctx().request_repaint();
            }
            None => {}
        }
        // The choices a refused save or offer left standing, each
        // until it is answered or dismissed.
        standing_controls(ui, &mut self.standing_save, &self.theme, &mut self.offered);
        standing_controls(ui, &mut self.standing_offer, &self.theme, &mut self.offered);
        // The at-rest badge, when the session took one
        // (`DocSession::at_rest`): the verification verdict
        // living past the commit.
        if let Some(badge) = frame::at_rest_badge(self.session.at_rest()) {
            draw_badge(ui, &self.theme, &badge, self.session.doc(), ops);
        }
        // The advisory checks. It REPORTS: the scene below is
        // drawn either way, because a product whose copies
        // interpenetrate renders a picture that looks almost
        // right and the finding is the only thing that says
        // otherwise. The badge OPENS the window the findings'
        // own sentences live in, and what a click means is
        // this call site's — which is why the draw hands the
        // response back rather than naming a window.
        let refused = self
            .session
            .checks_refusal()
            .zip(self.session.landed_pair())
            .map(|(refusal, (doc, _))| crate::tree::said(&refusal.spoken(doc)));
        let checks = frame::checks_badge(self.session.checks(), refused.as_deref());
        if draw_badge(ui, &self.theme, &checks, self.session.doc(), ops).clicked() {
            self.checks_shown = !self.checks_shown;
        }
        // The display budget's: shown while the δ on screen is
        // the one the budget CHOSE when the document opened,
        // and gone the moment the user picks their own.
        if let Some(badge) = frame::delta_badge(
            self.derived.budget_delta.as_ref(),
            self.session.notation().length,
        ) {
            draw_badge(ui, &self.theme, &badge, self.session.doc(), ops);
        }
        // The palette picker. Every registered theme, by the name
        // `crate::theme` gives it — the registry IS the menu, so a
        // theme cannot be shipped and left unreachable. A menu
        // button, which takes the width of its label alone; the label
        // says what it chooses, since a bare palette name among the
        // badges reads as one more of them.
        ui.menu_button(theme_label(chosen), |ui| {
            for theme in Theme::ALL {
                ui.selectable_value(&mut *chosen, *theme, theme.name);
            }
        })
        .response
        .on_hover_text("choose the colour theme");
        // **Beside the picker**: it is the only badge that is about a
        // control rather than about the document or the picture, and
        // a reader deciding whether a choice will survive the session
        // needs it where the choice is made. It is drawn whether or
        // not anything has been picked yet, because a standing fact
        // is worth knowing BEFORE the choice, and it is drawn once
        // because it is a read rather than an answer to the switch.
        if let Some(badge) = frame::prefs_badge(self.store.unusable().as_ref()) {
            draw_badge(ui, &self.theme, &badge, self.session.doc(), ops);
        }
        // **The three display seams that hold a refusal.**
        // Each is a read of held state — the scene fault kept
        // until a rebuild lands, the pick cache's own held
        // refusal or the copies its index could not draw, the
        // projection the viewport could not form — so each stands
        // for as long as what it reads holds, rather than until the
        // next acting batch sweeps a line. What a pick aimed at the missing index gets is
        // still the line's, because that is an outcome
        // (`frame::unindexed_refusal`).
        for badge in [
            frame::scene_badge(self.scene_fault.as_ref()),
            frame::index_badge(
                self.picks.error(),
                self.picks.index(),
                self.session.landed_pair(),
            ),
            frame::projection_badge(self.projection_fault.as_ref()),
        ]
        .into_iter()
        .flatten()
        {
            draw_badge(ui, &self.theme, &badge, self.session.doc(), ops);
        }
        // **The committed profiles the last drawn frame drew
        // nothing of.** Not one of the three above: those hold a
        // refusal until the seam they name succeeds, and this is a
        // count the frame re-takes. A profile left out of the
        // picture is otherwise a document without it.
        if let Some(badge) = frame::profiles_badge(self.viewport_reads.profiles_undrawn) {
            draw_badge(ui, &self.theme, &badge, self.session.doc(), ops);
        }
        // And the held edges the mark could not tell held or not.
        if let Some(badge) = frame::held_edges_badge(
            self.viewport_reads.held_edges_refused.as_ref(),
            self.session.landed_pair().map(|(doc, _)| doc),
        ) {
            draw_badge(ui, &self.theme, &badge, self.session.doc(), ops);
        }
        // The door's answer, the certified clearances and a
        // `range?` run's answer are background results too; they
        // change the Checks window, its badge, the graph's boxes and
        // the properties pane, not the picture, so a slower wake
        // than a spinner's is enough.
        if self.session.proving() || self.session.certifying() || self.session.ranging() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

impl eframe::App for ViewerApp {
    /// Between one frame and the next: what egui holds that takes an
    /// Escape ([`crate::widgets::escape::between_frames`]).
    fn raw_input_hook(&mut self, ctx: &egui::Context, _raw_input: &mut egui::RawInput) {
        crate::widgets::escape::between_frames(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Before anything is drawn: every told run a frame draws is said
        // in it.
        crate::widgets::hold_working_notation(ui.ctx(), self.session.notation());
        if core::mem::take(&mut self.derived.release_focus) {
            crate::widgets::let_go_of_the_focused_edit(ui.ctx());
        }
        self.sync_scene();
        let mut ops: Vec<SessionOp> = Vec::new();
        // The palette the chrome may switch to this frame. Collected
        // like `ops` and applied after the closures rather than
        // written through `self` inside one — a theme change is
        // application state, never a `SessionOp`, because no palette
        // has ever changed what a document says.
        let mut chosen = self.theme;

        // **The toolbar's ops go after the panes'.** The toolbar is drawn
        // first, but a click on it is what takes the focus from a pane's
        // field, so that field's commit (formed in the panes below, this
        // same frame) is the change the person made first: Undo, Redo or
        // Save act on the document with it.
        let mut toolbar_ops: Vec<SessionOp> = Vec::new();
        let toolbar = egui::Panel::top("viewer_toolbar").show(ui, |ui| {
            self.toolbar_ui(ui, &mut toolbar_ops, &mut chosen);
        });
        let below_toolbar = floating_window_room(ui.ctx().content_rect(), toolbar.response.rect);

        if chosen != self.theme {
            self.theme = chosen;
            apply_polarity(ui.ctx(), chosen.polarity);
            self.remember_prefs();
        }

        let display = self.display_view();
        let toggles = self.session.toggles();
        // **The preview is taken once, before the panes draw**, from
        // the drafts as they stand — so the panel's refusal line, the
        // viewport's wireframe and its construction are views of one
        // replay rather than replays that could disagree.
        //
        // It is therefore one frame behind an edit made DURING this
        // frame, which the repaint request below closes: the loops
        // are compared afterwards and a frame that changed them asks
        // for another, so the picture catches up on the next one
        // rather than waiting for the next input event.
        //
        // The edit draft is brought up to the document FIRST: a
        // selection that left its node drops it, and an undo that
        // changed its program reloads it — so the preview taken below
        // is of the draft the pane is about to show, not last frame's.
        self.drafts.sync_profile_edit(
            self.session.committed_doc(),
            self.session.selection().node(),
        );
        let held = self
            .drafts
            .door_loops(self.session.doc(), self.session.tol());
        let (tol, delta) = (self.session.tol(), self.delta.get());
        let (edit_preview, edit_built) = held
            .as_ref()
            .filter(|_| self.profile_drawn.edit)
            .zip(
                self.drafts
                    .profile_edit
                    .as_ref()
                    .and_then(|edit| self.edited_plane(edit.node, &display)),
            )
            .map(|(held, plane)| sketch::drawn(plane, &held.loops, tol, delta))
            .map_or((None, None), |(preview, built)| {
                (Some(preview), Some(built))
            });
        // A traced path runs onto the trace at evaluation, which no
        // replay here can draw: the profile-on-a-face form shows the trace.
        let landed = self.session.evaluation_arc().cloned();
        if let Some(latches) = self
            .drafts
            .trace_wanted(self.profile_drawn.create, landed.as_ref())
        {
            let read = self.session.sketch_trace(&latches.0, &latches.1);
            self.drafts.show_trace(latches, landed.as_ref(), read);
        }
        let profile_previews = ProfileDoors {
            create: self.traced_preview(&display).map(Ok),
            edit: edit_preview,
        };
        let profile_constructions = ProfileDoors {
            create: None,
            edit: edit_built,
        };
        // The committed node the edit door is previewing in its place,
        // with what that preview draws: the committed-profile lane
        // leaves the node out, and the pick and the marks read it by
        // the preview's outline.
        let display = display.previewing(
            self.drafts
                .edited_in_place(
                    profile_previews.edit.as_ref(),
                    self.session.committed_doc(),
                    self.session.landed_pair().map(|(doc, _)| doc),
                )
                .map(|node| {
                    let drawn = profile_previews.edit.as_ref().and_then(|p| p.as_ref().ok());
                    crate::display::PreviewedProfile::of(node, drawn)
                }),
        );
        let mut profile_drawn = ProfileDoors::<bool>::default();
        let mut row_hovered = None;
        let mut step_edited = None;
        // **Zeroed here, every frame: after the toolbar has read last
        // frame's value and before the panes draw.** A frame the
        // viewport does not draw at all is a frame it found nothing in,
        // and this is where that is said rather than left to whatever
        // the last drawn frame found.
        self.viewport_reads = ViewportReads::default();
        let mut delta_request: Option<DisplayTolerance> = None;
        let mut graph_wanted: Option<f32> = None;
        let mut variables_wanted: Option<f32> = None;
        let mut split_dragged = self.split_dragged;
        // The working notation the panes read and the forms' pickers
        // write, taken from the session and given back after the
        // layout like the palette: a pick is a person's preference,
        // never a `SessionOp`, because it changes nothing a document
        // says.
        let mut notation = self.session.notation();
        let failed_rows = self.session.failed_rows();
        // **The tiles stand on the chrome's own ground.** `no_frame`
        // alone gives the panes no background at all, which does not
        // leave them transparent onto something sensible: it leaves
        // them on eframe's window clear colour, a near-black constant
        // (`App::clear_color`'s default) that no `Visuals` ever
        // touches. Every pane in the side panel was therefore drawn on
        // black under all three palettes, so the light themes put dark
        // text on it and could not be read.
        //
        // `Frame::NONE.fill(panel_fill)` is the narrow fix: NONE keeps
        // the zero margin the tiles need to reach the window edge, and
        // `panel_fill` is the same ground the toolbar above them
        // already stands on — so the chrome follows [`Polarity`]
        // through the toolkit's visuals, exactly as
        // [`apply_polarity`] intends, instead of one panel escaping it.
        egui::CentralPanel::no_frame()
            .frame(egui::Frame::NONE.fill(ui.visuals().panel_fill))
            .show(ui, |ui| {
                let mut behavior = ViewerBehavior {
                    session: &self.session,
                    delta: self.delta,
                    budget_delta: self.derived.budget_delta,
                    scene: &self.scene,
                    index: self.picks.index(),
                    scene_key: self.scene_key.clone(),
                    indexing: self.picks.index_seam(self.fit.as_ref()),
                    revision: self.revision,
                    camera: &mut self.camera,
                    input: self.input,
                    theme: self.theme,
                    notation: &mut notation,
                    drafts: &mut self.drafts,
                    unseen_display: &display,
                    site: &self.site,
                    failed_rows: &failed_rows,
                    toggles: &toggles,
                    tools: &mut self.tools,
                    part_chooser: &mut self.part_chooser,
                    floating_room: below_toolbar,
                    profile_previews: &profile_previews,
                    profile_constructions: &profile_constructions,
                    profile_drawn: &mut profile_drawn,
                    profile_was_drawn: self.profile_drawn,
                    row_hovered: &mut row_hovered,
                    row_was_hovered: self.row_hovered,
                    graph: &mut self.graph,
                    step_edited: &mut step_edited,
                    step_note: self.step_note,
                    pending_fit: &mut self.pending_fit,
                    projection_fault: &mut self.projection_fault,
                    viewport_reads: &mut self.viewport_reads,
                    notices: &mut self.notices,
                    status: &mut self.status,
                    id_answer: &self.id_answer,
                    id_log: &mut self.id_log,
                    ops: &mut ops,
                    offered: &mut self.offered,
                    delta_request: &mut delta_request,
                    graph_wanted: &mut graph_wanted,
                    variables_wanted: &mut variables_wanted,
                    split_dragged: &mut split_dragged,
                };
                // Everything that can be made, on one line under the
                // toolbar and over every pane. It never wraps: a window
                // narrower than the line scrolls it sideways as one
                // unit, as the toolbar does.
                egui::Panel::top("create_bar").show(ui, |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt("create_bar")
                        .show(ui, |ui| behavior.create_bar_ui(ui));
                });
                self.tree.ui(&mut behavior, ui);
            });
        ops.append(&mut toolbar_ops);
        self.checks_window(ui.ctx(), below_toolbar, &mut ops);
        self.controls_window(ui.ctx(), below_toolbar);
        if notation != self.session.notation() {
            self.session.set_notation(notation);
            self.remember_prefs();
        }
        self.profile_drawn = profile_drawn;
        self.row_hovered = row_hovered;
        // The focus is built before the panes draw, so a step taken
        // up or let go of this frame is lit by the next one.
        if step_edited != self.step_edited {
            ui.ctx().request_repaint();
        }
        self.step_edited = step_edited;
        // An edit made while the panes drew leaves the preview a
        // frame behind. Asking for a repaint is what makes that one
        // frame rather than "until the next input event".
        let now = self
            .drafts
            .door_loops(self.session.doc(), self.session.tol());
        let moved = profile_drawn.edit
            && match (held, now) {
                (Some(before), Some(now)) => !before.previews_as(&now),
                (None, None) => false,
                _ => true,
            };
        if moved || self.placement_preview() != self.scene_placing {
            ui.ctx().request_repaint();
        }
        // Read AFTER the frame drew, and before anything writes a
        // share back: a divider dragged this frame has already set the
        // flag, so the auto-size below stands down on the same frame
        // the user's mouse moved rather than one frame later, having
        // overwritten it once.
        self.split_dragged = split_dragged;
        if !self.split_dragged {
            self.fit_model_stack(graph_wanted, variables_wanted);
        }
        if let Some(delta) = delta_request {
            self.set_delta(delta);
        }

        // The open tool consumes the selection vocabulary: a pick this
        // frame produced is ALSO held as a tool pick (the
        // GUI plan's two-sequential-picks ruling — the same single-select value,
        // copied into tool state). Which vocabulary each tool reads is
        // `Tools::feed`'s to know, and a pick a tool DECLINED comes
        // back as a notice through the same door as a survival drop.
        // A declined pick answers an act the user aimed at the
        // document, like every other rank-2 notice this frame.
        let declined = self.tools.feed(
            self.session.doc(),
            self.picks.index_or_why(self.fit.as_ref()),
            &ops,
        );
        // A pick that asked the placement editor for Place commits it
        // in the batch of the click that asked.
        let named = |tools: &crate::tools::Tools| {
            tools
                .placement()
                .and_then(|tool| tool.asking())
                .is_some_and(|ask| matches!(ask, crate::placement::PlaceAsk::Name { .. }))
        };
        let was_named = named(&self.tools);
        ops.extend(self.tools.take_place(self.session.committed_doc()));
        // The pick that asks for a name is the click that opens its field.
        if !was_named && named(&self.tools) {
            crate::widgets::open_door(
                ui.ctx(),
                egui::Id::new(crate::pane::create::PLACE_SHARE_FIELD),
            );
        }
        let landed = self.session.landed_pair();
        self.notices.extend(
            declined
                .iter()
                .map(|notice| frame::tool_notice(notice, landed)),
        );

        self.perform_batch(ops);
        // Last in the frame, after every other reader of Escape has
        // drawn (`widgets::escape`).
        if crate::widgets::escape::unclaimed(ui.ctx()) {
            self.close_floating_windows();
        }
    }

    /// What the window is cleared to before a single panel paints.
    ///
    /// The trait's default is a hard-coded near-black at 180/255
    /// alpha — a constant that does not read the `Visuals` it is
    /// handed, so it stays black under a light palette and
    /// translucent under every one. Both are wrong here: the chrome
    /// states its ground through [`Polarity`], and a viewer that let
    /// the desktop show through its panels would be reporting a
    /// transparency nobody asked for.
    ///
    /// The same `panel_fill` the central panel above fills with, so
    /// the clear and the panel agree and no seam can appear between
    /// them.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }
}

/// **What the viewport found while it drew one frame**: the per-frame,
/// unlatched reads the toolbar badges, one [`crate::frame`] badge door
/// per member.
///
/// `Default` is the frame the viewport did not draw. The frame entry
/// point (`<ViewerApp as eframe::App>::ui`) resets the whole value to
/// it before the panes draw, so a member says what the LAST frame found
/// and never what an earlier one did: a viewport dragged shut or tabbed
/// away reports nothing. That reset names no member, so a member added
/// here is zeroed by the line that zeroes the rest.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct ViewportReads {
    /// How many committed profiles the viewport drew nothing of
    /// (`crate::sketch::CommittedProfiles::undrawn`), for
    /// [`frame::profiles_badge`].
    pub(crate) profiles_undrawn: usize,
    /// What the index could not name on the held edge set's body
    /// (`marks::EdgeOverlay::held_refused`), for
    /// [`frame::held_edges_badge`].
    pub(crate) held_edges_refused: Option<frame::Spelled<EdgeNamesRefused>>,
}

/// The `Behavior` egui_tiles renders panes through: a borrow of the
/// application's state for the duration of one frame.
pub(crate) struct ViewerBehavior<'a> {
    pub(crate) session: &'a DocSession,
    /// The δ the picture is drawn at.
    pub(crate) delta: DisplayTolerance,
    /// Set while `delta` is the one the triangle budget chose when the
    /// document opened, rather than one the user picked.
    pub(crate) budget_delta: Option<crate::scene::FittedDelta>,
    pub(crate) scene: &'a Arc<SceneMesh>,
    pub(crate) index: Option<&'a PickIndex>,
    /// The index identity the `scene` above carries (`ViewerApp::
    /// scene_key`), for the reads of `index` that are about the
    /// PICTURE rather than about the document.
    pub(crate) scene_key: Option<PictureKey>,
    /// Whether an index for the picture this frame WANTS is on its way
    /// — the other half of what `index: None` means, and the half that
    /// decides which sentence a refused pick gets
    /// ([`crate::pickcache::NotIndexed`]). The same value the toolbar's
    /// progress state reads, from the same door, so a click and the
    /// spinner cannot describe one wait two ways.
    pub(crate) indexing: IndexSeam,
    pub(crate) revision: u64,
    pub(crate) camera: &'a mut Camera,
    pub(crate) input: InputMap,
    /// The palette this frame draws with; `Copy`, because a theme is
    /// a small value and the frame must not be able to change it.
    pub(crate) theme: Theme,
    /// The working notation ([`crate::props::Notation`]) every value
    /// nobody wrote reads in this frame; the creation forms' unit
    /// pickers write it, and the app hands a changed one to the session
    /// and the preferences after the layout.
    pub(crate) notation: &'a mut crate::props::Notation,
    pub(crate) drafts: &'a mut Drafts,
    /// **The display snapshot this frame draws and picks under, before
    /// any camera sees it**: its [`DisplayView::screen`] is `None`. The
    /// viewport reads it as it stands only for what is drawn at its own
    /// size ahead of the camera's fold (the committed outlines and the
    /// datums' unit drawings), and every reader after the fold reads the
    /// snapshot the viewport sees through the settled camera
    /// ([`DisplayView::seen_through`]), a binding that exists only once
    /// the camera does.
    pub(crate) unseen_display: &'a DisplayView,
    /// Where every failure's site is lit this frame
    /// ([`ViewerApp::sync_scene`], `marks::site`).
    pub(crate) site: &'a marks::SiteMark,
    /// Each failed node's row, built once this frame
    /// ([`crate::session::DocSession::failed_rows`]): every callout,
    /// status section and lead's field reads its failure from here.
    pub(crate) failed_rows: &'a [(pncad::document::RecipeNodeId, crate::tree::TreeRow)],
    /// Every show/hide toggle, read once over the committed document:
    /// what the View pane lists and the Properties pane's checkboxes
    /// read.
    pub(crate) toggles: &'a crate::display::Toggles,
    /// The modal tools, at most one open.
    pub(crate) tools: &'a mut Tools,
    /// The `Add part…` chooser, if open.
    pub(crate) part_chooser: &'a mut Option<PartChooser>,
    /// Where a floating window may sit ([`floating_window_room`]).
    pub(crate) floating_room: egui::Rect,
    /// What each door of the profile editor's loops would draw, taken
    /// once for the frame: the panel says what it refuses and the
    /// viewport draws what it replayed, from ONE reading.
    ///
    /// `None` is "no preview was taken this frame" — the frame a door
    /// first comes on screen, before the latch below has told anyone
    /// to take one. Distinct from `Some(Ok(empty))`, which is a
    /// preview that WAS taken and drew nothing, and which the form is
    /// entitled to say so about.
    pub(crate) profile_previews: &'a ProfileDoors<Option<Result<ProfilePreview, PreviewError>>>,
    /// What each door's fillet steps construct, taken with its
    /// preview ([`sketch::drawn`]) and drawn whether or not the preview
    /// is. `None` where no preview was taken.
    pub(crate) profile_constructions: &'a ProfileDoors<Option<sketch::Construction>>,
    /// Set by each door's editor while it draws; read next frame.
    pub(crate) profile_drawn: &'a mut ProfileDoors<bool>,
    /// What [`Self::profile_drawn`] said on the last frame: which doors
    /// are on screen, the one read every preview and mark of a door
    /// follows.
    pub(crate) profile_was_drawn: ProfileDoors<bool>,
    /// Set by the graph to the node whose box the pointer is over while
    /// it draws; read next frame.
    pub(crate) row_hovered: &'a mut Option<pncad::document::RecipeNodeId>,
    /// What [`Self::row_hovered`] said on the last frame: the node whose
    /// clearance witness the viewport marks as hovered.
    pub(crate) row_was_hovered: Option<pncad::document::RecipeNodeId>,
    /// Where the Recipe graph pane looks ([`ViewerApp`]'s `graph`).
    pub(crate) graph: &'a mut crate::pane::graph::GraphView,
    /// Set by the profile editor to the step being edited while it
    /// draws; the focus reads it next frame ([`marks::panel_focus`]).
    pub(crate) step_edited: &'a mut Option<marks::EditedStep>,
    /// What the editor says under the step it held on the last frame
    /// ([`marks::PanelFocus::note`]), with the step it is about.
    pub(crate) step_note: Option<marks::HeldNote>,
    pub(crate) pending_fit: &'a mut bool,
    /// Where the viewport leaves a view matrix it could not form, for
    /// [`frame::projection_badge`] to read: a read of the camera, so
    /// the pane holds it rather than writing a sentence the toolbar
    /// had already painted past and the next accepted act would
    /// sweep.
    pub(crate) projection_fault: &'a mut Option<CameraError>,
    /// What the viewport finds while it draws this frame, for the
    /// toolbar to badge next frame ([`ViewerApp::viewport_reads`]).
    /// Defaulted by the frame entry point before the panes draw, so no
    /// writer has to clear it.
    pub(crate) viewport_reads: &'a mut ViewportReads,
    /// **What this frame's panes have to SAY**, joined and ranked by
    /// [`frame::frame_status`] with everything else the frame
    /// produced. A pane that assigned `status` instead had no way to
    /// say "I have nothing to add", and its sentence was erased by the
    /// batch this frame accepted before it was ever painted —
    /// `perform_batch` runs after the panes have drawn.
    pub(crate) notices: &'a mut Vec<frame::Message>,
    /// The line itself, for the one thing a notice cannot do: RETIRE a
    /// sentence. [`crate::frame::cursor_status`] and a clean camera fold expire
    /// what they last said and add nothing, so neither retirement is
    /// ranked: [`frame::deliver`], the one door a policy's verdict
    /// fits, writes each retirement here and sends a refused fold's
    /// news to `notices` above ([`crate::pane::viewport`]: `land`, and
    /// the id pass).
    pub(crate) status: &'a mut Option<frame::Message>,
    pub(crate) id_answer: &'a IdChannel,
    pub(crate) id_log: &'a mut IdQueryLog,
    pub(crate) ops: &'a mut Vec<SessionOp>,
    /// The document-editing offers the panes' controls took this frame
    /// ([`ViewerApp`]'s `offered`).
    pub(crate) offered: &'a mut Vec<SessionOp>,
    /// A δ the View pane's field committed this frame. The pane holds
    /// a borrow of the app, not the app, so it hands the δ back for
    /// [`ViewerApp::set_delta`] to apply.
    pub(crate) delta_request: &'a mut Option<DisplayTolerance>,
    /// The height the recipe graph wants this frame, once it has drawn
    /// (`pane::graph`'s `GraphClicks::wanted`).
    pub(crate) graph_wanted: &'a mut Option<f32>,
    /// The height the Variables pane's rows want this frame, once it
    /// has drawn.
    pub(crate) variables_wanted: &'a mut Option<f32>,
    /// Set when the user resized a tile themselves.
    pub(crate) split_dragged: &'a mut bool,
}

impl egui_tiles::Behavior<Pane> for ViewerBehavior<'_> {
    fn tab_title_for_pane(&mut self, pane: &Pane) -> egui::WidgetText {
        match pane {
            Pane::Viewport => "Viewport".into(),
            Pane::Graph => GRAPH_TAB_TITLE.into(),
            Pane::Properties => "Properties".into(),
            Pane::Variables => VARIABLES_TAB_TITLE.into(),
            Pane::View => "View".into(),
        }
    }

    /// The title of any TILE, container as well as pane.
    ///
    /// egui_tiles titles an unnamed container by its layout direction,
    /// so the graph/Properties stack came up as `Vertical` — the
    /// name of a split rather than of anything in it. That stack
    /// ([`model_stack`]) is the document's model and says so. Every
    /// other tile falls through to the same defaults the trait would
    /// have used.
    fn tab_title_for_tile(&mut self, tiles: &Tiles<Pane>, tile_id: TileId) -> egui::WidgetText {
        if model_stack(tiles) == Some(tile_id) {
            return MODEL_TAB_TITLE.into();
        }
        match tiles.get(tile_id) {
            Some(Tile::Pane(pane)) => self.tab_title_for_pane(pane),
            Some(Tile::Container(container)) => container_kind_title(container.kind()).into(),
            None => "MISSING TILE".into(),
        }
    }

    /// A layout edit the USER made.
    ///
    /// The one that matters here is a resize: from the first time
    /// someone drags the graph/Properties divider, the split is theirs
    /// and [`ViewerApp::fit_graph_share`] stops touching it.
    /// Auto-sizing is a default, and a default that argues with a
    /// mouse is a bug.
    fn on_edit(&mut self, edit_action: EditAction) {
        if edit_action == EditAction::TileResized {
            *self.split_dragged = true;
        }
    }

    fn pane_ui(&mut self, ui: &mut egui::Ui, tile_id: TileId, pane: &mut Pane) -> UiResponse {
        // The viewport IS its rectangle: it allocates exactly the
        // available size and paints into it, so a scroll container
        // around it would have nothing true to say.
        if *pane == Pane::Viewport {
            self.viewport_ui(ui);
            return UiResponse::None;
        }
        // So is the graph: it pans and zooms its own canvas.
        if *pane == Pane::Graph {
            *self.graph_wanted = Some(self.graph_ui(ui));
            return UiResponse::None;
        }
        // The variables scroll their own rows, and say how tall the
        // rows are so the pane can be sized to them.
        if *pane == Pane::Variables {
            let shown = egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .id_salt(tile_id)
                .show(ui, |ui| self.variables_pane_ui(ui));
            let margin = ui.spacing().item_spacing.y * 2.0;
            *self.variables_wanted = Some(shown.content_size.y + margin);
            return UiResponse::None;
        }
        // Every CHROME pane scrolls its own overflow — the class of
        // panes, not the one that happened to clip. First light
        // (#1097): the Properties pane's lower content was unreachable
        // at any window height, clipped with no scrollbar. auto_shrink
        // is off on both axes so the pane fills its tile (a scrollbar
        // at the tile's edge, no collapse under short content); the
        // salt is the tile id, so two tabs of one tile scroll
        // independently.
        // **Both axes**, not just the vertical. A row of this
        // chrome is as wide as the controls on it — a path step's verb
        // decides how many fields follow it — so a pane that scrolled
        // only downward clipped the right-hand end of its widest rows
        // with nothing to reach them by. That is the same failure
        // first light found downward (#1097), in the other direction.
        // The Properties pane's own scrolls land on the pass that asks
        // for them: the hold (`pane::hold`) draws a pass again with its
        // scroll taken, and an animated scroll would land frames later.
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .id_salt(tile_id)
            .animated(!matches!(pane, Pane::Properties))
            .show(ui, |ui| match pane {
                // Handled above; this arm cannot be reached.
                Pane::Viewport | Pane::Graph | Pane::Variables => {}
                Pane::Properties => self.properties_ui(ui),
                Pane::View => self.view_ui(ui),
            });
        UiResponse::None
    }
}

/// What the line says of an offer an earlier op in its frame outran.
pub(crate) const OFFER_OUTRUN: &str = "an offer was not taken: the document changed in the same \
     frame, so it is offered again over the new document once it is checked";

/// **Whether `op`, landing, answers a standing save choice**: a
/// save or a fork, and every door that puts another document under the
/// session.
fn answers_a_save_choice(op: &SessionOp) -> bool {
    op.replaces_the_document()
        || matches!(
            op,
            SessionOp::Save(_)
                | SessionOp::Overwrite(_)
                | SessionOp::SaveAsNewDocument(_)
                | SessionOp::SaveAnyway(..)
        )
}

/// **A chosen save path, as the store will see it**: a `.pncad` file.
/// A name typed without the extension gains it, since the Linux
/// dialogs return what was typed (`rfd`'s GTK and portal backends
/// append nothing).
fn with_doc_extension(path: std::path::PathBuf) -> std::path::PathBuf {
    use pncad::workspace::DOC_EXTENSION;
    if path.extension().is_some_and(|ext| ext == DOC_EXTENSION) {
        return path;
    }
    let mut named = path.into_os_string();
    named.push(".");
    named.push(DOC_EXTENSION);
    named.into()
}

/// Which of the two file dialogs [`ViewerApp::file_dialog`] puts up.
#[cfg(not(target_family = "wasm"))]
#[derive(Clone, Copy, Debug)]
enum FileDialog {
    /// Open…: pick an existing document.
    Open,
    /// Save As…: choose where the document goes, offered its current
    /// file name, or the name New… gave it ([`save_as_file_name`]).
    SaveAs,
}

/// **A tile's share of the model stack**, capped at `cap` (the graph's
/// is [`GRAPH_SHARE_CAP`]), and `None` when the two measurements are not
/// numbers to divide.
///
/// **The caller's `stack <= 0.0` arm is about an EMPTY stack and this
/// one is about an unmeasurable one**, and they are written apart
/// because they are different facts: the first is the very first
/// frame, before either tile has a rectangle, which is a legitimate
/// state the caller is documented to do nothing in. The second is a
/// toolkit measurement that is not a length, and there is nothing
/// legitimate about it.
///
/// **A `clamp` is not a bound against the value it cannot order.**
/// `f32::clamp` returns `self` when `self` is a `NaN`, so a share that
/// could not be computed would leave here looking exactly like one
/// that had been — and `egui_tiles` keeps shares as STATE rather than
/// recomputing them per frame, so a single poisoned frame would leave
/// the pair of panes with a split no later frame and no divider drag
/// could recover. Refusing keeps the last share the arithmetic
/// actually produced.
///
/// `stack > 0.0` is stated here as well as at the caller rather than
/// relied on from it: this door's answer has to be true of its own
/// arguments.
fn stack_fraction(wanted: f32, stack: f32, cap: f32) -> Option<f32> {
    if !wanted.is_finite() || !(stack.is_finite() && stack > 0.0) {
        return None;
    }
    Some((wanted / stack).clamp(0.0, cap))
}

/// The container holding the recipe graph and the properties — the
/// document's MODEL, as against the View pane's display settings.
///
/// Found by content rather than remembered by id: the layout is a
/// value the user rearranges, so a stored id would sooner or later
/// name a tile a drag had dissolved. `None` says the two panes are
/// not currently stacked together, which is a layout the user is
/// entitled to and which nothing here needs to name.
pub fn model_stack(tiles: &Tiles<Pane>) -> Option<TileId> {
    let graph = tiles.find_pane(&Pane::Graph)?;
    let properties = tiles.find_pane(&Pane::Properties)?;
    tiles.tile_ids().find(|&id| {
        matches!(tiles.get(id), Some(Tile::Container(container))
            if container.has_child(graph) && container.has_child(properties))
    })
}

/// **The file a document is, or would be once Save As… writes it**:
/// its own, or for a document New… named, that name as a document
/// file ([`with_doc_extension`], so `bracket.pncad` is itself). `None`
/// for an untitled document. The one reading of [`Backing`] the
/// toolbar's name and Save As…'s offer are both taken from.
fn backing_file(backing: &Backing) -> Option<std::path::PathBuf> {
    match backing {
        Backing::Untitled => None,
        Backing::Named(name) => Some(with_doc_extension(name.as_str().into())),
        Backing::File(path) => Some(path.clone()),
    }
}

/// The toolbar's name for the open document: the stem of its file
/// ([`backing_file`]), or [`UNTITLED`].
///
/// The STEM, not the full path — the path is already shown in full in
/// the View pane, and a toolbar is where a user glances for which of
/// several documents they are in. A name New… gave reads as it will
/// once saved. A path whose bytes are not UTF-8 is shown lossily rather
/// than dropped: a name with a replacement character in it still
/// identifies the document.
pub fn document_name(backing: &Backing) -> String {
    backing_file(backing)
        .and_then(|file| {
            file.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| UNTITLED.to_owned())
}

/// **The file name Save As… offers** ([`backing_file`]'s). `None`
/// offers nothing; a file name that is not UTF-8 is not offered, since
/// the dialog takes text.
pub fn save_as_file_name(backing: &Backing) -> Option<String> {
    backing_file(backing)?
        .file_name()?
        .to_str()
        .map(str::to_owned)
}

fn theme_label(theme: &Theme) -> String {
    format!("Theme: {}", theme.name)
}

crate::vocab::vocabulary! {
    /// **The chrome's floating windows**: the one list that building
    /// them ([`Floating::window`]), closing them on Escape
    /// ([`ViewerApp::close_floating_windows`]) and their tests read.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Floating {
        /// The advisory checks' findings.
        Checks,
        /// The controls guide.
        Controls,
        /// The `Add part…` chooser.
        AddPart,
    }

    /// Every floating window.
    pub const ALL;
}

impl Floating {
    /// The title on the window. A match, so a window cannot be added
    /// without one; the guide's is its toolbar button's word.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Checks => "Checks",
            Self::Controls => CONTROLS,
            Self::AddPart => "Add part",
        }
    }

    /// **The one door every floating window is built through**: its
    /// title, kept inside `room`, the place below the toolbar
    /// ([`floating_window_room`]). A window built any other way is one
    /// Escape does not know to close.
    pub(crate) fn window(self, room: egui::Rect) -> egui::Window<'static> {
        egui::Window::new(self.title()).constrain_to(room)
    }
}

/// **Where the floating windows may sit**: the window's content below
/// the toolbar. A window drawn over the toolbar hides the controls a
/// reader of it wants next — Undo above all — so it is kept off it.
fn floating_window_room(content: egui::Rect, toolbar: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_max(egui::pos2(content.left(), toolbar.bottom()), content.max)
}

/// The starting layout: the viewport with a tabbed side panel, in a
/// horizontal split with the viewport taking the larger share.
pub fn initial_layout() -> Tree<Pane> {
    let mut tiles = Tiles::default();
    let viewport = tiles.insert_pane(Pane::Viewport);
    let graph = tiles.insert_pane(Pane::Graph);
    let properties = tiles.insert_pane(Pane::Properties);
    let variables = tiles.insert_pane(Pane::Variables);
    let view = tiles.insert_pane(Pane::View);
    // The graph above the inspector, the variables under it: selecting
    // in one drives the others, so they are visible together rather
    // than tabbed apart.
    let mut stack = egui_tiles::Linear::new(
        egui_tiles::LinearDir::Vertical,
        vec![graph, properties, variables],
    );
    stack.shares.set_share(graph, GRAPH_SHARE_CAP);
    stack
        .shares
        .set_share(properties, 1.0 - GRAPH_SHARE_CAP - VARIABLES_SHARE_CAP);
    stack.shares.set_share(variables, VARIABLES_SHARE_CAP);
    let stacked = tiles.insert_container(egui_tiles::Container::Linear(stack));
    let side = tiles.insert_tab_tile(vec![stacked, view]);
    // Two thirds of the width to the viewport: the panels are this
    // unit's subject and need room to read.
    let linear =
        egui_tiles::Linear::new_binary(egui_tiles::LinearDir::Horizontal, [viewport, side], 0.66);
    let root = tiles.insert_container(egui_tiles::Container::Linear(linear));
    Tree::new("viewer_tree", root, tiles)
}

/// Run the application, optionally opening `open` at startup.
///
/// The path goes through [`SessionOp::Open`] — the same typed door
/// the dialog feeds; a CLI argument is a way of choosing the `Path`,
/// never a different code path. An open that refuses shows its typed
/// refusal in the status line over the empty untitled document the
/// viewer starts on, exactly as a refused dialog open would.
///
/// The depth buffer request is load-bearing — see `gpu`'s module docs.
///
/// # Errors
///
/// `eframe`'s own startup error, or a [`StartupError`] boxed into it:
/// a viewer that cannot build its scene reports why and exits rather
/// than opening a window onto nothing.
#[cfg(not(target_family = "wasm"))]
pub fn run(tol: Tol, open: Option<std::path::PathBuf>) -> eframe::Result<()> {
    #[allow(unused_mut)] // mutated only on the cfg(linux) arm below
    let mut options = eframe::NativeOptions {
        // EXPLICIT, not defaulted (first light, #1097): a bare
        // `NativeOptions::default()` leaves resizability and the
        // window's size to whatever the winit backend negotiates with
        // the window manager, and on at least one real WM that
        // negotiation produced a window resizable vertically but not
        // horizontally, with content stuck off the right edge. Stating
        // the intent — resizable, a size the chrome fits in, a floor it
        // stays readable at — is the portable posture whatever the
        // backend's own defaults do.
        viewport: egui::ViewportBuilder::default()
            .with_resizable(true)
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 500.0]),
        depth_buffer: DEPTH_BITS,
        ..Default::default()
    };
    // WSLg: PREFER the X11 (XWayland) backend. Confirmed on the
    // first-light box (#1097): the horizontally-unresizable window is
    // WSLg's Wayland RAIL-shell CSD path, and `WAYLAND_DISPLAY=` —
    // the same X11 preference by hand — fixes resizing entirely. The
    // hook fires ONLY when WSL is detected (the env markers WSL
    // itself sets), so every other environment keeps winit's own
    // backend choice and needs nothing unset.
    #[cfg(target_os = "linux")]
    if platform::running_under_wsl() {
        options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::x11::EventLoopBuilderExtX11 as _;
            builder.with_x11();
        }));
    }
    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |cc| {
            let mut app = ViewerApp::new(cc, tol).map_err(|error| crate::shown(&error))?;
            if let Some(path) = open {
                // A successful open books the re-frame itself (the
                // success-only arm in `perform_batch`); a refused one
                // must not — the picture is still the startup scene.
                app.perform_batch(vec![SessionOp::Open(path)]);
            }
            Ok(Box::new(app))
        }),
    )
}

/// Why the browser build could not start.
///
/// A closed enum (D4 ¶3) rather than a `JsValue` or a string, and
/// deliberately so: on a phone there is no console to read and no
/// terminal behind the page, so every arm here is something the shell
/// prints INTO the page. The one failure mode a phone user cannot
/// diagnose is a blank canvas.
#[cfg(target_family = "wasm")]
#[derive(Debug)]
pub enum WebStartupError {
    /// No `window`, or no `document` on it — the module is running
    /// somewhere that is not a browser page (a bare Worker, say).
    NoDocument,
    /// No element carries the requested id.
    NoCanvasElement(String),
    /// An element carries the id, but it is not a `<canvas>`.
    NotACanvas(String),
    /// The application itself refused to start — the same typed
    /// refusals the native build reports to a terminal.
    Startup(StartupError),
    /// `eframe`'s own web runner refused, with whatever the browser
    /// said. The one arm on this crate's surface that cannot forward
    /// to its payload's own words: the platform hands back a
    /// `JsValue`, which implements no `Display`, and the orphan rule
    /// puts writing one out of this crate's reach. The captured text
    /// is therefore a `Debug` rendering, taken at the seam.
    Runner(String),
}

#[cfg(target_family = "wasm")]
impl core::fmt::Display for WebStartupError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoDocument => f.write_str(
                "no browser document: this build must run on a page, not in a bare worker",
            ),
            Self::NoCanvasElement(id) => {
                write!(f, "the page has no element with id `{id}`")
            }
            Self::NotACanvas(id) => {
                write!(f, "the element with id `{id}` is not a <canvas>")
            }
            Self::Startup(error) => write!(f, "{error}"),
            Self::Runner(message) => {
                write!(f, "the web runner refused to start: {message}")
            }
        }
    }
}

#[cfg(target_family = "wasm")]
impl core::error::Error for WebStartupError {}

/// Run the application on the `<canvas>` carrying `canvas_id`.
///
/// The browser counterpart of `run`, and deliberately the whole of
/// the difference between the two platforms' entry points: everything
/// downstream — the session, the panes, the camera, the input map —
/// is the same code the native build runs.
///
/// **No `open` parameter, unlike `run`.** There is no path to hand
/// it: the browser build links no file dialog and has no filesystem
/// to name, so it opens on an empty untitled document and stays
/// there. That is the spike's stated scope, not an oversight —
/// document I/O in the browser needs the download/upload or OPFS
/// story GUI-5 owns.
///
/// # Errors
///
/// Every arm of [`WebStartupError`]. Nothing here is allowed to fail
/// silently: a blank canvas on a phone is undiagnosable, so each
/// refusal carries a sentence the page can print.
#[cfg(target_family = "wasm")]
pub async fn run_web(tol: Tol, canvas_id: &str) -> Result<(), WebStartupError> {
    use eframe::wasm_bindgen::JsCast as _;

    let canvas = eframe::web_sys::window()
        .and_then(|window| window.document())
        .ok_or(WebStartupError::NoDocument)?
        .get_element_by_id(canvas_id)
        .ok_or_else(|| WebStartupError::NoCanvasElement(canvas_id.to_owned()))?
        .dyn_into::<eframe::web_sys::HtmlCanvasElement>()
        .map_err(|_| WebStartupError::NotACanvas(canvas_id.to_owned()))?;

    let options = eframe::WebOptions {
        // Load-bearing exactly as it is natively — see `gpu`'s module
        // docs. The viewport is a depth-tested pass, and a browser
        // that hands back a depth-less surface draws the scene with
        // its far faces in front.
        depth_buffer: DEPTH_BITS,
        ..Default::default()
    };

    eframe::WebRunner::new()
        .start(
            canvas,
            options,
            Box::new(move |cc| {
                let app = ViewerApp::new(cc, tol).map_err(|error| crate::shown(&error))?;
                Ok(Box::new(app))
            }),
        )
        .await
        // The one payload on this crate's surface that CANNOT forward:
        // `JsValue` is `wasm-bindgen`'s, it implements no `Display`,
        // and the orphan rule forecloses writing one here. `Debug` is
        // the honest rendering — `as_string()` is not the alternative,
        // because it answers `None` for every non-string `JsValue` and
        // would drop the browser's message entirely.
        .map_err(|error| WebStartupError::Runner(format!("{error:?}")))
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use super::{
        CANCELED_LINE, CONTROLS, GRAPH_SHARE_CAP, MORE_CONTROLS, Polarity, Theme, ViewerApp,
        stack_fraction, toolbar_line_height,
    };
    use crate::session::SessionOp;
    use eframe::egui;

    /// **A share that could not be computed is not a share.**
    ///
    /// `f32::clamp` returns `self` when `self` is a `NaN`, so both of
    /// this door's measurements used to arrive at `set_share` in a
    /// field shaped like a number the layout had produced.
    ///
    /// The shape this pins is DISTINGUISHABILITY, and for an `f32`
    /// answer that takes two rows rather than one. Asserting only that
    /// the poisoned answer differs from every legitimate one passes
    /// over a `Some(NaN)` for free — a `NaN` is unequal to everything,
    /// including itself — which is the broken door's own answer wearing
    /// the test's approval. So: the poisoned inputs answer `None`, and
    /// the row below holds that every legitimate input answers a share.
    /// Neither row alone says anything.
    ///
    /// Both arguments are poisoned in turn, because a `NaN` in either
    /// one reaches the division and a row that poisoned only the
    /// denominator would have chosen its answer.
    #[test]
    fn a_share_that_could_not_be_measured_is_no_share() {
        for (what, wanted, stack) in [
            ("a content height", f32::NAN, 500.0),
            ("a stack height", 100.0, f32::NAN),
            ("an unbounded stack", 100.0, f32::INFINITY),
            ("an unbounded content height", f32::INFINITY, 500.0),
        ] {
            assert_eq!(
                stack_fraction(wanted, stack, GRAPH_SHARE_CAP),
                None,
                "{what} that is not a number",
            );
        }
    }

    /// **Every answer this door does give is a share**: a number, at
    /// or above nothing, at or below the cap. The row above is a claim
    /// about `None` and this one is what makes it mean anything — a
    /// door that answered `None` for everything would satisfy the
    /// first and fail this.
    #[test]
    fn every_share_it_gives_is_a_share() {
        for (what, wanted, stack) in [
            ("a graph that wants nothing", 0.0, 500.0),
            ("a graph taller than the stack", 5_000.0, 500.0),
            ("an ordinary graph", 50.0, 500.0),
        ] {
            let answer = stack_fraction(wanted, stack, GRAPH_SHARE_CAP);
            assert!(
                matches!(answer, Some(share)
                    if (0.0..=GRAPH_SHARE_CAP).contains(&share)),
                "{what} answered {answer:?}",
            );
        }
    }

    /// The door's answers are not one answer, which is what makes the
    /// two rows above a test of anything: a function returning the cap
    /// for every input satisfies both.
    #[test]
    fn the_legitimate_shares_are_distinct() {
        let floor = stack_fraction(0.0, 500.0, GRAPH_SHARE_CAP);
        let cap = stack_fraction(5_000.0, 500.0, GRAPH_SHARE_CAP);
        let ordinary = stack_fraction(50.0, 500.0, GRAPH_SHARE_CAP);
        assert_ne!(floor, ordinary, "the floor and an ordinary share");
        assert_ne!(ordinary, cap, "an ordinary share and the cap");
        // All three pairs. A set of three has three of them, and
        // checking the two adjacent ones leaves this one unread.
        assert_ne!(floor, cap, "the floor and the cap");
        assert_eq!(cap, Some(GRAPH_SHARE_CAP), "the cap is the cap");
    }

    /// The very first frame, before either tile has a rectangle, is
    /// the caller's own arm and not this door's — so a zero stack is
    /// not something this function is asked about. What it IS asked
    /// about is a denominator it was handed anyway, and it refuses
    /// rather than dividing by it.
    #[test]
    fn an_empty_stack_is_refused_here_too() {
        assert_eq!(
            stack_fraction(100.0, 0.0, GRAPH_SHARE_CAP),
            None,
            "an empty stack"
        );
        assert_eq!(
            stack_fraction(100.0, -1.0, GRAPH_SHARE_CAP),
            None,
            "a negative stack"
        );
    }

    /// The narrowest window this chrome is held to, in points.
    ///
    /// The browser is the narrow case the viewer actually ships into —
    /// `run_web` puts this same toolbar in a canvas the page sizes —
    /// and an upright phone viewport is the narrow end of the browser:
    /// 400 points is about the widest of that class, so a window this
    /// wide is the easiest member of the hardest case. A desktop
    /// window tiled to half of a 1280-point screen gets 640 and is
    /// therefore already covered by it.
    const NARROW: f32 = 400.0;

    /// A window wider than any toolbar will ask for, which is how the
    /// row's natural width is read: nothing constrains the layout, so
    /// what it occupies is what it wants.
    const UNBOUNDED: f32 = 4000.0;

    /// What one headless frame of the toolbar occupied, and what it
    /// was given to occupy.
    struct Row {
        /// How far right of the panel's left edge the row's content
        /// was laid out: the right end of the last text run painted.
        occupied: f32,
        /// The height of the whole toolbar panel, both its rows.
        height: f32,
        /// The panel's own rectangle — the region a status line has to
        /// stay inside, and whose left edge is where egui would put a
        /// wrapped label's second line.
        panel: egui::Rect,
        /// Where the sentence [`toolbar_drawn`] looked for landed, one
        /// rect per line, empty when it was given none.
        status: Vec<egui::Rect>,
        /// Every text run the second frame painted, in paint order.
        painted: Vec<String>,
        /// Every text run the last frame painted, with the rect it is
        /// laid out in and the clip it was painted under.
        runs: Vec<(String, egui::Rect, egui::Rect)>,
        /// The clip rect that sentence was painted under: the part of
        /// a line outside it is not on screen.
        status_clip: egui::Rect,
        /// The right-hand end of the widest HORIZONTAL rule that
        /// starts inside the panel: the status row's separator, the
        /// only one the toolbar draws (the controls' separators are
        /// vertical, and the panel's own border starts at the
        /// window's edge). `-inf` for none.
        rule_right: f32,
    }

    /// A status line longer than a narrow window's toolbar row, in the
    /// shape the chrome actually shows: a refusal's own words.
    const STATUS: &str = "loop 0 is not closed: its last row has to end at \"Start (close)\", the start of the loop it began";

    /// Lines are placed at whole pixels, so two readings of one edge
    /// can differ by less than one.
    const SLACK: f32 = 1.0;

    /// Lay the real toolbar out in a headless context whose window is
    /// `width` points wide.
    ///
    /// Two frames: the first is the one egui sizes from defaults, the
    /// second is the one a user looks at.
    fn toolbar_row(width: f32) -> Row {
        toolbar_with(width, None)
    }

    /// [`toolbar_row`], with `status` on the line if there is one —
    /// the state Ev's second symptom is about, which the statusless
    /// frame never reaches.
    fn toolbar_with(width: f32, status: Option<&str>) -> Row {
        toolbar_drawn(
            width,
            |app| {
                app.status = status.map(|text| {
                    crate::frame::Message::new(
                        crate::frame::Subject::Document,
                        text,
                        crate::frame::Retold::Again,
                    )
                });
            },
            status,
        )
    }

    /// The toolbar in a window `width` points wide, over an app
    /// `prepare` put in the state a row is about, with the lines
    /// `sentence` landed in read off the second frame.
    fn toolbar_drawn(
        width: f32,
        prepare: impl FnOnce(&mut ViewerApp),
        sentence: Option<&str>,
    ) -> Row {
        toolbar_driven(width, prepare, sentence, |_| Vec::new())
    }

    /// [`toolbar_drawn`], then one frame per batch of events `input`
    /// hands back — it is shown the row the frame before measured,
    /// and an empty batch ends the drive — with `sentence` read off
    /// the last frame.
    fn toolbar_driven(
        width: f32,
        prepare: impl FnOnce(&mut ViewerApp),
        sentence: Option<&str>,
        input: impl FnMut(&Row) -> Vec<egui::Event>,
    ) -> Row {
        toolbar_run(width, prepare, sentence, input).0
    }

    /// [`toolbar_driven`], answering the app it drove as well.
    fn toolbar_run(
        width: f32,
        prepare: impl FnOnce(&mut ViewerApp),
        sentence: Option<&str>,
        mut input: impl FnMut(&Row) -> Vec<egui::Event>,
    ) -> (Row, ViewerApp) {
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        prepare(&mut app);
        let mut row = Row {
            occupied: f32::NAN,
            height: f32::NAN,
            panel: egui::Rect::NOTHING,
            status: Vec::new(),
            painted: Vec::new(),
            runs: Vec::new(),
            status_clip: egui::Rect::NOTHING,
            rule_right: f32::NEG_INFINITY,
        };
        let mut frame = 0;
        loop {
            let events = if frame < 2 { Vec::new() } else { input(&row) };
            if frame >= 2 && events.is_empty() {
                break;
            }
            frame += 1;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 600.0),
                )),
                events,
                ..Default::default()
            };
            let app = &mut app;
            let row = &mut row;
            let mut output = ctx.run_ui(input, |ui| {
                let panel = egui::Panel::top("viewer_toolbar").show(ui, |ui| {
                    let mut ops: Vec<SessionOp> = Vec::new();
                    let mut chosen = Theme::ALL[0];
                    row.panel = ui.max_rect();
                    app.toolbar_ui(ui, &mut ops, &mut chosen);
                });
                row.height = panel.response.rect.height();
            });
            row.occupied = painted_text(&output.shapes)
                .iter()
                .map(|(_, rect)| rect.right() - row.panel.left())
                .fold(f32::NEG_INFINITY, f32::max);
            row.runs = clipped_runs(&output.shapes);
            let painted = crate::pane::headless::landed_in(&output.shapes);
            row.painted = painted.iter().map(|landed| landed.text.clone()).collect();
            let landed =
                sentence.and_then(|text| painted.into_iter().find(|landed| landed.text == text));
            let panel = row.panel;
            row.rule_right = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::LineSegment { points: [a, b], .. }
                        if a.y == b.y && a.x.min(b.x) >= panel.left() - SLACK =>
                    {
                        Some(a.x.max(b.x))
                    }
                    _ => None,
                })
                .fold(f32::NEG_INFINITY, f32::max);
            (row.status, row.status_clip) = landed.map_or_else(
                || (Vec::new(), egui::Rect::NOTHING),
                |landed| (landed.rows, landed.clip),
            );
            // Nothing here paints, so the frame's texture delta is
            // dropped rather than uploaded, and epaint refuses a drop
            // it did not see taken.
            output.textures_delta.clear();
        }
        (row, app)
    }

    /// Every text run in `shapes`, with the rect it is laid out in and
    /// the clip it was painted under.
    fn clipped_runs(
        shapes: &[egui::epaint::ClippedShape],
    ) -> Vec<(String, egui::Rect, egui::Rect)> {
        let mut out = Vec::new();
        for clipped in shapes {
            let mut runs = Vec::new();
            fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
                match shape {
                    egui::Shape::Text(text) => out.push((
                        text.galley.text().to_owned(),
                        egui::Rect::from_min_size(text.pos, text.galley.size()),
                    )),
                    egui::Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, out)),
                    _ => {}
                }
            }
            walk(&clipped.shape, &mut runs);
            out.extend(
                runs.into_iter()
                    .map(|(text, rect)| (text, rect, clipped.clip_rect)),
            );
        }
        out
    }

    /// Where the toolbar's canceled line landed in a window `width`
    /// points wide, over a session a cancel left showing an older
    /// result.
    fn canceled_line(width: f32) -> Row {
        toolbar_drawn(
            width,
            |app| {
                let tol = pncad::tolerance::witness();
                let (document, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
                let mut session = crate::session::DocSession::inline(document, tol);
                session.pump();
                session.perform(SessionOp::Reevaluate);
                session.perform(SessionOp::CancelEvaluation);
                session.pump();
                assert_eq!(
                    session.outstanding(),
                    crate::session::Outstanding::Canceled,
                    "the fixture is the state the canceled line is drawn in"
                );
                app.session = session;
            },
            Some(CANCELED_LINE),
        )
    }

    /// **What the toolbar draws for each progress state**, planted
    /// through the reads it takes them from: the session's
    /// [`crate::session::Outstanding`] and the index seam, whose
    /// building state is planted as a fit in flight — the one the
    /// cache's own record cannot see.
    ///
    /// The spinner is not text and is not read here; what is asserted
    /// is the words and the recourse beside them, in paint order.
    #[test]
    fn the_toolbar_draws_each_progress_state_once() {
        use crate::evalseam::{FitService, InlineFitter};
        use crate::pickcache::IndexSeam;
        use crate::session::{DocSession, Outstanding};

        let tol = pncad::tolerance::witness();
        // The plate, and the plate with a row of `u32::MAX` copies of it,
        // which runs out of the default member budget at the row.
        let (plate, body) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let (huge, row) = crate::test_support::row_of_copies(
            &plate,
            body,
            i64::from(u32::MAX),
            (pncad::document::TargetAxis::X, 0.05),
            tol,
        );
        let out = crate::session::OutOfBudget {
            at: row,
            held: 0,
            budget: pncad::document::DEFAULT_MEMBER_BUDGET,
        };
        let out_line = crate::app::exhausted_line(&huge, out);
        let words = [
            "evaluating…",
            "Cancel",
            CANCELED_LINE,
            "Re-evaluate",
            "indexing…",
            &out_line,
        ];
        let session = |outstanding: Outstanding| {
            let document = match outstanding {
                Outstanding::Exhausted(_) => huge.clone(),
                _ => plate.clone(),
            };
            let mut session = DocSession::inline(document, tol);
            session.pump();
            match outstanding {
                Outstanding::Current => {}
                Outstanding::Evaluating => {
                    session.perform(SessionOp::Reevaluate);
                }
                Outstanding::Canceled => {
                    session.perform(SessionOp::Reevaluate);
                    session.perform(SessionOp::CancelEvaluation);
                    session.pump();
                }
                Outstanding::Exhausted(_) => {}
            }
            assert_eq!(
                session.outstanding(),
                outstanding,
                "the fixture plants {outstanding:?}"
            );
            session
        };
        let drawn = |outstanding: Outstanding, index: IndexSeam| {
            let row = toolbar_drawn(
                UNBOUNDED,
                |app| {
                    app.session = session(outstanding);
                    let mut fit = InlineFitter::new();
                    if index == IndexSeam::Building {
                        fit.submit(
                            app.session
                                .fit_request(app.delta)
                                .expect("a landed plate has a body to fit"),
                        );
                    }
                    app.fit = Box::new(fit);
                    assert_eq!(
                        app.picks.index_seam(app.fit.as_ref()),
                        index,
                        "the fixture plants {index:?}"
                    );
                },
                None,
            );
            row.painted
                .into_iter()
                .filter(|text| words.contains(&text.as_str()))
                .collect::<Vec<_>>()
        };
        for (outstanding, index, expected) in [
            (Outstanding::Current, IndexSeam::Idle, vec![]),
            (Outstanding::Current, IndexSeam::Building, vec!["indexing…"]),
            (
                Outstanding::Evaluating,
                IndexSeam::Idle,
                vec!["evaluating…", "Cancel"],
            ),
            (
                Outstanding::Evaluating,
                IndexSeam::Building,
                vec!["evaluating…", "Cancel"],
            ),
            (
                Outstanding::Canceled,
                IndexSeam::Idle,
                vec![CANCELED_LINE, "Re-evaluate"],
            ),
            (
                Outstanding::Canceled,
                IndexSeam::Building,
                vec![CANCELED_LINE, "Re-evaluate", "indexing…"],
            ),
            // No picture lands for the row, so no index is built behind
            // it: the one pair is the idle one.
            (
                Outstanding::Exhausted(out),
                IndexSeam::Idle,
                vec![out_line.as_str()],
            ),
        ] {
            assert_eq!(
                drawn(outstanding, index),
                expected,
                "the toolbar over {outstanding:?} with the index seam {index:?}"
            );
        }
    }

    /// **The canceled line is one line**, at a window narrower than the
    /// floor, a narrow one and an unbounded one: it runs on along the
    /// toolbar's second row rather than wrapping under itself, which
    /// would make the toolbar taller. Red if the row lays a sentence out
    /// at the window's width.
    #[test]
    fn the_toolbars_canceled_line_is_one_line() {
        for width in [150.0, NARROW, UNBOUNDED] {
            let row = canceled_line(width);
            assert_eq!(
                row.status.len(),
                1,
                "at a {width}-point window the canceled line is painted, on one line: {:?}",
                row.status
            );
        }
    }

    /// **The controls do not all fit a narrow window.** This is the
    /// measurement the folding answers, and the reason the rows below
    /// are holds rather than tautologies: if the toolbar ever loses
    /// enough controls to fit, this reads red, and the honest repair is
    /// to retire them rather than to widen the number.
    #[test]
    fn the_toolbar_asks_for_more_width_than_a_narrow_window_gives() {
        let natural = toolbar_row(UNBOUNDED).occupied;
        assert!(
            natural > NARROW,
            "the toolbar's natural width is {natural} points, which already fits a {NARROW}-point window"
        );
    }

    /// A plain wheel over the toolbar's first row, `at` it, then frames
    /// for egui's smoothed scroll to spend it in — the events
    /// [`toolbar_driven`] takes, one batch per call, `None` once spent.
    fn wheeled(step: usize, at: egui::Pos2) -> Option<Vec<egui::Event>> {
        match step {
            1 => Some(vec![
                egui::Event::PointerMoved(at),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -4000.0),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                },
            ]),
            2..=40 => Some(vec![egui::Event::PointerMoved(at)]),
            _ => None,
        }
    }

    /// A click at `at`: the press, then the release a frame later.
    fn clicked(at: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    /// Where `text` was painted in `row`, and the clip it was painted
    /// under.
    fn run_of(row: &Row, text: &str) -> Option<(egui::Rect, egui::Rect)> {
        row.runs
            .iter()
            .find(|(run, _, _)| run == text)
            .map(|&(_, rect, clip)| (rect, clip))
    }

    /// **Below the floor the toolbar scrolls as one unit, under a plain
    /// wheel.** In a window narrower than
    /// [`crate::widgets::message_floor`] the toolbar is laid out at the
    /// floor, so the menu of folded controls at the end of its first row
    /// lies past the window's edge; a plain wheel — no shift held — over
    /// the row brings it inside. Red if the wheel scrolls nothing, as it
    /// does in a sideways region that does not take the only direction
    /// it has (`egui::Style::always_scroll_the_only_direction`).
    #[test]
    fn below_the_floor_a_plain_wheel_scrolls_the_toolbar_into_reach() {
        let width = 150.0;
        let at_rest = toolbar_row(width);
        // A control wholly outside a scroll area's visible part is not
        // painted at all.
        assert!(
            run_of(&at_rest, MORE_CONTROLS)
                .is_none_or(|(menu, _)| menu.right() > at_rest.panel.right() + SLACK),
            "the premise: below the floor the menu lies past the edge ({:?}, panel {:?})",
            run_of(&at_rest, MORE_CONTROLS),
            at_rest.panel
        );
        let mut step = 0;
        let scrolled = toolbar_driven(
            width,
            |_| {},
            None,
            |row| {
                step += 1;
                wheeled(
                    step,
                    egui::pos2(row.panel.left() + 8.0, row.panel.top() + 6.0),
                )
                .unwrap_or_default()
            },
        );
        let (menu, _) = run_of(&scrolled, MORE_CONTROLS).expect("the menu is painted");
        assert!(
            menu.right() <= scrolled.panel.right() + SLACK,
            "scrolled, the menu is inside the panel ({menu:?}, panel {:?})",
            scrolled.panel
        );
    }

    /// **A control in a row that overflows takes its click**, and no
    /// scroll bar over the row takes it first. Below the floor, scrolled
    /// to its end, the menu at the end of the first row opens on a
    /// click, and the folded control it holds acts on one.
    #[test]
    fn a_control_in_an_overflowing_row_takes_its_click() {
        let width = 150.0;
        let mut step = 0;
        let (_, app) = toolbar_run(
            width,
            |app| assert!(!app.controls_shown, "the premise: the guide is closed"),
            None,
            |row| {
                step += 1;
                if let Some(events) = wheeled(
                    step,
                    egui::pos2(row.panel.left() + 8.0, row.panel.top() + 6.0),
                ) {
                    return events;
                }
                // Press, release, then frames for the menu to open.
                let (target, pressed) = match step {
                    41 => (MORE_CONTROLS, Some(true)),
                    42 => (MORE_CONTROLS, Some(false)),
                    43..=45 => (MORE_CONTROLS, None),
                    46 => (CONTROLS, Some(true)),
                    47 => (CONTROLS, Some(false)),
                    _ => return Vec::new(),
                };
                let (rect, _) = run_of(row, target)
                    .unwrap_or_else(|| panic!("{target} is painted: {:?}", row.painted));
                match pressed {
                    Some(pressed) => clicked(rect.center(), pressed),
                    None => vec![egui::Event::PointerMoved(rect.center())],
                }
            },
        );
        assert!(
            app.controls_shown,
            "the folded control's click opened the guide"
        );
    }

    /// **Every painted part of the toolbar lies inside its row, at every
    /// width, and at or above the floor every control of the first row is
    /// wholly in sight** — swept from below the floor to a desktop
    /// window, with the New… form open and a save-beside choice standing,
    /// the two states that put the most on the rows.
    #[test]
    fn every_painted_toolbar_rect_lies_inside_its_row() {
        let dir = std::env::temp_dir().join(format!("toolbar-rows-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let (original, copy) = (dir.join("a.pncad"), dir.join("b.pncad"));
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        app.perform_batch(vec![SessionOp::Save(original)]);
        app.perform_batch(vec![SessionOp::Save(copy)]);
        let removed = std::fs::remove_dir_all(&dir);
        assert!(app.standing_save.is_some(), "the premise: a choice stands");
        for open in [false, true] {
            app.drafts.new_doc_name = open.then(String::new);
            for width in (0..=29).map(|step| 120.0 + 40.0 * step as f32) {
                let (mut panel, mut line, mut floor, mut spacing) =
                    (egui::Rect::NOTHING, 0.0, 0.0, 0.0);
                let mut shapes = Vec::new();
                for _ in 0..2 {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 600.0),
                        )),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| {
                        egui::Panel::top("viewer_toolbar").show(ui, |ui| {
                            let mut ops: Vec<SessionOp> = Vec::new();
                            let mut chosen = Theme::ALL[0];
                            panel = ui.max_rect();
                            line = toolbar_line_height(ui);
                            floor = crate::widgets::message_floor(ui);
                            spacing = ui.spacing().item_spacing.y;
                            app.toolbar_ui(ui, &mut ops, &mut chosen);
                        });
                    });
                    output.textures_delta.clear();
                    shapes = output.shapes;
                }
                // The first row is at the panel's top, and the second
                // under the rule between them, each one line.
                let first =
                    egui::Rect::from_x_y_ranges(panel.x_range(), panel.top()..=panel.top() + line);
                let below = first.bottom() + 2.0 * spacing + spacing.max(6.0);
                let second = egui::Rect::from_x_y_ranges(panel.x_range(), below..=below + line);
                for clipped in &shapes {
                    let shown = clipped
                        .shape
                        .visual_bounding_rect()
                        .intersect(clipped.clip_rect);
                    // The panel's own ground and frame, and the fade and arrow at a
                    // clipped edge of the whole toolbar, span both rows;
                    // they are not things the rows hold.
                    let ground = matches!(clipped.shape, egui::Shape::Mesh(_) | egui::Shape::Path(_))
                            || shown.contains_rect(first.union(second))
                        // The panel's frame: its border runs the window's
                        // width, past the panel's margins either side.
                        || shown.left() < panel.left() - SLACK && shown.right() > panel.right() + SLACK;
                    if !shown.is_positive() || ground {
                        continue;
                    }
                    let inside = |row: egui::Rect| row.expand(SLACK).contains_rect(shown);
                    let rule = shown.height() <= 2.0 * SLACK
                        && shown.top() >= first.bottom()
                        && shown.bottom() <= second.top()
                        && panel.expand(SLACK).x_range().contains(shown.left())
                        && panel.expand(SLACK).x_range().contains(shown.right());
                    assert!(
                        inside(first) || inside(second) || rule,
                        "at a {width}-point window (New… open: {open}) a shape painted at \
                         {shown:?} lies in neither row ({first:?}, {second:?}): {:?}",
                        clipped.shape
                    );
                }
                if width >= floor {
                    for (text, rect, clip) in clipped_runs(&shapes) {
                        let on_first = rect.center().y < first.bottom();
                        if on_first && !open {
                            assert!(
                                clip.expand(SLACK).contains_rect(rect),
                                "at a {width}-point window, at or above the floor, {text:?} on \
                                 the first row is cut by its edge ({rect:?} under {clip:?})"
                            );
                        }
                    }
                }
            }
        }
        removed.expect("the fixture removes its folder");
    }

    /// The toolbar panel's height in a window of each of `widths`, two
    /// frames each, over one app `prepare` put in the state a row is
    /// about.
    fn toolbar_heights(prepare: impl FnOnce(&mut ViewerApp), widths: &[f32]) -> Vec<f32> {
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        prepare(&mut app);
        widths
            .iter()
            .map(|&width| {
                let mut height = f32::NAN;
                for _ in 0..2 {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 600.0),
                        )),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| {
                        let panel = egui::Panel::top("viewer_toolbar").show(ui, |ui| {
                            let mut ops: Vec<SessionOp> = Vec::new();
                            let mut chosen = Theme::ALL[0];
                            app.toolbar_ui(ui, &mut ops, &mut chosen);
                        });
                        height = panel.response.rect.height();
                    });
                    output.textures_delta.clear();
                }
                height
            })
            .collect()
    }

    /// **The toolbar's height is one number**: the same at every window
    /// width, with a status on its strip or none, and with the canceled
    /// line and its recourse in the row. Everything under the toolbar —
    /// the viewport first — is laid out from where it ends, so a
    /// toolbar that grew by any amount would move the picture between
    /// two clicks aimed at it.
    #[test]
    fn the_toolbar_is_the_same_height_whatever_it_holds() {
        let widths = [150.0, NARROW, 1400.0, UNBOUNDED];
        let at_rest = toolbar_heights(|_| {}, &widths);
        let height = at_rest[0];
        assert!(
            height.is_finite() && height > 0.0,
            "the panel was drawn: {height}"
        );
        let said = toolbar_heights(
            |app| {
                app.status = Some(crate::frame::Message::new(
                    crate::frame::Subject::Document,
                    STATUS,
                    crate::frame::Retold::Again,
                ));
            },
            &widths,
        );
        for (what, heights) in [("at rest", at_rest), ("with a status", said)] {
            for (width, measured) in widths.iter().zip(heights) {
                assert_eq!(
                    measured, height,
                    "{what} at a {width}-point window the toolbar is {measured} points tall"
                );
            }
        }
        let canceled = canceled_line(NARROW);
        assert_eq!(canceled.height, height, "with the canceled line in the row");
        let form = toolbar_heights(|app| app.drafts.new_doc_name = Some(String::new()), &widths);
        for (width, measured) in widths.iter().zip(form) {
            assert_eq!(
                measured, height,
                "with the New… form open at a {width}-point window the toolbar is {measured} \
                 points tall"
            );
        }
    }

    /// Every text run a headless frame painted, with the rect it
    /// occupies.
    ///
    /// The toolbar's own labels, and — when the pointer is resting on
    /// a control that cannot be used — the words
    /// `on_disabled_hover_text` puts in front of the reader. Painting
    /// is the only place those words exist: `add_enabled` and
    /// `on_disabled_hover_text` hand back a `Response` and keep no
    /// value, so a row that does not read the frame can assert the
    /// refusal a control was BUILT from and never which control got
    /// it.
    fn painted_text(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, egui::Rect)> {
        fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(text) => out.push((
                    text.galley.text().to_owned(),
                    egui::Rect::from_min_size(text.pos, text.galley.size()),
                )),
                egui::Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for clipped in shapes {
            walk(&clipped.shape, &mut out);
        }
        out
    }

    /// The real toolbar in a headless context, with a pointer that can
    /// be rested on one of its controls.
    struct Toolbar {
        ctx: egui::Context,
        app: ViewerApp,
        /// Frames are numbered in seconds because a tooltip is a
        /// function of how long the pointer has been still.
        time: f64,
    }

    impl Toolbar {
        fn open() -> Self {
            let ctx = egui::Context::default();
            // A tooltip this row waited half a second for would be a
            // row about `tooltip_delay`. Nothing else about the hover
            // changes.
            ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
            let app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
                .expect("startup that needs no graphics device");
            Self {
                ctx,
                app,
                time: 0.0,
            }
        }

        /// One frame of the real [`ViewerApp::toolbar_ui`], with the
        /// pointer where the caller puts it. Answers what was painted.
        fn frame(&mut self, pointer: Option<egui::Pos2>) -> Vec<(String, egui::Rect)> {
            painted_text(&self.shapes(pointer))
        }

        /// [`Self::frame`]'s drive, answering the shapes themselves.
        fn shapes(&mut self, pointer: Option<egui::Pos2>) -> Vec<egui::epaint::ClippedShape> {
            self.time += 1.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 600.0),
                )),
                time: Some(self.time),
                events: pointer.map(egui::Event::PointerMoved).into_iter().collect(),
                ..Default::default()
            };
            let Self { ctx, app, .. } = self;
            let mut output = ctx.run_ui(input, |ui| {
                egui::Panel::top("viewer_toolbar").show(ui, |ui| {
                    let mut ops: Vec<SessionOp> = Vec::new();
                    let mut chosen = Theme::ALL[0];
                    app.toolbar_ui(ui, &mut ops, &mut chosen);
                });
            });
            // Nothing here paints, so the frame's texture delta is
            // dropped rather than uploaded.
            output.textures_delta.clear();
            output.shapes
        }

        /// **Whether the control labelled `label` is drawn live**:
        /// its label painted in the same ink as `New…`'s, which is
        /// drawn unconditionally live, rather than in the faded ink
        /// egui paints a disabled control's label with. Read with
        /// nothing hovered, so both labels are in their resting ink.
        ///
        /// A hover alone cannot tell a live control from a disabled
        /// one with no reason attached: neither shows anything.
        fn drawn_live(&mut self, label: &str) -> bool {
            self.shapes(Some(Self::ELSEWHERE));
            let landed = crate::pane::headless::landed_in(&self.shapes(Some(Self::ELSEWHERE)));
            let ink = |wanted: &str| {
                landed
                    .iter()
                    .find(|landed| landed.text == wanted)
                    .unwrap_or_else(|| panic!("the toolbar draws a control labelled {wanted}"))
                    .ink
            };
            ink(label) == ink("New…")
        }

        /// **What the toolbar puts in front of a reader who rests the
        /// pointer on the control labelled `label`** — `None` when the
        /// control is live and has nothing to explain.
        ///
        /// Read as the difference between a quiet frame and a hovered
        /// one, so it names no wording of its own: whatever the hover
        /// ADDED to the picture is what the reader gained by hovering.
        fn reason_shown_on(&mut self, label: &str) -> Option<String> {
            // The pointer is parked off the toolbar first, so that a
            // tooltip left over from the previous control is not in
            // the picture this one is measured against. egui keeps the
            // last position it was given, so "no event" is not "no
            // pointer".
            self.frame(Some(Self::ELSEWHERE));
            let quiet = self.frame(Some(Self::ELSEWHERE));
            let rect = quiet
                .iter()
                .find(|(text, _)| text == label)
                .unwrap_or_else(|| {
                    panic!("the toolbar draws a control labelled {label}: {quiet:?}")
                })
                .1;
            // Two frames with the pointer on it: egui decides hover
            // against the rect the previous frame left behind.
            self.frame(Some(rect.center()));
            let hovered = self.frame(Some(rect.center()));
            let before: Vec<&str> = quiet.iter().map(|(text, _)| text.as_str()).collect();
            let gained: Vec<String> = hovered
                .iter()
                .map(|(text, _)| text.clone())
                .filter(|text| !before.contains(&text.as_str()))
                .collect();
            assert!(
                gained.len() <= 1,
                "hovering {label} added more than one text run, so this row cannot say which is \
                 the reason: gained {gained:?}, quiet {quiet:?}, hovered {hovered:?}"
            );
            gained.into_iter().next()
        }

        /// A point inside the window and off the toolbar, for a frame
        /// in which nothing is hovered.
        const ELSEWHERE: egui::Pos2 = egui::Pos2::new(1500.0, 550.0);
    }

    /// **A cancel door is on the toolbar exactly while its gesture is
    /// in flight**: neither at rest, and the drag's door once a slot
    /// drag has begun — its in-flight state read off the door
    /// (`CancelDoor::blocked`), so the free-move door stays off while
    /// only the drag is held.
    #[test]
    fn a_cancel_door_is_on_the_toolbar_only_while_its_gesture_is_in_flight() {
        const DRAG: &str = "Cancel drag";
        const FREE_MOVE: &str = "Cancel free-move";
        let shown = |painted: &[(String, egui::Rect)], label: &str| {
            painted.iter().any(|(text, _)| text == label)
        };
        let mut toolbar = Toolbar::open();
        let rest = toolbar.frame(Some(Toolbar::ELSEWHERE));
        assert!(
            !shown(&rest, DRAG) && !shown(&rest, FREE_MOVE),
            "no gesture in flight, no cancel on the toolbar: {rest:?}"
        );
        // The plate fixture's extrude (`scene::plate_with_hole`).
        let extrude = toolbar.app.session.doc().ids()[1];
        let begun = toolbar.app.session.perform(SessionOp::BeginGesture {
            node: extrude,
            slot: pncad::document::SlotId::Distance,
        });
        assert!(begun.refusal.is_none(), "the drag begins: {begun:?}");
        let held = toolbar.frame(Some(Toolbar::ELSEWHERE));
        assert!(
            shown(&held, DRAG) && !shown(&held, FREE_MOVE),
            "a drag in flight puts its own door on the toolbar and no other: {held:?}"
        );
    }

    /// **A disabled toolbar control says what its own operation
    /// refuses** — and says it about ITSELF.
    ///
    /// Three controls are held to it: Undo, Redo, and the commit on the
    /// New-document form. For each, the words a reader actually sees
    /// are read back off the painted frame and compared with the
    /// sentence the session answers that control's own operation with.
    ///
    /// **Reading the paint is what makes this a row about the
    /// MAPPING.** A row that asserts a refusal value against the op
    /// that raises it holds the coupling and nothing else: every such
    /// assertion survives a permutation of the direction table in
    /// `toolbar_ui`, which is the map this file owns, or a swap of
    /// both arms of the direction-to-verb match. Both of those put the
    /// wrong sentence under the right button, which is the whole
    /// failure the unit exists to prevent, and only the frame can see
    /// it.
    ///
    /// **Three controls, hand-listed, and that is this row's blind
    /// spot.** A toolbar's disabled controls are not enumerable, so a
    /// fourth control
    /// added to `toolbar_ui` is not caught by this row. The instrument
    /// that finds one is the `add_enabled` sweep
    /// (`crates/viewer/README.md`, the disabled-control rule), and a
    /// gate that would hold the population rather than a reader's
    /// attention was weighed and declined
    /// (`work/ciw/viewer-disabled-control-population-has-no-gate`, closed).
    #[test]
    fn a_disabled_toolbar_control_says_what_its_own_operation_refuses() {
        let mut toolbar = Toolbar::open();
        // The New-document form is a draft the New… button opens; the
        // commit button is not drawn until it is open.
        toolbar.app.drafts.new_doc_name = Some(String::new());

        // A freshly assembled session is at the root of a history with
        // no branch beyond it, so all three are refused at once.
        for (label, op) in [
            ("Undo", SessionOp::Undo),
            ("Redo", SessionOp::Redo),
            (
                super::NEW_DOCUMENT_COMMIT,
                SessionOp::NewDocument {
                    name: String::new(),
                },
            ),
        ] {
            let shown = toolbar.reason_shown_on(label).unwrap_or_else(|| {
                panic!("{label} is disabled in this state, so hovering it says why")
            });
            // Refused, so the session is not moved by asking.
            let refused = toolbar
                .app
                .session
                .perform(op)
                .refusal
                .unwrap_or_else(|| panic!("{label}'s own operation refuses in this state"));
            assert_eq!(
                shown,
                refused.to_string(),
                "{label}: the words the reader sees are the words its own operation refuses with"
            );
        }

        // **And the history sentences name THEIR OWN direction.**
        //
        // Everything above compares two renderings of ONE value, so it
        // is true under any permutation of the direction-to-verb map:
        // swap both arms and each button says the opposite of the
        // truth with every assertion still passing. The two history
        // sentences differ by one verb and nothing else, so the verb
        // is the whole of what a reader gets, and it needs a pin that
        // does not route through the same `Display` both sides of an
        // equality do.
        //
        // The control's OWN NAME is that pin, and it is not a golden:
        // it holds a relation between two things the reader has in
        // front of them — what the button is called, and the reason it
        // gives — rather than a copy of the sentence. Re-wording the
        // refusal moves nothing here; putting the wrong verb under a
        // button reds it.
        //
        // The commit button takes no such clause: it has no sibling to
        // be confused with, and its sentence is about the name rather
        // than about the verb on the button.
        for (label, other) in [("Undo", "Redo"), ("Redo", "Undo")] {
            let shown = toolbar
                .reason_shown_on(label)
                .unwrap_or_else(|| panic!("{label} is disabled in this state"));
            let own = label.to_lowercase();
            let sibling = other.to_lowercase();
            assert!(
                shown.contains(&own),
                "the {label} button's reason does not say {own}: {shown:?}"
            );
            assert!(
                !shown.contains(&sibling),
                "the {label} button's reason is about {sibling}: {shown:?}"
            );
        }
    }

    /// **A dialog with no backend to open it says why on its own
    /// control**, in the words `ChooserBackend::unusable` answers —
    /// and a dialog that can open is drawn live and says nothing.
    ///
    /// Read off the painted frame, because the words a reader sees
    /// exist nowhere else (`painted_text`): a row over
    /// `ChooserBackend::unusable` alone holds the value and not that
    /// the two controls gate on it and show it. That the gate and the
    /// reason come from the same answer is held HERE, not by the type:
    /// a call site can still split them, and this row is what reds.
    /// Each backend is planted on the field the toolbar reads, so this
    /// holds whatever the test box's `PATH` and session bus are.
    #[test]
    fn a_dialog_with_no_backend_to_open_it_says_why_on_its_own_control() {
        use crate::platform::ChooserBackend;
        let mut toolbar = Toolbar::open();
        for backend in [
            ChooserBackend::ZenityPresent,
            ChooserBackend::PortalPossible,
            ChooserBackend::Absent,
        ] {
            toolbar.app.chooser = backend;
            for label in ["Open…", "Save As…"] {
                assert_eq!(
                    toolbar.drawn_live(label),
                    backend.unusable().is_none(),
                    "{label} under {backend:?}: live exactly when the backend is usable"
                );
                assert_eq!(
                    toolbar.reason_shown_on(label).as_deref(),
                    backend.unusable(),
                    "{label} under {backend:?}: the hover says the backend's reason, and only \
                     when it has one"
                );
            }
        }
    }

    /// **The STATUS LINE is one line**, in the real toolbar, at a narrow
    /// window and an unbounded one alike: a line that wrapped would make
    /// the strip as tall as the sentence, and the viewport under it
    /// would move with every status that came and went.
    #[test]
    fn the_toolbars_status_line_is_one_line_at_every_width() {
        for width in [NARROW, UNBOUNDED] {
            let row = toolbar_with(width, Some(STATUS));
            assert_eq!(
                row.status.len(),
                1,
                "at a {width}-point window the status is laid out on one line: {:?}",
                row.status
            );
        }
    }

    /// **What of the status line is on screen lies inside the panel, at
    /// every width**, the ones below the message floor included; the
    /// rest scrolls into reach. At or above the floor the rule above
    /// the line spans the panel and no further.
    ///
    /// The sweep runs from below the floor to past a half-tiled
    /// desktop, in steps fine enough to put the controls' last line at
    /// every position the status line could follow it from.
    #[test]
    fn the_toolbars_status_line_is_drawn_inside_the_panel_at_every_width() {
        for width in (0..=26).map(|step| 120.0 + 20.0 * step as f32) {
            let row = toolbar_with(width, Some(STATUS));
            // Below the floor the toolbar is laid out at the floor and the
            // line may begin past the window's edge, until the toolbar is
            // scrolled; at or above it, it begins on screen.
            assert!(
                width < 200.0 || !row.status.is_empty(),
                "the status line was painted at a {width}-point window"
            );
            for line in &row.status {
                let shown = line.right().min(row.status_clip.right());
                assert!(
                    shown <= row.panel.right() + SLACK,
                    "at a {width}-point window the status line is on screen {} points past \
                     the panel ({line:?} under clip {:?}, panel {:?})",
                    shown - row.panel.right(),
                    row.status_clip,
                    row.panel
                );
            }
            // Below the floor the rule is laid out at the floor, and
            // scrolls with the rest of the toolbar.
            let floor = 200.0;
            assert!(
                width < floor
                    || row.rule_right.is_finite() && row.rule_right <= row.panel.right() + SLACK,
                "at a {width}-point window the status row's separator ends at {} against a \
                 panel ending at {}",
                row.rule_right,
                row.panel.right()
            );
        }
    }

    /// **A status line wider than its region scrolls**: it is laid
    /// out on one line, wider than the panel, and a sideways wheel over
    /// it brings its end on screen.
    #[test]
    fn a_status_line_wider_than_its_region_scrolls_to_the_rest() {
        let width = 200.0;
        let at_rest = toolbar_with(width, Some(STATUS));
        let widest = at_rest
            .status
            .iter()
            .map(|line| line.right())
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            widest > at_rest.panel.right() + SLACK,
            "at a {width}-point window the status is laid out wider than the panel \
             ({widest} against panel {:?})",
            at_rest.panel
        );
        let mut step = 0;
        let scrolled = toolbar_driven(
            width,
            |app| {
                app.status = Some(crate::frame::Message::new(
                    crate::frame::Subject::Document,
                    STATUS,
                    crate::frame::Retold::Again,
                ));
            },
            Some(STATUS),
            |row| {
                let Some(first) = row.status.first() else {
                    return Vec::new();
                };
                // A sideways wheel over the line, then frames for
                // egui's smoothed scroll to spend it in.
                let over = egui::pos2(
                    first.left().max(row.status_clip.left()) + 4.0,
                    first.center().y,
                );
                step += 1;
                match step {
                    1 => vec![
                        egui::Event::PointerMoved(over),
                        egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(-4000.0, 0.0),
                            phase: egui::TouchPhase::Move,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    2..=40 => vec![egui::Event::PointerMoved(over)],
                    _ => Vec::new(),
                }
            },
        );
        let end = scrolled
            .status
            .iter()
            .map(|line| line.right())
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            end <= scrolled.status_clip.right() + SLACK,
            "scrolled to its end, the status line's end is on screen ({end} against a clip \
             ending at {}; at rest {:?}, scrolled {:?})",
            scrolled.status_clip.right(),
            at_rest.status,
            scrolled.status
        );
    }

    /// **A refused save beside the original leaves its choice on the
    /// toolbar**, in the refusal's own file names, and the save that
    /// answers it takes it down.
    #[test]
    fn a_save_beside_the_original_puts_its_choice_on_the_toolbar() {
        let dir = std::env::temp_dir().join(format!("save-choice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let (original, copy) = (dir.join("a.pncad"), dir.join("b.pncad"));
        let row = toolbar_drawn(
            UNBOUNDED,
            |app| {
                app.perform_batch(vec![SessionOp::Save(original.clone())]);
                assert!(
                    app.standing_save.is_none(),
                    "a save that lands offers nothing"
                );
                app.perform_batch(vec![SessionOp::Save(copy.clone())]);
            },
            None,
        );
        for label in [
            "Save over a.pncad",
            "Save b.pncad as a new document",
            "Dismiss",
        ] {
            assert!(
                row.painted.iter().any(|text| text == label),
                "the toolbar offers {label:?}: {:?}",
                row.painted
            );
        }
        // A second app over the original's document, so the same id.
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        app.perform_batch(vec![SessionOp::Open(original.clone())]);
        app.perform_batch(vec![SessionOp::Save(copy.clone())]);
        let standing = |app: &ViewerApp| -> Vec<crate::recourse::Offer> {
            app.standing_save
                .iter()
                .flat_map(|refused| {
                    crate::recourse::offers(crate::recourse::Failure::Refused(&refused.refusal))
                        .drawn
                })
                .collect()
        };
        let before = standing(&app);
        let fork = before.iter().find_map(|offer| match offer {
            crate::recourse::Offer::Commit(commit)
                if matches!(commit.op, SessionOp::SaveAsNewDocument(_)) =>
            {
                Some(commit.op.clone())
            }
            _ => None,
        });
        // A refusal that answers nothing leaves the choice standing.
        app.perform_batch(vec![SessionOp::SaveAsNewDocument(dir.join("notes.txt"))]);
        assert_eq!(standing(&app), before, "a refused fork answers nothing");
        app.perform_batch(vec![fork.expect("the refusal left its choice standing")]);
        let removed = std::fs::remove_dir_all(&dir);
        assert!(app.standing_save.is_none(), "the fork answered the choice");
        assert_eq!(app.session.path(), Some(copy.as_path()));
        removed.expect("the fixture removes its folder");
    }

    /// **A family handed to a seat for one body leaves "Each member" on
    /// the toolbar**: the mirror of the startup body's pattern refuses by
    /// kind, its offer stands, and taking it lands the mirror once per
    /// member and takes the offer down.
    #[test]
    fn a_mirror_of_a_pattern_leaves_each_member_on_the_toolbar() {
        use pncad::document::{Node, Operand};
        let mirror = |app: &mut ViewerApp| -> SessionOp {
            let doc = app.session.committed_doc();
            let body = doc
                .ids()
                .into_iter()
                .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
                .expect("the plate fixture holds an extrude");
            let pattern = app
                .session
                .perform(SessionOp::AddPattern {
                    input: body.into(),
                    count: 2,
                    rule: crate::session::PatternRuleSpec::Linear {
                        direction: crate::session::PatternDirection::Axis(
                            pncad::document::TargetAxis::X,
                        ),
                        spacing: crate::test_support::len(1.0),
                    },
                })
                .made
                .expect("the pattern lands");
            let cap = Operand::select(
                body,
                vec![pncad::prelude::StableName {
                    kind: pncad::prelude::EntityKind::Face,
                    node: body,
                    path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::End)],
                }],
            );
            SessionOp::AddMirror {
                body: pattern.into(),
                plane: crate::session::ToolPlane::Read(pncad::document::pose::RoleRead::plain(
                    crate::placement::plane_of(cap),
                )),
            }
        };
        let row = toolbar_drawn(
            NARROW,
            |app| {
                let op = mirror(app);
                app.perform_batch(vec![op]);
            },
            None,
        );
        assert!(
            row.painted
                .iter()
                .any(|text| text == crate::recourse::EACH_MEMBER),
            "the toolbar offers each member: {:?}",
            row.painted
        );
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        let op = mirror(&mut app);
        app.perform_batch(vec![op]);
        let each = app
            .standing_offer
            .iter()
            .flat_map(|refused| {
                crate::recourse::offers(crate::recourse::Failure::Refused(&refused.refusal)).drawn
            })
            .find_map(|offer| match offer {
                crate::recourse::Offer::Commit(commit) => Some(commit.op),
                _ => None,
            })
            .expect("the refusal's offer stands");
        assert!(
            matches!(each, SessionOp::EachMember(_)),
            "the offer is each member: {each:?}"
        );
        let before = app.session.committed_doc().ids().len();
        app.perform_batch(vec![each]);
        assert!(app.standing_offer.is_none(), "taking the offer answers it");
        assert_eq!(
            app.session.committed_doc().ids().len(),
            before + 1,
            "each member lands one node"
        );
    }

    /// **A standing offer goes with the document it was read off**: an
    /// undo after it takes it down, and so does an undo later in the
    /// refusal's own batch, so no offer is taken against a document it
    /// was not read off. The save choice stands in the same slot kind
    /// (`Standing`) and goes the same way.
    #[test]
    fn an_undo_takes_a_standing_offer_down() {
        use pncad::document::{Node, Operand};
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        let doc = app.session.committed_doc();
        let body = doc
            .ids()
            .into_iter()
            .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
            .expect("the plate fixture holds an extrude");
        // An unrelated edit, then the pattern: two states to step back over.
        app.perform_batch(vec![SessionOp::SetLabel {
            node: body,
            label: Some(pncad::document::Label::new("undone plate").expect("a label")),
        }]);
        app.perform_batch(vec![SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: crate::session::PatternRuleSpec::Linear {
                direction: crate::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: crate::test_support::len(1.0),
            },
        }]);
        let pattern = app
            .session
            .committed_doc()
            .ids()
            .into_iter()
            .find(|&id| {
                id != body
                    && crate::session::admits(
                        app.session.committed_doc(),
                        id,
                        crate::session::NodeKindWanted::Instances,
                    )
            })
            .expect("the pattern landed");
        let cap = Operand::select(
            body,
            vec![pncad::prelude::StableName {
                kind: pncad::prelude::EntityKind::Face,
                node: body,
                path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::End)],
            }],
        );
        let mirror = SessionOp::AddMirror {
            body: pattern.into(),
            plane: crate::session::ToolPlane::Read(pncad::document::pose::RoleRead::plain(
                crate::placement::plane_of(cap),
            )),
        };
        app.perform_batch(vec![mirror.clone()]);
        assert!(
            app.standing_offer.is_some(),
            "the mirror of a family offers each member"
        );
        app.perform_batch(vec![SessionOp::Undo]);
        assert!(app.standing_offer.is_none(), "an undo takes the offer down");
        app.perform_batch(vec![SessionOp::Redo]);
        app.perform_batch(vec![mirror, SessionOp::Undo]);
        assert!(
            app.standing_offer.is_none(),
            "an undo later in the refusal's batch stands nothing up"
        );
    }

    /// **Two startups are two documents**: the plate fixture mints its
    /// id, so the second launch's plate, saved at the first's file,
    /// refuses that it would replace another document.
    #[test]
    fn two_startups_mint_two_ids_and_the_second_refuses_the_firsts_file() {
        use pncad::workspace::WorkspaceError;
        let dir = std::env::temp_dir().join(format!("two-startups-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let plate = dir.join("plate.pncad");
        let start = || {
            ViewerApp::assemble_on_plate(&egui::Context::default(), pncad::tolerance::witness())
                .expect("startup that needs no graphics device")
        };
        let (mut first, mut second) = (start(), start());
        let first_id = first.session.committed_doc().id();
        assert_ne!(
            first_id,
            second.session.committed_doc().id(),
            "one plate fixture, two identities"
        );
        let saved = first.session.perform(SessionOp::Save(plate.clone()));
        assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
        let refused = second
            .session
            .perform(SessionOp::Save(plate.clone()))
            .refusal;
        let removed = std::fs::remove_dir_all(&dir);
        assert!(
            matches!(
                refused,
                Some(crate::session::Refusal::Workspace(ref error))
                    if matches!(**error, WorkspaceError::SaveWouldReplaceDocument { id, .. } if id == first_id)
            ),
            "{refused:?}"
        );
        removed.expect("the fixture removes its folder");
    }

    /// **A typed name gains the document extension** the store reads,
    /// and one that has it is left alone.
    #[test]
    fn a_chosen_save_path_gains_the_document_extension() {
        use std::path::PathBuf;
        assert_eq!(
            super::with_doc_extension(PathBuf::from("/d/part")),
            PathBuf::from("/d/part.pncad")
        );
        assert_eq!(
            super::with_doc_extension(PathBuf::from("/d/part.v2")),
            PathBuf::from("/d/part.v2.pncad")
        );
        assert_eq!(
            super::with_doc_extension(PathBuf::from("/d/part.pncad")),
            PathBuf::from("/d/part.pncad")
        );
    }

    /// **The document's name is cut at the panel's edge**: the user
    /// chose it, so it can be wider than any window.
    #[test]
    fn a_long_document_name_is_truncated_inside_the_panel() {
        let name = "a document name its author made long enough to run past any narrow toolbar";
        // A folder of its own: a save scans the folder it writes into.
        let dir = std::env::temp_dir().join(format!("long-name-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let path = dir.join(format!("{name}.pncad"));
        let shown = super::document_name(&crate::session::Backing::File(path.clone()));
        let row = toolbar_drawn(
            NARROW,
            |app| {
                let outcome = app.session.perform(SessionOp::Save(path.clone()));
                // The name is read off the session's path, not the
                // file, so the file goes before anything can fail.
                let removed = std::fs::remove_dir_all(&dir);
                assert!(outcome.refusal.is_none(), "the fixture saves: {outcome:?}");
                removed.expect("the fixture removes the folder it saved into");
            },
            Some(&shown),
        );
        assert_eq!(
            row.status.len(),
            1,
            "the name is one line: {:?}",
            row.status
        );
        assert!(
            row.status[0].right() <= row.panel.right() + SLACK,
            "the name ends inside the panel ({:?}, panel {:?})",
            row.status[0],
            row.panel
        );
    }
    /// The context startup installed onto, and the app it assembled.
    ///
    /// [`ViewerApp::assemble`] is the half of startup that needs no
    /// graphics device, and every context-wide install is in
    /// it — the `egui::Context` it is handed reaches nothing else —
    /// so a bare context is the whole subject. **No frame is run**:
    /// each install exists to be in force before anything is drawn,
    /// so the read a row owes is the one taken straight afterwards.
    fn started() -> (egui::Context, ViewerApp) {
        let ctx = egui::Context::default();
        let app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        (ctx, app)
    }

    /// **Startup states the resolved palette's polarity on the
    /// context.**
    ///
    /// Two reads, because neither alone is a statement about the
    /// install. The visuals are what the first frame paints, and they
    /// are the reason the install is where it is — but `egui`'s
    /// `fallback_theme` is `Theme::Dark` and this chrome's default
    /// palette is a dark one, so a context startup never touched
    /// already answers `dark_mode` here and that read is green over
    /// no install at all. The preference is what `apply_polarity`
    /// states — `set_theme` rather than `set_visuals`, for the reason
    /// its own doc gives — and an untouched context holds
    /// `ThemePreference::System` whichever palette resolves, so it is
    /// the read that fails when nobody applies anything.
    #[test]
    fn startup_states_the_resolved_polarity_on_the_context() {
        let (ctx, app) = started();
        let stated = ctx.options(|options| options.theme_preference);
        let wanted = match app.theme.polarity {
            Polarity::Light => egui::ThemePreference::Light,
            Polarity::Dark => egui::ThemePreference::Dark,
        };
        assert_eq!(
            stated, wanted,
            "startup resolved {:?} and left the context stating {stated:?}",
            app.theme.polarity
        );
        let dark_mode = ctx.global_style().visuals.dark_mode;
        assert_eq!(
            dark_mode,
            matches!(app.theme.polarity, Polarity::Dark),
            "startup resolved {:?} and the visuals a first frame would paint report dark_mode = {dark_mode}",
            app.theme.polarity
        );
    }

    /// **Startup turns the toolkit's wheel-zoom routing off**, so a
    /// ctrl/⌘+wheel reaches the viewport as a scroll
    /// (`pane::viewport::configure_input`). The first assertion is
    /// what makes the second a statement about startup: an untouched
    /// context routes a COMMAND wheel to zoom.
    #[test]
    fn startup_reads_every_wheel_as_a_scroll() {
        let untouched =
            egui::Context::default().options(|options| options.input_options.zoom_modifier);
        assert_ne!(
            untouched,
            egui::Modifiers::NONE,
            "the toolkit's default already reads every wheel as a scroll, so nothing below sees the install"
        );
        let (ctx, _app) = started();
        assert_eq!(
            ctx.options(|options| options.input_options.zoom_modifier),
            egui::Modifiers::NONE,
            "startup leaves a modified wheel routed to the toolkit's zoom"
        );
    }

    /// **Startup installs the chrome's numeric rule onto both of the
    /// context's styles.**
    ///
    /// Behavioural, because a `NumberFormatter` is a function value
    /// and its `PartialEq` is `Arc::ptr_eq`: a comparison against a
    /// freshly built `NumberFormatter::new(number_text)` is false
    /// however right the install is, and one that passed would be a
    /// statement about an allocation rather than about what a field
    /// will say. So the read is the text — a value spelled through
    /// the context's own formatter, against the text the door spells.
    ///
    /// **Both styles rather than whichever the polarity in force
    /// selects**, so this row reads nothing that the other install
    /// decides. That the install writes both is
    /// `widgets::field_tests::a_bare_field_survives_a_theme_switch`'s
    /// claim, and stays its claim; what is read here is that startup
    /// performs the install at all.
    ///
    /// The witness is what makes the reading a statement, and the
    /// first assertion is what says so: 40 nm in millimetres over the
    /// decimal range a length field is really handed is a value
    /// `{:.3}` cannot read back, so the door's text and the toolkit's
    /// untouched default differ there. When that assertion goes red
    /// this row can no longer see the install, whatever the other two
    /// say.
    #[test]
    fn startup_installs_the_number_rule_onto_both_of_the_contexts_styles() {
        /// 40 nm, in the millimetres a length field holds.
        const WITNESS: f64 = 4.0e-5;
        /// The decimal range a length field shown in millimetres is
        /// handed, derived at `widgets::field_tests::MM`.
        const DECIMALS: core::ops::RangeInclusive<usize> = 1..=3;

        let door = crate::widgets::number_text(WITNESS);
        let toolkit = egui::emath::format_with_decimals_in_range(WITNESS, DECIMALS);
        assert_ne!(
            door, toolkit,
            "the witness spells the same either way, so nothing below distinguishes the install from the toolkit's default"
        );

        let (ctx, _app) = started();
        let (dark, light) = ctx.options(|options| {
            (
                options.dark_style.number_formatter.clone(),
                options.light_style.number_formatter.clone(),
            )
        });
        assert_eq!(
            dark.format(WITNESS, DECIMALS),
            door,
            "the context's dark style spells {WITNESS} its own way"
        );
        assert_eq!(
            light.format(WITNESS, DECIMALS),
            door,
            "the context's light style spells {WITNESS} its own way"
        );
    }
}

/// **What the properties pane says about a selection that no longer
/// denotes**, read off a whole headless frame of the real app — so the
/// pane's own gates and deletions are held, not only the free function
/// that draws the verdict (`pane::properties::verdict_tests`).
#[cfg(test)]
mod properties_pane_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used, clippy::panic)]

    use eframe::egui;
    use pncad::document::{Axis3, Node, RecipeNodeId, SlotId};

    use super::{DocumentDerived, OFFER_OUTRUN, ViewerApp};
    use crate::session::{Selection, SessionOp};

    /// The window every whole-app row here is drawn in unless it needs
    /// a taller one.
    pub(super) const WINDOW: egui::Vec2 = egui::vec2(1600.0, 1200.0);

    pub(super) use super::drive::{app_frame, index_answered, quiescent, settle};

    /// **The wait answers a frame that paints nothing outstanding.**
    /// The startup evaluation, the display fit and the index build
    /// each run on a worker, and the toolbar says each while it runs.
    /// A wait that stopped at the landing answers the landing frame,
    /// whose fit was submitted in that same frame, so it paints
    /// `indexing…`; one that stopped after a fixed count paints
    /// whichever phase the scheduler reached.
    #[test]
    fn the_wait_answers_a_frame_with_nothing_outstanding() {
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        let mut frame = eframe::Frame::_new_kittest();
        let painted: Vec<String> = settle(&mut app, quiescent, |app| {
            app_frame(&ctx, app, &mut frame, WINDOW, None, Vec::new())
                .into_iter()
                .map(|landed| landed.text)
                .collect()
        });
        for word in ["evaluating…", "Cancel", "indexing…"] {
            assert!(
                !painted.iter().any(|text| text == word),
                "{word:?} in a settled frame: {painted:?}"
            );
        }
    }

    /// Every text the app painted with `selection` made, once it has
    /// settled ([`Driven::quiet`]), in paint order.
    fn painted_with(selection: Selection) -> Vec<String> {
        Driven::with(vec![SessionOp::Select(selection)])
            .quiet()
            .into_iter()
            .map(|(text, _)| text)
            .collect()
    }

    /// **The collapsed Properties section whose body paints `kind`'s
    /// activation button**. The one answer every row here that opens a
    /// tool reads.
    fn section_of(kind: crate::tools::ToolKind) -> Host {
        use crate::pane::create::{
            ADD_FEATURE, ASSEMBLE_PARTS, COMBINE_BODIES, REQUIREMENTS, RESHAPE_BODY,
        };
        use crate::tools::ToolKind;
        Host::Section(match kind {
            ToolKind::Loft => ADD_FEATURE,
            ToolKind::Place => ASSEMBLE_PARTS,
            ToolKind::Boolean
            | ToolKind::Split
            | ToolKind::Pattern
            | ToolKind::Part
            | ToolKind::Mirror => COMBINE_BODIES,
            ToolKind::Blend | ToolKind::Shell => RESHAPE_BODY,
            ToolKind::Assertion => REQUIREMENTS,
            ToolKind::Repick => return Host::ReadsRow,
        })
    }

    /// **Where a tool's activation button is painted** ([`section_of`]).
    #[derive(Clone, Copy, Debug)]
    enum Host {
        /// Under a collapsed Properties section, by its header.
        Section(&'static str),
        /// On a selected node's reads row, beside the slot it re-picks:
        /// the startup extrude's profile row, here.
        ReadsRow,
    }

    /// Every text the app painted once the plate fixture has
    /// LANDED, with `tool` open and `picks` fed to it as the frame
    /// feeds a click's selection (`Tools::feed`, then the batch), and
    /// the collapsed section that hosts it ([`section_of`]) clicked
    /// open.
    ///
    /// Landed first, because the survival step (`sync_scene`'s
    /// `Tools::reconcile`) only asks a face pick whether it resolves
    /// once there is a landed pair to ask — a panel read before that
    /// would show picks the next frame might drop.
    fn painted_with_tool(
        tool: crate::tools::ToolKind,
        picks: impl FnOnce(RecipeNodeId) -> Vec<Selection>,
    ) -> (RecipeNodeId, Vec<String>) {
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
            .expect("startup that needs no graphics device");
        let mut frame = eframe::Frame::_new_kittest();
        let mut paint = |app: &mut ViewerApp, events: Vec<egui::Event>| {
            app_frame(&ctx, app, &mut frame, WINDOW, None, events)
        };
        // The plate fixture's body is its extrude (`plate_with_hole`).
        let body = extrude();
        app.tools.open(tool);
        clicked(&mut app, picks(body));
        let landed = settle(&mut app, quiescent, |app| paint(app, Vec::new()));
        {
            let Host::Section(section) = section_of(tool) else {
                unreachable!("{tool:?}: a tool painted here is hosted by a section")
            };
            let at = landed
                .iter()
                .find(|landed| landed.text == section)
                .map(|landed| landed.allocated.center())
                .expect("the section header is painted");
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            paint(
                &mut app,
                vec![egui::Event::PointerMoved(at), button(true), button(false)],
            );
        }
        // Two frames more: a section's open animation and a survival
        // step that drops the pick both settle within them.
        paint(&mut app, Vec::new());
        let texts = paint(&mut app, Vec::new())
            .into_iter()
            .map(|landed| landed.text)
            .collect();
        (body, texts)
    }

    /// **A seated tool's panel, painted by the app**: the held pick's
    /// line, in the tool's role order, reaching the Properties pane
    /// through the whole frame — survival step included.
    #[test]
    fn a_seated_tool_panel_shows_its_held_picks() {
        let (_, painted) = painted_with_tool(crate::tools::ToolKind::Split, |body| {
            vec![Selection::Node(body)]
        });
        // The startup body is an extrude, named by its kind (G4: never
        // its tag).
        let line = "split target: Extrude; split plane: none picked".to_owned();
        assert!(painted.contains(&line), "{line:?} in {painted:?}");
    }

    /// **The boolean panel, painted by the app**: a union's held member
    /// in its list, reaching the Properties pane through the whole
    /// frame.
    #[test]
    fn the_boolean_panel_lists_its_held_members() {
        let (_, painted) = painted_with_tool(crate::tools::ToolKind::Boolean, |body| {
            vec![Selection::Node(body), Selection::Node(body)]
        });
        let line = "member 1: Extrude; member 2: Extrude".to_owned();
        assert!(painted.contains(&line), "{line:?} in {painted:?}");
    }

    /// **The placement editor's panel, painted by the app**: a face pick
    /// on the startup body survives the landed survival step and is said
    /// the way the seated panels say a pick. The first pick only opens
    /// the copy's placement; the second starts the mate.
    #[test]
    fn the_placement_panel_shows_its_held_picks() {
        let (_, painted) = painted_with_tool(crate::tools::ToolKind::Place, |_| {
            let cap = Selection::Face(cap_of(pncad::prelude::CapEnd::End));
            vec![cap.clone(), cap]
        });
        // A pick is the face in its words, on the copy clicked.
        let line = "on: the end cap of Extrude, on Place; to: none picked".to_owned();
        assert!(painted.contains(&line), "{line:?} in {painted:?}");
    }

    /// **The placement editor's value rows are fields**: the editor on
    /// the startup copy, its identity bundle loaded. Each row is drawn as
    /// its freedom's word and `=` (a literal's equation, `slide along x =
    /// 0`) and, next after it, a field showing the number the bundle
    /// holds — never a variable's raw id — and a value typed into one
    /// lands in the bundle as the field commits.
    #[test]
    fn the_placement_editors_value_rows_are_editable_number_fields() {
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: if key == egui::Key::A {
                egui::Modifiers::COMMAND
            } else {
                egui::Modifiers::default()
            },
        };
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let tool = crate::placement::PlacementEditor::edit(
            driven.app.session.committed_doc(),
            placement(),
        )
        .expect("the startup copy is a placement");
        driven.app.tools.open_placement(tool);
        let painted = driven.quiet();
        let words: Vec<String> = pncad::document::TargetAxis::ALL
            .into_iter()
            .flat_map(|axis| {
                [
                    <pncad::document::Coord>::slide(axis),
                    <pncad::document::Coord>::spin(axis),
                ]
            })
            .map(|coord| format!("{} =", coord.name()))
            .collect();
        let fields: Vec<(String, egui::Pos2)> = painted
            .windows(2)
            .filter(|pair| words.contains(&pair[0].0))
            .map(|pair| (pair[1].0.clone(), pair[1].1.center()))
            .collect();
        assert_eq!(
            fields.len(),
            6,
            "a field per freedom of the identity: {painted:?}"
        );
        for (text, _) in &fields {
            assert!(!text.contains('#'), "no field spells a raw id: {text:?}");
            assert_eq!(
                text.trim(),
                "0",
                "the identity's number reads as the number: {text:?}"
            );
        }
        let slide_x = painted
            .windows(2)
            .find(|pair| {
                pair[0].0
                    == format!(
                        "{} =",
                        <pncad::document::Coord>::slide(pncad::document::TargetAxis::X).name()
                    )
            })
            .map(|pair| pair[1].1.center())
            .expect("the slide along x is drawn");
        driven.click_at(slide_x);
        driven.frame(vec![key(egui::Key::A)]);
        driven.frame(vec![egui::Event::Text("5 mm".to_owned())]);
        driven.frame(vec![key(egui::Key::Enter)]);
        driven.quiet();
        let doc = driven.app.session.committed_doc();
        let written = match doc.node(placement()).map(|node| node.written(doc)) {
            Some(Node::Place { constraints, .. }) => constraints,
            other => panic!("the startup copy is a placement: {other:?}"),
        };
        assert!(
            written.iter().filter_map(|c| c.value()).any(|v| {
                v.coord == pncad::document::Coord::slide(pncad::document::TargetAxis::X)
                    && v.by.literal_value() == Some(0.005)
            }),
            "the typed value lands live on the slide along x: {written:?}"
        );
    }

    /// **A driven mate value row says what its formula reads, and fits
    /// its pane**: the startup copy's slide along x written `w / 2` (`w`
    /// 0.07 m), the placement editor opened on it, at the app's default
    /// window (1280 × 800) and the harness's. Its row reads
    /// `slide along x =`, the field holding the formula, then
    /// `= 0.035 m` — all three inside the pane — while a literal row
    /// says no value after its field. Typed text that reads as a formula
    /// says its own value before it commits; text that does not says
    /// none, and the field keeps its width between the two. An
    /// unmeasured row's note, a mate's driven offset row and a dropped
    /// value's sentence are drawn at the pane's width and read too.
    ///
    /// Red if the row drops the value or says a stale formula's, lays
    /// the field out wider than the line leaves for the value beside
    /// it, moves the field as typed text turns from reading to not, runs
    /// the unmeasured note past the pane, or the offset row or the
    /// dropped sentence drops its value.
    #[test]
    fn a_driven_mate_value_row_says_its_value_inside_the_pane() {
        use pncad::document::{Coord, Dimension, FreeVar, TargetAxis, VarName};
        let x = <Coord<pncad::document::Operand>>::slide(TargetAxis::X);
        let head = format!("{} =", x.name());
        for window in [egui::vec2(1280.0, 800.0), WINDOW] {
            let mut driven = Driven::in_window(
                vec![SessionOp::DeclareVar {
                    name: VarName::from_static("w"),
                    value: FreeVar::continuous(Dimension::Length, 0.07),
                }],
                |_| {},
                window,
            );
            driven.settle();
            {
                let session = &driven.app.session;
                let (doc, eval) = session.landed_pair().expect("landed");
                let mut editor = crate::placement::PlacementEditor::edit(doc, placement())
                    .expect("the startup copy is a placement");
                let by = crate::placement::typed_value(doc, x.clone(), "w / 2")
                    .unwrap_or_else(|error| panic!("`w / 2` is a value: {error}"));
                editor.type_value(x.clone(), by);
                let op = editor
                    .proposal(doc, eval, session.tol())
                    .unwrap_or_else(|error| panic!("the draft writes a bundle: {error}"))
                    .op();
                driven.app.perform_batch(vec![op]);
            }
            driven.settle();
            let tool = crate::placement::PlacementEditor::edit(
                driven.app.session.committed_doc(),
                placement(),
            )
            .expect("the startup copy is a placement");
            driven.app.tools.open_placement(tool);
            let row = |driven: &mut Driven| {
                let view = driven.landed();
                let at = view
                    .iter()
                    .position(|run| run.text == head)
                    .unwrap_or_else(|| {
                        panic!(
                            "{window:?}: the slide along x row is painted: {:?}",
                            view.iter().map(|run| &run.text).collect::<Vec<_>>()
                        )
                    });
                view[at..].iter().take(3).cloned().collect::<Vec<_>>()
            };
            let said = row(&mut driven);
            let texts: Vec<&str> = said.iter().map(|run| run.text.as_str()).collect();
            assert!(
                texts.len() == 3 && texts[1].starts_with("w / 2") && texts[2] == "= 0.035 m",
                "{window:?}: the row reads its formula, then the value it reads: {texts:?}"
            );
            for run in &said {
                assert!(
                    run.rows
                        .iter()
                        .all(|rect| rect.right() <= run.clip.right() + crate::pane::headless::SLACK),
                    "{window:?}: `{}` is painted past the pane: {:?} against {:?}",
                    run.text,
                    run.rows,
                    run.clip
                );
            }
            let painted = driven.quiet();
            let literal = format!("{} =", <Coord>::slide(TargetAxis::Y).name());
            let after_literal = painted
                .iter()
                .position(|(run, _)| *run == literal)
                .and_then(|at| painted.get(at + 2))
                .map(|(run, _)| run.clone());
            assert!(
                after_literal
                    .as_deref()
                    .is_none_or(|run| !run.starts_with(crate::props::DRIVEN)),
                "{window:?}: a literal row says no value after its field: {after_literal:?}"
            );

            let field = said[1].rows[0].center();
            let pane = said[0].clip;
            let typed = |driven: &mut Driven, text: &str| {
                driven.click_at(field);
                driven.frame(vec![egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::COMMAND,
                }]);
                driven.frame(vec![egui::Event::Text(text.to_owned())]);
                driven.frame(Vec::new());
                let view = driven.frame(Vec::new());
                let at = view
                    .iter()
                    .position(|(run, _)| *run == head)
                    .expect("the slide along x row is painted");
                let width = driven
                    .ctx
                    .memory(egui::Memory::focused)
                    .and_then(|id| driven.ctx.read_response(id))
                    .map(|field| field.rect.width())
                    .expect("the typed field holds the focus");
                let runs: Vec<(String, egui::Rect)> = view[at..].iter().take(3).cloned().collect();
                (runs, width)
            };
            let (reads, reading_width) = typed(&mut driven, "w / 4");
            assert!(
                reads.get(2).is_some_and(|(run, rect)| run == "= 0.0175 m"
                    && rect.right() <= pane.right() + crate::pane::headless::SLACK),
                "{window:?}: typed text that reads says its own value, inside the pane \
                 ({pane:?}): {reads:?}"
            );
            let (reads, unread_width) = typed(&mut driven, "w /");
            assert!(
                reads
                    .get(2)
                    .is_none_or(|(run, _)| !run.starts_with(crate::props::DRIVEN)),
                "{window:?}: typed text that does not read says no value: {reads:?}"
            );
            assert_eq!(
                reading_width, unread_width,
                "{window:?}: the field keeps its width as typed text stops reading"
            );

            // The rows the plate fixture does not reach, drawn as the editor
            // draws them in the room its value row has.
            let room = pane.right() - said[0].rows[0].left();
            let doc = driven.app.session.committed_doc();
            let reading = Some((doc, driven.app.session.notation()));
            let unmeasured = crate::placement::ValueRow {
                coord: <Coord<pncad::document::Operand>>::slide(TargetAxis::Y),
                by: pncad::document::Formula::zero(Dimension::Length),
                from: crate::placement::ValueFrom::Unmeasured,
            };
            let (region, drawn) = crate::pane::headless::drawn_in(room, |ui| {
                crate::pane::create::placement_value_row(
                    ui,
                    &mut Vec::new(),
                    doc,
                    reading,
                    &unmeasured,
                );
            });
            let note = crate::pane::headless::find(&drawn, crate::pane::create::NOT_MEASURED);
            for run in &drawn {
                crate::pane::headless::assert_inside(region, run);
            }
            crate::pane::headless::assert_under(
                crate::pane::headless::find(&drawn, &literal),
                note,
            );

            let mut tool = crate::placement::PlacementEditor::edit(doc, placement())
                .expect("the startup copy is a placement");
            tool.add_mate(pncad::document::VarKind::Plane);
            let at = tool.rows().len() - 1;
            let by = crate::placement::typed_offset(doc, "w / 4")
                .unwrap_or_else(|error| panic!("`w / 4` is an offset: {error}"))
                .expect("a formula, not an empty field");
            tool.set_offset(at, Some(by));
            let (region, drawn) = crate::pane::headless::drawn_in(room, |ui| {
                crate::pane::create::mate_offset_row(
                    ui,
                    doc,
                    reading,
                    placement(),
                    &tool.rows()[at],
                    at,
                    &mut Vec::new(),
                );
            });
            let texts: Vec<&str> = drawn.iter().map(|run| run.text.as_str()).collect();
            assert!(
                texts.len() == 3
                    && texts[0] == "offset ="
                    && texts[1].starts_with("w / 4")
                    && texts[2] == "= 0.0175 m",
                "{window:?}: the offset row reads its formula, then its value: {texts:?}"
            );
            for run in &drawn {
                crate::pane::headless::assert_inside(region, run);
            }

            let dropped = crate::placement::ValueRow {
                coord: x.clone(),
                by: crate::placement::typed_value(doc, x.clone(), "w / 4")
                    .unwrap_or_else(|error| panic!("`w / 4` is a value: {error}")),
                from: crate::placement::ValueFrom::Typed,
            };
            let said = crate::pane::create::dropped_equation(doc, reading, &dropped);
            assert!(
                said.starts_with(&format!("{head} w / 4")) && said.ends_with(" = 0.0175 m"),
                "{window:?}: a dropped value is said with its formula and its value: {said}"
            );
        }
    }

    /// **The placement editor derives one draft state's bundle once**:
    /// frames drawn over one draft, a value typed into a field and not
    /// yet committed among them, leave the session's one proposal of it
    /// standing, which a re-derivation in any frame would replace.
    #[test]
    fn frames_over_one_placement_draft_derive_one_proposal() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let tool = crate::placement::PlacementEditor::edit(
            driven.app.session.committed_doc(),
            placement(),
        )
        .expect("the startup copy is a placement");
        driven.app.tools.open_placement(tool);
        let painted = driven.quiet();
        let proposed = |driven: &Driven| {
            let tool = driven.app.tools.placement().expect("the editor is open");
            driven
                .app
                .session
                .placement_proposal(tool)
                .expect("a run has landed")
                .proposed
        };
        let first = proposed(&driven);
        let slide_x = painted
            .windows(2)
            .find(|pair| {
                pair[0].0
                    == format!(
                        "{} =",
                        <pncad::document::Coord>::slide(pncad::document::TargetAxis::X).name()
                    )
            })
            .map(|pair| pair[1].1.center())
            .expect("the slide along x is drawn");
        driven.click_at(slide_x);
        for typed in ["5", " ", "m", "m"] {
            driven.frame(vec![egui::Event::Text(typed.to_owned())]);
        }
        for _ in 0..4 {
            driven.frame(vec![egui::Event::PointerMoved(slide_x)]);
        }
        assert!(
            std::sync::Arc::ptr_eq(&first, &proposed(&driven)),
            "ten frames over one draft, typing included, derive no second proposal"
        );
    }

    /// **A deleted node is called deleted, and nothing claims it
    /// carries no parameters** — it carries nothing because it is not
    /// there, which the `live()` gate on that line keeps unsaid.
    #[test]
    fn a_deleted_node_is_not_said_to_carry_no_parameters() {
        let painted = painted_with(Selection::Node(RecipeNodeId::new(0, 999)));
        assert!(painted.iter().any(|text| text == "deleted"), "{painted:?}");
        assert!(
            !painted
                .iter()
                .any(|text| text.contains("carries no parameters")),
            "{painted:?}"
        );
    }

    /// **An undeclared variable is said once**: against the frame with
    /// nothing selected, the pane gains the verdict line and loses the
    /// "select a feature" prompt, and nothing else.
    #[test]
    fn an_undeclared_variable_is_said_once_in_the_pane() {
        let var = pncad::document::VarId::new(0, 0x0123_4567_89ab_cdef);
        let verdict = crate::session::Refusal::undeclared_wording(
            &pncad::document::SpokenVar::new(var, None),
        );
        let mut with = painted_with(Selection::Variable(var));
        let mut without = painted_with(Selection::None);
        assert!(
            without.iter().any(|text| text == "select a feature"),
            "the properties pane is drawn in this frame: {without:?}"
        );
        without.retain(|text| text != "select a feature");
        without.push(verdict);
        with.sort();
        without.sort();
        assert_eq!(with, without);
    }

    /// The whole app in a headless context, driven frame by frame with
    /// a pointer: for a Properties control whose words exist only on
    /// hover, and whose click has to reach the session.
    struct Driven {
        ctx: egui::Context,
        app: ViewerApp,
        frame: eframe::Frame,
        /// Frames are numbered in seconds because a tooltip is a
        /// function of how long the pointer has been still.
        time: f64,
        /// The window every frame is drawn in ([`WINDOW`] unless a row
        /// asks for another, [`Self::in_window`]).
        window: egui::Vec2,
    }

    impl Driven {
        /// A point inside the window that no control of the
        /// Properties pane sits under.
        const ELSEWHERE: egui::Pos2 = egui::Pos2::new(1590.0, 990.0);

        /// The plate fixture with `ops` performed, a node selected
        /// among them, and one frame drawn.
        fn with(ops: Vec<SessionOp>) -> Self {
            Self::with_seams(ops, |_| {})
        }

        /// [`Self::with`], over the seams `seams` puts in first.
        fn with_seams(ops: Vec<SessionOp>, seams: impl FnOnce(&mut ViewerApp)) -> Self {
            Self::in_window(ops, seams, WINDOW)
        }

        /// [`Self::with_seams`], every frame drawn in `window`.
        fn in_window(
            ops: Vec<SessionOp>,
            seams: impl FnOnce(&mut ViewerApp),
            window: egui::Vec2,
        ) -> Self {
            let ctx = egui::Context::default();
            // A tooltip this row waited for would be a row about
            // `tooltip_delay`.
            ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
            let mut app = ViewerApp::assemble_on_plate(&ctx, pncad::tolerance::witness())
                .expect("startup that needs no graphics device");
            seams(&mut app);
            app.perform_batch(ops);
            let mut driven = Self {
                ctx,
                app,
                frame: eframe::Frame::_new_kittest(),
                time: 0.0,
                window,
            };
            driven.frame(vec![egui::Event::PointerMoved(Self::ELSEWHERE)]);
            driven
        }

        /// One frame of the real app with `events` delivered.
        fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, egui::Rect)> {
            let Self {
                ctx,
                app,
                frame,
                time,
                window,
            } = self;
            Self::drawn(ctx, app, frame, (time, *window), events)
        }

        /// [`Self::frame`]'s body, over the fields [`Self::settled`]
        /// holds apart.
        fn drawn(
            ctx: &egui::Context,
            app: &mut ViewerApp,
            frame: &mut eframe::Frame,
            (time, window): (&mut f64, egui::Vec2),
            events: Vec<egui::Event>,
        ) -> Vec<(String, egui::Rect)> {
            *time += 1.0;
            app_frame(ctx, app, frame, window, Some(*time), events)
                .into_iter()
                .map(|landed| (landed.text, landed.allocated))
                .collect()
        }

        /// Frames until `until` holds ([`settle`]), each moving the
        /// pointer to `pointer` if there is one; answers the settled
        /// frame.
        fn settled(
            &mut self,
            until: impl Fn(&ViewerApp) -> bool,
            pointer: Option<egui::Pos2>,
        ) -> Vec<(String, egui::Rect)> {
            let Self {
                ctx,
                app,
                frame,
                time,
                window,
            } = self;
            settle(app, until, |app| {
                let events = pointer.map(egui::Event::PointerMoved).into_iter().collect();
                Self::drawn(ctx, app, frame, (time, *window), events)
            })
        }

        /// **The profile editor's draft offered**, as a field's commit
        /// offers it: a change marked on the draft made directly, then
        /// quiet frames, in which the editor lands it or keeps it
        /// pending.
        fn settle_draft(&mut self) {
            self.app
                .drafts
                .profile_edit
                .as_mut()
                .expect("the editor is open")
                .changed();
            self.quiet();
        }

        /// Quiet frames until the app is [`quiescent`].
        fn settle(&mut self) {
            self.settled(quiescent, Some(Self::ELSEWHERE));
        }

        /// The app once [`quiescent`], in two frames with the
        /// pointer parked away from everything: the second is what the
        /// app draws when nothing is hovered.
        fn quiet(&mut self) -> Vec<(String, egui::Rect)> {
            self.settle();
            self.frame(vec![egui::Event::PointerMoved(Self::ELSEWHERE)]);
            self.frame(vec![egui::Event::PointerMoved(Self::ELSEWHERE)])
        }

        /// Two frames with the pointer resting on `at`: egui decides
        /// hover against the rect the previous frame left behind.
        fn hovered(&mut self, at: egui::Pos2) -> Vec<(String, egui::Rect)> {
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![egui::Event::PointerMoved(at)])
        }

        /// The runs `hovered` painted that `quiet` did not.
        fn gained(
            quiet: &[(String, egui::Rect)],
            hovered: Vec<(String, egui::Rect)>,
        ) -> Vec<String> {
            hovered
                .into_iter()
                .map(|(run, _)| run)
                .filter(|run| !quiet.iter().any(|(before, _)| before == run))
                .collect()
        }

        /// Where the ONE text run reading exactly `text` was painted.
        /// **The selection's name field**: the run reading `name`
        /// nearest above the selection's Delete, which stands under the
        /// name and its status.
        fn name_above(painted: &[(String, egui::Rect)], name: &str, delete: &str) -> egui::Pos2 {
            let delete = Self::only(painted, delete);
            painted
                .iter()
                .filter(|(run, rect)| run == name && rect.center().y < delete.y)
                .max_by(|(_, a), (_, b)| a.center().y.total_cmp(&b.center().y))
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("{name:?} above {delete:?}: {painted:?}"))
        }

        fn only(painted: &[(String, egui::Rect)], text: &str) -> egui::Pos2 {
            let hits: Vec<egui::Rect> = painted
                .iter()
                .filter(|(run, _)| run == text)
                .map(|(_, rect)| *rect)
                .collect();
            assert_eq!(
                hits.len(),
                1,
                "exactly one run reads {text:?}, so the pointer can be put on it: {painted:?}"
            );
            hits[0].center()
        }

        /// **What resting the pointer on `text` adds to the picture** —
        /// the difference between a quiet frame and a hovered one, so
        /// it names no wording of its own.
        fn gained_hovering(&mut self, text: &str) -> Vec<String> {
            let quiet = self.quiet();
            let at = Self::only(&quiet, text);
            let hovered = self.hovered(at);
            Self::gained(&quiet, hovered)
        }

        /// Where each text run reading exactly `text` was painted on a
        /// quiet frame, in paint order.
        fn each(&mut self, text: &str) -> Vec<egui::Pos2> {
            self.quiet()
                .into_iter()
                .filter(|(run, _)| run == text)
                .map(|(_, rect)| rect.center())
                .collect()
        }

        /// Click the one run reading `text`, found on the next frame,
        /// then draw a frame with the pointer still on it.
        ///
        /// It does not wait: rows that hold a run open on purpose
        /// ([`gated`]) click through it, so a row that needs the
        /// picture settled first settles first.
        fn click(&mut self, text: &str) {
            let painted = self.frame(Vec::new());
            let at = Self::only(&painted, text);
            self.click_at(at);
        }

        /// **Open the `n`th doors menu painted** — its `…`, in paint
        /// order.
        fn open_doors(&mut self, n: usize) {
            let at = self.each(crate::widgets::DOORS)[n];
            self.click_at(at);
        }

        /// **Open the `n`th doors menu and click `door` in it.**
        fn door(&mut self, n: usize, door: &str) {
            self.open_doors(n);
            self.click(door);
        }

        /// Click at `at`, then draw a frame with the pointer still on
        /// it.
        fn click_at(&mut self, at: egui::Pos2) {
            let press = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![press(true), press(false)]);
            self.frame(Vec::new());
        }

        /// One quiet frame once the app is [`quiescent`], with where
        /// each run landed and the clip it was painted under.
        fn landed(&mut self) -> Vec<crate::pane::headless::Landed> {
            self.settle();
            self.time += 1.0;
            let time = Some(self.time);
            let Self {
                ctx,
                app,
                frame,
                window,
                ..
            } = self;
            app_frame(
                ctx,
                app,
                frame,
                *window,
                time,
                vec![egui::Event::PointerMoved(Self::ELSEWHERE)],
            )
        }

        /// One slot's row, as the document now holds it.
        fn row(&self, node: RecipeNodeId, slot: SlotId) -> crate::props::SlotRow {
            crate::props::slot_rows(self.app.session.doc(), node)
                .into_iter()
                .find(|row| row.slot == slot)
                .expect("the node lists the slot")
        }
    }

    /// The plate fixture's node at `at` in document order, read off the
    /// plate fixture itself (`scene::plate_with_hole`): its profile,
    /// its extrude, its placement.
    fn startup_node(at: usize) -> RecipeNodeId {
        let (doc, _) =
            crate::scene::plate_with_hole(pncad::tolerance::witness()).expect("the plate fixture");
        doc.ids()[at]
    }

    /// The plate fixture's extrude, and its one slot.
    fn extrude() -> RecipeNodeId {
        startup_node(1)
    }

    /// The plate fixture's world placement: the node its drawn copy is
    /// picked on.
    fn placement() -> RecipeNodeId {
        startup_node(2)
    }

    /// **The plate fixture with a revolve added, then `then`'s ops**:
    /// a circle off its profile's own y axis turned a full turn about
    /// it. The revolve's axis point is a vector (`SlotId::Origin`, its x
    /// and y), which is what the vector rows below are about. Answers
    /// the pane and the revolve.
    fn with_revolve(then: impl FnOnce(RecipeNodeId) -> Vec<SessionOp>) -> (Driven, RecipeNodeId) {
        let mut pane = Driven::with(vec![SessionOp::AddProfile {
            loops: vec![
                pncad::document::LoopProgram::circle(0.02, 0.0, 0.005).expect("a finite circle"),
            ],
        }]);
        let of_kind = |pane: &Driven, noun: &str| {
            let doc = pane.app.session.committed_doc();
            doc.ids()
                .into_iter()
                .filter(|&id| {
                    doc.node(id)
                        .is_some_and(|node| pncad::document::node_kind_noun(node) == noun)
                })
                .collect::<Vec<_>>()
        };
        let profile = *of_kind(&pane, "Profile")
            .last()
            .expect("the circle was added");
        // Written, non-zero numbers: a lone `0` is the constant, which
        // reads no variable and so has no unit a picker could write.
        let at = || crate::test_support::len(0.001);
        pane.app.perform_batch(vec![SessionOp::AddRevolve {
            profile,
            axis_through: [at(), at()],
            axis_heading: pncad::document::Formula::turn_over(4).expect("a quarter turn"),
            angle: crate::test_support::ang(core::f64::consts::TAU),
        }]);
        let revolve = *of_kind(&pane, "Revolve")
            .first()
            .expect("the revolve was added");
        pane.app.perform_batch(then(revolve));
        pane.quiet();
        (pane, revolve)
    }

    /// An expression with no variable in it: computed all the same,
    /// so the slot it drives has no written unit.
    const COMPUTED: &str = "1 mm + 1 mm";

    /// The sentence `SetSlotUnit` refuses a computed slot with, as the
    /// session renders it — read from the op's own admission.
    fn refusal_for(pane: &Driven, node: RecipeNodeId, slot: SlotId) -> String {
        pane.app
            .session
            .slot_unit_refusal(node, slot)
            .expect("SetSlotUnit refuses a computed slot")
            .to_string()
    }

    /// Whatever the status line holds after the frames drawn so far.
    fn status(pane: &Driven) -> Option<String> {
        pane.app
            .status
            .as_ref()
            .map(|message| message.text().to_owned())
    }

    /// The startup extrude's depth typed as `value`, after a length
    /// variable `name` declared at the same value; the extrude selected.
    fn typed_beside(name: &'static str, value: f64) -> Vec<SessionOp> {
        vec![
            SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static(name),
                value: pncad::document::FreeVar::continuous(
                    pncad::document::Dimension::Length,
                    value,
                ),
            },
            SessionOp::SetSlot {
                node: extrude(),
                slot: SlotId::Distance,
                value: crate::props::SlotValue::Continuous(value),
            },
            SessionOp::Select(Selection::Node(extrude())),
        ]
    }

    /// **The offer is a menu on the typed slot's row, and its
    /// entry writes the slot to read the variable** — the real pane,
    /// the click reaching the session as `SetSlotVariable` — and the
    /// menu takes no line of its own, so no row below it moves. The
    /// variable list says `beam` too, so the entry is the `beam` nearest
    /// the menu's button.
    #[test]
    fn the_offer_is_a_menu_whose_entry_makes_the_slot_read_the_variable() {
        let mut pane = Driven::with(typed_beside("beam", 0.004));
        let painted = pane.quiet();
        let line = Driven::only(&painted, crate::pane::properties::OFFERED);
        assert!(
            painted
                .iter()
                .any(|(run, rect)| run == crate::widgets::DOORS
                    && (rect.center().y - line.y).abs() < 4.0),
            "the offer sits on the row it is about, beside its doors ({line:?}): {painted:?}"
        );
        let opened = Driven::only(&painted, "▾");
        pane.click_at(opened);
        let painted = pane.quiet();
        let at = painted
            .iter()
            .filter(|(run, _)| run == "beam")
            .map(|(_, rect)| rect.center())
            .min_by(|p, q| p.distance(opened).total_cmp(&q.distance(opened)))
            .expect("the offered variable is in the menu");
        pane.click_at(at);
        let doc = pane.app.session.committed_doc();
        assert_eq!(
            doc.slot(extrude(), SlotId::Distance),
            doc.var_named("beam"),
            "the slot reads the variable offered"
        );
        let after = pane.quiet();
        assert!(
            !after
                .iter()
                .any(|(run, _)| run == crate::pane::properties::OFFERED),
            "an accepted offer is no longer drawn"
        );
    }

    /// **A status arriving above the rows moves no row under the
    /// pointer** (P1 of exploratory drive 1): the pointer rests on the
    /// depth's doors line while the depth is set to zero, the extrude
    /// fails, and its status and the free-move note arrive above the
    /// rows; the line stays where the pointer is. With the pointer off
    /// the pane, the same arrival moves the rows down.
    #[test]
    fn a_status_arriving_above_the_rows_moves_no_row_under_the_pointer() {
        let fail = || SessionOp::SetSlot {
            node: extrude(),
            slot: SlotId::Distance,
            value: crate::props::SlotValue::Continuous(0.0),
        };
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        let doors = |painted: &[(String, egui::Rect)]| {
            painted
                .iter()
                .find(|(run, _)| run == crate::widgets::DOORS)
                .map(|(_, rect)| rect.center())
                .expect("the depth row's doors are painted")
        };
        let painted = pane.quiet();
        let before = doors(&painted);
        pane.hovered(before);
        pane.app.perform_batch(vec![fail()]);
        let painted = pane.settled(quiescent, Some(before));
        // The status arrived above the held rows, so the hold scrolled
        // it up out of view; the toolbar's badge says the failure.
        assert!(
            painted.iter().any(|(run, _)| run.starts_with("failed: ")),
            "the premise: the extrude failed: {painted:?}"
        );
        let painted = pane.hovered(before);
        let after = doors(&painted);
        assert!(
            (after.y - before.y).abs() < 1.0,
            "the line under the pointer stays put: {before:?} then {after:?}"
        );
        // Off the pane: [`Driven::ELSEWHERE`] is on the pane's foot.
        let off_the_pane = egui::pos2(400.0, 600.0);
        let mut away = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        away.quiet();
        away.hovered(off_the_pane);
        away.app.perform_batch(vec![fail()]);
        away.settled(quiescent, Some(off_the_pane));
        let painted = away.hovered(off_the_pane);
        let moved = doors(&painted);
        assert!(
            moved.y > before.y + 10.0,
            "the premise: with the pointer away, the status pushes it down: {before:?} then {moved:?}"
        );
    }

    /// Where the depth row's doors (its `…`, the first painted) are.
    fn depth_doors(painted: &[(String, egui::Rect)]) -> egui::Pos2 {
        painted
            .iter()
            .find(|(run, _)| run == crate::widgets::DOORS)
            .map(|(_, rect)| rect.center())
            .expect("the depth row's doors are painted")
    }

    fn rev_depth(value: f64) -> SessionOp {
        SessionOp::SetSlot {
            node: extrude(),
            slot: SlotId::Distance,
            value: crate::props::SlotValue::Continuous(value),
        }
    }

    /// **A status arriving above the sweep form moves no button under
    /// the pointer**: the profile fails on a worker while the pointer
    /// rests on its `Revolve` button, below the status, which is a block
    /// of its own (`pane::hold`).
    #[test]
    fn a_status_arriving_above_the_sweep_form_moves_no_button_under_the_pointer() {
        let profile = startup_node(0);
        let fail = SessionOp::SetSlot {
            node: profile,
            slot: SlotId::Profile {
                loop_: 1,
                step: 0,
                arg: pncad::document::StepArg::CenterX,
            },
            value: crate::props::SlotValue::Continuous(0.05),
        };
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(profile))]);
        let painted = pane.quiet();
        // The inspector's act: the lowest `Revolve` drawn.
        let find = |painted: &[(String, egui::Rect)]| {
            painted
                .iter()
                .filter(|(run, _)| run == crate::pane::create::REVOLVE)
                .map(|(_, rect)| rect.center())
                .max_by(|a, b| a.y.total_cmp(&b.y))
                .unwrap_or_else(|| panic!("the sweep form's button: {painted:?}"))
        };
        let before = find(&painted);
        pane.hovered(before);
        pane.app.perform_batch(vec![fail]);
        let painted = pane.settled(quiescent, Some(before));
        // The status arrived above the held button, so the hold
        // scrolled it out of view; the toolbar's badge says the failure.
        assert!(
            painted.iter().any(|(run, _)| run.starts_with("failed: ")),
            "premise: the profile failed: {painted:?}"
        );
        let painted = pane.hovered(before);
        let after = find(&painted);
        assert!(
            (after.y - before.y).abs() < 1.0,
            "the Revolve button under the pointer stays put: {before:?} then {after:?}"
        );
    }

    /// REVIEW claim 1: a status LEAVING above the rows, pane at its top.
    #[test]
    fn rev_a_status_leaving_above_the_rows_moves_no_row_under_the_pointer() {
        let mut pane = Driven::with(vec![
            rev_depth(0.0),
            SessionOp::Select(Selection::Node(extrude())),
        ]);
        let painted = pane.quiet();
        assert!(
            painted.iter().any(|(run, _)| run == "FAILED"),
            "premise: failing"
        );
        let before = depth_doors(&painted);
        pane.hovered(before);
        pane.app.perform_batch(vec![rev_depth(0.005)]);
        pane.settled(quiescent, Some(before));
        let painted = pane.hovered(before);
        assert!(
            !painted.iter().any(|(run, _)| run == "FAILED"),
            "premise: recovered"
        );
        let after = depth_doors(&painted);
        assert!(
            (after.y - before.y).abs() < 1.0,
            "the line under the pointer stays put: {before:?} then {after:?}"
        );
    }

    /// REVIEW claim 1: the held scroll after the pointer leaves and the status goes.
    #[test]
    fn rev_a_held_scroll_is_given_back_when_the_status_goes() {
        let off = egui::pos2(400.0, 600.0);
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        let painted = pane.quiet();
        let before = depth_doors(&painted);
        let heading: Vec<egui::Pos2> = painted
            .iter()
            .filter(|(run, _)| run == "select a feature" || run == "Properties")
            .map(|(_, rect)| rect.center())
            .collect();
        pane.hovered(before);
        pane.app.perform_batch(vec![rev_depth(0.0)]);
        pane.settled(quiescent, Some(before));
        pane.hovered(before);
        pane.hovered(off);
        pane.app.perform_batch(vec![rev_depth(0.005)]);
        pane.settled(quiescent, Some(off));
        let painted = pane.hovered(off);
        let after = depth_doors(&painted);
        let heading_after: Vec<egui::Pos2> = painted
            .iter()
            .filter(|(run, _)| run == "select a feature" || run == "Properties")
            .map(|(_, rect)| rect.center())
            .collect();
        eprintln!("heading {heading:?} -> {heading_after:?}; range? {before:?} -> {after:?}");
        assert!(
            (after.y - before.y).abs() < 1.0,
            "same document, same selection, same pane: {before:?} then {after:?}"
        );
    }

    /// REVIEW claim 1: every frame after an arrival, not just the settled one.
    #[test]
    fn rev_no_frame_shows_the_row_moved() {
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        let painted = pane.quiet();
        let before = depth_doors(&painted);
        pane.hovered(before);
        pane.app.perform_batch(vec![rev_depth(0.0)]);
        let mut ys = Vec::new();
        for _ in 0..40 {
            let painted = pane.frame(vec![egui::Event::PointerMoved(before)]);
            ys.push(
                painted
                    .iter()
                    .filter(|(run, _)| run == crate::widgets::DOORS || run == "FAILED")
                    .map(|(run, rect)| (run.clone(), rect.center().y))
                    .collect::<Vec<_>>(),
            );
        }
        eprintln!("before {before:?}\n{ys:?}");
        assert!(
            ys.iter()
                .flatten()
                .filter(|(run, _)| run == crate::widgets::DOORS)
                .all(|(_, y)| (y - before.y).abs() < 1.0),
            "{ys:?}"
        );
    }

    /// REVIEW claim 6: an open naming field takes the keyboard again
    /// when its row is drawn again after a pick elsewhere and back.
    #[test]
    fn rev_the_naming_field_does_not_take_the_keyboard_back_later() {
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        pane.quiet();
        pane.door(0, "name…");
        pane.frame(vec![egui::Event::Text("a".to_owned())]);
        assert_eq!(
            pane.app.drafts.name_draft.as_ref().map(|d| d.text.clone()),
            Some("a".to_owned()),
            "premise: the field opened with the keyboard"
        );
        pane.app
            .perform_batch(vec![SessionOp::Select(Selection::Node(startup_node(0)))]);
        pane.quiet();
        pane.app
            .perform_batch(vec![SessionOp::Select(Selection::Node(extrude()))]);
        pane.quiet();
        pane.frame(vec![egui::Event::Text("f".to_owned())]);
        assert_eq!(
            pane.app.drafts.name_draft.as_ref().map(|d| d.text.clone()),
            Some("a".to_owned()),
            "a key typed after a pick does not land in the field opened before it"
        );
    }

    /// REVIEW claim 8: the refusal's sentence for every dimension.
    #[test]
    fn rev_refused_words_read_for_every_dimension() {
        let (doc, _) =
            crate::scene::plate_with_hole(pncad::tolerance::witness()).expect("the plate");
        let refused = crate::session::parse_text(&doc, "5 inches").expect_err("refused");
        let said: Vec<String> = pncad::document::Dimension::ALL
            .into_iter()
            .map(|dimension| crate::pane::properties::refused_words(&refused, dimension))
            .collect();
        eprintln!("{said:#?}");
        assert!(
            said.iter()
                .all(|s| !s.contains("a angle") && !s.contains("in .")),
            "{said:#?}"
        );
    }

    /// **Declining is a menu entry too**, and it leaves the document
    /// where it was: the slot keeps the variable its typed value minted.
    #[test]
    fn keep_separate_declines_the_offer_and_moves_no_document() {
        let mut pane = Driven::with(typed_beside("beam", 0.004));
        pane.quiet();
        let minted = pane
            .app
            .session
            .committed_doc()
            .slot(extrude(), SlotId::Distance);
        let steps = pane.app.session.history().len();
        pane.click("▾");
        pane.click(crate::pane::properties::KEEP_SEPARATE);
        let after = pane.quiet();
        assert!(
            !after
                .iter()
                .any(|(run, _)| run == crate::pane::properties::OFFERED)
        );
        assert_eq!(pane.app.session.history().len(), steps, "no undo step");
        assert_eq!(
            pane.app
                .session
                .committed_doc()
                .slot(extrude(), SlotId::Distance),
            minted
        );
    }

    /// **The naming field opens empty and stores nothing until a name
    /// is committed** (VR2; Ev, PR 4247: no proposal): the field holds
    /// no text, its commit is disabled while it names nothing, the
    /// document holds no name while it is open, and the commit is one
    /// `RenameVar` of the variable the slot reads.
    #[test]
    fn the_naming_field_opens_empty_and_stores_only_on_commit() {
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        pane.quiet();
        let var = pane
            .app
            .session
            .committed_doc()
            .slot(extrude(), SlotId::Distance)
            .expect("the extrude reads its depth");
        assert!(pane.app.session.committed_doc().var_name(var).is_none());
        pane.door(0, "name…");
        assert_eq!(
            pane.app.drafts.name_draft,
            Some(crate::drafts::NameDraft {
                node: extrude(),
                slot: SlotId::Distance,
                var,
                share: false,
                text: String::new(),
            }),
            "the field opens empty, for the variable the slot reads"
        );
        pane.quiet();
        pane.click("Name");
        assert!(
            pane.app.session.committed_doc().var_name(var).is_none(),
            "an empty field names nothing"
        );
        pane.app
            .drafts
            .name_draft
            .as_mut()
            .expect("the field is still open")
            .text = "distance".to_owned();
        pane.quiet();
        assert!(
            pane.app.session.committed_doc().var_name(var).is_none(),
            "typed text stores nothing until committed"
        );
        pane.click("Name");
        let doc = pane.app.session.committed_doc();
        assert_eq!(
            doc.var_name(var).map(|name| name.as_str()),
            Some("distance")
        );
        assert_eq!(doc.slot(extrude(), SlotId::Distance), Some(var));
        assert!(pane.app.drafts.name_draft.is_none(), "the field closes");
    }

    /// **An open naming field names the variable it was opened for and
    /// no other**: accepting an offer while the field is open makes the
    /// slot read the named `beam`, and the field closes rather than
    /// rename `beam` through the slot.
    #[test]
    fn a_naming_field_closes_when_its_slot_reads_another_variable() {
        let mut pane = Driven::with(typed_beside("beam", 0.004));
        pane.quiet();
        pane.door(0, "name…");
        assert!(pane.app.drafts.name_draft.is_some(), "the field is open");
        let beam = pane
            .app
            .session
            .committed_doc()
            .var_named("beam")
            .expect("beam is declared");
        let accepted = pane.app.session.perform(SessionOp::SetSlotVariable {
            node: extrude(),
            slot: SlotId::Distance,
            var: beam,
            name: None,
        });
        assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
        let painted = pane.quiet();
        assert!(pane.app.drafts.name_draft.is_none(), "the field closes");
        assert!(!painted.iter().any(|(run, _)| run == "Name"));
        assert_eq!(
            pane.app
                .session
                .committed_doc()
                .var_name(beam)
                .map(|name| name.as_str()),
            Some("beam"),
            "beam keeps its name"
        );
    }

    /// **Accepting an unnamed offer names it and shares it as one
    /// step** (VR2: a variable two slots share has a name): a revolve's
    /// axis point x and the extrude's depth are typed alike, so the depth is
    /// offered the origin's unnamed variable; its button opens the empty
    /// naming field rather than sharing it, the document moving not at
    /// all, and the commit names it and makes the depth read it in one
    /// undo step, which undo takes back whole.
    #[test]
    fn accepting_an_unnamed_offer_opens_the_name_field_and_shares_as_one_step() {
        let value = 0.004;
        let (mut pane, revolve) = with_revolve(|revolve| {
            vec![
                SessionOp::SetSlot {
                    node: revolve,
                    slot: SlotId::Origin(pncad::document::Axis3::X),
                    value: crate::props::SlotValue::Continuous(value),
                },
                SessionOp::SetSlot {
                    node: extrude(),
                    slot: SlotId::Distance,
                    value: crate::props::SlotValue::Continuous(value),
                },
                SessionOp::Select(Selection::Node(extrude())),
            ]
        });
        pane.quiet();
        let doc = pane.app.session.committed_doc();
        let origin = doc
            .slot(revolve, SlotId::Origin(pncad::document::Axis3::X))
            .expect("the revolve reads its axis point x");
        assert!(doc.var_name(origin).is_none(), "the premise: it is unnamed");
        let offered = pane.app.session.offered(extrude(), SlotId::Distance);
        let offer = offered
            .iter()
            .find(|offer| offer.var == origin)
            .expect("the origin's variable is offered")
            .label
            .clone();
        let steps = pane.app.session.history().len();
        pane.click("▾");
        pane.click(&offer);
        assert_eq!(
            pane.app.drafts.name_draft,
            Some(crate::drafts::NameDraft {
                node: extrude(),
                slot: SlotId::Distance,
                var: origin,
                share: true,
                text: String::new(),
            }),
            "the field opens empty, for the variable offered"
        );
        assert_eq!(pane.app.session.history().len(), steps, "nothing moved yet");
        pane.app
            .drafts
            .name_draft
            .as_mut()
            .expect("the field is open")
            .text = "gap".to_owned();
        pane.quiet();
        let prior = pane.app.session.committed_doc().clone();
        pane.click("Name");
        let doc = pane.app.session.committed_doc();
        assert_eq!(doc.var_name(origin).map(|name| name.as_str()), Some("gap"));
        assert_eq!(
            doc.slot(extrude(), SlotId::Distance),
            Some(origin),
            "the depth reads the named variable"
        );
        assert_eq!(pane.app.session.history().len(), steps + 1, "one step");
        assert!(pane.app.drafts.name_draft.is_none(), "the field closes");
        assert!(pane.app.session.perform(SessionOp::Undo).refusal.is_none());
        assert!(
            pane.app.session.committed_doc().bit_eq(&prior),
            "undo takes the name and the share back whole"
        );
    }

    /// **The naming field takes the keyboard as it opens**, as every
    /// door's field does: what is typed next is the name.
    #[test]
    fn the_naming_field_takes_the_keyboard_as_it_opens() {
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        pane.quiet();
        pane.door(0, "name…");
        pane.frame(vec![egui::Event::Text("depth".to_owned())]);
        assert_eq!(
            pane.app
                .drafts
                .name_draft
                .as_ref()
                .map(|draft| draft.text.as_str()),
            Some("depth"),
            "the typing lands in the field"
        );
    }

    /// **A name the door refuses leaves the field open with its text**:
    /// `distance` is taken, so `RenameVar` refuses, the variable stays
    /// unnamed, and the person's text is still there to amend.
    #[test]
    fn a_refused_name_keeps_the_field_and_its_text() {
        let mut pane = Driven::with(typed_beside("distance", 0.009));
        pane.quiet();
        pane.door(0, "name…");
        let draft = pane
            .app
            .drafts
            .name_draft
            .as_mut()
            .expect("the field is open");
        assert!(draft.text.is_empty(), "the field opens empty");
        draft.text = "distance".to_owned();
        let var = draft.var;
        pane.click("Name");
        assert!(pane.app.session.committed_doc().var_name(var).is_none());
        assert_eq!(
            pane.app
                .drafts
                .name_draft
                .as_ref()
                .map(|draft| draft.text.as_str()),
            Some("distance"),
            "the field and its text stay"
        );
    }

    /// **A selected variable that has a name is renamed at its row**,
    /// and a name another variable holds is the edit door's to refuse:
    /// the field opens holding the variable's name, a new one commits
    /// as one `RenameVar` step, and `post`, taken, leaves the name
    /// where it was, says the door's own refusal on the status line,
    /// and keeps the typed text to amend.
    #[test]
    fn a_named_variable_is_renamed_at_its_row_and_a_taken_name_is_refused() {
        let declare = |name: &'static str, value: f64| SessionOp::DeclareVar {
            name: pncad::document::VarName::from_static(name),
            value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Length, value),
        };
        let mut pane = Driven::with(vec![declare("beam", 0.004), declare("post", 0.006)]);
        let beam = pane
            .app
            .session
            .committed_doc()
            .var_named("beam")
            .expect("beam is declared");
        pane.perform(SessionOp::Select(Selection::Variable(beam)));
        let steps = pane.app.session.history().len();
        let draft = pane
            .app
            .drafts
            .rename_draft
            .as_mut()
            .expect("the selected variable's row draws its rename field");
        assert_eq!(draft.text, "beam", "the field holds the variable's name");
        draft.text = "girder".to_owned();
        pane.click(crate::pane::properties::RENAME_COMMIT);
        pane.quiet();
        let girder = pncad::document::VarName::from_static("girder");
        assert_eq!(
            pane.app.session.committed_doc().var_name(beam),
            Some(&girder),
            "the rename landed"
        );
        assert_eq!(pane.app.session.history().len(), steps + 1, "one step");

        let taken = SessionOp::RenameVar {
            var: beam,
            name: Some(pncad::document::VarName::from_static("post")),
        };
        let refused = crate::session::DocSession::inline(
            pane.app.session.committed_doc().clone(),
            pncad::tolerance::witness(),
        )
        .perform(taken)
        .refusal
        .expect("the edit door refuses a taken name");
        pane.app
            .drafts
            .rename_draft
            .as_mut()
            .expect("the field stays drawn")
            .text = "post".to_owned();
        pane.click(crate::pane::properties::RENAME_COMMIT);
        assert_eq!(
            pane.app.session.committed_doc().var_name(beam),
            Some(&girder),
            "a taken name renames nothing"
        );
        let said = pane.app.status.as_ref().map(|m| m.text().to_owned());
        assert!(
            said.as_deref()
                .is_some_and(|said| said.contains(&crate::shown(&refused))),
            "the door's refusal {:?} is on the status line: {said:?}",
            crate::shown(&refused)
        );
        pane.quiet();
        assert_eq!(
            pane.app
                .drafts
                .rename_draft
                .as_ref()
                .map(|draft| draft.text.as_str()),
            Some("post"),
            "the typed text stays to amend"
        );
    }

    /// **A driven slot's unit picker is drawn, cannot be opened, and
    /// says what `SetSlotUnit` would refuse with** — the whole app,
    /// the real pane, a slot made driven through the real door.
    ///
    /// The runtime value that makes it false is a picker gated on
    /// anything weaker than the op's admission: hovered, it would say
    /// nothing, and clicked it would open and offer a pick the op then
    /// refuses.
    #[test]
    fn a_driven_slots_unit_picker_is_disabled_with_the_refusal_it_would_get() {
        let mut pane = Driven::with(vec![
            SessionOp::SetSlotExpression {
                node: extrude(),
                slot: SlotId::Distance,
                text: COMPUTED.to_owned(),
            },
            SessionOp::Select(Selection::Node(extrude())),
        ]);
        let before = pane.row(extrude(), SlotId::Distance);
        assert!(before.driver.is_driven(), "the setup drove the slot");
        // No writable component, so no unit: the door says why.
        pane.open_doors(0);
        let gained = pane.gained_hovering(crate::widgets::UNIT_DOOR);
        let said = refusal_for(&pane, extrude(), SlotId::Distance);
        assert_eq!(
            gained,
            vec![said.clone()],
            "the hover is the op's own sentence"
        );
        // Planted, not only compared with the one home: the words a
        // reader gets for this row.
        assert_eq!(
            said,
            "the distance slot on Extrude is computed, so it has no written unit to change — \
             set an expression to change what it says"
        );
        pane.click(crate::widgets::UNIT_DOOR);
        let after = pane.quiet();
        assert!(
            !after.iter().any(|(run, _)| run == "mm"),
            "a refused unit door does not open: {after:?}"
        );
        assert_eq!(pane.row(extrude(), SlotId::Distance), before);
    }

    /// A seam that answers a request only on the poll after
    /// `hold` polls have come back empty: a run that lands a known
    /// number of frames late.
    struct Late<S> {
        inner: S,
        hold: usize,
        polls: usize,
    }

    impl<S> Late<S> {
        fn new(inner: S, hold: usize) -> Self {
            Self {
                inner,
                hold,
                polls: 0,
            }
        }

        /// Whether this poll is one the seam holds back.
        fn holds(&mut self) -> bool {
            self.polls += 1;
            self.polls <= self.hold
        }
    }

    impl crate::evalseam::EvalService for Late<crate::evalseam::InlineEvaluator> {
        fn submit(&mut self, request: crate::evalseam::EvalRequest) {
            self.polls = 0;
            self.inner.submit(request);
        }

        fn cancel(&mut self) {
            self.inner.cancel();
        }

        fn poll(&mut self) -> Option<crate::evalseam::EvalDone> {
            if self.holds() {
                None
            } else {
                self.inner.poll()
            }
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    impl crate::evalseam::IndexService for Late<crate::evalseam::InlineIndexer> {
        fn submit(&mut self, request: crate::evalseam::IndexRequest) {
            self.polls = 0;
            self.inner.submit(request);
        }

        fn poll(&mut self) -> Option<crate::evalseam::IndexDone> {
            if self.holds() {
                None
            } else {
                self.inner.poll()
            }
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// **The hover diff settles the app first.** The diff is of the
    /// whole app, so a run that lands between its quiet frame and its
    /// hovered one turns the toolbar's `evaluating…` into `indexing…`,
    /// and the new label reads as the hover's.
    ///
    /// Forced here: the startup evaluation is held for the frame
    /// [`Driven::with`] draws and the two a quiet read draws unsettled,
    /// and lands on the first hovered frame; the index build it asks
    /// for is held a frame more, so the second hovered frame is
    /// still indexing. Only [`Driven::quiet`]'s settle keeps it out.
    #[test]
    fn a_hover_diff_waits_for_a_run_that_lands_between_its_frames() {
        let mut pane =
            Driven::with_seams(vec![SessionOp::Select(Selection::Node(extrude()))], |app| {
                let tol = pncad::tolerance::witness();
                app.session = crate::session::DocSession::new(
                    app.session.doc().clone(),
                    tol,
                    Box::new(Late::new(crate::evalseam::InlineEvaluator::new(), 3)),
                );
                app.picks = crate::pickcache::PickCache::new(Box::new(Late::new(
                    crate::evalseam::InlineIndexer::new(),
                    1,
                )));
            });
        assert_eq!(
            pane.app.session.outstanding(),
            crate::session::Outstanding::Evaluating,
            "the startup run is still held after the first frame"
        );
        let gained = pane.gained_hovering(crate::pane::properties::DISPLAY);
        assert!(
            gained.is_empty(),
            "the diff holds only what the hover drew: {gained:?}"
        );
    }

    /// **The same drive on a literal slot opens the picker and the
    /// pick lands** — the row that keeps the one above from passing
    /// because the harness missed the combo, and that no sentence is
    /// owed where the op would accept.
    #[test]
    fn a_literal_slots_unit_picker_opens_and_says_nothing() {
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        pane.open_doors(0);
        // Resting on the unit door opens its units and says nothing
        // else: no sentence, no refusal.
        let mut gained = pane.gained_hovering(crate::widgets::UNIT_DOOR);
        gained.retain(|run| run != "⏵");
        let mut units: Vec<String> =
            crate::widgets::unit_choices(pncad::document::Dimension::Length)
                .into_iter()
                .map(|unit| unit.symbol().to_owned())
                .collect();
        gained.sort();
        units.sort();
        assert_eq!(gained, units, "the unit door says nothing, it opens");
        pane.click(crate::widgets::UNIT_DOOR);
        pane.click("mm");
        assert_eq!(
            pane.row(extrude(), SlotId::Distance).unit,
            Some(pncad::prelude::MM.def())
        );
    }

    /// **A driven slot's row stays inside the Properties pane however
    /// long its expression** — drawn by the real `slot_group_ui`. The
    /// field says the expression ahead of its value, cut short to the
    /// field's room, and the value whole; the whole expression is never
    /// painted on the row.
    #[test]
    fn a_long_driven_source_stays_inside_the_properties_pane() {
        let source = vec!["1 mm"; 40].join(" + ");
        let mut pane = Driven::with(vec![
            SessionOp::SetSlotExpression {
                node: extrude(),
                slot: SlotId::Distance,
                text: source.clone(),
            },
            SessionOp::Select(Selection::Node(extrude())),
        ]);
        let row = pane.row(extrude(), SlotId::Distance);
        assert_eq!(row.source.as_deref(), Some(source.as_str()));
        let showing =
            crate::pane::properties::slot_showing(&row, None, None, pane.app.session.notation());
        assert_eq!(showing.expression.as_deref(), Some(source.as_str()));
        let field = showing.text.expect("a driven row shows its reading");
        assert_eq!(field, "0.04 m");
        let landed = pane.landed();
        let head = landed
            .iter()
            .find(|landed| landed.text.starts_with("= ") && landed.text.contains('…'))
            .unwrap_or_else(|| panic!("the field's head is painted, cut short"));
        let value = landed
            .iter()
            .find(|landed| landed.text == field)
            .unwrap_or_else(|| panic!("`{field}` was never painted"));
        for run in [head, value] {
            for line in &run.rows {
                assert!(
                    line.right() <= run.clip.right() + crate::pane::headless::SLACK,
                    "`{}` ends {} points past the pane",
                    run.text,
                    line.right() - run.clip.right()
                );
            }
        }
        assert!(
            !landed.iter().any(|landed| landed.text.contains(&source)),
            "the whole source is not painted on the row"
        );
    }

    /// **Each component of a driven vector opens its edit on its OWN
    /// source**, and clicking away from it writes nothing — over a
    /// revolve's axis point, the vector a document holds.
    #[test]
    fn each_driven_vector_component_edits_its_own_source() {
        let axes = [Axis3::X, Axis3::Y];
        let sources = ["1.5 mm + 0.5 mm", "2.5 mm + 0.5 mm"];
        let (mut pane, pattern) = with_revolve(|_| Vec::new());
        let mut ops: Vec<SessionOp> = axes
            .iter()
            .zip(sources)
            .map(|(axis, source)| SessionOp::SetSlotExpression {
                node: pattern,
                slot: SlotId::Origin(*axis),
                text: source.to_owned(),
            })
            .collect();
        ops.push(SessionOp::Select(Selection::Node(pattern)));
        pane.app.perform_batch(ops);
        pane.quiet();
        let history = pane.app.session.history().len();
        for (axis, source) in axes.iter().zip(sources) {
            let shown = crate::props::field_text(
                &pane.row(pattern, SlotId::Origin(*axis)),
                pane.app.session.notation(),
            )
            .expect("a driven row shows its reading");
            pane.click(&shown);
            let open = pane.frame(Vec::new());
            assert!(
                open.iter().any(|(run, _)| run == source),
                "the {axis:?} field's edit opens on `{source}`: {open:?}"
            );
            for other in sources.iter().filter(|other| **other != source) {
                assert!(
                    !open.iter().any(|(run, _)| run == other),
                    "and not on `{other}`"
                );
            }
            let away = |pressed| egui::Event::PointerButton {
                pos: Driven::ELSEWHERE,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            pane.frame(vec![away(true), away(false)]);
            pane.quiet();
        }
        assert_eq!(
            pane.app.session.history().len(),
            history,
            "clicking into each field and away wrote nothing"
        );
    }

    /// A session over two instances of one part, each placed into the
    /// world by itself, and the two instance ids in document order.
    ///
    /// The part is never resolved: the hide's admission is a question
    /// about the recipe, so the instances fail to evaluate and the
    /// Properties pane draws their checkboxes all the same.
    fn two_instances() -> (crate::session::DocSession, [RecipeNodeId; 2]) {
        use pncad::document::{ContentPin, DocRef, DocumentId, Node, Operand, ProfileDoc, VarId};
        let tol = pncad::tolerance::witness();
        let part = DocRef {
            id: DocumentId::derive("shown-part"),
            pin: ContentPin::of_bytes(b"shown-part"),
        };
        let mut doc = ProfileDoc::empty(DocumentId::derive("shown-asm"), tol);
        let insert = |doc: &mut ProfileDoc, node| crate::test_support::insert_into(doc, node, tol);
        let world = || Operand::Var(VarId::WORLD);
        let stand = || pncad::document::stand().bundle();
        let a = insert(&mut doc, Node::instantiate_part(part, world(), stand()));
        let b = insert(&mut doc, Node::instantiate_part(part, world(), stand()));
        let mut session = crate::session::DocSession::inline(doc, tol);
        session.pump();
        (session, [a, b])
    }

    /// **A failed instance's Properties checkbox is live, silent, and
    /// the click hides its own body.**
    #[test]
    fn a_failed_instances_checkbox_is_live_and_hides_its_own_body() {
        let (session, [a, _]) = two_instances();
        let mut pane = Driven::with_seams(vec![SessionOp::Select(Selection::Node(a))], |app| {
            app.session = session
        });
        pane.click(crate::pane::properties::DISPLAY);
        let at = pane.each("shown in viewport");
        assert_eq!(at.len(), 1, "one display toggle: {at:?}");
        let quiet = pane.quiet();
        assert!(Driven::gained(&quiet, pane.hovered(at[0])).is_empty());
        pane.click_at(at[0]);
        pane.quiet();
        assert_eq!(
            pane.app.session.display().toggled(),
            &std::collections::BTreeMap::from([(a, false)])
        );
    }

    /// **Two instances of a part that resolves, the first placed into
    /// the world by a placement that builds**, opened from a workspace:
    /// the first instance is one the default picture leaves out. The part
    /// has to resolve: an instance of one that does not has no value, so
    /// its placement has none either, and the instance is a stand-in,
    /// drawn.
    fn an_undrawn_instance() -> (crate::session::DocSession, RecipeNodeId, FixtureDir) {
        use crate::test_support::{inserted, placed, square_profile};
        use pncad::document::{DocRef, DocumentId, Node, Operand, ProfileDoc, VarId};
        let tol = pncad::tolerance::witness();
        let dir = std::env::temp_dir().join(format!(
            "viewer-undrawn-instance-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("clear the fixture directory");
        }
        std::fs::create_dir_all(&dir).expect("create the fixture directory");
        let mut ws = pncad::workspace::Workspace::open(&dir).expect("the workspace opens");
        let (part, profile) = square_profile(
            &ProfileDoc::empty(DocumentId::derive("shown-part"), tol),
            0.02,
            tol,
        );
        let (part, body) = inserted(
            &part,
            Node::Extrude {
                profile: profile.into(),
                distance: crate::test_support::len(0.01),
            },
            tol,
        );
        let (part, _) = placed(&part, body, tol);
        ws.create(&part, &[], pncad::workspace::Missing::Refuse, tol)
            .expect("the part stores");
        let part = DocRef {
            id: part.id(),
            pin: ws
                .head(part.id(), tol)
                .map(|(_, pin)| pin)
                .expect("the part's pin"),
        };
        let mut doc = ProfileDoc::empty(DocumentId::derive("shown-asm"), tol);
        let stand = || pncad::document::stand().bundle();
        let a = crate::test_support::insert_into(
            &mut doc,
            Node::instantiate_part(part, Operand::Var(VarId::WORLD), stand()),
            tol,
        );
        crate::test_support::insert_into(
            &mut doc,
            Node::instantiate_part(part, Operand::Var(VarId::WORLD), stand()),
            tol,
        );
        crate::test_support::insert_into(
            &mut doc,
            Node::place(
                pncad::document::BodyRead::plain(Operand::from(a)),
                Operand::Var(VarId::WORLD),
                stand(),
            ),
            tol,
        );
        let path = ws
            .create(&doc, &[], pncad::workspace::Missing::Refuse, tol)
            .expect("the assembly stores");
        let mut session = crate::session::DocSession::inline(
            pncad::document::Doc::empty_derived("shown-boot", tol),
            tol,
        );
        let opened = session.perform(SessionOp::Open(path));
        assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
        session.pump();
        assert!(!session.toggles().body_on(a), "the premise: a reads off");
        (session, a, FixtureDir(dir))
    }

    /// **A fixture's directory, removed when the row is done with it**:
    /// the opened session resolves its parts from it for as long as the
    /// row runs.
    struct FixtureDir(std::path::PathBuf);

    impl Drop for FixtureDir {
        fn drop(&mut self) {
            // A directory left behind is litter, not a failure of the row.
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// **The Properties pane's checkbox on an instance the default
    /// leaves out reads off, so its click shows it.** A checkbox that
    /// read the hides alone would show it on, and its click would ask
    /// for it off, which holds nothing.
    #[test]
    fn the_properties_checkbox_of_an_undrawn_instance_shows_it() {
        let (session, a, _dir) = an_undrawn_instance();
        let mut pane = Driven::with_seams(vec![SessionOp::Select(Selection::Node(a))], |app| {
            app.session = session
        });
        pane.click(crate::pane::properties::DISPLAY);
        let at = pane.each("shown in viewport");
        assert_eq!(at.len(), 1, "one display toggle: {at:?}");
        pane.click_at(at[0]);
        pane.quiet();
        assert_eq!(
            pane.app.session.display().toggled(),
            &std::collections::BTreeMap::from([(a, true)]),
            "the click showed the instance"
        );
    }

    /// **The plate fixture on an inline session, landed, with a
    /// cap of its extrude selected** — and, where `stale`, the feature
    /// that made the cap deleted and the run that would drop it
    /// canceled, so the face still resolves against the landed run
    /// while the committed document no longer holds its feature. Drawn
    /// by the whole app; answers the feature the header's Delete names.
    fn a_face_of_the_body(stale: bool) -> (Driven, RecipeNodeId) {
        let tol = pncad::tolerance::witness();
        let (document, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let mut session = crate::session::DocSession::inline(document, tol);
        session.pump();
        let face = cap_of(pncad::prelude::CapEnd::End);
        let body = face.feature();
        session.perform(SessionOp::Select(Selection::Face(face)));
        if stale {
            let deleted = session.perform(SessionOp::DeleteNode { node: body });
            assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
            session.perform(SessionOp::CancelEvaluation);
            session.pump();
            assert!(
                session.committed_doc().node(body).is_none(),
                "the committed document dropped the body"
            );
            assert!(
                session
                    .landed_pair()
                    .is_some_and(|(landed, _)| landed.node(body).is_some()),
                "the landed run still holds it"
            );
        }
        let ctx = egui::Context::default();
        ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
        let mut app =
            ViewerApp::assemble_on_plate(&ctx, tol).expect("startup that needs no graphics device");
        app.session = session;
        let mut pane = Driven {
            ctx,
            app,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            window: WINDOW,
        };
        pane.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        (pane, body)
    }

    /// **A face of a feature the committed document no longer holds
    /// offers a Delete that is drawn, cannot be clicked, and says what
    /// `DeleteNode` would refuse with** — the whole app, the real
    /// pane, the feature dropped through the real door.
    ///
    /// The runtime value that makes it false is a button gated on the
    /// landed run rather than on the document the op reads: hovered,
    /// it would say nothing, and clicked it would push a delete the
    /// edit door then refuses onto the status line.
    ///
    /// **It waits for the pick index, not for [`quiescent`].** The
    /// fixture cancels a run, so the session stays
    /// `Outstanding::Canceled` and the app never reaches "nothing
    /// outstanding". Nothing is running behind the cancel, though, so
    /// once the index attempt for the picture on screen is answered no
    /// worker is left to change the frame.
    #[test]
    fn a_stale_faces_delete_is_disabled_with_the_refusal_it_would_get() {
        let (mut pane, body) = a_face_of_the_body(true);
        let label = pane.app.session.delete_affordance(body).label;
        pane.settled(index_answered, Some(Driven::ELSEWHERE));
        pane.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let quiet = pane.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let hovered = pane.hovered(Driven::only(&quiet, &label));
        let gained = Driven::gained(&quiet, hovered);
        let said = pane
            .app
            .session
            .delete_refusal(body)
            .expect("DeleteNode refuses a node the committed document does not hold")
            .to_string();
        assert_eq!(
            gained,
            vec![said.clone()],
            "the hover is the op's own sentence"
        );
        // Planted: the words a reader gets for this row — the node the
        // document no longer holds in words, its tag nowhere (G4).
        assert_eq!(
            said,
            "the edit was refused: a node not in this document is not live. \
             Recourse: aim the edit at a node the document holds"
        );
        let before = status(&pane);
        pane.click(&label);
        assert_eq!(status(&pane), before, "a disabled button pushes nothing");
        // The gate and the door, one answer.
        let refused = pane
            .app
            .session
            .perform(SessionOp::DeleteNode { node: body })
            .refusal
            .map(|refusal| refusal.to_string());
        assert_eq!(refused, Some(said), "what the door answers the click");
    }

    /// **The same face on a feature the document holds offers a live
    /// Delete whose hover is its cost and no refusal, and the click
    /// deletes** — the
    /// row that keeps the one above from passing because the harness
    /// missed the button.
    #[test]
    fn a_held_faces_delete_is_live_and_says_only_its_cost() {
        let (mut pane, body) = a_face_of_the_body(false);
        assert!(pane.app.session.delete_refusal(body).is_none());
        let affordance = pane.app.session.delete_affordance(body);
        let label = affordance.label;
        // The cost hover the affordance owes, and no refusal.
        assert_eq!(
            pane.gained_hovering(&label),
            affordance.hover.into_iter().collect::<Vec<_>>()
        );
        pane.click(&label);
        assert!(
            pane.app.session.committed_doc().node(body).is_none(),
            "the click deleted the body"
        );
    }

    /// **A `new_space()` nothing reads is renamed and deleted from
    /// Properties**: selected, its heading offers the label field and
    /// the node's Delete, a label typed there lands on it, and the
    /// Delete removes it. The whole app, the real pane.
    ///
    /// Red if a selected orphan space draws no label field or no live
    /// Delete, or either door misses it.
    #[test]
    fn an_orphan_space_is_renamed_and_deleted_from_properties() {
        let tol = pncad::tolerance::witness();
        let (document, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let (document, space) =
            crate::test_support::inserted(&document, pncad::document::Node::Space, tol);
        let mut session = crate::session::DocSession::inline(document, tol);
        session.pump();
        session.perform(SessionOp::Select(Selection::Node(space)));
        let ctx = egui::Context::default();
        ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
        let mut app =
            ViewerApp::assemble_on_plate(&ctx, tol).expect("startup that needs no graphics device");
        app.session = session;
        let mut pane = Driven {
            ctx,
            app,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            window: WINDOW,
        };
        // The space's name is its label field, above its Delete.
        let painted = pane.quiet();
        let delete = pane.app.session.delete_affordance(space).beside;
        let field = Driven::name_above(&painted, "Space", &delete);
        pane.click_at(field);
        pane.frame(vec![egui::Event::Text("room".to_owned())]);
        pane.frame(vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }]);
        pane.settle();
        assert_eq!(
            pane.app
                .session
                .committed_doc()
                .label(space)
                .map(|label| label.as_str().to_owned()),
            Some("room".to_owned()),
            "the label typed in Properties lands on the space"
        );
        assert!(pane.app.session.delete_refusal(space).is_none());
        pane.click(&delete);
        pane.settle();
        assert!(
            pane.app.session.committed_doc().node(space).is_none(),
            "the Delete removed the space"
        );
    }

    /// `node`'s loop count, as the committed document holds it.
    fn loop_count(driven: &Driven, node: RecipeNodeId) -> usize {
        match driven.app.session.committed_doc().node(node) {
            Some(Node::Profile(program)) => program.loops.len(),
            other => panic!("{node:?} is a profile: {other:?}"),
        }
    }

    /// **New profile inserts an empty profile, selects it, and the
    /// profile editor is open on it**, through the real app: one click
    /// lands a profile with no loops as one history step, the
    /// selection is that profile, and the editor's add-loop row is
    /// drawn over its draft. **Each loop added there lands as one undo
    /// step**: a circle, then a rectangle inside it as a hole, each one
    /// step; undo takes the rectangle back and leaves the circle.
    #[test]
    fn new_profile_opens_the_editor_and_each_added_loop_is_one_undo_step() {
        use crate::forms::ShapeKind;
        use crate::pane::create::{ADD_FEATURE, NEW_PROFILE};
        use crate::pane::profile::add_loop_label;

        let mut driven = Driven::with(Vec::new());
        let before = driven.app.session.committed_doc().ids();
        driven.click(ADD_FEATURE);
        let steps = driven.app.session.history().len();
        driven.click(NEW_PROFILE);
        driven.settle();
        let profile = the_new_node(&driven, &before);
        assert_eq!(loop_count(&driven, profile), 0, "an empty profile");
        assert_eq!(
            driven.app.session.history().len(),
            steps + 1,
            "the insert is one step"
        );
        assert_eq!(
            driven.app.session.selection().node(),
            Some(profile),
            "the creation selects what it made"
        );
        let circle = add_loop_label(ShapeKind::Circle);
        let painted = driven.quiet();
        assert!(
            painted.iter().any(|(run, _)| *run == circle),
            "the editor is drawn: {painted:?}"
        );
        assert_eq!(
            driven
                .app
                .drafts
                .profile_edit
                .as_ref()
                .map(|edit| edit.node),
            Some(profile),
            "the editor is open on the new profile"
        );
        driven.click(&circle);
        driven.settle();
        assert_eq!(loop_count(&driven, profile), 1, "the circle landed");
        assert_eq!(driven.app.session.history().len(), steps + 2, "in one step");
        driven.click(&add_loop_label(ShapeKind::Rectangle));
        driven.settle();
        assert_eq!(loop_count(&driven, profile), 2, "the hole landed");
        assert_eq!(driven.app.session.history().len(), steps + 3, "in one step");
        driven.app.perform_batch(vec![SessionOp::Undo]);
        driven.settle();
        assert_eq!(
            loop_count(&driven, profile),
            1,
            "undo takes the last loop back and leaves the first"
        );
    }

    /// **The live profile editor over the plate fixture**: its
    /// changes, one offer each, and what a pending draft does when it
    /// is let go of.
    mod live_editor {
        use super::*;
        use crate::forms::ShapeKind;
        use crate::pane::profile::add_loop_label;

        /// The startup app with its plate's profile selected and the
        /// editor open on it.
        fn plate_open() -> (Driven, RecipeNodeId) {
            let mut driven = Driven::with(Vec::new());
            let profile = startup_node(0);
            driven.select(Selection::Node(profile));
            driven.settle();
            (driven, profile)
        }

        /// Where each run starting `prefix` was painted.
        fn runs(painted: &[(String, egui::Rect)], prefix: &str) -> Vec<egui::Pos2> {
            painted
                .iter()
                .filter(|(run, _)| run.starts_with(prefix))
                .map(|(_, rect)| rect.center())
                .collect()
        }

        fn key(key: egui::Key) -> egui::Event {
            egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: if key == egui::Key::A {
                    egui::Modifiers::COMMAND
                } else {
                    egui::Modifiers::default()
                },
            }
        }

        fn status(driven: &Driven) -> String {
            driven
                .app
                .status
                .as_ref()
                .map(|said| said.text().to_owned())
                .unwrap_or_default()
        }

        /// Whether the editor holds a draft the document does not.
        fn pending(driven: &Driven) -> bool {
            driven
                .app
                .drafts
                .profile_edit
                .as_ref()
                .is_some_and(crate::drafts::ProfileEdit::differs_from_base)
        }

        fn hole_radius(driven: &Driven, profile: RecipeNodeId) -> Option<f64> {
            crate::props::slot_rows(driven.app.session.committed_doc(), profile)
                .into_iter()
                .find(|row| {
                    matches!(
                        row.slot,
                        SlotId::Profile {
                            loop_: 1,
                            arg: pncad::document::StepArg::Radius,
                            ..
                        }
                    )
                })
                .and_then(|row| row.value.ok()?.one().map(|value| value.as_f64()))
        }

        /// **A profile whose loop does not close offers no sweep, and
        /// says why in its editor's words**: the plate with its outline
        /// left open greys Extrude with the editor's own sentence, not
        /// "no loop yet".
        #[test]
        fn an_unclosed_loop_greys_the_sweep_with_the_editors_reason() {
            let (mut driven, _, _) = pending_unclosed();
            let at = super::sweep_button(&mut driven, crate::pane::create::EXTRUDE);
            // The editor says the same sentence on its own line, so the
            // hover is the one more painting of it.
            let open = |painted: &[(String, egui::Rect)]| {
                painted
                    .iter()
                    .filter(|(run, _)| run.contains("is not closed"))
                    .count()
            };
            let quiet = driven.quiet();
            let hovered = driven.hovered(at);
            assert_eq!(
                open(&hovered),
                open(&quiet) + 1,
                "Extrude says the loop is not closed: {hovered:?}"
            );
            assert!(
                !hovered
                    .iter()
                    .any(|(run, _)| run == crate::pane::create::SWEEP_NO_LOOP),
                "{hovered:?}"
            );
        }

        /// The plate with its outline's last row removed: the chain no
        /// longer closes, a step order no value makes valid, so the
        /// editor holds it and says why. Answers the app, the profile
        /// and the history's length before it.
        fn pending_unclosed() -> (Driven, RecipeNodeId, usize) {
            let (mut driven, profile) = plate_open();
            // One step in the history, for an undo to have something
            // to step back over.
            driven.app.perform_batch(vec![SessionOp::SetLabel {
                node: extrude(),
                label: pncad::document::Label::new("plinth").ok(),
            }]);
            driven.settle();
            let steps = driven.app.session.history().len();
            let last = match driven.app.session.committed_doc().node(profile) {
                Some(Node::Profile(program)) => program.loops[0].authored_steps() - 1,
                other => panic!("{profile:?} is a profile: {other:?}"),
            };
            driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("the editor holds the profile")
                .edit_row(
                    0,
                    crate::drafts::RowEdit::Remove(last),
                    crate::props::Notation::CANONICAL,
                )
                .expect("a removal makes no row");
            driven.settle();
            let painted = driven.quiet();
            assert!(
                painted.iter().any(|(run, _)| run.contains("is not closed")),
                "the editor says why it holds the unclosed outline: {painted:?}"
            );
            assert!(pending(&driven));
            assert_eq!(driven.app.session.history().len(), steps, "nothing landed");
            (driven, profile, steps)
        }

        /// The new circle loop the draft holds last, at plain numbers.
        fn last_circle(driven: &Driven) -> (f64, f64, f64) {
            let tol = driven.app.session.tol();
            let landed = driven.app.session.doc().clone();
            let steps = driven
                .app
                .drafts
                .profile_edit
                .as_ref()
                .expect("the editor holds the profile")
                .steps(&landed, tol);
            steps
                .iter()
                .rev()
                .find_map(|each| match each.as_slice() {
                    [Ok(pncad::profile::Step::Circle { centre, radius })] => {
                        Some((centre.x, centre.y, *radius))
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("a circle loop: {steps:?}"))
        }

        /// **A circle added while an empty path loop leaves the preview
        /// drawing nothing lands in the plate, clear of the hole** (60 ×
        /// 40 mm, hole r 12 at (30, 20)).
        #[test]
        fn a_circle_added_beside_an_empty_path_loop_lands_in_the_plate() {
            let (mut driven, _profile) = plate_open();
            driven.click(&add_loop_label(ShapeKind::Path));
            driven.settle();
            let loops = driven
                .app
                .drafts
                .profile_edit
                .as_ref()
                .map(|e| e.loops().len());
            driven.click(&add_loop_label(ShapeKind::Circle));
            driven.settle();
            assert_eq!(
                driven
                    .app
                    .drafts
                    .profile_edit
                    .as_ref()
                    .map(|e| e.loops().len()),
                loops.map(|n| n + 1),
                "premise: a circle was added"
            );
            let (x, y, r) = last_circle(&driven);
            let in_plate = x - r > 0.0 && x + r < 0.06 && y - r > 0.0 && y + r < 0.04;
            let off_hole = ((x - 0.03).powi(2) + (y - 0.02).powi(2)).sqrt() > 0.012 + r;
            assert!(in_plate && off_hole, "({x}, {y}) r {r}");
        }

        /// **With no preview ever remembered, a chain outline is still
        /// the outline**: the path loop left open and the editor's memory
        /// emptied (a session where the preview never drew), the circle
        /// lands in the plate the rows' own chain draws, not in the hole.
        #[test]
        fn a_circle_added_with_nothing_remembered_lands_in_the_plate() {
            let (mut driven, _profile) = plate_open();
            driven.click(&add_loop_label(ShapeKind::Path));
            driven.settle();
            driven.ctx.data_mut(egui::util::IdTypeMap::clear);
            driven.click(&add_loop_label(ShapeKind::Circle));
            driven.settle();
            let (x, y, r) = last_circle(&driven);
            let in_plate = x - r > 0.0 && x + r < 0.06 && y - r > 0.0 && y + r < 0.04;
            let off_hole = ((x - 0.03).powi(2) + (y - 0.02).powi(2)).sqrt() > 0.012 + r;
            assert!(in_plate && off_hole, "({x}, {y}) r {r}");
        }

        /// **The same, after the outline was shrunk in the draft** (to 28
        /// × 28 mm around the hole) while the preview drew nothing: the
        /// circle lands inside the outline the rows hold now.
        #[test]
        fn a_circle_added_after_the_outline_shrank_lands_inside_it() {
            let (mut driven, _profile) = plate_open();
            driven.click(&add_loop_label(ShapeKind::Path));
            driven.settle();
            let landed = driven.app.session.doc().clone();
            let p = pncad::geom_core::Point2::new;
            let to = |x, y| pncad::profile::Step::LineTo(pncad::profile::Target::Point(p(x, y)));
            {
                let edit = driven
                    .app
                    .drafts
                    .profile_edit
                    .as_mut()
                    .expect("the editor holds the profile");
                edit.set_step(&landed, (0, 0), pncad::profile::Step::At(p(0.016, 0.006)));
                edit.set_step(&landed, (0, 1), to(0.044, 0.006));
                edit.set_step(&landed, (0, 2), to(0.044, 0.034));
                edit.set_step(&landed, (0, 3), to(0.016, 0.034));
            }
            driven.settle();
            driven.click(&add_loop_label(ShapeKind::Circle));
            driven.settle();
            let (x, y, r) = last_circle(&driven);
            let inside = x - r > 0.016 && x + r < 0.044 && y - r > 0.006 && y + r < 0.034;
            assert!(inside, "inside the outline the rows hold: ({x}, {y}) r {r}");
        }

        /// **A circle added beside a slot hole clears its arcs**: a slot
        /// written well-typed (`tangent` before each arc), landed; then an
        /// open path loop and `Add circle loop`. Each loop is placed
        /// against as the preview draws it alone, arcs as arcs. Red if the
        /// circle crosses the slot (the points within 5 mm of the segment
        /// (20, 20)–(40, 20)).
        #[test]
        fn a_circle_added_beside_a_slot_hole_clears_its_arcs() {
            let mut driven = Driven::in_window(Vec::new(), |_| {}, egui::vec2(1600.0, 3000.0));
            driven.select(Selection::Node(startup_node(0)));
            driven.settle();
            let p = pncad::geom_core::Point2::new;
            let pt = |x, y| pncad::profile::Target::Point(p(x, y));
            {
                let edit = driven
                    .app
                    .drafts
                    .profile_edit
                    .as_mut()
                    .expect("the editor holds the profile");
                edit.remove_loop(1);
                edit.add_loop(
                    vec![
                        pncad::profile::Step::At(p(0.020, 0.015)),
                        pncad::profile::Step::LineTo(pt(0.040, 0.015)),
                        pncad::profile::Step::Tangent,
                        pncad::profile::Step::TangentArcTo(pt(0.040, 0.025)),
                        pncad::profile::Step::Line(0.020),
                        pncad::profile::Step::Tangent,
                        pncad::profile::Step::TangentArcTo(pncad::profile::Target::StartArriving),
                    ],
                    None,
                    crate::props::Notation::CANONICAL,
                )
                .expect("the slot is a loop");
            }
            driven.settle_draft();
            driven.settle();
            assert!(
                driven
                    .app
                    .drafts
                    .profile_edit
                    .as_ref()
                    .is_some_and(|edit| edit.pending().is_none()),
                "premise: the slot lands"
            );
            driven.click(&add_loop_label(ShapeKind::Path));
            driven.settle();
            driven.click(&add_loop_label(ShapeKind::Circle));
            driven.settle();
            let (x, y, r) = last_circle(&driven);
            let along = x.clamp(0.020, 0.040);
            let to_spine = ((x - along).powi(2) + (y - 0.020).powi(2)).sqrt();
            let in_plate = x - r > 0.0 && x + r < 0.06 && y - r > 0.0 && y + r < 0.04;
            assert!(
                in_plate && to_spine > r + 0.005,
                "clear of the slot's arcs: ({x}, {y}) r {r}, {to_spine} from its spine"
            );
        }

        /// **A field's commit and a click in one frame are two offers,
        /// in the order they were made.** The hole's radius typed, then
        /// `Add circle loop` clicked (the click takes the field's
        /// focus): the radius lands on its own, one step, and then the
        /// circle, placed in the plate's box and identical to the new
        /// hole, as a second (the door reads no value; the profile
        /// refuses at evaluation). Undoing once takes back the circle
        /// and keeps the radius.
        #[test]
        fn a_typed_field_lands_before_the_click_that_took_its_focus() {
            let (mut driven, profile) = plate_open();
            let steps = driven.app.session.history().len();
            let loops = loop_count(&driven, profile);
            let painted = driven.quiet();
            let field = runs(&painted, "radius ")[0];
            driven.click_at(field);
            driven.frame(vec![key(egui::Key::A)]);
            driven.frame(vec![egui::Event::Text("0.01".to_owned())]);
            driven.click(&add_loop_label(ShapeKind::Circle));
            driven.settle();
            assert_eq!(
                driven.app.session.history().len(),
                steps + 2,
                "the radius, then the circle: {}",
                status(&driven)
            );
            assert_eq!(loop_count(&driven, profile), loops + 1, "the circle landed");
            driven.app.perform_batch(vec![SessionOp::Undo]);
            driven.settle();
            assert_eq!(loop_count(&driven, profile), loops, "undo took the circle");
            assert_eq!(
                hole_radius(&driven, profile),
                Some(0.01),
                "the landed radius is kept"
            );
        }

        /// **Undo takes back a pending draft first, and says so.** The
        /// first undo discards the pending draft without stepping
        /// the history; the next undo steps it.
        #[test]
        fn undo_takes_back_a_pending_draft_first_and_says_so() {
            let (mut driven, _profile, steps) = pending_unclosed();
            let state = driven.app.session.history().current();
            driven.app.perform_batch(vec![SessionOp::Undo]);
            driven.settle();
            assert!(!pending(&driven), "the draft went");
            assert_eq!(
                driven.app.session.history().current(),
                state,
                "the history did not step"
            );
            assert!(
                status(&driven).contains("discarded — undo took them back first"),
                "said: {}",
                status(&driven)
            );
            assert_eq!(driven.app.session.history().len(), steps);
            driven.app.perform_batch(vec![SessionOp::Undo]);
            driven.settle();
            assert_ne!(
                driven.app.session.history().current(),
                state,
                "the next undo steps the history"
            );
        }

        /// **Selecting away from a pending draft says it was dropped.**
        #[test]
        fn selecting_away_from_a_pending_draft_says_so() {
            let (mut driven, _profile, _) = pending_unclosed();
            driven.select(Selection::Node(extrude()));
            driven.settle();
            assert!(
                driven.app.drafts.profile_edit.is_none(),
                "the editor closed"
            );
            assert!(
                status(&driven).contains("discarded — the selection left the profile"),
                "said: {}",
                status(&driven)
            );
        }

        /// **Another document drops a pending draft, and says so.**
        #[test]
        fn a_new_document_says_the_pending_draft_was_dropped() {
            let (mut driven, _profile, _) = pending_unclosed();
            driven.app.perform_batch(vec![SessionOp::NewDocument {
                name: "other".to_owned(),
            }]);
            driven.settle();
            assert!(driven.app.drafts.profile_edit.is_none());
            assert!(
                status(&driven).contains("discarded — the document changed under them"),
                "said: {}",
                status(&driven)
            );
        }

        /// The startup extrude's label, as the document holds it.
        fn extrude_label(driven: &Driven) -> Option<String> {
            driven
                .app
                .session
                .committed_doc()
                .label(extrude())
                .map(|label| label.as_str().to_owned())
        }

        /// The hole's radius typed as `text`, its field still focused.
        fn type_radius(driven: &mut Driven, text: &str) {
            let painted = driven.quiet();
            let field = runs(&painted, "radius ")[0];
            driven.click_at(field);
            driven.frame(vec![key(egui::Key::A)]);
            driven.frame(vec![egui::Event::Text(text.to_owned())]);
        }

        /// **Undo clicked from a typed field takes the field back, and
        /// only it.** The click on the toolbar's Undo is what takes the
        /// field's focus, so the radius was the last change: the undo
        /// is spent on it before it lands, says so, and the earlier
        /// label stays.
        #[test]
        fn undo_clicked_from_a_typed_field_takes_back_the_field() {
            let (mut driven, profile) = plate_open();
            driven.app.perform_batch(vec![SessionOp::SetLabel {
                node: extrude(),
                label: pncad::document::Label::new("plinth").ok(),
            }]);
            driven.settle();
            let steps = driven.app.session.history().len();
            let state = driven.app.session.history().current();
            type_radius(&mut driven, "0.01");
            driven.click("Undo");
            driven.settle();
            assert_eq!(
                hole_radius(&driven, profile),
                Some(0.012),
                "the radius went"
            );
            assert_eq!(
                extrude_label(&driven).as_deref(),
                Some("plinth"),
                "the label stays"
            );
            assert_eq!(driven.app.session.history().current(), state);
            assert_eq!(driven.app.session.history().len(), steps, "no branch");
            assert!(
                status(&driven).contains("discarded — undo took them back first"),
                "said: {}",
                status(&driven)
            );
        }

        /// **Redo clicked from a typed field lands the field first.** A
        /// radius landed and undone, then another typed and Redo
        /// clicked: the typed radius lands before the redo is asked, so
        /// it stands, and the redo of the older branch has nothing to
        /// step.
        #[test]
        fn redo_clicked_from_a_typed_field_lands_the_field_first() {
            let (mut driven, profile) = plate_open();
            type_radius(&mut driven, "0.01");
            driven.frame(vec![key(egui::Key::Enter)]);
            driven.settle();
            driven.app.perform_batch(vec![SessionOp::Undo]);
            driven.settle();
            assert_eq!(hole_radius(&driven, profile), Some(0.012));
            type_radius(&mut driven, "0.005");
            driven.click("Redo");
            driven.settle();
            assert_eq!(
                hole_radius(&driven, profile),
                Some(0.005),
                "the typed radius stands"
            );
        }

        /// **A change that lands says nothing was discarded**: the draft
        /// reloads over the program its own op wrote, and that loses
        /// nothing.
        #[test]
        fn a_landed_field_says_nothing_was_discarded() {
            let (mut driven, profile) = plate_open();
            type_radius(&mut driven, "0.01");
            driven.frame(vec![key(egui::Key::Enter)]);
            driven.settle();
            assert_eq!(hole_radius(&driven, profile), Some(0.01));
            assert!(
                !status(&driven).contains("discarded"),
                "{}",
                status(&driven)
            );
        }

        /// **A field typed, then the hole's `Remove loop` clicked**: the
        /// radius lands, then the removal, made once over it: two steps,
        /// and one undo brings the hole back at the typed radius.
        #[test]
        fn a_typed_field_then_a_removal_land_as_two_steps() {
            let (mut driven, profile) = plate_open();
            let steps = driven.app.session.history().len();
            let painted = driven.quiet();
            let remove = runs(&painted, crate::pane::profile::REMOVE_LOOP);
            type_radius(&mut driven, "0.01");
            driven.click_at(remove[1]);
            driven.settle();
            assert_eq!(loop_count(&driven, profile), 1, "the hole removed once");
            assert_eq!(driven.app.session.history().len(), steps + 2);
            driven.app.perform_batch(vec![SessionOp::Undo]);
            driven.settle();
            assert_eq!(loop_count(&driven, profile), 2);
            assert_eq!(hole_radius(&driven, profile), Some(0.01));
        }

        /// **Deleting the profile under a pending draft says the profile
        /// went**, not that the document moved.
        #[test]
        fn deleting_the_profile_under_a_pending_draft_says_it_went() {
            let (mut driven, profile, _) = pending_unclosed();
            driven
                .app
                .perform_batch(vec![SessionOp::DeleteNode { node: profile }]);
            driven.settle();
            assert!(
                status(&driven).contains("discarded — the profile is no longer in the document"),
                "said: {}",
                status(&driven)
            );
        }

        /// **A drag lands once, on its release**: nothing reaches the
        /// history while the hole's radius is dragged, and the release
        /// lands it as one step.
        #[test]
        fn a_drag_lands_once_on_its_release() {
            let (mut driven, profile) = plate_open();
            let painted = driven.quiet();
            let at = runs(&painted, "radius ")[0];
            let steps = driven.app.session.history().len();
            let was = hole_radius(&driven, profile);
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(at)]);
            driven.frame(vec![button(at, true)]);
            let mut to = at;
            // Leftwards, shrinking the hole: a drag the other way soon
            // grows it across the plate's outline, which the door
            // refuses.
            for _ in 0..6 {
                to -= egui::vec2(1.0, 0.0);
                driven.frame(vec![egui::Event::PointerMoved(to)]);
                assert_eq!(
                    driven.app.session.history().len(),
                    steps,
                    "nothing lands mid-drag"
                );
            }
            driven.frame(vec![button(to, false)]);
            driven.settle();
            assert_eq!(
                driven.app.session.history().len(),
                steps + 1,
                "the release lands the drag once"
            );
            assert_ne!(hole_radius(&driven, profile), was, "the radius moved");
        }

        /// The plate fixture saved as another document (its own id, the
        /// same node and variable ids) into a fresh folder; the hole's
        /// radius typed as `typed` into the driven plate, its field
        /// still focused. Answers the app, the profile, the path and
        /// the folder.
        fn typed_then_other() -> (Driven, RecipeNodeId, std::path::PathBuf, std::path::PathBuf) {
            let dir = std::env::temp_dir().join(format!(
                "typed across documents {} {:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::create_dir_all(&dir).expect("a scratch directory");
            let path = dir.join("other.pncad");
            let mut other = ViewerApp::assemble_on_plate(
                &egui::Context::default(),
                pncad::tolerance::witness(),
            )
            .expect("startup that needs no graphics device");
            other.perform_batch(vec![SessionOp::Save(path.clone())]);
            let (mut driven, profile) = plate_open();
            let painted = driven.quiet();
            let field = runs(&painted, "radius ")[0];
            driven.click_at(field);
            driven.frame(vec![key(egui::Key::A)]);
            driven.frame(vec![egui::Event::Text("0.0123".to_owned())]);
            assert_ne!(
                hole_radius(&driven, profile),
                Some(0.0123),
                "not yet landed"
            );
            (driven, profile, path, dir)
        }

        /// **A field typed into and still focused when another document
        /// is opened by the scripted door (no click took its focus)
        /// writes nothing into that document** — whose profile holds the
        /// same id — when the profile is selected again and the focus
        /// then leaves.
        #[test]
        fn a_focused_typed_field_writes_nothing_into_the_document_opened_under_it() {
            let (mut driven, profile, path, dir) = typed_then_other();
            driven.perform(SessionOp::Open(path));
            let was = hole_radius(&driven, profile);
            driven.select(Selection::Node(profile));
            driven.quiet();
            driven.click_at(Driven::ELSEWHERE);
            driven.settle();
            let removed = std::fs::remove_dir_all(&dir);
            assert_eq!(driven.app.session.history().len(), 1, "nothing landed");
            assert_eq!(
                hole_radius(&driven, profile),
                was,
                "the radius is the file's"
            );
            removed.expect("the row removes its folder");
        }

        /// [`a_focused_typed_field_writes_nothing_into_the_document_opened_under_it`]
        /// with the open and the reselection in ONE batch, so no frame
        /// draws without the field between them.
        #[test]
        fn a_focused_typed_field_writes_nothing_when_one_batch_opens_and_reselects() {
            let (mut driven, profile, path, dir) = typed_then_other();
            driven.app.perform_batch(vec![
                SessionOp::Open(path),
                SessionOp::Select(Selection::Node(profile)),
            ]);
            driven.quiet();
            let was = hole_radius(&driven, profile);
            driven.click_at(Driven::ELSEWHERE);
            driven.settle();
            let removed = std::fs::remove_dir_all(&dir);
            assert_eq!(
                (
                    driven.app.session.history().len(),
                    hole_radius(&driven, profile)
                ),
                (1, was),
                "nothing landed, the radius is the file's: {}",
                status(&driven)
            );
            removed.expect("the row removes its folder");
        }
    }

    /// **A field committed lands as one undo step, and not before**,
    /// through the real app: a circle's radius field is clicked into
    /// and a new radius typed, which changes nothing in the document
    /// keystroke by keystroke; Enter lands it as one step, and undo
    /// restores the program as it was.
    #[test]
    fn a_profile_field_lands_on_enter_as_one_undo_step() {
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: if key == egui::Key::A {
                egui::Modifiers::COMMAND
            } else {
                egui::Modifiers::default()
            },
        };
        let (mut driven, profile) = with_profile_added(vec![SessionOp::AddProfile {
            loops: vec![pncad::document::LoopProgram::circle(0.0, 0.0, 0.01).expect("a circle")],
        }]);
        driven.select(Selection::Node(profile));
        let program = |driven: &Driven| driven.app.session.committed_doc().node(profile).cloned();
        let was = program(&driven);
        let painted = driven.quiet();
        let fields: Vec<egui::Pos2> = painted
            .iter()
            .filter(|(run, _)| run.starts_with("radius "))
            .map(|(_, rect)| rect.center())
            .collect();
        let [field] = fields[..] else {
            panic!("one radius field: {painted:?}")
        };
        let steps = driven.app.session.history().len();
        driven.click_at(field);
        driven.frame(vec![key(egui::Key::A)]);
        driven.frame(vec![egui::Event::Text("0.004".to_owned())]);
        driven.settle();
        assert_eq!(
            driven.app.session.history().len(),
            steps,
            "typing alone lands nothing"
        );
        driven.frame(vec![key(egui::Key::Enter)]);
        driven.settle();
        assert_eq!(
            driven.app.session.history().len(),
            steps + 1,
            "Enter lands the field as one step"
        );
        assert_ne!(program(&driven), was, "the radius moved");
        driven.app.perform_batch(vec![SessionOp::Undo]);
        driven.settle();
        assert_eq!(program(&driven), was, "undo restores the program");
    }

    /// **A hole whose rim a fillet rounds, removed in the profile
    /// editor**: plate, slot and two holes extruded, one hole's top rim
    /// filleted; the removal lands as one step and the fillet refuses its
    /// vanished rim.
    #[test]
    fn removing_a_filleted_hole_in_the_editor_lands_and_the_fillet_refuses() {
        let rectangle = |x: f64, w: f64, h: f64| {
            crate::sketch::path_program(
                &[pncad::profile::Step::Rectangle {
                    centre: pncad::geom_core::Point2::new(x, 0.0),
                    width: w,
                    height: h,
                }],
                crate::props::Notation::CANONICAL,
                &|_, _| None,
            )
            .expect("finite")
        };
        let circle =
            |x: f64| pncad::document::LoopProgram::circle(x, 0.0, 0.002).expect("a circle");
        let mut driven = Driven::with(Vec::new());
        let before = driven.app.session.committed_doc().ids();
        driven.app.perform_batch(vec![SessionOp::AddProfile {
            loops: vec![
                rectangle(0.0, 0.04, 0.02),
                rectangle(0.0, 0.01, 0.003),
                circle(-0.012),
                circle(0.012),
            ],
        }]);
        let doc = driven.app.session.committed_doc().clone();
        let profile = doc
            .ids()
            .into_iter()
            .find(|id| !before.contains(id) && matches!(doc.node(*id), Some(Node::Profile(_))))
            .expect("a profile landed");
        let Some(Node::Profile(program)) = doc.node(profile) else {
            unreachable!()
        };
        assert_eq!(program.loops.len(), 4);
        let hole_step = program.ids[2][0];
        let out = driven.app.session.perform(SessionOp::AddExtrude {
            profile,
            distance: crate::test_support::len(0.005),
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let extrude = out.made.expect("the extrude");
        driven.app.session.pump();
        driven.settle();
        let eval = driven.app.session.evaluation().expect("landed");
        let all = pncad::select::all_edges(eval, extrude);
        let step_dbg = format!("{hole_step:?}");
        let rims: Vec<_> = all
            .into_iter()
            .filter(|n| {
                let d = format!("{n:?}");
                d.contains("RimEdge(End") && d.contains(&step_dbg)
            })
            .collect();
        assert!(!rims.is_empty(), "found the hole's top rim");
        let out = driven.app.session.perform(SessionOp::AddFillet {
            target: extrude,
            radius: crate::test_support::len(0.0005),
            selection: rims,
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let fillet = out.made.expect("the fillet");
        driven.app.session.pump();
        driven.settle();
        let eval = driven.app.session.evaluation().expect("landed");
        assert!(
            eval.value(fillet).is_some(),
            "fillet evaluates: {:?}",
            eval.node_error(fillet)
        );
        // Into the edit door.
        let out = driven
            .app
            .session
            .perform(SessionOp::Select(Selection::Node(profile)));
        assert!(out.refusal.is_none());
        let removes = driven.each(crate::pane::profile::REMOVE_LOOP);
        assert!(
            removes.len() >= 3,
            "a Remove loop per loop header: {removes:?}"
        );
        // The click lands the removal: the circle's rim is two named
        // pieces, so one hole strands two, said on the status line.
        let steps = driven.app.session.history().len();
        driven.click_at(removes[2]);
        driven.quiet();
        assert_eq!(
            driven.app.session.history().len(),
            steps + 1,
            "the removal landed as one step"
        );
        driven.app.session.pump();
        driven.settle();
        let doc = driven.app.session.committed_doc();
        let Some(Node::Profile(program)) = doc.node(profile) else {
            unreachable!()
        };
        assert_eq!(program.loops.len(), 3, "the hole went");
        let eval = driven.app.session.evaluation().expect("landed");
        assert!(
            eval.value(fillet).is_none() && eval.node_error(fillet).is_some(),
            "the fillet refuses its vanished rim"
        );
    }

    /// **Every tool the chrome has opens from it**: for each kind, with
    /// the create bar's menu that hosts the kind's activation button
    /// clicked open, the app paints that button once, in
    /// `ToolKind::button`'s words, and clicking it opens that kind.
    ///
    /// Which section hosts a kind is [`section_of`]'s exhaustive match,
    /// so a new kind does not compile until it is placed, and the sweep
    /// over `ToolKind::ALL` then clicks it. A kind placed in a section
    /// must not be painted before that section opens, so a button moved
    /// out of its menu reddens the row rather than passing. One app
    /// serves the sweep: each kind's tool is closed and its menu closed
    /// again before the next, so every kind is found on the startup
    /// layout.
    #[test]
    fn every_tool_opens_from_its_activation_button() {
        use crate::tools::ToolKind;
        let mut driven = Driven::with(Vec::new());
        let opened: Vec<Option<ToolKind>> = ToolKind::ALL
            .into_iter()
            .map(|kind| {
                let host = section_of(kind);
                assert_eq!(driven.app.tools.open_kind(), None, "before {kind:?}");
                let closed = driven.frame(Vec::new());
                assert!(
                    !closed.iter().any(|(run, _)| *run == kind.button()),
                    "{kind:?}'s button is painted before {host:?} opens: {closed:?}"
                );
                match host {
                    Host::Section(section) => driven.click(section),
                    Host::ReadsRow => {
                        driven.select(Selection::Node(extrude()));
                        unfold(&mut driven, "Reads (");
                    }
                }
                driven.click(&kind.button());
                let opened = driven.app.tools.open_kind();
                driven.app.tools.close();
                // A menu closes with the click in it; the selection
                // goes, taking the inspector's reads with it.
                driven.select(Selection::None);
                opened
            })
            .collect();
        assert_eq!(
            opened,
            ToolKind::ALL.map(Some),
            "what each kind's button opened, one entry per kind visited"
        );
    }

    /// **The picture stands before the node the re-pick tool is open
    /// on, and at the document's end again once it closes**, however it
    /// closes — cancelled, by its own commit, or by an undo taking its
    /// node away: the frame's batch follows the open tool
    /// (`Tools::standing`, `SessionOp::ShowBefore`), so a pick on the
    /// drawn picture names only what stands upstream of the node whose
    /// read it re-points.
    #[test]
    fn the_picture_stands_before_the_node_a_re_pick_is_open_on() {
        use crate::tools::ToolKind;
        let mut driven = Driven::with(vec![SessionOp::AddProfile {
            loops: vec![
                pncad::document::LoopProgram::circle(0.02, 0.0, 0.005).expect("a finite circle"),
            ],
        }]);
        let circle = {
            let doc = driven.app.session.doc();
            *doc.ids()
                .iter()
                .rfind(|&&id| matches!(doc.node(id), Some(Node::Profile(_))))
                .expect("the circle")
        };
        let open_on = |driven: &mut Driven, node: RecipeNodeId| {
            driven
                .app
                .perform_batch(vec![SessionOp::Select(Selection::Node(node))]);
            // Settled, so the reads row is drawn over a landed run.
            driven.settle();
            if driven.each(&ToolKind::Repick.button()).is_empty() {
                unfold(driven, "Reads (");
            }
            driven.click(&ToolKind::Repick.button());
            assert_eq!(driven.app.tools.open_kind(), Some(ToolKind::Repick));
            driven.settle();
            assert_eq!(
                driven.app.session.display().before(),
                Some(node),
                "the picture stands before the node"
            );
        };
        let at_the_end = |driven: &Driven, how: &str| {
            assert_eq!(driven.app.tools.open_kind(), None, "closed {how}");
            assert_eq!(
                driven.app.session.display().before(),
                None,
                "and at the end again once the tool is closed {how}"
            );
        };

        open_on(&mut driven, extrude());
        driven.app.tools.close();
        driven.settle();
        at_the_end(&driven, "by cancel");

        open_on(&mut driven, extrude());
        let steps = driven.app.session.history().len();
        driven.select(Selection::Node(circle));
        driven.click(&ToolKind::Repick.commit());
        driven.settle();
        assert_eq!(
            driven.app.session.history().len(),
            steps + 1,
            "the re-pick committed"
        );
        at_the_end(&driven, "by its commit");

        // The startup outline, which the commit freed, extruded anew:
        // the node an undo takes away.
        driven.perform(SessionOp::AddExtrude {
            profile: startup_node(0),
            distance: crate::test_support::len(0.005),
        });
        let doc = driven.app.session.doc();
        let made = *doc
            .ids()
            .iter()
            .rfind(|&&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
            .expect("the new extrude");
        assert_ne!(made, extrude());
        open_on(&mut driven, made);
        driven.perform(SessionOp::Undo);
        driven.settle();
        assert!(driven.app.session.doc().node(made).is_none(), "undone away");
        at_the_end(&driven, "by an undo of its node");
    }

    /// **The words on the sweep button `verb` for `profile`**, as
    /// `sweep_ui` spells them.
    fn sweep_button(driven: &mut Driven, verb: &str) -> egui::Pos2 {
        // The inspector's act is the lowest run reading `verb`: the
        // graph above it may name a node by the same kind.
        driven
            .quiet()
            .into_iter()
            .filter(|(run, _)| run == verb)
            .map(|(_, rect)| rect.center())
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap_or_else(|| panic!("`{verb}` is offered"))
    }

    /// The one node `driven`'s document holds that `before` did not.
    fn the_new_node(driven: &Driven, before: &[RecipeNodeId]) -> RecipeNodeId {
        let made: Vec<RecipeNodeId> = driven
            .app
            .session
            .doc()
            .ids()
            .into_iter()
            .filter(|id| !before.contains(id))
            .collect();
        let [made] = made[..] else {
            panic!("the click inserted one node: {made:?}")
        };
        made
    }

    /// **The least and greatest corner of `node`'s landed body**, in the
    /// coordinates of the space it is built in; it panics on a node with
    /// no body, naming its standing.
    fn body_extent(driven: &Driven, node: RecipeNodeId) -> [[f64; 3]; 2] {
        let evaluation = driven.app.session.evaluation().expect("a landed run");
        let value = evaluation
            .value(node)
            .unwrap_or_else(|| panic!("{node:?} has a value: {:?}", evaluation.result(node)));
        let Some(Some(body)) = value.payload.one_body() else {
            panic!("{node:?} is a body: {:?}", value.payload)
        };
        let into_space = pncad::document::in_space(body);
        body.body()
            .vertex_points()
            .map(|(_, p)| into_space.map_or(p, |map| map.transform_point(p)))
            .fold(None, |extent: Option<[[f64; 3]; 2]>, p| {
                let p = [p.x, p.y, p.z];
                Some(extent.map_or([p, p], |[lo, hi]| {
                    [
                        std::array::from_fn(|i| lo[i].min(p[i])),
                        std::array::from_fn(|i| hi[i].max(p[i])),
                    ]
                }))
            })
            .expect("the body has corners")
    }

    /// `node`'s landed body's volume.
    fn volume(driven: &Driven, node: RecipeNodeId) -> f64 {
        crate::test_support::evaluated_volume(
            driven.app.session.evaluation().expect("a landed run"),
            node,
            pncad::tolerance::witness(),
        )
    }

    /// `name` declared a free `dimension` variable holding `value`,
    /// then `slot` of `node` written as `text` over it — the op the
    /// slot row's expression field sends.
    fn written_over(
        name: &'static str,
        dimension: pncad::document::Dimension,
        value: f64,
        node: RecipeNodeId,
        slot: SlotId,
        text: &str,
    ) -> Vec<SessionOp> {
        vec![
            SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static(name),
                value: pncad::document::FreeVar::continuous(dimension, value),
            },
            SessionOp::SetSlotExpression {
                node,
                slot,
                text: text.to_owned(),
            },
        ]
    }

    /// `name`'s value set to `value`, as its row sets it.
    fn variable_set(driven: &Driven, name: &str, value: f64) -> SessionOp {
        SessionOp::SetVariable {
            var: driven
                .app
                .session
                .doc()
                .var_named(name)
                .expect("the variable is declared"),
            value: crate::props::SlotValue::Continuous(value),
        }
    }

    /// **The extrude button inserts an extrude of the selected profile,
    /// labelled, as one undo step, and selects it**; its distance is
    /// then a slot row like any other, written over a variable, and the
    /// body's depth follows the variable.
    #[test]
    fn the_extrude_button_inserts_the_selected_profiles_extrude_and_selects_it() {
        use crate::pane::create::EXTRUDE;
        let profile = startup_node(0);
        let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(profile))]);
        driven.settle();
        let before = driven.app.session.doc().ids();
        let steps = driven.app.session.history().len();
        let at = sweep_button(&mut driven, EXTRUDE);
        driven.click_at(at);
        let made = the_new_node(&driven, &before);
        let doc = driven.app.session.doc();
        assert!(
            matches!(doc.node(made), Some(Node::Extrude { .. })),
            "an extrude: {:?}",
            doc.node(made)
        );
        assert_eq!(doc.upstream(made), vec![profile], "of the selected profile");
        assert_eq!(
            doc.label(made).map(pncad::document::Label::as_str),
            Some("Extrude 2"),
            "stored as the next extrude, with no label typed"
        );
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(made),
            "the extrude is selected, so its rows are what the pane shows"
        );
        assert_eq!(
            driven.app.session.history().len(),
            steps + 1,
            "the insert and its label are one step"
        );

        driven.app.perform_batch(written_over(
            "depth",
            pncad::document::Dimension::Length,
            0.004,
            made,
            SlotId::Distance,
            "depth",
        ));
        driven.settle();
        let [lo, hi] = body_extent(&driven, made);
        assert!(
            (hi[2] - lo[2] - 0.004).abs() < 1e-9,
            "4 mm deep: {lo:?}..{hi:?}"
        );
        driven
            .app
            .perform_batch(vec![variable_set(&driven, "depth", 0.007)]);
        driven.settle();
        let [lo, hi] = body_extent(&driven, made);
        assert!(
            (hi[2] - lo[2] - 0.007).abs() < 1e-9,
            "the depth follows the variable: {lo:?}..{hi:?}"
        );

        let undo = |driven: &mut Driven, times: usize| {
            driven
                .app
                .perform_batch(std::iter::repeat_n(SessionOp::Undo, times).collect());
        };
        // The variable, the slot written over it, the value moved.
        undo(&mut driven, 3);
        assert!(
            driven.app.session.doc().node(made).is_some(),
            "the edits undo before the insert"
        );
        undo(&mut driven, 1);
        assert_eq!(
            driven.app.session.doc().ids(),
            before,
            "one more undo takes the insert, label and all"
        );
    }

    /// **The revolve button revolves the selected profile**, about a
    /// default axis clear of it, so a circle — which an axis on its
    /// extent's edge would touch — revolves into a ring; its angle and
    /// its axis point are slot rows written over variables, and the
    /// body follows each.
    #[test]
    fn the_revolve_button_revolves_the_selected_profile_and_its_values_are_slot_rows() {
        use crate::pane::create::REVOLVE;
        use pncad::document::Dimension;
        let circle = |driven: &Driven| {
            let doc = driven.app.session.doc();
            *doc.ids()
                .iter()
                .rfind(|&&id| matches!(doc.node(id), Some(Node::Profile(_))))
                .expect("the circle")
        };
        let mut driven = Driven::with(vec![SessionOp::AddProfile {
            loops: vec![
                pncad::document::LoopProgram::circle(0.02, 0.0, 0.005).expect("a finite circle"),
            ],
        }]);
        let profile = circle(&driven);
        driven.select(Selection::Node(profile));
        driven.settle();
        let before = driven.app.session.doc().ids();
        let steps = driven.app.session.history().len();
        let at = sweep_button(&mut driven, REVOLVE);
        driven.click_at(at);
        let made = the_new_node(&driven, &before);
        let doc = driven.app.session.doc();
        assert!(
            matches!(doc.node(made), Some(Node::Revolve { .. })),
            "a revolve: {:?}",
            doc.node(made)
        );
        assert_eq!(doc.upstream(made), vec![profile], "of the selected profile");
        assert_eq!(
            doc.label(made).map(pncad::document::Label::as_str),
            Some("Revolve 1")
        );
        assert_eq!(driven.app.session.selection(), &Selection::Node(made));
        assert_eq!(driven.app.session.history().len(), steps + 1);
        // The circle spans x ∈ [0.015, 0.025] m: the axis is a width
        // left of it, rounded outward to a hundredth, up its +y.
        let read = |driven: &Driven, slot| {
            driven
                .row(made, slot)
                .value
                .expect("the slot reads")
                .one()
                .expect("one value")
                .as_f64()
        };
        assert_eq!(read(&driven, SlotId::Origin(Axis3::X)), 0.0);
        assert!((read(&driven, SlotId::AxisHeading) - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
        // Pappus: the disc's area swept along its centre's path.
        let ring =
            |angle: f64, radius: f64| core::f64::consts::PI * 0.005_f64.powi(2) * angle * radius;
        let near = |got: f64, want: f64| (got - want).abs() < 1e-3 * want;
        driven.settle();
        let full = volume(&driven, made);
        assert!(
            near(full, ring(core::f64::consts::TAU, 0.02)),
            "a whole ring about the axis 20 mm from the circle's centre: {full}"
        );

        let mut ops = written_over(
            "sweep",
            Dimension::Angle,
            core::f64::consts::PI,
            made,
            SlotId::RevolveAngle,
            "sweep",
        );
        ops.extend(written_over(
            "offset",
            Dimension::Length,
            0.005,
            made,
            SlotId::Origin(Axis3::X),
            "offset",
        ));
        driven.app.perform_batch(ops);
        driven.settle();
        let half = volume(&driven, made);
        assert!(
            near(half, ring(core::f64::consts::PI, 0.015)),
            "half a ring: {half}"
        );
        driven.app.perform_batch(vec![variable_set(
            &driven,
            "sweep",
            core::f64::consts::FRAC_PI_2,
        )]);
        driven.settle();
        let quarter = volume(&driven, made);
        assert!(
            near(quarter, ring(core::f64::consts::FRAC_PI_2, 0.015)),
            "the sweep follows the angle's variable: {quarter}"
        );
        driven
            .app
            .perform_batch(vec![variable_set(&driven, "offset", 0.0)]);
        driven.settle();
        let farther = volume(&driven, made);
        assert!(
            near(farther, ring(core::f64::consts::FRAC_PI_2, 0.02)),
            "the axis follows its variable, 20 mm from the centre now: {farther}"
        );
        driven
            .app
            .perform_batch(std::iter::repeat_n(SessionOp::Undo, 6).collect());
        assert!(driven.app.session.doc().node(made).is_some());
        driven.app.perform_batch(vec![SessionOp::Undo]);
        assert_eq!(
            driven.app.session.doc().ids(),
            before,
            "one undo takes the insert"
        );
    }

    /// **The revolve's default axis point is written as a person would
    /// type it** in the working unit: the circle of the row above, in
    /// inches, gets its axis at a tenth of an inch, not at the
    /// 0.19685… a width to its left converts to.
    #[test]
    fn the_revolve_default_axis_reads_as_a_round_number_in_inches() {
        use crate::pane::create::REVOLVE;
        let mut driven = Driven::with(vec![SessionOp::AddProfile {
            loops: vec![
                pncad::document::LoopProgram::circle(0.02, 0.0, 0.005).expect("a finite circle"),
            ],
        }]);
        driven.app.session.set_notation(crate::props::Notation {
            length: pncad::prelude::IN,
            ..crate::props::Notation::DEFAULT
        });
        let profile = *driven.app.session.doc().ids().last().expect("the circle");
        driven.select(Selection::Node(profile));
        driven.settle();
        let before = driven.app.session.doc().ids();
        let at = sweep_button(&mut driven, REVOLVE);
        driven.click_at(at);
        let made = the_new_node(&driven, &before);
        let row = driven.row(made, SlotId::Origin(Axis3::X));
        assert_eq!(
            crate::test_support::literal_field_text(&row, driven.app.session.notation()),
            "0.1"
        );
        driven.settle();
        assert!(
            volume(&driven, made) > 0.0,
            "and the profile, wholly right of it, revolves"
        );
    }

    /// **A profile with no loops is edited by its editor and offers no
    /// act that would make nothing** (`EditSurface`): no "carries no
    /// parameters" line over the editor, no discard with nothing
    /// pending, and Extrude and Revolve drawn greyed, each saying what
    /// it waits for — the admission the create bar's entries read.
    ///
    /// Red if the surface is read off the slot groups again, or an act
    /// goes live on a profile that would sweep nothing.
    #[test]
    fn a_profile_with_no_loops_offers_no_act_and_no_parameters_line() {
        use crate::pane::create::{EXTRUDE, REVOLVE, SWEEP_NO_LOOP};
        let mut driven = Driven::with(vec![SessionOp::AddProfile { loops: Vec::new() }]);
        let profile = *driven.app.session.doc().ids().last().expect("the profile");
        driven.select(Selection::Node(profile));
        let quiet = driven.quiet();
        for absent in [
            "this feature carries no parameters",
            crate::pane::profile::DISCARD,
        ] {
            assert!(
                !quiet.iter().any(|(run, _)| run == absent),
                "{absent:?} is not drawn: {quiet:?}"
            );
        }
        assert!(
            quiet.iter().any(|(run, _)| run == "written in"),
            "the profile editor is: {quiet:?}"
        );
        let before = driven.app.session.doc().ids();
        for verb in [EXTRUDE, REVOLVE] {
            let at = sweep_button(&mut driven, verb);
            let quiet = driven.quiet();
            let hovered = Driven::gained(&quiet, driven.hovered(at));
            assert!(
                hovered.iter().any(|run| run == SWEEP_NO_LOOP),
                "{verb} says what it waits for: {hovered:?}"
            );
            driven.click_at(at);
            driven.settle();
            assert_eq!(
                driven.app.session.doc().ids(),
                before,
                "{verb} inserts nothing"
            );
        }
    }

    /// **A node nothing edits says so, and only it**: an orphan space
    /// is the `Nothing` arm of what edits a node.
    #[test]
    fn a_node_nothing_edits_says_it_carries_no_parameters() {
        let tol = pncad::tolerance::witness();
        let (document, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let (document, space) =
            crate::test_support::inserted(&document, pncad::document::Node::Space, tol);
        let mut session = crate::session::DocSession::inline(document, tol);
        session.pump();
        let mut driven =
            Driven::with_seams(vec![SessionOp::Select(Selection::Node(space))], |app| {
                app.session = session;
            });
        driven.select(Selection::Node(space));
        let quiet = driven.quiet();
        assert_eq!(
            quiet
                .iter()
                .filter(|(run, _)| run == "this feature carries no parameters")
                .count(),
            1,
            "{quiet:?}"
        );
    }

    /// **The selection is named by its label or its kind, and its tag
    /// is only on the name's hover** (GUI-DESIGN G4): no run of the
    /// frame spells the selected extrude's tag, and resting the pointer
    /// on its name gives it.
    #[test]
    fn the_selection_is_named_without_its_tag_and_its_hover_gives_it() {
        let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        let tag = test_utils::refusal::tag(extrude().0.digest());
        let quiet = driven.quiet();
        assert!(
            !quiet.iter().any(|(run, _)| run.contains(&tag)),
            "no run spells the tag: {quiet:?}"
        );
        // The name is the label field above the selection's Delete.
        let delete = driven.app.session.delete_affordance(extrude()).beside;
        assert!(
            delete.starts_with("Delete") && !delete.contains("Extrude"),
            "Delete under the name does not name it again: {delete}"
        );
        let name = Driven::name_above(
            &quiet,
            &crate::tree::spelled(&driven.app.session.doc().spoken(extrude())),
            &delete,
        );
        let hovered = Driven::gained(&quiet, driven.hovered(name));
        assert!(
            hovered.iter().any(|run| run.contains(&tag)),
            "the name's hover gives the tag: {hovered:?}"
        );
    }

    /// **The Variables pane stays where it is as the selection
    /// changes**: its heading is drawn at one height over an extrude, a
    /// profile and nothing selected.
    #[test]
    fn the_variables_pane_does_not_move_with_the_selection() {
        let mut driven = Driven::with(vec![declare_t(0.02)]);
        let mut heights = Vec::new();
        for selection in [
            Selection::Node(extrude()),
            Selection::Node(startup_node(0)),
            Selection::None,
        ] {
            driven.select(selection);
            heights.push(Driven::only(&driven.quiet(), crate::app::VARIABLES_TAB_TITLE).y);
        }
        assert!(
            heights.iter().all(|y| (y - heights[0]).abs() < 1.0),
            "the pane's heading stays put: {heights:?}"
        );
    }

    /// **A right-click on a value's field opens the doors its `…`
    /// does.**
    #[test]
    fn a_right_click_on_a_value_opens_its_doors() {
        let mut pane = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        let label = pane.row(extrude(), SlotId::Distance).label;
        let painted = pane.quiet();
        let field = painted
            .windows(2)
            .find(|pair| pair[0].0 == label)
            .map(|pair| pair[1].1.center())
            .unwrap_or_else(|| panic!("the depth's field follows {label:?}: {painted:?}"));
        let press = |pressed| egui::Event::PointerButton {
            pos: field,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        pane.frame(vec![egui::Event::PointerMoved(field)]);
        pane.frame(vec![press(true), press(false)]);
        let painted = pane.frame(Vec::new());
        for door in [
            crate::widgets::UNIT_DOOR,
            crate::widgets::NAME_DOOR,
            crate::widgets::RANGE_DOOR,
        ] {
            assert!(
                painted.iter().any(|(run, _)| run == door),
                "the right-click opened {door:?}: {painted:?}"
            );
        }
    }

    /// **A profile with no loops has no extent to place an axis by**,
    /// so the revolve button is disabled and says why, and clicking it
    /// inserts nothing.
    #[test]
    fn the_revolve_button_waits_on_a_profile_with_no_extent() {
        use crate::pane::create::REVOLVE;
        let mut driven = Driven::with(vec![SessionOp::AddProfile { loops: Vec::new() }]);
        let profile = *driven.app.session.doc().ids().last().expect("the profile");
        driven.select(Selection::Node(profile));
        driven.settle();
        let before = driven.app.session.doc().ids();
        let at = sweep_button(&mut driven, REVOLVE);
        let quiet = driven.quiet();
        let hovered = Driven::gained(&quiet, driven.hovered(at));
        assert!(
            hovered
                .iter()
                .any(|run| run == crate::pane::create::SWEEP_NO_LOOP),
            "the disabled button says why: {hovered:?}"
        );
        driven.click_at(at);
        driven.settle();
        assert_eq!(driven.app.session.doc().ids(), before, "nothing inserted");
    }

    /// **The sweep acts and the create bar read one admission**: the
    /// inspector offers Extrude and Revolve while a profile is selected
    /// and not while anything else is, and the create bar's entries are
    /// there always, greyed with what they wait for; the bar's
    /// `Add part…` opens the part chooser.
    #[test]
    fn the_sweep_buttons_and_the_part_chooser_are_reachable() {
        use crate::pane::create::{
            ADD_FEATURE, ADD_PART, ASSEMBLE_PARTS, EXTRUDE, REVOLVE, SWEEP_WAITS,
        };
        let count = |painted: &[(String, egui::Rect)], words: &str| {
            painted.iter().filter(|(run, _)| run == words).count()
        };
        let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        let on_extrude = driven.quiet();
        assert_eq!(
            count(&on_extrude, REVOLVE),
            0,
            "an extrude selected is not a profile, so no Revolve is offered: {on_extrude:?}"
        );
        driven.select(Selection::None);
        let on_nothing = driven.quiet();
        driven.select(Selection::Node(startup_node(0)));
        let on_profile = driven.quiet();
        for verb in [EXTRUDE, REVOLVE] {
            assert_eq!(
                count(&on_profile, verb),
                count(&on_nothing, verb) + 1,
                "the startup profile selected offers {verb}: {on_profile:?}"
            );
        }
        driven.select(Selection::Node(extrude()));
        driven.click(ADD_FEATURE);
        // The bar's entry is one of the runs reading `Extrude` (the
        // graph's box and the name field's hint are others).
        let hovers: Vec<Vec<String>> = driven
            .each(EXTRUDE)
            .into_iter()
            .map(|at| {
                let quiet = driven.quiet();
                Driven::gained(&quiet, driven.hovered(at))
            })
            .collect();
        assert!(
            hovers.iter().flatten().any(|run| run == SWEEP_WAITS),
            "the bar's Extrude is greyed with what it waits for: {hovers:?}"
        );
        driven.frame(vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }]);
        assert!(driven.app.part_chooser.is_none(), "the startup app");
        driven.click(ASSEMBLE_PARTS);
        driven.click(ADD_PART);
        assert!(
            driven.app.part_chooser.is_some(),
            "{ADD_PART:?} opens the chooser"
        );
    }

    /// **The Properties pane at rest is its doors**: with nothing
    /// selected and nothing open, no form's fields or commit is
    /// painted — the profile-on-a-face form behind `New profile on a face…`
    /// even with its section open, the add-variable form behind
    /// `New variable…` —
    /// and each door opens its form. The add-variable form, open with
    /// no dimension picked, says why its commit waits in the painted
    /// frame rather than only on a hover.
    #[test]
    fn the_properties_pane_at_rest_draws_doors_and_each_opens_its_form() {
        use crate::pane::create::{ADD_FEATURE, NEW_PROFILE_ON_FACE, NEW_PROFILE_ON_FACE_DOOR};
        use crate::pane::properties::{NEW_VARIABLE, NEW_VARIABLE_COMMIT};
        let offers = |painted: &[(String, egui::Rect)], words: &str| {
            painted.iter().any(|(run, _)| run == words)
        };
        let mut driven = Driven::with(Vec::new());
        let rest = driven.frame(Vec::new());
        for (door, form) in [
            (NEW_VARIABLE, NEW_VARIABLE_COMMIT),
            (ADD_FEATURE, NEW_PROFILE_ON_FACE),
        ] {
            assert!(
                offers(&rest, door) && !offers(&rest, form),
                "at rest {door:?} is painted and {form:?} is not: {rest:?}"
            );
        }
        driven.click(ADD_FEATURE);
        let section = driven.frame(Vec::new());
        assert!(
            offers(&section, NEW_PROFILE_ON_FACE_DOOR) && !offers(&section, NEW_PROFILE_ON_FACE),
            "the open section offers the form's door, not the form: {section:?}"
        );
        driven.click(NEW_PROFILE_ON_FACE_DOOR);
        assert!(
            offers(&driven.frame(Vec::new()), NEW_PROFILE_ON_FACE),
            "the door opens the profile-on-a-face form"
        );
        driven.click(NEW_VARIABLE);
        driven.app.drafts.new_variable_name = "gap".to_owned();
        let open = driven.frame(Vec::new());
        assert!(
            offers(&open, NEW_VARIABLE_COMMIT) && offers(&open, "pick a dimension first"),
            "the open form paints its commit and why it waits: {open:?}"
        );
    }

    /// A length variable `t`, declared at `canonical` metres and written
    /// in millimetres.
    fn declare_t(canonical: f64) -> SessionOp {
        SessionOp::DeclareVar {
            name: pncad::document::VarName::from_static("t"),
            value: crate::props::doc_variable(
                pncad::document::Dimension::Length,
                crate::props::SlotValue::Continuous(canonical),
                Some(pncad::quantity::MM.def()),
            ),
        }
    }

    /// `t`'s id and its free value, as the committed document holds it.
    fn t_held(driven: &Driven) -> (pncad::document::VarId, pncad::document::FreeVar) {
        let doc = driven.app.session.committed_doc();
        let t = doc.var_named("t").expect("t is declared");
        (t, doc.free(t).cloned().expect("t is free"))
    }

    /// A continuous free variable's canonical value.
    fn value_of(held: &pncad::document::FreeVar) -> f64 {
        match held {
            pncad::document::FreeVar::Continuous { value, .. } => *value,
            other => panic!("a continuous variable: {other:?}"),
        }
    }

    /// Whether `value` is `expected`, to the last few bits a unit's
    /// conversion leaves.
    fn near(value: f64, expected: f64) -> bool {
        (value - expected).abs() <= 1e-12 * expected.abs().max(1.0)
    }

    /// **The whole Properties line a run is on**: every run painted on
    /// the line of the first run `on` picks, from the pane's left edge
    /// (where its `variables` heading starts) rightward, left to right,
    /// each trimmed — so a run drawn ahead of the picked one is on it
    /// too.
    fn row_runs(
        painted: &[(String, egui::Rect)],
        on: impl Fn(&str) -> bool,
    ) -> Vec<(String, egui::Rect)> {
        let at = painted
            .iter()
            .find(|(run, _)| on(run))
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("a run is on the row: {painted:?}"));
        Driven::only(painted, crate::app::VARIABLES_TAB_TITLE);
        let pane = painted
            .iter()
            .find(|(run, _)| run == crate::app::VARIABLES_TAB_TITLE)
            .map_or(0.0, |(_, rect)| rect.min.x);
        let mut row: Vec<(String, egui::Rect)> = painted
            .iter()
            .filter(|(run, rect)| {
                !run.trim().is_empty()
                    && (rect.center().y - at.center().y).abs() < 2.0
                    && rect.min.x >= pane - 1.0
            })
            .map(|(run, rect)| (run.trim().to_owned(), *rect))
            .collect();
        row.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
        row
    }

    /// **`name` is said once on `row`** ([`row_runs`]): exactly one of
    /// its runs has `name` among its words.
    fn said_once(row: &[(String, egui::Rect)], name: &str) {
        let saying = row
            .iter()
            .filter(|(run, _)| run.split_whitespace().any(|word| word == name))
            .count();
        assert_eq!(saying, 1, "{name} is said once on its row: {row:?}");
    }

    /// Select all of the focused field's text, type `text` over it and
    /// press Enter.
    fn type_over_focused(driven: &mut Driven, text: &str) {
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
        driven.frame(vec![egui::Event::Text(text.to_owned())]);
        driven.frame(vec![key(egui::Key::Enter, egui::Modifiers::default())]);
        driven.settle();
    }

    /// **A variable's row is where it is edited**: `[ t = 20 ] [ length
    /// ] [ mm ]` is the whole of its line in the variables list with
    /// nothing selected, and a value typed into its field lands on `t`.
    ///
    /// Red if the list goes back to a line that links to a separate
    /// editor (no field beside the name), says the name a second time
    /// anywhere on the line, or the field's edit does not reach the
    /// document.
    #[test]
    fn a_variables_row_is_edited_in_place() {
        let mut driven = Driven::with(vec![declare_t(0.02)]);
        driven.select(Selection::None);
        let painted = driven.quiet();
        let t_row = row_runs(&painted, |run| run.trim_end() == "t =");
        let runs: Vec<&str> = t_row.iter().map(|(run, _)| run.as_str()).collect();
        assert_eq!(
            runs,
            ["t =", "20", "length", "mm", crate::widgets::DOORS],
            "{painted:?}"
        );
        said_once(&t_row, "t");
        let at = t_row[1].1.center();
        driven.click_at(at);
        type_over_focused(&mut driven, "35");
        let (t, held) = t_held(&driven);
        assert!(
            near(value_of(&held), 0.035),
            "the typed value lands in t's unit: {held:?}"
        );
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Variable(t),
            "the click into the row selected t"
        );
    }

    /// **A click into a variable's row selects it, and the scene lights
    /// what it moves**: with the extrude's depth driven by `t * 2`, a
    /// click into `t`'s field selects `t`, the scene lights the
    /// extrude's faces (`marks::focus` of the variable), and the row is
    /// still on screen, its field holding the keyboard.
    ///
    /// Red if the row cannot select its variable (the lighting reached
    /// only through mention links), or the selection does not light the
    /// nodes the variable drives.
    #[test]
    fn a_click_into_a_variables_row_lights_what_it_moves() {
        let mut driven = Driven::with(vec![
            declare_t(0.02),
            SessionOp::SetSlotExpression {
                node: extrude(),
                slot: SlotId::Distance,
                text: "t * 2".to_owned(),
            },
        ]);
        driven.select(Selection::None);
        assert!(driven.app.scene_focus.is_empty(), "nothing is lit");
        let painted = driven.quiet();
        let at = row_runs(&painted, |run| run.trim_end() == "t =")[1]
            .1
            .center();
        driven.click_at(at);
        driven.quiet();
        let (t, _) = t_held(&driven);
        assert_eq!(driven.app.session.selection(), &Selection::Variable(t));
        let index = driven
            .app
            .picks
            .index()
            .expect("the settled app has an index");
        let the_extrude =
            crate::marks::focus(index, driven.app.session.doc(), &Selection::Node(extrude()));
        assert!(!the_extrude.is_empty(), "the extrude is drawn");
        assert_eq!(
            driven.app.scene_focus, the_extrude,
            "the scene lights the extrude t drives, as selecting it would"
        );
        type_over_focused(&mut driven, "5");
        let (_, held) = t_held(&driven);
        assert!(
            near(value_of(&held), 0.005),
            "the field kept the keyboard across the selection: {held:?}"
        );
    }

    /// **A variable selected from elsewhere is scrolled into view**: in
    /// a list longer than the pane, the last variable's row is off
    /// screen until it is selected, and on screen the frame after.
    ///
    /// Red if the list does not scroll to a selection's row
    /// (`Bring::apply`'s `scroll_to_rect`).
    #[test]
    fn a_selected_variables_row_is_scrolled_into_view() {
        let names: Vec<String> = (0..120).map(|i| format!("v{i}")).collect();
        let ops = names
            .iter()
            .map(|name| SessionOp::DeclareVar {
                name: pncad::document::VarName::new(name.as_str()).expect("a name"),
                value: crate::props::doc_variable(
                    pncad::document::Dimension::Scalar,
                    crate::props::SlotValue::Continuous(1.0),
                    Some(pncad::quantity::ONE.def()),
                ),
            })
            .collect();
        let mut driven = Driven::with(ops);
        driven.select(Selection::None);
        let last = names.last().expect("named");
        let label = format!("{last} =");
        let on_screen = |painted: &[(String, egui::Rect)]| {
            painted.iter().any(|(run, rect)| {
                run.trim_end() == label && rect.max.y <= WINDOW.y && rect.min.y >= 0.0
            })
        };
        let painted = driven.quiet();
        assert!(
            !on_screen(&painted),
            "the premise: {last}'s row is past the pane's end: {painted:?}"
        );
        let var = driven
            .app
            .session
            .committed_doc()
            .var_named(last)
            .expect("declared");
        driven.select(Selection::Variable(var));
        let painted = driven.quiet();
        assert!(
            on_screen(&painted),
            "selected, {last}'s row is brought on screen: {painted:?}"
        );
    }

    /// **An `edit <var>` door focuses the variable's row**, and selects
    /// nothing: with the extrude's depth driven by `t * 2`, its row's
    /// `edit t` leaves the extrude selected and puts the keyboard in
    /// `t`'s field, so a value typed next lands on `t`.
    ///
    /// Red if the door selects the variable (opening a separate editor
    /// in place of the extrude's rows), or the field it should focus
    /// never takes the keyboard.
    #[test]
    fn an_edit_door_focuses_its_variables_row() {
        let mut driven = Driven::with(vec![
            declare_t(0.02),
            SessionOp::SetSlotExpression {
                node: extrude(),
                slot: SlotId::Distance,
                text: "t * 2".to_owned(),
            },
        ]);
        driven.select(Selection::Node(extrude()));
        driven.click("edit t");
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(extrude()),
            "the door selects nothing"
        );
        type_over_focused(&mut driven, "5 mm");
        let (_, held) = t_held(&driven);
        assert!(near(value_of(&held), 0.005), "typed into t's row: {held:?}");
    }

    /// **A variable's dimension says why it cannot change, and its unit
    /// changes the document**: the row's dimension picker draws every
    /// other dimension disabled, saying the definition door's own
    /// refusal (VARIABLES VR3) — the same words `DocEdit::DefineVar`
    /// answers a definition of that dimension with — and a click on one
    /// changes nothing; the unit picker writes the unit `t` is written
    /// in.
    ///
    /// Red if the dimension picker offers a pick that silently does
    /// nothing, or says words of its own, or a unit pick does not reach
    /// the document.
    #[test]
    fn a_variables_dimension_is_fixed_and_its_unit_is_an_edit() {
        use pncad::document::{Dimension, DocEdit, VarDecl};
        let mut driven = Driven::with(vec![declare_t(0.02)]);
        driven.select(Selection::None);
        let (t, held) = t_held(&driven);
        let doc = driven.app.session.committed_doc().clone();
        let refused = crate::session::Refusal::kind_fixed(&doc, t, Dimension::Angle)
            .expect("an angle is not t's dimension");
        let door = match doc.apply(
            &DocEdit::DefineVar {
                var: t.into(),
                def: VarDecl::Free(pncad::document::FreeVar::continuous(Dimension::Angle, 0.0)),
                fresh: Vec::new(),
            },
            pncad::tolerance::witness(),
        ) {
            Err(refusal) => refusal,
            Ok(_) => panic!("the definition door refuses another dimension"),
        };
        let said = crate::shown(&refused);
        assert_eq!(
            said,
            crate::shown(&crate::session::Refusal::Edit(Box::new(door))),
            "the picker's reason is the door's refusal"
        );
        assert!(
            crate::session::Refusal::kind_fixed(&doc, t, Dimension::Length).is_none(),
            "t's own dimension is not refused"
        );

        driven.click("length");
        let gained = driven.gained_hovering("angle");
        assert!(
            gained.iter().any(|run| run.contains(&said)),
            "the disabled option says the refusal: {gained:?}"
        );
        driven.click("angle");
        driven.quiet();
        assert!(
            driven.app.session.committed_doc().bit_eq(&doc),
            "a refused dimension changes nothing"
        );

        driven.click("mm");
        driven.click("cm");
        driven.quiet();
        let (_, now) = t_held(&driven);
        match (&held, &now) {
            (
                pncad::document::FreeVar::Continuous { value: before, .. },
                pncad::document::FreeVar::Continuous {
                    value,
                    display_unit,
                    ..
                },
            ) => {
                assert_eq!(display_unit.def().symbol(), "cm", "the unit pick lands");
                assert_eq!(value, before, "and moves no value");
            }
            other => panic!("t is a length: {other:?}"),
        }
    }

    /// **`New variable…` creates the variable's row and the row edits
    /// it**: the form asks a name and a dimension, its commit declares
    /// the variable at zero in the working notation's unit, and the
    /// variable's row takes the keyboard, so the value typed next lands
    /// on it.
    ///
    /// Red if the form declares anything but a zero, or leaves the value
    /// to a field of its own rather than the row.
    #[test]
    fn a_new_variable_is_its_row_focused() {
        use crate::pane::properties::{NEW_VARIABLE, NEW_VARIABLE_COMMIT};
        use pncad::document::{Dimension, FreeVar};
        let mut driven = Driven::with(Vec::new());
        let notation = driven.app.session.notation();
        driven.app.session.set_notation(pncad::quantity::Notation {
            length: pncad::quantity::MM,
            ..notation
        });
        driven.click(NEW_VARIABLE);
        driven.app.drafts.new_variable_name = "gap".to_owned();
        driven.app.drafts.new_variable_dimension = Some(Dimension::Length);
        // The Variables pane grows to the open form over the frames
        // after it opens.
        driven.quiet();
        driven.click(NEW_VARIABLE_COMMIT);
        let held = |driven: &Driven| {
            let doc = driven.app.session.committed_doc();
            let gap = doc.var_named("gap").expect("declared");
            doc.free(gap).cloned().expect("a free variable")
        };
        match held(&driven) {
            FreeVar::Continuous {
                dim,
                value,
                display_unit,
                ..
            } => {
                assert_eq!(
                    (dim, value, display_unit.def().symbol()),
                    (Dimension::Length, 0.0, "mm"),
                    "declared at zero in the working notation's unit"
                );
            }
            other => panic!("a length: {other:?}"),
        }
        assert!(!driven.app.drafts.new_variable_open, "the form closed");
        driven.frame(Vec::new());
        type_over_focused(&mut driven, "2");
        let typed = held(&driven);
        assert!(
            near(value_of(&typed), 0.002),
            "the row took the keyboard: {typed:?}"
        );
    }

    /// **A definition that reads nothing says why under its row**
    /// (review of #6242): `w = t / scalar(n - 2)` at `n = 2` reads `?`
    /// in its field, and the fault is painted once under the row,
    /// selected or not, so a row that dropped the note, showed a stale
    /// value or said the fault twice goes red.
    #[test]
    fn the_variables_list_says_why_a_definition_reads_nothing() {
        let length = |value| {
            crate::props::doc_variable(
                pncad::document::Dimension::Length,
                crate::props::SlotValue::Continuous(value),
                Some(pncad::quantity::MM.def()),
            )
        };
        let mut driven = Driven::with(vec![
            SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static("t"),
                value: length(0.02),
            },
            SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static("n"),
                value: crate::props::doc_variable(
                    pncad::document::Dimension::Count,
                    crate::props::SlotValue::Count(3),
                    None,
                ),
            },
            SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static("w"),
                value: length(0.04),
            },
        ]);
        let w = crate::props::variable_rows(driven.app.session.doc())
            .into_iter()
            .find(|row| crate::tree::spelled_var(&row.label) == "w")
            .expect("w is declared")
            .var;
        let n = crate::props::variable_rows(driven.app.session.doc())
            .into_iter()
            .find(|row| crate::tree::spelled_var(&row.label) == "n")
            .expect("n is declared")
            .var;
        let defined = driven.app.session.perform(SessionOp::SetVariableText {
            var: w,
            text: "t / scalar(n - 2)".to_owned(),
        });
        assert!(defined.refusal.is_none(), "w is defined: {defined:?}");
        let moved = driven.app.session.perform(SessionOp::SetVariable {
            var: n,
            value: crate::props::SlotValue::Count(2),
        });
        assert!(moved.refusal.is_none(), "n moves to 2: {moved:?}");
        let row = crate::props::defined_rows(driven.app.session.doc())
            .into_iter()
            .find(|row| row.var == w)
            .expect("w is defined");
        let fault = row
            .value
            .as_ref()
            .expect_err("the definition reads nothing");
        for selection in [Selection::None, Selection::Variable(w)] {
            driven.select(selection.clone());
            let painted = driven.quiet();
            let w_row = row_runs(&painted, |run| run.starts_with("w = t"));
            assert!(
                w_row.iter().any(|(run, _)| run == crate::props::NO_VALUE),
                "{selection:?}: w's field says it reads nothing: {w_row:?}"
            );
            said_once(&w_row, "w");
            let said = painted
                .iter()
                .filter(|(run, _)| run == &format!("w: {fault}"))
                .count();
            assert_eq!(
                said, 1,
                "{selection:?}: the reason is said once: {painted:?}"
            );
        }
    }

    /// **The add-variable form closes when its declaration is accepted,
    /// and a refused one keeps what was typed**: with a drag in flight
    /// the declare is refused (`Refusal::GestureInFlight`), so the form
    /// is still open on the typed name; once the drag is cancelled the
    /// same click declares and the form closes.
    #[test]
    fn the_add_variable_form_closes_on_acceptance_and_keeps_a_refused_draft() {
        use crate::pane::properties::{NEW_VARIABLE, NEW_VARIABLE_COMMIT};
        use pncad::document::Dimension;
        let mut driven = Driven::with(Vec::new());
        driven.click(NEW_VARIABLE);
        driven.app.drafts.new_variable_name = "gap".to_owned();
        driven.app.drafts.new_variable_dimension = Some(Dimension::Length);
        driven.app.perform_batch(vec![SessionOp::BeginGesture {
            node: extrude(),
            slot: pncad::document::SlotId::Distance,
        }]);
        driven.click(NEW_VARIABLE_COMMIT);
        assert!(
            driven
                .app
                .session
                .committed_doc()
                .var_named("gap")
                .is_none(),
            "refused while the drag is in flight"
        );
        assert!(
            driven.app.drafts.new_variable_open && driven.app.drafts.new_variable_name == "gap",
            "a refused declaration keeps the form and what was typed"
        );
        driven.app.perform_batch(vec![SessionOp::CancelGesture]);
        driven.click(NEW_VARIABLE_COMMIT);
        assert!(
            driven
                .app
                .session
                .committed_doc()
                .var_named("gap")
                .is_some(),
            "declared"
        );
        assert!(
            !driven.app.drafts.new_variable_open,
            "the form closed with its accepted declaration"
        );
    }

    /// **A fresh directory under the temp dir holding one stored part**
    /// (`test_support::boss_on_block`), for a row that authors an
    /// assembly beside it: the directory, the part, and the file it was
    /// stored in. `name` names the directory, made unique by the process.
    fn part_workspace(
        name: &str,
        tol: pncad::geom_core::Tol,
    ) -> (
        std::path::PathBuf,
        pncad::document::Doc<pncad::document::ProfileProgram>,
        std::path::PathBuf,
    ) {
        let dir = std::env::temp_dir().join(format!("{name} {}", std::process::id()));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("clear the fixture directory");
        }
        std::fs::create_dir_all(&dir).expect("create the fixture directory");
        let (part, _, _) = crate::test_support::boss_on_block(&format!("{name}-part"), tol);
        let file = pncad::workspace::Workspace::open(&dir)
            .expect("the empty workspace opens")
            .create(&part, &[], pncad::workspace::Missing::Refuse, tol)
            .expect("the part stores");
        (dir, part, file)
    }

    /// **The instance the part chooser inserted** into `doc`.
    fn the_instance(doc: &pncad::document::Doc<pncad::document::ProfileProgram>) -> RecipeNodeId {
        doc.ids()
            .iter()
            .copied()
            .find(|id| {
                matches!(
                    doc.node(*id),
                    Some(pncad::document::Node::InstantiatePart { .. })
                )
            })
            .expect("the instance went in")
    }

    /// **The free-move cancel door is on the toolbar exactly while a
    /// probe is in flight**: absent before it begins and after it is
    /// cancelled, present between — and the drag's door stays off, its
    /// own gesture not being in flight.
    #[test]
    fn the_free_move_cancel_door_is_on_the_toolbar_only_while_a_probe_is_in_flight() {
        const DRAG: &str = "Cancel drag";
        const FREE_MOVE: &str = "Cancel free-move";
        let shown = |painted: &[(String, egui::Rect)], label: &str| {
            painted.iter().any(|(text, _)| text == label)
        };
        let tol = pncad::tolerance::witness();
        let (dir, part, _) = part_workspace("free-move door", tol);
        let mut driven = Driven::with(vec![
            SessionOp::NewDocument {
                name: "free-move-door".to_owned(),
            },
            SessionOp::Save(dir.join("assembly.pncad")),
            SessionOp::AddInstance { id: part.id() },
        ]);
        driven.settle();
        let instance = the_instance(driven.app.session.committed_doc());
        // A space of its own, which the probe moves.
        driven.app.perform_batch(vec![SessionOp::IntoOwnSpace {
            placement: instance,
        }]);
        driven.settle();
        let rest = driven.frame(Vec::new());
        assert!(!shown(&rest, FREE_MOVE), "no probe, no door: {rest:?}");
        driven
            .app
            .perform_batch(vec![SessionOp::BeginFreeMove { node: instance }]);
        assert!(
            driven.app.session.display().probing().is_some(),
            "the probe began: {:?}",
            status(&driven)
        );
        let held = driven.frame(Vec::new());
        assert!(
            shown(&held, FREE_MOVE) && !shown(&held, DRAG),
            "a probe in flight puts its own door on the toolbar and no other: {held:?}"
        );
        driven.click(FREE_MOVE);
        let after = driven.frame(Vec::new());
        assert!(
            !shown(&after, FREE_MOVE),
            "the door cancelled the probe and went with it: {after:?}"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **An undo's withdrawal reaches the status line** (DI5): a
    /// free-move frame is keyed by its space, and an undo past the edit
    /// that gave the copy a space of its own takes the space, so the
    /// edit's own prune discards the frame and the batch says it. Drawn
    /// through the real app, frame by frame.
    #[test]
    fn an_undos_withdrawal_reaches_the_status_line() {
        let tol = pncad::tolerance::witness();
        let (dir, part, _) = part_workspace("undo notice", tol);
        let mut driven = Driven::with(vec![
            SessionOp::NewDocument {
                name: "undo-notice".to_owned(),
            },
            SessionOp::Save(dir.join("assembly.pncad")),
            SessionOp::AddInstance { id: part.id() },
        ]);
        driven.settle();
        let instance = the_instance(driven.app.session.committed_doc());
        // A space of its own, which the probe moves.
        driven.app.perform_batch(vec![SessionOp::IntoOwnSpace {
            placement: instance,
        }]);
        driven.settle();
        let space = driven
            .app
            .session
            .committed_doc()
            .node_space(instance)
            .expect("the copy is placed into a space");
        driven.app.perform_batch(vec![
            SessionOp::BeginFreeMove { node: instance },
            SessionOp::PreviewFreeMove {
                node: instance,
                frame: pncad::document::Frame::translation([0.0, 0.0, 0.05]),
            },
            SessionOp::CommitFreeMove { node: instance },
        ]);
        assert!(
            driven.app.session.display().free_move_of(space).is_some(),
            "the probe committed: {:?}",
            status(&driven)
        );

        // The undo takes the space, and its own prune the frame.
        driven.app.perform_batch(vec![SessionOp::Undo]);
        assert!(
            driven.app.session.display().free_move_of(space).is_none(),
            "the undo's prune dropped the frame"
        );
        let said = status(&driven).unwrap_or_default();
        assert!(
            said.contains("which is not in the document, so that free-move is gone"),
            "the undo's withdrawal is on the status line: {said:?}"
        );
        driven.settle();
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The free-move probe drives the instance its panel row draws.**
    /// Of two instances, each in a space of its own, the selected one's
    /// probe is dragged through the whole app: the probe held mid-drag
    /// is the selected instance's, and on release the selected
    /// instance's space carries the free-move and the other's does not.
    /// `widgets::free_move_gesture` minting its vocabulary for any other
    /// node reds here.
    #[test]
    fn the_free_move_probe_drives_the_instance_its_row_draws() {
        let tol = pncad::tolerance::witness();
        let (dir, part, _) = part_workspace("probe target", tol);
        let mut driven = Driven::with(vec![
            SessionOp::NewDocument {
                name: "probe-target".to_owned(),
            },
            SessionOp::Save(dir.join("assembly.pncad")),
            SessionOp::AddInstance { id: part.id() },
            SessionOp::AddInstance { id: part.id() },
        ]);
        driven.settle();
        let doc = driven.app.session.committed_doc();
        let instances: Vec<RecipeNodeId> = doc
            .ids()
            .iter()
            .copied()
            .filter(|id| matches!(doc.node(*id), Some(Node::InstantiatePart { .. })))
            .collect();
        let [selected, other] = instances[..] else {
            panic!("the fixture holds two instances: {instances:?}");
        };
        driven.app.perform_batch(vec![
            SessionOp::IntoOwnSpace {
                placement: selected,
            },
            SessionOp::IntoOwnSpace { placement: other },
        ]);
        driven.settle();
        let space_of = |driven: &Driven, node| {
            driven
                .app
                .session
                .committed_doc()
                .node_space(node)
                .expect("each copy is placed into a space of its own")
        };
        let (selected_space, other_space) = (space_of(&driven, selected), space_of(&driven, other));
        assert_ne!(selected_space, other_space, "two spaces");
        driven.select(Selection::Node(selected));
        driven.click(crate::pane::properties::DISPLAY);
        let painted = driven.quiet();
        let label = painted
            .iter()
            .find(|(run, _)| run.starts_with("free-move probe ("))
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("the selected copy is offered the probe: {painted:?}"));
        // The probe's first box: the first number painted below its
        // label.
        let at = painted
            .iter()
            .filter(|(run, rect)| rect.top() >= label.bottom() && run.parse::<f64>().is_ok())
            .map(|(_, rect)| rect.center())
            .min_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)))
            .unwrap_or_else(|| panic!("the probe's boxes are painted: {painted:?}"));

        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        driven.frame(vec![egui::Event::PointerMoved(at)]);
        driven.frame(vec![button(at, true)]);
        let mut to = at;
        for _ in 0..4 {
            to += egui::vec2(12.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(to)]);
        }
        assert_eq!(
            driven.app.session.display().probing(),
            Some(selected),
            "mid-drag, the probe held is the selected copy's: {:?}",
            status(&driven)
        );
        driven.frame(vec![button(to, false)]);
        driven.frame(Vec::new());
        let display = driven.app.session.display();
        let removed = std::fs::remove_dir_all(&dir);
        assert_eq!(display.probing(), None, "the release committed the probe");
        assert!(
            display.free_move_of(selected_space).is_some(),
            "the selected copy's space carries the free-move: {:?}",
            status(&driven)
        );
        assert!(
            display.free_move_of(other_space).is_none(),
            "the other copy's space does not"
        );
        removed.expect("the fixture directory is removable");
    }

    /// **The Properties pane reads the evaluation the op does**, so
    /// between an edit and its landing it says what the probe would
    /// refuse — the copy's picture is not known yet — rather than offer
    /// the control off the older landing. The copy is relabelled by an
    /// edit whose run the [`Gated`] seam holds.
    #[test]
    fn the_pane_does_not_offer_the_probe_off_an_older_landing() {
        let tol = pncad::tolerance::witness();
        let (dir, part, _) = part_workspace("pane older landing", tol);
        let (mut driven, open) = gated();
        driven.app.perform_batch(vec![
            SessionOp::NewDocument {
                name: "pane-older-landing".to_owned(),
            },
            SessionOp::Save(dir.join("assembly.pncad")),
            SessionOp::AddInstance { id: part.id() },
        ]);
        driven.settle();
        let instance = the_instance(driven.app.session.committed_doc());
        driven.perform(SessionOp::IntoOwnSpace {
            placement: instance,
        });
        driven.select(Selection::Node(instance));
        driven.click(crate::pane::properties::DISPLAY);
        let painted = driven.quiet();
        assert!(
            painted
                .iter()
                .any(|(run, _)| run.starts_with("free-move probe (")),
            "the copy in a space of its own is offered the probe: {painted:?}"
        );

        // An edit, its run held: no landing answers the document.
        open.store(false, std::sync::atomic::Ordering::SeqCst);
        driven.app.perform_batch(vec![
            SessionOp::SetLabel {
                node: instance,
                label: Some(pncad::document::Label::new("held").expect("a label")),
            },
            SessionOp::Select(Selection::Node(instance)),
        ]);
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let painted = driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert!(
            driven.app.session.space_evaluation().is_none(),
            "the held run leaves no landing that answers the document"
        );
        let text: String = painted
            .iter()
            .map(|(run, _)| run.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            text.contains("has no picture yet"),
            "the pane says the picture is not known yet: {text}"
        );
        assert!(
            !text.contains("free-move probe ("),
            "and offers no probe control: {text}"
        );
        open.store(true, std::sync::atomic::Ordering::SeqCst);
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// The product the committed document's slot reads, piece by piece.
    fn product_of(driven: &Driven) -> Vec<pncad::document::VarId> {
        crate::world::product_reads(driven.app.session.committed_doc())
    }

    /// **"Add to the product" is offered on the body under a viewport
    /// pick, and in the Checks window — never on the toolbar — while
    /// the product reads nothing.** A pick on the plate's cap is on its
    /// world copy, which the product reads: the pane says so and offers
    /// to take it out, where the minting extrude would have offered
    /// nothing. Taken out, the slot reads nothing: the pane offers the
    /// door on the same pick, and the copy's unused finding offers it in
    /// the Checks window. A product that reads nothing yet is where
    /// every new document starts, so it is no fault, and the toolbar
    /// carries no button for it. Each click is one action, which one
    /// undo takes back.
    #[test]
    fn the_product_door_is_offered_on_a_pick_and_in_the_checks_window() {
        use crate::pane::properties::{ADD_TO_THE_PRODUCT, TAKE_OUT_OF_THE_PRODUCT};
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let copy = driven
            .app
            .session
            .committed_doc()
            .output(placement(), 0)
            .expect("the startup placement's copy");
        assert_eq!(
            product_of(&driven),
            [copy],
            "the startup product is its copy"
        );
        driven.select(Selection::Face(cap_of(pncad::prelude::CapEnd::End)));
        let painted = driven.quiet();
        assert!(
            painted.iter().any(|(run, _)| run == "in the product")
                && !painted.iter().any(|(run, _)| run == ADD_TO_THE_PRODUCT),
            "the pick is on the copy the product reads: {painted:?}"
        );
        driven.click(TAKE_OUT_OF_THE_PRODUCT);
        driven.quiet();
        assert!(
            product_of(&driven).is_empty(),
            "the copy is out of the product"
        );

        // The same pick now offers the door; one click is one action.
        let history = driven.app.session.history().len();
        driven.click(ADD_TO_THE_PRODUCT);
        driven.quiet();
        assert_eq!(product_of(&driven), [copy], "the pick's copy is added");
        assert_eq!(
            driven.app.session.history().len(),
            history + 1,
            "one action"
        );
        driven.perform(SessionOp::Undo);
        assert!(product_of(&driven).is_empty(), "one undo takes it back");

        // Nothing selected: the door is not on the toolbar, and the
        // Checks window offers it on the unused copy.
        driven.perform(SessionOp::Select(Selection::None));
        let painted = driven.quiet();
        assert!(
            !painted
                .iter()
                .any(|(run, _)| run.contains("to the product")),
            "the toolbar carries no product door: {painted:?}"
        );
        driven.app.checks_shown = true;
        // A window's first frame is egui's sizing pass, painted nothing.
        driven.quiet();
        driven.click(ADD_TO_THE_PRODUCT);
        driven.quiet();
        assert_eq!(
            product_of(&driven),
            [copy],
            "the unused finding's door adds the copy"
        );
    }

    /// **The product's sentence arriving above its button moves no
    /// button under the pointer**: the cap's copy taken out of the
    /// product, the pointer resting on **Add to the product**, and the
    /// copy put back in by an op (as an undo would): `in the product`
    /// arrives above the button, which becomes **Take out of the
    /// product** where the pointer is. The sentence and the button are
    /// blocks apart (`pane::hold`).
    #[test]
    fn the_products_sentence_arriving_moves_no_button_under_the_pointer() {
        use crate::pane::properties::{ADD_TO_THE_PRODUCT, TAKE_OUT_OF_THE_PRODUCT};
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        driven.select(Selection::Face(cap_of(pncad::prelude::CapEnd::End)));
        driven.quiet();
        driven.click(TAKE_OUT_OF_THE_PRODUCT);
        let painted = driven.quiet();
        let at = Driven::only(&painted, ADD_TO_THE_PRODUCT);
        driven.hovered(at);
        driven.app.perform_batch(vec![SessionOp::Undo]);
        let painted = driven.settled(quiescent, Some(at));
        // The sentence arrives above the pointer at the top of the
        // pane's scroll, the selection's header pinned over it, so the
        // hold scrolls it under that header until the pointer leaves;
        // the button that only a copy in the product offers is the
        // premise.
        assert!(
            painted
                .iter()
                .any(|(run, _)| run == TAKE_OUT_OF_THE_PRODUCT),
            "premise: the copy is back in the product: {painted:?}"
        );
        let painted = driven.hovered(at);
        let after = Driven::only(&painted, TAKE_OUT_OF_THE_PRODUCT);
        driven.hovered(egui::pos2(400.0, 600.0));
        let painted = driven.hovered(egui::pos2(400.0, 600.0));
        assert!(
            painted.iter().any(|(run, _)| run == "in the product"),
            "once the pointer leaves, the sentence is in view: {painted:?}"
        );
        assert!(
            (after.y - at.y).abs() < 1.0,
            "the button under the pointer stays put: {at:?} then {after:?}"
        );
    }

    /// **A failed node's Properties offer no product door.** A fillet
    /// of the plate's hole rim far larger than the plate is thick fails;
    /// selected, its pane offers no **Add to the product**, because a
    /// node the run gave no value has no body to add
    /// (`world::has_a_body_to_add`). Red if the pane offers the door on
    /// a failed node.
    #[test]
    fn a_failed_nodes_product_door_is_greyed_with_why() {
        use crate::pane::properties::ADD_TO_THE_PRODUCT;
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let rim = {
            let session = &driven.app.session;
            let Some(Node::Profile(program)) = session.doc().node(startup_node(0)) else {
                panic!("the plate opens on its profile")
            };
            let hole = format!("{:?}", program.ids[1][0]);
            let eval = session.evaluation().expect("landed");
            pncad::select::all_edges(eval, extrude())
                .into_iter()
                .filter(|name| {
                    let said = format!("{name:?}");
                    said.contains("RimEdge(Start") && said.contains(&hole)
                })
                .collect::<Vec<_>>()
        };
        assert!(!rim.is_empty(), "the hole's bottom rim");
        driven.perform(SessionOp::AddFillet {
            target: extrude(),
            radius: crate::test_support::len(0.05),
            selection: rim,
        });
        let fillet = driven.the_one(|node| matches!(node, Node::Fillet { .. }));
        driven.settle();
        assert!(
            driven.app.session.run_standing().lacks(fillet),
            "the premise: the oversized fillet fails"
        );
        driven.select(Selection::Node(fillet));
        let painted = driven.quiet();
        assert!(
            painted.iter().any(|(run, _)| run.contains("failed")),
            "the premise: the failure is on screen: {painted:?}"
        );
        // Offered greyed, saying why, and a click adds nothing.
        let at = Driven::only(&painted, ADD_TO_THE_PRODUCT);
        let hovered = Driven::gained(&painted, driven.hovered(at));
        assert!(
            hovered
                .iter()
                .any(|run| run == crate::pane::properties::PRODUCT_WAITS_FOR_A_VALUE),
            "a failed node's product door says why it waits: {hovered:?}"
        );
        let product = crate::world::product_reads(driven.app.session.committed_doc());
        driven.click_at(at);
        driven.settle();
        assert_eq!(
            crate::world::product_reads(driven.app.session.committed_doc()),
            product,
            "the greyed door adds nothing"
        );
    }

    /// **A failure is drawn at its site** (GUI-DESIGN G6): a fillet of
    /// one of the plate's vertical edges wider than the plate refuses at
    /// the clearance screen, and the viewport draws, on the picture, the
    /// node that failed, the decision's headline in the radius's terms
    /// with the radius lever and the size that fits, and the caption
    /// naming the stand-in drawn in its place. Red if any is missing, or
    /// if the headline is painted in words the failure value does not
    /// hold.
    #[test]
    fn a_failure_is_drawn_at_its_site_with_its_lever_and_its_stand_in_captioned() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let lateral = {
            let eval = driven.app.session.evaluation().expect("landed");
            pncad::select::all_edges(eval, extrude())
                .into_iter()
                .find(|name| format!("{name:?}").contains("LateralEdge"))
                .expect("the plate has a vertical edge")
        };
        driven.perform(SessionOp::AddFillet {
            target: extrude(),
            radius: crate::test_support::len(10.0),
            selection: vec![lateral],
        });
        let fillet = driven.the_one(|node| matches!(node, Node::Fillet { .. }));
        driven.settle();
        driven.select(Selection::Node(fillet));
        let painted = driven.quiet();
        let said = |text: &str| painted.iter().any(|(run, _)| run.contains(text));
        let failure = match driven.app.session.node_row(fillet).map(|row| row.status) {
            Some(crate::tree::RowStatus::Failed { failure, .. }) => failure,
            other => panic!("the premise: the oversized fillet fails, got {other:?}"),
        };
        let notation = driven.app.session.notation();
        // As the viewer writes them (`tree::said`): a node no name says
        // is painted in words, its tag on hover.
        let headline = crate::tree::said(&failure.headline(notation));
        let title = crate::tree::said(&failure.title);
        assert!(
            headline.contains("does not fit in the"),
            "the premise: the clearance screen refuses: {headline}"
        );
        // Runs only the callout paints: its title, and its headline alone
        // (the status section paints them as one line), and the bound
        // beside its lead.
        let painted_exactly = |text: &str| painted.iter().filter(|(run, _)| run == text).count();
        assert_eq!(
            (painted_exactly(&title), painted_exactly(&headline)),
            (1, 1),
            "the callout paints the failure value's title and headline once each: {painted:?}"
        );
        // The plate has a hole, a ring a larger blend can swallow and a
        // smaller one cross, so the size stated is the one the door
        // built: "… builds", never a range.
        let bound = painted
            .iter()
            .filter(|(run, _)| run.ends_with(" builds"))
            .count();
        assert!(
            !painted.iter().any(|(run, _)| run.starts_with("under ")),
            "a ringed plate's refusal states no range: {painted:?}"
        );
        assert_eq!(
            bound, 2,
            "the bound is said beside the callout's lead and beside the field, and nowhere \
             else: {painted:?}"
        );
        assert!(
            said("showing ") && said(" in place of "),
            "the stand-in drawn for the fillet is captioned: {painted:?}"
        );
    }

    /// The failures of four
    /// oversized fillets and two extrudes of no length, drawn in
    /// `window`: every callout's title and headline, with where each was
    /// painted.
    fn callouts_drawn_in(window: egui::Vec2, zero_extrudes: usize) -> Vec<(String, egui::Rect)> {
        let mut driven = Driven::in_window(
            Vec::new(),
            |app| {
                let tol = pncad::tolerance::witness();
                let mut doc = app.session.committed_doc().clone();
                for _ in 0..zero_extrudes {
                    doc = crate::test_support::edited(
                        &doc,
                        pncad::document::DocEdit::InsertNode {
                            node: Box::new(Node::Extrude {
                                profile: startup_node(0).into(),
                                distance: crate::test_support::len(0.0),
                            }),
                            fresh: Vec::new(),
                        },
                        tol,
                    )
                    .0;
                }
                app.session = crate::session::DocSession::inline(doc, tol);
                app.session.pump();
            },
            window,
        );
        driven.settle();
        let laterals: Vec<_> = {
            let eval = driven.app.session.evaluation().expect("landed");
            pncad::select::all_edges(eval, extrude())
                .into_iter()
                .filter(|name| format!("{name:?}").contains("LateralEdge"))
                .collect()
        };
        for lateral in laterals {
            driven.perform(SessionOp::AddFillet {
                target: extrude(),
                radius: crate::test_support::len(10.0),
                selection: vec![lateral],
            });
        }
        driven.settle();
        let painted = driven.quiet();
        let doc = driven.app.session.committed_doc();
        let notation = driven.app.session.notation();
        let mut words: Vec<String> = Vec::new();
        let mut titles: Vec<String> = Vec::new();
        for id in doc.ids() {
            if let Some(crate::tree::RowStatus::Failed { failure, .. }) =
                driven.app.session.node_row(id).map(|row| row.status)
            {
                titles.push(crate::tree::said(&failure.title));
                words.push(crate::tree::said(&failure.title));
                words.push(crate::tree::said(&failure.headline(notation)));
            }
        }
        let drawn: Vec<_> = painted
            .iter()
            .filter(|(run, _)| words.contains(run))
            .cloned()
            .collect();
        let callouts = drawn.iter().filter(|(run, _)| titles.contains(run)).count();
        let more = titles.len() - callouts;
        // The premise: six failures, and each one either has its callout
        // or is counted in the one overflow line, whose words are drawn
        // with the callouts and so are checked against them too.
        assert_eq!(titles.len(), 4 + zero_extrudes, "the premise: the failures");
        let overflow = format!(
            "and {more} more failure{}:",
            if more == 1 { "" } else { "s" }
        );
        let said = painted.iter().find(|(run, _)| *run == overflow);
        assert_eq!(
            said.is_some(),
            more > 0,
            "in {window:?}, {more} failures have no callout, and the overflow line \
             {overflow:?} is said exactly then: {painted:?}"
        );
        drawn.into_iter().chain(said.cloned()).collect()
    }

    /// **No two callouts' words are painted over
    /// one another**, at the suite's window and at smaller ones.
    #[test]
    fn callouts_do_not_overlap_at_any_window() {
        let mut broken = Vec::new();
        for (window, zero) in [
            (WINDOW, 2),
            (egui::vec2(1400.0, 930.0), 2),
            (egui::vec2(1000.0, 600.0), 2),
            (egui::vec2(900.0, 480.0), 3),
            (egui::vec2(1600.0, 420.0), 3),
        ] {
            let drawn = callouts_drawn_in(window, zero);
            println!("window {window:?}: {} callout runs", drawn.len());
            for (run, rect) in &drawn {
                println!("  {rect:?} {}", run.chars().take(48).collect::<String>());
            }
            // At the suite's window and the next smaller one every
            // failure has its callout (title, headline); in the small ones
            // at least one does, the rest said in the overflow line.
            let least = if window.y >= 900.0 { 2 * (4 + zero) } else { 2 };
            assert!(
                drawn.len() >= least,
                "the premise: callouts are drawn in {window:?}: {drawn:?}"
            );
            for (i, (a, ra)) in drawn.iter().enumerate() {
                for (b, rb) in &drawn[i + 1..] {
                    if ra.shrink(1.0).intersects(rb.shrink(1.0)) {
                        broken.push(format!("{window:?}: {a:?} at {ra:?} over {b:?} at {rb:?}"));
                    }
                }
            }
        }
        assert!(
            broken.is_empty(),
            "callout words painted over one another:\n{}",
            broken.join("\n")
        );
    }

    /// Each failure's title, headline, and the name the overflow line
    /// says it by.
    type Said = Vec<(String, String, String)>;

    /// `fillets` oversized fillets (anchored at their edges) and `docked`
    /// extrudes of no length (no site, so docked), drawn in `window`:
    /// every painted run with its rect, the failures' titles, and the
    /// names the overflow line would say them by.
    fn callouts_mixed(
        window: egui::Vec2,
        fillets: usize,
        docked: usize,
    ) -> (Vec<(String, egui::Rect)>, Said) {
        let mut driven = Driven::in_window(
            Vec::new(),
            |app| {
                let tol = pncad::tolerance::witness();
                let mut doc = app.session.committed_doc().clone();
                for _ in 0..docked {
                    doc = crate::test_support::edited(
                        &doc,
                        pncad::document::DocEdit::InsertNode {
                            node: Box::new(Node::Extrude {
                                profile: startup_node(0).into(),
                                distance: crate::test_support::len(0.0),
                            }),
                            fresh: Vec::new(),
                        },
                        tol,
                    )
                    .0;
                }
                app.session = crate::session::DocSession::inline(doc, tol);
                app.session.pump();
            },
            window,
        );
        driven.settle();
        let laterals: Vec<_> = {
            let eval = driven.app.session.evaluation().expect("landed");
            pncad::select::all_edges(eval, extrude())
                .into_iter()
                .filter(|name| format!("{name:?}").contains("LateralEdge"))
                .take(fillets)
                .collect()
        };
        assert_eq!(laterals.len(), fillets, "the premise: the plate's laterals");
        for lateral in laterals {
            driven.perform(SessionOp::AddFillet {
                target: extrude(),
                radius: crate::test_support::len(10.0),
                selection: vec![lateral],
            });
        }
        driven.settle();
        let painted = driven.quiet();
        let doc = driven.app.session.committed_doc();
        let notation = driven.app.session.notation();
        let mut failures = Vec::new();
        for id in doc.ids() {
            if let Some(crate::tree::RowStatus::Failed { failure, .. }) =
                driven.app.session.node_row(id).map(|row| row.status)
            {
                failures.push((
                    crate::tree::said(&failure.title),
                    crate::tree::said(&failure.headline(notation)),
                    crate::tree::spelled(&doc.spoken(id)),
                ));
            }
        }
        assert_eq!(
            failures.len(),
            fillets + docked,
            "the premise: the failures"
        );
        (painted, failures)
    }

    /// **From one failure to eight, docked and anchored mixed, in three
    /// windows**: every failure has its callout (its title and headline
    /// painted once each, inside the window) or is one of the "and N
    /// more failures:" the overflow line counts; no two callouts' words,
    /// nor the overflow line's, are painted over one another.
    #[test]
    fn every_mix_of_callouts_is_drawn_apart_or_named_in_the_overflow_line() {
        let mut broken = Vec::new();
        for window in [WINDOW, egui::vec2(1000.0, 600.0), egui::vec2(800.0, 500.0)] {
            for (fillets, docked) in [
                (1, 0),
                (0, 1),
                (1, 1),
                (2, 1),
                (0, 3),
                (4, 0),
                (2, 3),
                (4, 2),
                (3, 4),
                (4, 4),
            ] {
                let at = format!("{window:?} {fillets} anchored + {docked} docked");
                let (painted, failures) = callouts_mixed(window, fillets, docked);
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, window);
                let mut words: Vec<(String, egui::Rect)> = Vec::new();
                let mut callouts = 0;
                let mut counted: Vec<&String> = Vec::new();
                for (title, headline, _) in &failures {
                    if counted.contains(&title) {
                        continue;
                    }
                    counted.push(title);
                    let titles: Vec<_> = painted.iter().filter(|(run, _)| run == title).collect();
                    let headlines: Vec<_> =
                        painted.iter().filter(|(run, _)| run == headline).collect();
                    // Identical titles (two nodes no name says, painted by
                    // their noun) and identical headlines (two extrudes of
                    // no length) are counted over all the failures that
                    // say them.
                    let titled = failures.iter().filter(|(t, _, _)| t == title).count();
                    let same = failures.iter().filter(|(_, h, _)| h == headline).count();
                    if titles.len() > titled || headlines.len() > same {
                        broken.push(format!(
                            "{at}: {title:?} painted {} times of {titled}, its headline {} of \
                             {same}",
                            titles.len(),
                            headlines.len()
                        ));
                    }
                    for drawn in &titles {
                        callouts += 1;
                        if !screen.contains_rect(drawn.1) {
                            broken.push(format!("{at}: {title:?} at {:?} off the window", drawn.1));
                        }
                        words.push((*drawn).clone());
                    }
                }
                for (headline, rect) in painted
                    .iter()
                    .filter(|(run, _)| failures.iter().any(|(_, h, _)| h == run))
                {
                    if !words.iter().any(|(_, r)| r == rect) {
                        words.push((headline.clone(), *rect));
                    }
                }
                let more = failures.len() - callouts;
                let overflow = format!(
                    "and {more} more failure{}:",
                    if more == 1 { "" } else { "s" }
                );
                let said = painted
                    .iter()
                    .find(|(run, _)| run.starts_with("and ") && run.contains(" more failure"));
                match (more, said) {
                    (0, None) => {}
                    (0, Some(line)) => broken.push(format!(
                        "{at}: every failure has a callout, and an overflow line is said: {line:?}"
                    )),
                    (_, None) => broken.push(format!(
                        "{at}: {more} failures have no callout and no overflow line counts them"
                    )),
                    (_, Some(line)) => {
                        if line.0 != overflow {
                            broken.push(format!(
                                "{at}: {more} failures have no callout; said {:?}",
                                line.0
                            ));
                        }
                        if !screen.contains_rect(line.1) {
                            broken.push(format!(
                                "{at}: the overflow line at {:?} is off the window",
                                line.1
                            ));
                        }
                        words.push(line.clone());
                    }
                }
                for (i, (a, ra)) in words.iter().enumerate() {
                    for (b, rb) in &words[i + 1..] {
                        if ra.shrink(1.0).intersects(rb.shrink(1.0)) {
                            broken.push(format!("{at}: {a:?} at {ra:?} over {b:?} at {rb:?}"));
                        }
                    }
                }
                println!("{at}: {callouts} callouts, {more} in the overflow line");
            }
        }
        assert!(broken.is_empty(), "{}", broken.join("\n"));
    }

    /// A failure's site is drawn under the marks
    /// of a pick, so a picked site edge reads as picked.
    #[test]
    fn the_site_lane_is_drawn_under_every_pick_mark() {
        use crate::marks::EdgeLane;
        let at = |lane| {
            EdgeLane::DRAW_ORDER
                .iter()
                .position(|l| *l == lane)
                .expect("a lane")
        };
        for pick in [EdgeLane::Held, EdgeLane::Hovered, EdgeLane::Selected] {
            assert!(
                at(EdgeLane::Site) < at(pick),
                "{pick:?} is drawn over the site"
            );
        }
    }

    /// **A stranded product's recourse is painted beside its badge**,
    /// on the toolbar's second row with the other reads: the node the
    /// plate's product reads deleted under the slot, the product badge
    /// says so and offers a drawn body to the product, and one click on
    /// the painted offer answers it.
    #[test]
    fn a_stranded_products_recourse_is_painted_beside_its_badge() {
        let mut driven = Driven::with_seams(Vec::new(), |app| {
            let tol = pncad::tolerance::witness();
            let doc = app.session.committed_doc().clone();
            let product = doc
                .product()
                .and_then(|var| doc.operation_of(var))
                .expect("the plate's product is a node's output");
            let (doc, _) = crate::test_support::edited(
                &doc,
                pncad::document::DocEdit::DeleteNode { id: product },
                tol,
            );
            app.session = crate::session::DocSession::inline(doc, tol);
            app.session.pump();
        });
        driven.settle();
        assert!(
            matches!(
                driven.app.session.product_fault(),
                Some(pncad::document::ProductError::StrandedProduct { .. })
            ),
            "the premise: the slot reads a copy that is gone: {:?}",
            driven.app.session.product_fault()
        );
        let painted = driven.quiet();
        let offer = painted
            .iter()
            .find(|(run, _)| run.starts_with("Add ") && run.ends_with(" to the product"))
            .cloned()
            .unwrap_or_else(|| panic!("the recourse is painted: {painted:?}"));
        let checks = painted
            .iter()
            .find(|(run, _)| run.starts_with("checks: "))
            .unwrap_or_else(|| panic!("the checks badge is painted: {painted:?}"));
        assert!(
            (offer.1.center().y - checks.1.center().y).abs() <= 1.0,
            "the recourse is on the reads' row: {offer:?} against {checks:?}"
        );
        driven.click(&offer.0);
        driven.quiet();
        assert!(
            driven.app.session.product_fault().is_none(),
            "the click answered the fault: {:?}",
            driven.app.session.product_fault()
        );
    }

    /// **A copy the slot reads from outside the world is "in the
    /// product", and its recourse moves it back.** The plate fixture's
    /// copy, given a space of its own, is still what the slot reads: a
    /// pick on it says so and offers no second add. The fault's recourse
    /// is the door on that copy, which puts it back into the world.
    #[test]
    fn a_stray_copy_reads_in_the_product_and_its_recourse_moves_it_back() {
        use crate::pane::properties::ADD_TO_THE_PRODUCT;
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        driven.perform(SessionOp::IntoOwnSpace {
            placement: placement(),
        });
        driven.select(Selection::Face(cap_of(pncad::prelude::CapEnd::End)));
        let painted = driven.quiet();
        assert!(
            painted.iter().any(|(run, _)| run == "in the product")
                && !painted.iter().any(|(run, _)| run == ADD_TO_THE_PRODUCT),
            "the stray copy is in the product, not offered again: {painted:?}"
        );
        let recourse = crate::test_support::product_commits(driven.app.session.current());
        let [crate::recourse::Commit { label, .. }] = &recourse[..] else {
            panic!("the fault offers one action: {recourse:?}")
        };
        driven.click(label);
        driven.quiet();
        assert_eq!(
            driven.app.session.committed_doc().node_space(placement()),
            Some(pncad::document::VarId::WORLD),
            "the recourse moved the copy back into the world"
        );
        assert!(
            driven.app.session.product_fault().is_none(),
            "{:?}",
            driven.app.session.product_fault()
        );
    }

    /// **Where the run reading `said` was painted on the line opened by
    /// `seat`**: the graph names the same nodes, so a link is found by the
    /// line it is on.
    fn on_line(painted: &[(String, egui::Rect)], seat: &str, said: &str) -> egui::Pos2 {
        let line = Driven::only(painted, seat);
        painted
            .iter()
            .find(|(run, rect)| run == said && (rect.center().y - line.y).abs() < 1.0)
            .map(|(_, rect)| rect.center())
            .unwrap_or_else(|| panic!("the {seat:?} line names {said:?}: {painted:?}"))
    }

    /// **A node a refusal names on the status line is a link to it**:
    /// an edit of a slot the extrude does not carry is refused in the
    /// kernel's sentence naming the extrude, and a click on the name
    /// selects it.
    ///
    /// *Breaks if* the refusal reaches the line as text (its mention
    /// flattened on the way), or the click selects anything else.
    #[test]
    fn a_node_a_refusal_names_is_a_link_to_it() {
        let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(placement()))]);
        driven.perform(SessionOp::SetSlot {
            node: extrude(),
            slot: SlotId::Radius,
            value: crate::props::SlotValue::Continuous(0.01),
        });
        let name = crate::tree::spelled(&driven.app.session.doc().spoken(extrude()));
        let landed = driven.landed();
        let line = landed
            .iter()
            .find(|landed| {
                landed.text.contains(&name) && landed.text.contains("has no slot radius")
            })
            .unwrap_or_else(|| panic!("the refusal is on the line: {:?}", driven.app.status));
        driven.click_at(line.at(&name).expect("the refusal names the extrude"));
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(extrude()),
            "the click selects the node the refusal names"
        );
    }

    /// **A node a check finding names is a link to it**: a fresh
    /// revolve nothing reads is reported unused, and a click on its name
    /// in the finding's sentence (not the row's button) selects it.
    ///
    /// *Breaks if* the finding's sentence is drawn as text.
    #[test]
    fn a_node_a_check_finding_names_is_a_link_to_it() {
        let (mut driven, revolve) = with_revolve(|_| vec![SessionOp::Select(Selection::None)]);
        driven.app.checks_shown = true;
        let rows = crate::frame::check_rows(
            driven.app.session.checks().expect("the landing checked"),
            driven.app.session.landed_pair().expect("landed").0,
            driven.app.session.current(),
        );
        let row = rows
            .iter()
            .find(|row| row.select == Selection::Node(revolve))
            .expect("the revolve's unused finding");
        let text = crate::tree::said(&row.sentence);
        let name = crate::tree::spelled(&driven.app.session.doc().spoken(revolve));
        let landed = driven.landed();
        let sentence = crate::pane::headless::find(&landed, &text);
        driven.click_at(
            sentence
                .at(&name)
                .unwrap_or_else(|| panic!("the finding names the revolve: {text}")),
        );
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(revolve),
            "the click selects the node the finding names"
        );
    }

    /// **A failure is said in words once, in its node's status, and the
    /// failed badge leads there** (GUI-DESIGN G4, G6): the startup
    /// extrude set to no distance fails; while the placement is
    /// selected no surface of the whole frame paints the extrude's
    /// words — nor does a hover over its graph box, the box's status
    /// indicator or the toolbar's failed badge — a click on the extrude's name in
    /// that badge selects it, and then the frame paints them exactly
    /// once, in its status at the top of the Properties pane.
    ///
    /// *Breaks if* any second surface (the graph's box, a hover over the
    /// box or a badge, a badge) spells the words, or the status stops
    /// drawing them. An extrude with no distance has no site, so the
    /// hover on a lit site entity is `failure_site.rs`'s row
    /// (`marks::site_said` says where, never what).
    #[test]
    fn a_failure_is_said_once_in_the_whole_frame_and_the_failed_badge_leads_to_it() {
        let mut driven = Driven::with(vec![
            SessionOp::SetSlot {
                node: extrude(),
                slot: SlotId::Distance,
                value: crate::props::SlotValue::Continuous(0.0),
            },
            SessionOp::Select(Selection::Node(placement())),
        ]);
        driven.quiet();
        let rows = driven.app.session.tree_rows();
        let failed = rows
            .iter()
            .find(|row| row.id == extrude())
            .expect("the extrude's row");
        let crate::tree::RowStatus::Failed { failure, .. } = &failed.status else {
            panic!("the premise: no distance fails, got {:?}", failed.status)
        };
        let text = crate::tree::said(&failure.line);
        let name = crate::tree::spelled(&driven.app.session.doc().spoken(extrude()));
        let said = |landed: &[crate::pane::headless::Landed]| {
            landed
                .iter()
                .filter(|landed| landed.text.contains(&text))
                .count()
        };
        let landed = driven.landed();
        assert_eq!(
            said(&landed),
            0,
            "with another node selected, no surface says the extrude's words"
        );
        let badge = landed
            .iter()
            .find(|landed| landed.text.starts_with("failed: ") && landed.text.contains(&name))
            .unwrap_or_else(|| panic!("the failed badge names the extrude"))
            .clone();
        let named = landed
            .iter()
            .find(|landed| landed.text.starts_with(&name))
            .unwrap_or_else(|| panic!("the extrude's box is painted"))
            .clone();
        let glyph = crate::pane::graph::status_glyph(&failed.status)
            .unwrap_or_else(|| panic!("a failed row wears an indicator"));
        let indicator = landed
            .iter()
            .filter(|landed| landed.text == glyph)
            .find(|landed| (landed.rows[0].center().y - named.rows[0].center().y).abs() < 4.0)
            .unwrap_or_else(|| panic!("the extrude's box wears its indicator"))
            .clone();
        for (hovered, at) in [
            ("the box", named.rows[0].center()),
            ("the box's indicator", indicator.rows[0].center()),
            (
                "the failed badge",
                badge.at(&name).expect("the badge names the extrude"),
            ),
        ] {
            let painted = driven.hovered(at);
            assert_eq!(
                painted
                    .iter()
                    .filter(|(painted, _)| painted.contains(&text))
                    .count(),
                0,
                "a hover over {hovered} does not say the words"
            );
        }
        driven.click_at(badge.at(&name).expect("the badge names the extrude"));
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(extrude()),
            "the badge's name selects the node"
        );
        let landed = driven.landed();
        assert_eq!(
            said(&landed),
            1,
            "the selected node's status says its words, and nothing else does"
        );
    }

    /// **Open the inspector's fold whose header starts with `header`.**
    fn unfold(driven: &mut Driven, header: &str) {
        let at = driven
            .quiet()
            .into_iter()
            .find(|(run, _)| run.starts_with(header))
            .map(|(_, rect)| rect.center())
            .unwrap_or_else(|| panic!("a fold headed `{header}…` is drawn"));
        driven.click_at(at);
    }

    /// **A revolve's Properties name the profile it was made from, and a
    /// click on the name selects the profile.**
    ///
    /// *Breaks if* the profile seat is not drawn, is drawn as words, or
    /// its click selects anything but the profile.
    #[test]
    fn a_revolves_properties_name_its_profile_and_a_click_selects_it() {
        let (mut driven, revolve) =
            with_revolve(|revolve| vec![SessionOp::Select(Selection::Node(revolve))]);
        let doc = driven.app.session.doc();
        let [profile] = doc.upstream(revolve)[..] else {
            panic!("a revolve reads one profile")
        };
        let said = crate::tree::node_label(doc, profile, driven.app.session.part_files());
        unfold(&mut driven, "Reads (");
        let painted = driven.quiet();
        driven.click_at(on_line(&painted, "profile:", &said));
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(profile),
            "the click selects the profile"
        );
    }

    /// **A body's Properties list what reads it, and a click on a reader
    /// selects it**: the plate fixture's extrude is read by its world
    /// placement at the source seat.
    ///
    /// *Breaks if* the read-by section is not drawn, the placement is
    /// drawn as words, or its click selects anything else.
    #[test]
    fn a_bodys_read_by_names_its_placement_and_a_click_selects_it() {
        let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        let doc = driven.app.session.doc();
        let said = crate::tree::node_label(doc, placement(), driven.app.session.part_files());
        unfold(&mut driven, "Read by (");
        let painted = driven.quiet();
        assert!(
            painted.iter().any(|(run, _)| run == "read by"),
            "the section is headed: {painted:?}"
        );
        driven.click_at(on_line(&painted, "source of:", &said));
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(placement()),
            "the click selects the placement"
        );
    }

    /// **The plate fixture's placement lists its six values once, in
    /// the Properties, and only while it is selected.**
    ///
    /// *Breaks if* a constraint is drawn while nothing is selected, or
    /// the selected placement's Properties lose a value's row or the
    /// door onto its editor.
    #[test]
    fn the_startup_placements_values_are_properties() {
        let said = |painted: &[(String, egui::Rect)], text: &str| {
            painted.iter().filter(|(run, _)| run == text).count()
        };
        let mut driven = Driven::with(Vec::new());
        let painted = driven.quiet();
        assert_eq!(
            (
                said(&painted, "slide along x value"),
                painted
                    .iter()
                    .filter(|(run, _)| run.starts_with("constraint "))
                    .count(),
            ),
            (0, 0),
            "unselected, nothing lists the values: {painted:?}"
        );
        driven
            .app
            .perform_batch(vec![SessionOp::Select(Selection::Node(placement()))]);
        let painted = driven.quiet();
        assert_eq!(
            (
                said(&painted, "slide along x value"),
                said(&painted, "spin about z value"),
                said(&painted, crate::pane::properties::EDIT_PLACEMENT),
            ),
            (1, 1, 1),
            "selected, each value is one Properties row beside the editor's door: {painted:?}"
        );
    }

    /// **A viewport pick on a placed copy offers its placement's
    /// editor**, as a selection of the placement does: the cap
    /// picked on the startup copy is minted by the extrude, and the
    /// Properties still hold `edit placement`, which opens the editor
    /// with nothing struck.
    ///
    /// *Breaks if* the placement's controls follow the feature that
    /// minted the face rather than the copy the ray met.
    #[test]
    fn a_pick_on_the_copy_offers_its_placement_editor() {
        use crate::pane::properties::EDIT_PLACEMENT;
        let mut driven = Driven::with(Vec::new());
        driven.select(Selection::Face(cap_of(pncad::prelude::CapEnd::End)));
        let painted = driven.quiet();
        assert_eq!(
            painted
                .iter()
                .filter(|(run, _)| run == EDIT_PLACEMENT)
                .count(),
            1,
            "the pick on the copy offers its placement's editor: {painted:?}"
        );
        driven.click(EDIT_PLACEMENT);
        let editor = driven
            .app
            .tools
            .placement()
            .expect("`edit placement` opens the placement editor");
        assert!(
            editor.rows().iter().all(|row| !row.struck()),
            "the editor opens as the placement stands: {:?}",
            editor.rows()
        );
    }

    /// **Two blocks side by side, the right one's copy mated twice to
    /// the left's**, with mates that fix no equation twice: its bottom's
    /// normal along the left's (a direction mate), then a point of it on
    /// a point of the left (a point mate), each through
    /// [`crate::test_support::mated`], on an inline session drawn by the
    /// whole app. Answers the app, a pick on the right copy's top cap
    /// and the copy's two mates, in the order they were added.
    fn twice_mated() -> (Driven, Selection, [pncad::document::MateRef; 2]) {
        use crate::test_support::{CLEARANCE_SIDE, STEP_GAP, mated, two_blocks_apart};
        use editor_core::test_support::{axes_at, frame_on, plane_on};
        use pncad::document::pose::{PoseRole, RoleRead};
        use pncad::document::{Mate, MateSense, Operand, Sensed};
        let tol = pncad::tolerance::witness();
        let (doc, [_, block], [left, copy]) = two_blocks_apart(tol);
        let x = CLEARANCE_SIDE + STEP_GAP;
        let down = [0.0, 0.0, -1.0];
        let normal = |plane: RoleRead<Operand>| RoleRead::through(plane.read, PoseRole::Normal);
        let aligned = Mate::<pncad::document::Formula> {
            on: normal(plane_on(&doc, block, [x, 0.0, 0.0], down, tol)),
            to: normal(plane_on(&doc, left, [0.0, 0.0, 0.0], down, tol)),
            sensed: Some(Sensed::new(MateSense::Same)),
        };
        let (doc, first) = mated(&doc, copy, aligned, Vec::new(), tol);
        let point = |doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
                     body: RecipeNodeId,
                     at: [f64; 3]| {
            let frame = frame_on(
                doc,
                &Operand::from(body),
                &axes_at(at, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
                tol,
            );
            RoleRead::through(frame, PoseRole::Origin)
        };
        let met = Mate::<pncad::document::Formula> {
            on: point(&doc, block, [x, 0.0, 0.0]),
            to: point(&doc, left, [CLEARANCE_SIDE, 0.0, 0.0]),
            sensed: None,
        };
        let (doc, second) = mated(&doc, copy, met, Vec::new(), tol);
        let mut session = crate::session::DocSession::inline(doc, tol);
        session.pump();
        let pick = Selection::Face(crate::session::FaceSelection {
            name: pncad::prelude::StableName {
                kind: pncad::prelude::EntityKind::Face,
                node: block,
                path: vec![pncad::prelude::RoleSeg::Cap(pncad::prelude::CapEnd::End)],
            },
            node: copy,
            body: 0,
        });
        let driven = Driven::with_seams(Vec::new(), |app| app.session = session);
        (driven, pick, [first, second])
    }

    /// **Two tubes mated coaxial and butted, by an axis mate and then a
    /// plane mate, are offered the one frame mate that says both, and
    /// its button stands them so in one undo step**: picks and buttons
    /// alone, through the real panel. The second mate is refused as
    /// overconstrained and the button arrives under the refusal; clicked,
    /// the refusal goes, the placement holds one frame mate, the tube
    /// stands on the target's end about the target's axis, and one undo
    /// gives the axis mate back.
    ///
    /// *Breaks if* the panel draws no offer (the button is not found),
    /// the offer strikes a row without writing the frame or writes it
    /// without striking both (the kinds), it lands as two edits (the
    /// history), or the frame is read off other picks (the pose).
    #[test]
    fn two_tubes_refused_an_axis_and_a_plane_are_offered_one_frame_mate() {
        use crate::placement::PlacementEditor;
        use crate::session::{EdgeSelection, FaceSelection};
        use crate::test_support::{MATING_AT, MATING_HEIGHT, tube_section, two_mating_bodies};
        use pncad::document::VarKind;
        use pncad::geom_core::Point3;
        use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
        const BUTTON: &str = "replace mates 1 and 2 with one frame mate";
        let tol = pncad::tolerance::witness();
        let (doc, bodies, copies) = two_mating_bodies([&tube_section, &tube_section], tol);
        let mut session = crate::session::DocSession::inline(doc, tol);
        session.pump();
        let end = |at: usize, end| {
            Selection::Face(FaceSelection {
                name: StableName {
                    kind: EntityKind::Face,
                    node: bodies[at],
                    path: vec![RoleSeg::Cap(end)],
                },
                node: copies[at],
                body: 0,
            })
        };
        let rim = |at: usize| {
            let (_, ev) = session.landed_pair().expect("landed");
            let name = pncad::select::all_edges(ev, bodies[at])
                .into_iter()
                .find(|name| {
                    pncad::select::edge_carrier_kind(ev, bodies[at], name)
                        .is_ok_and(|kind| kind == pncad::select::CurveKind::Circle)
                })
                .expect("a rim");
            Selection::Edge(EdgeSelection {
                name,
                node: copies[at],
                body: 0,
            })
        };
        let (rims, copy_end, target_end) = (
            vec![rim(1), rim(0)],
            end(1, CapEnd::Start),
            end(0, CapEnd::End),
        );
        let mut driven = Driven::with_seams(Vec::new(), |app| app.session = session);
        let kinds = |driven: &Driven| -> Vec<VarKind> {
            PlacementEditor::edit(driven.app.session.committed_doc(), copies[1])
                .expect("a placement")
                .rows()
                .iter()
                .map(crate::placement::MateRow::kind)
                .collect()
        };
        driven.app.tools.open(crate::tools::ToolKind::Place);
        driven.select(copy_end.clone());
        driven.click("add a mate");
        driven.click("axis");
        driven.click_through(rims);
        assert_eq!(kinds(&driven), [VarKind::Axis], "the axis mate lands");
        assert!(
            driven.each(BUTTON).is_empty(),
            "one mate is offered nothing"
        );
        let states = driven.app.session.history().len();

        driven.click("add a mate");
        let plane = driven.each("plane")[1];
        driven.click_at(plane);
        driven.click_through(vec![copy_end, target_end]);
        assert!(
            driven
                .quiet()
                .iter()
                .any(|(run, _)| run.contains("already fix")),
            "premise: the plane mate is refused over the axis mate"
        );
        assert_eq!(
            kinds(&driven),
            [VarKind::Axis],
            "and is not in the document"
        );

        driven.click(BUTTON);
        assert!(
            driven.each(BUTTON).is_empty(),
            "the offer went with the refusal"
        );
        assert_eq!(kinds(&driven), [VarKind::Frame], "one frame mate alone");
        assert_eq!(
            driven.app.session.history().len(),
            states + 1,
            "one undo step"
        );
        let (doc, ev) = driven.app.session.landed_pair().expect("landed");
        let at = pncad::document::SolvedPoses::of(doc, ev)
            .relative_map(copies[1])
            .expect("the copy stands");
        for (height, stands) in [
            (0.0, MATING_HEIGHT[0]),
            (MATING_HEIGHT[1], MATING_HEIGHT[0] + MATING_HEIGHT[1]),
        ] {
            let found = at.transform_point(Point3::new(MATING_AT[1], 0.0, height));
            let off = (found - Point3::new(0.0, 0.0, stands)).norm();
            assert!(off < 1e-9, "coaxial and butted: {found:?}, not at {stands}");
        }
        driven.perform(SessionOp::Undo);
        assert_eq!(kinds(&driven), [VarKind::Axis], "one undo gives it back");
    }

    /// Reviewer (9796): the tubes scene with the pair refused and the
    /// offer drawn, the target a pattern's member where `member`.
    /// Answers the app and where the pattern's copy is mated.
    fn rv_refused_tubes(member: bool) -> (Driven, RecipeNodeId) {
        use crate::session::{EdgeSelection, FaceSelection};
        use crate::test_support::{row_of_copies, tube_section, two_mating_bodies};
        use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
        let tol = pncad::tolerance::witness();
        let (doc, bodies, copies) = two_mating_bodies([&tube_section, &tube_section], tol);
        let (doc, target, at) = if member {
            let axis = (pncad::document::TargetAxis::Y, 0.1);
            let (doc, row) = row_of_copies(&doc, copies[0], 3, axis, tol);
            (doc, row, 2)
        } else {
            (doc, copies[0], 0)
        };
        let mut session = crate::session::DocSession::inline(doc, tol);
        session.pump();
        let circle = |ev: &pncad::document::Evaluation<f64>, node, name: &StableName| {
            pncad::select::edge_carrier_kind(ev, node, name)
                .is_ok_and(|kind| kind == pncad::select::CurveKind::Circle)
        };
        let (_, ev) = session.landed_pair().expect("landed");
        let in_member = |name: &StableName| {
            !member
                || pncad::select::member_entity(ev, target, name).is_some_and(|(m, _)| m == [at])
        };
        let from = if member { target } else { bodies[0] };
        let own = |name: &StableName| {
            if member {
                pncad::select::member_entity(ev, target, name).map(|(_, own)| own)
            } else {
                Some(name.clone())
            }
        };
        let to_rim = pncad::select::all_edges(ev, from)
            .into_iter()
            .find(|name| in_member(name) && circle(ev, from, name))
            .expect("a rim");
        let to_end = pncad::select::all_faces(ev, from)
            .into_iter()
            .find(|name| {
                in_member(name)
                    && own(name).is_some_and(|n| matches!(n.path[..], [RoleSeg::Cap(CapEnd::End)]))
            })
            .expect("an end");
        let on_rim = pncad::select::all_edges(ev, bodies[1])
            .into_iter()
            .find(|name| circle(ev, bodies[1], name))
            .expect("a rim");
        let edge = |name, node, body| Selection::Edge(EdgeSelection { name, node, body });
        let face = |name, node, body| Selection::Face(FaceSelection { name, node, body });
        let on_end = face(
            StableName {
                kind: EntityKind::Face,
                node: bodies[1],
                path: vec![RoleSeg::Cap(CapEnd::Start)],
            },
            copies[1],
            0,
        );
        let rims = vec![edge(on_rim, copies[1], 0), edge(to_rim, target, at)];
        let ends = vec![on_end.clone(), face(to_end, target, at)];
        let mut driven = Driven::with_seams(Vec::new(), |app| app.session = session);
        driven.app.tools.open(crate::tools::ToolKind::Place);
        driven.select(on_end);
        driven.click("add a mate");
        driven.click("axis");
        driven.click_through(rims);
        driven.click("add a mate");
        let plane = driven.each("plane")[1];
        driven.click_at(plane);
        driven.click_through(ends);
        (driven, copies[1])
    }

    const RV_BUTTON: &str = "replace mates 1 and 2 with one frame mate";

    /// The runs under the Properties pane's editor, top to bottom.
    fn rv_said(painted: &[(String, egui::Rect)]) -> Vec<String> {
        painted
            .iter()
            .map(|(run, rect)| format!("{:>6.1} {:>6.1}  {run}", rect.left(), rect.top()))
            .collect()
    }

    /// **The button is drawn only where one press lands**: on a
    /// pattern's member the offer is pressed, and the placement holds
    /// one frame mate.
    #[test]
    fn rv_an_offer_on_a_pattern_member_lands_when_pressed() {
        use pncad::document::VarKind;
        let (mut driven, copy) = rv_refused_tubes(true);
        let drawn = !driven.each(RV_BUTTON).is_empty();
        eprintln!("drawn: {drawn}");
        if !drawn {
            return;
        }
        let states = driven.app.session.history().len();
        driven.click(RV_BUTTON);
        let painted = driven.quiet();
        for line in rv_said(&painted) {
            eprintln!("{line}");
        }
        let kinds: Vec<VarKind> =
            crate::placement::PlacementEditor::edit(driven.app.session.committed_doc(), copy)
                .expect("a placement")
                .rows()
                .iter()
                .map(crate::placement::MateRow::kind)
                .collect();
        let tool = driven.app.tools.placement().expect("open");
        eprintln!(
            "document {kinds:?}, history +{}, draft rows {:?}, pending {:?}",
            driven.app.session.history().len() - states,
            tool.rows()
                .iter()
                .map(|row| (row.kind(), row.struck()))
                .collect::<Vec<_>>(),
            tool.pending()
        );
        assert_eq!(kinds, [VarKind::Frame], "one press lands");
    }

    /// **A press that does not land says why, and is not tried again
    /// every frame**: the pattern's member, pressed.
    #[test]
    fn rv_a_press_refused_where_it_lands_says_why_and_stops() {
        let (mut driven, _) = rv_refused_tubes(true);
        if driven.each(RV_BUTTON).is_empty() {
            return;
        }
        driven.click(RV_BUTTON);
        let mut frames = Vec::new();
        for _ in 0..6 {
            let at = std::time::Instant::now();
            let painted = driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
            let said: Vec<String> = painted
                .iter()
                .map(|(run, _)| run.clone())
                .filter(|run| run.contains("refused") || run.contains("pending:"))
                .collect();
            let tool = driven.app.tools.placement().expect("open");
            eprintln!(
                "frame {:?}: landing {}, pending {}, notices {}, said {said:?}",
                at.elapsed(),
                tool.landing().is_some(),
                tool.pending().is_some(),
                driven.app.notices.len(),
            );
            frames.push(tool.landing().is_some());
        }
        let _ = driven.quiet();
        let tool = driven.app.tools.placement().expect("open");
        assert!(tool.pending().is_some(), "the draft says it is held");
        assert!(!frames[5], "and is not landing for ever: {frames:?}");
    }

    /// **The button leaves and comes back under a drag, and the control
    /// under it stays where the pointer rests on it.**
    #[test]
    fn rv_the_offer_leaving_moves_nothing_under_a_resting_pointer() {
        let (mut driven, _) = rv_refused_tubes(false);
        let at = Driven::only(&driven.quiet(), crate::widgets::CANCEL);
        driven.hovered(at);
        let before = Driven::only(&driven.hovered(at), crate::widgets::CANCEL);
        let doc = driven.app.session.committed_doc();
        let node = driven
            .app
            .session
            .tree_rows()
            .iter()
            .map(|row| row.id)
            .find(|&n| matches!(doc.node(n), Some(pncad::document::Node::Extrude { .. })))
            .expect("an extrude");
        let slot = SlotId::Distance;
        let mut drawn = Vec::new();
        for op in [
            SessionOp::BeginGesture { node, slot },
            SessionOp::PreviewGesture {
                node,
                slot,
                value: 0.021,
            },
            SessionOp::PreviewGesture {
                node,
                slot,
                value: 0.022,
            },
            SessionOp::CommitGesture { node, slot },
        ] {
            driven.app.perform_batch(vec![op]);
            for _ in 0..3 {
                let painted = driven.frame(vec![egui::Event::PointerMoved(at)]);
                let button = painted.iter().any(|(run, _)| run == RV_BUTTON);
                drawn.push(button);
                let now = Driven::only(&painted, crate::widgets::CANCEL);
                assert!(
                    (now - before).length() < 0.5,
                    "{before:?} then {now:?}, {drawn:?}"
                );
            }
            driven.settled(quiescent, Some(at));
            let painted = driven.hovered(at);
            drawn.push(painted.iter().any(|(run, _)| run == RV_BUTTON));
            let now = Driven::only(&painted, crate::widgets::CANCEL);
            assert!(
                (now - before).length() < 0.5,
                "settled: {before:?} then {now:?}"
            );
        }
        eprintln!("drawn {drawn:?}");
        assert!(drawn.contains(&false), "premise: the button left");
    }

    /// **What is under the pointer after the offer is pressed**: nothing
    /// a second click would press.
    #[test]
    fn rv_the_press_leaves_no_control_under_the_pointer() {
        let (mut driven, _) = rv_refused_tubes(false);
        let at = Driven::only(&driven.quiet(), RV_BUTTON);
        driven.hovered(at);
        let before = driven.hovered(at);
        driven.click_at(at);
        for step in 0..4 {
            driven.settled(quiescent, Some(at));
            let painted = driven.hovered(at);
            let under: Vec<_> = painted
                .iter()
                .filter(|(_, rect)| rect.expand2(egui::vec2(4.0, 3.0)).contains(at))
                .map(|(run, _)| run.clone())
                .collect();
            eprintln!("after {step}: under the pointer {under:?}");
            assert!(
                !under.iter().any(|run| run == crate::widgets::CANCEL
                    || run == "discard"
                    || run == "add a mate"),
                "{under:?}, before: {:#?}",
                rv_said(&before)
            );
        }
        // A second click, as a double click's.
        driven.click_at(at);
        assert!(
            driven.app.tools.placement().is_some(),
            "a second click there closes the editor"
        );
    }

    /// **A mate's `remove` opens the placement editor with that mate,
    /// and only that one, struck out**, reached through the real click
    /// on a viewport pick of the copy, whose Properties list each mate
    /// with its button.
    ///
    /// *Breaks if* `remove` opens the editor as the placement stands
    /// (`PlacementEditor::edit` for `PlacementEditor::edit_striking`), strikes
    /// another mate than the one beside its button, or a pick on the
    /// copy lists no mate. The strike lands in the click's frames, so the
    /// mate left unstruck is the other one.
    #[test]
    fn a_mates_remove_opens_the_editor_with_that_mate_struck() {
        use crate::pane::properties::REMOVE_CONSTRAINT;
        for nth in 0..2 {
            let (mut driven, pick, mates) = twice_mated();
            driven.select(pick);
            let painted = driven.quiet();
            let listed = painted
                .iter()
                .filter(|(run, _)| run.starts_with("constraint ") && run.ends_with(": mate"))
                .count();
            let buttons = driven.each(REMOVE_CONSTRAINT);
            assert_eq!(
                (listed, buttons.len()),
                (2, 2),
                "the pick on the copy lists its two mates, each with its `remove`: {painted:?}"
            );
            driven.click_at(buttons[nth]);
            let editor = driven
                .app
                .tools
                .placement()
                .expect("`remove` opens the placement editor");
            // The strike is offered live: struck while it lands, gone
            // once landed. Either way the other mate is the one left.
            let live: Vec<_> = editor
                .rows()
                .iter()
                .filter(|row| !row.struck())
                .map(|row| row.loaded())
                .collect();
            assert_eq!(
                live,
                [Some(mates[1 - nth].id)],
                "remove button {nth} strikes its own mate and no other"
            );
        }
    }

    /// **The placement editor's "copy of" names the body it copies, and
    /// a click on it selects the body.**
    ///
    /// *Breaks if* the row draws the body as words, or its click selects
    /// anything but the body.
    #[test]
    fn the_placement_editors_copy_of_links_the_body() {
        use crate::pane::properties::EDIT_PLACEMENT;
        let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(placement()))]);
        driven.quiet();
        driven.click(EDIT_PLACEMENT);
        let doc = driven.app.session.doc();
        let said = crate::tree::node_label(doc, extrude(), driven.app.session.part_files());
        let painted = driven.quiet();
        driven.click_at(on_line(&painted, "copy of:", &said));
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(extrude()),
            "the click selects the body copied"
        );
    }

    /// **The Controls button opens a guide whose rows are exactly the
    /// bindings of the session's input map, and closes it again.** The
    /// map installed is one no preset registers, so a window that
    /// worded its own bindings would not show them; and everything
    /// the opened window paints is accounted for, so a row written
    /// beside the table is red too.
    #[test]
    fn the_controls_button_shows_exactly_the_bindings_of_the_sessions_input_map() {
        use crate::app::CONTROLS;
        use crate::input::{Binding, Held, InputMap, Navigation, PointerButton};
        let mut driven = Driven::with(Vec::new());
        driven.app.input = InputMap {
            bindings: &[
                Binding::Drag {
                    button: PointerButton::Secondary,
                    held: Held {
                        shift: true,
                        alt: true,
                    },
                    moves: Navigation::Orbit,
                },
                Binding::Drag {
                    button: PointerButton::Primary,
                    held: Held::NONE,
                    moves: Navigation::Pan,
                },
                Binding::Pinch,
                Binding::Click {
                    button: PointerButton::Middle,
                },
            ],
            ..InputMap::DEFAULT
        };
        // The window's title, then each row's gesture and its action.
        let guide: Vec<String> = std::iter::once(CONTROLS.to_owned())
            .chain(
                driven
                    .app
                    .input
                    .bindings
                    .iter()
                    .flat_map(|binding| [binding.gesture(), binding.action().to_owned()]),
            )
            .collect();
        let before = driven.quiet();
        // What a frame paints that the closed app did not, in reading
        // order: down the lines, and along each.
        let added = |painted: &[(String, egui::Rect)]| -> Vec<String> {
            let mut new: Vec<&(String, egui::Rect)> =
                painted.iter().filter(|run| !before.contains(run)).collect();
            new.sort_by(|(_, a), (_, b)| {
                a.center()
                    .y
                    .total_cmp(&b.center().y)
                    .then(a.left().total_cmp(&b.left()))
            });
            new.into_iter().map(|(run, _)| run.clone()).collect()
        };
        driven.click(CONTROLS);
        let open = driven.quiet();
        assert_eq!(added(&open), guide, "the opened window, whole: {open:?}");
        // The button and the window's title both read `Controls`;
        // the button was there first.
        let button = before
            .iter()
            .find(|(run, _)| run == CONTROLS)
            .expect("the button")
            .1;
        driven.frame(vec![egui::Event::PointerMoved(button.center())]);
        driven.frame(
            [true, false]
                .map(|pressed| egui::Event::PointerButton {
                    pos: button.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                })
                .to_vec(),
        );
        let closed = driven.quiet();
        assert_eq!(
            added(&closed),
            Vec::<String>::new(),
            "the button closes it: {closed:?}"
        );
    }

    /// **An offer an earlier op of its frame outran is dropped, said**
    /// (the batch rule, `ViewerApp::perform_batch`). The unused revolve's
    /// product door is taken in the frame an undo is queued in: the undo
    /// moves the document first, so the offer, read off the document
    /// before it, is not performed, and the line says so. Taken alone, in
    /// a frame nothing else moves the document in, it is performed.
    ///
    /// Red if an offer runs over a document it was not read off, or is
    /// dropped silently, or a frame with no other edit drops it.
    #[test]
    fn an_offer_an_earlier_op_of_its_frame_outran_is_dropped_and_said() {
        let (mut driven, revolve) = with_revolve(|_| vec![SessionOp::Select(Selection::None)]);
        let add = SessionOp::AddToProduct {
            node: revolve,
            body: None,
        };
        let before = product_of(&driven);
        let steps = driven.app.session.history().len();
        driven.app.offered.push(add.clone());
        driven.app.perform_batch(vec![SessionOp::Undo]);
        assert_eq!(
            driven.app.session.history().len(),
            steps,
            "the undo stepped, and nothing was committed after it"
        );
        let said = driven.app.status.as_ref().map(|m| m.text().to_owned());
        assert!(
            said.as_deref()
                .is_some_and(|said| said.contains(OFFER_OUTRUN)),
            "the dropped offer is said: {said:?}"
        );
        driven.app.perform_batch(vec![SessionOp::Redo]);
        driven.quiet();
        assert_eq!(product_of(&driven), before, "the product as it was");
        driven.app.offered.push(add);
        driven.app.perform_batch(Vec::new());
        assert_ne!(
            product_of(&driven),
            before,
            "alone in its frame, the offer is taken"
        );
    }

    /// **"Add to the product" is offered on a selected drawn body, and
    /// as the `unused` finding's recourse.** A fresh revolve lands
    /// unplaced and nothing reads it, so the checks report it unused
    /// with the door as its action; selecting it offers the door in the
    /// Properties pane. Either click places it into the world by the
    /// identity bundle and adds that copy, as one action.
    #[test]
    fn the_product_door_is_offered_on_a_selected_body_and_as_the_unused_findings_recourse() {
        use crate::pane::properties::ADD_TO_THE_PRODUCT;
        let (mut driven, revolve) = with_revolve(|_| vec![SessionOp::Select(Selection::None)]);
        let before = product_of(&driven);
        // The unused finding's row, in the Checks window.
        driven.app.checks_shown = true;
        let rows = crate::frame::check_rows(
            driven.app.session.checks().expect("the landing checked"),
            driven.app.session.landed_pair().expect("landed").0,
            driven.app.session.current(),
        );
        assert!(
            rows.iter()
                .any(|row| row.offers.iter().any(|offer| matches!(
                    offer,
                    crate::recourse::Offer::Commit(commit)
                        if commit.op == SessionOp::AddToProduct { node: revolve, body: None }
                ))),
            "the revolve's unused finding offers the door"
        );
        let painted = driven.quiet();
        assert_eq!(
            painted
                .iter()
                .filter(|(run, _)| run == ADD_TO_THE_PRODUCT)
                .count(),
            1,
            "one door, on the one unused body: {painted:?}"
        );
        driven.click(ADD_TO_THE_PRODUCT);
        driven.quiet();
        let doc = driven.app.session.committed_doc();
        let [copy] = doc.placements_of(revolve)[..] else {
            panic!("the door places the revolve into the world once")
        };
        assert_eq!(doc.node_space(copy), Some(pncad::document::VarId::WORLD));
        let added = doc.outputs(copy);
        assert_eq!(
            product_of(&driven),
            before.iter().copied().chain(added).collect::<Vec<_>>(),
            "the copy joins what the product read"
        );
        driven.perform(SessionOp::Undo);
        assert_eq!(product_of(&driven), before, "one undo takes it back");

        // Selecting the revolve offers the door in the pane.
        driven.app.checks_shown = false;
        driven.select(Selection::Node(revolve));
        driven.click(ADD_TO_THE_PRODUCT);
        driven.quiet();
        assert_eq!(
            driven
                .app
                .session
                .committed_doc()
                .placements_of(revolve)
                .len(),
            1,
            "the pane's door placed the revolve"
        );
        assert_eq!(product_of(&driven).len(), before.len() + 1);
    }

    /// **An instance from the part chooser takes the label its field
    /// holds**: the chooser proposes `InstantiatePart N` above its
    /// listing, a text typed over the proposal is kept in the field, and
    /// a pick inserts the instance with that label, spending the draft.
    #[test]
    fn the_part_chooser_labels_the_instance_it_inserts() {
        use crate::pane::create::{ADD_PART, INSTANCE_NOUN};
        let tol = pncad::tolerance::witness();
        let (dir, _, part_file) = part_workspace("part chooser label", tol);
        let part_name = part_file
            .file_name()
            .expect("a stored part has a file name")
            .to_string_lossy()
            .into_owned();
        let mut driven = Driven::with(vec![SessionOp::Save(dir.join("assembly.pncad"))]);
        driven.settle();
        driven.click(crate::pane::create::ASSEMBLE_PARTS);
        driven.click(ADD_PART);

        let painted = driven.frame(Vec::new());
        let proposal = Driven::only(&painted, &format!("{INSTANCE_NOUN} 1"));
        let label_at = Driven::only(&painted, "label");
        let part_at = Driven::only(&painted, &part_name);
        assert!(
            label_at.y < part_at.y,
            "the label row stands above the listing: {painted:?}"
        );

        // Typed over the proposal: focus the field, select it all,
        // type.
        let press = |pressed| egui::Event::PointerButton {
            pos: proposal,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        driven.frame(vec![egui::Event::PointerMoved(proposal)]);
        driven.frame(vec![press(true), press(false)]);
        driven.frame(vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }]);
        driven.frame(vec![egui::Event::Text("left post".to_owned())]);
        assert_eq!(
            driven
                .app
                .drafts
                .creation_labels
                .get(INSTANCE_NOUN)
                .map(String::as_str),
            Some("left post"),
            "the field keeps what was typed"
        );

        // The part's own `add`, on the row its file name is on.
        let painted = driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let part_at = Driven::only(&painted, &part_name);
        let add = painted
            .iter()
            .filter(|(run, rect)| run == "add" && (rect.center().y - part_at.y).abs() < 1.0)
            .map(|(_, rect)| rect.center())
            .next()
            .unwrap_or_else(|| panic!("the part's row has an add button: {painted:?}"));
        let press = |pressed| egui::Event::PointerButton {
            pos: add,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        driven.frame(vec![egui::Event::PointerMoved(add)]);
        driven.frame(vec![press(true), press(false)]);
        driven.quiet();

        let doc = driven.app.session.doc();
        let instances: Vec<_> = doc
            .ids()
            .iter()
            .filter(|id| {
                doc.node(**id)
                    .is_some_and(|node| pncad::document::node_kind_noun(node) == INSTANCE_NOUN)
            })
            .map(|id| doc.label(*id).map(|label| label.as_str().to_owned()))
            .collect();
        assert_eq!(
            instances,
            [Some("left post".to_owned())],
            "one instance, labelled as typed"
        );
        assert!(
            driven.app.part_chooser.is_none(),
            "the pick closes the chooser"
        );
        assert_eq!(
            driven.app.drafts.creation_labels.get(INSTANCE_NOUN),
            None,
            "the landed instance spends the draft"
        );
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// **The part chooser lists the session's read of the document it is
    /// drawn over**, across a swap with the chooser open: an assembly
    /// beside a part, then File > New, then Open of the part. Red if after
    /// New any entry stays live (its door answers `NoDocumentDirectory`),
    /// if after Open the opened part's own entry is live (its door answers
    /// `SelfInstance`), or if the listing is not the part's folder.
    #[test]
    fn the_part_chooser_follows_the_document_across_new_and_open() {
        use crate::pane::create::{ADD_PART, ASSEMBLE_PARTS};
        use crate::session::Refusal;
        let tol = pncad::tolerance::witness();
        let (dir, part, part_file) = part_workspace("part chooser swap", tol);
        let mut driven = Driven::with(vec![SessionOp::Save(dir.join("assembly.pncad"))]);
        driven.settle();
        let assembly = driven.app.session.committed_doc().id();
        driven.click(ASSEMBLE_PARTS);
        driven.click(ADD_PART);
        let live = |driven: &Driven| -> Vec<pncad::document::DocumentId> {
            let chooser = driven
                .app
                .part_chooser
                .as_ref()
                .expect("the chooser stays open");
            chooser
                .offered()
                .expect("the folder reads")
                .iter()
                .filter(|entry| entry.refusal().is_none())
                .map(|entry| entry.id)
                .collect()
        };
        assert_eq!(live(&driven), [part.id()], "the part, beside the assembly");

        driven.app.perform_batch(vec![SessionOp::NewDocument {
            name: "fresh".to_owned(),
        }]);
        driven.quiet();
        let chooser = driven
            .app
            .part_chooser
            .as_ref()
            .expect("the chooser stays open");
        assert!(chooser.dir().is_none(), "a new document has no folder");
        assert!(
            matches!(chooser.offered(), Err(Refusal::NoDocumentDirectory)),
            "after New, nothing is on offer: {:?}",
            chooser.offered()
        );

        driven.app.perform_batch(vec![SessionOp::Open(part_file)]);
        driven.quiet();
        let chooser = driven
            .app
            .part_chooser
            .as_ref()
            .expect("the chooser stays open");
        assert_eq!(chooser.dir(), Some(dir.as_path()), "the part's folder");
        let own = chooser
            .offered()
            .expect("the folder reads")
            .into_iter()
            .find(|entry| entry.id == part.id())
            .expect("the opened part is listed");
        assert!(
            matches!(own.refusal(), Some(Refusal::SelfInstance { id }) if id == part.id()),
            "the opened part's own entry refuses: {own:?}"
        );
        assert_eq!(live(&driven), [assembly], "the assembly is on offer to it");
        std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    }

    /// A cap of the startup extrude, as a face pick on its drawn copy:
    /// the extrude's cap, which the copy carries as it is, on the
    /// placement.
    fn cap_of(end: pncad::prelude::CapEnd) -> crate::session::FaceSelection {
        crate::session::FaceSelection {
            name: pncad::prelude::StableName {
                kind: pncad::prelude::EntityKind::Face,
                node: extrude(),
                path: vec![pncad::prelude::RoleSeg::Cap(end)],
            },
            node: placement(),
            body: 0,
        }
    }

    /// **`selections` as the viewport's clicks deliver them**: fed to
    /// the open tool (`Tools::feed`, none declined), then performed as
    /// the frame's batch.
    fn clicked(app: &mut ViewerApp, selections: Vec<Selection>) {
        let ops: Vec<SessionOp> = selections.into_iter().map(SessionOp::Select).collect();
        let declined = app.tools.feed(
            app.session.doc(),
            app.picks.index_or_why(app.fit.as_ref()),
            &ops,
        );
        assert!(declined.is_empty(), "{declined:?}");
        app.perform_batch(ops);
    }

    impl Driven {
        /// The index the picture on screen was drawn from — the one
        /// the viewport marks against (`pane::viewport::drawn_index`).
        fn on_screen(&self) -> &crate::pickindex::PickIndex {
            crate::pane::viewport::drawn_index(self.app.picks.index(), self.app.scene_key.clone())
                .expect("the settled app draws from an index")
        }

        /// **What the viewport marks, over this app's own state**:
        /// `pane::viewport::frame_marks`, the one door the frame draws
        /// its marks from, handed what the frame hands it — but the
        /// profile editor's preview, which the frame takes as it draws.
        fn marks(&self) -> crate::pane::viewport::Composed {
            crate::pane::viewport::frame_marks(
                Some(self.on_screen()),
                &self.app.display_view(),
                &self.app.session,
                &self.app.tools,
                &self.app.drafts,
                self.app.profile_drawn.create,
                self.app.row_hovered,
            )
        }

        /// The held faces' ids the viewport marks.
        fn held(&self) -> [u32; crate::marks::HELD_FACES] {
            self.marks().highlight().held
        }

        /// The patch `face` names, which a mark of it must light.
        fn patch_of(&self, face: &crate::session::FaceSelection) -> u32 {
            let ids = self.on_screen().ids_of_target(face);
            assert_eq!(ids.len(), 1, "{face:?} is drawn once");
            ids[0]
        }

        /// Deliver `selections` as clicks ([`clicked`]), then settle.
        fn click_through(&mut self, selections: Vec<Selection>) {
            clicked(&mut self.app, selections);
            self.quiet();
        }

        /// One click's selection, delivered and settled.
        fn select(&mut self, selection: Selection) {
            self.click_through(vec![selection]);
        }

        /// Perform `op`, then settle.
        fn perform(&mut self, op: SessionOp) {
            self.app.perform_batch(vec![op]);
            self.quiet();
        }

        /// The profile-on-a-face form, opened, with the startup extrude's
        /// top cap latched as the face its profile is drawn on, by the
        /// latch's own button, and the selection then cleared.
        fn holding_the_top_cap() -> (Self, crate::session::FaceSelection) {
            let mut driven = Self::with(Vec::new());
            driven.settle();
            let top = driven.hold_the_top_cap();
            (driven, top)
        }

        /// [`Self::holding_the_top_cap`], over a boss drawn on the
        /// plate's own top cap and extruded first ([`Self::boss_on`]):
        /// what a combine then fuses onto the plate. Answers the boss.
        fn holding_the_top_cap_by_a_boss() -> (Self, crate::session::FaceSelection, RecipeNodeId) {
            let mut driven = Self::with(Vec::new());
            driven.settle();
            let boss = driven.boss_on(&crate::session::FaceSelection {
                node: extrude(),
                ..cap_of(pncad::prelude::CapEnd::End)
            });
            let top = driven.hold_the_top_cap();
            (driven, top, boss)
        }

        /// The profile-on-a-face form opened, and the top cap latched by
        /// its button; the selection then cleared.
        fn hold_the_top_cap(&mut self) -> crate::session::FaceSelection {
            self.app.drafts.on_face_open = true;
            let top = cap_of(pncad::prelude::CapEnd::End);
            self.latch_plane(Selection::Face(top.clone()));
            assert_eq!(
                self.app
                    .drafts
                    .on_face
                    .as_ref()
                    .map(crate::tree::HeldPick::face),
                Some(&top),
                "the button latched it"
            );
            self.select(Selection::None);
            top
        }

        /// `face` picked, and taken by the plane latch's button.
        fn latch_plane(&mut self, face: Selection) {
            self.select(face);
            let latches = self.each(crate::pane::create::USE_THE_PICKED_FACE);
            self.click_at(latches[0]);
            self.quiet();
        }

        /// **A 2 mm square drawn on `face` and extruded 1 mm**, each
        /// step its own op, then landed: the profile on the face's chart
        /// ([`SessionOp::DrawOnFace`]), then its extrude. Answers the
        /// extrude.
        fn boss_on(&mut self, face: &crate::session::FaceSelection) -> RecipeNodeId {
            self.app.perform_batch(vec![draw_op(face)]);
            let profile = self.the_one(|node| {
                matches!(node, pncad::document::Node::Profile(program) if program.on.is_some())
            });
            self.perform(SessionOp::AddExtrude {
                profile,
                distance: crate::test_support::len(0.001),
            });
            let drawn = self.app.session.committed_doc().output(profile, 0);
            self.the_one(|node| {
                matches!(node, pncad::document::Node::Extrude { profile: read, .. }
                    if Some(*read) == drawn)
            })
        }

        /// **The plate and `boss` combined, and the re-point the union
        /// offers accepted** (Ev, PR 6353): the takeover a held pick on
        /// the plate's copy follows. Answers the union. Nothing is
        /// landed between the two, nor after: `land` pumps.
        fn combine_and_repoint(&mut self, boss: RecipeNodeId, land: bool) -> RecipeNodeId {
            self.app.perform_batch(vec![SessionOp::AddBoolean {
                spec: crate::session::BooleanSpec::Union(vec![extrude().into(), boss.into()]),
            }]);
            let union = self.the_one(|node| matches!(node, pncad::document::Node::Union { .. }));
            self.repoint_onto(union, land);
            union
        }

        /// The one node of the kind `is` names — the body the row's
        /// creation made, which the row re-points onto.
        fn the_one(
            &self,
            is: impl Fn(&pncad::document::Node<pncad::document::ProfileProgram>) -> bool,
        ) -> RecipeNodeId {
            let doc = self.app.session.committed_doc();
            let found: Vec<RecipeNodeId> = doc
                .ids()
                .into_iter()
                .filter(|&id| doc.node(id).is_some_and(&is))
                .collect();
            match found[..] {
                [one] => one,
                _ => panic!("one node of the kind the row names: {found:?}"),
            }
        }

        /// The re-point `onto` offers, accepted; `land` pumps.
        fn repoint_onto(&mut self, onto: RecipeNodeId, land: bool) {
            let doc = self.app.session.committed_doc();
            let offer = crate::world::repoint_offer(
                doc,
                &self.app.session.run_standing(),
                onto,
                self.app.session.tol(),
            )
            .expect("an offer");
            self.app.perform_batch(vec![SessionOp::RepointPlacements {
                source: offer.rows[0].source,
                onto: onto.into(),
            }]);
            if land {
                self.quiet();
            }
        }
    }

    /// A held-pick row's profile on `face`: a 2 mm square about the
    /// chart's origin.
    fn draw_op(face: &crate::session::FaceSelection) -> SessionOp {
        SessionOp::DrawOnFace {
            face: face.clone(),
            traced: Vec::new(),
            chains: vec![crate::test_support::rectangle_chain(
                [-0.001, -0.001],
                0.002,
                0.002,
            )],
        }
    }

    /// **The profile-on-a-face form's Cancel lets its held face go**:
    /// closed behind its door, the form holds nothing, so the viewport
    /// marks nothing as held. Goes red if `Drafts::marked_face` stops
    /// reading `on_face_open`.
    #[test]
    fn the_traced_profile_forms_cancel_lets_its_held_face_go() {
        use crate::pickindex::IdMap;
        const NONE: u32 = IdMap::NOTHING;
        let (mut driven, top) = Driven::holding_the_top_cap();
        let top_id = driven.patch_of(&top);
        assert_eq!(driven.held(), [top_id, NONE, NONE], "held while open");
        driven.click("Cancel");
        driven.quiet();
        assert!(!driven.app.drafts.on_face_open, "the Cancel closed it");
        assert_eq!(
            driven.held(),
            [NONE, NONE, NONE],
            "closed, it holds nothing"
        );
    }

    /// **A form nobody can see holds nothing**: the View tab drawn over
    /// the open profile-on-a-face form hides it without closing it, and
    /// the viewport then marks no face as held.
    #[test]
    fn the_view_tab_over_the_open_traced_form_lets_its_held_face_go() {
        use crate::pickindex::IdMap;
        const NONE: u32 = IdMap::NOTHING;
        let (mut driven, top) = Driven::holding_the_top_cap();
        let top_id = driven.patch_of(&top);
        assert_eq!(driven.held(), [top_id, NONE, NONE], "held while shown");
        driven.click("View");
        driven.quiet();
        assert!(driven.app.drafts.on_face_open, "hidden, not closed");
        assert!(
            driven
                .each(crate::pane::create::NEW_PROFILE_ON_FACE)
                .is_empty(),
            "the form is not drawn"
        );
        assert_eq!(
            driven.held(),
            [NONE, NONE, NONE],
            "a form nobody can see holds nothing"
        );
    }

    /// **The profile-on-a-face form's held face is marked after the
    /// selection moves on, and only while the form holds it.**
    ///
    /// Driven through the form itself: the pick is latched by the
    /// latch's button the Properties pane draws, not written into the
    /// drafts by this row.
    #[test]
    fn the_traced_profile_forms_held_face_is_marked_until_the_form_lets_it_go() {
        use crate::pickindex::IdMap;
        use pncad::prelude::CapEnd;
        const NONE: u32 = IdMap::NOTHING;
        let (mut driven, top) = Driven::holding_the_top_cap();
        let bottom = cap_of(CapEnd::Start);
        let (top_id, bottom_id) = (driven.patch_of(&top), driven.patch_of(&bottom));
        let marked = driven.marks();
        assert_eq!(
            (marked.highlight().selected, marked.highlight().held),
            (NONE, [top_id, NONE, NONE]),
            "the held face is marked once nothing is selected"
        );

        // A second face latched moves the seat, and the mark with it.
        driven.latch_plane(Selection::Face(bottom.clone()));
        let marked = driven.marks();
        assert_eq!(
            (marked.highlight().selected, marked.highlight().held),
            (bottom_id, [bottom_id, NONE, NONE]),
            "held and selected at once"
        );
        driven.select(Selection::None);
        assert_eq!(
            driven.held(),
            [bottom_id, NONE, NONE],
            "the mark moved with the seat"
        );
    }

    /// **Both picks of the held face follow a boss combined onto it**:
    /// a boss drawn on the plate's own top cap and extruded, the cap
    /// then selected on the plate's copy and held by the
    /// profile-on-a-face form, and the plate and the boss combined and
    /// the re-point the union offers accepted, which takes the plate's
    /// copy over with the union. The union carries the cap as one face, so the
    /// selection and the form's held face both follow it there at the
    /// commit and both resolve on the copy. Goes red if the session's
    /// selection or the drafts' held face stops following, or if the
    /// successor query stops finding the cap at the union.
    #[test]
    fn a_boss_combined_on_the_held_face_moves_the_selection_and_the_held_face() {
        use crate::session::Standing;
        use pncad::select::Resolution;
        let (mut driven, top, boss) = Driven::holding_the_top_cap_by_a_boss();
        driven.select(Selection::Face(top.clone()));
        driven.combine_and_repoint(boss, true);
        let session = &driven.app.session;
        assert!(
            session
                .doc()
                .ids()
                .iter()
                .any(|&id| matches!(session.doc().node(id), Some(Node::Union { .. }))),
            "the combine landed"
        );
        let Standing::Face { face, resolution } = session.standing() else {
            panic!("a face is selected: {:?}", session.standing())
        };
        assert_eq!(face.node, placement(), "on the same drawn copy");
        assert_ne!(face.name, top.name, "named as the union carries the cap");
        assert!(
            matches!(resolution.as_deref(), Some(Resolution::Resolved(_))),
            "the selection resolves: {resolution:?}"
        );
        let held = driven.app.drafts.on_face.clone();
        assert_eq!(
            held.as_ref().map(crate::tree::HeldPick::face),
            Some(&face),
            "the held face followed"
        );
        let held = held.expect("held").face().clone();
        let eval = session.evaluation().expect("landed");
        let verdict =
            crate::tree::pick_resolution(session.doc(), eval, held.node, held.body, &held.name);
        assert!(
            matches!(verdict, Resolution::Resolved(_)),
            "the held face resolves: {verdict:?}"
        );
    }

    /// **Two squares drawn on the held face leave it held and resolving**:
    /// the plate copy's top cap held by the profile-on-a-face form, then
    /// a 2 mm square drawn on that held face ([`draw_op`]), the form
    /// reopened on the same latched face and a second square drawn, and
    /// the run landed. A profile drawn on a face writes no placement, so
    /// the form's held face still names the cap on the copy and resolves,
    /// and both profiles evaluate. Goes red if drawing on a face starts
    /// re-pointing the copy it reads without the held face following.
    #[test]
    fn squares_drawn_on_the_held_face_leave_it_held_and_resolving() {
        use pncad::select::Resolution;
        let (mut driven, top) = Driven::holding_the_top_cap();
        for nth in ["first", "second"] {
            driven.app.drafts.on_face_open = true;
            driven.perform(draw_op(&top));
            assert!(
                !driven.app.drafts.on_face_open,
                "the {nth} square committed"
            );
        }
        let session = &driven.app.session;
        let drawn: Vec<RecipeNodeId> = session
            .doc()
            .ids()
            .into_iter()
            .filter(
                |&id| matches!(session.doc().node(id), Some(Node::Profile(p)) if p.on.is_some()),
            )
            .collect();
        assert_eq!(drawn.len(), 2, "two profiles drawn on the face");
        let rows = session.tree_rows();
        for id in &drawn {
            let row = rows.iter().find(|row| row.id == *id).expect("a drawn row");
            assert_eq!(row.status, crate::tree::RowStatus::Ok, "{row:?}");
        }
        let held = driven
            .app
            .drafts
            .on_face
            .clone()
            .expect("the form keeps the face latched");
        let held = held.face();
        assert_eq!(held, &top, "the held face still names the cap");
        let eval = session.evaluation().expect("landed");
        let verdict =
            crate::tree::pick_resolution(session.doc(), eval, held.node, held.body, &held.name);
        assert!(
            matches!(verdict, Resolution::Resolved(_)),
            "the held face resolves: {verdict:?}"
        );
    }

    /// **An open tool's held pick follows a takeover too**: the mate
    /// tool holding the plate fixture's top cap on its copy, and the
    /// plate combined with a boss drawn on its cap and the re-point
    /// accepted, which takes the copy over with the union. At the commit the tool's pick follows to the cap as the
    /// union carries it; the survival step run before the landing keeps
    /// it (it is judged only by a run of the document it lives in,
    /// `DocSession::name_run`), and once the run lands it resolves
    /// there. Goes red if the open tool's picks stop being listed to
    /// follow (`Tools::held`), or the survival step judges a followed
    /// pick by the older landed run.
    #[test]
    fn an_open_tools_pick_on_a_taken_over_copy_follows() {
        use pncad::select::Resolution;
        let (mut driven, top, boss) = Driven::holding_the_top_cap_by_a_boss();
        driven.app.tools.open(crate::tools::ToolKind::Place);
        // The opening pick only chooses the placement; the next is held.
        driven.click_through(vec![
            Selection::Face(top.clone()),
            Selection::Face(top.clone()),
            Selection::None,
        ]);
        let on = |driven: &Driven| {
            driven
                .app
                .tools
                .placement()
                .and_then(|tool| tool.active_picks()[0].cloned())
        };
        assert_eq!(
            on(&driven),
            Some(crate::tree::HeldPick::new(
                driven.app.session.doc(),
                crate::placement::MatePick::Face(top.clone())
            )),
            "the tool holds the cap"
        );
        // Committed, and the survival step run before its run lands:
        // the pick followed at the commit, and is not judged against
        // the older landed run.
        driven.combine_and_repoint(boss, false);
        assert!(driven.app.session.busy(), "the commit's run has not landed");
        driven.app.survive_tools();
        let followed = on(&driven);
        assert!(
            followed
                .as_ref()
                .is_some_and(|held| held.pick().face().is_some_and(|face| face.name != top.name)),
            "the tool keeps the pick it followed through the window: {followed:?}"
        );
        driven.quiet();
        let Some(held) = on(&driven) else {
            panic!("the tool still holds one pick")
        };
        let held = held.pick().face().expect("a face pick");
        assert_eq!(held.node, top.node, "on the same drawn copy");
        assert_ne!(held.name, top.name, "named as the union carries the cap");
        let session = &driven.app.session;
        let eval = session.evaluation().expect("landed");
        let verdict =
            crate::tree::pick_resolution(session.doc(), eval, held.node, held.body, &held.name);
        assert!(
            matches!(verdict, Resolution::Resolved(_)),
            "the held pick resolves: {verdict:?}"
        );
    }

    /// **A held face on a copy a re-point moves stays held, drawn and
    /// committable.** The pick is on the placement's copy; a fillet of
    /// the hole's bottom rim, on the body, offers to re-point that
    /// placement to the filleted body, which carries the top cap whole;
    /// accepted, the copy still draws the face, and the form's commit
    /// draws its profile on the copy. (A held face the picture does not draw — a hidden
    /// instance's — is `tests/assembly_display.rs`'s row.)
    #[test]
    fn a_held_face_on_a_copy_a_feature_re_points_stays_held() {
        let (mut driven, top) = Driven::holding_the_top_cap();
        driven.select(Selection::Face(top));
        let rim = {
            let session = &driven.app.session;
            let Some(Node::Profile(program)) = session.doc().node(startup_node(0)) else {
                panic!("the plate fixture opens on its profile")
            };
            let hole = format!("{:?}", program.ids[1][0]);
            let eval = session.evaluation().expect("landed");
            pncad::select::all_edges(eval, extrude())
                .into_iter()
                .filter(|name| {
                    let said = format!("{name:?}");
                    said.contains("RimEdge(Start") && said.contains(&hole)
                })
                .collect::<Vec<_>>()
        };
        assert!(!rim.is_empty(), "the hole's bottom rim");
        driven.perform(SessionOp::AddFillet {
            target: extrude(),
            radius: crate::test_support::len(0.0005),
            selection: rim,
        });
        let filleted = driven.the_one(|node| matches!(node, pncad::document::Node::Fillet { .. }));
        driven.repoint_onto(filleted, true);
        let [held, ..] = driven.held();
        assert_ne!(
            held,
            crate::pickindex::IdMap::NOTHING,
            "the re-pointed copy still draws the held face"
        );
        assert_eq!(
            driven.marks().highlight().selected,
            held,
            "the selection follows the face onto the re-pointed copy"
        );
        let moved = *driven
            .app
            .session
            .doc()
            .ids()
            .iter()
            .find(|&&id| matches!(driven.app.session.doc().node(id), Some(Node::Fillet { .. })))
            .expect("the fillet landed");
        assert!(
            driven.app.drafts.on_face.is_some(),
            "the form holds the cap"
        );
        driven.click(crate::pane::create::NEW_PROFILE_ON_FACE);
        driven.quiet();
        let drawn =
            driven.the_one(|node| matches!(node, Node::Profile(program) if program.on.is_some()));
        let doc = driven.app.session.doc();
        assert!(
            doc.upstream(drawn).contains(&placement()),
            "drawn on the copy the face was held on"
        );
        assert_eq!(
            doc.copied_read(placement())
                .map(|s| doc.through_sources(s).read),
            doc.output(moved, 0),
            "which places the filleted body"
        );
    }

    /// **A document that replaces this one drops the form's held face**:
    /// the pick is a (node, name) of the document it was made in, and
    /// the next document's same-numbered node would be marked and
    /// committed against. Both doors that replace a document.
    #[test]
    fn a_replaced_document_drops_the_held_face() {
        let (mut driven, _top) = Driven::holding_the_top_cap();
        driven.perform(SessionOp::NewDocument {
            name: "fresh".to_owned(),
        });
        assert_eq!(driven.app.drafts.on_face, None, "new document");

        let (mut driven, _top) = Driven::holding_the_top_cap();
        // A folder of its own: a save scans the folder it writes into.
        let dir =
            std::env::temp_dir().join(format!("held face across open {}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let path = dir.join("doc.pncad");
        driven
            .app
            .perform_batch(vec![SessionOp::Save(path.clone())]);
        driven.perform(SessionOp::Open(path.clone()));
        let removed = std::fs::remove_dir_all(&dir);
        assert_eq!(driven.app.drafts.on_face, None, "open");
        removed.expect("the row removes the document it saved");
    }

    /// **Another document minted by the same edits inherits nothing the
    /// drafts held about this one** — the ordinary case, since every
    /// plate fixture holds the same node and variable ids. The naming
    /// field opened on the extrude's depth is neither held nor drawn on
    /// the other plate's extrude, whose depth reads an unnamed variable
    /// of the same id, so no `Name` there renames it; and the face the
    /// profile-on-a-face form latched is neither held nor marked.
    #[test]
    fn another_document_with_the_same_ids_inherits_no_held_draft() {
        // A folder of its own: a save scans the folder it writes into.
        let dir =
            std::env::temp_dir().join(format!("drafts across documents {}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let path = dir.join("other.pncad");
        let mut other =
            ViewerApp::assemble_on_plate(&egui::Context::default(), pncad::tolerance::witness())
                .expect("startup that needs no graphics device");
        other.perform_batch(vec![SessionOp::Save(path.clone())]);
        let other_id = other.session.committed_doc().id();

        let (mut driven, _top) = Driven::holding_the_top_cap();
        driven.select(Selection::Node(extrude()));
        driven.door(0, "name…");
        let var = driven
            .app
            .drafts
            .name_draft
            .as_ref()
            .map(|draft| draft.var)
            .expect("the naming field is open");
        assert_ne!(
            driven.app.session.committed_doc().id(),
            other_id,
            "two documents"
        );
        driven.perform(SessionOp::Open(path.clone()));
        let removed = std::fs::remove_dir_all(&dir);
        driven.select(Selection::Node(extrude()));
        let painted = driven.quiet();
        let doc = driven.app.session.committed_doc();
        assert_eq!(doc.id(), other_id, "the other plate is open");
        assert_eq!(
            (
                doc.slot(extrude(), pncad::document::SlotId::Distance),
                doc.var_name(var)
            ),
            (Some(var), None),
            "its extrude's depth reads an unnamed variable of the same id"
        );
        assert!(
            driven.app.drafts.name_draft.is_none(),
            "the naming field is not held"
        );
        assert!(
            !painted.iter().any(|(run, _)| run == "Name"),
            "nor drawn: {painted:?}"
        );
        assert_eq!(driven.app.drafts.on_face, None, "the latch is not held");
        assert_eq!(driven.app.drafts.marked_face(true), None, "nor marked");
        removed.expect("the row removes the document it saved");
    }

    /// **The op loop re-speaks what outlives the op that made it**
    /// (`ViewerApp::respeak_held`): picked, renamed, then deleted, the
    /// open tool's drop and the profile-on-a-face form's held face both name the
    /// extrude by its last label, through `perform_batch` itself.
    #[test]
    fn the_op_loop_says_a_held_node_by_its_last_label() {
        let rename_and_delete = |driven: &mut Driven| {
            driven.perform(SessionOp::SetLabel {
                node: extrude(),
                label: label("plinth"),
            });
            driven
                .app
                .perform_batch(vec![SessionOp::DeleteNode { node: extrude() }]);
        };
        // Named by its label alone (G4).
        let plinth = "(plinth)".to_owned();

        let mut driven = Driven::with(vec![SessionOp::SetLabel {
            node: extrude(),
            label: label("base"),
        }]);
        driven.settle();
        driven.app.tools.open(crate::tools::ToolKind::Pattern);
        driven.select(Selection::Node(extrude()));
        rename_and_delete(&mut driven);
        let drawn = driven.quiet();
        let dropped = drawn
            .iter()
            .map(|(run, _)| run)
            .find(|run| run.contains("no longer in the document"))
            .unwrap_or_else(|| panic!("the drop is said: {drawn:?}"));
        assert!(
            dropped.contains(&plinth),
            "the tool's drop says the last label: {dropped}"
        );

        let (mut driven, _top) = Driven::holding_the_top_cap();
        rename_and_delete(&mut driven);
        assert_eq!(
            crate::tree::spelled(
                &driven
                    .app
                    .drafts
                    .on_face
                    .as_ref()
                    .expect("the form holds the top cap")
                    .said()
                    .spoken(extrude())
            ),
            "plinth",
            "the form's held face says the last label"
        );
    }

    /// **A document that replaces this one starts the open tool over**:
    /// it stays open and holds nothing, since its picks are ids of the
    /// document they were made in. Both doors that replace a document;
    /// the reopened copy holds the same ids, so its pick would survive.
    #[test]
    fn a_replaced_document_drops_the_open_tools_picks() {
        let picked = || {
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            driven.app.tools.open(crate::tools::ToolKind::Pattern);
            driven.select(Selection::Node(extrude()));
            assert_eq!(
                driven.app.tools.pattern().and_then(|tool| tool.input()),
                Some(extrude()),
                "the pick is held"
            );
            driven
        };
        let held = |driven: &Driven| {
            (
                driven.app.tools.open_kind(),
                driven.app.tools.pattern().and_then(|tool| tool.input()),
            )
        };
        let mut driven = picked();
        driven.app.perform_batch(vec![SessionOp::NewDocument {
            name: "fresh".to_owned(),
        }]);
        assert_eq!(
            held(&driven),
            (Some(crate::tools::ToolKind::Pattern), None),
            "new document"
        );

        let mut driven = picked();
        // A folder of its own: a save scans the folder it writes into.
        let dir =
            std::env::temp_dir().join(format!("tool picks across open {}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let path = dir.join("doc.pncad");
        driven
            .app
            .perform_batch(vec![SessionOp::Save(path.clone())]);
        driven.perform(SessionOp::Open(path.clone()));
        let removed = std::fs::remove_dir_all(&dir);
        assert_eq!(
            held(&driven),
            (Some(crate::tools::ToolKind::Pattern), None),
            "open"
        );
        removed.expect("the row removes the document it saved");
    }

    /// **A replaced document is owed a re-frame and a fresh δ, and the
    /// budget's verdict about the last one is dropped**, whichever door
    /// replaced it. From a settled app whose fits are spent and which
    /// holds a verdict, each door installs [`DocumentDerived::owed`];
    /// the reopened copy's landing spends both fits again.
    #[test]
    fn a_replaced_document_is_owed_both_fits_and_drops_the_verdict() {
        let settled = || {
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            let delta = driven.app.delta;
            driven.app.derived.budget_delta = Some(crate::scene::FittedDelta {
                requested_cost: Some(1.0),
                ..crate::scene::FittedDelta::as_requested(delta)
            });
            let derived = driven.app.derived;
            assert!(
                !derived.fit_camera && !derived.fit_delta && derived.budget_delta.is_some(),
                "the startup landing spent both fits, and a verdict is held: {derived:?}"
            );
            driven
        };

        let mut driven = settled();
        driven.app.perform_batch(vec![SessionOp::NewDocument {
            name: "fresh".to_owned(),
        }]);
        assert_eq!(driven.app.derived, DocumentDerived::owed(), "new document");

        let mut driven = settled();
        // A folder of its own: a save scans the folder it writes into.
        let dir = std::env::temp_dir().join(format!("framing across open {}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let path = dir.join("doc.pncad");
        driven
            .app
            .perform_batch(vec![SessionOp::Save(path.clone())]);
        driven
            .app
            .perform_batch(vec![SessionOp::Open(path.clone())]);
        let removed = std::fs::remove_dir_all(&dir);
        assert_eq!(driven.app.derived, DocumentDerived::owed(), "open");
        driven.settle();
        let derived = driven.app.derived;
        assert!(
            !derived.fit_camera && !derived.fit_delta,
            "the opened document's landing spends both fits: {derived:?}"
        );
        removed.expect("the row removes the document it saved");
    }

    /// The camera as a row compares it: where it looks and how far
    /// back it stands.
    fn camera_pose(app: &ViewerApp) -> ([f64; 3], f64) {
        let target = app.camera.target();
        ([target.x, target.y, target.z], app.camera.distance())
    }

    /// The camera backed off to `factor` times its distance, so a
    /// re-frame that follows is visible as a return.
    fn backed_off(app: &ViewerApp, factor: f64) -> crate::camera::Camera {
        let camera = &app.camera;
        let radius = app
            .scene
            .bounds()
            .map_or(crate::camera::DEFAULT_FRAME_RADIUS, |b| {
                ((b.max_x - b.min_x).powi(2)
                    + (b.max_y - b.min_y).powi(2)
                    + (b.max_z - b.min_z).powi(2))
                .sqrt()
                    / 2.0
            });
        crate::camera::Camera::new(
            camera.target(),
            camera.distance() * factor,
            camera.yaw(),
            camera.pitch(),
            camera.fov_y(),
            radius,
        )
        .expect("a camera backed off inside the zoom band")
    }

    /// **A replaced document re-frames the CAMERA, not only the flag**,
    /// through both doors and in sequence (Open → NewDocument → Open):
    /// a camera the user backed off returns to the reopened plate's
    /// fit, a new (empty) document frames the origin, and the next
    /// Open frames the plate again. `a_replaced_document_is_owed_both_
    /// fits_and_drops_the_verdict` holds the flags; this holds what
    /// they are for, on the frames the viewport actually draws.
    #[test]
    fn a_replaced_document_reframes_the_camera_through_both_doors() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let plate = camera_pose(&driven.app);
        // A folder of its own: a save scans the folder it writes into.
        let dir = std::env::temp_dir().join(format!("reframe across doors {}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let path = dir.join("doc.pncad");
        driven
            .app
            .perform_batch(vec![SessionOp::Save(path.clone())]);

        driven.app.camera = backed_off(&driven.app, 3.0);
        driven.perform(SessionOp::Open(path.clone()));
        driven.settle();
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert_eq!(camera_pose(&driven.app), plate, "open re-frames the plate");

        driven.app.camera = backed_off(&driven.app, 3.0);
        driven.perform(SessionOp::NewDocument {
            name: "fresh".to_owned(),
        });
        driven.settle();
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let (target, _) = camera_pose(&driven.app);
        assert_eq!(target, [0.0; 3], "a new document frames the origin");
        assert!(
            driven.app.derived.fit_camera,
            "its boundless landing keeps the fit owed"
        );

        driven.perform(SessionOp::Open(path.clone()));
        driven.settle();
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let removed = std::fs::remove_dir_all(&dir);
        assert_eq!(camera_pose(&driven.app), plate, "the next open re-frames");
        removed.expect("the row removes the document it saved");
    }

    /// A fit seam that records the generation of every request it is
    /// handed, then runs it as the seam it wraps would.
    struct Recorded {
        inner: Box<dyn crate::evalseam::FitService>,
        asked: std::sync::Arc<std::sync::Mutex<Vec<crate::generation::Generation>>>,
    }

    impl crate::evalseam::FitService for Recorded {
        fn submit(&mut self, request: crate::evalseam::FitRequest) {
            self.asked
                .lock()
                .expect("the record is not poisoned")
                .push(request.generation);
            self.inner.submit(request);
        }
        fn poll(&mut self) -> Option<crate::evalseam::FitDone> {
            self.inner.poll()
        }
        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// **An empty new document's first body is framed, and its first
    /// body to price is budgeted.** The empty document lands a
    /// boundless scene with nothing to price, so neither fit is spent
    /// on it. The instance added next lands with both owed: its scene
    /// has bounds, so the camera is framed on it, but it is in a space
    /// of its own and the document's product is empty, so there is
    /// still nothing for the budget to price and the δ fit stays owed.
    /// The landing that first has a product is priced, once — spliced
    /// in here as the plate's session, since no op this harness drives
    /// puts a body in the world.
    #[test]
    fn an_empty_new_documents_first_body_is_framed_and_budgeted() {
        let tol = pncad::tolerance::witness();
        let (dir, part, _) = part_workspace("first body fits", tol);
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let inner = std::mem::replace(
            &mut driven.app.fit,
            Box::new(crate::evalseam::InlineFitter::new()),
        );
        driven.app.fit = Box::new(Recorded {
            inner,
            asked: std::sync::Arc::clone(&asked),
        });
        let asked_for = || asked.lock().expect("the record is not poisoned").clone();

        driven.perform(SessionOp::NewDocument {
            name: "first-body-fits".to_owned(),
        });
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert!(
            driven.app.scene.bounds().is_none(),
            "the fixture's empty document lands a boundless scene"
        );
        let derived = driven.app.derived;
        assert!(
            derived.fit_camera && derived.fit_delta,
            "a boundless landing spends neither fit: {derived:?}"
        );
        assert_eq!(asked_for(), Vec::new(), "nothing was priced");

        driven.app.camera = backed_off(&driven.app, 3.0);
        driven.perform(SessionOp::Save(dir.join("assembly.pncad")));
        driven.perform(SessionOp::AddInstance { id: part.id() });
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let removed = std::fs::remove_dir_all(&dir);
        assert!(
            driven.app.scene.bounds().is_some(),
            "the instance landed a scene with a body"
        );
        let derived = driven.app.derived;
        assert!(
            !derived.fit_camera && derived.fit_delta,
            "the first body spends the camera fit, and with no product the δ fit stays owed: \
             {derived:?}"
        );
        assert_eq!(asked_for(), Vec::new(), "still nothing was priced");
        let framed = camera_pose(&driven.app);
        driven.app.pending_fit = true;
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert_eq!(
            camera_pose(&driven.app),
            framed,
            "the camera already stands at the first body's fit"
        );

        let (document, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let mut session = crate::session::DocSession::inline(document, tol);
        session.pump();
        driven.app.session = session;
        driven.quiet();
        assert!(
            !driven.app.derived.fit_delta,
            "the product's landing spent the δ fit"
        );
        assert_eq!(
            asked_for().into_iter().map(Some).collect::<Vec<_>>(),
            vec![driven.app.session.landed_generation()],
            "the budget priced that landing, once"
        );
        removed.expect("the row removes its workspace");
    }

    /// **A camera moved before the index lands is kept**: startup's
    /// fit is the first frame's (`pending_fit`, over the startup mesh),
    /// so the first indexed scene owes no second one that would undo a
    /// move made in between.
    #[test]
    fn a_camera_moved_before_the_index_lands_is_kept() {
        let mut driven = Driven::with(Vec::new());
        assert!(
            driven.app.scene_key.is_none(),
            "the move is made before the first indexed scene lands"
        );
        driven.app.camera = backed_off(&driven.app, 2.0);
        let moved = camera_pose(&driven.app);
        driven.settle();
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert!(driven.app.scene_key.is_some(), "the index has landed");
        assert_eq!(camera_pose(&driven.app), moved, "the moved camera stands");
    }

    /// **An index refused as a whole draws nothing**, never the picture
    /// from before the refusal, and says so loudly. Such a refusal is a
    /// fault of the index itself, which no document produces, so the
    /// seam here refuses every build it answers.
    #[test]
    fn a_whole_index_refusal_clears_the_picture() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert!(
            driven.app.scene.stats().triangles > 0 && driven.app.scene_key.is_some(),
            "the premise: the plate is drawn from an index"
        );
        let (refusing, _) =
            crate::test_support::RefusingIndexer::new(crate::evalseam::InlineIndexer::new());
        driven.app.picks = crate::pickcache::PickCache::new(Box::new(refusing));
        driven.settle();
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert!(driven.app.picks.error().is_some(), "the refusal is held");
        assert!(
            driven.app.scene.positions().is_empty(),
            "nothing is drawn under a refused index"
        );
        assert_eq!(driven.app.scene_key, None, "and no index minted its ids");
        let badge = crate::frame::index_badge(
            driven.app.picks.error(),
            driven.app.picks.index(),
            driven.app.session.landed_pair(),
        )
        .expect("the refusal badges");
        assert_eq!(badge.tone(), crate::frame::Tone::Actionable);
        assert!(
            badge
                .label()
                .ends_with("nothing is drawn or picked until the index builds"),
            "{}",
            badge.label()
        );
    }

    /// **The placement editor's two picks are marked once the selection moves
    /// on, and not once the tool closes.**
    #[test]
    fn the_placement_editors_held_picks_are_marked_until_it_closes() {
        use crate::pickindex::IdMap;
        use pncad::prelude::CapEnd;
        const NONE: u32 = IdMap::NOTHING;
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let a = cap_of(CapEnd::End);
        let b = cap_of(CapEnd::Start);
        let b_id = driven.patch_of(&b);
        driven.app.tools.open(crate::tools::ToolKind::Place);
        driven.click_through(vec![
            Selection::Face(a),
            Selection::Face(b),
            Selection::None,
        ]);
        // The first cap only opens the copy's placement; the second is
        // the new row's on pick.
        let marked = driven.marks();
        assert_eq!(
            (marked.highlight().selected, marked.highlight().held),
            (NONE, [NONE, b_id, NONE])
        );
        driven.app.tools.close();
        driven.quiet();
        assert_eq!(driven.held(), [NONE; 3], "a closed tool holds nothing");
    }

    /// **The blend tool's held edges are drawn in the held lane**, not
    /// the selected one, once the selection moves on — and not once
    /// the tool closes.
    #[test]
    fn the_blend_tools_held_edges_are_drawn_in_the_held_lane() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let edge = {
            let index = driven.on_screen();
            let id = *index
                .edges_in(placement(), 0)
                .first()
                .expect("the extrude draws edges");
            crate::session::EdgeSelection {
                name: index
                    .edge_name_of(id)
                    .expect("a drawn edge is named")
                    .clone(),
                node: placement(),
                body: 0,
            }
        };
        driven.app.tools.open(crate::tools::ToolKind::Blend);
        driven.click_through(vec![Selection::Edge(edge), Selection::None]);
        let marked = driven.marks();
        assert!(marked.edges().selected.is_empty(), "nothing is selected");
        assert!(!marked.edges().held.is_empty(), "the held edge is drawn");
        driven.app.tools.close();
        driven.quiet();
        assert!(
            driven.marks().edges().held.is_empty(),
            "a closed tool holds nothing"
        );
    }

    /// **A deselect that is not a viewport click says nothing about the
    /// open tool**: it is no attempt to seat anything, so the miss notice
    /// is the viewport's alone.
    #[test]
    fn a_deselect_outside_the_viewport_with_a_tool_open_says_nothing() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        driven.app.tools.open(crate::tools::ToolKind::Boolean);
        driven.select(Selection::Node(extrude()));
        driven.select(Selection::None);
        let said = driven.app.status.as_ref().map(|m| m.text().to_owned());
        assert!(
            !said
                .as_deref()
                .is_some_and(|text| text.contains("no pick taken")),
            "{said:?}"
        );
    }

    /// **A followed link selects and never seats**: with the boolean
    /// tool open, a link to a node (`SessionOp::Follow`, what every
    /// mention, pointer and badge link hands the frame) moves the
    /// selection and leaves the tool's picks as they were, where a pick
    /// of the same node seats it.
    #[test]
    fn a_followed_link_with_a_tool_open_selects_and_seats_nothing() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        driven.app.tools.open(crate::tools::ToolKind::Boolean);
        let followed = vec![SessionOp::Follow(Selection::Node(placement()))];
        let declined = driven.app.tools.feed(
            driven.app.session.doc(),
            driven.app.picks.index_or_why(driven.app.fit.as_ref()),
            &followed,
        );
        assert!(declined.is_empty(), "{declined:?}");
        driven.app.perform_batch(followed);
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(placement()),
            "the link selects"
        );
        assert_eq!(
            driven
                .app
                .tools
                .boolean()
                .expect("the tool is open")
                .picks(),
            Vec::<pncad::document::RecipeNodeId>::new(),
            "and seats nothing"
        );
        driven.select(Selection::Node(placement()));
        assert_eq!(
            driven
                .app
                .tools
                .boolean()
                .expect("the tool is open")
                .picks(),
            vec![placement()],
            "the premise: a pick of the same node seats it"
        );
    }

    /// **A blend target whose drawn edges the index cannot all name
    /// says so**: the held mark is badged in the index's words, and the
    /// all-edges load puts the index's refusal on the line rather than
    /// saying the body has no edges. The naming layer's refusal is
    /// planted in the app's own index (`PickIndex::unname_edge`).
    #[test]
    fn a_blend_target_whose_edges_cannot_be_named_says_so() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let (edge, drawn) = {
            let index = driven.on_screen();
            let drawn = index.edges_in(placement(), 0).to_vec();
            let edge = crate::session::EdgeSelection {
                name: index
                    .edge_name_of(drawn[0])
                    .expect("a drawn edge is named")
                    .clone(),
                node: placement(),
                body: 0,
            };
            (edge, drawn)
        };
        driven.app.tools.open(crate::tools::ToolKind::Blend);
        driven.click_through(vec![Selection::Edge(edge)]);
        let named = driven.quiet();
        assert!(
            !named.iter().any(|(run, _)| run.starts_with("held edges:")),
            "a held set the index names wholly is not badged: {named:?}"
        );

        let first = driven
            .app
            .picks
            .index_mut()
            .expect("the settled app holds an index")
            .unname_edge(drawn[1]);
        let refused = crate::pickindex::EdgeNamesRefused {
            node: placement(),
            body: 0,
            first,
            named: drawn.len() - 1,
            refused: 1,
        };
        let (landed, _) = driven.app.session.landed_pair().expect("the plate lands");
        let refused_said = crate::tree::said(
            &pncad::document::Said(&refused, pncad::document::Speaker::of(landed)).sentence(),
        );
        assert!(
            refused_said.contains("edges it draws on Place"),
            "the refusal's node is said as the landed document holds it: {refused_said}"
        );
        let spelled = crate::frame::Spelled::in_landed(refused.clone(), Some(landed));
        let badge =
            crate::frame::held_edges_badge(Some(&spelled), Some(landed)).expect("a refusal badges");
        let badged = driven.quiet();
        assert!(
            badged.iter().any(|(run, _)| *run == badge.label()),
            "the toolbar reads the held mark's refusal: {badged:?}"
        );

        // A read of the frame the viewport drew, not a latch: with the
        // viewport not drawn, the same held set and the same refusing
        // index badge nothing, and drawn again they badge again. Only
        // `held_edges_refused` is non-zero here, so the whole-value
        // asserts below guard that member alone; `profiles_undrawn`
        // waits on a fixture that makes it non-zero
        // (`work/chrome/committed-profiles-undrawn-has-no-witness.md`).
        assert_ne!(
            driven.app.viewport_reads,
            super::ViewportReads::default(),
            "the drawn viewport found the refusal"
        );
        let viewport = driven
            .app
            .tree
            .tiles
            .find_pane(&super::Pane::Viewport)
            .expect("the layout has a viewport");
        driven.app.tree.set_visible(viewport, false);
        let undrawn = driven.quiet();
        assert!(
            !undrawn
                .iter()
                .any(|(run, _)| run.starts_with("held edges:")),
            "a viewport that did not draw leaves no badge standing: {undrawn:?}"
        );
        assert_eq!(
            driven.app.viewport_reads,
            super::ViewportReads::default(),
            "a viewport that did not draw leaves none of its reads standing"
        );
        driven.app.tree.set_visible(viewport, true);
        assert!(driven.quiet().iter().any(|(run, _)| *run == badge.label()));

        driven.click("Select all edges");
        let said = driven.quiet();
        let line = said
            .iter()
            .map(|(run, _)| run)
            .find(|run| run.contains("the tool loaded no edges:"))
            .unwrap_or_else(|| panic!("the refused load is on the line: {said:?}"));
        assert!(line.contains(&refused_said), "{line}");
        assert!(!line.contains("has no edges to select"), "{line}");
        assert_eq!(
            driven.app.tools.blend().map(crate::blend::BlendTool::count),
            Some(1),
            "the held edge stands"
        );

        // The badge is a read of this frame's held set, not a latch: with
        // the picks cleared there is nothing held to mark, and the same
        // index's refusal is no longer the toolbar's to say.
        driven.click("Clear picks");
        let cleared = driven.quiet();
        assert_eq!(
            driven.app.tools.blend().map(crate::blend::BlendTool::count),
            Some(0),
            "the picks are cleared"
        );
        assert!(
            !cleared
                .iter()
                .any(|(run, _)| run.starts_with("held edges:")),
            "a badge with nothing held is gone: {cleared:?}"
        );
    }

    /// A seam that lands a request only while `open` is set: a run held
    /// back for as long as a row wants the landed document behind the
    /// shown one.
    struct Gated {
        inner: crate::evalseam::InlineEvaluator,
        open: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl crate::evalseam::EvalService for Gated {
        fn submit(&mut self, request: crate::evalseam::EvalRequest) {
            self.inner.submit(request);
        }

        fn cancel(&mut self) {
            self.inner.cancel();
        }

        fn poll(&mut self) -> Option<crate::evalseam::EvalDone> {
            if self.open.load(std::sync::atomic::Ordering::SeqCst) {
                self.inner.poll()
            } else {
                None
            }
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// The startup app over a [`Gated`] seam, open, and the gate.
    fn gated() -> (Driven, std::sync::Arc<std::sync::atomic::AtomicBool>) {
        gated_over(Clone::clone)
    }

    /// [`gated`] over `doc` of the plate fixture.
    fn gated_over(
        doc: impl FnOnce(
            &pncad::document::Doc<pncad::document::ProfileProgram>,
        ) -> pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> (Driven, std::sync::Arc<std::sync::atomic::AtomicBool>) {
        let open = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let gate = std::sync::Arc::clone(&open);
        let driven = Driven::with_seams(Vec::new(), |app| {
            app.session = crate::session::DocSession::new(
                doc(app.session.doc()),
                pncad::tolerance::witness(),
                Box::new(Gated {
                    inner: crate::evalseam::InlineEvaluator::new(),
                    open: gate,
                }),
            );
        });
        (driven, open)
    }

    /// `text` as a node's label.
    fn label(text: &str) -> Option<pncad::document::Label> {
        Some(pncad::document::Label::new(text).expect("a label"))
    }

    /// **The rename `shown plate` of `node` committed and held behind
    /// `gate`**, two frames drawn after it: what they painted, and
    /// `node` as the landed document still says it.
    fn renamed_behind(
        driven: &mut Driven,
        gate: &std::sync::atomic::AtomicBool,
        node: RecipeNodeId,
    ) -> (Vec<(String, egui::Rect)>, String) {
        gate.store(false, std::sync::atomic::Ordering::SeqCst);
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node,
            label: label("shown plate"),
        }]);
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let drawn = driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert!(
            crate::tree::spelled(&driven.app.session.doc().spoken(node)).contains("shown plate"),
            "the shown document is ahead of the landed one"
        );
        let landed = crate::tree::spelled(
            &driven
                .app
                .session
                .landed_pair()
                .expect("the earlier run stays landed")
                .0
                .spoken(node),
        );
        assert!(landed.contains("landed plate"), "{landed}");
        (drawn, landed)
    }

    /// **The pick path speaks from the landed document, not the shown
    /// one.** A rename committed while its run is held leaves the shown
    /// document ahead of the landed one; the blend panel's target line
    /// and the held mark's badge say the label the landed run's ids
    /// were read in, which is the label the picture they describe was
    /// drawn under.
    #[test]
    fn the_pick_path_says_the_landed_label_while_a_rename_has_not_landed() {
        let (mut driven, open) = gated();
        // The pick path speaks the drawn copy: its placement.
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: placement(),
            label: label("landed plate"),
        }]);
        driven.settle();
        let (edge, unnamed) = {
            let index = driven.on_screen();
            let drawn = index.edges_in(placement(), 0).to_vec();
            let edge = crate::session::EdgeSelection {
                name: index
                    .edge_name_of(drawn[0])
                    .expect("a drawn edge is named")
                    .clone(),
                node: placement(),
                body: 0,
            };
            (edge, drawn[1])
        };
        driven.app.tools.open(crate::tools::ToolKind::Blend);
        driven.click_through(vec![Selection::Edge(edge)]);
        driven
            .app
            .picks
            .index_mut()
            .expect("the settled app holds an index")
            .unname_edge(unnamed);
        driven.quiet();
        driven.quiet();

        let (drawn, landed) = renamed_behind(&mut driven, &open, placement());
        for prefix in ["1 edges picked on ", "held edges:"] {
            let line = drawn
                .iter()
                .map(|(run, _)| run)
                .find(|run| run.starts_with(prefix))
                .unwrap_or_else(|| panic!("{prefix:?} is drawn: {drawn:?}"));
            assert!(
                line.contains(&landed) && !line.contains("shown plate"),
                "{prefix:?} says the landed label: {line}"
            );
        }
    }

    /// **The placement editor says the landed label while the landed
    /// document is behind**: the run that would land the rename and the
    /// delete is held, so the landed document still says the picked
    /// copy's placement by its old label and the survival step keeps the
    /// picks. The chrome speaks the landed document, so the panel says
    /// that label — not the rename the shown document made since.
    #[test]
    fn the_placement_panel_says_the_landed_label_while_a_delete_has_not_landed() {
        let (mut driven, open) = gated();
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: placement(),
            label: label("base"),
        }]);
        driven.settle();
        driven.app.tools.open(crate::tools::ToolKind::Place);
        // The opening pick only chooses the placement; the next two are
        // the new row's.
        driven.click_through(vec![
            Selection::Face(cap_of(pncad::prelude::CapEnd::End)),
            Selection::Face(cap_of(pncad::prelude::CapEnd::End)),
            Selection::Face(cap_of(pncad::prelude::CapEnd::Start)),
            Selection::None,
        ]);
        open.store(false, std::sync::atomic::Ordering::SeqCst);
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: placement(),
            label: label("plinth"),
        }]);
        driven
            .app
            .perform_batch(vec![SessionOp::DeleteNode { node: placement() }]);
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let landed = crate::tree::spelled(
            &driven
                .app
                .session
                .landed_pair()
                .expect("the earlier run stays landed")
                .0
                .spoken(placement()),
        );
        assert!(
            landed.contains("base"),
            "the landed document is behind: {landed}"
        );
        assert!(
            driven
                .app
                .tools
                .placement()
                .is_some_and(|tool| tool.active_picks()[0].is_some()),
            "the survival step kept the pick"
        );
        // The run that would land the rename is held, so the frames are
        // drawn without settling.
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let shown: Vec<String> = driven
            .frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)])
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        let base = "base".to_owned();
        // Both picks are caps of the one copy, so the panel names the
        // copy's placement by the landed label, and says the new row, its
        // `to` seat empty, is incomplete.
        assert!(
            shown.iter().any(|t| t.contains(&base)) && !shown.iter().any(|t| t.contains("plinth")),
            "the panel says the landed label: {shown:?}"
        );
        assert!(
            shown
                .iter()
                .any(|t| t.contains(crate::pane::create::INCOMPLETE_MATE)),
            "the panel says what the row lacks: {shown:?}"
        );
    }

    /// **The placement editor's pending line spells no tag**
    /// (GUI-DESIGN G4) when the placement it edits is deleted under it:
    /// the node the landed document no longer holds is said without its
    /// tag.
    #[test]
    fn a_deleted_placements_pending_line_spells_no_tag() {
        let (mut driven, open) = gated();
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: placement(),
            label: label("base"),
        }]);
        driven.settle();
        driven.app.tools.open(crate::tools::ToolKind::Place);
        driven.click_through(vec![
            Selection::Face(cap_of(pncad::prelude::CapEnd::End)),
            Selection::Face(cap_of(pncad::prelude::CapEnd::End)),
            Selection::Face(cap_of(pncad::prelude::CapEnd::Start)),
            Selection::None,
        ]);
        open.store(false, std::sync::atomic::Ordering::SeqCst);
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: placement(),
            label: label("plinth"),
        }]);
        driven
            .app
            .perform_batch(vec![SessionOp::DeleteNode { node: placement() }]);
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let shown: Vec<String> = driven
            .frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)])
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        let tag = test_utils::refusal::tag(placement().0.digest());
        assert!(
            !shown.iter().any(|t| t.contains(&tag)),
            "the placement's tag {tag} in plain view: {:?}",
            shown
                .iter()
                .filter(|t| t.contains(&tag))
                .collect::<Vec<_>>()
        );
    }

    /// **A holder whose node is deleted under it says what it held**,
    /// never the node's tag: the placement editor, an open tool, a
    /// form's latch and the inspector each hold a node while it is
    /// deleted, and every frame painted after is read by the harness's
    /// tag check (`drive::tags_in_plain_view`). The placement editor's
    /// notice says the label the placement had.
    #[test]
    fn a_holder_whose_node_is_deleted_under_it_says_what_it_held() {
        let delete = |driven: &mut Driven, node: RecipeNodeId| {
            driven
                .app
                .perform_batch(vec![SessionOp::DeleteNode { node }]);
            // Frames painted after the delete, each read for a tag.
            for _ in 0..3 {
                driven.quiet();
            }
        };
        // The placement editor, on a labelled placement.
        let mut driven = Driven::with(vec![SessionOp::SetLabel {
            node: placement(),
            label: label("base"),
        }]);
        driven.settle();
        let tool = crate::placement::PlacementEditor::edit(
            driven.app.session.committed_doc(),
            placement(),
        )
        .expect("the fixture's placement");
        driven.app.tools.open_placement(tool);
        driven.quiet();
        delete(&mut driven, placement());
        let said = status(&driven).unwrap_or_default();
        assert!(
            said.contains("base is gone"),
            "the editor says the placement it held by its label: {said:?}"
        );
        // An open tool holding the extrude.
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        driven.app.tools.open(crate::tools::ToolKind::Boolean);
        driven.select(Selection::Node(extrude()));
        driven.quiet();
        delete(&mut driven, extrude());
        // A form's latch on the extrude's top cap.
        let (mut driven, _) = Driven::holding_the_top_cap();
        driven.quiet();
        delete(&mut driven, extrude());
        // The inspector on the extrude.
        let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(extrude()))]);
        driven.quiet();
        delete(&mut driven, extrude());
    }

    /// **Delta-3: a delete, its undo and its redo under each holder**:
    /// the placement editor, the boolean, mirror and pattern tools, the
    /// profile editor, the profile-on-a-face latch and the inspector,
    /// every node labelled. Every frame painted is read by the harness's
    /// tag check; no frame may say "a node not in this document" of a
    /// node it once spoke by its label.
    #[test]
    fn a_delete_undone_and_redone_under_each_holder_paints_no_tag() {
        let labelled = || {
            vec![
                SessionOp::SetLabel {
                    node: startup_node(0),
                    label: label("sketchy"),
                },
                SessionOp::SetLabel {
                    node: extrude(),
                    label: label("plinth"),
                },
                SessionOp::SetLabel {
                    node: placement(),
                    label: label("base"),
                },
            ]
        };
        let cycle = |driven: &mut Driven, node: RecipeNodeId, holder: &str| {
            let mut seen = Vec::new();
            driven
                .app
                .perform_batch(vec![SessionOp::DeleteNode { node }]);
            seen.extend(driven.quiet());
            seen.extend(status(driven).map(|said| (said, egui::Rect::NOTHING)));
            driven.app.perform_batch(vec![SessionOp::Undo]);
            seen.extend(driven.quiet());
            seen.extend(status(driven).map(|said| (said, egui::Rect::NOTHING)));
            driven.app.perform_batch(vec![SessionOp::Redo]);
            seen.extend(driven.quiet());
            seen.extend(status(driven).map(|said| (said, egui::Rect::NOTHING)));
            let false_words: Vec<String> = seen
                .iter()
                .map(|(run, _)| run.clone())
                .filter(|run| run.contains("not in this document"))
                .collect();
            assert!(
                false_words.is_empty(),
                "{holder}: a labelled node said as not in this document: {false_words:?}"
            );
        };
        // The placement editor.
        let mut driven = Driven::with(labelled());
        driven.settle();
        let tool = crate::placement::PlacementEditor::edit(
            driven.app.session.committed_doc(),
            placement(),
        )
        .expect("the fixture's placement");
        driven.app.tools.open_placement(tool);
        driven.quiet();
        cycle(&mut driven, placement(), "placement editor");
        // Each open tool, holding the extrude.
        for kind in [
            crate::tools::ToolKind::Boolean,
            crate::tools::ToolKind::Mirror,
            crate::tools::ToolKind::Pattern,
        ] {
            let mut driven = Driven::with(labelled());
            driven.settle();
            driven.app.tools.open(kind);
            driven.select(Selection::Node(extrude()));
            driven.quiet();
            cycle(&mut driven, extrude(), &format!("{kind:?}"));
        }
        // The profile editor, on the profile.
        let mut driven = Driven::with(labelled());
        driven.select(Selection::Node(startup_node(0)));
        driven.quiet();
        cycle(&mut driven, startup_node(0), "profile editor");
        // The inspector, on the extrude.
        let mut driven = Driven::with(labelled());
        driven.select(Selection::Node(extrude()));
        driven.quiet();
        cycle(&mut driven, extrude(), "inspector");
        // The profile-on-a-face form's latch, on the extrude's top cap.
        let (mut driven, _) = Driven::holding_the_top_cap();
        driven.app.perform_batch(labelled());
        driven.quiet();
        cycle(&mut driven, extrude(), "on-face latch");
    }

    /// **Delta-3: an expression reading a variable whose name was
    /// cleared**: the extrude's depth written `w * 2`, then `w`'s name
    /// cleared. The inspector's row says the expression ahead of its
    /// value (`props::slot_equation`, its source `Doc::unparse`), which
    /// writes an unnamed variable by its id (`#n:hex`). Red on the
    /// harness's tag check if that id is painted.
    #[test]
    fn an_expression_reading_an_unnamed_variable_paints_no_id() {
        let mut driven = Driven::with(vec![
            SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static("w"),
                value: pncad::document::FreeVar::continuous(
                    pncad::document::Dimension::Length,
                    0.01,
                ),
            },
            SessionOp::SetSlotExpression {
                node: extrude(),
                slot: SlotId::Distance,
                text: "w * 2".to_owned(),
            },
        ]);
        driven.settle();
        let var = driven
            .app
            .session
            .committed_doc()
            .var_named("w")
            .expect("w declared");
        driven.app.perform_batch(vec![
            SessionOp::RenameVar { var, name: None },
            SessionOp::Select(Selection::Node(extrude())),
        ]);
        let painted = driven.quiet();
        assert!(
            driven.app.session.committed_doc().var_name(var).is_none(),
            "premise: w's name is cleared: {:?}",
            status(&driven)
        );
        assert!(
            painted.iter().any(|(run, _)| run.contains("* 2")),
            "premise: the expression is said: {painted:?}"
        );
    }

    /// **Delta-3: a definition refused for a deleted variable, read by a
    /// slot**: `w = t * 2`, the extrude's depth `w`, then `t` deleted.
    /// The depth's row says why it reads nothing (`reading_faults`,
    /// `SlotFault`'s `Display`, `Speaker::TAG`): a `DefinitionRefused`
    /// whose source is formatted by `EvalError`'s `Display` inside the
    /// sentence, which spells `t`'s id as words. Red on the harness's
    /// tag check; and, the tag check aside, `w` (a named variable the
    /// document holds) must not be said as "an unnamed variable".
    #[test]
    fn a_refused_definition_read_by_a_slot_paints_no_id() {
        let length = |value| {
            crate::props::doc_variable(
                pncad::document::Dimension::Length,
                crate::props::SlotValue::Continuous(value),
                Some(pncad::quantity::MM.def()),
            )
        };
        let mut driven = Driven::with(vec![
            SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static("t"),
                value: length(0.002),
            },
            SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static("w"),
                value: length(0.004),
            },
        ]);
        let doc = driven.app.session.committed_doc();
        let (t, w) = (
            doc.var_named("t").expect("t"),
            doc.var_named("w").expect("w"),
        );
        let defined = driven.app.session.perform(SessionOp::SetVariableText {
            var: w,
            text: "t * 2".to_owned(),
        });
        assert!(defined.refusal.is_none(), "w is defined: {defined:?}");
        let read = driven.app.session.perform(SessionOp::SetSlotExpression {
            node: extrude(),
            slot: SlotId::Distance,
            text: "w".to_owned(),
        });
        assert!(read.refusal.is_none(), "the depth reads w: {read:?}");
        let deleted = driven.app.session.perform(SessionOp::DeleteVar { var: t });
        assert!(deleted.refusal.is_none(), "t is deleted: {deleted:?}");
        driven.select(Selection::Node(extrude()));
        let painted = driven.quiet();
        let row = crate::props::slot_rows(driven.app.session.doc(), extrude())
            .into_iter()
            .find(|row| row.slot == SlotId::Distance)
            .expect("the depth");
        assert!(
            matches!(
                row.value,
                Err(crate::props::SlotFault::Eval(
                    pncad::document::EvalError::DefinitionRefused { .. }
                ))
            ),
            "premise: the depth reads w's refused definition: {:?}",
            row.value
        );
        let false_words: Vec<&String> = painted
            .iter()
            .map(|(run, _)| run)
            .filter(|run| run.contains("variable an unnamed variable"))
            .collect();
        assert!(
            false_words.is_empty(),
            "w, named and held, said as unnamed: {false_words:?}"
        );
    }

    /// **Delta-3: the profile-on-a-face form growing above the name moves
    /// no row under the pointer**: the form's latch line
    /// (`create::trace_rows`, `drafts::latch_said`) is drawn in the open
    /// tool's place, in no hold block. The form holds the extrude's top
    /// cap; the extrude takes a label long enough that the latch line
    /// wraps, while the pointer rests on the depth row's doors. With the
    /// pointer off the pane, the same rename moves the row down (the
    /// premise: the form grew).
    #[test]
    fn the_on_face_form_growing_above_the_name_moves_no_row_under_the_pointer() {
        const LONG: &str = "a label long enough that the profile-on-a-face form's latch line \
                            wraps onto more lines than one in the inspector pane, and then some";
        let rename = || SessionOp::SetLabel {
            node: extrude(),
            label: label(LONG),
        };
        let opened = || {
            let (mut pane, _) = Driven::holding_the_top_cap();
            pane.select(Selection::Node(extrude()));
            pane
        };
        let mut away = opened();
        let painted_away = away.quiet();
        let was = depth_doors(&painted_away);
        away.app.perform_batch(vec![rename()]);
        let moved = depth_doors(&away.quiet());
        assert!(
            moved.y > was.y + 5.0,
            "premise: with the pointer away, the form's growth pushes the row down: \
             {was:?} then {moved:?}"
        );
        let mut pane = opened();
        let painted = pane.quiet();
        let before = depth_doors(&painted);
        pane.hovered(before);
        pane.app.perform_batch(vec![rename()]);
        pane.settled(quiescent, Some(before));
        let painted = pane.hovered(before);
        let after = depth_doors(&painted);
        assert!(
            (after.y - before.y).abs() < 1.0,
            "the row under the pointer stays put while the form above the name grows: \
             {before:?} then {after:?}"
        );
    }

    /// **Delta-3: a slot fault said under its row names a named variable
    /// by its name**: `reading_faults` formats `SlotFault`'s `Display`,
    /// which speaks by `Speaker::TAG` with no document, so `w` — named
    /// and held — is said "variable an unnamed variable" (G4's false
    /// words, delta-2 should-fix 4's class).
    #[test]
    fn a_slot_fault_names_a_named_variable_by_its_name() {
        let driven = Driven::with(vec![SessionOp::DeclareVar {
            name: pncad::document::VarName::from_static("w"),
            value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Length, 0.01),
        }]);
        let w = driven
            .app
            .session
            .committed_doc()
            .var_named("w")
            .expect("w declared");
        let fault =
            crate::props::SlotFault::Eval(pncad::document::EvalError::OutputRead { var: w });
        // The fault is spoken by the document it was read from, which
        // holds `w` under its name.
        let lines = crate::pane::properties::reading_faults(
            "the depth",
            &Err(fault),
            driven.app.session.doc(),
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("an unnamed variable")),
            "w said as unnamed: {lines:?}"
        );
    }

    /// **Delta-4: a reader stranded by a delete is said without its
    /// read's id**: the plate's profile deleted by the document's door
    /// (the viewer's delete cascades) and the file opened leaves the extrude
    /// reading a variable no live operation defines, refused
    /// `NodeErrorKind::UnresolvedRead`, whose words format the read's
    /// `VarId` through `Display` (`#<ordinal>:<16 hex>`). The extrude
    /// selected, every frame is read by the harness's tag check; the
    /// status line and the node's error as the viewer speaks it are read
    /// here too.
    #[test]
    fn a_reader_stranded_by_a_delete_paints_no_id() {
        // The viewer's own delete cascades to the reader, so the strand
        // is made by the document's door and opened as a file keeps it
        // (DM7).
        let tol = pncad::tolerance::witness();
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let stranded = pncad::document::apply(
            driven.app.session.committed_doc(),
            &pncad::document::DocEdit::DeleteNode {
                id: startup_node(0),
            },
            tol,
        )
        .expect("a delete with a reader is accepted")
        .doc;
        let dir = std::env::temp_dir().join(format!("stranded read {}", std::process::id()));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("clear the fixture directory");
        }
        std::fs::create_dir_all(&dir).expect("create the fixture directory");
        let file = pncad::workspace::Workspace::open(&dir)
            .expect("the empty workspace opens")
            .create(&stranded, &[], pncad::workspace::Missing::Refuse, tol)
            .expect("the stranded document stores");
        driven.app.perform_batch(vec![SessionOp::Open(file)]);
        driven.quiet();
        driven.select(Selection::Node(extrude()));
        let painted = driven.quiet();
        assert!(
            painted
                .iter()
                .any(|(run, _)| run.contains("no live operation defines")),
            "premise: the stranded extrude's refusal is said in plain view: {painted:?}"
        );
        let id = |text: &str| {
            text.match_indices('#').any(|(at, _)| {
                let rest = &text[at + 1..];
                let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
                digits > 0 && rest[digits..].starts_with(':')
            })
        };
        let spelled: Vec<String> = painted
            .iter()
            .map(|(run, _)| run.clone())
            .chain(status(&driven))
            .filter(|text| id(text))
            .collect();
        assert!(
            spelled.is_empty(),
            "a stranded read's id said as words: {spelled:#?}"
        );
    }

    /// **Delta-4: the Place form's `copy of:` line growing moves no row
    /// under the pointer**: `create::copy_of_row` draws the copied
    /// body's label in a `horizontal_wrapped`, in no hold block, so a
    /// rename that wraps it pushes every control under it (`add a
    /// mate`, the value rows, Cancel) down. The placement editor open on
    /// the fixture's placement; every node takes a long label while the
    /// pointer rests on `add a mate`. With the pointer off the pane, the
    /// same rename moves the button down (the premise: the form grew).
    #[test]
    fn the_place_forms_copy_of_line_growing_moves_no_row_under_the_pointer() {
        const LONG: &str = "a label long enough that the place form's copy-of line wraps \
                            onto more lines than one in the inspector pane, and then some more";
        let rename = || {
            [startup_node(0), extrude(), placement()]
                .into_iter()
                .map(|node| SessionOp::SetLabel {
                    node,
                    label: label(LONG),
                })
                .collect::<Vec<_>>()
        };
        let opened = || {
            let mut pane = Driven::with(Vec::new());
            pane.settle();
            let tool = crate::placement::PlacementEditor::edit(
                pane.app.session.committed_doc(),
                placement(),
            )
            .expect("the fixture's placement");
            pane.app.tools.open_placement(tool);
            pane
        };
        let add = |painted: &[(String, egui::Rect)]| Driven::only(painted, "add a mate");
        let mut away = opened();
        let painted_away = away.quiet();
        assert!(
            painted_away.iter().any(|(run, _)| run == "copy of:"),
            "premise: the form says what it copies: {painted_away:?}"
        );
        let was = add(&painted_away);
        away.app.perform_batch(rename());
        let moved = add(&away.quiet());
        assert!(
            moved.y > was.y + 5.0,
            "premise: with the pointer away, the form's growth pushes the button down: \
             {was:?} then {moved:?}"
        );
        let mut pane = opened();
        let painted = pane.quiet();
        let before = add(&painted);
        pane.hovered(before);
        pane.app.perform_batch(rename());
        pane.settled(quiescent, Some(before));
        let painted = pane.hovered(before);
        let after = add(&painted);
        assert!(
            (after.y - before.y).abs() < 1.0,
            "the button under the pointer stays put while the place form grows above it: \
             {before:?} then {after:?}"
        );
    }

    /// **The open tool growing above the selection's name moves no row
    /// under the pointer**: its lines that change are hold blocks
    /// (`pane::hold`), under the room the hold reserves. The boolean tool holds the
    /// extrude; the extrude takes a label long enough that the tool's
    /// held-picks line wraps, while the pointer rests on the depth row's
    /// doors. With the pointer off the pane, the same rename moves the
    /// row down (the premise: the tool grew).
    #[test]
    fn the_open_tool_growing_above_the_name_moves_no_row_under_the_pointer() {
        const LONG: &str = "a label long enough that the boolean tool's held-picks line \
                            wraps onto more lines than one in the inspector pane";
        let rename = || SessionOp::SetLabel {
            node: extrude(),
            label: label(LONG),
        };
        let opened = || {
            let mut pane = Driven::with(Vec::new());
            pane.settle();
            pane.app.tools.open(crate::tools::ToolKind::Boolean);
            pane.select(Selection::Node(extrude()));
            pane
        };
        let mut pane = opened();
        let painted = pane.quiet();
        assert!(
            painted
                .iter()
                .any(|(run, _)| run.contains("member 1") || run.contains("body kept")),
            "premise: the tool's picks line heads the inspector: {painted:?}"
        );
        let before = depth_doors(&painted);
        pane.hovered(before);
        pane.app.perform_batch(vec![rename()]);
        pane.settled(quiescent, Some(before));
        let painted = pane.hovered(before);
        let after = depth_doors(&painted);
        // Off the pane, the same rename.
        let mut away = opened();
        let painted_away = away.quiet();
        let was = depth_doors(&painted_away);
        away.app.perform_batch(vec![rename()]);
        let moved = depth_doors(&away.quiet());
        assert!(
            moved.y > was.y + 5.0,
            "premise: with the pointer away, the tool's growth pushes the row down: \
             {was:?} then {moved:?}"
        );
        assert!(
            (after.y - before.y).abs() < 1.0,
            "the row under the pointer stays put while the tool above the name grows: \
             {before:?} then {after:?}"
        );
    }

    /// **A status arriving with a run, under an open tool, moves no row
    /// under the pointer** (the hold's own case: a block that arrives
    /// with a run, not with an edit the pointer made, here under the
    /// room the hold reserves above the open tool). The boolean tool
    /// holds the extrude while the pointer rests on the depth row's
    /// doors; the depth is set to zero, and when the run lands the
    /// extrude has failed and the inspector's status says so between the
    /// tool and the row. With the pointer off the pane, the same landing
    /// moves the row down (the premise: the status arrived above it).
    #[test]
    fn a_status_arriving_with_a_run_under_an_open_tool_moves_no_row_under_the_pointer() {
        let fail = || SessionOp::SetSlot {
            node: extrude(),
            slot: SlotId::Distance,
            value: crate::props::SlotValue::Continuous(0.0),
        };
        let opened = || {
            let mut pane = Driven::with(Vec::new());
            pane.settle();
            pane.app.tools.open(crate::tools::ToolKind::Boolean);
            pane.select(Selection::Node(extrude()));
            pane
        };
        let mut away = opened();
        let was = depth_doors(&away.quiet());
        away.app.perform_batch(vec![fail()]);
        let landed = away.quiet();
        let moved = depth_doors(&landed);
        let status = landed
            .iter()
            .find(|(run, _)| run.starts_with("Extrude failed: "))
            .map(|(_, rect)| rect.center());
        assert!(
            moved.y > was.y + 5.0 && status.is_some_and(|status| status.y < moved.y),
            "premise: with the pointer away, the status arriving with the run pushes the row \
             down: {was:?} then {moved:?}, the status at {status:?}"
        );
        let mut pane = opened();
        let before = depth_doors(&pane.quiet());
        pane.hovered(before);
        pane.app.perform_batch(vec![fail()]);
        pane.settled(quiescent, Some(before));
        let after = depth_doors(&pane.hovered(before));
        assert!(
            (after.y - before.y).abs() < 1.0,
            "the row under the pointer stays put while the run's landing adds the status above \
             it: {before:?} then {after:?}"
        );
    }

    /// **Delta-4: the seated tools other than the boolean, growing above
    /// the name, move no row under the pointer**: Mirror and Pattern
    /// hold the extrude, which takes a label long enough that each
    /// tool's held-picks line wraps, while the pointer rests on the
    /// depth row's doors. Off the pane, the same rename moves the row
    /// down (the premise: the tool grew).
    #[test]
    fn the_mirror_and_pattern_forms_growing_above_the_name_move_no_row_under_the_pointer() {
        const LONG: &str = "a label long enough that the open tool's held-picks line wraps \
                            onto more lines than one in the inspector pane, and then some";
        let rename = || SessionOp::SetLabel {
            node: extrude(),
            label: label(LONG),
        };
        for kind in [
            crate::tools::ToolKind::Mirror,
            crate::tools::ToolKind::Pattern,
        ] {
            let opened = || {
                let mut pane = Driven::with(Vec::new());
                pane.settle();
                pane.app.tools.open(kind);
                pane.select(Selection::Node(extrude()));
                pane
            };
            let mut away = opened();
            let was = depth_doors(&away.quiet());
            away.app.perform_batch(vec![rename()]);
            let moved = depth_doors(&away.quiet());
            assert!(
                moved.y > was.y + 5.0,
                "{kind:?} premise: with the pointer away, the tool's growth pushes the row \
                 down: {was:?} then {moved:?}"
            );
            let mut pane = opened();
            let before = depth_doors(&pane.quiet());
            pane.hovered(before);
            pane.app.perform_batch(vec![rename()]);
            pane.settled(quiescent, Some(before));
            let after = depth_doors(&pane.hovered(before));
            assert!(
                (after.y - before.y).abs() < 1.0,
                "{kind:?}: the row under the pointer stays put while the tool above the name \
                 grows: {before:?} then {after:?}"
            );
        }
    }

    /// **Where the scene draws `node`**: the box of its corners.
    fn drawn_box(driven: &Driven, node: RecipeNodeId) -> bvh::Aabb {
        let ids: std::collections::BTreeSet<u32> =
            driven.on_screen().ids_of_node(node).into_iter().collect();
        let scene = &driven.app.scene;
        crate::narrowing::drawn_box(
            scene
                .positions()
                .iter()
                .zip(scene.ids())
                .filter(|(_, id)| ids.contains(id))
                .map(|(at, _)| at),
        )
        .expect("the node is drawn")
    }

    /// Whether `after` is `before` moved by `by`, every face of the box:
    /// positions are drawn in `f32`, so a micrometre tells a millimetre
    /// move from none.
    fn moved_by(before: &bvh::Aabb, after: &bvh::Aabb, by: [f64; 3]) -> bool {
        let lows = [before.min_x, before.min_y, before.min_z];
        let highs = [before.max_x, before.max_y, before.max_z];
        let (now_lows, now_highs) = (
            [after.min_x, after.min_y, after.min_z],
            [after.max_x, after.max_y, after.max_z],
        );
        (0..3).all(|axis| {
            (now_lows[axis] - lows[axis] - by[axis]).abs() < 1e-6
                && (now_highs[axis] - highs[axis] - by[axis]).abs() < 1e-6
        })
    }

    /// **The startup copy's editor holding `edit`'s change while the
    /// picture is held behind a rename**, the open tool drawn and
    /// two frames drawn: what the second painted.
    fn waiting_behind_a_rename(
        driven: &mut Driven,
        open: &std::sync::atomic::AtomicBool,
        edit: impl FnOnce(&mut crate::placement::PlacementEditor),
    ) -> Vec<String> {
        open.store(false, std::sync::atomic::Ordering::SeqCst);
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: placement(),
            label: label("held"),
        }]);
        assert!(driven.app.session.busy(), "the picture is behind");
        let mut tool = crate::placement::PlacementEditor::edit(
            driven.app.session.committed_doc(),
            placement(),
        )
        .expect("the startup copy is a placement");
        edit(&mut tool);
        driven.app.tools.open_placement(tool);
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        driven
            .frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)])
            .into_iter()
            .map(|(run, _)| run)
            .collect()
    }

    /// The startup copy's slide along x, typed as `metres`.
    fn slide_x(tool: &mut crate::placement::PlacementEditor, metres: f64) {
        tool.type_value(
            <pncad::document::Coord<pncad::document::Operand>>::slide(
                pncad::document::TargetAxis::X,
            ),
            crate::test_support::len(metres),
        );
    }

    /// **A held placement draft whose bundle solves is drawn where it
    /// stands, and discarding it draws the copy where the document
    /// does**: a slide typed while the picture is held behind a rename
    /// waits (the panel's line), and the viewport draws the copy where
    /// the door's scratch solve stands it, 5 mm along x; the discard
    /// draws it back where the landed evaluation stands it.
    #[test]
    fn a_waiting_placement_draft_is_drawn_where_it_stands_until_discarded() {
        let (mut driven, open) = gated();
        driven.settle();
        let committed = drawn_box(&driven, placement());
        let painted = waiting_behind_a_rename(&mut driven, &open, |tool| slide_x(tool, 0.005));
        assert!(
            painted
                .iter()
                .any(|run| run.contains("waits for the picture to answer the document: the copy is drawn where it would stand")),
            "the panel says the draft waits and is drawn: {painted:?}"
        );
        let drawn = drawn_box(&driven, placement());
        assert!(
            moved_by(&committed, &drawn, [0.005, 0.0, 0.0]),
            "the copy is drawn 5 mm along x, where the draft stands it: {committed:?} -> {drawn:?}"
        );
        driven.click(crate::pane::profile::DISCARD);
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        assert!(
            driven
                .app
                .tools
                .placement()
                .is_some_and(|tool| !tool.differs_from_base()),
            "the draft went and the editor stays open"
        );
        assert!(driven.app.session.busy(), "the picture is still behind");
        let back = drawn_box(&driven, placement());
        assert!(
            moved_by(&committed, &back, [0.0; 3]),
            "the copy is drawn where the document stands it: {committed:?} -> {back:?}"
        );
    }

    /// **The startup copy's 5 mm slide offered and committed, its run
    /// held**: typed while the picture is held behind a rename, then the
    /// rename's run lands, the panel offers the slide in that frame, and
    /// the gate closes behind it. Answers the copy's committed box.
    fn offered_behind_a_held_run(
        driven: &mut Driven,
        open: &std::sync::atomic::AtomicBool,
    ) -> bvh::Aabb {
        driven.settle();
        let committed = drawn_box(driven, placement());
        let steps = driven.app.session.history().len();
        waiting_behind_a_rename(driven, open, |tool| slide_x(tool, 0.005));
        open.store(true, std::sync::atomic::Ordering::SeqCst);
        driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        open.store(false, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(
            driven.app.session.history().len(),
            steps + 2,
            "the rename and the slide are committed"
        );
        assert!(driven.app.session.busy(), "the slide's run is held");
        committed
    }

    /// Three frames, each drawing the startup copy moved by `by` from
    /// `committed`, said as `when`.
    fn drawn_moved_for_three_frames(
        driven: &mut Driven,
        committed: &bvh::Aabb,
        by: [f64; 3],
        when: &str,
    ) {
        for frame in 0..3 {
            driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
            let drawn = drawn_box(driven, placement());
            assert!(
                moved_by(committed, &drawn, by),
                "{when}, frame {frame} draws the copy moved {by:?}: {committed:?} -> {drawn:?}"
            );
        }
    }

    /// The held run let land: the picture is the document's, the copy
    /// moved by `by`.
    fn landed_moved(
        driven: &mut Driven,
        open: &std::sync::atomic::AtomicBool,
        committed: &bvh::Aabb,
        by: [f64; 3],
    ) {
        open.store(true, std::sync::atomic::Ordering::SeqCst);
        driven.settle();
        assert!(!driven.app.session.busy(), "the run landed");
        assert!(
            driven.app.placement_preview().is_none(),
            "the landed picture is the document's"
        );
        let landed = drawn_box(driven, placement());
        assert!(
            moved_by(committed, &landed, by),
            "the landed copy is moved {by:?}: {committed:?} -> {landed:?}"
        );
    }

    /// **An offered draft stays drawn where it stands until its own run
    /// lands**: every frame while the slide's run is held draws the copy
    /// 5 mm along x, as the landing then does; none draws it back where
    /// the document before it stood it.
    #[test]
    fn an_offered_placement_draft_is_drawn_where_it_stands_until_its_run_lands() {
        let (mut driven, open) = gated();
        let committed = offered_behind_a_held_run(&mut driven, &open);
        drawn_moved_for_three_frames(&mut driven, &committed, [0.005, 0.0, 0.0], "held");
        landed_moved(&mut driven, &open, &committed, [0.005, 0.0, 0.0]);
    }

    /// **A second change while the offered one lands keeps it drawn**: a
    /// rename of the plate moves the generation on while the slide's run
    /// is held, and the copy stays drawn where the slide stands it.
    #[test]
    fn an_unrelated_change_while_a_placement_change_lands_keeps_it_drawn() {
        let (mut driven, open) = gated();
        let committed = offered_behind_a_held_run(&mut driven, &open);
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: extrude(),
            label: label("renamed while landing"),
        }]);
        drawn_moved_for_three_frames(
            &mut driven,
            &committed,
            [0.005, 0.0, 0.0],
            "after a rename while landing",
        );
        landed_moved(&mut driven, &open, &committed, [0.005, 0.0, 0.0]);
    }

    /// **Undo while the offered change lands draws the copy where the
    /// document then stands it, and Redo draws it moved again**: the
    /// undone slide is no longer the document's, and the redone one is,
    /// its run still not landed.
    #[test]
    fn undo_and_redo_while_a_placement_change_lands_draw_the_document() {
        let (mut driven, open) = gated();
        let committed = offered_behind_a_held_run(&mut driven, &open);
        driven.app.perform_batch(vec![SessionOp::Undo]);
        drawn_moved_for_three_frames(&mut driven, &committed, [0.0; 3], "after the undo");
        driven.app.perform_batch(vec![SessionOp::Redo]);
        drawn_moved_for_three_frames(&mut driven, &committed, [0.005, 0.0, 0.0], "after the redo");
        landed_moved(&mut driven, &open, &committed, [0.005, 0.0, 0.0]);
    }

    /// **A new row with its seats empty holds no waiting draft back**:
    /// a slide typed beside a mate row whose seats are empty waits for
    /// the picture as the slide alone would. The row is incomplete, left
    /// out of the bundle, so the bundle is derived and the copy is drawn
    /// where the slide stands it, 5 mm along x; the panel never says the
    /// draft writes no bundle.
    #[test]
    fn a_waiting_draft_beside_an_incomplete_row_is_drawn_where_it_stands() {
        let (mut driven, open) = gated();
        driven.settle();
        let committed = drawn_box(&driven, placement());
        let painted = waiting_behind_a_rename(&mut driven, &open, |tool| {
            slide_x(tool, 0.005);
            tool.add_mate(pncad::document::VarKind::Plane);
        });
        assert!(
            driven
                .app
                .tools
                .placement()
                .is_some_and(|tool| tool.incomplete(0)),
            "the premise: the new row is incomplete"
        );
        assert!(
            painted
                .iter()
                .any(|run| run.contains(crate::pane::create::INCOMPLETE_MATE))
                && !painted
                    .iter()
                    .any(|run| run.contains("writes no bundle yet")),
            "the panel marks the row and holds nothing back: {painted:?}"
        );
        let drawn = drawn_box(&driven, placement());
        assert!(
            moved_by(&committed, &drawn, [0.005, 0.0, 0.0]),
            "the copy is drawn where the slide stands it: {committed:?} -> {drawn:?}"
        );
    }

    /// **A copy previewed into another space is drawn under that space's
    /// display frame**: a second copy of the plate stands in the plate's
    /// own space, which a free-move puts 50 mm up; a waiting draft
    /// re-seats the startup copy from the world into that space, keeping
    /// its numbers, so the copy is drawn where it will land — 50 mm up —
    /// not under the world's frame it leaves.
    #[test]
    fn a_copy_previewed_into_a_moved_space_is_drawn_under_its_frame() {
        let (mut driven, open) = gated();
        driven.settle();
        let Some(SessionOp::Place { body, target, .. }) = SessionOp::place_where_it_stands(
            driven.app.session.committed_doc(),
            pncad::document::Operand::Node(extrude()),
        ) else {
            panic!("a body in a space")
        };
        driven.perform(SessionOp::Place {
            body,
            target,
            name: Some(pncad::document::VarName::from_static("bracket")),
        });
        let doc = driven.app.session.committed_doc().clone();
        let [second] = doc
            .placements()
            .into_iter()
            .filter(|&at| at != placement())
            .collect::<Vec<_>>()[..]
        else {
            panic!("the Place made one more copy")
        };
        let space = doc.node_space(second).expect("the second copy is placed");
        let up = [0.0, 0.0, 0.05];
        driven.app.perform_batch(vec![
            SessionOp::BeginFreeMove { node: second },
            SessionOp::PreviewFreeMove {
                node: second,
                frame: pncad::document::Frame::translation(up),
            },
            SessionOp::CommitFreeMove { node: second },
        ]);
        driven.settle();
        assert!(
            driven.app.session.display().free_move_of(space).is_some(),
            "the premise: the second copy's space is moved: {:?}",
            status(&driven)
        );
        let committed = drawn_box(&driven, placement());
        waiting_behind_a_rename(&mut driven, &open, |tool| {
            tool.set_target(crate::session::PlaceTarget::space(space));
        });
        let preview = driven
            .app
            .placement_preview()
            .expect("the re-seated copy is previewed");
        assert_eq!(
            preview.copies.get(&placement()).map(|copy| copy.space),
            Some(space),
            "the copy stands in the plate's space"
        );
        let drawn = drawn_box(&driven, placement());
        assert!(
            moved_by(&committed, &drawn, up),
            "the copy is drawn under the space's frame: {committed:?} -> {drawn:?}"
        );
    }

    /// **A copy placed from a copy the draft moves is drawn moved with
    /// it**: a second copy placed into the world from the startup copy,
    /// at the identity, keeps its own pose while a waiting slide moves
    /// the startup copy 5 mm along x, and it is drawn where it will land,
    /// 5 mm along x with its source.
    #[test]
    fn a_copy_placed_from_a_previewed_copy_is_drawn_moved_with_it() {
        let mut second = None;
        let (mut driven, open) = gated_over(|doc| {
            let (doc, again) = crate::test_support::inserted(
                doc,
                pncad::document::Node::place(
                    pncad::document::BodyRead::plain(pncad::document::Operand::Node(placement())),
                    pncad::document::Operand::Var(pncad::document::VarId::WORLD),
                    pncad::document::stand().bundle(),
                ),
                pncad::tolerance::witness(),
            );
            second = Some(again);
            doc
        });
        let second = second.expect("the second copy was placed");
        driven.settle();
        let (first_was, second_was) = (drawn_box(&driven, placement()), drawn_box(&driven, second));
        waiting_behind_a_rename(&mut driven, &open, |tool| slide_x(tool, 0.005));
        let by = [0.005, 0.0, 0.0];
        let first = drawn_box(&driven, placement());
        assert!(
            moved_by(&first_was, &first, by),
            "the premise: the slid copy is drawn moved: {first_was:?} -> {first:?}"
        );
        let drawn = drawn_box(&driven, second);
        assert!(
            moved_by(&second_was, &drawn, by),
            "the copy placed from it is drawn moved with it: {second_was:?} -> {drawn:?}"
        );
    }

    /// **Undo takes back the placement editor's held draft first, and
    /// says so**, as the profile editor's: a mate row added and not yet
    /// seated is held, and the first undo drops it without stepping the
    /// history; the next undo is the history's.
    #[test]
    fn undo_takes_back_a_held_placement_draft_first_and_says_so() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let mut tool = crate::placement::PlacementEditor::edit(
            driven.app.session.committed_doc(),
            placement(),
        )
        .expect("the startup copy is a placement");
        tool.add_mate(pncad::document::VarKind::Plane);
        let (doc, ev) = driven.app.session.landed_pair().expect("landed");
        let session = &driven.app.session;
        assert!(
            tool.offer(doc, ev, session.tol(), |op| session.bundle_door(op))
                .is_none(),
            "a row with empty seats writes no bundle"
        );
        assert!(tool.holds_changes(), "premise: the draft is held");
        driven.app.tools.open_placement(tool);
        let state = driven.app.session.history().current();
        driven.app.perform_batch(vec![SessionOp::Undo]);
        assert_eq!(
            driven.app.session.history().current(),
            state,
            "the history did not step"
        );
        let editor = driven.app.tools.placement().expect("the editor stays open");
        assert!(
            editor.rows().is_empty() && !editor.holds_changes(),
            "the draft went"
        );
        assert!(
            status(&driven)
                .is_some_and(|said| said
                    .contains("placement editor were discarded — undo took them back first")),
            "said: {:?}",
            status(&driven)
        );
        driven.app.perform_batch(vec![SessionOp::Undo]);
        assert!(
            status(&driven).is_some_and(|said| said.contains("nothing to undo")),
            "the next undo is the history's: {:?}",
            status(&driven)
        );
    }

    /// **An undo in the batch of the change it lands on takes the
    /// change back before it lands**, as the profile editor's: the
    /// history neither steps nor keeps a redo of it, and the value is
    /// the one the document held.
    #[test]
    fn an_undo_in_the_batch_of_a_placement_change_takes_it_back_before_it_lands() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let slide_x = <pncad::document::Coord<pncad::document::Operand>>::slide(
            pncad::document::TargetAxis::X,
        );
        let mut tool = crate::placement::PlacementEditor::edit(
            driven.app.session.committed_doc(),
            placement(),
        )
        .expect("the startup copy is a placement");
        tool.type_value(slide_x.clone(), crate::test_support::len(0.005));
        let (doc, ev) = driven.app.session.landed_pair().expect("landed");
        let session = &driven.app.session;
        let op = tool
            .offer(doc, ev, session.tol(), |op| session.bundle_door(op))
            .expect("a typed value passes");
        driven.app.tools.open_placement(tool);
        let (states, state) = (
            driven.app.session.history().len(),
            driven.app.session.history().current(),
        );
        driven.app.perform_batch(vec![op, SessionOp::Undo]);
        let history = driven.app.session.history();
        assert_eq!(
            history.len(),
            states,
            "the change never entered the history"
        );
        assert_eq!(history.current(), state);
        assert!(!history.can_redo(), "no redo of a change taken back");
        let doc = driven.app.session.committed_doc();
        let written = match doc.node(placement()).map(|node| node.written(doc)) {
            Some(Node::Place { constraints, .. }) => constraints,
            other => panic!("the startup copy is a placement: {other:?}"),
        };
        assert!(
            written
                .iter()
                .filter_map(|c| c.value())
                .any(|v| v.coord == slide_x && v.by.is_zero()),
            "the slide is as the document held it: {written:?}"
        );
    }

    /// **An edge-on-edge direction mate committed at the panel's own
    /// default sense does not turn its copy over**: the plate placed a
    /// second time, one vertical corner edge of each copy picked, the
    /// panel switched to `direction`, which commits live — the copy moved
    /// into the first copy's space where it stands in another. The
    /// default is the kind's own (`placement::senses`), not a plane's rest
    /// carried across, and the panel names the two senses.
    #[test]
    fn an_edge_direction_mate_at_the_panels_default_keeps_its_copy_upright() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        // The second placement shares the startup copy's source, named as
        // the person names it (VR2).
        let Some(SessionOp::Place { body, target, .. }) = SessionOp::place_where_it_stands(
            driven.app.session.committed_doc(),
            pncad::document::Operand::Node(extrude()),
        ) else {
            panic!("a body in a space")
        };
        driven.perform(SessionOp::Place {
            body,
            target,
            name: Some(pncad::document::VarName::from_static("bracket")),
        });
        let doc = driven.app.session.committed_doc().clone();
        let [copy] = doc
            .placements_of(extrude())
            .into_iter()
            .filter(|&at| at != placement())
            .collect::<Vec<_>>()[..]
        else {
            panic!("the second placement is one more copy")
        };
        let index = driven.on_screen();
        let vertical = |node| {
            index
                .edges_in(node, 0)
                .iter()
                .find(|&&id| {
                    let points = index.edge_polyline_for(id, &crate::display::DisplayView::none());
                    let (a, b) = (points[0], points[points.len() - 1]);
                    points.len() == 2 && (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
                })
                .map(|&id| index.edge_name_of(id).expect("named").clone())
                .expect("the plate draws a vertical edge")
        };
        let name = vertical(copy);
        let edge = |node| {
            Selection::Edge(crate::session::EdgeSelection {
                name: name.clone(),
                node,
                body: 0,
            })
        };
        driven.app.tools.open(crate::tools::ToolKind::Place);
        // The opening pick only chooses the placement.
        driven.click_through(vec![
            edge(copy),
            edge(copy),
            edge(placement()),
            Selection::None,
        ]);
        driven.click("direction");
        let shown: Vec<String> = driven.quiet().into_iter().map(|(text, _)| text).collect();
        assert!(
            shown.iter().any(|t| t == "same")
                && shown.iter().any(|t| t == "opposed")
                && !shown.iter().any(|t| t == "reversed" || t == "flush"),
            "the direction's sense is named by its two values: {shown:?}"
        );
        let mated = |driven: &Driven| {
            matches!(driven.app.session.committed_doc().node(copy), Some(Node::Place { constraints, .. })
                if constraints.iter().any(|c| c.mate().is_some()))
        };
        // The edge's `to` reads the other copy's space: "Into" it, a
        // target change of its own, and the held mate lands after it.
        if !mated(&driven) {
            let doc = driven.app.session.committed_doc();
            let into = format!(
                "Into {}",
                pncad::document::Said(
                    &doc.spoken_space(doc.node_space(placement()).expect("placed")),
                    pncad::document::Speaker::TAG
                )
                .sentence()
            );
            driven.click(&into);
            driven.quiet();
            driven.quiet();
        }
        let (doc, ev) = driven.app.session.landed_pair().expect("landed");
        assert!(
            matches!(doc.node(copy), Some(Node::Place { constraints, .. })
                if constraints.iter().any(|c| c.mate().is_some())),
            "the mate commits: {:?}",
            status(&driven)
        );
        let at = pncad::document::SolvedPoses::of(doc, ev)
            .relative(copy)
            .expect("the copy is solved");
        assert!(
            at.columns[2][2] > 0.999,
            "the copy stands upright, not turned over: {at:?}"
        );
    }

    /// **The selection's verdict speaks from the landed document, not
    /// the shown one**: the standing is asked of the landed run, so a
    /// picked face that no longer resolves names its minting node by
    /// the label that run's ids were read in while a rename is held.
    #[test]
    fn the_selections_verdict_says_the_landed_label_while_a_rename_has_not_landed() {
        let (mut driven, open) = gated();
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: extrude(),
            label: label("landed plate"),
        }]);
        driven.settle();
        // A cap of a cap: a name the extrude never minted, held on the
        // extrude itself, whose verdict names the extrude.
        let gone = crate::session::FaceSelection {
            name: pncad::prelude::StableName {
                kind: pncad::prelude::EntityKind::Face,
                node: extrude(),
                path: vec![pncad::prelude::RoleSeg::Cap(pncad::prelude::CapEnd::End); 2],
            },
            node: extrude(),
            body: 0,
        };
        driven
            .app
            .perform_batch(vec![SessionOp::Select(Selection::Face(gone))]);
        driven.quiet();

        let (drawn, landed) = renamed_behind(&mut driven, &open, extrude());
        let line = drawn
            .iter()
            .map(|(run, _)| run)
            .find(|run| run.starts_with("this face no longer resolves in this evaluation: "))
            .unwrap_or_else(|| panic!("the verdict is drawn: {drawn:?}"));
        assert!(
            line.contains(&landed) && !line.contains("shown plate"),
            "the verdict says the landed label: {line}"
        );
    }

    /// **The profile-on-a-face form, driven through the whole app**
    /// (`SessionOp::DrawOnFace`): on the cylinder of the corpus's
    /// `boss_tangent_by_value`, a boss footprint drawn on a cap's chart,
    /// with the wall picked to trace, runs onto the wall's trace and on
    /// along it.
    mod trace_tool {
        use pncad::document::{
            DrawnOn, LoopProgram, Node, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId,
            SlotId, StepArg, TraceCrossing, TracePassage, TraceSense, TraceStepFault,
        };
        use pncad::geom::SurfaceKind;
        use pncad::geom_core::Point2;
        use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
        use pncad::profile::{Step, Target};
        use pncad::select::{all_faces, all_vertices, vertex_position};

        use super::Driven;
        use crate::pane::create::{NEW_PROFILE_ON_FACE, TRACE_NOTHING, USE_THE_PICKED_FACE};
        use crate::session::{DocSession, FaceSelection, Selection, SessionOp, SketchTraceFault};
        use crate::test_support::{inserted, len, placed};

        /// The cylinder's radius, height, and the boss's reach, back
        /// wall and height, as `boss_tangent_by_value` types them.
        const RADIUS: f64 = 0.5;
        const HEIGHT: f64 = 1.0;
        const REACH: f64 = 1.0;
        const BACK: f64 = -0.25;
        const BOSS_H: f64 = 0.5;

        /// The corpus scene's cylinder, its disc centred `cx` along its
        /// body's `x`, placed in the world: the session, unevaluated
        /// until `pump`ed, its disc and the cylinder.
        fn unpumped(cx: f64) -> (DocSession, RecipeNodeId, RecipeNodeId) {
            let tol = pncad::tolerance::witness();
            let doc = pncad::document::Doc::empty_derived("boss_tangent_by_value", tol);
            let (doc, disc) = inserted(
                &doc,
                Node::Profile(ProfileProgram {
                    loops: vec![LoopProgram::circle(cx, 0.0, RADIUS).expect("a disc")],
                    ids: Vec::new(),
                    on: None,
                }),
                tol,
            );
            let (doc, cylinder) = inserted(
                &doc,
                Node::Extrude {
                    profile: disc.into(),
                    distance: len(HEIGHT),
                },
                tol,
            );
            let (doc, _) = placed(&doc, cylinder, tol);
            (DocSession::inline(doc, tol), disc, cylinder)
        }

        /// [`unpumped`], evaluated.
        fn cylinder(cx: f64) -> (DocSession, RecipeNodeId, RecipeNodeId) {
            let (mut session, disc, cylinder) = unpumped(cx);
            session.pump();
            (session, disc, cylinder)
        }

        /// The cylinder's face on a carrier of `kind`, as a pick on it:
        /// of planes, its cap at `z` (`0`, its start, or its height, its
        /// end), named by the extrude's role; its cylinder, the first
        /// of the two half-walls the disc's split circle sweeps.
        fn face(
            session: &DocSession,
            cylinder: RecipeNodeId,
            kind: SurfaceKind,
            z: f64,
        ) -> FaceSelection {
            let cap = |end| StableName {
                kind: EntityKind::Face,
                node: cylinder,
                path: vec![RoleSeg::Cap(end)],
            };
            let name = match kind {
                SurfaceKind::Plane if z == 0.0 => cap(CapEnd::Start),
                SurfaceKind::Plane => cap(CapEnd::End),
                SurfaceKind::Cylinder => {
                    let (_, ev) = session.landed_pair().expect("the cylinder landed");
                    let caps = [cap(CapEnd::Start), cap(CapEnd::End)];
                    let walls: Vec<_> = all_faces(ev, cylinder)
                        .into_iter()
                        .filter(|name| !caps.contains(name))
                        .collect();
                    let [wall, _] = walls.as_slice() else {
                        panic!("two half-walls besides the caps: {walls:?}")
                    };
                    wall.clone()
                }
                other => unreachable!("the cylinder has no {other:?} face"),
            };
            FaceSelection {
                name,
                node: cylinder,
                body: 0,
            }
        }

        /// The wall and the cap at `z`.
        fn wall_and_cap(
            session: &DocSession,
            cylinder: RecipeNodeId,
            z: f64,
        ) -> [FaceSelection; 2] {
            [
                face(session, cylinder, SurfaceKind::Cylinder, 0.0),
                face(session, cylinder, SurfaceKind::Plane, z),
            ]
        }

        /// **The form, its latches taken from picks of `on` and
        /// `traced`, and the heading against the trace.**
        fn drive(session: DocSession, on: FaceSelection, traced: FaceSelection) -> Driven {
            let mut pane = Driven::with_seams(Vec::new(), |app| app.session = session);
            pane.app.drafts.on_face_open = true;
            pane.settle();
            for (nth, face) in [on, traced].into_iter().enumerate() {
                pane.app
                    .perform_batch(vec![SessionOp::Select(Selection::Face(face))]);
                let at = pane.each(USE_THE_PICKED_FACE);
                assert_eq!(at.len(), 2, "one button per latch");
                pane.click_at(at[nth]);
            }
            pane.click("against");
            pane.quiet();
            pane
        }

        /// The profile the form added: the document's last drawn one.
        fn added(pane: &Driven) -> (RecipeNodeId, ProfileProgram) {
            let doc = pane.app.session.committed_doc();
            doc.ids()
                .into_iter()
                .rev()
                .find_map(|id| match doc.node(id) {
                    Some(Node::Profile(program)) if program.on.is_some() => {
                        Some((id, program.clone()))
                    }
                    _ => None,
                })
                .expect("the form added a drawn profile")
        }

        /// **The boss's footprint**: the form's commit (a real click)
        /// inserts the traced template, and the creation opens it in
        /// the editor. The footprint is then written into the editor's
        /// draft directly, standing in for typing each number: the
        /// start moves to `(0, BACK)`, the run along the trace becomes
        /// `REACH`, and a corner at `(REACH, BACK)` is inserted before
        /// home. The draft is offered as a field's commit offers it
        /// ([`Driven::settle_draft`]) and lands as one edit. The trace's
        /// two steps follow row 1. Answers the profile.
        fn add(pane: &mut Driven) -> RecipeNodeId {
            pane.click(NEW_PROFILE_ON_FACE);
            pane.quiet();
            let (profile, _) = added(pane);
            let session = &pane.app.session;
            let edit = pane
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("the creation opened the editor");
            assert_eq!(edit.node, profile, "on the traced profile");
            edit.set_step(session.doc(), (0, 0), Step::At(Point2::new(0.0, BACK)));
            edit.set_step(session.doc(), (0, 4), Step::Line(REACH));
            edit.edit_row(
                0,
                crate::drafts::RowEdit::Insert {
                    at: 5,
                    step: Step::LineTo(Target::Point(Point2::new(REACH, BACK))),
                },
                crate::props::Notation::CANONICAL,
            )
            .expect("finite");
            pane.settle_draft();
            profile
        }

        /// The footprint added, and the profile extruded `BOSS_H`: the
        /// boss.
        fn boss(pane: &mut Driven, cylinder: RecipeNodeId) -> RecipeNodeId {
            let profile = add(pane);
            pane.app.perform_batch(vec![SessionOp::AddExtrude {
                profile,
                distance: len(BOSS_H),
            }]);
            pane.quiet();
            let doc = pane.app.session.committed_doc();
            doc.ids()
                .into_iter()
                .rev()
                .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })) && id != cylinder)
                .expect("the boss extrude")
        }

        /// `node`'s least `x`, `y` and `z`, as it landed.
        fn extent(pane: &Driven, node: RecipeNodeId) -> [f64; 3] {
            let (_, ev) = pane.app.session.landed_pair().expect("landed");
            assert!(
                ev.node_error(node).is_none(),
                "{node:?} builds: {:?}",
                ev.node_error(node).map(|e| e.kind.to_string())
            );
            let at: Vec<_> = all_vertices(ev, node)
                .iter()
                .map(|v| vertex_position(ev, node, v).expect("a vertex"))
                .collect();
            [
                at.iter().map(|p| p.x).fold(f64::INFINITY, f64::min),
                at.iter().map(|p| p.y).fold(f64::INFINITY, f64::min),
                at.iter().map(|p| p.z).fold(f64::INFINITY, f64::min),
            ]
        }

        /// `value` written into `node`'s slot `wanted` picks.
        fn set(
            pane: &mut Driven,
            node: RecipeNodeId,
            wanted: impl Fn(&SlotId) -> bool,
            value: f64,
        ) {
            let slot = crate::props::slot_rows(pane.app.session.committed_doc(), node)
                .into_iter()
                .map(|row| row.slot)
                .find(|slot| wanted(slot))
                .expect("the node carries the slot");
            pane.app.perform_batch(vec![SessionOp::SetSlot {
                node,
                slot,
                value: crate::props::SlotValue::Continuous(value),
            }]);
            pane.quiet();
        }

        fn arg(want: StepArg) -> impl Fn(&SlotId) -> bool {
            move |slot| matches!(slot, SlotId::Profile { arg, .. } if *arg == want)
        }

        fn near(a: f64, b: f64, what: &str) {
            assert!((a - b).abs() < 1e-9, "{what}: {a} against {b}");
        }

        /// **The gesture writes the document's trace steps, and the boss
        /// follows the wall.** The trace shown is the wall's circle, its
        /// tangent across the radius. The program is drawn on a frame and
        /// traces one face; after the authored heading its chain runs
        /// `line_to` the first crossing out of the wall and heads
        /// `along_trace` against it, so the one direction written is the
        /// authored one. Drawn on the bottom cap's chart, whose `y` is the
        /// space's `−y`, and extruded, the boss stands outward below the
        /// base, its wall at `y = −r`; the radius typed again, it stands at
        /// the new one. The door's proof of the tangency, and the chart on
        /// the top cap and off the origin, are `editor-core`'s rows
        /// (`intent_s6_e_traced_on_a_face`).
        #[test]
        fn the_gesture_writes_the_trace_steps_and_the_boss_follows_the_wall() {
            let (session, disc, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let mut pane = drive(session, bottom, wall);
            let shown = pane
                .app
                .drafts
                .trace_shown
                .as_ref()
                .expect("the trace is read");
            let marks = &shown
                .read
                .as_ref()
                .expect("the cap's plane cuts the wall")
                .marks;
            assert!(!marks.marks.is_empty(), "the trace draws points");
            for mark in &marks.marks {
                let (p, t) = (mark.at, mark.tangent);
                assert!(
                    ((p.x * p.x + p.y * p.y).sqrt() - RADIUS).abs() < 1e-9
                        && (p.x * t.x + p.y * t.y).abs() < 1e-9,
                    "a point of the circle, its tangent across the radius: {mark:?}"
                );
            }
            let boss = boss(&mut pane, cylinder);
            let (_, program) = added(&pane);
            let Some(DrawnOn { faces, .. }) = &program.on else {
                unreachable!("found drawn")
            };
            assert_eq!(faces.len(), 1, "one traced face");
            let [LoopProgram::Chain(steps)] = program.loops.as_slice() else {
                panic!("one chain: {:?}", program.loops)
            };
            assert!(
                matches!(
                    steps[2],
                    ProgramStep::LineTo(ProgramTarget::OnTrace { face: 0, crossing })
                        if crossing == TraceCrossing::first(TracePassage::Leave)
                ) && matches!(
                    steps[3],
                    ProgramStep::AlongTrace {
                        sense: TraceSense::Against
                    }
                ),
                "the trace's two steps follow row 2: {steps:?}"
            );
            assert_eq!(
                steps
                    .iter()
                    .filter(|s| matches!(s, ProgramStep::Toward { .. } | ProgramStep::Angle(_)))
                    .count(),
                1,
                "the one heading written is the authored one: {steps:?}"
            );
            let [_, y, z] = extent(&pane, boss);
            near(y, -RADIUS, "the boss's wall is at the radius");
            near(z, -BOSS_H, "the boss stands outward of the bottom cap");

            set(&mut pane, disc, arg(StepArg::Radius), 0.625);
            near(
                extent(&pane, boss)[1],
                -0.625,
                "the boss's wall follows the radius",
            );
        }

        /// **A traced profile opens in the profile editor, and a number
        /// edited beside its trace steps commits keeping them.** Selected,
        /// the boss footprint's program is held as written: the editor
        /// shows the run onto the wall and the heading along it in words,
        /// says the viewport keeps the committed profile, and holds the
        /// other steps as views. Its far corner moved and applied, the
        /// edit is one `SetProgram` keeping every step, the two trace
        /// steps among them as written, and the profile still evaluates.
        #[test]
        fn a_traced_profile_opens_in_the_editor_and_an_edit_keeps_its_trace_steps() {
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let mut pane = drive(session, bottom, wall);
            add(&mut pane);
            let (profile, before) = added(&pane);
            pane.app
                .perform_batch(vec![SessionOp::Select(Selection::Node(profile))]);
            let painted: Vec<String> = pane.quiet().into_iter().map(|(run, _)| run).collect();
            assert!(
                !painted.iter().any(|run| run.contains("cannot hold")),
                "the editor holds the traced profile: {painted:?}"
            );
            assert!(
                painted
                    .iter()
                    .any(|run| run.contains("until it leaves traced face 0")),
                "the run onto the trace is shown as written: {painted:?}"
            );
            assert!(
                painted
                    .iter()
                    .any(|run| run.contains("along the trace, against it")),
                "the heading along the trace is shown as written: {painted:?}"
            );
            let corner = Step::LineTo(Target::Point(Point2::new(REACH, BACK - 0.05)));
            let session = &pane.app.session;
            let edit = pane.app.drafts.profile_edit.as_mut().expect("held");
            assert!(
                matches!(edit.step_at(session.doc(), (0, 5)), Step::LineTo(Target::Point(p)) if p.x == REACH && p.y == BACK),
                "the far corner is a view at plain numbers"
            );
            edit.set_step(session.doc(), (0, 5), corner);
            let op = SessionOp::EditProfile {
                node: profile,
                base: edit.base().clone(),
                loops: edit.programs().expect("a program's shape"),
                ids: edit.ids(),
            };
            let out = pane.app.session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            assert!(
                matches!(
                    out.committed.as_slice(),
                    [pncad::document::DocEdit::SetProgram { ids, .. }] if *ids == before.kept_in_place()
                ),
                "one whole-program edit keeping every step: {:?}",
                out.committed
            );
            pane.quiet();
            let (_, after) = added(&pane);
            let ([LoopProgram::Chain(was)], [LoopProgram::Chain(now)]) =
                (before.loops.as_slice(), after.loops.as_slice())
            else {
                panic!("one chain each")
            };
            assert_eq!(now[2..4], was[2..4], "the trace steps are kept as written");
            let far_y = crate::props::slot_rows(pane.app.session.committed_doc(), profile)
                .into_iter()
                .find(|row| {
                    row.slot
                        == SlotId::Profile {
                            loop_: 0,
                            step: 5,
                            arg: StepArg::TargetY,
                        }
                })
                .and_then(|row| row.value.ok()?.one().map(|value| value.as_f64()));
            assert_eq!(far_y, Some(BACK - 0.05), "the moved corner landed");
            let (_, ev) = pane.app.session.landed_pair().expect("landed");
            assert!(
                ev.node_error(profile).is_none(),
                "the edited profile evaluates: {:?}",
                ev.node_error(profile).map(|e| e.kind.to_string())
            );
        }

        fn far_corner(
            pane: &Driven,
            profile: RecipeNodeId,
            arg: StepArg,
        ) -> (Option<f64>, Option<String>) {
            crate::props::slot_rows(pane.app.session.doc(), profile)
                .into_iter()
                .find(|row| {
                    row.slot
                        == SlotId::Profile {
                            loop_: 0,
                            step: 5,
                            arg,
                        }
                })
                .map(|row| {
                    (
                        row.value.ok().and_then(|v| v.one()).map(|v| v.as_f64()),
                        row.source,
                    )
                })
                .unwrap_or((None, None))
        }

        /// **A traced profile whose far corner `w` drives, edited in the
        /// editor**: the boss footprint traced off the wall, the corner's y
        /// moved and landed keeping the trace steps, ids and the driver, undo
        /// and redo, then `w` dragged over an untouched draft and over one
        /// holding an edit.
        #[test]
        fn a_traced_driven_profile_edit_lands_undoes_redoes_and_follows_its_variable() {
            use pncad::document::{Dimension, FreeVar, VarName};
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let mut pane = drive(session, bottom, wall);
            let profile = add(&mut pane);
            pane.app.perform_batch(vec![
                SessionOp::DeclareVar {
                    name: VarName::from_static("w"),
                    value: FreeVar::continuous(Dimension::Length, REACH),
                },
                SessionOp::SetSlotExpression {
                    node: profile,
                    slot: SlotId::Profile {
                        loop_: 0,
                        step: 5,
                        arg: StepArg::TargetX,
                    },
                    text: "w".to_owned(),
                },
                SessionOp::Select(Selection::Node(profile)),
            ]);
            pane.quiet();
            let w = pane.app.session.committed_doc().var_named("w").expect("w");
            let (_, before) = added(&pane);
            {
                let session = &pane.app.session;
                let edit = pane.app.drafts.profile_edit.as_mut().expect("held");
                edit.set_step(
                    session.doc(),
                    (0, 5),
                    Step::LineTo(Target::Point(Point2::new(REACH, BACK - 0.05))),
                );
            }
            pane.settle_draft();
            let (_, after) = added(&pane);
            let ([LoopProgram::Chain(was)], [LoopProgram::Chain(now)]) =
                (before.loops.as_slice(), after.loops.as_slice())
            else {
                panic!("one chain each")
            };
            assert_eq!(now[2..4], was[2..4], "trace steps kept");
            assert_eq!(after.ids, before.ids, "ids kept");
            let (_, xs) = far_corner(&pane, profile, StepArg::TargetX);
            let (y, _) = far_corner_y(&pane, profile);
            assert_eq!(
                xs.as_deref(),
                Some("w"),
                "the driven x keeps its expression"
            );
            assert_eq!(y, Some(BACK - 0.05));
            let (_, ev) = pane.app.session.landed_pair().expect("landed");
            assert!(
                ev.node_error(profile).is_none(),
                "{:?}",
                ev.node_error(profile).map(|e| e.kind.to_string())
            );
            pane.app.perform_batch(vec![SessionOp::Undo]);
            pane.quiet();
            assert_eq!(far_corner_y(&pane, profile).0, Some(BACK));
            pane.app.perform_batch(vec![SessionOp::Redo]);
            pane.quiet();
            assert_eq!(far_corner_y(&pane, profile).0, Some(BACK - 0.05));
            // Drag w over the untouched draft.
            pane.app.perform_batch(vec![
                SessionOp::BeginVariableGesture { var: w },
                SessionOp::PreviewVariableGesture {
                    var: w,
                    value: REACH + 0.1,
                },
            ]);
            pane.quiet();
            let edit = pane
                .app
                .drafts
                .profile_edit
                .as_ref()
                .expect("held through drag");
            let view = edit.step_at(pane.app.session.doc(), (0, 5));
            assert!(matches!(view, Step::LineTo(Target::Point(p)) if p.x == REACH + 0.1));
            pane.app
                .perform_batch(vec![SessionOp::CommitVariableGesture { var: w }]);
            pane.quiet();
            // A draft holding an edit, then a drag.
            {
                let session = &pane.app.session;
                let edit = pane.app.drafts.profile_edit.as_mut().expect("held");
                edit.set_step(
                    session.doc(),
                    (0, 5),
                    Step::LineTo(Target::Point(Point2::new(REACH + 0.1, BACK - 0.1))),
                );
            }
            pane.app.perform_batch(vec![
                SessionOp::BeginVariableGesture { var: w },
                SessionOp::PreviewVariableGesture {
                    var: w,
                    value: REACH + 0.2,
                },
            ]);
            pane.quiet();
            let edit = pane
                .app
                .drafts
                .profile_edit
                .as_ref()
                .expect("held through drag");
            let view = edit.step_at(pane.app.session.doc(), (0, 5));
            assert!(
                matches!(view, Step::LineTo(Target::Point(p)) if p.x == REACH + 0.2 && p.y == BACK - 0.1)
            );
            pane.app
                .perform_batch(vec![SessionOp::CommitVariableGesture { var: w }]);
            pane.quiet();
            pane.settle_draft();
            let (_, xs) = far_corner(&pane, profile, StepArg::TargetX);
            assert_eq!(xs.as_deref(), Some("w"));
            assert_eq!(far_corner_y(&pane, profile).0, Some(BACK - 0.1));
        }

        fn far_corner_y(pane: &Driven, profile: RecipeNodeId) -> (Option<f64>, Option<String>) {
            far_corner(pane, profile, StepArg::TargetY)
        }

        /// **A trace step's neighbour removed or moved is held and said**:
        /// removing the heading before the trace run, swapping the run up,
        /// or removing it changes what the run reads; the editor holds the
        /// change and says why, and the committed profile still evaluates.
        #[test]
        fn a_structural_edit_around_a_trace_step_is_held_and_said() {
            for (name, edit_of) in [
                ("remove heading row 1", crate::drafts::RowEdit::Remove(1)),
                (
                    "move row 1 down past the trace run",
                    crate::drafts::RowEdit::Move(1, 2),
                ),
                (
                    "remove the trace run row 2",
                    crate::drafts::RowEdit::Remove(2),
                ),
            ] {
                let (session, _, cylinder) = cylinder(0.0);
                let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
                let mut pane = drive(session, bottom, wall);
                let profile = add(&mut pane);
                pane.app
                    .perform_batch(vec![SessionOp::Select(Selection::Node(profile))]);
                pane.quiet();
                pane.app
                    .drafts
                    .profile_edit
                    .as_mut()
                    .expect("held")
                    .edit_row(0, edit_of, crate::props::Notation::CANONICAL)
                    .expect("no row made");
                let painted: Vec<String> = pane.quiet().into_iter().map(|(run, _)| run).collect();
                let state = pane.app.session.history().current();
                pane.settle_draft();
                let moved = pane.app.session.history().current() != state;
                let (_, ev) = pane.app.session.landed_pair().expect("landed");
                let err = ev.node_error(profile).map(|e| e.kind.to_string());
                assert!(
                    painted
                        .iter()
                        .any(|run| run.starts_with(crate::pane::profile::PENDING)),
                    "[{name}] the editor says why it holds the change: {painted:?}"
                );
                assert!(
                    !moved,
                    "[{name}] a profile the evaluation refuses was committed"
                );
                assert_eq!(err, None, "[{name}] the committed profile still evaluates");
            }
        }

        /// **A trace refused in the pane writes nothing; a traced wall is
        /// then shown, and its profile undoes, redoes and persists.** The
        /// top cap traced on the bottom cap's chart, whose plane misses
        /// it: the pane says the trace's own refusal and nothing is
        /// written. Moved to the wall, the trace shows and still nothing
        /// is written until Add, which is one undoable step and reopens
        /// from a save as it was written.
        #[test]
        fn a_trace_refused_in_the_pane_writes_nothing_and_an_added_one_persists() {
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let top = face(&session, cylinder, SurfaceKind::Plane, HEIGHT);
            let before = session.committed_doc().clone();
            let undo = session.history().can_undo();
            let mut pane = drive(session, bottom, top);
            let shown = pane.app.drafts.trace_shown.as_ref().expect("read");
            let Err(fault @ SketchTraceFault::Trace(_)) = &shown.read else {
                panic!("the trace refuses: {:?}", shown.read)
            };
            let said = format!("the trace: {fault}");
            let painted = pane.quiet();
            assert!(
                painted.iter().any(|(run, _)| *run == said),
                "the pane says {said:?}: {painted:?}"
            );
            assert!(
                *pane.app.session.committed_doc() == before,
                "a refused trace writes nothing"
            );

            let doc = pane.app.session.doc().clone();
            crate::drafts::latch(&mut pane.app.drafts.trace_face, &doc, &wall);
            pane.quiet();
            assert!(
                pane.app
                    .drafts
                    .trace_shown
                    .as_ref()
                    .is_some_and(|s| s.read.is_ok()),
                "the wall's trace shows"
            );
            assert!(
                *pane.app.session.committed_doc() == before,
                "a shown trace writes nothing"
            );
            assert_eq!(pane.app.session.history().can_undo(), undo);
            pane.click(NEW_PROFILE_ON_FACE);
            pane.quiet();
            let after = pane.app.session.committed_doc().clone();
            assert!(after != before, "the commit writes the profile");
            pane.app.perform_batch(vec![SessionOp::Undo]);
            pane.quiet();
            assert!(
                *pane.app.session.committed_doc() == before,
                "one undo takes it back"
            );
            pane.app.perform_batch(vec![SessionOp::Redo]);
            pane.quiet();
            assert!(
                *pane.app.session.committed_doc() == after,
                "and redo restores it"
            );
            let dir = std::env::temp_dir().join(format!("trace-tool-{}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("a scratch directory");
            let path = dir.join("doc.pncad");
            let tol = pane.app.session.tol();
            crate::docio::save(
                &path,
                pane.app.session.committed_doc(),
                pncad::workspace::Replaces::Overwrite,
                &[],
                pncad::workspace::Missing::Refuse,
                tol,
            )
            .expect("saves");
            let reopened = crate::docio::open(&path, tol).expect("reopens").0;
            assert!(*reopened.doc() == after, "a save reopens as written");
        }

        /// **The face to trace is kept for one profile**: latched and
        /// committed, the form closes and lets it go, so the reopened
        /// form traces nothing and offers no branch rows; latched again,
        /// it offers them, and its own button lets it go.
        #[test]
        fn a_committed_trace_is_let_go_and_the_reopened_form_traces_nothing() {
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let mut pane = drive(session, bottom, wall.clone());
            pane.click(NEW_PROFILE_ON_FACE);
            pane.quiet();
            assert!(!pane.app.drafts.on_face_open, "the commit closes the form");
            assert!(
                pane.app.drafts.trace_face.is_none(),
                "and lets the face to trace go"
            );
            pane.app.drafts.on_face_open = true;
            let painted = pane.quiet();
            assert!(
                !painted.iter().any(|(run, _)| run == "to crossing"),
                "no branch rows without a face to trace: {painted:?}"
            );
            let doc = pane.app.session.doc().clone();
            crate::drafts::latch(&mut pane.app.drafts.trace_face, &doc, &wall);
            let painted = pane.quiet();
            assert!(
                painted.iter().any(|(run, _)| run == "to crossing"),
                "a latched face to trace offers its branches: {painted:?}"
            );
            pane.click(TRACE_NOTHING);
            pane.quiet();
            assert!(
                pane.app.drafts.trace_face.is_none(),
                "its own button lets it go"
            );
        }

        /// **The wall picked to draw on is no plane**: it has no chart,
        /// which the trace's read refuses, so the form does not latch it,
        /// by pick or by button, and says it is curved. Latched then as
        /// the face to trace, the wall is traced from no plane, so no
        /// trace is read.
        #[test]
        fn a_wall_picked_to_draw_on_is_refused_as_no_plane() {
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, _] = wall_and_cap(&session, cylinder, 0.0);
            let read = session.sketch_trace(&wall, &wall);
            assert!(
                matches!(
                    &read,
                    Err(SketchTraceFault::Trace(fault))
                        if matches!(
                            &**fault,
                            pncad::trace::SketchTraceError::Read(kind)
                                if matches!(**kind, pncad::document::NodeErrorKind::PoseRead { .. })
                        )
                ),
                "a wall has no chart to trace on: {:?}",
                read.err()
            );
            let mut pane = Driven::with_seams(Vec::new(), |app| app.session = session);
            pane.app.drafts.on_face_open = true;
            pane.settle();
            pane.click(crate::pane::create::ADD_FEATURE);
            pane.app
                .perform_batch(vec![SessionOp::Select(Selection::Face(wall.clone()))]);
            let at = pane.each(USE_THE_PICKED_FACE);
            assert_eq!(at.len(), 2, "one button per latch");
            pane.click_at(at[0]);
            let said = pane.quiet();
            assert!(
                pane.app.drafts.on_face.is_none(),
                "the wall is not latched to draw on"
            );
            assert!(
                said.iter()
                    .any(|(run, _)| run == crate::pane::create::CURVED_FACE_PICKED),
                "{said:?}"
            );
            let at = pane.each(USE_THE_PICKED_FACE);
            pane.click_at(at[1]);
            pane.quiet();
            assert_eq!(
                pane.app
                    .drafts
                    .trace_face
                    .as_ref()
                    .map(crate::tree::HeldPick::face),
                Some(&wall),
                "the wall is latched to trace"
            );
            assert!(
                pane.app.drafts.on_face.is_none() && pane.app.drafts.trace_shown.is_none(),
                "with no face drawn on, no trace is read"
            );
        }

        /// **A curved wall latched as the face to trace is no refused
        /// pick**: selected, the form says it is curved; latched by the
        /// trace's button while still selected, the notice goes.
        #[test]
        fn a_wall_latched_to_trace_no_longer_says_it_is_curved() {
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let mut pane = Driven::with_seams(Vec::new(), |app| app.session = session);
            pane.app.drafts.on_face_open = true;
            pane.settle();
            pane.click(crate::pane::create::ADD_FEATURE);
            let curved = |said: &[(String, egui::Rect)]| {
                said.iter()
                    .any(|(run, _)| run == crate::pane::create::CURVED_FACE_PICKED)
            };
            pane.app
                .perform_batch(vec![SessionOp::Select(Selection::Face(bottom))]);
            pane.quiet();
            pane.app
                .perform_batch(vec![SessionOp::Select(Selection::Face(wall.clone()))]);
            let said = pane.quiet();
            assert!(
                curved(&said),
                "the wall selected says it is curved: {said:?}"
            );
            let at = pane.each(USE_THE_PICKED_FACE);
            assert_eq!(at.len(), 2, "one button per latch");
            pane.click_at(at[1]);
            let said = pane.quiet();
            assert_eq!(
                pane.app
                    .drafts
                    .trace_face
                    .as_ref()
                    .map(crate::tree::HeldPick::face),
                Some(&wall),
                "the wall is the face to trace"
            );
            assert!(
                !curved(&said),
                "and, latched, says no more it is curved: {said:?}"
            );
        }

        /// **The trace is drawn on the face drawn on, and the editor's
        /// preview of the profile the form adds stands there too**: on
        /// the cylinder's top cap, off its space's `xy`, the trace's
        /// points lie on the wall's rim at the cap's height, in the plane
        /// the added profile's committed drawing stands on, which is the
        /// plane the app draws the edit preview on.
        #[test]
        fn a_trace_and_the_edit_preview_stand_on_the_face_drawn_on() {
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, _] = wall_and_cap(&session, cylinder, 0.0);
            let top = face(&session, cylinder, SurfaceKind::Plane, HEIGHT);
            let mut pane = drive(session, top, wall);
            let display = pane.app.display_view();
            let preview = pane
                .app
                .traced_preview(&display)
                .expect("the trace is drawn");
            assert!(!preview.loops.is_empty(), "the trace draws points");
            for tick in preview.loops.iter().map(|lp| lp.drawn_on(&preview.plane)) {
                let [a, b] = tick[..] else {
                    panic!("a tick is one leg: {tick:?}")
                };
                // The tick's middle is its point.
                let p = a + (b - a) * 0.5;
                assert!(
                    (p.z - HEIGHT).abs() < 1e-9
                        && ((p.x * p.x + p.y * p.y).sqrt() - RADIUS).abs() < 1e-9,
                    "a trace point on the top rim: {p:?}"
                );
            }
            pane.click(NEW_PROFILE_ON_FACE);
            pane.quiet();
            let (profile, _) = added(&pane);
            let edit = pane
                .app
                .drafts
                .profile_edit
                .as_ref()
                .expect("the editor opened");
            assert_eq!(edit.node, profile, "on the added profile");
            let edited = pane
                .app
                .edited_plane(profile, &pane.app.display_view())
                .expect("the profile's plane is known");
            let (doc, ev) = pane.app.session.landed_pair().expect("landed");
            let drawn = crate::sketch::committed(doc, ev, 1e-4, None)
                .drawn
                .into_iter()
                .find(|drawing| drawing.node == profile)
                .expect("the profile is drawn");
            assert!(
                (edited.origin().z - HEIGHT).abs() < 1e-9
                    && (edited.origin() - drawn.plane.origin()).norm() < 1e-12
                    && (edited.normal().get() - drawn.plane.normal().get()).norm() < 1e-12,
                "the edit preview is drawn on the cap, where the profile is: {edited:?}"
            );
        }

        /// **With no face picked to trace, the form draws an empty
        /// profile on the face's chart**: one profile in the cylinder's
        /// space, tracing nothing, which the editor then fills.
        #[test]
        fn with_nothing_to_trace_the_form_draws_an_empty_profile_on_the_face() {
            let (session, _, cylinder) = cylinder(0.0);
            let [_, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let mut pane = Driven::with_seams(Vec::new(), |app| app.session = session);
            pane.app.drafts.on_face_open = true;
            pane.settle();
            pane.app
                .perform_batch(vec![SessionOp::Select(Selection::Face(bottom))]);
            let at = pane.each(USE_THE_PICKED_FACE);
            pane.click_at(at[0]);
            pane.quiet();
            assert!(pane.app.drafts.trace_shown.is_none(), "no trace is read");
            pane.click(NEW_PROFILE_ON_FACE);
            pane.quiet();
            let (profile, program) = added(&pane);
            let doc = pane.app.session.committed_doc();
            let Some(DrawnOn { frame, faces }) = &program.on else {
                unreachable!("found drawn")
            };
            assert!(
                program.loops.is_empty() && faces.is_empty(),
                "an empty profile tracing nothing: {program:?}"
            );
            assert!(
                matches!(
                    doc.var(*frame).and_then(|v| v.def().pose()),
                    Some(pncad::document::pose::PoseDef::FaceChart { .. })
                ),
                "drawn on the face's chart"
            );
            assert_eq!(
                doc.node_space(profile),
                doc.node_space(cylinder),
                "in the cylinder's space"
            );
        }

        /// **A face clicked while the form is open is the face drawn on**,
        /// with no button pressed, and each flat face clicked re-points
        /// it; a curved face says it is curved and latches nothing; an
        /// edge clicked says it is not a face while nothing is latched,
        /// and says nothing once a face is.
        #[test]
        fn a_face_picked_while_the_form_is_open_is_latched() {
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let top = face(&session, cylinder, SurfaceKind::Plane, 1.0);
            let rim = {
                let (_, ev) = session.landed_pair().expect("landed");
                pncad::select::all_edges(ev, cylinder)
                    .into_iter()
                    .next()
                    .expect("the cylinder has edges")
            };
            let edge = Selection::Edge(crate::session::EdgeSelection {
                name: rim,
                node: cylinder,
                body: 0,
            });
            let mut pane = Driven::with_seams(Vec::new(), |app| app.session = session);
            pane.app.drafts.on_face_open = true;
            pane.settle();
            let latched = |pane: &Driven| {
                pane.app
                    .drafts
                    .on_face
                    .as_ref()
                    .map(crate::tree::HeldPick::face)
                    .cloned()
            };
            let edge_said = |said: &[(String, egui::Rect)]| {
                said.iter()
                    .any(|(run, _)| run == "an edge is picked: pick a face")
            };
            pane.app
                .perform_batch(vec![SessionOp::Select(edge.clone())]);
            let said = pane.quiet();
            assert!(
                edge_said(&said),
                "an edge pick says it is not a face: {said:?}"
            );
            assert_eq!(latched(&pane), None, "an edge latches nothing");
            pane.app
                .perform_batch(vec![SessionOp::Select(Selection::Face(bottom.clone()))]);
            pane.quiet();
            assert_eq!(
                latched(&pane),
                Some(bottom.clone()),
                "the face picked is latched with no button pressed"
            );
            pane.app
                .perform_batch(vec![SessionOp::Select(Selection::Face(wall))]);
            let said = pane.quiet();
            assert_eq!(
                latched(&pane),
                Some(bottom.clone()),
                "a curved face latches nothing"
            );
            assert!(
                said.iter()
                    .any(|(run, _)| run == crate::pane::create::CURVED_FACE_PICKED),
                "and says it is curved: {said:?}"
            );
            pane.app
                .perform_batch(vec![SessionOp::Select(Selection::Face(top.clone()))]);
            pane.quiet();
            assert_eq!(
                latched(&pane),
                Some(top.clone()),
                "a second flat face re-points it"
            );
            pane.app
                .perform_batch(vec![SessionOp::Follow(Selection::Face(bottom))]);
            pane.quiet();
            assert_eq!(latched(&pane), Some(top), "a link followed is no pick");
            pane.app.perform_batch(vec![SessionOp::Select(edge)]);
            let said = pane.quiet();
            assert!(
                !edge_said(&said),
                "an edge picked once a face is latched says nothing: {said:?}"
            );
            assert!(pane.app.drafts.trace_face.is_none(), "nor fills the trace");
        }

        /// **A face selected when the form opens is the face drawn on**,
        /// and the form says so; closed and opened again on another face,
        /// it draws on that one.
        #[test]
        fn a_form_opened_on_a_selected_face_latches_it_each_time() {
            let (session, _, cylinder) = cylinder(0.0);
            let [_, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let top = face(&session, cylinder, SurfaceKind::Plane, 1.0);
            let mut pane = Driven::with_seams(Vec::new(), |app| app.session = session);
            pane.settle();
            let latched = |pane: &Driven| {
                pane.app
                    .drafts
                    .on_face
                    .as_ref()
                    .map(crate::tree::HeldPick::face)
                    .cloned()
            };
            for face in [bottom, top] {
                pane.app
                    .perform_batch(vec![SessionOp::Select(Selection::Face(face.clone()))]);
                pane.quiet();
                assert!(!pane.app.drafts.on_face_open, "premise: closed");
                pane.click(crate::pane::create::ADD_FEATURE);
                pane.click(crate::pane::create::NEW_PROFILE_ON_FACE_DOOR);
                let said = pane.quiet();
                assert_eq!(
                    latched(&pane),
                    Some(face.clone()),
                    "opened on it, it is latched"
                );
                assert!(
                    said.iter()
                        .any(|(run, _)| run.contains(crate::pane::create::SELECTED_FACE_LATCHED)),
                    "and the form says so: {said:?}"
                );
                pane.click(NEW_PROFILE_ON_FACE);
                pane.quiet();
                let (profile, _) = added(&pane);
                assert!(pane.app.session.committed_doc().node(profile).is_some());
            }
        }

        /// **A crossing the piece does not make builds, and refuses on
        /// the profile naming it**: the piece up from inside the disc
        /// enters the wall never.
        #[test]
        fn a_crossing_the_piece_does_not_make_refuses_on_the_profile() {
            let crossing = TraceCrossing::first(TracePassage::Enter);
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let mut pane = drive(session, bottom, wall);
            pane.app.drafts.trace_gesture.crossing = crossing;
            pane.click(NEW_PROFILE_ON_FACE);
            pane.quiet();
            let (profile, _) = added(&pane);
            let (_, ev) = pane.app.session.landed_pair().expect("landed");
            assert!(
                matches!(
                    ev.node_error(profile).map(|e| &e.kind),
                    Some(pncad::document::NodeErrorKind::Trace(refusal))
                        if refusal.fault == TraceStepFault::NoSuchCrossing { crossing, found: 0 }
                ),
                "{:?}",
                ev.node_error(profile).map(|e| e.kind.to_string())
            );
        }

        /// **Nothing landed, no trace**: a session that has evaluated
        /// nothing says so rather than reading a stale evaluation.
        #[test]
        fn a_trace_before_any_landing_is_unevaluated() {
            let (probe, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&probe, cylinder, 0.0);
            let (session, _, _) = unpumped(0.0);
            assert!(matches!(
                session.sketch_trace(&bottom, &wall),
                Err(SketchTraceFault::Unevaluated)
            ));
        }

        /// **The trace's crossing field steps by one by key and by drag.**
        #[test]
        fn the_trace_crossing_steps_by_one_by_key_and_by_drag() {
            let (session, _, cylinder) = cylinder(0.0);
            let [wall, bottom] = wall_and_cap(&session, cylinder, 0.0);
            let mut pane = drive(session, bottom, wall);
            let nth = |pane: &Driven| pane.app.drafts.trace_gesture.crossing.nth;
            assert_eq!(nth(&pane), 1, "the premise");
            let at = super::count_drive::beside(&mut pane, "to crossing");
            super::count_drive::bump(&mut pane, at);
            assert_eq!(nth(&pane), 2, "one key is the next crossing");
            pane.app.drafts.trace_gesture.crossing.nth = 1;
            pane.quiet();
            // Ten points: a tick of one runs into the cap of four, a
            // tenth-of-one tick moves it by one at most.
            super::count_drive::drag(&mut pane, at, 10);
            assert_eq!(nth(&pane), 4, "a ten-point drag reaches the last crossing");
        }
    }

    /// **Edits held over a profile whose arguments a variable drives**:
    /// the plate fixture with its far corners' x read off `w`.
    mod held_driven_profile {
        use eframe::egui;
        use pncad::document::{Dimension, FreeVar, RecipeNodeId, SlotId, StepArg, VarId, VarName};
        use pncad::geom_core::Point2;
        use pncad::profile::{Step, Target};

        use super::{Driven, startup_node};
        use crate::session::{Selection, SessionOp};

        fn profile() -> RecipeNodeId {
            startup_node(0)
        }

        fn outline(step: u32, arg: StepArg) -> SlotId {
            SlotId::Profile {
                loop_: 0,
                step,
                arg,
            }
        }

        /// The plate fixture with both far corners' x driven by `w`.
        fn driven_plate() -> Driven {
            let mut driven = Driven::with(vec![
                SessionOp::DeclareVar {
                    name: VarName::from_static("w"),
                    value: FreeVar::continuous(Dimension::Length, 0.07),
                },
                SessionOp::SetSlotExpression {
                    node: profile(),
                    slot: outline(1, StepArg::TargetX),
                    text: "w".to_owned(),
                },
                SessionOp::SetSlotExpression {
                    node: profile(),
                    slot: outline(2, StepArg::TargetX),
                    text: "w".to_owned(),
                },
                SessionOp::Select(Selection::Node(profile())),
            ]);
            driven.quiet();
            driven
        }

        fn w(driven: &Driven) -> VarId {
            driven
                .app
                .session
                .committed_doc()
                .var_named("w")
                .expect("w declared")
        }

        fn perform(driven: &mut Driven, op: SessionOp) {
            let out = driven.app.session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }

        fn held_point(driven: &Driven, step: usize) -> Point2<f64> {
            match driven
                .app
                .drafts
                .profile_edit
                .as_ref()
                .expect("held")
                .step_at(driven.app.session.doc(), (0, step))
            {
                Step::At(p) | Step::LineTo(Target::Point(p)) => p,
                other => panic!("{other:?}"),
            }
        }

        /// The x the viewport draws for the outline's `step`, derived as
        /// `ViewerApp::update` derives it: the draft's number while the
        /// edit door previews, else the landed document's reading.
        fn drawn_x(driven: &Driven, step: usize) -> f64 {
            if driven.app.drafts.profile_edit.is_some() {
                held_point(driven, step).x
            } else {
                driven
                    .row(profile(), outline(step as u32, StepArg::TargetX))
                    .value
                    .expect("reads")
                    .one()
                    .expect("one value")
                    .as_f64()
            }
        }

        fn touch_far_y(driven: &mut Driven, y: f64) {
            driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("held")
                .set_step(
                    driven.app.session.doc(),
                    (0, 3),
                    Step::LineTo(Target::Point(Point2::new(0.0, y))),
                );
            driven.quiet();
        }

        /// The held draft offered to the document, as a field's commit
        /// offers it.
        fn land(driven: &mut Driven) {
            driven.quiet();
            driven.settle_draft();
            driven.quiet();
        }

        fn source(driven: &Driven, slot: SlotId) -> Option<String> {
            crate::props::slot_rows(driven.app.session.committed_doc(), profile())
                .into_iter()
                .find(|row| row.slot == slot)
                .and_then(|row| row.source)
        }

        fn shrink_hole(driven: &mut Driven) {
            driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("held")
                .set_step(
                    driven.app.session.doc(),
                    (1, 0),
                    Step::Circle {
                        centre: Point2::new(0.04, 0.01),
                        radius: 0.002,
                    },
                );
        }

        /// The op a settled draft forms (`edit_door_ui`), performed
        /// directly.
        fn apply_direct(driven: &mut Driven) -> Option<crate::session::Refusal> {
            let edit = driven.app.drafts.profile_edit.as_ref().expect("held");
            let op = SessionOp::EditProfile {
                node: profile(),
                base: edit.base().clone(),
                loops: edit.programs().expect("lowers"),
                ids: edit.ids(),
            };
            let out = driven.app.session.perform(op);
            driven.quiet();
            out.refusal
        }

        /// **Removing one of two steps `w` drives keeps the other's driver**.
        #[test]
        fn removing_one_driven_step_keeps_the_others_driver() {
            let mut driven = driven_plate();
            driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("held")
                .edit_row(
                    0,
                    crate::drafts::RowEdit::Remove(2),
                    crate::props::Notation::CANONICAL,
                )
                .expect("a removal makes no row");
            shrink_hole(&mut driven);
            driven.quiet();
            let refused = apply_direct(&mut driven);
            assert!(refused.is_none(), "{refused:?}");
            assert_eq!(
                source(&driven, outline(1, StepArg::TargetX)).as_deref(),
                Some("w")
            );
        }

        /// **An edit keeps the drivers of every loop**: the hole's last
        /// argument read `w / 5`, an outline edit landed, both loops read
        /// what they did.
        #[test]
        fn an_edit_keeps_the_drivers_of_every_loop() {
            let mut driven = driven_plate();
            let rows = crate::props::slot_rows(driven.app.session.committed_doc(), profile());
            let hole: Vec<SlotId> = rows
                .iter()
                .map(|r| r.slot)
                .filter(|s| matches!(s, SlotId::Profile { loop_: 1, .. }))
                .collect();
            let last = *hole.last().expect("a hole slot");
            perform(
                &mut driven,
                SessionOp::SetSlotExpression {
                    node: profile(),
                    slot: last,
                    text: "w/5".to_owned(),
                },
            );
            driven.quiet();
            touch_far_y(&mut driven, 0.05);
            let refused = apply_direct(&mut driven);
            assert!(refused.is_none(), "{refused:?}");
            assert_eq!(source(&driven, last).as_deref(), Some("w / 5.0"));
            assert_eq!(
                source(&driven, outline(2, StepArg::TargetX)).as_deref(),
                Some("w")
            );
        }

        fn arc_plate(
            mode_after: pncad::profile::ArcMode,
        ) -> (Option<crate::session::Refusal>, Option<String>) {
            use pncad::profile::{ArcData, ArcMode};
            let mut driven = Driven::with(vec![
                SessionOp::DeclareVar {
                    name: VarName::from_static("w"),
                    value: FreeVar::continuous(Dimension::Length, 0.07),
                },
                SessionOp::Select(Selection::Node(profile())),
            ]);
            driven.quiet();
            let arc = |mode| match sketch_fresh(mode) {
                ArcData::Bulge { b, .. } => ArcData::Bulge {
                    target: Target::Point(Point2::new(0.06, 0.0)),
                    b,
                },
                ArcData::Center { winding, .. } => ArcData::Center {
                    c: Point2::new(0.03, -0.01),
                    winding,
                    target: Target::Point(Point2::new(0.06, 0.0)),
                },
                ArcData::Via { .. } => ArcData::Via {
                    q: Point2::new(0.03, -0.005),
                    target: Target::Point(Point2::new(0.06, 0.0)),
                },
                other => other,
            };
            driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("held")
                .set_step(
                    driven.app.session.doc(),
                    (0, 1),
                    Step::ArcTo(arc(ArcMode::Bulge)),
                );
            driven.quiet();
            land(&mut driven);
            perform(
                &mut driven,
                SessionOp::SetSlotExpression {
                    node: profile(),
                    slot: outline(1, StepArg::TargetX),
                    text: "w".to_owned(),
                },
            );
            driven.quiet();
            driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("held")
                .set_step(
                    driven.app.session.doc(),
                    (0, 1),
                    Step::ArcTo(arc(mode_after)),
                );
            driven.quiet();
            let refused = apply_direct(&mut driven);
            (refused, source(&driven, outline(1, StepArg::TargetX)))
        }

        fn sketch_fresh(mode: pncad::profile::ArcMode) -> pncad::profile::ArcData<f64> {
            crate::sketch::fresh_arc(mode)
        }

        /// **An arc whose target `w` drives, remoded to a via arc,
        /// keeps the driver**: the remode makes the arc fresh, with a
        /// target number of its own, and that is no write over the
        /// expression — only an entry typed into its field is.
        #[test]
        fn a_driven_arc_target_remoded_to_via_keeps_its_driver() {
            let (refused, src) = arc_plate(pncad::profile::ArcMode::Via);
            assert!(refused.is_none(), "the remode lands: {refused:?}");
            assert_eq!(src.as_deref(), Some("w"));
        }

        /// **A point whose x is in mm and y in cm, moved in the editor,
        /// lands at exactly the numbers it was moved to**.
        #[test]
        fn a_mixed_unit_point_moved_lands_exactly() {
            let mut driven = Driven::with(vec![
                SessionOp::SetSlotUnit {
                    node: profile(),
                    slot: outline(1, StepArg::TargetX),
                    unit: pncad::quantity::MM.def(),
                },
                SessionOp::SetSlotUnit {
                    node: profile(),
                    slot: outline(1, StepArg::TargetY),
                    unit: pncad::quantity::CM.def(),
                },
                SessionOp::Select(Selection::Node(profile())),
            ]);
            driven.quiet();
            let mut bad = Vec::new();
            for (x, y) in [(0.0613, 0.0007), (0.061_234_567, 0.001_1)] {
                driven
                    .app
                    .drafts
                    .profile_edit
                    .as_mut()
                    .expect("held")
                    .set_step(
                        driven.app.session.doc(),
                        (0, 1),
                        Step::LineTo(Target::Point(Point2::new(x, y))),
                    );
                driven.quiet();
                land(&mut driven);
                let rx = driven.row(profile(), outline(1, StepArg::TargetX));
                let ry = driven.row(profile(), outline(1, StepArg::TargetY));
                let (lx, ly) = (
                    rx.value
                        .as_ref()
                        .map(|v| v.one().expect("one value").as_f64())
                        .ok(),
                    ry.value
                        .as_ref()
                        .map(|v| v.one().expect("one value").as_f64())
                        .ok(),
                );
                if lx != Some(x) || ly != Some(y) {
                    bad.push((x, y, lx, ly));
                }
            }
            assert!(bad.is_empty(), "{bad:?}");
        }

        /// **An edit landed, then `w` dragged and released**: the edit keeps
        /// both drivers, the outline follows `w` mid-drag, and after the
        /// release it stays at the released value.
        #[test]
        fn a_landed_edit_then_a_variable_drag_draws_the_released_value() {
            let mut driven = driven_plate();
            assert_eq!(held_point(&driven, 2).x, 0.07);
            touch_far_y(&mut driven, 0.05);
            land(&mut driven);
            for step in [1, 2] {
                let row = driven.row(profile(), outline(step, StepArg::TargetX));
                assert_eq!(row.source.as_deref(), Some("w"), "step {step} kept w");
            }
            let moved = driven.row(profile(), outline(3, StepArg::TargetY));
            assert_eq!(
                moved
                    .value
                    .map(|v| v.one().expect("one value").as_f64())
                    .ok(),
                Some(0.05)
            );
            assert!(
                !driven
                    .app
                    .drafts
                    .profile_edit
                    .as_ref()
                    .expect("held")
                    .differs_from_base()
            );
            // Drag w.
            let var = w(&driven);
            perform(&mut driven, SessionOp::BeginVariableGesture { var });
            perform(
                &mut driven,
                SessionOp::PreviewVariableGesture { var, value: 0.09 },
            );
            driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
            assert_eq!(drawn_x(&driven, 2), 0.09, "mid-drag the outline follows");
            perform(&mut driven, SessionOp::CommitVariableGesture { var });
            driven.quiet();
            assert_eq!(
                drawn_x(&driven, 2),
                0.09,
                "after release the outline stays at w"
            );
        }

        /// A value typed in the variable's row (one SetVariable) while the
        /// profile's draft is open and untouched.
        #[test]
        fn a_committed_variable_edit_moves_the_drawn_outline() {
            let mut driven = driven_plate();
            let var = w(&driven);
            perform(
                &mut driven,
                SessionOp::SetVariable {
                    var,
                    value: crate::props::SlotValue::Continuous(0.09),
                },
            );
            driven.quiet();
            assert_eq!(drawn_x(&driven, 2), 0.09);
            perform(&mut driven, SessionOp::Undo);
            driven.quiet();
            assert_eq!(drawn_x(&driven, 2), 0.07);
        }

        /// **A draft holding edits follows a variable drag**: the corner
        /// `w` drives is drawn at the dragged value.
        #[test]
        fn a_variable_drag_over_a_touched_draft() {
            let mut driven = driven_plate();
            touch_far_y(&mut driven, 0.05);
            let var = w(&driven);
            perform(&mut driven, SessionOp::BeginVariableGesture { var });
            perform(
                &mut driven,
                SessionOp::PreviewVariableGesture { var, value: 0.09 },
            );
            driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
            assert_eq!(drawn_x(&driven, 2), 0.09, "the driven corner follows w");
        }

        /// **A unit picked while the draft holds edits keeps them.**
        #[test]
        fn a_unit_pick_over_held_edits_keeps_them() {
            let mut driven = driven_plate();
            touch_far_y(&mut driven, 0.05);
            perform(
                &mut driven,
                SessionOp::SetSlotUnit {
                    node: profile(),
                    slot: outline(0, StepArg::PointX),
                    unit: pncad::quantity::MM.def(),
                },
            );
            driven.quiet();
            assert_eq!(held_point(&driven, 3).y, 0.05, "held edit kept");
        }

        #[test]
        fn a_rename_over_held_edits_keeps_them() {
            let mut driven = driven_plate();
            touch_far_y(&mut driven, 0.05);
            let var = w(&driven);
            perform(
                &mut driven,
                SessionOp::RenameVar {
                    var,
                    name: Some(VarName::from_static("width")),
                },
            );
            driven.quiet();
            assert_eq!(held_point(&driven, 3).y, 0.05, "held edit kept");
        }

        #[test]
        fn a_rename_then_a_landed_edit_keeps_the_new_name() {
            let mut driven = driven_plate();
            let var = w(&driven);
            perform(
                &mut driven,
                SessionOp::RenameVar {
                    var,
                    name: Some(VarName::from_static("width")),
                },
            );
            driven.quiet();
            touch_far_y(&mut driven, 0.05);
            land(&mut driven);
            let row = driven.row(profile(), outline(2, StepArg::TargetX));
            assert_eq!(row.source.as_deref(), Some("width"));
        }
    }

    /// **The profile editor's fields are the profile's slots**: the
    /// plate fixture's profile, opened in the editor from the Properties
    /// pane, offers each argument's expression, unit and range at the
    /// argument's own field.
    mod profile_editor_fields {
        use eframe::egui;
        use pncad::document::{RecipeNodeId, SlotId, StepArg};
        use pncad::profile::{Step, Target};

        use super::{Driven, startup_node};
        use crate::session::{RangeTarget, Selection, SessionOp};

        /// The plate fixture's profile.
        fn profile() -> RecipeNodeId {
            startup_node(0)
        }

        /// Argument `arg` of the outline's step `step`.
        fn outline(step: u32, arg: StepArg) -> SlotId {
            SlotId::Profile {
                loop_: 0,
                step,
                arg,
            }
        }

        /// Open the first step row's menu, where its values' doors are.
        fn open_first_row_menu(driven: &mut Driven) {
            let painted = driven.quiet();
            driven.click_at(nth(&painted, |run| run == crate::app::GLYPH_HANDLE, 0));
            driven.quiet();
        }

        /// Where the `nth` run `wanted` accepts was painted.
        fn nth(
            painted: &[(String, egui::Rect)],
            wanted: impl Fn(&str) -> bool,
            n: usize,
        ) -> egui::Pos2 {
            let hits: Vec<egui::Pos2> = painted
                .iter()
                .filter(|(run, _)| wanted(run))
                .map(|(_, rect)| rect.center())
                .collect();
            *hits
                .get(n)
                .unwrap_or_else(|| panic!("no run number {n} of {hits:?} in {painted:?}"))
        }

        /// A press at `at`, a pointer held down and moved `steps`
        /// frames rightward, `check` read while it is still down, then
        /// the release.
        fn drag(driven: &mut Driven, at: egui::Pos2, steps: usize, check: impl FnOnce(&Driven)) {
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(at)]);
            driven.frame(vec![button(at, true)]);
            let mut to = at;
            for _ in 0..steps {
                to += egui::vec2(12.0, 0.0);
                driven.frame(vec![egui::Event::PointerMoved(to)]);
            }
            check(driven);
            driven.frame(vec![button(to, false)]);
            driven.frame(Vec::new());
        }

        /// The held draft's outline, step `step`.
        fn held_step(driven: &Driven, step: usize) -> Step<f64> {
            driven
                .app
                .drafts
                .profile_edit
                .as_ref()
                .expect("the editor holds the profile")
                .step_at(driven.app.session.doc(), (0, step))
        }

        /// **A driven argument opens in the editor, shows its
        /// expression, and its number is locked.** The outline's far
        /// corner's x read from a variable: the editor holds the
        /// profile rather than refusing it, says the expression at that
        /// argument, and a drag over its field moves neither the draft
        /// nor the document.
        #[test]
        fn a_driven_argument_opens_in_the_editor_with_its_number_locked() {
            let slot = outline(2, StepArg::TargetX);
            let mut driven = Driven::with(vec![
                SessionOp::DeclareVar {
                    name: pncad::document::VarName::from_static("w"),
                    value: pncad::document::FreeVar::continuous(
                        pncad::document::Dimension::Length,
                        0.07,
                    ),
                },
                SessionOp::SetSlotExpression {
                    node: profile(),
                    slot,
                    text: "w".to_owned(),
                },
                SessionOp::Select(Selection::Node(profile())),
            ]);
            let painted = driven.quiet();
            let runs: Vec<&str> = painted.iter().map(|(run, _)| run.as_str()).collect();
            assert!(
                !runs.iter().any(|run| run.contains("cannot hold")),
                "the editor holds a driven profile: {runs:?}"
            );
            // The field says `x = w = 0.07 m` in the one shape: its name
            // and expression as one run ahead of the value, the value
            // where the number goes.
            assert!(
                runs.windows(2)
                    .any(|pair| pair[0].trim_end() == "x = w =" && pair[1] == "0.07 m"),
                "the driven argument says `x = w = 0.07 m`: {runs:?}"
            );
            let before = held_step(&driven, 2);
            let Step::LineTo(Target::Point(corner)) = before else {
                panic!("the far corner is a point leg: {before:?}")
            };
            assert_eq!(
                corner.x, 0.07,
                "the held number is the expression's reading"
            );
            let committed = driven.app.session.committed_doc().clone();
            let at = nth(&painted, driven_x, 0);
            drag(&mut driven, at, 6, |_| {});
            driven.settle();
            let Step::LineTo(Target::Point(after)) = held_step(&driven, 2) else {
                panic!("still a point leg")
            };
            assert_eq!(after.x, 0.07, "a drag over the driven field moves nothing");
            assert!(
                driven.app.session.committed_doc().bit_eq(&committed),
                "nor does it reach the document"
            );
        }

        /// **Every held step's arguments fit the pane, and an
        /// expression is cut only where a whole line cannot hold it**,
        /// at the app's own default window (`with_inner_size`,
        /// 1280 × 800) and at the harness's.
        ///
        /// The outline's far corner's x is driven by each expression in
        /// turn: Ev's ordinary `w / 2`, and three long ones from the
        /// review of PR 8174. On every held step row of the startup
        /// plate — the `line_to` points and the circle's centre and
        /// radius — every field's head and value is painted inside the
        /// pane. `w / 2` is said whole. A head
        /// cut short with `…` begins its line: a field whose equation
        /// does not fit what is left of a line starts the next one
        /// (`widgets::FieldRoom::Wrapping`).
        ///
        /// The pane is read a stretch at a time, scrolled from its top
        /// to its foot, and a field is judged only in a read where its
        /// line and the line under it are in view, so where the fold
        /// falls decides nothing.
        ///
        /// Red if a held field is laid out against a width it does not
        /// have from where it is drawn (the line's whole width from the
        /// cursor), which drew the value and the fields after it past
        /// the pane's edge.
        #[test]
        fn every_held_row_fits_the_pane_and_an_ordinary_expression_is_said_whole() {
            let sum = |term: &str, n: usize| vec![term; n].join(" + ");
            let expressions = [
                "w / 2".to_owned(),
                sum("w/4", 4),
                sum("w/7", 7),
                format!("{} - w", sum("w/8", 16)),
            ];
            let windows = [
                egui::vec2(1280.0, 800.0),
                crate::app::properties_pane_tests::WINDOW,
            ];
            for window in windows {
                for expression in &expressions {
                    let at = format!("{window:?}, x = {expression}");
                    let views = held_views(expression, window);
                    let inside = |run: &crate::pane::headless::Landed| {
                        run.rows.iter().all(|rect| {
                            rect.right() <= run.clip.right() + crate::pane::headless::SLACK
                        })
                    };
                    // A run whose line, and the line under it, are in
                    // view: the fold neither hides its field's tail nor
                    // the line it wrapped onto.
                    let in_view = |run: &crate::pane::headless::Landed| {
                        let line = run.rows[0];
                        line.top() >= run.clip.top() - 0.5
                            && line.bottom() + 2.0 * line.height() <= run.clip.bottom()
                    };
                    let mut seen: Vec<String> = Vec::new();
                    let mut cut_lefts: Vec<f32> = Vec::new();
                    let mut field_lefts: Vec<f32> = Vec::new();
                    let mut driven_seen = false;
                    for view in &views {
                        let texts: Vec<&str> = view.iter().map(|run| run.text.as_str()).collect();
                        for (i, run) in view.iter().enumerate() {
                            let head = &run.text;
                            let is_head = ["x = ", "y = ", "radius = "]
                                .iter()
                                .any(|name| head.starts_with(name));
                            if !is_head || !in_view(run) {
                                continue;
                            }
                            field_lefts.push(run.rows[0].left());
                            let value = view.get(i + 1).unwrap_or_else(|| {
                                panic!("{at}: `{head}` has a value after it: {texts:?}")
                            });
                            for drawn in [run, value] {
                                assert!(
                                    inside(drawn),
                                    "{at}: `{}` is painted past the pane: {:?} against {:?}",
                                    drawn.text,
                                    drawn.rows,
                                    drawn.clip
                                );
                            }
                            if head.contains('…') {
                                cut_lefts.push(run.rows[0].left());
                            }
                            if head.starts_with("x = w") {
                                driven_seen = true;
                                if expression == "w / 2" {
                                    assert!(
                                        !head.contains('…') && value.text == "0.035 m",
                                        "{at}: said whole, then its value: `{head}` `{}`",
                                        value.text
                                    );
                                }
                            }
                            if *head == "y = " || *head == "radius = " {
                                seen.push(format!("{head}{}", value.text));
                            }
                        }
                    }
                    assert!(driven_seen, "{at}: the driven field is painted");
                    assert!(
                        seen.len() >= 4 && seen.iter().any(|field| field.starts_with("radius = ")),
                        "{at}: the held rows' fields are painted, the circle's radius among \
                         them: {seen:?}"
                    );
                    let line_start = field_lefts.iter().copied().fold(f32::INFINITY, f32::min);
                    for left in cut_lefts {
                        assert!(
                            left <= line_start + crate::pane::headless::SLACK,
                            "{at}: a head is cut short at {left}, not at the start of a line \
                             ({line_start}): it should have started the next line"
                        );
                    }
                }
            }
        }

        /// **The profile editor read a stretch at a time**: the outline's
        /// far corner's x driven by `expression`, the plate fixture's
        /// profile held in the editor, drawn in `window`, and one quiet
        /// frame per wheel step from the Properties pane's top to its
        /// foot (scrolling unanimated, so each step lands in its frame).
        fn held_views(
            expression: &str,
            window: egui::Vec2,
        ) -> Vec<Vec<crate::pane::headless::Landed>> {
            let mut driven = Driven::in_window(
                vec![
                    SessionOp::DeclareVar {
                        name: pncad::document::VarName::from_static("w"),
                        value: pncad::document::FreeVar::continuous(
                            pncad::document::Dimension::Length,
                            0.07,
                        ),
                    },
                    SessionOp::SetSlotExpression {
                        node: profile(),
                        slot: outline(2, StepArg::TargetX),
                        text: expression.to_owned(),
                    },
                    SessionOp::Select(Selection::Node(profile())),
                ],
                |_| {},
                window,
            );
            driven.ctx.all_styles_mut(|style| {
                style.scroll_animation = egui::style::ScrollAnimation::none()
            });
            let first = driven.landed();
            let pane = first
                .iter()
                .find(|run| run.text.starts_with("profile "))
                .map(|run| run.clip)
                .expect("the profile editor is open");
            let over = egui::pos2(pane.center().x, pane.center().y);
            let mut views = vec![first];
            for _ in 0..40 {
                driven.frame(vec![
                    egui::Event::PointerMoved(over),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, -0.6 * pane.height()),
                        phase: egui::TouchPhase::Move,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
                driven.frame(vec![egui::Event::PointerMoved(over)]);
                let view = driven.landed();
                let same = |a: &[crate::pane::headless::Landed],
                            b: &[crate::pane::headless::Landed]| {
                    a.len() == b.len()
                        && a.iter()
                            .zip(b)
                            .all(|(a, b)| a.text == b.text && a.rows == b.rows)
                };
                if views.last().is_some_and(|last| same(last, &view)) {
                    break;
                }
                views.push(view);
            }
            views
        }

        /// A click into the outline's step 2 field, held: answers that
        /// step, as the editor names it.
        fn hold_step_two(driven: &mut Driven) -> crate::marks::EditedStep {
            let painted = driven.quiet();
            // Row 2's first field: the run after the first `x =` head
            // that follows the row number `2` — the one beside a verb,
            // not the viewport's number at the step's vertex.
            let row = painted
                .windows(2)
                .position(|pair| {
                    pair[0].0 == "2"
                        && pncad::profile::Verb::ALL
                            .iter()
                            .any(|&verb| pair[1].0 == crate::sketch::verb_phrase(verb))
                })
                .expect("the outline's row 2 is painted");
            let label = row
                + painted[row..]
                    .iter()
                    .position(|(run, _)| run.trim() == "x =")
                    .expect("row 2 has an x field");
            let at = painted[label + 1].1.center();
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            // One frame: the press and release of a click, as a person's
            // land well inside egui's click window.
            driven.frame(vec![
                egui::Event::PointerMoved(at),
                button(true),
                button(false),
            ]);
            driven.frame(Vec::new());
            driven.frame(Vec::new());
            let Some(pncad::document::Node::Profile(program)) =
                driven.app.session.committed_doc().node(profile())
            else {
                panic!("the plate's profile")
            };
            crate::marks::EditedStep {
                profile: profile(),
                step: program.ids[0][2],
            }
        }

        /// **A field held in the editor lights the wall its step swept,
        /// and letting go lights the profile's whole body again.** A
        /// click into the outline's step 2 field holds it; the scene the
        /// app builds next is focused on that step's one wall
        /// (`marks::step_focus`), never the plate.
        #[test]
        fn a_held_step_field_lights_its_wall() {
            let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(profile()))]);
            driven.quiet();
            let whole = driven.app.scene_focus.clone();
            assert!(whole.len() > 1, "the profile lights the plate: {whole:?}");
            let edited = hold_step_two(&mut driven);
            assert_eq!(
                driven.app.step_edited,
                Some(edited),
                "the field holds step 2"
            );
            let index = driven.on_screen();
            let wall = crate::marks::step_focus(index, driven.app.session.doc(), edited)
                .expect("the plate's faces are named")
                .lit;
            assert_eq!(wall.len(), 1, "step 2 sweeps one wall: {wall:?}");
            assert_eq!(
                driven.app.scene_focus, wall,
                "the scene lights that wall alone"
            );
            driven.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }]);
            driven.quiet();
            assert_eq!(driven.app.step_edited, None, "let go, no step is held");
            assert_eq!(
                driven.app.scene_focus, whole,
                "and the whole plate is lit again"
            );
        }

        /// **A note is said only over the focus it was found with.** A
        /// note planted for the held step, then a frame whose index is
        /// refused, so no focus is built: the editor says nothing about
        /// walls the picture no longer shows.
        #[test]
        fn a_held_steps_note_is_not_said_while_no_focus_is_built() {
            let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(profile()))]);
            let edited = hold_step_two(&mut driven);
            assert_eq!(
                driven.app.step_edited,
                Some(edited),
                "the field holds step 2"
            );
            let note = crate::marks::StepNote::Merged(1);
            let said = note.to_string();
            let (refusing, _) =
                crate::test_support::RefusingIndexer::new(crate::evalseam::InlineIndexer::new());
            driven.app.picks = crate::pickcache::PickCache::new(Box::new(refusing));
            driven.frame(Vec::new());
            driven.frame(Vec::new());
            assert!(
                driven.app.picks.error().is_some(),
                "the premise: the index is refused"
            );
            driven.app.step_note = Some(crate::marks::HeldNote { step: edited, note });
            let painted = driven.frame(Vec::new());
            assert_eq!(
                driven.app.step_edited,
                Some(edited),
                "the step is still held"
            );
            assert!(
                !painted.iter().any(|(run, _)| run.contains(&said)),
                "no note is said over a focus nobody built"
            );
        }

        /// The plate fixture with `w` declared at the plate's width, its
        /// profile open in the editor.
        fn with_w() -> Driven {
            let mut driven = Driven::with(vec![
                SessionOp::DeclareVar {
                    name: pncad::document::VarName::from_static("w"),
                    value: pncad::document::FreeVar::continuous(
                        pncad::document::Dimension::Length,
                        0.07,
                    ),
                },
                SessionOp::Select(Selection::Node(profile())),
            ]);
            driven.quiet();
            driven
        }

        /// The held draft, mutably.
        fn edit(driven: &mut Driven) -> &mut crate::drafts::ProfileEdit {
            driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("the editor holds the profile")
        }

        /// Move the outline's far-left corner in the draft alone: an
        /// edit the draft holds and the document does not.
        fn hold_far_y(driven: &mut Driven, y: f64) {
            let landed = driven.app.session.doc().clone();
            edit(driven).set_step(
                &landed,
                (0, 3),
                Step::LineTo(Target::Point(pncad::geom_core::Point2::new(0.0, y))),
            );
            driven.quiet();
        }

        /// The head of a field named `x`, as its own run: `x = ` over a
        /// literal, `x = <expression> = ` over an argument an expression
        /// drives ([`crate::props::Equation::head`]).
        fn any_x(run: &str) -> bool {
            run.starts_with("x =")
        }

        /// [`any_x`], over an argument an expression drives.
        fn driven_x(run: &str) -> bool {
            any_x(run) && run.trim_end() != "x ="
        }

        /// Type `text` into the `nth` field named `x`, replacing what
        /// it holds, and press Enter: the runs painted on the Enter
        /// frame and the two after it, where the field hands its text
        /// over (`widgets::value_field_ops`).
        fn type_into_x(driven: &mut Driven, nth_x: usize, text: &str) -> Vec<Vec<String>> {
            let painted = driven.quiet();
            let at = nth(&painted, any_x, nth_x);
            let key = |key, modifiers| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            let press = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(at)]);
            driven.frame(vec![press(true), press(false)]);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text(text.to_owned())]);
            let runs = |painted: Vec<(String, egui::Rect)>| -> Vec<String> {
                painted.into_iter().map(|(run, _)| run).collect()
            };
            let handed = vec![
                runs(driven.frame(vec![key(egui::Key::Enter, egui::Modifiers::default())])),
                runs(driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)])),
                runs(driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)])),
            ];
            driven.quiet();
            handed
        }

        fn rev_escape(driven: &mut Driven) {
            driven.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }]);
            driven.quiet();
        }

        /// The step-number run `n` of the loop's rows: the run reading
        /// exactly `n` just after a row's handle, which names a row
        /// however its fields read (a field holding refused text is not
        /// an `x =` run) and is not the viewport's number at the step's
        /// point.
        fn row_number(painted: &[(String, egui::Rect)], n: &str) -> egui::Pos2 {
            painted
                .windows(2)
                .find(|pair| pair[0].0 == crate::app::GLYPH_HANDLE && pair[1].0 == n)
                .map(|pair| &pair[1])
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("row {n}'s number: {painted:?}"))
        }

        /// **A refusal handed down a row in one frame moves no row under
        /// the pointer, and leaves no hold behind.** The first row's `x`
        /// holds refused text; `6 inches` typed into the next row's `x`,
        /// with the pointer on it, and Enter: the first sentence leaves
        /// above the pointer's row as the second arrives in it. Row 1
        /// stays put on every frame; Escape, and the pointer leaving,
        /// give back every reserve and scroll.
        #[test]
        fn a_refusal_handed_down_a_row_moves_no_row_under_the_pointer() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "5 inches");
            let painted = driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "premise: the first text stands"
            );
            let at = nth(&painted, any_x, 1);
            let key = |key, modifiers| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            let press = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(at)]);
            driven.frame(vec![press(true), press(false)]);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("6 inches".to_owned())]);
            let painted = driven.hovered(at);
            let before = row_number(&painted, "1");
            let next = row_number(&painted, "2");
            assert!(
                (before.y - at.y).abs() < (next.y - before.y) / 2.0 && at.y < next.y,
                "premise: the pointer is on row 1: {before:?} {at:?} {next:?}"
            );
            let mut ys = Vec::new();
            let painted = driven.frame(vec![
                egui::Event::PointerMoved(at),
                key(egui::Key::Enter, egui::Modifiers::default()),
            ]);
            ys.push(row_number(&painted, "1").y);
            for _ in 0..12 {
                let painted = driven.frame(vec![egui::Event::PointerMoved(at)]);
                ys.push(row_number(&painted, "1").y);
            }
            assert_eq!(
                driven.app.drafts.expr_text, "6 inches",
                "premise: the second stands"
            );
            assert!(
                ys.iter().all(|y| (y - before.y).abs() < 1.0),
                "the row under the pointer stays put: {before:?} then {ys:?}"
            );
            rev_escape(&mut driven);
            assert_eq!(
                driven.app.drafts.expr_target, None,
                "premise: Escape put it back"
            );
            let off = egui::pos2(400.0, 600.0);
            driven.hovered(off);
            driven.hovered(off);
            assert_eq!(
                crate::pane::hold::outstanding(&driven.ctx),
                (0.0, 0.0),
                "nothing reserved or scrolled is left once the pointer has gone"
            );
        }

        /// **A refusal arriving above the next row's handle moves no
        /// handle**: the pointer rests on row 1's handle (its doors open
        /// from it) while `5 inches`, typed into row 0's `x`, is entered:
        /// the refused sentence arrives under row 0, ABOVE the pointer.
        /// Red if the handle moves under the pointer.
        #[test]
        fn a_refusal_arriving_above_the_rows_doors_moves_no_door() {
            let mut driven = with_w();
            let painted = driven.quiet();
            let field = nth(&painted, any_x, 0);
            let door_under = |painted: &[(String, egui::Rect)]| -> egui::Pos2 {
                painted
                    .iter()
                    .filter(|(run, r)| run == crate::app::GLYPH_HANDLE && r.top() > field.y)
                    .map(|(_, r)| r.center())
                    .min_by(|a, b| a.y.total_cmp(&b.y))
                    .unwrap_or_else(|| panic!("row 1's handle: {painted:?}"))
            };
            let door = door_under(&painted);
            let key = |key, modifiers| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            let press = |pressed| egui::Event::PointerButton {
                pos: field,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(field)]);
            driven.frame(vec![press(true), press(false)]);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("5 inches".to_owned())]);
            let painted = driven.hovered(door);
            let before = door_under(&painted);
            let mut ys = Vec::new();
            let painted = driven.frame(vec![
                egui::Event::PointerMoved(door),
                key(egui::Key::Enter, egui::Modifiers::default()),
            ]);
            ys.push(door_under(&painted).y);
            let mut said = false;
            for _ in 0..10 {
                let painted = driven.frame(vec![egui::Event::PointerMoved(door)]);
                said |= painted.iter().any(|(run, _)| run.contains("is not a unit"));
                ys.push(door_under(&painted).y);
            }
            assert!(said, "premise: the refusal is said");
            assert!(
                ys.iter().all(|y| (y - before.y).abs() < 1.0),
                "the handle under the pointer stays put: {before:?} then {ys:?}"
            );
        }

        /// **A lone `0` typed into a profile field reads the constant**
        /// (deferred): a lone `0` typed into a landed profile row's `x` (row 1, a `LineTo`) beside the plate's typed `0 m`
        /// corners. G4: a lone `0` is the constant, and typing it draws
        /// no offer. Red if the profile's field writes a literal / offers.
        #[test]
        #[ignore = "deferred: work/ux/a-template-zero-is-written-as-a-typed-literal.md"]
        fn a_profile_field_typed_zero_is_the_constant_and_draws_no_offer() {
            let mut driven = with_w();
            type_into_x(&mut driven, 1, "0");
            let painted = driven.quiet();
            let offered = painted
                .iter()
                .any(|(run, _)| run == crate::pane::properties::OFFERED);
            let doc = driven.app.session.committed_doc();
            let slot = doc.slot(profile(), outline(1, StepArg::TargetX));
            let constant = slot.map(|var| doc.lowers_to_constant(var));
            eprintln!(
                "offered {offered} constant {constant:?} target {:?}",
                driven.app.drafts.expr_target
            );
            assert!(
                !offered && constant == Some(true),
                "a lone 0 at a profile field: offered {offered}, reads the constant {constant:?}"
            );
        }

        /// REVIEW claim 8: a profile field's refused unit is said once.
        #[test]
        fn rev_a_profile_fields_unknown_unit_is_said_once() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "5 inches");
            let painted = driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "premise: the text stands"
            );
            let said: Vec<String> = painted
                .iter()
                .map(|(run, _)| run.clone())
                // The field shows the text it holds; what is SAID of it
                // is any other run naming it.
                .filter(|run| {
                    run.contains("inches") && run != "5 inches" && !run.starts_with("x =")
                })
                .collect();
            eprintln!("{said:#?}");
            assert_eq!(said.len(), 1, "said once under the field: {said:#?}");
        }

        /// REVIEW claim 8: Escape reverts a profile field's refused text.
        #[test]
        fn rev_escape_reverts_a_profile_fields_refused_text() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "5 inches");
            driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "premise: the text stands"
            );
            rev_escape(&mut driven);
            assert_eq!(
                driven.app.drafts.expr_target, None,
                "Escape put back the value"
            );
        }

        /// **The profile editor's revert claims the Escape** it acts
        /// on, so the floating windows do not close on it too.
        #[test]
        fn escape_reverting_a_profile_fields_refused_text_leaves_checks_open() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "5 inches");
            driven.app.checks_shown = true;
            driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "premise: the text stands"
            );
            rev_escape(&mut driven);
            assert_eq!(
                driven.app.drafts.expr_target, None,
                "Escape put back the value"
            );
            assert!(driven.app.checks_shown, "and only that: Checks stays open");
        }

        /// Refused text standing in the
        /// profile editor, a drag on `w` in the variables list drawn
        /// after it, abandoned with Escape: nothing is written, and the
        /// Escape was the drag's, so the profile's text still stands.
        #[test]
        fn escape_abandoning_a_variable_drag_below_the_profile() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "5 inches");
            let painted = driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "premise: the text stands"
            );
            let held = driven.app.session.committed_doc().clone();
            let below = painted
                .iter()
                .find(|(run, _)| run == crate::app::VARIABLES_TAB_TITLE)
                .map(|(_, rect)| rect.bottom())
                .unwrap_or_else(|| panic!("the variables list: {painted:?}"));
            let from = painted
                .iter()
                .find(|(run, rect)| rect.top() > below && run.trim_start().starts_with('w'))
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("w's field: {painted:?}"));
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = from + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(from)]);
            driven.frame(vec![button(from, true)]);
            for step in 1..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    from.lerp(to, step as f32 / 6.0),
                )]);
            }
            assert!(driven.ctx.dragged_id().is_some(), "premise: a drag");
            driven.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }]);
            let after = driven.app.drafts.expr_target;
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "Escape abandoned the drag on w, so nothing was written"
            );
            assert!(
                after.is_some(),
                "the Escape was the drag's; the profile's refused text still stands"
            );
        }

        /// Escape typed into the profile field
        /// that holds refused text puts back the value held, as the
        /// slot row's does (`properties.rs` accepts its own field as
        /// `focused_before`; `profile.rs` accepts only none).
        #[test]
        fn escape_in_the_profile_field_holding_refused_text_puts_it_back() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "5 inches");
            let painted = driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "premise: the text stands"
            );
            let at = painted
                .iter()
                .find(|(run, _)| run.contains("5 inches") && !run.contains("not a unit"))
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("the field shows the text: {painted:?}"));
            driven.click_at(at);
            assert!(
                driven.ctx.text_edit_focused(),
                "premise: the field is focused"
            );
            rev_escape(&mut driven);
            let first = driven.app.drafts.expr_target;
            rev_escape(&mut driven);
            assert_eq!(
                first, None,
                "one Escape in the field put back the value (after a second: {:?})",
                driven.app.drafts.expr_target
            );
        }

        /// The delta-2 MAJOR with the
        /// refused text in the profile editor. A drag on `w` below it,
        /// abandoned with Escape and released: nothing is written, NO
        /// PREVIEW is left in the session, the text still stands, and
        /// New… is open again.
        #[test]
        fn escape_abandoning_a_variable_drag_below_the_profile_leaves_no_preview() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "5 inches");
            let painted = driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "premise: the text stands"
            );
            let held = driven.app.session.committed_doc().clone();
            let below = painted
                .iter()
                .find(|(run, _)| run == crate::app::VARIABLES_TAB_TITLE)
                .map(|(_, rect)| rect.bottom())
                .unwrap_or_else(|| panic!("the variables list: {painted:?}"));
            let from = painted
                .iter()
                .find(|(run, rect)| rect.top() > below && run.trim_start().starts_with('w'))
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("w's field: {painted:?}"));
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = from + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(from)]);
            driven.frame(vec![button(from, true)]);
            for step in 1..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    from.lerp(to, step as f32 / 6.0),
                )]);
            }
            assert!(
                !driven.app.session.doc().bit_eq(&held),
                "premise: the drag previews a change"
            );
            escape_only(&mut driven);
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "nothing written"
            );
            assert!(driven.app.session.doc().bit_eq(&held), "no preview is left");
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "the text still stands"
            );
            driven.app.perform_batch(vec![SessionOp::NewDocument {
                name: "next".to_owned(),
            }]);
            driven.quiet();
            assert!(
                matches!(
                    driven.app.session.backing(),
                    crate::session::Backing::Named(_)
                ),
                "New… is open again: {:?}",
                driven.app.session.backing()
            );
        }

        /// A drag on a profile
        /// field abandoned with Escape puts back what the draft held,
        /// as every other drag's Escape does. `GestureVocabulary::held`
        /// maps Escape to `Rest`, which keeps the value the drag left.
        #[test]
        fn escape_abandoning_a_profile_field_drag_keeps_nothing_it_moved() {
            let mut driven = with_w();
            let painted = driven.quiet();
            let steps = |driven: &Driven| -> String {
                format!(
                    "{:?}",
                    (0..4)
                        .map(|step| held_step(driven, step))
                        .collect::<Vec<_>>()
                )
            };
            let before = steps(&driven);
            let at = nth(&painted, any_x, 1);
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(at)]);
            driven.frame(vec![button(at, true)]);
            let mut to = at;
            for _ in 0..5 {
                to += egui::vec2(12.0, 0.0);
                driven.frame(vec![egui::Event::PointerMoved(to)]);
            }
            assert_ne!(steps(&driven), before, "premise: the drag moved a step");
            escape_only(&mut driven);
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert_eq!(steps(&driven), before, "Escape abandoned the drag");
        }

        fn escape_only(driven: &mut Driven) {
            driven.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }]);
        }

        /// **A formula typed over a held edit lands with it as one
        /// step.** The far corner is moved in the draft; `w/7` typed
        /// into the anchor's x and committed with Enter offers the
        /// whole draft, which lands as one history state carrying
        /// both, and one undo takes both back.
        #[test]
        fn a_formula_typed_over_a_held_edit_lands_with_it_in_one_step() {
            let mut driven = with_w();
            let before = driven.app.session.committed_doc().clone();
            let states = driven.app.session.history().len();
            hold_far_y(&mut driven, 0.05);
            type_into_x(&mut driven, 0, "w/7");
            assert_eq!(
                driven.app.session.history().len(),
                states + 1,
                "one history state"
            );
            let row = driven.row(profile(), outline(0, StepArg::PointX));
            assert!(row.driver.is_driven(), "the anchor's x is driven: {row:?}");
            assert_eq!(
                row.value
                    .ok()
                    .and_then(|value| value.one())
                    .map(|v| v.as_f64()),
                Some(0.01),
                "by w/7"
            );
            let far = driven.row(profile(), outline(3, StepArg::TargetY));
            assert_eq!(
                far.value
                    .ok()
                    .and_then(|value| value.one())
                    .map(|v| v.as_f64()),
                Some(0.05),
                "the held edit landed with it"
            );
            let out = driven.app.session.perform(SessionOp::Undo);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            assert!(
                driven.app.session.committed_doc().bit_eq(&before),
                "one undo takes both back"
            );
        }

        /// **A formula typed into a step the draft made lands with
        /// it.** A leg inserted in the draft has no committed slot;
        /// `w/2` typed into its x and committed lands the new step
        /// carrying the formula in one history state.
        #[test]
        fn a_formula_typed_into_a_draft_only_step_lands_with_it() {
            let mut driven = with_w();
            let at = pncad::geom_core::Point2::new(0.03, -0.01);
            edit(&mut driven)
                .edit_row(
                    0,
                    crate::drafts::RowEdit::Insert {
                        at: 1,
                        step: Step::LineTo(Target::Point(at)),
                    },
                    crate::props::Notation::CANONICAL,
                )
                .expect("the leg is held");
            driven.quiet();
            let states = driven.app.session.history().len();
            type_into_x(&mut driven, 1, "w/2");
            assert_eq!(
                driven.app.session.history().len(),
                states + 1,
                "one history state"
            );
            let row = driven.row(profile(), outline(1, StepArg::TargetX));
            assert!(
                row.source.as_deref().is_some_and(|src| src.contains('w')),
                "the new step carries the formula: {row:?}"
            );
            assert_eq!(
                row.value
                    .ok()
                    .and_then(|value| value.one())
                    .map(|v| v.as_f64()),
                Some(0.035)
            );
        }

        /// **A text that does not parse is refused at its field**, in
        /// the slot door's words, holding nothing: the draft keeps the
        /// edit it held and nothing else, the document does not move,
        /// and the field keeps the text to amend.
        #[test]
        fn a_bad_expression_is_refused_at_the_field_and_holds_nothing() {
            let mut driven = with_w();
            let before = driven.app.session.committed_doc().clone();
            hold_far_y(&mut driven, 0.05);
            let held = edit(&mut driven).programs().expect("lowers");
            let states = driven.app.session.history().len();
            let text = "w +";
            let doc = driven.app.session.committed_doc().clone();
            let words = crate::session::parse_text(&doc, text)
                .expect_err("the text does not parse")
                .to_string();
            type_into_x(&mut driven, 0, text);
            let painted = driven.quiet();
            let runs: Vec<&str> = painted.iter().map(|(run, _)| run.as_str()).collect();
            assert!(
                runs.iter().any(|run| run.contains(&words)),
                "the refusal is said in the slot door's words {words:?}: {runs:?}"
            );
            assert!(
                runs.iter().any(|run| run.contains(text)),
                "the field keeps the text: {runs:?}"
            );
            assert_eq!(
                edit(&mut driven).programs().expect("lowers"),
                held,
                "the draft is unchanged"
            );
            assert!(driven.app.session.committed_doc().bit_eq(&before));
            assert_eq!(
                driven.app.session.history().len(),
                states,
                "nothing landed and was taken back"
            );
        }

        /// The runs of `frames` that mention `words`.
        fn saying<'r>(frames: &'r [Vec<String>], words: &str) -> Vec<&'r str> {
            frames
                .iter()
                .flatten()
                .filter(|run| run.contains(words))
                .map(String::as_str)
                .collect()
        }

        /// **A formula of another dimension is refused at its field**,
        /// in the edit door's own words ([`pncad::document::slot_admits`]):
        /// an angle variable halved, and an angle literal, typed into a
        /// length. Neither is held, previewed as a length or committed.
        #[test]
        fn a_formula_of_another_dimension_is_refused_at_the_field() {
            let mut driven = Driven::with(vec![
                SessionOp::DeclareVar {
                    name: pncad::document::VarName::from_static("a"),
                    value: pncad::document::FreeVar::continuous(
                        pncad::document::Dimension::Angle,
                        0.02,
                    ),
                },
                SessionOp::Select(Selection::Node(profile())),
            ]);
            driven.quiet();
            let before = driven.app.session.committed_doc().clone();
            let states = driven.app.session.history().len();
            let held = edit(&mut driven).programs().expect("lowers");
            for text in ["a/2", "30 deg"] {
                let formula = crate::session::parse_text(&before, text).expect("it parses");
                let words = pncad::document::slot_admits(outline(0, StepArg::PointX), &formula)
                    .expect_err("an angle is no length")
                    .to_string();
                type_into_x(&mut driven, 0, text);
                let painted = driven.quiet();
                let runs: Vec<&str> = painted.iter().map(|(run, _)| run.as_str()).collect();
                assert!(
                    runs.iter().any(|run| run.contains(&words)),
                    "{text}: refused at the field in the door's words {words:?}: {runs:?}"
                );
                assert_eq!(
                    edit(&mut driven).programs().expect("lowers"),
                    held,
                    "{text}: the draft holds nothing of it"
                );
            }
            assert!(driven.app.session.committed_doc().bit_eq(&before));
            assert_eq!(driven.app.session.history().len(), states);
        }

        /// **A number typed over a formula replaces it**, as the slot
        /// row's typed number does: `w/7` lands over the anchor's
        /// literal, and `0.005` typed over it lands as a literal, one
        /// history state. Every frame the field hands its text over on
        /// still draws the rest of the door (its `written in` row).
        #[test]
        fn a_number_typed_over_a_formula_replaces_it() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "w/7");
            let states = driven.app.session.history().len();
            let frames = type_into_x(&mut driven, 0, "0.005");
            let row = driven.row(profile(), outline(0, StepArg::PointX));
            assert!(!row.driver.is_driven(), "a literal now: {row:?}");
            assert_eq!(
                row.value
                    .ok()
                    .and_then(|value| value.one())
                    .map(|v| v.as_f64()),
                Some(0.005),
                "of the number typed"
            );
            assert_eq!(
                driven.app.session.history().len(),
                states + 1,
                "one history state"
            );
            for (at, frame) in frames.iter().enumerate() {
                assert!(
                    frame.iter().any(|run| run == "written in"),
                    "frame {at} after Enter still draws the door: {frame:?}"
                );
            }
        }

        /// **An unknown name at a held field makes the slot door's
        /// offer**: the add-variable form opens on the name, and the
        /// refused text stands in the slot door's own home for it until
        /// the variable is declared, when its sentence goes.
        #[test]
        fn an_unknown_name_at_a_held_field_offers_the_variable() {
            let mut driven = with_w();
            let frames = type_into_x(&mut driven, 0, "zz/2");
            assert!(
                !saying(&frames, "zz").is_empty(),
                "the refusal names it at the field"
            );
            assert!(driven.app.drafts.new_variable_open, "the offer opens");
            assert_eq!(driven.app.drafts.new_variable_name, "zz");
            assert_eq!(
                driven.app.drafts.expr_target,
                Some((
                    profile(),
                    crate::drafts::ProfileEdit::held_slot((0, 0), StepArg::PointX)
                )),
                "the text stands at its field"
            );
            assert_eq!(driven.app.drafts.expr_text, "zz/2");
            let out = driven.app.session.perform(SessionOp::DeclareVar {
                name: pncad::document::VarName::from_static("zz"),
                value: pncad::document::FreeVar::continuous(
                    pncad::document::Dimension::Length,
                    0.02,
                ),
            });
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            let painted = driven.quiet();
            assert!(
                !painted.iter().any(|(run, _)| run.contains("no variable")),
                "declared, the text is no longer refused: {painted:?}"
            );
        }

        /// **A sentence about a held argument names it where it is
        /// drawn**, and in the document's terms. A leg is inserted ahead
        /// of the first corner, which is then drawn as step 2; a formula
        /// over a variable is held there, and the variable deleted.
        #[test]
        fn a_held_argument_is_named_at_its_row_as_drawn_and_in_the_documents_terms() {
            let mut driven = Driven::with(vec![
                SessionOp::DeclareVar {
                    name: pncad::document::VarName::from_static("q"),
                    value: pncad::document::FreeVar::continuous(
                        pncad::document::Dimension::Length,
                        0.14,
                    ),
                },
                SessionOp::Select(Selection::Node(profile())),
            ]);
            driven.quiet();
            let landed = driven.app.session.doc().clone();
            let held = edit(&mut driven);
            held.edit_row(
                0,
                crate::drafts::RowEdit::Insert {
                    at: 1,
                    step: Step::LineTo(Target::Point(pncad::geom_core::Point2::new(0.03, -0.01))),
                },
                crate::props::Notation::CANONICAL,
            )
            .expect("the leg is held");
            held.write_entry(
                (0, 2),
                StepArg::TargetX,
                &crate::drafts::HeldEntry::Text("q/2".to_owned()),
                &landed,
            )
            .expect("held");
            let var = landed.var_named("q").expect("q");
            let out = driven.app.session.perform(SessionOp::DeleteVar { var });
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            driven.quiet();
            let unread = driven
                .app
                .drafts
                .profile_edit
                .as_ref()
                .expect("held")
                .unread_drivers(driven.app.session.doc());
            let [(slot, why)] = unread.as_slice() else {
                panic!("one argument reads nothing: {unread:?}")
            };
            let why = crate::tree::said(why);
            assert_eq!(
                *slot,
                outline(2, StepArg::TargetX),
                "named at its row as drawn"
            );
            assert!(
                why.contains("no variable is named q") && !why.contains("edit door"),
                "said in the document's terms: {why:?}"
            );
        }

        /// **A live drag in the editor's field moves the drawn outline,
        /// and only the draft.** While the pointer is still down, the
        /// held anchor has moved, the loops the edit door previews are
        /// the moved ones, and the session holds no gesture: the
        /// document on screen is the committed one.
        #[test]
        fn a_drag_in_the_editor_moves_the_outline_live() {
            let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(profile()))]);
            let painted = driven.quiet();
            let before = held_step(&driven, 0);
            let Step::At(start) = before else {
                panic!("the outline opens with its anchor: {before:?}")
            };
            // A field's head is painted as its own run.
            let at = nth(&painted, any_x, 0);
            drag(&mut driven, at, 6, |driven| {
                let Step::At(moved) = held_step(driven, 0) else {
                    panic!("still the anchor")
                };
                assert!(
                    moved.x > start.x,
                    "the held anchor follows the drag: {moved:?}"
                );
                let held = driven
                    .app
                    .drafts
                    .door_loops(driven.app.session.doc(), driven.app.session.tol())
                    .expect("the edit door's loops");
                assert!(
                    matches!(held.loops[0][0], Step::At(p) if p.x == moved.x),
                    "what the viewport previews is the moved anchor"
                );
                assert!(
                    driven
                        .app
                        .session
                        .doc()
                        .bit_eq(driven.app.session.committed_doc()),
                    "no gesture holds a scratch document"
                );
            });
        }

        /// **The naming door waits on held edits**, as the expression
        /// door does: naming an argument's variable reloads the draft.
        /// Untouched, the anchor's row offers `name`; with another
        /// corner moved in the draft, no row does.
        #[test]
        fn the_naming_door_waits_on_held_edits() {
            let mut driven = Driven::with(vec![SessionOp::Select(Selection::Node(profile()))]);
            // The new-variable form, whose field also says `name`, is
            // behind its door, so every `name` counted is a row's door.
            let named = |painted: &[(String, egui::Rect)]| {
                painted
                    .iter()
                    .filter(|(run, _)| run == crate::widgets::NAME_DOOR)
                    .count()
            };
            // The doors are in the anchor row's menu.
            open_first_row_menu(&mut driven);
            let untouched = named(&driven.quiet());
            assert!(
                untouched > 0,
                "an untouched draft offers naming: {untouched}"
            );
            driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("held")
                .set_step(
                    driven.app.session.doc(),
                    (0, 3),
                    Step::LineTo(Target::Point(pncad::geom_core::Point2::new(0.0, 0.05))),
                );
            let held = driven.quiet();
            assert!(
                held.iter()
                    .any(|(run, _)| run == crate::widgets::RANGE_DOOR),
                "the menu is still open: {held:?}"
            );
            assert_eq!(named(&held), 0, "held edits hold every row's naming door");
        }

        /// **A unit change and a `range?` made at the editor's field
        /// are the slot row's own operations.** The anchor's x is
        /// re-noted in millimetres first, so its point's coordinates
        /// disagree; picking centimetres at the unit door in the row's
        /// menu writes both (`SetSlotUnit`), and the menu's first
        /// `range…`, the x's, starts a run for that slot (`ProveRange`).
        #[test]
        fn a_unit_change_and_a_range_run_at_the_field_reach_the_slot_ops() {
            let x = outline(0, StepArg::PointX);
            let y = outline(0, StepArg::PointY);
            let mut driven = Driven::with(vec![
                SessionOp::SetSlotUnit {
                    node: profile(),
                    slot: x,
                    unit: pncad::quantity::MM.def(),
                },
                SessionOp::Select(Selection::Node(profile())),
            ]);
            // The unit and range doors are in the anchor row's menu.
            open_first_row_menu(&mut driven);
            driven.click(crate::widgets::UNIT_DOOR);
            driven.click("cm");
            driven.settle();
            for slot in [x, y] {
                assert_eq!(
                    driven.row(profile(), slot).unit,
                    Some(pncad::quantity::CM.def()),
                    "{} is written in the unit picked",
                    slot.label()
                );
            }
            // The menu lists each field's doors under its tag: the first
            // `range…` is the anchor's x.
            open_first_row_menu(&mut driven);
            let painted = driven.quiet();
            let at = nth(&painted, |run| run == crate::widgets::RANGE_DOOR, 0);
            driven.click_at(at);
            driven.settle();
            assert_eq!(
                driven
                    .app
                    .session
                    .range()
                    .map(|reading| reading.target.clone()),
                Some(RangeTarget::Slot {
                    node: profile(),
                    slot: x,
                }),
                "the run was started for the anchor's x"
            );
        }

        /// **What a held field's entry leaves behind**: the anchor's x
        /// as the document holds it, the refused text standing in a
        /// field if one does, whether the draft is pending, and what
        /// the status line says.
        fn left(
            driven: &mut Driven,
        ) -> (
            crate::props::SlotRow,
            Option<String>,
            Option<String>,
            String,
        ) {
            let row = driven.row(profile(), outline(0, StepArg::PointX));
            let standing = driven
                .app
                .drafts
                .expr_target
                .is_some()
                .then(|| driven.app.drafts.expr_text.clone());
            let pending = edit(driven).pending().map(|pending| format!("{pending:?}"));
            let status = driven
                .app
                .status
                .as_ref()
                .map(|said| said.text().to_owned())
                .unwrap_or_default();
            (row, standing, pending, status)
        }

        /// The one value a row reads, if it reads one.
        fn reads(row: &crate::props::SlotRow) -> Option<f64> {
            row.value
                .as_ref()
                .ok()
                .and_then(crate::props::Reading::one)
                .map(|v| v.as_f64())
        }

        /// **Ev's sequence at a held field**: a good entry, a bad one,
        /// the corrected one, then a plain number. The refused text
        /// stands only until the next entry lands, the corrected entry
        /// commits, and the number replaces the expression as one undo
        /// step, after which the slot is a literal whose unit can be
        /// picked.
        #[test]
        fn a_refused_entry_at_a_held_field_goes_once_the_next_one_lands() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "w/7");
            let (row, standing, pending, _) = left(&mut driven);
            assert!(row.driver.is_driven(), "good entry: driven by w/7");
            assert_eq!(reads(&row), Some(0.01), "good entry: reads w/7");
            assert_eq!(standing, None, "good entry: nothing stands");
            assert_eq!(pending, None, "good entry: nothing pending");
            type_into_x(&mut driven, 0, "zz");
            let (_, standing, _, _) = left(&mut driven);
            assert_eq!(standing.as_deref(), Some("zz"), "bad entry: it stands");
            type_into_x(&mut driven, 0, "w/2");
            let (row, standing, pending, status) = left(&mut driven);
            assert_eq!(standing, None, "corrected entry: the bad one is gone");
            assert_eq!(
                pending, None,
                "corrected entry: nothing pending: {status:?}"
            );
            assert_eq!(reads(&row), Some(0.035), "corrected entry: reads w/2");
            let states = driven.app.session.history().len();
            let corrected = driven.app.session.committed_doc().clone();
            type_into_x(&mut driven, 0, "0.02");
            let (row, standing, pending, status) = left(&mut driven);
            assert_eq!(standing, None, "number: nothing stands");
            assert_eq!(pending, None, "number: nothing pending: {status:?}");
            assert!(
                !row.driver.is_driven(),
                "number: the literal replaced the expression: {row:?} ({status:?})"
            );
            assert_eq!(reads(&row), Some(0.02), "number: reads what was typed");
            assert_eq!(
                driven
                    .app
                    .session
                    .slot_unit_refusal(profile(), row.slot)
                    .map(|refusal| refusal.to_string()),
                None,
                "number: the unit picker reads the literal's unit, not `computed`"
            );
            assert_eq!(
                driven.app.session.history().len(),
                states + 1,
                "number: one history state"
            );
            let out = driven.app.session.perform(SessionOp::Undo);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            assert!(
                driven.app.session.committed_doc().bit_eq(&corrected),
                "one undo takes the number back to w/2"
            );
            let out = driven.app.session.perform(SessionOp::Redo);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            driven.quiet();
            let (row, ..) = left(&mut driven);
            assert_eq!(reads(&row), Some(0.02), "redo lands the number again");
            assert!(!row.driver.is_driven(), "redo: a literal again");
        }

        /// **A plain number straight after the bad entry** — the other
        /// way back Ev reported: it lands over the expression standing,
        /// and the refused text goes with it.
        #[test]
        fn a_number_after_a_refused_entry_at_a_held_field_lands() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "w/7");
            type_into_x(&mut driven, 0, "zz");
            type_into_x(&mut driven, 0, "0.02");
            let (row, standing, pending, status) = left(&mut driven);
            assert_eq!(standing, None, "nothing stands: {status:?}");
            assert_eq!(pending, None, "nothing pending: {status:?}");
            assert_eq!(reads(&row), Some(0.02), "reads the number: {status:?}");
            assert!(!row.driver.is_driven(), "a literal: {row:?}");
        }

        /// **A plain number after a bad first entry over a literal**:
        /// the slot was never driven, and the number releases the
        /// refused text it lands over.
        #[test]
        fn a_number_after_a_bad_first_entry_at_a_held_field_releases_it() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "zz");
            let (_, standing, _, _) = left(&mut driven);
            assert_eq!(standing.as_deref(), Some("zz"), "the bad entry stands");
            type_into_x(&mut driven, 0, "0.02");
            let (row, standing, pending, status) = left(&mut driven);
            assert_eq!(standing, None, "nothing stands: {status:?}");
            assert_eq!(pending, None, "nothing pending: {status:?}");
            assert_eq!(reads(&row), Some(0.02), "reads the number: {status:?}");
        }

        /// **A drag over a driven held field is refused in the slot
        /// row's words**: the press says the driven affordance, naming
        /// `w`, and the drag moves neither the draft nor the document.
        #[test]
        fn a_drag_over_a_driven_held_field_says_the_affordance() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "w/7");
            let committed = driven.app.session.committed_doc().clone();
            let held = edit(&mut driven).programs().expect("lowers");
            let painted = driven.quiet();
            let at = nth(&painted, driven_x, 0);
            drag(&mut driven, at, 6, |_| {});
            driven.settle();
            let (row, _, pending, status) = left(&mut driven);
            assert!(
                status.contains("driven by an expression over w"),
                "the drag is refused with the affordance: {status:?}"
            );
            assert!(row.driver.is_driven(), "still driven by w/7");
            assert_eq!(pending, None, "nothing pending");
            assert_eq!(
                edit(&mut driven).programs().expect("lowers"),
                held,
                "the draft holds what it held"
            );
            assert!(driven.app.session.committed_doc().bit_eq(&committed));
        }

        // ---- review rows (formwords-review-refused-entry) ----

        /// **A drag over a driven held field, then a typed number**:
        /// the drag leaves the expression and nothing pending, and the
        /// number typed next replaces it as one undo step.
        #[test]
        fn a_drag_then_a_typed_number_at_a_driven_held_field_lands_the_number_once() {
            let mut driven = with_w();
            type_into_x(&mut driven, 0, "w/7");
            let painted = driven.quiet();
            let at = nth(&painted, driven_x, 0);
            drag(&mut driven, at, 6, |_| {});
            driven.settle();
            let (row, _, pending, status) = left(&mut driven);
            assert!(row.driver.is_driven(), "the drag kept w/7: {status:?}");
            assert_eq!(pending, None, "the drag left nothing pending");
            let states = driven.app.session.history().len();
            let before = driven.app.session.committed_doc().clone();
            type_into_x(&mut driven, 0, "0.02");
            let (row, _, pending, status) = left(&mut driven);
            assert!(!row.driver.is_driven(), "a literal: {status:?}");
            assert_eq!(reads(&row), Some(0.02));
            assert_eq!(pending, None);
            assert_eq!(driven.app.session.history().len(), states + 1);
            assert!(
                driven
                    .app
                    .session
                    .slot_unit_refusal(profile(), row.slot)
                    .is_none(),
                "the literal's unit can be picked"
            );
            let out = driven.app.session.perform(SessionOp::Undo);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            driven.quiet();
            assert!(driven.app.session.committed_doc().bit_eq(&before));
            assert!(
                driven
                    .app
                    .session
                    .slot_unit_refusal(profile(), row.slot)
                    .is_some(),
                "undo reads `computed` again"
            );
        }

        /// **Ev's sequence at a held field of a step inserted in the
        /// draft** — one the document does not hold yet, so no slot
        /// door stands beside it: the inserted leg's x takes `w/7`,
        /// refuses `zz`, takes `w/2`, then a plain number, and the
        /// number is what lands.
        #[test]
        fn evs_sequence_at_a_held_field_of_an_inserted_step() {
            let mut driven = with_w();
            // Insert a leg after the anchor: its row is the draft's own.
            let painted = driven.quiet();
            let handle = nth(&painted, |run| run == crate::app::GLYPH_HANDLE, 0);
            driven.click_at(handle);
            let painted = driven.quiet();
            let insert = nth(&painted, |run| run == crate::pane::profile::INSERT_AFTER, 0);
            driven.click_at(insert);
            driven.quiet();
            // The inserted row's x is the second `x =` run.
            let x = |driven: &Driven| match held_step(driven, 1) {
                Step::LineTo(Target::Point(point)) => point.x,
                other => panic!("the inserted row is a point leg: {other:?}"),
            };
            let held_x = |driven: &mut Driven| format!("{:?}", edit(driven).loops()[0][1]);
            type_into_x(&mut driven, 1, "w/7");
            assert!(
                (x(&driven) - 0.01).abs() < 1e-12,
                "good entry: {}",
                held_x(&mut driven)
            );
            assert!(
                held_x(&mut driven).contains("Var"),
                "good entry is an expression"
            );
            type_into_x(&mut driven, 1, "zz");
            let (_, standing, _, _) = left(&mut driven);
            assert_eq!(standing.as_deref(), Some("zz"), "bad entry: it stands");
            type_into_x(&mut driven, 1, "w/2");
            let (_, standing, _, _) = left(&mut driven);
            assert_eq!(standing, None, "corrected entry: the bad one is gone");
            assert!(
                (x(&driven) - 0.035).abs() < 1e-12,
                "corrected: {}",
                held_x(&mut driven)
            );
            type_into_x(&mut driven, 1, "0.02");
            let (_, standing, _, status) = left(&mut driven);
            assert_eq!(standing, None, "number: nothing stands: {status:?}");
            assert_eq!(x(&driven), 0.02, "the number landed: {status:?}");
            assert!(
                !held_x(&mut driven).contains("Var"),
                "no expression is left at the inserted row: {}",
                held_x(&mut driven)
            );
        }
    }

    /// **One Escape, every reader**: refused text standing in a field
    /// above claims an Escape pressed with no field focused, and never
    /// takes the key from a field, a drag or a selection drawn after it
    /// (`widgets::escape`).
    mod escape_order {
        use eframe::egui;
        use pncad::document::SlotId;

        use super::{Driven, with_revolve};
        use crate::session::{Selection, SessionOp};

        fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
            egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }
        }

        /// Where the field after the row labelled `label` was painted.
        fn field(painted: &[(String, egui::Rect)], label: &str) -> egui::Pos2 {
            painted
                .windows(2)
                .find(|pair| pair[0].0 == label)
                .map(|pair| pair[1].1.center())
                .unwrap_or_else(|| panic!("a field follows {label:?}: {painted:?}"))
        }

        /// The revolve selected; refused text standing at the upper of
        /// its angle and heading rows; answers the pane, the revolve,
        /// the lower row's field and its slot.
        fn standing_above() -> (Driven, pncad::document::RecipeNodeId, egui::Pos2, SlotId) {
            let (mut driven, revolve) =
                with_revolve(|revolve| vec![SessionOp::Select(Selection::Node(revolve))]);
            let painted = driven.quiet();
            let slots = [SlotId::RevolveAngle, SlotId::AxisHeading];
            let mut at: Vec<(egui::Pos2, SlotId)> = slots
                .iter()
                .map(|&slot| (field(&painted, &driven.row(revolve, slot).label), slot))
                .collect();
            at.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
            let (upper, _) = at[0];
            let (lower, lower_slot) = at[1];
            assert!(lower.y > upper.y + 5.0, "two rows: {at:?}");
            driven.click_at(upper);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("5 furlongs".to_owned())]);
            driven.frame(vec![key(egui::Key::Enter, egui::Modifiers::default())]);
            driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "the premise: refused text stands above"
            );
            // The refusal said under the upper row moves the lower one.
            let _ = lower;
            let painted = driven.quiet();
            let lower = field(&painted, &driven.row(revolve, lower_slot).label);
            (driven, revolve, lower, lower_slot)
        }

        /// An edit typed into the lower field and abandoned with Escape
        /// writes nothing.
        #[test]
        fn escape_abandons_a_typed_edit_below_standing_text() {
            let (mut driven, _revolve, lower, _slot) = standing_above();
            let held = driven.app.session.committed_doc().clone();
            driven.click_at(lower);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("7".to_owned())]);
            let before = driven.app.drafts.expr_target;
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            let after = driven.app.drafts.expr_target;
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "Escape abandoned the edit, so nothing was written (draft {before:?} -> {after:?})"
            );
        }

        /// The revolve selected with a length `w` declared; refused
        /// text standing at its axis heading; answers the pane, `w`,
        /// and where `w`'s field is.
        fn standing_above_w() -> (Driven, pncad::document::VarId, egui::Pos2) {
            let (mut driven, revolve) = with_revolve(|revolve| {
                vec![
                    SessionOp::DeclareVar {
                        name: pncad::document::VarName::from_static("w"),
                        value: pncad::document::FreeVar::continuous(
                            pncad::document::Dimension::Length,
                            0.004,
                        ),
                    },
                    SessionOp::Select(Selection::Node(revolve)),
                ]
            });
            let painted = driven.quiet();
            let at = field(&painted, &driven.row(revolve, SlotId::AxisHeading).label);
            driven.click_at(at);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("5 furlongs".to_owned())]);
            driven.frame(vec![key(egui::Key::Enter, egui::Modifiers::default())]);
            let painted = driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "the premise: refused text stands above"
            );
            let w = crate::props::variable_rows(driven.app.session.doc())
                .into_iter()
                .find(|row| crate::tree::spelled_var(&row.label) == "w")
                .expect("w is declared")
                .var;
            let below = painted
                .iter()
                .find(|(run, _)| run == crate::app::VARIABLES_TAB_TITLE)
                .map(|(_, rect)| rect.bottom())
                .unwrap_or_else(|| panic!("the variables list: {painted:?}"));
            let at = painted
                .iter()
                .find(|(run, rect)| rect.top() > below && run.trim_start().starts_with("w"))
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("w's field: {painted:?}"));
            (driven, w, at)
        }

        /// **The `edit w` door's focus**, then an edit typed into `w`
        /// and abandoned with Escape: nothing is written.
        #[test]
        fn escape_abandons_a_variable_edit_below_standing_text() {
            let (mut driven, w, _) = standing_above_w();
            let held = driven.app.session.committed_doc().clone();
            driven.app.drafts.variable_focus = Some(crate::drafts::VariableFocus::Var(w));
            driven.frame(Vec::new());
            driven.frame(Vec::new());
            assert!(
                driven.ctx.text_edit_focused(),
                "the premise: w's field has the keyboard"
            );
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("9".to_owned())]);
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            let after = driven.app.drafts.expr_target;
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "Escape abandoned w's edit, so nothing was written (standing after: {after:?})"
            );
        }

        /// A drag on `w`'s field abandoned with Escape writes nothing.
        #[test]
        fn escape_abandons_a_variable_drag_below_standing_text() {
            let (mut driven, _, from) = standing_above_w();
            let held = driven.app.session.committed_doc().clone();
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = from + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(from)]);
            driven.frame(vec![button(from, true)]);
            for step in 1..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    from.lerp(to, step as f32 / 6.0),
                )]);
            }
            let gesture = !driven.app.session.doc().bit_eq(&held);
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            let after = driven.app.drafts.expr_target;
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "Escape abandoned the drag on w, so nothing was written (previewing {gesture}, standing after {after:?})"
            );
            assert!(
                driven.app.session.doc().bit_eq(&held),
                "and no preview of it is left in the session"
            );
        }

        /// A label's text selection is let go of on Escape (egui's
        /// `LabelSelectionState`, read at the end of the pass).
        #[test]
        fn escape_lets_go_of_a_label_selection() {
            let mut driven = Driven::with(Vec::new());
            let painted = driven.quiet();
            let rect = painted
                .iter()
                .find(|(run, _)| run == "untitled")
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("a label: {painted:?}"));
            let (from, to) = (
                rect.left_center() + egui::vec2(1.0, 0.0),
                rect.right_center() - egui::vec2(1.0, 0.0),
            );
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(from)]);
            driven.frame(vec![button(from, true)]);
            for step in 1..=4 {
                driven.frame(vec![egui::Event::PointerMoved(
                    from.lerp(to, step as f32 / 4.0),
                )]);
            }
            driven.frame(vec![button(to, false)]);
            driven.frame(Vec::new());
            let selected = |driven: &Driven| {
                driven
                    .ctx
                    .with_plugin(|state: &mut egui::text_selection::LabelSelectionState| {
                        state.has_selection()
                    })
            };
            assert_eq!(
                selected(&driven),
                Some(true),
                "the premise: the label's text is selected"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.frame(Vec::new());
            assert_eq!(
                selected(&driven),
                Some(false),
                "Escape lets go of the selection"
            );
        }

        /// **A label's selection takes the Escape** that lets go of it:
        /// the Checks window stays open.
        #[test]
        fn escape_letting_go_of_a_label_selection_leaves_checks_open() {
            let mut driven = Driven::with(Vec::new());
            driven.app.checks_shown = true;
            let painted = driven.quiet();
            let rect = painted
                .iter()
                .find(|(run, _)| run == "untitled")
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("a label: {painted:?}"));
            let (from, to) = (
                rect.left_center() + egui::vec2(1.0, 0.0),
                rect.right_center() - egui::vec2(1.0, 0.0),
            );
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(from)]);
            driven.frame(vec![button(from, true)]);
            for step in 1..=4 {
                driven.frame(vec![egui::Event::PointerMoved(
                    from.lerp(to, step as f32 / 4.0),
                )]);
            }
            driven.frame(vec![button(to, false)]);
            driven.frame(Vec::new());
            assert!(driven.app.checks_shown, "the premise: Checks is open");
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.frame(Vec::new());
            assert!(
                driven.app.checks_shown,
                "the selection took the Escape, so Checks stays open"
            );
        }

        /// Control: the same edit with Enter lands.
        #[test]
        fn control_enter_lands_the_typed_edit_below() {
            let (mut driven, _, lower, _) = standing_above();
            let held = driven.app.session.committed_doc().clone();
            driven.click_at(lower);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("7".to_owned())]);
            driven.frame(vec![key(egui::Key::Enter, egui::Modifiers::default())]);
            driven.quiet();
            assert!(
                !driven.app.session.committed_doc().bit_eq(&held),
                "Enter lands the edit"
            );
        }

        /// A drag on the lower field abandoned with Escape writes
        /// nothing.
        #[test]
        fn escape_abandons_a_drag_below_standing_text() {
            let (mut driven, _, lower, _) = standing_above();
            let held = driven.app.session.committed_doc().clone();
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = lower + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(lower)]);
            driven.frame(vec![button(lower, true)]);
            for step in 1..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    lower.lerp(to, step as f32 / 6.0),
                )]);
            }
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "Escape abandoned the drag, so nothing was written"
            );
            assert!(
                driven.app.session.doc().bit_eq(&held),
                "and no preview of it is left in the session"
            );
        }

        /// **A line coming or going above a field mid-drag does not
        /// orphan the drag**: the refused text above is put back while
        /// the lower field is dragged, its note goes, and the field moves
        /// up under the pointer. Its id is its slot's
        /// (`widgets::slot_field_key`), not its place, so the release
        /// still ends the gesture: the drag lands and no preview stands.
        #[test]
        fn a_line_leaving_above_a_dragged_field_leaves_its_drag_whole() {
            let (mut driven, _, lower, _) = standing_above();
            let held = driven.app.session.committed_doc().clone();
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = lower + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(lower)]);
            driven.frame(vec![button(lower, true)]);
            for step in 1..=3 {
                driven.frame(vec![egui::Event::PointerMoved(
                    lower.lerp(to, step as f32 / 6.0),
                )]);
            }
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "the premise: the refused text and its note stand above"
            );
            driven.app.drafts.expr_target = None;
            driven.app.drafts.expr_text.clear();
            for step in 4..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    lower.lerp(to, step as f32 / 6.0),
                )]);
            }
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert!(
                !driven.app.session.committed_doc().bit_eq(&held),
                "the release landed the drag"
            );
            assert!(
                driven
                    .app
                    .session
                    .doc()
                    .bit_eq(driven.app.session.committed_doc()),
                "and no preview is left in flight"
            );
        }

        /// "One Escape does one thing" — an
        /// Escape a drag in progress takes (egui aborts it) is the
        /// drag's, so the refused text standing above is left alone.
        #[test]
        fn escape_abandoning_a_drag_leaves_the_standing_text() {
            let (mut driven, _, lower, _) = standing_above();
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = lower + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(lower)]);
            driven.frame(vec![button(lower, true)]);
            for step in 1..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    lower.lerp(to, step as f32 / 6.0),
                )]);
            }
            assert!(driven.ctx.dragged_id().is_some(), "the premise: a drag");
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            let after = driven.app.drafts.expr_target;
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert!(
                after.is_some(),
                "the Escape was the drag's; the refused text above still stands"
            );
        }

        /// An Escape that closes an open menu is
        /// the menu's, so the refused text standing above is left
        /// alone.
        #[test]
        fn escape_closing_a_menu_leaves_the_standing_text() {
            let (mut driven, _, _, _) = standing_above();
            let painted = driven.quiet();
            let theme = painted
                .iter()
                .find(|(run, _)| run.starts_with("Theme: "))
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("the theme picker: {painted:?}"));
            driven.click_at(theme);
            assert!(
                egui::Popup::is_any_open(&driven.ctx),
                "the premise: the menu is open"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.frame(Vec::new());
            assert!(
                !egui::Popup::is_any_open(&driven.ctx),
                "the premise: Escape closed the menu"
            );
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "the Escape was the menu's; the refused text above still stands"
            );
        }

        /// An Escape typed into ANOTHER field is
        /// that field's (`properties.rs`'s `focused_before` check), so
        /// the refused text standing above is left alone. Guards the
        /// focus check, which no other test does.
        #[test]
        fn escape_typed_into_another_field_leaves_the_standing_text() {
            let (mut driven, _, lower, _) = standing_above();
            driven.click_at(lower);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("7".to_owned())]);
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "the Escape was the lower field's; the refused text above still stands"
            );
        }

        /// An Escape typed into the
        /// field that holds the refused text puts back the value held.
        #[test]
        fn escape_in_the_slot_field_holding_refused_text_puts_it_back() {
            let (mut driven, _, _, _) = standing_above();
            let painted = driven.quiet();
            let at = painted
                .iter()
                .find(|(run, _)| run.contains("5 furlongs"))
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("the field shows the text: {painted:?}"));
            driven.click_at(at);
            assert!(
                driven.ctx.text_edit_focused(),
                "the premise: the field is focused"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.quiet();
            assert_eq!(
                driven.app.drafts.expr_target, None,
                "Escape in the field put back the value held"
            );
        }

        /// An edit typed into the field
        /// holding the refused text, then Escape: the revert claims it,
        /// the `DragValue` sees it too, and nothing is written.
        #[test]
        fn escape_typed_into_the_standing_field_writes_nothing() {
            let (mut driven, _, _, _) = standing_above();
            let held = driven.app.session.committed_doc().clone();
            let painted = driven.quiet();
            let at = painted
                .iter()
                .find(|(run, _)| run.contains("5 furlongs"))
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("the field shows the text: {painted:?}"));
            driven.click_at(at);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text("9".to_owned())]);
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "nothing was written"
            );
            assert_eq!(driven.app.drafts.expr_target, None, "the value is back");
        }

        /// A combo box drawn BELOW the
        /// row whose revert acts still sees its Escape and closes.
        #[test]
        fn escape_closes_a_combo_below_standing_text() {
            let (mut driven, _, _, _) = standing_above();
            let painted = driven.quiet();
            let unit = painted
                .iter()
                // The angle's unit is behind its row's doors (`…`).
                .filter(|(run, _)| run == crate::widgets::DOORS)
                .map(|(_, rect)| rect.center())
                .max_by(|a, b| a.y.total_cmp(&b.y))
                .unwrap_or_else(|| panic!("the angle's unit picker: {painted:?}"));
            driven.click_at(unit);
            assert!(
                egui::Popup::is_any_open(&driven.ctx),
                "the premise: the combo is open"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.frame(Vec::new());
            assert!(
                !egui::Popup::is_any_open(&driven.ctx),
                "Escape closed the combo below"
            );
        }

        /// The premise
        /// `escape_abandons_a_drag_below_standing_text` leaves unsaid —
        /// that its drag moves the value at all.
        #[test]
        fn the_drag_below_standing_text_previews_a_change() {
            let (mut driven, _, lower, _) = standing_above();
            let held = driven.app.session.committed_doc().clone();
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = lower + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(lower)]);
            driven.frame(vec![button(lower, true)]);
            for step in 1..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    lower.lerp(to, step as f32 / 6.0),
                )]);
            }
            assert!(
                !driven.app.session.doc().bit_eq(&held),
                "the drag previews a change, so a commit would be seen"
            );
        }

        /// A drag on the row below
        /// standing text, abandoned with Escape, is CANCELLED — the
        /// session holds no preview once the button is up, and the
        /// doors a value gesture refuses (New…) open again. At head the
        /// revert above clears the draft mid-frame, the refusal note
        /// under it is not drawn, the lower field's id shifts, egui
        /// never reports `drag_stopped` for it, and the gesture is left
        /// in flight until that field is dragged again.
        #[test]
        fn escape_abandoning_a_drag_below_standing_text_leaves_no_preview() {
            let (mut driven, _, lower, _) = standing_above();
            let held = driven.app.session.committed_doc().clone();
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = lower + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(lower)]);
            driven.frame(vec![button(lower, true)]);
            for step in 1..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    lower.lerp(to, step as f32 / 6.0),
                )]);
            }
            assert!(
                !driven.app.session.doc().bit_eq(&held),
                "the premise: the drag previews a change"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            let previewing = !driven
                .app
                .session
                .doc()
                .bit_eq(driven.app.session.committed_doc());
            driven.app.perform_batch(vec![SessionOp::NewDocument {
                name: "next".to_owned(),
            }]);
            driven.quiet();
            assert!(
                !previewing,
                "Escape cancelled the drag; no preview is left in flight (New… then gave {:?})",
                driven.app.session.backing()
            );
        }

        /// A claimed Escape is claimed for its
        /// own frame only — the next Escape, with nothing left to take
        /// it, closes the windows. Guards `Claim::pass`.
        #[test]
        fn a_claimed_escape_leaves_the_next_for_the_windows() {
            let (mut driven, _, _, _) = standing_above();
            driven.app.checks_shown = true;
            driven.quiet();
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.quiet();
            assert_eq!(driven.app.drafts.expr_target, None, "the premise: reverted");
            assert!(
                driven.app.checks_shown,
                "the premise: the revert claimed it"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.quiet();
            assert!(
                !driven.app.checks_shown,
                "the second Escape is the windows'"
            );
        }

        /// The latch is a frame late.
        /// A combo box open on a row that stops being drawn (the
        /// selection moved without a click) is abandoned at egui's end
        /// of pass, after `unclaimed_at_end` recorded it as open; the
        /// next Escape has nothing to take it, yet the windows stay.
        #[test]
        fn an_abandoned_menu_does_not_swallow_the_next_escape() {
            let (mut driven, revolve) =
                with_revolve(|revolve| vec![SessionOp::Select(Selection::Node(revolve))]);
            let painted = driven.quiet();
            let unit = painted
                .iter()
                // A unit is behind its row's doors (`…`), a menu.
                .find(|(run, _)| run == crate::widgets::DOORS)
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("a unit picker: {painted:?}"));
            let _ = revolve;
            driven.click_at(unit);
            assert!(
                egui::Popup::is_any_open(&driven.ctx),
                "the premise: the unit menu is open"
            );
            driven.app.checks_shown = true;
            driven
                .app
                .perform_batch(vec![SessionOp::Select(Selection::None)]);
            driven.frame(Vec::new());
            assert!(
                !egui::Popup::is_any_open(&driven.ctx),
                "the premise: the menu was abandoned"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.quiet();
            assert!(
                !driven.app.checks_shown,
                "nothing held the Escape, so the windows close"
            );
        }

        /// An Escape that abandons a drag
        /// below standing text, with Checks open, does exactly that: the
        /// drag is cancelled, the refused text stands, Checks stays open,
        /// and New… is open again.
        #[test]
        fn escape_abandoning_a_drag_below_standing_text_with_checks_open_does_one_thing() {
            let (mut driven, _, lower, _) = standing_above();
            driven.app.checks_shown = true;
            driven.quiet();
            let held = driven.app.session.committed_doc().clone();
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let to = lower + egui::vec2(60.0, 0.0);
            driven.frame(vec![egui::Event::PointerMoved(lower)]);
            driven.frame(vec![button(lower, true)]);
            for step in 1..=6 {
                driven.frame(vec![egui::Event::PointerMoved(
                    lower.lerp(to, step as f32 / 6.0),
                )]);
            }
            assert!(
                !driven.app.session.doc().bit_eq(&held),
                "the premise: the drag previews a change"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "nothing written"
            );
            assert!(driven.app.session.doc().bit_eq(&held), "no preview left");
            assert!(driven.app.drafts.expr_target.is_some(), "the text stands");
            assert!(driven.app.checks_shown, "Checks stays open");
            driven.app.perform_batch(vec![SessionOp::NewDocument {
                name: "next".to_owned(),
            }]);
            driven.quiet();
            assert!(
                matches!(
                    driven.app.session.backing(),
                    crate::session::Backing::Named(_)
                ),
                "New… is open again: {:?}",
                driven.app.session.backing()
            );
        }

        /// With Add part open and refused
        /// text standing, one Escape puts the text back and leaves the
        /// chooser open; the next closes it.
        #[test]
        fn escape_with_add_part_open_puts_back_the_text_only() {
            let (mut driven, _, _, _) = standing_above();
            driven.app.part_chooser = Some(crate::parts::PartChooser::opened(
                driven.app.session.part_census(),
            ));
            driven.quiet();
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.quiet();
            assert_eq!(driven.app.drafts.expr_target, None, "the text was put back");
            assert!(driven.app.part_chooser.is_some(), "and Add part stays open");
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.quiet();
            assert!(
                driven.app.part_chooser.is_none(),
                "the next Escape closes it"
            );
        }

        /// An Escape that lets go of a
        /// label's selection leaves the refused text standing.
        #[test]
        fn escape_letting_go_of_a_label_selection_leaves_the_standing_text() {
            let (mut driven, _, _, _) = standing_above();
            let painted = driven.quiet();
            let rect = painted
                .iter()
                .find(|(run, _)| run == "untitled")
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("a label: {painted:?}"));
            let (from, to) = (
                rect.left_center() + egui::vec2(1.0, 0.0),
                rect.right_center() - egui::vec2(1.0, 0.0),
            );
            let button = |at, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(from)]);
            driven.frame(vec![button(from, true)]);
            for step in 1..=4 {
                driven.frame(vec![egui::Event::PointerMoved(
                    from.lerp(to, step as f32 / 4.0),
                )]);
            }
            driven.frame(vec![button(to, false)]);
            driven.frame(Vec::new());
            let selected = |driven: &Driven| {
                driven
                    .ctx
                    .with_plugin(|state: &mut egui::text_selection::LabelSelectionState| {
                        state.has_selection()
                    })
            };
            assert_eq!(selected(&driven), Some(true), "the premise: selected");
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "the premise: text stands"
            );
            driven.frame(vec![key(egui::Key::Escape, egui::Modifiers::default())]);
            driven.frame(Vec::new());
            assert_eq!(
                selected(&driven),
                Some(false),
                "Escape let go of the selection"
            );
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "and only that: the refused text still stands"
            );
        }
    }

    /// **A slot row's value field over a refused entry** — the Properties
    /// pane's half of what `profile_editor_fields`' held-field rows ask:
    /// the startup extrude's depth, typed into as a person types.
    mod refused_slot_entry {
        use eframe::egui;
        use pncad::document::SlotId;

        use super::{Driven, extrude};
        use crate::session::{Selection, SessionOp};

        /// The plate fixture with a length `w` of 4 mm declared, the
        /// extrude selected.
        fn with_w() -> Driven {
            let mut driven = Driven::with(vec![
                SessionOp::DeclareVar {
                    name: pncad::document::VarName::from_static("w"),
                    value: pncad::document::FreeVar::continuous(
                        pncad::document::Dimension::Length,
                        0.004,
                    ),
                },
                SessionOp::Select(Selection::Node(extrude())),
            ]);
            driven.quiet();
            driven
        }

        /// Type `text` into the depth's field, replacing what it holds,
        /// and press Enter.
        fn type_depth(driven: &mut Driven, text: &str) {
            let label = driven.row(extrude(), SlotId::Distance).label;
            let painted = driven.quiet();
            let at = painted
                .windows(2)
                .find(|pair| pair[0].0 == label)
                .map(|pair| pair[1].1.center())
                .unwrap_or_else(|| panic!("the depth's field follows {label:?}: {painted:?}"));
            let key = |key, modifiers| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            driven.click_at(at);
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text(text.to_owned())]);
            driven.frame(vec![key(egui::Key::Enter, egui::Modifiers::default())]);
            driven.quiet();
        }

        /// The depth as the document holds it, the refused text standing
        /// in its field if one does, and what the status line says.
        fn left(driven: &Driven) -> (crate::props::SlotRow, Option<String>, String) {
            let row = driven.row(extrude(), SlotId::Distance);
            let standing = (driven.app.drafts.expr_target == Some((extrude(), SlotId::Distance)))
                .then(|| driven.app.drafts.expr_text.clone());
            let status = driven
                .app
                .status
                .as_ref()
                .map(|said| said.text().to_owned())
                .unwrap_or_default();
            (row, standing, status)
        }

        /// The one value a row reads, if it reads one.
        fn reads(row: &crate::props::SlotRow) -> Option<f64> {
            row.value
                .as_ref()
                .ok()
                .and_then(crate::props::Reading::one)
                .map(|v| v.as_f64())
        }

        /// **A refused entry is said once, under its field, and not on
        /// the toolbar too**: the parse refusal held in the field is left
        /// off the frame's status line (`retype_draft` filters the
        /// verdict). Red if the toolbar repeats the parser's sentence.
        #[test]
        fn a_refused_entry_is_not_said_again_on_the_toolbar() {
            let mut driven = with_w();
            type_depth(&mut driven, "5 inches");
            let painted = driven.quiet();
            assert!(
                driven.app.drafts.expr_target.is_some(),
                "premise: the text stands"
            );
            let said: Vec<&String> = painted
                .iter()
                .map(|(run, _)| run)
                .filter(|run| run.contains("inches") && run.as_str() != "5 inches")
                .collect();
            assert_eq!(said.len(), 1, "said once, under the field: {said:#?}");
            assert!(
                said[0].starts_with("\"inches\" is not a unit:"),
                "in the field's words: {said:#?}"
            );
        }

        /// **A depth typed `0` is the constant and draws no offer; one
        /// typed `0 mm` is the person's value** (G4, DESIGN
        /// `[variables.literals]`): beside a plate whose corners are typed
        /// `0 m`, the lone `0` reads the constant zero and nothing is
        /// offered, while `0 mm` is offered those equal free zeros.
        #[test]
        fn a_depth_typed_zero_is_the_constant_and_draws_no_offer() {
            for (text, offers) in [("0", false), ("0 mm", true)] {
                let mut driven = with_w();
                type_depth(&mut driven, text);
                let painted = driven.quiet();
                let offered = painted
                    .iter()
                    .any(|(run, _)| run == crate::pane::properties::OFFERED);
                assert_eq!(offered, offers, "{text:?}: whether an offer is drawn");
                let doc = driven.app.session.committed_doc();
                let depth = doc
                    .slot(extrude(), SlotId::Distance)
                    .expect("the extrude's depth reads a variable");
                assert_eq!(
                    doc.lowers_to_constant(depth),
                    !offers,
                    "{text:?}: whether the depth reads the constant"
                );
            }
        }

        /// **An unknown unit is said under its field, naming the units
        /// a length takes, and Escape puts back the value held**: the
        /// text stands in the field until then, and the document never
        /// moved.
        #[test]
        fn an_unknown_unit_is_said_under_its_field_and_escape_reverts() {
            let mut driven = with_w();
            let held = driven.app.session.committed_doc().clone();
            type_depth(&mut driven, "5 inches");
            let (_, standing, _) = left(&driven);
            assert_eq!(standing.as_deref(), Some("5 inches"), "the text stands");
            let painted = driven.quiet();
            let field = painted
                .iter()
                .find(|(run, _)| run.contains("5 inches"))
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("the field shows the text: {painted:?}"));
            let said = painted
                .iter()
                .find(|(run, _)| run.contains("\"inches\" is not a unit: a length"))
                .map(|(run, rect)| (run.clone(), *rect))
                .unwrap_or_else(|| panic!("the refusal is said: {painted:?}"));
            assert!(
                said.0.contains("mm, cm, m") && said.0.contains(" in"),
                "it names the units a length takes: {}",
                said.0
            );
            assert!(
                said.1.top() >= field.bottom() && said.1.top() - field.bottom() < 60.0,
                "it is said just under the field ({:?} under {field:?})",
                said.1
            );
            driven.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }]);
            driven.quiet();
            let (_, standing, _) = left(&driven);
            assert_eq!(standing, None, "Escape gives the field back its value");
            assert!(
                driven.app.session.committed_doc().bit_eq(&held),
                "and nothing was written"
            );
        }

        /// **Ev's sequence at a slot field**: a good entry, a bad one,
        /// the corrected one, then a plain number. The refused text
        /// stands only until the next entry lands, the corrected entry
        /// commits, and the number replaces the expression as one undo
        /// step, after which the slot is a literal whose unit can be
        /// picked.
        #[test]
        fn a_refused_entry_at_a_slot_field_goes_once_the_next_one_lands() {
            let mut driven = with_w();
            type_depth(&mut driven, "w");
            let (row, standing, _) = left(&driven);
            assert!(row.driver.is_driven(), "good entry: driven by w");
            assert_eq!(standing, None, "good entry: nothing stands");
            type_depth(&mut driven, "zz");
            let (_, standing, _) = left(&driven);
            assert_eq!(standing.as_deref(), Some("zz"), "bad entry: it stands");
            type_depth(&mut driven, "w*2");
            let (row, standing, status) = left(&driven);
            assert_eq!(standing, None, "corrected entry: the bad one is gone");
            assert_eq!(reads(&row), Some(0.008), "corrected entry: {status:?}");
            let states = driven.app.session.history().len();
            let corrected = driven.app.session.committed_doc().clone();
            type_depth(&mut driven, "0.02");
            let (row, standing, status) = left(&driven);
            assert_eq!(standing, None, "number: nothing stands");
            assert!(
                !row.driver.is_driven(),
                "number: the literal replaced the expression: {row:?} ({status:?})"
            );
            assert_eq!(reads(&row), Some(0.02), "number: reads what was typed");
            assert_eq!(
                driven
                    .app
                    .session
                    .slot_unit_refusal(extrude(), SlotId::Distance)
                    .map(|refusal| refusal.to_string()),
                None,
                "number: the unit picker reads the literal's unit, not `computed`"
            );
            assert_eq!(
                driven.app.session.history().len(),
                states + 1,
                "number: one history state"
            );
            driven.app.perform_batch(vec![SessionOp::Undo]);
            driven.quiet();
            assert!(
                driven.app.session.committed_doc().bit_eq(&corrected),
                "one undo takes the number back to w*2"
            );
            driven.app.perform_batch(vec![SessionOp::Redo]);
            driven.quiet();
            let (row, ..) = left(&driven);
            assert_eq!(reads(&row), Some(0.02), "redo lands the number again");
            assert!(!row.driver.is_driven(), "redo: a literal again");
        }

        /// **A plain number straight after the bad entry** — the other
        /// way back Ev reported: it lands over the expression standing,
        /// and the refused text goes with it.
        #[test]
        fn a_number_after_a_refused_entry_at_a_slot_field_lands() {
            let mut driven = with_w();
            type_depth(&mut driven, "w");
            type_depth(&mut driven, "zz");
            type_depth(&mut driven, "0.02");
            let (row, standing, status) = left(&driven);
            assert_eq!(standing, None, "nothing stands: {status:?}");
            assert_eq!(reads(&row), Some(0.02), "reads the number: {status:?}");
            assert!(!row.driver.is_driven(), "a literal: {row:?}");
        }

        /// **An entry at another field leaves the refused text
        /// standing**: a number landed at the profile's anchor does not
        /// release the depth's `zz`, and the depth's own number does.
        #[test]
        fn an_entry_at_another_field_leaves_the_refused_text_standing() {
            let mut driven = with_w();
            type_depth(&mut driven, "zz");
            driven.app.perform_batch(vec![SessionOp::SetSlot {
                node: super::startup_node(0),
                slot: SlotId::Profile {
                    loop_: 0,
                    step: 0,
                    arg: pncad::document::StepArg::PointX,
                },
                value: crate::props::SlotValue::Continuous(0.001),
            }]);
            driven.quiet();
            let (_, standing, status) = left(&driven);
            assert_eq!(
                standing.as_deref(),
                Some("zz"),
                "another field's entry leaves it: {status:?}"
            );
            type_depth(&mut driven, "0.02");
            let (row, standing, status) = left(&driven);
            assert_eq!(standing, None, "its own field's entry releases it");
            assert_eq!(reads(&row), Some(0.02), "{status:?}");
        }

        /// **A plain number after a bad first entry over a literal**:
        /// the slot was never driven, and the number releases the
        /// refused text it lands over.
        #[test]
        fn a_number_after_a_bad_first_entry_at_a_slot_field_releases_it() {
            let mut driven = with_w();
            type_depth(&mut driven, "zz");
            let (_, standing, _) = left(&driven);
            assert_eq!(standing.as_deref(), Some("zz"), "the bad entry stands");
            type_depth(&mut driven, "0.02");
            let (row, standing, status) = left(&driven);
            assert_eq!(standing, None, "nothing stands: {status:?}");
            assert_eq!(reads(&row), Some(0.02), "reads the number: {status:?}");
        }

        // ---- review rows (formwords-review-refused-entry) ----

        /// The unnamed variables the document holds that nothing reads:
        /// a row compares them before and after (VR7 — an unnamed
        /// variable goes with its reader).
        fn unread(
            doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
        ) -> Vec<pncad::document::VarId> {
            let readers = doc.reader_counts();
            doc.var_ids()
                .into_iter()
                .filter(|var| {
                    doc.var_name(*var).is_none() && readers.get(var).copied().unwrap_or(0) == 0
                })
                .collect()
        }

        /// One op through the app's own door, as a field's frame hands
        /// it over.
        fn enter(driven: &mut Driven, op: SessionOp) {
            driven.app.perform_batch(vec![op]);
            driven.quiet();
        }

        /// **Ev's sequence at every slot field the Properties pane draws**
        /// — every slot of the plate fixture's three nodes and of a
        /// revolve, each through the ops its field emits: a good entry
        /// reading a variable of its dimension, a bad one, the corrected
        /// one, then the slot's own number. The refused text stands only
        /// until the next entry; the number replaces the expression as
        /// one undo step that undo takes back bit-equal and redo lands
        /// again, `computed` under the expression and the literal's unit
        /// after it, and no unnamed variable is left unread.
        #[test]
        fn evs_sequence_at_every_slot_field() {
            let (mut driven, revolve) = super::with_revolve(|_| Vec::new());
            let nodes = [
                super::startup_node(0),
                super::startup_node(1),
                super::startup_node(2),
                revolve,
            ];
            let start = unread(driven.app.session.committed_doc());
            let mut ran = 0;
            for (n, node) in nodes.into_iter().enumerate() {
                let rows = crate::props::slot_rows(driven.app.session.doc(), node);
                for (r, row) in rows.into_iter().enumerate() {
                    let Some(value) = row.value.as_ref().ok().and_then(crate::props::Reading::one)
                    else {
                        continue;
                    };
                    if row.driver.is_driven() {
                        continue;
                    }
                    let free = match value {
                        crate::props::SlotValue::Continuous(v) => {
                            pncad::document::FreeVar::continuous(row.dimension, v)
                        }
                        crate::props::SlotValue::Count(c) => {
                            pncad::document::FreeVar::Count { value: c }
                        }
                    };
                    let name = format!("rv{n}x{r}");
                    let at = format!("{} of node {n}", row.label);
                    enter(
                        &mut driven,
                        SessionOp::DeclareVar {
                            name: pncad::document::VarName::new(&name).expect("a name"),
                            value: free,
                        },
                    );
                    let slot = row.slot;
                    let text = |text: String| SessionOp::SetSlotExpression { node, slot, text };
                    enter(&mut driven, text(name.clone()));
                    let good = driven.row(node, slot);
                    if !good.driver.is_driven() {
                        // The slot refused its own variable (an output,
                        // a door of its own): not a field Ev's sequence
                        // reaches.
                        continue;
                    }
                    enter(&mut driven, text("zz".to_owned()));
                    assert_eq!(
                        driven.app.drafts.expr_target,
                        Some((node, slot)),
                        "{at}: the bad entry stands"
                    );
                    enter(&mut driven, text(format!("{name} * 1")));
                    assert_eq!(driven.app.drafts.expr_target, None, "{at}: corrected");
                    let corrected_row = driven.row(node, slot);
                    assert!(corrected_row.driver.is_driven(), "{at}: {corrected_row:?}");
                    enter(&mut driven, text("zz".to_owned()));
                    let corrected = driven.app.session.committed_doc().clone();
                    let states = driven.app.session.history().len();
                    enter(&mut driven, SessionOp::SetSlot { node, slot, value });
                    let status = driven
                        .app
                        .status
                        .as_ref()
                        .map(|said| said.text().to_owned())
                        .unwrap_or_default();
                    let typed = driven.row(node, slot);
                    assert_eq!(driven.app.drafts.expr_target, None, "{at}: {status}");
                    assert!(!typed.driver.is_driven(), "{at}: {typed:?} {status}");
                    assert_eq!(
                        typed
                            .value
                            .as_ref()
                            .ok()
                            .and_then(crate::props::Reading::one),
                        Some(value),
                        "{at}"
                    );
                    assert_eq!(driven.app.session.history().len(), states + 1, "{at}");
                    let unit_refused = |driven: &Driven| {
                        driven.app.session.slot_unit_refusal(node, slot).is_some()
                    };
                    let has_units = !crate::props::unit_options(row.dimension).is_empty();
                    if has_units {
                        assert!(!unit_refused(&driven), "{at}: the literal's unit");
                    }
                    assert_eq!(
                        unread(driven.app.session.committed_doc()),
                        start,
                        "{at}: no unnamed variable is left unread"
                    );
                    enter(&mut driven, SessionOp::Undo);
                    assert!(
                        driven.app.session.committed_doc().bit_eq(&corrected),
                        "{at}: undo restores the expression bit-equal"
                    );
                    if has_units {
                        assert!(unit_refused(&driven), "{at}: `computed` after undo");
                    }
                    enter(&mut driven, SessionOp::Redo);
                    assert!(!driven.row(node, slot).driver.is_driven(), "{at}: redo");
                    if has_units {
                        assert!(!unit_refused(&driven), "{at}: unit after redo");
                    }
                    ran += 1;
                }
            }
            assert!(ran >= 20, "the sequence ran at {ran} slots");
        }

        /// **A number typed at a slot reading a SHARED named variable**
        /// makes that slot its own literal and touches nothing else: the
        /// variable keeps its value and its name, its other reader still
        /// reads it, and nothing unnamed is left unread.
        #[test]
        fn a_number_over_a_shared_variable_leaves_it_and_its_other_reader() {
            let mut driven = with_w();
            let start = unread(driven.app.session.committed_doc());
            let profile = super::startup_node(0);
            let other = SlotId::Profile {
                loop_: 0,
                step: 2,
                arg: pncad::document::StepArg::TargetX,
            };
            enter(
                &mut driven,
                SessionOp::SetSlotExpression {
                    node: profile,
                    slot: other,
                    text: "w".to_owned(),
                },
            );
            type_depth(&mut driven, "w");
            let doc = driven.app.session.committed_doc().clone();
            let w = doc.var_named("w").expect("w");
            let free = doc.free(w).cloned().expect("w is free");
            let readers = doc.reader_counts().get(&w).copied();
            assert_eq!(readers, Some(2), "two readers of w");
            type_depth(&mut driven, "0.02");
            let doc = driven.app.session.committed_doc().clone();
            assert!(!driven.row(extrude(), SlotId::Distance).driver.is_driven());
            assert!(
                doc.free(w).is_some_and(|now| now.bit_eq(&free)),
                "w unmoved"
            );
            assert_eq!(doc.var_named("w"), Some(w), "w keeps its name");
            assert_eq!(doc.reader_counts().get(&w).copied(), Some(1));
            assert!(
                driven.row(profile, other).driver.is_driven(),
                "still reads w"
            );
            assert_eq!(unread(&doc), start, "no unnamed variable is left unread");
        }

        /// **A drag over a driven slot is refused, opens no gesture, and
        /// a number typed after it lands**: the begin is refused as
        /// driven; a preview and a commit naming the slot find nothing
        /// open, before the number and after it.
        #[test]
        fn a_refused_drag_then_a_typed_number_leaves_no_gesture_open() {
            let mut driven = with_w();
            type_depth(&mut driven, "w");
            let (node, slot) = (extrude(), SlotId::Distance);
            let begun = driven
                .app
                .session
                .perform(SessionOp::BeginGesture { node, slot });
            assert!(
                matches!(
                    begun.refusal,
                    Some(crate::session::Refusal::DrivenByExpression { .. })
                ),
                "the drag is refused as driven: {:?}",
                begun.refusal
            );
            type_depth(&mut driven, "0.02");
            let (row, _, status) = left(&driven);
            assert!(!row.driver.is_driven(), "{status}");
            let before = driven.app.session.committed_doc().clone();
            let preview = driven.app.session.perform(SessionOp::PreviewGesture {
                node,
                slot,
                value: 0.05,
            });
            assert!(preview.refusal.is_some(), "no gesture is open to preview");
            let commit = driven
                .app
                .session
                .perform(SessionOp::CommitGesture { node, slot });
            assert!(commit.refusal.is_some(), "no gesture is open to commit");
            assert!(driven.app.session.committed_doc().bit_eq(&before));
        }

        /// **The pane's `range?` greys from the session's admission
        /// door**, at a slot and at a variable. Over a depth a formula
        /// defines, the button's hover is the kernel's refusal and its
        /// click starts nothing; after a typed number the same button
        /// starts a run. A variable whose document does not build greys
        /// the same way, in the witness's words.
        #[test]
        fn the_range_buttons_grey_from_the_admission_door() {
            // The depth's doors are the first drawn: the inspector's,
            // above the Variables pane, where `w`'s own row has some too.
            let hover_first = |driven: &mut Driven| {
                driven.open_doors(0);
                let gained = driven.gained_hovering(crate::widgets::RANGE_DOOR);
                // Closed again, so the next `…` click opens it.
                driven.frame(vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::default(),
                }]);
                gained
            };
            let click_first = |driven: &mut Driven| driven.door(0, crate::widgets::RANGE_DOOR);
            let mut driven = with_w();
            type_depth(&mut driven, "w * 2");
            let target = crate::session::RangeTarget::Slot {
                node: extrude(),
                slot: SlotId::Distance,
            };
            let refused = crate::shown(
                &driven
                    .app
                    .session
                    .range_refusal(&target)
                    .expect("the admission door refuses a defined slot"),
            );
            let gained = hover_first(&mut driven);
            assert!(
                gained.iter().any(|run| run.contains(&refused)),
                "the greyed button says the refusal: {gained:?}"
            );
            click_first(&mut driven);
            driven.settle();
            assert!(
                driven.app.session.range().is_none(),
                "a greyed button starts nothing"
            );
            type_depth(&mut driven, "0.02");
            click_first(&mut driven);
            assert_eq!(
                driven
                    .app
                    .session
                    .range()
                    .map(|reading| reading.target.clone()),
                Some(target),
                "and an admitted one starts a run"
            );

            let mut driven = with_w();
            type_depth(&mut driven, "w");
            let w = driven
                .app
                .session
                .committed_doc()
                .var_named("w")
                .expect("w is declared");
            let set = driven.app.session.perform(SessionOp::SetVariable {
                var: w,
                value: crate::props::SlotValue::Continuous(0.0),
            });
            assert!(set.refusal.is_none(), "{:?}", set.refusal);
            driven
                .app
                .session
                .perform(SessionOp::Select(Selection::Variable(w)));
            driven.settle();
            let refused = crate::shown(
                &driven
                    .app
                    .session
                    .range_refusal(&crate::session::RangeTarget::Variable { var: w })
                    .expect("a document that does not build is refused"),
            );
            let last = driven.each(crate::widgets::DOORS).len() - 1;
            driven.open_doors(last);
            let gained = driven.gained_hovering(crate::widgets::RANGE_DOOR);
            assert!(
                gained.iter().any(|run| run.contains(&refused)),
                "the variable's greyed door says the refusal: {gained:?}"
            );
            driven.click(crate::widgets::RANGE_DOOR);
            assert!(driven.app.session.range().is_none(), "and starts nothing");
        }

        /// **`range?` over a slot a formula defines is refused in the
        /// kernel's words; a typed number lands after it, and the run of
        /// the literal starts.**
        #[test]
        fn a_refused_range_then_a_typed_number_lands_and_ranges() {
            let mut driven = with_w();
            type_depth(&mut driven, "w * 2");
            let target = crate::session::RangeTarget::Slot {
                node: extrude(),
                slot: SlotId::Distance,
            };
            let ranged = driven.app.session.perform(SessionOp::ProveRange {
                target: target.clone(),
            });
            assert!(
                matches!(
                    ranged.refusal.as_ref(),
                    Some(crate::session::Refusal::Range(refusal))
                        if matches!(**refusal, pncad::analysis::RangeRefusal::SlotIsDefined { .. })
                ),
                "{:?}",
                ranged.refusal
            );
            type_depth(&mut driven, "0.02");
            let (row, _, status) = left(&driven);
            assert!(!row.driver.is_driven(), "{status}");
            let ranged = driven.app.session.perform(SessionOp::ProveRange { target });
            assert!(ranged.refusal.is_none(), "{:?}", ranged.refusal);
        }

        /// **A drag over the driven depth's own field, then a number
        /// typed into it** — the pane's drag, refused, opens nothing
        /// and the number lands as one history state.
        #[test]
        fn a_drag_over_a_driven_slot_field_then_a_typed_number() {
            let mut driven = with_w();
            type_depth(&mut driven, "w");
            let label = driven.row(extrude(), SlotId::Distance).label;
            let painted = driven.quiet();
            let at = painted
                .windows(2)
                .find(|pair| pair[0].0 == label)
                .map(|pair| pair[1].1.center())
                .expect("the depth's field");
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            driven.frame(vec![egui::Event::PointerMoved(at)]);
            driven.frame(vec![button(at, true)]);
            let mut to = at;
            let mut said = Vec::new();
            for _ in 0..6 {
                to += egui::vec2(12.0, 0.0);
                driven.frame(vec![egui::Event::PointerMoved(to)]);
                said.push(left(&driven).2);
            }
            driven.frame(vec![button(to, false)]);
            driven.quiet();
            assert!(
                said.iter().any(|s| s.contains("driven by an expression")),
                "the drag is refused out loud: {said:?}"
            );
            assert!(driven.row(extrude(), SlotId::Distance).driver.is_driven());
            let states = driven.app.session.history().len();
            type_depth(&mut driven, "0.02");
            let (row, standing, status) = left(&driven);
            assert_eq!(standing, None);
            assert!(!row.driver.is_driven(), "{status}");
            assert_eq!(reads(&row), Some(0.02));
            assert_eq!(driven.app.session.history().len(), states + 1);
        }
    }

    /// **A real viewport click on a full-revolve rim, with the blend
    /// tool open, holds the whole circle** (review of PR 6129): the
    /// click goes through the frame's own `Tools::feed` call, so the
    /// `self.picks.index()` wiring is what this row reads. The startup
    /// plate is deleted first so nothing occludes the cylinder. A full
    /// revolve's wall is one band, so its rim is one closed edge, and the
    /// whole edge the index answers is that one arc.
    #[test]
    fn a_viewport_click_on_a_full_revolve_rim_holds_the_whole_circle() {
        use crate::session::EdgeSelection;
        use pncad::select::RoleSeg;
        let side = 0.01;
        let mut driven = Driven::with(vec![
            SessionOp::DeleteNode { node: placement() },
            SessionOp::DeleteNode { node: extrude() },
            SessionOp::DeleteNode {
                node: startup_node(0),
            },
            SessionOp::AddProfile {
                loops: vec![crate::test_support::rectangle_loop(
                    [0.0, 0.0],
                    side * 0.5,
                    side,
                )],
            },
        ]);
        let profile = *driven
            .app
            .session
            .committed_doc()
            .ids()
            .last()
            .expect("the profile was added");
        driven.perform(SessionOp::AddRevolve {
            profile,
            axis_through: [
                pncad::document::Formula::zero(pncad::document::Dimension::Length),
                pncad::document::Formula::zero(pncad::document::Dimension::Length),
            ],
            axis_heading: pncad::document::Formula::turn_over(4).expect("a quarter turn"),
            angle: crate::test_support::ang(core::f64::consts::TAU),
        });
        driven.settle();
        driven.app.tools.open(crate::tools::ToolKind::Blend);
        driven.quiet();

        let rect = driven
            .app
            .tree
            .tiles
            .iter()
            .find(|(_, tile)| matches!(tile, egui_tiles::Tile::Pane(super::Pane::Viewport)))
            .and_then(|(id, _)| driven.app.tree.tiles.rect(*id))
            .expect("the viewport is laid out");
        let ppp = f64::from(driven.ctx.pixels_per_point());
        let viewport = crate::input::ViewportSize {
            width_px: f64::from(rect.width()) * ppp,
            height_px: f64::from(rect.height()) * ppp,
        };
        let is_rim = |name: &pncad::prelude::StableName| {
            matches!(name.path.as_slice(), [.., RoleSeg::BandRim(_)])
        };
        let aimed = {
            let index = driven.on_screen();
            let (_, eval) = driven.app.session.landed_pair().expect("landed");
            let display = driven.app.display_view();
            let mut found = None;
            'scan: for i in 1..80 {
                for j in 1..50 {
                    let cursor = [
                        viewport.width_px * f64::from(i) / 80.0,
                        viewport.height_px * f64::from(j) / 50.0,
                    ];
                    if let Ok(Some(pick)) =
                        index.edge_at_for(eval, &driven.app.camera, viewport, cursor, &display)
                        && is_rim(&pick.name)
                        && pick.distance_px < 1.0
                    {
                        found = Some((cursor, pick.name.clone(), pick.node, pick.body));
                        break 'scan;
                    }
                }
            }
            found.expect("a rim is under some pixel of the viewport")
        };
        let (cursor, name, node, body) = aimed;
        let whole = driven
            .on_screen()
            .whole_edge(&EdgeSelection { name, node, body })
            .expect("the index answers the rim");
        assert_eq!(
            whole.len(),
            1,
            "the circle under the cursor is one closed arc"
        );
        let at = egui::pos2(
            rect.min.x + (cursor[0] / ppp) as f32,
            rect.min.y + (cursor[1] / ppp) as f32,
        );
        driven.click_at(at);
        driven.quiet();
        let tool = driven.app.tools.blend().expect("the blend tool is open");
        let mut held = tool.selection();
        held.sort();
        let mut want = whole.clone();
        want.sort();
        assert_eq!(held, want, "one viewport click holds the whole circle");
        assert_eq!(tool.count(), 1, "and counts one pick");
    }

    /// **Where `world` is drawn in the window**, under the app's own
    /// camera and viewport — the pointer position a click on it is.
    fn window_pos_of(driven: &Driven, world: [f64; 3]) -> egui::Pos2 {
        let rect = driven
            .app
            .tree
            .tiles
            .iter()
            .find(|(_, tile)| matches!(tile, egui_tiles::Tile::Pane(super::Pane::Viewport)))
            .and_then(|(id, _)| driven.app.tree.tiles.rect(*id))
            .expect("the viewport is laid out");
        let ppp = f64::from(driven.ctx.pixels_per_point());
        let viewport = crate::input::ViewportSize {
            width_px: f64::from(rect.width()) * ppp,
            height_px: f64::from(rect.height()) * ppp,
        };
        let aspect = viewport.aspect().expect("the viewport has an area");
        let [x, y, z] = world;
        let pixel = driven
            .app
            .camera
            .project(pncad::geom_core::Point3::new(x, y, z), aspect)
            .expect("the camera projects")
            .and_then(|ndc| viewport.cursor_of([ndc[0], ndc[1]]))
            .unwrap_or_else(|| panic!("{world:?} is in view"));
        egui::pos2(
            rect.min.x + (pixel[0] / ppp) as f32,
            rect.min.y + (pixel[1] / ppp) as f32,
        )
    }

    /// **A range seam that holds its search after one step until it is
    /// stopped**: [`crate::evalseam::InlineRanger`], forwarded the start
    /// and one step, then answering nothing while still busy; a stop is
    /// forwarded and every poll after it, so the run ends where it stood
    /// ("stopped after N replays"). A row that presses stop mid-proving
    /// holds its premise by construction rather than by a race.
    #[derive(Debug, Default)]
    struct HeldRanger {
        inner: crate::evalseam::InlineRanger,
        polled: usize,
        stopped: bool,
    }

    impl crate::evalseam::RangeService for HeldRanger {
        fn submit(&mut self, request: crate::evalseam::RangeRequest) {
            self.polled = 0;
            self.stopped = false;
            self.inner.submit(request);
        }

        fn stop(&mut self) {
            self.stopped = true;
            self.inner.stop();
        }

        fn poll(&mut self) -> Option<crate::evalseam::RangeReport> {
            if !self.stopped && self.polled >= 2 {
                return None;
            }
            self.polled += 1;
            self.inner.poll()
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// **A row shown as written that holds a slot serves that slot's
    /// doors, as a plain row does.** The profile runs `start at`, a
    /// heading, `line to` the point along it whose x is 10 mm (`at_x`,
    /// a step the editor holds as written: it lowers against the pen),
    /// then three legs. From row 2's handle menu, each door opens what it
    /// opens on a plain row: `range…` its prover line and its stop,
    /// `name…` the Name field and its cancel, and `unit` the units its
    /// value can be written in. Row 3, a plain leg, is the control.
    #[test]
    fn a_row_shown_as_written_offers_the_doors_of_its_slot() {
        use pncad::document::{Dimension, Formula, LoopProgram, ProgramStep, ProgramTarget};
        let len = |v: f64| Formula::literal(v, Dimension::Length).expect("finite");
        let chain = LoopProgram::Chain(vec![
            ProgramStep::At([len(0.0), len(0.0)]),
            ProgramStep::Angle(Formula::literal(0.0, Dimension::Angle).expect("finite")),
            ProgramStep::LineTo(ProgramTarget::AtX(len(0.01))),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.01), len(0.01)])),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(0.01)])),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        let fresh = || {
            let (mut driven, profile) = with_profile_added(vec![
                SessionOp::DeleteNode { node: placement() },
                SessionOp::DeleteNode { node: extrude() },
                SessionOp::DeleteNode {
                    node: startup_node(0),
                },
                SessionOp::AddProfile {
                    loops: vec![chain.clone()],
                },
            ]);
            driven.quiet();
            assert_eq!(driven.app.session.selection(), &Selection::Node(profile));
            driven
        };
        let runs = |painted: Vec<(String, egui::Rect)>| -> Vec<String> {
            painted.into_iter().map(|(run, _)| run).collect()
        };
        // Row `nth`'s handle menu opened, then each of `path` clicked in
        // turn: what the pane paints after, less what it painted before.
        let through = |nth: usize, path: &[&str]| -> Vec<String> {
            let mut driven = fresh();
            let before = runs(driven.quiet());
            let painted = driven.quiet();
            let handle = painted
                .iter()
                .filter(|(run, _)| run == crate::app::GLYPH_HANDLE)
                .nth(nth)
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("handle {nth}: {painted:?}"));
            driven.click_at(handle);
            driven.quiet();
            for &item in path {
                let painted = driven.quiet();
                let at = painted
                    .iter()
                    .find(|(run, _)| run == item)
                    .map(|(_, rect)| rect.center())
                    .unwrap_or_else(|| panic!("row {nth} offers {item}: {painted:?}"));
                driven.click_at(at);
                driven.quiet();
            }
            runs(driven.quiet())
                .into_iter()
                .filter(|run| !before.contains(run))
                .collect()
        };
        let written_shown = runs(fresh().quiet());
        assert!(
            written_shown
                .iter()
                .any(|run| run.contains("line to") && run.contains("x")),
            "premise: row 2 is shown as written: {written_shown:?}"
        );
        for nth in [3, 2] {
            let range = through(nth, &[crate::widgets::RANGE_DOOR]);
            assert!(
                range.iter().any(|run| run.contains("target x")),
                "row {nth}'s range… opens its prover line: {range:?}"
            );
            let name = through(nth, &[crate::widgets::NAME_DOOR]);
            assert!(
                name.iter().any(|run| run == "Name") && name.iter().any(|run| run == "cancel"),
                "row {nth}'s name… opens the Name field and its cancel: {name:?}"
            );
            let unit = through(nth, &[crate::widgets::UNIT_DOOR]);
            assert!(
                unit.iter().any(|run| run == "mm") && unit.iter().any(|run| run == "in"),
                "row {nth}'s unit opens the units it can be written in: {unit:?}"
            );
        }
        // The written row's prover does not finish at once: on the frame
        // after `range…` is clicked its stop is drawn, and clicked it
        // ends the proving. The search is held after its first step
        // until it is stopped ([`HeldRanger`]), so it is still proving
        // when the stop is pressed, whatever a replay costs: the app's
        // own ranger is a thread, which would race the click's frames.
        let mut driven = fresh();
        {
            let tol = pncad::tolerance::witness();
            let stand_in =
                crate::session::DocSession::inline(driven.app.session.doc().clone(), tol);
            let session = std::mem::replace(&mut driven.app.session, stand_in);
            driven.app.session = session.with_ranger(Box::new(HeldRanger::default()));
        }
        let painted = driven.quiet();
        let handle = painted
            .iter()
            .filter(|(run, _)| run == crate::app::GLYPH_HANDLE)
            .nth(2)
            .map(|(_, rect)| rect.center())
            .unwrap_or_else(|| panic!("handle 2: {painted:?}"));
        driven.click_at(handle);
        let painted = driven.quiet();
        let range = Driven::only(&painted, crate::widgets::RANGE_DOOR);
        driven.click_at(range);
        let proving = driven.frame(vec![egui::Event::PointerMoved(Driven::ELSEWHERE)]);
        let stop = proving
            .iter()
            .find(|(run, _)| run == "stop")
            .map(|(_, rect)| rect.center())
            .unwrap_or_else(|| panic!("row 2's range… draws its stop while proving: {proving:?}"));
        // Pressed where the frame before the pointer's arrival drew it:
        // the room the hold gave back as the pointer left the pane is
        // given back on that frame, not the arrival's.
        let arrived = driven.frame(vec![egui::Event::PointerMoved(stop)]);
        assert_eq!(
            Driven::only(&arrived, "stop"),
            stop,
            "row 2's stop stands where it stood as the pointer arrives on it"
        );
        driven.click_at(stop);
        let stopped = runs(driven.quiet());
        assert!(
            !stopped.iter().any(|run| run == "stop")
                && stopped.iter().any(|run| run.contains("stopped after")),
            "row 2's stop, clicked, ends the proving where it stood: {stopped:?}"
        );
    }

    /// **delta-5 review (claim 2): each door a row shown as written
    /// offers opens, as it does on a plain row.** The profile of
    /// [`a_row_shown_as_written_offers_the_doors_of_its_slot`]: row 2 is
    /// `line to` the point at x = 10 mm (shown as written), row 3 a
    /// plain leg. On each, the handle menu's `range…` and `name…` are
    /// clicked, and what the pane paints afterwards is compared with
    /// what it painted before: the plain row's door opens something
    /// (new runs), and so must the written row's. Red where the written
    /// row's door is offered and clicked yet nothing opens.
    #[test]
    fn reviewer5_each_door_of_a_row_shown_as_written_opens_as_a_plain_rows_does() {
        use pncad::document::{Dimension, Formula, LoopProgram, ProgramStep, ProgramTarget};
        let len = |v: f64| Formula::literal(v, Dimension::Length).expect("finite");
        let chain = LoopProgram::Chain(vec![
            ProgramStep::At([len(0.0), len(0.0)]),
            ProgramStep::Angle(Formula::literal(0.0, Dimension::Angle).expect("finite")),
            ProgramStep::LineTo(ProgramTarget::AtX(len(0.01))),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.01), len(0.01)])),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(0.01)])),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        let fresh = || {
            let (mut driven, _) = with_profile_added(vec![
                SessionOp::DeleteNode { node: placement() },
                SessionOp::DeleteNode { node: extrude() },
                SessionOp::DeleteNode {
                    node: startup_node(0),
                },
                SessionOp::AddProfile {
                    loops: vec![chain.clone()],
                },
            ]);
            driven.quiet();
            driven
        };
        let runs = |painted: Vec<(String, egui::Rect)>| -> Vec<String> {
            painted.into_iter().map(|(run, _)| run).collect()
        };
        // What opening row `nth`'s `door` from its handle menu adds to
        // the pane: the runs painted after, less those painted before.
        let opened = |nth: usize, door: &str| -> Vec<String> {
            let mut driven = fresh();
            let before = runs(driven.quiet());
            let painted = driven.quiet();
            let handle = painted
                .iter()
                .filter(|(run, _)| run == crate::app::GLYPH_HANDLE)
                .nth(nth)
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("handle {nth}: {painted:?}"));
            driven.click_at(handle);
            driven.quiet();
            let painted = driven.quiet();
            let at = painted
                .iter()
                .find(|(run, _)| run == door)
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("row {nth}'s menu offers {door}: {painted:?}"));
            driven.click_at(at);
            driven.quiet();
            let after = runs(driven.quiet());
            after
                .into_iter()
                .filter(|run| !before.contains(run))
                .collect()
        };
        let mut bad = Vec::new();
        for door in [crate::widgets::RANGE_DOOR, crate::widgets::NAME_DOOR] {
            let plain = opened(3, door);
            let written = opened(2, door);
            eprintln!("{door}: plain row adds {plain:?}; written row adds {written:?}");
            assert!(
                !plain.is_empty(),
                "control: the plain row's {door} opens something"
            );
            if written.is_empty() {
                bad.push(door);
            }
        }
        assert!(
            bad.is_empty(),
            "a row shown as written offers these doors, and clicked they open nothing: {bad:?}"
        );
    }

    /// **an offer can stand under a held
    /// profile row.** The lane says no profile field produces an offer,
    /// so no driven test exercises the `("offers", node, slots)` block.
    /// But the slot door is the session's, not the editor's: a
    /// `SetSlot` at one of the profile's own slots (the API, which the
    /// GUI is a thin client over) to a value another of its slots
    /// holds opens an offer, and the editor, open on that profile with
    /// its draft untouched, draws the offers line under the row. The
    /// square runs (0,0) → (10,0) → (10,20) → (0,20) → start; row 3's
    /// y is set to 20 mm, the value row 2's y already holds.
    #[test]
    fn a_slot_set_through_the_session_opens_an_offer_under_the_held_row() {
        use pncad::document::StepArg;
        use pncad::document::{Dimension, Formula, LoopProgram, ProgramStep, ProgramTarget};
        let len = |v: f64| Formula::literal(v, Dimension::Length).expect("finite");
        let chain = LoopProgram::Chain(vec![
            ProgramStep::At([len(0.0), len(0.0)]),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.01), len(0.0)])),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.01), len(0.02)])),
            ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(0.019)])),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]);
        let (mut driven, profile) = with_profile_added(vec![
            SessionOp::DeleteNode { node: placement() },
            SessionOp::DeleteNode { node: extrude() },
            SessionOp::DeleteNode {
                node: startup_node(0),
            },
            SessionOp::AddProfile { loops: vec![chain] },
        ]);
        driven.quiet();
        let slot = SlotId::Profile {
            loop_: 0,
            step: 3,
            arg: StepArg::TargetY,
        };
        driven.perform(SessionOp::SetSlot {
            node: profile,
            slot,
            value: crate::props::SlotValue::Continuous(0.02),
        });
        driven.settle();
        assert!(
            !driven.app.session.offered(profile, slot).is_empty(),
            "premise: the session offers row 2's y to row 3's"
        );
        let shown: Vec<String> = driven.quiet().into_iter().map(|(run, _)| run).collect();
        assert!(
            shown
                .iter()
                .any(|run| run.contains(crate::pane::properties::OFFERED)),
            "the held row draws the offers line its hold block keys: {shown:?}"
        );
    }

    /// The plate fixture with `ops` performed and settled, and the
    /// last node it then holds: the profile the ops added.
    fn with_profile_added(ops: Vec<SessionOp>) -> (Driven, RecipeNodeId) {
        let mut driven = Driven::with(ops);
        driven.settle();
        let profile = *driven
            .app
            .session
            .committed_doc()
            .ids()
            .last()
            .expect("the profile was added");
        (driven, profile)
    }

    /// **A click on a side of the profile being edited opens that
    /// side's step**: the rectangle path's bottom, right and left sides
    /// are its steps 1, 2 and 4 (the last the close), and each click
    /// puts the keyboard in a field of that step's row — the row the
    /// editor then lights, and the picture with it. Each step's number
    /// is drawn at the vertex it ends on; and a pointer over a row
    /// lights that row's step. A click that only selects the profile
    /// opens no row.
    #[test]
    fn a_click_on_a_side_of_the_edited_profile_opens_its_step() {
        let (mut driven, profile) = with_profile_added(vec![
            SessionOp::DeleteNode { node: placement() },
            SessionOp::DeleteNode { node: extrude() },
            SessionOp::DeleteNode {
                node: startup_node(0),
            },
            SessionOp::AddProfile {
                loops: vec![crate::test_support::rectangle_loop(
                    [0.010, 0.010],
                    0.040,
                    0.020,
                )],
            },
        ]);
        // A click that selects the profile is read on its own frame, when
        // no editor holds it yet: it opens no row then or on any frame
        // after, when the editor has opened.
        driven
            .app
            .perform_batch(vec![SessionOp::Select(Selection::None)]);
        driven.quiet();
        driven.click_at(window_pos_of(&driven, [0.030, 0.010, 0.0]));
        driven.quiet();
        driven.quiet();
        assert_eq!(driven.app.session.selection(), &Selection::Node(profile));
        assert_eq!(
            driven.app.drafts.step_lit, None,
            "the selecting click opens no row on a later frame"
        );
        for (world, step) in [
            ([0.030, 0.010, 0.0], 1),
            ([0.050, 0.020, 0.0], 2),
            ([0.010, 0.020, 0.0], 4),
        ] {
            driven.click_at(window_pos_of(&driven, world));
            driven.quiet();
            assert_eq!(
                driven.app.session.selection(),
                &Selection::Node(profile),
                "the click keeps the profile selected"
            );
            assert_eq!(
                driven.app.drafts.step_lit,
                Some((0, step)),
                "a click on {world:?} holds step {step}'s row"
            );
        }
        let painted = driven.quiet();
        for (corner, number) in [
            ([0.050, 0.010, 0.0], "1"),
            ([0.050, 0.030, 0.0], "2"),
            ([0.010, 0.030, 0.0], "3"),
        ] {
            let at = window_pos_of(&driven, corner);
            assert!(
                painted
                    .iter()
                    .any(|(run, rect)| run == number && rect.center().distance(at) < 24.0),
                "step {number} is numbered at {corner:?}"
            );
        }
        // Off the fields, a pointer over a row lights its step.
        driven.ctx.memory_mut(|memory| {
            if let Some(id) = memory.focused() {
                memory.surrender_focus(id);
            }
        });
        let painted = driven.quiet();
        let row = painted
            .iter()
            .filter(|(run, _)| run == crate::sketch::verb_phrase(pncad::profile::Verb::LineTo))
            .nth(2)
            .map(|(_, rect)| rect.center())
            .expect("the third `line to` row is painted");
        driven.hovered(row);
        assert_eq!(
            driven.app.drafts.step_lit,
            Some((0, 3)),
            "the hovered row's step"
        );
    }

    /// a 2 mm square drawn on the plate's
    /// top cap; a click at the middle of each side holds that side's
    /// step, on the face's own plane.
    #[test]
    fn a_click_on_a_side_of_a_profile_on_a_face_holds_its_step() {
        let mut driven = Driven::with(Vec::new());
        driven.settle();
        let top = crate::session::FaceSelection {
            node: extrude(),
            ..cap_of(pncad::prelude::CapEnd::End)
        };
        driven.app.perform_batch(vec![draw_op(&top)]);
        driven.settle();
        let profile = driven.the_one(
            |node| matches!(node, pncad::document::Node::Profile(program) if program.on.is_some()),
        );
        driven
            .app
            .perform_batch(vec![SessionOp::Select(Selection::Node(profile))]);
        driven.quiet();
        driven.quiet();
        let tol = driven.app.session.tol();
        let loops = driven
            .app
            .drafts
            .door_loops(driven.app.session.doc(), tol)
            .expect("the editor maps the face's profile")
            .loops;
        let display = driven.app.display_view();
        let plane = driven
            .app
            .edited_plane(profile, &display)
            .expect("the profile stands on a plane");
        let drawn = crate::sketch::preview(plane, &loops, tol, 1.0e-6).expect("draws");
        let legs = crate::sketch::leg_steps(&loops, tol);
        let mut bad = Vec::new();
        for (index, (lp, owners)) in drawn.loops.iter().zip(&legs).enumerate() {
            let owners = owners.as_ref().expect("mapped");
            println!("face loop {index}: {:?} owners {owners:?}", loops[index]);
            for (leg, &owner) in owners.iter().enumerate() {
                let points = crate::sketch::leg_points(lp, leg);
                let (a, b) = (points[0], points[points.len() - 1]);
                // A quarter along: the plate's hole rim passes the
                // sides' middles, and an edge wins a tie.
                let mid = pncad::geom_core::Point2::new(
                    a[0] + (b[0] - a[0]) / 4.0,
                    a[1] + (b[1] - a[1]) / 4.0,
                );
                let world = plane.to_world(mid);
                if driven.app.session.selection() != &Selection::Node(profile) {
                    driven
                        .app
                        .perform_batch(vec![SessionOp::Select(Selection::Node(profile))]);
                    driven.quiet();
                    driven.quiet();
                }
                driven.click_at(window_pos_of(&driven, [world.x, world.y, world.z]));
                driven.quiet();
                let lit = driven.app.drafts.step_lit;
                println!(
                    "face: leg {leg} owner {owner} at {world:?}: lit {lit:?}, selection {:?}",
                    driven.app.session.selection()
                );
                if lit != Some((index, owner)) {
                    bad.push(format!("leg {leg} drawn by step {owner}, held {lit:?}"));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// over a rounded square (its
    /// fillets and seam close), a far-end fillet, a lone circle and a
    /// lone rectangle, a click at the middle of each drawn leg holds the
    /// row of the step that drew it, and each step's number is painted
    /// near its own point.
    #[test]
    fn a_click_on_each_leg_holds_its_owner_and_numbers_stand_at_their_points() {
        use core::f64::consts::{FRAC_PI_2, PI};
        use pncad::geom_core::{Point2, Tol};
        use pncad::profile::{SketchPlane, Step, Target};
        let p = |x: f64, y: f64| Point2::new(x, y);
        let side = |x: f64, y: f64, theta: f64| {
            [
                Step::At(p(x, y)),
                Step::Angle(theta),
                Step::Fillet { radius: 0.006 },
            ]
        };
        let mut rounded: Vec<Step<f64>> = [
            side(0.03, 0.0, 0.0),
            side(0.06, 0.02, FRAC_PI_2),
            side(0.03, 0.04, PI),
            side(0.0, 0.02, -FRAC_PI_2),
        ]
        .concat();
        rounded.push(Step::CloseTo);
        let cases: Vec<(&str, Vec<Step<f64>>)> = vec![
            ("rounded square", rounded),
            (
                "far end",
                vec![
                    Step::At(p(0.0, 0.0)),
                    Step::Toward { dx: 1.0, dy: 0.0 },
                    Step::Fillet { radius: 0.01 },
                    Step::Toward { dx: 0.0, dy: 1.0 },
                    Step::FarEndTo(p(0.04, 0.04)),
                    Step::LineTo(Target::Point(p(0.0, 0.04))),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "circle",
                vec![Step::Circle {
                    centre: p(0.03, 0.02),
                    radius: 0.015,
                }],
            ),
            (
                "rectangle",
                vec![Step::Rectangle {
                    centre: p(0.03, 0.02),
                    width: 0.04,
                    height: 0.02,
                }],
            ),
        ];
        let tol = Tol::witness();
        let mut bad = Vec::new();
        for (name, steps) in cases {
            let program = crate::sketch::path_program(
                &steps,
                pncad::geom_core::Notation::CANONICAL,
                &|_, _| None,
            )
            .expect("lowers");
            let (mut driven, profile) = with_profile_added(vec![
                SessionOp::DeleteNode { node: placement() },
                SessionOp::DeleteNode { node: extrude() },
                SessionOp::DeleteNode {
                    node: startup_node(0),
                },
                SessionOp::AddProfile {
                    loops: vec![program],
                },
            ]);
            driven.quiet();
            assert_eq!(driven.app.session.selection(), &Selection::Node(profile));
            let drawn = crate::sketch::preview(
                SketchPlane::xy(),
                std::slice::from_ref(&steps),
                tol,
                1.0e-5,
            )
            .expect("draws");
            let lp = &drawn.loops[0];
            let owners = crate::sketch::leg_steps(std::slice::from_ref(&steps), tol)[0]
                .clone()
                .expect("mapped");
            let painted = driven.quiet();
            for (step, at) in crate::sketch::step_points(&steps, lp) {
                let at = window_pos_of(&driven, [at[0], at[1], 0.0]);
                let near: Vec<&String> = painted
                    .iter()
                    .filter(|(run, rect)| {
                        rect.center().distance(at) < 40.0
                            && run.split(", ").any(|n| n == step.to_string())
                    })
                    .map(|(run, _)| run)
                    .collect();
                println!("{name}: step {step} at {at:?}: {near:?}");
                if near.is_empty() {
                    bad.push(format!("{name}: step {step} is not numbered at {at:?}"));
                }
            }
            for (leg, &owner) in owners.iter().enumerate() {
                let points = crate::sketch::leg_points(lp, leg);
                let lengths: Vec<f64> = points
                    .windows(2)
                    .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt())
                    .collect();
                let total: f64 = lengths.iter().sum();
                let mut run = 0.0;
                let mut mid = points[0];
                for (w, len) in points.windows(2).zip(&lengths) {
                    if run + len >= total / 2.0 {
                        let t = if *len > 0.0 {
                            (total / 2.0 - run) / len
                        } else {
                            0.0
                        };
                        mid = [
                            w[0][0] + t * (w[1][0] - w[0][0]),
                            w[0][1] + t * (w[1][1] - w[0][1]),
                        ];
                        break;
                    }
                    run += len;
                }
                driven.click_at(window_pos_of(&driven, [mid[0], mid[1], 0.0]));
                driven.quiet();
                let lit = driven.app.drafts.step_lit;
                println!("{name}: leg {leg} (owner {owner}) at {mid:?}: lit {lit:?}");
                if lit != Some((0, owner)) {
                    bad.push(format!(
                        "{name}: leg {leg} at {mid:?} drawn by step {owner}, held {lit:?}"
                    ));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// a click at the middle
    /// of each drawn leg of a lone circle, a lone rectangle, a far-end
    /// row, an arc of each target and sweep form and a fillet holds the
    /// row of the step that drew it AND puts the keyboard in a number
    /// field (a focused `DragValue` keeps a `TextEdit` state under its
    /// own id): not a selectable "centre" / "far end" label, not an
    /// arc's mode combo.
    #[test]
    fn a_click_on_each_leg_puts_the_keyboard_in_a_field_of_its_row() {
        use core::f64::consts::PI;
        use pncad::geom_core::{Point2, Tol};
        use pncad::profile::{ArcData, ArcSide, ArcSweep, SketchPlane, Step, Target};
        let p = |x: f64, y: f64| Point2::new(x, y);
        let lt = |x: f64, y: f64| Step::LineTo(Target::Point(p(x, y)));
        let up = Target::Point(p(0.04, 0.04));
        let arced = |spec: ArcData<f64>| {
            vec![
                Step::At(p(0.0, 0.0)),
                lt(0.04, 0.0),
                Step::ArcTo(spec),
                lt(0.0, 0.04),
                Step::LineTo(Target::Start),
            ]
        };
        // The forms a heading and a radius settle, from a bound angle.
        let directed = |spec: ArcData<f64>| {
            vec![
                Step::At(p(0.0, 0.0)),
                Step::Angle(0.0),
                Step::ArcTo(spec),
                Step::LineTo(Target::Start),
            ]
        };
        let cases: Vec<(&str, Vec<Step<f64>>)> = vec![
            (
                "circle",
                vec![Step::Circle {
                    centre: p(0.03, 0.02),
                    radius: 0.015,
                }],
            ),
            (
                "rectangle",
                vec![Step::Rectangle {
                    centre: p(0.03, 0.02),
                    width: 0.04,
                    height: 0.02,
                }],
            ),
            (
                "far end",
                vec![
                    Step::At(p(0.0, 0.0)),
                    Step::Toward { dx: 1.0, dy: 0.0 },
                    Step::Fillet { radius: 0.01 },
                    Step::Toward { dx: 0.0, dy: 1.0 },
                    Step::FarEndTo(p(0.04, 0.04)),
                    lt(0.0, 0.04),
                    Step::LineTo(Target::Start),
                ],
            ),
            ("arc bulge", arced(ArcData::Bulge { target: up, b: 0.5 })),
            (
                "arc via",
                arced(ArcData::Via {
                    q: p(0.05, 0.02),
                    target: up,
                }),
            ),
            (
                "arc centre",
                arced(ArcData::Center {
                    c: p(0.02, 0.02),
                    winding: ArcSweep::Ccw,
                    target: up,
                }),
            ),
            (
                "arc sweep",
                directed(ArcData::Sweep {
                    r: 0.02,
                    side: ArcSide::Left,
                    angle: PI,
                }),
            ),
            (
                "arc length",
                directed(ArcData::ArcLen {
                    r: 0.02,
                    side: ArcSide::Left,
                    len: PI * 0.02,
                }),
            ),
        ];
        let tol = Tol::witness();
        let mut bad = Vec::new();
        for (name, steps) in cases {
            let Ok(program) = crate::sketch::path_program(
                &steps,
                pncad::geom_core::Notation::CANONICAL,
                &|_, _| None,
            ) else {
                bad.push(format!("{name}: does not lower"));
                continue;
            };
            let drawn = match crate::sketch::preview(
                SketchPlane::xy(),
                std::slice::from_ref(&steps),
                tol,
                1.0e-5,
            ) {
                Ok(drawn) => drawn,
                Err(refused) => {
                    bad.push(format!("{name}: does not draw: {refused:?}"));
                    continue;
                }
            };
            let (mut driven, profile) = with_profile_added(vec![
                SessionOp::DeleteNode { node: placement() },
                SessionOp::DeleteNode { node: extrude() },
                SessionOp::DeleteNode {
                    node: startup_node(0),
                },
                SessionOp::AddProfile {
                    loops: vec![program],
                },
            ]);
            driven.quiet();
            assert_eq!(driven.app.session.selection(), &Selection::Node(profile));
            let lp = &drawn.loops[0];
            let Some(owners) =
                crate::sketch::leg_steps(std::slice::from_ref(&steps), tol)[0].clone()
            else {
                bad.push(format!("{name}: unmapped"));
                continue;
            };
            for (leg, &owner) in owners.iter().enumerate() {
                // A close onto the start has no number: its verb holds
                // the keyboard.
                if matches!(steps[owner], Step::LineTo(Target::Start) | Step::CloseTo) {
                    continue;
                }
                let points = crate::sketch::leg_points(lp, leg);
                let mid = points[points.len() / 2];
                let mid = if points.len() == 2 {
                    [
                        (points[0][0] + points[1][0]) / 2.0,
                        (points[0][1] + points[1][1]) / 2.0,
                    ]
                } else {
                    mid
                };
                // Off the editor first, so each click starts from no focus.
                driven.click_at(Driven::ELSEWHERE);
                driven.quiet();
                driven.click_at(window_pos_of(&driven, [mid[0], mid[1], 0.0]));
                driven.quiet();
                let lit = driven.app.drafts.step_lit;
                let focused = driven.ctx.memory(egui::Memory::focused);
                let field = focused.is_some_and(|id| {
                    egui::text_edit::TextEditState::load(&driven.ctx, id).is_some()
                });
                println!(
                    "{name}: leg {leg} (step {owner}, {:?}) at {mid:?}: lit {lit:?}, focus {focused:?}, a field {field}",
                    steps[owner].verb()
                );
                if lit != Some((0, owner)) {
                    bad.push(format!(
                        "{name}: leg {leg} drawn by step {owner}, held {lit:?}"
                    ));
                }
                if !field {
                    bad.push(format!(
                        "{name}: leg {leg} (step {owner}): the keyboard is not in a field ({focused:?})"
                    ));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// **A lone profile is picked by its drawn outline**, by a real
    /// pointer click — and only there: a click off the line, outside
    /// the loop or inside it, picks nothing, since a profile has no
    /// face to be inside of.
    #[test]
    fn a_click_on_a_profiles_outline_selects_it_and_beside_it_nothing() {
        use crate::session::Hovered;
        let (mut driven, profile) = with_profile_added(vec![
            SessionOp::DeleteNode { node: placement() },
            SessionOp::DeleteNode { node: extrude() },
            SessionOp::DeleteNode {
                node: startup_node(0),
            },
            SessionOp::AddProfile {
                loops: vec![crate::test_support::rectangle_loop(
                    [0.010, 0.010],
                    0.040,
                    0.020,
                )],
            },
        ]);
        // The creation selected the profile; this row picks it itself.
        driven
            .app
            .perform_batch(vec![SessionOp::Select(Selection::None)]);
        driven.settle();
        let on_line = window_pos_of(&driven, [0.030, 0.010, 0.0]);
        let outside = window_pos_of(&driven, [0.030, 0.005, 0.0]);
        let inside = window_pos_of(&driven, [0.030, 0.020, 0.0]);

        driven.hovered(on_line);
        assert_eq!(
            driven.app.session.hover(),
            Some(&Hovered::Profile(profile)),
            "the pointer resting on the outline hovers the profile"
        );
        assert_eq!(
            driven.marks().edges().hovered.len(),
            2 * 4,
            "the hovered profile's four sides are marked"
        );

        driven.click_at(on_line);
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(profile),
            "a click on the outline selects the profile"
        );
        assert_eq!(
            driven.marks().edges().selected.len(),
            2 * 4,
            "the selected profile's four sides are marked"
        );

        driven.click_at(outside);
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::None,
            "a click beside the outline, outside the loop, selects nothing"
        );

        driven.click_at(on_line);
        driven.click_at(inside);
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::None,
            "a click inside the loop, off its line, selects nothing"
        );
    }

    /// **A profile drawn on a body's face**, seen from the face's side:
    /// its outline is picked over the face it lies on, the face's
    /// interior is still the face, and where the outline lies on a
    /// body edge — the plate fixture's own profile on its bottom rim —
    /// the edge wins the tie.
    #[test]
    fn a_profile_on_a_face_is_picked_at_its_outline_and_the_face_inside_it() {
        let (mut driven, profile) = with_profile_added(vec![SessionOp::AddProfile {
            loops: vec![crate::test_support::rectangle_loop(
                [0.003, 0.003],
                0.010,
                0.010,
            )],
        }]);
        // Under the plate, looking up at its bottom face, which the
        // profile (drawn at z = 0) lies on.
        for pitch in [-core::f64::consts::PI, 0.7] {
            driven.app.camera = crate::camera::apply(
                &driven.app.camera,
                &crate::camera::CameraOp::Orbit { yaw: 0.0, pitch },
            )
            .expect("an orbit applies");
        }
        driven.quiet();
        let on_line = window_pos_of(&driven, [0.008, 0.003, 0.0]);
        let inside = window_pos_of(&driven, [0.008, 0.008, 0.0]);
        let on_rim = window_pos_of(&driven, [0.030, 0.0, 0.0]);

        driven.click_at(on_line);
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(profile),
            "a click on the outline selects the profile, not the face under it"
        );

        driven.click_at(inside);
        driven.quiet();
        let face = driven
            .app
            .session
            .selection()
            .face()
            .unwrap_or_else(|| {
                panic!(
                    "a click inside the outline selects the face: {:?}",
                    driven.app.session.selection()
                )
            })
            .clone();
        assert_eq!(face.node, placement(), "the plate's drawn copy's face");

        driven.click_at(on_rim);
        driven.quiet();
        assert!(
            driven.app.session.selection().edge().is_some(),
            "on the rim the startup profile lies along, the edge wins: {:?}",
            driven.app.session.selection()
        );
    }

    /// **A profile the edit door previews in place is picked by what
    /// is drawn: its preview, as that profile.** A lone rectangle is
    /// selected, which opens its edit door, and the draft moves its
    /// right side 10 mm left: the committed lane leaves the old outline
    /// out and the preview draws the moved one.
    ///
    /// - The pointer resting on the old right side hovers nothing, and
    ///   a click there selects nothing. Red if the pick still offers
    ///   the outline the lane does not draw.
    /// - The pointer on the preview's right side hovers the profile,
    ///   and a click there keeps it selected with its draft still
    ///   previewed in place. Red if the preview is not offered as its
    ///   node, where the click would deselect and drop the draft.
    #[test]
    fn a_profile_edited_in_place_is_picked_by_its_preview_not_its_old_outline() {
        use crate::session::Hovered;
        use pncad::geom_core::Point2;
        use pncad::profile::{Step, Target};

        let (mut driven, profile) = with_profile_added(vec![
            SessionOp::DeleteNode { node: placement() },
            SessionOp::DeleteNode { node: extrude() },
            SessionOp::DeleteNode {
                node: startup_node(0),
            },
            SessionOp::AddProfile {
                loops: vec![crate::test_support::rectangle_loop(
                    [0.010, 0.010],
                    0.040,
                    0.020,
                )],
            },
        ]);
        let old_side = window_pos_of(&driven, [0.050, 0.020, 0.0]);
        let preview_side = window_pos_of(&driven, [0.040, 0.020, 0.0]);
        driven.hovered(old_side);
        assert_eq!(
            driven.app.session.hover(),
            Some(&Hovered::Profile(profile)),
            "the control: the old right side is the profile before any edit"
        );
        // Select the profile and move its right side in the draft.
        let edit_in_place = |driven: &mut Driven| {
            driven
                .app
                .perform_batch(vec![SessionOp::Select(Selection::Node(profile))]);
            driven.quiet();
            let session = &driven.app.session;
            let edit = driven
                .app
                .drafts
                .profile_edit
                .as_mut()
                .expect("selecting the profile opens its edit door");
            for (row, y) in [(1, 0.010), (2, 0.030)] {
                edit.set_step(
                    session.doc(),
                    (0, row),
                    Step::LineTo(Target::Point(Point2::new(0.040, y))),
                );
            }
            driven.quiet();
        };
        // What the edit door holds: its node and the moved right side.
        let held = |driven: &Driven| {
            driven
                .app
                .drafts
                .profile_edit
                .as_ref()
                .map(|edit| (edit.node, edit.programs().expect("the draft lowers")))
        };

        edit_in_place(&mut driven);
        let moved = held(&driven);
        assert!(moved.is_some(), "the moved draft is held");
        driven.hovered(old_side);
        assert_eq!(
            driven.app.session.hover(),
            None,
            "the old right side, not drawn while the edit door previews, hovers nothing"
        );
        driven.hovered(preview_side);
        assert_eq!(
            driven.app.session.hover(),
            Some(&Hovered::Profile(profile)),
            "the preview's right side hovers the profile it previews"
        );
        driven.click_at(preview_side);
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::Node(profile),
            "a click on the preview's right side keeps the profile selected"
        );
        assert_eq!(
            held(&driven),
            moved,
            "and keeps its draft, moved side and all"
        );

        driven.click_at(old_side);
        driven.quiet();
        assert_eq!(
            driven.app.session.selection(),
            &Selection::None,
            "a click on the old right side selects nothing"
        );
    }

    /// **Picks on a profile's outline**: where an outline is picked,
    /// and where a body, an edge or a tool's rule takes the click
    /// instead.
    mod profile_outline_picks {
        use super::*;
        use crate::session::Hovered;

        fn click(driven: &mut Driven, at: egui::Pos2) -> Selection {
            driven.click_at(at);
            driven.quiet();
            driven.app.session.selection().clone()
        }

        fn lone(origin: [f64; 2]) -> (Driven, RecipeNodeId) {
            with_profile_added(vec![
                SessionOp::DeleteNode { node: placement() },
                SessionOp::DeleteNode { node: extrude() },
                SessionOp::DeleteNode {
                    node: startup_node(0),
                },
                SessionOp::AddProfile {
                    loops: vec![crate::test_support::rectangle_loop(origin, 0.040, 0.020)],
                },
            ])
        }

        /// **A profile under the plate seen from above is hidden by it**,
        /// and a click on its outline does not pick it.
        #[test]
        fn an_outline_behind_the_body_is_not_picked() {
            let (mut driven, profile) = with_profile_added(vec![SessionOp::AddProfile {
                loops: vec![crate::test_support::rectangle_loop(
                    [0.003, 0.003],
                    0.010,
                    0.010,
                )],
            }]);
            driven.quiet();
            let on = window_pos_of(&driven, [0.008, 0.003, 0.0]);
            let s = click(&mut driven, on);
            assert_ne!(
                s,
                Selection::Node(profile),
                "a hidden outline is not picked"
            );
        }

        /// **Of two overlapping outlines, a side only one has picks that
        /// one.**
        #[test]
        fn of_two_overlapping_outlines_a_side_picks_its_own() {
            let (mut driven, first) = lone([0.010, 0.010]);
            driven.app.perform_batch(vec![SessionOp::AddProfile {
                loops: vec![crate::test_support::rectangle_loop(
                    [0.010, 0.010],
                    0.040,
                    0.030,
                )],
            }]);
            driven.settle();
            let second = *driven
                .app
                .session
                .committed_doc()
                .ids()
                .last()
                .expect("two");
            let only_second = window_pos_of(&driven, [0.030, 0.040, 0.0]);
            let only_first = window_pos_of(&driven, [0.030, 0.030, 0.0]);
            let s2 = click(&mut driven, only_second);
            let s3 = click(&mut driven, only_first);
            assert_eq!(s2, Selection::Node(second));
            assert_eq!(s3, Selection::Node(first));
        }

        /// **An outline is picked where the document now stands it**: an
        /// edit moves it off a point, an undo of its add removes it, a redo
        /// brings it back, and a new document holds none.
        #[test]
        fn an_outline_is_picked_where_the_current_document_stands_it() {
            let (mut driven, profile) = lone([0.010, 0.010]);
            let on = window_pos_of(&driven, [0.030, 0.010, 0.0]);
            assert_eq!(click(&mut driven, on), Selection::Node(profile));
            driven
                .app
                .perform_batch(vec![SessionOp::Select(Selection::None)]);
            // Edit: move the second corner's x; the bottom side's middle
            // moves from x=0.030 to x=0.020.
            let out = driven.app.session.perform(SessionOp::SetSlotExpression {
                node: profile,
                slot: SlotId::Profile {
                    loop_: 0,
                    step: 1,
                    arg: pncad::document::StepArg::TargetX,
                },
                text: "30 mm".to_owned(),
            });
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            // The old far end of the side (x = 0.045).
            let old_far = window_pos_of(&driven, [0.045, 0.010, 0.0]);
            driven.quiet();
            let s = click(&mut driven, old_far);
            assert_ne!(s, Selection::Node(profile), "the old outline is gone");
            // Undo the edit, then the add: no profile at all.
            driven.app.perform_batch(vec![SessionOp::Undo]);
            driven.quiet();
            driven.app.perform_batch(vec![SessionOp::Undo]);
            driven.quiet();
            let s = click(&mut driven, on);
            assert_ne!(
                s,
                Selection::Node(profile),
                "an undone outline is not picked"
            );
            driven.app.perform_batch(vec![SessionOp::Redo]);
            driven.quiet();
            assert_eq!(
                click(&mut driven, on),
                Selection::Node(profile),
                "a redone outline is picked"
            );
            driven.app.perform_batch(vec![SessionOp::NewDocument {
                name: "x".to_owned(),
            }]);
            driven.quiet();
            let s = click(&mut driven, on);
            assert_ne!(
                s,
                Selection::Node(profile),
                "a replaced document's outline is not picked"
            );
        }

        /// **The placement editor picks no profile under any mate kind**: neither
        /// a lone outline nor one lying on the plate's bottom face (seen
        /// from below).
        #[test]
        fn the_placement_editor_picks_no_profile_under_any_mate_kind() {
            for kind in 0..crate::placement::MATE_KINDS.len() {
                let (mut driven, _) = lone([0.010, 0.010]);
                let on = window_pos_of(&driven, [0.030, 0.010, 0.0]);
                driven.app.tools.open(crate::tools::ToolKind::Place);
                driven
                    .app
                    .tools
                    .placement_mut()
                    .expect("the editor is open")
                    .add_mate(crate::placement::MATE_KINDS[kind].0);
                driven.quiet();
                driven.hovered(on);
                let hover = driven.app.session.hover().cloned();
                let s = click(&mut driven, on);
                assert!(
                    !matches!(hover, Some(Hovered::Profile(_))),
                    "mate kind {kind}: the placement editor is offered no profile to hover"
                );
                assert_eq!(
                    s,
                    Selection::None,
                    "mate kind {kind}: a click on a lone outline picks nothing the placement editor would drop"
                );
                let (mut driven, _) = with_profile_added(vec![SessionOp::AddProfile {
                    loops: vec![crate::test_support::rectangle_loop(
                        [0.003, 0.003],
                        0.010,
                        0.010,
                    )],
                }]);
                for pitch in [-core::f64::consts::PI, 0.7] {
                    driven.app.camera = crate::camera::apply(
                        &driven.app.camera,
                        &crate::camera::CameraOp::Orbit { yaw: 0.0, pitch },
                    )
                    .expect("an orbit applies");
                }
                driven.app.tools.open(crate::tools::ToolKind::Place);
                driven
                    .app
                    .tools
                    .placement_mut()
                    .expect("the editor is open")
                    .add_mate(crate::placement::MATE_KINDS[kind].0);
                driven.quiet();
                let on = window_pos_of(&driven, [0.008, 0.003, 0.0]);
                let s = click(&mut driven, on);
                assert!(
                    !matches!(s, Selection::Node(_)),
                    "mate kind {kind}: a click on an outline on a face picks no profile: {s:?}"
                );
            }
        }

        /// **Every click on the plate fixture's bottom front rim picks the
        /// edge**, not the profile lying along it, from the default view.
        #[test]
        fn a_click_on_the_rim_a_profile_lies_along_picks_the_edge() {
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            let profile = startup_node(0);
            let (mut edge, mut prof, mut other) = (0, 0, Vec::new());
            for k in 1..40 {
                let x = 0.060 * f64::from(k) / 40.0;
                let at = window_pos_of(&driven, [x, 0.0, 0.0]);
                let s = click(&mut driven, at);
                match &s {
                    Selection::Edge(_) => edge += 1,
                    Selection::Node(n) if *n == profile => prof += 1,
                    _ => other.push(format!("{x}:{s:?}")),
                }
            }
            assert_eq!(
                (edge, prof),
                (39, 0),
                "every click on the silhouette rim the startup profile lies along picks the edge: {other:?}"
            );
        }

        /// **Across the silhouette rim, the edge wins the tie with the
        /// outline on it**, a few pixels either side.
        #[test]
        fn across_the_silhouette_rim_the_edge_wins_the_tie_with_the_outline() {
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            let rim = window_pos_of(&driven, [0.030, 0.0, 0.0]);
            let top = window_pos_of(&driven, [0.030, 0.0, 0.008]);
            let inward = (top - rim).normalized();
            for d in [-5.0f32, -3.0, -1.0, 0.0, 1.0, 3.0, 5.0] {
                let s = click(&mut driven, rim + inward * d);
                let what = match &s {
                    Selection::Edge(e) => format!("edge {:?}", e.name.path),
                    Selection::Node(_) => "PROFILE".to_owned(),
                    Selection::Face(f) => format!("face {:?}", f.name.path),
                    other => format!("{other:?}"),
                };
                assert!(
                    matches!(s, Selection::Edge(_)),
                    "{d:+} px across the silhouette rim, the edge wins the tie with the outline on it: {what}"
                );
            }
        }
    }

    /// The seated tools' values on the node's rows: the index's count
    /// row, and the mirror tool's label.
    mod seated_homed {
        use super::{Driven, extrude, placement};
        use crate::session::{Selection, SessionOp};
        use eframe::egui;
        use pncad::document::{Node, RecipeNodeId, VarId};

        /// **The one count row**, `count of k = 3` with the name
        /// inside its field and said once on its line, typed over with
        /// `text` and committed with Enter. Panics if the pane draws
        /// the count anywhere but once.
        fn type_count(driven: &mut Driven, text: &str) {
            let painted = driven.quiet();
            let rows = painted
                .iter()
                .filter(|(run, _)| run.contains("count of "))
                .count();
            assert_eq!(rows, 1, "the count is drawn once: {painted:?}");
            let row = super::row_runs(&painted, |run| run.starts_with("count of "));
            let index = row[0]
                .0
                .strip_prefix("count of ")
                .and_then(|rest| rest.strip_suffix(" ="))
                .unwrap_or_else(|| panic!("the field says `count of <index> =`: {row:?}"))
                .to_owned();
            super::said_once(&row, &index);
            let field = row
                .get(1)
                .unwrap_or_else(|| panic!("the count's value is in its field: {row:?}"))
                .1
                .center();
            driven.click_at(field);
            let key = |key, modifiers| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            driven.frame(vec![key(egui::Key::A, egui::Modifiers::COMMAND)]);
            driven.frame(vec![egui::Event::Text(text.to_owned())]);
            driven.frame(vec![key(egui::Key::Enter, egui::Modifiers::default())]);
            driven.settle();
        }

        /// The pattern's index and its placement.
        fn pattern(driven: &Driven) -> (VarId, RecipeNodeId) {
            let doc = driven.app.session.committed_doc();
            let index = *doc
                .var_ids()
                .iter()
                .find(|&&var| {
                    doc.var(var)
                        .is_some_and(|held| held.def().index().is_some())
                })
                .expect("the pattern declares its index");
            let row = *doc
                .ids()
                .iter()
                .find(|&&id| {
                    matches!(doc.node(id), Some(Node::Place { .. }))
                        && crate::props::indices_read(doc, id) == [index]
                })
                .expect("the pattern's placement reads its index");
            (index, row)
        }

        /// How many members the placement's family evaluates to.
        fn members(driven: &Driven, row: RecipeNodeId) -> usize {
            let eval = driven.app.session.evaluation().expect("landed");
            eval.result(row)
                .and_then(|result| result.members())
                .expect("a family evaluates to its members")
                .members
                .len()
        }

        /// **The index's count is one row, reached with nothing selected
        /// and with the pattern's placement selected**: the index's own
        /// row in the variables list, drawn once whatever is selected,
        /// writing the count through `props::index_count_edit`, and the
        /// pattern follows. A count is typed under both selections and
        /// dragged on the index's field.
        ///
        /// Red if the count row is missing or drawn twice under either
        /// selection, a count typed there does not reach the index or
        /// the family, or a drag on the index does not.
        #[test]
        fn the_index_count_row_edits_the_count_from_the_index_and_from_the_placement() {
            let mut driven = Driven::with(vec![SessionOp::AddPattern {
                input: extrude().into(),
                count: 3,
                rule: crate::session::PatternRuleSpec::Linear {
                    direction: crate::session::PatternDirection::Axis(
                        pncad::document::TargetAxis::X,
                    ),
                    spacing: crate::test_support::len(0.2),
                },
            }]);
            driven.settle();
            let (index, row) = pattern(&driven);
            assert_eq!(members(&driven, row), 3, "the premise");
            let count = |driven: &Driven| {
                crate::props::index_count_row(driven.app.session.committed_doc(), index)
                    .expect("an index")
                    .definition
                    .formula
            };

            driven.select(Selection::None);
            type_count(&mut driven, "5");
            assert_eq!(count(&driven), "5", "typed on the index's own row");
            assert_eq!(members(&driven, row), 5, "the family follows");

            driven.select(Selection::Node(row));
            type_count(&mut driven, "2");
            assert_eq!(count(&driven), "2", "typed with the placement selected");
            assert_eq!(members(&driven, row), 2, "the family follows");

            // The field's drag: a count dragged on an index is its count.
            let gesture = crate::session::ValueGestureName::Variable(index);
            driven.app.perform_batch(vec![
                gesture.begin(),
                gesture.preview(4.0),
                gesture.commit(),
            ]);
            driven.settle();
            assert_eq!(count(&driven), "4", "dragged on the index's field");
            assert_eq!(members(&driven, row), 4, "the family follows");
        }

        /// **Every tool's commit waits on its picks, and names the one it
        /// waits for** in the seats' vocabulary (`SeatError`): each
        /// seated tool and the blend tool, opened with nothing picked,
        /// draws its commit withheld with the empty pick under it and on
        /// its hover, and a click inserts nothing. The profile-on-a-face form's, closed
        /// over its latch, says its face.
        ///
        /// Red if a tool's commit is live with a seat empty, or says why
        /// in words of its own.
        #[test]
        fn every_tool_commit_waiting_on_a_pick_is_withheld_and_names_the_pick() {
            use crate::tools::ToolKind;
            for (kind, waiting) in [
                (ToolKind::Boolean, "no member picked yet"),
                (ToolKind::Split, "no split target picked yet"),
                (ToolKind::Mirror, "no mirrored body picked yet"),
                (ToolKind::Pattern, "no patterned body picked yet"),
                (ToolKind::Part, "no pattern to project picked yet"),
                (ToolKind::Blend, "no edges to blend picked yet"),
                (ToolKind::Assertion, "no first seat picked yet"),
            ] {
                let mut driven = Driven::with(Vec::new());
                driven.settle();
                driven.app.tools.open(kind);
                let commit = kind.commit();
                withheld_says(&mut driven, &commit, waiting, &format!("{kind:?}"));
                let before = driven.app.session.committed_doc().ids().len();
                driven.click(&commit);
                driven.settle();
                assert_eq!(
                    driven.app.session.committed_doc().ids().len(),
                    before,
                    "{kind:?}: a withheld click inserts nothing"
                );
            }

            let mut driven = Driven::with_seams(Vec::new(), |app| app.drafts.on_face_open = true);
            driven.settle();
            withheld_says(
                &mut driven,
                crate::pane::create::NEW_PROFILE_ON_FACE,
                "no face or datum to draw on picked yet: click one in the viewport",
                "profile on a face",
            );
        }

        /// **A withheld commit says why in plain view and on its hover**:
        /// `waiting` painted once with the pointer away, and once more
        /// with it on `commit`.
        fn withheld_says(driven: &mut Driven, commit: &str, waiting: &str, form: &str) {
            let says = |painted: &[(String, egui::Rect)]| {
                painted.iter().filter(|(run, _)| run == waiting).count()
            };
            let quiet = driven.quiet();
            assert_eq!(
                says(&quiet),
                1,
                "{form}: {waiting:?} said under the commit: {quiet:?}"
            );
            let at = Driven::only(&quiet, commit);
            let hovered = driven.hovered(at);
            assert_eq!(
                says(&hovered),
                2,
                "{form}: and on the commit's hover: {hovered:?}"
            );
        }

        /// **A two-pick tool holding its first pick still waits on its
        /// second, and names it**: the mirror holding a body and the
        /// clearance holding its first seat each draw the commit withheld,
        /// its hover the pick still open, and a click inserts nothing.
        ///
        /// Red if a tool's gate reads fewer picks than its op does — a gate
        /// derived beside the op rather than read off it, which the
        /// all-empty row above cannot tell from the op's own fault.
        #[test]
        fn a_two_pick_tool_with_one_pick_held_waits_on_the_other() {
            use crate::tools::ToolKind;
            for (kind, waiting) in [
                (
                    ToolKind::Mirror,
                    "no mirror plane picked yet: pick a face or a datum",
                ),
                (ToolKind::Assertion, "no second seat picked yet"),
            ] {
                let mut driven = Driven::with(Vec::new());
                driven.settle();
                driven.app.tools.open(kind);
                driven.click_through(vec![Selection::Node(placement())]);
                let commit = kind.commit();
                withheld_says(&mut driven, &commit, waiting, &format!("{kind:?}"));
                let before = driven.app.session.committed_doc().ids().len();
                driven.click(&commit);
                driven.settle();
                assert_eq!(
                    driven.app.session.committed_doc().ids().len(),
                    before,
                    "{kind:?}: a withheld click inserts nothing"
                );
            }
        }

        /// **The split's button waits for its plane, and names it**: with
        /// a target (the plate's copy) and no plane the commit is withheld, its hover the
        /// missing pick, and a click inserts nothing. Picking the plate's
        /// cap as the plane lets it commit, and the insert selects the
        /// split its noun names.
        ///
        /// Red if the button commits without a plane, or the insert
        /// leaves the selection off the split.
        #[test]
        fn the_split_button_waits_for_its_plane_and_the_insert_selects_the_split() {
            use crate::tools::ToolKind;
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            driven.app.tools.open(ToolKind::Split);
            driven.click_through(vec![Selection::Node(placement())]);
            let commit = ToolKind::Split.commit();
            withheld_says(
                &mut driven,
                &commit,
                "no split plane picked yet: pick a face or a datum",
                "split",
            );
            let splits = |driven: &Driven| -> Vec<RecipeNodeId> {
                let doc = driven.app.session.committed_doc();
                doc.ids()
                    .iter()
                    .copied()
                    .filter(|&id| matches!(doc.node(id), Some(Node::Split { .. })))
                    .collect()
            };
            driven.click(&commit);
            driven.settle();
            assert!(
                splits(&driven).is_empty(),
                "a withheld click inserts nothing"
            );

            let cap = crate::session::FaceSelection {
                name: pncad::prelude::StableName {
                    kind: pncad::prelude::EntityKind::Face,
                    node: extrude(),
                    path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::End)],
                },
                node: placement(),
                body: 0,
            };
            driven.click_through(vec![Selection::Face(cap)]);
            driven.click(&commit);
            driven.settle();
            let [split] = splits(&driven)[..] else {
                panic!("the commit inserts one split: {:?}", splits(&driven))
            };
            assert_eq!(
                driven.app.session.selection(),
                &Selection::Node(split),
                "the split is selected"
            );
        }

        /// **The mirror's button waits for its plane, and names it**, as
        /// the split's does: with a body (the plate's copy) and no plane
        /// the commit is withheld, its hover the missing pick, and a
        /// click inserts nothing. Picking the plate's cap as the plane
        /// lets it commit, and the insert selects the mirror.
        ///
        /// Red if the mirror's button commits without a plane, does not
        /// say what is missing, or the insert leaves the selection off
        /// the mirror.
        #[test]
        fn the_mirror_button_waits_for_its_plane_and_the_insert_selects_the_mirror() {
            use crate::tools::ToolKind;
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            driven.app.tools.open(ToolKind::Mirror);
            driven.click_through(vec![Selection::Node(placement())]);
            let commit = ToolKind::Mirror.commit();
            withheld_says(
                &mut driven,
                &commit,
                "no mirror plane picked yet: pick a face or a datum",
                "mirror",
            );
            let mirrors = |driven: &Driven| -> Vec<RecipeNodeId> {
                let doc = driven.app.session.committed_doc();
                doc.ids()
                    .iter()
                    .copied()
                    .filter(|&id| matches!(doc.node(id), Some(Node::Mirror { .. })))
                    .collect()
            };
            driven.click(&commit);
            driven.settle();
            assert!(
                mirrors(&driven).is_empty(),
                "a withheld click inserts nothing"
            );

            let cap = crate::session::FaceSelection {
                name: pncad::prelude::StableName {
                    kind: pncad::prelude::EntityKind::Face,
                    node: extrude(),
                    path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::End)],
                },
                node: placement(),
                body: 0,
            };
            driven.click_through(vec![Selection::Face(cap)]);
            driven.click(&commit);
            driven.settle();
            let [mirror] = mirrors(&driven)[..] else {
                panic!("the commit inserts one mirror: {:?}", mirrors(&driven))
            };
            assert_eq!(
                driven.app.session.selection(),
                &Selection::Node(mirror),
                "the mirror is selected"
            );
        }

        /// The pattern tool opened on the startup extrude with `rule`,
        /// its form painted, committed as it stands, and settled:
        /// answers what the form painted and the spacing a row clears
        /// the body by.
        fn pattern_inserted(
            driven: &mut Driven,
            rule: crate::forms::PatternLayoutChoice,
        ) -> (Vec<String>, f64) {
            use crate::tools::ToolKind;
            driven.app.tools.open(ToolKind::Pattern);
            driven.app.drafts.pattern_kind = rule;
            driven.click_through(vec![Selection::Node(extrude())]);
            let painted = driven.quiet().into_iter().map(|(run, _)| run).collect();
            let clears = driven
                .app
                .session
                .step_clear_of(&extrude().into())
                .expect("the plate is measured");
            driven.click(&ToolKind::Pattern.commit());
            driven.settle();
            // Folded again, so the Properties pane has the room.
            driven.settle();
            (painted, clears)
        }

        /// **`text` typed on `coord`'s value row of the placement editor
        /// opened on `row`**, and the change it forms performed.
        fn typed_on_row(
            driven: &mut Driven,
            row: RecipeNodeId,
            coord: pncad::document::Coord<pncad::document::Operand>,
            text: &str,
        ) {
            let session = &driven.app.session;
            let (doc, eval) = session.landed_pair().expect("landed");
            let mut editor = crate::placement::PlacementEditor::edit(doc, row)
                .expect("the placement editor opens on the pattern");
            let by = crate::placement::typed_value(doc, coord.clone(), text)
                .unwrap_or_else(|error| panic!("{text:?} is a value: {error}"));
            editor.type_value(coord, by);
            let op = editor
                .proposal(doc, eval, session.tol())
                .unwrap_or_else(|error| panic!("the draft writes a bundle: {error}"))
                .op();
            driven.app.perform_batch(vec![op]);
            driven.settle();
        }

        /// The pattern's index and its row: the placement that is a
        /// pattern (`pncad::pattern::recognise`), not the copy of the
        /// body that reads its family.
        fn pattern_row(driven: &Driven) -> (VarId, RecipeNodeId) {
            let (index, _) = pattern(driven);
            let doc = driven.app.session.committed_doc();
            let row = *doc
                .ids()
                .iter()
                .find(|&&id| pncad::pattern::recognise(doc, id).is_some())
                .expect("the pattern's placement");
            (index, row)
        }

        /// What the pattern `row` is, read back (`pncad::pattern::recognise`).
        fn recognised(driven: &Driven, row: RecipeNodeId) -> pncad::pattern::Recognised {
            let doc = driven.app.session.committed_doc();
            pncad::pattern::recognise(doc, row).unwrap_or_else(|| {
                panic!(
                    "the placement is a pattern: {:?} reaching {:?}",
                    doc.node(row),
                    doc.node_reach(row)
                )
            })
        }

        /// **The pattern form takes no values, and each default it
        /// inserts with edits on the pattern's rows** (`crates/viewer/
        /// README.md`, "The seated tools whose values have a home"). The
        /// form paints no count, direction, spacing, axis or step field;
        /// the row inserts `PATTERN_COUNT` copies along the target's `x`,
        /// spaced so they clear the body. The count edits on the count
        /// row, and the spacing on the placement editor's slide row, as
        /// a formula over a variable.
        ///
        /// Red if the form paints a value field, the insert writes
        /// another rule or count, or a default does not edit on its row.
        #[test]
        fn the_pattern_form_takes_no_values_and_a_rows_defaults_edit_on_its_rows() {
            use pncad::document::{Coord, Dimension, FreeVar, TargetAxis, VarName};
            use pncad::pattern::{Recognised, RowDirection};
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            let (painted, clears) =
                pattern_inserted(&mut driven, crate::forms::PatternLayoutChoice::Linear);
            for field in ["count", "direction", "spacing", "axis", "step"] {
                assert!(
                    !painted.iter().any(|run| run == field),
                    "the form paints no {field} field: {painted:?}"
                );
            }
            let (index, row) = pattern_row(&driven);
            let count = |driven: &Driven| {
                crate::props::index_count_row(driven.app.session.committed_doc(), index)
                    .expect("an index")
                    .definition
                    .formula
            };
            assert_eq!(count(&driven), "4", "the default count");
            assert_eq!(members(&driven, row), 4);
            let Recognised::Linear { steps, .. } = recognised(&driven, row) else {
                panic!("a row")
            };
            let [(RowDirection::Axis(TargetAxis::X), step)] = &steps[..] else {
                panic!("one step along the target's x: {steps:?}")
            };
            let spacing = step.literal_value().expect("a written spacing");
            let rounded = crate::combine::row_spacing(clears, driven.app.session.notation().length)
                .expect("a finite step");
            assert!(
                spacing >= clears && rounded.literal_value() == Some(spacing),
                "spaced so the copies clear, at a round figure: {spacing} against {clears}"
            );

            driven.select(Selection::Node(row));
            type_count(&mut driven, "6");
            assert_eq!(count(&driven), "6", "the count edits on its row");
            assert_eq!(members(&driven, row), 6, "the family follows");

            driven.app.perform_batch(vec![SessionOp::DeclareVar {
                name: VarName::from_static("pitch"),
                value: FreeVar::continuous(Dimension::Length, 0.3),
            }]);
            driven.settle();
            let name = driven
                .app
                .session
                .committed_doc()
                .var_name(index)
                .expect("the index is named")
                .as_str()
                .to_owned();
            typed_on_row(
                &mut driven,
                row,
                Coord::slide(TargetAxis::X),
                &format!("scalar({name}) * pitch"),
            );
            let Recognised::Linear { steps, .. } = recognised(&driven, row) else {
                panic!("still a row")
            };
            let doc = driven.app.session.committed_doc();
            assert_eq!(
                steps
                    .iter()
                    .map(|(along, step)| (along.clone(), doc.unparse(step)))
                    .collect::<Vec<_>>(),
                [(RowDirection::Axis(TargetAxis::X), "pitch".to_owned())],
                "the spacing edits on its slide row, as a formula over a variable"
            );
            assert_eq!(members(&driven, row), 6, "the family stands");
        }

        /// **A ring's defaults edit on its rows**: the ring inserts
        /// `PATTERN_COUNT` copies turned `RING_STEP` about the target's
        /// `z`, and its step edits on the placement editor's spin row,
        /// as a formula over a variable.
        ///
        /// Red if the insert writes another rule or step, or the step
        /// does not edit on its row.
        #[test]
        fn a_rings_defaults_edit_on_its_rows() {
            use pncad::document::{Coord, Dimension, FreeVar, TargetAxis, VarName};
            use pncad::pattern::Recognised;
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            pattern_inserted(&mut driven, crate::forms::PatternLayoutChoice::Circular);
            let (index, row) = pattern_row(&driven);
            let Recognised::Circular { step, .. } = recognised(&driven, row) else {
                panic!("a ring")
            };
            assert!(
                (step.literal_value().expect("a written step") - core::f64::consts::FRAC_PI_2)
                    .abs()
                    < 1e-12,
                "the default step is a quarter turn: {step:?}"
            );
            let placement_spins_z = |driven: &Driven| {
                let doc = driven.app.session.committed_doc();
                let Some(Node::Place { constraints, .. }) = doc.node(row) else {
                    panic!("the pattern is a placement")
                };
                constraints
                    .iter()
                    .filter_map(|c| c.value())
                    .any(|value| value.coord == Coord::spin(TargetAxis::Z))
            };
            assert!(placement_spins_z(&driven), "turned about the target's z");

            driven.app.perform_batch(vec![SessionOp::DeclareVar {
                name: VarName::from_static("tilt"),
                value: FreeVar::continuous(Dimension::Angle, core::f64::consts::FRAC_PI_3),
            }]);
            driven.settle();
            let name = driven
                .app
                .session
                .committed_doc()
                .var_name(index)
                .expect("the index is named")
                .as_str()
                .to_owned();
            typed_on_row(
                &mut driven,
                row,
                Coord::spin(TargetAxis::Z),
                &format!("scalar({name}) * tilt"),
            );
            let Recognised::Circular { step, .. } = recognised(&driven, row) else {
                panic!("still a ring")
            };
            assert_eq!(
                driven.app.session.committed_doc().unparse(&step),
                "tilt",
                "the step edits on its spin row, as a formula over a variable"
            );
            assert!(placement_spins_z(&driven), "still about the target's z");
        }

        /// **The mirror tool holds no label field, and its insert labels
        /// and selects the mirror**: `Mirror 1`, on the mirror, not on the
        /// union of the symmetric part.
        ///
        /// Red if the form draws a label field, or the label or the
        /// selection lands on the union.
        #[test]
        fn the_mirror_tool_labels_and_selects_the_mirror_without_a_label_field() {
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            let cap = crate::session::FaceSelection {
                name: pncad::prelude::StableName {
                    kind: pncad::prelude::EntityKind::Face,
                    node: extrude(),
                    path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::End)],
                },
                node: placement(),
                body: 0,
            };
            driven.app.tools.open(crate::tools::ToolKind::Mirror);
            driven.click_through(vec![Selection::Face(cap)]);
            let painted = driven.quiet();
            assert!(
                !painted.iter().any(|(run, _)| run == "label"),
                "the mirror form holds no label field: {painted:?}"
            );
            driven.click(&crate::tools::ToolKind::Mirror.commit());
            driven.settle();
            let doc = driven.app.session.committed_doc();
            let of = |want: fn(&Node<pncad::document::ProfileProgram>) -> bool| {
                *doc.ids()
                    .iter()
                    .find(|&&id| doc.node(id).is_some_and(want))
                    .expect("inserted")
            };
            let image = of(|node| matches!(node, Node::Mirror { .. }));
            let part = of(|node| matches!(node, Node::Union { .. }));
            assert_eq!(
                doc.label(image).map(|label| label.as_str().to_owned()),
                Some("Mirror 1".to_owned()),
                "the mirror carries the label"
            );
            assert_eq!(doc.label(part), None, "the union carries none");
            assert_eq!(
                driven.app.session.selection(),
                &Selection::Node(image),
                "the mirror is selected"
            );
        }

        /// **The pattern's count field steps by one under a pointer
        /// drag, and an arrow key leaves it alone** (`variable_row_ui`,
        /// through `FieldWriting::of(Count, ..)`). The keyboard half is
        /// `value_field_ops`'s fixed-text rule — a defined variable's
        /// field shows its formula, and ArrowUp/ArrowDown there are put
        /// back rather than stepped — so it is pinned here as what the
        /// field does, not as a tick.
        #[test]
        fn the_index_count_field_steps_by_one_under_a_drag() {
            let mut driven = Driven::with(vec![SessionOp::AddPattern {
                input: extrude().into(),
                count: 3,
                rule: crate::session::PatternRuleSpec::Linear {
                    direction: crate::session::PatternDirection::Axis(
                        pncad::document::TargetAxis::X,
                    ),
                    spacing: crate::test_support::len(0.2),
                },
            }]);
            driven.settle();
            let (index, row) = pattern(&driven);
            driven.select(Selection::Variable(index));
            let count = |driven: &Driven| {
                crate::props::index_count_row(driven.app.session.committed_doc(), index)
                    .expect("an index")
                    .definition
                    .formula
            };
            let label = driven
                .quiet()
                .into_iter()
                .find(|(run, _)| run.starts_with("count of "))
                .map(|(run, _)| run)
                .expect("a count row");
            let at = super::count_drive::beside(&mut driven, &label);
            super::count_drive::bump(&mut driven, at);
            assert_eq!(
                count(&driven),
                "3",
                "an arrow key does not step a formula's field"
            );
            assert_eq!(members(&driven, row), 3);
            let at = super::count_drive::beside(&mut driven, &label);
            super::count_drive::drag(&mut driven, at, 20);
            let dragged: i64 = count(&driven).parse().expect("a whole count");
            assert!(
                (14..=34).contains(&dragged),
                "twenty points is about twenty: {dragged}"
            );
        }
    }

    /// **Driving one count field the way a person does**: the field
    /// is the first non-empty run painted right of its label on the
    /// label's row; a bump is a click into it and one ArrowUp; a drag
    /// is a press on it and twenty points to the right.
    mod count_drive {
        use super::Driven;
        use eframe::egui;

        /// Where the field beside the run reading `label` was painted.
        pub(super) fn beside(driven: &mut Driven, label: &str) -> egui::Pos2 {
            let painted = driven.quiet();
            let label_rect = painted
                .iter()
                .find(|(run, _)| run == label)
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("a run reads {label:?}: {painted:?}"));
            painted
                .iter()
                .filter(|(run, rect)| {
                    !run.trim().is_empty()
                        && run != label
                        && (rect.center().y - label_rect.center().y).abs() < 2.0
                        && rect.center().x > label_rect.max.x
                })
                .map(|(_, rect)| rect.center())
                .min_by(|a, b| a.x.total_cmp(&b.x))
                .unwrap_or_else(|| panic!("a field is beside {label:?}: {painted:?}"))
        }

        /// Click into the field at `at`, press ArrowUp once, leave it.
        pub(super) fn bump(driven: &mut Driven, at: egui::Pos2) {
            driven.click_at(at);
            let key = |key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            driven.frame(vec![key(egui::Key::ArrowUp)]);
            driven.frame(vec![key(egui::Key::Enter)]);
            driven.settle();
        }

        /// Press on the field at `at` and drag it `points` right, in
        /// steps of five.
        pub(super) fn drag(driven: &mut Driven, at: egui::Pos2, points: u8) {
            let press = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            driven.frame(vec![egui::Event::PointerMoved(at)]);
            driven.frame(vec![press(at, true)]);
            for step in 1..=points / 5 {
                driven.frame(vec![egui::Event::PointerMoved(
                    at + egui::vec2(5.0 * f32::from(step), 0.0),
                )]);
            }
            driven.frame(vec![press(at + egui::vec2(f32::from(points), 0.0), false)]);
            driven.settle();
        }
    }

    /// **A count variable's row steps by one and lands on integers**:
    /// an arrow key on `n`'s field in the variables list is one, and a
    /// drag lands on an integer, each written to `n`.
    #[test]
    fn a_count_variables_row_steps_by_one_and_lands_on_integers() {
        use pncad::document::{Dimension, FreeVar, VarName};
        let mut driven = Driven::with(vec![SessionOp::DeclareVar {
            name: VarName::from_static("n"),
            value: crate::props::doc_variable(
                Dimension::Count,
                crate::props::SlotValue::Count(3),
                None,
            ),
        }]);
        driven.select(Selection::None);
        let count = |driven: &Driven| {
            let doc = driven.app.session.committed_doc();
            match doc.free(doc.var_named("n").expect("n")) {
                Some(FreeVar::Count { value }) => *value,
                other => panic!("a count: {other:?}"),
            }
        };
        let n_row = row_runs(&driven.quiet(), |run| run.trim_end() == "n =");
        said_once(&n_row, "n");
        let at = n_row[1].1.center();
        count_drive::bump(&mut driven, at);
        assert_eq!(count(&driven), 4, "one key is one");
        // The click selected `n`, which redraws what stands above the
        // list, so the row is read again where it now is.
        let at = row_runs(&driven.quiet(), |run| run.trim_end() == "n =")[1]
            .1
            .center();
        count_drive::drag(&mut driven, at, 20);
        let dragged = count(&driven);
        assert!(
            (14..=34).contains(&dragged),
            "twenty points is about twenty: {dragged}"
        );
    }

    /// **The Recipe graph pane, in the whole app**: drawn above the
    /// Properties, a box clicked with a tool open, a box hovered.
    mod graph_pane {
        use super::{Driven, placement};
        use crate::session::Selection;

        /// The startup app settled, nothing selected: the graph is drawn
        /// in the starting layout, no tab to click first.
        fn graph_shown() -> Driven {
            let mut driven = Driven::with(Vec::new());
            driven.select(Selection::None);
            let painted = driven.quiet();
            assert_eq!(
                painted
                    .iter()
                    .filter(|(run, _)| run == crate::pane::graph::FIT)
                    .count(),
                1,
                "the graph is drawn: its Fit"
            );
            driven
        }

        /// The graph's share of the model stack, as the tiles hold it.
        fn graph_share(driven: &Driven) -> f32 {
            let tiles = &driven.app.tree.tiles;
            let graph = tiles
                .find_pane(&super::super::Pane::Graph)
                .expect("a graph");
            let stack = super::super::model_stack(tiles).expect("stacked");
            let Some(egui_tiles::Tile::Container(egui_tiles::Container::Linear(linear))) =
                tiles.get(stack)
            else {
                panic!("the model stack is a linear container");
            };
            let total: f32 = linear.shares.iter().map(|(_, share)| share).sum();
            linear.shares[graph] / total
        }

        /// **The graph's tile is fitted to what it needs, up to the
        /// cap, until the user drags the divider**: the startup graph
        /// wants more than the cap and is given it; once
        /// `split_dragged` is set, a share written by hand stays.
        ///
        /// *Breaks if* the fitting overwrites a divider the user took
        /// over, or stops fitting before they do.
        #[test]
        fn the_graph_share_is_fitted_until_the_divider_is_dragged() {
            let mut driven = graph_shown();
            let fitted = graph_share(&driven);
            assert!(
                (fitted - super::super::GRAPH_SHARE_CAP).abs() < 0.01,
                "the startup graph reaches the cap: {fitted}"
            );
            let tiles = &mut driven.app.tree.tiles;
            let graph = tiles
                .find_pane(&super::super::Pane::Graph)
                .expect("a graph");
            let properties = tiles
                .find_pane(&super::super::Pane::Properties)
                .expect("properties");
            let stack = super::super::model_stack(tiles).expect("stacked");
            let set = |tiles: &mut egui_tiles::Tiles<super::super::Pane>| {
                if let Some(egui_tiles::Tile::Container(egui_tiles::Container::Linear(linear))) =
                    tiles.get_mut(stack)
                {
                    linear.shares.set_share(graph, 0.8);
                    linear.shares.set_share(properties, 1.2);
                }
            };
            set(tiles);
            driven.quiet();
            assert!(
                (graph_share(&driven) - fitted).abs() < 0.01,
                "undragged, the fitting puts the share back: {}",
                graph_share(&driven)
            );
            driven.app.split_dragged = true;
            set(&mut driven.app.tree.tiles);
            driven.quiet();
            assert!(
                (graph_share(&driven) - 0.4).abs() < 0.01,
                "dragged, the user's share stays: {}",
                graph_share(&driven)
            );
        }

        /// The name the placement's box draws.
        fn placement_name(driven: &Driven) -> String {
            let row = driven
                .app
                .session
                .node_row(placement())
                .expect("the startup placement has a row");
            crate::tree::headline(&row.spoken, row.which.as_deref()).lead
        }

        /// **A box hovered is the row hovered, and a click on it seats
        /// an open tool as a pick**: the slot the
        /// viewport lights a clearance's witness by names the box's
        /// node while the pointer rests on it; then, with the boolean
        /// tool open, the box clicked selects the placement and is the
        /// tool's pick. One app for both, since it is the cost.
        #[test]
        fn a_box_hovered_is_the_row_hovered_and_clicked_seats_the_open_tool() {
            let mut driven = graph_shown();
            let name = placement_name(&driven);
            let painted = driven.quiet();
            assert_eq!(driven.app.row_hovered, None, "nothing is hovered");
            driven.hovered(Driven::only(&painted, &name));
            assert_eq!(
                driven.app.row_hovered,
                Some(placement()),
                "the box hovered is the row hovered"
            );

            driven.app.tools.open(crate::tools::ToolKind::Boolean);
            driven.click(&name);
            driven.quiet();
            assert_eq!(
                driven.app.session.selection(),
                &Selection::Node(placement()),
                "the box selects its node"
            );
            assert_eq!(
                driven
                    .app
                    .tools
                    .boolean()
                    .expect("the tool is open")
                    .picks(),
                vec![placement()],
                "and the open tool takes it as a pick"
            );
        }
    }

    /// **A profile put on a datum and taken off it**, from Properties:
    /// a free profile's **Draw on…** opens the re-pick tool at its frame,
    /// a datum picked in the graph is held as its frame, and the commit
    /// writes the profile on it (`DocEdit::SetDrawnOn`); **Draw free**
    /// takes it off again. **New plane** with a cap selected seats the
    /// datum on that cap.
    mod draw_on {
        use super::*;
        use pncad::document::{DrawnOn, ProfileProgram, VarId};

        /// The last node of `doc` that `is` holds of.
        fn last(driven: &Driven, is: fn(&Node<ProfileProgram>) -> bool) -> RecipeNodeId {
            let doc = driven.app.session.doc();
            *doc.ids()
                .iter()
                .rfind(|&&id| doc.node(id).is_some_and(is))
                .expect("the node")
        }

        /// What `profile` is drawn on.
        fn drawn_on(driven: &Driven, profile: RecipeNodeId) -> Option<DrawnOn> {
            match driven.app.session.doc().node(profile) {
                Some(Node::Profile(program)) => program.on.clone(),
                other => panic!("a profile: {other:?}"),
            }
        }

        #[test]
        fn a_free_profile_is_drawn_on_a_datum_and_free_again() {
            let mut driven = Driven::with(vec![
                SessionOp::AddProfile {
                    loops: vec![
                        pncad::document::LoopProgram::circle(0.02, 0.0, 0.005)
                            .expect("a finite circle"),
                    ],
                },
                SessionOp::AddDatum {
                    space: VarId::WORLD,
                },
            ]);
            driven.app.tools.close();
            let profile = last(&driven, |node| matches!(node, Node::Profile(_)));
            let datum = last(&driven, Node::is_datum);
            driven.select(Selection::Node(profile));
            driven.settle();
            driven.click(&format!("{}…", crate::combine::DRAW_ON));
            assert_eq!(
                driven.app.tools.open_kind(),
                Some(crate::tools::ToolKind::Repick),
                "Draw on… opens the re-pick tool"
            );
            driven.select(Selection::Node(datum));
            driven.click(crate::combine::DRAW_ON);
            driven.settle();
            let frame = driven.app.session.doc().output(datum, 0);
            assert_eq!(
                drawn_on(&driven, profile),
                frame.map(|frame| DrawnOn {
                    frame,
                    faces: Vec::new(),
                }),
                "the profile is drawn on the datum's frame"
            );
            assert_eq!(driven.app.tools.open_kind(), None, "the commit closes it");
            driven.select(Selection::Node(profile));
            driven.settle();
            driven.click(crate::pane::properties::DRAW_FREE);
            driven.settle();
            assert_eq!(drawn_on(&driven, profile), None, "free again");
        }

        /// **A profile started on a datum**: the datum selected as the
        /// profile-on-a-face form opens is latched, and the commit draws an
        /// empty profile on its frame.
        #[test]
        fn new_profile_on_a_selected_datum() {
            let mut driven = Driven::with(vec![SessionOp::AddDatum {
                space: VarId::WORLD,
            }]);
            driven.app.tools.close();
            let datum = last(&driven, Node::is_datum);
            driven.select(Selection::Node(datum));
            driven.settle();
            driven.click(crate::pane::create::ADD_FEATURE);
            driven.click(crate::pane::create::NEW_PROFILE_ON_FACE_DOOR);
            assert_eq!(
                driven
                    .app
                    .drafts
                    .on_datum
                    .as_ref()
                    .map(pncad::document::SpokenNode::id),
                Some(datum),
                "the selected datum is latched"
            );
            driven.click(crate::pane::create::NEW_PROFILE_ON_FACE);
            driven.settle();
            let profile = last(&driven, |node| matches!(node, Node::Profile(_)));
            let frame = driven.app.session.doc().output(datum, 0);
            assert_eq!(
                drawn_on(&driven, profile).map(|on| on.frame),
                frame,
                "the new profile is drawn on the datum's frame"
            );
            assert!(
                !driven.app.drafts.on_face_open,
                "the form closes on its commit"
            );
        }

        #[test]
        fn new_plane_with_a_cap_selected_seats_the_datum_on_it() {
            let mut driven = Driven::with(Vec::new());
            driven.select(Selection::Face(cap_of(pncad::prelude::CapEnd::End)));
            driven.settle();
            driven.click(crate::pane::create::ADD_FEATURE);
            driven.click("New plane");
            driven.settle();
            let datum = last(&driven, Node::is_datum);
            let Some(Node::Datum { constraints, .. }) = driven.app.session.doc().node(datum) else {
                panic!("a datum");
            };
            assert!(
                constraints.iter().any(|c| c.mate().is_some()),
                "the datum's bundle holds the mate onto the cap: {constraints:?}"
            );
            assert!(
                crate::props::slot_rows(driven.app.session.doc(), datum)
                    .iter()
                    .all(|row| crate::props::slot_literal(
                        driven.app.session.doc(),
                        datum,
                        row.slot
                    )
                    .is_ok()),
                "a value the gesture wrote as zero is a literal, whose unit can be picked"
            );
        }
    }

    /// Review probes for PR 9164 (uncommitted).
    /// **The profile-on-a-face form's datum latch** (second review of
    /// `SessionOp::DrawOnDatum`): its round trip through undo and redo, its
    /// life across a rename, a new document and the datum's delete, what a
    /// selection that is no datum latches, and its words in plain view.
    mod draw_on_datum_form {
        use super::*;
        use pncad::document::{ProfileProgram, VarId};

        fn last(driven: &Driven, is: fn(&Node<ProfileProgram>) -> bool) -> Option<RecipeNodeId> {
            let doc = driven.app.session.doc();
            doc.ids()
                .iter()
                .rfind(|&&id| doc.node(id).is_some_and(is))
                .copied()
        }

        fn profiles(driven: &Driven) -> usize {
            let doc = driven.app.session.doc();
            doc.ids()
                .iter()
                .filter(|&&id| matches!(doc.node(id), Some(Node::Profile(_))))
                .count()
        }

        /// A world datum, selected, and the form opened on it.
        fn form_on_a_datum() -> (Driven, RecipeNodeId) {
            let mut driven = Driven::with(vec![SessionOp::AddDatum {
                space: VarId::WORLD,
            }]);
            driven.app.tools.close();
            let datum = last(&driven, Node::is_datum).expect("a datum");
            driven.select(Selection::Node(datum));
            driven.settle();
            driven.click(crate::pane::create::ADD_FEATURE);
            driven.click(crate::pane::create::NEW_PROFILE_ON_FACE_DOOR);
            assert_eq!(
                driven.app.drafts.on_datum.as_ref().map(SpokenNode::id),
                Some(datum),
                "the selected datum is latched"
            );
            (driven, datum)
        }

        fn has_tag(text: &str) -> bool {
            let chars: Vec<char> = text.chars().collect();
            chars.windows(12).any(|w| {
                w.iter()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                    && w.iter().any(|c| c.is_ascii_alphabetic())
            })
        }

        use pncad::document::SpokenNode;

        #[test]
        fn a_profile_started_on_a_datum_undoes_and_redoes() {
            let (mut driven, datum) = form_on_a_datum();
            let before = driven.app.session.doc().clone();
            let count = profiles(&driven);
            driven.click(crate::pane::create::NEW_PROFILE_ON_FACE);
            driven.settle();
            assert_eq!(profiles(&driven), count + 1, "a profile is made");
            let made = driven.app.session.doc().clone();
            driven.perform(SessionOp::Undo);
            assert!(*driven.app.session.doc() == before, "undo removes it");
            driven.perform(SessionOp::Redo);
            assert!(*driven.app.session.doc() == made, "redo makes it again");
            let profile = last(&driven, |n| matches!(n, Node::Profile(_))).expect("the profile");
            let frame = driven.app.session.doc().output(datum, 0);
            let on = match driven.app.session.doc().node(profile) {
                Some(Node::Profile(p)) => p.on.clone(),
                _ => None,
            };
            assert_eq!(on.map(|on| on.frame), frame, "on the datum after redo");
        }

        /// Draw free and Draw on again, on the profile the form made.
        #[test]
        fn a_profile_started_on_a_datum_draws_free_and_back() {
            let (mut driven, datum) = form_on_a_datum();
            driven.click(crate::pane::create::NEW_PROFILE_ON_FACE);
            driven.settle();
            driven.app.tools.close();
            let profile = last(&driven, |n| matches!(n, Node::Profile(_))).expect("the profile");
            let on = |driven: &Driven| match driven.app.session.doc().node(profile) {
                Some(Node::Profile(p)) => p.on.clone(),
                _ => None,
            };
            driven.select(Selection::Node(profile));
            driven.settle();
            driven.click(crate::pane::properties::DRAW_FREE);
            driven.settle();
            assert_eq!(on(&driven), None, "free");
            driven.select(Selection::Node(profile));
            driven.settle();
            driven.click(&format!("{}…", crate::combine::DRAW_ON));
            driven.select(Selection::Node(datum));
            driven.click(crate::combine::DRAW_ON);
            driven.settle();
            assert_eq!(
                on(&driven).map(|on| on.frame),
                driven.app.session.doc().output(datum, 0),
                "on the datum again"
            );
        }

        #[test]
        fn the_datum_latch_follows_a_rename() {
            let (mut driven, datum) = form_on_a_datum();
            driven.perform(SessionOp::SetLabel {
                node: datum,
                label: pncad::document::Label::new("deck").ok(),
            });
            assert_eq!(
                driven
                    .app
                    .drafts
                    .on_datum
                    .as_ref()
                    .and_then(SpokenNode::label)
                    .map(ToString::to_string)
                    .as_deref(),
                Some("deck"),
                "the latch is spoken again"
            );
            let painted: Vec<String> = driven.quiet().into_iter().map(|(t, _)| t).collect();
            assert!(
                painted.iter().any(|r| r.contains("deck")),
                "the form says the new name: {painted:?}"
            );
        }

        #[test]
        fn the_datum_latch_drops_on_a_new_document() {
            let (mut driven, _datum) = form_on_a_datum();
            driven.perform(SessionOp::NewDocument {
                name: "review-draw-on-datum-replace".to_owned(),
            });
            assert!(
                driven.app.drafts.on_datum.is_none(),
                "a new document lets the datum go"
            );
        }

        /// The latched datum deleted while the form is open: the latch
        /// goes (or at least the commit makes no profile on a node that
        /// is gone).
        #[test]
        fn deleting_the_latched_datum_lets_the_latch_go() {
            let (mut driven, datum) = form_on_a_datum();
            driven.perform(SessionOp::DeleteNode { node: datum });
            assert!(
                driven.app.session.doc().node(datum).is_none(),
                "the datum is deleted"
            );
            let painted: Vec<String> = driven.quiet().into_iter().map(|(t, _)| t).collect();
            let held = driven.app.drafts.on_datum.clone();
            let count = profiles(&driven);
            if driven.app.drafts.on_face_open
                && painted
                    .iter()
                    .any(|r| r == crate::pane::create::NEW_PROFILE_ON_FACE)
            {
                driven.click(crate::pane::create::NEW_PROFILE_ON_FACE);
                driven.settle();
            }
            let after: Vec<String> = driven.quiet().into_iter().map(|(t, _)| t).collect();
            assert_eq!(profiles(&driven), count, "no profile on a gone datum");
            assert!(
                held.is_none(),
                "the latch on a deleted datum is let go: {held:?}; painted {painted:?}; \
                 after its commit {after:?}"
            );
        }

        /// **The datum's survival, said** (third review): deleting the
        /// latched datum puts the form's notice on the line, naming the
        /// datum by its label and never by its tag.
        #[test]
        fn deleting_the_latched_datum_says_so_without_a_tag() {
            let (mut driven, datum) = form_on_a_datum();
            driven.perform(SessionOp::DeleteNode { node: datum });
            let painted: Vec<String> = driven.quiet().into_iter().map(|(t, _)| t).collect();
            let status = driven.app.status.as_ref().map(|m| m.text());
            let said: Vec<&String> = painted
                .iter()
                .filter(|r| r.contains("no longer in the document"))
                .collect();
            assert!(
                !said.is_empty(),
                "the form says it let the datum go: painted {painted:?}; status {status:?}"
            );
            assert!(
                said.iter().all(|r| !has_tag(r)),
                "the notice names the datum without its tag: {said:?}"
            );
            assert!(driven.app.drafts.on_datum.is_none(), "the latch is let go");
        }

        /// **Undo of the datum's insert lets the latch go; redo brings
        /// the datum back and no commit is made on a latch the undo let
        /// go** (third review).
        #[test]
        fn undoing_the_datums_insert_lets_the_latch_go_and_redo_keeps_it_gone() {
            let (mut driven, datum) = form_on_a_datum();
            driven.perform(SessionOp::Undo);
            driven.settle();
            assert!(
                driven.app.session.doc().node(datum).is_none(),
                "the premise: undo took the datum's insert back"
            );
            assert!(
                driven.app.drafts.on_datum.is_none(),
                "the latch on an undone datum is let go"
            );
            driven.perform(SessionOp::Redo);
            driven.settle();
            assert!(
                driven.app.session.doc().node(datum).is_some(),
                "the premise: redo brought the datum back"
            );
            let count = profiles(&driven);
            let painted: Vec<String> = driven.quiet().into_iter().map(|(t, _)| t).collect();
            if painted
                .iter()
                .any(|r| r == crate::pane::create::NEW_PROFILE_ON_FACE)
            {
                driven.click(crate::pane::create::NEW_PROFILE_ON_FACE);
                driven.settle();
            }
            assert_eq!(
                profiles(&driven),
                count,
                "no profile is made on a latch the undo let go"
            );
        }

        #[test]
        fn a_selected_profile_latches_nothing() {
            let profile = startup_node(0);
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            driven.click(crate::pane::create::ADD_FEATURE);
            driven.click(crate::pane::create::NEW_PROFILE_ON_FACE_DOOR);
            driven.select(Selection::Node(profile));
            driven.settle();
            assert!(
                driven.app.drafts.on_datum.is_none(),
                "a profile is no datum"
            );
            assert!(
                driven
                    .app
                    .drafts
                    .on_face_op(crate::props::Notation::CANONICAL)
                    .is_err()
            );
        }

        #[test]
        fn the_form_on_a_datum_shows_no_tag() {
            let (mut driven, _datum) = form_on_a_datum();
            let painted: Vec<String> = driven.quiet().into_iter().map(|(t, _)| t).collect();
            let leaks: Vec<&String> = painted.iter().filter(|r| has_tag(r)).collect();
            assert!(leaks.is_empty(), "tags in plain view: {leaks:?}");
            assert!(
                painted.iter().any(|r| r.contains("Datum")),
                "the form names the datum: {painted:?}"
            );
        }
    }

    mod draw_on_rows {
        use super::*;
        use pncad::document::{DrawnOn, ProfileProgram, VarId};

        /// **The face decline at the pick, third review**: the plate
        /// fixture with an unrelated boss beside it, copied once into the
        /// world and once into the plate extrude's own space. `Draw on…`
        /// opened on the plate's profile, each face fed as the viewport's
        /// click is. Answers the driven pane, the profile, the world copy
        /// of the boss and its copy in the extrude's space.
        fn draw_on_beside_a_boss() -> (
            Driven,
            RecipeNodeId,
            RecipeNodeId,
            RecipeNodeId,
            RecipeNodeId,
        ) {
            use crate::test_support::{inserted, placed, square_profile};
            let tol = pncad::tolerance::witness();
            let profile = startup_node(0);
            let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
            let (doc, boss_profile) = square_profile(&doc, 0.02, tol);
            let (doc, boss) = inserted(
                &doc,
                Node::Extrude {
                    profile: boss_profile.into(),
                    distance: crate::test_support::len(0.01),
                },
                tol,
            );
            let (doc, world_copy) = placed(&doc, boss, tol);
            let space = doc.output(extrude(), 1).expect("the extrude's space");
            let (doc, space_copy) = inserted(
                &doc,
                Node::place(
                    pncad::document::BodyRead::plain(pncad::document::Operand::from(boss)),
                    pncad::document::Operand::Var(space),
                    pncad::document::stand().bundle(),
                ),
                tol,
            );
            let mut session = crate::session::DocSession::inline(doc, tol);
            session.pump();
            let mut driven = Driven::with_seams(Vec::new(), |app| app.session = session);
            driven.app.tools.close();
            driven.select(Selection::Node(profile));
            driven.settle();
            driven.click(&format!("{}…", crate::combine::DRAW_ON));
            (driven, profile, boss, world_copy, space_copy)
        }

        /// The top cap of `op`'s body as drawn on the copy `copy`.
        fn top_of(op: RecipeNodeId, copy: RecipeNodeId) -> crate::session::FaceSelection {
            crate::session::FaceSelection {
                name: pncad::prelude::StableName {
                    kind: pncad::prelude::EntityKind::Face,
                    node: op,
                    path: vec![pncad::prelude::RoleSeg::Cap(pncad::prelude::CapEnd::End)],
                },
                node: copy,
                body: 0,
            }
        }

        fn fed(
            driven: &mut Driven,
            face: crate::session::FaceSelection,
        ) -> Vec<crate::tools::ToolNotice> {
            let app = &mut driven.app;
            app.tools.feed(
                app.session.doc(),
                app.picks.index_or_why(app.fit.as_ref()),
                &[SessionOp::Select(Selection::Face(face))],
            )
        }

        /// A face of the profile's own extrude, drawn on the plate's
        /// world copy, is declined at the pick as a cycle; a face of the
        /// unrelated boss's world copy is held.
        #[test]
        fn the_pick_declines_its_own_extrudes_face_and_holds_an_unrelated_one() {
            let (mut driven, _profile, boss, world_copy, _) = draw_on_beside_a_boss();
            let own = fed(&mut driven, top_of(extrude(), placement()));
            assert!(
                matches!(
                    &own[..],
                    [crate::tools::ToolNotice::Repick(
                        crate::combine::RepickEvent::Refused(refusal),
                        _,
                    )] if matches!(**refusal, pncad::document::EditError::WouldCycle { .. })
                ),
                "the profile's own extrude's face: {own:?}"
            );
            let unrelated = fed(&mut driven, top_of(boss, world_copy));
            assert!(
                unrelated.is_empty(),
                "an unrelated face is held: {unrelated:?}"
            );
            let tool = driven
                .app
                .tools
                .repick()
                .cloned()
                .expect("the tool is open");
            assert!(
                matches!(
                    tool.held_picks(),
                    crate::combine::Repicking::Frame(Some(crate::combine::HeldFrame::Face(_)))
                ),
                "the unrelated face is the frame held"
            );
        }

        /// **A face of a body that reads the profile only through a space
        /// read by name** (the boss copied into the extrude's own space)
        /// is declined at the pick — "in the words the commit's door would
        /// give". The commit refuses that loop as `ReadsItsReader`
        /// (editor-core `draw_on_datum_doors_3`), so the pick owes the
        /// same variant.
        #[test]
        fn the_pick_declines_a_face_reading_the_profile_through_a_space_in_the_commits_words() {
            let (mut driven, _profile, boss, _, space_copy) = draw_on_beside_a_boss();
            let declined = fed(&mut driven, top_of(boss, space_copy));
            assert!(
                matches!(
                    &declined[..],
                    [crate::tools::ToolNotice::Repick(
                        crate::combine::RepickEvent::Refused(refusal),
                        _,
                    )] if matches!(**refusal, pncad::document::EditError::ReadsItsReader { .. })
                ),
                "a face reading the profile through a space read by name: {declined:?}"
            );
        }

        fn last(driven: &Driven, is: fn(&Node<ProfileProgram>) -> bool) -> RecipeNodeId {
            let doc = driven.app.session.doc();
            *doc.ids()
                .iter()
                .rfind(|&&id| doc.node(id).is_some_and(is))
                .expect("the node")
        }

        fn drawn_on(driven: &Driven, profile: RecipeNodeId) -> Option<DrawnOn> {
            match driven.app.session.doc().node(profile) {
                Some(Node::Profile(program)) => program.on.clone(),
                other => panic!("a profile: {other:?}"),
            }
        }

        /// Whether `text` holds a node tag: 12 hex digits in a run.
        fn has_tag(text: &str) -> bool {
            let chars: Vec<char> = text.chars().collect();
            chars.windows(12).any(|w| {
                w.iter()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                    && w.iter().any(|c| c.is_ascii_alphabetic())
            })
        }

        fn runs(driven: &mut Driven) -> Vec<String> {
            driven.quiet().into_iter().map(|(t, _)| t).collect()
        }

        /// the Draw on panel's lines name nodes without their tag.
        #[test]
        fn the_draw_on_panel_shows_no_tag() {
            let profile = startup_node(0);
            let mut driven = Driven::with(vec![
                SessionOp::AddRevolve {
                    profile,
                    axis_through: [
                        pncad::document::Formula::zero(pncad::document::Dimension::Length),
                        pncad::document::Formula::zero(pncad::document::Dimension::Length),
                    ],
                    axis_heading: pncad::document::Formula::turn_over(4).expect("a quarter turn"),
                    angle: crate::test_support::ang(1.0),
                },
                SessionOp::AddDatum {
                    space: VarId::WORLD,
                },
            ]);
            driven.app.tools.close();
            let datum = last(&driven, Node::is_datum);
            driven.select(Selection::Node(profile));
            driven.settle();
            let before = runs(&mut driven);
            assert!(
                before
                    .iter()
                    .any(|r| r == "drawn free, in its own coordinates"),
                "a free profile says so"
            );
            driven.click(&format!("{}…", crate::combine::DRAW_ON));
            driven.select(Selection::Node(datum));
            let painted = runs(&mut driven);
            let mut leaks = Vec::new();
            for run in &painted {
                if (run.contains("Draw on")
                    || run.contains("moves with it")
                    || run.starts_with("frame")
                    || run.contains("drawn on"))
                    && has_tag(run)
                {
                    leaks.push(run.clone());
                }
            }
            assert!(leaks.is_empty(), "tags in plain view: {leaks:?}");
        }

        /// A datum downstream of the profile (in its
        /// extrude's own space) picked in the graph is not held, and no
        /// commit is offered for it.
        #[test]
        fn a_downstream_datum_is_not_offered() {
            let profile = startup_node(0);
            let (plate_doc, _) = crate::scene::plate_with_hole(pncad::tolerance::witness())
                .expect("the plate fixture");
            let space = plate_doc.output(extrude(), 1).expect("the extrude's space");
            let mut driven = Driven::with(vec![SessionOp::AddDatum { space }]);
            driven.app.tools.close();
            let datum = last(&driven, Node::is_datum);
            driven.select(Selection::Node(profile));
            driven.settle();
            driven.click(&format!("{}…", crate::combine::DRAW_ON));
            let app = &mut driven.app;
            let declined = app.tools.feed(
                app.session.doc(),
                app.picks.index_or_why(app.fit.as_ref()),
                &[SessionOp::Select(Selection::Node(datum))],
            );
            assert!(
                matches!(
                    &declined[..],
                    [crate::tools::ToolNotice::Repick(
                        crate::combine::RepickEvent::Refused(refusal),
                        name,
                    )] if matches!(**refusal, pncad::document::EditError::ReadsItsReader { .. })
                        && name == crate::combine::DRAW_ON
                ),
                "declined as the cycle it is, under the tool's name: {declined:?}"
            );
            let tool = driven
                .app
                .tools
                .repick()
                .cloned()
                .expect("the tool is open");
            assert!(
                matches!(tool.held_picks(), crate::combine::Repicking::Frame(None))
                    && tool.op().is_err(),
                "nothing is held, so no commit is offered"
            );
        }

        /// **Through undo and redo**: Draw on a datum,
        /// Draw free, then undo both and redo both.
        #[test]
        fn draw_on_and_free_round_trip_through_undo_and_redo() {
            let profile = startup_node(0);
            let mut driven = Driven::with(vec![SessionOp::AddDatum {
                space: VarId::WORLD,
            }]);
            driven.app.tools.close();
            let datum = last(&driven, Node::is_datum);
            let start = driven.app.session.doc().clone();
            driven.select(Selection::Node(profile));
            driven.settle();
            driven.click(&format!("{}…", crate::combine::DRAW_ON));
            driven.select(Selection::Node(datum));
            driven.click(crate::combine::DRAW_ON);
            driven.settle();
            assert!(drawn_on(&driven, profile).is_some(), "drawn on the datum");
            let on = driven.app.session.doc().clone();
            driven.select(Selection::Node(profile));
            driven.settle();
            driven.click(crate::pane::properties::DRAW_FREE);
            driven.settle();
            assert_eq!(drawn_on(&driven, profile), None, "free again");
            let free = driven.app.session.doc().clone();
            assert!(
                free == start,
                "Draw free returns the document Draw on started from"
            );
            driven.perform(SessionOp::Undo);
            assert!(
                *driven.app.session.doc() == on,
                "undo returns to on the datum"
            );
            driven.perform(SessionOp::Undo);
            assert!(
                *driven.app.session.doc() == start,
                "undo returns to the start"
            );
            driven.perform(SessionOp::Redo);
            assert!(
                *driven.app.session.doc() == on,
                "redo returns to on the datum"
            );
            driven.perform(SessionOp::Redo);
            assert!(*driven.app.session.doc() == free, "redo returns to free");
        }

        /// Each face of the plate's extrude, as a pick on its drawn copy,
        /// with its carrier's kind.
        fn plate_faces(driven: &Driven) -> Vec<(crate::session::FaceSelection, String)> {
            faces_of(driven, extrude(), placement())
        }

        /// Each face `of` builds, read there, as a pick on `drawn`, with
        /// its carrier's kind.
        fn faces_of(
            driven: &Driven,
            of: RecipeNodeId,
            drawn: RecipeNodeId,
        ) -> Vec<(crate::session::FaceSelection, String)> {
            let (_, ev) = driven.app.session.landed_pair().expect("landed");
            pncad::select::all_faces(ev, of)
                .into_iter()
                .map(|name| {
                    // standing-read: admitted — a unit test's fixture (`draw_on_rows::faces_of`):
                    // names each face's carrier for its assertions, and draws nothing
                    let kind = format!("{:?}", pncad::select::face_carrier_kind(ev, of, &name));
                    (
                        crate::session::FaceSelection {
                            name,
                            node: drawn,
                            body: 0,
                        },
                        kind,
                    )
                })
                .collect()
        }

        fn new_datum_on(
            face: &crate::session::FaceSelection,
            button: &str,
        ) -> (Driven, bool, Vec<String>) {
            let mut driven = Driven::with(Vec::new());
            driven.select(Selection::Face(face.clone()));
            driven.settle();
            driven.click(crate::pane::create::ADD_FEATURE);
            driven.click(button);
            driven.settle();
            let datum = last(&driven, Node::is_datum);
            let Some(Node::Datum { constraints, .. }) = driven.app.session.doc().node(datum) else {
                panic!("a datum");
            };
            let mated = constraints.iter().any(|c| c.mate().is_some());
            let painted = runs(&mut driven);
            (driven, mated, painted)
        }

        /// New plane seats on every planar face of the plate; a curved
        /// face is not fed to the row, so the datum stands unmated.
        #[test]
        fn new_plane_on_each_face_of_the_plate() {
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            let faces = plate_faces(&driven);
            drop(driven);
            for (face, kind) in &faces {
                let (_, mated, _) = new_datum_on(face, "New plane");
                assert_eq!(
                    mated,
                    kind.contains("Plane"),
                    "New plane on {:?} ({kind}) is seated exactly where the face is flat",
                    face.name.path
                );
            }
        }

        #[test]
        fn new_plane_on_an_instances_face() {
            let tol = pncad::tolerance::witness();
            let (dir, part, _) = part_workspace("review new plane instance", tol);
            let mut driven = Driven::with(vec![
                SessionOp::NewDocument {
                    name: "review-new-plane-instance".to_owned(),
                },
                SessionOp::Save(dir.join("assembly.pncad")),
                SessionOp::AddInstance { id: part.id() },
            ]);
            driven.settle();
            driven.app.tools.close();
            let instance = the_instance(driven.app.session.committed_doc());
            let faces = faces_of(&driven, instance, instance);
            let (face, kind) = faces
                .iter()
                .find(|(_, k)| k.contains("Plane"))
                .expect("a planar face")
                .clone();
            driven.select(Selection::Face(face.clone()));
            driven.settle();
            let painted = runs(&mut driven);
            if !painted.iter().any(|r| r == "New plane") {
                driven.click(crate::pane::create::ADD_FEATURE);
            }
            driven.click("New plane");
            driven.settle();
            let datum = last(&driven, Node::is_datum);
            let Some(Node::Datum { constraints, .. }) = driven.app.session.doc().node(datum) else {
                panic!("a datum");
            };
            let mated = constraints.iter().any(|c| c.mate().is_some());
            let _ = std::fs::remove_dir_all(&dir);
            assert!(mated, "the datum is seated on the instance's face ({kind})");
        }

        /// New axis on the hole's wall is seated on its axis, and on a
        /// flat face is not fed the face.
        #[test]
        fn new_axis_on_the_hole_wall() {
            let mut driven = Driven::with(Vec::new());
            driven.settle();
            let faces = plate_faces(&driven);
            drop(driven);
            for (face, kind) in &faces {
                let (_, mated, _) = new_datum_on(face, "New axis");
                assert_eq!(
                    mated,
                    kind.contains("Cylinder"),
                    "New axis on {:?} ({kind}) is seated exactly where the face has an axis",
                    face.name.path
                );
            }
        }
    }
}

/// **A click in the viewport while the index seam is busy**, driven
/// through the whole app: the value `ViewerApp::ui` hands the viewport
/// ([`ViewerBehavior::indexing`]) is what decides which refusal the
/// click earns, and this row is where that call site is read.
#[cfg(test)]
mod index_seam_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use eframe::egui;
    use egui_tiles::Tile;

    use super::properties_pane_tests::{WINDOW, app_frame, settle};
    use super::{Pane, ViewerApp};
    use crate::evalseam::{FitDone, FitRequest, FitService};
    use crate::frame::Progress;
    use crate::pickcache::NotIndexed;
    use crate::session::DocSession;

    /// A fit seam that is always pricing and never answers: the
    /// window between a document landing and its δ being chosen, held
    /// open for as many frames as the row needs.
    struct Pricing;

    impl FitService for Pricing {
        fn submit(&mut self, _request: FitRequest) {}
        fn poll(&mut self) -> Option<FitDone> {
            None
        }
        fn busy(&self) -> bool {
            true
        }
    }

    /// **The click is told an index is coming**, over a document that
    /// has landed while its δ is still being fitted. That is the state
    /// a document opens into: `sync_scene` hands the pick cache no δ,
    /// so the cache holds no attempt and its own record reads idle, and
    /// only a viewport handed the index seam's door hears the fit.
    #[test]
    fn a_click_while_the_fit_prices_the_delta_is_told_an_index_is_coming() {
        let ctx = egui::Context::default();
        let tol = pncad::tolerance::witness();
        let mut app =
            ViewerApp::assemble_on_plate(&ctx, tol).expect("startup that needs no graphics device");
        let (document, _) = crate::scene::plate_with_hole(tol).expect("the plate fixture");
        let mut session = DocSession::inline(document, tol);
        session.pump();
        app.session = session;
        app.fit = Box::new(Pricing);
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut paint = |app: &mut ViewerApp, events: Vec<egui::Event>| {
            time += 1.0;
            app_frame(&ctx, app, &mut frame, WINDOW, Some(time), events)
                .into_iter()
                .map(|landed| landed.text)
                .collect::<Vec<_>>()
        };

        // The fit never answers, so the app rests indexing rather than
        // quiescent.
        settle(
            &mut app,
            |app| app.progress() == Some(Progress::Indexing),
            |app| paint(app, Vec::new()),
        );
        assert!(
            !app.picks.indexing() && app.picks.index().is_none(),
            "the fixture is the cache's idle record under a fit in flight"
        );
        let at = app
            .tree
            .tiles
            .iter()
            .find(|(_, tile)| matches!(tile, Tile::Pane(Pane::Viewport)))
            .and_then(|(id, _)| app.tree.tiles.rect(*id))
            .expect("the viewport is laid out")
            .center();
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        paint(&mut app, vec![egui::Event::PointerMoved(at)]);
        paint(&mut app, vec![press(true), press(false)]);
        // Two frames: the status line's scroll area is laid out on the
        // first frame it appears in and painted on the next.
        paint(&mut app, Vec::new());
        let painted = paint(&mut app, Vec::new());

        assert!(
            painted.contains(&NotIndexed::Building.to_string()),
            "the click's refusal promises the index the toolbar is spinning for: {painted:?}"
        );
        assert!(
            !painted.contains(&NotIndexed::Absent.to_string()),
            "and does not say none is being built"
        );
    }
}

/// **A failure's lead, taken**: the form it opens, and what it fills.
#[cfg(test)]
mod lead_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used, clippy::panic)]

    /// **A failure's lead opens its form, filled with what the failure
    /// determines**: an interference's pair opens the assertion tool on
    /// a `Gap` bounded from above, seated with the pair as the kernel
    /// minted it ([`crate::combine::AssertionTool::led`]); a variable to
    /// create opens the add-variable form on its name, its dimension
    /// left open. The two blocks overlap 2 mm along `x`.
    ///
    /// Red if the tool does not open, holds other seats, or the claim is
    /// another measure or relation; or if the form opens elsewhere.
    #[test]
    fn a_lead_opens_its_form_filled_with_what_the_failure_determines() {
        use crate::combine::AssertionMeasure;
        use crate::recourse::{Failure, Lead, Offer, offers};
        use crate::test_support::{CLEARANCE_SIDE as SIDE, inserted, len, placed, rectangle};
        use pncad::document::{Doc, Node, ProfileProgram};
        use pncad::geom_core::Tol;

        let tol = Tol::witness();
        let mut doc = Doc::<ProfileProgram>::empty_derived("two-blocks-overlapping", tol);
        for x in [0.0, SIDE - 0.002] {
            let (with, profile) = inserted(&doc, rectangle([x, 0.0], SIDE, SIDE), tol);
            let (with, block) = inserted(
                &with,
                Node::Extrude {
                    profile: profile.into(),
                    distance: len(0.01),
                },
                tol,
            );
            doc = placed(&with, block, tol).0;
        }
        let mut session = crate::session::DocSession::inline(doc, tol);
        session.pump();
        let current = session.current().expect("landed");
        let leads: Vec<Lead> = current
            .findings()
            .flat_map(|ran| offers(Failure::Run(ran)).drawn)
            .filter_map(|offer| match offer {
                Offer::Lead(lead) => Some(lead),
                Offer::Commit(_) | Offer::Unoffered(_) => None,
            })
            .collect();
        let [lead @ Lead::AssertGap { pair, .. }] = &leads[..] else {
            panic!("the overlap leads to its Gap: {leads:?}")
        };

        let (mut drafts, mut tools) =
            (crate::drafts::Drafts::default(), crate::tools::Tools::new());
        assert_eq!(
            drafts.take_lead(lead.clone(), &mut tools, session.committed_doc()),
            None
        );
        // The seats, read back through the tool's one commit: the pair's
        // own references, outer then inner.
        let bound = len(-0.001);
        let claim = crate::session::AssertedClaim::Value {
            measure: pncad::document::PairMeasure::Gap,
            relation: pncad::document::AssertionRelation::AtMost,
            bound: bound.clone(),
        };
        let [outer, inner] = pair.references.clone();
        assert_eq!(
            tools
                .assertion()
                .expect("the lead opens the assertion tool")
                .op(claim.clone()),
            Ok(crate::session::SessionOp::AddAssertion {
                a: crate::session::AssertedSeat::Minted(outer),
                b: crate::session::AssertedSeat::Minted(inner),
                claim,
            }),
            "the tool is seated with the pair, outer then inner"
        );
        assert_eq!(
            (
                drafts.assertion_measure,
                tools
                    .assertion()
                    .map(crate::combine::AssertionTool::relation)
            ),
            (
                AssertionMeasure::Gap,
                Some(pncad::document::AssertionRelation::AtMost)
            ),
            "a Gap bounded from above, its value the person's"
        );

        let name = pncad::document::VarName::from_static("margin");
        let news = drafts.take_heard(
            crate::recourse::Heard::CreateVariable { name: name.clone() },
            &mut tools,
            session.committed_doc(),
        );
        assert!(news.is_none(), "a variable to create opens a form, no news");
        assert!(drafts.new_variable_open, "the add-variable form opens");
        assert_eq!(
            (
                drafts.new_variable_name.as_str(),
                drafts.new_variable_dimension
            ),
            ("margin", None),
            "on the name, its dimension left open"
        );
        assert_eq!(drafts.new_variable_offer, Some(name));
    }
}
