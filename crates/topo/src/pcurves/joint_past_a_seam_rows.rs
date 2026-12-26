//! **A joint whose exit lies past the domain of a closed channel** is read
//! where the exit's own copy is: an image across a seam ends past the knot
//! domain, and a gap in band there is in band, as it is inside.

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_brep::Pcurve;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Tol};

use super::{ChartPeriods, DescribedChart, PcurveMintError, PinMiss, decide_plain_joint};
use crate::test_support_closed_wall::{barrel, barrel_solid_stated_off};

/// A sheet over a loop through the origin, closed in `u`.
fn loop_sheet() -> NurbsSurface<f64> {
    let unit = |d: usize| {
        let knots = [vec![0.0; d + 1], vec![1.0; d + 1]].concat();
        KnotVector::clamped(knots, d).unwrap()
    };
    let control = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.0)]
        .into_iter()
        .flat_map(|(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
        .collect();
    NurbsSurface::new(unit(3), unit(1), control, vec![1.0; 8]).unwrap()
}

#[test]
fn a_gap_in_band_past_the_seam_is_undecided_as_it_is_inside() {
    let band = Band::linear(Tol::witness()).unwrap();
    let net = loop_sheet();
    let surface = Surface::Nurbs(Arc::new(net.clone()));
    for (exit, entry, at) in [
        (0.3, 0.3, 0.3),
        (0.3, 1.3, 0.3),
        (1.3, 0.3, 0.3),
        (1.3, 1.3, 0.3),
        (-0.2, 0.8, 0.8),
    ] {
        let image =
            Pcurve::iso_line_for_tests([entry + 1.5 * band.zero(), 0.5], [0.0, 0.1]).unwrap();
        let got = decide_plain_joint(
            DescribedChart::of(&surface),
            &image,
            0.0,
            Point2::new(exit, 0.5),
            net.eval(at, 0.5),
            ChartPeriods::of(&surface, band),
            band,
        );
        assert!(
            matches!(got, Err(PinMiss::Escalated(..))),
            "from {exit} to {entry}: {got:?}"
        );
    }
}

/// Two certified images some 1.4 ε apart where they join, past the seam.
#[test]
fn a_body_whose_images_part_in_band_past_the_seam_is_not_called_torn() {
    let tol = Tol::witness();
    let off = 0.7 * tol.eps() / std::f64::consts::TAU;
    let got = barrel_solid_stated_off(&barrel(1.0, 0.0), (0.2, 0.7), (off, off), tol);
    assert!(
        matches!(got, Err(PcurveMintError::Escalated { .. })),
        "{:?}",
        got.map(|_| "a body")
    );
}

/// The section certificate refuses a spline face before it walks its loops,
/// so no spline joint's refusal reaches a Boolean's reading of a torn face.
#[test]
fn a_spline_face_is_refused_before_its_joints_are_walked() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let body = crate::test_support_closed_wall::barrel_solid(&barrel(1.0, 0.0), (0.2, 0.7), tol);
    let mut walls = 0;
    for (face, _) in body.faces() {
        let surface = body.proven_face(face).surface().unwrap().clone();
        if !matches!(surface, Surface::Nurbs(_)) {
            continue;
        }
        walls += 1;
        let got = crate::boolean::ChartCache::default().describes(
            crate::Operand::A,
            &body,
            face,
            &surface,
            band,
        );
        assert!(
            matches!(
                got,
                Err(crate::BooleanError::ClassificationInvariant { what })
                    if what.contains("or a spline")
            ),
            "{face:?}"
        );
    }
    assert_eq!(walls, 2);
}
