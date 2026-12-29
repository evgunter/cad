//! **The loft tool, drawn**: its panel, with the match row and the struts
//! an author picks, a row at each end for the point the loft may end at,
//! the sections and struts in the picture, and the match row of a loft
//! there is.
//!
//! The match is drafted by [`crate::loftmatch`] and judged by trying the
//! loft ([`crate::session::DocSession::loft_tried`]); this draws the two
//! and turns a press or a click into the draft's next state.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::{LoftPoint, Node, RecipeNodeId};
use pncad::geom_core::Point3;
use pncad::select::CapEnd;

use super::create::{ClickWork, Picked, formed, picks_line_ui, profile_extent, radio_row};
use super::viewport::{PickLines, push_points};
use crate::app::ViewerBehavior;
use crate::combine::LoftTool;
use crate::display::DisplayView;
use crate::drafts::CommitFault;
use crate::frame::{self, Tone};
use crate::input::{self, ViewportSize};
use crate::loftmatch::{self, Blames, MatchChoice, MatchDraft, Refused, Tried, Unstated};
use crate::marks::LegLane;
use crate::nodes::{Settled, Waits};
use crate::session::SessionOp;
use crate::tools::ToolKind;

/// What the loft panel says of its picks.
const LOFT_PICKS: &str = "pick two or more profiles, in the recipe graph or by their outlines, in the \
     order the skin runs through them: each later one stands a step further up the first one's z. \
     Only the first may be drawn on a face; the later ones are free profiles. One profile lofts \
     to a point";

/// The name the match row opens with.
pub(crate) const MATCH_ROW: &str = "match";

/// The button on a loft's match row that opens the loft tool on it.
pub(crate) const EDIT_MATCH: &str = "Edit match and ends…";

/// What the loft tool's commit says while it is open on a loft there is.
pub(crate) const COMMIT_MATCH: &str = "Commit match and ends";

/// The two ends of a loft, by the names their rows open with.
const ENDS: [(CapEnd, &str); 2] = [(CapEnd::Start, "start"), (CapEnd::End, "end")];

/// What an end of a loft can be, by its button on that end's row.
pub(crate) const END_CHOICES: [(bool, &str); 2] = [(false, "Outline"), (true, "Point")];

/// What an end's button does.
fn end_does(point: bool) -> &'static str {
    if point {
        "end the loft at a point past the outline there, which every wall comes to: a pyramid from \
         a polygon, a cone from a circle. It stands over the middle of the outline, and its three \
         slides are rows of the loft"
    } else {
        "end the loft at the outline there, closed by a flat cap"
    }
}

/// The button that takes a strut off the list.
pub(crate) const REMOVE_STRUT: &str = "remove";

/// What the row says where no choice stands.
pub(crate) const CHOOSE: &str = "choose how the sections match";

/// How far a corner's mark reaches from it, in pixels.
const CORNER_PX: f64 = 6.0;

/// **How the loft tool stands this frame**: what its panel, its commit and
/// the picture each read, worked out once by [`ViewerBehavior::loft_draft`].
struct Draft {
    tool: LoftTool,
    /// What trying it matched in order said; `None` where it holds too few
    /// sections to try.
    in_order: Option<Settled<Option<Tried>>>,
    /// What trying it wrapped said, asked where nobody chose and in order
    /// does not build.
    wrap: Option<Settled<Option<Tried>>>,
    /// Whether nobody chose, so that the choice shown, if one is, is
    /// filled in.
    unchosen: bool,
    /// The choice shown.
    stands: Option<MatchChoice>,
    /// The op of the match shown.
    op: Result<SessionOp, CommitFault>,
    /// What trying that said, where the match is whole.
    tried: Option<Settled<Option<Tried>>>,
}

