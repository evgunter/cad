//! **The whole app, driven by label rather than by pixel**: a
//! [`ViewerApp`] in an egui context with no window and no graphics
//! device, fed pointer and key events and read back as the text it
//! painted and where.
//!
//! Module kind: **driver** — part of the app driver: it owns a
//! [`ViewerApp`] and the context its frames run in, and drives them.
//!
//! What a person does at the window is said here the way they would
//! say it: click `Extrude`, type `0.02`, press Enter. A label is found
//! in the frame that was last painted, so a control that is not on
//! screen cannot be clicked, and a click lands where the pointer would
//! have to be. Everything but pixel painting is the real app: the
//! viewport pane allocates its rect and folds the pointer into camera
//! operations and ray picks, and the paint callback it queues is run
//! only when [`Driver::picture`] is asked for a picture of the frame,
//! on a device the caller hands it.
//!
//! **Two doors are not the window's.** A file dialog blocks the frame
//! loop on a desktop chooser, so a driven app has none — its Open… and
//! Save As… buttons are disabled with the reason they give on a box
//! with no chooser — and [`Driver::open`] and [`Driver::save`] perform
//! the operations those buttons end in. And the preferences store is
//! the one [`Driver::start`] is handed, so a driven session neither
//! reads nor writes the preferences of the person running it.
//!
//! Behind the crate's `test-support` feature: `tests/` and the
//! `drive` example reach it as `viewer::app::drive`, and the app's
//! own unit tests share its frame and wait helpers.

// Panicking is a test harness's failure mechanism (workspace lint note).
#![allow(clippy::panic)]

use std::path::{Path, PathBuf};

use eframe::{egui, egui_wgpu, wgpu};
use pncad::geom_core::Tol;

use super::{StartupError, ViewerApp};
use crate::platform::ChooserBackend;
use crate::prefs::file::FileStore;
use crate::session::{DocSession, SessionOp};

/// The window a driven app is laid out in unless told otherwise — the
/// size `run` opens the real window at.
pub const WINDOW: egui::Vec2 = egui::vec2(1280.0, 800.0);

/// The clock's advance per frame, in seconds. Long enough that a
/// collapsing header's animation ends in a few frames, short enough
/// that two clicks one frame apart are still a double click.
const FRAME_SECONDS: f64 = 0.05;

/// How many frames [`settled`] paints before it calls the app stuck.
const SETTLE_FRAMES: usize = 3000;

/// **What one frame PAINTED and WHERE** — one entry per `Shape::Text`
/// the frame emitted, in paint order.
///
/// What a frame said and where it put it come off the same walk
/// because they come off the same shape, and a layout defect shows up
/// only in the second: a sentence drawn past the right edge of its
/// pane and a sentence wrapped inside it paint the same string.
#[derive(Clone, Debug)]
pub struct Landed {
    /// The galley's whole text.
    pub text: String,
    /// **Where the LAYOUT put the galley**: `pos` plus
    /// `egui::Galley::size`, so the leading space egui indents a first
    /// row by is INSIDE it. That is the box a pointer has to be in for
    /// the widget to be hit.
    pub allocated: egui::Rect,
    /// **Where the READER's eye finds the glyphs**: one rect per row of
    /// the galley, each EXCLUDING that leading space, so `left()` is
    /// the row's first glyph rather than the indent in front of it.
    pub rows: Vec<egui::Rect>,
    /// **The colour its glyphs were painted in**, when one colour
    /// painted all of them; `None` for a galley painted in more than
    /// one. Read as the painter reads it: the shape's override first,
    /// then each section's own colour, with egui's placeholder standing
    /// for the shape's fallback.
    pub ink: Option<egui::Color32>,
    /// **The clip rect it was painted under**: a row's part outside it
    /// is not on screen.
    pub clip: egui::Rect,
    /// The galley itself, for where inside it a run landed
    /// ([`Self::at`]).
    pub galley: std::sync::Arc<egui::Galley>,
}

impl Landed {
    /// The part of [`Self::allocated`] that is on screen, if any.
    #[must_use]
    pub fn visible(&self) -> Option<egui::Rect> {
        let shown = self.allocated.intersect(self.clip);
        (shown.width() > 0.0 && shown.height() > 0.0).then_some(shown)
    }

    /// **The centre of the first character of the first `run` in its
    /// text**, on screen: where a pointer clicks a run drawn inside a
    /// longer galley, such as a mention inside a sentence. `None` when
    /// the text does not hold `run`.
    #[must_use]
    pub fn at(&self, run: &str) -> Option<egui::Pos2> {
        let byte = self.text.find(run)?;
        Some(self.char_centre(self.text[..byte].chars().count()))
    }

    /// The centre of the box of the character at `index`, counted in
    /// characters from the text's start, on screen.
    #[must_use]
    pub fn char_centre(&self, index: usize) -> egui::Pos2 {
        let from = self.galley.pos_from_cursor(egui::text::CCursor::new(index));
        let to = self
            .galley
            .pos_from_cursor(egui::text::CCursor::new(index + 1));
        self.allocated.min + egui::vec2((from.min.x + to.min.x) / 2.0, from.center().y)
    }
}

/// [`Landed`] for every `Shape::Text` in a tree of shapes.
#[must_use]
pub fn landed_in(shapes: &[egui::epaint::ClippedShape]) -> Vec<Landed> {
    fn ink(text: &egui::epaint::TextShape) -> Option<egui::Color32> {
        let mut colours = text.galley.job.sections.iter().map(|section| {
            text.override_text_color.unwrap_or(
                if section.format.color == egui::Color32::PLACEHOLDER {
                    text.fallback_color
                } else {
                    section.format.color
                },
            )
        });
        let first = colours.next()?;
        colours.all(|colour| colour == first).then_some(first)
    }
    fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<Landed>) {
        match shape {
            egui::Shape::Text(text) => out.push(Landed {
                text: text.galley.text().to_owned(),
                allocated: egui::Rect::from_min_size(text.pos, text.galley.size()),
                rows: text
                    .galley
                    .rows
                    .iter()
                    .map(|row| {
                        row.rect_without_leading_space()
                            .translate(text.pos.to_vec2())
                    })
                    .collect(),
                ink: ink(text),
                clip,
                galley: std::sync::Arc::clone(&text.galley),
            }),
            egui::Shape::Vec(inner) => {
                for shape in inner {
                    walk(shape, clip, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in shapes {
        walk(&clipped.shape, clipped.clip_rect, &mut out);
    }
    out
}

/// What one frame of the real app showed: its text, the rect of the
/// viewport's paint callback when the viewport was drawn, and the
/// shapes and texture changes a picture of it is rendered from.
struct Painted {
    landed: Vec<Landed>,
    viewport: Option<egui::Rect>,
    shapes: Vec<egui::epaint::ClippedShape>,
    textures: egui::TexturesDelta,
    /// What a screen reader is told of each widget; empty until
    /// [`Driver::controls`] asks for it.
    told: Vec<(egui::accesskit::NodeId, egui::accesskit::Node)>,
}

impl Painted {
    fn nothing() -> Self {
        Self {
            landed: Vec::new(),
            viewport: None,
            shapes: Vec::new(),
            textures: egui::TexturesDelta::default(),
            told: Vec::new(),
        }
    }
}

/// **The textures every frame so far has set and not freed**, as the
/// image deltas that set them, oldest first. A picture uploads them to
/// a renderer of its own: egui sends the font atlas once, on the first
/// frame, and only its changes after that.
#[derive(Default)]
struct Textures(std::collections::HashMap<egui::TextureId, Vec<egui::epaint::ImageDelta>>);

impl Textures {
    /// Take one frame's changes in.
    fn fold(&mut self, mut delta: egui::TexturesDelta) {
        for (id, images) in std::mem::take(&mut delta.set) {
            for image in images {
                let held = self.0.entry(id).or_default();
                if image.is_whole() {
                    held.clear();
                }
                held.push(image);
            }
        }
        for id in std::mem::take(&mut delta.free) {
            self.0.remove(&id);
        }
    }
}

/// **One thing a press acts on, as the last frame drew it**
/// ([`Driver::controls`]): the frame egui takes a press in, with its
/// arrow, its box or its padding, and not its words alone.
#[derive(Clone, Debug)]
pub struct Control {
    /// What it says of itself to a screen reader; empty where it says
    /// nothing.
    pub name: String,
    /// What it is to a screen reader; `Unknown` where it does not say.
    pub role: egui::accesskit::Role,
    /// Whether it is the one chosen, where it is one of several to choose
    /// between and can be pressed.
    pub chosen: Option<bool>,
    /// Its whole frame, as it was laid out.
    pub rect: egui::Rect,
    /// The part of [`Self::rect`] that what it is drawn in shows.
    pub shown: egui::Rect,
}

/// **A picture of the window**: `size` pixels, row-major from the top
/// left, four bytes per pixel in RGBA order, gamma-encoded as the
/// window shows them.
#[derive(Clone, Debug)]
pub struct Picture {
    /// Width and height in pixels.
    pub size: [u32; 2],
    /// The pixels.
    pub rgba: Vec<u8>,
}

/// **The device the running app gets**, on whatever adapter this
/// machine has: the device descriptor is `egui_wgpu`'s own, the one
/// `NativeOptions`' default setup requests. A future, so the caller
/// brings the executor.
///
/// # Errors
///
/// [`DriveError::Picture`] when there is no adapter or it yields no
/// device. A box with no GPU can install a software one:
/// `mesa-vulkan-drivers` supplies lavapipe, which needs no display.
pub async fn picture_device() -> Result<(wgpu::Device, wgpu::Queue), DriveError> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions::default())
        .await
        .map_err(|error| {
            DriveError::Picture(format!(
                "no wgpu adapter ({error}); `mesa-vulkan-drivers` supplies a software one"
            ))
        })?;
    let egui_wgpu::WgpuSetup::CreateNew(setup) = egui_wgpu::WgpuConfiguration::default().wgpu_setup
    else {
        return Err(DriveError::Picture(
            "egui_wgpu's default setup is no longer `CreateNew`".to_owned(),
        ));
    };
    adapter
        .request_device(&(setup.device_descriptor)(&adapter))
        .await
        .map_err(|error| DriveError::Picture(format!("the adapter yields no device: {error}")))
}

/// **The close button of a window on screen**, as eframe's own loop
/// runs it: a frame is told that the window is asked to close, and the
/// window closes after it unless that frame took the close back. A
/// hidden window's is [`Driver::close_minimized`].
#[derive(Clone, Copy, Debug, Default)]
struct WindowClose {
    /// Whether the next frame is told.
    asked: bool,
    /// Whether the window has closed.
    closed: bool,
}

/// **A file on this machine, dropped on the window** as the desktop
/// hands it over.
#[derive(Debug)]
struct OnDisk(PathBuf);

impl egui::DroppedFile for OnDisk {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|error| error.to_string())
    }
}

