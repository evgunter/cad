//! An edge on a closed loop whose ends move, at a dual: the clamped view the
//! edge stores as its reading begins and ends at the edge's vertices, tangent
//! and all, inside the loop's two turns and whole turns off.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, Frame, PeriodicNurbs3, Surface};
use geom_brep::{EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, ReachBounds, SurfaceKey};
use geom_core::{Band, Dual64, Point3, Real, Tol, Vec3};

/// Red where a view's end is a number (its knot then stands still) and where
/// its poles are cut at one (its end pole then stands still).
#[test]
fn the_reading_of_an_edge_on_a_loop_ends_at_its_vertices() {
    let points: Vec<Point3<f64>> = (0..11)
        .map(|i| core::f64::consts::TAU * f64::from(i) / 11.0)
        .map(|a| Point3::new(2.0 * a.cos(), a.sin(), 0.0))
        .collect();
    let plain = PeriodicNurbs3::interpolate(&points).unwrap();
    let forward = plain.fixture_at(Dual64::constant);
    for c in [forward.reversed(), forward] {
        for turns in [0.0, 1.0, 3.0, -5.0] {
            let (t0, t1) = (
                Dual64::new(turns + 0.137, 0.9),
                Dual64::new(turns + 0.781, -1.7),
            );
            let carrier = Curve3::Periodic(Arc::new(c.clone()));
            let (start, end) = (carrier.eval(t0), carrier.eval(t1));
            let spec = EdgeCurveSpec {
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: t0,
                param_end: t1,
                description: EdgeDescriptionSpec::chart(SurfaceKey::default()),
            };
            let edge = EdgeCurve::attach(
                spec,
                start,
                end,
                |_| {
                    Ok(Surface::Plane {
                        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    })
                },
                ReachBounds::exact(geom_core::test_support::fixture_lever(Dual64::one())),
                Band::linear(Tol::witness()).unwrap(),
                None,
                &[],
            )
            .unwrap();
            let Curve3::Nurbs(view) = edge.carrier() else {
                panic!("an edge on a loop is read on its view");
            };
            let (a, b) = view.knot_values().domain();
            assert_eq!((a.value, a.deriv), (t0.value, t0.deriv));
            assert_eq!((b.value, b.deriv), (t1.value, t1.deriv));
            let poles = view.control();
            for (pole, vertex) in [(poles[0], start), (poles[poles.len() - 1], end)] {
                assert!(vertex.x.deriv.abs() + vertex.y.deriv.abs() > 0.1);
                for (p, v) in [(pole.x, vertex.x), (pole.y, vertex.y), (pole.z, vertex.z)] {
                    assert!(
                        (p.value - v.value).abs() < 1e-13 && (p.deriv - v.deriv).abs() < 1e-11,
                        "{turns} turns off: the pole {p:?}, the vertex {v:?}"
                    );
                }
            }
        }
    }
}
