//! **The form of a nearly round ellipse arc**: an arc of a circle where
//! one stands in for it to within ε, and the ellipse arc everywhere else,
//! in band included (DESIGN `[verdicts.consumers]`, a lane choice). The
//! ellipse arc is exact at every ratio of its semi-axes, so no arc
//! refuses for being nearly round.
//!
//! [`circle_for`] is the one place that chooses. It reads the leg's
//! joints, so it runs once the whole loop is known: a loop holds what its
//! author wrote, and validation chooses the form, after the joints and
//! ahead of the pairs, which see the stored form alone. An open path is
//! not validated, and what sweeps along it asks for its legs in form
//! ([`crate::PlanarChain::legs_in_form`]).

use geom_core::k_stats::decide;
use geom_core::{Arc2, Band, Decide, Ellipse2, Margin, Real, Sign};

use crate::gate::{Escalation, Gate};
use crate::seg::{self, EllipseGeom, Seg, SegKind, ShapeIssue};

/// A leg's joint at one of its ends, as the joint pass decided it on the
/// legs as they were written.
pub(crate) struct LegJoint<'a, T: Real> {
    /// The leg that arrives.
    pub arriving: &'a Seg<T>,
    /// The leg that leaves.
    pub leaving: &'a Seg<T>,
    /// Whether the joint was decided to have no turn, a cusp included. A
    /// corner otherwise.
    pub smooth: bool,
}

impl<T: Real> LegJoint<'_, T> {
    /// The joint's turn, `|sin φ|`.
    fn turn(&self) -> T {
        let arriving = self.arriving.heading_at(self.arriving.b);
        let leaving = self.leaving.heading_at(self.leaving.a);
        arriving.perp_dot(leaving).abs()
    }

    /// The turn over the arm that the joint pass read it at.
    fn margin(&self) -> T {
        let arm = (self.arriving.arm(self.arriving.b)).min(self.leaving.arm(self.leaving.a));
        self.turn() * arm
    }
}

/// The circle's arc that would stand in for `ellipse`: its centre and
/// its sweep, at the mean of its semi-axes. The sweep in the anomaly is
/// within `g/r` of the polar angle, `g` the difference of the semi-axes
/// and `r` their mean, which [`circle_for`] reads at the landing.
fn mean_circle<T: Real>(ellipse: Ellipse2<T>) -> Arc2<T> {
    Arc2 {
        centre: ellipse.centre,
        radius: (ellipse.semi_u + ellipse.semi_v) * T::from_f64(0.5),
        sweep: ellipse.sweep,
    }
}

/// **The leg `leg` as its circle's arc**, classified as a stored arc is.
/// `None` for a leg that is no ellipse arc.
///
/// # Errors
///
/// What an arc between those vertices refuses: one near a full turn
/// ([`ShapeIssue::NearFull`]).
pub(crate) fn as_circle<T: Decide>(
    leg: &Seg<T>,
    band: Band,
) -> Result<Option<Seg<T>>, ShapeIssue<T>> {
    let SegKind::Ellipse(EllipseGeom {
        ellipse, full_turn, ..
    }) = &leg.kind
    else {
        return Ok(None);
    };
    let arc = mean_circle(*ellipse);
    let round = if *full_turn {
        seg::full_turn(leg.a, arc, band, |_| Ok(()))
    } else {
        seg::build_constructed_seg(leg.a, leg.b, crate::Segment::Arc(arc), band)
    };
    round.map(Some)
}

/// **The circle's arc that stands in for the ellipse arc `leg`**, whose
/// `joints` are the ones at its two ends (none on a full turn): `None`
/// where none does, and `leg` is stored as it is.
///
/// **One stands in where one length is within ε** (`Gate::EllipseRound`),
/// the greatest of
///
/// - each vertex's distance off the circle, and the arc's landing's from
///   its end, so that the arc is a sound one between the stored vertices;
/// - `2g + t`, `g` the difference of the semi-axes and `t` the greatest
///   turn at a smooth joint. The circle's tangent stands within `g` of
///   the ellipse's over the radius, so where each of two legs reads this
///   within ε, the joint between them turns by no more than ε whichever
///   of them is an arc. `t` is over the leg's radius and not the shorter
///   leg's arm, because a swept wall's wedge is read there and a joint
///   stored smooth has to read smooth on it. The locus itself moves by
///   `g/2`.
///
/// **A corner stays one** (`Gate::EllipseRoundCorner`): its margin less
/// what the change of form can take off it is still past the band.
///
/// An arc that no profile holds, one too near a full turn, stands in for
/// nothing.
///
/// # Errors
///
/// The escalation where that is undecided: the general form is stored,
/// unless the caller is held to a recorded circle.
pub(crate) fn circle_for<T: Decide>(
    leg: &Seg<T>,
    joints: &[LegJoint<'_, T>],
    band: Band,
) -> Result<Option<Seg<T>>, Escalation> {
    let SegKind::Ellipse(EllipseGeom { ellipse, .. }) = &leg.kind else {
        return Ok(None);
    };
    let arc = mean_circle(*ellipse);
    let apart = (ellipse.semi_u - ellipse.semi_v).abs();
    let turn = (joints.iter().filter(|j| j.smooth))
        .map(|j| j.turn() * ellipse.semi_max())
        .fold(T::zero(), T::max);
    let off = (arc.off_carrier(leg.a).abs())
        .max(arc.off_carrier(leg.b).abs())
        .max(arc.landing(leg.a).distance(leg.b))
        .max(apart + apart + turn);
    if decide(Gate::EllipseRound, Margin::of(off), band)? != Sign::Zero {
        return Ok(None);
    }
    // Each of the corner's two legs can take `g` off its margin by its
    // tangent, and half that by its arm.
    let taken = apart * T::from_f64(3.0);
    for corner in joints.iter().filter(|j| !j.smooth) {
        let left = Margin::of(corner.margin() - taken);
        // question-mark: not-a-search — every corner has to stay one, and
        // an undecided one keeps the ellipse arc as a lost one does.
        if decide(Gate::EllipseRoundCorner, left, band)? != Sign::Positive {
            return Ok(None);
        }
    }
    match as_circle(leg, band) {
        Ok(Some(round)) if matches!(round.kind, SegKind::Arc(_)) => Ok(Some(round)),
        Err(ShapeIssue::Escalated(source)) => Err(source),
        Ok(_) | Err(_) => Ok(None),
    }
}