/// The files over the window, and those let go over it that the next
/// frame is told of.
#[derive(Debug, Default)]
struct Dragged {
    held: Vec<egui::HoveredFile>,
    dropped: Vec<PathBuf>,
}

/// One frame of the real app, in a `window`-sized window, with `time`
/// and `events` as its input, `dragged` over it, and `close` asked of
/// the window.
#[allow(clippy::too_many_arguments)]
fn painted(
    ctx: &egui::Context,
    app: &mut ViewerApp,
    frame: &mut eframe::Frame,
    window: egui::Vec2,
    time: Option<f64>,
    events: Vec<egui::Event>,
    dragged: &mut Dragged,
    close: &mut WindowClose,
) -> Painted {
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, window)),
        time,
        events,
        hovered_files: dragged.held.clone(),
        dropped_files: std::mem::take(&mut dragged.dropped)
            .into_iter()
            .map(|path| -> egui::DroppedFileHandle { std::sync::Arc::new(OnDisk(path)) })
            .collect(),
        ..Default::default()
    };
    if close.asked {
        let root = input.viewports.entry(egui::ViewportId::ROOT).or_default();
        root.events.push(egui::ViewportEvent::Close);
    }
    // What eframe's own loop does before each pass.
    eframe::App::raw_input_hook(app, ctx, &mut input);
    let mut plain = PlainView::default();
    let output = ctx.run_ui(input, |ui| {
        eframe::App::logic(app, ui.ctx(), frame);
        eframe::App::ui(app, ui, frame);
        plain = PlainView::of(ui.ctx());
    });
    let told = |command: &egui::ViewportCommand| {
        let root = output.viewport_output.get(&egui::ViewportId::ROOT);
        root.is_some_and(|root| root.commands.contains(command))
    };
    close.closed |= close.asked && !told(&egui::ViewportCommand::CancelClose);
    close.asked = told(&egui::ViewportCommand::Close);
    let viewport = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Callback(callback) => Some(callback.rect),
            _ => None,
        });
    let landed = landed_in(&output.shapes);
    let mut textures = output.textures_delta;
    let spelled = tags_in_plain_view(&plain);
    if !spelled.is_empty() {
        // Emptied first: a delta dropped unapplied panics again.
        textures.clear();
        panic!("a tag painted outside any hover (GUI-DESIGN G4): {spelled:#?}");
    }
    let nodes = output.platform_output.accesskit_update;
    Painted {
        landed,
        viewport,
        shapes: output.shapes,
        textures,
        told: nodes.map_or_else(Vec::new, |update| update.nodes),
    }
}

/// **The runs a frame painted outside a hover** — a tooltip's layer is
/// where a tag belongs (GUI-DESIGN G4) — read off the frame's paint
/// lists layer by layer while the frame is still open, so a run is told
/// a hover by the layer it is painted on, never by where it lies nor by
/// its galley (egui's layout cache hands one galley to every identical
/// job, a tooltip's and a plain row's alike).
#[derive(Default)]
pub(crate) struct PlainView(Vec<String>);

impl PlainView {
    /// The text of every run `ctx` holds for the pass being drawn on a
    /// layer other than a tooltip's: read at the end of a pass, inside
    /// `run_ui`.
    pub(crate) fn of(ctx: &egui::Context) -> Self {
        fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, out)),
                _ => {}
            }
        }
        let layers: Vec<egui::LayerId> = ctx.memory(|memory| {
            memory
                .layer_ids()
                .filter(|layer| layer.order != egui::Order::Tooltip)
                .collect()
        });
        let mut runs = Vec::new();
        ctx.graphics(|graphics| {
            for layer in &layers {
                if let Some(list) = graphics.get(*layer) {
                    for clipped in list.all_entries() {
                        walk(&clipped.shape, &mut runs);
                    }
                }
            }
        });
        Self(runs)
    }
}

/// **Every painted run that spells a tag outside a hover** (GUI-DESIGN
/// G4): a node's tag (twelve hex digits, a word of their own), a
/// variable's, space's or node's id (`#<ordinal>:<hex>`, or whole
/// without its `#`), or an id's `Debug` spelling. Every run the frame
/// laid out is read, scrolled out of view or not; a run painted on a
/// tooltip's layer is a hover ([`PlainView`]). Checked on every frame the
/// harness paints, and on every headless pane frame
/// (`pane::headless`), so every driven test is a probe of it; a site
/// this check cannot yet hold is in [`KNOWN_TAG_SITES`], by the row
/// that owns it, matched by its whole text.
pub(crate) fn tags_in_plain_view(plain: &PlainView) -> Vec<String> {
    plain
        .0
        .iter()
        .filter(|run| spells_a_tag(run))
        .filter(|run| !KNOWN_TAG_SITES.iter().any(|(_, site)| *run == site))
        .cloned()
        .collect()
}

/// **The sites [`tags_in_plain_view`] does not yet hold**, each the
/// whole text of the run and the row whose work it is: a known, counted
/// exception rather than a silent one, and one exception per entry.
const KNOWN_TAG_SITES: [(&str, &str); 0] = [];

/// An id's `Debug` spelling, which is the type's name and its fields.
const DEBUG_IDS: [&str; 5] = [
    "MintId {",
    "RecipeNodeId(",
    "VarId(",
    "StepId(",
    "SectionId(",
];

