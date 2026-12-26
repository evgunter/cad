//! Rows on an edge between two faces of one spline record
//! (`inside_one_record`, through [`describe_edges`]): the generator that
//! parts a closed wall's two faces rests in the wall's chart where both sides
//! hold it as one line of the chart and a bound on the normal's turn across that
//! line shows one tangent plane there, and refuses everywhere else.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, Frame, NurbsCurve2, NurbsCurve3, NurbsSurface, Radius, Surface};
use geom_brep::{EdgeDescription, FaceSense, Pcurve, PcurveCache};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Tol, Vec3};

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
/// where the wall turns a corner there, or a tenth of ε beside the edge, and
/// where it is smooth across it: the chart states no one normal on that line.
#[test]
fn a_generator_on_a_crease_line_refuses() {
    let speed = straight_barrel().ders(0.25, 0.5).du.norm();
    let near = 0.25 + 0.1 * band().zero() / speed;
    let mut cuts = vec![(0.1, 0.25), (0.0, 0.25)];
    // Beside the corner the fixture's generator is certified on the wall to
    // 2.1e-7 at most, so only a coarser ε builds it there.
    if band().zero() > 2.2e-7 {
        cuts.push((0.1, near));
    }
    for (out, at) in cuts {
        let (mut body, edge, _) = cut_at(&cornered(out), at);
        let got = describe(&mut body, edge);
        assert!(
            matches!(
                got,
                Err(DescribeRefusal::Failed {
                    failure: EdgeDescribeFailure::Crease,
                    ..
                })
            ),
            "a corner {out} out, cut at {at}: {got:?}"
        );
    }
}

/// Whether `got` is the refusal of an edge read as a smooth seam between two
/// spline walls, whose second order nothing reads: what an edge gets that is
/// not shown to lie inside one record.
fn refused_unread(got: &Result<(), DescribeRefusal>) -> bool {
    matches!(
        got,
        Err(DescribeRefusal::Undecided { escalation, .. })
            if escalation.rung() == geom_brep::MustCarryRung::Arm
    )
}

/// The straight wall on eight spans up `v`, its second column of control
/// `out` of its radius beyond where the wall closes smoothly, over the rows
/// `turned`: a wall whose two ends meet at a corner there.
fn closing_at_a_corner(turned: core::ops::RangeInclusive<usize>, out: f64) -> NurbsSurface<f64> {
    let inserted = [0.5, 0.52, 0.54, 0.56, 0.58, 0.6, 0.62]
        .iter()
        .fold(straight_barrel(), |wall, &v| {
            wall.insert_knot_v(v, 1).unwrap()
        });
    let rows = inserted.control_counts().1;
    let control = inserted
        .control()
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let at = i / rows == 1 && turned.contains(&(i % rows));
            let scale = if at { 1.0 + out } else { 1.0 };
            Point3::new(scale * p.x, scale * p.y, p.z)
        })
        .collect();
    NurbsSurface::new(
        inserted.knot_values_u().clone(),
        inserted.knot_values_v().clone(),
        control,
        inserted.weights().to_vec(),
    )
    .unwrap()
}

/// **A generator on the closed chart's seam refuses**, where the wall closes
/// smoothly all along it and where it turns a corner over a stretch between
/// two of the must-carry rule's stations: the chart allows a corner there, and
/// points that read smooth do not show that there is none.
#[test]
fn a_generator_on_the_charts_seam_refuses() {
    for (name, out) in [("smooth", 0.0), ("a corner between two stations", 0.15)] {
        let wall = closing_at_a_corner(3..=6, out);
        let normal = |u: f64, v: f64| {
            let jet = wall.ders(u, v);
            jet.du.cross(jet.dv).normalize()
        };
        let turn = |v: f64| normal(0.0, v).cross(normal(1.0, v)).norm();
        for i in 1..geom_brep::CERT_SAMPLES - 1 {
            let v = f64::from(i) / f64::from(geom_brep::CERT_SAMPLES - 1);
            assert!(turn(v) < 1e-12, "{name}: station {i} turns by {}", turn(v));
        }
        assert_eq!(turn(0.56) > 0.4, out > 0.0, "{name}: {}", turn(0.56));
        let (mut body, edge, _) = cut_at(&wall, 0.0);
        let got = describe(&mut body, edge);
        assert!(refused_unread(&got), "{name}: {got:?}");
    }
}

/// **A generator that crosses a knot line of full multiplicity refuses**: the
/// wall may turn a corner on that line, on both sides of the edge.
#[test]
fn a_generator_across_a_crease_line_refuses() {
    let wall = straight_barrel().insert_knot_v(0.3, 2).unwrap();
    let (mut body, edge, _) = cut_at(&wall, 0.2);
    let got = describe(&mut body, edge);
    assert!(refused_unread(&got), "{got:?}");
}

