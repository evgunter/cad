//! **Which side of a cone or a spline chart a span leaves its end to**
//! ([`super::carrier_distance::departure`]). Each answer is held
//! against points of the span measured on the surface's own equation,
//! written out here.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

use super::carrier_distance::{DepartureRefusal, Leaves, WallRead, departure};
use crate::curve_pair::{Span, SpanEnd};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The side a span leaves an end to, `outward` naming [`Leaves::Above`].
fn leaves(
    (curve, params): (&Curve3<f64>, (f64, f64)),
    from: SpanEnd,
    surface: &Surface<f64>,
    outward: Vec3<f64>,
) -> Result<Leaves, DepartureRefusal<geom_core::Escalation<WallRead>>> {
    let reads = [WallRead::Kind, WallRead::Frame];
    let span = Span::new(curve, params);
    departure(reads, &span, from, (surface, outward), band())
}

/// The side that a normal turned over names so.
fn turned(leaves: Leaves) -> Leaves {
    match leaves {
        Leaves::Above => Leaves::Below,
        Leaves::Below => Leaves::Above,
        Leaves::On => Leaves::On,
    }
}

fn quadratic(control: [Point3<f64>; 3]) -> Curve3<f64> {
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, control.to_vec(), vec![1.0; 3]).unwrap(),
    ))
}

fn line(from: Point3<f64>, along: Vec3<f64>) -> Curve3<f64> {
    Curve3::line(from, UnitVec3::along(along))
}

/// The cone about `z` from the origin, its rulings at 45°.
fn cone() -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ))
}

/// Both ends of a span: the span over `[0, t]` from its start, and the
/// same points walked from the far end of the carrier turned round.
fn from_either_end(curve: &Curve3<f64>, t: f64) -> [(Curve3<f64>, (f64, f64), SpanEnd); 2] {
    let back = match curve {
        Curve3::Line(l) => line(curve.eval(t), -l.dir.get()),
        Curve3::Nurbs(n) => {
            let mut control = n.control().to_vec();
            control.reverse();
            quadratic(control.try_into().unwrap())
        }
        _ => unreachable!("a line or a quadratic"),
    };
    [
        (curve.clone(), (0.0, t), SpanEnd::Start),
        (back, (0.0, t), SpanEnd::Stop),
    ]
}

/// **A span leaves a point of a cone on it, inside it or outside**: a ruling
/// and a circle of latitude lie on it, a line along the wall across the
/// ruling leaves it outside at second order, a chord goes in, and a spline
/// that starts along the ruling goes where it bends. A line that comes back
/// to the cone further on leaves to the side it takes first. Red where a
/// cone reads no departure.
#[test]
fn a_span_leaves_a_cone_to_the_side_its_points_stand_on() {
    let (cone, at) = (cone(), Point3::new(1.0, 0.0, 1.0));
    let ruling = Vec3::new(1.0, 0.0, 1.0);
    let bent = |toward: f64| {
        let out = Vec3::new(1.0, 0.0, -1.0) * toward;
        quadratic([at, at + ruling * 0.2, at + ruling * 0.4 + out])
    };
    let rows = [
        ("up the ruling", line(at, ruling), 0.5, Leaves::On),
        ("across it", line(at, Vec3::unit_y()), 0.5, Leaves::Above),
        ("a chord", line(at, -Vec3::unit_x()), 1.0, Leaves::Below),
        (
            "past a chord",
            line(at, -Vec3::unit_x()),
            3.0,
            Leaves::Below,
        ),
        ("away", line(at, Vec3::unit_x()), 1.0, Leaves::Above),
        ("bent out", bent(0.05), 1.0, Leaves::Above),
        ("bent in", bent(-0.05), 1.0, Leaves::Below),
        ("not bent", bent(0.0), 1.0, Leaves::On),
    ];
    for (what, curve, t, want) in rows {
        let near = curve.eval(0.05);
        let stands = near.x.hypot(near.y) - near.z;
        let side = |height: f64| match height {
            h if h > 1e-12 => Leaves::Above,
            h if h < -1e-12 => Leaves::Below,
            _ => Leaves::On,
        };
        assert_eq!(side(stands), want, "{what}: the row's own statement");
        for (curve, params, from) in from_either_end(&curve, t) {
            // The chart's own normal is out; turned over, it names the sides so.
            let got = leaves((&curve, params), from, &cone, Vec3::new(1.0, 0.0, -1.0));
            assert_eq!(got.unwrap(), want, "{what} from {from:?}");
            let got = leaves((&curve, params), from, &cone, Vec3::new(-1.0, 0.0, 1.0));
            assert_eq!(got.unwrap(), turned(want), "{what} from {from:?}, turned");
        }
    }
    let circle = Curve3::circle(
        Point3::new(0.0, 0.0, 1.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let out = Vec3::new(1.0, 0.0, -1.0);
    let got = leaves((&circle, (0.0, 2.0)), SpanEnd::Start, &cone, out);
    assert_eq!(got.unwrap(), Leaves::On, "a circle of latitude");
}

/// The wall `z = −k·x²` over `|x|, |y| ≤ 1`, as a spline chart, `flip`
/// turning its normal over.
fn bowed(k: f64, flip: bool) -> Surface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ends = if flip { [1.0, -1.0] } else { [-1.0, 1.0] };
    let control = [(-1.0, -k), (0.0, k), (1.0, -k)]
        .into_iter()
        .flat_map(|(x, z)| ends.map(|y| Point3::new(x, y, z)))
        .collect();
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap(),
    ))
}

