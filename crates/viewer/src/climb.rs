//! **What a new screw starts at**: the climb and the extent that its
//! section suggests, so that the click that makes one makes a body.
//!
//! A section beside its axis climbs by more than it is tall, or its turns
//! would meet. An outline around its axis says its climb itself, which is
//! how far it rises along the axis, and a climb of another length would
//! not close it: so that is read off the outline's two ends, as they are
//! written.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    Dimension, DimensionError, Doc, Formula, NodeValue, ProfileProgram, RecipeNodeId, ScrewExtent,
    SketchAxis, SlotId, StepArg, ValuePayload,
};
use pncad::geom_core::Point2;
use pncad::quantity::{LengthUnit, WrittenLength};

use crate::props::{Rounding, SlotDriver, one_figure_length};

/// A new spring's climb against its wire's height along the axis.
const CLEAR_OF_ITSELF: f64 = 1.5;

/// A new spring's turns.
const SPRING_TURNS: f64 = 3.0;

/// A new rod's length, in its climbs.
const ROD_CLIMBS: f64 = 10.0;

/// A new twisted bar's climb against its section's longer side.
const BAR_CLIMB: f64 = 5.0;

/// What a start says of a climb that is a number.
pub(crate) const NOT_FOLLOWED: &str = "a number that will not follow the outline";

/// What it says more where that is for want of a last point written by its
/// coordinates.
pub(crate) const NOT_WRITTEN: &str = ", whose last step is not written by where it ends";

/// What a rod's start says of the one thing that is asked only of the built
/// screw, and that no other climb would mend: an outline fixes its own.
pub(crate) const MAY_MEET: &str =
    "an outline that meets itself or its next turn fails once it is made";

/// **How a new screw's climb stands to its outline.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follows {
    /// It reads what the outline's ends read, or is no outline's.
    Yes,
    /// It is a number, as both ends of its outline are.
    Number,
    /// It is a number, since its outline does not write where it ends.
    Unwritten,
}

/// **How a new screw starts**: its climb, and how far it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    /// The climb for each turn, right-handed.
    pub climb: Formula,
    /// Its turns, or its length.
    pub extent: ScrewExtent<Formula>,
    /// Whether an edit of the outline leaves the climb behind.
    pub follows: Follows,
}

impl Start {
    /// The start in words, as the hover over a line says it: `3 turns, 2 mm
    /// a turn`.
    #[must_use]
    pub fn said(&self, doc: &Doc<ProfileProgram>) -> String {
        let climb = crate::props::shown_formula(doc, &self.climb);
        let said = match &self.extent {
            ScrewExtent::Turns(turns) => {
                let turns = crate::props::shown_formula(doc, turns);
                let turns = turns.strip_suffix(".0").unwrap_or(&turns);
                let noun = if turns == "1" { "turn" } else { "turns" };
                format!("{turns} {noun}, {climb} a turn")
            }
            ScrewExtent::Length(length) => {
                format!(
                    "{} long, {climb} a turn",
                    crate::props::shown_formula(doc, length)
                )
            }
        };
        let said = match self.follows {
            Follows::Yes => said,
            Follows::Number => format!("{said}, {NOT_FOLLOWED}"),
            Follows::Unwritten => format!("{said}, {NOT_FOLLOWED}{NOT_WRITTEN}"),
        };
        match self.extent {
            ScrewExtent::Turns(_) => said,
            ScrewExtent::Length(_) => format!("{said}; {MAY_MEET}"),
        }
    }
}

/// **The axis that `value`'s section is most likely to climb along**: the
/// one that an outline rises more along, and y for a profile.
#[must_use]
pub fn likely_axis(value: &NodeValue<f64>) -> SketchAxis {
    match &value.payload {
        ValuePayload::Path(path) => {
            let [x, y] = risen(path.chain.start(), path.chain.end());
            if x.abs() > y.abs() {
                SketchAxis::X
            } else {
                SketchAxis::Y
            }
        }
        _ => SketchAxis::Y,
    }
}

/// How far an outline from `start` to `end` rises along x and along y.
fn risen(start: Point2<f64>, end: Point2<f64>) -> [f64; 2] {
    [end.x - start.x, end.y - start.y]
}