/// Whether `text` holds a node's tag or a variable's id as words.
fn spells_a_tag(text: &str) -> bool {
    if DEBUG_IDS.iter().any(|debug| text.contains(debug)) {
        return true;
    }
    let bytes = text.as_bytes();
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut at = 0;
    while at < bytes.len() {
        // `<digits>:<16 hex>` standing as a word — an id shown whole
        // (`FullId`, `MintId`'s `Display`), its `#` or not.
        if bytes[at].is_ascii_digit() && (at == 0 || !word(bytes[at - 1]) || bytes[at - 1] == b'#')
        {
            let digits = bytes[at..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
            let colon = at + digits;
            let run = bytes
                .get(colon + 1..)
                .map_or(0, |rest| rest.iter().take_while(|&&b| hex(b)).count());
            if bytes.get(colon) == Some(&b':') && run == 16 {
                return true;
            }
        }
        // `#<digits>:<hex>` — a variable's or a space's id.
        if bytes[at] == b'#' {
            let digits = bytes[at + 1..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
            let colon = at + 1 + digits;
            if digits > 0
                && bytes.get(colon) == Some(&b':')
                && bytes.get(colon + 1).is_some_and(|&b| hex(b))
            {
                return true;
            }
        }
        // Twelve hex digits standing as a word — a node's tag.
        if hex(bytes[at]) && (at == 0 || !word(bytes[at - 1])) {
            let run = bytes[at..].iter().take_while(|&&b| hex(b)).count();
            let after = bytes.get(at + run).copied();
            if run == 12 && after.is_none_or(|b| !word(b)) {
                return true;
            }
            at += run.max(1);
            continue;
        }
        at += 1;
    }
    false
}

#[cfg(test)]
mod tag_tests {
    use super::spells_a_tag;

    /// **Delta-3: an id shown whole without its `#`** (`FullId`,
    /// `MintId`'s `Display`, the machine channel's spelling) is an id in
    /// words all the same. Nothing paints it at b95bf57720; the probe
    /// pins what the check is blind to.
    #[test]
    fn an_id_shown_whole_without_its_hash_is_found() {
        assert!(spells_a_tag("node 3:3fa9c1d2a0b1c3d4"));
    }

    /// An id's `Debug` spelling is an id in words too.
    #[test]
    fn an_id_debug_formatted_is_found() {
        for spelled in [
            "RecipeNodeId(MintId { ordinal: 9, digest: 4484907511938753565 })",
            "VarId(MintId { ordinal: 2, digest: 7 })",
        ] {
            assert!(spells_a_tag(spelled), "{spelled}");
        }
        assert!(!spells_a_tag("3:30 pm"), "a time is no id");
    }

    #[test]
    fn a_tag_or_an_id_in_words_is_found_and_numbers_are_not() {
        for spelled in [
            "node 000000000003 is not live",
            "Extrude 3fa9c1d2a0b1",
            "\"base\" (3fa9c1d2a0b1)",
            "target x = #16:ee5d0123",
            "the space #18:0a",
        ] {
            assert!(spells_a_tag(spelled), "{spelled}");
        }
        for plain in [
            "10 mm",
            "0.003 m",
            "member 1: Extrude",
            "1234567890123",
            "#1 of 3",
            "abcdef",
            "deadbeefcafe0",
        ] {
            assert!(!spells_a_tag(plain), "{plain}");
        }
    }
}

/// **One frame of the real app**, in a `window`-sized window, with
/// `time` and `events` as its input: every text run it painted and
/// where.
#[cfg(test)]
pub(crate) fn app_frame(
    ctx: &egui::Context,
    app: &mut ViewerApp,
    frame: &mut eframe::Frame,
    window: egui::Vec2,
    time: Option<f64>,
    events: Vec<egui::Event>,
) -> Vec<Landed> {
    let mut painted = painted(
        ctx,
        app,
        frame,
        window,
        time,
        events,
        &mut Dragged::default(),
        &mut WindowClose::default(),
    );
    // Nothing here paints, so the frame's texture delta is dropped
    // rather than uploaded; `TexturesDelta` asserts on drop until it
    // is emptied.
    painted.textures.clear();
    painted.landed
}

/// Whether the index attempt for the picture on screen is answered: an
/// index held, or its refusal. One that is neither is one `sync` has
/// not asked for yet.
pub(crate) fn index_answered(app: &ViewerApp) -> bool {
    app.picks.index().is_some() || app.picks.error().is_some()
}

/// **Nothing the toolbar's progress read names can change before the
/// next op**: every key and click that arrived is done, no wait is
/// outstanding (so the document landed and its evaluation is current), the
/// index attempt is answered, and every act a control offers has been
/// tried.
pub(crate) fn quiescent(app: &ViewerApp) -> bool {
    app.pressed.is_done()
        && app.progress().is_none()
        && index_answered(app)
        && !app.session.trying()
}

/// **[`quiescent`], and no check is still running at rest** — the
/// toolbar's checks badge says neither "pending" nor "more pending"
/// ([`crate::frame::checks_badge`]). The coincidence door runs on a
/// worker after the evaluation lands, so a driven step read only to
/// [`quiescent`] can see the findings before the door has answered.
/// A clearance requirement's certified answer is waited for too, which
/// its row reads `pending` until it lands.
/// The in-crate rows wait on [`quiescent`] alone: a row about the
/// checks waits for them itself.
fn at_rest(app: &ViewerApp) -> bool {
    quiescent(app)
        && app
            .session
            .checks()
            .is_none_or(|report| report.pending.is_empty())
        && !app.session.certifying()
}

/// **Paint until `until` holds of the app**, and answer the first
/// frame painted in that state, or `None` when [`SETTLE_FRAMES`]
/// frames go by without it.
///
/// The evaluation, the display fit and the index build run on worker
/// threads, so a fixed number of frames catches whichever phase the
/// scheduler reached. Everything `until` reads moves only inside a
/// frame (the session's and the seams' `pump`/`poll` at its top, the
/// cache's `sync`, an op's submit in the batch at its end), so a frame
/// read as settled afterwards painted that state.
fn settled<T>(
    app: &mut ViewerApp,
    until: impl Fn(&ViewerApp) -> bool,
    mut paint: impl FnMut(&mut ViewerApp) -> T,
) -> Option<T> {
    for _ in 0..SETTLE_FRAMES {
        let painted = paint(app);
        if until(app) {
            return Some(painted);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    None
}

/// Why the app has not settled, in the words a stuck run is read in.
fn unsettled(app: &ViewerApp) -> String {
    format!(
        "the app did not settle in {SETTLE_FRAMES} frames: keys done {}, progress {:?}, \
         index held {}, refusal held {}, checks pending {:?}",
        app.pressed.is_done(),
        app.progress(),
        app.picks.index().is_some(),
        app.picks.error().is_some(),
        app.session.checks().map(|report| &report.pending),
    )
}

/// [`settled`], panicking when the app does not settle.
///
/// # Panics
///
/// When [`SETTLE_FRAMES`] frames go by without `until` holding.
#[cfg(test)]
pub(crate) fn settle<T>(
    app: &mut ViewerApp,
    until: impl Fn(&ViewerApp) -> bool,
    paint: impl FnMut(&mut ViewerApp) -> T,
) -> T {
    match settled(app, &until, paint) {
        Some(painted) => painted,
        None => panic!("{}", unsettled(app)),
    }
}

/// Why a driven step could not be taken.
#[derive(Debug)]
pub enum DriveError {
    /// The app could not start.
    Startup(Box<StartupError>),
    /// The label asked for is not on screen as often as asked.
    NotOnScreen {
        /// The label.
        text: String,
        /// Which painting of it (zero-based) was asked for.
        nth: usize,
        /// How many visible paintings of it the last frame had.
        shown: usize,
        /// Visible labels that contain it, ignoring case — what the
        /// caller most likely meant.
        near: Vec<String>,
    },
    /// The label asked for is on a control that cannot be pressed.
    Disabled {
        /// The label.
        text: String,
        /// What its hover says of why, empty where it says nothing.
        why: String,
    },
    /// The viewport pane was not drawn in the last frame.
    NoViewport,
    /// The app did not settle.
    Unsettled(String),
    /// No picture could be rendered: no device, or its readback failed.
    Picture(String),
}

impl DriveError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<pncad::geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Startup(error) => write!(
                f,
                "the app could not start: {}",
                pncad::geom_brep::recourse::read_at(error.as_ref(), at)
            ),
            Self::NotOnScreen {
                text,
                nth,
                shown,
                near,
            } => {
                write!(f, "`{text}` #{nth} is not on screen ({shown} visible)")?;
                if !near.is_empty() {
                    write!(f, "; near: {}", near.join(" | "))?;
                }
                Ok(())
            }
            Self::Disabled { text, why } => {
                write!(f, "`{text}` is disabled")?;
                if !why.is_empty() {
                    write!(f, ": {why}")?;
                }
                Ok(())
            }
            Self::NoViewport => write!(f, "the viewport was not drawn in the last frame"),
            Self::Unsettled(why) | Self::Picture(why) => f.write_str(why),
        }
    }
}

pncad::geom_brep::ended_by_write!(DriveError);

impl std::error::Error for DriveError {}

/// **The real app in a context with no window**, and the pointer,
/// clock and last frame a person at it would have.
pub struct Driver {
    ctx: egui::Context,
    app: ViewerApp,
    frame: eframe::Frame,
    window: egui::Vec2,
    time: f64,
    pointer: egui::Pos2,
    last: Painted,
    textures: Textures,
    dragged: Dragged,
    close: WindowClose,
}

impl Driver {
    /// The startup document at `tol` — empty and untitled, as the
    /// viewer opens — settled, in a [`WINDOW`]-sized window, with
    /// preferences read from and written to `prefs` (a path that does
    /// not exist yet reads as no preferences).
    ///
    /// # Errors
    ///
    /// [`DriveError::Startup`] when the app could not start, and
    /// [`DriveError::Unsettled`] when its startup evaluation did not
    /// land.
    pub fn start(prefs: PathBuf, tol: Tol) -> Result<Self, DriveError> {
        Self::start_on(prefs, tol, None)
    }

    /// [`Self::start`], starting on `document` instead where one is
    /// given: a fixture a driven row begins from, under a fresh id as
    /// the startup document's.
    ///
    /// # Errors
    ///
    /// As [`Self::start`].
    pub fn start_on(
        prefs: PathBuf,
        tol: Tol,
        document: Option<pncad::document::Doc<pncad::document::ProfileProgram>>,
    ) -> Result<Self, DriveError> {
        let ctx = egui::Context::default();
        let mut app = ViewerApp::assemble_with(&ctx, tol, FileStore::at(prefs), document)
            .map_err(|error| DriveError::Startup(Box::new(error)))?;
        app.chooser = ChooserBackend::ZenityPresent;
        app.dialog_answers = Some(std::collections::VecDeque::new());
        let mut driver = Self {
            ctx,
            app,
            frame: eframe::Frame::_new_kittest(),
            window: WINDOW,
            time: 0.0,
            pointer: egui::Pos2::ZERO,
            last: Painted::nothing(),
            textures: Textures::default(),
            dragged: Dragged::default(),
            close: WindowClose::default(),
        };
        driver.settle()?;
        Ok(driver)
    }

    /// **The app as a browser build runs it, from the next frame on**:
    /// its files go through the page answered here
    /// ([`crate::page::RecordedPage`]) rather than through a dialog.
    pub fn in_page(&mut self) -> crate::page::RecordedPage {
        let page = crate::page::RecordedPage::default();
        self.app.go_through(Some(Box::new(page.clone())));
        page
    }

    /// **The app on a Mac, from the next frame on**, as far as egui asks.
    pub fn on_a_mac(&mut self) {
        self.ctx.set_os(egui::os::OperatingSystem::Mac);
    }

    /// **The app on a machine that can show no file dialog, from the
    /// next frame on.**
    pub fn without_dialogs(&mut self) {
        self.app.chooser = ChooserBackend::Absent;
    }

    /// **The window closed from outside while it is minimized**, as a
    /// taskbar's Close does: eframe runs [`eframe::App::logic`] and draws
    /// nothing, and the window closes unless that took the close back.
    /// Answers whether the app asked for the window up again, whose
    /// frames then follow; settled where it did.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn close_minimized(&mut self) -> Result<bool, DriveError> {
        let mut input = egui::RawInput::default();
        let root = input.viewports.entry(egui::ViewportId::ROOT).or_default();
        root.minimized = Some(true);
        root.events.push(egui::ViewportEvent::Close);
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut input);
        let output = self.ctx.run_logic(&input, |ctx| {
            eframe::App::logic(&mut self.app, ctx, &mut self.frame);
        });
        let told = |command: &egui::ViewportCommand| {
            let root = output.viewport_commands.get(&egui::ViewportId::ROOT);
            root.is_some_and(|commands| commands.contains(command))
        };
        self.close.closed |= !told(&egui::ViewportCommand::CancelClose);
        let up = told(&egui::ViewportCommand::Minimized(false));
        if up {
            self.settle()?;
        }
        Ok(up)
    }

    /// **Press the window's close button**, then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn close_window(&mut self) -> Result<(), DriveError> {
        self.close.asked = true;
        self.settle()
    }

    /// **The window's close button pressed in the next frame driven**,
    /// with whatever input that frame takes: a long frame gathers a
    /// click and the close after it into one.
    pub fn close_with_the_next_frame(&mut self) {
        self.close.asked = true;
    }

    /// Whether the window has closed.
    #[must_use]
    pub fn closed(&self) -> bool {
        self.close.closed
    }

    /// **Hold `files` over the window**, as a drag from another program
    /// does, each with its path where the system tells it (a browser
    /// tells none), then settle. An empty list takes them away again.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn hold_files(&mut self, files: &[Option<&Path>]) -> Result<(), DriveError> {
        self.dragged.held = files
            .iter()
            .map(|path| egui::HoveredFile {
                path: path.map(Path::to_path_buf),
                ..Default::default()
            })
            .collect();
        self.settle()
    }

    /// **Let `files` go over the window**, then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn drop_files(&mut self, files: &[&Path]) -> Result<(), DriveError> {
        self.dragged.held.clear();
        self.dragged.dropped = files.iter().map(|path| path.to_path_buf()).collect();
        self.settle()
    }

    /// **Press Open… and choose `path` in its dialog**, which is the
    /// system's and not on this screen, then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::NotOnScreen`], [`DriveError::Unsettled`].
    pub fn choose_to_open(&mut self, path: PathBuf) -> Result<(), DriveError> {
        self.app.dialog_answers = Some([path].into());
        self.click(super::Control::Open.label(), 0)?;
        self.settle()
    }

    /// The session the app holds, to read state the screen does not
    /// show.
    #[must_use]
    pub fn session(&self) -> &DocSession {
        &self.app.session
    }

    /// The picture the app holds, drawn or not.
    #[must_use]
    pub fn scene(&self) -> &crate::scene::SceneMesh {
        &self.app.scene
    }

    /// The pick index the app holds, if one is built for the landed run.
    #[must_use]
    pub fn index(&self) -> Option<&crate::pickindex::PickIndex> {
        self.app.picks.index()
    }

    /// The pick-index seam's badge, as the toolbar draws it.
    #[must_use]
    pub fn index_badge(&self) -> Option<crate::frame::Badge> {
        crate::frame::index_badge(
            self.app.picks.error(),
            self.app.picks.index(),
            self.app.session.landed_pair(),
        )
    }

    /// Everything the last frame painted.
    #[must_use]
    pub fn screen(&self) -> &[Landed] {
        &self.last.landed
    }

    /// **Everything a press or a drag acts on**, in every layer, as one
    /// more frame draws it: what egui itself would press there, so a
    /// control is here for being drawn, and none has to be listed.
    pub fn controls(&mut self) -> Vec<Control> {
        self.ctx.enable_accesskit();
        self.step(Vec::new());
        let window = egui::Rect::from_min_size(egui::Pos2::ZERO, self.window);
        let told: std::collections::HashMap<_, _> = (self.last.told.iter())
            .map(|(id, node)| (*id, node))
            .collect();
        self.ctx.viewport(|viewport| {
            // The pass that painted the frame, as `widgets::under` reads it.
            let drawn = &viewport.prev_pass.widgets;
            (drawn.layers().flat_map(|(_, widgets)| widgets))
                .filter(|widget| widget.sense.interactive())
                .map(|widget| {
                    let node = told.get(&widget.id.accesskit_id());
                    let words = node.and_then(|node| node.label().or_else(|| node.value()));
                    let toggled = node.and_then(|node| node.toggled());
                    Control {
                        chosen: toggled
                            .filter(|_| widget.enabled)
                            .map(|now| now == egui::accesskit::Toggled::True),
                        name: words.unwrap_or_default().to_owned(),
                        role: node.map_or(egui::accesskit::Role::Unknown, |node| node.role()),
                        rect: widget.rect,
                        shown: widget.interact_rect.intersect(window),
                    }
                })
                .collect()
        })
    }

    /// Where the viewport pane was drawn in the last frame.
    #[must_use]
    pub fn viewport(&self) -> Option<egui::Rect> {
        self.last.viewport
    }

    /// The window the app is laid out in.
    #[must_use]
    pub fn window(&self) -> egui::Vec2 {
        self.window
    }

    /// Lay the app out in a `size` window from the next frame on.
    pub fn resize(&mut self, size: egui::Vec2) {
        self.window = size;
    }

    /// **One frame** with `events` delivered; the clock advances by
    /// one frame first.
    pub fn step(&mut self, events: Vec<egui::Event>) {
        self.time += FRAME_SECONDS;
        let mut last = painted(
            &self.ctx,
            &mut self.app,
            &mut self.frame,
            self.window,
            Some(self.time),
            events,
            &mut self.dragged,
            &mut self.close,
        );
        self.textures.fold(std::mem::take(&mut last.textures));
        self.last = last;
    }

    /// **A picture of the window as the last frame painted it** —
    /// the chrome and the viewport both, rendered offscreen on `device`
    /// the way the window's painter renders a frame: egui's renderer
    /// over the frame's own shapes, with the viewport's paint callback
    /// run through the app's [`crate::gpu::ViewportRenderer`] at the
    /// app's depth format. [`picture_device`] opens a device to hand
    /// it.
    ///
    /// The frame's paint callback is run as the window runs it, its
    /// GPU id query included, so the frame after a picture reads that
    /// query's answer as the window's next frame would.
    ///
    /// # Errors
    ///
    /// [`DriveError::Picture`] when the window has no pixels or the
    /// readback fails.
    pub fn picture(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Picture, DriveError> {
        use crate::gpu::{COPY_ROW_ALIGNMENT, DEPTH_FORMAT, ViewportRenderer};
        const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
        let pixels_per_point = self.ctx.pixels_per_point();
        let pixels = |points: f32| {
            let pixels = (points * pixels_per_point).round();
            (1.0..=16384.0)
                .contains(&pixels)
                .then(|| u32::try_from(pixels as i64).ok())
                .flatten()
                .ok_or_else(|| {
                    DriveError::Picture(format!("a window side of {points} points has no pixels"))
                })
        };
        let size = [pixels(self.window.x)?, pixels(self.window.y)?];
        let mut renderer = egui_wgpu::Renderer::new(
            device,
            FORMAT,
            egui_wgpu::RendererOptions {
                depth_stencil_format: Some(DEPTH_FORMAT),
                ..egui_wgpu::RendererOptions::PREDICTABLE
            },
        );
        renderer
            .callback_resources
            .insert(ViewportRenderer::new(device, FORMAT));
        for (id, images) in &self.textures.0 {
            for image in images {
                renderer.update_texture(device, queue, *id, image);
            }
        }
        let primitives = self
            .ctx
            .tessellate(self.last.shapes.clone(), pixels_per_point);
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point,
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("drive picture"),
        });
        let prepared = renderer.update_buffers(device, queue, &mut encoder, &primitives, &screen);
        let extent = wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        };
        let target = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("drive picture"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let colour = target(
            FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let depth = target(DEPTH_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT);
        {
            let colour_view = colour.create_view(&wgpu::TextureViewDescriptor::default());
            let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
            // Cleared as the window's painter clears: depth to 1.0,
            // colour to black under the panels that cover it.
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("drive picture"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &colour_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            renderer.render(&mut pass.forget_lifetime(), &primitives, &screen);
        }
        let row = u64::from(size[0]) * 4;
        let padded = row.div_ceil(COPY_ROW_ALIGNMENT) * COPY_ROW_ALIGNMENT;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("drive picture"),
            size: padded * u64::from(size[1]),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let fault = |what: &str, error: &dyn std::fmt::Display| {
            DriveError::Picture(format!("the picture's {what} failed: {error}"))
        };
        let padded_u32 = u32::try_from(padded).map_err(|error| fault("row size", &error))?;
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &colour,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_u32),
                    rows_per_image: Some(size[1]),
                },
            },
            extent,
        );
        queue.submit(
            prepared
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
        let (sent, mapped) = std::sync::mpsc::channel();
        readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                // The receiver is held below until this has answered.
                let _ = sent.send(result);
            });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|error| fault("poll", &error))?;
        mapped
            .recv()
            .map_err(|error| fault("map", &error))?
            .map_err(|error| fault("map", &error))?;
        let view = readback
            .slice(..)
            .get_mapped_range()
            .map_err(|error| fault("mapped range", &error))?;
        let row = usize::try_from(row).map_err(|error| fault("row size", &error))?;
        let padded = usize::try_from(padded).map_err(|error| fault("row size", &error))?;
        let rgba = view
            .chunks_exact(padded)
            .flat_map(|line| &line[..row])
            .copied()
            .collect();
        Ok(Picture { size, rgba })
    }

    /// **Frames until the app is at rest** (quiescent, and no check
    /// still running), then two quiet ones: one for what landed in the
    /// last to be laid out, one for a layout that sized itself on its
    /// first appearance.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`] when it does not settle.
    pub fn settle(&mut self) -> Result<(), DriveError> {
        let Self {
            ctx,
            app,
            frame,
            window,
            time,
            textures,
            dragged,
            close,
            ..
        } = self;
        let last = settled(app, at_rest, |app| {
            *time += FRAME_SECONDS;
            let mut painted = painted(
                ctx,
                app,
                frame,
                *window,
                Some(*time),
                Vec::new(),
                dragged,
                close,
            );
            textures.fold(std::mem::take(&mut painted.textures));
            painted
        })
        .ok_or_else(|| DriveError::Unsettled(unsettled(&self.app)))?;
        self.last = last;
        self.step(Vec::new());
        self.step(Vec::new());
        Ok(())
    }

    /// Where the `nth` (zero-based) visible painting of exactly `text`
    /// is: the centre of its on-screen part.
    ///
    /// # Errors
    ///
    /// [`DriveError::NotOnScreen`] when it is painted visibly fewer
    /// than `nth + 1` times.
    pub fn find(&self, text: &str, nth: usize) -> Result<egui::Pos2, DriveError> {
        let shown: Vec<egui::Rect> = self
            .last
            .landed
            .iter()
            .filter(|landed| landed.text == text)
            .filter_map(Landed::visible)
            .collect();
        shown.get(nth).map(egui::Rect::center).ok_or_else(|| {
            let lower = text.to_lowercase();
            let mut near: Vec<String> = self
                .last
                .landed
                .iter()
                .filter(|landed| landed.visible().is_some())
                .map(|landed| landed.text.clone())
                .filter(|painted| painted.to_lowercase().contains(&lower))
                .collect();
            near.dedup();
            near.truncate(8);
            DriveError::NotOnScreen {
                text: text.to_owned(),
                nth,
                shown: shown.len(),
                near,
            }
        })
    }

    /// **What the keyboard is on**: the text painted in the focused
    /// widget, empty for one that paints none, or `None` with nothing
    /// focused.
    #[must_use]
    pub fn focused(&self) -> Option<String> {
        let id = self.ctx.memory(egui::Memory::focused)?;
        let held = self.ctx.read_response(id).map(|widget| widget.rect);
        let painted = held.and_then(|rect| {
            (self.last.landed.iter())
                .find(|landed| rect.contains(landed.allocated.center()))
                .map(|landed| landed.text.clone())
        });
        Some(painted.unwrap_or_default())
    }

    /// Whether `text` is painted visibly at all in the last frame.
    #[must_use]
    pub fn shows(&self, text: &str) -> bool {
        self.find(text, 0).is_ok()
    }

    /// The point `(fx, fy)` of the viewport, as fractions of its width
    /// and height from its top-left corner.
    ///
    /// # Errors
    ///
    /// [`DriveError::NoViewport`] when the viewport was not drawn.
    pub fn in_viewport(&self, fx: f32, fy: f32) -> Result<egui::Pos2, DriveError> {
        let rect = self.last.viewport.ok_or(DriveError::NoViewport)?;
        Ok(rect.lerp_inside(egui::vec2(fx, fy)))
    }

    /// The window position a point of the world is drawn at.
    ///
    /// # Errors
    ///
    /// [`DriveError::NoViewport`] when the viewport was not drawn, or the
    /// point is not in the view.
    pub fn at_point(&self, point: pncad::geom_core::Point3<f64>) -> Result<egui::Pos2, DriveError> {
        let rect = self.last.viewport.ok_or(DriveError::NoViewport)?;
        let viewport = crate::input::ViewportSize {
            width_px: f64::from(rect.width()),
            height_px: f64::from(rect.height()),
        };
        (viewport.aspect())
            .and_then(|aspect| self.app.camera.project(point, aspect).ok().flatten())
            .and_then(|ndc| viewport.cursor_of([ndc[0], ndc[1]]))
            .map(|[x, y]| rect.min + egui::vec2(x as f32, y as f32))
            .ok_or(DriveError::NoViewport)
    }

    /// Move the pointer to `at`, in one frame.
    pub fn move_to(&mut self, at: egui::Pos2) {
        self.pointer = at;
        self.step(vec![egui::Event::PointerMoved(at)]);
    }

    /// **Click `button` at `at`** with `modifiers` held, `count` times
    /// in one frame (two is a double click), then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`] when what the click started does not
    /// settle.
    pub fn click_at(
        &mut self,
        at: egui::Pos2,
        button: egui::PointerButton,
        modifiers: egui::Modifiers,
        count: usize,
    ) -> Result<(), DriveError> {
        self.move_to(at);
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers,
        };
        let mut events = Vec::new();
        for _ in 0..count {
            events.push(press(true));
            events.push(press(false));
        }
        self.step(events);
        self.settle()
    }

    /// **Whether what is under `at` is disabled**, as egui answers it: the
    /// smallest widget there, in the layer a press there reaches.
    #[must_use]
    pub fn disabled_at(&self, at: egui::Pos2) -> bool {
        crate::widgets::under(&self.ctx, at).is_some_and(|widget| !widget.enabled)
    }

    /// **`text`, painted at `at`, can be pressed**.
    ///
    /// # Errors
    ///
    /// [`DriveError::Disabled`] where it cannot, with what the pointer
    /// rested on it is told.
    pub fn pressable(&mut self, text: &str, at: egui::Pos2) -> Result<(), DriveError> {
        if !self.disabled_at(at) {
            return Ok(());
        }
        // What the hover covers is painted under it still, as it was.
        let under: Vec<(String, egui::Rect)> = (self.last.landed.iter())
            .map(|landed| (landed.text.clone(), landed.allocated))
            .collect();
        self.rest_at(at);
        let tips: Vec<egui::Rect> = self.ctx.memory(|memory| {
            (memory.areas().visible_layer_ids().into_iter())
                .filter(|layer| layer.order == egui::Order::Tooltip)
                .filter_map(|layer| memory.area_rect(layer.id))
                .collect()
        });
        let why: Vec<&str> = (self.last.landed.iter())
            .filter(|landed| {
                (landed.visible())
                    .is_some_and(|seen| tips.iter().any(|tip| tip.contains(seen.center())))
                    && !(under.iter())
                        .any(|(text, rect)| *text == landed.text && *rect == landed.allocated)
            })
            .map(|landed| landed.text.as_str())
            .collect();
        Err(DriveError::Disabled {
            text: text.to_owned(),
            why: why.join(" "),
        })
    }

    /// **Click the `nth` visible painting of `text`** with the primary
    /// button, then settle.
    ///
    /// # Errors
    ///
    /// [`Self::find`]'s, [`Self::pressable`]'s, and [`Self::click_at`]'s.
    pub fn click(&mut self, text: &str, nth: usize) -> Result<(), DriveError> {
        let at = self.find(text, nth)?;
        self.pressable(text, at)?;
        self.click_at(
            at,
            egui::PointerButton::Primary,
            egui::Modifiers::default(),
            1,
        )
    }

    /// **Rest the pointer on the `nth` visible painting of `text`**
    /// until well past the tooltip delay.
    ///
    /// # Errors
    ///
    /// [`Self::find`]'s.
    pub fn hover(&mut self, text: &str, nth: usize) -> Result<(), DriveError> {
        let at = self.find(text, nth)?;
        self.rest_at(at);
        Ok(())
    }

    /// Rest the pointer at `at` until well past the tooltip delay; a
    /// tooltip's area spends the first frame it appears sizing itself,
    /// invisible.
    pub fn rest_at(&mut self, at: egui::Pos2) {
        self.move_to(at);
        let delay = f64::from(self.ctx.global_style().interaction.tooltip_delay);
        let frames = (2.0 * delay / FRAME_SECONDS).ceil() as usize + 3;
        for _ in 0..frames {
            self.step(Vec::new());
        }
    }

    /// **Drag `button` from `from` to `to`** in `steps` moves with
    /// `modifiers` held, then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`] when what the drag started does not
    /// settle.
    pub fn drag(
        &mut self,
        from: egui::Pos2,
        to: egui::Pos2,
        button: egui::PointerButton,
        modifiers: egui::Modifiers,
        steps: usize,
    ) -> Result<(), DriveError> {
        self.move_to(from);
        self.step(vec![egui::Event::PointerButton {
            pos: from,
            button,
            pressed: true,
            modifiers,
        }]);
        let steps = steps.max(1);
        for step in 1..=steps {
            let at = from.lerp(to, step as f32 / steps as f32);
            self.pointer = at;
            self.step(vec![egui::Event::PointerMoved(at)]);
        }
        self.step(vec![egui::Event::PointerButton {
            pos: to,
            button,
            pressed: false,
            modifiers,
        }]);
        self.settle()
    }

    /// **Turn the wheel at `at`** by `delta` points, then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn scroll(&mut self, at: egui::Pos2, delta: egui::Vec2) -> Result<(), DriveError> {
        self.move_to(at);
        self.step(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta,
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::default(),
        }]);
        self.settle()
    }

    /// **Type `text`** into whatever has keyboard focus, then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn type_text(&mut self, text: &str) -> Result<(), DriveError> {
        self.step(vec![egui::Event::Text(text.to_owned())]);
        self.settle()
    }

    /// **Press and release `key`** with `modifiers` held, then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn key(&mut self, key: egui::Key, modifiers: egui::Modifiers) -> Result<(), DriveError> {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        self.step(vec![egui::Event::ModifiersChanged(modifiers), event(true)]);
        self.step(vec![
            event(false),
            egui::Event::ModifiersChanged(egui::Modifiers::default()),
        ]);
        self.settle()
    }

    /// **Open the document at `path`**: what Open… ends in once its
    /// dialog has answered.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn open(&mut self, path: &Path) -> Result<(), DriveError> {
        self.app
            .perform_batch(vec![SessionOp::Open(path.to_path_buf())]);
        self.settle()
    }

    /// **Select `node`**, as a press on its box does wherever the graph
    /// has scrolled to, then settle.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn select(&mut self, node: pncad::document::RecipeNodeId) -> Result<(), DriveError> {
        let picked = crate::session::Selection::Node(node);
        self.app.perform_batch(vec![SessionOp::Select(picked)]);
        self.settle()
    }

    /// **Save the document at `path`**: what Save As… ends in once its
    /// dialog has answered.
    ///
    /// # Errors
    ///
    /// [`DriveError::Unsettled`].
    pub fn save(&mut self, path: &Path) -> Result<(), DriveError> {
        self.app
            .perform_batch(vec![SessionOp::Save(path.to_path_buf())]);
        self.settle()
    }

    /// **The last frame as text**, one visible painting per line in
    /// reading order — top to bottom, then left to right — each as
    /// `x,y wxh text`, with a galley's newlines shown as `⏎` and
    /// ` [disabled]` after what is on a control that cannot be pressed
    /// ([`Self::disabled_at`]).
    #[must_use]
    pub fn dump(&self) -> String {
        let mut shown: Vec<(egui::Rect, &str)> = self
            .last
            .landed
            .iter()
            .filter_map(|landed| Some((landed.visible()?, landed.text.as_str())))
            .filter(|(_, text)| !text.trim().is_empty())
            .collect();
        shown.sort_by(|(a, _), (b, _)| {
            (a.min.y.round(), a.min.x.round())
                .partial_cmp(&(b.min.y.round(), b.min.x.round()))
                .unwrap_or(core::cmp::Ordering::Equal)
        });
        let mut out = String::new();
        if let Some(rect) = self.last.viewport {
            out.push_str(&format!(
                "[viewport {:.0},{:.0} {:.0}x{:.0}]\n",
                rect.min.x,
                rect.min.y,
                rect.width(),
                rect.height()
            ));
        }
        for (rect, text) in shown {
            out.push_str(&format!(
                "{:.0},{:.0} {:.0}x{:.0} {}{}\n",
                rect.min.x,
                rect.min.y,
                rect.width(),
                rect.height(),
                text.replace('\n', "⏎"),
                self.disabled_mark(rect)
            ));
        }
        out
    }

    /// **Every painting of the last frame**, clipped or not, in paint
    /// order, each as `x,y wxh [clip x,y wxh] text` with `hidden` on
    /// one whose part on screen is empty — for a control that was laid
    /// out where no one can see it — and [`Self::dump`]'s ` [disabled]`.
    #[must_use]
    pub fn dump_all(&self) -> String {
        let rect_of = |rect: egui::Rect| {
            format!(
                "{:.0},{:.0} {:.0}x{:.0}",
                rect.min.x,
                rect.min.y,
                rect.width(),
                rect.height()
            )
        };
        let mut out = String::new();
        for landed in &self.last.landed {
            if landed.text.trim().is_empty() {
                continue;
            }
            out.push_str(&format!(
                "{} [clip {}]{} {}{}\n",
                rect_of(landed.allocated),
                rect_of(landed.clip),
                if landed.visible().is_some() {
                    ""
                } else {
                    " hidden"
                },
                landed.text.replace('\n', "⏎"),
                landed.visible().map_or("", |seen| self.disabled_mark(seen))
            ));
        }
        out
    }

    /// What a dump says after a text painted at `rect`.
    fn disabled_mark(&self, rect: egui::Rect) -> &'static str {
        if self.disabled_at(rect.center()) {
            " [disabled]"
        } else {
            ""
        }
    }

    /// The pointer's last position.
    #[must_use]
    pub fn pointer(&self) -> egui::Pos2 {
        self.pointer
    }
}

