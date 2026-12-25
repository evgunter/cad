//! **A body whose flat wall's chart runs a distance in band past each of
//! its seams**, through the doors that read a stored seam column: the
//! mint, tier 3, the measure, the operations and the mesh.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::semicircle_wall::{
    arc_wall, band, in_band, semicircle_prism, tol, wall_half_edges,
};
use geom::Surface;
use geom_brep::{CurveSelector, EdgeDescriptionSpec, Structural};
use geom_core::Point3;
use std::sync::Arc;
use topo::construction::{Construct as _, Rechart, Redescription};
use topo::{Body, EulerOpError, FaceKey, LeafBody as _, Pcurve};

/// Which wall's chart a seam's description names.
#[derive(Clone, Copy, Debug)]
enum Stated {
    OnTheWall,
    OnItsNeighbour,
}

/// The prism's flat wall on `y = 0`, its chart stretched `past` metres
/// beyond each seam, and each edge the wall described restated on the
/// stretched chart: a seam on the column it lies on, `past` metres inside.
fn wider(
    body: &Body<f64>,
    past: f64,
    stated: Stated,
) -> Result<(Body<f64>, FaceKey), EulerOpError> {
    let arc = arc_wall(body);
    let (flat, net) = body
        .faces()
        .filter(|(f, _)| *f != arc)
        .find_map(|(f, _)| match body.face_surface(f) {
            Ok(Surface::Nurbs(n)) if n.control().iter().all(|p| p.y == 0.0) => {
                Some((f, Arc::clone(n)))
            }
            _ => None,
        })
        .expect("the prism has a flat wall on y = 0");
    let xs = || net.control().iter().map(|p| p.x);
    let (x0, x1) = (
        xs().fold(f64::INFINITY, f64::min),
        xs().fold(f64::NEG_INFINITY, f64::max),
    );
    let (centre, half) = (0.5 * (x0 + x1), 0.5 * (x1 - x0));
    let stretch = (half + past) / half;
    let chart = net.map_points(|p| Point3::new(centre + (p.x - centre) * stretch, p.y, p.z));
    let charts = vec![Rechart::new(
        Surface::Nurbs(Arc::new(chart)),
        flat,
        body.get_face(flat).unwrap().sense,
    )];
    let own = body.get_face(flat).unwrap().surface;
    let inset = past / (2.0 * (half + past));
    // A shared row is a side of each chart, so a seam that is no longer one
    // is stated as its image on one of its walls.
    let restated = body
        .carried_redescriptions(&charts)
        .unwrap()
        .into_iter()
        .map(|(edge, spec)| {
            let EdgeDescriptionSpec::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(row)),
            } = &spec
            else {
                panic!("the wall's seams are shared rows: {spec:?}")
            };
            if past == 0.0 {
                return (edge, spec);
            }
            let [a, b] = pair.keys();
            let other = if a == own { b } else { a };
            let surface = match stated {
                Stated::OnTheWall => own,
                Stated::OnItsNeighbour => other,
            };
            let mut image = row.image_on(*pair, surface).unwrap().clone();
            if surface == own {
                let Pcurve::IsoLine { line, .. } = &mut image else {
                    panic!("a seam is a column: {image:?}")
                };
                line.value = inset + line.value * (1.0 - 2.0 * inset);
            }
            let spec = EdgeDescriptionSpec::Chart {
                surface,
                image: Some(Box::new(image)),
                wrap: false,
                declared: None,
            };
            (edge, spec)
        });
    let specs = Redescription::keeping_curves(restated);
    let mut out = body.clone();
    // Lifts RechartUnvouched: an edge the neighbour alone describes names no
    // chart of this wall, whose rows the mint derives, which is the subject.
    out.lifting_rechart_refusals_for_tests(|out| {
        out.set_face_surfaces_describing(charts, &specs, tol())
    })?;
    Ok((out, flat))
}

