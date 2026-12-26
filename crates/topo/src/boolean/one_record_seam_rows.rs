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
use geom_core::{Band, Point2, Point3, Real, Tol, Vec3};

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

/// **A generator on the closed chart's seam rests in the chart where the wall
/// closes smoothly all along it**, and refuses where it turns a corner over a
/// stretch between two of the must-carry rule's stations: the chart allows a
/// corner there, and points that read smooth do not show that there is none.
#[test]
fn a_generator_on_the_charts_seam_rests_where_the_wall_is_smooth_all_along_it() {
    for (name, out) in [("smooth", 0.0), ("a corner between two stations", 0.15)] {
        let wall = closing_at_a_corner(3..=6, out);
        for i in 1..geom_brep::CERT_SAMPLES - 1 {
            let v = f64::from(i) / f64::from(geom_brep::CERT_SAMPLES - 1);
            let turn = turn_at_seam(&wall, v);
            assert!(turn < 1e-12, "{name}: station {i} turns by {turn}");
        }
        let turn = turn_at_seam(&wall, 0.56);
        assert_eq!(turn > 0.4, out > 0.0, "{name}: {turn}");
        let (mut body, edge, key) = cut_at(&wall, 0.0);
        let got = describe(&mut body, edge);
        if out > 0.0 {
            assert!(refused_unread(&got), "{name}: {got:?}");
        } else {
            assert!(got.is_ok(), "{name}: {got:?}");
            assert!(in_chart(&body, edge, key), "{name}");
        }
    }
}

/// How far `wall`'s normal turns across its seam at `v`.
fn turn_at_seam(wall: &NurbsSurface<f64>, v: f64) -> f64 {
    let normal = |u: f64| {
        let jet = wall.ders(u, v);
        jet.du.cross(jet.dv).normalize()
    };
    normal(0.0).cross(normal(1.0)).norm()
}

/// Whether a line of `wall` with these images on its two sides, `carrier`
/// over `[0, 1]`, is shown to lie inside it, its faces reaching a metre.
fn shown(wall: &NurbsSurface<f64>, images: [&Pcurve<f64>; 2], carrier: &Curve3<f64>) -> bool {
    let turn = <f64 as crate::props::AtRestPolicy>::nurbs_lane()
        .map(geom_brep::NurbsLaneOf::window_reader);
    geom_brep::one_smooth_line(
        &Surface::Nurbs(Arc::new(wall.clone())),
        images,
        (carrier, (0.0, 1.0)),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        turn,
        band(),
    )
}

/// The first line of `wall` along `v`, at `u = 0`: its first column of control.
fn first_line(wall: &NurbsSurface<f64>) -> Curve3<f64> {
    let count = wall.control_counts().1;
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            wall.knot_values_v().clone(),
            wall.control()[..count].to_vec(),
            wall.weights()[..count].to_vec(),
        )
        .unwrap(),
    ))
}

/// The image of the line at `u` of the closed channel.
fn line_at(u: f64) -> Pcurve<f64> {
    Pcurve::iso_column(u, (0.0, 1.0), (0.0, 1.0))
}

/// **The seam is one line whichever end of the chart each side names**: the
/// two sides may state it at one end or at either, and a side at a line beside
/// it is at another place.
#[test]
fn a_seam_is_one_line_at_either_end_of_the_chart() {
    let wall = straight_barrel();
    let carrier = first_line(&wall);
    let beside = 0.1 * band().zero() / wall.ders(0.0, 0.5).du.norm();
    for (a, b, want) in [
        (0.0, 0.0, true),
        (1.0, 1.0, true),
        (0.0, 1.0, true),
        (1.0, 0.0, true),
        (0.0, beside, false),
        (beside, beside, false),
    ] {
        let got = shown(&wall, [&line_at(a), &line_at(b)], &carrier);
        assert_eq!(got, want, "at {a} and {b}");
    }
}

/// **The two ends of the chart are one tangent plane to the band, over the
/// faces' reach**: a corner over a stretch of the seam whose greatest sine is
/// half of ε is a smooth wall's, and one in the band, or just past it, is not
/// shown smooth.
#[test]
fn a_corner_at_the_seam_is_held_to_the_band() {
    let greatest = |out: f64| {
        let wall = closing_at_a_corner(3..=6, out);
        (0..=400)
            .map(|k| turn_at_seam(&wall, f64::from(k) / 400.0))
            .fold(0.0, f64::max)
    };
    let per_out = greatest(1e-4) / 1e-4;
    for (zeros, want) in [(0.5, true), (3.0, false), (12.0, false), (30.0, false)] {
        let wall = closing_at_a_corner(3..=6, zeros * band().zero() / per_out);
        let line = line_at(0.0);
        let got = shown(&wall, [&line, &line], &first_line(&wall));
        assert_eq!(got, want, "a corner of {zeros} zeros");
    }
    for rows in [0..=1, 8..=9] {
        let wall = closing_at_a_corner(rows.clone(), 0.15);
        let line = line_at(0.0);
        let got = shown(&wall, [&line, &line], &first_line(&wall));
        assert!(!got, "a corner over the rows {rows:?}");
    }
}

