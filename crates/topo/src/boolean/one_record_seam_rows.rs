//! Rows on an edge between two faces of one spline record
//! (`one_record_reading`, through [`describe_edges`]): the generator that
//! parts a closed wall's two faces rests in the wall's chart by the
//! record's key, and its first order is still read, each side on its own
//! image.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeDescription, FaceSense, Pcurve, PcurveCache};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Tol};

use super::describe_edges;
use crate::entity::EdgeKey;
use crate::merge_faces::{DescribeRefusal, EdgeDescribeFailure};
use crate::test_support::{barrel, barrel_solid, straight_barrel};
use crate::{Body, SurfaceKey};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `wall`'s solid cut at `a` and 0.7, and its generator at `a`.
fn cut_at(wall: &NurbsSurface<f64>, a: f64) -> (Body<f64>, EdgeKey, SurfaceKey) {
    let body = barrel_solid(wall, (a, 0.7), Tol::witness());
    let foot = wall.eval(a, 0.5);
    let (edge, wall_key) = body
        .edges()
        .find_map(|(e, data)| {
            let sides = crate::readback::edge_sides_of(&body, e, data);
            let (s1, s2) = sides.surfaces();
            let middle = body.edge(e)?.certified()?.mid_point();
            (s1 == s2 && (middle - foot).norm() < 1e-6).then_some((e, s1))
        })
        .expect("the generator between the wall's two faces");
    (body, edge, wall_key)
}

fn describe(body: &mut Body<f64>, edge: EdgeKey) -> Result<(), DescribeRefusal> {
    describe_edges(body, [edge], &[], band(), Tol::witness())
}

/// Whether `edge` rests in the chart of `wall`.
fn in_chart(body: &Body<f64>, edge: EdgeKey, wall: SurfaceKey) -> bool {
    let curve = body.edge(edge).unwrap().certified().unwrap();
    matches!(curve.description(), EdgeDescription::Chart(c) if c.surface == wall)
}

/// The straight wall, or one whose section has a corner at `u = 0.25`,
/// `out` of its radius beyond the smooth one: a knot of full multiplicity
/// there, its control point moved out along the radius.
fn cornered(out: f64) -> NurbsSurface<f64> {
    let at = 0.25;
    let inserted = straight_barrel().insert_knot_u(at, 1).unwrap();
    let on = [0.0, 0.5, 1.0].map(|v| inserted.eval(at, v));
    let mut moved = 0;
    let control = inserted
        .control()
        .iter()
        .map(|p| {
            let there = on.iter().any(|q| (*p - *q).norm() < 1e-9);
            moved += usize::from(there);
            let scale = if there { 1.0 + out } else { 1.0 };
            Point3::new(scale * p.x, scale * p.y, p.z)
        })
        .collect();
    assert_eq!(moved, 3, "the knot's own column of control");
    NurbsSurface::new(
        inserted.knot_values_u().clone(),
        inserted.knot_values_v().clone(),
        control,
        inserted.weights().to_vec(),
    )
    .unwrap()
}

/// **The generator between a closed wall's two faces is described in the
/// wall's chart**, inside a knot cell and on a knot the wall is smooth
/// across, on a straight wall and a bulging one.
#[test]
fn a_walls_own_generator_rests_in_its_chart() {
    for (name, wall) in [
        ("straight", straight_barrel()),
        ("bulging", barrel(1.0, 0.0)),
    ] {
        for a in [0.2, 0.25] {
            let (mut body, edge, key) = cut_at(&wall, a);
            let got = describe(&mut body, edge);
            assert!(got.is_ok(), "{name}, cut at {a}: {got:?}");
            assert!(in_chart(&body, edge, key), "{name}, cut at {a}");
        }
    }
}

