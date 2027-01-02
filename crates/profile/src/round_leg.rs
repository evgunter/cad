//! **The form of a nearly round ellipse arc**: an arc of a circle where
//! one stands in for it to within ε, and the ellipse arc everywhere else,
//! in band included (DESIGN `[verdicts.consumers]`, a lane choice). The
//! ellipse arc is exact at every ratio of its semi-axes, so what a leg
//! cannot have as a circle's arc it has as itself.
//!
//! **The arc stands in where everything read off the leg afterwards stays
//! within ε of the drawing**, and not the leg's own points alone. The
//! change of form turns the leg's tangent at its ends, by up to the
//! semi-axes' difference over the radius, and a reader takes that turn
//! over a lever of its own. [`circle_for`] says which readers it answers
//! for in a loop, and [`crate::PlanarChain::legs_in_form`] what it adds
//! for a path.
//!
//! [`circle_for`] is the one place that chooses. It reads the leg's
//! joints, so it runs once the whole loop is known: a loop holds what its
//! author wrote, and validation chooses the form, after the joints and
//! ahead of the pairs, which see the stored form alone. An open path is
//! not validated, and what sweeps along it asks for its legs in form.

use geom_core::k_stats::{decide, decide_reported};
use geom_core::scalar_map::{resting_on, slope_resting_on};
use geom_core::{Arc2, Band, Decide, Ellipse2, Margin, Point2, Real, Sign};

use crate::gate::{Escalation, Gate};
use crate::seg::{self, EllipseGeom, Landed, Seg, SegKind, ShapeIssue};

/// How a leg meets the one beside it, as the joint pass decided it on the
/// legs as they were written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Meets {
    /// With a definite turn.
    Corner,
    /// With none, running on.
    Smooth,
    /// With none, and turning back.
    Cusp,
}

/// A leg's joint at one of its ends, on the legs as they were written.
pub(crate) struct LegJoint<'a, T: Real> {
    /// The leg on the joint's other side.
    other: &'a Seg<T>,
    /// Whether the joint is where the leg asked about starts.
    at_start: bool,
    /// How the two meet.
    meets: Meets,
}

/// **The joints at the ends of leg `k` of `n`**, for a loop or, not
/// `closed`, an open chain, whose two ends join nothing. Joint `j` is where
/// leg `j` starts, `meets(j)` says how, and `leg(j)` is leg `j` as it was
/// written. `None` where a leg beside this one cannot be read.
pub(crate) fn joints_of<'a, T: Real>(
    k: usize,
    n: usize,
    closed: bool,
    leg: impl Fn(usize) -> Option<&'a Seg<T>>,
    meets: impl Fn(usize) -> Meets,
) -> Option<Vec<LegJoint<'a, T>>> {
    let start = (closed || k > 0).then(|| (k + n - 1) % n);
    let end = (closed || k + 1 < n).then(|| (k + 1) % n);
    let start = start.map(|other| (other, true, k));
    let end = end.map(|other| (other, false, other));
    (start.into_iter().chain(end))
        .map(|(other, at_start, joint)| {
            Some(LegJoint {
                other: leg(other)?,
                at_start,
                meets: meets(joint),
            })
        })
        .collect()
}

impl<T: Real> LegJoint<'_, T> {
    /// Where `leg` ends here, and where the other leg does. The two are
    /// one vertex.
    fn ends(&self, leg: &Seg<T>) -> [Point2<T>; 2] {
        if self.at_start {
            [leg.a, self.other.b]
        } else {
            [leg.b, self.other.a]
        }
    }

    /// The turn between `leg` and `other` here, `|sin φ|`.
    fn turn(&self, leg: &Seg<T>, other: &Seg<T>) -> T {
        let [here, there] = self.ends(leg);
        leg.heading_at(here).perp_dot(other.heading_at(there)).abs()
    }

    /// The turn as the legs were written, over the arm that the joint
    /// pass read it at.
    fn margin(&self, leg: &Seg<T>) -> T {
        let [here, there] = self.ends(leg);
        self.turn(leg, self.other) * leg.arm(here).min(self.other.arm(there))
    }

    /// How differently `leg` and `other` bend here, `|κ₁ − κ₂|`, each
    /// against one normal: a cusp's second leg runs back.
    fn bend(&self, leg: &Seg<T>, other: &Seg<T>) -> T {
        let [here, there] = self.ends(leg);
        let (one, two) = (bend_at(leg, here), bend_at(other, there));
        match self.meets {
            Meets::Cusp => (one + two).abs(),
            Meets::Smooth | Meets::Corner => (one - two).abs(),
        }
    }
}

/// `leg`'s curvature at its end `p`, positive to the left of its travel.
fn bend_at<T: Real>(leg: &Seg<T>, p: Point2<T>) -> T {
    match &leg.kind {
        SegKind::Line => T::zero(),
        SegKind::Arc(g) => g.turn.sign::<T>() / leg.heading_basis(p),
        SegKind::Ellipse(g) => g.turn.sign::<T>() / leg.heading_basis(p),
    }
}