/// The straight wall on eight spans up `v`, the control columns `columns` on
/// the lines through its fourth and fifth, each `at` that many of their
/// distance from the fourth, over the rows `rows`. The generator at
/// `u = 0.25`, a knot, stands at the middle of the two, and the wall's `S_u`
/// there lies along the line through them.
fn drawn(columns: &[(usize, f64)], rows: core::ops::RangeInclusive<usize>) -> NurbsSurface<f64> {
    let wall = closing_at_a_corner(0..=0, 0.0);
    let count = wall.control_counts().1;
    let on = |column: usize, row: usize| wall.control()[column * count + row];
    let mut control = wall.control().to_vec();
    for &(column, at) in columns {
        for row in rows.clone() {
            let (p, q) = (on(4, row), on(5, row));
            control[column * count + row] = p + (q - p) * at;
        }
    }
    NurbsSurface::new(
        wall.knot_values_u().clone(),
        wall.knot_values_v().clone(),
        control,
        wall.weights().to_vec(),
    )
    .unwrap()
}

/// How far `wall`'s normal turns across `u = 0.25` at `v`.
fn turn_across(wall: &NurbsSurface<f64>, v: f64) -> f64 {
    let normal = |u: f64| {
        let jet = wall.ders(u, v);
        jet.du.cross(jet.dv).normalize()
    };
    normal(0.25 - 1e-6).cross(normal(0.25 + 1e-6)).norm()
}

/// **A wall that folds along the generator with no knot of full multiplicity
/// refuses**: two neighbouring columns of control coincide, over all of the line
/// but its ends or a stretch between two of the must-carry rule's stations, so the
/// wall turns a corner where its knots allow none.
#[test]
fn a_generator_where_columns_of_control_coincide_refuses() {
    for (name, rows) in [
        ("between two stations", 3..=6),
        ("over all of the line but its ends", 1..=8),
    ] {
        let wall = drawn(&[(4, 0.5), (5, 0.5)], rows);
        assert_eq!(wall.knot_values_u().crease_values(), Vec::<f64>::new());
        assert!(turn_across(&wall, 0.56) > 0.4, "{name}: a corner");
        let (mut body, edge, _) = cut_at(&wall, 0.25);
        let got = describe(&mut body, edge);
        assert!(got.is_err(), "{name}: {got:?}");
        if name == "between two stations" {
            assert!(turn_across(&wall, 0.5) < 1e-4, "{name}: smooth at one");
            assert!(refused_unread(&got), "{name}: {got:?}");
        }
    }
}

/// **On a knot line the wall is read at both sides**: one that is smooth
/// across the generator and turns back on itself a sixteenth of a cell below
/// it, or above it, over a stretch between its ends, refuses, since no bound is
/// read of the cells that touch the line there. A fold two thirds of a cell
/// away is off the line, and the wall there is one smooth surface.
#[test]
fn a_fold_beside_a_knot_line_at_either_side_refuses() {
    // The column beside the two, `out` of their distance back past them, turns
    // `S_u` to zero `1 / (1 + out)` of the cell away from the line.
    for (name, column, back, side) in [("below", 3, 1.0, -1.0), ("above", 6, -1.0, 1.0)] {
        for (out, taken) in [(15.0, false), (0.5, true)] {
            let at = if back > 0.0 { out } else { 1.0 - out };
            let wall = drawn(&[(column, at)], 3..=6);
            let name = format!("{name}, out {out}");
            assert!(turn_across(&wall, 0.56) < 1e-3, "{name}: smooth across it");
            let speed = |u: f64| wall.ders(u, 0.56).du;
            let (near, far) = (speed(0.25), speed(0.25 + side / 16.0));
            assert!(near.dot(far) < 0.0, "{name}: it turns back in that cell");
            let (mut body, edge, key) = cut_at(&wall, 0.25);
            let got = describe(&mut body, edge);
            if taken {
                assert!(got.is_ok(), "{name}: {got:?}");
                assert!(in_chart(&body, edge, key), "{name}");
            } else {
                assert!(refused_unread(&got), "{name}: {got:?}");
            }
        }
    }
}

/// **A line that runs on past the chart's end is not shown smooth**: a ring
/// about the closed wall is where it stays in the chart, and is not where it
/// runs on over the seam, which the bound's window is cut off at.
#[test]
fn a_line_over_the_charts_seam_is_not_shown_smooth() {
    let turn = <f64 as crate::props::AtRestPolicy>::nurbs_lane()
        .map(geom_brep::NurbsLaneOf::window_reader);
    let wall = barrel(1.0, 0.0);
    for (end, shown) in [(0.95, true), (1.2, false)] {
        let ring = Pcurve::iso_row(0.5, (0.7, end), (0.0, 1.0));
        assert_eq!(
            geom_brep::one_smooth_line(&wall, [&ring, &ring], (0.0, 1.0), turn, band()),
            shown,
            "from 0.7 to {end}"
        );
    }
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
    assert!(refused_unread(&got), "{got:?}");
}

/// `body`'s edge with `image` stated over `carrier` as one side's.
fn state(
    body: &mut Body<f64>,
    (edge, wall): (EdgeKey, SurfaceKey),
    image: &Pcurve<f64>,
    carrier: &Curve3<f64>,
) {
    let half = body.get_edge(edge).unwrap().he_minus;
    let row = PcurveCache::certify_stated_image(
        image,
        (0.0, 1.0),
        carrier,
        body.get_surface(wall).unwrap(),
        band(),
        <f64 as crate::props::AtRestPolicy>::fitted_lane(),
    )
    .unwrap();
    body.pcurves.insert(half, row);
}