/// **A generator on a knot of full multiplicity refuses at its crease**,
/// where the wall turns a corner there and where it is smooth across it:
/// the chart states no one normal on that line.
#[test]
fn a_generator_on_a_crease_line_refuses() {
    for out in [0.1, 0.0] {
        let (mut body, edge, _) = cut_at(&cornered(out), 0.25);
        let got = describe(&mut body, edge);
        assert!(
            matches!(
                got,
                Err(DescribeRefusal::Failed {
                    failure: EdgeDescribeFailure::Crease,
                    ..
                })
            ),
            "a corner {out} out: {got:?}"
        );
    }
}

/// **A generator on the closed chart's seam refuses at its crease**,
/// though the wall is smooth there: the seam's two one-sided normals are
/// not compared.
#[test]
fn a_generator_on_the_charts_seam_refuses() {
    let (mut body, edge, _) = cut_at(&straight_barrel(), 0.0);
    let got = describe(&mut body, edge);
    assert!(
        matches!(
            got,
            Err(DescribeRefusal::Failed {
                failure: EdgeDescribeFailure::Crease,
                ..
            })
        ),
        "{got:?}"
    );
}

/// **The key is the ground, not the shape**: with the same net held as a
/// second record under one of the faces, the edge's faces are two
/// surfaces, and it is asked for the second order that a spline has no
/// reading of.
#[test]
fn two_records_of_one_net_are_read_as_two_surfaces() {
    let wall = straight_barrel();
    let (mut body, edge, key) = cut_at(&wall, 0.2);
    let sides = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
    let row = body.pcurves[sides.minus.half_edge].clone();
    body.set_face_surface_unvouched_for_tests(
        sides.minus.face,
        crate::euler::FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(wall)),
            sense: FaceSense::ALONG,
        },
    )
    .unwrap();
    body.pcurves.insert(sides.minus.half_edge, row);
    let (s1, s2) =
        crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap()).surfaces();
    assert!(s1 != s2 && (s1 == key || s2 == key), "two records");
    let got = describe(&mut body, edge);
    assert!(
        matches!(
            got,
            Err(DescribeRefusal::Undecided { escalation, .. })
                if escalation.rung() == geom_brep::MustCarryRung::Arm
        ),
        "{got:?}"
    );
}

/// **Each side is read on its own image, along the whole edge**: one side's
/// stored image leans across the generator, on it at the middle and 0.0075
/// off at the outer stations, where the wall has turned by 0.05. The edge
/// is smooth at its witness and a corner toward its ends, so it refuses as
/// mixed. No edge holds such an image; the fixture states one to part the
/// two sides' readings.
#[test]
fn a_side_that_turns_away_from_the_other_is_a_mixed_edge() {
    let wall = straight_barrel();
    let (mut body, edge, key) = cut_at(&wall, 0.2);
    let half = body.get_edge(edge).unwrap().he_minus;
    let ends = [(0.19, 0.0), (0.21, 1.0)];
    let image = Pcurve::General(Arc::new(
        NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            ends.map(|(u, v)| Point2::new(u, v)).to_vec(),
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    // Inside one knot cell of the straight wall the leaning line is a
    // parabola of space, its middle control point the mean of its ends
    // reflected through its middle.
    let (p, m, q) = (
        wall.eval(0.19, 0.0),
        wall.eval(0.2, 0.5),
        wall.eval(0.21, 1.0),
    );
    let carrier = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![p, p + (m - p) * 2.0 - (q - p) * 0.5, q],
            vec![1.0; 3],
        )
        .unwrap(),
    ));
    let row = PcurveCache::certify_stated_image(
        &image,
        (0.0, 1.0),
        &carrier,
        body.get_surface(key).unwrap(),
        band(),
        <f64 as crate::props::AtRestPolicy>::fitted_lane(),
    )
    .unwrap();
    body.pcurves.insert(half, row);
    let got = describe(&mut body, edge);
    assert!(
        matches!(
            got,
            Err(DescribeRefusal::Mixed {
                stations: Some(geom_brep::MixedStations::Class { .. }),
                ..
            })
        ),
        "{got:?}"
    );
}
