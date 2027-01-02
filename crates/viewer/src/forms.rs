//! **The authoring vocabularies the panels offer**, and how a panel
//! field is written.
//!
//! A VOCABULARY module (`crates/viewer/README.md`, Module boundaries):
//! values, their wording, and pure functions over them. Each enum here
//! MIRRORS a kernel or sketch enum, kept separate from it because what
//! a form offers is a product decision and what the kernel accepts is
//! not. Nothing here names `DocSession`, `ViewerApp` or `egui`.
//!
//! **What is hand-maintained here is the mirror, not the membership.**
//! The enums declared here declare themselves and their `ALL` in one
//! declaration through the crate's `vocabulary!` macro
//! (`crates/viewer/src/vocab.rs`), so no list on this page can fall
//! behind the enum beside it. A vocabulary the KERNEL owns is not
//! mirrored at all: the boolean operations, the path verbs, the arc
//! modes and the target forms are drawn from the kernel's own `ALL`
//! and only the words of the first are written here, at an exhaustive
//! match (the profile's are the kernel's too, `profile::Verb::phrase`
//! and its siblings, which its own refusals say). What
//! no compiler holds is a DELIBERATELY PARTIAL list, which claims no
//! completeness and so cannot be held to it (`partial_mirror!`,
//! `crates/viewer/src/vocab.rs`, holds such a list to the weaker thing
//! that IS true of it; `crate::placement::MATE_KINDS` is held that way,
//! beside the tool that reads it). (Code spans rather than links:
//! everything on this page is `pub(crate)`, so an intra-doc link from a
//! public module page does not resolve.)
//!
//! [`FieldWriting`] is the same kind of decision one level down: the
//! unit a field is written in and how many of it one pixel of drag is
//! worth.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::Dimension;
use pncad::profile::{ArcMode, ArcSide, ArcSweep, CoordinateAxis, ReadAs, TargetKind};
use pncad::quantity::UnitDef;

use crate::props;
use crate::vocab::vocabulary;

vocabulary! {
    /// The pattern form's rule choice — the two PARAMETRIC rules. An
    /// enum rather than an index into a label list, because a consumer
    /// can match an enum and name every rule, and cannot do that with an
    /// index. `Explicit` is absent because a list of absolute frames is
    /// not a form's job.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum PatternLayoutChoice {
        /// Stepped along a direction.
        Linear = "linear",
        /// Stepped around an axis given by a point and a direction.
        Circular = "circular",
    }

    /// Every rule with its radio label, in form order.
    pub(crate) const ALL;
}

impl PatternLayoutChoice {
    /// **What the rule does and what a person would use it for**, in one
    /// sentence: its hover in the form's row.
    pub(crate) fn meaning(self) -> &'static str {
        match self {
            Self::Linear => "Copies in a row, evenly spaced: for a line of holes or ribs.",
            Self::Circular => {
                "Copies turned about an axis, at even angles: for the bolt holes of a flange \
                 or the teeth of a gear."
            }
        }
    }
}

pub(crate) use crate::combine::boolean_op_label;

vocabulary! {
    /// The profile editor's add-loop choices: the templates a loop
    /// starts as (`crate::drafts::template_steps`) — one complete-loop
    /// step, a circle, an ellipse or a rectangle, or a chain of verbs to edit.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum ShapeKind {
        /// A circle.
        Circle = "circle",
        /// A whole ellipse. *Not yet:* beside another loop it draws and
        /// the profile refuses it, naming the pair
        /// (`work/ovoid/profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader.md`).
        Ellipse = "ellipse",
        /// A centred rectangle.
        Rectangle = "rectangle",
        /// A chain of authoring verbs — the whole PATHS vocabulary.
        Path = "path",
    }

    /// Every template with its label, in the add-loop row's order.
    pub(crate) const ALL;
}

/// What a mode's choice says on hover: what the arc is given by.
pub(crate) fn arc_mode_meaning(mode: ArcMode) -> &'static str {
    match mode {
        ArcMode::Radius => {
            "By its radius and which way it bends, along the path's direction where they meet."
        }
        ArcMode::Bulge => {
            "By where it ends and how far it stands off the straight line there: 1 is a half \
             circle bending left, -1 one bending right."
        }
        ArcMode::Via => "By where it ends and a point it passes through.",
        ArcMode::Center => "By its centre, where it ends and which way round it goes.",
        ArcMode::Sweep => {
            "By its radius, which way it bends and the angle it turns through: where it ends \
             follows."
        }
        ArcMode::ArcLen => {
            "By its radius, which way it bends and its length along the curve: where it ends \
             follows."
        }
        ArcMode::End => {
            "By where it ends alone: it leaves along the path's direction, and how it bends \
             follows."
        }
    }
}

