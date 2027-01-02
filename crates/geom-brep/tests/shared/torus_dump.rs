//! A torus face's record as `scripts/oracles/torus_face_mpmath.py` reads it:
//! what the two suites that hold torus faces against it write beside their
//! own readings. It holds stored values alone and no reading, so neither
//! suite's reference rests on a step of the other's.

use geom::{Curve3, Surface};
use geom_brep::props::LoopEdge;
use geom_core::{Point3, Vec3};

pub(crate) fn triple([x, y, z]: [f64; 3]) -> String {
    format!("[{x:?},{y:?},{z:?}]")
}

pub(crate) fn point(p: Point3<f64>) -> String {
    triple([p.x, p.y, p.z])
}

pub(crate) fn vector(v: Vec3<f64>) -> String {
    triple([v.x, v.y, v.z])
}

/// The record's fields: its torus or spindle sheet, its loops' stored edges,
/// and the point `about` that its flux is read about.
#[allow(clippy::disallowed_methods)]
pub(crate) fn torus_record(
    name: &str,
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
    about: Point3<f64>,
) -> String {
    let (frame, (major, minor)) = match surface {
        Surface::Torus { frame, ring } => (frame, (ring.major_radius(), ring.minor_radius())),
        Surface::Spindle { frame, sheet } => (frame, sheet.radii()),
        _ => unreachable!("a torus or a spindle sheet"),
    };
    // The level a sheet's loop leaves each edge at where it ends at an apex.
    let edges = |l: &Vec<LoopEdge<f64>>| {
        let each: Vec<String> = l
            .iter()
            .map(|e| {
                let Curve3::Circle(c) = e.carrier else {
                    unreachable!("every edge is a circle")
                };
                let ends = e.vertex_points().map_or("null".to_owned(), |(a, b)| {
                    format!("[{},{}]", point(a), point(b))
                });
                let apex = e.lifted.map_or("null".to_owned(), |l| format!("{:?}", l.exit));
                format!(
                    "{{\"ends\":{ends},\"apex\":{apex},\"c\":{},\"n\":{},\"x\":{},\"rad\":{:?},\"t0\":{:?},\"t1\":{:?},\"forward\":{}}}",
                    point(c.frame().origin()),
                    vector(c.frame().axis()),
                    vector(c.frame().u_ref()),
                    c.radius(),
                    e.t0,
                    e.t1,
                    e.forward
                )
            })
            .collect();
        format!("[{}]", each.join(","))
    };
    format!(
        "\"name\":{name:?},\"c\":{},\"k\":{},\"R\":{major:?},\"r\":{minor:?},\"loops\":[{}],\"about\":{}",
        point(frame.origin()),
        vector(frame.axis()),
        loops.iter().map(edges).collect::<Vec<_>>().join(","),
        point(about)
    )
}