/// **A wall whose two ends stand past the band of each other has no seam**,
/// where its last cell comes to the first end short, which turns it there, and
/// where the cell is only shifted, so that the two ends' tangent planes are
/// parallel and nothing but the ends' places tells.
#[test]
fn a_wall_whose_two_ends_stand_apart_has_no_seam() {
    let shifted = |gap: f64| {
        let wall = straight_barrel();
        let mut control = wall.control().to_vec();
        for p in control.iter_mut().rev().take(3 * wall.control_counts().1) {
            p.x -= gap;
        }
        NurbsSurface::new(
            wall.knot_values_u().clone(),
            wall.knot_values_v().clone(),
            control,
            wall.weights().to_vec(),
        )
        .unwrap()
    };
    let short = |gap: f64| barrel(1.0, gap);
    let walls: [(&str, &dyn Fn(f64) -> NurbsSurface<f64>); 2] =
        [("short", &short), ("shifted", &shifted)];
    for (name, wall) in walls {
        for (zeros, want) in [(0.0, true), (0.1, true), (20.0, false), (1000.0, false)] {
            let wall = wall(zeros * band().zero());
            let line = line_at(0.0);
            let got = shown(&wall, [&line, &line], &first_line(&wall));
            assert_eq!(got, want, "{name}, ends {zeros} zeros apart");
        }
    }
}

/// The straight wall on eight spans up `v`, its column of control `column`
/// moved to `to` over the rows `rows`, given the wall's own columns there.
fn moved(
    column: usize,
    rows: core::ops::RangeInclusive<usize>,
    to: impl Fn(&dyn Fn(usize) -> Point3<f64>) -> Point3<f64>,
) -> NurbsSurface<f64> {
    let wall = closing_at_a_corner(0..=0, 0.0);
    let count = wall.control_counts().1;
    let mut control = wall.control().to_vec();
    for row in rows {
        control[column * count + row] = to(&|c| wall.control()[c * count + row]);
    }
    NurbsSurface::new(
        wall.knot_values_u().clone(),
        wall.knot_values_v().clone(),
        control,
        wall.weights().to_vec(),
    )
    .unwrap()
}

/// **A wall that folds back on itself at its seam is not smooth there**: its
/// last cell leaves the seam where its first does, all along it, so the two
/// ends' normals are opposite and the sine between them is zero.
#[test]
fn a_fold_at_the_seam_is_not_shown_smooth() {
    let wall = moved(16, 0..=9, |at| at(1));
    let normal = |u: f64| {
        let jet = wall.ders(u, 0.5);
        jet.du.cross(jet.dv).normalize()
    };
    assert!(normal(0.0).dot(normal(1.0)) < -0.99, "the normals oppose");
    assert!(turn_at_seam(&wall, 0.5) < 1e-12, "and are one line");
    let line = line_at(0.0);
    assert!(!shown(&wall, [&line, &line], &first_line(&wall)));
}

/// **The wall is read at both sides of the seam**: one that is smooth across
/// it and turns back on itself a sixteenth of a cell past it, at the chart's
/// first end or its last, is not shown smooth. A fold four fifths of a cell away
/// is off the line.
#[test]
fn a_fold_beside_the_seam_at_either_end_is_not_shown_smooth() {
    for (name, column, on, near, inward) in [
        ("first", 2, 0, 1, 1.0 / 128.0),
        ("last", 15, 17, 16, 1.0 - 1.0 / 128.0),
    ] {
        for (out, want) in [(15.0, false), (0.25, true)] {
            // The first cell's `S_u` runs from twice `near − on` to
            // `column − near`, per cell.
            let wall = moved(column, 3..=6, |at| {
                at(near) - (at(near) - at(on)) * (2.0 * out)
            });
            let name = format!("{name}, out {out}");
            assert!(
                turn_at_seam(&wall, 0.56) < 1e-12,
                "{name}: smooth across it"
            );
            let end = if on == 0 { 0.0 } else { 1.0 };
            let (at, past) = (wall.ders(end, 0.56).du, wall.ders(inward, 0.56).du);
            assert_eq!(at.dot(past) < 0.0, !want, "{name}: it turns back there");
            let line = line_at(0.0);
            let got = shown(&wall, [&line, &line], &first_line(&wall));
            assert_eq!(got, want, "{name}");
        }
    }
}