/// **A mode's choice on hover**: what it means ([`arc_mode_meaning`]), and
/// in a path, for an arc given by its end alone, what an edit of an earlier
/// leg does to it: a path's other steps go along with that leg, and this
/// end is a point of its own.
pub(crate) fn arc_mode_hover(mode: ArcMode, read: ReadAs) -> String {
    let meaning = arc_mode_meaning(mode);
    match (mode, read) {
        (ArcMode::End, ReadAs::Path) => format!("{meaning}\n{END_STAYS}"),
        _ => meaning.to_owned(),
    }
}

/// See [`arc_mode_hover`].
const END_STAYS: &str = "Its end stays where it is when an earlier leg moves, so its bend \
     changes. \"Add bend\" makes one that keeps its radius and its turn.";

/// What a target's choice says on hover: where the step ends.
pub(crate) fn target_kind_meaning(kind: TargetKind) -> &'static str {
    match kind {
        TargetKind::Point => "Ends at a point, given by its x and y.",
        TargetKind::Start => "Ends where the loop starts, which closes it.",
        TargetKind::StartArriving => {
            "Ends where the loop starts and runs on smoothly into its first step: no corner there."
        }
    }
}

/// The word a side picker shows for the way an arc of `side` bends.
pub(crate) fn side_label(side: ArcSide) -> &'static str {
    match side {
        ArcSide::Left => "bends left",
        ArcSide::Right => "bends right",
    }
}

/// The word a winding picker shows.
pub(crate) fn winding_label(winding: ArcSweep) -> &'static str {
    match winding {
        ArcSweep::Ccw => "counterclockwise",
        ArcSweep::Cw => "clockwise",
    }
}

/// The words a leg's coordinate picker shows.
pub(crate) fn axis_label(axis: CoordinateAxis) -> &'static str {
    match axis {
        CoordinateAxis::X => "until x",
        CoordinateAxis::Y => "until y",
    }
}

/// The fewest subdivisions the `circle_split` count field offers —
/// the kernel's own floor (`profile::Step::CircleSplit`'s `n`, which
/// refuses below two at replay).
pub(crate) const MIN_CIRCLE_SPLIT: usize = 2;

/// The most subdivisions the `circle_split` count field offers.
///
/// A product cap and not the kernel's: the kernel takes any count, but
/// the form's preview replays the loop every frame, and replaying it
/// builds one vertex per subdivision. A thousand vertices is far past
/// any subdivision a seam is aligned with and still cheap to redraw.
///
/// **It binds AUTHORING only.** A committed profile can hold a larger
/// count (the document admits any), and the same field shows it when
/// the editor is opened on that profile: the field is drawn with
/// `clamp_existing_to_range(false)`, so the cap limits what a drag or
/// a typed number can make and never rewrites a count it was handed.
pub(crate) const MAX_CIRCLE_SPLIT: usize = 1024;

/// **How ONE FIELD is written**: the unit it shows and authors in, and
/// what an arrow key moves it by ([`props::arrow_tick`]), in that unit.
///
/// The two are one value because they are one decision. A tick is a
/// number of whatever the field says, so a tick chosen without the unit
/// is half a millimetre applied to a field showing metres — the same
/// gesture made a thousand times coarser by a change of notation.
///
/// The panel fields build one off the row they are drawn for; a
/// creation form's draft has no row behind it, so the form builds one
/// off the dimension it already knows and the working notation
/// (`crate::widgets::named_field`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldWriting {
    /// The unit the field shows and authors in — [`props::rendering_unit`]'s
    /// answer, so a computed slot and a written literal agree. `None`
    /// is the field that names no notation at all (a count).
    pub unit: Option<UnitDef>,
    /// One arrow key's tick, IN [`Self::unit`] — 0.5 for a millimetre
    /// field, 0.0005 for the same field written in metres.
    pub tick: f64,
    /// What the field holds: a drag from zero is scaled to it
    /// ([`props::Scrub`]).
    pub dimension: Dimension,
}

