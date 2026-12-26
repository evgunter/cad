#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::sync::Arc;

use geom::Line;
use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{ChartAxis, FittedLaneOf as _, MeasuredLine, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Real, UnitVec3};

use super::{PcurveMintRead, derive_chart_foot};
use crate::props::AtRestPolicy as _;
use crate::revalue_pin::{Revalued, S, revalued};

/// A line through measured chart feet enters as computed values: the
/// column under an edge the parameter moves, on a flat spline chart at
/// `Sym<f64>`, re-values to nothing `p0` measured: the value it holds,
/// its map's two numbers, and the probe and certificate that admitted it.
#[test]
fn a_line_through_measured_feet_enters_as_computed() {
    let found = revalued([0.25, 0.25 + 1.0e-3], |_, x| {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .map(|(u, v)| Point3::new(u, v, 0.0).map(S::from_f64))
            .to_vec();
        let chart = Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                geom_core::spline::Knots::from(kv.clone()).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                control,
                vec![geom_core::Real::one(); 4],
            )
            .unwrap(),
        ));
        let carrier = Curve3::Line(Line {
            origin: Point3::new(x, S::zero(), S::zero()),
            dir: UnitVec3::exact_y(),
        });
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let params = (S::from_f64(0.25), S::from_f64(0.75));
        let feet = [params.0, params.1].map(|t| {
            let feet = derive_chart_foot(carrier.eval(t), &chart, band)
                .unwrap()
                .expect("a spline chart at a certifying scalar measures a foot");
            assert_eq!(
                feet.len(),
                1,
                "a point of a flat chart has one foot: {feet:?}"
            );
            feet[0]
        });
        let through = MeasuredLine::Through {
            feet,
            axis: ChartAxis::U,
            held: None,
        };
        let admitted = S::fitted_lane()
            .unwrap()
            .admit_line(
                PcurveMintRead::SeamColumn,
                &carrier,
                params,
                &chart,
                band,
                vec![through],
            )
            .unwrap();
        let Some(&Pcurve::IsoLine { line, at0, rate }) = admitted.as_ref().map(|row| row.pcurve())
        else {
            panic!("the column holds the edge: {admitted:?}");
        };
        vec![line.value, at0, rate]
    });
    assert_eq!(
        found,
        Revalued {
            // The certificate's decisions that read no foot.
            kept: 5,
            opaque: 19,
            laundered: 0,
        }
    );
}
