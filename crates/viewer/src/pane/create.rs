//! The creation forms: the modal tools and the add-a-node panels the
//! Properties pane hosts above the selection.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::{
    Dimension, DimensionError, Formula, MateSide, Node, RecipeNodeId, Said, Sentence, Speaker,
    TracePassage, TraceSense,
};
use pncad::quantity::WrittenLength;
use pncad::select::SplitHalf;
use pncad::topo::BooleanOp;

use crate::app::ViewerBehavior;
use crate::blend::{BlendKindChoice, FREEZE_NOTE};
use crate::combine::{AssertionMeasure, BooleanTool, PatternOutputChoice};
use crate::drafts::{
    CommitFault, CountOf, Drafts, PROFILE_NOUN, PlacementField, PlacementFields, TO_CROSSING,
    unentered,
};
use crate::forms::{PatternLayoutChoice, boolean_op_label};
use crate::frame::{self, Tone};
use crate::marks::{PairRole, Referent, Shown};
use crate::nodes;
use crate::nodes::DrawnBody;
use crate::parts::{PartChooser, PartEntry, Unpickable, UnreadFile};
use crate::placement::{MATE_KINDS, PlacementEditor, SeatHolds, SeatSaid};
use crate::props::{Notation, SlotValue, WorkingNotation as _};
use crate::seats::{EdgeRole, NONE_PICKED, Seat, SeatError, Seats, open_pick, seat_line};
use crate::session::{
    CombineOffer, Creation, NoLines, NodeKindWanted, PlaceTarget, Refusal, Selection, SessionOp,
    admits,
};
use crate::theme::Theme;
use crate::tools::{FormKind, ToolKind, Way};
use crate::widgets::{
    CANCEL, CountDoor, FieldRoom, FieldVocabulary, GestureVocabulary, count_row, door,
    value_field_ops,
};

/// **The smallest instance index the part form offers.**
///
/// A family's members are indexed from zero, and an index below it
/// refuses at evaluation (`MemberOutOfRange`, typed, on the node's own
/// badge), so the form declines to author one. There is deliberately no upper
/// bound: how many instances the pattern has is a fact about its
/// VALUE, not about the document, so a cap here would be a limit read
/// off a picture that can change under it.
pub(crate) const MIN_PART_INSTANCE: i64 = 0;

/// The name field a Place that shares its source asks with.
pub(crate) const PLACE_SHARE_FIELD: &str = "place-share-name";

/// **What a projection does to the picture**, said on the panel
/// before the click: the projected member is read alone, a body of its
/// own drawn where it stands in the pattern, and the pattern draws the
/// rest of its members.
pub(crate) const PROJECTION_IS_PLACED: &str = "the selected copy is read out of the pattern as a body of its own, drawn where it \
     stands: the pattern draws its other copies, and a pick on any of them in the viewport \
     seats that copy";

/// What the projection tool's count is called on its row.
const INSTANCE: &str = "instance";

/// What a boolean member's count is called on its row.
const READ_MEMBER: &str = "read member";

/// **The part form's rows**: the instance index, and what committing it
/// does to the picture ([`PROJECTION_IS_PLACED`]).
///
/// A free function over the `Ui`: `ViewerBehavior` borrows the whole
/// application, so this is the only seam a headless row can drive, and
/// the method's job is to call it.
pub(crate) fn part_selector_rows(
    ui: &mut egui::Ui,
    theme: &Theme,
    door: CountDoor<'_>,
    of: &CountOf,
    instance: &mut i64,
) {
    let count = (instance, MIN_PART_INSTANCE..=i64::MAX);
    count_row(ui, theme, door, of, INSTANCE, count, |_, _, _| ());
    crate::widgets::message_toned(
        ui,
        "instances are numbered from zero, in placement order",
        theme,
        Tone::Advisory,
    );
    crate::widgets::message_toned(ui, PROJECTION_IS_PLACED, theme, Tone::Advisory);
}

/// **The assertion form's claim row**: which measure it bounds. The
/// claim is inserted bounded at least contact, or as a finding's lead
/// says (`AssertionTool::relation`), and how it bounds is then the
/// assertion's own shape row, its bounds its slot rows.
///
/// Each choice says on hover what it measures
/// ([`AssertionMeasure::meaning`]), and one that `tool`'s picks rule out
/// is greyed, its reason first on the same hover
/// ([`crate::combine::AssertionTool::unmeasured`], over what the kernel
/// `reads` of them). One the picture does not answer for yet stays open,
/// and says that it waits. A gap over the two sides of a wall says what a
/// person has there, on its hover and, chosen, under the row
/// ([`crate::combine::PairReads::note`]).
pub(crate) fn assertion_claim_rows(
    ui: &mut egui::Ui,
    theme: &Theme,
    drafts: &mut Drafts,
    tool: &crate::combine::AssertionTool,
    reads: &crate::combine::PairReads,
) {
    crate::widgets::row(ui, |ui| {
        ui.label("measure");
        for choice in AssertionMeasure::ALL {
            let unmeasured = tool.unmeasured(choice, reads);
            let ruled_out = (unmeasured.as_ref()).is_some_and(|why| why.rules_out());
            let first = (unmeasured.map(|why| why.to_string()))
                .or_else(|| reads.note(choice).map(str::to_owned));
            let hover = match first {
                Some(first) => format!("{first}\n{}", choice.meaning()),
                None => choice.meaning().to_owned(),
            };
            let radio = ui.add_enabled(
                !ruled_out,
                egui::RadioButton::new(drafts.assertion_measure == choice, choice.label()),
            );
            let radio = radio
                .on_hover_text(hover.as_str())
                .on_disabled_hover_text(hover.as_str());
            if radio.clicked() {
                drafts.assertion_measure = choice;
            }
        }
    });
    super::hold::block(ui, "assertion through material", |ui| {
        if let Some(note) = reads.note(drafts.assertion_measure) {
            crate::widgets::message_toned(ui, note, theme, Tone::Advisory);
        }
    });
}

/// **How a shell's walls end beside the faces it opens**, `walls end:
/// flat`, each choice saying on hover what it does to them. One that is
/// not built is disabled, and says so there. Answers the mode a click
/// chose, where it is another.
pub(super) fn opening_mode_row(
    ui: &mut egui::Ui,
    held: pncad::topo::OpeningMode,
) -> Option<pncad::topo::OpeningMode> {
    use crate::shelltool::mode_says;
    let mut chosen = None;
    crate::widgets::row(ui, |ui| {
        ui.label("walls end");
        for mode in pncad::topo::OpeningMode::ALL {
            let radio = egui::RadioButton::new(held == mode, mode.word());
            let radio = ui
                .add_enabled(mode.is_built(), radio)
                .on_hover_text(mode_says(mode))
                .on_disabled_hover_text(format!("not built yet: {}", mode_says(mode)));
            if radio.clicked() && mode != held {
                chosen = Some(mode);
            }
        }
    });
    chosen
}

/// **A radio row whose every choice says on hover what a person would
/// use it for** (`meaning`), each drawn as `label`.
pub(super) fn radio_row<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    name: &str,
    held: &mut T,
    choices: impl IntoIterator<Item = (T, &'static str)>,
    meaning: impl Fn(T) -> &'static str,
) {
    crate::widgets::row(ui, |ui| {
        ui.label(name);
        for (choice, label) in choices {
            ui.radio_value(held, choice, label)
                .on_hover_text(meaning(choice));
        }
    });
}

/// **A seated tool's held picks, drawn**: [`seat_line`] over the
/// tool's own [`Seats`], in the advisory voice every tool panel says
/// its picks in.
///
/// Takes the `Seats` rather than a line or a list of roles, so a panel
/// has no roles to re-list and no line to compose; a free function over
/// the `Ui` so a headless row can read what it paints
/// (`crate::pane::headless`).
///
/// A seat holding a split picked in the graph reads one of its halves,
/// still to choose: the row offers the two, and answers the seat and
/// the half a click chose, which the caller hands to the open tool
/// ([`crate::tools::Tools::choose_half`]).
pub(crate) fn seats_row(
    ui: &mut egui::Ui,
    seats: &Seats,
    by: Speaker<'_>,
    theme: &Theme,
    on_screen: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ops: &mut Vec<SessionOp>,
) -> Option<(usize, SplitHalf)> {
    picks_line_ui(
        ui,
        ("seats", 0),
        &seat_line(seats, by),
        on_screen,
        theme,
        ops,
    );
    half_rows(
        ui,
        (0..2)
            .filter(|&i| seats.awaits_half(i))
            .map(|i| (i, seats.role(i).name().to_owned())),
        theme,
    )
}

/// **One row per pick still waiting for its half**, each offering the
/// two: `waiting` names the pick's index and how the panel calls it,
/// and the answer is the pick and the half a click chose. Under the
/// rows, which side is which.
pub(crate) fn half_rows(
    ui: &mut egui::Ui,
    waiting: impl IntoIterator<Item = (usize, String)>,
    theme: &Theme,
) -> Option<(usize, SplitHalf)> {
    // Arriving with a pick that waits on its half and leaving with the
    // choice: a hold block of its own (`pane::hold`).
    super::hold::block(ui, "tool halves", |ui| halves_drawn(ui, waiting, theme))
}

/// [`half_rows`]' rows, drawn.
fn halves_drawn(
    ui: &mut egui::Ui,
    waiting: impl IntoIterator<Item = (usize, String)>,
    theme: &Theme,
) -> Option<(usize, SplitHalf)> {
    let mut chosen = None;
    let mut any = false;
    for (i, said) in waiting {
        any = true;
        crate::widgets::row(ui, |ui| {
            ui.label(format!("{said}: read the"));
            // One button per half the KERNEL has, in its order: the row
            // offers the vocabulary, never a copy of it.
            for half in SplitHalf::ALL {
                if crate::widgets::clicked_away(&ui.button(half.name())) {
                    chosen = Some((i, half));
                }
            }
            ui.label("half");
        });
    }
    if any {
        crate::widgets::message_toned(
            ui,
            "the split plane's normal side is above",
            theme,
            Tone::Advisory,
        );
    }
    chosen
}

/// **The boolean tool's picks still waiting for a half**, each called
/// as its panel line calls it ([`boolean_pick_called`]).
pub(crate) fn boolean_waiting(tool: &BooleanTool) -> Vec<(usize, String)> {
    tool.awaiting_half()
        .into_iter()
        .map(|i| (i, boolean_pick_called(tool, i)))
        .collect()
}

/// **Pick `i` of the boolean tool as its panel line calls it**
/// ([`BooleanTool::pick_called`]).
fn boolean_pick_called(tool: &BooleanTool, i: usize) -> String {
    tool.pick_called(i)
}

/// **The boolean tool's picks reading a family**, each called as its
/// panel line calls it, with its family's members by their index values
/// ([`crate::world::members_of`]) — a family whose count does not
/// evaluate offers none.
pub(crate) fn boolean_family_picks(
    tool: &BooleanTool,
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
) -> Vec<MemberRow> {
    let picks = tool.family_picks();
    let before = |at: usize, family| {
        let earlier = picks[..at].iter();
        earlier.filter(|(_, held)| *held == family).count()
    };
    picks
        .iter()
        .enumerate()
        .map(|(at, &(i, family))| {
            let members = crate::world::members_of(doc, family).unwrap_or_default();
            MemberRow {
                of: CountOf::Member {
                    family,
                    among: before(at, family),
                },
                pick: i,
                called: boolean_pick_called(tool, i),
                members,
                widens: tool.widens(i),
            }
        })
        .collect()
}

/// **One member row's matter.**
pub(crate) struct MemberRow {
    /// The count its number is.
    pub(crate) of: CountOf,
    /// The pick's index in the tool.
    pub(crate) pick: usize,
    /// What the row calls the pick.
    pub(crate) called: String,
    /// The family's members, by their index values.
    pub(crate) members: Vec<Vec<i64>>,
    /// Whether the row offers "every member" back
    /// ([`crate::combine::BooleanTool::widens`]).
    pub(crate) widens: bool,
}

/// **What a member row's click chose**: the pick, and one member by its
/// index values, or every member (`None`).
pub(crate) type MemberChoice = (usize, Option<Vec<i64>>);

/// What the placement editor says ahead of why its draft is **pending**:
/// shown over the document and not in it, until a later change makes it
/// pass or it is discarded.
pub(crate) const PENDING: &str = "pending, not in the document:";

/// The control that drops a pending draft.
pub(crate) const DISCARD: &str = "Discard pending changes";

/// **The placement editor's one way out of a pending draft**: drawn only
/// while the editor has changes the document does not (`pending`), which
/// never landed; with nothing pending there is nothing to discard.
/// Answers whether it was clicked.
pub(crate) fn discard_control(ui: &mut egui::Ui, pending: bool) -> bool {
    pending
        && crate::widgets::losing(ui, "discard", (), |ui| {
            ui.button(DISCARD)
                .on_hover_text("drop the pending changes and show it as the document has it")
        })
}

/// The words of the member row's way back to the family whole.
pub(crate) const EVERY_MEMBER: &str = "every member";

/// **The most members a member row offers as one button each**: a
/// larger family is offered as a member number and one read button,
/// so its row stays one line whatever its count.
pub(crate) const MEMBER_BUTTONS: usize = 8;

/// **One row per pick reading a family**, offering its members by the
/// indices a read of each spells (`[1]`): one button per member up to
/// [`MEMBER_BUTTONS`], else the member's number among `members` (from
/// zero, held in the row's own memory) and a button reading it; and
/// where the row widens ([`MemberRow::widens`]), an [`EVERY_MEMBER`]
/// button LAST, after every control that was there before it: it
/// arrives on the frame after a member is clicked, so ahead of them it
/// would slide the button just clicked from under the pointer. The
/// answer is the pick and what a click chose, which it then reads.
pub(crate) fn member_rows(
    ui: &mut egui::Ui,
    theme: &Theme,
    door: CountDoor<'_>,
    waiting: impl IntoIterator<Item = MemberRow>,
) -> Option<MemberChoice> {
    // Arriving with a pick that reads a family: a hold block of its own.
    super::hold::block(ui, "tool members", |ui| {
        members_drawn(ui, theme, door, waiting)
    })
}

/// [`member_rows`]' rows, drawn.
fn members_drawn(
    ui: &mut egui::Ui,
    theme: &Theme,
    CountDoor { scope, held }: CountDoor<'_>,
    waiting: impl IntoIterator<Item = MemberRow>,
) -> Option<MemberChoice> {
    let mut chosen = None;
    for MemberRow {
        of,
        pick,
        called,
        members,
        widens,
    } in waiting
    {
        let label = format!("{called}: {READ_MEMBER}");
        let every = |ui: &mut egui::Ui| {
            (widens && crate::widgets::clicked_away(&ui.button(EVERY_MEMBER)))
                .then_some((pick, None))
        };
        let read = if members.len() <= MEMBER_BUTTONS {
            crate::widgets::row(ui, |ui| {
                ui.label(label);
                let mut read = None;
                for at in &members {
                    if crate::widgets::clicked_away(&ui.button(crate::seats::member_said(at))) {
                        read = Some((pick, Some(at.clone())));
                    }
                }
                every(ui).or(read)
            })
            .inner
        } else {
            let id = ui.id().with(("member row", format!("{of:?}")));
            let mut position = ui.data_mut(|d| *d.get_temp_mut_or(id, 0_usize));
            let door = CountDoor {
                scope,
                held: &mut *held,
            };
            let count = (&mut position, 0..=members.len() - 1);
            let read = count_row(ui, theme, door, &of, label, count, |ui, waits, position| {
                ui.label(format!("of {}", members.len()));
                let at = members.get(position);
                let clicked = at.is_some_and(|at| {
                    let label = format!("read {}", crate::seats::member_said(at));
                    let button = ui.add_enabled(waits.is_none(), egui::Button::new(label));
                    let waits = waits.map(|text| unentered(READ_MEMBER, text));
                    let button = button.on_disabled_hover_text(waits.unwrap_or_default());
                    crate::widgets::clicked_away(&button)
                });
                let read = at.filter(|_| clicked).map(|at| (pick, Some(at.clone())));
                every(ui).or(read)
            });
            ui.data_mut(|d| d.insert_temp(id, position));
            read
        };
        chosen = read.or(chosen);
    }
    chosen
}

/// **What the boolean tool asks for under `op`**: any number of bodies
/// for union and intersect, the two seats in order for subtract.
///
/// `turns` where the one pick has no role yet
/// ([`crate::tools::Tools::click_turns`]).
pub(crate) fn boolean_prompt(op: BooleanOp, turns: bool) -> &'static str {
    match op {
        BooleanOp::Subtract if turns => "pick the other body",
        BooleanOp::Union | BooleanOp::Intersect => "pick the bodies, one or more, then commit",
        BooleanOp::Subtract => "pick the body to keep, then the body to remove",
    }
}

/// **A mate row's seats, drawn** ([`PlacementEditor::seats`]): a line per
/// side, each seat its word and a swatch of the mark the picture lights
/// it in ([`pair_swatch`]), its whole address the hover's; an empty seat
/// says what fills it. A swatch stands for a mark the picture draws, so
/// what it does not draw (`shown`) is said in words, and why. A datum, and
/// a read with nothing to light, are said in words beside, a node in them
/// a link; the `to` line links the body its seats are on, and the `on`
/// line's is the copy the panel is about.
///
/// The swatch is on a plate while the row is the one lit
/// ([`PlacementEditor::lights_row`]). A hold block of its own, as every held-picks line is
/// ([`picks_line_ui`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn mate_picks_row(
    ui: &mut egui::Ui,
    tool: &PlacementEditor,
    (row, key): (usize, crate::placement::RowKey),
    by: Speaker<'_>,
    shown: &dyn Fn(&Referent) -> Shown,
    theme: &Theme,
    on_screen: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ops: &mut Vec<SessionOp>,
) {
    let seats = tool.seats(row, by);
    let focused = tool.lights_row(row);
    super::hold::block(ui, ("tool_picks", ("mate", key)), |ui| {
        for side in [MateSide::On, MateSide::To] {
            if !seats.iter().any(|seat| seat.side == side) {
                continue;
            }
            crate::widgets::row(ui, |ui| {
                crate::widgets::message_toned(
                    ui,
                    format!("{}:", side.name()),
                    theme,
                    Tone::Advisory,
                );
                let seats: Vec<&SeatSaid> = seats.iter().filter(|seat| seat.side == side).collect();
                for (at, seat) in seats.iter().enumerate() {
                    // The last of the seats on one body says the body.
                    let body = seat.body.as_ref().filter(|body| {
                        side == MateSide::To
                            && !seats[at + 1..]
                                .iter()
                                .any(|later| later.body.as_ref() == Some(*body))
                    });
                    seat_ui(ui, seat, (focused, body), shown, theme, on_screen, ops);
                }
            });
        }
    });
}

/// One seat of [`mate_picks_row`], and the body it is on where the line
/// says it here.
fn seat_ui(
    ui: &mut egui::Ui,
    seat: &SeatSaid,
    (focused, body): (bool, Option<&Sentence>),
    shown: &dyn Fn(&Referent) -> Shown,
    theme: &Theme,
    on_screen: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ops: &mut Vec<SessionOp>,
) {
    let word = |ui: &mut egui::Ui, text: &str| {
        crate::widgets::message_toned(ui, text.to_owned(), theme, Tone::Advisory)
    };
    let mut link = |ui: &mut egui::Ui, said: &Sentence| {
        let followed = crate::widgets::sentence(ui, said, on_screen, Some((theme, Tone::Advisory)));
        ops.extend(followed.map(SessionOp::Follow));
    };
    let (address, lights) = match &seat.holds {
        SeatHolds::Nothing(asks) => {
            let asked = match seat.word {
                Some(name) => format!("{name}: {asks}"),
                None => asks.clone(),
            };
            word(ui, &asked);
            return;
        }
        SeatHolds::This(address, lights) => (address, lights),
    };
    let mut hover = address.to_string();
    if !focused && lights.iter().any(|pair| shown(&pair.what) == Shown::Drawn) {
        hover.push_str("\nlit on the bodies while this mate is the one picks go to");
    }
    if let Some(name) = seat.word {
        word(ui, name).on_hover_text(&hover);
    }
    let mut swatches = Vec::new();
    let mut missing = Vec::new();
    for pair in lights {
        let why = shown(&pair.what);
        let shape = (pair.role, SwatchShape::of(&pair.what));
        if why == Shown::Drawn && !swatches.contains(&shape) {
            swatches.push(shape);
        } else if why != Shown::Drawn && !missing.contains(&why) {
            missing.push(why);
        }
    }
    for shape in swatches {
        let response = pair_swatch(ui, theme, shape, focused);
        response.widget_info(|| {
            let said = format!("{}: {address}", swatch_words(shape));
            egui::WidgetInfo::labeled(egui::WidgetType::Image, true, said)
        });
        response.on_hover_text(&hover);
    }
    // A datum is said by name beside its square, and so is the whole of
    // a read it is part of; a read lit nowhere has only its words.
    let in_words = lights.is_empty()
        || lights
            .iter()
            .any(|pair| matches!(pair.what, Referent::Datum(_)));
    for why in &missing {
        let said = match why {
            Shown::Gone if body.is_some() => "gone from",
            Shown::Gone => "gone from the body",
            Shown::Hidden => "hidden",
            Shown::Drawn => continue,
        };
        word(ui, said).on_hover_text(&hover);
    }
    if in_words {
        link(ui, address);
    } else if let Some(body) = body {
        if missing.last() != Some(&Shown::Gone) {
            word(ui, "on");
        }
        link(ui, body);
    }
}

/// What a swatch is a picture of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SwatchShape {
    Face,
    Edge,
    Vertex,
    Datum,
}

impl SwatchShape {
    fn of(what: &Referent) -> Self {
        use pncad::prelude::EntityKind as E;
        match what {
            Referent::Datum(_) => Self::Datum,
            Referent::Entity(name, _) => match name.kind {
                E::Face | E::Body => Self::Face,
                E::Edge => Self::Edge,
                E::Vertex => Self::Vertex,
            },
        }
    }
}

/// What a swatch is a picture of, in words.
fn swatch_words((role, shape): (PairRole, SwatchShape)) -> &'static str {
    match (shape, role) {
        (SwatchShape::Face, PairRole::First) => "a striped face",
        (SwatchShape::Face, PairRole::Second) => "a dotted face",
        (SwatchShape::Edge, PairRole::First) => "a dashed line",
        (SwatchShape::Edge, PairRole::Second) => "a solid line",
        (SwatchShape::Vertex, _) => "a cross",
        (SwatchShape::Datum, PairRole::First) => "a dashed square",
        (SwatchShape::Datum, PairRole::Second) => "a solid square",
    }
}

/// **A swatch of a pair's mark**: the role's colour in the shape the
/// picture lights the entity in (`crate::gpu`): a patch striped or
/// dotted, a line dashed or solid, a cross on a dot, a datum's square.
/// Where the picture is `lit` it is on a plate of the body's colour, as
/// the mark is on the body; elsewhere the mark is on the panel, in the
/// same colour, which stands on both (`tests/theme.rs`).
fn pair_swatch(
    ui: &mut egui::Ui,
    theme: &Theme,
    (role, shape): (PairRole, SwatchShape),
    lit: bool,
) -> egui::Response {
    let side = ui.text_style_height(&egui::TextStyle::Body);
    let wide = match shape {
        SwatchShape::Face | SwatchShape::Edge => side * 1.6,
        SwatchShape::Vertex | SwatchShape::Datum => side,
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(wide, side), egui::Sense::hover());
    let mark = theme.pair[role as usize];
    let ink = crate::app::chrome(mark.over(theme.body).unwrap_or(mark.tint));
    let painter = ui.painter_at(rect);
    if lit {
        painter.rect_filled(rect, 2.0, crate::app::chrome(theme.body));
    }
    let rect = rect.shrink(if shape == SwatchShape::Face { 1.0 } else { 2.0 });
    let at = rect.center();
    let line = |from: egui::Pos2, to: egui::Pos2, width: f32| {
        painter.line_segment([from, to], egui::Stroke::new(width, ink));
    };
    let first = role == PairRole::First;
    match shape {
        SwatchShape::Face => {
            let inside = painter.with_clip_rect(rect);
            let step = 6.0;
            if first {
                let mut x = rect.left() - rect.height();
                while x < rect.right() {
                    inside.line_segment(
                        [
                            egui::pos2(x, rect.top()),
                            egui::pos2(x + rect.height(), rect.bottom()),
                        ],
                        egui::Stroke::new(step * 0.47, ink),
                    );
                    x += step;
                }
            } else {
                let mut x = rect.left() + step / 2.0;
                while x < rect.right() {
                    let mut y = rect.top() + step / 2.0;
                    while y < rect.bottom() {
                        inside.circle_filled(egui::pos2(x, y), step * 0.36, ink);
                        y += step;
                    }
                    x += step;
                }
            }
            painter.rect_stroke(
                rect,
                2.0,
                egui::Stroke::new(1.0, ink),
                egui::StrokeKind::Inside,
            );
        }
        SwatchShape::Edge => {
            let across = |from: f32, to: f32| {
                line(egui::pos2(from, at.y), egui::pos2(to, at.y), 5.0);
            };
            if first {
                // A dash, the gap after it, and a dash.
                let dash = rect.width() * 0.38;
                across(rect.left(), rect.left() + dash);
                across(rect.right() - dash, rect.right());
            } else {
                across(rect.left(), rect.right());
            }
        }
        SwatchShape::Vertex => {
            let arm = rect.height() / 2.0;
            for dir in [egui::vec2(arm, 0.0), egui::vec2(0.0, arm)] {
                line(at - dir, at + dir, 1.5);
            }
            painter.rect_filled(
                egui::Rect::from_center_size(at, egui::Vec2::splat(5.0)),
                0.0,
                ink,
            );
        }
        SwatchShape::Datum => {
            let square = rect.shrink(1.0);
            let corners = [
                square.left_top(),
                square.right_top(),
                square.right_bottom(),
                square.left_bottom(),
                square.left_top(),
            ];
            let stroke = egui::Stroke::new(2.0, ink);
            if first {
                painter.extend(egui::Shape::dashed_line(&corners, stroke, 4.0, 2.5));
            } else {
                painter.add(egui::Shape::line(corners.to_vec(), stroke));
            }
        }
    }
    response
}

/// What was pressed of a mate row, beside what focuses it itself.
enum RowPress {
    /// Nothing, or a control that focuses the row.
    None,
    /// Its `remove`, which focuses nothing: the caller strikes it.
    Remove,
    /// Its sense or its offset.
    Touch,
}

/// **The place a removed mate row stood, held empty** while the pointer
/// that removed it is still on it: the row under it would else come up
/// under the pointer, and a second click take that mate too. Kept
/// between frames beside the pane's hold.
#[derive(Clone, Debug)]
struct RemovedPlace {
    placement: pncad::document::RecipeNodeId,
    /// The row removed: a loaded one stands struck out until its removal
    /// lands, a new one has left the draft.
    row: crate::placement::RowKey,
    /// Where the row stood in the draft, and how many rows not removed
    /// stood before it.
    at: usize,
    live_before: usize,
    /// Where it was last painted.
    rect: egui::Rect,
    /// What the row drew there, which the place stands for.
    blocks: Vec<(egui::Id, super::hold::Placed)>,
}

impl RemovedPlace {
    fn id() -> egui::Id {
        egui::Id::new("removed mate place")
    }

    /// The place still held for `tool`'s draft: until the pointer leaves
    /// it, or its row is put back. A frame's later passes draw what its
    /// first one found, the layout between them being no one's to point
    /// at.
    fn held(ctx: &egui::Context, tool: &PlacementEditor) -> Option<Self> {
        let held = ctx.data(|data| data.get_temp::<Self>(Self::id()))?;
        let here = tool
            .door()
            .is_some_and(|door| door.placement == held.placement);
        let under = ctx.current_pass_index() > 0
            || ctx
                .pointer_hover_pos()
                .is_some_and(|pointer| held.rect.contains(pointer));
        let back = tool
            .rows()
            .iter()
            .any(|row| row.key() == held.row && !row.struck());
        if here && under && !back {
            return Some(held);
        }
        ctx.data_mut(|data| data.remove::<Self>(Self::id()));
        None
    }

    fn keep(self, ctx: &egui::Context) {
        ctx.data_mut(|data| data.insert_temp(Self::id(), self));
    }

    /// Where the place is among `rows`: at the struck row while it
    /// stands, else after the rows that stood before it and still do.
    fn among(&self, rows: &[crate::placement::MateRow]) -> usize {
        if let Some(at) = rows.iter().position(|row| row.key() == self.row) {
            return at;
        }
        (0..=self.at.min(rows.len()))
            .rev()
            .find(|&at| rows[..at].iter().filter(|row| !row.struck()).count() <= self.live_before)
            .unwrap_or(0)
    }

    /// Draw the place, empty.
    fn draw(&self, ui: &mut egui::Ui) {
        let rect = super::hold::stand_for(ui, &self.blocks, self.rect.height());
        Self {
            rect,
            ..self.clone()
        }
        .keep(ui.ctx());
    }
}

/// **The frame a mate row is drawn in**: outlined and tinted for the
/// `focused` row, the one the next pick fills, and unpainted for any
/// other. Its margin and its stroke's width are one for both, so
/// focusing a row moves nothing.
pub(crate) fn mate_row_frame(ui: &egui::Ui, focused: bool) -> egui::Frame {
    let visuals = ui.visuals();
    let (fill, stroke) = if focused {
        (visuals.faint_bg_color, visuals.selection.stroke.color)
    } else {
        (egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT)
    };
    egui::Frame::NONE
        .inner_margin(4)
        .corner_radius(2)
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, stroke))
}

