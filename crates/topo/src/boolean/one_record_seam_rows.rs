//! Rows on an edge between two faces of one spline record
//! (`inside_one_record`, through [`describe_edges`]): the generator that
//! parts a closed wall's two faces rests in the wall's chart where both sides
//! hold it as one line of the chart and the wall bends beside it at a radius past
//! the band, and refuses everywhere else.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeDescription, FaceSense, Pcurve, PcurveCache};
use geom_core::spline::KnotVector;
use geom_core::{Band, Indeterminate, Point2, Point3, Real, Tol};

use crate::describe::describe_edges;
use crate::entity::EdgeKey;
use crate::merge_faces::{DescribeRefusal, EdgeDescribeFailure};
use crate::test_support::{barrel, barrel_solid, barrel_solid_one_face, straight_barrel};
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
                && escalation.diag().margin.is_invalid()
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

/// **The seam that one face is slit along is read as the seam between two is**:
/// the wall's one face uses the edge twice, at either end of the chart, and the
/// edge rests in the chart, still a wrap edge, where the wall closes smoothly, and
/// refuses where it turns a corner over a stretch.
#[test]
fn a_seam_that_one_face_uses_twice_rests_where_the_wall_is_smooth_all_along_it() {
    for (out, last) in [(0.0, false), (0.0, true), (0.15, false), (0.15, true)] {
        let wall = closing_at_a_corner(3..=6, out);
        let mut body =
            barrel_solid_one_face(&wall, geom_brep::ChartAxis::U, last, Tol::witness()).unwrap();
        let slit = |body: &Body<f64>| {
            body.edges().find_map(|(e, data)| {
                let sides = crate::readback::edge_sides_of(body, e, data);
                (sides.plus.face == sides.minus.face).then_some((e, sides.plus.surface))
            })
        };
        let (edge, key) = slit(&body).expect("the edge the wall is slit along");
        let got = describe(&mut body, edge);
        if out > 0.0 {
            assert!(refused_unread(&got), "last {last}: {got:?}");
            continue;
        }
        assert!(got.is_ok(), "last {last}: {got:?}");
        assert!(in_chart(&body, edge, key), "last {last}");
        let curve = body.edge(edge).unwrap().certified().unwrap();
        assert!(
            matches!(curve.description(), EdgeDescription::Chart(c) if c.wrap),
            "last {last}: {:?}",
            curve.description()
        );
        let at_rest = crate::validate_geometric(&body, Tol::witness());
        assert!(at_rest.is_ok(), "last {last}: {at_rest:?}");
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

/// What [`geom_brep::one_smooth_line`] reads of a line of `wall` with these
/// images on its two sides, `carrier` over `[0, 1]`, its faces of one sense and
/// reaching a metre.
fn read(
    wall: &NurbsSurface<f64>,
    [a, b]: [&Pcurve<f64>; 2],
    carrier: &Curve3<f64>,
) -> Result<bool, Indeterminate> {
    let bend =
        <f64 as crate::props::AtRestPolicy>::nurbs_lane().map(geom_brep::NurbsLaneOf::bend_reader);
    geom_brep::one_smooth_line(
        &Surface::Nurbs(Arc::new(wall.clone())),
        [(FaceSense::ALONG, a), (FaceSense::ALONG, b)],
        (carrier, (0.0, 1.0)),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        bend,
        band(),
    )
}

/// Whether that line is shown to lie inside the wall.
fn shown(wall: &NurbsSurface<f64>, images: [&Pcurve<f64>; 2], carrier: &Curve3<f64>) -> bool {
    read(wall, images, carrier) == Ok(true)
}

/// What is read of the seam of `wall`, closed in `u`, all along it.
fn on_seam(wall: &NurbsSurface<f64>) -> Result<bool, Indeterminate> {
    let line = line_at(0.0);
    read(wall, [&line, &line], &first_line(wall))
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
/// where the cell's columns are shifted together, so that the two ends' tangent
/// planes are parallel and nothing but the ends' places tells: there ends that
/// stand 0.9 of ε apart have one, and 1.1 have not.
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
    let poses = [(0.0, true), (0.1, true), (20.0, false), (1000.0, false)];
    let close = [(0.9, true), (1.1, false)];
    for (zeros, want) in poses {
        let got = on_seam(&short(zeros * band().zero()));
        assert_eq!(got, Ok(want), "short, ends {zeros} zeros apart");
    }
    for (zeros, want) in poses.into_iter().chain(close) {
        let got = on_seam(&shifted(zeros * band().zero()));
        assert_eq!(got, Ok(want), "shifted, ends {zeros} zeros apart");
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

/// **A bend beside the seam tighter than the tolerance is a fold, at either end
/// of the chart**: the column of control next to the one end drawn in to it, so
/// that the wall meets its seam in one tangent plane and turns within a hair of
/// it. A radius within the band refuses with its margin, and one of 100 ε is a
/// smooth wall's.
#[test]
fn a_bend_beside_the_seam_is_held_to_the_band_at_either_end() {
    for (name, end, on, near) in [("first", 0.0, 0, 1), ("last", 1.0, 17, 16)] {
        let drawn_in = |hair: f64| moved(near, 0..=9, |at| at(on) + (at(near) - at(on)) * hair);
        for hair in [1e-15, 1e-6] {
            let got = on_seam(&drawn_in(hair));
            assert_ne!(got, Ok(true), "{name}, a hair of {hair:e}");
        }
        // The radius at the seam goes as the square of the hair.
        let per_square = radius_at(&drawn_in(1e-3), end) / 1e-6;
        let bent = |zeros: f64| {
            let wall = drawn_in((zeros * band().zero() / per_square).sqrt());
            assert!(turn_at_seam(&wall, 0.5) < 1e-6 * zeros, "{name}: one plane");
            on_seam(&wall)
        };
        let short = bent(4.0).expect_err("a radius within the band");
        assert_eq!(short.predicate, geom_brep::WedgeChartRead::Bend.erased());
        assert!(!short.margin.is_invalid(), "{name}: {short:?}");
        assert_eq!(bent(100.0), Ok(true), "{name}: 100 eps");
    }
}

/// A flat wall on one cell that leaves its seam, the `x` axis from 0 to 1, along
/// `(0, 1, 0)`, and comes back to it along `(1, slope·(turn − x), rise)`: past
/// `turn` it comes from the side that it left to. Its last end is turned out of
/// the plane by `tip` of ε from end to end.
fn returning(slope: f64, turn: f64, rise: f64, tip: f64) -> NurbsSurface<f64> {
    let control = (0..4)
        .flat_map(|column| {
            [0.0, 1.0].map(|x| {
                let lift = tip * band().zero() * (x - 0.5);
                match column {
                    0 => Point3::new(x, 0.0, 0.0),
                    1 => Point3::new(x, 1.0 / 3.0, 0.0),
                    2 => Point3::new(x - 1.0 / 3.0, slope * (x - turn) / 3.0, lift - rise / 3.0),
                    _ => Point3::new(x, 0.0, lift),
                }
            })
        })
        .collect();
    let clamped = |n: usize| {
        let ends = [0.0, 1.0].into_iter();
        let knots = ends.flat_map(|end| core::iter::repeat_n(end, n + 1));
        KnotVector::clamped(knots.collect(), n).unwrap()
    };
    NurbsSurface::new(clamped(3), clamped(1), control, vec![1.0; 8]).unwrap()
}

/// **A wall that folds back on itself along a part of its seam is not smooth
/// there**, where its two ends touch all along and leave the seam one way at its
/// middle: the turn may stand well inside the edge or close by its end, with the
/// last row flat or turned out of the plane by half of ε. With the turn well
/// past the edge's end the wall is smooth. So at each of a chart's four sides.
#[test]
fn a_wall_that_folds_back_along_a_part_of_its_seam_is_not_shown_smooth() {
    for (slope, turn, smooth) in [
        (4.0, 0.9, false),
        (2.0, 0.8, false),
        (1.0, 0.9, false),
        (1.0, 0.999, false),
        (1.0, 1.5, true),
        (1.0, 2.0, true),
    ] {
        for tip in [0.0, 0.3, 0.5] {
            let wall = returning(slope, turn, 0.0, tip);
            let name = format!("slope {slope}, turn {turn}, tip {tip}");
            let normal = |u: f64, v: f64| {
                let jet = wall.ders(u, v);
                jet.du.cross(jet.dv).normalize()
            };
            let along = |v: f64| normal(0.0, v).dot(normal(1.0, v));
            assert!(along(0.5) > 0.9, "{name}: one way in the middle");
            assert_eq!(along(1.0) > 0.0, smooth, "{name}: at the end");
            let carrier = first_line(&wall);
            let other = wall.transposed();
            for at in [0.0, 1.0] {
                let line = line_at(at);
                let got = shown(&wall, [&line, &line], &carrier);
                assert_eq!(got, smooth, "{name}: at u = {at}");
                let row = Pcurve::iso_row(at, (0.0, 1.0), (0.0, 1.0));
                let got = shown(&other, [&row, &row], &carrier);
                assert_eq!(got, smooth, "{name}: at v = {at}");
            }
        }
    }
}

/// **A wall whose normal swings right round along its seam is not smooth
/// there**, over a tenth of the edge: on the way it stands square to its other
/// end, which no touch does.
#[test]
fn a_wall_that_swings_round_along_its_seam_is_not_shown_smooth() {
    assert_ne!(on_seam(&returning(1.0, 0.8, 0.05, 0.0)), Ok(true));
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
/// wall turns a corner that no knot marks.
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

/// What is read of the column of `wall` at `u`, off its seam, over `run` of
/// it.
fn on_line(wall: &NurbsSurface<f64>, u: f64, run: (f64, f64)) -> Result<bool, Indeterminate> {
    let line = Pcurve::iso_column(u, run, (0.0, 1.0));
    read(wall, [&line, &line], &first_line(wall))
}

/// The radius `wall`, straight up `v`, bends at at `u`.
fn radius_at(wall: &NurbsSurface<f64>, u: f64) -> f64 {
    let jet = wall.ders(u, 0.5);
    jet.du.norm().powi(3) / jet.du.cross(jet.duu).norm()
}

/// The least of them in the band beside `u`, both sides of a knot at it read.
fn least_radius(wall: &NurbsSurface<f64>, u: f64) -> f64 {
    let wide = band().escalate() / wall.ders(u, 0.5).du.norm();
    (-200..=200)
        .map(|i| radius_at(wall, u + wide * f64::from(i) / 200.0))
        .fold(f64::INFINITY, f64::min)
}

/// **A line that runs on past the chart's end is not shown smooth**: a ring
/// about the closed wall is where it stays in the chart, and is not where it
/// runs on over the seam, which the strip read is cut off at.
#[test]
fn a_line_over_the_charts_seam_is_not_shown_smooth() {
    let wall = barrel(1.0, 0.0);
    for (end, smooth) in [(0.95, true), (1.2, false)] {
        let ring = Pcurve::iso_row(0.5, (0.7, end), (0.0, 1.0));
        // Off the seam no carrier is read.
        let got = read(&wall, [&ring, &ring], &first_line(&wall));
        assert_eq!(got, Ok(smooth), "from 0.7 to {end}");
    }
}

/// **A line is read as far beside it as the band goes**: a crease 2 ε to
/// either side is one the line may lie on, and one 12 ε away, past the band, is
/// not. The knot of full multiplicity is what refuses, a corner or not.
#[test]
fn a_crease_within_the_band_beside_a_line_refuses() {
    for out in [0.1, 0.0] {
        let wall = cornered(out);
        for side in [-1.0, 1.0] {
            let speed = wall.ders(0.25 + side * 1e-9, 0.5).du.norm();
            for (far, smooth) in [(0.1, false), (2.0, false), (12.0, true)] {
                let u = 0.25 + side * far * band().zero() / speed;
                let got = on_line(&wall, u, (0.0, 1.0));
                assert_eq!(
                    got,
                    Ok(smooth),
                    "a corner {out} out, {} eps off",
                    side * far
                );
            }
        }
    }
}

/// `wall` with `u`-knots, control and weights replaced.
fn renetted(
    wall: &NurbsSurface<f64>,
    knots: Vec<f64>,
    control: Vec<Point3<f64>>,
    weights: Vec<f64>,
) -> NurbsSurface<f64> {
    NurbsSurface::new(
        KnotVector::clamped(knots, 2).unwrap(),
        wall.knot_values_v().clone(),
        control,
        weights,
    )
    .unwrap()
}

/// **A bend tighter than the tolerance is a fold, however its net draws it**:
/// two columns of control a hair apart, a double knot parted by a hair, a
/// column of next to no weight. The net at zero is exactly sharp, and the
/// others are smooth on paper. Each is taken or refused by the radius it bends
/// at, read point by point.
#[test]
fn a_bend_tighter_than_the_tolerance_is_a_fold_however_it_is_drawn() {
    let straight = straight_barrel();
    let sharp = cornered(0.1);
    let apart = (straight.control()[5 * 3] - straight.control()[4 * 3]).norm();
    let mut walls = Vec::new();
    for hair in [0.0, 1e-15, 1e-12, 1e-6, 1e-3] {
        let half = 0.5 * hair / apart;
        let columns = drawn(&[(4, 0.5 - half), (5, 0.5 + half)], 0..=9);
        walls.push((format!("columns {hair:e} apart"), hair, columns));
        let mut knots = sharp.knot_values_u().values().to_vec();
        let at = knots.iter().rposition(|&k| k == 0.25).unwrap();
        knots[at] += hair;
        let control = sharp.control().to_vec();
        let split = renetted(&sharp, knots, control, sharp.weights().to_vec());
        walls.push((format!("knots {hair:e} apart"), hair, split));
        if hair > 0.0 {
            let mut weights = straight.weights().to_vec();
            weights[4 * 3..5 * 3].fill(hair);
            let knots = straight.knot_values_u().values().to_vec();
            let light = renetted(&straight, knots, straight.control().to_vec(), weights);
            walls.push((format!("a column of weight {hair:e}"), hair, light));
        }
    }
    for (name, hair, wall) in &walls {
        let least = least_radius(wall, 0.25);
        let got = on_line(wall, 0.25, (0.0, 1.0));
        let name = format!("{name}, radius {least:e}: {got:?}");
        if *hair <= 1e-12 || least < band().escalate() {
            assert_ne!(got, Ok(true), "{name}");
        } else if least > 10.0 * band().escalate() {
            assert_eq!(got, Ok(true), "{name}");
        }
    }
}

/// **A wall is taken by the radius it bends at against the band**: half of ε
/// and 3 ε refuse with a margin, and 100 ε is a smooth wall.
#[test]
fn a_wall_is_taken_by_its_radius_against_the_band() {
    let eps = band().zero();
    for (radius, smooth) in [(0.5, false), (3.0, false), (100.0, true)] {
        let got = on_line(&rolled(radius * eps), 0.5, (0.0, 1.0));
        if smooth {
            assert_eq!(got, Ok(true), "{radius} eps");
        } else {
            let short = got.expect_err("a radius within the band");
            assert_eq!(short.predicate, geom_brep::WedgeChartRead::Bend.erased());
            assert!(!short.margin.is_invalid(), "{radius} eps: {short:?}");
        }
    }
}

/// **A wall that the bound reads loosely whole is read finer before it is
/// refused**: the bulging wall at forty ε across bends at fifty, and reads
/// within the band off whole cells.
#[test]
fn a_wall_bounded_loosely_whole_answers_at_a_finer_cut() {
    let wall = barrel(1.0, 0.0);
    let scale = 40.0 * band().zero();
    let small = NurbsSurface::new(
        wall.knot_values_u().clone(),
        wall.knot_values_v().clone(),
        wall.control()
            .iter()
            .map(|p| Point3::new(scale * p.x, scale * p.y, scale * p.z))
            .collect(),
        wall.weights().to_vec(),
    )
    .unwrap();
    let strip = geom_brep::BesideLine {
        line: geom_brep::ChartLine::column(0.25),
        run: (0.0, 1.0),
        sides: geom_brep::LineSides::Both,
        within: band().escalate(),
    };
    let bend = <f64 as crate::props::AtRestPolicy>::nurbs_lane().unwrap();
    let whole = bend.bend_radius_beside(&small, &strip, geom_brep::CellResolution::Span);
    assert!(whole.unwrap() < band().escalate(), "whole cells: {whole:?}");
    assert_eq!(on_line(&small, 0.25, (0.0, 1.0)), Ok(true));
}

/// **An edge of a body beside such a bend refuses with the radius it was read
/// at**, and not as an edge that nothing is read of. The body is cut at a
/// corner of its wall. Its faces are then on that wall with the corner 5 ε to
/// one side of the edge and its double knot parted, so that it bends there at
/// about 3 ε, and the wall is moved to hold the edge still. On the bend itself
/// the wall is refused a normal before its radius is read.
#[test]
fn a_generator_on_a_bend_within_the_band_refuses_with_its_radius() {
    let sharp = cornered(0.1);
    let eps = band().zero();
    let off = 5.0 * eps / sharp.ders(0.25 - 1e-6, 0.5).du.norm();
    let parted = |hair: f64| {
        let mut knots = sharp.knot_values_u().values().to_vec();
        let at = knots.iter().rposition(|&k| k == 0.25).unwrap();
        knots[at - 1] += off;
        knots[at] += off + hair;
        let net = |by: geom_core::Vec3<f64>| {
            let control = sharp.control().iter().map(|p| *p + by).collect();
            renetted(&sharp, knots.clone(), control, sharp.weights().to_vec())
        };
        let still = net(geom_core::Vec3::new(0.0, 0.0, 0.0));
        net(sharp.eval(0.25, 0.5) - still.eval(0.25, 0.5))
    };
    let wall = parted(eps * 3.0 * eps / least_radius(&parted(eps), 0.25));
    let least = least_radius(&wall, 0.25) / eps;
    assert!((2.0..4.0).contains(&least), "bends at {least} eps");

    // Beside the bend and not on it, where the wall still has a normal.
    let beside = 0.25 - 5.0 * eps / sharp.ders(0.25 - 1e-9, 0.5).du.norm();
    let (mut body, edge, _) = cut_at(&sharp, beside);
    let sides = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
    let rows = [sides.plus, sides.minus].map(|side| (side, body.pcurves[side.half_edge].clone()));
    body.set_face_surface_unvouched_for_tests(
        sides.plus.face,
        crate::euler::FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(wall)),
            sense: FaceSense::ALONG,
        },
    )
    .unwrap();
    let key = body.faces[sides.plus.face].surface;
    body.faces.get_mut(sides.minus.face).unwrap().surface = key;
    for (side, row) in rows {
        body.pcurves.insert(side.half_edge, row);
    }
    let got = describe(&mut body, edge);
    assert!(
        matches!(
            &got,
            Err(DescribeRefusal::Undecided { escalation, .. })
                if escalation.rung() == geom_brep::MustCarryRung::Arm
                    && escalation.diag().predicate == geom_brep::WedgeChartRead::Bend.erased()
                    && !escalation.diag().margin.is_invalid()
        ),
        "{got:?}"
    );
}

/// A wall bent to a parabola of `radius` at its tip, the line at `u = 0.5`,
/// and thirty bands' width to each side of it.
fn rolled(radius: f64) -> NurbsSurface<f64> {
    let wide = 30.0 * band().escalate();
    let tall = 0.5 * wide * wide / radius;
    let control = [(-wide, tall), (0.0, -tall), (wide, tall)]
        .into_iter()
        .flat_map(|(x, y)| [0.0, 0.5, 1.0].map(|z| Point3::new(x, y, z)))
        .collect();
    renetted(
        &straight_barrel(),
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        control,
        vec![1.0; 9],
    )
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