/// **Two sides that hold two lines of the chart are not one place of it**,
/// however near the lines are: one side's stored line stands a tenth of ε off
/// the other's, so both certify on the edge, and nothing says that a chart
/// has one normal at two places.
#[test]
fn two_lines_of_the_chart_are_not_one_place() {
    let wall = straight_barrel();
    let (mut body, edge, key) = cut_at(&wall, 0.2);
    let curve = body.edge(edge).unwrap().certified().unwrap().clone();
    let speed = wall.ders(0.2, 0.5).du.norm();
    let beside = 0.2 + 0.1 * band().zero() / speed;
    let image = Pcurve::iso_column(beside, (0.0, 1.0), (0.0, 1.0));
    state(&mut body, (edge, key), &image, curve.carrier());
    let got = describe(&mut body, edge);
    assert!(refused_unread(&got), "{got:?}");
}

/// **A side whose image is no line of the chart refuses**: it lies on the
/// generator at every station of the must-carry rule and leans 0.02 across the
/// chart between two of them, where the wall has turned by 0.12. No edge
/// holds such an image; the fixture states one to part the two sides.
#[test]
fn a_side_that_leans_away_between_two_stations_refuses() {
    let wall = straight_barrel();
    let (mut body, edge, key) = cut_at(&wall, 0.2);
    let at = [
        (0.2, 0.0),
        (0.2, 0.5),
        (0.22, 0.5625),
        (0.2, 0.625),
        (0.2, 1.0),
    ];
    let image = Pcurve::General(Arc::new(
        NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 0.5625, 0.625, 1.0, 1.0], 1).unwrap(),
            at.map(|(u, v)| Point2::new(u, v)).to_vec(),
            vec![1.0; 5],
        )
        .unwrap(),
    ));
    // Inside one knot cell of the straight wall a line of the chart is a
    // parabola of space, its middle control point the mean of its ends
    // reflected through its middle.
    let mut control = vec![wall.eval(at[0].0, at[0].1)];
    for w in at.windows(2) {
        let ((u0, v0), (u1, v1)) = (w[0], w[1]);
        let (p, q) = (wall.eval(u0, v0), wall.eval(u1, v1));
        let m = wall.eval(0.5 * (u0 + u1), 0.5 * (v0 + v1));
        control.extend([p + (m - p) * 2.0 - (q - p) * 0.5, q]);
    }
    let knots = [
        0.0, 0.0, 0.0, 0.5, 0.5, 0.5625, 0.5625, 0.625, 0.625, 1.0, 1.0, 1.0,
    ];
    let carrier = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(knots.to_vec(), 2).unwrap(),
            control,
            vec![1.0; 9],
        )
        .unwrap(),
    ));
    state(&mut body, (edge, key), &image, &carrier);
    let got = describe(&mut body, edge);
    assert!(refused_unread(&got), "{got:?}");
}

/// **Two senses on one spline record are no one wall**: the face beyond the
/// edge turned over is the wall folded back on itself, and refuses.
#[test]
fn a_wall_folded_back_on_itself_refuses() {
    let (mut body, edge, _) = cut_at(&straight_barrel(), 0.2);
    let sides = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
    let face = body.faces.get_mut(sides.minus.face).unwrap();
    face.sense = face.sense.reversed();
    let got = describe(&mut body, edge);
    assert!(refused_unread(&got), "{got:?}");
}

/// **For a surface with an implicit form the record is enough**: the
/// generator, a straight spline, between two faces of one plane or one
/// cylinder through it rests in that surface's chart. Read as two surfaces the
/// pair refuses, since no bound carries their contact along a spline.
#[test]
fn a_spline_edge_inside_one_plane_or_cylinder_rests_in_its_chart() {
    let wall = straight_barrel();
    let (body, edge, _) = cut_at(&wall, 0.2);
    let sides = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
    let foot = wall.eval(0.2, 0.0);
    let jet = wall.ders(0.2, 0.0);
    let out = jet.du.cross(jet.dv).normalize();
    let up = Vec3::new(0.0, 0.0, 1.0);
    let radius = 0.7;
    for surface in [
        Surface::Plane {
            frame: Frame::new(foot, out, up),
        },
        Surface::Cylinder {
            frame: Frame::new(foot - out * radius, up, out),
            radius: Radius::fixture(radius, Tol::witness()),
        },
    ] {
        let kind = surface.kind();
        let mut body = body.clone();
        body.set_face_surface_unvouched_for_tests(
            sides.plus.face,
            crate::euler::FaceSurface::New {
                surface,
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
        let key = body.faces[sides.plus.face].surface;
        body.faces.get_mut(sides.minus.face).unwrap().surface = key;
        for side in [sides.plus, sides.minus] {
            body.pcurves.remove(side.half_edge);
        }
        let got = describe(&mut body, edge);
        assert!(got.is_ok(), "{kind:?}: {got:?}");
        let now = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
        assert!(in_chart(&body, edge, now.plus.surface), "{kind:?}");
    }
}
