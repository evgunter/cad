//! **A stated chart image's certificate**: one door that certifies an
//! image a caller holds (a description's stated image, a stored row
//! restated at rest) through the pcurve certificate door its kind names
//! ([`Pcurve::certifying_door`]), so its miss is bounded over the span by
//! that door's envelope, a sup, wherever it is read.
//!
//! The edge certificate reaches a stated image's bound through
//! [`StatedDoor`]: the door that certifies the image's class on its
//! chart.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, Surface};
use geom_core::spline::{Knots, SpanLocate};
use geom_core::{Band, Decide, Point2, Real};

use super::closed_bound::ClosedForm;
use super::patch::{PatchClass, PatchImage};
use super::{
    CertifyingDoor, EnvelopeStatement, Pcurve, PcurveCache, PcurveCertificate, PcurveCertifyError,
    PcurveCheck, Record,
};
use crate::certify::CERT_SAMPLES;

/// **The door that bounds a stated image's miss from its carrier over
/// the span**, by the image's class on its chart, holding the image in
/// the form that door reads: decided once, by structure (the chart's
/// kind, the image's kind and shape), so a class is routed the same way
/// at every scalar and every band.
#[derive(Clone, Copy, Debug)]
pub(crate) enum StatedDoor<'a, T: Real> {
    /// The image's own pcurve door ([`PcurveCache::certify_stated_image`]):
    /// every image on a spline chart, and on an analytic one a projected
    /// image, which is that door's class there.
    Pcurve(&'a Pcurve<T>),
    /// A closed-form image on an analytic chart (harmonic, spiric, focal
    /// section), bounded by the coefficients of its residual against the
    /// carrier ([`super::closed_bound`]); an iso arc there, a spline
    /// chart's image, refused as its structure.
    Closed(&'a Pcurve<T>, ClosedForm<T>),
    /// An iso line or a curve in UV on an analytic chart: the fitted
    /// door's composite against the patch of its [`PatchClass`], which
    /// agrees with the chart along the image (a plane; a cylinder's or
    /// cone's ruling) or encloses the chart over the image's window.
    Patch {
        /// The image as stated, which the schedule reads.
        image: &'a Pcurve<T>,
        /// The patch's class.
        class: PatchClass,
        /// The image as the composite reads it.
        form: PatchImage<'a, T>,
    },
}

impl<'a, T: Real> StatedDoor<'a, T> {
    /// The door of `image` stated on `surface`: every stated image has
    /// one.
    pub(crate) fn of(surface: &Surface<T>, image: &'a Pcurve<T>) -> Self {
        if surface.spline_chart().is_some() {
            return Self::Pcurve(image);
        }
        if let Some(form) = ClosedForm::of(image) {
            return Self::Closed(image, form);
        }
        match PatchClass::of(surface, image) {
            Some((class, form)) => Self::Patch { image, class, form },
            None => Self::Pcurve(image),
        }
    }
}

/// **The span a stated image is certified over**: the edge's interval
/// and its outer ends, the interval's `f64` structure (C6).
#[derive(Clone, Copy, Debug)]
pub(crate) struct EdgeSpan<T> {
    /// `[t0, t1]` at the certifying scalar.
    pub(crate) params: (T, T),
    /// Its outer ends.
    pub(crate) outer: (f64, f64),
}

impl<T: Real> EdgeSpan<T> {
    /// The schedule's stations over the span: its ends as held, every
    /// other one a point of the outer ends' `f64` schedule.
    ///
    /// The schedule is the edge's own, so it is held over the edge's
    /// interval (its outer ends), not over the carrier's span as the SSI
    /// certificate's and the plane × NURBS fit's are (`carrier_span`): a
    /// stated image is certified over `[t0, t1]` alone. `outer` is sorted
    /// and `params` is in the edge's order. They agree because the edge
    /// certificate decides its span forward (check 2, `decide_turn`)
    /// before it reads a stated image.
    pub(crate) fn stations(self) -> super::Stations<T> {
        #[cfg(test)]
        if super::mutants::stated_station_computed() {
            return super::Stations::Computed(self.params.0, self.params.1);
        }
        #[cfg(test)]
        if super::mutants::stated_station_mirrored() {
            return super::Stations::Held {
                domain: (self.outer.1, self.outer.0),
                held: self.params,
            };
        }
        super::Stations::Held {
            domain: self.outer,
            held: self.params,
        }
    }
}

impl<T: Decide> PcurveCache<T> {
    /// Certifies `image`, a chart image of `carrier` on `surface` that a
    /// caller holds, over `[t0, t1]` through the door its kind names
    /// ([`Pcurve::certifying_door`]): the closed-form door
    /// ([`PcurveCache::certify`]), or the fitted door, `fitted`, where the
    /// scalar holds one ([`crate::FittedLane`]). Every door it reaches
    /// ends a refusal by the carrier's incidence read, so a carrier off
    /// its face ends as that read.
    ///
    /// Declared over [`geom_core::Certifies`], so it is no function at a
    /// dual (construction hands [`super::RowCertify::stated`] to the
    /// scalar instead):
    ///
    /// ```compile_fail,E0277
    /// fn certifies(
    ///     pcurve: geom_brep::Pcurve<geom_core::Dual64>,
    ///     carrier: &geom::Curve3<geom_core::Dual64>,
    ///     surface: &geom::Surface<geom_core::Dual64>,
    ///     band: geom_core::Band,
    /// ) {
    ///     let t = <geom_core::Dual64 as geom_core::Real>::from_f64;
    ///     let _ = geom_brep::PcurveCache::certify_stated_image(
    ///         &pcurve, (t(0.0), t(1.0)), carrier, surface, band, None::<geom_core::NoLane>,
    ///     );
    /// }
    /// ```
    ///
    /// ```
    /// fn certifies(
    ///     pcurve: geom_brep::Pcurve<f64>,
    ///     carrier: &geom::Curve3<f64>,
    ///     surface: &geom::Surface<f64>,
    ///     band: geom_core::Band,
    /// ) {
    ///     let t = <f64 as geom_core::Real>::from_f64;
    ///     let _ = geom_brep::PcurveCache::certify_stated_image(
    ///         &pcurve, (t(0.0), t(1.0)), carrier, surface, band, None::<geom_core::NoLane>,
    ///     );
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The door's refusal; [`PcurveCertifyError::FittedLaneUnsupported`]
    /// for a fitted image at a scalar with no fitted door, ended by the
    /// read as every door's refusal is.
    pub fn certify_stated_image(
        image: &Pcurve<T>,
        (t0, t1): (T, T),
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<Self, PcurveCertifyError>
    where
        T: geom_core::Certifies,
    {
        let certified = T::certified(super::RowCertify::stated(
            image,
            (t0, t1),
            carrier,
            surface,
            band,
            fitted,
        ))?;
        Ok(Self::holding(image.clone(), (t0, t1), certified))
    }

    /// [`PcurveCache::certify_stated_image`]'s record.
    pub(super) fn stated_record(
        image: &Pcurve<T>,
        (t0, t1): (T, T),
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<super::RowRecord<T>, PcurveCertifyError>
    where
        T: geom_core::Certifies,
    {
        let door = image.certifying_door();
        if door == CertifyingDoor::ClosedForm {
            return Self::closed_form_record(image, (t0, t1), carrier, surface, band);
        }
        match image {
            Pcurve::Fitted(image) => match fitted {
                Some(lane) => lane.fitted_record(image, (t0, t1), carrier, surface, band),
                None => super::incidence_ended_unwitnessed(
                    carrier,
                    (t0, t1),
                    (t0, t1),
                    surface,
                    band,
                    |read| read,
                    || Err(PcurveCertifyError::FittedLaneUnsupported { scalar: T::NAME }),
                ),
            },
            Pcurve::General(image) => {
                Self::general_record(image, (t0, t1), carrier, surface, band, fitted)
            }
            projected @ Pcurve::Projected(_) => {
                Self::projected_record(projected, (t0, t1), carrier, surface, band, fitted)
            }
            Pcurve::Harmonic { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Spiric { .. }
            | Pcurve::IsoLine { .. }
            | Pcurve::IsoArc { .. } => {
                unreachable!(
                    "certify_stated_image: a closed-form image took its door above: {door:?}"
                )
            }
        }
    }

    /// **A stated image's certificate through the door its class names**
    /// ([`StatedDoor`]), over `span`: the certificate's envelope bounds
    /// `|C(t) − S(P(t))|` over the whole span.
    ///
    /// A closed form: its residual's coefficient bound
    /// ([`super::closed_bound`]). On a patch, the fitted lane's checks 3
    /// and 4: the schedule, then the composite's sup against the patch,
    /// which agrees with the chart wherever the image runs or encloses it
    /// with its remainder in its controls, so the sup bounds the image's
    /// miss. An iso line enters as the degree-1 curve in UV, the
    /// same map, over a spline carrier's knot domain or else the span's
    /// outer ends. The carrier's incidence is the caller's to read first:
    /// this door reads the image against the carrier, not the carrier
    /// against the chart.
    ///
    /// # Errors
    ///
    /// The door's refusal: [`PcurveCertifyError::ResidualExceeded`] or
    /// [`PcurveCertifyError::Escalated`] at a sample or of a bound,
    /// [`PcurveCertifyError::MissLocated`] at a located point, the
    /// composite's
    /// ([`PcurveCertifyError::FittedLimb`],
    /// [`PcurveCertifyError::FittedEscalated`], and its structural
    /// refusals) over the span.
    pub(crate) fn certify_stated_bound(
        door: StatedDoor<'_, T>,
        span: EdgeSpan<T>,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        lane: crate::FittedLane<T>,
    ) -> Result<PcurveCertificate<T>, PcurveCertifyError>
    where
        T: geom_core::Certifies,
    {
        #[cfg(test)]
        if let Some(image) = sampled_mutant(door, surface) {
            return sampled(image, span, carrier, surface, band);
        }
        let (image, class, form) = match door {
            StatedDoor::Pcurve(image) => {
                return Self::stated_record(image, span.params, carrier, surface, band, Some(lane))
                    .map(|record| record.certificate);
            }
            StatedDoor::Closed(image, form) => {
                return super::closed_bound::certify((image, form), span, carrier, surface, band);
            }
            StatedDoor::Patch { image, class, form } => (image, class, form),
        };
        let net = match form {
            // A spline carrier pairs with the curve in UV on its own knot
            // domain (the composite's one parameter), any other on the
            // span's outer ends.
            PatchImage::Iso(p0, pl) => {
                let domain = match carrier {
                    Curve3::Nurbs(net) => net.domain(),
                    _ => span.outer,
                };
                iso_net(p0, pl, domain)?
            }
            PatchImage::Net(net) => Arc::clone(net),
        };
        let mut max_residual = T::zero();
        super::schedule_residuals(
            Record::Verdict,
            image,
            span.stations(),
            carrier,
            surface,
            band,
            &mut max_residual,
        )?;
        let chart = super::FittedChart::Patch(surface, class);
        let sup = lane.fitted_certificate(carrier, &net, chart, span.params, band)?;
        super::envelope_verdict(sup, band, || PcurveCheck::Envelope)?;
        Ok(PcurveCertificate::closed(
            CERT_SAMPLES,
            max_residual,
            sup,
            EnvelopeStatement::MapResidualComposite,
        ))
    }
}

/// The image a mutant meters at the schedule's samples again, not
/// over the span: an analytic chart's stated image
/// (`analytic-image-sampled`), or its closed form alone
/// (`closed-image-sampled`).
#[cfg(test)]
fn sampled_mutant<'a, T: Real>(
    door: StatedDoor<'a, T>,
    surface: &Surface<T>,
) -> Option<&'a Pcurve<T>> {
    let analytic = surface.spline_chart().is_none() && super::mutants::analytic_image_sampled();
    match door {
        StatedDoor::Closed(image, _) if analytic || super::mutants::closed_image_sampled() => {
            Some(image)
        }
        StatedDoor::Pcurve(image) | StatedDoor::Patch { image, .. } if analytic => Some(image),
        StatedDoor::Pcurve(_) | StatedDoor::Closed(..) | StatedDoor::Patch { .. } => None,
    }
}

/// The schedule's samples alone, as the mutants read a stated image.
#[cfg(test)]
fn sampled<T: Decide>(
    image: &Pcurve<T>,
    span: EdgeSpan<T>,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<PcurveCertificate<T>, PcurveCertifyError> {
    let mut max_residual = T::zero();
    super::schedule_residuals(
        Record::Verdict,
        image,
        span.stations(),
        carrier,
        surface,
        band,
        &mut max_residual,
    )?;
    Ok(PcurveCertificate::closed(
        CERT_SAMPLES,
        max_residual,
        T::zero(),
        EnvelopeStatement::MapResidualComposite,
    ))
}

/// **An iso line as a curve in UV**: `p0 + pl·t` over `[lo, hi]`, the
/// degree-1 curve through its values at the two ends, which is the same
/// map on the same parameter.
fn iso_net<T: SpanLocate>(
    p0: Point2<T>,
    pl: geom_core::Vec2<T>,
    (lo, hi): (f64, f64),
) -> Result<Arc<NurbsCurve2<T>>, PcurveCertifyError> {
    // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place:
    //   iso_net: an iso line's curve in UV read at an end of its domain, f64 structure (the span's
    //   outer ends, or a spline carrier's knot domain)
    let lift = |t: f64| T::from_f64(t);
    let at = |t: f64| p0 + pl * lift(t);
    let two = std::num::NonZeroUsize::MIN.saturating_add(1);
    let knots = Knots::new(vec![(lift(lo), two), (lift(hi), two)], 1)
        .map_err(|_| PcurveCertifyError::IntervalNotForward)?;
    NurbsCurve2::new(knots, vec![at(lo), at(hi)], vec![T::one(), T::one()])
        .map(Arc::new)
        .map_err(|_| PcurveCertifyError::IntervalNotForward)
}