/// **A held-picks line, drawn**: a sentence in the advisory voice,
/// each node it names a link, a node `on_screen` does not hold in
/// words with its tag on hover (G4); a click on a link selects.
///
/// A hold block of its own (`pane::hold`), keyed by `key`: a line that
/// wraps or unwraps as its picks are renamed moves no row under the
/// pointer.
pub(crate) fn picks_line_ui(
    ui: &mut egui::Ui,
    key: impl std::hash::Hash + core::fmt::Debug,
    line: &Sentence,
    on_screen: &pncad::document::Doc<pncad::document::ProfileProgram>,
    theme: &Theme,
    ops: &mut Vec<SessionOp>,
) {
    let followed = super::hold::block(ui, ("tool_picks", key), |ui| {
        crate::widgets::sentence(ui, line, on_screen, Some((theme, Tone::Advisory)))
    });
    ops.extend(followed.map(SessionOp::Follow));
}

/// **What one number field of the placement editor is over**
/// ([`placement_number`]).
pub(crate) struct PlacementNumber<'d> {
    /// Which field.
    pub(crate) field: PlacementField,
    /// What its number is of, said in the field.
    pub(crate) name: &'static str,
    /// The formula the draft holds.
    pub(crate) by: &'d Formula,
    /// What the number measures.
    pub(crate) dimension: Dimension,
    /// What it is, said on hover.
    pub(crate) hover: Option<&'static str>,
    /// The text standing in it, where it is to be entered again
    /// ([`crate::drafts::Drafts::reenter`]).
    pub(crate) again: Option<String>,
}

/// **A text a placement editor's number field refused**, and why.
#[derive(Debug)]
pub(crate) struct RefusedNumber {
    /// What was typed.
    pub(crate) text: String,
    /// Why it is no value there.
    pub(crate) error: crate::placement::TypedValueError,
}

/// **Where a placement editor's number field stands**, for every field
/// alike.
#[derive(Clone, Copy)]
pub(crate) struct PlacementReads<'d> {
    /// The placement edited.
    pub(crate) placement: pncad::document::RecipeNodeId,
    /// The committed document, which typed text is read under.
    pub(crate) doc: &'d pncad::document::Doc<pncad::document::ProfileProgram>,
    /// The landed document an expression's value is read under; `None`
    /// before a run lands, and no value is said.
    pub(crate) landed: Option<&'d pncad::document::Doc<pncad::document::ProfileProgram>>,
    /// The notation of a value nobody wrote.
    pub(crate) notation: Notation,
    /// The pane's colours.
    pub(crate) theme: &'d crate::theme::Theme,
}

/// What a gesture or a keyboard edit of a placement editor's number
/// field does.
#[derive(Clone, Debug)]
enum PlacementAct {
    /// A drag's press.
    Press,
    /// A drag: the number moves to this canonical value.
    Drag(f64),
    /// A drag's release: the draft takes the number.
    Release,
    /// A drag's Escape: the draft keeps its own.
    Abandon,
    /// A number typed, canonical.
    Number(SlotValue),
    /// Text typed.
    Text(String),
}

/// **A number field of the placement editor**: the value field every
/// other value has ([`crate::widgets::value_field_ops`]), over what the
/// draft holds as a profile editor's held field is. A click selects its
/// text, a bare number is read in the unit the field shows, and a drag
/// moves it, the draft taking the number at the release. `read` reads
/// any other text; text it refuses stands in the field with the reason
/// under it, until the field takes a value or Escape puts back the
/// draft's (`held`). Answers what was entered, the formula or the text
/// refused, and whether the caret entered the field or a drag of it began.
pub(crate) fn placement_number(
    ui: &mut egui::Ui,
    held: &mut PlacementFields,
    number: PlacementNumber<'_>,
    reads: PlacementReads<'_>,
    read: impl Fn(&str) -> Result<Formula, crate::placement::TypedValueError>,
    notices: &mut Vec<frame::Message>,
) -> (Option<Result<Formula, RefusedNumber>>, bool) {
    let PlacementNumber {
        field,
        name,
        by,
        dimension,
        hover,
        again,
    } = number;
    let refused = held.refused.text(&field).map(str::to_owned);
    let standing = refused.is_some();
    let dragged = held
        .dragged
        .as_ref()
        .filter(|(at, _)| *at == field)
        .map(|(_, by)| by.clone());
    let by = dragged.as_ref().unwrap_or(by);
    let written = crate::placement::value_text(reads.doc, by);
    let lone = if crate::placement::constant_zero(reads.doc, by) {
        Some((None, 0.0))
    } else {
        crate::placement::typed_number(reads.doc, by).map(|(unit, value)| (Some(unit), value))
    };
    let driven = lone.is_none();
    let (unit, value) = lone.unwrap_or((None, 0.0));
    let writing = crate::forms::FieldWriting::of(dimension, unit, reads.notation);
    let said = lone
        .is_none()
        .then_some(reads.landed)
        .flatten()
        .map(|landed| {
            let said =
                crate::props::formula_equation(landed, by, Some(name), &written, reads.notation);
            (said.expression.map(str::to_owned), said.value)
        });
    let (expression, text, source) = match (refused, driven, said) {
        (Some(refused), _, _) => (None, Some(refused), None),
        (None, false, _) => (None, None, None),
        (None, true, Some((expression, value))) => (expression, Some(value), Some(written.clone())),
        (None, true, None) => (None, Some(written.clone()), None),
    };
    let showing = crate::widgets::FieldShowing {
        name: Some(name.to_owned()),
        expression,
        room: FieldRoom::Left(ui.available_width()),
        writing,
        dimension,
        number: crate::props::shown_value(writing.unit, value),
        text,
        standing,
        source,
        unit: writing.unit.map(|unit| unit.symbol()),
        stops: None,
    };
    let mut acts = Vec::new();
    let response = value_field_ops(
        ui,
        Some(egui::Id::new((
            "placement value field",
            reads.placement,
            format!("{field:?}"),
        ))),
        showing,
        GestureVocabulary::held(
            PlacementAct::Press,
            PlacementAct::Drag,
            PlacementAct::Release,
            PlacementAct::Abandon,
        ),
        FieldVocabulary {
            number: PlacementAct::Number,
            text: PlacementAct::Text,
        },
        &mut acts,
    );
    let entered = response.as_ref().is_some_and(egui::Response::gained_focus)
        || acts.iter().any(|act| matches!(act, PlacementAct::Press));
    let id = response.as_ref().map(|response| response.id);
    if let (Some(response), Some(hover)) = (response, hover) {
        response.on_hover_text(hover);
    }
    let literal = |value: SlotValue| {
        if crate::props::is_lone_zero(value) {
            return Ok(Formula::zero(dimension));
        }
        crate::props::typed_literal(dimension, value, writing.unit)
    };
    acts.extend(again.map(PlacementAct::Text));
    let mut taken = None;
    let mut refused = None;
    let mut driving = None;
    let mut told = |value: Result<Formula, pncad::document::DimensionError>| match value {
        Ok(by) => Some(by),
        Err(error) => {
            notices.push(frame::refusal_message_untargeted(
                &crate::session::Refusal::Dimension(error),
            ));
            None
        }
    };
    for act in acts {
        match act {
            PlacementAct::Press => {
                held.dragged = None;
                if driven {
                    driving = Some(crate::placement::TypedValueError::Driven {
                        name,
                        written: written.clone(),
                    });
                }
            }
            PlacementAct::Drag(_) if driven => {}
            PlacementAct::Drag(value) => {
                held.dragged =
                    told(literal(SlotValue::Continuous(value))).map(|by| (field.clone(), by));
            }
            PlacementAct::Release => {
                taken = held.dragged.take().map(|(_, by)| by).or(taken);
            }
            PlacementAct::Abandon => held.dragged = None,
            PlacementAct::Number(value) => taken = told(literal(value)).or(taken),
            PlacementAct::Text(text) => match read(&text) {
                Ok(by) => {
                    taken = Some(by);
                    refused = None;
                }
                Err(error) => {
                    held.refused.refuse(field.clone(), text.clone());
                    refused = Some(RefusedNumber { text, error });
                }
            },
        }
    }
    if let Some(driving) = driving {
        notices.push(frame::tool_news(&ToolKind::Place.refuses(&driving)));
    }
    if taken.is_some()
        || held.refused.text(&field).is_some()
            && crate::widgets::escape::take_for_refused_text(ui.ctx(), id)
    {
        held.refused.settle(&field);
    }
    if let Some(text) = held.refused.text(&field) {
        let (said, tone) = match read(text) {
            Err(error) => (error.to_string(), Tone::Actionable),
            Ok(_) => (
                crate::pane::properties::NOT_ENTERED.to_owned(),
                Tone::Advisory,
            ),
        };
        crate::widgets::message_toned(ui, said, reads.theme, tone);
    }
    (taken.map(Ok).or(refused.map(Err)), entered)
}

/// What a value row whose freedom reads no number says under its field.
pub(crate) const NOT_MEASURED: &str = "not measured: the mate's poses do not evaluate here";

/// **A placement editor's value row**: its freedom's
/// [`placement_number`] over `row`'s formula, and — where the freedom
/// reads no number where the copy stands — [`NOT_MEASURED`] under it.
/// Answers what was entered ([`placement_number`]).
pub(crate) fn placement_value_row(
    ui: &mut egui::Ui,
    held: &mut PlacementFields,
    reads: PlacementReads<'_>,
    (name, row): (&'static str, &crate::placement::ValueRow),
    again: Option<String>,
    notices: &mut Vec<frame::Message>,
) -> Option<Result<Formula, RefusedNumber>> {
    let (typed, _) = placement_number(
        ui,
        held,
        PlacementNumber {
            field: PlacementField::Value(row.coord.clone()),
            name,
            by: &row.by,
            dimension: row.coord.dimension(),
            hover: None,
            again,
        },
        reads,
        |text| crate::placement::typed_value(reads.doc, row.coord.clone(), text),
        notices,
    );
    if row.from == crate::placement::ValueFrom::Unmeasured {
        crate::widgets::message(ui, NOT_MEASURED);
    }
    typed
}

/// **A value the bundle drops, said whole** ([`crate::props::Equation`]):
/// `<freedom> = <formula> = <value>` where an expression drives it,
/// read under `reading`, and `<freedom> = <value>` where it is literal.
pub(crate) fn dropped_equation(
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    reading: Option<(
        &pncad::document::Doc<pncad::document::ProfileProgram>,
        Notation,
    )>,
    row: &crate::placement::ValueRow,
) -> String {
    let written = crate::placement::value_text(doc, &row.by);
    match reading {
        Some((landed, notation)) => crate::props::formula_equation(
            landed,
            &row.by,
            Some(row.coord.name()),
            &written,
            notation,
        )
        .to_string(),
        None => crate::props::Equation {
            name: Some(row.coord.name()),
            expression: None,
            value: written,
        }
        .to_string(),
    }
}

/// **What `proposal` lets go of, said as it lands**
/// ([`crate::placement::PlacementProposal::lets_go`]): each number or
/// formula by the name of what it set, and each variable that a side read
/// by name; `None` where nothing goes.
fn goes_said(
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    notation: Notation,
    proposal: &crate::placement::PlacementProposal,
) -> Option<String> {
    let said: Vec<String> = (proposal.lets_go(doc).into_iter())
        .map(|(name, by)| {
            let written = crate::placement::value_text(doc, by);
            crate::props::formula_equation(doc, by, Some(name), &written, notation).to_string()
        })
        .chain((proposal.names_gone.iter()).filter_map(|&var| Some(doc.var_name(var)?.to_string())))
        .collect();
    let said = said.join(", ");
    (!said.is_empty()).then(|| {
        ToolKind::Place.says(&format_args!(
            "these no longer set where the copy stands: {said}"
        ))
    })
}

/// Whether the reading at `nth` is the last of `off_target` in its space,
/// the panel's order: where what is said of the space stands.
fn last_in_its_space(
    off_target: &[(crate::placement::Reading, pncad::document::VarId)],
    nth: usize,
) -> bool {
    let (_, space) = off_target[nth];
    off_target[nth + 1..]
        .iter()
        .all(|(_, other)| *other != space)
}

/// **A mate row's offset row** (DESIGN `[placement.mates]`: a standoff
/// is a construction on the target, never a value): a length
/// ([`placement_number`]) saying how far the row's `to` stands off along
/// the outward direction of the pose it is read off
/// ([`crate::placement::MateRow::offset_role`]). A row with no offset stands off
/// by the constant `0`, and a lone `0` entered takes the offset off.
/// Drawn for a row whose kind takes an offset; answers the offset
/// entered ([`placement_number`]), and whether the caret entered the
/// field or a drag of it began.
pub(crate) fn mate_offset_row(
    ui: &mut egui::Ui,
    held: &mut PlacementFields,
    reads: PlacementReads<'_>,
    row: &crate::placement::MateRow,
    again: Option<String>,
    notices: &mut Vec<frame::Message>,
) -> (Option<Result<Option<Formula>, RefusedNumber>>, bool) {
    let Some(role) = row.offset_role() else {
        return (None, false);
    };
    let field = PlacementField::Offset(row.key());
    offset_number(
        ui,
        held,
        reads,
        (field, "offset", role, row.offset()),
        again,
        notices,
    )
}

/// An offset's number, `by`, along `role` of what it stands off
/// ([`mate_offset_row`]).
fn offset_number(
    ui: &mut egui::Ui,
    held: &mut PlacementFields,
    reads: PlacementReads<'_>,
    (field, name, role, by): (
        PlacementField,
        &'static str,
        pncad::document::pose::PoseRole,
        Option<&Formula>,
    ),
    again: Option<String>,
    notices: &mut Vec<frame::Message>,
) -> (Option<Result<Option<Formula>, RefusedNumber>>, bool) {
    let hover = match role {
        pncad::document::pose::PoseRole::Normal | pncad::document::pose::PoseRole::Plane => {
            "how far `to` stands off along its face's outward normal"
        }
        pncad::document::pose::PoseRole::Axis => {
            "how far `to` stands off along its axis, the way the arrow on it points"
        }
        _ => "how far `to` slides along its frame's z, its edge's line",
    };
    let none = Formula::zero(Dimension::Length);
    let (typed, entered) = placement_number(
        ui,
        held,
        PlacementNumber {
            field,
            name,
            by: by.unwrap_or(&none),
            dimension: Dimension::Length,
            hover: Some(hover),
            again,
        },
        reads,
        |text| Ok(crate::placement::typed_offset(reads.doc, text)?.unwrap_or_else(|| none.clone())),
        notices,
    );
    (
        typed.map(|typed| typed.map(|by| Some(by).filter(|by| !by.is_zero()))),
        entered,
    )
}

/// **The "Add part" chooser's window**, as wide as the pane its door
/// is drawn in (`opener`) and never under
/// [`crate::widgets::message_floor`], and kept inside `room`, the
/// floating windows' place below the toolbar.
///
/// The width is given rather than left to egui's own default for a
/// window, because it is what every sentence in the chooser wraps at:
/// the chooser answers the pane that opened it, so it lays its
/// sentences out the way that pane would.
///
/// **Pinned, every frame**, as both the least and the most the window
/// may be. A `default_width` alone is read once per session — egui
/// persists a window's size under its id and only ratchets it up from
/// there — so a chooser reopened after the pane narrowed would keep
/// the old width. Pinning also follows a pane resized while the
/// chooser is open.
fn part_window(opener: &egui::Ui, room: egui::Rect) -> egui::Window<'static> {
    let width = opener
        .available_width()
        .max(crate::widgets::message_floor(opener));
    crate::app::Floating::AddPart
        .window(room)
        .collapsible(false)
        .resizable(false)
        .min_width(width)
        .max_width(width)
}

/// **What a click in the chooser asks for.**
#[derive(Clone, Debug)]
enum PartPick {
    /// An instance of the entry's part.
    Add(PartEntry),
    /// The entry's own document opened, where the act that makes it a
    /// part is.
    Open(std::path::PathBuf),
}

/// **One part the chooser offers**: its pick button and file name on
/// one line, the document's id on the name's hover. Answers what was
/// clicked.
///
/// The file name is a NAME, not a sentence, so it does not wrap: it is
/// drawn whole or, in a window narrower than it, elided — egui's own
/// truncation. It is the user's and nothing here bounds it, which is
/// why it is not the button's label: a button lays its text out on one
/// line at any width, and the window would take that width. The file
/// name is what a reader picks by (`crate::parts::catalogue` sorts on
/// it); the id, on hover, tells two same-named files apart.
///
/// An entry that cannot be picked stays VISIBLE and disabled, its
/// reason in plain view under it — the op's own refusal, read off the
/// entry, not minted here — and, where the act is in that document
/// ([`Unpickable::NoProduct`]), **Open** beside the reason.
fn part_entry(ui: &mut egui::Ui, theme: &Theme, entry: &PartEntry) -> Option<PartPick> {
    let refusal = entry.refusal();
    let mut pick = None;
    ui.horizontal(|ui| {
        if crate::app::refusable_button(ui, PICK_PART, refusal.as_ref()) {
            pick = Some(PartPick::Add(entry.clone()));
        }
        ui.add(egui::Label::new(entry.file_name()).truncate())
            .on_hover_text(entry.id.to_string());
    });
    if let Some(refusal) = &refusal {
        crate::widgets::message_toned(ui, crate::shown(refusal), theme, Tone::Advisory);
        if matches!(entry.unpickable, Some(Unpickable::NoProduct))
            && ui
                .button(format!("{OPEN_PART} {}", entry.file_name()))
                .on_hover_text("open that document in this window, in place of this one")
                .clicked()
        {
            pick = Some(PartPick::Open(entry.path.clone()));
        }
    }
    pick
}

/// **A `.pncad` file that does not read as a document**, as the chooser
/// lists it: as [`part_entry`] lists a document that does not load —
/// its `add` disabled, its name, and the store's refusal in plain view —
/// so one damaged file costs its own row and not the listing.
fn unread_entry(ui: &mut egui::Ui, theme: &Theme, file: &UnreadFile) {
    let refusal = file.refusal();
    ui.horizontal(|ui| {
        crate::app::refusable_button(ui, PICK_PART, Some(&refusal));
        ui.add(egui::Label::new(file.file_name()).truncate());
    });
    crate::widgets::message_toned(ui, crate::shown(&refusal), theme, Tone::Advisory);
}

/// What [`part_entry`]'s pick button says.
const PICK_PART: &str = "add";

/// What the button that opens an entry's document says, before its file
/// name.
pub(crate) const OPEN_PART: &str = "Open";

/// What the button that opens the part chooser says.
pub(crate) const ADD_PART: &str = "Add part…";

/// What the extrude button says, before the selected profile's name.
pub(crate) const EXTRUDE: &str = "Extrude";

/// The button that inserts an empty profile.
pub(crate) const NEW_PROFILE: &str = "New profile";

/// The button that inserts a path, which the profile editor then fills
/// ([`ViewerBehavior::new_path_ui`]).
pub(crate) const NEW_PATH: &str = "New path";

/// What [`NEW_PATH`] says on hover: what a path is for.
const NEW_PATH_HOVER: &str =
    "a chain of straight and curved legs, open at its end, that a sweep carries a profile along";

crate::vocab::vocabulary! {
    /// **The buttons that insert a datum** (D10 `[placement.datums]`),
    /// in the row's order, each the kind of the placement editor's first
    /// mate row ([`NewDatum::kind`]).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum NewDatum {
        /// A datum whose editor opens on a plane row.
        Plane = "New plane",
        /// A datum whose editor opens on an axis row.
        Axis = "New axis",
        /// A datum whose editor opens on a frame row.
        Frame = "New frame",
    }

    /// Every button, with its label.
    pub(crate) const ALL;
}

impl NewDatum {
    /// The kind of the mate row the datum's editor opens with.
    pub(crate) fn kind(self) -> pncad::document::VarKind {
        match self {
            Self::Plane => pncad::document::VarKind::Plane,
            Self::Axis => pncad::document::VarKind::Axis,
            Self::Frame => pncad::document::VarKind::Frame,
        }
    }
}

/// What the revolve button says: it opens the pick of the axis
/// ([`ToolKind::RevolveAxis`]).
pub(crate) const REVOLVE: &str = "Revolve…";

/// What the screw button says: it opens the pick of the axis
/// ([`ToolKind::ScrewAxis`]).
pub(crate) const SCREW: &str = "Screw…";

/// What the sweep tool's door says beside a selected profile or path,
/// with Extrude and Revolve; the Add menu's says the tool's name.
pub(crate) const SWEEP: &str = "Sweep…";

crate::vocab::vocabulary! {
    /// **The tube buttons**, in the rows' order: each inserts a solid
    /// tube ([`SessionOp::AddTube`]) or a hollow one
    /// ([`SessionOp::AddHollowTube`]), different node kinds, with a full
    /// ring or an arc for its window. Both choices are made here because
    /// no edit re-writes either.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum NewTube {
        /// A solid tube, the full ring.
        Ring = "New ring tube",
        /// A solid tube, an arc of the ring, wedge caps closing its ends.
        Elbow = "New elbow tube",
        /// A hollow tube, the full ring.
        HollowRing = "New hollow ring tube",
        /// A hollow tube, an arc of the ring.
        HollowElbow = "New hollow elbow tube",
    }

    /// Every button, with its label.
    pub(crate) const ALL;
}

impl NewTube {
    /// Whether the button's tube is hollow: a `Node::HollowTube`, not a
    /// `Node::Tube`.
    fn hollow(self) -> bool {
        matches!(self, Self::HollowRing | Self::HollowElbow)
    }

    /// Whether the button's tube is a full ring rather than an arc.
    fn full(self) -> bool {
        matches!(self, Self::Ring | Self::HollowRing)
    }

    /// The kind noun of the node the button mints, which its label
    /// counts by.
    fn noun(self) -> &'static str {
        if self.hollow() {
            HOLLOW_TUBE_NOUN
        } else {
            TUBE_NOUN
        }
    }

    /// What the button's hover says: the tube it inserts, and that its
    /// kind is for good.
    fn hover(self) -> &'static str {
        match self {
            Self::Ring => {
                "a full torus about its own z axis; its two radii are its rows \
                 once it is made, and it stays whole: no edit makes it an elbow"
            }
            Self::Elbow => {
                "a quarter of a torus about its own z axis, its two ends capped \
                 flat; its radii and the angles its ends stand at are its rows once \
                 it is made, and it stays an elbow: no edit makes it whole"
            }
            Self::HollowRing => {
                "a full torus about its own z axis whose section is an annulus a \
                 wall thick; its radii and its wall are its rows once it is made, \
                 and it stays whole and hollow: no edit makes it an elbow or \
                 fills it"
            }
            Self::HollowElbow => {
                "a quarter of a torus about its own z axis, its section an annulus \
                 a wall thick and its two ends capped flat; its radii, its wall and \
                 the angles its ends stand at are its rows once it is made, and it \
                 stays a hollow elbow: no edit makes it whole or fills it"
            }
        }
    }
}

/// An elbow's window as inserted, radians: a quarter turn from the
/// tube's own `x`.
const DEFAULT_ELBOW_WINDOW: [f64; 2] = [0.0, core::f64::consts::FRAC_PI_2];

/// The hover of the way from a combine to the placement in its way: the
/// editor stands in the boolean tool's place, and gives it back.
const EDITING_KEEPS_THE_PICKS: &str =
    "opens the placement editor; the boolean tool comes back with its picks when it closes";

/// The form's latch for the face the profile is drawn on, on its chart.
pub(crate) const ON_THE_FACE: &str = "on";

/// What the `on` latch is, on its hover.
const ON_THE_FACE_HOVER: &str = "the planar face, or the datum, the new profile is drawn on";

/// The form's optional latch for a face the profile traces.
pub(crate) const TRACE_FACE: &str = "trace (optional)";

/// What the `trace` latch is, on its hover.
const TRACE_FACE_HOVER: &str = "a second face: the new profile's loop starts along the line where \
     it crosses the face drawn on";

/// What the profile-on-a-face form says while a curved face is
/// selected, which it does not latch
/// ([`crate::onface::OnFaceTool::curved`]).
pub(crate) const CURVED_FACE_PICKED: &str =
    "the face picked is curved: a profile is drawn on a flat face";

/// What the profile-on-a-face form says when it opens on a selected
/// flat face, which it latches as the face drawn on.
pub(crate) const SELECTED_FACE_LATCHED: &str = "drawing on the selected face";

/// What the profile-on-a-face form says when it opens on a selected
/// datum, which it latches as the datum drawn on.
pub(crate) const SELECTED_DATUM_LATCHED: &str = "drawing on the selected datum";

/// What a latch button says on its hover while no face is selected.
const PICK_A_FACE_FIRST: &str = "click a face in the viewport first";

/// What the `on` latch's button says on its hover while nothing it takes
/// is selected.
const PICK_A_FACE_OR_DATUM_FIRST: &str = "click a face or a datum in the viewport first";

/// What the button that lets the form's face to trace go says.
pub(crate) const TRACE_NOTHING: &str = "trace nothing";

/// The highest crossing the traced path's row offers: a line meets a
/// quadric's trace twice and a torus's four times, so a count past this
/// names a crossing no piece makes.
const MAX_TRACE_CROSSING: u32 = 4;

/// What a traced path's latch button says: it takes the viewport's face
/// pick.
pub(crate) const USE_THE_PICKED_FACE: &str = "use the picked face";

/// What the `on` latch's button says while a datum is selected: it takes
/// the datum, in place of a face.
pub(crate) const USE_THE_PICKED_DATUM: &str = "use the picked datum";

/// **What the selection is, where it is a pick and not a face** — the
/// profile-on-a-face form's word for a pick it cannot draw on: a click
/// near a face's boundary picks its edge.
fn not_a_face(selection: &Selection) -> Option<&'static str> {
    match selection {
        Selection::Edge(_) => Some("an edge"),
        Selection::Vertex(_) => Some("a vertex"),
        Selection::None
        | Selection::Node(_)
        | Selection::Body(_)
        | Selection::Variable(_)
        | Selection::Face(_) => None,
    }
}

/// What the Place tool asks of a piece of a placed `⊔` that stands
/// through several placements.
const WHICH_PLACEMENT: &str =
    "this piece is placed within its group, and the group is placed too: choose what to move";

/// **What the placement editor says of a new mate row with a seat
/// still empty** ([`PlacementEditor::incomplete`]): the bundle leaves it
/// out, so the rest of the draft commits without it.
pub(crate) const INCOMPLETE_MATE: &str = "incomplete: not part of the placement yet";

/// What a mate row struck out of the draft says until its removal lands.
pub(crate) const REMOVED: &str = "removed";

/// The label on the button that puts a removed mate row back.
pub(crate) const PUT_BACK: &str = "put back";
/// What the sweep panel says of its picks.
const SWEEP_PICKS: &str = "pick a profile, and the path that carries it, by their outlines or in \
     the recipe graph, in either order. The body starts at the profile's own origin, square to \
     it, wherever the path is drawn. No path yet? New path, in the Add menu, makes one and closes \
     this tool: it opens again, holding the path, from the path's Sweep… button";

/// What the shell panel says of its picks.
const SHELL_PICKS: &str = "pick the faces to open, in the order they open, on one body: a picked \
     face picked again closes, and picked once more opens last. Or pick the body alone in the recipe \
     graph for a sealed hollow. Its wall is read off the body, and is its row once made";

/// What the draft panel says of its picks.
const DRAFT_PICKS: &str = "pick the neutral plane first, a face or a datum: the part keeps its size \
     there. Then pick the walls to lean, on one body. A face picked again is let go. The angle is the \
     draft's row once made";

/// What the assertion panel says of the picks of a claim about a mould: a
/// release's, then a least draft's.
const MOULD_PICKS: [&str; 2] = [
    "add an assertion: pick the face or datum that the pull is square to, then, where that is not \
     on the part, any face of the part",
    "add an assertion: pick the face or datum that the pull is square to, then the faces that must \
     lean, on one body. A face picked again is let go",
];

/// What the split panel says of its picks.
const SPLIT_PICKS: &str = "pick a face: its body is split along its plane — pick another face to \
     cut along that one; a box picked in the graph re-picks the body";

/// The kind nouns of the nodes the other forms with no [`ToolKind`] create —
/// `node_kind_noun`'s words, which a proposed label counts by.
/// `creation_nouns` (below) holds the profile's, the extrude's, the
/// revolve's, the datum's and the part chooser's to the node their op
/// mints.
const PATH_NOUN: &str = "Path";
const EXTRUDE_NOUN: &str = "Extrude";
const REVOLVE_NOUN: &str = "Revolve";
const SCREW_NOUN: &str = "Screw";

/// The axis tool's button that turns about a line of its own: the
/// profile's y axis moved clear of the profile ([`new_axis_x`]), or for an
/// outline that rises along its x, that one.
pub(crate) const NEW_AXIS_LINE: &str = "New axis line";

/// The axis tool's button that makes a screw across its profile, about a
/// line square to it: a bar that twists.
pub(crate) const TWIST_IN_PLACE: &str = "Twist in place";

/// What the screw button makes, as its hover says it.
const SCREW_HOVER: &str = "a spring or a screw thread: turned about a line, and carried along it \
     as it turns. A closed profile is a spring's wire, and a path is one turn of a rod's outline";

/// How many of a profile's widths a new axis line is clear of it: a
/// revolve's ring by one, and a spring's wire by more, since a screw as
/// near its axis as its wire is thick is steep there.
const RING_CLEAR: f64 = 1.0;
const SPRING_CLEAR: f64 = 3.0;
const DATUM_NOUN: &str = "Datum";
const TUBE_NOUN: &str = "Tube";
const HOLLOW_TUBE_NOUN: &str = "Hollow tube";

/// The kind noun of the node a part chooser's pick mints, which its
/// label is not counted by ([`nodes::proposed_instance_label`]).
#[cfg(test)]
pub(crate) const INSTANCE_NOUN: &str = "Instance";

/// The create bar's menu of what makes a body out of nothing.
pub(crate) const ADD_FEATURE: &str = "Add";

/// The create bar's menu of the tools that take bodies that exist and
/// make another one.
pub(crate) const COMBINE_BODIES: &str = "Combine";

/// The create bar's menu of the tools that reshape a body that exists:
/// the blend tool, on its edges, and the shell and draft tools, on its
/// faces.
pub(crate) const RESHAPE_BODY: &str = "Reshape";

