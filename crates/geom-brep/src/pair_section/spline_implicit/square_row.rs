//! **A screw's wall by a plane square to its axis**
//! ([`crate::screw_stand::ScrewStand::Row`]): the one row of its chart at
//! the plane's height, whole, with a certificate that is read off the row
//! and the net's own control points (`ssi::square_row`). Nothing is
//! searched and no cell of the wall is walked.

use geom::{NurbsCurve3, Surface};
use geom_core::interval::{add_up, max_bound, min_bound};
use geom_core::{Band, Point3};

use super::SplineImplicitPose;
use crate::intersect::SectionError;
use crate::locus_certificate::LocusCertificate;
use crate::pair_section::{
    CarriedComponent, ChartReach, ClassCarrier, ComponentEnds, ComponentShape, Components,
    PairSection, SectionComponent, TubeRun, whole_reading_refused,
};
use crate::ssi::square_row::KnownRow;
use crate::ssi::{ChartAxis, ChartEnd, ChartSide};

/// The row's pieces, one for each span of its knots: the span's control
/// points hold the piece, and a point of the component stands within `pad`
/// of it.
fn runs(row: &NurbsCurve3<f64>, pad: f64) -> Vec<TubeRun> {
    let knots = row.knots_f64_interim();
    let (degree, t) = (knots.degree(), knots.knots());
    (degree..row.control().len())
        .filter(|&k| t[k] < t[k + 1])
        .map(|k| {
            let hull = &row.control()[k - degree..=k];
            let over = |axis: fn(&Point3<f64>) -> f64| {
                let (lo, hi) = hull
                    .iter()
                    .map(axis)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                        (min_bound(lo, x), max_bound(hi, x))
                    });
                (-add_up(-lo, pad), add_up(hi, pad))
            };
            let [x, y, z] = [over(|p| p.x), over(|p| p.y), over(|p| p.z)];
            TubeRun {
                lo: [x.0, y.0, z.0],
                hi: [x.1, y.1, z.1],
                run: (t[k], t[k + 1]),
            }
        })
        .collect()
}

/// The section of `pose`, a screw's wall and a square plane, whose row is
/// `v`, along the chart's `end` where it is one.
///
/// # Errors
///
/// The row's certificate's refusal, mapped, and [`SectionError::Unaccounted`]
/// for a partner that is no plane.
pub(super) fn section(
    pose: SplineImplicitPose<f64>,
    (v, end): (f64, Option<ChartEnd>),
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let Surface::Plane { frame } = &pose.partner else {
        return Err(SectionError::Unaccounted {
            cause: "a screw's wall was handed a row of a surface that is no plane".to_owned(),
        });
    };
    let row = KnownRow::of(pose.net(), v, end).map_err(whole_reading_refused)?;
    let extent = pose.ball().certified_diameter();
    let (certificate, pad) = LocusCertificate::of_row(&row, (pose.net(), frame), extent, band)
        .map_err(whole_reading_refused)?;
    let runs = runs(row.curve(), pad);
    // A row inside the chart ends on the two sides across it; one along an
    // end lies on that side.
    let side = |fixed, end| ChartReach::side(ChartSide { fixed, end });
    let on_wall = match end {
        Some(end) => side(ChartAxis::V, end),
        None => side(ChartAxis::U, ChartEnd::Low).or(side(ChartAxis::U, ChartEnd::High)),
    };
    let shape = ComponentShape::Open {
        ends: ComponentEnds {
            rims: pose.order(ChartReach::default(), on_wall),
            ..ComponentEnds::default()
        },
    };
    let (carrier, span) = (certificate.carrier().clone(), certificate.span());
    let witness = carrier.mid_point(span.0, span.1);
    let component = SectionComponent {
        shape,
        winds: [false, false],
        witness: Some(witness),
        pad,
        carrier: ClassCarrier::Fitted(Box::new(Ok(CarriedComponent {
            carrier,
            span,
            shape,
            certificate: Some(certificate),
            winds: [false, false],
            pad,
            // Each column of the wall holds one point of the component,
            // and the witness's own is within the pad of it.
            reach: pad,
            witness,
            boxes: Vec::new(),
            runs,
        }))),
        cut_ends: None,
    };
    Ok(pose.section(Components::Counted(vec![component])))
}
