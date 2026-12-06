//! The Features pane: the feature tree, one row per recipe node.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::RecipeNodeId;

use crate::app::{GLYPH_WORLD, ViewerBehavior, toned};
use crate::frame;
use crate::props::Notation;
use crate::session::{Refusal, Selection, SessionOp};
use crate::theme::Theme;
use crate::tree::{self, TreeRow};

/// **What one feature-tree row reads as, drawn**: its headline
/// ([`tree::headline`]) — the node as every sentence spells it, with
/// which one of its kind it is muted beside it — and the world badge.
///
/// **The kind alone is not a name.** A tree of rows reading `Extrude`
/// twice asks a person to tell two extrudes apart by clicking; the tag
/// tells them apart, and an instance's part file
/// ([`crate::tree::part_file`]) tells a person WHICH part — the same
/// words a picker reads ([`crate::tree::node_label`]).
pub(crate) fn row_label(ui: &mut egui::Ui, row: &TreeRow, selected: bool) -> egui::Response {
    let tree::Headline { lead, muted } = tree::headline(&row.spoken, row.which.as_deref());
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    // The lead takes the widget's own colour (selected, hovered), the
    // muted half the theme's weak one.
    let voice = |color| egui::TextFormat {
        font_id: font_id.clone(),
        color,
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::default();
    job.append(&lead, 0.0, voice(egui::Color32::PLACEHOLDER));
    if let Some(muted) = muted {
        job.append(" ", 0.0, voice(egui::Color32::PLACEHOLDER));
        job.append(&muted, 0.0, voice(ui.visuals().weak_text_color()));
    }
    if let Some(badge) = placed_badge(row.placements.len()) {
        job.append(&badge, 0.0, voice(egui::Color32::PLACEHOLDER));
    }
    ui.selectable_label(selected, job)
}

/// **The placed badge for a body `copies` placements copy**: the world
/// glyph, with the count beside it once there is more than one; nothing
/// for a body nothing places.
pub(crate) fn placed_badge(copies: usize) -> Option<String> {
    match copies {
        0 => None,
        1 => Some(format!(" {GLYPH_WORLD}")),
        n => Some(format!(" {GLYPH_WORLD}{n}")),
    }
}

/// **One feature-tree row, drawn**: its line — the label, the instance
/// toggle, what the run said, how many constraints a placement holds —
/// and under it only the links its status points with
/// ([`crate::pane::status::pointers`]): the words are the node's status
/// section's. A placement's
/// constraints draw no line here: the Properties pane lists them
/// ([`crate::pane::properties::placement_controls`]).
/// Answers what a click asked for.
///
/// A free function over the `Ui` because that is the only shape a
/// headless drive can reach (`crate::pane::headless`): the caller is
/// a method on `ViewerBehavior`, which borrows the whole application,
/// and all it does with the answer is push the ops it names.
///
/// `hidden` is whether this row's body's toggle is off
/// ([`crate::display::Toggles::body_on`]), the one the View pane
/// lists too, so an instance an operation reads reads as off and its
/// check shows it. Only an instance row draws the toggle here (the
/// View pane holds one for every body and space): a hidden body stays IN this tree (that is
/// the point — the tree is the document, the viewport is the display),
/// and the checkbox is the display op's chrome.
///
/// `hide_refusal` is what `SessionOp::SetBodyOn` would refuse
/// this row's node with
/// ([`crate::session::DocSession::body_toggle_refusal`]). The kind
/// decides whether the toggle is drawn; the op's admission decides
/// whether it is live, and a refused one carries the op's sentence on
/// its hover.
// One row's whole drawing reads all of these; bundling them would be a
// type with no meaning of its own.
#[allow(clippy::too_many_arguments)]
pub(crate) fn feature_row_ui(
    ui: &mut egui::Ui,
    row: &TreeRow,
    selected: bool,
    hidden: bool,
    hide_refusal: Option<&Refusal>,
    theme: &Theme,
    notation: Notation,
) -> RowClicks {
    let mut clicks = RowClicks::default();
    ui.horizontal(|ui| {
        let label = row_label(ui, row, selected);
        if label.clicked() {
            clicks.select = Some(row.id);
        }
        clicks.hovered = label.hovered();
        clicks.label = Some(label.rect);
        if row.spoken.kind() == Some("InstantiatePart") {
            let mut shown = !hidden;
            let toggle = ui.add_enabled(
                hide_refusal.is_none(),
                egui::Checkbox::new(&mut shown, "shown"),
            );
            let toggle = match hide_refusal {
                Some(refusal) => toggle.on_disabled_hover_text(crate::shown(refusal)),
                None => toggle,
            };
            if toggle.changed() {
                clicks.hide = Some(!shown);
            }
        }
        crate::pane::status::verdict(ui, row, theme, notation);
        if let Some(badge) = row.standing.and_then(crate::parts::Standing::badge) {
            ui.label(toned(badge, theme, frame::Tone::Advisory));
        }
        // Last on the line: where the pane is too narrow for the whole
        // row, the count is what runs out of it, never a control.
        if let Some(held) = tree::bundle_summary(&row.constraints) {
            ui.weak(format!("{SUMMARY_LEAD}{held}"));
        }
    });
    // Under the row, only where to go: the pointer at the node a
    // poisoned row is downstream of and the node a failed one names to
    // repair, each a link followed. What the failure IS is said in the
    // node's status (`crate::pane::status`), which a click on the row
    // opens.
    clicks.followed = crate::pane::status::pointers(ui, row, 1).map(Selection::Node);
    clicks
}

/// What stands between a placement row's label and how many
/// constraints it holds ([`tree::bundle_summary`]).
pub(crate) const SUMMARY_LEAD: &str = "· ";

/// **What the feature tree last drew**: the selection it drew, and the
/// one a click in it asked for that frame — so the next frame can tell
/// a selection the tree made from one made outside it.
#[derive(Clone)]
struct TreeSaw {
    drawn: Selection,
    asked: Option<Selection>,
}

impl TreeSaw {
    /// Where it is kept, in egui's memory: there is one tree.
    const ID: &'static str = "feature_tree_saw";
}

/// What a click on one drawn feature row asked for.
#[derive(Debug, Default)]
pub(crate) struct RowClicks {
    /// The row's own node, its label clicked: a tree-row click, which
    /// an open tool takes as a pick.
    pub(crate) select: Option<RecipeNodeId>,
    /// Whether the instance should now be hidden, when its toggle was
    /// clicked.
    pub(crate) hide: Option<bool>,
    /// Whether the pointer is over the row's label: a clearance row's
    /// witness is drawn while it is ([`crate::marks::witness`]).
    pub(crate) hovered: bool,
    /// Where the row's label was drawn: what the tree scrolls into view
    /// when the row's node is selected from outside it.
    pub(crate) label: Option<egui::Rect>,
    /// What a link clicked under the row selects — the pointer at the
    /// row carrying the cause, a repair link: a link followed, which
    /// the tree scrolls to as it does any selection made outside its
    /// own rows, and which no open tool takes.
    pub(crate) followed: Option<Selection>,
}

impl ViewerBehavior<'_> {
    /// The feature tree: one row per recipe node, with what the landed
    /// run said about it ([`feature_row_ui`]).
    pub(crate) fn features_ui(&mut self, ui: &mut egui::Ui) {
        let rows = self.session.tree_rows();
        ui.horizontal(|ui| {
            ui.heading("Features");
            ui.label(format!("{} nodes", rows.len()));
        });
        ui.separator();
        // A face picked in the viewport highlights its owning
        // feature here — one selection value, one inversion. Overflow
        // is `pane_ui`'s scroll container's job, the same one every
        // chrome pane sits in; a second ScrollArea here would nest.
        //
        // **A selection made outside the tree scrolls its row into
        // view** — a link followed, a pick in the viewport — and one
        // made by a click in the tree does not, so a row clicked stays
        // under the pointer that clicked it. Outside is a selection
        // that differs from the one the tree last drew and is not the
        // one the tree asked for.
        let now = self.session.selection().clone();
        let (seen, asked) = ui
            .ctx()
            .data(|data| data.get_temp::<TreeSaw>(egui::Id::new(TreeSaw::ID)))
            .map_or((None, None), |saw| (Some(saw.drawn), saw.asked));
        let outside = seen.is_some_and(|seen| seen != now) && asked.as_ref() != Some(&now);
        let selected = now.node();
        let mut asked = None;
        for row in &rows {
            let clicks = self.feature_row(ui, row, selected == Some(row.id));
            if let Some(label) = clicks.label.filter(|_| outside && selected == Some(row.id)) {
                ui.scroll_to_rect(label, Some(egui::Align::Center));
            }
            asked = asked.or(clicks.select.map(Selection::Node));
        }
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::new(TreeSaw::ID), TreeSaw { drawn: now, asked });
        });
    }

    /// One feature-tree row ([`feature_row_ui`]), and the ops its
    /// clicks name.
    pub(crate) fn feature_row(
        &mut self,
        ui: &mut egui::Ui,
        row: &TreeRow,
        selected: bool,
    ) -> RowClicks {
        let hidden = !self.toggles.body_on(row.id);
        let refusal = self.session.body_toggle_refusal(row.id);
        let mut clicks = feature_row_ui(
            ui,
            row,
            selected,
            hidden,
            refusal.as_ref(),
            &self.theme,
            *self.notation,
        );
        if clicks.hovered {
            *self.row_hovered = Some(row.id);
        }
        if let Some(to) = clicks.select {
            self.ops.push(SessionOp::Select(Selection::Node(to)));
        }
        if let Some(followed) = clicks.followed.take() {
            self.ops.push(SessionOp::Follow(followed));
        }
        if let Some(hidden) = clicks.hide {
            self.ops.push(SessionOp::SetBodyOn {
                node: row.id,
                on: !hidden,
            });
        }
        clicks
    }
}