/// The create bar's menu of the tools that place a body: an instance
/// of another document, and the Place tool (the placement editor).
pub(crate) const ASSEMBLE_PARTS: &str = "Assemble";

/// The create bar's menu of the tools that record a requirement the
/// geometry is checked against.
pub(crate) const REQUIREMENTS: &str = "Require";

/// What Extrude and Revolve wait for while no profile is selected.
pub(crate) const WAITS_FOR_A_PROFILE: &str = "select a profile with a loop";

/// What Screw waits for while neither is selected.
const WAITS_FOR_A_SECTION: &str = "select a profile with a loop, or a path";

/// What Extrude and Revolve wait for on a profile with no loop.
pub(crate) const PROFILE_HAS_NO_LOOP: &str = "the profile has no loop yet: add one in its editor";

/// **The chooser's answer, drawn**: the directory it read, then the
/// parts on offer or what it has to say instead — and the entry that
/// was clicked, when one was.
///
/// How loud the answer is, is the chooser's to say
/// ([`PartChooser::tone`]), read once for the two arms that draw a
/// sentence rather than a list.
///
/// A chooser with no directory draws no header line: it has refused
/// for exactly that reason ([`crate::session::Refusal::NoDocumentDirectory`],
/// minted from the same resolver its directory is), and a quiet "no
/// directory" above the loud refusal would be one fact in two voices.
///
/// A free function over the `Ui` so a headless drive can reach it
/// (`crate::pane::headless`).
fn part_listing(ui: &mut egui::Ui, theme: &Theme, chooser: &PartChooser) -> Option<PartPick> {
    if let Some(dir) = chooser.dir() {
        crate::widgets::message_toned(
            ui,
            format!("parts in {}", dir.display()),
            theme,
            Tone::Advisory,
        );
    }
    let mut chosen = None;
    match chooser.offered() {
        // `PartChooser::tone` says why a folder that lost the open
        // document's own file is loud. The sentence says it to the
        // reader.
        Ok(entries) if entries.is_empty() && chooser.unread().is_empty() => {
            crate::widgets::message_toned(
                ui,
                if chooser.own_file_gone() {
                    "this directory holds no documents at all — not even the open document's \
                     own file, which has gone from it"
                } else {
                    "this directory holds no other document to add as a part"
                },
                theme,
                chooser.tone(),
            );
        }
        Ok(entries) => {
            for entry in &entries {
                if let Some(pick) = part_entry(ui, theme, entry) {
                    chosen = Some(pick);
                }
            }
            for file in &chooser.unread() {
                unread_entry(ui, theme, file);
            }
        }
        // The refusing layer's own sentence — the store's or the
        // directory rule's — never one composed here.
        Err(refusal) => {
            crate::widgets::message_toned(ui, crate::shown(&refusal), theme, chooser.tone());
        }
    }
    chosen
}

/// **What a creation tool's commit does at the click**, once nothing
/// withholds it: the op, formed then from the drafts and the notation.
/// Most tools form theirs every frame ([`formed`]); the pattern tool
/// measures its spacing off the body, so it defers that to the click.
pub(crate) type ClickWork<'a> =
    Box<dyn FnOnce(&Drafts, Notation) -> Result<SessionOp, CommitFault> + 'a>;

/// **An op formed before the click**, as the work a commit row takes.
pub(super) fn formed<'a>(
    op: Result<SessionOp, impl Into<CommitFault>>,
) -> Result<ClickWork<'a>, CommitFault> {
    let op = op.map_err(Into::into)?;
    Ok(Box::new(move |_, _| Ok(op)))
}

/// **The profile's extent**, `[min, max]` in metres in its own
/// coordinates, from its value ([`crate::sketch::extent`]). `None` for a
/// value that is no profile's, or a profile with no loops.
pub(super) fn profile_extent(value: &pncad::document::NodeValue<f64>) -> Option<[[f64; 2]; 2]> {
    let pncad::document::ValuePayload::Profile(profile) = &value.payload else {
        return None;
    };
    crate::sketch::extent(&profile.validated)
}

/// **The depth an extrude is inserted at**: a quarter
/// ([`crate::sketch::SCALED_SHARE`]) of the profile's longer side
/// (`extent`), at one figure in `unit`, so a plate comes
/// out as a plate whatever its size and its depth row reads like a
/// number a person typed. Where there is no extent (a profile that draws
/// nothing), [`crate::sketch::NOTHING_DRAWN`].
///
/// # Errors
///
/// A depth whose figure is not finite in `unit`.
fn extrude_distance(
    extent: Option<[[f64; 2]; 2]>,
    unit: pncad::quantity::LengthUnit,
) -> Result<Formula, DimensionError> {
    let depth = extent
        .and_then(crate::sketch::longer_side)
        .map_or(crate::sketch::NOTHING_DRAWN, |side| {
            crate::sketch::SCALED_SHARE * side
        });
    crate::props::one_figure_length(depth, unit, crate::props::Rounding::Nearest)
}

/// **The x of a new axis line**, written in the working unit,
/// for a profile whose x extent in that unit is `lo..hi`: at least `clear`
/// of the extent's widths left of it, rounded outward (further left) to a
/// multiple of the power of ten below that width, so the slot reads
/// like a number a person typed.
///
/// The line runs along the profile's `+y` ([`NEW_AXIS_LINE`]). `sweep::revolve` sweeps the side a quarter turn
/// clockwise of the heading, which for `+y` is `+x`, so every point of
/// the profile lies on it, at least one width clear. An axis on the
/// extent's edge would make a solid of a rectangle but refuse a circle
/// (an arc tangent to the axis) or a polygon touching it at one vertex;
/// clear of it, every profile with loops revolves into a ring.
fn new_axis_x(lo: f64, hi: f64, clear: f64) -> Option<f64> {
    let width = hi - lo;
    if !(width.is_finite() && width > 0.0 && lo.is_finite()) {
        return None;
    }
    let clear = lo - clear * width;
    #[allow(clippy::cast_possible_truncation)]
    let exponent = libm::log10(width).floor() as i32;
    let nearest = crate::props::round_at(clear, exponent);
    let x = if nearest > clear {
        crate::props::round_at(nearest - 10_f64.powi(exponent), exponent)
    } else {
        nearest
    };
    x.is_finite().then_some(x)
}

/// **The tube a tube row's button commits**, its sizes read off what is
/// drawn (`across`, the longer side of it, metres), each at one figure of
/// `notation`'s length unit rounded down: its spine's radius a quarter
/// ([`crate::sketch::SCALED_SHARE`]) of that, or
/// [`crate::sketch::NOTHING_DRAWN`] with nothing drawn, its section's a
/// quarter of its spine's, and a hollow one's wall a quarter of its
/// section's.
pub(crate) fn tube_op(
    notation: Notation,
    button: NewTube,
    across: Option<f64>,
) -> Result<SessionOp, DimensionError> {
    use crate::sketch::SCALED_SHARE;
    let round =
        |metres| crate::props::one_figure(metres, notation.length, crate::props::Rounding::Down);
    let major = round(across.map_or(crate::sketch::NOTHING_DRAWN, |side| SCALED_SHARE * side));
    let minor = round(SCALED_SHARE * major);
    let window = if button.full() {
        pncad::document::TubeWindow::Full
    } else {
        let [t0, t1] = DEFAULT_ELBOW_WINDOW;
        pncad::document::TubeWindow::Arc {
            t0: notation.angle_literal(t0)?,
            t1: notation.angle_literal(t1)?,
        }
    };
    let major_radius = notation.length_literal(major)?;
    let minor_radius = notation.length_literal(minor)?;
    Ok(if button.hollow() {
        SessionOp::AddHollowTube {
            major_radius,
            window,
            minor_radius,
            wall: notation.length_literal(round(SCALED_SHARE * minor))?,
        }
    } else {
        SessionOp::AddTube {
            major_radius,
            window,
            minor_radius,
        }
    })
}