/// How far `p` stands off the circle of `leg`, an arc.
fn off_circle<T: Real>(leg: &Seg<T>, p: Point2<T>) -> T {
    match &leg.kind {
        SegKind::Arc(g) => g.arc.off_carrier(p).abs(),
        SegKind::Line | SegKind::Ellipse(_) => T::zero(),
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

/// **`ellipse`'s circle, where the two are one to within ε**
/// (`Gate::EllipseRound`): `2g` reads Zero, `g` the difference of the
/// semi-axes. The circle's tangent stands within `g` of the ellipse's over
/// the radius all along the leg and its locus within `g/2`, so two legs
/// that both change form part by no more than ε there. `None` where they
/// are definitely two.
///
/// The arc's numbers carry that Zero, for a proof
/// ([`Decide::resting_on`]) and for a slope ([`Decide::slope_resting_on`]):
/// it is a circle's only while the two semi-axes are one. Along a parameter
/// that parts them the ellipse stretches one way alone, which no circle
/// does, so the circle's slopes are unknown there. The leg's vertices are the
/// drawing's, and keep their own.
fn nearly_round<T: Decide>(
    ellipse: Ellipse2<T>,
    band: Band,
) -> Result<Option<Arc2<T>>, Escalation> {
    let apart = ellipse.semi_u - ellipse.semi_v;
    let twice = Margin::of((apart + apart).abs());
    let read = decide_reported(Gate::EllipseRound, twice, band)?;
    Ok((read.sign == Sign::Zero)
        .then(|| slope_resting_on(&resting_on(&mean_circle(ellipse), read.margin), apart)))
}

/// **`leg` with the circle's arc `arc` in its ellipse arc's place**,
/// classified as a stored arc is.
///
/// # Errors
///
/// What an arc between those vertices refuses. One near a full turn
/// ([`ShapeIssue::NearFull`]) is a leg that an ellipse arc's own checks
/// pass: they read the gap to a full turn as a length, and a circle's arc
/// also needs its square over the radius to be definite.
fn as_circle<T: Decide>(leg: &Seg<T>, arc: Arc2<T>, band: Band) -> Result<Seg<T>, ShapeIssue<T>> {
    if matches!(&leg.kind, SegKind::Ellipse(g) if g.full_turn) {
        seg::full_turn(leg.a, arc, band, |_| Ok(()))
    } else {
        seg::build_constructed_seg(leg.a, leg.b, crate::Segment::Arc(arc), band)
    }
}

/// **A circle's arc that stands in for an ellipse arc** ([`circle_for`]), with what that
/// reading showed of its ends.
#[derive(Clone, Copy)]
pub(crate) struct Round<T: Real> {
    /// The arc.
    pub(crate) arc: Arc2<T>,
    landed: Option<Landed>,
}

impl<T: Decide> Round<T> {
    /// The same arc run the other way. Both of its ends were read, so it lands on its
    /// start as near as it did on its end.
    pub(crate) fn reversed(self) -> Self {
        let sweep = -self.arc.sweep;
        Self {
            arc: Arc2 { sweep, ..self.arc },
            ..self
        }
    }

    /// `leg` with this arc in its ellipse arc's place ([`as_circle`]).
    ///
    /// # Errors
    ///
    /// As [`as_circle`].
    pub(crate) fn stand_in(self, leg: &Seg<T>, band: Band) -> Result<Seg<T>, ShapeIssue<T>> {
        let seg = as_circle(leg, self.arc, band)?;
        Ok(match seg.kind {
            SegKind::Arc(ref g) if !matches!(g.span, seg::ArcSpan::FullTurn) => Seg {
                landed: self.landed,
                ..seg
            },
            _ => seg,
        })
    }
}

/// **The turn at a smooth `joint` once `round` stands in for its leg**, in
/// metres over the longest lever that one of the readers below takes it
/// at. The other leg is read in both of its forms where it may change its
/// own, so the two legs of a joint answer alike and in either order.
///
/// - *Over the leg's radius*: the wedge at the edge that a wall swept from
///   the joint shares with the next, whose arm is no longer than either
///   wall's radius.
/// - *Over `1/|κ₁ − κ₂|`*, `r₁r₂/|r₁ − r₂|` for two arcs that bend one way:
///   how far along the legs a turn moves the point where their carriers
///   touch. The contact of the two legs at the vertex
///   (`Gate::ContactAtSharedVertex`) stands that far off it, and so does
///   the locus that an edge between their walls certifies against
///   (`geom_brep`'s `CertifyRead::TangentNormalParallel`), extruded or
///   revolved. It is the radius itself beside a line, and has no bound
///   beside an arc of nearly the leg's own.
/// - *Two arcs of one circle* (`Gate::CarrierCirclesIdentity`) have no such
///   point: they are one carrier continuing, and one wall.
///
/// **How far the vertex stands off the circle is added to it.** Each of
/// those readers goes from the vertex, or an edge through it, to the
/// carriers, so it meets the turn and that distance together.
///
/// **And a sixteenth of the whole is left for the readers**, which hold the
/// turn over an edge's whole length by a certified bound that stands above
/// it. For the turn of a joint revolved about an axis well away from it,
/// `geom_brep`'s `ContactRead::Touch` stands at most 1.0328651 times above:
/// it bounds the sine's numerator and the faces' normals apart, piece by
/// piece of the edge, and along a circle the numerator of two tori goes as
/// `(1 + s²)⁷`, `s` the tangent of half the angle from a piece's middle. A
/// whole turn is cut in eight and each eighth halved five times before the
/// reads run out, so the outermost piece leaves
/// `((1 + τ²)/(1 + (15τ/16)²))⁷`, `τ = tan(π/16)`. A line varies nothing,
/// so an extruded edge needs none of it. The rest of the sixteenth is room
/// for what that does not bound: a spline wall, and the miss beside the
/// turn. A reader's rounding is not in it, which grows with where the part
/// stands.
///
/// **A revolve's axis near the joint is a limit of this reading**: the
/// contact there takes the vertex's distance off the circle over its
/// distance to the axis, which no profile knows, so no share is enough as
/// the axis nears, and the revolve refuses.
///
/// What moves a wall afterwards by a distance of its own, an offset or a
/// shell, takes the turn over that distance, which no profile knows.
///
/// # Errors
///
/// The escalation where the two carriers can be told neither apart nor
/// one.
fn turn_in_metres<T: Decide>(
    joint: &LegJoint<'_, T>,
    round: &Seg<T>,
    radius: T,
    band: Band,
) -> Result<T, Escalation> {
    // Undecided, the other leg stays the ellipse it is.
    let changed = match &joint.other.kind {
        SegKind::Ellipse(g) => (nearly_round(g.ellipse, band).unwrap_or(None))
            .and_then(|arc| as_circle(joint.other, arc, band).ok()),
        SegKind::Line | SegKind::Arc(_) => None,
    };
    let written = joint.turn(round, joint.other);
    let (turn, other) = match &changed {
        Some(other) => (written.max(joint.turn(round, other)), other),
        None => (written, joint.other),
    };
    let [here, there] = joint.ends(round);
    let off =
        off_circle(round, here) + changed.as_ref().map_or(T::zero(), |o| off_circle(o, there));
    let room = |reading: T| reading * T::from_f64(1.0 + 1.0 / 16.0);
    let over_radius = room(turn * radius + off);
    if let (SegKind::Arc(one), SegKind::Arc(two)) = (&round.kind, &other.kind)
        && seg::one_circle(one, two, band)?.0.sign != Sign::Positive
    {
        return Ok(over_radius);
    }
    Ok(over_radius.max(room(turn / joint.bend(round, other) + off)))
}

/// **The circle's arc that stands in for the ellipse arc `leg`**, whose
/// `joints` are the ones at its two ends (none on a full turn): `None`
/// where none does, and `leg` is stored as it is.
///
/// - **The two are one to within ε** all along the leg ([`nearly_round`]).
/// - **And at its ends** (`Gate::EllipseRoundEnds`): each vertex's distance
///   off the circle and the arc's landing's from its end, so that the arc
///   is a sound one between the stored vertices, and the turn that a
///   smooth joint has with the arc in place ([`turn_in_metres`]). An
///   authored turn counts, so a leg that is a circle to begin with is
///   stored as its ellipse arc beside a joint already turned that far.
/// - **A corner stays one** (`Gate::EllipseRoundCorner`): its margin less
///   what the change of form can take off it is still past the band.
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
) -> Result<Option<Round<T>>, Escalation> {
    let SegKind::Ellipse(EllipseGeom { ellipse, .. }) = &leg.kind else {
        return Ok(None);
    };
    let Some(arc) = nearly_round(*ellipse, band)? else {
        return Ok(None);
    };
    let round = match as_circle(leg, arc, band) {
        Ok(round) => round,
        Err(ShapeIssue::Escalated(source)) => return Err(source),
        Err(_) => return Ok(None),
    };
    let mut off = (arc.off_carrier(leg.a).abs())
        .max(arc.off_carrier(leg.b).abs())
        .max(arc.landing(leg.a).distance(leg.b));
    for joint in joints.iter().filter(|j| j.meets != Meets::Corner) {
        off = off.max(turn_in_metres(joint, &round, arc.radius, band)?);
    }
    let ends = decide(Gate::EllipseRoundEnds, Margin::of(off), band)?;
    if ends != Sign::Zero {
        return Ok(None);
    }
    // Each of the corner's two legs can take `g` off its margin by its
    // tangent, and half that by its arm.
    let taken = (ellipse.semi_u - ellipse.semi_v).abs() * T::from_f64(3.0);
    for corner in joints.iter().filter(|j| j.meets == Meets::Corner) {
        let left = Margin::of(corner.margin(leg) - taken);
        // question-mark: not-a-search — every corner has to stay one, and
        // an undecided one keeps the ellipse arc as a lost one does.
        if decide(Gate::EllipseRoundCorner, left, band)? != Sign::Positive {
            return Ok(None);
        }
    }
    let landed = Some(Landed::round());
    Ok(Some(Round { arc, landed }))
}
