//! **The ring lane beside an island's edge on a wall twenty times as long
//! as it is wide** ([`super::RingWall`]), whose paths run on the wall shrunk
//! to its shorter semi-axis.
//!
//! The image shortens a distance round the section by up to the ratio of
//! the semi-axes and keeps one along the axis. So a gap that the wall
//! decides may read zero, or in band, on the image; nothing may be taken
//! from that but that the path says nothing.

use super::*;
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::Tol;

const LONG: f64 = 20.0;

/// The wall, twenty by one, on a frame off the world's axes.
fn wall() -> geom::Surface<f64> {
    let third = |x: f64, y: f64, z: f64| Vec3::new(x / 3.0, y / 3.0, z / 3.0);
    geom::Surface::EllipticCylinder {
        frame: geom::Frame::new(
            Point3::new(0.5, -1.0, 2.0),
            third(2.0, 2.0, 1.0),
            third(1.0, -2.0, 2.0),
        ),
        section: geom::SectionAxes::fixture(LONG, 1.0, Tol::witness()),
    }
}

/// The section at the height `v`, whose parameter is the chart's `u`.
fn rim(surface: &geom::Surface<f64>, v: f64) -> geom::Curve3<f64> {
    let geom::Surface::EllipticCylinder { frame, section } = *surface else {
        unreachable!("the wall is elliptic")
    };
    let (n, x) = (frame.axis(), frame.u_ref());
    let at = geom::Frame::new(frame.origin() + n * v, n, x);
    geom::Curve3::Ellipse(section.ellipse(&at))
}

/// What the lane's paths to a point say of an island `[u0, u1] × [0.3, 0.7]`
/// round the wall: whether it holds the point, one answer for each path that
/// says anything.
fn said(
    surface: &geom::Surface<f64>,
    (u0, u1): (f64, f64),
    (u, v): (f64, f64),
    band: Band,
) -> Vec<bool> {
    let ring = RingWall::of(surface).unwrap();
    let axis = surface.frame().unwrap().axis_unit();
    let ruling = |u: f64| geom::Curve3::line(surface.eval(u, 0.0), axis);
    let arcs: Vec<_> = [
        (rim(surface, 0.3), (u0, u1)),
        (rim(surface, 0.7), (u0, u1)),
        (ruling(u0), (0.3, 0.7)),
        (ruling(u1), (0.3, 0.7)),
    ]
    .into_iter()
    .map(|(curve, span)| ring.closed_form_arc(&curve, span, band).unwrap().unwrap())
    .collect();
    let to = ring.point(surface.eval(u, v));
    // Points out of the island, at no height or azimuth of its corners.
    [(u + 2.0, -0.6), (u - 1.7, 1.4), (u + PI, 0.45)]
        .into_iter()
        .flat_map(|(u, v)| {
            let from = ring.point(surface.eval(u, v));
            ring.carrier.paths((from, to), band).unwrap_or_default()
        })
        .filter_map(|path| path.parity(&arcs, None, band).ok().flatten())
        .collect()
}

/// **A gap that only the wall decides is taken for nothing.** Points stand
/// beside an edge of the island, `gap` round the section from it, at the
/// flat of the section, where the image is twenty times shorter than the
/// wall, and at its sharp end, where the two are alike.
///
/// - No path ever says the wrong side.
/// - Under the wall's own ε none says a side.
/// - Where the image reads a gap in its zero or its band, though the wall's
///   is past the band, none says a side either.
/// - Where both decide, they say the right one.
///
/// Mutant: the image at the longer semi-axis, whose gaps at the sharp end are
/// twenty times the wall's, so a point on the edge to within ε is given a
/// side.
#[test]
fn a_gap_that_only_the_wall_decides_says_no_side() {
    let tol = Tol::witness();
    let (eps, band) = (tol.eps(), Band::linear(tol).unwrap());
    let surface = wall();
    // The speed of the section in `u` there, on the wall; on the image it is
    // one everywhere.
    for (edge, speed) in [(FRAC_PI_2, LONG), (0.0, 1.0)] {
        for side in [1.0, -1.0] {
            for k in [0.5, 5.0, 15.0, 40.0, 150.0, 4000.0] {
                let gap = k * eps;
                let point = (edge + side * gap / speed, 0.5);
                let out = said(&surface, (edge - 0.3, edge), point, band);
                let what = format!("{k} ε {side} of the edge at {edge}: {out:?}");
                let inside = side < 0.0;
                assert!(out.iter().all(|&o| o == inside), "{what}: the wrong side");
                // What the image reads of the gap, in ε.
                let read = k / speed;
                if read < 9.0 {
                    assert!(out.is_empty(), "{what}: a side from a gap in its band");
                }
                if read > 20.0 {
                    assert!(!out.is_empty(), "{what}: no side");
                }
            }
        }
    }
}
