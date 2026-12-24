//! A straight, evenly run span of a degree-1 net that also has a still leg:
//! is the run's curvature bound the finite zero its own piece gives? And a
//! closed spline's bound over a run across its wrap.
use geom::carrier_speed::{accel_hi_over, curvature_hi_over, speed_inf_between};
use geom::{Curve3, NurbsCurve3};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Interval, Point3, Real};
use std::sync::Arc;
fn main() {
    let k: Knots<f64> = KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0], 1).unwrap().into();
    let xs = [0.0, 1.0, 1.0, 2.0];
    let c = Curve3::Nurbs(Arc::new(NurbsCurve3::new(k.clone(), xs.iter().map(|&x| Point3::new(x, 0.0, 0.0)).collect(), vec![1.0; 4]).unwrap()));
    for run in [(0.2, 0.8), (2.2, 2.8), (1.2, 1.8), (0.2, 1.8)] {
        println!("f64 {run:?} inf {:?} accel {:?} kappa {:?}", speed_inf_between(&c, run.0, run.1), accel_hi_over(&c, run), curvature_hi_over(&c, run));
    }
    let i = Interval::from_f64;
    let ci = Curve3::Nurbs(Arc::new(NurbsCurve3::new(k.fixture_at(i), xs.iter().map(|&x| Point3::new(i(x), i(0.0), i(0.0))).collect(), vec![i(1.0); 4]).unwrap()));
    println!("interval kappa {:?}", curvature_hi_over(&ci, (i(0.2), i(0.8))));
}