/// **An edge that is on the seam over a part of it alone is no line of the
/// chart**, nor is one the wall's crease line crosses shown smooth.
#[test]
fn an_edge_on_part_of_the_seam_or_across_a_crease_there_is_not_shown_smooth() {
    let wall = straight_barrel();
    let leaves = Pcurve::General(Arc::new(
        NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            vec![
                Point2::new(0.0, 0.0),
                Point2::new(0.0, 0.5),
                Point2::new(0.1, 1.0),
            ],
            vec![1.0; 3],
        )
        .unwrap(),
    ));
    let carrier = first_line(&wall);
    assert!(!shown(&wall, [&leaves, &leaves], &carrier), "leaves it");
    assert!(
        !shown(&wall, [&line_at(0.0), &leaves], &carrier),
        "one does"
    );
    let creased = wall.insert_knot_v(0.3, 2).unwrap();
    let line = line_at(0.0);
    assert!(
        !shown(&creased, [&line, &line], &first_line(&creased)),
        "a crease line crosses it"
    );
}

/// A closed curve in the plane as a quadratic net's column has it: `n` control
/// points round a circle of radius `r`, the first and the last the middle of
/// the two beside the seam.
fn ring(n: i32, r: f64) -> (KnotVector, Vec<(f64, f64)>) {
    let at = |k: i32| {
        let (s, c) = Real::sin_cos(std::f64::consts::TAU * (f64::from(k) + 0.5) / f64::from(n));
        (r * c, r * s)
    };
    let (a, b) = (at(0), at(n - 1));
    let seam = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
    let mut points = vec![seam];
    points.extend((0..n).map(at));
    points.push(seam);
    let mut knots = vec![0.0; 2];
    knots.extend((0..=n).map(|k| f64::from(k) / f64::from(n)));
    knots.extend([1.0; 2]);
    (KnotVector::clamped(knots, 2).unwrap(), points)
}

/// **A wall closed in both channels has a seam in each**, and an edge that is
/// the whole of either is inside it.
#[test]
fn a_wall_closed_both_ways_is_one_surface_across_either_seam() {
    let (knots_u, around) = ring(12, 1.0);
    let (knots_v, section) = ring(8, 0.3);
    let control = around
        .iter()
        .flat_map(|&(x, y)| {
            section
                .iter()
                .map(move |&(out, z)| Point3::new((2.0 + out) * x, (2.0 + out) * y, z))
        })
        .collect::<Vec<_>>();
    let count = section.len();
    let across: Vec<_> = control.iter().step_by(count).copied().collect();
    let wall = NurbsSurface::new(
        knots_u.clone(),
        knots_v,
        control,
        vec![1.0; around.len() * count],
    )
    .unwrap();
    let line = line_at(0.0);
    assert!(shown(&wall, [&line, &line], &first_line(&wall)), "u's seam");
    let row = Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
    let carrier = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots_u, across, vec![1.0; around.len()]).unwrap(),
    ));
    assert!(shown(&wall, [&row, &row], &carrier), "v's seam");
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
    let wall = barrel(1.0, 0.0);
    for (end, want) in [(0.95, true), (1.2, false)] {
        let ring = Pcurve::iso_row(0.5, (0.7, end), (0.0, 1.0));
        // Off the seam no carrier is read.
        let got = shown(&wall, [&ring, &ring], &first_line(&wall));
        assert_eq!(got, want, "from 0.7 to {end}");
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
/// edge turned over is the wall folded back on itself, two faces on one side of
/// the edge, and refuses. On the chart's seam as off it: both faces may state
/// the edge at one end of the chart, so their images do not tell the sides, and
/// the senses do.
#[test]
fn a_wall_folded_back_on_itself_refuses() {
    for at in [0.2, 0.0] {
        let (mut body, edge, _) = cut_at(&straight_barrel(), at);
        let sides = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
        let face = body.faces.get_mut(sides.minus.face).unwrap();
        face.sense = face.sense.reversed();
        let got = describe(&mut body, edge);
        assert!(refused_unread(&got), "at {at}: {got:?}");
    }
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