impl Draft {
    /// Why the match shown does not build, where it is known not to.
    fn refused(&self) -> Option<&Refused> {
        // With nothing chosen, the account is of the choice that would
        // have stood first, once the other is known not to stand either.
        let of = match self.stands {
            Some(_) => &self.tried,
            None if (self.wrap.as_ref()).is_some_and(|wrap| wrap.answer.is_none()) => &None,
            None => &self.in_order,
        };
        of.as_ref()?.answer.as_ref()?.refused.as_ref()
    }

    /// **The op, or why the commit is withheld**: it writes only what the
    /// row shows, once trying that is known not to blame the match, nor
    /// what no value of the loft answers ([`Blames`]).
    fn work(self) -> Result<SessionOp, CommitFault> {
        let refused = self.refused();
        let withheld = refused.and_then(Refused::withheld);
        // Where nothing is chosen, a choice answers what the match is
        // blamed for, and what no loft of these sections gets past is said.
        let chosen = self.stands.is_some();
        if !chosen && refused.is_some_and(|refused| refused.blames() == Blames::Another) {
            return Err(CommitFault::Unmatched(
                withheld.unwrap_or(CHOOSE).to_owned(),
            ));
        }
        let waits =
            |tried: &Option<Settled<Option<Tried>>>| tried.as_ref().and_then(|tried| tried.waits);
        // A choice filled in, or left empty, on an answer that is not in
        // yet or is the last document's, waits for it too.
        let filling = (self.unchosen)
            .then(|| waits(&self.in_order).or_else(|| waits(&self.wrap)))
            .flatten();
        if let Some(waits) = filling.or_else(|| waits(&self.tried)) {
            return Err(waits.into());
        }
        let op = self.op?;
        match withheld {
            Some(why) => Err(CommitFault::Unmatched(why.to_owned())),
            None => Ok(op),
        }
    }
}

