//! **A node's status, at the top of the Properties pane** — the one
//! place a failure is put into words (GUI-DESIGN G6, G4).
//!
//! The section reads the node's [`TreeRow`], the same value every
//! other surface reads its standing from, and draws all of it: the
//! status and what the value says, a failure's own words, the refusals
//! they carry, where it stands (`marks::say_unlit` says why a site
//! entry lights nothing), the node to repair, the pointer at the node a
//! poisoned one is downstream of, why an assertion has no verdict, an
//! instance's standing, and the acts the failure offers. Every other
//! surface a failure reaches points at the node — the feature tree's
//! badge and pointers, the toolbar's failed badge, a held pick's
//! verdict — and following a pointer selects the node, which opens
//! this section.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::{
    AssertionVerdict, Doc, ProfileProgram, RecipeNodeId, Sentence, UnevaluatedReason,
};

use crate::app::{ViewerBehavior, toned};
use crate::frame;
use crate::props::Notation;
use crate::session::{Selection, SessionOp};
use crate::theme::Theme;
use crate::tree::{self, Readout, RowStatus, TreeRow};

/// The deepest a line nests.
///
/// A backstop, not the working limit: only a failure's carried
/// refusals nest past one level, one per document a part's refusal
/// crosses. A traceback deeper than this stops moving right here; its
/// lines stay in order, so it still reads as a sequence.
pub(crate) const MAX_NESTING: usize = 8;

/// **The indent a line nested `level` steps draws at** — a
/// failure's traceback, a site entry's note, a pointer under a tree
/// row.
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
    /// The offer among the row's [`TreeRow::offers`] whose control was
    /// clicked.
    pub(crate) offered: Option<crate::widgets::Taken>,
}

/// **A node's status section, drawn**, and what a click in it asked
/// for. Draws nothing for a node that evaluated and has nothing to say
/// beyond that.
///
/// The words are drawn quiet whatever the status: how loud the node
/// is, is its badge's, read off [`TreeRow::tone`] on the first line.
/// Sentences are drawn against `on_screen`
/// ([`crate::widgets::sentence`]), so a node they name in this document
/// is a link.
pub(crate) fn status_ui(
    ui: &mut egui::Ui,
    row: &TreeRow,
    on_screen: &Doc<ProfileProgram>,
    theme: &Theme,
    notation: Notation,
) -> StatusClicks {
    let mut clicks = StatusClicks::default();
    let standing = row.standing.and_then(crate::parts::Standing::badge);
    let headline = !matches!(row.status, RowStatus::Ok) || row.readout.is_some();
    if headline || standing.is_some() {
        ui.horizontal_wrapped(|ui| {
            ui.weak(STATUS_LEAD);
            verdict(ui, row, theme, notation);
            if let Some(badge) = standing {
                ui.label(toned(badge, theme, frame::Tone::Advisory));
            }
        });
    }
    let mut follow = |followed: Option<Selection>| {
        clicks.followed = clicks.followed.take().or(followed);
    };
    if let RowStatus::Failed {
        message,
        carried,
        site,
    } = &row.status
    {
        follow(said_at(ui, 0, message, on_screen, theme));
        // The refusals the words point at, each one step further in:
        // the traceback reads down the way the failure reaches in, each
        // level headed by the document its node is in.
        for (level, carried) in carried.iter().enumerate() {
            let nesting = 1 + level;
            ui.horizontal(|ui| {
                ui.add_space(nested_indent(ui, nesting));
                ui.weak(&carried.document);
            });
            follow(said_at(ui, nesting, &carried.line, on_screen, theme));
        }
        // Every entry of its site: the ones the viewport lights on a
        // stand-in and the ones it cannot, said.
        for said in site {
            follow(said_at(ui, 1, &said.line, on_screen, theme));
            if let Some(unlit) = said.unlit {
                ui.horizontal(|ui| {
                    ui.add_space(nested_indent(ui, 2));
                    ui.weak(unlit);
                });
            }
        }
    }
    follow(pointers(ui, row, 0).map(Selection::Node));
    match &row.readout {
        Some(Readout::Asserted(asserted)) => match &asserted.verdict {
            AssertionVerdict::Unevaluated {
                reason: reason @ UnevaluatedReason::Indeterminate { .. },
            } => {
                let reason = reason.render(pncad::geom_brep::recourse::Reading::AtRest);
                crate::widgets::message_toned(ui, reason, theme, frame::Tone::Advisory);
            }
            AssertionVerdict::Holds { .. }
            | AssertionVerdict::Violated { .. }
            | AssertionVerdict::Clearance(_) => {}
        },
        // A clearance's third state is a sentence with its recourse.
        Some(Readout::Clearance(cleared)) => {
            if let Some(sentence) = cleared.sentence() {
                follow(said_at(ui, 0, &sentence, on_screen, theme));
            }
        }
        Some(Readout::Value(_) | Readout::Empty(_)) | None => {}
    }
    if !row.offers.is_empty() {
        clicks.offered = crate::widgets::offer_controls(ui, &row.offers, theme);
    }
    clicks
}

