//! Review probe for PR 9222 (reviewer scratch, not a suite row).
#![allow(clippy::unwrap_used, clippy::print_stdout, missing_docs, dead_code)]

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
        Err(Unread::EveryPoint { .. }) => "every-point".to_owned(),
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


fn boxed(p: Point3<f64>, r: f64) -> Point3<Interval> {
    let w = |x: f64| Interval::from_bounds(x - r, x + r);
    Point3::new(w(p.x), w(p.y), w(p.z))
}

/// One line per case, for a main-against-head diff.
#[test]
fn diff_place_on_boundary() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let tau = core::f64::consts::TAU;
    let axes = [
        ("z", Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        ("tilt", Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, -1.0, 0.0)),
    ];
    for (name, axis, u) in axes {
        let an = axis * (1.0 / axis.norm());
        let un = u * (1.0 / u.norm());
        for o in [0.0, 1.0, 1e3, 1e6, 1e9] {
            let centre = Point3::new(o, -o, o);
            for (r, h) in [(3.0, 4.0), (0.05, 0.05), (3.0, 0.0), (1e-10, 0.0), (2e-9, 0.0), (5e-9, 3e-9), (1e-3, 0.0), (1e-3, 2e-9)] {
                for arc in [(0.5, 2.0), (tau - 0.5, tau + 1.0), (-1.0, 1.0)] {
                    for rho in [0.0, 1e-300, 1e-17, 1e-13, 1e-9, 1e-6, 1e-3] {
                        let x = centre + an * h + un * rho;
                        let (e, ei) = arcs(centre, axis, u, r, arc);
                        let a = read(e, x, band);
                        println!("CASE {name} o={o:e} r={r:e} h={h:e} arc={arc:?} rho={rho:e} f64: {a:?}");
                        for half in [0.0, 1e-12, 1e-10, 1e-3] {
                            let xi = if half == 0.0 { thin(x) } else { boxed(x, half) };
                            let b = read(ei.clone(), xi, band);
                            // strip the parameter bracket: only kind and log
                            let kind = b.0.split(' ').next().unwrap().to_owned();
                            println!("CASE {name} o={o:e} r={r:e} h={h:e} arc={arc:?} rho={rho:e} box±{half:e}: ({kind:?}, {:?})", b.1);
                        }
                    }
                }
            }
        }
    }
}