impl ViewerBehavior<'_> {
    /// The creation sections, each behind its own header and each tool
    /// or form in it behind its own button, so the pane at rest is the
    /// headers. A form whose op takes the selection is not here: it is
    /// drawn beside the selection while its op admits it
    /// ([`Self::outline_acts_ui`]). Each form is minimal — its few required
    /// fields with sensible defaults — and emits exactly one creation
    /// op; the property panel is the editor for everything after the
    /// insert — for a profile, through this section's own path editor
    /// opened on the node ([`Self::edit_profile_ui`]).
    pub(crate) fn create_bar_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            crate::widgets::menu(ui, ADD_FEATURE, |ui| {
                self.new_profile_ui(ui);
                self.tool_door(ui, ToolKind::ProfileOnFace);
                self.new_path_ui(ui);
                self.extrude_revolve_buttons(ui);
                self.screw_button(ui);
                ui.separator();
                self.new_datum_ui(ui);
                self.new_tube_ui(ui);
                ui.separator();
                self.tool_door(ui, ToolKind::Loft);
                self.tool_door(ui, ToolKind::Sweep);
            });
            // Everything above makes a body out of nothing; everything
            // here takes bodies that exist and makes another one.
            crate::widgets::menu(ui, COMBINE_BODIES, |ui| {
                self.tool_door(ui, ToolKind::Boolean);
                self.tool_door(ui, ToolKind::Split);
                self.tool_door(ui, ToolKind::Mirror);
                self.tool_door(ui, ToolKind::Pattern);
                // Beside the pattern it reads: a projection takes ONE
                // body out of a split's or a pattern's several.
                self.tool_door(ui, ToolKind::Part);
            });
            // A body that exists, reshaped where its picks say — the
            // blend at its edges, the shell at the faces it opens, the
            // draft at the walls it leans.
            crate::widgets::menu(ui, RESHAPE_BODY, |ui| {
                self.tool_door(ui, ToolKind::Blend);
                self.tool_door(ui, ToolKind::Shell);
                self.tool_door(ui, ToolKind::Draft);
            });
            // The tools that place a body: an instance of a part, and
            // the Place tool, the placement editor.
            crate::widgets::menu(ui, ASSEMBLE_PARTS, |ui| {
                self.add_part_door(ui);
                self.tool_door(ui, ToolKind::Place);
            });
            // A recorded claim the geometry is checked against, which
            // makes no body.
            crate::widgets::menu(ui, REQUIREMENTS, |ui| {
                self.tool_door(ui, ToolKind::Assertion);
            });
        });
    }

    /// **The open tool, in the inspector's first rows**: its prompt, its
    /// picks and its commit — one dispatch on which tool is open.
    pub(crate) fn open_tool_ui(&mut self, ui: &mut egui::Ui, open: ToolKind) {
        match open {
            ToolKind::Place => self.place_tool_ui(ui),
            ToolKind::Boolean => self.boolean_tool_ui(ui),
            ToolKind::Split => self.split_tool_ui(ui),
            ToolKind::Pattern => self.pattern_tool_ui(ui),
            ToolKind::Blend => self.blend_tool_ui(ui),
            ToolKind::Part => self.projection_tool_ui(ui),
            ToolKind::Mirror => self.mirror_tool_ui(ui),
            ToolKind::Assertion => self.assertion_tool_ui(ui),
            ToolKind::Loft => self.loft_tool_ui(ui),
            ToolKind::Sweep => self.sweep_tool_ui(ui),
            ToolKind::Shell => self.shell_tool_ui(ui),
            ToolKind::Draft => self.draft_tool_ui(ui),
            ToolKind::Repick => self.repick_tool_ui(ui),
            ToolKind::RevolveAxis | ToolKind::ScrewAxis => self.axis_tool_ui(ui),
            ToolKind::ProfileOnFace => self.profile_on_face_ui(ui),
        }
    }

    /// **The assertion tool's panel** — "add an assertion": its two
    /// seats, a body or a face each, held as picks
    /// ([`crate::combine::AssertionTool`]); the measure and how it is
    /// bounded; and the one committed edit, which writes the claim
    /// through the document's own door.
    pub(crate) fn assertion_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.assertion().cloned() else {
            return;
        };
        // A measure between two seats reads faces, edges and vertices,
        // never a body; a clearance takes a body picked in the graph, and
        // a count of solids reads one.
        let prompt = match (
            self.drafts.assertion_measure.verb(),
            self.drafts.assertion_measure.seats(),
        ) {
            (None, 0) => {
                MOULD_PICKS
                    [usize::from(self.drafts.assertion_measure == AssertionMeasure::LeastDraft)]
            }
            (None, _) => {
                "add an assertion: pick a face in the picture, or a body in the recipe graph, for each of its two seats"
            }
            (Some(_), 1) => "add an assertion: pick a body in the recipe graph for its one seat",
            (Some(_), _) => {
                "add an assertion: pick a face in the picture for each of its two seats"
            }
        };
        // What the measure asks for, which changes with it.
        super::hold::block(ui, "tool_prompt", |ui| {
            crate::widgets::message(ui, ToolKind::Assertion.says(&prompt))
        });
        picks_line_ui(
            ui,
            ("line", 0),
            &tool.line(frame::landed_speaker(self.session.landed_pair())),
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        let reads = self.session.pair_reads(&tool);
        assertion_claim_rows(ui, &self.theme, self.drafts, &tool, &reads);
        let measure = self.drafts.assertion_measure;
        // The next pick goes where the choice just drawn reads it.
        self.tools
            .asks(self.session.doc(), measure, self.session.evaluation());
        super::hold::block(ui, "assertion inserted", |ui| {
            let bounded = |at: &str| {
                format!(
                    "inserted {} {at}; both are then rows of the requirement",
                    crate::combine::shape_label(tool.relation().into()),
                )
            };
            let inserted = match measure {
                AssertionMeasure::Solids => bounded("1"),
                AssertionMeasure::Clearance
                | AssertionMeasure::Gap
                | AssertionMeasure::Distance => bounded("contact"),
                AssertionMeasure::Releases => {
                    "inserted for the whole body; its pull is then a row of the requirement"
                        .to_owned()
                }
                AssertionMeasure::LeastDraft => {
                    "inserted at a usual draft; the angle is then a row of the requirement"
                        .to_owned()
                }
            };
            crate::widgets::message_toned(ui, inserted, &self.theme, Tone::Advisory)
        });
        let draft = crate::drafttool::default_angle(self.notation.angle);
        let work = (self.notation.length_literal(0.0))
            .and_then(|contact| Ok((contact, draft?)))
            .map_err(CommitFault::from)
            .and_then(|(contact, draft)| {
                if let Some(why) = tool.unmeasured(measure, &reads) {
                    return Err(CommitFault::Unmeasured(why));
                }
                let claim = measure.claim(tool.relation(), measure.at(contact, draft));
                if !measure.is_of_a_mould() {
                    return formed(tool.op(claim));
                }
                self.read_flat(tool.mould().and_then(|mould| mould.pull_face()))?;
                self.judged(tool.op_over(claim, self.session.evaluation()))
            });
        let held = tool.mould().map(|mould| {
            let pull = usize::from(mould.pull().is_some());
            (pull + mould.faces().picks().len(), Picked::Moulded)
        });
        if self.tool_commit_row(ui, ToolKind::Assertion, held, work) {
            self.tools.clear_picks();
        }
        if measure == AssertionMeasure::LeastDraft {
            after_a_later_edit(ui, crate::mouldtool::FREEZE_NOTE);
        }
    }

    /// **The Place tool's panel, the placement editor**: what it is
    /// doing ([`PlacementEditor::prompt`]), the half a split picked whole
    /// waits for, the placement it edits, one line per mate row (its
    /// kind, its sense, its seats, whether it is removed, and whether it is
    /// incomplete), the value rows the live mates leave, why a held draft
    /// is pending where no row says it, and the control that discards it. Each change is offered to the
    /// document's door as it is made ([`PlacementEditor::offer`]) and, taken,
    /// queued as one `SetBundle`; nothing waits on an Apply. Close closes
    /// the editor: its landed changes stay, and a held draft goes with it,
    /// said on the button's hover before and on the line after.
    pub(crate) fn place_tool_ui(&mut self, ui: &mut egui::Ui) {
        // A new row's sense follows the mates before it: kept by the draft
        // before its controls show it.
        if let Some(tool) = self.tools.placement_mut()
            && let Some(landed) = self.session.placement_proposal(tool)
            && let Ok(proposal) = &*landed.proposed
        {
            tool.open_senses(proposal);
        }
        // A CLONE of the tool value, edited here and written back whole
        // when it changed.
        let Some(tool) = self.tools.placement().cloned() else {
            self.drafts.sync_placement_door(None);
            return;
        };
        // Before any field is drawn: text typed under another draft is
        // never shown or committed on this one's rows.
        self.drafts.sync_placement_door(tool.editing());
        let doc = self.session.committed_doc();
        let gone = self.drafts.retain_placement_offsets(&tool, doc);
        self.notices
            .extend(gone.iter().map(crate::offer::TextGone::notice));
        let mut edited = tool.clone();
        // What it is doing changes as it is used: a hold block of its own.
        super::hold::block(ui, "tool_prompt", |ui| {
            crate::widgets::message(
                ui,
                ToolKind::Place.says(&tool.prompt(self.session.committed_doc())),
            )
        });
        let taken = super::hold::block(ui, "place offered", |ui| {
            let doc = self.session.committed_doc();
            let (body, space) = self.tools.place_offered(doc)?;
            let body = pncad::document::BodyRead::plain(body);
            ui.button(format!(
                "Place {} into {}",
                crate::nodes::said_in(doc, &crate::combine::operand_said(doc, &body)),
                crate::spaces::Stands::at(doc, space).name()
            ))
            .clicked()
            .then_some(())
        });
        if taken.is_some() {
            self.tools.take_place_offered(self.session.committed_doc());
            return;
        }
        let waiting = tool
            .awaiting_half()
            .map(|split| (0, crate::nodes::called(self.session.committed_doc(), split)));
        if let Some((_, half)) = half_rows(ui, waiting, &self.theme) {
            // The open tool takes the half itself, as a test drives it;
            // the panel is drawn over what it opened next frame.
            let notices = self.tools.place_half(self.session.committed_doc(), half);
            for notice in &notices {
                self.notices
                    .push(frame::tool_notice(notice, self.session.landed_pair()));
            }
            return;
        }
        // A question a pick raises arrives with it: a hold block.
        super::hold::block(ui, "place ask", |ui| {
            self.place_ask_ui(ui, &tool, &mut edited);
        });
        if let Some(target) = tool.target() {
            let doc = self.session.committed_doc();
            let loaded = tool.loaded_target().cloned();
            // The words are a line of their own, so a long name leaves the
            // choices inside the pane.
            super::hold::block(ui, "place into", |ui| {
                ui.label(format!(
                    "into: {}",
                    crate::placement::said_target(doc, target)
                ));
            });
            crate::widgets::row(ui, |ui| {
                let picking = tool.picking_target();
                if ui
                    .selectable_label(picking, "pick a body")
                    .on_hover_text("the next pick names the space of the body it lands on")
                    .clicked()
                {
                    edited.pick_target();
                }
                let world = pncad::document::VarId::WORLD;
                let named = crate::spaces::Stands::at(self.session.committed_doc(), world).name();
                if ui.button(named).clicked() {
                    edited.set_target(PlaceTarget::space(world));
                }
                if ui.button("a new space").clicked() {
                    edited.set_target(PlaceTarget::NewSpace);
                }
                if let Some(loaded) = loaded.filter(|loaded| loaded != target)
                    && ui.button("where it is").clicked()
                {
                    edited.set_target(loaded);
                }
            });
        }
        let off_target = self
            .session
            .landed_pair()
            .map(|(doc, ev)| tool.off_target(doc, ev))
            .unwrap_or_default();
        let relating = self.session.relating_shown(&tool);
        let removed = RemovedPlace::held(ui.ctx(), &tool);
        let empty = removed.as_ref().map(|removed| removed.among(tool.rows()));
        // Made once every row is drawn: a new row removed leaves the draft
        // at once, and each row's change names it by its place.
        let mut removing = None;
        for (at, row) in tool.rows().iter().enumerate() {
            if let Some(removed) = removed.as_ref().filter(|_| empty == Some(at)) {
                removed.draw(ui);
                if row.key() == removed.row {
                    continue;
                }
            }
            self.whole_mate_ui(ui, &tool, &mut edited, at);
            let drawn = mate_row_frame(ui, tool.active() == Some(at)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                self.mate_row_ui(
                    ui,
                    &tool,
                    &mut edited,
                    (at, row),
                    &off_target,
                    relating.as_ref(),
                )
            });
            // A click anywhere in the row focuses it, but on its sense or
            // its offset, which only touches it.
            let clicked = ui.rect_contains_pointer(drawn.response.rect)
                && ui.input(|input| input.pointer.primary_clicked());
            match drawn.inner {
                RowPress::Remove => removing = Some((at, drawn.response.rect)),
                RowPress::Touch => edited.touch(at),
                RowPress::None if clicked => edited.focus(at),
                RowPress::None => {}
            }
        }
        if let Some(removed) = removed.filter(|_| empty == Some(tool.rows().len())) {
            removed.draw(ui);
        }
        if let (Some((at, rect)), Some(door)) = (removing, tool.door()) {
            let rows = tool.rows();
            RemovedPlace {
                placement: door.placement,
                row: rows[at].key(),
                at,
                live_before: rows[..at].iter().filter(|row| !row.struck()).count(),
                rect,
                blocks: super::hold::blocks_in(ui.ctx(), rect),
            }
            .keep(ui.ctx());
            edited.strike(at, true);
        }
        // A loaded value along a direction or about an axis reads its
        // space too, and is marked the same way.
        for (nth, (reading, space)) in off_target.iter().enumerate() {
            if let crate::placement::Reading::Value(id) = reading {
                let coord = tool
                    .door()
                    .and_then(|door| door.base.constraints.iter().find(|c| c.id == *id))
                    .and_then(|c| c.value())
                    .map_or_else(
                        || "a value".to_owned(),
                        |v| format!("the {} value", v.coord.name()),
                    );
                self.off_target_row(
                    ui,
                    &tool,
                    relating.as_ref(),
                    &mut edited,
                    (&coord, format!("{reading:?}")),
                    (*space, last_in_its_space(&off_target, nth)),
                );
            }
        }
        // A target change leaves the mates reading the space it leaves
        // as written: one button removes them all.
        if let (Some(loaded), Some((doc, ev))) = (tool.loaded_target(), self.session.landed_pair())
            && let Some(old) = crate::placement::PlacementEditor::target_space(loaded)
        {
            let mut read_off: Vec<crate::placement::Reading> = Vec::new();
            for (reading, space) in &off_target {
                if *space == old && !read_off.contains(reading) {
                    read_off.push(*reading);
                }
            }
            let reading = read_off.len();
            if reading > 0 && tool.target() != Some(loaded) {
                // It arrives when a run lands, so it is a block of the
                // hold: a row under a resting pointer stays put.
                let label = crate::spaces::remove_readers(doc, reading, old);
                let struck = super::hold::block(ui, "place strike", |ui| {
                    crate::widgets::losing(ui, "strike", old, |ui| ui.button(label))
                });
                if struck {
                    edited.strike_reading(doc, ev, old);
                }
            }
        }
        self.copy_of_row(ui, &tool);
        if tool.door().is_some() && ui.button("add a mate").clicked() {
            edited.add_mate(tool.active_kind());
        }
        // Read under the draft as this frame's controls left it, the
        // state the offer below reads: one derivation per edit.
        let landed = self.session.placement_proposal(&edited);
        let proposal = landed.as_ref().map(|landed| &*landed.proposed);
        let doc = self.session.committed_doc();
        let coords = proposal.and_then(|proposal| {
            let values = &proposal.as_ref().ok()?.values;
            Some(
                values
                    .iter()
                    .map(|row| row.coord.clone())
                    .collect::<Vec<_>>(),
            )
        });
        let gone = (self.drafts).retain_placement_values(coords.as_deref(), doc);
        self.notices
            .extend(gone.iter().map(crate::offer::TextGone::notice));
        let mut refused = Vec::new();
        match proposal {
            Some(Ok(proposal)) => {
                // Every value row is a field over its formula, with the
                // value an expression reads under the landed document the
                // proposal was read from; what is entered is a change.
                let reading = landed.as_ref().map(|landed| (landed.doc, *self.notation));
                let reads = PlacementReads {
                    placement: proposal.door.placement,
                    doc,
                    landed: landed.as_ref().map(|landed| landed.doc),
                    notation: *self.notation,
                    theme: &self.theme,
                };
                // The rows arrive and leave as the proposal lands: each a
                // hold block, keyed by its freedom.
                for row in &proposal.values {
                    let at = crate::drafts::EntryField::Placed {
                        placement: reads.placement,
                        field: PlacementField::Value(row.coord.clone()),
                    };
                    let again = self.drafts.reenter(&at);
                    let typed = super::hold::block(ui, ("place value", row.coord.name()), |ui| {
                        placement_value_row(
                            ui,
                            &mut self.drafts.placement_fields,
                            reads,
                            (proposal.freedom_said(reads.doc, row), row),
                            again,
                            self.notices,
                        )
                    });
                    match typed {
                        Some(Ok(by)) => edited.type_value(row.coord.clone(), by),
                        Some(Err(error)) => refused.push((at, error)),
                        None => {}
                    }
                }
                for (i, row) in proposal.dropped.iter().enumerate() {
                    super::hold::block(ui, ("place dropped", i), |ui| {
                        crate::widgets::message_toned(
                            ui,
                            ToolKind::Place.says(&format_args!(
                                "drops the value {}: the mates leave no such freedom",
                                dropped_equation(doc, reading, row)
                            )),
                            &self.theme,
                            Tone::Advisory,
                        )
                    });
                }
                super::hold::block(ui, "place retired", |ui| {
                    // Of a change that waits to land: one refused lets go of
                    // nothing.
                    let goes = (proposal.retired.iter())
                        .filter(|row| !crate::placement::constant_zero(doc, &row.by))
                        .count();
                    if goes > 0 && edited.pending().is_none() {
                        ui.weak(format!("{goes} number(s) on freedoms the mates now fix go"));
                    }
                });
            }
            // Said on its row, whose seats say what to pick.
            Some(Err(
                crate::placement::PlacementError::KindDoesNotRead { row, .. }
                | crate::placement::PlacementError::SeatEmpty { row, .. },
            )) if edited.let_go(row.row).is_some() => {
                if let Some(waits) = edited.removal_waits(*row) {
                    super::hold::block(ui, "place removal waits", |ui| {
                        crate::widgets::message_toned(ui, waits, &self.theme, Tone::Advisory)
                    });
                }
            }
            Some(Err(error)) => {
                let error = landed.as_ref().map_or_else(
                    || error.clone(),
                    |landed| error.clone().respoken(landed.doc),
                );
                super::hold::block(ui, "place error", |ui| {
                    crate::widgets::message(ui, ToolKind::Place.refuses(&error).to_string())
                });
            }
            None => {}
        }
        for (field, refused) in refused {
            self.typed_refused(field, refused);
        }
        // **Each change is offered as it is made**, once the document's run
        // has what the draft reads: its bundle is derived against the
        // landed pair, and an edit still evaluating would derive it against
        // the document before it.
        let busy = self.session.run_for_draft(&edited).is_err();
        let formed = if busy {
            None
        } else {
            edited.offer_proposed(
                |tool| self.session.placement_proposal(tool),
                |op| self.session.bundle_door(op),
            )
        };
        // What the change lets go of is said as it lands: the rows that said
        // it are gone with it.
        if formed.is_some()
            && let Some(landed) = self.session.placement_proposal(&edited)
            && let Ok(proposal) = &*landed.proposed
            && let Some(said) = goes_said(landed.doc, *self.notation, proposal)
        {
            self.notices.push(frame::Message::new(
                frame::Subject::Document,
                said,
                frame::Retold::Never,
            ));
        }
        // The viewport draws the draft off the same value; where the
        // draft draws nothing it draws the document, a committed change
        // still landing included (`ViewerApp::placement_preview`).
        let held = edited.draft_standing(
            busy,
            |tool| {
                self.session
                    .placement_proposal(tool)
                    .map(|landed| landed.proposed)
            },
            |op| self.session.bundle_judgement(op),
        );
        // A sentence, drawn as one: a refusal's nodes are links, and a
        // node the document no longer holds is words with its tag on
        // hover (G4).
        let way_out = self.session.way_out(&edited);
        let pending = |rest: Sentence| {
            let mut line = Sentence::from(format!("{PENDING} "));
            line.append(rest);
            line
        };
        let said = match &held {
            crate::placement::HeldDraft::Quiet => None,
            // Each reading of another space has said which two on its row,
            // and the door refuses nothing else of a draft that holds one.
            crate::placement::HeldDraft::Refused(_) if !off_target.is_empty() => None,
            crate::placement::HeldDraft::Refused(refusal) => Some((
                pending(match (&way_out.opposite, &way_out.why) {
                    (Some(opposite), _) => Sentence::from(opposite.to_string()),
                    (None, Some(why)) => Sentence::from(why.to_string()),
                    (None, None) => refusal.said(Speaker::of(self.session.doc()), None),
                }),
                Tone::Actionable,
            )),
            crate::placement::HeldDraft::WaitsUnwritten => Some((
                pending(Sentence::from(
                    "the change waits for the picture to answer the document, and writes no bundle yet: the copy is drawn where the document stands it",
                )),
                Tone::Advisory,
            )),
            crate::placement::HeldDraft::Waits(_) => Some((
                pending(Sentence::from(
                    "the change waits for the picture to answer the document: the copy is drawn where it would stand",
                )),
                Tone::Advisory,
            )),
        };
        // A hold block of its own: it arrives and leaves as the draft is
        // held, over the controls under it.
        let followed = super::hold::block(ui, "tool_pending", |ui| {
            said.and_then(|(sentence, tone)| {
                crate::widgets::sentence(
                    ui,
                    &sentence,
                    self.session.doc(),
                    Some((&self.theme, tone)),
                )
            })
        });
        self.ops.extend(followed.map(SessionOp::Follow));
        // The way out of two mates refused together, where one mate says
        // both: it arrives with the refusal, under it.
        super::hold::block(ui, "place one mate", |ui| {
            if let Some(one) = &way_out.one
                && ui.button(one.label()).on_hover_text(one.hover()).clicked()
            {
                one.put(&mut edited);
                // The draft it leaves is offered by the next frame.
                ui.ctx().request_repaint();
            }
        });
        // Close first on its line, so the discard arriving beside it
        // moves no control.
        let goes = self.leaving_loses(Way::Close);
        let (close, discard) = crate::widgets::row(ui, |ui| {
            let button = ui.button(crate::widgets::CLOSE);
            let close = match goes {
                Some(goes) => button.on_hover_text(goes),
                None => button,
            }
            .clicked();
            let loses =
                edited.closing_loses().is_some() || self.drafts.placement_text_loses().is_some();
            let discard = discard_control(ui, loses);
            (close, discard)
        })
        .inner;
        if discard {
            edited.discard(self.session.committed_doc());
            self.drafts.placement_fields = PlacementFields::default();
        }
        if let Some(op) = formed {
            self.ops.push(op);
        }
        // Written back before the close, so a change this frame's fields
        // made and the door refused is let go of as every other is, said.
        if edited != tool
            && let Some(open) = self.tools.placement_mut()
        {
            *open = edited;
        }
        if close {
            self.tools.close();
        }
        ui.separator();
    }

    /// **What a mate that says several pairs says over them**, drawn before
    /// its first: its number and kind, and the offset of the whole of it,
    /// where it was written with one. Nothing for any other row.
    fn whole_mate_ui(
        &mut self,
        ui: &mut egui::Ui,
        tool: &PlacementEditor,
        edited: &mut PlacementEditor,
        at: usize,
    ) {
        let rows = tool.rows();
        let (row, numbered) = (&rows[at], tool.numbered(at));
        let Some(kind) = row.mate_kind().filter(|_| numbered.pair == Some(1)) else {
            return;
        };
        let (Some(id), Some(door)) = (row.loaded(), tool.door()) else {
            return;
        };
        super::hold::block(ui, ("mate whole", id), |ui| {
            let pairs = rows.iter().filter(|other| other.loaded() == Some(id));
            ui.label(format!(
                "mate {}: {} pairs, held together",
                numbered.mate,
                pairs.count()
            ))
            .on_hover_text(format!(
                "One {kind} mate. The first pair is held exactly, and each one after it says only \
                 what is still open. Pick two more to add a pair; remove one to let go of what it \
                 says."
            ));
        });
        let (Some(role), Some(by)) = (crate::placement::offset_role(kind), tool.whole_offset(at))
        else {
            return;
        };
        let field = PlacementField::WholeOffset(id);
        let entry = crate::drafts::EntryField::Placed {
            placement: door.placement,
            field: field.clone(),
        };
        let again = self.drafts.reenter(&entry);
        let reads = PlacementReads {
            placement: door.placement,
            doc: self.session.committed_doc(),
            landed: self.session.landed_pair().map(|(doc, _)| doc),
            notation: *self.notation,
            theme: &self.theme,
        };
        let (change, _) = super::hold::block(ui, ("mate whole offset", id), |ui| {
            offset_number(
                ui,
                &mut self.drafts.placement_fields,
                reads,
                (field, "offset of the whole mate", role, by),
                again,
                self.notices,
            )
        });
        match change {
            Some(Ok(by)) => edited.set_whole_offset(at, by),
            Some(Err(refused)) => self.typed_refused(entry, refused),
            None => {}
        }
    }

    /// **One mate row of the placement editor**, `row` at `at` in the
    /// draft: its kind; its `remove` and its sense; its offset; its picks;
    /// and what the draft says of it. A row struck out and not yet landed
    /// reads as removed, its button putting it back and no other control
    /// drawn. Each line a hold block of its own
    /// (`pane::hold`), keyed by the row: a line that arrives or leaves
    /// moves nothing under a resting pointer. Its kind focuses it, and its
    /// sense and its offset touch it ([`PlacementEditor::touch`]), however
    /// they are worked. Answers what was pressed.
    fn mate_row_ui(
        &mut self,
        ui: &mut egui::Ui,
        tool: &PlacementEditor,
        edited: &mut PlacementEditor,
        (at, row): (usize, &crate::placement::MateRow),
        off_target: &[(crate::placement::Reading, pncad::document::VarId)],
        relating: Option<&(std::sync::Arc<crate::session::Relating>, bool)>,
    ) -> RowPress {
        let key = row.key();
        let mut touched = false;
        super::hold::block(ui, ("mate kind", key), |ui| {
            crate::widgets::row(ui, |ui| {
                let name = tool.numbered(at).to_string();
                if row.struck() {
                    let kind = MATE_KINDS
                        .iter()
                        .find(|(kind, _)| *kind == row.kind())
                        .map_or("", |(_, label)| *label);
                    ui.label(
                        egui::RichText::new(format!("{name}: {kind}"))
                            .weak()
                            .strikethrough(),
                    );
                    ui.weak(REMOVED);
                    return;
                }
                ui.label(name);
                for (kind, label) in MATE_KINDS {
                    let mut button = ui.selectable_label(row.kind() == kind, label);
                    if let Some(does) = crate::placement::kind_does(kind) {
                        button = button.on_hover_text(does);
                    }
                    if button.clicked() {
                        edited.focus(at);
                        edited.choose_kind(at, kind, self.session.landed_pair());
                    }
                }
            });
        });
        let mut removing = false;
        super::hold::block(ui, ("mate sense", key), |ui| {
            crate::widgets::row(ui, |ui| {
                // The button stands first, so neither a kind with other
                // senses nor its own click moves it.
                if row.struck() {
                    if ui.small_button(PUT_BACK).clicked() {
                        edited.strike(at, false);
                    }
                    return;
                }
                removing = crate::widgets::losing(ui, "remove row", key, |ui| {
                    ui.small_button(crate::pane::properties::REMOVE_CONSTRAINT)
                });
                // A flag's line and a frame's point go alone, the faces or
                // the axes staying mated.
                if let Some(second) = row.second() {
                    let does = format!(
                        "Keeps the {}s mated, and lets go of the {second}s.",
                        row.first()
                    );
                    let button = ui.small_button(format!("remove {second}"));
                    if button.on_hover_text(does).clicked() {
                        edited.focus(at);
                        edited.take_second(at);
                    }
                }
                if let Some(senses) =
                    crate::placement::senses(row.kind()).filter(|_| tool.chooses_sense(at))
                {
                    for (label, flip) in senses {
                        let does = crate::placement::sense_does(row.kind(), flip);
                        let radio = ui.radio(row.flip() == flip, label);
                        if radio.on_hover_text(does).clicked() {
                            touched = true;
                            edited.set_sense(at, flip);
                        }
                    }
                }
            });
        });
        if row.struck() {
            return RowPress::None;
        }
        if let Some(door) = tool.door() {
            let field = crate::drafts::EntryField::Placed {
                placement: door.placement,
                field: PlacementField::Offset(key),
            };
            let again = self.drafts.reenter(&field);
            let reads = PlacementReads {
                placement: door.placement,
                doc: self.session.committed_doc(),
                landed: self.session.landed_pair().map(|(doc, _)| doc),
                notation: *self.notation,
                theme: &self.theme,
            };
            let (change, pressed) = super::hold::block(ui, ("mate offset", key), |ui| {
                let above = ui.next_widget_position().y;
                let (change, entered) = mate_offset_row(
                    ui,
                    &mut self.drafts.placement_fields,
                    reads,
                    row,
                    again,
                    self.notices,
                );
                let line = egui::Rect::from_x_y_ranges(
                    ui.max_rect().x_range(),
                    above..=ui.next_widget_position().y,
                );
                let pressed = ui.rect_contains_pointer(line)
                    && ui.input(|input| input.pointer.primary_clicked());
                (change, entered || pressed)
            });
            // A commit touches nothing: the click that made it may be on
            // another row.
            touched |= pressed;
            match change {
                Some(Ok(by)) => edited.set_offset(at, by),
                Some(Err(refused)) => self.typed_refused(field, refused),
                None => {}
            }
        }
        let by = frame::landed_speaker(self.session.landed_pair());
        let on_screen = super::viewport::drawn_index(self.index, self.scene_key.clone());
        let shown = |what: &Referent| crate::marks::shown(on_screen, self.unseen_display, what);
        let doc = self.session.doc();
        mate_picks_row(ui, tool, (at, key), by, &shown, &self.theme, doc, self.ops);
        super::hold::block(ui, ("mate let go", key), |ui| {
            if let Some(let_go) = tool.let_go(at) {
                crate::widgets::message_toned(ui, let_go, &self.theme, Tone::Actionable);
            }
        });
        super::hold::block(ui, ("mate offset unused", key), |ui| {
            if let Some(unused) = tool.unused_offset(at) {
                crate::widgets::message_toned(ui, unused, &self.theme, Tone::Advisory);
            }
        });
        super::hold::block(ui, ("mate apart", key), |ui| {
            let landed = self.session.placement_proposal(tool);
            let apart = landed.and_then(|landed| {
                let proposal = (*landed.proposed).as_ref().ok()?;
                proposal.apart.iter().find(|(row, _)| *row == at).copied()
            });
            if let Some((_, by)) = apart {
                crate::widgets::message_toned(
                    ui,
                    crate::one_mate::said_apart_by(by),
                    &self.theme,
                    Tone::Advisory,
                );
            }
        });
        super::hold::block(ui, ("mate incomplete", key), |ui| {
            if tool.incomplete(at) {
                crate::widgets::message_toned(ui, INCOMPLETE_MATE, &self.theme, Tone::Advisory);
            }
        });
        if let Some(nth) = off_target
            .iter()
            .position(|(reading, _)| *reading == crate::placement::Reading::Mate(at))
        {
            let of = (off_target[nth].1, last_in_its_space(off_target, nth));
            let what = format!("{}'s to", tool.numbered(at));
            let what = (&*what, format!("mate {key:?}"));
            self.off_target_row(ui, tool, relating, edited, what, of);
        }
        match (removing, touched) {
            (true, _) => RowPress::Remove,
            (_, true) => RowPress::Touch,
            _ => RowPress::None,
        }
    }

    /// **What the Place tool asks before it opens** ([`crate::placement::PlaceAsk`],
    /// VARIABLES VR4): the name field, opened empty, where the body's one
    /// source is anonymous and placing it again shares it (VR2: nothing
    /// proposes a name); a button per source where several read the body;
    /// a button per placement where the piece picked stands through
    /// several, its own and its group's.
    fn place_ask_ui(
        &mut self,
        ui: &mut egui::Ui,
        tool: &PlacementEditor,
        edited: &mut PlacementEditor,
    ) {
        let doc = self.session.committed_doc();
        match tool.asking() {
            None => {}
            Some(crate::placement::PlaceAsk::Name { source, .. }) => {
                let read = doc.source(*source).map_or(*source, |body| body.read);
                crate::widgets::message_toned(
                    ui,
                    ToolKind::Place.says(&format_args!(
                        "placing {read} again shares its source: name it",
                        read = crate::props::variable_label(doc, read)
                    )),
                    &self.theme,
                    Tone::Actionable,
                );
                let mut commit = None;
                let mut cancel = false;
                crate::widgets::row(ui, |ui| {
                    let Some(text) = edited.name_text_mut() else {
                        return;
                    };
                    let field = crate::widgets::door_field(
                        ui,
                        egui::TextEdit::singleline(text).desired_width(120.0),
                        egui::Id::new(PLACE_SHARE_FIELD),
                    );
                    let entered = crate::widgets::entered(ui, &field);
                    let name = pncad::document::VarName::new(text.trim());
                    let button = ui.add_enabled(name.is_ok(), egui::Button::new("Name and place"));
                    let button = match &name {
                        Ok(_) => button,
                        Err(fault) => button.on_disabled_hover_text(fault.to_string()),
                    };
                    if entered || button.clicked() {
                        commit = name.ok();
                    }
                    cancel = ui.button(crate::widgets::CANCEL).clicked();
                });
                if let Some(name) = commit
                    && let Some(op) = edited.place_named(name)
                {
                    self.ops.push(op);
                } else if cancel {
                    edited.cancel_ask();
                }
            }
            Some(crate::placement::PlaceAsk::Source { sources, .. }) => {
                crate::widgets::message_toned(
                    ui,
                    ToolKind::Place.says(&format_args!(
                        "the body is placed through {} sources: place one",
                        sources.len()
                    )),
                    &self.theme,
                    Tone::Actionable,
                );
                let mut chosen = None;
                crate::widgets::row(ui, |ui| {
                    for &source in sources {
                        if ui
                            .button(crate::props::variable_label(doc, source))
                            .clicked()
                        {
                            chosen = Some(source);
                        }
                    }
                    if ui.button(crate::widgets::CANCEL).clicked() {
                        edited.cancel_ask();
                    }
                });
                if let Some(source) = chosen
                    && let Some(op) = edited.place_through(doc, source)
                {
                    self.ops.push(op);
                }
            }
            Some(crate::placement::PlaceAsk::Placement(placements)) => {
                crate::widgets::message_toned(
                    ui,
                    ToolKind::Place.says(&WHICH_PLACEMENT),
                    &self.theme,
                    Tone::Actionable,
                );
                let doors = crate::pane::properties::placement_doors(doc, placements);
                if let Some(placement) = crate::pane::properties::placement_door_buttons(ui, &doors)
                {
                    edited.edit_chosen(doc, placement);
                }
                if ui.button(crate::widgets::CANCEL).clicked() {
                    edited.cancel_ask();
                }
            }
        }
    }

    /// **The placement's "copy of" row**: the body its copy copies and the
    /// source it reads it through (VARIABLES VR4) — named, or the
    /// placement's own — and the button that re-points that source onto
    /// the selected body ([`crate::session::DocSession::repoint_button`]),
    /// disabled with the reason where the offer would withhold it. A named
    /// source re-pointed here re-points every placement reading it.
    fn copy_of_row(&mut self, ui: &mut egui::Ui, tool: &PlacementEditor) {
        let Some(door) = tool.door() else {
            return;
        };
        let doc = self.session.committed_doc();
        let Some(source) = doc.copied_read(door.placement) else {
            return;
        };
        let body = doc.through_sources(source).read;
        let files = self.session.part_files();
        let copied = doc.operation_of(body).map_or_else(
            || crate::relations::Related::plain(crate::relations::DELETED),
            |node| crate::relations::Related::node(doc, node, files),
        );
        let through = crate::relations::Related::named(doc, source);
        let button = self
            .session
            .repoint_button(source, self.session.selection().node(self.session.doc()));
        let ops = &mut *self.ops;
        super::hold::block(ui, "place copy of", |ui| {
            crate::widgets::row(ui, |ui| {
                ui.label("copy of:");
                crate::pane::properties::related_entry(ui, doc, &copied, ops);
                if let Some(through) = &through {
                    ui.label(crate::pane::properties::THROUGH);
                    crate::pane::properties::related_entry(ui, doc, through, ops);
                }
                if let Some(button) = button {
                    crate::widgets::repoint_button(ui, button, ops);
                }
            });
        });
    }

    /// **One marked reading of another space**: `what` (a mate's `to`, a
    /// value; `key` keeps its blocks apart) is in `space` while the placement is
    /// into another, said, with each act that would relate them under it
    /// ([`crate::session::DocSession::relating`]): `"Into <space>"` and,
    /// where the body picked is no copy, `"Place <body> here and mate to
    /// that copy"`, a button only where one press is all it takes and
    /// breaks nothing, what it leaves behind said under it. Moving the
    /// placement where that breaks something is said in words, with its
    /// cost; and where there is no button, what stopped each act tried.
    /// These two are of the space and not of the reading, so they are said
    /// under the `last` reading of it alone.
    ///
    /// Each control and each sentence is a hold block of its own: they
    /// arrive with a run, and one under a resting pointer stays put.
    fn off_target_row(
        &mut self,
        ui: &mut egui::Ui,
        tool: &PlacementEditor,
        relating: Option<&(std::sync::Arc<crate::session::Relating>, bool)>,
        edited: &mut PlacementEditor,
        (what, key): (&str, String),
        (space, last): (pncad::document::VarId, bool),
    ) {
        use crate::session::Stopped;
        let doc = self.session.committed_doc();
        let into = tool.target().map_or_else(String::new, |target| {
            crate::placement::said_target(doc, target)
        });
        let read = crate::spaces::Stands::at(doc, space).name();
        let theme = &self.theme;
        let key = |part: &'static str| ("off target", key.clone(), part);
        // The sentence wraps to the pane; its button stands under it, so
        // a sentence that fills the row never pushes it out of the pane.
        super::hold::block(ui, key("held"), |ui| {
            crate::widgets::message_toned(
                ui,
                ToolKind::Place.says(&format_args!(
                    "{what} is in {read}; this placement is into {into}"
                )),
                theme,
                Tone::Actionable,
            );
        });
        // Nothing was answered of this draft yet.
        let Some((relating, live)) = relating else {
            return;
        };
        let live = *live;
        let press = |ui: &mut egui::Ui, says: String| {
            ui.add_enabled(live, egui::Button::new(says).wrap())
                .clicked()
        };
        let here = relating.here.as_ref().filter(|at| at.body.space == space);
        let leaves_into = relating.into.get(&space);
        if let Some(leaves) = leaves_into {
            if super::hold::block(ui, key("into"), |ui| press(ui, format!("Into {read}"))) {
                edited.set_target(PlaceTarget::space(space));
            }
            if let Some(leaves) = leaves {
                super::hold::block(ui, key("into leaves"), |ui| {
                    crate::widgets::message(ui, leaves);
                });
            }
        }
        if let Some(here) = here {
            let place = format!(
                "Place {body} here and mate to that copy",
                body = crate::placement::said_body(doc, here.body.node, &here.body.read)
            );
            if super::hold::block(ui, key("here"), |ui| press(ui, place)) {
                edited.land(here.op.clone(), here.wrote.clone());
                self.ops.push(here.op.clone());
            }
            if let Some(leaves) = &here.leaves {
                super::hold::block(ui, key("here leaves"), |ui| {
                    crate::widgets::message(ui, leaves);
                });
            }
        }
        let none = here.is_none() && leaves_into.is_none();
        if none {
            super::hold::block(ui, key("none"), |ui| {
                crate::widgets::message(
                    ui,
                    format!("no one press brings them together; {what} can be removed"),
                );
            });
        }
        for (i, (_, stopped)) in relating
            .stopped
            .iter()
            .filter(|(of, _)| last && *of == space)
            .enumerate()
        {
            let (road, held) = match stopped {
                Stopped::IntoBreaks(cost) => {
                    super::hold::block(ui, (key("cost"), i), |ui| {
                        crate::widgets::message(
                            ui,
                            format!(
                                "to move this placement there, set \"into:\" to {read}, which {cost}"
                            ),
                        );
                    });
                    continue;
                }
                // What stopped one act is said where there is no other.
                _ if !none => continue,
                Stopped::Into(held) => (format!("into {read}: "), held),
                Stopped::Here(body, held) => (
                    format!(
                        "{} placed here: ",
                        crate::placement::said_body(doc, body.node, &body.read)
                    ),
                    held,
                ),
            };
            let mut line = Sentence::from(road);
            line.append(match held.refusal() {
                // Its advice is to relate the two spaces, which is what
                // was tried.
                Refusal::Edit(error)
                    if matches!(**error, pncad::document::EditError::SpaceMismatch { .. }) =>
                {
                    Refusal::edit_said(&error.problem(), Speaker::of(doc))
                }
                refusal => refusal.said(Speaker::of(doc), None),
            });
            let followed = super::hold::block(ui, (key("stopped"), i), |ui| {
                crate::widgets::sentence(ui, &line, doc, None)
            });
            self.ops.extend(followed.map(SessionOp::Follow));
        }
    }

    /// The `Add part…` chooser, while it is open: the open document's own
    /// directory, listed as parts, one click inserting an instance of
    /// one, labelled after its part ([`nodes::proposed_instance_label`]):
    /// the label is named by the pick, so no field proposes one before it.
    ///
    /// **The listing is the session's read of its folder**
    /// ([`crate::parts::StoreRead`]), never a scan of the chooser's own:
    /// the chooser follows that read, re-taking its listing whenever the
    /// session holds another read or another document — after an open, a
    /// new document, a save, or a re-read. Opening the chooser and its
    /// Rescan each ask the session for a re-read ([`SessionOp::ReadFolder`]).
    ///
    /// **A folder that will not scan** (two heads of one id) has no
    /// honest list, so the chooser shows the typed refusal where the
    /// list would be. That is also where a scan refusal belongs rather
    /// than on a status badge: no node exists yet to badge.
    pub(crate) fn add_part_ui(&mut self, ui: &mut egui::Ui) {
        if self.part_chooser.is_none() {
            return;
        }
        self.part_chooser_ui(ui);
    }

    /// **The part chooser's door**, in the create bar: opening it asks
    /// the folder again. Nothing while it is open. With no folder to list
    /// the door is greyed with the refusal a pick would answer
    /// ([`StoreRead::no_folder`](crate::parts::StoreRead::no_folder)): no
    /// file yet, or a browser's tab.
    fn add_part_door(&mut self, ui: &mut egui::Ui) {
        let no_folder = self.session.store_read().no_folder();
        if self.part_chooser.is_none()
            && crate::widgets::gated_button(
                ui,
                egui::Button::new(ADD_PART),
                no_folder.as_ref().map(crate::shown).as_deref(),
                Some("insert an instance of another document in this one's directory"),
            )
        {
            // NOT part of the one-modal-tool-at-a-time rule the
            // seated tools keep, deliberately: that rule exists
            // because they consume the same SELECTION stream, so a pick would fill two seats. A
            // chooser consumes no picks — it reads a directory and
            // emits its op from a button — so it neither closes a
            // pick tool nor is closed by one, and a pick made while
            // it is open lands exactly where it would have.
            //
            // Opening it is asking the folder, so the folder is read
            // again, and the chooser follows that read once it lands.
            *self.part_chooser = Some(PartChooser::opened(self.session.part_census()));
            self.ops.push(SessionOp::ReadFolder);
        }
    }

    /// The part chooser's window, while it is open.
    fn part_chooser_ui(&mut self, ui: &mut egui::Ui) {
        if let Some(chooser) = self.part_chooser.as_mut() {
            chooser.follow(self.session.store_read(), self.session.committed_doc().id());
        }
        // A read taken while the chooser is open (a save, an add) reaches
        // only the referenced parts; the listing needs the whole folder.
        if !self.session.store_read().reaches_the_folder() {
            self.ops.push(SessionOp::ReadFolder);
        }
        let mut chosen: Option<PartPick> = None;
        let mut reread = false;
        let mut close = false;
        // Taken out only so the window can borrow `self` while it
        // draws: the chooser stays open, and no early return may sit
        // between this take and the put-back below.
        if let Some(chooser) = self.part_chooser.take() {
            part_window(ui, self.floating_room).show(ui.ctx(), |ui| {
                chosen = part_listing(ui, &self.theme, &chooser);
                crate::widgets::row(ui, |ui| {
                    if ui
                        .button("Rescan")
                        .on_hover_text(
                            "read this folder again: the parts it lists, and which \
                             instances' files hold another version",
                        )
                        .clicked()
                    {
                        reread = true;
                    }
                    if ui.button(CANCEL).clicked() {
                        close = true;
                    }
                });
            });
            // The put-back the take above owes.
            *self.part_chooser = Some(chooser);
        }
        match chosen {
            Some(PartPick::Add(entry)) => {
                // Exactly one committed edit (and its label), and the
                // chooser closes with it — the placement editor's shape.
                let op = SessionOp::AddInstance { id: entry.id };
                let stem = entry.path.file_stem().map_or_else(
                    || entry.file_name(),
                    |stem| stem.to_string_lossy().into_owned(),
                );
                let label =
                    nodes::proposed_instance_label(self.session.committed_doc(), entry.id, &stem);
                self.ops.push(match (label, Creation::of(op)) {
                    (Some(label), Ok(creation)) => SessionOp::CreateLabelled { creation, label },
                    (_, Ok(creation)) => creation.into_op(),
                    (_, Err(op)) => *op,
                });
                close = true;
            }
            Some(PartPick::Open(path)) => {
                // The chooser closes when that document arrives
                // (`ViewerApp::document_replaced`).
                self.ops.push(SessionOp::Open(path));
            }
            None => {}
        }
        if reread {
            self.ops.push(SessionOp::ReadFolder);
        }
        if close {
            *self.part_chooser = None;
        }
    }

    /// **New profile**: one button, which inserts a profile with no
    /// loops on the profile's own plane ([`SessionOp::AddProfile`]).
    /// The creation selects it ([`SessionOp::selects_what_it_makes`]),
    /// so the profile editor opens on it ([`Self::edit_profile_ui`])
    /// and every loop is added there.
    pub(crate) fn new_profile_ui(&mut self, ui: &mut egui::Ui) {
        let entry = ui.button(NEW_PROFILE);
        if self.leaves_the_tool(entry) {
            self.push_labelled(PROFILE_NOUN, SessionOp::AddProfile { loops: Vec::new() });
        }
    }

    /// Whether `entry`, which makes an outline to be written, was clicked:
    /// the open tool is then left, since it would stand in place of the
    /// new node's editor, and its hover says beforehand what goes.
    fn leaves_the_tool(&mut self, entry: egui::Response) -> bool {
        let clicked = self.says_what_leaving_loses(Way::Leave, entry).clicked();
        if clicked {
            self.tools.leave();
        }
        clicked
    }

    /// **New path**: one button, which inserts a path whose chain only
    /// starts ([`SessionOp::AddPath`]). It is selected, so the profile
    /// editor opens on it ([`Self::edit_profile_ui`]) and each leg is a
    /// step added there.
    ///
    /// It starts at the origin, facing nowhere yet: where a path starts
    /// and which way are of no account to what reads it
    /// ([`SessionOp::AddSweep`]), so the start is the one step nobody has
    /// to choose.
    pub(crate) fn new_path_ui(&mut self, ui: &mut egui::Ui) {
        let entry = ui.button(NEW_PATH).on_hover_text(NEW_PATH_HOVER);
        if self.leaves_the_tool(entry) {
            let zero = || Formula::zero(Dimension::Length);
            let origin = [zero(), zero()];
            let start = pncad::document::ProgramStep::Start(origin);
            let chain = pncad::document::LoopProgram::Chain(vec![start]);
            self.push_labelled(PATH_NOUN, SessionOp::AddPath { chain });
        }
    }

    /// **New plane, New axis, New frame**: three buttons, each inserting
    /// a datum ([`SessionOp::AddDatum`]), and opening the placement
    /// editor on it with one mate row of its kind (create, then edit; the
    /// kind is the tool's, [`crate::tools::Tools::awaiting_datum`]),
    /// whose first pick is the selected face where the row reads it
    /// ([`Self::datum_reads`]): the datum is seated on that face, else it
    /// stands at its space's origin. Each is a frame; a plane or an axis
    /// is read off it through its role.
    ///
    /// The space is the one the selected body is drawn in
    /// ([`crate::world::datum_space`]): its own where it is drawn itself,
    /// the copy's where it is drawn only through one — where a face
    /// picked on it in the viewport is — or the world with nothing
    /// selected, or a node that stands in no space; the hover says
    /// which. A selection drawn in several spaces withholds the buttons
    /// and says why.
    pub(crate) fn new_datum_ui(&mut self, ui: &mut egui::Ui) {
        let doc = self.session.committed_doc();
        let space = match self.session.selection().seat_node() {
            None => Ok(pncad::document::VarId::WORLD),
            Some(node) => crate::world::datum_space(doc, &self.session.run_standing(), node),
        };
        let into = space.as_ref().map(|&space| {
            format!(
                "a datum in {}",
                crate::spaces::Stands::at(doc, space).name()
            )
        });
        crate::widgets::row(ui, |ui| {
            for (datum, label) in NewDatum::ALL {
                let button = ui.add_enabled(space.is_ok(), egui::Button::new(label));
                let button = match &into {
                    // Its datum opens the placement editor.
                    Ok(into) => self.says_what_leaving_loses(
                        Way::Open(ToolKind::Place),
                        button.on_hover_text(into.as_str()),
                    ),
                    Err(fault) => button.on_disabled_hover_text(fault.to_string()),
                };
                if let (true, Ok(space)) = (button.clicked(), &space) {
                    let face = match self.session.selection() {
                        Selection::Face(face) if self.datum_reads(datum.kind(), face) => {
                            Some(face.clone())
                        }
                        _ => None,
                    };
                    let seat = face.clone().map(|face| {
                        Box::new(crate::session::DatumSeat {
                            kind: datum.kind(),
                            face,
                        })
                    });
                    self.tools.awaiting_datum(datum.kind(), face);
                    self.push_labelled(
                        DATUM_NOUN,
                        SessionOp::AddDatum {
                            space: *space,
                            seat,
                        },
                    );
                }
            }
        });
    }

    /// **Whether a datum of `kind` is seated on `face` by its first mate
    /// row**: a plane or an axis on a face whose carrier has one
    /// ([`pncad::document::pose::Carrier::has`]), read off the last run
    /// that has the face's body, as its pick is; a frame on none, which a face alone does not fix. A
    /// face it does not read is not fed to the row, so the editor opens
    /// empty rather than holding a pick it cannot measure.
    fn datum_reads(
        &self,
        kind: pncad::document::VarKind,
        face: &crate::session::FaceSelection,
    ) -> bool {
        let (Some(_), Some(ev)) = (
            self.session.landed_pair(),
            self.session.picked_in(face.node),
        ) else {
            return false;
        };
        // Read where it is drawn, else where it was minted.
        [face.node, face.name.node]
            .into_iter()
            // standing-read: admitted — `datum_reads` asks only whether a selected face is one a
            // new datum's first mate row reads, to feed it; a face that does not read is not fed,
            // and the editor opens empty, as it did before
            .find_map(|at| pncad::select::face_carrier_kind(ev, at, &face.name).ok())
            .is_some_and(|carrier| pncad::document::pose::Carrier::Surface(carrier).has(kind))
    }

    /// **New ring tube, New elbow tube, and their hollow twins**: the
    /// four [`NewTube`] buttons, the solid pair on one line and the
    /// hollow pair on the next, each inserting its tube at default
    /// values ([`SessionOp::AddTube`], [`SessionOp::AddHollowTube`]),
    /// labelled by its kind and selected,
    /// so its Properties slot rows are where its radii, a hollow tube's
    /// wall and an elbow's angles are written (create, then edit). A
    /// tube reads no node, so both rows are offered whatever is
    /// selected.
    pub(crate) fn new_tube_ui(&mut self, ui: &mut egui::Ui) {
        let mut chosen = None;
        for row in NewTube::ALL.chunks(2) {
            crate::widgets::row(ui, |ui| {
                for &(button, label) in row {
                    if ui.button(label).on_hover_text(button.hover()).clicked() {
                        chosen = Some(button);
                    }
                }
            });
        }
        let Some(button) = chosen else {
            return;
        };
        match tube_op(*self.notation, button, self.scene.longest_side()) {
            Ok(op) => self.push_labelled(button.noun(), op),
            Err(error) => self
                .notices
                .push(frame::tool_news(&FormKind::Tube.refuses(&error))),
        }
    }

    /// **The profile-on-a-face tool's panel** ([`SessionOp::DrawOnFace`]): the
    /// face the profile is drawn on, on its chart, and optionally a face
    /// it traces, with the branch of the trace it takes. Its commit
    /// inserts the profile, selected: with the traced template's chain
    /// ([`crate::drafts::traced_template`]) where it traces, else with
    /// no loop, and its numbers are the profile editor's from there.
    pub(crate) fn profile_on_face_ui(&mut self, ui: &mut egui::Ui) {
        self.profile_drawn.create = true;
        self.trace_rows(ui);
        let Some(tool) = self.tools.on_face() else {
            return;
        };
        let work = formed(self.drafts.on_face_op(tool, *self.notation));
        self.tool_commit_row(ui, ToolKind::ProfileOnFace, None, work);
    }

    /// **Open the profile-on-a-face tool** from the create bar. A face,
    /// or a datum, selected as it opens is what it draws on, and it says
    /// so; one picked later reaches it as every tool's picks do
    /// (`Tools::feed`).
    fn open_on_face(&mut self) {
        if self.tools.on_face().is_some() {
            return;
        }
        self.tools.open(ToolKind::ProfileOnFace);
        let Some(tool) = self.tools.on_face_mut() else {
            unreachable!("the tool was opened just above")
        };
        let latched = match self.session.selection() {
            Selection::Face(face) => tool
                .latch_face(
                    face,
                    self.session.doc(),
                    self.session
                        .evaluation_arc()
                        .map(|evaluation| &**evaluation),
                )
                .then_some(SELECTED_FACE_LATCHED),
            Selection::Node(node) => tool
                .latch_datum(*node, self.session.doc())
                .then_some(SELECTED_DATUM_LATCHED),
            _ => None,
        };
        if let Some(said) = latched {
            self.notices.push(frame::Message::new(
                frame::Subject::Document,
                said.to_owned(),
                frame::Retold::Again,
            ));
        }
    }

    /// **The profile-on-a-face form's rows** ([`SessionOp::DrawOnFace`]):
    /// the two latches — the face the profile is drawn on, and the face
    /// it traces, if any — each taking the viewport's face pick on its
    /// button, the face to trace let go on its own ([`TRACE_NOTHING`]);
    /// and, while a face to trace is latched, the trace the two show or
    /// its own refusal, and the trace's branches.
    ///
    /// **A face clicked while the form is open is the face drawn on**, as
    /// a tool takes its picks from the viewport: each flat face selected
    /// re-points the `on` latch ([`crate::onface::OnFaceTool::pick`]), and its
    /// button re-points it to the selection. A curved face is not
    /// latched and says so; a pick that is not a face says so while
    /// nothing is latched ([`not_a_face`]).
    fn trace_rows(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.on_face_mut() else {
            return;
        };
        let picked = match self.session.selection() {
            Selection::Face(face) => Some(face.clone()),
            _ => None,
        };
        let doc = self.session.doc();
        let datum = match self.session.selection() {
            Selection::Node(node) if doc.node(*node).is_some_and(Node::is_datum) => Some(*node),
            _ => None,
        };
        let speaker = frame::landed_speaker(self.session.landed_pair());
        let landed = self.session.landed_pair().map(|(doc, _)| doc);
        // A datum drawn on traces nothing: its row alone.
        let rows: &[(&str, bool)] = if tool.datum().is_some() {
            &[(ON_THE_FACE, true)]
        } else {
            &[(ON_THE_FACE, true), (TRACE_FACE, false)]
        };
        // Each line below that can arrive, leave or change height is a
        // hold block of its own (`pane::hold`): a latch row whose face is
        // renamed wraps, a note arrives with a pick, the trace's line
        // with its run.
        for &(label, plane) in rows {
            super::hold::block(ui, ("latch", plane), |ui| {
                crate::widgets::row(ui, |ui| {
                    ui.label(label).on_hover_text(if plane {
                        ON_THE_FACE_HOVER
                    } else {
                        TRACE_FACE_HOVER
                    });
                    if plane
                        && let Some(datum) = datum
                        && picked.is_none()
                    {
                        if crate::widgets::clicked_away(&ui.button(USE_THE_PICKED_DATUM)) {
                            tool.latch_datum(datum, doc);
                        }
                    } else if ui
                        .add_enabled(picked.is_some(), egui::Button::new(USE_THE_PICKED_FACE))
                        .on_disabled_hover_text(if plane {
                            PICK_A_FACE_OR_DATUM_FIRST
                        } else {
                            PICK_A_FACE_FIRST
                        })
                        .clicked()
                        && let Some(face) = &picked
                    {
                        if plane {
                            tool.latch_face(
                                face,
                                doc,
                                self.session
                                    .evaluation_arc()
                                    .map(|evaluation| &**evaluation),
                            );
                        } else {
                            tool.latch_trace(face, doc);
                        }
                    }
                    let held = if plane { tool.face() } else { tool.trace() };
                    // After the button, so a long name wraps rather than
                    // pushing the button out of the pane.
                    let said = match tool.datum() {
                        Some(datum) if plane => crate::nodes::said_landed(
                            landed,
                            &pncad::document::sentence!(speaker.mention(datum)),
                        ),
                        _ => crate::drafts::latch_said(held, speaker, landed),
                    };
                    ui.label(said);
                })
            });
        }
        super::hold::block(ui, "latch note", |ui| {
            if picked.is_some() && picked.as_ref() == tool.curved() {
                crate::widgets::message(ui, CURVED_FACE_PICKED);
            } else if tool.face().is_none()
                && let Some(what) = not_a_face(self.session.selection())
            {
                crate::widgets::message(ui, format!("{what} is picked: pick a face"));
            }
        });
        if tool.trace().is_none() {
            return;
        }
        // On a row of its own: the latch's row is as wide as the face it says.
        let nothing =
            super::hold::block(ui, "trace nothing", |ui| ui.button(TRACE_NOTHING).clicked());
        if nothing {
            tool.trace_nothing();
            return;
        }
        super::hold::block(ui, "trace said", |ui| self.trace_said_ui(ui));
        self.trace_gesture_ui(ui);
    }

    /// **What the trace read says, under its latch**: its points, or why
    /// it read none.
    fn trace_said_ui(&mut self, ui: &mut egui::Ui) {
        match self.drafts.trace_shown.as_ref().map(|shown| &shown.read) {
            Some(Ok(trace)) => {
                let (read, refused) = (trace.marks.marks.len(), trace.marks.refused);
                // The points are drawn on the plane the form's profile
                // stands on; with none, they are read and drawn nowhere.
                let said = if trace.plane.is_some() {
                    format!("the trace: {read} points drawn, {refused} rays refused")
                } else {
                    format!(
                        "the trace: {read} points read and none drawn, {refused} rays refused: \
                         a profile on this face does not evaluate, so it has no plane to draw them on"
                    )
                };
                crate::widgets::message(ui, said);
            }
            Some(Err(fault)) => {
                // A latched face whose node failed, or waits on one that
                // did, refuses its read as a consequence of that failure:
                // quiet, pointing at the row that says it (E1). Any
                // other refusal is the trace's own.
                let cause = match fault {
                    crate::session::SketchTraceFault::Trace(traced)
                        if matches!(**traced, pncad::trace::SketchTraceError::Read(_)) =>
                    {
                        self.session.landed_pair().and_then(|(_, ev)| {
                            self.tools
                                .on_face()
                                .into_iter()
                                .flat_map(|tool| [tool.face(), tool.trace()])
                                .flatten()
                                .find_map(|held| crate::nodes::cause_row(held.face().node, ev))
                        })
                    }
                    _ => None,
                };
                match cause {
                    Some(cause) => {
                        let by = frame::landed_speaker(self.session.landed_pair());
                        let said = pncad::document::sentence!(
                            "the trace waits on ",
                            by.node(cause),
                            ", which failed"
                        );
                        let followed = crate::widgets::sentence(
                            ui,
                            &said,
                            self.session.doc(),
                            Some((&self.theme, Tone::Advisory)),
                        );
                        self.ops.extend(followed.map(SessionOp::Follow));
                    }
                    None => {
                        let by = frame::landed_speaker(self.session.landed_pair());
                        let said = pncad::document::sentence!(
                            "the trace: ",
                            pncad::document::Said(fault, by)
                        );
                        // A wait asks nothing of the person.
                        let tone = match fault {
                            crate::session::SketchTraceFault::Unevaluated => Tone::Advisory,
                            _ => Tone::Actionable,
                        };
                        let followed = crate::widgets::sentence(
                            ui,
                            &said,
                            self.session.doc(),
                            Some((&self.theme, tone)),
                        );
                        self.ops.extend(followed.map(SessionOp::Follow));
                    }
                }
            }
            None => {}
        }
    }

    /// The trace's gesture: the crossing it goes to, and the sense it
    /// follows the trace in.
    fn trace_gesture_ui(&mut self, ui: &mut egui::Ui) {
        let Some(of) = (self.tools.on_face()).and_then(crate::drafts::crossing_of) else {
            return;
        };
        let doc = self.session.committed_doc();
        let door = CountDoor {
            scope: &|| doc.var_scope(),
            held: &mut self.drafts.counts,
        };
        let gesture = &mut self.drafts.trace_gesture;
        let passes = &mut gesture.crossing.passage;
        let count = (&mut gesture.crossing.nth, 1..=MAX_TRACE_CROSSING);
        count_row(
            ui,
            &self.theme,
            door,
            &of,
            TO_CROSSING,
            count,
            |ui, _, _| {
                for passage in [TracePassage::Leave, TracePassage::Enter] {
                    ui.radio_value(passes, passage, passage.word())
                        .on_hover_text(match passage {
                            TracePassage::Leave => {
                                "Counts where the path comes out of the material."
                            }
                            TracePassage::Enter => "Counts where the path goes into the material.",
                        });
                }
            },
        );
        crate::widgets::row(ui, |ui| {
            ui.label("then along the trace");
            for (sense, word, does) in [
                (
                    TraceSense::With,
                    "with",
                    "Runs with the material on the left.",
                ),
                (
                    TraceSense::Against,
                    "against",
                    "Runs with the material on the right.",
                ),
            ] {
                ui.radio_value(&mut gesture.sense, sense, word)
                    .on_hover_text(does);
            }
        });
        crate::widgets::message(
            ui,
            "the chain's heading runs to the crossing, counted along it from the pen, and the \
             chain heads along the trace there: both are read off the traced face at every \
             evaluation, and a crossing the piece does not make refuses on the profile",
        );
    }

    /// **What the selected outline is made into**: for a profile, an
    /// extrude button, a revolve button and the sweep tool's door; for a
    /// path, that door alone, which opens holding what is selected. Read
    /// off the committed document ([`crate::sketch::steps_of`]), and drawn
    /// beside the selection, outside the collapsed creation sections
    /// ([`Self::create_bar_ui`]).
    ///
    /// Extrude inserts its node at a default depth, labelled `Kind N`
    /// ([`nodes::proposed_label`]), as one undo step, and the node is
    /// then selected ([`SessionOp::selects_what_it_makes`]), so its
    /// Properties slot rows are where every value is written. Revolve
    /// opens the pick of the line it turns about, since no default is one
    /// a person would keep, and the click in the picture inserts it the
    /// same way ([`Self::axis_clicked`]).
    pub(crate) fn outline_acts_ui(&mut self, ui: &mut egui::Ui) {
        let doc = self.session.committed_doc();
        let selected = self.session.selection().node(self.session.doc());
        match selected.and_then(|node| crate::sketch::steps_of(doc, node)) {
            Some((crate::sketch::ReadAs::Loops, _)) => {
                crate::widgets::row(ui, |ui| {
                    self.extrude_revolve_buttons(ui);
                    self.tool_door_as(ui, ToolKind::Sweep, SWEEP);
                    self.screw_button(ui);
                });
            }
            Some((crate::sketch::ReadAs::Path, _)) => {
                crate::widgets::row(ui, |ui| {
                    self.tool_door_as(ui, ToolKind::Sweep, SWEEP);
                    self.screw_button(ui);
                });
            }
            None => {}
        }
    }

    /// **Whether Extrude and Revolve take the selection**: the selected
    /// profile, where the document gives it a loop, else what they wait
    /// for — the one admission the create bar's entries and the
    /// inspector's acts both read, so they cannot disagree.
    fn extrude_revolve_admission(&self) -> Result<RecipeNodeId, String> {
        let doc = self.session.committed_doc();
        let profile = self
            .session
            .selection()
            .node(doc)
            .filter(|node| admits(doc, *node, NodeKindWanted::Profile))
            .ok_or_else(|| WAITS_FOR_A_PROFILE.to_owned())?;
        // The editor open on the profile governs, asked first: loops
        // written that do not close are no loop to sweep, and it says
        // which, in its own words — before the document, which holds
        // no loop until a closed one is written.
        let edited = self
            .drafts
            .steps_edit
            .as_ref()
            .is_some_and(|edit| edit.node == profile);
        match self.profile_previews.edit.as_ref().filter(|_| edited) {
            Some(Err(error)) => return Err(error.to_string()),
            Some(Ok(preview)) => {
                if let Some(hold) = preview.hold() {
                    return Err(hold.to_string());
                }
            }
            None => {}
        }
        match doc.node(profile) {
            Some(Node::Profile(program)) if !program.loops.is_empty() => Ok(profile),
            _ => Err(PROFILE_HAS_NO_LOOP.to_owned()),
        }
    }

    /// **The Extrude and Revolve buttons**, each enabled only while it
    /// would produce something ([`Self::extrude_revolve_admission`]), and
    /// Extrude once the size that its depth is read off is to hand.
    fn extrude_revolve_buttons(&mut self, ui: &mut egui::Ui) {
        let admitted = self.extrude_revolve_admission();
        let notation = *self.notation;
        let mut pushed: Option<(&'static str, SessionOp)> = None;
        let mut refused: Option<(FormKind, String)> = None;
        let waits = admitted.as_ref().err().map(String::as_str);
        let sized = (admitted.as_ref().ok())
            .and_then(|&profile| self.session.profile_unread(profile))
            .map(|why| why.said(self.session.committed_doc()));
        let unready = waits.or(sized.as_deref());
        if crate::widgets::gated_button(ui, egui::Button::new(EXTRUDE), unready, None)
            && let Ok(profile) = admitted
        {
            let depth = (self.session.read_profile(profile, profile_extent))
                .map_err(|why| why.said(self.session.committed_doc()))
                .and_then(|extent| {
                    extrude_distance(extent, notation.length).map_err(|error| error.to_string())
                });
            match depth {
                Ok(distance) => {
                    pushed = Some((EXTRUDE_NOUN, SessionOp::AddExtrude { profile, distance }));
                }
                Err(why) => refused = Some((FormKind::Extrude, why)),
            }
        }
        let goes = self.leaving_loses(Way::Open(ToolKind::RevolveAxis));
        let revolve = egui::Button::new(REVOLVE);
        if crate::widgets::gated_button(ui, revolve, waits, goes.as_deref())
            && let Ok(profile) = admitted
        {
            self.open_axis_pick(crate::axispick::AxisTool::revolving(
                self.session.committed_doc(),
                profile,
            ));
        }
        if let Some((noun, op)) = pushed {
            self.push_labelled(noun, op);
        }
        if let Some((form, error)) = refused {
            self.notices.push(frame::tool_news(&form.refuses(&error)));
        }
    }

    /// **The Screw button**: opens the pick of the line that the selected
    /// profile or path climbs about, as Revolve's does. A profile is taken
    /// as Revolve takes one, and a path once it ends.
    fn screw_button(&mut self, ui: &mut egui::Ui) {
        let doc = self.session.committed_doc();
        let path = (self.session.selection().node(doc))
            .filter(|&node| matches!(doc.node(node), Some(Node::Path(_))));
        let admitted = match path {
            Some(path) => Ok(path),
            None => {
                self.extrude_revolve_admission()
                    .map_err(|why| match why == WAITS_FOR_A_PROFILE {
                        true => WAITS_FOR_A_SECTION.to_owned(),
                        false => why,
                    })
            }
        };
        let goes = self.leaving_loses(Way::Open(ToolKind::ScrewAxis));
        let hover = match &goes {
            Some(goes) => format!("{SCREW_HOVER}. {goes}"),
            None => SCREW_HOVER.to_owned(),
        };
        let waits = admitted.as_ref().err().map(String::as_str);
        if crate::widgets::gated_button(ui, egui::Button::new(SCREW), waits, Some(&hover))
            && let Ok(section) = admitted
        {
            self.open_axis_pick(crate::axispick::AxisTool::making(
                self.session.committed_doc(),
                crate::axispick::By::Screw,
                section,
            ));
        }
    }

    /// The boolean tool's panel: activation, the operation choice, the
    /// held picks — a member list for union and intersect, the two seats
    /// named by ROLE for subtract — and the one committed edit.
    ///
    /// The role naming is the point of the subtract panel: it removes
    /// one pick from the other, so a user who cannot see which is which
    /// cannot author the operation they mean. A union or an intersect
    /// commits whatever members are held, one or more.
    pub(crate) fn boolean_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.boolean() else {
            return;
        };
        let mut op = tool.operation();
        // One button per operation the KERNEL has, in its order: the
        // form offers the vocabulary, never a copy of it.
        let operations = BooleanOp::ALL.iter().map(|&op| (op, boolean_op_label(op)));
        radio_row(
            ui,
            "operation",
            &mut op,
            operations,
            crate::combine::boolean_op_meaning,
        );
        if op != tool.operation()
            && let Some(open) = self.tools.boolean_mut()
        {
            open.set_operation(op);
        }
        let Some(tool) = self.tools.boolean() else {
            return;
        };
        let turns =
            (self.tools).click_turns(self.session.committed_doc(), &self.session.run_standing());
        // It says what the operation asks for, which changes with it.
        super::hold::block(ui, "tool_prompt", |ui| {
            crate::widgets::message(
                ui,
                ToolKind::Boolean.says(&boolean_prompt(tool.operation(), turns)),
            )
        });
        let by = frame::landed_speaker(self.session.landed_pair());
        let line = if turns {
            tool.line_without_roles(by)
        } else {
            tool.line(by)
        };
        picks_line_ui(
            ui,
            ("line", 0),
            &line,
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        if let Some((pick, half)) = half_rows(ui, boolean_waiting(&tool), &self.theme) {
            self.tools.choose_half(pick, half);
            crate::widgets::hand_keyboard(ui.ctx(), commit_of(ToolKind::Boolean));
        }
        let waiting = boolean_family_picks(&tool, self.session.committed_doc());
        let doc = self.session.committed_doc();
        let door = CountDoor {
            scope: &|| doc.var_scope(),
            held: &mut self.drafts.counts,
        };
        if let Some((pick, at)) = member_rows(ui, &self.theme, door, waiting) {
            self.tools.choose_members(pick, at);
            crate::widgets::hand_keyboard(ui.ctx(), commit_of(ToolKind::Boolean));
        }
        let Some(tool) = self.tools.boolean() else {
            return;
        };
        let held = Some((tool.picks().len(), Picked::Bodies));
        // The commit names every placement it writes, and is live only
        // where it lands (`crates/viewer/README.md`, *Place*).
        let clear = match tool.spec().map(|spec| self.session.combine_offer(&spec)) {
            Err(seat) => {
                let seat = match seat {
                    SeatError::Empty { .. } if turns => SeatError::NoOther,
                    seat => seat,
                };
                self.tool_commit_row(ui, ToolKind::Boolean, held, Err(seat.into()))
            }
            Ok(CombineOffer { commit, spaces, op }) => {
                let commit = commit.unwrap_or_else(|| ToolKind::Boolean.commit());
                let lands = op.is_ok();
                let clear =
                    self.tool_commit_row_as(ui, ToolKind::Boolean, commit, held, formed(op));
                self.combine_spaces(ui, spaces, lands);
                clear
            }
        };
        if clear {
            self.tools.clear_picks();
        }
        self.cut_row(ui);
        self.stands_on_row(ui);
    }

    /// **What the subtraction does with its picks**
    /// ([`crate::combine::BooleanTool::cut_said`]), under the closing row.
    fn cut_row(&mut self, ui: &mut egui::Ui) {
        let doc = self.session.committed_doc();
        let by = frame::landed_speaker(self.session.landed_pair());
        let said = self.tools.boolean().and_then(|tool| tool.cut_said(by));
        let followed = super::hold::block(ui, "combine cuts", |ui| {
            crate::widgets::sentence(ui, &said?, doc, None)
        });
        self.ops.extend(followed.map(SessionOp::Follow));
    }

    /// **The body the boolean tool's one pick stands on, offered as the
    /// other** ([`crate::world::stands_on`]): the document says which it
    /// is, and one press picks it. Under the closing row, so nothing
    /// above it moves as it arrives and leaves.
    ///
    /// While the pick is the tool's own, a click on that body is the same
    /// press (`Tools::feed`), and in a subtraction it is the pick that is
    /// removed, which the row says under the button
    /// ([`crate::tools::Tools::click_turns`]).
    fn stands_on_row(&mut self, ui: &mut egui::Ui) {
        let doc = self.session.committed_doc();
        let under = self.tools.stands_on(doc, &self.session.run_standing());
        let taken = super::hold::block(ui, "combine stands on", |ui| {
            let (under, over) = (under?, self.tools.boolean()?.picks().first().copied()?);
            let said = crate::nodes::said_in(doc, &Said(&under, Speaker::of(doc)).sentence());
            let over = crate::nodes::name_of(doc, over);
            let turns = self.tools.click_turns(doc, &self.session.run_standing());
            let offer = ui.button(format!("Pick {said} too")).on_hover_text(format!(
                "{over} stands on {said}. {said} goes first: a subtraction keeps {said} and \
                     cuts {over} from it"
            ));
            if turns {
                crate::widgets::message(
                    ui,
                    format!(
                        "{over} stands on {said}: picking {said} keeps {said} and removes {over}"
                    ),
                );
            }
            crate::widgets::clicked_away(&offer).then_some(under)
        });
        if let Some(under) = taken {
            self.tools.pick_under(doc, under);
            crate::widgets::hand_keyboard(ui.ctx(), commit_of(ToolKind::Boolean));
        }
    }

    /// **That a combine's operands are in several spaces**, and what its
    /// commit does about it where it has one: it relates them as they
    /// are drawn, so nothing drawn shifts.
    fn combine_spaces(&mut self, ui: &mut egui::Ui, spaces: Option<Sentence>, lands: bool) {
        let doc = self.session.committed_doc();
        let followed = super::hold::block(ui, "combine spaces", |ui| {
            let mut said = spaces?;
            if lands {
                said.append("; this relates them as they are drawn now".into());
            }
            crate::widgets::sentence(ui, &said, doc, Some((&self.theme, Tone::Advisory)))
        });
        self.ops.extend(followed.map(SessionOp::Follow));
    }

    /// **Why an open tool's commit is withheld**, in plain view under its
    /// row, so a reader with no hover is told too: the fault's sentence,
    /// its nodes linked, in the tone it has
    /// ([`CommitFault::withheld_said`]), and where the session would
    /// refuse the press, the ways on that refusal offers. Nothing where
    /// the commit is live.
    fn withheld_ui(&mut self, ui: &mut egui::Ui, fault: Option<&CommitFault>) {
        let doc = self.session.committed_doc();
        // Under the row it is about, arriving and leaving as the picks do:
        // a hold block of its own.
        let followed = super::hold::block(ui, "tool withheld", |ui| {
            let (said, tone) = fault?.withheld_said(Speaker::of(doc));
            crate::widgets::sentence(ui, &said, doc, Some((&self.theme, tone)))
        });
        self.ops.extend(followed.map(SessionOp::Follow));
        let offers = match fault {
            Some(CommitFault::Refused(refusal)) => {
                crate::recourse::offers(crate::recourse::Failure::Refused(refusal))
            }
            _ => crate::recourse::Offers::default(),
        };
        // The editor stands in this tool's place, by a lead or by the held
        // target: one button for both, saying the tool comes back.
        let (edits, drawn): (Vec<_>, Vec<_>) = offers.drawn.into_iter().partition(|offer| {
            matches!(
                offer,
                crate::recourse::Offer::Lead(crate::recourse::Lead::EditPlacement { .. })
            )
        });
        let (taken, edit) = super::hold::block(ui, "tool ways on", |ui| {
            let taken = crate::widgets::offer_controls(ui, &drawn, &self.theme, &|lead| {
                self.leaving_loses(lead.way())
            });
            let edit = (!edits.is_empty() || !offers.heard.is_empty())
                && ui
                    .button(crate::recourse::EDIT_THE_PLACEMENT)
                    .on_hover_text(EDITING_KEEPS_THE_PICKS)
                    .clicked();
            (taken, edit)
        });
        let lead = match taken {
            Some(crate::widgets::Taken::Op(op)) => {
                self.offered.push(op);
                None
            }
            Some(crate::widgets::Taken::Lead(lead)) => Some(lead),
            None => edits
                .into_iter()
                .filter(|_| edit)
                .find_map(|offer| match offer {
                    crate::recourse::Offer::Lead(lead) => Some(lead),
                    _ => None,
                }),
        };
        let heard = offers.heard.into_iter().find(|_| edit && lead.is_none());
        // Only at a press: the tool is set aside for the editor there.
        if lead.is_none() && heard.is_none() {
            return;
        }
        let drafts = &mut *self.drafts;
        let news = self.tools.edit_in_the_way(|tools| {
            lead.and_then(|lead| drafts.take_lead(lead, tools, doc))
                .or_else(|| heard.and_then(|heard| drafts.take_heard(heard, None, tools, doc)))
        });
        self.notices.extend(news);
    }

    /// **A text the placement editor's `field` refused**, which stands
    /// there with the reason under it: where it names a variable the
    /// document does not hold, that variable is offered.
    fn typed_refused(&mut self, field: crate::drafts::EntryField, refused: RefusedNumber) {
        let crate::placement::TypedValueError::Parse(parse) = refused.error else {
            return;
        };
        let asked = crate::drafts::Asked {
            field,
            text: refused.text,
        };
        let refusal = crate::session::Refusal::Parse(parse.0);
        for heard in crate::recourse::offers(crate::recourse::Failure::Refused(&refusal)).heard {
            let news = self.drafts.take_heard(
                heard,
                Some(asked.clone()),
                self.tools,
                self.session.committed_doc(),
            );
            self.notices.extend(news);
        }
    }

    /// **The sweep tool's panel**: the profile and the path held
    /// ([`crate::combine::SweepTool`]), and the one committed edit,
    /// withheld while either seat is open. The sweep is inserted at a
    /// heading of zero, the path's left along the profile's x, and the
    /// heading is then its Properties slot row, which takes the keyboard.
    pub(crate) fn sweep_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.sweep().cloned() else {
            return;
        };
        let work = self
            .notation
            .angle_literal(0.0)
            .map_err(CommitFault::from)
            .and_then(|heading| self.judged(tool.op(heading)));
        crate::widgets::message(ui, ToolKind::Sweep.says(&SWEEP_PICKS));
        picks_line_ui(
            ui,
            ("line", 0),
            &crate::seats::seat_line(
                tool.seats(),
                frame::landed_speaker(self.session.landed_pair()),
            ),
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        self.tool_commit_row(ui, ToolKind::Sweep, None, work);
    }

    /// **The shell tool's panel**: the body held and the faces it opens
    /// in their order ([`crate::facelist::FaceList::line`]), how its walls
    /// end beside them where there are any ([`opening_mode_row`]), the freeze
    /// sentence, and the one committed edit, withheld while no body is
    /// held. The shell is inserted at
    /// [`crate::shelltool::default_thickness`], and its thickness is then
    /// its Properties slot row.
    pub(crate) fn shell_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.shell() else {
            return;
        };
        let faces = &tool.faces;
        let line = faces.line(frame::landed_speaker(self.session.landed_pair()));
        let count = faces.count();
        let work = self
            .shortest_edge(faces.target().map(|target| (target.node(), target.body())))
            .and_then(|shortest| {
                Ok(crate::shelltool::default_thickness(
                    self.notation.length,
                    shortest,
                )?)
            })
            .and_then(|thickness| formed(crate::shelltool::op(tool, thickness)));
        crate::widgets::message(ui, ToolKind::Shell.says(&SHELL_PICKS));
        picks_line_ui(
            ui,
            ("line", 0),
            &line,
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        self.walls_end_row(ui);
        if self.tool_commit_row(ui, ToolKind::Shell, Some((count, Picked::Faces)), work) {
            self.tools.clear_picks();
        }
        after_a_later_edit(ui, crate::shelltool::FREEZE_NOTE);
    }

    /// **How the walls end**, chosen while the open tool holds a face to
    /// open: the shell tool's row, and a shell's re-pick's.
    fn walls_end_row(&mut self, ui: &mut egui::Ui) {
        let held = (self.tools.shell())
            .or_else(|| {
                self.tools
                    .repick()
                    .and_then(crate::combine::RepickTool::opening)
            })
            .and_then(crate::shelltool::ShellTool::opens);
        let picked = super::hold::block(ui, "shell walls end", |ui| {
            held.and_then(|open| opening_mode_row(ui, open.mode))
        });
        if let Some(mode) = picked {
            self.tools.end_walls(mode);
        }
    }

    /// **The draft tool's panel**: the neutral plane and the walls held
    /// ([`crate::drafttool::DraftTool::line`]), which way the walls will
    /// lean, and the one committed edit, withheld while a pick is missing.
    /// The draft is inserted at [`crate::drafttool::default_angle`], and its
    /// angle is then its Properties slot row.
    pub(crate) fn draft_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.draft().cloned() else {
            return;
        };
        crate::widgets::message(ui, ToolKind::Draft.says(&DRAFT_PICKS));
        picks_line_ui(
            ui,
            ("line", 0),
            &tool.line(frame::landed_speaker(self.session.landed_pair())),
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        super::hold::block(ui, "draft leans", |ui| {
            // Said of the arrow, so only where one is drawn.
            if (tool.neutral()).is_some_and(|plane| self.session.plane_taken(&plane).is_some()) {
                crate::widgets::message(ui, crate::drafttool::LEANS);
            }
        });
        let work = crate::drafttool::default_angle(self.notation.angle)
            .map_err(CommitFault::from)
            .and_then(|angle| {
                self.read_flat(tool.neutral_face())?;
                self.judged(tool.op(angle, self.session.evaluation()))
            });
        let held = Some((tool.count(), Picked::Walls));
        if self.tool_commit_row(ui, ToolKind::Draft, held, work) {
            self.tools.clear_picks();
        }
        after_a_later_edit(ui, crate::drafttool::FREEZE_NOTE);
    }

    /// The shortest edge of `body`, which a default size is taken from
    /// ([`crate::session::shortest_edge`]); `None` where no body is held.
    ///
    /// # Errors
    ///
    /// What the body waits for: a size taken from no body, or from the one
    /// before the last change, is not the one that the press would insert.
    fn shortest_edge(&self, body: Option<(RecipeNodeId, u32)>) -> Result<Option<f64>, CommitFault> {
        let Some((node, body)) = body else {
            return Ok(None);
        };
        let (_, evaluation) = self.session.run_for([node])?;
        Ok(crate::session::shortest_edge(evaluation, node, body))
    }

    /// Whether the document's run can say if `face`, picked for a plane, is
    /// flat.
    ///
    /// # Errors
    ///
    /// What the face's body waits for: a face that the run has no body for
    /// reads as a curved one.
    fn read_flat(&self, face: Option<&crate::session::FaceSelection>) -> Result<(), CommitFault> {
        match face {
            Some(face) => Ok(self.session.run_for([face.node]).map(drop)?),
            None => Ok(()),
        }
    }

    /// **`op`, a creation, as a commit row's work**: withheld over what
    /// the session would refuse its press with
    /// ([`crate::session::DocSession::creation_refusal`]).
    pub(super) fn judged<'a>(
        &self,
        op: Result<SessionOp, impl Into<CommitFault>>,
    ) -> Result<ClickWork<'a>, CommitFault> {
        let op = op.map_err(Into::into)?;
        match self.session.creation_refusal(&op) {
            Some(refusal) => Err(refusal.into()),
            None => formed(Ok::<_, CommitFault>(op)),
        }
    }

    /// The split tool's panel: the target and the plane it is cut
    /// along, held as picks ([`crate::combine::SplitTool`]), and the one
    /// committed edit, withheld while a pick is missing.
    pub(crate) fn split_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.split().cloned() else {
            return;
        };
        crate::widgets::message(ui, ToolKind::Split.says(&SPLIT_PICKS));
        picks_line_ui(
            ui,
            ("line", 0),
            &tool.line(frame::landed_speaker(self.session.landed_pair())),
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        let waiting = tool
            .seats()
            .awaits_half(0)
            .then(|| (0, Seat::SplitTarget.name().to_owned()));
        if let Some((seat, half)) = half_rows(ui, waiting, &self.theme) {
            self.tools.choose_half(seat, half);
            crate::widgets::hand_keyboard(ui.ctx(), commit_of(ToolKind::Split));
        }
        let op = (self.read_flat(tool.face()))
            .and_then(|()| Ok(tool.offered(self.session.evaluation())?));
        let work = self.judged(op);
        self.tool_commit_row(ui, ToolKind::Split, None, work);
    }

    /// **The re-pick tool's panel**, in the inspector's first rows
    /// while it is open: the slot and the node, what is held for it
    /// ([`crate::combine::RepickTool`]), what moves with a profile put
    /// on another frame, a split's half where the seat holds a split,
    /// the controls of the tool that inserts a set (`Select all edges`,
    /// `Clear picks`), and the one committed edit, withheld while the pick
    /// is missing or is what the slot reads already.
    pub(crate) fn repick_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.repick().cloned() else {
            return;
        };
        let by = frame::landed_speaker(self.session.landed_pair());
        let landed = self.session.landed_pair().map(|(doc, _)| doc);
        let node =
            crate::nodes::said_landed(landed, &pncad::document::sentence!(by.node(tool.node())));
        // What moves with a profile put on another frame, read once per
        // document change (`DocSession::moved_with`).
        let moves = tool
            .draws_on()
            .then(|| self.session.moved_with(tool.node()));
        let prompt = match &moves {
            Some(_) => tool.says(&format_args!(
                "pick the face or datum {node} is drawn on from now on"
            )),
            None => tool.says(&format_args!(
                "pick what the {} of {node} reads from now on",
                tool.slot().label(),
            )),
        };
        crate::widgets::message(ui, prompt);
        picks_line_ui(
            ui,
            ("line", 0),
            &tool.line(by),
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        if let Some(moves) = &moves {
            crate::widgets::message_toned(
                ui,
                crate::combine::moves_line(moves, self.session.committed_doc()),
                &self.theme,
                Tone::Advisory,
            );
        }
        let waiting = tool.awaits_half().then(|| (0, tool.slot().label()));
        if let Some((seat, half)) = half_rows(ui, waiting, &self.theme) {
            self.tools.choose_half(seat, half);
            crate::widgets::hand_keyboard(ui.ctx(), commit_of(ToolKind::Repick));
        }
        if tool.opening().is_some() {
            self.walls_end_row(ui);
        }
        // A set's own controls, the inserting tool's: a blend's
        // `Select all edges`, and `Clear picks`.
        let set = if let Some(edges) = tool.edges() {
            self.all_edges_row(ui, edges.target().or(tool.set_on()));
            Some((edges.count(), Picked::Edges))
        } else {
            tool.faces().map(|faces| (faces.count(), Picked::Faces))
        };
        if self.tool_commit_row_as(
            ui,
            ToolKind::Repick,
            tool.commit(),
            set,
            (self.read_flat(tool.plane_face())).and_then(|()| {
                formed(tool.op(self.session.committed_doc(), self.session.evaluation()))
            }),
        ) {
            self.tools.clear_picks();
        }
    }

    /// **The axis tool's panel**, in the inspector's first rows while it is
    /// open: what to click, or that no line of the profile will do, and
    /// [`NEW_AXIS_LINE`], which needs none and no pointer, with
    /// [`TWIST_IN_PLACE`] for a new screw of a profile. The lines are in
    /// the picture, and the click there is the commit
    /// ([`Self::axis_clicked`]).
    pub(crate) fn axis_tool_ui(&mut self, ui: &mut egui::Ui) {
        use crate::axispick::By;
        let Some(tool) = self.tools.axis().cloned() else {
            return;
        };
        let doc = self.session.committed_doc();
        let by = tool.by();
        let outline = matches!(doc.node(tool.profile()), Some(Node::Path(_)));
        let profile = nodes::name_of(doc, tool.profile());
        let turned = tool
            .turned()
            .map_or_else(|| profile.clone(), |turned| nodes::name_of(doc, turned));
        let lines = self.session.axis_lines_of(&tool);
        super::hold::block(ui, "axis prompt", |ui| {
            let prompt = match &lines {
                Err(NoLines::NoValue) => {
                    format!("{profile} has no lines to pick until it evaluates")
                }
                Err(NoLines::Unfinished(needs)) => {
                    format!("{profile} has no lines to pick yet — {needs}")
                }
                Ok(lines) if lines.iter().all(|line| line.refused.is_some()) => match by {
                    By::Revolve => format!(
                        "{profile} can turn about none of its lines, and a line's hover says why: \
                         turn it about a new line, or draw it to one side of its x or y axis"
                    ),
                    By::Screw if outline => format!(
                        "{profile} can climb about neither of its axes, and a line's hover says \
                         why: a rod's outline is one turn of it, and ends straight up its axis \
                         from where it starts, clear of the axis"
                    ),
                    By::Screw => format!(
                        "{profile} can climb about none of its lines, and a line's hover says why: \
                         climb about a new line, or draw it clear of its x or y axis"
                    ),
                },
                Ok(_) | Err(NoLines::Waits(_)) => {
                    let whose = match tool.turned() {
                        Some(_) => profile.as_str(),
                        None => "it",
                    };
                    match by {
                        By::Revolve => format!(
                            "click the line {turned} turns about: a straight side of {whose}, or \
                             its x or y axis"
                        ),
                        By::Screw => {
                            let offered = |from_last: usize| match &lines {
                                Ok(lines) => (lines.iter().rev().nth(from_last))
                                    .is_some_and(|line| line.refused.is_none()),
                                Err(_) => true,
                            };
                            let axes = match (offered(1), offered(0)) {
                                (true, false) => "x",
                                (false, true) => "y",
                                _ => "x or y",
                            };
                            format!(
                                "click the line {turned} climbs about: the {axes} axis of {profile}"
                            )
                        }
                    }
                }
            };
            crate::widgets::message(ui, by.tool().says(&prompt));
        });
        let (placed, hover) = match self.new_axis_line(&tool) {
            Ok((axis, slide, at)) => {
                let (along, is) = match slide {
                    pncad::document::LineMove::SlideY => ("x", "y"),
                    _ => ("y", "x"),
                };
                let turn = match by {
                    By::Revolve => "turn",
                    By::Screw => "climb",
                };
                let mut hover = format!(
                    "{turn} about a line along {along} at {is} = {at}, clear of {profile}: its \
                     slides and its spin are then rows to move it by"
                );
                if tool.turned().is_none()
                    && let Ok(crate::axispick::Started::Screw(start)) = self.started(&tool, &axis)
                {
                    hover = format!("{}. {hover}", start.said(self.session.committed_doc()));
                }
                (Some((axis, slide)), hover)
            }
            Err(why) => (None, why),
        };
        let blocked = placed.is_none().then_some(hover.as_str());
        let twist = (by == By::Screw && !outline && tool.turned().is_none())
            .then(|| self.twisted(tool.profile()));
        crate::widgets::row(ui, |ui| {
            let button = egui::Button::new(NEW_AXIS_LINE);
            if crate::widgets::gated_button(ui, button, blocked, Some(&hover))
                && let Some((axis, slide)) = placed
            {
                self.turn_about(axis, Some(slide));
            }
            if let Some(twist) = twist {
                let button = egui::Button::new(TWIST_IN_PLACE);
                let waits = twist.as_ref().err().map(String::as_str);
                let hover = format!(
                    "a twisted bar: {profile} turns in its own plane as it climbs out of it, \
                     about a line square to it through its middle, whose place is then two rows"
                );
                if crate::widgets::gated_button(ui, button, waits, Some(&hover))
                    && let Ok(op) = twist
                {
                    self.push_labelled(SCREW_NOUN, op);
                }
            }
            if ui.button(crate::widgets::CANCEL).clicked() {
                self.tools.close();
            }
        });
    }

    /// The value of the axis tool's `profile` as the document has it, or
    /// why there is none, for a button.
    fn line_value(
        &self,
        profile: RecipeNodeId,
    ) -> Result<&pncad::document::NodeValue<f64>, String> {
        (self.session.profile_as_it_stands(profile)).map_err(|why| match why {
            NoLines::Waits(waits) => waits.said(self.session.committed_doc()),
            NoLines::Unfinished(needs) => needs,
            NoLines::NoValue => {
                "the profile does not evaluate, so there is no extent to place a line by".to_owned()
            }
        })
    }

    /// **Opens the axis pick `tool` with what it can be picked from in the
    /// picture**: the view is drawn back where an axis on offer is outside
    /// it, as the axis of a spring is beside a fitted view of its wire.
    /// With no line on offer, either axis, whose hover says why.
    pub(super) fn open_axis_pick(&mut self, tool: crate::axispick::AxisTool) {
        if let (Ok(lines), Some((doc, evaluation))) = (
            self.session.axis_lines_of(&tool),
            self.session.landed_pair(),
        ) {
            let display = self.session.display_view();
            let chord = self.delta.get();
            let none = lines.iter().all(|line| line.refused.is_some());
            let places =
                crate::sketch::profile_lines(doc, evaluation, tool.profile(), &display, chord);
            for drawn in places.iter().filter(|_| !crate::climb::mutant("view")) {
                let axes = (drawn.iter().zip(lines.iter()).enumerate())
                    .filter(|&(at, _)| crate::axispick::is_axis(at, drawn.len()))
                    .filter(|(_, (_, line))| none || line.refused.is_none());
                for (_, (ends, _)) in axes {
                    self.pending_added.extend(ends);
                }
            }
        }
        self.tools.open_axis(tool);
    }

    /// **The line [`NEW_AXIS_LINE`] turns `tool`'s profile about**: the
    /// profile's y axis slid to [`new_axis_x`], or for an outline that rises
    /// along its x, that axis slid so, with the slide that places it and
    /// that as it is written.
    ///
    /// # Errors
    ///
    /// Why there is none, for the button.
    fn new_axis_line(
        &self,
        tool: &crate::axispick::AxisTool,
    ) -> Result<
        (
            pncad::document::Pose2Def<Formula>,
            pncad::document::LineMove,
            String,
        ),
        String,
    > {
        use pncad::document::{LineMove, SketchAxis};
        let value = self.line_value(tool.profile())?;
        let axis = crate::climb::likely_axis(value);
        let (across, slide) = match axis {
            SketchAxis::X => (
                1,
                if crate::climb::mutant("slide") {
                    LineMove::SlideX
                } else {
                    LineMove::SlideY
                },
            ),
            SketchAxis::Y => (0, LineMove::SlideX),
        };
        let clear = match tool.by() {
            crate::axispick::By::Revolve => RING_CLEAR,
            crate::axispick::By::Screw => SPRING_CLEAR,
        };
        let unit = self.notation.length;
        let at = crate::sketch::section_extent(value)
            .and_then(|[lo, hi]| {
                let in_unit = |metres: f64| unit.def().quotient(metres);
                new_axis_x(in_unit(lo[across]), in_unit(hi[across]), clear)
            })
            .ok_or("the profile's extent is not a finite number in the working unit")?;
        let built = || {
            let placed = Formula::written_length(WrittenLength::in_unit(at, unit))?;
            let said = self.session.committed_doc().unparse(&placed);
            let mut slides = [
                self.notation.length_literal(0.0)?,
                self.notation.length_literal(0.0)?,
            ];
            slides[across] = placed;
            let spin = self.notation.angle_literal(0.0)?;
            let line = pncad::document::Pose2Def::moved(axis, slides, spin);
            Ok((line, slide, said))
        };
        built().map_err(|error: DimensionError| tool.by().tool().refuses(&error).to_string())
    }

    /// **The twisted bar of `profile`** ([`TWIST_IN_PLACE`]): about its
    /// middle, at [`crate::climb::twist`]'s climb.
    ///
    /// # Errors
    ///
    /// Why there is none, for the button.
    fn twisted(&self, profile: RecipeNodeId) -> Result<SessionOp, String> {
        let unit = self.notation.length;
        let value = self.line_value(profile)?;
        let none = || "the profile has no size to twist".to_owned();
        let [lo, hi] = crate::sketch::section_extent(value).ok_or_else(none)?;
        let built = || {
            let middle =
                |k: usize| crate::climb::number(pncad::geom::mid_param(lo[k], hi[k]), unit);
            Ok(([middle(0)?, middle(1)?], crate::climb::twist(value, unit)?))
        };
        let (at, start) = built()
            .map_err(|error: DimensionError| ToolKind::ScrewAxis.refuses(&error).to_string())?;
        let crate::climb::Start { climb, extent, .. } = start.ok_or_else(none)?;
        Ok(SessionOp::AddScrew {
            section: profile,
            about: crate::session::ScrewAbout::Across(at),
            climb,
            extent,
        })
    }

    /// **What a click on `line` starts a new screw at**, in words; `None`
    /// for a line that is refused, and where no screw is made.
    pub(crate) fn starts_at(
        &self,
        tool: &crate::axispick::AxisTool,
        line: &crate::axispick::Candidate,
    ) -> Option<String> {
        let crate::axispick::ProfileLine::Axis(axis) = line.line else {
            return None;
        };
        if tool.by() != crate::axispick::By::Screw
            || tool.turned().is_some()
            || line.refused.is_some()
        {
            return None;
        }
        let doc = self.session.committed_doc();
        let value = self.line_value(tool.profile()).ok()?;
        let start = crate::climb::start((doc, tool.profile()), value, axis, self.notation.length)
            .ok()??;
        Some(start.said(doc))
    }

    /// **A click on `line` while the axis tool is open**: the revolve or
    /// the screw made about it, labelled as a sweep's button labels its
    /// node, or the one there is turned about it instead. One that turns
    /// about it already is left as it is, and the pick is over.
    pub(crate) fn axis_clicked(&mut self, line: &crate::axispick::ProfileLine) {
        let doc = self.session.committed_doc();
        if (self.tools.axis()).is_some_and(|tool| tool.reads(doc, line)) {
            self.tools.close();
            return;
        }
        self.turn_about(line.def(), None);
    }

    /// **What a new node of the open axis tool starts at**, about `axis`: a
    /// whole turn, or the climb and the extent that its section suggests.
    ///
    /// # Errors
    ///
    /// Why there is none, in the tool's words.
    fn started(
        &self,
        tool: &crate::axispick::AxisTool,
        axis: &pncad::document::Pose2Def<Formula>,
    ) -> Result<crate::axispick::Started, String> {
        use crate::axispick::{By, Started};
        match tool.by() {
            // period: angle — an angle by construction at f64, where
            // Period::angle() would read the same τ
            By::Revolve => (self.notation.angle_literal(core::f64::consts::TAU))
                .map(Started::Revolve)
                .map_err(|error| error.to_string()),
            By::Screw => {
                let value = self.line_value(tool.profile())?;
                let axis = match axis {
                    pncad::document::Pose2Def::Moved { axis, .. } => *axis,
                    pncad::document::Pose2Def::Along { .. } => crate::climb::likely_axis(value),
                };
                let section = (self.session.committed_doc(), tool.profile());
                crate::climb::start(section, value, axis, self.notation.length)
                    .map_err(|error| error.to_string())?
                    .map(Started::Screw)
                    .ok_or_else(|| "the section has no height along that line".to_owned())
            }
        }
    }

    /// The op that the open axis tool forms about `axis`, pushed; `slide`
    /// is the slide that places a line of its own.
    fn turn_about(
        &mut self,
        axis: pncad::document::Pose2Def<Formula>,
        slide: Option<pncad::document::LineMove>,
    ) {
        let Some(mut tool) = self.tools.axis().cloned() else {
            return;
        };
        let noun = match tool.by() {
            crate::axispick::By::Revolve => REVOLVE_NOUN,
            crate::axispick::By::Screw => SCREW_NOUN,
        };
        let started = self.started(&tool, &axis);
        match tool.op(axis, slide, || started) {
            Ok(op) => {
                if let Some(held) = self.tools.axis_mut() {
                    *held = tool;
                }
                if op.creates_a_node() {
                    self.push_labelled(noun, op);
                } else {
                    self.ops.push(op);
                }
            }
            Err(why) => self
                .notices
                .push(frame::tool_news(&tool.by().tool().refuses(&why))),
        }
    }

    /// The mirror tool's panel: the body and the plane it is reflected
    /// across, held as picks ([`crate::combine::MirrorTool`]), and the
    /// one committed edit, withheld while a pick is missing.
    pub(crate) fn mirror_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.mirror().cloned() else {
            return;
        };
        crate::widgets::message(
            ui,
            ToolKind::Mirror.says(
                &"pick a face: its body mirrors across it — pick another face to mirror across that one; the body becomes its symmetric part, the body and its image fused",
            ),
        );
        picks_line_ui(
            ui,
            ("line", 0),
            &tool.line(frame::landed_speaker(self.session.landed_pair())),
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        let waiting = tool
            .seats()
            .awaits_half(0)
            .then(|| (0, Seat::MirrorBody.name().to_owned()));
        if let Some((seat, half)) = half_rows(ui, waiting, &self.theme) {
            self.tools.choose_half(seat, half);
            crate::widgets::hand_keyboard(ui.ctx(), commit_of(ToolKind::Mirror));
        }
        let op = (self.read_flat(tool.face()))
            .and_then(|()| Ok(tool.offered(self.session.evaluation())?));
        let work = self.judged(op);
        self.tool_commit_row(ui, ToolKind::Mirror, None, work);
    }

    /// The pattern tool's panel: a body pick, the rule and output
    /// choices, and the one committed edit, which writes the defaults
    /// the code owns ([`crate::combine::PatternTool`]): a row along the
    /// target's `x` spaced, rounded up, so the copies clear the body
    /// ([`crate::combine::row_spacing`]), or a ring about
    /// its `z`. Each value is then a row of the pattern.
    ///
    /// The output row is what fuses a pattern into the part: `fused`
    /// commits the family with a `Union` over it, ONE body, where
    /// `instances` commits the family of several bodies.
    pub(crate) fn pattern_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.pattern() else {
            return;
        };
        crate::widgets::message(ui, ToolKind::Pattern.says(&"pick the body"));
        if let Some((seat, half)) = seats_row(
            ui,
            tool.seats(),
            frame::landed_speaker(self.session.landed_pair()),
            &self.theme,
            self.session.doc(),
            self.ops,
        ) {
            self.tools.choose_half(seat, half);
            crate::widgets::hand_keyboard(ui.ctx(), commit_of(ToolKind::Pattern));
        }
        radio_row(
            ui,
            "rule",
            &mut self.drafts.pattern_kind,
            PatternLayoutChoice::ALL,
            PatternLayoutChoice::meaning,
        );
        radio_row(
            ui,
            "output",
            &mut self.drafts.pattern_output,
            PatternOutputChoice::ALL,
            PatternOutputChoice::meaning,
        );
        let work = self.judged(self.pattern_op(&tool));
        self.tool_commit_row(ui, ToolKind::Pattern, None, work);
        // Under the commit, which stands where it did whatever is picked.
        let doc = self.session.committed_doc();
        let Ok(read) = tool.read() else {
            return;
        };
        let keys = crate::session::keys_of(doc, &read).ok();
        let shared = keys.and_then(|keys| keys.said(doc));
        let fused = self.drafts.pattern_output == PatternOutputChoice::Fused;
        let lists = fused.then(|| self.session.fused_in_lists(&read)).flatten();
        let said: Vec<String> = shared.into_iter().chain(lists).collect();
        if !said.is_empty() {
            crate::widgets::message(ui, said.join(" "));
        }
    }

    /// **The pattern `tool`'s commit inserts**, at the defaults the code
    /// owns: a row's spacing is measured off the body it repeats
    /// ([`crate::session::DocSession::step_clear_of`]).
    fn pattern_op(&self, tool: &crate::combine::PatternTool) -> Result<SessionOp, CommitFault> {
        let (output, notation) = (self.drafts.pattern_output, *self.notation);
        let count = crate::combine::PATTERN_COUNT;
        let axis = crate::session::PatternDirection::Axis;
        let read = tool.read()?;
        Ok(match self.drafts.pattern_kind {
            PatternLayoutChoice::Linear => {
                let clears = self.session.step_clear_of(&read)?;
                let spacing = crate::combine::row_spacing(clears, notation.length)?;
                tool.linear_op(output, count, axis(crate::combine::STEP_ALONG), spacing)?
            }
            PatternLayoutChoice::Circular => {
                let step = notation.angle_literal(crate::combine::RING_STEP)?;
                tool.circular_op(output, count, axis(crate::combine::RING_ABOUT), step)?
            }
        })
    }

    /// The projection tool's panel — [`crate::combine::PartTool`],
    /// which authors a placement of `xs[k]`: one pick of a pattern, the index
    /// field, and the one committed edit.
    ///
    /// Called the PROJECTION tool on screen because "part" is already
    /// the word the `Add part…` chooser beside it uses for another
    /// document, and the two gestures have nothing to do with each
    /// other.
    pub(crate) fn projection_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.part() else {
            return;
        };
        crate::widgets::message(
            ui,
            ToolKind::Part.says(&"pick a pattern in the recipe graph to project one of its copies"),
        );
        if let Some((seat, half)) = seats_row(
            ui,
            tool.seats(),
            frame::landed_speaker(self.session.landed_pair()),
            &self.theme,
            self.session.doc(),
            self.ops,
        ) {
            self.tools.choose_half(seat, half);
            crate::widgets::hand_keyboard(ui.ctx(), commit_of(ToolKind::Part));
        }
        let of = CountOf::Instance(tool.pattern());
        let doc = self.session.committed_doc();
        let door = CountDoor {
            scope: &|| doc.var_scope(),
            held: &mut self.drafts.counts,
        };
        part_selector_rows(ui, &self.theme, door, &of, &mut self.drafts.part_instance);
        let op = tool
            .instance_op(self.drafts.part_instance)
            .map_err(CommitFault::from)
            .and_then(|op| self.drafts.shows_its_count(&of, INSTANCE).map(|()| op));
        let work = self.judged(op);
        self.tool_commit_row(ui, ToolKind::Part, None, work);
    }

    /// The blend tool's panel: the steps, the live count of held edges,
    /// the all-edges affordance, the kind choice, the one committed edit,
    /// and the freeze sentence folded under them. The blend is inserted at
    /// [`crate::blend::default_size`], and its size is then its
    /// Properties slot row.
    ///
    /// **The freeze sentence is in reach, and not in the way.** #217
    /// makes the selection a commitment — a later edit that adds an edge
    /// does not extend the blend, and one that strands a picked edge
    /// refuses on the node — which matters to a person choosing the set
    /// for a body they mean to edit, so it is here and not only in the
    /// node's docs, behind the question it answers
    /// ([`after_a_later_edit`]). What the tool opens on is its steps.
    pub(crate) fn blend_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(tool) = self.tools.blend() else {
            return;
        };
        let (target, count) = (tool.target(), tool.count());
        let kind = self.drafts.blend_kind;
        let work = self
            .shortest_edge(target.map(|target| (target.node(), target.body())))
            .and_then(|shortest| Ok(crate::blend::default_size(self.notation.length, shortest)?))
            .and_then(|size| match kind {
                BlendKindChoice::Fillet => formed(tool.fillet_op(size)),
                BlendKindChoice::Chamfer => formed(tool.chamfer_op(size)),
            });
        crate::widgets::message(ui, ToolKind::Blend.says(&BLEND_STEPS));
        // Respoken as the run lands and as its body is renamed: a hold
        // block of its own.
        // Said by the landed document, else the committed one: by label.
        let doc = match self.session.landed_pair() {
            Some((landed, _)) => landed,
            None => self.session.committed_doc(),
        };
        super::hold::block(ui, "blend target", |ui| {
            ui.weak(match target {
                Some(target) => format!(
                    "{} picked on {}",
                    crate::blend::edges_said(count),
                    crate::nodes::said_in(doc, &Said(&target, Speaker::of(doc)).sentence())
                ),
                None => open_pick(EdgeRole::Blended.name()),
            })
        });
        self.all_edges_row(ui, target);
        radio_row(
            ui,
            "blend",
            &mut self.drafts.blend_kind,
            BlendKindChoice::ALL,
            BlendKindChoice::meaning,
        );
        // `Clear picks` is this tool's third button: a set-valued tool
        // needs a way to start the PICKS over without closing the form
        // beside them, which is what `BlendTool::clear` is and what
        // Cancel is not.
        if self.tool_commit_row(ui, ToolKind::Blend, Some((count, Picked::Edges)), work) {
            self.tools.clear_picks();
        }
        after_a_later_edit(ui, FREEZE_NOTE);
    }

    /// **The all-edges affordance** — `editor_core::all_edges` through
    /// the tool's own loading door, which stores what it returns as an
    /// ordinary frozen set: indistinguishable from clicking each edge,
    /// which is exactly why `Node::Fillet` has no every-edge variant.
    ///
    /// The body it is about is the one the held edges are on; with
    /// nothing held, the DRAWN BODY the current selection is a pick
    /// on. So "click the body, press the button" works from a standing
    /// start, and once picking has begun the button cannot move the
    /// tool to another body behind the user's back.
    ///
    /// **A graph click names a body where its node draws one**
    /// ([`crate::pickindex::PickIndex::only_body_of`]). Where it draws
    /// several the click does not say which, so the button is disabled
    /// and says what it wants.
    pub(crate) fn all_edges_row(&mut self, ui: &mut egui::Ui, held: Option<DrawnBody>) {
        let target = held.or_else(|| match self.session.selection() {
            Selection::Node(node) => self.index?.only_body_of(*node),
            selection => DrawnBody::of_selection(selection),
        });
        // A body whose node is still being worked out has no edges to take
        // yet, and no part in the index to know it by.
        let owed = (target
            .map(|body| body.node())
            .or(match self.session.selection() {
                Selection::Node(node) => Some(*node),
                _ => None,
            }))
        .and_then(|node| self.session.waits_for(node));
        let ready = match (self.session.landed_pair(), self.index, target) {
            _ if owed.is_some() => Err(owed.map_or_else(String::new, |waits| {
                waits.said(self.session.committed_doc())
            })),
            (Some(run), Some(index), Some(target)) => Ok((run, index, target)),
            (run, index, _) => {
                Err(no_edge_set(run.is_some(), index.is_some(), self.indexing).to_owned())
            }
        };
        let ((landed, eval), index, target) = match ready {
            Ok(ready) => ready,
            Err(why) => {
                ui.add_enabled(false, egui::Button::new("Select all edges"))
                    .on_disabled_hover_text(why);
                return;
            }
        };
        let clicked = ui
            .button("Select all edges")
            .on_hover_text(
                "every edge of this body as it stands now, stored as a frozen set — \
                 whether the kernel can BLEND that set is its own answer, on the node's badge",
            )
            .clicked();
        if !clicked {
            return;
        }
        // The load reads the LANDED evaluation and the index, and
        // writes tool state: no document edit, so no op —
        // `BlendTool::load_all_edges` is the typed operation, callable
        // with no renderer, and this is its one widget.
        let event = self
            .tools
            .edges_mut()
            .and_then(|tool| tool.load_all_edges(target, landed, eval, index));
        if let Some(event) = event {
            self.notices.push(frame::tool_notice(
                &self.tools.edges_notice(event),
                Some((landed, eval)),
            ));
        }
    }

    /// **A closed tool's door** ([`door`]): one modal tool at a time,
    /// so the click goes to `Tools::open_on`, which closes whatever was
    /// open and holds what is selected as its first pick — both rules
    /// and their arguments live in that value rather than at each door.
    fn tool_door(&mut self, ui: &mut egui::Ui, kind: ToolKind) {
        self.tool_door_as(ui, kind, &kind.button());
    }

    /// [`Self::tool_door`], its button reading `label`.
    fn tool_door_as(&mut self, ui: &mut egui::Ui, kind: ToolKind, label: &str) {
        let entry = door(ui, label);
        let entry = match kind.hover() {
            Some(hover) => entry.on_hover_text(hover),
            None => entry,
        };
        if self
            .says_what_leaving_loses(Way::Open(kind), entry)
            .clicked()
        {
            // Asked for, whether or not it is open already.
            self.tools.show();
            match kind {
                ToolKind::ProfileOnFace => self.open_on_face(),
                kind => self.tools.open_on(kind, self.session.selection()),
            }
        }
    }

    /// **A control that opens or closes a tool, its hover saying what
    /// goes**: what the open tool holds, or with none open the changes
    /// the profile editor holds.
    fn says_what_leaving_loses(&self, way: Way, control: egui::Response) -> egui::Response {
        match self.leaving_loses(way) {
            Some(goes) => control.on_hover_text(goes),
            None => control,
        }
    }

    /// **What leaving the open editor by `way` lets go of**, whichever it
    /// is, as a hover says it.
    pub(crate) fn leaving_loses(&self, way: Way) -> Option<String> {
        let landed = self.session.landed_pair();
        crate::offer::Lost::all_go(&self.drafts.opening_loses(self.tools, way, landed))
    }

    /// **The kind noun of the node a tool's commit creates** —
    /// `node_kind_noun`'s word, which its proposed label counts by —
    /// or `None` for the Place tool, whose Place names no label and
    /// whose every other commit writes a bundle: its form offers no
    /// label ([`Self::tool_commit_row`]). It is read off the tool, not
    /// the op ([`SessionOp::creates_a_node`]), because the label is
    /// offered before the picks make an op; a noun beside an op that
    /// creates no node is said at the commit ([`Self::push_labelled`]).
    /// The
    /// pattern and blend tools create one of two kinds, by the choice
    /// their form holds, and the boolean tool one of three, by the
    /// operation it holds. The mirror tool's noun is the mirror, which
    /// its insert labels and selects, not the union of the symmetric part
    /// it reads into.
    fn tool_noun(&self, kind: ToolKind) -> Option<&'static str> {
        self.drafts.tool_noun(self.tools, kind)
    }

    /// **A create form's label field** (DESIGN.md Band 1, "Node
    /// labels"): the text its node will be labelled with, editable.
    /// Until the person types, it shows the proposal for this moment
    /// ([`nodes::proposed_label`], `Kind N`); nothing is stored until
    /// the form commits ([`Self::push_labelled`]), and a field left
    /// blank commits no label.
    fn creation_label_row(&mut self, ui: &mut egui::Ui, noun: &'static str) {
        let mut text = self.creation_label_text(noun);
        ui.horizontal(|ui| {
            ui.label("label");
            if ui.text_edit_singleline(&mut text).changed() {
                self.drafts.creation_labels.insert(noun, text);
            }
        });
    }

    /// What a create form's label field holds: what was typed, or the
    /// proposal for this moment.
    fn creation_label_text(&self, noun: &'static str) -> String {
        self.drafts
            .creation_labels
            .get(noun)
            .cloned()
            .unwrap_or_else(|| {
                nodes::proposed_label(self.session.doc(), noun)
                    .map(|label| label.as_str().to_owned())
                    .unwrap_or_default()
            })
    }

    /// **A create form's commit, with its label**: `op` queued as
    /// [`SessionOp::CreateLabelled`] when the form's label field holds
    /// a label — the insert and the label as one undo — or alone when
    /// it is blank. A gesture with no label field (the sweep buttons)
    /// holds no draft, so it stores the proposal, `Kind N`. The field's
    /// draft is kept until the creation commits
    /// (`Drafts::creation_landed`), so a refused creation does not cost
    /// what was typed. A text the label rule refuses queues
    /// nothing and is said on the status line.
    fn push_labelled(&mut self, noun: &'static str, op: SessionOp) {
        let text = self.creation_label_text(noun);
        match crate::drafts::label_typed(&text) {
            Ok(label) => {
                match (label, Creation::of(op)) {
                    (Some(label), Ok(creation)) => {
                        self.ops.push(SessionOp::CreateLabelled { creation, label });
                    }
                    (None, Ok(creation)) => self.ops.push(creation.into_op()),
                    // Every form that reaches here creates a node; one
                    // that does not is committed as it is and said.
                    (_, Err(op)) => {
                        self.notices.push(frame::tool_news(
                            &FormKind::Label.refuses(&"this form creates no node to label"),
                        ));
                        self.ops.push(*op);
                    }
                }
            }
            Err(fault) => self
                .notices
                .push(frame::tool_news(&FormKind::Label.refuses(&fault))),
        }
    }

    /// A tool's commit: labelled when the tool creates a node
    /// ([`Self::tool_noun`]), queued alone when it creates none.
    fn push_tool_op(&mut self, noun: Option<&'static str>, op: SessionOp) {
        match noun {
            Some(noun) => self.push_labelled(noun, op),
            None => self.ops.push(op),
        }
    }

    /// **The commit/cancel row every combining tool ends with**, and
    /// the one place their two halves of the close rule live.
    ///
    /// The op is QUEUED and the tool is not closed here: the
    /// application closes it when the op actually commits
    /// (`perform_batch`), so a refusal at the session door leaves the
    /// held picks in place to correct instead of costing all of them.
    /// Cancel closes immediately, being the door that means "drop
    /// these picks".
    ///
    /// `work` is the tool's commit as its door forms it: the commit is
    /// drawn greyed over a fault that withholds it
    /// ([`CommitFault::withholds`]), saying it on its hover and under the
    /// row ([`Self::withheld_ui`]): the one way a tool's commit is
    /// withheld, whatever is missing or refused.
    /// `held` is a set-holding tool's count of picks and what they are,
    /// for the `Clear picks` drawn beside the commit; the answer is
    /// whether that was clicked.
    pub(crate) fn tool_commit_row(
        &mut self,
        ui: &mut egui::Ui,
        kind: ToolKind,
        held: Option<(usize, Picked)>,
        work: Result<ClickWork<'_>, CommitFault>,
    ) -> bool {
        self.tool_commit_row_as(ui, kind, kind.commit(), held, work)
    }

    /// [`Self::tool_commit_row`], its commit button reading `commit`.
    pub(crate) fn tool_commit_row_as(
        &mut self,
        ui: &mut egui::Ui,
        kind: ToolKind,
        commit: String,
        held: Option<(usize, Picked)>,
        work: Result<ClickWork<'_>, CommitFault>,
    ) -> bool {
        let noun = self.tool_noun(kind);
        if let Some(noun) = noun.filter(|_| kind.offers_label()) {
            self.creation_label_row(ui, noun);
        }
        let mut clear = false;
        let loses = self.leaving_loses(Way::Close);
        let withheld = work.as_ref().err().filter(|fault| fault.withholds());
        let doc = self.session.committed_doc();
        let why = withheld
            .map(|fault| crate::nodes::said_in(doc, &fault.withheld_said(Speaker::of(doc)).0));
        let closing = crate::widgets::commit_row(ui, commit, why.as_deref(), |ui| {
            if let Some((count, picked)) = held {
                clear = clear_picks_button(ui, count, picked, why.as_deref());
            }
        });
        self.withheld_ui(ui, withheld);
        crate::widgets::take_keyboard(ui.ctx(), commit_of(kind), closing.live);
        if closing.commit {
            match work.and_then(|work| work(self.drafts, *self.notation)) {
                Ok(op) => self.push_tool_op(noun, op),
                Err(error) => {
                    self.notices.push(frame::tool_news(&kind.refuses(&error)));
                }
            }
        }
        let cancel = match loses {
            Some(goes) => closing.cancel.on_hover_text(goes),
            None => closing.cancel,
        };
        if cancel.clicked() {
            self.tools.close();
        }
        clear
    }
}

