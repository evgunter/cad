//! **A node's status, at the top of the Properties pane** — the one
//! place a failure is put into words (GUI-DESIGN G6, G4).
//!
//! The section reads the node's [`NodeRow`], the same value every
//! other surface reads its standing from, and draws all of it: the
//! status and what the value says, a failure's own words, the refusals
//! they carry, where it stands (`marks::say_unlit` says why a site
//! entry lights nothing), the node to repair, the pointer at the node a
//! poisoned one is downstream of, why an assertion has no verdict, an
//! instance's standing, and the acts the failure offers. Every other
//! surface a failure reaches points at the node — the recipe graph's
//! status indicator, the toolbar's failed badge, a held pick's
//! verdict — and following a pointer selects the node, which opens
//! this section.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::{Doc, ProfileProgram, RecipeNodeId, Sentence};

use crate::app::{ViewerBehavior, toned};
use crate::frame;
use crate::nodes::{self, NodeRow, Readout, RowStatus};
use crate::props::Notation;
use crate::session::{Selection, SessionOp};
use crate::theme::Theme;

/// The deepest a line nests.
///
/// A backstop, not the working limit: only a failure's carried
/// refusals nest past one level, one per document a part's refusal
/// crosses. A traceback deeper than this stops moving right here; its
/// lines stay in order, so it still reads as a sequence.
pub(crate) const MAX_NESTING: usize = 8;

/// **The indent a line nested `level` steps draws at** — a
/// failure's traceback or a site entry's note.
///
/// `level` steps, for as long as that leaves the line the width
/// [`crate::widgets::message_floor`] names. Past that the indent gives
/// way first: a deeply nested line in a narrow pane draws further left
/// rather than wrapping into a ribbon or pushing past the pane's edge,
/// since the sentence's width is not on screen anywhere else.
///
/// `ui` is the line's own row, before anything is placed in it.
pub(crate) fn nested_indent(ui: &egui::Ui, level: usize) -> f32 {
    let spare = (ui.available_width() - crate::widgets::message_floor(ui)).max(0.0);
    (level.min(MAX_NESTING) as f32 * crate::pane::INDENT_STEP).min(spare)
}

/// What leads the section's first line.
pub(crate) const STATUS_LEAD: &str = "status";

/// What a click in the status section asked for.
#[derive(Debug, Default)]
pub(crate) struct StatusClicks {
    /// What a link clicked in the section selects — a mention in a
    /// sentence, the pointer at the node carrying the cause, the node
    /// to repair: a link followed.
    pub(crate) followed: Option<Selection>,
    /// The offer among the row's [`NodeRow::offers`] whose control was
    /// clicked.
    pub(crate) offered: Option<crate::widgets::Taken>,
}

/// **A node's status section, drawn**, and what a click in it asked
/// for. Draws nothing for a node that evaluated and has nothing to say
/// beyond that.
///
/// The words are drawn quiet whatever the status: how loud the node
/// is, is its badge's, read off [`NodeRow::tone`] on the first line
/// ([`headline_ui`]).
/// Sentences are drawn against `on_screen`
/// ([`crate::widgets::sentence`]), so a node they name in this document
/// is a link. `loses` answers what a lead's hover says goes with the editor
/// open ([`crate::widgets::offer_control`]).
pub(crate) fn status_ui(
    ui: &mut egui::Ui,
    row: &NodeRow,
    on_screen: &Doc<ProfileProgram>,
    theme: &Theme,
    notation: Notation,
    loses: crate::widgets::Loses<'_>,
) -> StatusClicks {
    let _no_way_on = headline_ui(ui, row, theme, notation, None);
    words_ui(ui, row, on_screen, theme, notation, loses)
}

/// **A status section's first line**: the node's state, and nothing of
/// why. Where why is said elsewhere, `at` is where, and a link: answers
/// whether it was followed.
fn headline_ui(
    ui: &mut egui::Ui,
    row: &NodeRow,
    theme: &Theme,
    notation: Notation,
    at: Option<String>,
) -> bool {
    let standing = row.standing.and_then(crate::parts::Standing::badge);
    if matches!(row.status, RowStatus::Ok) && row.readout.is_none() && standing.is_none() {
        return false;
    }
    Pieces::default().add(ui, ("headline", String::new()), |ui| {
        crate::widgets::row(ui, |ui| {
            ui.weak(STATUS_LEAD);
            verdict(ui, row, theme, notation);
            if let Some(badge) = standing {
                ui.label(toned(badge, theme, frame::Tone::Advisory));
            }
            at.is_some_and(|at| ui.link(at).clicked())
        })
        .inner
    })
}

/// **What a status section says under its first line** ([`status_ui`]).
fn words_ui(
    ui: &mut egui::Ui,
    row: &NodeRow,
    on_screen: &Doc<ProfileProgram>,
    theme: &Theme,
    notation: Notation,
    loses: crate::widgets::Loses<'_>,
) -> StatusClicks {
    let mut clicks = StatusClicks::default();
    // Each piece of the section is a block of its own (`pane::hold`),
    // keyed by what it is — a carried line by its document and words, a
    // site line by the entry it cites, an offer by what it offers —
    // never by its place among the pieces, which an arrival ahead of it
    // shifts: what a piece changes moves no link or button in a piece
    // under it.
    let mut pieces = Pieces::default();
    let mut followed = None;
    let mut failed_link = None;
    let mut said = |ui: &mut egui::Ui,
                    pieces: &mut Pieces,
                    key: (&'static str, String),
                    level: usize,
                    line: &Sentence| {
        pieces.add(ui, key, |ui| {
            let link = said_at(ui, level, line, on_screen, theme);
            followed = followed.take().or(link);
        });
    };
    if let RowStatus::Underway {
        said: Some(line), ..
    } = &row.status
    {
        said(ui, &mut pieces, ("underway", String::new()), 0, line);
    }
    if let RowStatus::Unfinished { line } = &row.status {
        said(ui, &mut pieces, ("unfinished", String::new()), 0, line);
    }
    // failure-read: admitted — the one drawer: the failure's words, carried refusals and site, and
    // its badge
    if let RowStatus::Failed {
        failure,
        carried,
        site,
        ..
    } = &row.status
    {
        failed_link = failure_ui(
            ui,
            &mut pieces,
            (failure, carried, site),
            on_screen,
            theme,
            notation,
        );
    }
    let pointed = pieces.add(ui, ("pointers", String::new()), |ui| {
        pointers(ui, row).map(Selection::Node)
    });
    // Why a requirement has no answer, with its recourse.
    if let Some(sentence) = row.requirement().and_then(|held| held.why()) {
        said(ui, &mut pieces, ("readout", String::new()), 0, &sentence);
    }
    // Each offer on a line and in a block of its own, keyed by what it
    // offers: one arriving ahead of another moves it down, which the
    // hold takes up, and never sideways along a shared line.
    for offer in &row.offers {
        let taken = pieces.add(ui, ("offer", offer_words(offer)), |ui| {
            crate::widgets::offer_control(ui, offer, theme, loses)
        });
        clicks.offered = clicks.offered.take().or(taken);
    }
    clicks.followed = followed.or(failed_link).or(pointed);
    clicks
}

/// **A node's failure drawn whole** (GUI-DESIGN G6): the node and the
/// headline, the account under *why*, the refusals it carries, its site
/// under *where*; the levers are the row's offers, drawn after. Every
/// part is the failure value's ([`pncad::document::Failure`]), told in
/// its notation for a reader working in `notation`; nothing here writes
/// words about the failure of its own.
fn failure_ui(
    ui: &mut egui::Ui,
    pieces: &mut Pieces,
    (failure, carried, site): (
        &pncad::document::Failure,
        &[crate::nodes::CarriedLine],
        &[crate::nodes::SiteSaid],
    ),
    on_screen: &Doc<ProfileProgram>,
    theme: &Theme,
    notation: Notation,
) -> Option<Selection> {
    let mut followed = None;
    let mut follow = |selection: Option<Selection>| followed = followed.take().or(selection);
    follow(pieces.add(ui, ("line", String::new()), |ui| {
        said_at(ui, 0, &failure.line(notation), on_screen, theme)
    }));
    if let Some(account) = failure.account(notation) {
        follow(pieces.add(ui, ("why", String::new()), |ui| {
            labelled_at(ui, WHY, &account, on_screen, theme)
        }));
    }
    // The refusals the words point at, each one step further in: the
    // traceback reads down the way the failure reaches in, each level
    // headed by the document its node is in.
    for (level, carried) in carried.iter().enumerate() {
        let nesting = 1 + level;
        let refusal = format!("{} {}", carried.document, carried.line);
        pieces.add(ui, ("document", refusal.clone()), |ui| {
            ui.horizontal(|ui| {
                ui.add_space(nested_indent(ui, nesting));
                ui.weak(&carried.document);
            });
        });
        // A part's node is told in this failure's notation: one failure
        // reads in one notation, and the part's written units are not at
        // hand here.
        let line = carried.line.told_in(failure.notation(notation));
        follow(pieces.add(ui, ("carried", refusal), |ui| {
            said_at(ui, nesting, &line, on_screen, theme)
        }));
    }
    // Every entry of its site: the ones the viewport lights on a
    // stand-in and the ones it cannot, said.
    for said in site {
        let cited = said.line.to_string();
        follow(pieces.add(ui, ("site", cited.clone()), |ui| {
            labelled_at(ui, WHERE, &said.line, on_screen, theme)
        }));
        if let Some(unlit) = said.unlit {
            pieces.add(ui, ("unlit", cited), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(nested_indent(ui, 2));
                    ui.weak(unlit);
                });
            });
        }
    }
    followed
}