/// Which of a pair of coordinates runs along `axis`.
fn along(axis: SketchAxis) -> usize {
    match axis {
        SketchAxis::X => 0,
        SketchAxis::Y => 1,
    }
}

/// **The start of a screw of the section `section`**, whose value is
/// `value`, about a line along `axis`. `None` for a value that is no
/// section's, or one with no size.
///
/// # Errors
///
/// A number that is not finite in `unit`.
pub fn start(
    (doc, section): (&Doc<ProfileProgram>, RecipeNodeId),
    value: &NodeValue<f64>,
    axis: SketchAxis,
    unit: LengthUnit,
) -> Result<Option<Start>, DimensionError> {
    let sized = |size: f64| size.is_finite() && size > 0.0;
    let at = along(axis);
    match &value.payload {
        ValuePayload::Profile(profile) => {
            let tall = crate::sketch::extent(&profile.validated).map(|[lo, hi]| hi[at] - lo[at]);
            let Some(tall) = tall.filter(|&tall| sized(tall)) else {
                return Ok(None);
            };
            Ok(Some(Start {
                climb: one_figure_length(CLEAR_OF_ITSELF * tall, unit, Rounding::Up)?,
                extent: ScrewExtent::Turns(Formula::literal(SPRING_TURNS, Dimension::Scalar)?),
                follows: Follows::Yes,
            }))
        }
        ValuePayload::Path(path) => {
            let rise = risen(path.chain.start(), path.chain.end())[at];
            if !sized(rise.abs()) {
                return Ok(None);
            }
            let (climb, follows) = match written_rise(doc, section, axis, rise)? {
                Rise::Formula(written) => (written, Follows::Yes),
                Rise::Number => (number(rise.abs(), unit)?, Follows::Number),
                Rise::Unwritten => (number(rise.abs(), unit)?, Follows::Unwritten),
            };
            Ok(Some(Start {
                climb,
                extent: ScrewExtent::Length(one_figure_length(
                    ROD_CLIMBS * rise.abs(),
                    unit,
                    Rounding::Nearest,
                )?),
                follows,
            }))
        }
        _ => Ok(None),
    }
}

/// **The start of a bar that twists**: a profile across its axis, whose
/// height along the axis is nothing, so its climb is set by its width.
///
/// # Errors
///
/// A number that is not finite in `unit`.
pub fn twist(value: &NodeValue<f64>, unit: LengthUnit) -> Result<Option<Start>, DimensionError> {
    let ValuePayload::Profile(profile) = &value.payload else {
        return Ok(None);
    };
    let side = crate::sketch::extent(&profile.validated).and_then(crate::sketch::longer_side);
    let Some(side) = side else {
        return Ok(None);
    };
    Ok(Some(Start {
        climb: one_figure_length(BAR_CLIMB * side, unit, Rounding::Up)?,
        extent: ScrewExtent::Turns(Formula::literal(1.0, Dimension::Scalar)?),
        follows: Follows::Yes,
    }))
}

/// **Why a screw of the section whose value is `value`, kept at `climb`
/// metres a turn, does not suit a line along `axis`**, in words; `None`
/// where it does, or may. A section as tall along the line as the climb may
/// run into its next turn, and an outline closes at its own rise alone,
/// within `room`.
#[must_use]
pub fn unsuited(
    (doc, section): (&Doc<ProfileProgram>, RecipeNodeId),
    value: &NodeValue<f64>,
    axis: SketchAxis,
    (climb, room): (f64, f64),
    unit: LengthUnit,
) -> Option<String> {
    let at = along(axis);
    let name = crate::nodes::name_of(doc, section);
    let length = |metres: f64| {
        let written = number(metres, unit).ok()?;
        Some(crate::props::shown_formula(doc, &written))
    };
    let kept = length(climb.abs())?;
    match &value.payload {
        ValuePayload::Profile(profile) => {
            let [lo, hi] = crate::sketch::extent(&profile.validated)?;
            let tall = hi[at] - lo[at];
            (climb.abs() <= tall).then_some(())?;
            Some(format!(
                "its climb of {kept} is too short for it, since {name} is {} along it, and turns \
                 that meet are refused: give it a longer climb first",
                length(tall)?
            ))
        }
        ValuePayload::Path(path) => {
            let rise = risen(path.chain.start(), path.chain.end())[at].abs();
            ((climb.abs() - rise).abs() > room).then_some(())?;
            Some(format!(
                "its climb of {kept} is not how far {name} rises along it, {}, so one turn would \
                 not close onto the next",
                length(rise)?
            ))
        }
        _ => None,
    }
}