/// What the commit of tool `kind` is called where the keyboard is handed
/// to it ([`crate::widgets::hand_keyboard`]), by a press that settles what
/// it waited for.
fn commit_of(kind: ToolKind) -> egui::Id {
    egui::Id::new("a tool's commit").with(kind.name())
}

/// What the blend tool asks for, in the order it is done: the size is
/// the blend's own row, which its commit puts the cursor in.
const BLEND_STEPS: &str = "pick the edges, commit, then type the size";

/// The fold [`after_a_later_edit`] draws its note under.
pub(crate) const AFTER_A_LATER_EDIT: &str = "If the body changes later";

/// **What a later edit does to a tool's stored picks**, `note`, folded:
/// the last thing in the tool's form, so opening it moves nothing.
fn after_a_later_edit(ui: &mut egui::Ui, note: &str) {
    crate::widgets::fold(ui, AFTER_A_LATER_EDIT)
        // Each tool's its own, so opening one leaves the other shut.
        .id_salt(note)
        .show(ui, |ui| crate::widgets::message(ui, note));
}

/// **What a tool's picks are, for its `Clear picks`**: what a click
/// drops, said on its live hover.
#[derive(Clone, Copy)]
pub(crate) enum Picked {
    /// The blend tool's edges.
    Edges,
    /// The boolean tool's bodies.
    Bodies,
    /// The loft tool's sections.
    Sections,
    /// The shell tool's body and faces.
    Faces,
    /// The draft tool's neutral plane and walls.
    Walls,
    /// The pull and the faces of a claim about a mould.
    Moulded,
}