/// **A span leaves a point of a spline chart on it, or to a side its points
/// stand on**, whichever way the chart's own normal runs, `z` called out:
/// - a straight ruling and a parabola of the wall lie on it;
/// - a line along the tangent plane across the rulings leaves it at second
///   order, and so does one that rises less than the wall falls away;
/// - of two parabolas tangent to the wall, the one that bends more goes in;
/// - a line that dips into the wall and comes out of it again leaves in.
///
/// Red where the chart's side is read by the direction alone.
#[test]
fn a_span_leaves_a_spline_chart_to_the_side_its_points_stand_on() {
    let k = 0.2;
    let o = Point3::origin();
    let parabola = |k: f64| {
        // `z = −k·x²` over `x ∈ [0, 0.8]`.
        let end = 0.8;
        quadratic([
            o,
            Point3::new(0.5 * end, 0.0, 0.0),
            Point3::new(end, 0.0, -k * end * end),
        ])
    };
    let slanted = |z: f64| line(o, Vec3::new(1.0, 0.0, z));
    let rows = [
        ("a ruling", line(o, Vec3::unit_y()), Leaves::On),
        ("the wall's parabola", parabola(k), Leaves::On),
        ("the tangent", slanted(0.0), Leaves::Above),
        ("a flatter parabola", parabola(0.5 * k), Leaves::Above),
        ("a tighter parabola", parabola(2.0 * k), Leaves::Below),
        ("up", slanted(0.5), Leaves::Above),
        ("in, and out again", slanted(-0.05), Leaves::Below),
        ("in", slanted(-0.7), Leaves::Below),
    ];
    for (what, curve, want) in rows {
        let near = curve.eval(0.1);
        let stands = near.z + k * near.x * near.x;
        let own = match want {
            Leaves::Above => stands > 1e-6,
            Leaves::Below => stands < -1e-6,
            Leaves::On => stands.abs() < 1e-12,
        };
        assert!(own, "{what}: the row's own statement, {stands:e}");
        for (curve, params, from) in from_either_end(&curve, 0.8) {
            let params = match &curve {
                Curve3::Nurbs(_) => (0.0, 1.0),
                _ => params,
            };
            // The chart's own normal says nothing of the side; the one the
            // caller calls out does.
            for (flip, outward, want) in [
                (false, Vec3::unit_z(), want),
                (true, -Vec3::unit_z(), turned(want)),
            ] {
                let got = leaves((&curve, params), from, &bowed(k, flip), outward);
                assert_eq!(got.ok(), Some(want), "{what} {from:?} {flip}");
            }
        }
    }
}

/// The span over `[0, 1]` of the points `(x, 0, z)`, `x` and `z` each a
/// polynomial in the parameter of degree at most three.
fn in_the_plane(x: [f64; 4], z: [f64; 4]) -> Curve3<f64> {
    let to_net =
        |[a, b, c, d]: [f64; 4]| [a, a + b / 3.0, a + 2.0 * b / 3.0 + c / 3.0, a + b + c + d];
    let (x, z) = (to_net(x), to_net(z));
    let knots = KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).unwrap();
    let control = (0..4).map(|i| Point3::new(x[i], 0.0, z[i])).collect();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap(),
    ))
}