/// `metres` in `unit`, at the twelve figures that a sum of coordinates
/// keeps.
pub(crate) fn number(metres: f64, unit: LengthUnit) -> Result<Formula, DimensionError> {
    let there = unit.def().quotient(metres);
    let figure = if there == 0.0 || !there.is_finite() {
        there
    } else {
        #[allow(clippy::cast_possible_truncation)]
        let power = libm::log10(there.abs()).floor() as i32 - 11;
        crate::props::round_at(there, power)
    };
    Formula::written_length(WrittenLength::in_unit(figure, unit))
}

/// How an outline writes its rise.
pub(crate) enum Rise {
    /// By a formula: one of its ends, or both, reads one.
    Formula(Formula),
    /// By the numbers of its two ends.
    Number,
    /// Not by its ends, one of which is no pair of coordinates.
    Unwritten,
}

/// **The outline's rise along `axis` as it is written**: where its last
/// step ends less where it starts, the larger first, so a screw of a
/// thread's outline climbs by the pitch that the outline reads and follows
/// it. `rise` is the value it has.
///
/// # Errors
///
/// The difference of two formulas that nests too deep.
pub(crate) fn written_rise(
    doc: &Doc<ProfileProgram>,
    path: RecipeNodeId,
    axis: SketchAxis,
    rise: f64,
) -> Result<Rise, DimensionError> {
    let Some([(start, from), (end, to)]) = written_ends(doc, path, axis) else {
        return Ok(Rise::Unwritten);
    };
    // Equal but for what the chain's own sums round.
    let room = 1e-12 * from.abs().max(to.abs());
    if (to - from - rise).abs() > room {
        return Ok(Rise::Unwritten);
    }
    let number = |formula: &Formula| matches!(SlotDriver::of(doc, formula), SlotDriver::Literal);
    if number(&start) && number(&end) {
        return Ok(Rise::Number);
    }
    let (high, low, zero) = if rise > 0.0 {
        (end, start, from == 0.0)
    } else {
        (start, end, to == 0.0)
    };
    // A zero that is read from a variable may come to be another number.
    if zero && number(&low) {
        return Ok(Rise::Formula(high));
    }
    less(high, low).map(Rise::Formula)
}

/// The two ends of the outline along `axis`, each as it is written and with
/// its value; `None` where one is not written as a coordinate.
fn written_ends(
    doc: &Doc<ProfileProgram>,
    path: RecipeNodeId,
    axis: SketchAxis,
) -> Option<[(Formula, f64); 2]> {
    let (_, program) = crate::sketch::steps_of(doc, path)?;
    let last = program.ids.first()?.len().checked_sub(1)?;
    let at = |step: usize, arg| {
        let slot = SlotId::Profile {
            loop_: 0,
            step: u32::try_from(step).ok()?,
            arg,
        };
        Some((
            doc.slot_expansion(path, slot)?,
            crate::sketch::slot_number(doc, path, slot)?,
        ))
    };
    let (start, ends) = match axis {
        SketchAxis::X => (StepArg::PointX, [StepArg::Target2X, StepArg::TargetX]),
        SketchAxis::Y => (StepArg::PointY, [StepArg::Target2Y, StepArg::TargetY]),
    };
    Some([
        at(0, start)?,
        ends.into_iter().find_map(|arg| at(last, arg))?,
    ])
}

/// `high - low`, or what is left of `high` where it is `low` and a term
/// more.
fn less(high: Formula, low: Formula) -> Result<Formula, DimensionError> {
    if let (Some(a), Some(b)) = (high.child(0), high.child(1))
        && Formula::add(a.clone(), b.clone()).is_ok_and(|sum| sum.bit_eq(&high))
    {
        if a.bit_eq(&low) {
            return Ok(b.clone());
        }
        if b.bit_eq(&low) {
            return Ok(a.clone());
        }
    }
    Formula::sub(high, low)
}
