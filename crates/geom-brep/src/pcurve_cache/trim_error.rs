//! **How far a spline face's trim, read as its row's image, may lie from
//! the edge** ([`PcurveCache::trim_error`]): the row's check 4 taken at
//! [`Interval`](geom_core::Interval).

use std::sync::Arc;

use geom::{Curve3, Surface};
use geom_core::scalar_map::Reads;
use geom_core::{Band, CertifiedBounds, CertifiedEnclosure};

use super::{
    ChartLine, FittedChart, Pcurve, PcurveCache, fitted_lane, held_net, iso_arc_envelope,
    iso_arc_span_slack, iso_envelope, stretched_chart,
};

impl<T: CertifiedBounds> PcurveCache<T> {
    /// **A certified bound, in metres, on `sup |S(P(t)) − C(t)|` over this
    /// row's span**, `C` the edge's `carrier` and `S` its face's spline
    /// chart: how far the trim a reader of the image sees may lie from the
    /// edge, and so also how far the edge may lie from the face's carrier,
    /// which holds every `S(P(t))`.
    ///
    /// It is the envelope the row's check 4 bounds
    /// ([`super::EnvelopeStatement::MapResidualIsoHull`],
    /// [`super::EnvelopeStatement::MapResidualComposite`]), derived again at
    /// `Interval` over the brackets of the image, the carrier and the chart
    /// as they are handed in. The stored
    /// [`super::PcurveCertificate::envelope`] is not read: at `f64` it is a
    /// rounded value that can lie under the sup, and it is of the support it
    /// was certified on, which a moved body's is not.
    ///
    /// `None` where the surface is no spline chart, where the row's class
    /// does not bound the miss (its check 4 refuses, a fitted image's past
    /// `band`'s zero included), and where the span or the bound does not
    /// certify.
    #[must_use]
    pub fn trim_error(&self, carrier: &Curve3<T>, surface: &Surface<T>, band: Band) -> Option<f64> {
        let surface = surface.read_brackets();
        let chart = stretched_chart(&surface)?;
        let carrier = carrier.read_brackets();
        let span = (self.param_start, self.param_end).read_brackets();
        // The premise the certificate's check 2 gives `fitted_lane`, which
        // reads the ends' brackets and not whether they stand for a value.
        span.0.certified_bracket().and(span.1.certified_bracket())?;
        let net = |image: &Arc<geom::NurbsCurve2<T>>| {
            fitted_lane(
                &carrier,
                &image.read_brackets(),
                FittedChart::Spline(
                    &surface,
                    crate::chart_cover::laps::NetClosure::of_surface(&surface, band),
                ),
                span,
                band,
            )
            .ok()
        };
        let envelope = match &self.pcurve {
            Pcurve::Fitted(held) => net(held_net::<T>(held))?,
            Pcurve::General(image) => net(image)?,
            Pcurve::IsoLine { line, at0, rate } => {
                let (value, at0, rate) = (line.value, *at0, *rate).read_brackets();
                let line = ChartLine {
                    axis: line.axis,
                    value,
                };
                iso_envelope(chart, (line, at0, rate), span, &carrier, band)
                    .ok()?
                    .ends()?
                    .hi()
            }
            Pcurve::IsoArc {
                line,
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } => {
                let Curve3::Circle(circle) = &carrier else {
                    return None;
                };
                let placed = (line.point(*g0), line.vector(*gd)).read_brackets();
                let arc = (*t0, *angle).read_brackets();
                let ends = ends.to_vec().read_brackets();
                let slack = iso_arc_span_slack(span, arc, &carrier, band).ok()?;
                iso_arc_envelope(placed, arc, (breaks, &ends), circle, chart, slack, band)
                    .ok()?
                    .ends()?
                    .hi()
            }
            Pcurve::Harmonic { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Spiric { .. }
            | Pcurve::Projected(_) => return None,
        };
        Some(envelope).filter(|hi| hi.is_finite())
    }
}