/// **What each term of the walk's proof holds off**, on `z = −k·x²`, whose
/// height over the wall is each row's own polynomial. Each span turns back
/// just short of the band, or goes past it inside one long step, and each is
/// wrong with one term of the proof dropped:
///
/// - *the span's own bend*, and *the bend's half square*: over a flat wall, a
///   rise to 0.7 of the band's escalation that falls away past it;
/// - *the sheet's bend*: the same rise of a straight span over a wall that
///   bends up to meet it;
/// - *the end's own height*: a rise that is past the band from where it starts
///   and not past it from the wall;
/// - *the step's fall*: a rise far past the band at second order, that is
///   under the wall by the first place a long step would look.
#[test]
fn a_span_that_turns_back_short_of_the_band_leaves_to_the_other_side() {
    let (zero, past) = (band().zero(), band().escalate());
    // A rise at slope `s` over `h(x) = s·x − b·x²/2` peaks at `s²/2b`.
    let slope = |peak: f64, bend: f64| (2.0 * bend * peak).sqrt();
    let len = 0.5;
    let bent = |start: f64, peak: f64, bend: f64| {
        let s = slope(peak, bend);
        in_the_plane(
            [0.0, len, 0.0, 0.0],
            [start, s * len, -0.5 * bend * len * len, 0.0],
        )
    };
    let straight = |peak: f64, bend: f64| {
        in_the_plane(
            [0.0, len, 0.0, 0.0],
            [0.0, slope(peak, bend) * len, 0.0, 0.0],
        )
    };
    let below = Some(Leaves::Below);
    let rows = [
        (
            "bent over a flat wall",
            0.0,
            bent(0.0, 0.7 * past, 1.0),
            below,
        ),
        (
            "straight, the wall rising",
            -0.5,
            straight(0.7 * past, 1.0),
            below,
        ),
        (
            "from under the wall",
            0.0,
            bent(-0.9 * zero, 1.05 * past, 1.0),
            below,
        ),
        (
            "from far under the wall",
            0.0,
            bent(-0.5 * past, 1.4 * past, 1.0),
            below,
        ),
        // `h = 2·x²·(0.05 − x)`.
        (
            "up and then down",
            0.0,
            in_the_plane(
                [0.0, len, 0.0, 0.0],
                [0.0, 0.0, 0.1 * len * len, -2.0 * len * len * len],
            ),
            Some(Leaves::Above),
        ),
    ];
    for (what, k, curve, want) in rows {
        // The row's own statement: the first point past the band.
        let first = (0..=100_000).find_map(|i| {
            let at = curve.eval((f64::from(i) / 100_000.0).powi(2));
            let height = at.z + k * at.x * at.x;
            (height.abs() > past).then_some(height > 0.0)
        });
        let own = first.map(|up| if up { Leaves::Above } else { Leaves::Below });
        assert_eq!(own, want, "{what}: the row's own statement");
        let (wall, z) = (bowed(k, false), Vec3::unit_z());
        let got = leaves((&curve, (0.0, 1.0)), SpanEnd::Start, &wall, z).ok();
        assert!(got.is_none() || got == want, "{what}: {got:?}");
    }
}

/// **A span that goes past the chart's side at second order reads nothing**,
/// and so does one whose end stands off the chart. Red on a pressed foot read
/// as a square one, and on an end not held to the chart. What the walk left
/// undecided on the way isn't the answer's, which is then read by the direction:
/// red where it stays on the record.
#[test]
fn a_span_with_no_foot_on_the_chart_reads_nothing() {
    let read = |curve: &Curve3<f64>| {
        let (wall, z) = (bowed(0.0, false), Vec3::unit_z());
        let open = geom_core::k_stats::Bracket::open();
        let got = leaves((curve, (0.0, 1.0)), SpanEnd::Start, &wall, z);
        assert!(open.finish().escalations.is_empty(), "nothing is left open");
        got.ok()
    };
    let over = in_the_plane([1.0, 0.5, 0.0, 0.0], [0.0, 0.0, 0.1, 0.0]);
    assert_eq!(read(&over), None, "over the side");
    // Beside the side, off it by some zeros after one step.
    let drift = 6.0 * band().zero().sqrt();
    let beside = quadratic([
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0 + 0.25 * drift, 0.25, 0.0),
        Point3::new(1.0 + 0.5 * drift, 0.5, 0.05),
    ]);
    assert_eq!(read(&beside), None, "beside the side");
    let off = 3.0 * band().escalate();
    let above = in_the_plane([0.0, 0.5, 0.0, 0.0], [off, 0.3, 0.0, 0.0]);
    assert_eq!(read(&above), None, "off the chart");
}

/// The wall over `z ∈ [0, 1]` on the closed cubic with these control points.
fn ring_wall(ring: [(f64, f64); 6]) -> Surface<f64> {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.33, 0.66, 1.0, 1.0, 1.0, 1.0];
    let control = ring
        .into_iter()
        .flat_map(|(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
        .collect();
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(
            KnotVector::clamped(knots, 3).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            vec![1.0; 12],
        )
        .unwrap(),
    ))
}