#[cfg(test)]
mod drive_review_unclosed {
    //! **Reviewer's rows, in the running app**: outlines grown a row at a
    //! time, every leg drawn clicked, and what a dead end and a failed
    //! profile show.
    #![allow(
        clippy::expect_used,
        clippy::panic,
        clippy::print_stderr,
        clippy::unwrap_used
    )]

    use core::f64::consts::{FRAC_PI_2, PI};

    use eframe::egui;
    use pncad::geom_core::{ArcSweep, Notation, Point2, Tol};
    use pncad::profile::{ArcData, ArcSide, SketchPlane, Step, Target};

    use super::Driver;
    use crate::drafts::RowEdit;
    use crate::session::SessionOp;

    fn at(x: f64, y: f64) -> Step<f64> {
        Step::At(Point2::new(x, y))
    }
    fn to(x: f64, y: f64) -> Step<f64> {
        Step::LineTo(Target::Point(Point2::new(x, y)))
    }
    fn fillet(radius: f64) -> Step<f64> {
        Step::Fillet { radius }
    }

    /// The app on a document holding one profile of `steps`, selected.
    fn started(steps: &[Step<f64>]) -> Driver {
        static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let prefs = std::env::temp_dir().join(format!(
            "review-9791-{}-{}",
            std::process::id(),
            RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let mut driver = Driver::start(prefs, Tol::witness()).expect("starts");
        let program =
            crate::sketch::path_program(steps, Notation::CANONICAL, &|_, _| None).expect("lowers");
        driver.app.perform_batch(vec![SessionOp::AddProfile {
            loops: vec![program],
        }]);
        driver.settle().expect("settles");
        driver
    }

    fn edit(driver: &mut Driver, row: RowEdit) {
        driver
            .app
            .drafts
            .profile_edit
            .as_mut()
            .expect("editing")
            .edit_row(0, row, Notation::CANONICAL)
            .expect("written");
        driver.move_to(egui::pos2(1590.0, 990.0));
        driver.settle().expect("settles");
    }

    fn window_pos(driver: &Driver, [x, y]: [f64; 2]) -> egui::Pos2 {
        let rect = driver.viewport().expect("a viewport");
        let viewport = crate::input::ViewportSize {
            width_px: f64::from(rect.width()),
            height_px: f64::from(rect.height()),
        };
        let ndc = driver
            .app
            .camera
            .project(
                pncad::geom_core::Point3::new(x, y, 0.0),
                viewport.aspect().unwrap(),
            )
            .unwrap()
            .expect("in view");
        let pixel = viewport.cursor_of([ndc[0], ndc[1]]).expect("in view");
        egui::pos2(rect.min.x + pixel[0] as f32, rect.min.y + pixel[1] as f32)
    }

    /// The profile editor's sentences on screen.
    fn said(driver: &Driver) -> Vec<String> {
        driver
            .screen()
            .iter()
            .filter(|l| l.visible().is_some())
            .map(|l| l.text.clone())
            .filter(|t| {
                [
                    "not closed",
                    "drawn",
                    "refuse",
                    "cusp",
                    "fillet,",
                    "fit",
                    "corner",
                    "step ",
                ]
                .iter()
                .any(|w| t.contains(w))
            })
            .collect()
    }

    /// The point halfway along a polyline by length.
    fn middle(points: &[[f64; 2]]) -> [f64; 2] {
        let len = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let half = points.windows(2).map(len).sum::<f64>() / 2.0;
        let mut run = 0.0;
        for w in points.windows(2) {
            let l = len(w);
            if run + l >= half && l > 0.0 {
                let t = (half - run) / l;
                return [
                    w[0][0] + t * (w[1][0] - w[0][0]),
                    w[0][1] + t * (w[1][1] - w[0][1]),
                ];
            }
            run += l;
        }
        points[0]
    }

    fn outlines() -> Vec<(&'static str, Vec<Step<f64>>)> {
        vec![
            (
                "fused",
                vec![
                    Step::ArcFillet {
                        spec: ArcData::Center {
                            c: Point2::new(0.0, 0.02),
                            winding: ArcSweep::Ccw,
                            target: Target::Point(Point2::new(0.0, 0.0)),
                        },
                        radius: 0.004,
                    },
                    at(0.0, 0.03),
                    Step::Angle(PI),
                    fillet(0.004),
                    at(-0.03, 0.02),
                    Step::Angle(-FRAC_PI_2),
                    fillet(0.004),
                    at(-0.02, -0.01),
                    Step::Angle(0.0),
                    Step::Line(0.01),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "arc_between",
                vec![
                    at(0.0, 0.0),
                    Step::Angle(0.0),
                    Step::FilletArc {
                        radius: 0.002,
                        spec: ArcData::Center {
                            c: Point2::new(0.02, 0.01),
                            winding: ArcSweep::Ccw,
                            target: Target::Point(Point2::new(0.04, 0.01)),
                        },
                    },
                    Step::ArcFillet {
                        spec: ArcData::Radius {
                            r: 0.02,
                            side: ArcSide::Left,
                        },
                        radius: 0.002,
                    },
                    at(0.01, 0.02),
                    Step::Angle(PI),
                    fillet(0.002),
                    at(-0.01, 0.01),
                    Step::Angle(-FRAC_PI_2),
                    fillet(0.002),
                    Step::CloseTo,
                ],
            ),
            (
                "mid_fused",
                vec![
                    at(0.0, 0.0),
                    to(0.04, 0.0),
                    Step::Tangent,
                    Step::ArcFillet {
                        spec: ArcData::Sweep {
                            r: 0.015,
                            side: ArcSide::Left,
                            angle: FRAC_PI_2,
                        },
                        radius: 0.004,
                    },
                    at(0.03, 0.025),
                    Step::Angle(PI),
                    fillet(0.004),
                    at(-0.005, 0.012),
                    Step::Angle(-FRAC_PI_2),
                    Step::Line(0.004),
                    Step::LineTo(Target::Start),
                ],
            ),
        ]
    }

    /// **Every leg drawn while an outline grows opens the row that wrote
    /// it**: the middle of each leg is clicked after each row is added.
    #[test]
    fn review_every_leg_of_a_growing_outline_opens_its_row() {
        let tol = Tol::witness();
        let (mut bad, mut clicked) = (Vec::new(), 0);
        for (name, steps) in outlines() {
            let mut driver = started(&steps);
            edit(&mut driver, RowEdit::Clear);
            for (row, &step) in steps.iter().enumerate() {
                edit(&mut driver, RowEdit::Insert { at: row, step });
                let written = vec![steps[..=row].to_vec()];
                let preview = crate::sketch::preview(SketchPlane::xy(), &written, tol, 1.0e-6);
                eprintln!(
                    "{name} row {row} {:?}: {:?} | {:?}",
                    step.verb(),
                    crate::sketch::leg_steps(&written, tol)[0],
                    said(&driver)
                );
                if row + 1 == steps.len() {
                    assert!(
                        preview.as_ref().is_ok_and(|p| p.hold().is_none()),
                        "{name} finishes: {preview:?}"
                    );
                }
                let Ok(preview) = preview else { continue };
                let owners = crate::sketch::leg_steps(&written, tol)[0]
                    .clone()
                    .expect("mapped");
                for (leg, &owner) in owners.iter().enumerate() {
                    let mid = middle(&crate::sketch::leg_points(&preview.loops[0], leg));
                    driver.app.drafts.step_lit = None;
                    driver
                        .click_at(
                            window_pos(&driver, mid),
                            egui::PointerButton::Primary,
                            egui::Modifiers::default(),
                            1,
                        )
                        .expect("settles");
                    clicked += 1;
                    let lit = driver.app.drafts.step_lit;
                    if lit != Some((0, owner)) {
                        bad.push(format!(
                            "{name} row {row}: leg {leg} at {mid:?} is step {owner}'s, held {lit:?}"
                        ));
                    }
                }
            }
        }
        eprintln!("{clicked} legs clicked");
        assert!(clicked > 60, "{clicked} legs clicked");
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// **The first minute of an outline**: from a profile with no rows, a
    /// straight, an arc and a rounded outline are written a row at a time in
    /// the app, and the editor's verdict is read after each. Until the row
    /// that closes it, the one verdict is that the loop is not closed, with
    /// a way to close it that the next row offers (after a fillet, closing
    /// with it), and that nothing is drawn while no side has both its ends
    /// written.
    ///
    /// Red if the pane says anything of a step nobody has written, or says
    /// a refusal of an outline that goes on to close.
    #[test]
    fn review_the_first_minute_of_an_outline_says_only_what_is_missing() {
        let not_closed = "loop 0 is not closed: its last row has to end at \"Start (close)\" (\"Add step\", under its rows, writes the next one)";
        let filleted = "loop 0 is not closed: its last row can be \"close with the fillet\" (\"Add step\", under its rows, writes the next one)";
        let no_rows = "loop 0 is not closed: it has no rows yet, and its last row has to end at \"Start (close)\" or be \"close with the fillet\" (\"Add step\", under its rows, writes the next one)";
        let nothing_yet = crate::pane::profile::NOTHING_DRAWN_YET;
        let side = |x: f64, y: f64, th: f64| [at(x, y), Step::Angle(th), fillet(0.006)];
        let mut rounded = [
            side(0.03, 0.0, 0.0),
            side(0.06, 0.02, FRAC_PI_2),
            side(0.03, 0.04, PI),
            side(0.0, 0.02, -FRAC_PI_2),
        ]
        .concat();
        rounded.push(Step::CloseTo);
        // Each outline, and how many rows it takes until a side is drawn.
        let starts = [
            (
                "straight",
                vec![
                    at(0.0, 0.0),
                    to(0.04, 0.0),
                    to(0.04, 0.03),
                    to(0.0, 0.03),
                    Step::LineTo(Target::Start),
                ],
                2,
            ),
            (
                "arc",
                vec![
                    at(0.0, 0.0),
                    Step::ArcTo(ArcData::Via {
                        q: Point2::new(0.02, -0.01),
                        target: Target::Point(Point2::new(0.04, 0.0)),
                    }),
                    to(0.04, 0.03),
                    to(0.0, 0.03),
                    Step::LineTo(Target::Start),
                ],
                2,
            ),
            ("rounded", rounded, 5),
        ];
        for (name, steps, draws_at) in starts {
            let mut driver = started(&steps);
            // Tall enough for thirteen rows and the verdict under them.
            driver.resize(egui::vec2(1400.0, 1400.0));
            edit(&mut driver, RowEdit::Clear);
            let empty = said(&driver);
            eprintln!("{name}, no rows: {empty:?}");
            assert!(
                empty.contains(&format!("{no_rows}; {nothing_yet}")),
                "{name}: {empty:?}"
            );
            for (row, &step) in steps.iter().enumerate() {
                edit(&mut driver, RowEdit::Insert { at: row, step });
                let read = said(&driver);
                let rows = row + 1;
                eprintln!("{name}, row {rows} {:?}: {read:?}", step.verb());
                // The camera's button, a row's own verb and the placement's
                // line are no verdict on the outline.
                let others = [
                    "Zoom to fit",
                    "fillet corner",
                    "drawn free, in its own coordinates",
                ];
                let verdicts: Vec<&str> = (read.iter().map(String::as_str))
                    .filter(|t| !others.contains(t))
                    .collect();
                let open = match step {
                    Step::Fillet { .. } => filleted,
                    _ => not_closed,
                };
                let want = if rows == steps.len() {
                    "1 loop(s), drawn in the viewport".to_owned()
                } else if rows < draws_at {
                    format!("{open}; {nothing_yet}")
                } else {
                    open.to_owned()
                };
                assert_eq!(verdicts, [want], "{name}, after {rows} rows");
            }
        }
    }
}

#[cfg(test)]
mod axis_pick {
    //! **The axis of a revolve, picked in the running app**
    //! ([`crate::axispick`]): Revolve pressed, a line of the profile clicked,
    //! and what each line says before it is.
    #![allow(clippy::expect_used, clippy::panic)]

    use eframe::egui;
    use pncad::document::{Node, RecipeNodeId, SlotId};
    use pncad::geom_core::{Notation, Point2, Point3, Tol};
    use pncad::profile::{ArcData, Step, Target};

    use super::Driver;
    use crate::session::{Selection, SessionOp};

    fn at(x: f64, y: f64) -> Step<f64> {
        Step::At(Point2::new(x, y))
    }

    fn to(x: f64, y: f64) -> Step<f64> {
        Step::LineTo(Target::Point(Point2::new(x, y)))
    }

    /// A half disc of radius 10 mm about `(x, 0)`, its straight side along
    /// the profile's x axis.
    fn half_disc(x: f64) -> Vec<Step<f64>> {
        let r = 0.01;
        vec![
            at(x - r, 0.0),
            to(x + r, 0.0),
            Step::ArcTo(ArcData::Via {
                q: Point2::new(x, r),
                target: Target::Start,
            }),
        ]
    }

    /// The app at the size a laptop has it, on a document holding one profile
    /// of `steps`, selected and framed.
    fn started(steps: &[Step<f64>]) -> Driver {
        static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let prefs = std::env::temp_dir().join(format!(
            "axis-pick-{}-{}",
            std::process::id(),
            RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let mut driver = Driver::start(prefs, Tol::witness()).expect("starts");
        driver.resize(egui::vec2(1280.0, 800.0));
        let program =
            crate::sketch::path_program(steps, Notation::CANONICAL, &|_, _| None).expect("lowers");
        driver.app.perform_batch(vec![SessionOp::AddProfile {
            loops: vec![program],
        }]);
        driver.settle().expect("settles");
        driver.click("Zoom to fit", 0).expect("framed");
        driver.settle().expect("settles");
        driver
    }

    /// Where `(x, y)` of the profile's plane is on screen.
    fn on_screen(driver: &Driver, x: f64, y: f64) -> egui::Pos2 {
        driver.at_point(Point3::new(x, y, 0.0)).expect("in view")
    }

    fn press(driver: &mut Driver, x: f64, y: f64) {
        let at = on_screen(driver, x, y);
        driver
            .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        driver.settle().expect("settles");
    }

    /// The tooltip of a pointer resting at `(x, y)` of the plane, read as
    /// whatever is on screen then and was not before.
    fn hovering(driver: &mut Driver, x: f64, y: f64) -> Vec<String> {
        let runs = |driver: &Driver| -> Vec<String> {
            (driver.screen().iter())
                .filter(|run| run.visible().is_some())
                .map(|run| run.text.clone())
                .collect()
        };
        driver.move_to(egui::pos2(640.0, 1.0));
        driver.settle().expect("settles");
        let before = runs(driver);
        driver.rest_at(on_screen(driver, x, y));
        let mut said = runs(driver);
        said.retain(|run| !before.contains(run));
        said
    }

    fn revolves(driver: &Driver) -> Vec<RecipeNodeId> {
        let doc = driver.app.session.doc();
        (doc.ids().into_iter())
            .filter(|&id| matches!(doc.node(id), Some(Node::Revolve { .. })))
            .collect()
    }

    /// The box of what is on screen, metres.
    fn extent(driver: &Driver) -> [[f64; 3]; 2] {
        let drawn = driver.scene().bounds().expect("something is drawn");
        let axes = [bvh::Axis::X, bvh::Axis::Y, bvh::Axis::Z];
        [
            axes.map(|axis| drawn.min(axis)),
            axes.map(|axis| drawn.max(axis)),
        ]
    }

    /// **The walk**: a half disc, Revolve, a click on its straight side, and
    /// there is a sphere. Nothing is typed, and one undo takes it back.
    ///
    /// *Red if* Revolve makes a node before the click, the click takes any
    /// line but the one under it, or the turn is not whole.
    #[test]
    fn a_half_disc_revolved_about_its_straight_side_is_a_sphere() {
        // Off the origin along x, so neither axis is the side by accident of
        // the y axis running through it.
        let mut driver = started(&half_disc(0.02));
        driver.click("Revolve…", 0).expect("Revolve is offered");
        driver.settle().expect("settles");
        assert!(revolves(&driver).is_empty(), "the button writes nothing");

        press(&mut driver, 0.02, 0.0);
        let made = revolves(&driver);
        let &[ball] = made.as_slice() else {
            panic!("one revolve: {made:?}\n{}", driver.dump());
        };
        assert_eq!(*driver.session().selection(), Selection::Node(ball));
        assert!(driver.app.tools.axis().is_none(), "the pick is over");
        let r = 0.01;
        let want = [[0.02 - r, -r, -r], [0.02 + r, r, r]];
        for (got, want) in extent(&driver).iter().flatten().zip(want.iter().flatten()) {
            // Chords of the tessellation fall inside the ball.
            assert!((got - want).abs() < 0.03 * r, "{:?}", extent(&driver));
        }

        driver
            .key(egui::Key::Z, egui::Modifiers::COMMAND)
            .expect("undone");
        driver.settle().expect("settles");
        assert!(revolves(&driver).is_empty(), "one undo takes it back");
    }

    /// A history of `n` states, and no axis tool open.
    fn at_rest(driver: &Driver, n: usize) {
        assert!(driver.app.tools.axis().is_none(), "{}", driver.dump());
        assert_eq!(driver.session().history().len(), n, "{}", driver.dump());
    }

    fn click(driver: &mut Driver, label: &str) {
        driver.click(label, 0).expect("offered");
        driver.settle().expect("settles");
    }

    /// **A line that cannot be turned about says why before it is pressed**,
    /// a line that can says which it is, and a press on the first makes
    /// nothing and says the same.
    ///
    /// *Red if* the y axis of a half disc about the origin is offered, an arc
    /// is, or either is silent.
    #[test]
    fn each_line_says_what_a_click_on_it_would_do() {
        let mut driver = started(&half_disc(0.0));
        let steps = driver.session().history().len();
        click(&mut driver, "Revolve…");
        let r = 0.01;
        let across = "not the y axis of Profile: Profile is on both sides of it";
        let bent =
            "not along step 2 of Profile: it is an arc, and a revolve turns about a straight line";
        for (at, said) in [
            ([0.5 * r, 0.0], "along step 1 of Profile"),
            // Past the side's end, where only the axis along it is.
            ([1.1 * r, 0.0], "the x axis of Profile"),
            ([0.0, 0.5 * r], across),
            ([-r * 0.6, r * 0.8], bent),
        ] {
            assert_eq!(hovering(&mut driver, at[0], at[1]), [said], "{at:?}");
        }
        for ([x, y], said) in [([0.0, 0.5 * r], across), ([-r * 0.6, r * 0.8], bent)] {
            press(&mut driver, x, y);
            assert!(
                driver.shows(&format!("Revolve: {said}")),
                "{}",
                driver.dump()
            );
            assert!(driver.app.tools.axis().is_some(), "still asking");
        }
        assert_eq!(driver.session().history().len(), steps, "nothing written");
    }

    /// **Escape and Cancel leave nothing behind.**
    ///
    /// *Red if* Escape is not the tool's, or opening it wrote something.
    #[test]
    fn leaving_the_pick_leaves_the_document_as_it_was() {
        let mut driver = started(&half_disc(0.02));
        let steps = driver.session().history().len();
        click(&mut driver, "Revolve…");
        assert!(driver.app.tools.axis().is_some(), "the premise: it is open");
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("pressed");
        driver.settle().expect("settles");
        at_rest(&driver, steps);
        click(&mut driver, "Revolve…");
        click(&mut driver, "Cancel");
        at_rest(&driver, steps);
    }

    /// **A profile with no line to turn about says so, and the way on**: a
    /// circle about the origin has only arcs, and is on both sides of each
    /// axis.
    ///
    /// *Red if* the panel asks for a click no line can answer.
    #[test]
    fn a_circle_about_the_origin_says_how_to_give_it_a_line() {
        let mut driver = started(&half_disc(0.0));
        let circle = pncad::document::LoopProgram::circle(0.0, 0.0, 0.01).expect("a finite circle");
        driver.app.perform_batch(vec![SessionOp::AddProfile {
            loops: vec![circle],
        }]);
        driver.settle().expect("settles");
        click(&mut driver, "Revolve…");
        assert!(
            driver.screen().iter().any(|run| run.text.contains(
                "can turn about none of its lines: draw it to one side of its x or y axis"
            )),
            "{}",
            driver.dump()
        );
    }

    /// The angle of `revolve` as written, and as it evaluates.
    fn angle(driver: &Driver, revolve: RecipeNodeId) -> (String, f64) {
        let doc = driver.session().doc();
        let written = (doc.slot_expansion(revolve, SlotId::RevolveAngle)).expect("a slot");
        let value = crate::sketch::revolve_angle(doc, revolve).expect("a value");
        (doc.unparse(&written), value)
    }

    /// **A revolve's axis is a row: said, picked again, and flipped**, each
    /// change one undo step.
    ///
    /// *Red if* a re-pick makes a second revolve or moves the angle, one of
    /// the line it reads already writes a step, or Flip twice is not where it
    /// began.
    #[test]
    fn a_revolves_axis_is_picked_again_and_flipped_from_its_row() {
        let mut driver = started(&half_disc(0.02));
        click(&mut driver, "Revolve…");
        press(&mut driver, 0.02, 0.0);
        let ball = revolves(&driver)[0];
        assert!(
            driver.shows("axis: along step 1 of Profile"),
            "{}",
            driver.dump()
        );

        let whole = angle(&driver, ball);
        click(&mut driver, "Flip");
        let turned = angle(&driver, ball);
        assert!(
            (turned.1 + whole.1).abs() < 1e-12,
            "{whole:?} to {turned:?}"
        );
        assert!(!turned.0.contains('('), "written as typed: {turned:?}");
        click(&mut driver, "Flip");
        assert_eq!(angle(&driver, ball), whole, "and back");

        let steps = driver.session().history().len();
        click(&mut driver, "Re-pick…");
        // The profile's lines are not behind the body they made.
        press(&mut driver, 0.02, 0.0);
        at_rest(&driver, steps);
        click(&mut driver, "Re-pick…");
        press(&mut driver, 0.0, 0.005);
        at_rest(&driver, steps + 1);
        assert_eq!(revolves(&driver), [ball], "the same revolve");
        assert!(
            driver.shows("axis: the y axis of Profile"),
            "{}",
            driver.dump()
        );
        assert_eq!(angle(&driver, ball), whole, "its angle is kept");
        for moved in ["axis slide x", "axis slide y", "axis spin"] {
            assert!(driver.shows(moved), "{moved} is a row: {}", driver.dump());
        }
        // A ring now, as wide as the half disc's far side reaches.
        let reach = extent(&driver)[1][0];
        assert!((reach - 0.03).abs() < 1e-3, "{reach}");

        // Moved, it is said to be, and Flip and the pick are there still.
        driver.app.perform_batch(vec![SessionOp::SetSlotExpression {
            node: ball,
            slot: SlotId::AxisLine(pncad::document::LineMove::SlideX),
            text: "1 mm".to_owned(),
        }]);
        driver.settle().expect("settles");
        assert!(
            driver.shows("axis: the y axis of Profile, moved"),
            "{}",
            driver.dump()
        );
    }
}