/// **The status line's verdict**: the badge of a node that is not
/// `Ok`, and on one that is, what its value says — a measure's value,
/// an assertion's verdict at its own tone and the comparison it
/// decided, a clearance's equation, answer and detail, or which part of
/// the value is empty.
pub(crate) fn verdict(ui: &mut egui::Ui, row: &TreeRow, theme: &Theme, notation: Notation) {
    match &row.status {
        RowStatus::Ok => {
            let Some(readout) = &row.readout else {
                return;
            };
            if let Readout::Clearance(cleared) = readout {
                ui.label(cleared.equation(notation));
            }
            ui.label(readout_said(readout, row.tone(), theme, notation));
            let detail = match readout {
                Readout::Asserted(asserted) => asserted.comparison(notation),
                Readout::Clearance(cleared) => cleared.detail(notation),
                Readout::Value(_) | Readout::Empty(_) => None,
            };
            if let Some(detail) = detail {
                ui.label(detail);
            }
        }
        RowStatus::Unevaluated | RowStatus::Poisoned { .. } | RowStatus::Failed { .. } => {
            ui.label(toned(row.status.badge(), theme, row.tone()));
        }
    }
}

/// **What an `Ok` value's readout says, in a word or a number**: a
/// measure's value, which part of the value is empty, an assertion's
/// verdict or a clearance's state in the row's `tone`. The status
/// line's verdict draws it among the comparison and equation around it;
/// a recipe graph box draws it alone.
pub(crate) fn readout_said(
    readout: &Readout,
    tone: frame::Tone,
    theme: &Theme,
    notation: Notation,
) -> egui::RichText {
    match readout {
        Readout::Value(value) => egui::RichText::new(value.spelled(notation)),
        Readout::Empty(emptiness) => egui::RichText::new(emptiness.to_string()),
        Readout::Asserted(asserted) => toned(asserted.verdict.label(), theme, tone),
        Readout::Clearance(cleared) => toned(cleared.state(), theme, tone),
    }
}

/// **The links a row's status points with**, nested `level` steps:
/// a poisoned node's pointer at the node carrying the cause, and a
/// failed node's link to the node its words name to repair
/// ([`TreeRow::repair_at`]). Neither says why; both are a click, so
/// the node that does say is one gesture away. The node a click
/// selects.
pub(crate) fn pointers(ui: &mut egui::Ui, row: &TreeRow, level: usize) -> Option<RecipeNodeId> {
    let mut pointed = None;
    // A chain that does not end at a failure has no pointer to draw
    // (`RowStatus::Poisoned::message`).
    if let RowStatus::Poisoned {
        through,
        message: Some(pointer),
    } = &row.status
        && link_line(ui, level, pointer)
    {
        pointed = Some(*through);
    }
    if let Some(to) = &row.repair_at
        && link_line(ui, level, &tree::link_wording(to))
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

/// A line nested `level` steps that is a click; whether it was clicked.
fn link_line(ui: &mut egui::Ui, level: usize, text: &str) -> bool {
    ui.horizontal(|ui| {
        ui.add_space(nested_indent(ui, level));
        crate::widgets::message_link(ui, text).clicked()
    })
    .inner
}

impl ViewerBehavior<'_> {
    /// **The selected node's status section** ([`status_ui`]), from its
    /// row of the landed run, with the frame's word on each site entry
    /// the picture lights nothing of; and the ops its clicks name.
    pub(crate) fn node_status_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) {
        let mut rows: Vec<TreeRow> = self
            .session
            .tree_rows()
            .into_iter()
            .filter(|row| row.id == node)
            .collect();
        crate::marks::say_unlit(&mut rows, self.site);
        let Some(row) = rows.first() else {
            return;
        };
        let clicks = status_ui(ui, row, self.session.doc(), &self.theme, *self.notation);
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

    use super::{MAX_NESTING, nested_indent, status_ui};
    use crate::pane::INDENT_STEP;
    use crate::pane::headless::{
        SLACK, find, landed, landed_voiced, painted_after_clicking, painted_text,
    };
    use crate::props::Notation;
    use crate::session::Selection;
    use crate::test_support::spoken;
    use crate::theme::Theme;
    use crate::tree::{self, CarriedLine, RowStatus, TreeRow};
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
    fn drawn(ui: &mut egui::Ui, row: &TreeRow) -> Option<Selection> {
        status_ui(ui, row, &screen(), &Theme::DEFAULT, Notation::DEFAULT).followed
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
    /// `tree::rows` builds its row: `Failed`, with the link.
    fn placer_refused_row(repair_at: Option<SpokenNode>) -> TreeRow {
        TreeRow {
            id: RecipeNodeId::new(0, test_utils::refusal::tagged(7)),
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(7)),
                Some("Mate"),
            ),
            which: None,
            placements: Vec::new(),
            status: RowStatus::Failed {
                message: FAILURE.into(),
                carried: Vec::new(),
                site: Vec::new(),
            },
            repair_at,
            readout: None,
            offers: Vec::new(),
            standing: None,
            constraints: Vec::new(),
        }
    }

    /// **A failure's status says each refusal it carries on a line of
    /// its own**, headed by the document it is in, under its own words
    /// and one step further in per level: the traceback a part inside a
    /// part reads as.
    #[test]
    fn a_failures_carried_refusals_are_said_under_it_one_step_in_per_level() {
        let carried = [
            ("bracket.pncad", "node 000000000007 failed: the first level"),
            ("boss.pncad", "node 000000000003 failed: the second level"),
        ];
        let row = TreeRow {
            status: RowStatus::Failed {
                message: FAILURE.into(),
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
    fn clicking(row: &TreeRow, target: &str) -> Option<Selection> {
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
        let link = tree::link_wording(&spoken(placer, Some("Extrude")));
        assert_eq!(
            link, "see Extrude 000000000003",
            "the node as the document speaks it"
        );
        assert_eq!(clicking(&row, &link), Some(Selection::Node(placer)));
        assert_eq!(
            clicking(&row, FAILURE),
            None,
            "the words are the cause itself"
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
        let pointer = tree::downstream_wording(&spoken(through, Some("Fillet")));
        let row = TreeRow {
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
        let row = TreeRow {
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
}