impl FieldWriting {
    /// How a field of `dimension` whose value remembers `stored` is
    /// written. `stored` is the row's own `unit` — the fact the
    /// document carries, before [`props::rendering_unit`] reads a value
    /// that remembers nothing in the working `notation`.
    pub fn of(dimension: Dimension, stored: Option<UnitDef>, notation: props::Notation) -> Self {
        let unit = props::rendering_unit(dimension, stored, notation);
        Self {
            unit,
            tick: props::shown_in(unit, props::arrow_tick(Some(dimension))),
            dimension,
        }
    }

    /// A length's field in millimetres.
    #[cfg(test)]
    pub(crate) fn millimetres() -> Self {
        let mm = props::Notation::CANONICAL.with(pncad::quantity::MM.def());
        Self::of(Dimension::Length, None, mm)
    }

    /// One canonical value as this field SHOWS it.
    pub fn shown(self, canonical: f64) -> f64 {
        props::shown_in(self.unit, canonical)
    }

    /// One number read out of this field — dragged or typed — back in
    /// canonical terms. [`Self::shown`]'s inverse, and the door every
    /// value crossing out of a panel field goes through, because what
    /// crosses `props` is canonical.
    pub fn authored(self, shown: f64) -> f64 {
        props::authored_in(self.unit, shown)
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use pncad::geom_core::{Point2, Tol};
    use pncad::profile::{ArcData, ArcMode, ArcSide, ArcSweep, ReadAs, Step, Target};

    use super::{arc_mode_hover, arc_mode_meaning, side_label, winding_label};

    /// **A path's arc given by its end alone says that the end stays**, and
    /// names the button that makes a bend which goes along. No other mode
    /// says it, and in a profile none does.
    #[test]
    fn an_arc_given_by_its_end_says_in_a_path_that_the_end_stays() {
        for &mode in ArcMode::ALL {
            let hover = |read| arc_mode_hover(mode, read);
            assert_eq!(hover(ReadAs::Loops), arc_mode_meaning(mode));
            let path = hover(ReadAs::Path);
            let says = path.contains("stays where it is") && path.contains("\"Add bend\"");
            assert_eq!(says, mode == ArcMode::End, "{mode:?}: {path}");
        }
    }

    /// Which way the path turns that leaves the origin by `heading`, runs
    /// along `arc` and closes straight: over zero where it turns left.
    fn turned(heading: Option<f64>, arc: ArcData<f64>) -> f64 {
        let start = [Step::Start(Point2::origin())];
        let steps = (start.into_iter())
            .chain(heading.map(Step::Angle))
            .chain([Step::ArcTo(arc), Step::LineTo(Target::Start)])
            .collect();
        let plane = crate::sketch::profile_plane();
        let drawn = crate::sketch::preview(plane, &[steps], Tol::witness(), 1.0e-5)
            .expect("the path draws");
        let points = &drawn.loops[0].as_ref().expect("drawn").points;
        let next = points.iter().cycle().skip(1);
        (points.iter().zip(next))
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum()
    }

    /// **An arc's words are the way that it turns**, by its side, its
    /// winding and the sign of its bulge. Red where any pair is swapped.
    #[test]
    fn an_arcs_words_are_the_way_it_turns() {
        for side in [ArcSide::Left, ArcSide::Right] {
            let angle = core::f64::consts::FRAC_PI_2;
            let left = turned(
                Some(0.0),
                ArcData::Sweep {
                    r: 0.01,
                    side,
                    angle,
                },
            ) > 0.0;
            let word = if left { "bends left" } else { "bends right" };
            assert_eq!(side_label(side), word);
        }
        let target = Target::Point(Point2::new(0.02, 0.0));
        for winding in [ArcSweep::Ccw, ArcSweep::Cw] {
            let c = Point2::new(0.01, 0.0);
            let left = turned(None, ArcData::Center { c, winding, target }) > 0.0;
            let word = if left {
                "counterclockwise"
            } else {
                "clockwise"
            };
            assert_eq!(winding_label(winding), word);
        }
        let meaning = arc_mode_meaning(ArcMode::Bulge);
        for (b, says) in [
            (1.0, "1 is a half circle bending "),
            (-1.0, "-1 one bending "),
        ] {
            let left = turned(None, ArcData::Bulge { target, b }) > 0.0;
            let way = if left { "left" } else { "right" };
            assert!(meaning.contains(&format!("{says}{way}")), "{b}: {meaning}");
        }
    }
}
