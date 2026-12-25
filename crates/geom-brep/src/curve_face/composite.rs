//! **The spline span × analytic face arm** of the curve × face table
//! ([`super::Door::SplineComposite`]): the face's canonical residual
//! composed along the span's NURBS carrier, the ring composite `f ∘ C`
//! ([`geom_core::canonical_form::CanonicalSurface::piece_rows`], in
//! `geom_core::spline::canonical_rows`), read
//! piece by piece at the scalar (`walk`'s module docs). It reads a
//! plane, cylinder, cone, sphere or torus, metered through the form's
//! distance divisor.
//!
//! The carrier's net is written in the surface's chart frame, so the
//! composite is a rational Bernstein form `f = N / D`, `D` a power of the
//! carrier's weight function and so positive: the carrier's door admits
//! no other weight. Every reading is of `f` itself, metered: a value of
//! it over an upper bound on the form's distance divisor over the net's
//! hull (the plane's is one) bounds the point's distance from the surface
//! from below, and that is what is decided against the band
//! `implicit_residual` is decided against. The divisor is a factor of `f`
//! at each point, `|f(p)| ≤ d(p)·divisor(p)` with `d` the distance from
//! the form's zero set (`projected::Meters::divisor`), not a bound along
//! a path to it, so the hull, which holds every point of the span, is the
//! region it is read over. **A piece never straddles a knot**: the
//! pieces start as the carrier's knot spans cut at the span's ends, and
//! every later piece is a part of one, so each row is one polynomial and
//! a derivative read on it is the derivative there.
//!
//! Every meeting is then placed. One within the band of a **crease** (an
//! interior knot of multiplicity at least the degree,
//! `KnotStructure::crease_runs`), where the carrier has no tangent,
//! refuses, read in metres from the crease's point. A touch refuses. A
//! crossing must read ON the surface. Its place against the span's ends
//! and the crossing before it is the table's (`cross::place`).
//!
//! The walk is `geom_core::bisect::bisect_within`, with its piece budget
//! past the knot spans it starts from. Each crossing is a proposal
//! ([`super::Proposal`]) with the bracket its walk closed on about the
//! metred residual's sign change ([`Bracket`]): a body stores it through
//! the storing door ([`super::StoresCrossing`]), inside that bracket.

pub use walk::CompositeRead;

use geom::Surface;
use geom_core::canonical_form::CanonicalSurface;
use geom_core::{Indeterminate, Interval, Point3, Vec3};

use crate::curve_pair::SpanEnd;
use crate::pcurve_cache::projected::Meters;
use crate::roots::Unsettled;