/// **A corner on a chart's creased seam reads its own side's sheet.** The
/// chart is a ring closed at a corner on `(1, 0)`: near `u = 1` it comes up
/// from `y < 0`, its outward normal turned toward `−y`. An edge down along
/// `−y` stands outside that sheet, and beside it all the way.
///
/// Red where the end's foot is taken on the seam's other side, whose normal is
/// within 41° of the one called out.
#[test]
fn a_corner_on_a_creased_seam_reads_its_own_sheet() {
    let turn = 0.4_f64;
    let (sin, cos) = (0.5 * turn).sin_cos();
    let ring = [
        (1.0, 0.0),
        (1.0 - sin, cos),
        (-1.5, 1.5),
        (-1.5, -1.5),
        (1.0 - sin, -cos),
        (1.0, 0.0),
    ];
    let wall = ring_wall(ring);
    let edge = line(Point3::new(1.0, 0.0, 0.5), -Vec3::unit_y());
    let own = Vec3::new(cos, -sin, 0.0);
    let got = leaves((&edge, (0.0, 0.2)), SpanEnd::Start, &wall, own).ok();
    assert_eq!(
        got,
        Some(Leaves::Above),
        "the edge stands outside the sheet"
    );
}

/// **An edge from a smooth closed chart's seam leaves alike whichever way
/// round it goes**: a line tangent to an oval ring at its seam, up along `y`
/// and down, stands outside it both ways.
///
/// Red where the end is walked from one side of the seam alone: the line that
/// goes the other way has no foot past that side.
#[test]
fn an_edge_from_a_smooth_seam_leaves_either_way_round() {
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (-1.5, 1.5),
        (-1.5, -1.5),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let wall = ring_wall(ring);
    for along in [Vec3::unit_y(), -Vec3::unit_y()] {
        let edge = line(Point3::new(1.0, 0.0, 0.5), along);
        let got = leaves((&edge, (0.0, 0.4)), SpanEnd::Start, &wall, Vec3::unit_x()).ok();
        assert_eq!(got, Some(Leaves::Above), "along {along:?}");
    }
}

/// **A corner within the band of a cone, on the far side of it from where its
/// edge goes, leaves with the edge.** The edge starts tangent, 0.75 of the
/// band outside the wall, and bends in through it, to 100,000 zeros deep. A
/// cylinder under the same edge is the control.
///
/// Red where the edge's crossing beside its end is read as a meeting inside
/// the span, and the stretch up to it as the edge's side: `On`.
#[test]
fn an_edge_that_starts_within_the_band_of_a_cone_leaves_past_its_crossing() {
    let half = core::f64::consts::FRAC_PI_4;
    // The corner's distance from the apex: the crossing beside the end is
    // read on the wall over runs of about this size, and not on longer ones.
    let size = 1e6 * band().zero();
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let cone = Surface::Cone(geom::Cone::at_apex(
        frame,
        geom::ConeSlope::fixture_half_angle(half),
    ));
    let cylinder = Surface::Cylinder {
        frame,
        radius: geom::Radius::fixture(size * half.sin(), geom_core::Tol::witness()),
    };
    let slanted = Vec3::new(half.sin(), 0.0, half.cos());
    let rows = [
        ("cylinder", cylinder, Vec3::unit_z(), Vec3::unit_x()),
        (
            "cone",
            cone,
            slanted,
            Vec3::new(half.cos(), 0.0, -half.sin()),
        ),
    ];
    for (what, surface, ruling, out) in rows {
        let on = Point3::origin() + slanted * size;
        let start = on + out * (0.75 * band().zero());
        let mid = start - ruling * (0.25 * size);
        let stop = start - ruling * (0.5 * size) - out * (0.1 * size);
        let knots = KnotVector::clamped([[0.0; 3], [1.0; 3]].concat(), 2).unwrap();
        let edge = Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(knots, vec![start, mid, stop], vec![1.0; 3]).unwrap(),
        ));
        let got = leaves((&edge, (0.0, 1.0)), SpanEnd::Start, &surface, out);
        assert!(matches!(got, Ok(Leaves::Below)), "{what}: {got:?}");
    }
}

/// **An edge that runs through a cone's apex reads nothing**: from half the
/// band's zero off the wall, on either side, straight through the apex and as
/// far past it as takes it off the other nappe. The face holds the one nappe,
/// and what the edge does past the apex is no side of it.
///
/// Red where the side is read past the apex.
#[test]
fn an_edge_through_the_apex_reads_nothing() {
    let out = Vec3::new(1.0, 0.0, -1.0).normalize();
    for off in [0.5, -0.5] {
        let at = Point3::new(1.0, 0.0, 1.0) + out * (off * band().zero());
        let edge = line(at, Point3::origin() - at);
        let got = leaves((&edge, (0.0, 1e3)), SpanEnd::Start, &cone(), out);
        assert!(
            matches!(got, Err(DepartureRefusal::Unread)),
            "{off}: {got:?}"
        );
    }
}
