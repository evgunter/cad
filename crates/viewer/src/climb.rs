//! **What a new screw starts at**: the climb and the extent that its
//! section suggests, so that the click that makes one makes a body.
//!
//! A section beside its axis climbs by more than it is tall, or its turns
//! would meet. An outline around its axis says its climb itself, which is
//! how far it rises along the axis, and a climb of another length would
//! not close it: so that is read off the outline, as it is written there
//! where its last point says it.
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

pub(crate) fn mutant(n: &str) -> bool {
    std::env::var("MUT").is_ok_and(|m| m == n)
}

/// A new spring's turns.
const SPRING_TURNS: f64 = 3.0;

/// A new rod's length, in its climbs.
const ROD_CLIMBS: f64 = 10.0;

/// A new twisted bar's climb against its section's longer side.
const BAR_CLIMB: f64 = 5.0;

/// **How a new screw starts**: its climb, and how far it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    /// The climb for each turn, right-handed.
    pub climb: Formula,
    /// Its turns, or its length.
    pub extent: ScrewExtent<Formula>,
}

impl Start {
    /// The start in words, as the hover over a line says it: `3 turns, 2 mm
    /// a turn`.
    #[must_use]
    pub fn said(&self, doc: &Doc<ProfileProgram>) -> String {
        let climb = crate::props::shown_formula(doc, &self.climb);
        match &self.extent {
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
            if x.abs() > y.abs() && !mutant("likely") {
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
        SketchAxis::X => usize::from(mutant("along")),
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
                climb: one_figure_length(
                    if mutant("clear") {
                        1.01
                    } else {
                        CLEAR_OF_ITSELF
                    } * tall,
                    unit,
                    Rounding::Up,
                )?,
                extent: ScrewExtent::Turns(Formula::literal(SPRING_TURNS, Dimension::Scalar)?),
            }))
        }
        ValuePayload::Path(path) => {
            let rise = risen(path.chain.start(), path.chain.end())[at];
            if !sized(rise.abs()) {
                return Ok(None);
            }
            let climb = match written_rise(doc, section, axis, rise) {
                Some(written) => written,
                None => number(if mutant("sign") { rise } else { rise.abs() }, unit)?,
            };
            Ok(Some(Start {
                climb,
                extent: ScrewExtent::Length(one_figure_length(
                    ROD_CLIMBS * rise.abs(),
                    unit,
                    Rounding::Nearest,
                )?),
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
    }))
}

/// `metres` in `unit`, at the twelve figures that a sum of coordinates
/// keeps.
pub(crate) fn number(metres: f64, unit: LengthUnit) -> Result<Formula, DimensionError> {
    let there = unit.def().quotient(metres);
    let figure = if there == 0.0 || !there.is_finite() {
        there
    } else {
        #[allow(clippy::cast_possible_truncation)]
        let power = libm::log10(there.abs()).floor() as i32 - if mutant("digits") { 0 } else { 11 };
        crate::props::round_at(there, power)
    };
    Formula::written_length(WrittenLength::in_unit(figure, unit))
}

/// **The outline's rise as its last point writes it**: the coordinate
/// along `axis` that the last step ends at, where the outline starts at
/// zero, so a screw of a thread's outline climbs by the pitch that the
/// outline reads and follows it. `None` where the two numbers of the
/// outline do not say its rise so.
fn written_rise(
    doc: &Doc<ProfileProgram>,
    path: RecipeNodeId,
    axis: SketchAxis,
    rise: f64,
) -> Option<Formula> {
    let (_, program) = crate::sketch::steps_of(doc, path)?;
    let last = program.ids.first()?.len().checked_sub(1)?;
    let slot = |step: usize, arg| {
        Some(SlotId::Profile {
            loop_: 0,
            step: u32::try_from(step).ok()?,
            arg,
        })
    };
    let (start, ends) = match axis {
        SketchAxis::X => (StepArg::PointX, [StepArg::Target2X, StepArg::TargetX]),
        SketchAxis::Y => (
            StepArg::PointY,
            if mutant("second") {
                [StepArg::TargetY, StepArg::Target2Y]
            } else {
                [StepArg::Target2Y, StepArg::TargetY]
            },
        ),
    };
    let from = slot(0, start)?;
    // Zero, and not by a variable that may come to be another number.
    let zero = crate::sketch::slot_number(doc, path, from) == Some(0.0)
        && (matches!(
            SlotDriver::of(doc, &doc.slot_expansion(path, from)?),
            SlotDriver::Literal
        ) || mutant("zero"));
    let (at, written) = (ends.into_iter()).find_map(|arg| {
        let at = slot(last, arg)?;
        doc.slot_expansion(path, at).map(|written| (at, written))
    })?;
    let value = crate::sketch::slot_number(doc, path, at)?;
    // Equal but for what the chain's own sums round.
    (zero
        && (rise > 0.0 || mutant("down"))
        && ((value - rise).abs() <= 1e-12 * rise.abs() || mutant("equal")))
    .then_some(written)
}
