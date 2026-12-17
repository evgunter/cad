//! Scratch measurement (cylinder-shape lane): prints each strip's
//! stored data and readings as JSON lines for an mpmath reference.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::tol::band;
use crate::shared::topo::edge;
use geom::{Curve3, Surface};
use geom_brep::props::{LoopEdge, curved_face_loops, face_anchor, loop_vector_area};
use geom_core::{Bounds, Interval, Point3, Real, Vec3};

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// A `w × h` strip of the radius-`r` cylinder, its middle at `at`, the
/// axis origin `lift` along the axis from the strip's foot, the local
/// frame turned by `angle` about `about`.
#[allow(clippy::type_complexity)]
pub(crate) fn strip(
    r: f64,
    (w, h): (f64, f64),
    at: Vec3<f64>,
    about: Vec3<f64>,
    angle: f64,
    lift: f64,
) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
    let n = about / about.norm();
    let a = turn(v3(0.0, 0.0, 1.0), n, angle);
    let x = turn(v3(1.0, 0.0, 0.0), n, angle);
    let y = a.cross(x);
    let o = p3(0.0, 0.0, 0.0) + at - x * r - a * lift;
    let surface = Surface::Cylinder {
        frame: geom::Frame::new(o, a, x),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let (u0, u1) = (-0.5 * w / r, 0.5 * w / r);
    let (v0, v1) = (lift, lift + h);
    let rim = |v: f64, s: f64, e: f64, t0: u32, t1: u32| {
        edge(
            Curve3::circle(o + a * v, a, geom_core::Size::fixture(r), x),
            s,
            e,
            t0,
            t1,
        )
    };
    let ruling = |u: f64, s: f64, e: f64, t0: u32, t1: u32| {
        edge(
            Curve3::line(
                o + (x * u.cos() + y * u.sin()) * r,
                geom::stated_direction(a),
            ),
            s,
            e,
            t0,
            t1,
        )
    };
    let edges = vec![
        rim(v0, u0, u1, 0, 1),
        ruling(u1, v0, v1, 1, 2),
        rim(v1, u1, u0, 2, 3),
        ruling(u0, v1, v0, 3, 0),
    ];
    (surface, edges)
}

fn arr(p: Vec3<f64>) -> String {
    format!("[{:e},{:e},{:e}]", p.x, p.y, p.z)
}

#[test]
#[ignore = "scratch measurement"]
fn measure_cylinder_strips() {
    let origin = Point3::origin();
    for &(placed, lift, moved) in &[
        (false, 0.0, 600.0),
        (true, 0.0, 600.0),
        (true, 1e4, 600.0),
        (true, 2e5, 600.0),
        (true, 0.0, 0.0),
        (true, 2e5, 0.0),
    ] {
        for &r in &[10.0, 250.0, 2500.0, 12500.0] {
            let (at, about, angle) = if placed {
                (v3(moved, 0.0, 0.0), v3(1.0, 2.0, 3.0), 1.3)
            } else {
                (v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.0)
            };
            let (surface, edges) = strip(r, (1.0, 1.0), at, about, angle, lift);
            let Surface::Cylinder { frame, .. } = surface else {
                unreachable!()
            };
            let f = curved_face_loops(&surface, &[&edges], true, band());
            let isurf = surface.map_scalar(geom_core::lift::Embed);
            let iedges: Vec<LoopEdge<Interval>> = edges
                .iter()
                .map(|e| {
                    LoopEdge::hand_built(
                        e.carrier.map_scalar(geom_core::lift::Embed),
                        Interval::from_f64(e.t0),
                        Interval::from_f64(e.t1),
                        e.forward,
                        0,
                        0,
                    )
                })
                .collect();
            let fi = curved_face_loops(&isurf, &[&iedges], true, band());
            let ianchor = face_anchor(iedges.iter().map(LoopEdge::traversal_start)).unwrap();
            let iva = loop_vector_area(&iedges, ianchor.lever).unwrap();
            let ia = ianchor.from(Point3::origin());
            let lever_width = [ia.x * iva.x, ia.y * iva.y, ia.z * iva.z]
                .iter()
                .map(|t| t.hi() - t.lo())
                .sum::<f64>();
            let anchor = face_anchor(edges.iter().map(LoopEdge::traversal_start)).unwrap();
            let va = loop_vector_area(&edges, anchor.lever).unwrap();
            let rims: Vec<String> = edges
                .iter()
                .filter_map(|e| match e.carrier {
                    Curve3::Circle(c) => Some(format!(
                        "{{\"c\":{},\"x\":{},\"t0\":{:e},\"t1\":{:e},\"fwd\":{}}}",
                        arr(c.frame().origin() - origin),
                        arr(c.u_ref()),
                        e.t0,
                        e.t1,
                        e.forward
                    )),
                    _ => None,
                })
                .collect();
            let (flux, area) = f
                .as_ref()
                .map_or((f64::NAN, f64::NAN), |c| (c.flux, c.area));
            let (ilo, ihi, alo, ahi) = fi
                .as_ref()
                .map_or((f64::NAN, f64::NAN, f64::NAN, f64::NAN), |c| {
                    (c.flux.lo(), c.flux.hi(), c.area.lo(), c.area.hi())
                });
            println!(
                "JSON {{\"placed\":{placed},\"lift\":{lift:e},\"R\":{r:e},\"o\":{},\"k\":{},\"x\":{},\"rims\":[{}],\"lever\":{},\"offset\":{},\"va\":{},\"flux\":{flux:e},\"area\":{area:e},\"iflux\":[{ilo:e},{ihi:e}],\"iarea\":[{alo:e},{ahi:e}],\"err\":\"{:?}\",\"ierr\":\"{:?}\",\"lever_width\":{lever_width:e}}}",
                arr(frame.origin() - origin),
                arr(frame.axis_unit().get()),
                arr(frame.u_ref()),
                rims.join(","),
                arr(anchor.lever - origin),
                arr(anchor.offset),
                arr(va),
                f.as_ref().err(),
                fi.as_ref().err(),
            );
        }
    }
}
