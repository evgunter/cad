//! Review probe for PR 9222 (reviewer scratch, not a suite row).
#![allow(clippy::unwrap_used, clippy::print_stdout, missing_docs)]

use geom::Curve3;
use geom_brep::chart_singularity::{FaceLoop, Lies, Unread, place_on_boundary, traversal_corners};
use geom_brep::props::LoopEdge;
use geom_core::lift::Embed;
use geom_core::{Band, Decide, Interval, Point3, Real, Sign, Size, Vec3};

fn thin(p: Point3<f64>) -> Point3<Interval> {
    Point3::new(
        Interval::from_f64(p.x),
        Interval::from_f64(p.y),
        Interval::from_f64(p.z),
    )
}

fn read<T: Decide>(
    e: LoopEdge<T>,
    x: Point3<T>,
    band: Band,
) -> (String, Vec<(&'static str, Sign)>) {
    let edges = [e];
    let corners = traversal_corners(&edges);
    let loops = [FaceLoop {
        edges: &edges,
        corners: &corners,
    }];
    let (got, rec) = geom_core::k_stats::detached(|| place_on_boundary(&loops, x, band));
    let name = match got {
        Ok(None) => "off".to_owned(),
        Ok(Some(Lies::AtVertex { .. })) => "at-vertex".to_owned(),
        Ok(Some(Lies::InsideEdge { t, .. })) => format!("inside-edge {:?}", t.structure_bracket()),
        Ok(Some(_)) => "other".to_owned(),
        Err(Unread::Boundary { .. }) => "in-band".to_owned(),
        Err(Unread::Carrier { .. }) => "carrier-unsettled".to_owned(),
        Err(_) => "err-other".to_owned(),
    };
    let logged = rec
        .recorded()
        .verdicts
        .iter()
        .map(|v| (v.predicate, v.sign))
        .collect();
    (name, logged)
}

fn arcs(
    centre: Point3<f64>,
    axis: Vec3<f64>,
    u: Vec3<f64>,
    radius: f64,
    (t0, t1): (f64, f64),
) -> (LoopEdge<f64>, LoopEdge<Interval>) {
    let c = Curve3::circle(centre, axis, Size::fixture(radius), u);
    let ci = c.map_scalar(Embed);
    (
        LoopEdge::hand_built(c, t0, t1, true, 0, 1),
        LoopEdge::hand_built(ci, Interval::from_f64(t0), Interval::from_f64(t1), true, 0, 1),
    )
}

/// Points on and a hair off an edge circle's axis: do the lanes record alike?
#[test]
fn probe_lanes_near_an_edge_circles_axis() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let tau = core::f64::consts::TAU;
    let axes = [
        ("z", Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        ("tilt", Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, -1.0, 0.0)),
    ];
    let (mut parts, mut total) = (0, 0);
    for (name, axis, u) in axes {
        let an = axis * (1.0 / axis.norm());
        let un = u * (1.0 / u.norm());
        for o in [0.0, 1.0, 1e3, 1e6, 1e9] {
            let centre = Point3::new(o, -o, o);
            for (r, h) in [(3.0, 4.0), (0.05, 0.05), (3.0, 0.0)] {
                for arc in [(0.5, 2.0), (tau - 0.5, tau + 1.0), (-1.0, 1.0)] {
                    for rho in [0.0, 1e-300, 1e-160, 1e-30, 1e-17, 1e-16, 1e-15, 1e-13, 1e-9, 1e-6] {
                        let x = centre + an * h + un * rho;
                        let (e, ei) = arcs(centre, axis, u, r, arc);
                        let eq = (e.carrier.equidistant(x), ei.carrier.equidistant(thin(x)));
                        let a = read(e, x, band);
                        let b = read(ei, thin(x), band);
                        total += 1;
                        let alike = a.1 == b.1 && a.0.split(' ').next() == b.0.split(' ').next();
                        if !alike {
                            parts += 1;
                        }
                        if !alike || rho == 0.0 {
                            println!(
                                "{name} o={o:e} r={r} h={h} arc={arc:?} rho={rho:e} eq={eq:?} {}\n   f64: {a:?}\n   box: {b:?}",
                                if alike { "alike" } else { "LANES-PART" }
                            );
                        }
                    }
                }
            }
        }
    }
    println!("PARTS={parts} of {total}");
}

/// A circle within the band of a point on its axis: which answers, the vertex or the edge?
#[test]
fn probe_tiny_circle_in_band() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    for r in [1e-10, 5e-10, 9.9e-10, 1e-9, 2e-9, 5e-9, 9e-9, 1.1e-8, 1e-7] {
        for h in [0.0, 5e-10, 3e-9] {
            let x = Point3::new(1.0, 2.0, 3.0 + h);
            let (e, ei) = arcs(
                Point3::new(1.0, 2.0, 3.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                r,
                (0.5, 2.0),
            );
            let a = read(e, x, band);
            let b = read(ei, thin(x), band);
            println!("r={r:e} h={h:e}\n   f64: {a:?}\n   box: {b:?}");
        }
    }
}