/// The rows on `wall`, tier 3, the embedding, the measure, the mesh and
/// four operations with a box, each at its closed form.
fn holds(what: &str, body: Body<f64>, wall: FaceKey, column: f64) {
    for h in wall_half_edges(&body, wall) {
        let mut minted = body.clone();
        topo::mint_pcurves(&mut minted, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let Some(Pcurve::IsoLine { line, .. }) = minted.pcurve(h).map(|c| c.pcurve()) else {
            panic!("{what}: a line of the chart: {:?}", minted.pcurve(h))
        };
        if line.axis == geom_brep::ChartAxis::U {
            let off = line.value.min(1.0 - line.value);
            assert!((off - column).abs() < 1e-15, "{what}: {off:e} from a side");
        }
    }
    let rest =
        topo::finish(topo::Built::of(body), tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let embedded = topo::clearance::embedded(
        &rest.geometric(),
        rest.faces().map(|(f, _)| f).collect(),
        band(),
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    )
    .verdict;
    assert!(
        matches!(embedded, topo::clearance::Embedding::Embedded),
        "{what}: {embedded:?}"
    );
    let prism = 4.0 + core::f64::consts::FRAC_PI_2;
    let measured = |of: &str, b: &topo::AtRestBody<f64>, want: f64| {
        let m = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
            .unwrap_or_else(|e| panic!("{what}, {of}: {e:?}"))
            .enclosure;
        assert!(
            (m.volume - want).abs() <= m.volume_pad && m.volume_pad < 1e-5,
            "{what}, {of}: {} ± {:e}, not {want}",
            m.volume,
            m.volume_pad
        );
    };
    measured("alone", &rest, prism);
    let mesh = mesh::tessellate(&rest, 1e-2, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&mesh),
        Ok(()),
        "{what}: its mesh"
    );
    // A box through the wall away from its seams, and one over a seam.
    for (which, x, joined, left) in [
        ("through the wall", (0.5, 1.5), 0.25, 0.25),
        ("over a seam", (-0.5, 0.5), 0.375, 0.125),
    ] {
        let brick = topo::test_support::finished(
            "a box",
            topo::test_support::brick::<f64>(x, (-0.5, 0.5), (0.25, 0.75), tol()),
            tol(),
        );
        for (op, got, want) in [
            ("with", topo::union(&rest, &brick, tol()), prism + joined),
            ("less", topo::subtract(&rest, &brick, tol()), prism - left),
        ] {
            let of = format!("{op} a box {which}");
            let got = got.unwrap_or_else(|e| panic!("{what}, {of}: {e:?}"));
            measured(&of, &got.body().expect("a body").body, want);
        }
    }
}

/// **A wall whose chart runs in band past its seams is the wall it was**
/// at every door, whichever wall's chart the seams are stated on. Red if a
/// column in band of its chart's side is refused at the describing door, or
/// takes a general image.
#[test]
fn a_wall_in_band_wider_than_its_face_answers_as_it_did() {
    let body = semicircle_prism::<f64>();
    for stated in [Stated::OnTheWall, Stated::OnItsNeighbour] {
        let what = format!("stated {stated:?}");
        let (body, wall) =
            wider(&body, in_band(), stated).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        holds(&what, body, wall, in_band() / (2.0 * (1.0 + in_band())));
    }
}

/// **A seam under the band's zero inside its chart's side is stated on
/// that chart** at every distance, as one in band of the side is.
#[test]
fn a_seam_under_the_bands_zero_inside_a_side_is_stated_on_its_chart() {
    let body = semicircle_prism::<f64>();
    let refused: Vec<_> = [0.3, 0.45, 0.55, 0.7, 0.95]
        .into_iter()
        .filter_map(|share| {
            wider(&body, share * band().zero(), Stated::OnTheWall)
                .err()
                .map(|e| (share, e))
        })
        .collect();
    assert!(refused.is_empty(), "in zeros of the band: {refused:?}");
}
