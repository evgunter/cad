//! Scratch, never merged: what main records after a cut through a line touch.
#![allow(clippy::unwrap_used, clippy::panic)]
use crate::line_contact_support::{circle, rect, tol};
use core::f64::consts::PI;
use geom_core::{Point3, Vec3};
use profile::SketchPlane;
use sweep::test_support::{extruded, sketch_from_axes};
use topo::{AtRestBody, Body, BooleanResult, Built, ContactKind};

fn done(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(Built::of(body), tol()).unwrap()
}

#[test]
fn probe_line_touch_on_main() {
    let xy = |z: f64| SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let disc = |x: f64| {
        done(extruded(
            xy(0.0),
            vec![circle((x, 0.0), 1.0, PI / 2.0)],
            1.0,
            tol(),
        ))
    };
    let block = |r: [f64; 4], z: f64, h: f64| {
        done(extruded(
            xy(z),
            vec![rect(r[0], r[1], r[2], r[3])],
            h,
            tol(),
        ))
    };
    let at = sketch_from_axes(
        Point3::new(0.5, 0.0, 0.0),
        Vec3::unit_y(),
        Vec3::unit_z(),
        tol(),
    );
    let bore = done(extruded(
        at,
        vec![circle((0.01, 0.5), 0.1, 0.3)],
        1.0,
        tol(),
    ));
    let Ok(BooleanResult::Body(two)) = topo::union(&disc(0.0), &disc(2.0), tol()) else {
        panic!("two discs");
    };
    let mut out = String::new();
    for (what, tool) in [
        ("tops", block([-3.0, -3.0, 3.0, 3.0], 0.6, 1.0)),
        ("slab", block([-3.0, -3.0, 3.0, 3.0], 0.45, 0.1)),
        (
            "block round the end",
            block([0.9, -0.1, 1.1, 0.12], 0.7, 0.9),
        ),
        ("bore across the line", bore),
    ] {
        match topo::subtract(&two.body, &tool, tol()) {
            Ok(BooleanResult::Body(r)) => {
                out += &format!("PROBE {what}: built\n");
                for k in r.contacts().kinds() {
                    out += &format!("PROBE   {k:?}");
                    if let ContactKind::EdgeEdge(a, b) = k {
                        for e in [a, b] {
                            let c = r.body.get_edge(e).unwrap().curve;
                            let c = r.body.get_curve_geom(c).unwrap().certified().unwrap();
                            out += &format!(" z={:.3}", c.carrier().eval(c.params().0).z);
                        }
                    }
                    out += "\n";
                }
            }
            e => {
                out += &format!(
                    "PROBE {what}: {}\n",
                    format!("{e:?}").chars().take(300).collect::<String>()
                )
            }
        }
    }
    panic!("{out}");
}
