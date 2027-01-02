//! **A screw's wall by a plane square to its axis, or a cylinder about it**
//! ([`crate::screw_stand::ScrewStand`]): the one row of its chart at the
//! plane's height, or the columns where its section passes the radius, each
//! whole, with a certificate that is read off the line and the wall's net
//! (`ssi::known_line`). Nothing is searched and no cell of the wall is
//! walked.

use std::sync::Arc;

use geom::surfaces::screw_fit::ScrewNet;
use geom::{NurbsCurve3, Surface};
use geom_core::interval::{add_up, max_bound, min_bound};
use geom_core::{Band, Point3};

use super::{KnownAt, SplineImplicitPose};
use crate::intersect::SectionError;
use crate::locus_certificate::LocusCertificate;
use crate::pair_section::{
    CarriedComponent, ChartReach, ClassCarrier, ComponentEnds, ComponentShape, Components,
    PairSection, SectionComponent, TubeRun, whole_reading_refused,
};
use crate::ssi::SsiError;
use crate::ssi::known_line::{AboutAxis, KnownLine};
use crate::ssi::{ChartAxis, ChartEnd, ChartSide};
use crate::stated_curve::StatedCurve;

/// The line's pieces, one for each span of its knots: the span's control
/// points hold the piece, and a point of the component stands within `pad`
/// of it.
fn runs(row: &NurbsCurve3<f64>, pad: f64) -> Vec<TubeRun> {
    let knots = row.knot_values();
    let (degree, t) = (knots.degree(), knots.values());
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

/// The sides of the chart that a line which holds `fixed` touches, `end` the
/// end of the chart that it is: a line inside the chart ends on the two sides
/// across it, and one along an end lies on that side.
pub(super) fn rims(fixed: ChartAxis, end: Option<ChartEnd>) -> ChartReach {
    let side = |fixed, end| ChartReach::side(ChartSide { fixed, end });
    let across = match fixed {
        ChartAxis::U => ChartAxis::V,
        ChartAxis::V => ChartAxis::U,
    };
    match end {
        Some(end) => side(fixed, end),
        None => side(across, ChartEnd::Low).or(side(across, ChartEnd::High)),
    }
}

/// The section of `pose`, a screw's wall and a partner that meets it in the
/// lines known of it, one component each.
///
/// # Errors
///
/// A line's certificate's refusal, mapped.
pub(super) fn section(
    pose: SplineImplicitPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let components = (pose.known.iter())
        .map(|known| component(&pose, known, band))
        .collect::<Result<_, _>>()
        .map_err(whole_reading_refused)?;
    Ok(pose.section(Components::Counted(components)))
}

/// The wall's net and how the partner stands about its axis, where the wall
/// is a screw's and the partner a cylinder that it crosses at `across`.
fn about_axis(pose: &SplineImplicitPose<f64>, across: f64) -> Option<(Arc<ScrewNet>, AboutAxis)> {
    let approx = pose.wall.approx()?;
    let (net, stated) = approx.screw_net().zip(approx.screw())?;
    let Surface::Cylinder { frame, radius } = &pose.partner else {
        return None;
    };
    let about = AboutAxis {
        radius: radius.get(),
        apart: crate::screw_stand::axes_apart(stated, frame),
        across,
    };
    Some((net, about))
}

/// The component along one known line.
fn component(
    pose: &SplineImplicitPose<f64>,
    known: &KnownAt<f64>,
    band: Band,
) -> Result<SectionComponent<f64>, SsiError> {
    let line = KnownLine::of(pose.net(), known.at, known.end)?;
    let extent = pose.ball().certified_diameter();
    let of = line.clone();
    let certified = if let Some(across) = known.across {
        let (net, about) = about_axis(pose, across).ok_or(SsiError::UnsupportedCertificate {
            what: "a known column of a wall that is no screw's",
        })?;
        let (wall, partner) = ((pose.net(), net), (&pose.partner, about));
        LocusCertificate::of_column(of, wall, partner, extent, band)?
    } else {
        LocusCertificate::of_row(of, (pose.net(), pose.plane()), extent, band)?
    };
    Ok(listed(pose, &line, certified))
}

/// `line` of `pose`'s wall as a component of its section, `certificate` its
/// proof and `pad` how far from it a point of the section may stand.
pub(super) fn listed(
    pose: &SplineImplicitPose<f64>,
    line: &KnownLine,
    (certificate, pad): (LocusCertificate<f64>, f64),
) -> SectionComponent<f64> {
    let (fixed, at) = line.at();
    let runs = runs(line.curve(), pad);
    let shape = ComponentShape::Open {
        ends: ComponentEnds {
            rims: pose.order(ChartReach::default(), rims(fixed, line.end())),
            ..ComponentEnds::default()
        },
    };
    let (carrier, span) = (certificate.carrier().clone(), certificate.span());
    let witness = carrier.mid_point(span.0, span.1);
    SectionComponent {
        shape,
        winds: [false, false],
        witness: Some(witness),
        pad,
        carrier: ClassCarrier::Fitted(Box::new(Ok(CarriedComponent {
            carrier: StatedCurve::new(carrier),
            span,
            shape,
            certificate: Some(certificate),
            line: Some((fixed, at)),
            winds: [false, false],
            pad,
            // Each line of the wall across this one holds one point of the
            // component, and the witness's own is within the pad of it.
            reach: pad,
            witness,
            boxes: Vec::new(),
            runs,
        }))),
        cut_ends: None,
    }
}