/// **The feature tree's rows, driven** — `crate::pane::headless`
/// carries the harness and what it can and cannot reach.
#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use pncad::document::{RecipeNodeId, SpokenNode};

    use eframe::egui;

    use super::{feature_row_ui, row_label};
    use crate::app::GLYPH_WORLD;
    use crate::pane::headless::SLACK;
    use crate::pane::headless::{
        assert_under, find, landed, landed_voiced, painted, painted_after_clicking, painted_text,
    };
    use crate::pane::status::{StatusClicks, status_ui};
    use crate::props::Notation;

    /// The document a row is drawn against: one holding none of the
    /// rows' nodes, so a mention in their lines is words.
    fn screen() -> pncad::document::Doc<pncad::document::ProfileProgram> {
        pncad::document::Doc::empty_derived("feature-rows", pncad::geom_core::Tol::witness())
    }
    use crate::session::Selection;
    use crate::test_support::spoken;
    use crate::theme::Theme;
    use crate::tree;
    use crate::tree::{CarriedLine, Readout, RowStatus, TreeRow};

    /// A failure line of the length and shape a refusal has, quoting a
    /// number.
    const FAILURE: &str = "the offset is 0.30000000000000004 mm, which the solver refused";

    /// A site entry's line.
    const SITE: &str = "the top face of Extrude 000000000005";

    /// A row as `tree::rows` builds one for an instance of the part in
    /// `file`.
    fn instance_row_of(id: u64, file: &str) -> TreeRow {
        TreeRow {
            id: RecipeNodeId::new(0, test_utils::refusal::tagged(id)),
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(id)),
                Some("InstantiatePart"),
            ),
            which: Some(file.to_owned()),
            placements: Vec::new(),
            status: RowStatus::Ok,
            repair_at: None,
            readout: None,
            offers: Vec::new(),
            standing: None,
            constraints: Vec::new(),
        }
    }

    /// **The pane draws which part the row is**, not the kind alone.
    ///
    /// The tree's half of this unit. A `TreeRow` that carries which one
    /// of its kind it is and a pane that drops it is the same defect the
    /// row was filed against with a field added.
    #[test]
    fn an_instance_row_says_which_part_it_is() {
        let drawn = painted_text(|ui| {
            row_label(ui, &instance_row_of(3, "bracket.pncad"), false);
        });
        assert!(drawn.contains("InstantiatePart"), "{drawn}");
        assert!(
            drawn.contains("bracket.pncad"),
            "the part the node names reaches the row a person reads: {drawn}"
        );
    }

    /// Two instances of two parts are two different rows.
    #[test]
    fn two_instance_rows_of_two_parts_read_differently() {
        let one = painted_text(|ui| {
            row_label(ui, &instance_row_of(3, "bracket.pncad"), false);
        });
        let other = painted_text(|ui| {
            row_label(ui, &instance_row_of(7, "hinge.pncad"), false);
        });
        assert_ne!(one, other, "{one} / {other}");
    }

    /// A node with nothing to say of which it is reads as its kind, with no dangling
    /// separator where the sentence would have been — and a placed
    /// body still carries its world badge.
    #[test]
    fn a_row_with_nothing_more_to_say_reads_as_its_kind() {
        let row = TreeRow {
            id: RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                Some("Extrude"),
            ),
            which: None,
            placements: vec![RecipeNodeId::new(0, test_utils::refusal::tagged(2))],
            status: RowStatus::Ok,
            repair_at: None,
            readout: None,
            offers: Vec::new(),
            standing: None,
            constraints: Vec::new(),
        };
        let drawn = painted_text(|ui| {
            row_label(ui, &row, false);
        });
        assert!(drawn.contains("Extrude"), "{drawn}");
        assert!(
            !drawn.contains('—'),
            "no separator with nothing after it: {drawn}"
        );
        assert!(
            drawn.contains(GLYPH_WORLD),
            "a placed body keeps its world badge: {drawn}"
        );
    }

    /// A placed row saying which one it is carries both: which AND the
    /// badge, in that order — the composition the glyph arm is written
    /// around.
    #[test]
    fn a_placed_row_carries_which_it_is_and_the_world_badge() {
        let mut row = instance_row_of(2, "bracket.pncad");
        row.placements = vec![RecipeNodeId::new(0, test_utils::refusal::tagged(3))];
        let drawn = painted_text(|ui| {
            row_label(ui, &row, false);
        });
        assert!(
            drawn.contains(&format!(
                "InstantiatePart 000000000002 — bracket.pncad {GLYPH_WORLD}"
            )),
            "{drawn}"
        );
    }

    /// The badge counts the placements once there are two: the number
    /// beside the glyph is the length of the row's placement list.
    #[test]
    fn a_body_placed_twice_counts_its_placements_on_the_badge() {
        let mut row = instance_row_of(2, "bracket.pncad");
        row.placements = vec![
            RecipeNodeId::new(0, test_utils::refusal::tagged(3)),
            RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
        ];
        let drawn = painted_text(|ui| {
            row_label(ui, &row, false);
        });
        assert!(drawn.contains(&format!("{GLYPH_WORLD}2")), "{drawn}");
    }

    /// A mate row refused because its placer (node 3) did not
    /// derive, as `tree::rows` builds one: `Failed`, with the link.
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

    /// A poisoned row's pointer, drawn under its row in the tree, is
    /// the click to `through`.
    #[test]
    fn a_poisoned_rows_pointer_selects_the_row_it_names() {
        let through = RecipeNodeId::new(0, test_utils::refusal::tagged(7));
        let pointer = tree::downstream_wording(&spoken(through, Some("Fillet")));
        let row = TreeRow {
            status: RowStatus::Poisoned {
                through,
                message: Some(pointer.clone()),
            },
            ..placer_refused_row(None)
        };
        assert_eq!(
            row_clicked(&row, &pointer, false).followed,
            Some(Selection::Node(through))
        );
    }

    /// **A row's pointer is a link followed, not the row's click**: the
    /// row it names is selected as a followed link, which no open tool
    /// takes as a pick, and the row's own click is not reported.
    #[test]
    fn a_poisoned_rows_pointer_is_followed_and_never_the_rows_own_click() {
        let through = RecipeNodeId::new(0, test_utils::refusal::tagged(7));
        let pointer = tree::downstream_wording(&spoken(through, Some("Fillet")));
        let row = TreeRow {
            status: RowStatus::Poisoned {
                through,
                message: Some(pointer.clone()),
            },
            ..placer_refused_row(None)
        };
        let clicks = row_clicked(&row, &pointer, false);
        assert_eq!(clicks.followed, Some(Selection::Node(through)), "followed");
        assert_eq!(clicks.select, None, "not the row's own click");
    }

    /// **A box's height, measured three ways over its two caps**, as
    /// `tree::rows` builds the rows off a real evaluation: a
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
        use pncad::document::{
            AssertionRelation, CancelToken, Doc, EvalOptions, Formula, MeasurePrimitive, Node,
            SitedRef, evaluate,
        };
        use pncad::geom_core::Tol;
        use pncad::select::{CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector, select};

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
            },
            tol,
        );
        let box_run = run(&doc);
        let cap = |end: CapEnd| {
            let sel = Selector::of(
                NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end)),
            );
            let found = select(&box_run, solid, &sel);
            assert_eq!(found.len(), 1, "one {end:?} cap: {found:?}");
            SitedRef::new(solid, found[0].clone())
        };
        let [start, end] = [cap(CapEnd::Start), cap(CapEnd::End)];
        let side = {
            let sel =
                Selector::of(NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Lateral)));
            let found = select(&box_run, solid, &sel);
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
            self.evaluation.usable(id).ok().map(|value| &value.payload)
        }

        fn row(&self, id: RecipeNodeId) -> TreeRow {
            tree::rows(
                &self.doc,
                Some(&self.evaluation),
                &crate::parts::PartFiles::Unscanned,
            )
            .into_iter()
            .find(|row| row.id == id)
            .expect("every node has a row")
        }
    }

    /// What `painted` says, in paint order.
    fn texts(painted: &[crate::pane::headless::Landed]) -> Vec<&str> {
        painted.iter().map(|landed| landed.text.as_str()).collect()
    }

    /// `row`, drawn by the pane's own row function, unselected and not
    /// hidden.
    fn feature_row_drawn(ui: &mut egui::Ui, row: &TreeRow, theme: &Theme) {
        feature_row_drawn_in(ui, row, theme, Notation::DEFAULT);
    }

    /// `row`'s status section, as the Properties pane draws it for the
    /// selected node.
    fn status_drawn(ui: &mut egui::Ui, row: &TreeRow, theme: &Theme) -> StatusClicks {
        status_ui(ui, row, &screen(), theme, Notation::DEFAULT)
    }

    /// [`feature_row_drawn`], read in `notation`.
    fn feature_row_drawn_in(ui: &mut egui::Ui, row: &TreeRow, theme: &Theme, notation: Notation) {
        feature_row_ui(ui, row, false, false, None, theme, notation);
    }

    /// **A measure with a value paints it on its own row**, in the
    /// working notation the chrome writes any computed value in — here
    /// the default's metres — with the unit's symbol.
    ///
    /// Red if `row_result` stops drawing `Readout::Value` or is drawn
    /// off the row's line, or if `readout_of` spells the value any
    /// other way.
    #[test]
    fn a_measure_with_a_value_paints_it_beside_its_row() {
        let fixture = measure_fixture();
        let painted =
            landed(|ui| feature_row_drawn(ui, &fixture.row(fixture.distance), &Theme::DEFAULT));
        let value = find(&painted, "0.0125 m");
        let kind = find(
            &painted,
            &format!(
                "Measure {}",
                test_utils::refusal::tag(fixture.distance.0.digest())
            ),
        );
        assert!(
            (value.rows[0].center().y - kind.rows[0].center().y).abs() <= SLACK
                && value.rows[0].left() > kind.rows[0].right(),
            "the value stands beside the row's kind, on its line: {:?} / {:?}",
            kind.rows,
            value.rows
        );
        assert_eq!(
            painted.len(),
            2,
            "and nothing else is painted: {:?}",
            texts(&painted)
        );
    }

    /// **The value is written in the kind its dimension is**: an
    /// angle in the notation's angle unit, not a length.
    ///
    /// Red if `readout_of` renders every measure as a length.
    #[test]
    fn a_measured_angle_paints_in_the_notations_angle_unit() {
        let fixture = measure_fixture();
        let drawn = painted_text(|ui| {
            feature_row_drawn_in(
                ui,
                &fixture.row(fixture.angle),
                &Theme::DEFAULT,
                Notation::CANONICAL,
            );
        });
        assert!(drawn.contains("1.571 rad"), "{drawn}");
    }

    /// **An empty value says so on its own row, beside its kind**, and
    /// draws no badge: the row is `Ok`.
    ///
    /// Red if `row_result` stops drawing `Readout::Empty`, draws it off
    /// the row's line, or re-spells `tree::Emptiness`'s phrase.
    #[test]
    fn an_empty_value_paints_its_phrase_beside_its_row() {
        use pncad::select::SplitHalf;

        let row = |readout| TreeRow {
            id: RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
                Some("Split"),
            ),
            which: None,
            placements: Vec::new(),
            status: RowStatus::Ok,
            repair_at: None,
            readout: Some(Readout::Empty(readout)),
            offers: Vec::new(),
            standing: None,
            constraints: Vec::new(),
        };
        for (emptiness, phrase) in [
            (tree::Emptiness::Whole, "empty"),
            (tree::Emptiness::Half(SplitHalf::Above), "above half empty"),
            (tree::Emptiness::Half(SplitHalf::Below), "below half empty"),
        ] {
            let painted = landed(|ui| feature_row_drawn(ui, &row(emptiness), &Theme::DEFAULT));
            let said = find(&painted, phrase);
            let kind = find(&painted, "Split 000000000004");
            assert!(
                (said.rows[0].center().y - kind.rows[0].center().y).abs() <= SLACK
                    && said.rows[0].left() > kind.rows[0].right(),
                "{phrase:?} stands beside the row's kind, on its line: {:?} / {:?}",
                kind.rows,
                said.rows
            );
            assert_eq!(
                texts(&painted),
                vec!["Split 000000000004", phrase],
                "the kind and the phrase, and no badge"
            );
        }
    }

    /// **A clearance at `f64` paints its third state beside its row, and
    /// the kernel's sentence in its status, byte for byte**, quietly:
    /// the node evaluated, so there is no badge, and the line is a
    /// report that names the lane that certifies it.
    ///
    /// Red if the status drops a clearance's refusal, if the sentence is
    /// re-spelled, if the line is drawn loud, if the tree draws it too,
    /// or if the row stops reading as its equation.
    #[test]
    fn a_clearance_at_f64_paints_its_third_state_under_its_row() {
        let fixture = measure_fixture();
        let reason = match verdict_of(&fixture, fixture.clearance) {
            pncad::document::AssertionVerdict::Clearance(report) => match report.verdict() {
                pncad::analysis::ClearanceVerdict::Refused(refusal) => refusal.to_string(),
                other => panic!("the premise: f64 cannot certify a clearance: {other:?}"),
            },
            other => panic!("the premise: a clearance's verdict: {other:?}"),
        };
        assert!(
            reason.contains("the interval lane"),
            "the premise: the kernel's words name the lane that answers: {reason}"
        );
        let row = fixture.row(fixture.clearance);
        let Some(Readout::Clearance(cleared)) = &row.readout else {
            panic!("a clearance row reads as its equation: {:?}", row.readout);
        };
        let equation = cleared.equation(Notation::DEFAULT);
        let tree_row = painted(|ui| feature_row_drawn(ui, &row, &Theme::DEFAULT));
        assert_eq!(
            tree_row,
            vec![
                format!(
                    "Assertion {}",
                    test_utils::refusal::tag(fixture.clearance.0.digest())
                ),
                equation.clone(),
                "Refused".to_owned(),
            ],
            "the equation and the state beside the row, no badge, and no sentence under it"
        );
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            status_drawn(ui, &row, theme);
        });
        let line = find(&painted, &reason);
        assert_under(find(&painted, "Refused"), line);
        assert_eq!(line.ink, Some(voices.weak), "said quietly");
        assert_eq!(
            texts(&painted),
            vec![
                crate::pane::status::STATUS_LEAD,
                equation.as_str(),
                "Refused",
                reason.as_str(),
            ],
            "the status's line, then the sentence under it"
        );
        assert!(
            equation.starts_with("clearance(the start cap of ") && equation.ends_with(" ≥ 0.01 m"),
            "the claim reads as an equation over the two caps: {equation}"
        );
    }

    /// **A measure whose node failed paints its failure and no value**:
    /// the badge on its row, and the kernel's words in its status, as
    /// any failed node.
    #[test]
    fn a_failed_measure_paints_its_failure_and_no_value() {
        let fixture = measure_fixture();
        let row = fixture.row(fixture.failed);
        let RowStatus::Failed { message, .. } = &row.status else {
            panic!("the premise: a distance over zero fails: {:?}", row.status)
        };
        let drawn = painted(|ui| feature_row_drawn(ui, &row, &Theme::DEFAULT));
        assert_eq!(
            drawn,
            vec![
                format!(
                    "Measure {}",
                    test_utils::refusal::tag(fixture.failed.0.digest())
                ),
                "FAILED".to_owned(),
            ],
            "the kind, the badge, and nothing measured"
        );
        assert_eq!(
            painted(|ui| {
                status_drawn(ui, &row, &Theme::DEFAULT);
            }),
            vec![
                crate::pane::status::STATUS_LEAD.to_owned(),
                "FAILED".to_owned(),
                message.to_string()
            ],
            "the status: the badge and the words"
        );
    }

    /// **A placement's row is one line**: the label and how many
    /// constraints it holds, an instance's toggle between them, with
    /// the next row directly under it.
    ///
    /// Red if a constraint — the startup `Place`'s six values, or a
    /// mate — draws a line of its own in the tree, or a button for it,
    /// or the count stands before a control of the row.
    #[test]
    fn a_placement_row_is_one_line_however_many_constraints_it_holds() {
        use pncad::document::{Coord, TargetAxis};

        let placement = RecipeNodeId::new(0, test_utils::refusal::tagged(7));
        let values = [
            Coord::slide(TargetAxis::X),
            Coord::slide(TargetAxis::Y),
            Coord::slide(TargetAxis::Z),
            Coord::spin(TargetAxis::X),
            Coord::spin(TargetAxis::Y),
            Coord::spin(TargetAxis::Z),
        ]
        .map(Some);
        let mated = [None, Some(Coord::SPIN)];
        for (held, summary) in [
            (&values[..], "· 6 values"),
            (&mated[..], "· 1 mate, 1 value"),
        ] {
            let row = TreeRow {
                status: RowStatus::Ok,
                constraints: (8..)
                    .zip(1..)
                    .zip(held)
                    .map(|((n, at), &value)| tree::test_constraint_row(placement, n, at, value))
                    .collect(),
                ..placer_refused_row(None)
            };
            let next = TreeRow {
                constraints: vec![tree::test_constraint_row(placement, 20, 1, None)],
                ..instance_row_of(4, "hinge.pncad")
            };
            let painted = landed(|ui| {
                feature_row_drawn(ui, &row, &Theme::DEFAULT);
                feature_row_drawn(ui, &next, &Theme::DEFAULT);
            });
            assert_eq!(
                texts(&painted),
                vec![
                    "Mate 000000000007",
                    summary,
                    "InstantiatePart 000000000004 — hinge.pncad",
                    "shown",
                    "· 1 mate",
                ],
                "each row and what it holds, an instance's toggle first: no line per constraint"
            );
            let line = |text: &str| find(&painted, text).rows[0];
            let (label, count) = (line("Mate 000000000007"), line(summary));
            assert!(
                count.left() >= label.right() && count.center().y < label.bottom(),
                "`{summary}` is on the row's own line, after its label: {count:?} {label:?}"
            );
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

    /// The kernel's word for the state of `id`'s verdict.
    fn state_of(fixture: &MeasureFixture, id: RecipeNodeId) -> &'static str {
        verdict_of(fixture, id).label()
    }

    /// `measured` and `bound` — the chrome's spelling, written out —
    /// with the kernel's relation for the side assertion `id` records.
    fn compared(fixture: &MeasureFixture, id: RecipeNodeId, measured: &str, bound: &str) -> String {
        match fixture.doc.node(id) {
            Some(pncad::document::Node::Assertion(editor_core::Claim::Value {
                relation, ..
            })) => {
                format!("{measured} {} {bound}", relation.symbol())
            }
            other => panic!("the premise: {id:?} is an assertion: {other:?}"),
        }
    }

    /// **An assertion that holds paints its verdict and both numbers on
    /// its own line**: the kernel's word, quietly, then the comparison
    /// in the measure's notation with the kernel's relation between.
    ///
    /// Red if `row_result` stops drawing `Readout::Asserted`, draws it
    /// off the row's line, draws a holding verdict loud, or if
    /// `Asserted::comparison` drops a number or the relation.
    #[test]
    fn an_assertion_that_holds_paints_its_verdict_and_both_numbers_beside_its_row() {
        let fixture = measure_fixture();
        assert!(
            matches!(
                verdict_of(&fixture, fixture.holds),
                pncad::document::AssertionVerdict::Holds { .. }
            ),
            "the premise: 0.0125 m is at least 0.01 m"
        );
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            feature_row_drawn(ui, &fixture.row(fixture.holds), theme)
        });
        let kind = find(
            &painted,
            &format!(
                "Assertion {}",
                test_utils::refusal::tag(fixture.holds.0.digest())
            ),
        );
        let state = find(&painted, state_of(&fixture, fixture.holds));
        let comparison = find(
            &painted,
            &compared(&fixture, fixture.holds, "0.0125 m", "0.01 m"),
        );
        for beside in [state, comparison] {
            assert!(
                (beside.rows[0].center().y - kind.rows[0].center().y).abs() <= SLACK
                    && beside.rows[0].left() > kind.rows[0].right(),
                "`{}` stands beside the row's kind, on its line: {:?} / {:?}",
                beside.text,
                kind.rows,
                beside.rows
            );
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
    /// Red if `Asserted::tone` reads a violated verdict as advisory, or
    /// if the numbers are dropped from a violated row.
    #[test]
    fn a_violated_assertion_paints_its_verdict_loud_beside_both_numbers() {
        let fixture = measure_fixture();
        let state = state_of(&fixture, fixture.violated);
        assert!(
            matches!(
                verdict_of(&fixture, fixture.violated),
                pncad::document::AssertionVerdict::Violated { .. }
            ),
            "the premise: 0.0125 m is not at least 0.02 m"
        );
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            feature_row_drawn(ui, &fixture.row(fixture.violated), theme)
        });
        assert_eq!(
            texts(&painted),
            vec![
                format!(
                    "Assertion {}",
                    test_utils::refusal::tag(fixture.violated.0.digest())
                )
                .as_str(),
                state,
                &compared(&fixture, fixture.violated, "0.0125 m", "0.02 m"),
            ],
        );
        assert_eq!(find(&painted, state).ink, Some(voices.actionable));
    }

    /// **A certified clearance row paints its equation, then its
    /// answer**: a violated requirement's state loud and the pair that
    /// violates it beside it, a passing one quiet, an owed one
    /// `certifying…` — and no refusal line under any of them.
    ///
    /// Red if `row_result` drops the equation or the pair's distance, or
    /// `Cleared::tone` reads a violation as advisory.
    #[test]
    fn a_certified_clearance_row_paints_its_equation_and_its_answer() {
        use pncad::analysis::{ClearanceOutcome, PairOfPoints};
        use pncad::document::ClearanceBounds;
        use tree::{Bound, Certified, Cleared};
        let id = RecipeNodeId::new(0, test_utils::refusal::tagged(9));
        let row = |answer| TreeRow {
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
        let violated = Certified::Answered(ClearanceOutcome::Violated(PairOfPoints {
            a: [0.02, 0.0, 0.0],
            b: [0.03, 0.0, 0.0],
            distance: 0.01,
            face_a: pncad::topo::FaceKey::default(),
            face_b: pncad::topo::FaceKey::default(),
            bodies: [(id, 0); 2],
        }));
        let equation = "clearance(\"left\" (0009), \"right\" (000a)) ≥ 0.02 m";
        for (answer, state, detail, loud) in [
            (
                violated,
                "Violated",
                Some("a violating pair 0.01 m apart"),
                true,
            ),
            (
                Certified::Answered(ClearanceOutcome::Holds),
                "Holds",
                None,
                false,
            ),
            (Certified::Certifying, tree::CERTIFYING, None, false),
        ] {
            let row = TreeRow {
                id,
                status: RowStatus::Ok,
                ..row(answer)
            };
            let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
                feature_row_drawn(ui, &row, theme)
            });
            let texts = texts(&painted);
            assert_eq!(&texts[1..3], &[equation, state], "{state}");
            assert_eq!(texts.get(3).copied(), detail, "{state}: {texts:?}");
            assert_eq!(
                texts.len(),
                3 + usize::from(detail.is_some()),
                "{state}: {texts:?}"
            );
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
    /// but its measure's, or `comparison` any relation but the one recorded.
    #[test]
    fn an_assertion_over_an_angle_paints_both_numbers_in_its_angle_unit() {
        let fixture = measure_fixture();
        let drawn = painted(|ui| {
            feature_row_drawn_in(
                ui,
                &fixture.row(fixture.angle_holds),
                &Theme::DEFAULT,
                Notation::CANONICAL,
            );
        });
        let comparison = compared(&fixture, fixture.angle_holds, "1.571 rad", "2 rad");
        assert!(
            drawn.contains(&comparison),
            "`{comparison}` among {drawn:?}"
        );
    }

    /// **An `=` assertion paints `=` between its two numbers.** Red if the
    /// row spells the relation from anything but the one recorded.
    #[test]
    fn an_equality_paints_its_relation() {
        let fixture = measure_fixture();
        let drawn = painted(|ui| {
            feature_row_drawn(ui, &fixture.row(fixture.equal_holds), &Theme::DEFAULT);
        });
        assert!(
            drawn.contains(&"0.0125 m = 0.0125 m".to_owned()),
            "`=` among {drawn:?}"
        );
    }

    /// **One change of the working notation re-spells a driven slot, a
    /// measure's row and an assertion's two numbers together**, from
    /// rows built ONCE: the tree rows carry quantities and are spelled
    /// when drawn, so nothing has to be rebuilt for the new notation to
    /// reach them.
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
            label: SlotId::Distance.label(),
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
                feature_row_drawn_in(ui, &measure, &Theme::DEFAULT, notation);
                feature_row_drawn_in(ui, &assertion, &Theme::DEFAULT, notation);
            });
            assert!(
                drawn.iter().any(|text| text == height),
                "the measure reads {height}: {drawn:?}"
            );
            let comparison = compared(&fixture, fixture.holds, height, bound);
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
    /// status, byte for byte**, quietly, and no numbers; its row in the
    /// tree is its state alone.
    ///
    /// Red if the status drops the reason, re-spells it, or draws it
    /// loud, or if the tree draws it too.
    #[test]
    fn an_indeterminate_assertion_paints_the_kernels_reason_under_its_row() {
        use pncad::document::{AssertionVerdict, UnevaluatedReason};

        let fixture = measure_fixture();
        let reason = match verdict_of(&fixture, fixture.indeterminate) {
            AssertionVerdict::Unevaluated {
                reason: reason @ UnevaluatedReason::Indeterminate { .. },
            } => reason.render(pncad::geom_brep::recourse::Reading::AtRest),
            other => panic!("the premise: a margin of 2ε is in the sliver band: {other:?}"),
        };
        let state = state_of(&fixture, fixture.indeterminate);
        let row = fixture.row(fixture.indeterminate);
        assert_eq!(
            painted(|ui| feature_row_drawn(ui, &row, &Theme::DEFAULT)),
            vec![
                format!(
                    "Assertion {}",
                    test_utils::refusal::tag(fixture.indeterminate.0.digest())
                ),
                state.to_owned(),
            ],
        );
        let (painted, voices) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            status_drawn(ui, &row, theme);
        });
        assert_eq!(
            texts(&painted),
            vec![crate::pane::status::STATUS_LEAD, state, reason.as_str()],
        );
        let line = find(&painted, &reason);
        assert_under(find(&painted, state), line);
        assert_eq!(line.ink, Some(voices.weak), "said quietly");
        assert_eq!(find(&painted, state).ink, Some(voices.weak));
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
        let drawn = painted(|ui| feature_row_drawn(ui, &row, &Theme::DEFAULT));
        assert_eq!(
            drawn,
            vec![
                format!(
                    "Assertion {}",
                    test_utils::refusal::tag(fixture.poisoned.0.digest())
                ),
                "POISONED".to_owned(),
                format!(
                    "upstream failure at Measure {} — its status says why",
                    test_utils::refusal::tag(fixture.failed.0.digest())
                )
            ],
        );
    }

    /// **What `feature_row_ui` answers once the text `target` has been
    /// clicked**, on a row the display does or does not hide.
    fn row_clicked(row: &TreeRow, target: &str, hidden: bool) -> super::RowClicks {
        let select = core::cell::Cell::new(None);
        let hide = core::cell::Cell::new(None);
        let followed = core::cell::RefCell::new(None);
        painted_after_clicking(target, |ui| {
            let clicks = feature_row_ui(
                ui,
                row,
                false,
                hidden,
                None,
                &Theme::DEFAULT,
                Notation::DEFAULT,
            );
            select.set(select.get().or(clicks.select));
            hide.set(hide.get().or(clicks.hide));
            if clicks.followed.is_some() {
                *followed.borrow_mut() = clicks.followed;
            }
        });
        super::RowClicks {
            select: select.get(),
            hide: hide.get(),
            hovered: false,
            label: None,
            followed: followed.into_inner(),
        }
    }

    /// An instance row, as `tree::rows` builds one.
    fn instance_row() -> TreeRow {
        TreeRow {
            id: RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
                Some("InstantiatePart"),
            ),
            which: Some(crate::test_support::PART_FILE.to_owned()),
            placements: Vec::new(),
            status: RowStatus::Ok,
            repair_at: None,
            readout: None,
            offers: Vec::new(),
            standing: None,
            constraints: Vec::new(),
        }
    }

    /// **A click on a row's label selects that row's node.**
    ///
    /// Red if the label click stops setting `select`.
    #[test]
    fn clicking_a_rows_label_selects_its_node() {
        let row = instance_row();
        let label = format!(
            "InstantiatePart 000000000004 — {}",
            crate::test_support::PART_FILE
        );
        let clicks = row_clicked(&row, &label, false);
        assert_eq!(clicks.select, Some(row.id));
        assert_eq!(clicks.hide, None, "a label click toggles nothing");
    }

    /// **An instance row's toggle asks for the opposite of what the
    /// display shows**, both ways round, and selects nothing.
    ///
    /// Red if a toggle click sets no `hide`, or sets the state the row
    /// already has.
    #[test]
    fn clicking_an_instance_rows_toggle_flips_whether_it_is_hidden() {
        let row = instance_row();
        for hidden in [false, true] {
            let clicks = row_clicked(&row, "shown", hidden);
            assert_eq!(clicks.hide, Some(!hidden), "drawn hidden: {hidden}");
            assert_eq!(clicks.select, None, "the toggle selects nothing");
        }
    }

    /// **Only an instance row has a toggle.**
    ///
    /// Red if the toggle is drawn on every row.
    #[test]
    fn a_row_that_is_no_instance_draws_no_toggle() {
        let row = TreeRow {
            spoken: spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
                Some("Extrude"),
            ),
            which: None,
            ..instance_row()
        };
        let drawn = painted(|ui| feature_row_drawn(ui, &row, &Theme::DEFAULT));
        assert_eq!(drawn, vec!["Extrude 000000000004".to_owned()], "{drawn:?}");
        let with = painted(|ui| feature_row_drawn(ui, &instance_row(), &Theme::DEFAULT));
        assert!(
            with.iter().any(|text| text == "shown"),
            "the premise: an instance row draws one: {with:?}"
        );
    }

    /// **A node's offers are drawn in its status, and a control's click
    /// answers that offer's operation**; an act with no door here is its
    /// words alone. The tree's row draws the standing's badge and no
    /// offer.
    ///
    /// The rows are assembled here with the fields `tree::rows` and
    /// `DocSession::tree_rows` fill: an instance drawn from the version it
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
        let row = TreeRow {
            offers: vec![Offer::commit(label, accept.clone())],
            standing: Some(Standing::Behind),
            ..instance_row()
        };

        let drawn = painted_text(|ui| {
            status_drawn(ui, &row, &Theme::DEFAULT);
        });
        assert!(drawn.contains(label), "{drawn}");
        assert!(drawn.contains(Standing::ANOTHER_VERSION), "{drawn}");
        let tree_row = painted_text(|ui| feature_row_drawn(ui, &row, &Theme::DEFAULT));
        assert!(!tree_row.contains(label), "{tree_row}");
        assert!(tree_row.contains(Standing::ANOTHER_VERSION), "{tree_row}");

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

        let current = TreeRow {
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

        let words = TreeRow {
            status: RowStatus::Failed {
                message: seam.to_string().into(),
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

    /// **A failure is said in words once, in its node's status, and
    /// the tree's row points** (GUI-DESIGN G4, G6): a failed
    /// placement's row draws its badge and, under it and past the node
    /// column, the link to the node to repair — and none of the
    /// failure's words, the traceback they carry, its site, or its
    /// offers. Its status draws each of those exactly once, and the
    /// same link. Its constraints are none of those lines.
    ///
    /// Red if the tree draws any of the words again, or if the status
    /// drops one or draws one twice.
    #[test]
    fn a_failure_is_said_once_in_its_status_and_the_tree_row_points() {
        use pncad::document::{Coord, TargetAxis};

        let placement = RecipeNodeId::new(0, test_utils::refusal::tagged(7));
        let repair = spoken(
            RecipeNodeId::new(0, test_utils::refusal::tagged(3)),
            Some("Place"),
        );
        let carried = [
            ("bracket.pncad", "node 000000000007 failed: the first level"),
            ("boss.pncad", "node 000000000003 failed: the second level"),
        ];
        let failed = TreeRow {
            status: RowStatus::Failed {
                message: FAILURE.into(),
                carried: carried
                    .map(|(document, line)| CarriedLine {
                        document: document.to_owned(),
                        line: line.into(),
                    })
                    .to_vec(),
                site: vec![tree::SiteSaid {
                    line: SITE.into(),
                    unlit: Some(crate::marks::Unlit::NotDrawn.words()),
                }],
            },
            offers: vec![crate::recourse::Offer::Unoffered(
                crate::recourse::Unoffered::Tolerance,
            )],
            constraints: vec![
                tree::test_constraint_row(placement, 8, 1, None),
                tree::test_constraint_row(placement, 9, 2, Some(Coord::slide(TargetAxis::X))),
            ],
            ..placer_refused_row(Some(repair.clone()))
        };
        let next = instance_row_of(4, "hinge.pncad");
        let painted = landed(|ui| {
            feature_row_drawn(ui, &failed, &Theme::DEFAULT);
            feature_row_drawn(ui, &next, &Theme::DEFAULT);
        });
        let first = |text: &str| {
            painted
                .iter()
                .find(|landed| landed.text.starts_with(text))
                .and_then(|landed| landed.rows.first().copied())
                .unwrap_or_else(|| panic!("{text:?} was not painted"))
        };
        let label = first("Mate 000000000007");
        let next_label = first("InstantiatePart 000000000004");
        assert!(
            (label.left() - next_label.left()).abs() <= SLACK,
            "both node rows stand in one column: {label:?} {next_label:?}"
        );
        let link = tree::link_wording(&repair);
        assert!(
            painted
                .iter()
                .all(|landed| !landed.text.starts_with("constraint ")),
            "no constraint draws a line under the row: {:?}",
            texts(&painted)
        );
        let words = [
            FAILURE,
            carried[0].0,
            carried[0].1,
            carried[1].0,
            carried[1].1,
            SITE,
            crate::marks::Unlit::NotDrawn.words(),
            crate::recourse::Unoffered::Tolerance.words(),
        ];
        for text in words {
            assert!(
                painted.iter().all(|landed| !landed.text.contains(text)),
                "the tree draws none of the failure's words, `{text}` among them: {:?}",
                texts(&painted)
            );
        }
        let said = painted_text(|ui| {
            status_drawn(ui, &failed, &Theme::DEFAULT);
        });
        for text in words.iter().copied().chain([link.as_str()]) {
            assert_eq!(
                said.matches(text).count(),
                1,
                "the status says `{text}` once: {said}"
            );
        }
        let line = first(&link);
        assert!(
            line.left() > label.left() + SLACK,
            "the link is indented past the node column ({line:?} against {label:?})"
        );
        assert!(
            line.top() >= label.bottom() - SLACK && line.bottom() <= next_label.top() + SLACK,
            "the link sits under its own row, above the next row \
             ({line:?}, row {label:?}, next row {next_label:?})"
        );
    }

    /// **No node row is drawn under another**: every node row's label
    /// begins in one column, over a document shaped like the bracket a
    /// person drives — a boss stood on a plate and unioned with it, a
    /// third body stood there and cut from the union, the result placed
    /// in the world.
    ///
    /// A boolean's second operand is a branch, and the row above a
    /// boolean is whatever evaluated just before it: indenting the
    /// boolean draws it as that row's child, which it need not be.
    #[test]
    fn no_node_row_is_drawn_under_another() {
        use crate::test_support::{inserted, len, placed, rectangle, square};
        use pncad::document::{
            Bodies, BodyRead, CancelToken, Doc, EvalOptions, Node, Operand, evaluate, stand,
        };
        use pncad::geom_core::Tol;

        let tol = Tol::witness();
        let extrude = |profile: RecipeNodeId| Node::Extrude {
            profile: profile.into(),
            distance: len(0.01),
        };
        let doc = Doc::empty_derived("no-node-row-under-another", tol);
        let (doc, plate_section) = inserted(&doc, rectangle([0.0, 0.0], 0.06, 0.04), tol);
        let (doc, plate) = inserted(&doc, extrude(plate_section), tol);
        let (doc, boss_section) = inserted(&doc, rectangle([0.01, 0.01], 0.005, 0.03), tol);
        let (doc, boss) = inserted(&doc, extrude(boss_section), tol);
        let body = |id: RecipeNodeId| BodyRead::plain(Operand::from(id));
        // A tool stands in the plate's space, where the boolean reads it.
        let stood_in_the_plate = |doc: &Doc<_>, tool: RecipeNodeId| {
            let space = doc.node_space(plate).expect("the plate is in a space");
            inserted(
                doc,
                Node::place(body(tool), Operand::Var(space), stand().bundle()),
                tol,
            )
        };
        let (doc, boss) = stood_in_the_plate(&doc, boss);
        let (doc, union) = inserted(
            &doc,
            Node::Union {
                members: Bodies::spelled(vec![body(plate), body(boss)]),
            },
            tol,
        );
        let (doc, hole_section) = inserted(&doc, square(0.005), tol);
        let (doc, hole) = inserted(&doc, extrude(hole_section), tol);
        let (doc, hole) = stood_in_the_plate(&doc, hole);
        let (doc, cut) = inserted(
            &doc,
            Node::Subtract {
                from: body(union),
                tool: body(hole).into(),
            },
            tol,
        );
        let (doc, _) = placed(&doc, cut, tol);
        let eval = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        let rows = tree::rows(&doc, Some(&eval), &crate::parts::PartFiles::Unscanned);
        assert_eq!(
            rows.len(),
            11,
            "one row per authored node: {:?}",
            rows.iter().map(|row| row.spoken.kind()).collect::<Vec<_>>()
        );

        let painted = landed(|ui| {
            for row in &rows {
                feature_row_drawn(ui, row, &Theme::DEFAULT);
            }
        });
        let columns: Vec<(String, f32)> = rows
            .iter()
            .map(|row| {
                let lead = tree::headline(&row.spoken, row.which.as_deref()).lead;
                let label = painted
                    .iter()
                    .find(|landed| landed.text.starts_with(&lead))
                    .unwrap_or_else(|| panic!("`{lead}`'s row was painted"));
                (lead, label.rows[0].left())
            })
            .collect();
        let column = columns[0].1;
        for (lead, left) in &columns {
            assert!(
                (left - column).abs() <= SLACK,
                "`{lead}` begins at {left}, not in the node column at {column}: \
                 {columns:?}"
            );
        }
    }
}