impl Picked {
    /// What a click does, live.
    fn drops(self) -> &'static str {
        match self {
            Self::Edges => "drop every picked edge and start on any body",
            Self::Bodies => "drop every picked body",
            Self::Sections => "drop every picked section",
            Self::Faces => "drop the body and every picked face, and start on any body",
            Self::Walls => "drop the neutral plane and every picked wall",
            Self::Moulded => "drop the pull and every picked face",
        }
    }
}

/// **A tool's `Clear picks`**, live while `count` picks are held. No
/// operation stands behind it — clearing is tool state — so with
/// nothing held its disabled hover is the commit's own withheld reason,
/// `withheld`, which names the pick the tool waits for; the live hover
/// is what [`Picked`] drops.
///
/// Answers whether it was clicked, which a disabled button never is.
fn clear_picks_button(
    ui: &mut egui::Ui,
    count: usize,
    picked: Picked,
    withheld: Option<&str>,
) -> bool {
    let button = ui.add_enabled(count > 0, egui::Button::new("Clear picks"));
    if count > 0 {
        button.on_hover_text(picked.drops()).clicked()
    } else {
        let why = withheld.unwrap_or(NONE_PICKED);
        button
            .on_disabled_hover_text(format!("{why}, so there is nothing to clear"))
            .clicked()
    }
}