/// The lead of a failure's account.
const WHY: &str = "why:";

/// The lead of a failure's site.
const WHERE: &str = "where:";

/// `said` after its `lead`, one step in, as one sentence that wraps.
fn labelled_at(
    ui: &mut egui::Ui,
    lead: &str,
    said: &Sentence,
    on_screen: &Doc<ProfileProgram>,
    theme: &Theme,
) -> Option<Selection> {
    let led = pncad::document::sentence!(lead, " ", said);
    said_at(ui, 1, &led, on_screen, theme)
}

/// What an offer is told apart by: its button's label, or its words.
fn offer_words(offer: &crate::recourse::Offer) -> String {
    offer
        .label()
        .or(offer.words())
        .unwrap_or_default()
        .to_string()
}

/// **The pieces of a status section**, each drawn as a block of its own
/// (`pane::hold`), keyed by what it is; two pieces that are the same
/// thing told apart by how many of it came before, which nothing
/// arriving ahead of a different piece shifts.
#[derive(Default)]
struct Pieces {
    /// How many of each piece are drawn so far.
    seen: Vec<((&'static str, String), usize)>,
}

impl Pieces {
    /// Draw the piece `key`.
    fn add<R>(
        &mut self,
        ui: &mut egui::Ui,
        key: (&'static str, String),
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        let count = match self.seen.iter_mut().find(|(each, _)| *each == key) {
            Some((_, count)) => {
                *count += 1;
                *count
            }
            None => {
                self.seen.push((key.clone(), 0));
                0
            }
        };
        super::hold::block(ui, ("status", key, count), add)
    }
}

/// **The status line's verdict**: the badge of a node that is not
/// `Ok`, and on one that is, what its value says — a measure's value,
/// where a requirement stands at its own tone with what was asked and
/// found ([`crate::nodes::Requirement`]), or which part of the value is
/// empty and why.
fn verdict(ui: &mut egui::Ui, row: &NodeRow, theme: &Theme, notation: Notation) {
    match &row.status {
        RowStatus::Ok => {
            let Some(readout) = &row.readout else {
                return;
            };
            ui.label(readout_said(row, readout, theme, notation));
            if let Some(held) = row.requirement() {
                ui.label(held.said(notation));
            }
        }
        RowStatus::Unevaluated
        | RowStatus::Underway { .. }
        | RowStatus::Unfinished { .. }
        | RowStatus::Poisoned { .. }
        // failure-read: admitted — the one drawer: the failure's words, carried refusals and site,
        // and its badge
        | RowStatus::Failed { .. } => {
            ui.label(toned(row.status.badge(), theme, row.tone()));
        }
        RowStatus::NoResult => {}
    }
}

/// **What an `Ok` value's readout says, in a word or a number**: a
/// measure's value, which part of the value is empty, or where a
/// requirement stands ([`crate::nodes::Judged`]) in the row's tone. The
/// status line's verdict draws it beside what the requirement asked; a
/// recipe graph box draws it alone, an empty value's in short
/// ([`crate::nodes::Emptiness::short`]).
pub(crate) fn readout_said(
    row: &NodeRow,
    readout: &Readout,
    theme: &Theme,
    notation: Notation,
) -> egui::RichText {
    match readout {
        Readout::Value(value) => egui::RichText::new(value.spelled(notation)),
        Readout::Passes { value, off } => egui::RichText::new(format!(
            "{}, {} off the parts",
            value.spelled(notation),
            off.spelled(notation)
        )),
        Readout::Empty(emptiness) => egui::RichText::new(emptiness.to_string()),
        Readout::Asserted(_) | Readout::Clearance(_) | Readout::Mould(_) => {
            toned(row.status_word(), theme, row.tone())
        }
    }
}

/// **The links a row's status points with**: a poisoned node's
/// pointer at the node carrying the cause, and a failed node's link to
/// the node its words name to repair ([`NodeRow::repair_at`]). Neither
/// says why; both are a click, so the node that does say is one gesture
/// away. The node a click selects.
fn pointers(ui: &mut egui::Ui, row: &NodeRow) -> Option<RecipeNodeId> {
    let mut pointed = None;
    // A chain that does not end at a failure has no pointer to draw
    // (`RowStatus::Poisoned::message`).
    if let RowStatus::Poisoned {
        through,
        message: Some(pointer),
    } = &row.status
        && link_line(ui, pointer)
    {
        pointed = Some(*through);
    }
    if let Some(to) = &row.repair_at
        && link_line(ui, &nodes::link_wording(to))
    {
        pointed = Some(to.id());
    }
    pointed
}

/// A sentence nested `level` steps, drawn quiet against `on_screen`:
/// what a mention clicked in it selects.
fn said_at(
    ui: &mut egui::Ui,
    level: usize,
    said: &Sentence,
    on_screen: &Doc<ProfileProgram>,
    theme: &Theme,
) -> Option<Selection> {
    ui.horizontal(|ui| {
        ui.add_space(nested_indent(ui, level));
        crate::widgets::sentence(ui, said, on_screen, Some((theme, frame::Tone::Advisory)))
    })
    .inner
}

/// A line that is a click; whether it was clicked.
fn link_line(ui: &mut egui::Ui, text: &str) -> bool {
    ui.horizontal(|ui| crate::widgets::message_link(ui, text).clicked())
        .inner
}

impl ViewerBehavior<'_> {
    /// `node`'s row, where it is one of the frame's failed rows
    /// ([`ViewerBehavior::failed_rows`]).
    pub(crate) fn failed_row(&self, node: RecipeNodeId) -> Option<&crate::nodes::NodeRow> {
        self.failed_rows
            .iter()
            .find_map(|(id, row)| (*id == node).then_some(row))
    }

    /// **The selected node's status section** ([`status_ui`]), from its
    /// row of the landed run, with the frame's word on each site entry
    /// the picture lights nothing of; and the ops its clicks name.
    ///
    /// `editor` says that the profile editor is drawn on the node under
    /// it. What the run says of the profile's steps is then said there,
    /// where the step is ([`Self::steps_said_ui`]), and the section names
    /// the state and the way there: the rows may be more than fit.
    pub(crate) fn node_status_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, editor: bool) {
        let Some(row) = self.status_row(node) else {
            return;
        };
        let unlit = crate::marks::requirement_unlit(self.site, node);
        let place = editor.then(|| super::profile::steps_said(self.session, node));
        let read = crate::sketch::steps_of(self.session.committed_doc(), node);
        if let (Some(place), Some((read, _))) = (place.flatten(), read) {
            // An outline only unfinished in its loops has none.
            let at = match (&row.status, place) {
                (RowStatus::Unfinished { .. }, super::profile::Place::Loops) => {
                    "with no loops".to_owned()
                }
                _ => place.said(read),
            };
            self.drafts.show_steps_said |=
                headline_ui(ui, &row, &self.theme, *self.notation, Some(at));
        } else {
            let clicks = status_ui(
                ui,
                &row,
                self.session.doc(),
                &self.theme,
                *self.notation,
                &|lead| self.leaving_loses(lead.way()),
            );
            self.status_clicked(clicks);
        }
        // Under the status that shows the number it is about.
        super::hold::block(ui, ("gap note", node), |ui| {
            if let Some(note) = self.session.gap_note(node) {
                crate::widgets::message_toned(ui, note, &self.theme, frame::Tone::Advisory);
            }
        });
        // Always a block, empty where there is nothing to say
        // (`pane::hold`).
        super::hold::block(ui, ("requirement unlit", node), |ui| {
            if let Some(unlit) = unlit {
                crate::widgets::message_toned(ui, unlit, &self.theme, frame::Tone::Advisory);
            }
        });
    }

    /// `node`'s row, with the frame's word on each site entry the picture
    /// lights nothing of. A failed node's is the frame's, shared with its
    /// callout.
    fn status_row(&self, node: RecipeNodeId) -> Option<NodeRow> {
        let mut row = (self.failed_row(node).cloned()).or_else(|| self.session.node_row(node))?;
        crate::marks::say_unlit(std::slice::from_mut(&mut row), self.site);
        Some(row)
    }

    /// **What the run says of the steps of the profile `node`**, drawn in
    /// the editor: the words that its status section leaves to it.
    pub(crate) fn steps_said_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) {
        let Some(row) = self.status_row(node) else {
            return;
        };
        let clicks = words_ui(
            ui,
            &row,
            self.session.doc(),
            &self.theme,
            *self.notation,
            &|lead| self.leaving_loses(lead.way()),
        );
        self.status_clicked(clicks);
    }

