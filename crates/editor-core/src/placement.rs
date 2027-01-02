//! **A placement's motion as an author writes it**: a turn about an
//! axis and then a translation, made a [`RigidMotion`] here. No door
//! takes a placement as twelve numbers: a scale, a shear and a mirror
//! cannot be written (a mirror is a construction,
//! [`crate::Node::Mirror`]).

use geom_core::predicate::Band;
use geom_core::{Angle, Point3, RigidMotion, RigidMotionError, Turns, UnitVec3, Vec3};

use crate::eval::{NodeErrorKind, NodeRefusal};

/// **A placement axis with no definite direction** — what
/// [`rotate_then_translate`] says of its axis, and the only thing
/// [`crate::EditError::PlacementAxis`] can be built from.
///
/// It is a type rather than a bare [`NodeErrorKind`] so that the
/// conversion into the authoring vocabulary is narrow: a blanket
/// `From<NodeErrorKind>` would let ANY node refusal reach a user
/// wearing the axis's words, which is the shape a refusal naming its
/// cause exists to avoid.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisRefusal(NodeRefusal);

impl AxisRefusal {
    /// The direction door's refusal, as the evaluation layer typed it.
    #[must_use]
    pub fn kind(&self) -> &NodeErrorKind {
        self.0.kind()
    }

    /// The refusal, in the shape the document layer's error enums
    /// carry an evaluation refusal.
    #[must_use]
    pub fn carried(&self) -> NodeRefusal {
        self.0.clone()
    }
}

impl crate::Say for AxisRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        self.0.say(f, by)
    }
}

/// Its sentence, each node said by tag.
impl core::fmt::Display for AxisRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// The role word a PLACEMENT frame's rotation axis is normalized
/// under, beside a pattern's direction and an axis pose's. One
/// spelling, so the refusal a user reads names the vector they
/// authored rather than the frame it was going to build.
pub(crate) const PLACEMENT_AXIS_ROLE: &str = "placement rotation axis";

/// **Why a turn and a translation make no placement**
/// ([`rotate_then_translate`]).
#[derive(Debug, Clone, PartialEq)]
pub enum PlacementRefusal {
    /// The rotation axis has no definite direction.
    Axis(AxisRefusal),
    /// The angle or the translation is not a finite number.
    Motion(RigidMotionError),
}

impl core::fmt::Display for PlacementRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Axis(axis) => axis.fmt(f),
            Self::Motion(motion) => motion.fmt(f),
        }
    }
}

impl core::error::Error for PlacementRefusal {}

/// **The rotation by `angle` radians (right-hand rule) about the axis
/// through the origin with direction `axis`, then the translation by
/// `v`** (D9's composition order).
///
/// The axis is decided here, through the evaluation layer's own
/// direction door ([`crate::eval::unit_direction`]) under
/// [`PLACEMENT_AXIS_ROLE`], so a caller reads which vector of theirs was
/// refused.
///
/// # Errors
///
/// [`PlacementRefusal::Axis`], carrying the direction door's refusal
/// unaltered; [`PlacementRefusal::Motion`] for an angle or a translation
/// that is not a finite number.
pub fn rotate_then_translate(
    axis: [f64; 3],
    angle: f64,
    v: [f64; 3],
    band: Band,
) -> Result<RigidMotion<f64>, PlacementRefusal> {
    RigidMotion::rotation_then_translation(axis_of(axis, band)?, angle, Vec3::from_array(v))
        .map_err(PlacementRefusal::Motion)
}

/// **[`rotate_then_translate`] by `turns` of a turn**: the rotation's
/// sine and cosine read from the fraction ([`Turns`]), so a whole number
/// of quarter turns about a coordinate axis has columns of `0` and `±1`
/// exactly, where the rounded radian's carry `6.1e-17`.
///
/// # Errors
///
/// As [`rotate_then_translate`]'s.
#[allow(clippy::cast_precision_loss)]
pub fn rotate_by_turns_then_translate(
    axis: [f64; 3],
    turns: Turns,
    v: [f64; 3],
    band: Band,
) -> Result<RigidMotion<f64>, PlacementRefusal> {
    // The value the fraction stands for; the rotation reads the
    // fraction itself.
    // period: angle — an angle by construction at f64, where Period::angle() would read the
    // same τ
    let radians = core::f64::consts::TAU * (turns.num() as f64) / (turns.den() as f64);
    RigidMotion::rotation_by(axis_of(axis, band)?, Angle::of_turns(radians, turns))
        .and_then(|turn| turn.standing_at(Point3::from_array(v)))
        .map_err(PlacementRefusal::Motion)
}

/// The rotation axis a placement is written with, decided at `band`.
fn axis_of(axis: [f64; 3], band: Band) -> Result<UnitVec3<f64>, PlacementRefusal> {
    crate::eval::unit_direction(Vec3::from_array(axis), PLACEMENT_AXIS_ROLE, band)
        .map_err(|e| PlacementRefusal::Axis(AxisRefusal(NodeRefusal::from(e))))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::*;

    /// A turn about an axis and then a translation, by its angle and by
    /// its fraction of a turn: the origin lands on `v`, the fraction's
    /// quarter turn has columns of `0` and `±1` alone, and an angle or a
    /// translation that is no number refuses as that, where an axis of no
    /// length refuses as the axis.
    #[test]
    fn a_turn_then_a_translation_is_a_motion_or_says_which_part_is_not() {
        let band = Band::linear(geom_core::Tol::witness()).expect("the run's band");
        let z = [0.0, 0.0, 2.0];
        let v = [1.0, -2.0, 3.0];
        let quarter = Turns::new(1, 4).expect("a quarter turn");
        let exact = rotate_by_turns_then_translate(z, quarter, v, band).expect("a motion");
        assert_eq!(
            exact.linear().to_cols_array(),
            [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]
        );
        assert_eq!(exact.origin().to_array(), v);
        let rounded =
            rotate_then_translate(z, core::f64::consts::FRAC_PI_2, v, band).expect("a motion");
        assert_eq!(rounded.origin().to_array(), v);
        for (a, b) in rounded
            .linear()
            .to_cols_array()
            .iter()
            .flatten()
            .zip(exact.linear().to_cols_array().iter().flatten())
        {
            assert!((a - b).abs() <= f64::EPSILON, "{a} {b}");
        }
        for refused in [
            rotate_then_translate(z, f64::NAN, v, band),
            rotate_then_translate(z, 1.0, [0.0, f64::INFINITY, 0.0], band),
            rotate_by_turns_then_translate(z, quarter, [f64::NAN, 0.0, 0.0], band),
        ] {
            assert!(
                matches!(
                    refused,
                    Err(PlacementRefusal::Motion(RigidMotionError::NonFinite(_)))
                ),
                "{refused:?}"
            );
        }
        assert!(matches!(
            rotate_then_translate([0.0; 3], 1.0, v, band),
            Err(PlacementRefusal::Axis(_))
        ));
    }
}