/// Why the arm gave no answer, or left a window ([`CompositeRefusal::whose`]).
#[derive(Clone, Copy, Debug)]
pub enum CompositeRefusal {
    /// A decision the arm must read definite fell in the band's gap:
    /// whether a located crossing lies ON the surface or apart from a
    /// crease, or a piece's end, or every share of a piece, read in the gap
    /// where the carrier comes within the band of the surface.
    Escalated(Indeterminate),
    /// A span end's own point read in the band's gap of the surface.
    EndInGap(SpanEnd, Indeterminate),
    /// The walk reached a limit, or a reading it has no arm for:
    /// [`Unsettled::Tangency`] (the carrier decided within the zero band
    /// of the surface along a piece, at every share, or at a knot it
    /// leaves the way it came), [`Unsettled::Floor`] (a piece at the floor that its
    /// enclosure does not read past the band), [`Unsettled::Crease`],
    /// [`Unsettled::Meter`] (a located crossing reads definitely off the
    /// surface) or [`Unsettled::Spent`].
    Unsettled(Unsettled),
    /// The face's surface describes no frame or no positive meter: its
    /// chart frame does not read (a reference direction along its axis, a
    /// zero or non-finite direction), or the form's distance divisor is
    /// not shown positive over the net's hull. A surface tier 3 refuses
    /// (a poisoned datum), read here because the arm does not re-validate
    /// its inputs.
    FaceDegenerate(&'static str),
    /// The composite could not be formed: the face has no canonical form
    /// (a spline face), a weight of the carrier is not shown positive, the
    /// carrier does not cut to its Bézier pieces, or the composite's degree
    /// takes a coefficient past the scalar's range: at `f64` a slope row of
    /// degree above 1029, which a carrier of degree 129 has against a torus.
    Unread(&'static str),
    /// The walk's readings contradict each other: with both span ends read
    /// past the band, the crossings it located do not have the parity of
    /// the ends' sides (the parity guard). A kernel fault, never the
    /// input's: no door may blame an operand for it.
    Contradiction(&'static str),
}

impl CompositeRefusal {
    /// **What the refusal is to a reader of the curve × face table**: the
    /// one home of the mapping, read by every reader through the table's
    /// window ([`super::CrossWhy::Method`], and [`super::CrossWhy::End`]
    /// for [`Self::EndInGap`]).
    ///
    /// - [`Self::Escalated`] is a band reading where the carrier comes
    ///   within the band of the surface: [`MeetFault::Touch`](crate::curve_pair::MeetFault::Touch), a meeting
    ///   in band, ranked by its margin, which a finer tolerance can
    ///   settle. It is no placement's escalation about a root (which a
    ///   reader may read off its window's centre): the window is the whole
    ///   span;
    /// - [`Self::Unsettled`] is the walk's limit or a reading it has no
    ///   arm for (a tangency, a crease, the floor, the budget):
    ///   [`MeetFault::Unsettled`](crate::curve_pair::MeetFault::Unsettled), with no margin;
    /// - [`Self::FaceDegenerate`] is the face's own datum (a frame or a
    ///   meter that does not read):
    ///   [`MeetFault::SurfaceUnread`](crate::curve_pair::MeetFault::SurfaceUnread), a limit, which a reader may
    ///   blame on the operand whose face it is;
    /// - [`Self::Unread`] is a composite the arm could not form (a weight
    ///   not shown positive, a carrier that does not cut to Bézier
    ///   pieces, a degree that takes its rows past the range): [`MeetFault::Unsupported`](crate::curve_pair::MeetFault::Unsupported),
    ///   a limit, and no word against the face, nor against a carrier,
    ///   which a sound spline of a very high degree reaches;
    /// - [`Self::Contradiction`] is the walk contradicting itself:
    ///   [`MeetFault::Contradiction`](crate::curve_pair::MeetFault::Contradiction),
    ///   a kernel fault every reader fails loud on (a classification
    ///   invariant at the Boolean, a fault at the split).
    #[must_use]
    pub(super) fn whose<T: geom_core::Certifies>(self) -> super::cross::WindowOf<T> {
        use crate::curve_pair::MeetFault;
        super::cross::WindowOf::Stretch(match self {
            Self::EndInGap(end, diag) => return super::cross::WindowOf::End(end, diag),
            Self::Escalated(diag) => MeetFault::Touch(diag),
            Self::Unsettled(why) => MeetFault::Unsettled(why),
            Self::FaceDegenerate(datum) => MeetFault::SurfaceUnread { datum },
            Self::Unread(pose) => MeetFault::Unsupported { pose },
            Self::Contradiction(readings) => MeetFault::Contradiction { readings },
        })
    }
}

impl From<Unsettled> for CompositeRefusal {
    fn from(why: Unsettled) -> Self {
        Self::Unsettled(why)
    }
}

/// [`framed_form`]'s answer: the points' coordinates in the chart frame,
/// the canonical form and its metres conversion.
pub(crate) type FramedForm = ([Vec<Interval>; 3], CanonicalSurface, Meters<Interval>);

/// A surface's canonical form and its metres conversion, with `points`
/// written in its chart frame in certification arithmetic, coordinate by
/// coordinate ([`chart()`] at [`Interval`]): the operands a composite
/// against the surface reads, for a patch's net
/// ([`crate::patch_carrier`]).
///
/// # Errors
///
/// As [`chart()`], every axis coordinate certified; and
/// [`CompositeRefusal::Unread`] for a point that does not certify.
pub(crate) fn framed_form<T: geom_core::Certifies>(
    surface: &Surface<T>,
    points: &[Point3<T>],
    cross: &impl Fn(T) -> Interval,
) -> Result<FramedForm, CompositeRefusal> {
    let Chart {
        origin,
        axes: e,
        form,
        meters,
    } = chart(surface, cross, Interval::is_certified)?;
    let framed: Vec<Vec3<Interval>> = points
        .iter()
        .map(|&p| {
            let g = Point3::new(cross(p.x), cross(p.y), cross(p.z)) - origin;
            Vec3::new(g.dot(e[0]), g.dot(e[1]), g.dot(e[2]))
        })
        .collect();
    if !framed
        .iter()
        .all(|g| g.x.is_certified() && g.y.is_certified() && g.z.is_certified())
    {
        return Err(CompositeRefusal::Unread("a control point does not certify"));
    }
    let coords = [
        framed.iter().map(|g| g.x).collect::<Vec<_>>(),
        framed.iter().map(|g| g.y).collect(),
        framed.iter().map(|g| g.z).collect(),
    ];
    Ok((coords, form, meters))
}

mod chart;
pub(crate) use chart::{Chart, chart};

mod walk;
pub(in crate::curve_face) use walk::method;
pub(crate) use walk::{Bracket, Closing};

#[cfg(test)]
mod rows;

#[cfg(test)]
mod crossing_parameter_rows;

#[cfg(test)]
mod fuzz_rows;

#[cfg(test)]
mod window_rows;

#[cfg(test)]
mod enclosure_rows;

#[cfg(test)]
mod review_r2_rows;

#[cfg(test)]
mod end_window_rows;
#[cfg(test)]
mod flat_at_a_knot_rows;
#[cfg(test)]
mod flattening_end_rows;
#[cfg(test)]
mod knot_run_rows;
#[cfg(test)]
mod light_end_rows;

#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(
    clippy::disallowed_methods,
    reason = "test fixtures state their frames raw (clippy.toml, the frame mints)"
)]
pub mod test_support_end_window;