    /// The ops that a status section's `clicks` name.
    fn status_clicked(&mut self, clicks: StatusClicks) {
        if let Some(followed) = clicks.followed {
            self.ops.push(SessionOp::Follow(followed));
        }
        match clicks.offered {
            Some(crate::widgets::Taken::Op(op)) => self.offered.push(op),
            Some(crate::widgets::Taken::Lead(lead)) => {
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
}

/// **The status section, driven** — `crate::pane::headless` carries
/// the harness and what it can and cannot reach.
#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use eframe::egui;
    use pncad::document::{RecipeNodeId, SpokenNode};

    use super::{MAX_NESTING, STATUS_LEAD, StatusClicks, nested_indent, status_ui};
    use crate::nodes::{self, CarriedLine, NodeRow, Readout, RowStatus};
    use crate::pane::INDENT_STEP;
    use crate::pane::headless::{
        Landed, SLACK, assert_under, find, landed, landed_voiced, painted, painted_after_clicking,
        painted_text,
    };
    use crate::props::Notation;
    use crate::session::Selection;
    use crate::test_support::spoken;
    use crate::theme::Theme;
    use crate::widgets::{message, message_floor};

    /// A failure line of the length and shape a refusal has, quoting a
    /// number.
    const FAILURE: &str = "the offset is 0.30000000000000004 mm, which the solver refused";

    /// The document a status is drawn against: one holding none of the
    /// rows' nodes, so a mention in their lines is words.
    fn screen() -> pncad::document::Doc<pncad::document::ProfileProgram> {
        pncad::document::Doc::empty_derived("node-status", pncad::geom_core::Tol::witness())
    }

    /// `row`'s status section, drawn; what a click in it followed.
    fn drawn(ui: &mut egui::Ui, row: &NodeRow) -> Option<Selection> {
        status_ui(
            ui,
            row,
            &screen(),
            &Theme::DEFAULT,
            Notation::DEFAULT,
            &|_| None,
        )
        .followed
    }

    /// One headless frame of a line nested `level` steps, drawn the way
    /// the status draws one, in a region `spare` points wider than
    /// [`message_floor`]. Answers with the region, the floor, and the
    /// rows [`FAILURE`] landed in.
    fn nested_line(level: usize, spare: f32) -> (egui::Rect, f32, Vec<egui::Rect>) {
        let region = core::cell::Cell::new(egui::Rect::NOTHING);
        let floor = core::cell::Cell::new(f32::NAN);
        let painted = landed(|ui| {
            floor.set(message_floor(ui));
            ui.allocate_ui(egui::vec2(floor.get() + spare, 400.0), |ui| {
                region.set(ui.max_rect());
                ui.horizontal(|ui| {
                    ui.add_space(nested_indent(ui, level));
                    message(ui, FAILURE);
                });
            });
        });
        let rows = painted
            .into_iter()
            .find(|landed| landed.text == FAILURE)
            .expect("the failure line was painted")
            .rows;
        (region.get(), floor.get(), rows)
    }

    /// **The deepest-nested carried refusal gives up its indent before
    /// its width**, in a pane with room for the floor and not for the
    /// indent too.
    ///
    /// The measured site of the ribbon: at [`MAX_NESTING`] the line's
    /// indent is `8 * 12` points, and a pane that leaves a sentence less
    /// than the floor after it would, with the indent taken whole, lay
    /// the line out at the floor from there and run it past the pane's
    /// right edge by the difference.
    #[test]
    fn a_deeply_nested_line_gives_up_its_indent_before_its_width() {
        let wanted = MAX_NESTING as f32 * INDENT_STEP;
        let spare = wanted / 2.0;
        let (region, floor, rows) = nested_line(MAX_NESTING, spare);
        let past = rows
            .iter()
            .map(|row| row.right() - region.right())
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            past <= SLACK,
            "the line stays inside a pane {spare} points wider than the \
             {floor}-point floor ({past} points past, region {region:?}, rows {rows:?})"
        );
        assert!(
            rows[0].left() - region.left() > SLACK,
            "and it keeps the indent the pane has room for, rather than \
             dropping to the pane's edge ({:?} in {region:?})",
            rows[0]
        );
    }

    /// **And where there is room, a nested line keeps its whole
    /// indent** — the nesting a person reads a traceback by does not
    /// move for a pane that has space for it.
    #[test]
    fn a_nested_line_in_a_wide_pane_keeps_its_whole_indent() {
        let wanted = MAX_NESTING as f32 * INDENT_STEP;
        let (region, _, rows) = nested_line(MAX_NESTING, wanted * 4.0);
        let at = rows[0].left() - region.left();
        assert!(
            (at - wanted).abs() <= SLACK,
            "the line begins {at} points in, where {MAX_NESTING} steps put it at {wanted}"
        );
    }

    /// A mate refused because its placer (node 3) did not derive, as
    /// `nodes::rows` builds its row: `Failed`, with the link.
    fn placer_refused_row(repair_at: Option<SpokenNode>) -> NodeRow {
        NodeRow {
            id: RecipeNodeId::new(0, test_utils::refusal::tagged(7)),
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(7)),
                Some("Mate"),
            ),
            name: "Mate".to_owned(),
            which: None,
            placements: Vec::new(),
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: Vec::new(),
                site: Vec::new(),
            },
            repair_at: repair_at.map(Into::into),
            readout: None,
            offers: Vec::new(),
            standing: None,
        }
    }

    /// **A failure's words changing above a line of its status move no
    /// line under the pointer** (`pane::hold`): each piece of the
    /// section is a block of its own, so the failure's sentence growing
    /// from one line to three, with the pointer resting on the carried
    /// refusal under it, leaves that line where it was on every frame.
    #[test]
    fn a_failures_words_changing_move_no_line_under_the_pointer() {
        let carried = "Fillet failed: the carried refusal";
        let row = |message: &str| NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    message.into(),
                )),
                carried: vec![CarriedLine {
                    document: "bracket.pncad".to_owned(),
                    line: carried.into(),
                }],
                site: Vec::new(),
            },
            ..placer_refused_row(None)
        };
        let long = [FAILURE; 4].join(" and ");
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.max_passes = crate::pane::hold::PASSES);
        let frame = |message: &str, pointer: egui::Pos2| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 600.0),
                )),
                events: vec![egui::Event::PointerMoved(pointer)],
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| {
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .animated(false)
                    .show(ui, |ui| {
                        crate::pane::hold::reserved(ui);
                        drawn(ui, &row(message));
                        ui.add_space(800.0);
                        crate::pane::hold::settle(ui, &crate::tools::Edited::default(), None);
                    });
            });
            let mut output = output;
            output.textures_delta.clear();
            output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if text.galley.text().contains("carried refusal") => {
                        Some(text.pos.y)
                    }
                    _ => None,
                })
                .expect("the carried line is painted")
        };
        let away = egui::pos2(390.0, 590.0);
        frame(FAILURE, away);
        let top = frame(FAILURE, away);
        let on = egui::pos2(60.0, top + 4.0);
        frame(FAILURE, on);
        let before = frame(FAILURE, on);
        let tops: Vec<f32> = (0..6).map(|_| frame(&long, on)).collect();
        assert!(
            tops.iter().all(|now| (now - before).abs() < 1.0),
            "the carried line under the pointer stays put: {before} then {tops:?}"
        );
    }

    /// **A failure's status says each refusal it carries on a line of
    /// its own**, headed by the document it is in, under its own words
    /// and one step further in per level: the traceback a part inside a
    /// part reads as.
    #[test]
    fn a_failures_carried_refusals_are_said_under_it_one_step_in_per_level() {
        let carried = [
            ("bracket.pncad", "Fillet failed: the first level"),
            ("boss.pncad", "Shell failed: the second level"),
        ];
        let row = NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: carried
                    .map(|(document, line)| CarriedLine {
                        document: document.to_owned(),
                        line: line.into(),
                    })
                    .to_vec(),
                site: Vec::new(),
            },
            ..placer_refused_row(None)
        };
        let painted = landed(|ui| {
            drawn(ui, &row);
        });
        let at = |text: &str| {
            painted
                .iter()
                .find(|landed| landed.text == text)
                .and_then(|landed| landed.rows.first().copied())
                .unwrap_or_else(|| panic!("{text:?} was not painted"))
        };
        let own = at(FAILURE);
        let (first_doc, first) = (at(carried[0].0), at(carried[0].1));
        let (second_doc, second) = (at(carried[1].0), at(carried[1].1));
        assert!(
            own.bottom() <= first_doc.top()
                && first_doc.bottom() <= first.top()
                && first.bottom() <= second_doc.top()
                && second_doc.bottom() <= second.top(),
            "each level's document heads its line, under the level before: \
             {own:?} {first_doc:?} {first:?} {second_doc:?} {second:?}"
        );
        assert!(
            own.left() < first.left() && first.left() < second.left(),
            "each level is one step further in: {own:?} {first:?} {second:?}"
        );
        assert!(
            first_doc.left() == first.left() && second_doc.left() == second.left(),
            "a level's document label stands at its line's indent"
        );
    }

    /// What the status of `row` follows once the text `target` is
    /// clicked, through `pane::headless`'s one click drive.
    fn clicking(row: &NodeRow, target: &str) -> Option<Selection> {
        let clicked = core::cell::RefCell::new(None);
        painted_after_clicking(target, |ui| {
            if let Some(to) = drawn(ui, row) {
                *clicked.borrow_mut() = Some(to);
            }
        });
        clicked.into_inner()
    }

    /// **A failure whose words name another node to repair links to
    /// it, and the click follows to that node** — the words themselves
    /// stay the node's own and go nowhere.
    #[test]
    fn a_failures_link_to_the_node_to_repair_follows_to_it() {
        let placer = RecipeNodeId::new(0, test_utils::refusal::tagged(3));
        let row = placer_refused_row(Some(spoken(placer, Some("Extrude"))));
        let link = nodes::link_wording(&spoken(placer, Some("Extrude")).into());
        assert_eq!(link, "see Extrude", "the node by its kind (GUI-DESIGN G4)");
        assert_eq!(clicking(&row, &link), Some(Selection::Node(placer)));
        assert_eq!(
            clicking(&row, FAILURE),
            None,
            "the words are the cause itself"
        );
    }

    /// **A traceback arriving above a status's link moves no link under
    /// the pointer**: the status as the Properties pane draws it (its
    /// pieces its blocks, between `hold::reserved` and `hold::settle`, in
    /// the pane's scroll area), over the real hold. The pointer rests on
    /// the failure's link to the node to repair, the last line of the
    /// status; then the failure's traceback (two carried refusals)
    /// arrives above it. Red if the link moves under the pointer.
    #[test]
    fn a_traceback_arriving_above_a_statuss_link_moves_no_link() {
        use core::cell::Cell;
        let placer = RecipeNodeId::new(0, test_utils::refusal::tagged(3));
        let short = placer_refused_row(Some(spoken(placer, Some("Extrude"))));
        let long = NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: [
                    ("bracket.pncad", "Fillet failed: the first level"),
                    ("boss.pncad", "Shell failed: the second level"),
                ]
                .map(|(document, line)| CarriedLine {
                    document: document.to_owned(),
                    line: line.into(),
                })
                .to_vec(),
                site: Vec::new(),
            },
            ..placer_refused_row(Some(spoken(placer, Some("Extrude"))))
        };
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.max_passes = crate::pane::hold::PASSES);
        let frame = Cell::new(0u32);
        let link_bottom = Cell::new(0.0f32);
        let row_top = Cell::new(0.0f32);
        let run = |events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(500.0, 400.0),
                )),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let row = if frame.get() >= 6 { &long } else { &short };
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .animated(false)
                    .show(ui, |ui| {
                        crate::pane::hold::reserved(ui);
                        crate::pane::hold::block(ui, "standing", |ui| ui.label("Mate 7"));
                        // As `properties_ui` draws it: the status's
                        // own pieces are its blocks.
                        drawn(ui, row);
                        // The status's last line is the link.
                        link_bottom.set(ui.cursor().top());
                        row_top.set(ui.label("ROW").rect.top());
                        ui.add_space(600.0);
                        crate::pane::hold::settle(ui, &crate::tools::Edited::default(), None);
                    });
            });
            output.textures_delta.clear();
            frame.set(frame.get() + 1);
            (link_bottom.get(), row_top.get())
        };
        let moved = |at: egui::Pos2| vec![egui::Event::PointerMoved(at)];
        let (before, _) = run(moved(egui::pos2(490.0, 390.0)));
        // On the link line, the status's last.
        let pointer = egui::pos2(30.0, before - 8.0);
        let mut bottoms = Vec::new();
        for _ in 0..12 {
            bottoms.push(run(moved(pointer)).0);
        }
        assert!(
            bottoms.iter().all(|now| (now - before).abs() < 1.0),
            "the link under the pointer stays put: {before} then {bottoms:?}"
        );
    }

    /// **The control for the test above**: the same arrival with the
    /// pointer on the row under the status is held.
    #[test]
    fn a_traceback_arriving_above_the_row_under_the_status_is_held() {
        use core::cell::Cell;
        let placer = RecipeNodeId::new(0, test_utils::refusal::tagged(3));
        let short = placer_refused_row(Some(spoken(placer, Some("Extrude"))));
        let long = NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: vec![CarriedLine {
                    document: "bracket.pncad".to_owned(),
                    line: "Fillet failed: the first level".into(),
                }],
                site: Vec::new(),
            },
            ..placer_refused_row(Some(spoken(placer, Some("Extrude"))))
        };
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.max_passes = crate::pane::hold::PASSES);
        let frame = Cell::new(0u32);
        let row_top = Cell::new(0.0f32);
        let run = |at: egui::Pos2| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(500.0, 400.0),
                )),
                events: vec![egui::Event::PointerMoved(at)],
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let row = if frame.get() >= 6 { &long } else { &short };
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .animated(false)
                    .show(ui, |ui| {
                        crate::pane::hold::reserved(ui);
                        crate::pane::hold::block(ui, "standing", |ui| ui.label("Mate 7"));
                        drawn(ui, row);
                        row_top.set(ui.label("ROW").rect.top());
                        ui.add_space(600.0);
                        crate::pane::hold::settle(ui, &crate::tools::Edited::default(), None);
                    });
            });
            output.textures_delta.clear();
            frame.set(frame.get() + 1);
            row_top.get()
        };
        let before = run(egui::pos2(490.0, 390.0));
        let pointer = egui::pos2(10.0, before + 5.0);
        let tops: Vec<f32> = (0..12).map(|_| run(pointer)).collect();
        assert!(
            tops.iter().all(|now| (now - before).abs() < 1.0),
            "control: {before} then {tops:?}"
        );
    }

    /// The painted top, per frame, of the status line holding `marker`,
    /// over the real hold as the Properties pane draws the status: six
    /// frames of `before` with the pointer resting on that line, then
    /// `after`.
    fn line_tops(before: &NodeRow, after: &NodeRow, marker: &str) -> (f32, Vec<f32>) {
        let (at, then) = line_at(before, after, marker);
        (at.y, then.into_iter().map(|at| at.y).collect())
    }

    /// [`line_tops`], with where the text began across too.
    fn line_at(before: &NodeRow, after: &NodeRow, marker: &str) -> (egui::Pos2, Vec<egui::Pos2>) {
        use core::cell::Cell;
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.max_passes = crate::pane::hold::PASSES);
        let frame = Cell::new(0u32);
        let run = |at: egui::Pos2| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(500.0, 400.0),
                )),
                events: vec![egui::Event::PointerMoved(at)],
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let row = if frame.get() >= 6 { after } else { before };
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .animated(false)
                    .show(ui, |ui| {
                        crate::pane::hold::reserved(ui);
                        crate::pane::hold::block(ui, "standing", |ui| ui.label("Mate 7"));
                        drawn(ui, row);
                        ui.label("ROW");
                        ui.add_space(600.0);
                        crate::pane::hold::settle(ui, &crate::tools::Edited::default(), None);
                    });
            });
            output.textures_delta.clear();
            frame.set(frame.get() + 1);
            output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if text.galley.text().contains(marker) => {
                        Some(text.pos)
                    }
                    _ => None,
                })
                .expect("the marked line is painted")
        };
        let top = run(egui::pos2(490.0, 390.0));
        let pointer = top + egui::vec2(6.0, 4.0);
        let tops = (0..12).map(|_| run(pointer)).collect();
        (top, tops)
    }

    /// **A site entry arriving before the one under the pointer.** The
    /// pointer rests on a failure's site line; a run lands whose failure
    /// cites one more entity, ahead of it. Site lines are keyed by their
    /// place in the list, so the new entry takes the pointer's key and
    /// the line the pointer was on is drawn under a new one. Red if that
    /// line moves under the pointer.
    #[test]
    fn a_site_entry_arriving_ahead_moves_no_site_line_under_the_pointer() {
        let said = |lines: &[&str]| NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: Vec::new(),
                site: lines
                    .iter()
                    .map(|line| nodes::SiteSaid {
                        line: (*line).into(),
                        unlit: None,
                    })
                    .collect(),
            },
            ..placer_refused_row(None)
        };
        let held = "the edge the pointer rests on";
        let (top, tops) = line_tops(
            &said(&[held]),
            &said(&["a face cited ahead of it", held]),
            held,
        );
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "the site line under the pointer stays put: {top} then {tops:?}"
        );
    }

    /// **The control**: the same entry arriving after the one under the
    /// pointer moves nothing.
    #[test]
    fn a_site_entry_arriving_after_moves_no_site_line_under_the_pointer() {
        let said = |lines: &[&str]| NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: Vec::new(),
                site: lines
                    .iter()
                    .map(|line| nodes::SiteSaid {
                        line: (*line).into(),
                        unlit: None,
                    })
                    .collect(),
            },
            ..placer_refused_row(None)
        };
        let held = "the edge the pointer rests on";
        let (top, tops) = line_tops(
            &said(&[held]),
            &said(&[held, "a face cited after it"]),
            held,
        );
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "control: {top} then {tops:?}"
        );
    }

    /// **A carried level arriving before the one under the pointer.**
    /// The pointer rests on a carried refusal; a run lands whose failure
    /// crosses one more document, ahead of it. Carried lines are keyed by
    /// level, so the line the pointer was on is drawn a level down. Red
    /// if it moves under the pointer.
    #[test]
    fn a_carried_level_arriving_ahead_moves_no_carried_line_under_the_pointer() {
        let said = |levels: &[(&str, &str)]| NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: levels
                    .iter()
                    .map(|(document, line)| CarriedLine {
                        document: (*document).to_owned(),
                        line: (*line).into(),
                    })
                    .collect(),
                site: Vec::new(),
            },
            ..placer_refused_row(None)
        };
        let held = ("boss.pncad", "Shell failed: the inner level");
        let (top, tops) = line_tops(
            &said(&[held]),
            &said(&[("bracket.pncad", "Fillet failed: the outer level"), held]),
            "the inner level",
        );
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "the carried line under the pointer stays put: {top} then {tops:?}"
        );
    }

    /// **A site entry's `unlit` note arriving above the entry under the
    /// pointer is held** (the note is a block of its own, keyed by its
    /// entry): the frame's picture lands after the run and says entry 0
    /// lights nothing, with the pointer on entry 1.
    #[test]
    fn an_unlit_note_arriving_above_moves_no_site_line_under_the_pointer() {
        let said = |unlit: Option<&'static str>| NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: Vec::new(),
                site: vec![
                    nodes::SiteSaid {
                        line: "a face cited first".into(),
                        unlit,
                    },
                    nodes::SiteSaid {
                        line: "the edge the pointer rests on".into(),
                        unlit: None,
                    },
                ],
            },
            ..placer_refused_row(None)
        };
        let (top, tops) = line_tops(
            &said(None),
            &said(Some("not on the body drawn")),
            "the edge the pointer rests on",
        );
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "{top} then {tops:?}"
        );
    }

    /// **A failure's offer arriving ahead of a standing's offer under
    /// the pointer.** A row's offers are its failure's, then its
    /// instance's standing's (`NodeRow::offers`), drawn as one wrapped
    /// line in one block. The pointer rests on a behind instance's
    /// **Accept updated version**; a run lands in which the instance
    /// fails, and the failure's own offer is drawn first. Red if the
    /// button under the pointer moves.
    #[test]
    fn a_failures_offer_arriving_ahead_moves_no_offer_under_the_pointer() {
        use crate::recourse::Offer;
        use crate::session::SessionOp;
        let accept = "Accept updated version";
        let standing_offer = Offer::commit(accept, SessionOp::Undo);
        let before = NodeRow {
            offers: vec![standing_offer.clone()],
            standing: Some(crate::parts::Standing::Behind),
            ..instance_row()
        };
        let after = NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: Vec::new(),
                site: Vec::new(),
            },
            offers: vec![
                Offer::commit("Loosen the tolerance", SessionOp::Redo),
                standing_offer,
            ],
            ..before.clone()
        };
        let (at, then) = line_at(&before, &after, accept);
        assert!(
            then.iter()
                .all(|now| (now.x - at.x).abs() < 1.0 && (now.y - at.y).abs() < 1.0),
            "the offer under the pointer stays put: {at:?} then {then:?}"
        );
    }

    /// And a failure with nothing to repair elsewhere is its words
    /// alone.
    #[test]
    fn a_failure_with_no_node_to_repair_draws_no_link() {
        let said = painted_text(|ui| {
            drawn(ui, &placer_refused_row(None));
        });
        assert!(said.contains(FAILURE), "{said}");
        assert!(!said.contains("see "), "no link line: {said}");
    }

    /// **A failure's words are said quietly**: the node is loud once,
    /// at its badge, and the line under it is that verdict's words —
    /// egui's weak text, not the theme's actionable colour.
    #[test]
    fn a_failures_words_are_weak_under_its_loud_badge() {
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            status_ui(
                ui,
                &placer_refused_row(None),
                &screen(),
                theme,
                Notation::DEFAULT,
                &|_| None,
            );
        });
        assert_eq!(find(&painted, FAILURE).ink, Some(voices.weak));
        assert_ne!(
            find(&painted, "FAILED").ink,
            Some(voices.weak),
            "the badge is the loud one"
        );
    }

    /// **A poisoned node's status points at the node carrying the
    /// cause**, and the click follows to it.
    #[test]
    fn a_poisoned_nodes_pointer_follows_to_the_node_it_names() {
        let through = RecipeNodeId::new(0, test_utils::refusal::tagged(7));
        let pointer = nodes::downstream_wording("Fillet");
        let row = NodeRow {
            status: RowStatus::Poisoned {
                through,
                message: Some(pointer.clone()),
            },
            ..placer_refused_row(None)
        };
        assert_eq!(clicking(&row, &pointer), Some(Selection::Node(through)));
    }

    /// A node that evaluated and has nothing more to say draws no
    /// section at all.
    #[test]
    fn a_healthy_node_with_nothing_to_say_draws_nothing() {
        let row = NodeRow {
            status: RowStatus::Ok,
            ..placer_refused_row(None)
        };
        assert_eq!(
            painted_text(|ui| {
                drawn(ui, &row);
            }),
            ""
        );
    }

    /// A site entry's line.
    const SITE: &str = "the top face of Extrude";

    /// `row`'s status section, drawn in the default notation; what a
    /// click in it asked for.
    fn status_drawn(ui: &mut egui::Ui, row: &NodeRow, theme: &Theme) -> StatusClicks {
        status_ui(ui, row, &screen(), theme, Notation::DEFAULT, &|_| None)
    }

    /// [`status_drawn`], its answer dropped.
    fn status_shown(ui: &mut egui::Ui, row: &NodeRow, theme: &Theme) {
        status_drawn(ui, row, theme);
    }

    /// [`status_drawn`], read in `notation`.
    fn status_drawn_in(ui: &mut egui::Ui, row: &NodeRow, theme: &Theme, notation: Notation) {
        status_ui(ui, row, &screen(), theme, notation, &|_| None);
    }

    /// What `painted` says, in paint order.
    fn texts(painted: &[Landed]) -> Vec<&str> {
        painted.iter().map(|landed| landed.text.as_str()).collect()
    }

    /// Asserts `said` stands on the status line, after its lead.
    fn beside_the_lead(painted: &[Landed], said: &Landed) {
        let lead = find(painted, STATUS_LEAD);
        assert!(
            (said.rows[0].center().y - lead.rows[0].center().y).abs() <= SLACK
                && said.rows[0].left() > lead.rows[0].right(),
            "`{}` stands on the status line, after its lead: {:?} / {:?}",
            said.text,
            lead.rows,
            said.rows
        );
    }

    /// **A box's height, measured three ways over its two caps**, as
    /// `nodes::rows` builds the rows off a real evaluation: a
    /// `distance`, which has a value; a distance read at the profile,
    /// which holds no face, so its node fails; and the right angle
    /// between a cap and a side. And assertions: the height, measured a
    /// second time, at least 0.01 m (holds), at least 0.02 m (violated),
    /// and at least itself and 2ε, in the band between ε and K·ε
    /// (indeterminate); the failed measure at least 0.01 m; the angle at
    /// most 2 rad; the height equal to itself; and the clearance between
    /// the caps at least 0.01 m, which `f64` cannot certify.
    /// A measure or an assertion defines no body, so its row never
    /// carries the world badge.
    struct MeasureFixture {
        doc: pncad::document::Doc<pncad::document::ProfileProgram>,
        evaluation: pncad::document::Evaluation<f64>,
        distance: RecipeNodeId,
        clearance: RecipeNodeId,
        failed: RecipeNodeId,
        angle: RecipeNodeId,
        holds: RecipeNodeId,
        violated: RecipeNodeId,
        indeterminate: RecipeNodeId,
        poisoned: RecipeNodeId,
        angle_holds: RecipeNodeId,
        equal_holds: RecipeNodeId,
    }

    /// The box's height, which the `distance` measure reads back.
    const HEIGHT: f64 = 0.0125;

    fn measure_fixture() -> MeasureFixture {
        use editor_core::test_support::evaluate;
        use pncad::document::{
            AssertionRelation, CancelToken, Doc, EvalOptions, Formula, MeasurePrimitive, Node,
            SitedRef,
        };
        use pncad::geom_core::Tol;
        use pncad::select::{CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector};

        use crate::test_support::{ang, inserted, len, square_profile};

        let tol = Tol::witness();
        let run = |doc: &Doc<_>| {
            evaluate(
                doc,
                None,
                &CancelToken::default(),
                &EvalOptions::default(),
                tol,
            )
        };
        let (doc, profile) = square_profile(&Doc::empty_derived("measure-rows", tol), 0.02, tol);
        let (doc, solid) = inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(HEIGHT),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let box_run = run(&doc);
        let cap = |end: CapEnd| {
            let sel = Selector::of(
                NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end)),
            );
            let found = editor_core::test_support::selected(&box_run, solid, &sel);
            assert_eq!(found.len(), 1, "one {end:?} cap: {found:?}");
            SitedRef::new(solid, found[0].clone())
        };
        let [start, end] = [cap(CapEnd::Start), cap(CapEnd::End)];
        let side = {
            let sel =
                Selector::of(NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Lateral)));
            let found = editor_core::test_support::selected(&box_run, solid, &sel);
            SitedRef::new(solid, found[0].clone())
        };
        let measure = |doc: &Doc<_>, primitive: MeasurePrimitive| {
            inserted(doc, Node::measure(&primitive), tol)
        };
        let across = || MeasurePrimitive::Distance {
            a: start.clone(),
            b: end.clone(),
        };
        let (doc, distance) = measure(&doc, across());
        let (doc, clearance) = inserted(
            &doc,
            Node::clearance(
                start.clone(),
                end.clone(),
                pncad::document::ClearanceBounds::AtLeast(len(0.01)),
            ),
            tol,
        );
        // A cap the profile never minted, read at the solid: the name
        // does not resolve there, and the measure fails.
        let (doc, failed) = measure(
            &doc,
            MeasurePrimitive::Distance {
                a: SitedRef::new(
                    solid,
                    pncad::prelude::StableName {
                        kind: start.name.kind,
                        node: profile,
                        path: start.name.path.clone(),
                    },
                ),
                b: end.clone(),
            },
        );
        let (doc, angle) = measure(
            &doc,
            MeasurePrimitive::Angle {
                a: start.clone(),
                b: side,
            },
        );
        let assertion =
            |doc: &Doc<_>, measure: RecipeNodeId, bound: Formula, relation: AssertionRelation| {
                let value = doc.output(measure, 0).expect("a measure defines its value");
                inserted(
                    doc,
                    Node::Assertion(editor_core::Claim::Value {
                        value: Formula::var(value, bound.dim()),
                        bound,
                        relation,
                    }),
                    tol,
                )
            };
        let (doc, height) = measure(&doc, across());
        let (doc, holds) = assertion(&doc, height, len(0.01), AssertionRelation::AtLeast);
        let (doc, violated) = assertion(&doc, height, len(0.02), AssertionRelation::AtLeast);
        let (doc, indeterminate) = assertion(
            &doc,
            height,
            len(HEIGHT + 2.0 * tol.eps()),
            AssertionRelation::AtLeast,
        );
        let (doc, poisoned) = assertion(&doc, failed, len(0.01), AssertionRelation::AtLeast);
        let (doc, angle_holds) = assertion(&doc, angle, ang(2.0), AssertionRelation::AtMost);
        let (doc, equal_holds) = assertion(&doc, height, len(HEIGHT), AssertionRelation::Equal);
        let evaluation = run(&doc);
        MeasureFixture {
            doc,
            evaluation,
            distance,
            clearance,
            failed,
            angle,
            holds,
            violated,
            indeterminate,
            poisoned,
            angle_holds,
            equal_holds,
        }
    }

    impl MeasureFixture {
        /// What `id` evaluated to.
        fn payload(&self, id: RecipeNodeId) -> Option<&pncad::document::ValuePayload<f64>> {
            // standing-read: admitted — a unit test's premise: reads the measure's payload to name
            // the reason it expects, and draws nothing
            self.evaluation.usable(id).ok().map(|value| &value.payload)
        }

        fn row(&self, id: RecipeNodeId) -> NodeRow {
            nodes::rows(
                &self.doc,
                Some(&self.evaluation),
                &crate::parts::PartFiles::Unscanned,
            )
            .into_iter()
            .find(|row| row.id == id)
            .expect("every node has a row")
        }
    }

    /// The verdict `id` landed, from the evaluation itself.
    fn verdict_of(
        fixture: &MeasureFixture,
        id: RecipeNodeId,
    ) -> pncad::document::AssertionVerdict<f64> {
        match fixture.payload(id) {
            Some(pncad::document::ValuePayload::Assertion(verdict)) => verdict.clone(),
            other => panic!("the premise: {id:?} evaluated to a verdict: {other:?}"),
        }
    }

    /// What the status line says of a requirement on `what`, at
    /// `measured` and `bound` as the chrome spells them.
    fn compared(what: &str, relation: &str, bound: &str, measured: &str) -> String {
        format!("asked {what} {relation} {bound}, measured {measured}")
    }

    /// **A measure with a value paints it on its status line**, in the
    /// working notation the chrome writes any computed value in — here
    /// the default's metres — with the unit's symbol.
    ///
    /// Red if `verdict` stops drawing `Readout::Value` or draws it off
    /// the status line, or if `readout_of` spells the value any other
    /// way.
    #[test]
    fn a_measure_with_a_value_paints_it_on_its_status_line() {
        let fixture = measure_fixture();
        let painted =
            landed(|ui| status_shown(ui, &fixture.row(fixture.distance), &Theme::DEFAULT));
        let value = find(&painted, "0.0125 m");
        beside_the_lead(&painted, value);
        assert_eq!(
            painted.len(),
            2,
            "and nothing else is painted: {:?}",
            texts(&painted)
        );
    }

    /// **Two axes that pass beside neither part say how far off both it
    /// is**, after how near they pass.
    ///
    /// Red if `readout_said` drops either number.
    #[test]
    fn axes_that_pass_off_both_parts_say_how_far_off() {
        let fixture = measure_fixture();
        let mut row = fixture.row(fixture.distance);
        let Some(Readout::Value(value)) = row.readout else {
            panic!("the premise: a measure with a value");
        };
        let off = nodes::Computed {
            canonical: 4.0,
            ..value
        };
        row.readout = Some(Readout::Passes { value, off });
        let painted = landed(|ui| status_shown(ui, &row, &Theme::DEFAULT));
        beside_the_lead(&painted, find(&painted, "0.0125 m, 4 m off the parts"));
    }

    /// **The value is written in the kind its dimension is**: an
    /// angle in the notation's angle unit, not a length.
    ///
    /// Red if `readout_of` renders every measure as a length.
    #[test]
    fn a_measured_angle_paints_in_the_notations_angle_unit() {
        let fixture = measure_fixture();
        let drawn = painted_text(|ui| {
            status_drawn_in(
                ui,
                &fixture.row(fixture.angle),
                &Theme::DEFAULT,
                Notation::CANONICAL,
            );
        });
        assert!(drawn.contains("1.571 rad"), "{drawn}");
    }

    /// **An empty value says so on its status line**, and draws no
    /// badge: the row is `Ok`.
    ///
    /// Red if `verdict` stops drawing `Readout::Empty`, draws it off the
    /// status line, or re-spells `nodes::Emptiness`'s phrase.
    #[test]
    fn an_empty_value_paints_its_phrase_on_its_status_line() {
        use pncad::select::SplitHalf;

        let row = |readout| NodeRow {
            id: RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
                Some("Split"),
            ),
            name: "Split".to_owned(),
            which: None,
            placements: Vec::new(),
            status: RowStatus::Ok,
            repair_at: None,
            readout: Some(Readout::Empty(readout)),
            offers: Vec::new(),
            standing: None,
        };
        for (emptiness, phrase) in [
            (nodes::Emptiness::Whole, "empty"),
            (
                nodes::Emptiness::Because(nodes::EmptyWhy::NothingShared),
                "empty: its operands share no material",
            ),
            (
                nodes::Emptiness::Because(nodes::EmptyWhy::AllRemoved { several: false }),
                "empty: the tool removes all of it",
            ),
            (nodes::Emptiness::Half(SplitHalf::Above), "above half empty"),
            (nodes::Emptiness::Half(SplitHalf::Below), "below half empty"),
        ] {
            let painted = landed(|ui| status_shown(ui, &row(emptiness), &Theme::DEFAULT));
            beside_the_lead(&painted, find(&painted, phrase));
            assert_eq!(
                texts(&painted),
                vec![STATUS_LEAD, phrase],
                "the lead and the phrase, and no badge"
            );
        }
    }

    /// **A clearance at `f64` paints its equation and third state on
    /// its status line, and the kernel's sentence under it, byte for
    /// byte**, quietly: the node evaluated, so there is no badge, and
    /// the line is a report that names the lane that certifies it.
    ///
    /// Red if the status drops a clearance's refusal, if the sentence is
    /// re-spelled, if the line is drawn loud, or if the row stops
    /// reading as its equation.
    #[test]
    fn a_clearance_at_f64_paints_its_third_state_and_the_kernels_sentence() {
        let fixture = measure_fixture();
        let reason = match verdict_of(&fixture, fixture.clearance) {
            pncad::document::AssertionVerdict::Clearance(report) => match report.verdict() {
                pncad::analysis::ClearanceVerdict::Refused(refusal) => refusal.to_string(),
                other => panic!("the premise: f64 cannot certify a clearance: {other:?}"),
            },
            other => panic!("the premise: a clearance's verdict: {other:?}"),
        };
        assert!(
            reason.contains("certify it at Sym<Interval>"),
            "the premise: the kernel's words name the scalar that answers: {reason}"
        );
        let row = fixture.row(fixture.clearance);
        let Some(Readout::Clearance(cleared)) = &row.readout else {
            panic!("a clearance row reads as its equation: {:?}", row.readout);
        };
        let equation = cleared.equation(Notation::DEFAULT);
        let asked = format!("asked {equation}");
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            status_drawn(ui, &row, theme);
        });
        let line = find(&painted, &reason);
        assert_under(find(&painted, "undecided"), line);
        assert_eq!(line.ink, Some(voices.weak), "said quietly");
        assert_eq!(
            texts(&painted),
            vec![STATUS_LEAD, "undecided", asked.as_str(), reason.as_str(),],
            "the status's line, then the sentence under it"
        );
        assert!(
            equation.starts_with("clearance(the start cap of ") && equation.ends_with(" ≥ 0.01 m"),
            "the claim reads as an equation over the two caps: {equation}"
        );
    }

    /// **A measure whose node failed paints its failure and no value**:
    /// the badge and the kernel's words in its status, as any failed
    /// node.
    #[test]
    fn a_failed_measure_paints_its_failure_and_no_value() {
        let fixture = measure_fixture();
        let row = fixture.row(fixture.failed);
        let RowStatus::Failed { failure, .. } = &row.status else {
            panic!("the premise: a distance over zero fails: {:?}", row.status)
        };
        assert_eq!(
            painted(|ui| {
                status_drawn(ui, &row, &Theme::DEFAULT);
            }),
            vec![
                STATUS_LEAD.to_owned(),
                "FAILED".to_owned(),
                crate::nodes::said(&failure.line)
            ],
            "the status: the badge and the words"
        );
    }

    /// **An assertion that holds paints its verdict and both numbers on
    /// its status line**: the word for it, quietly, then what was asked
    /// and what was measured, in the measure's notation.
    ///
    /// Red if `verdict` stops drawing `Readout::Asserted`, draws it off
    /// the status line, draws a holding verdict loud, or if
    /// `Requirement::said` drops a number or the relation.
    #[test]
    fn an_assertion_that_holds_paints_its_verdict_and_both_numbers() {
        let fixture = measure_fixture();
        assert!(
            matches!(
                verdict_of(&fixture, fixture.holds),
                pncad::document::AssertionVerdict::Holds { .. }
            ),
            "the premise: 0.0125 m is at least 0.01 m"
        );
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            status_shown(ui, &fixture.row(fixture.holds), theme)
        });
        let state = find(&painted, "holds");
        let comparison = find(&painted, &compared("distance", "≥", "0.01 m", "0.0125 m"));
        for beside in [state, comparison] {
            beside_the_lead(&painted, beside);
        }
        assert_eq!(
            state.ink,
            Some(voices.weak),
            "a holding verdict is a report"
        );
        assert_eq!(
            painted.len(),
            3,
            "and nothing else is painted: {:?}",
            texts(&painted)
        );
    }

    /// **A violated assertion's verdict is drawn loud**, beside both
    /// numbers.
    ///
    /// Red if `Judged::tone` reads a broken requirement as advisory, or
    /// if the numbers are dropped from a violated row.
    #[test]
    fn a_violated_assertion_paints_its_verdict_loud_beside_both_numbers() {
        let fixture = measure_fixture();
        let state = "broken";
        assert!(
            matches!(
                verdict_of(&fixture, fixture.violated),
                pncad::document::AssertionVerdict::Violated { .. }
            ),
            "the premise: 0.0125 m is not at least 0.02 m"
        );
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            status_shown(ui, &fixture.row(fixture.violated), theme)
        });
        assert_eq!(
            texts(&painted),
            vec![
                STATUS_LEAD,
                state,
                &compared("distance", "≥", "0.02 m", "0.0125 m"),
            ],
        );
        assert_eq!(find(&painted, state).ink, Some(voices.actionable));
    }

    /// **A certified clearance row paints where it stands, then what was
    /// asked and what was found**: a broken requirement's word loud and
    /// the pair that breaks it beside it, or the material its seats
    /// share, a passing one quiet, an owed one `pending` — and no
    /// refusal line under any of them.
    ///
    /// Red if `verdict` drops the equation or the pair's distance, or
    /// `Judged::tone` reads a broken requirement as advisory.
    #[test]
    fn a_certified_clearance_row_paints_its_equation_and_its_answer() {
        use nodes::{Bound, Certified, Cleared};
        use pncad::analysis::{BuriedPoint, ClearanceEvidence, ClearanceOutcome, PairOfPoints};
        use pncad::document::ClearanceBounds;
        let id = RecipeNodeId::new(0, test_utils::refusal::tagged(9));
        let row = |answer| NodeRow {
            readout: Some(Readout::Clearance(Cleared {
                a: "\"left\" (0009)".to_owned(),
                b: "\"right\" (000a)".to_owned(),
                bounds: ClearanceBounds::AtLeast(Bound::Value {
                    value: crate::props::Computed {
                        canonical: 0.02,
                        dimension: pncad::document::Dimension::Length,
                    },
                    written: crate::props::Written::default(),
                }),
                answer,
            })),
            ..placer_refused_row(None)
        };
        let violated = Certified::Answered(ClearanceOutcome::Violated(ClearanceEvidence::Pair(
            PairOfPoints {
                a: [0.02, 0.0, 0.0],
                b: [0.03, 0.0, 0.0],
                distance: 0.01,
                face_a: pncad::topo::FaceKey::default(),
                face_b: pncad::topo::FaceKey::default(),
                bodies: [(id, 0); 2],
            },
        )));
        let buried = Certified::Answered(ClearanceOutcome::Violated(ClearanceEvidence::Buried(
            BuriedPoint {
                at: [0.02, 0.0, 0.0],
                seat: pncad::analysis::Which::First,
                face: pncad::topo::FaceKey::default(),
                bodies: [(id, 0); 2],
            },
        )));
        let equation = "clearance(\"left\" (0009), \"right\" (000a)) ≥ 0.02 m";
        for (answer, state, found, loud) in [
            (violated, "broken", ", found a pair 0.01 m apart", true),
            (
                buried,
                "broken",
                ", found the two sharing material, 0 apart",
                true,
            ),
            (
                Certified::Answered(ClearanceOutcome::Holds),
                "holds",
                "",
                false,
            ),
            (Certified::Certifying, "pending", "", false),
        ] {
            let row = NodeRow {
                id,
                status: RowStatus::Ok,
                ..row(answer)
            };
            let (painted, voices) =
                landed_voiced(&Theme::DEFAULT, |ui, theme| status_shown(ui, &row, theme));
            let texts = texts(&painted);
            let said = format!("asked {equation}{found}");
            assert_eq!(texts, vec![STATUS_LEAD, state, said.as_str()], "{state}");
            let ink = find(&painted, state).ink;
            if loud {
                assert_eq!(ink, Some(voices.actionable), "{state} is drawn loud");
            } else {
                assert_ne!(ink, Some(voices.actionable), "{state} is drawn quiet");
            }
        }
    }

    /// **An assertion's numbers are spelled in its measure's
    /// dimension**, and its relation is the one it records.
    ///
    /// Red if `asserted` spells a verdict's numbers in any dimension
    /// but its measure's, or `asked` any relation but the one recorded.
    #[test]
    fn an_assertion_over_an_angle_paints_both_numbers_in_its_angle_unit() {
        let fixture = measure_fixture();
        let drawn = painted(|ui| {
            status_drawn_in(
                ui,
                &fixture.row(fixture.angle_holds),
                &Theme::DEFAULT,
                Notation::CANONICAL,
            );
        });
        let comparison = compared("angle", "≤", "2 rad", "1.571 rad");
        assert!(
            drawn.contains(&comparison),
            "`{comparison}` among {drawn:?}"
        );
    }

    /// **An `=` assertion paints `=` between its two numbers.** Red if the
    /// status spells the relation from anything but the one recorded.
    #[test]
    fn an_equality_paints_its_relation() {
        let fixture = measure_fixture();
        let drawn = painted(|ui| {
            status_shown(ui, &fixture.row(fixture.equal_holds), &Theme::DEFAULT);
        });
        assert!(
            drawn.contains(&compared("distance", "=", "0.0125 m", "0.0125 m")),
            "`=` among {drawn:?}"
        );
    }

    /// **One change of the working notation re-spells a driven slot, a
    /// measure's value and an assertion's two numbers together**, from
    /// rows built ONCE: the rows carry quantities and are spelled when
    /// drawn, so nothing has to be rebuilt for the new notation to reach
    /// them.
    ///
    /// Red if a measure's row or an assertion's verdict is spelled when
    /// the row is built (it would keep metres), or if any of the three
    /// reads a notation of its own.
    #[test]
    fn a_changed_notation_re_spells_a_driven_slot_a_measure_and_an_assertion_together() {
        use pncad::document::{Dimension, SlotId};

        use crate::props::{SlotDriver, SlotRow, SlotValue, field_text};

        let fixture = measure_fixture();
        let measure = fixture.row(fixture.distance);
        let assertion = fixture.row(fixture.holds);
        let driven = SlotRow {
            slot: SlotId::Distance,
            label: SlotId::Distance.label(crate::sketch::ReadAs::Loops),
            dimension: Dimension::Length,
            structural: false,
            driver: SlotDriver::Expression {
                variables: Vec::new(),
            },
            value: Ok(crate::props::Reading::One(SlotValue::Continuous(HEIGHT))),
            unit: None,
            source: Some("height".to_owned()),
        };
        let millimetres = Notation {
            length: pncad::quantity::MM,
            ..Notation::DEFAULT
        };
        for (notation, height, bound) in [
            (Notation::DEFAULT, "0.0125 m", "0.01 m"),
            (millimetres, "12.5 mm", "10 mm"),
        ] {
            let drawn = painted(|ui| {
                status_drawn_in(ui, &measure, &Theme::DEFAULT, notation);
                status_drawn_in(ui, &assertion, &Theme::DEFAULT, notation);
            });
            assert!(
                drawn.iter().any(|text| text == height),
                "the measure reads {height}: {drawn:?}"
            );
            let comparison = compared("distance", "≥", bound, height);
            assert!(
                drawn.contains(&comparison),
                "the assertion reads `{comparison}`: {drawn:?}"
            );
            assert_eq!(
                field_text(&driven, notation),
                Some(height.to_owned()),
                "and the driven slot reads in the same notation"
            );
        }
    }

    /// **An indeterminate assertion paints the kernel's reason in its
    /// status, byte for byte**, quietly, under what was asked, and no
    /// measured number.
    ///
    /// Red if the status drops the reason, re-spells it, or draws it
    /// loud.
    #[test]
    fn an_indeterminate_assertion_paints_the_kernels_reason_under_its_state() {
        use pncad::document::{AssertionVerdict, UnevaluatedReason};

        let fixture = measure_fixture();
        let reason = match verdict_of(&fixture, fixture.indeterminate) {
            AssertionVerdict::Unevaluated {
                reason: reason @ UnevaluatedReason::Indeterminate { .. },
            } => reason.render(pncad::geom_brep::recourse::Reading::AtRest),
            other => panic!("the premise: a margin of 2ε is in the sliver band: {other:?}"),
        };
        let row = fixture.row(fixture.indeterminate);
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            status_drawn(ui, &row, theme);
        });
        let shown = texts(&painted);
        assert_eq!(shown[..2], [STATUS_LEAD, "undecided"], "{shown:?}");
        assert!(shown[2].starts_with("asked distance "), "{shown:?}");
        assert_eq!(shown[3..], [reason.as_str()], "{shown:?}");
        let line = find(&painted, &reason);
        assert_under(find(&painted, "undecided"), line);
        assert_eq!(line.ink, Some(voices.weak), "said quietly");
        assert_eq!(find(&painted, "undecided").ink, Some(voices.weak));
    }

    /// **An assertion over a failed measure is poisoned**: the badge
    /// and the pointer at the measure's row, and no verdict.
    #[test]
    fn an_assertion_over_a_failed_measure_paints_its_pointer_and_no_verdict() {
        let fixture = measure_fixture();
        let row = fixture.row(fixture.poisoned);
        assert!(
            matches!(row.status, RowStatus::Poisoned { through, .. } if through == fixture.failed),
            "the premise: a failed measure poisons its assertion: {:?}",
            row.status
        );
        let drawn = painted(|ui| status_shown(ui, &row, &Theme::DEFAULT));
        assert_eq!(
            drawn,
            vec![
                STATUS_LEAD.to_owned(),
                "POISONED".to_owned(),
                "upstream failure at Measure — its status says why".to_owned()
            ],
        );
    }

    /// An instance row, as `nodes::rows` builds one.
    fn instance_row() -> NodeRow {
        NodeRow {
            id: RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
                Some("Instance"),
            ),
            name: "InstantiatePart".to_owned(),
            which: Some(crate::test_support::PART_FILE.to_owned()),
            placements: Vec::new(),
            status: RowStatus::Ok,
            repair_at: None,
            readout: None,
            offers: Vec::new(),
            standing: None,
        }
    }

    /// **A node's offers are drawn in its status, and a control's click
    /// answers that offer's operation**; an act with no door here is its
    /// words alone.
    ///
    /// The rows are assembled here with the fields `nodes::rows` and
    /// `DocSession::node_rows` fill: an instance drawn from the version it
    /// pins while its file holds another, with its standing and the accept
    /// `recourse::standing_offers` reads off it; the same instance current;
    /// and an instance its part's tolerance refuses, with the words that
    /// failure says. The session's own rows are
    /// `tests/instance_authoring.rs`'s. Red if the control or the
    /// standing's badge is not drawn, if clicking it answers anything but
    /// the offer's op or also selects, if a current row draws either, or
    /// if the tolerance's words are not drawn.
    #[test]
    fn a_nodes_offers_are_drawn_in_its_status_and_a_click_is_the_offers_op() {
        use pncad::document::{NodeErrorKind, PartFault, ResolveFault};

        use crate::parts::Standing;
        use crate::recourse::{Offer, Unoffered};
        use crate::session::SessionOp;
        use crate::test_support::{PART_FILE, part_refused};
        use crate::widgets::Taken;

        let (seam, _) = part_refused(PartFault::Unresolved {
            fault: ResolveFault::EpsilonSeam,
            message: "the store's own words".into(),
        });
        let NodeErrorKind::Part { doc_ref, .. } = &seam else {
            unreachable!("the fixture is a part refusal")
        };
        let label = format!("Accept updated version of {PART_FILE}, at every instance of it");
        let label = label.as_str();
        let accept = SessionOp::AcceptPartVersion { id: doc_ref.id };
        let row = NodeRow {
            offers: vec![Offer::commit(label, accept.clone())],
            standing: Some(Standing::Behind),
            ..instance_row()
        };

        let drawn = painted_text(|ui| {
            status_drawn(ui, &row, &Theme::DEFAULT);
        });
        assert!(drawn.contains(label), "{drawn}");
        assert!(drawn.contains(Standing::ANOTHER_VERSION), "{drawn}");

        let clicked = core::cell::RefCell::new(None);
        let mut followed = None;
        painted_after_clicking(label, |ui| {
            let clicks = status_drawn(ui, &row, &Theme::DEFAULT);
            followed = followed.take().or(clicks.followed);
            if let Some(taken) = clicks.offered {
                *clicked.borrow_mut() = Some(taken);
            }
        });
        assert_eq!(clicked.into_inner(), Some(Taken::Op(accept)));
        assert_eq!(followed, None, "the control selects nothing");

        let current = NodeRow {
            standing: Some(Standing::Current),
            ..instance_row()
        };
        let drawn = painted_text(|ui| {
            status_drawn(ui, &current, &Theme::DEFAULT);
        });
        assert!(!drawn.contains(label), "{drawn}");
        assert!(
            !drawn.contains(Standing::ANOTHER_VERSION),
            "a current reference says nothing of its standing: {drawn}"
        );

        let words = NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    seam.to_string().into(),
                )),
                carried: Vec::new(),
                site: Vec::new(),
            },
            offers: vec![Offer::Unoffered(Unoffered::Tolerance)],
            ..instance_row()
        };
        let drawn = painted_text(|ui| {
            status_drawn(ui, &words, &Theme::DEFAULT);
        });
        assert!(drawn.contains(Unoffered::Tolerance.words()), "{drawn}");
        assert_eq!(
            Offer::Unoffered(Unoffered::Tolerance).label(),
            None,
            "an act with no door has no control"
        );
    }

    /// **A failure is said in words once, in its node's status**
    /// (GUI-DESIGN G4, G6): a failed placement's status draws its words,
    /// the traceback they carry, its site, its offers and the link to the
    /// node to repair, each exactly once. The recipe graph's box says
    /// none of them (`pane::graph`'s
    /// `every_box_is_named_and_no_failure_is_said`).
    ///
    /// Red if the status drops one of them or draws one twice.
    #[test]
    fn a_failure_is_said_once_in_its_status() {
        let repair = spoken(
            RecipeNodeId::new(0, test_utils::refusal::tagged(3)),
            Some("Place"),
        );
        let carried = [
            ("bracket.pncad", "Fillet failed: the first level"),
            ("boss.pncad", "Shell failed: the second level"),
        ];
        let failed = NodeRow {
            status: RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    pncad::document::RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    FAILURE.into(),
                )),
                carried: carried
                    .map(|(document, line)| CarriedLine {
                        document: document.to_owned(),
                        line: line.into(),
                    })
                    .to_vec(),
                site: vec![nodes::SiteSaid {
                    line: SITE.into(),
                    unlit: Some(crate::marks::Unlit::NotDrawn.words()),
                }],
            },
            offers: vec![crate::recourse::Offer::Unoffered(
                crate::recourse::Unoffered::Tolerance,
            )],
            ..placer_refused_row(Some(repair.clone()))
        };
        let link = nodes::link_wording(&repair.into());
        let words = [
            FAILURE,
            carried[0].0,
            carried[0].1,
            carried[1].0,
            carried[1].1,
            SITE,
            crate::marks::Unlit::NotDrawn.words(),
            crate::recourse::Unoffered::Tolerance.words(),
            link.as_str(),
        ];
        let said = painted_text(|ui| {
            status_drawn(ui, &failed, &Theme::DEFAULT);
        });
        for text in words {
            assert_eq!(
                said.matches(text).count(),
                1,
                "the status says `{text}` once: {said}"
            );
        }
    }
}