impl ViewerBehavior<'_> {
    /// **The open loft tool as it stands**, its match tried; `None` with no
    /// loft tool open.
    fn loft_draft(&self) -> Option<Draft> {
        let tool = self.tools.loft()?.clone();
        let op = |matching| -> Result<SessionOp, CommitFault> {
            let (first, then) = tool.sections()?;
            // Each in the last run that has it: a section worked out again
            // leaves the loft that was tried as it is, and its answer with
            // it. None is tried or committed before the run has them all
            // ([`crate::session::DocSession::loft_tried`]).
            let extent = |node| profile_extent(self.session.picked_in(node)?.value(node)?);
            let longest = core::iter::once(first)
                .chain(then.iter().copied())
                .filter_map(extent)
                .filter_map(crate::sketch::longer_side)
                .reduce(f64::max);
            // The outline beside an end, and the middle of its box, or its
            // origin where it draws nothing.
            let middle = |end| {
                let beside = match end {
                    CapEnd::Start => first,
                    CapEnd::End => then.last().copied().unwrap_or(first),
                };
                extent(beside).map_or([0.0; 2], |[lo, hi]| {
                    [0, 1].map(|axis| f64::midpoint(lo[axis], hi[axis]))
                })
            };
            if let Some(node) = tool.loft() {
                let doc = self.session.committed_doc();
                let planes = editor_core::eval::loft_section_planes(doc, node);
                let stood = |end| -> Result<LoftPoint<pncad::document::Formula>, CommitFault> {
                    let planes = planes.iter().flatten();
                    let plane = match end {
                        CapEnd::Start => planes.clone().next(),
                        CapEnd::End => planes.last(),
                    };
                    // A loft whose sections stand nowhere says so itself.
                    let nowhere = pncad::geom_core::RigidMotion::axes_xy(Point3::origin());
                    let plane = plane.unwrap_or(&nowhere);
                    let to = (middle(end), longest);
                    Ok(crate::combine::loft_point(
                        end,
                        plane,
                        to.0,
                        to.1,
                        *self.notation,
                    )?)
                };
                let points = tool.points(stood)?;
                return Ok(SessionOp::SetLoft {
                    node,
                    points,
                    matching,
                });
            }
            let points = ENDS.map(|(end, _)| tool.ends_at_point(end).then(|| middle(end)));
            let notation = *self.notation;
            let op = crate::combine::loft_op(first, &then, longest, points, matching, notation)?;
            Ok(op)
        };
        let trying = |matching| Some(self.session.loft_tried(&op(matching).ok()?));
        let builds = |tried: &Option<Settled<Option<Tried>>>| {
            let tried = tried.as_ref()?.answer.as_ref()?;
            Some(tried.refused.is_none())
        };
        let in_order = trying(pncad::document::LoftMatch::InOrder);
        let unchosen = tool.matching().stands(None).is_none();
        let wrap = (unchosen && builds(&in_order) == Some(false))
            .then(|| trying(pncad::document::LoftMatch::Wrap))
            .flatten();
        let filled = [
            (&in_order, MatchChoice::InOrder),
            (&wrap, MatchChoice::Wrap),
        ];
        let filled = (filled.into_iter())
            .find_map(|(tried, choice)| (builds(tried) == Some(true)).then_some(choice));
        let stands = tool.matching().stands(filled);
        let op = tool.sections().map_err(CommitFault::from).and_then(|_| {
            let matching = (stands.ok_or(Unstated::Choice))
                .and_then(|stands| tool.matching().stated(Some(stands)))
                .map_err(|wants| CommitFault::Unmatched(self.wants_said(&tool, wants)))?;
            op(matching)
        });
        let tried = op.as_ref().ok().map(|op| self.session.loft_tried(op));
        Some(Draft {
            tool,
            in_order,
            wrap,
            unchosen,
            stands,
            op,
            tried,
        })
    }

    /// What `wants` asks the person for.
    fn wants_said(&self, tool: &LoftTool, wants: Unstated) -> String {
        match wants {
            Unstated::Choice => CHOOSE.to_owned(),
            Unstated::Struts => "pick a point on each section for the first strut".to_owned(),
            Unstated::End { strut, section } => format!(
                "pick where {} meets {}",
                strut_name(strut),
                self.section_name(tool, section)
            ),
        }
    }

    /// Section `section` of `tool` by its profile's name, and by its place
    /// too where one profile is two sections.
    fn section_name(&self, tool: &LoftTool, section: usize) -> String {
        let picks = tool.picks();
        let Some(&profile) = picks.get(section) else {
            return format!("section {}", section + 1);
        };
        let name = crate::nodes::name_of(self.session.committed_doc(), profile);
        if picks.iter().filter(|&&pick| pick == profile).count() > 1 {
            format!("section {} ({name})", section + 1)
        } else {
            name
        }
    }

    /// **The loft tool's panel**: the sections held in skin order
    /// ([`LoftTool`]), how they match, and the one committed edit, withheld
    /// while they are fewer than a loft needs or the match shown is not one. The
    /// commit writes each later section's station as one slide along the
    /// first's `z`, a step further than the one before
    /// ([`crate::combine::loft_op`]); its numbers are slot rows of the loft
    /// from there, and so are the three slides of a point it ends at
    /// ([`crate::combine::loft_point`]). Open on a loft there is, it writes
    /// the match and the ends alone. One section has nothing to match, so it
    /// shows no match row.
    pub(crate) fn loft_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Some(draft) = self.loft_draft() else {
            return;
        };
        let tool = &draft.tool;
        let of =
            (tool.loft()).map(|loft| crate::nodes::name_of(self.session.committed_doc(), loft));
        let prompt = match &of {
            Some(loft) => ToolKind::Loft.says(&format_args!(
                "how the sections of {loft} match, and what it ends at"
            )),
            None => ToolKind::Loft.says(&LOFT_PICKS),
        };
        crate::widgets::message(ui, prompt);
        picks_line_ui(
            ui,
            ("line", 0),
            &tool.line(frame::landed_speaker(self.session.landed_pair())),
            self.session.doc(),
            &self.theme,
            self.ops,
        );
        let held = tool.picks().len();
        if held > 0 {
            self.ends_ui(ui, tool);
        }
        if held > 1 {
            self.matching_ui(ui, &draft);
        } else if tool.sections().is_ok() {
            self.refused_ui(ui, &draft);
        }
        let (commit, held) = match of {
            Some(_) => (COMMIT_MATCH.to_owned(), None),
            None => (
                ToolKind::Loft.commit(),
                Some((tool.picks().len(), Picked::Sections)),
            ),
        };
        let work: Result<ClickWork<'_>, _> = draft.work().and_then(|op| match of {
            Some(_) => formed(Ok::<_, CommitFault>(op)),
            None => self.judged(Ok::<_, CommitFault>(op)),
        });
        if self.tool_commit_row_as(ui, ToolKind::Loft, commit, held, work) {
            self.tools.clear_picks();
        }
    }

    /// **A row at each end of the loft**: the outline there, or a point.
    fn ends_ui(&mut self, ui: &mut egui::Ui, tool: &LoftTool) {
        for (end, name) in ENDS {
            let has = tool.ends_at_point(end);
            let mut point = has;
            radio_row(ui, name, &mut point, END_CHOICES, end_does);
            if point != has
                && let Some(tool) = self.tools.loft_mut()
            {
                tool.end_at_point(end, point);
            }
        }
    }

    /// **The match row and what stands under it**: the choice, the struts
    /// of `Match points`, and why the match shown does not build.
    fn matching_ui(&mut self, ui: &mut egui::Ui, draft: &Draft) {
        let mut chosen = draft.stands;
        radio_row(
            ui,
            MATCH_ROW,
            &mut chosen,
            MatchChoice::ALL.map(|(choice, label)| (Some(choice), label)),
            |choice| choice.map_or("", MatchChoice::does),
        );
        if chosen != draft.stands
            && let (Some(choice), Some(tool)) = (chosen, self.tools.loft_mut())
        {
            tool.matching_mut().choose(choice);
        }
        if draft.stands == Some(MatchChoice::Points) {
            self.struts_ui(ui, draft);
        }
        self.refused_ui(ui, draft);
    }

    /// Why the loft shown does not build.
    fn refused_ui(&mut self, ui: &mut egui::Ui, draft: &Draft) {
        let doc = self.session.committed_doc();
        let refused = draft.refused();
        let followed = super::hold::block(ui, "loft match refused", |ui| {
            let refused = refused?;
            let tone = if refused.withheld().is_some() && draft.stands.is_some() {
                Tone::Actionable
            } else {
                Tone::Advisory
            };
            let mut followed = None;
            for said in refused.said(*self.notation) {
                let link = crate::widgets::sentence(ui, &said, doc, Some((&self.theme, tone)));
                followed = followed.or(link);
            }
            if draft.stands.is_some() && refused.blames() == Blames::Values {
                crate::widgets::message_toned(
                    ui,
                    "the sections match, and the body they make is refused: change the match here, \
                     or commit the loft and change its values in its rows",
                    &self.theme,
                    Tone::Advisory,
                );
            }
            followed
        });
        self.ops.extend(followed.map(SessionOp::Follow));
    }

    /// **What the picture waits for before it has the sections of `draft`**:
    /// the result of one of them, or the first answer to where the loft
    /// stands them.
    fn unstood(&self, draft: &Draft) -> Option<Waits> {
        let in_order = draft.in_order.as_ref()?;
        let owed = (draft.tool.picks().into_iter()).find_map(|node| self.session.waits_for(node));
        owed.or(in_order.waits.filter(|_| in_order.answer.is_none()))
    }

    /// **Why no point can be picked in the picture**, where the sections
    /// are not in it ([`crate::sketch::loft_sections`]): they are waited for
    /// ([`Self::unstood`]), the picture shows the first, which they all
    /// stand on, nowhere, or one of them has no plane or no value, whose
    /// account the trial gives.
    fn no_clicks(&self, draft: &Draft) -> Option<String> {
        if let Some(waits) = self.unstood(draft) {
            return Some(format!(
                "there is no point to click yet: {}",
                waits.said(self.session.committed_doc())
            ));
        }
        let (doc, evaluation) = self.session.landed_pair()?;
        let tried = draft.in_order.as_ref()?.answer.as_ref()?;
        let picks = draft.tool.picks();
        let &first = picks.first()?;
        if crate::sketch::first_shown(doc, evaluation, first).is_none() {
            return Some(format!(
                "the picture shows {} nowhere, and the loft stands on it, so there is no point \
                 to click: match in order, or start at a section the picture shows",
                crate::nodes::name_of(doc, first)
            ));
        }
        let undrawn =
            tried.planes.is_empty() || picks.iter().any(|&pick| evaluation.value(pick).is_none());
        undrawn.then(|| {
            "there is no point to click, since the sections cannot be drawn where the loft would \
             stand them: the reason is below"
                .to_owned()
        })
    }

    /// **The struts of `Match points`**: what to click next, then a row a
    /// strut, whose name picks one of its points again and whose `remove`
    /// takes it off the list.
    fn struts_ui(&mut self, ui: &mut egui::Ui, draft: &Draft) {
        let tool = &draft.tool;
        let doc = self.session.committed_doc();
        let matching = tool.matching();
        let next = match matching.open() {
            _ if let Some(why) = self.no_clicks(draft) => why,
            None => "click a point on each section where the loft stands it: a corner, or part \
                     way along a side. A strut runs through them"
                .to_owned(),
            Some(open) => match matching.struts()[open].wants() {
                Some(section) => self.wants_said(
                    tool,
                    Unstated::End {
                        strut: open,
                        section,
                    },
                ),
                None => format!(
                    "click where a point of {} goes instead, on any section",
                    strut_name(open)
                ),
            },
        };
        super::hold::block(ui, "loft match next", |ui| {
            crate::widgets::message(ui, next)
        });
        let picks = tool.picks();
        // What the profiles of this document draw, as far as its run has got:
        // of one that it still owes no piece is said to be gone.
        let evaluation = self.session.run_so_far().and(self.session.evaluation());
        let (mut pressed, mut removed) = (None, None);
        for (at, strut) in matching.struts().iter().enumerate() {
            let ends = (strut.ends().iter().zip(&picks))
                .map(|(end, &profile)| match end {
                    Some(end) => loftmatch::end_said(doc, evaluation, end, profile),
                    None => "no point yet".to_owned(),
                })
                .collect::<Vec<_>>()
                .join(" to ");
            crate::widgets::row(ui, |ui| {
                let open = matching.open() == Some(at);
                if (ui.selectable_label(open, strut_name(at)))
                    .on_hover_text("move one of its points: press, then click the point")
                    .clicked()
                {
                    pressed = Some(at);
                }
                if ui.small_button(REMOVE_STRUT).clicked() {
                    removed = Some(at);
                }
                // Last, since the ends of three sections take a line of
                // their own.
                crate::widgets::message(ui, ends);
            });
        }
        if let Some(tool) = self.tools.loft_mut() {
            if let Some(at) = pressed {
                tool.matching_mut().press(at);
            }
            if let Some(at) = removed {
                tool.matching_mut().remove(at);
            }
        }
    }

    /// **A loft's match, as a row above its values**: the match in words,
    /// and the door that edits it in the picture. Nothing for a node that
    /// is no loft.
    pub(super) fn match_row_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) {
        let doc = self.session.committed_doc();
        let Some(Node::Loft {
            matching,
            then,
            points,
            ..
        }) = doc.node(node)
        else {
            return;
        };
        let said = match matching {
            pncad::document::LoftMatch::InOrder => "in order".to_owned(),
            pncad::document::LoftMatch::Wrap => "wrap".to_owned(),
            pncad::document::LoftMatch::Struts(struts) => {
                let s = if struts.len() == 1 { "" } else { "s" };
                format!("{} strut{s}", struts.len())
            }
        };
        let ends: Vec<_> = (ENDS.into_iter())
            .filter(|&(end, _)| points.at(end).is_some())
            .map(|(_, name)| name)
            .collect();
        // One section has nothing to match.
        let matched = (!then.is_empty()).then(|| format!("{MATCH_ROW}: {said}"));
        let ends = (!ends.is_empty()).then(|| format!("a point at its {}", ends.join(" and its ")));
        let said = [matched, ends].into_iter().flatten().collect::<Vec<_>>();
        let mut edit = false;
        crate::widgets::row(ui, |ui| {
            ui.label(said.join("; "));
            edit = (ui.small_button(EDIT_MATCH))
                .on_hover_text(
                    "choose which points of its sections join, in the picture, and whether it ends \
                     at an outline or a point",
                )
                .clicked();
        });
        if edit && let Some(tool) = LoftTool::of(doc, node) {
            self.tools.open_loft(tool);
        }
    }

    /// **The sections of the loft being matched, where it will stand them,
    /// and its struts**, drawn; and, while points are picked, the one under
    /// the pointer and the click that takes it. While the sections are
    /// waited for ([`Self::unstood`]) there is none, and a click is still
    /// this tool's. `None` with no loft tool open, and where its sections
    /// cannot be stood.
    pub(super) fn loft_pick(
        &mut self,
        actions: &[input::PickAction],
        cursor: Option<[f64; 2]>,
        viewport: ViewportSize,
        display: &DisplayView,
    ) -> Option<PickLines> {
        let draft = self.loft_draft()?;
        let takes_clicks = draft.stands == Some(MatchChoice::Points);
        if let Some(waits) = self.unstood(&draft).filter(|_| takes_clicks) {
            let clicked = |action: &input::PickAction| match action {
                input::PickAction::Select(_) => true,
                input::PickAction::Hover(_) | input::PickAction::ClearHover => false,
            };
            if actions.iter().any(clicked) {
                let waits = waits.said(self.session.committed_doc());
                let why = format!("nothing picked: {waits}");
                (self.notices).push(frame::tool_news(&ToolKind::Loft.refuses(&why)));
            }
            return Some(PickLines {
                takes_clicks,
                ..PickLines::default()
            });
        }
        let tried = draft.in_order.as_ref()?.answer.as_ref()?;
        let (planes, points) = (&tried.planes, tried.ends);
        let (doc, evaluation) = self.session.landed_pair()?;
        let picks = draft.tool.picks();
        let chord = self.delta.get();
        let sections =
            crate::sketch::loft_sections(doc, evaluation, &picks, planes, display, chord)?;
        let matching = draft.tool.matching();
        let under = |at| {
            loftmatch::under(
                &sections,
                |section| matching.wanting(section),
                self.camera,
                viewport,
                at,
            )
        };
        let hovered = cursor.filter(|_| takes_clicks).and_then(under);
        let clicked = actions.iter().find_map(|action| match action {
            input::PickAction::Select(at) if takes_clicks => Some(under(*at)),
            input::PickAction::Select(_)
            | input::PickAction::Hover(_)
            | input::PickAction::ClearHover => None,
        });

        let into = crate::sketch::loft_carry(doc, evaluation, *picks.first()?, display)?;
        let points = points.map(|at| at.map(&into));
        let mut lanes = Lanes::default();
        for side in sections.iter().flatten() {
            push_points(&mut lanes.outlines, &side.points);
        }
        match draft.stands {
            Some(MatchChoice::Points) => {
                self.points_drawn(doc, (&sections, points), matching, viewport, &mut lanes);
            }
            Some(MatchChoice::InOrder) => {
                for strut in loftmatch::in_order(&sections).unwrap_or_default() {
                    push_points(&mut lanes.struts, &loftmatch::to_ends(strut, points));
                }
            }
            // Where the kernel put them, which nothing here works out.
            Some(MatchChoice::Wrap) => {
                let tried = draft.tried.as_ref().and_then(|tried| tried.answer.as_ref());
                for strut in tried.iter().flat_map(|tried| &tried.struts) {
                    let strut: Vec<_> = strut.iter().map(|&at| into(at)).collect();
                    push_points(&mut lanes.struts, &strut);
                }
            }
            None => {}
        }
        for at in points.into_iter().flatten() {
            self.corner(&mut lanes.struts, at, viewport);
        }
        let said = hovered.as_ref().map(|point| {
            let corner = loftmatch::place(doc, &sections[point.section], &point.end);
            if let Some(at) = corner {
                self.corner(&mut lanes.lit, at, viewport);
            }
            format!(
                "{} of {}",
                loftmatch::end_said(doc, Some(evaluation), &point.end, picks[point.section]),
                self.section_name(&draft.tool, point.section)
            )
        });
        if let Some(point) = clicked {
            match (point, self.tools.loft_mut()) {
                (Some(point), Some(tool)) => {
                    let count = tool.picks().len();
                    tool.matching_mut().point(point.section, point.end, count);
                }
                _ => self.notices.push(frame::tool_news(&ToolKind::Loft.refuses(
                    &"nothing picked: click a corner or a side of a section where the loft \
                      stands it",
                ))),
            }
        }
        Some(PickLines {
            offered: lanes.corners.into_segments(),
            refused: lanes.outlines.into_segments(),
            held: lanes.struts.into_segments(),
            lit: lanes.lit.into_segments(),
            said,
            takes_clicks,
        })
    }

    /// The struts of `matching` drawn on `sections` and on to the `points` the
    /// loft ends at, the open one lit, and
    /// a mark on each corner that no strut reaches.
    fn points_drawn(
        &self,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
        (sections, points): (&[Vec<loftmatch::Side>], [Option<Point3<f64>>; 2]),
        matching: &MatchDraft,
        viewport: ViewportSize,
        lanes: &mut Lanes,
    ) {
        for (at, strut) in matching.struts().iter().enumerate() {
            let picked: Vec<Point3<f64>> = (strut.ends().iter().zip(sections))
                .filter_map(|(end, section)| loftmatch::place(doc, section, end.as_ref()?))
                .collect();
            let lane = if matching.open() == Some(at) {
                &mut lanes.lit
            } else {
                &mut lanes.struts
            };
            // A whole strut runs on to a point that the loft ends at.
            let run = match strut.wants() {
                None => loftmatch::to_ends(picked.clone(), points),
                Some(_) => picked.clone(),
            };
            if run.len() > 1 {
                push_points(lane, &run);
            }
            for point in picked {
                self.corner(lane, point, viewport);
            }
        }
        for (k, section) in sections.iter().enumerate() {
            for side in section {
                let reached = |strut: &loftmatch::DraftStrut| {
                    matches!(
                        strut.ends().get(k),
                        Some(Some(pncad::document::LoftStrutEnd::Vertex { piece }))
                            if Some(piece) == side.vertex.as_ref()
                    )
                };
                if !matching.struts().iter().any(reached)
                    && let Some(&at) = side.points.first()
                {
                    self.corner(&mut lanes.corners, at, viewport);
                }
            }
        }
    }

    /// A diamond about `at`, facing the camera and [`CORNER_PX`] on screen.
    fn corner(&self, lane: &mut LegLane, at: Point3<f64>, viewport: ViewportSize) {
        let Some(reach) = crate::screen::view_of(self.camera, viewport)
            .ok()
            .and_then(|view| view.screen_metres_at(at, CORNER_PX))
        else {
            return;
        };
        let (right, up) = (self.camera.right() * reach, self.camera.up() * reach);
        push_points(
            lane,
            &[at + right, at + up, at - right, at - up, at + right],
        );
    }
}

/// The lanes the loft tool draws.
#[derive(Default)]
struct Lanes {
    outlines: LegLane,
    struts: LegLane,
    lit: LegLane,
    corners: LegLane,
}

/// Strut `at` as its row and the kernel's refusals name it.
fn strut_name(at: usize) -> String {
    format!("strut {}", pncad::geom_core::ordinal(at))
}