/// **The creation forms' own widgets, driven** —
/// `crate::pane::headless` carries the harness and what it can and
/// cannot reach.
/// **Why `Select all edges` has no set to load**, one sentence per
/// absence, the first the reader cannot act past: nothing evaluated, no
/// index of what is drawn (on its way or not, by `seam`), and only then
/// no body named, which a graph selection cannot be without an index.
fn no_edge_set(evaluated: bool, indexed: bool, seam: crate::pickcache::IndexSeam) -> &'static str {
    use crate::pickcache::IndexSeam;
    match (evaluated, indexed, seam) {
        (false, _, _) => "nothing has been evaluated yet, so no body has edges to select",
        (true, false, IndexSeam::Building) => {
            "the picture is still being indexed: its bodies' edges can be selected once it is"
        }
        (true, false, IndexSeam::Idle) => {
            "the picture has no pick index and none is being built, so its bodies' edges \
             cannot be selected"
        }
        (true, true, _) => {
            "select a body first; of a node that draws several, click an edge or a face of the one"
        }
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use pncad::document::{Doc, ProfileProgram, RecipeNodeId, Speaker};
    use pncad::geom_core::Tol;
    use pncad::prelude::{CapEnd, EntityKind, StableName};

    use super::{
        CountDoor, CountOf, Picked, assertion_claim_rows, clear_picks_button, mate_picks_row,
        part_selector_rows, seats_row,
    };
    use crate::combine::BooleanTool;
    use crate::drafts::Refused;
    use crate::frame::Tone;
    use crate::pane::headless::{painted_after_clicking, painted_text, painted_while_hovering};
    use crate::placement::PlacementEditor;
    use crate::session::FaceSelection;
    use crate::theme::Theme;
    use pncad::select::SplitHalf;
    use pncad::topo::BooleanOp;

    /// **The discard control is there only while something is
    /// pending**, and says what it drops.
    #[test]
    fn discard_is_drawn_only_while_a_draft_is_pending() {
        let idle = painted_text(|ui| {
            let _clicked = super::discard_control(ui, false);
        });
        assert!(!idle.contains(super::DISCARD), "nothing pending: {idle}");
        let held = painted_while_hovering(super::DISCARD, 0, |ui| {
            let _clicked = super::discard_control(ui, true);
        });
        assert!(held.contains("drop the pending changes"), "{held}");
    }

    /// **The assertion form asks for the measure and nothing about the
    /// bound's shape**: one create button, which inserts at least
    /// (`AssertionTool::relation`); the shape is the requirement's own
    /// row once it is inserted.
    ///
    /// Red if the form offers a shape, or a fresh tool inserts another.
    #[test]
    fn the_assertion_form_offers_no_bound_shape_and_inserts_at_least() {
        let mut drafts = crate::drafts::Drafts::default();
        let painted = painted_text(|ui| {
            assertion_claim_rows(
                ui,
                &Theme::DEFAULT,
                &mut drafts,
                &crate::combine::AssertionTool::new(),
                &crate::combine::PairReads::Unasked,
            );
        });
        for (_, label) in crate::combine::BOUND_SHAPES {
            assert!(!painted.contains(label), "{label:?} offered: {painted}");
        }
        assert_eq!(
            crate::combine::AssertionTool::new().relation(),
            pncad::document::AssertionRelation::AtLeast
        );
    }

    /// **The placement panel's picks, painted**: a line per side, the
    /// seat's word alone for one that holds a pick, whose swatch and hover
    /// say the rest, and what fills it for an open one; nothing for a row
    /// there is not.
    #[test]
    fn the_placement_panel_says_each_sides_seat_and_what_fills_an_open_one() {
        let tol = Tol::witness();
        let doc = Doc::<ProfileProgram>::empty_derived("mate-row", tol);
        let (doc, profile) =
            crate::test_support::inserted(&doc, crate::test_support::square(0.02), tol);
        let (doc, extrude) = crate::test_support::inserted(
            &doc,
            pncad::document::Node::Extrude {
                profile: profile.into(),
                distance: crate::test_support::len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (doc, copy) = crate::test_support::placed(&doc, extrude, tol);
        let evaluation = editor_core::test_support::evaluate(
            &doc,
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            tol,
        );
        // The speaker the panel is drawn with.
        let by = crate::frame::landed_speaker(Some((&doc, &evaluation)));
        let painted = |tool: &PlacementEditor| {
            painted_text(|ui| {
                let shown = |_: &crate::marks::Referent| crate::marks::Shown::Drawn;
                let theme = &Theme::DEFAULT;
                mate_picks_row(
                    ui,
                    tool,
                    (0, crate::placement::RowKey::nth(1)),
                    by,
                    &shown,
                    theme,
                    &doc,
                    &mut Vec::new(),
                );
            })
        };
        assert_eq!(painted(&PlacementEditor::new()), "");
        // The editor on the copy: a pick on it is `on`, a pick on any
        // other body `to`.
        let cap = |drawn: RecipeNodeId| FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node: extrude,
                path: vec![editor_core::test_support::cap_role(
                    &doc,
                    extrude,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                )],
            },
            node: drawn,
            body: 0,
        };
        let mut tool = PlacementEditor::edit(&doc, copy).expect("a placement");
        tool.add_mate(pncad::document::VarKind::Plane);
        assert_eq!(
            painted(&tool),
            "on:\nplane: pick a flat face\nto:\nplane: pick a flat face"
        );
        tool.pick(&doc, cap(copy));
        assert_eq!(painted(&tool), "on:\nplane\nto:\nplane: pick a flat face");
        tool.pick(&doc, cap(extrude));
        assert_eq!(
            painted(&tool),
            "on:\nplane\nto:\nplane\non\nExtrude",
            "the body picked as itself is `to`, whose line says it"
        );
    }

    /// **The boolean panel's picks, painted**: a union's members in
    /// pick order, any number of them; a subtraction's two seats by
    /// role, the body KEPT named before the second is picked.
    #[test]
    fn the_boolean_panel_lists_members_and_names_subtracts_seats() {
        let doc = Doc::<ProfileProgram>::empty_derived("seats-row", Tol::witness());
        let node = |n| RecipeNodeId::new(0, test_utils::refusal::tagged(n));
        let mut tool = BooleanTool::new();
        let painted = |tool: &BooleanTool| {
            painted_text(|ui| {
                crate::widgets::message_toned(
                    ui,
                    crate::nodes::said(&tool.line(Speaker::of(&doc))),
                    &Theme::DEFAULT,
                    Tone::Advisory,
                );
            })
        };
        assert_eq!(painted(&tool), "none picked");
        for n in [3, 5, 7] {
            tool.pick(&doc, node(n));
        }
        // The empty document holds none of them: each is words, its tag
        // on the line's hover (G4), the three told apart there.
        assert_eq!(
            painted(&tool),
            "member 1: a node not in this document; member 2: a node not in this document; \
             member 3: a node not in this document"
        );
        let hovered: Vec<RecipeNodeId> = tool
            .line(Speaker::of(&doc))
            .runs()
            .iter()
            .filter_map(|run| match run {
                pncad::document::Run::ByTag(pncad::document::ByTag::Absent(_, id)) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(hovered, [node(3), node(5), node(7)]);
        let mut subtract = BooleanTool::new();
        subtract.set_operation(BooleanOp::Subtract);
        subtract.pick(&doc, node(3));
        assert_eq!(
            painted(&subtract),
            "body kept: a node not in this document; body removed: none picked"
        );
        subtract.pick(&doc, node(5));
        assert_eq!(
            painted(&subtract),
            "body kept: a node not in this document; body removed: a node not in this document"
        );
    }

    /// **A body seat holding a split picked in the graph offers its two
    /// halves**, and a click answers that seat and the half it chose —
    /// what the panel hands the open tool.
    #[test]
    fn a_seat_holding_a_split_offers_its_halves() {
        use crate::test_support::inserted;
        let tol = Tol::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("seats-half", tol);
        let tool = editor_core::test_support::plane_on(
            &doc,
            block,
            [0.0, 0.0, 0.001],
            [0.0, 0.0, 1.0],
            Tol::witness(),
        );
        let (doc, split) = inserted(
            &doc,
            pncad::document::Node::Split {
                target: block.into(),
                tool,
            },
            tol,
        );
        let mut tool = crate::combine::SplitTool::new();
        tool.pick(&doc, split);
        let mut chosen = None;
        let drawn = painted_after_clicking(SplitHalf::Below.name(), |ui| {
            let by = Speaker::of(&doc);
            if let Some(choice) =
                seats_row(ui, tool.seats(), by, &Theme::DEFAULT, &doc, &mut Vec::new())
            {
                chosen = Some(choice);
            }
        });
        assert!(drawn.contains("half not chosen"), "{drawn}");
        assert_eq!(chosen, Some((0, SplitHalf::Below)), "{drawn}");
    }

    /// **A boolean pick reading a family offers its members**, one
    /// button each, and a click answers the pick and the member's index
    /// values; a family over [`super::MEMBER_BUTTONS`] offers a member
    /// number and one read button instead.
    #[test]
    fn a_boolean_pick_reading_a_family_offers_its_members() {
        let tol = Tol::witness();
        for (count, target, want) in [(2, "[1]", vec![1]), (10, "read [0]", vec![0])] {
            let (doc, block, _) = crate::test_support::boss_on_block("members-row", tol);
            let (doc, row) = crate::test_support::row_of_copies(
                &doc,
                block,
                count,
                (pncad::document::TargetAxis::X, 0.1),
                tol,
            );
            let mut tool = BooleanTool::new();
            tool.pick(&doc, row);
            assert!(
                crate::nodes::said(&tool.line(Speaker::of(&doc))).contains("every member"),
                "{}",
                crate::nodes::said(&tool.line(Speaker::of(&doc)))
            );
            let mut chosen = None;
            let drawn = painted_after_clicking(target, |ui| {
                let waiting = super::boolean_family_picks(&tool, &doc);
                if let Some(choice) = super::member_rows(
                    ui,
                    &Theme::DEFAULT,
                    CountDoor::nameless(&mut Refused::default()),
                    waiting,
                ) {
                    chosen = Some(choice);
                }
            });
            assert!(drawn.contains("member 1: read member"), "{drawn}");
            assert!(
                !drawn.contains("[9]"),
                "a large family is not one button per member: {drawn}"
            );
            assert_eq!(chosen, Some((0, Some(want))), "{count} members: {drawn}");
        }
    }

    /// **A narrowed read at a seat taking every member is offered every
    /// member back**, and a click answers the pick with no member; a read
    /// still whole is offered none.
    #[test]
    fn a_narrowed_member_row_offers_every_member_back() {
        let tol = Tol::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("members-widen", tol);
        let (doc, row) = crate::test_support::row_of_copies(
            &doc,
            block,
            2,
            (pncad::document::TargetAxis::X, 0.1),
            tol,
        );
        let mut tool = BooleanTool::new();
        tool.pick(&doc, row);
        let whole = painted_after_clicking("[1]", |ui| {
            let _ = super::member_rows(
                ui,
                &Theme::DEFAULT,
                CountDoor::nameless(&mut Refused::default()),
                super::boolean_family_picks(&tool, &doc),
            );
        });
        assert!(
            !whole.contains(super::EVERY_MEMBER),
            "a read still whole has nothing to widen: {whole}"
        );
        tool.choose_member(0, vec![1]);
        let mut chosen = None;
        let drawn = painted_after_clicking(super::EVERY_MEMBER, |ui| {
            if let Some(choice) = super::member_rows(
                ui,
                &Theme::DEFAULT,
                CountDoor::nameless(&mut Refused::default()),
                super::boolean_family_picks(&tool, &doc),
            ) {
                chosen = Some(choice);
            }
        });
        assert_eq!(chosen, Some((0, None)), "{drawn}");
    }

    /// **A member clicked stays under the pointer**: the click narrows
    /// the read, so the row gains [`super::EVERY_MEMBER`] on the next
    /// frame, and that button arrives after the member buttons, which
    /// keep their places.
    #[test]
    fn a_member_clicked_does_not_move_from_under_the_pointer() {
        let tol = Tol::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("members-still", tol);
        let (doc, row) = crate::test_support::row_of_copies(
            &doc,
            block,
            3,
            (pncad::document::TargetAxis::X, 0.1),
            tol,
        );
        let mut tool = BooleanTool::new();
        tool.pick(&doc, row);
        let mut painted_every = false;
        let [before, clicked, after] = crate::pane::headless::rects_around_clicking("[0]", |ui| {
            let waiting = super::boolean_family_picks(&tool, &doc);
            painted_every |= waiting.iter().any(|row| row.widens);
            if let Some((pick, at)) = super::member_rows(
                ui,
                &Theme::DEFAULT,
                CountDoor::nameless(&mut Refused::default()),
                waiting,
            ) {
                tool.choose_members(pick, at);
            }
        });
        assert!(
            painted_every,
            "the click narrowed the read, so the row widens"
        );
        assert_eq!(clicked, before, "on the frame clicked");
        assert_eq!(
            after, before,
            "and on the frame after, with every member offered"
        );
    }

    /// The part form paints the index field with its numbering
    /// sentence.
    #[test]
    fn the_part_form_paints_the_index() {
        let mut instance = 3_i64;
        let drawn = painted_text(|ui| {
            part_selector_rows(
                ui,
                &Theme::DEFAULT,
                CountDoor::nameless(&mut Refused::default()),
                &CountOf::Instance(None),
                &mut instance,
            )
        });
        assert!(drawn.contains("instance"), "{drawn}");
        assert!(
            drawn.contains("numbered from zero"),
            "the field says where the numbering starts: {drawn}"
        );
    }

    /// **The projection panel says what a projection does to the
    /// picture** — the copy it selects is read alone and drawn where it
    /// stands, and a person should hear that before the click, not
    /// discover it after.
    #[test]
    fn the_part_form_says_what_the_projection_draws() {
        let mut instance = 1_i64;
        let drawn = painted_text(|ui| {
            part_selector_rows(
                ui,
                &Theme::DEFAULT,
                CountDoor::nameless(&mut Refused::default()),
                &CountOf::Instance(None),
                &mut instance,
            )
        });
        assert!(
            drawn.contains("the selected copy is read out of the pattern as a body of its own"),
            "{drawn}"
        );
        assert!(
            drawn.contains("a pick on any of them in the viewport"),
            "and where the rest can still be reached from: {drawn}"
        );
    }

    /// **`Clear picks` says why while it is disabled** — hovered with
    /// nothing held, it paints its own sentence, and not the enabled
    /// one that egui would have shown nobody.
    #[test]
    fn clear_picks_with_nothing_held_says_there_is_nothing_to_clear() {
        let hovered = painted_while_hovering("Clear picks", 0, |ui| {
            clear_picks_button(ui, 0, Picked::Edges, Some("no edges to blend picked yet"));
        });
        assert!(
            hovered.contains("no edges to blend picked yet, so there is nothing to clear"),
            "{hovered}"
        );
        assert!(!hovered.contains("drop every picked edge"), "{hovered}");
    }

    /// And holding picks, the same hover paints what a click does.
    #[test]
    fn clear_picks_with_picks_held_says_what_it_drops() {
        let hovered = painted_while_hovering("Clear picks", 0, |ui| {
            clear_picks_button(ui, 3, Picked::Edges, None);
        });
        assert!(
            hovered.contains("drop every picked edge and start on any body"),
            "{hovered}"
        );
        assert!(!hovered.contains("nothing to clear"), "{hovered}");
    }
}

/// **Where this pane's sentences LAND** — each measured in a pane
/// narrower than the sentence, through `crate::pane::headless`, as
/// `crate::pane::properties`'s `layout_tests` measure that pane's.
///
/// A sentence drawn beside a control in a `ui.horizontal` is laid out
/// from the control's right-hand edge at infinite width; each row here
/// holds that it is on a line of its own instead, under the control it
/// is about.
#[cfg(test)]
mod no_edge_set_said {
    use super::no_edge_set;
    use crate::pickcache::IndexSeam::{Building, Idle};

    /// **Each absence is said as itself**: a body is asked for only where
    /// one could be named, and an index on its way is not one that is not
    /// coming.
    #[test]
    fn each_absence_has_its_own_sentence() {
        let asks = |said: &str| said.contains("select a body first");
        let said = [
            no_edge_set(false, false, Idle),
            no_edge_set(true, false, Building),
            no_edge_set(true, false, Idle),
            no_edge_set(true, true, Idle),
        ];
        assert_eq!(said.map(asks), [false, false, false, true]);
        assert!(said[1].contains("still being indexed"), "{}", said[1]);
        assert!(said[2].contains("none is being built"), "{}", said[2]);
        assert!(said[0].contains("evaluated"), "{}", said[0]);
    }
}

#[cfg(test)]
mod layout_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use std::path::PathBuf;

    use eframe::egui;
    use pncad::document::DocumentId;

    use super::{part_entry, part_window};
    use crate::pane::headless::{
        SLACK, assert_inside, assert_under, drawn_in, find, landed_after, painted_while_hovering,
    };
    use crate::parts::{PartEntry, Unpickable};
    use crate::theme::Theme;

    /// A narrow pane, and wider than `crate::widgets::message_floor`,
    /// so these rows read the region and not the floor.
    const REGION: f32 = 260.0;

    /// **A part's id is on its file name's hover only**: the row paints
    /// the file name and no id, and a pointer resting on the name shows
    /// the id, which tells two same-named files apart.
    #[test]
    fn a_parts_id_is_shown_on_its_file_names_hover_only() {
        let entry = PartEntry {
            id: DocumentId(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef),
            path: PathBuf::from("lid.pncad"),
            unpickable: None,
        };
        let (_, painted) = drawn_in(REGION, |ui| {
            part_entry(ui, &Theme::DEFAULT, &entry);
        });
        assert!(
            painted
                .iter()
                .all(|line| !line.text.contains(&entry.id.to_string())),
            "no id is painted: {:?}",
            painted.iter().map(|line| &line.text).collect::<Vec<_>>()
        );
        let hovered = painted_while_hovering(&entry.file_name(), 0, |ui| {
            ui.allocate_ui(egui::vec2(REGION, 800.0), |ui| {
                part_entry(ui, &Theme::DEFAULT, &entry);
            });
        });
        assert!(
            hovered.contains(&entry.id.to_string()),
            "the id is on the name's hover: {hovered}"
        );
    }

    /// **A document with no product is listed greyed, its reason in
    /// plain view, and Open beside it**: the reason is the refusal the
    /// pick answers, and Open names the file.
    #[test]
    fn a_part_with_no_product_says_why_in_plain_view_beside_open() {
        let entry = PartEntry {
            id: DocumentId(7),
            path: PathBuf::from("/parts/pin.pncad"),
            unpickable: Some(Unpickable::NoProduct),
        };
        let (region, painted) = drawn_in(REGION, |ui| {
            part_entry(ui, &Theme::DEFAULT, &entry);
        });
        let reason = find(
            &painted,
            "pin.pncad has no product: open it and add a body to its product",
        );
        assert_inside(region, reason);
        assert_under(find(&painted, "pin.pncad"), reason);
        assert_under(reason, find(&painted, "Open pin.pncad"));
    }

    /// **A part's file name is bounded by the pane, and whole on
    /// hover**: one line inside the pane however long the name, and the
    /// full name in the tooltip of a pointer resting on it.
    #[test]
    fn a_long_file_name_is_elided_inside_the_pane_and_whole_on_hover() {
        let entry = PartEntry {
            id: DocumentId(7),
            path: PathBuf::from(
                "outer-enclosure-lid-with-the-long-hinge-and-the-second-gasket-groove.pncad",
            ),
            unpickable: None,
        };
        let (region, painted) = drawn_in(REGION, |ui| {
            part_entry(ui, &Theme::DEFAULT, &entry);
        });
        let name = find(&painted, &entry.file_name());
        assert_eq!(name.rows.len(), 1, "one line, not {:?}", name.rows);
        assert_inside(region, name);

        let hovered = painted_while_hovering(&entry.file_name(), 0, |ui| {
            ui.allocate_ui(egui::vec2(REGION, 800.0), |ui| {
                part_entry(ui, &Theme::DEFAULT, &entry);
            });
        });
        assert_eq!(
            hovered.matches(&entry.file_name()).count(),
            2,
            "the elided name and the whole one in its tooltip: {hovered}"
        );
    }

    /// **The chooser's window takes the width of the pane that opens
    /// it, each time it is opened** — at least that width in a wide
    /// pane, and in a narrow one reopened after a wide one, no more
    /// than that width, so its sentences wrap there.
    ///
    /// One context across both opens, because what egui carries from
    /// the first open to the second is its memory of the window's
    /// size. Two frames per open, because a window paints nothing on
    /// the frame it first appears.
    #[test]
    fn the_part_chooser_takes_the_width_of_the_pane_each_time_it_opens() {
        const WIDE: f32 = 600.0;
        let sentence = "this directory holds no documents at all — not even the open \
                        document's own file, which has gone from it";
        // (opener width, or `None` for a frame with the chooser closed)
        let frames = [Some(WIDE), Some(WIDE), None, Some(REGION), Some(REGION)];
        let widths = core::cell::RefCell::new(Vec::new());
        let mut frame = 0;
        let painted = landed_after(frames.len(), |ui| {
            if let Some(Some(width)) = frames.get(frame) {
                ui.allocate_ui(egui::vec2(*width, 800.0), |opener| {
                    let shown =
                        part_window(opener, opener.ctx().content_rect()).show(opener.ctx(), |ui| {
                            crate::widgets::message(ui, sentence);
                        });
                    let drawn = shown.map_or(f32::NAN, |shown| shown.response.rect.width());
                    widths.borrow_mut().push((*width, drawn));
                });
            }
            frame += 1;
        });
        for (opener, drawn) in widths.borrow().iter().skip(1) {
            assert!(
                (drawn - opener).abs() <= SLACK,
                "a chooser opened from a {opener}-point pane is {drawn} points wide \
                 ({:?})",
                widths.borrow()
            );
        }
        let said = find(&painted, sentence);
        assert!(
            said.rows.len() > 1,
            "the sentence is longer than the pane, so it wraps ({:?})",
            said.rows
        );
        let left = said
            .rows
            .iter()
            .map(egui::Rect::left)
            .fold(f32::INFINITY, f32::min);
        // A pane as wide as the opener's, starting where the window's
        // text does: the window sits wherever egui places it.
        let pane = egui::Rect::from_min_size(egui::pos2(left, 0.0), egui::vec2(REGION, 1.0));
        assert_inside(pane, said);
    }
}

/// **How loud this pane's verdicts are drawn**, read off the paint and
/// held against fixed colours ([`crate::pane::headless::Voices`]),
/// through the free functions the pane calls — so a literal tone put
/// back at a draw site, or a value that answers the wrong tone, turns
/// a row red.
#[cfg(test)]
mod tone_tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::Arc;

    use pncad::document::DocumentId;

    use super::part_listing;
    use crate::pane::headless::{Landed, Voices, find, find_opening, landed_voiced};
    use crate::parts::{PartCensus, PartChooser, StoreRead};
    use crate::theme::Theme;

    /// The chooser over a read of `dir` whose scan answered `documents`,
    /// drawn for a document none of them is.
    fn listed(
        dir: Option<&str>,
        documents: Option<BTreeMap<DocumentId, PathBuf>>,
    ) -> (Vec<Landed>, Voices) {
        let read = StoreRead::scanned(dir.map(PathBuf::from), documents);
        let chooser = PartChooser::opened(PartCensus::of(Arc::new(read), DocumentId(1)));
        landed_voiced(&Theme::DEFAULT, |ui, theme| {
            part_listing(ui, theme, &chooser);
        })
    }

    /// **A chooser with no directory says so once, loud** — the
    /// refusal's own sentence, and no quiet "no directory" over it.
    #[test]
    fn a_chooser_with_no_directory_says_so_once_and_loud() {
        let (painted, voices) = listed(None, None);
        assert_eq!(
            find_opening(&painted, "parts are added from the folder").ink,
            Some(voices.actionable)
        );
        assert_eq!(
            painted.len(),
            1,
            "one line: {:?}",
            painted.iter().map(|l| &l.text).collect::<Vec<_>>()
        );
    }

    /// **An empty listing is loud**: the open document's own file has
    /// gone, and what is placed will stop resolving. The directory it
    /// read is a report, and quiet.
    #[test]
    fn an_empty_listing_is_drawn_loud_under_a_quiet_header() {
        let (painted, voices) = listed(Some("/parts"), Some(BTreeMap::new()));
        assert_eq!(
            find_opening(&painted, "this directory holds no documents at all").ink,
            Some(voices.actionable)
        );
        assert_eq!(find(&painted, "parts in /parts").ink, Some(voices.weak));
    }

    /// **A listing is a report**, and its header is quiet.
    #[test]
    fn a_listing_is_drawn_quiet() {
        let id = DocumentId(7);
        let (painted, voices) = listed(
            Some("/parts"),
            Some(BTreeMap::from([(
                id,
                PathBuf::from("/parts/bracket.pncad"),
            )])),
        );
        assert_eq!(find(&painted, "parts in /parts").ink, Some(voices.weak));
        assert!(
            painted.iter().any(|line| line.text == "bracket.pncad"),
            "the part is listed by its file name"
        );
    }

    /// **A folder holding only the open document is a report, quiet**:
    /// the open document is not listed, so the listing is empty, and
    /// nothing has gone wrong.
    #[test]
    fn a_folder_with_only_the_open_document_is_said_quietly() {
        let (painted, voices) = listed(
            Some("/parts"),
            Some(BTreeMap::from([(
                DocumentId(1),
                PathBuf::from("/parts/plate.pncad"),
            )])),
        );
        assert_eq!(
            find(
                &painted,
                "this directory holds no other document to add as a part"
            )
            .ink,
            Some(voices.weak)
        );
        assert!(
            painted.iter().all(|line| line.text != "plate.pncad"),
            "the open document is not listed"
        );
    }
}

/// **An extrude's default depth**: off the profile's whole extent, arcs
/// included, at one figure of the working unit.
#[cfg(test)]
mod extrude_default_depth {
    #![allow(clippy::expect_used, clippy::panic)]

    use pncad::document::{Doc, LoopEntry, LoopProgram, ProfileProgram};
    use pncad::geom_core::Tol;

    use super::profile_extent;
    use crate::session::{DocSession, SessionOp};

    /// The x extent of a profile of `loops`, as the evaluation holds it.
    fn extent(loops: Vec<LoopEntry<pncad::document::Formula>>) -> Option<(f64, f64)> {
        let tol = Tol::witness();
        let mut session =
            DocSession::inline(Doc::<ProfileProgram>::empty_derived("axis", tol), tol);
        let made = session
            .perform(SessionOp::AddProfile { loops })
            .made
            .expect("the profile is inserted");
        session.pump();
        let evaluation = session.evaluation().expect("the inline seam landed");
        profile_extent(evaluation.value(made).expect("the profile evaluates"))
            .map(|[lo, hi]| (lo[0], hi[0]))
    }

    /// **A circle split only at its top and bottom has vertices that
    /// span no x**: its extent is its arcs' circles', so the depth is
    /// read off the circle and not off its seam.
    #[test]
    fn the_extent_reaches_an_arcs_circle_where_no_vertex_does() {
        let split = LoopProgram::circle_split(0.02, 0.0, 0.005, 2, core::f64::consts::FRAC_PI_2)
            .expect("a finite circle");
        let (lo, hi) = extent(vec![split.into()]).expect("a circle has an extent");
        assert!(
            (lo - 0.015).abs() < 1e-12 && (hi - 0.025).abs() < 1e-12,
            "the circle's whole width, not its seam's: {lo}..{hi}"
        );
    }

    #[test]
    fn an_ellipses_extent_touches_it_on_every_side() {
        use pncad::geom_core::{Ellipse2, Point2, UnitVec2};
        for angle in [0.0, 0.3, 1.2, 2.5] {
            let e = Ellipse2 {
                centre: Point2::new(0.25, -0.5),
                principal: UnitVec2::of_angle(angle),
                semi_u: 3.0,
                semi_v: 1.0,
                sweep: core::f64::consts::TAU,
            };
            let start = UnitVec2::of_angle(0.0);
            let kind = pncad::profile::SegmentKind::Ellipse {
                ellipse: e,
                turn: pncad::geom_core::ArcSweep::Ccw,
                phases: [start, start],
            };
            let [min, max] = crate::sketch::carrier_extent(kind).expect("an ellipse has an extent");
            let drawn = (0..100_000).map(|k| {
                let at = core::f64::consts::TAU * f64::from(k) / 100_000.0;
                e.on_phase(UnitVec2::of_angle(at)).to_array()
            });
            let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
            for p in drawn {
                for i in 0..2 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            for i in 0..2 {
                assert!((lo[i] - min[i]).abs() < 1e-8, "{angle}: min {lo:?} {min:?}");
                assert!((hi[i] - max[i]).abs() < 1e-8, "{angle}: max {hi:?} {max:?}");
            }
        }
    }

    #[test]
    fn a_profile_with_no_loops_has_no_extent() {
        assert_eq!(extent(Vec::new()), None);
    }

    /// **An extrude's default depth is a quarter of its profile's longer
    /// side, at one figure, and a centimetre with nothing drawn** — so a
    /// 40 × 20 mm plate comes out 10 mm deep.
    #[test]
    fn the_extrude_depth_is_a_quarter_of_the_profiles_longer_side() {
        use pncad::quantity::MM;
        let depth = |extent| {
            super::extrude_distance(extent, MM)
                .expect("a finite depth")
                .literal_value()
                .expect("a literal")
        };
        for (extent, want) in [
            (Some([[0.0, 0.0], [0.04, 0.02]]), 0.01),
            (Some([[-0.1, -0.4], [0.1, 0.4]]), 0.2),
            (Some([[0.0, 0.0], [0.0, 0.0]]), crate::sketch::NOTHING_DRAWN),
            (None, crate::sketch::NOTHING_DRAWN),
        ] {
            let got = depth(extent);
            assert!(
                (got - want).abs() < 1e-15,
                "{extent:?} reads {got}, not {want}"
            );
        }
    }

    /// **The axis is rounded outward to a round number**, and stays at
    /// least the extent's width clear of it.
    #[test]
    fn the_axis_is_a_round_number_at_least_a_width_clear() {
        // (lo, hi) in the working unit, and the axis it gets.
        for (lo, hi, want) in [
            // A 10 mm circle at 15..25 mm: clear of 5, rounded to 10s.
            (15.0, 25.0, 0.0),
            // Its width a hair under 10 rounds to 1s instead.
            (15.000_000_000_000_002, 25.0, 5.0),
            // The same circle in inches.
            (0.015 / 0.0254, 0.025 / 0.0254, 0.1),
            // In metres.
            (0.015, 0.025, 0.0),
            // A rectangle wholly at negative x, in metres.
            (-0.05, -0.0373, -0.07),
            (120.0, 470.0, -300.0),
        ] {
            let x = super::new_axis_x(lo, hi, super::RING_CLEAR).expect("a finite extent");
            assert_eq!(x, want, "{lo}..{hi}");
            assert!(x <= lo - (hi - lo), "{lo}..{hi}: {x} is a width clear");
            assert_eq!(format!("{x}"), format!("{want}"), "reads as typed");
        }
        // A spring's, further off: three widths from a wire of 1 at 0.
        assert_eq!(super::new_axis_x(0.0, 1.0, super::SPRING_CLEAR), Some(-3.0));
        assert_eq!(
            super::new_axis_x(0.0, f64::INFINITY, super::RING_CLEAR),
            None
        );
    }
}

/// **A form's noun is the kind of the node its op mints**: the
/// proposed label counts by the noun, so the noun has to be
/// `node_kind_noun`'s word for what the form commits.
#[cfg(test)]
mod creation_nouns {
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use pncad::document::{
        ContentPin, Doc, DocRef, DocumentId, Node, ProfileProgram, node_kind_noun,
    };
    use pncad::geom_core::Tol;

    use super::{
        DATUM_NOUN, EXTRUDE_NOUN, INSTANCE_NOUN, NewTube, PROFILE_NOUN, REVOLVE_NOUN, tube_op,
    };
    use crate::session::{DocSession, SessionOp};
    use crate::test_support::{len, square_profile};

    /// The node `op` made on `session` ([`crate::session::OpOutcome::made`]),
    /// by its kind noun.
    fn minted_noun(session: &mut DocSession, op: SessionOp) -> &'static str {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        let node = outcome.made.expect("the op made a node");
        node_kind_noun(session.doc().node(node).expect("the minted node is live"))
    }

    #[test]
    fn the_profile_extrude_and_revolve_nouns_are_their_nodes_kinds() {
        let tol = Tol::witness();
        let doc: Doc<ProfileProgram> = Doc::empty_derived("creation-nouns", tol);
        let (doc, profile) = square_profile(&doc, 0.02, tol);
        let mut session = DocSession::inline(doc, tol);
        let extrude = SessionOp::AddExtrude {
            profile,
            distance: len(0.01),
        };
        assert_eq!(minted_noun(&mut session, extrude), EXTRUDE_NOUN);
        let revolve = SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [len(-0.05), len(0.0)],
                crate::test_support::ang(core::f64::consts::FRAC_PI_2),
            ),
            angle: crate::test_support::ang(core::f64::consts::TAU),
        };
        assert_eq!(minted_noun(&mut session, revolve), REVOLVE_NOUN);
        let add_profile = SessionOp::AddProfile {
            loops: vec![crate::test_support::rectangle_loop([0.0, 0.0], 0.01, 0.01).into()],
        };
        assert_eq!(minted_noun(&mut session, add_profile), PROFILE_NOUN);
        let datum = SessionOp::AddDatum {
            space: pncad::document::VarId::WORLD,
            seat: None,
        };
        assert_eq!(minted_noun(&mut session, datum), DATUM_NOUN);
    }

    /// **Each tube button mints its node kind with its window kind, at
    /// defaults that build**, under that kind's noun, and is selected:
    /// every entry of [`NewTube::ALL`], a solid one a `Tube` and a
    /// hollow one a `HollowTube`, a ring a full window and an elbow an
    /// arc, each evaluating to a body. Breaks if a button commits the
    /// other kind of either, a default the tube refuses (a minor radius
    /// at or past the major one, a wall as thick as the section), a
    /// label that counts another node kind's, or an op the chrome does
    /// not select.
    #[test]
    fn each_tube_button_mints_its_kind_with_its_window_kind() {
        let tol = Tol::witness();
        let doc: Doc<ProfileProgram> = Doc::empty_derived("creation-nouns-tube", tol);
        let mut session = DocSession::inline(doc, tol);
        for ((button, _), across) in NewTube::ALL
            .into_iter()
            .flat_map(|button| [None, Some(0.003), Some(2.7)].map(|across| (button, across)))
        {
            let op =
                tube_op(pncad::quantity::Notation::DEFAULT, button, across).expect("the defaults");
            assert!(
                op.selects_what_it_makes(),
                "{button:?}: the tube is selected"
            );
            let outcome = session.perform(op);
            assert!(
                outcome.refusal.is_none(),
                "{button:?}: {:?}",
                outcome.refusal
            );
            let node = outcome.made.expect("the button made a node");
            let made = session.doc().node(node).expect("the minted node is live");
            assert_eq!(node_kind_noun(made), button.noun(), "{button:?}: the noun");
            let window = match (button.hollow(), made) {
                (false, Node::Tube { window, .. }) | (true, Node::HollowTube { window, .. }) => {
                    window
                }
                _ => panic!("{button:?}: the button's kind, not {made:?}"),
            };
            assert_eq!(
                matches!(window, pncad::document::TubeWindow::Full),
                button.full(),
                "{button:?}: the window kind: {window:?}"
            );
            session.pump();
            let evaluation = session.evaluation().expect("the inline seam landed");
            assert!(
                evaluation
                    .value(node)
                    .and_then(|value| value.payload.one_body().flatten())
                    .is_some(),
                "{button:?}: the defaults build a body: {:?}",
                evaluation.node_error(node)
            );
        }
    }

    /// **A tube's sizes are read off what is drawn**, each a quarter of
    /// the one before at one figure: beside an 80 mm part a 20 mm spine, a
    /// 5 mm section and a 1 mm wall. Red at fixed sizes, which beside a
    /// 3 mm part would draw a tube seven times its size.
    #[test]
    fn a_tubes_sizes_are_read_off_what_is_drawn() {
        for (across, want) in [
            (None, [0.01, 0.002, 0.0005]),
            (Some(0.08), [0.02, 0.005, 0.001]),
            (Some(0.003), [0.0007, 0.0001, 0.00002]),
        ] {
            let op = tube_op(
                pncad::quantity::Notation::DEFAULT,
                NewTube::ALL[2].0,
                across,
            );
            let Ok(SessionOp::AddHollowTube {
                major_radius,
                minor_radius,
                wall,
                ..
            }) = op
            else {
                panic!("a hollow tube: {op:?}")
            };
            let got = [major_radius, minor_radius, wall]
                .map(|size| size.literal_value().expect("a literal"));
            assert_eq!(got, want, "beside {across:?}");
        }
    }

    /// The part chooser's noun is the kind of the node `AddInstance`
    /// inserts, so its proposal counts the document's instances.
    #[test]
    fn the_part_choosers_noun_is_the_instances_kind() {
        let instance = Node::<ProfileProgram>::instantiate_part(
            DocRef {
                id: DocumentId(7),
                pin: ContentPin([0; 32]),
            },
            pncad::document::VarId::WORLD,
            Vec::new(),
        );
        assert_eq!(node_kind_noun(&instance), INSTANCE_NOUN);
    }
}

/// **The profile-on-a-face form's held faces across a selection that
/// moved on** (`OnFaceTool`'s face and trace, and its `respeak` after
/// each op).
#[cfg(test)]
mod sketch_face_said {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use pncad::document::{Label, Speaker};
    use pncad::prelude::{CapEnd, EntityKind, StableName};

    use crate::onface::OnFaceTool;
    use crate::session::{DocSession, FaceSelection, Selection, SessionOp};

    /// **The profile-on-a-face form keeps its latches' nodes past the
    /// selection**: once the selection moves on, both trace latches
    /// still say their face's minting node by the
    /// last label it had, after a rename and a delete, where the
    /// selection's snapshot no longer names it. Each row is read as the
    /// form draws it (`latch_said`, by the landed speaker).
    #[test]
    fn a_held_sketch_face_says_its_deleted_node_by_its_last_label() {
        let tol = pncad::tolerance::witness();
        let (doc, block, boss) = crate::test_support::boss_on_block("sketch-face-said", tol);
        let t = test_utils::refusal::tag(block.0.digest());
        let face = FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node: block,
                path: vec![editor_core::test_support::cap_role(
                    &doc,
                    block,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                )],
            },
            node: block,
            body: 0,
        };
        let mut session = DocSession::inline(doc, tol);
        let mut tool = OnFaceTool::default();
        let perform = |session: &mut DocSession, tool: &mut OnFaceTool, op| {
            let outcome = session.perform(op);
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            tool.respeak(session.doc());
        };
        perform(
            &mut session,
            &mut tool,
            SessionOp::SetLabel {
                node: block,
                label: Some(Label::new("base").expect("a label")),
            },
        );
        session.pump();
        perform(
            &mut session,
            &mut tool,
            SessionOp::Select(Selection::Face(face.clone())),
        );
        assert!(tool.latch_face(&face, session.doc(), session.evaluation()));
        tool.latch_trace(&face, session.doc());
        perform(
            &mut session,
            &mut tool,
            SessionOp::Select(Selection::Node(boss)),
        );
        for op in [
            SessionOp::SetLabel {
                node: block,
                label: Some(Label::new("plinth").expect("a label")),
            },
            SessionOp::DeleteNode { node: block },
        ] {
            perform(&mut session, &mut tool, op);
        }
        session.pump();
        let (landed, _) = session.landed_pair().expect("the delete landed");
        assert!(
            landed.node(block).is_none(),
            "the landed run lost the block"
        );
        let by = crate::frame::landed_speaker(session.landed_pair());
        let last = "the end cap of plinth".to_owned();
        assert_eq!(
            [tool.face(), tool.trace()].map(|held| crate::drafts::latch_said(
                held,
                by,
                session.landed_pair().map(|(doc, _)| doc)
            )),
            [last.clone(), last],
            "each latch says its face's node by its last label"
        );
        assert_eq!(
            pncad::document::sentence!(
                Speaker::of(landed)
                    .or_held(session.selection_said())
                    .node(block)
            )
            .to_string(),
            format!("node {t}"),
            "the selection moved on, so its snapshot does not name the block"
        );
    }
}

/// **An open tool's held nodes across a rename and a delete**
/// (`Tools::respeak` after each op): the tool names a node it lost by
/// the last label the document gave it, not the one it had at the pick.
#[cfg(test)]
mod tools_respeak {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used, clippy::panic)]

    use pncad::document::{Label, RecipeNodeId};
    use pncad::prelude::{CapEnd, EntityKind, StableName};

    use crate::session::{DocSession, EdgeSelection, FaceSelection, Selection, SessionOp};
    use crate::tools::{ToolKind, ToolNotice, Tools};

    /// A tool of `kind` that picked `pick(block, boss)` while the block
    /// was labelled `base`, then the block renamed `plinth` and deleted,
    /// with the tools re-spoken after every op as the op loop does.
    fn picked_renamed_deleted(
        kind: ToolKind,
        pick: impl Fn(&pncad::document::ProfileDoc, RecipeNodeId, RecipeNodeId) -> Vec<Selection>,
    ) -> (DocSession, Tools, String) {
        let tol = pncad::tolerance::witness();
        let (doc, block, boss) = crate::test_support::boss_on_block("tools-respeak", tol);
        let mut session = DocSession::inline(doc, tol);
        let mut tools = Tools::new();
        let perform = |session: &mut DocSession, tools: &mut Tools, op| {
            let outcome = session.perform(op);
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            tools.respeak(session.doc());
        };
        let label = |text| SessionOp::SetLabel {
            node: block,
            label: Some(Label::new(text).expect("a label")),
        };
        perform(&mut session, &mut tools, label("base"));
        session.pump();
        tools.open(kind);
        let picks: Vec<SessionOp> = pick(session.committed_doc(), block, boss)
            .into_iter()
            .map(SessionOp::Select)
            .collect();
        let index = {
            let (doc, eval) = session.landed_pair().expect("the block landed");
            let generation = session.landed_generation().expect("a landed generation");
            crate::pickindex::PickIndex::build(
                doc,
                eval,
                crate::pickindex::PictureKey::of(
                    generation,
                    crate::test_support::plate_delta(),
                    crate::world::Shown::none(),
                ),
                session.tol(),
            )
            .expect("the block indexes")
        };
        let declined = tools.feed(session.doc(), Ok(&index), &picks);
        assert!(declined.is_empty(), "every pick is taken: {declined:?}");
        for op in [label("plinth"), SessionOp::DeleteNode { node: block }] {
            perform(&mut session, &mut tools, op);
        }
        session.pump();
        let (landed, _) = session.landed_pair().expect("the delete landed");
        assert!(
            landed.node(block).is_none(),
            "the landed run lost the block"
        );
        (session, tools, "plinth".to_owned())
    }

    /// The tool's drops, as the survival step reports them.
    fn dropped(session: &DocSession, tools: &mut Tools) -> Vec<ToolNotice> {
        tools.reconcile(session.doc(), session.landed_pair())
    }

    /// The tool's drops as the status line says them
    /// (`frame::tool_notice`).
    fn read(session: &DocSession, tools: &mut Tools) -> Vec<String> {
        dropped(session, tools)
            .iter()
            .map(|notice| notice.said(session.landed_pair()))
            .collect()
    }

    fn face(doc: &pncad::document::ProfileDoc, node: RecipeNodeId) -> FaceSelection {
        FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node,
                path: vec![editor_core::test_support::cap_role(
                    doc,
                    node,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                )],
            },
            node,
            body: 0,
        }
    }

    /// Every seated tool, each a fresh fixture: one arm each in
    /// `Tools::respeak`.
    #[test]
    fn a_seated_tool_says_its_lost_pick_by_its_last_label() {
        for kind in [
            ToolKind::Boolean,
            ToolKind::Split,
            ToolKind::Pattern,
            ToolKind::Part,
        ] {
            let (session, mut tools, last) =
                picked_renamed_deleted(kind, |_, block, _| vec![Selection::Node(block)]);
            let said: Vec<String> = dropped(&session, &mut tools)
                .into_iter()
                .map(|notice| match notice {
                    ToolNotice::Seated { event, .. } => {
                        let crate::seats::SeatEvent::PickLost { node, .. } = event;
                        crate::nodes::spelled(&node)
                    }
                    other => panic!("a seated tool's drop, not {other:?}"),
                })
                .collect();
            assert_eq!(
                said,
                [last],
                "the {kind:?} seat names the block by its last label"
            );
        }
    }

    /// The mirror tool's one face pick holds the body and the plane,
    /// and both drops name the block by its last label.
    #[test]
    fn the_mirror_tool_says_its_lost_body_and_plane_by_their_last_label() {
        let (session, mut tools, last) =
            picked_renamed_deleted(ToolKind::Mirror, |doc, block, _| {
                vec![Selection::Face(face(doc, block))]
            });
        let said = read(&session, &mut tools);
        assert_eq!(
            said,
            [
                format!(
                    "mirror tool: the mirrored body pick ({last}) is no longer in the document; the \
                     tool dropped it"
                ),
                format!(
                    "mirror tool: the mirror plane pick (the end cap of {last}) no longer \
                     resolves; the tool dropped it"
                ),
            ],
            "the body seat, then the plane, each by the block's last label"
        );
    }

    #[test]
    fn the_blend_tool_says_its_lost_target_by_its_last_label() {
        let (session, mut tools, last) =
            picked_renamed_deleted(ToolKind::Blend, |doc, block, _| {
                vec![Selection::Edge(EdgeSelection {
                    name: StableName {
                        kind: EntityKind::Edge,
                        node: block,
                        path: vec![editor_core::test_support::cap_role(
                            doc,
                            block,
                            CapEnd::End,
                            geom_core::Tol::witness(),
                        )],
                    },
                    node: block,
                    body: 0,
                })]
            });
        assert_eq!(
            read(&session, &mut tools),
            [format!(
                "blend tool: {last} is no longer in the document; the tool dropped all 1 picked \
                 edges"
            )],
            "the target is named by its last label"
        );
    }

    /// The instance-pick refusal is `app`'s
    /// `the_mate_refusal_says_the_kept_label_while_a_delete_has_not_landed`,
    /// where the survival step has not dropped the pick. The editor is
    /// open on a copy of the boss, and the block, picked as itself, is
    /// the mate's `to`.
    #[test]
    fn the_placement_editor_says_its_lost_pick_by_its_last_label() {
        let tol = pncad::tolerance::witness();
        let (doc, block, boss) = crate::test_support::boss_on_block("tools-respeak-mate", tol);
        let (doc, copy) = crate::test_support::placed(&doc, boss, tol);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let mut tools = Tools::new();
        tools.open_placement(
            crate::placement::PlacementEditor::edit(session.committed_doc(), copy)
                .expect("a placement"),
        );
        let on_copy = FaceSelection {
            node: copy,
            ..face(session.committed_doc(), boss)
        };
        let picks = [
            Selection::Face(on_copy),
            Selection::Face(face(session.committed_doc(), block)),
        ]
        .map(SessionOp::Select);
        let declined = tools.feed(
            session.doc(),
            Err(crate::pickcache::NotIndexed::Absent),
            &picks,
        );
        assert!(declined.is_empty(), "every pick is taken: {declined:?}");
        for op in [
            SessionOp::SetLabel {
                node: block,
                label: Some(Label::new("plinth").expect("a label")),
            },
            SessionOp::DeleteNode { node: block },
        ] {
            let outcome = session.perform(op);
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            tools.respeak(session.doc());
        }
        session.pump();
        let said = read(&session, &mut tools);
        assert_eq!(
            said.first().map(String::as_str),
            Some(
                "Place: the mate 1 to pick (the end cap of plinth) no longer resolves; the tool \
                 dropped it"
            ),
            "the to pick's drop names the block by its last label: {said:?}"
        );
    }
}
