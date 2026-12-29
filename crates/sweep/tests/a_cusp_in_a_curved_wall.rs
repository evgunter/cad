//! **A cusp in the boundary of a curved face finishes** (tier 3, check 9;
//! `docs/DESIGN.md` `[topology.tiers]`): a tool whose profile has a cusp,
//! cut through a rod, a pipe, a cone and a ball. The hole's rim in the wall
//! has two edges that leave the cusp along one ray, a ruling or a section
//! and the curve where the tool's arc wall crosses, and they meet nowhere
//! else. Read by the side of the one that the other keeps to within the
//! wall (`geom_brep::curve_pair::apart_past_ends`). The windows of
//! `edges_of_a_curved_face_that_meet` hold the same at the certified scalar,
//! where no section with an arc wall is built.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::{End, ProfileLoop, Start, start};
use sweep::Revolution;
use sweep::test_support::{
    at_rest, extruded, finished, lofted_cylinder, revolved_about_y_at, sketch_from_axes,
};
use topo::{AtRestBody, BooleanOp, BooleanResult, SweepStrategy, ValidationError};

const EVERY: [BooleanOp; 3] = [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union];

fn tol() -> Tol {
    Tol::witness()
}

/// The outline `(radius, height, bulge)`, turned about the axis.
fn turned(at: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let outline = at
        .iter()
        .map(|&(r, y, bulge)| (Point2::new(r, y), bulge))
        .collect();
    at_rest(
        &revolved_about_y_at(outline, Revolution::Full, tol()),
        tol(),
    )
}

fn rod() -> AtRestBody<f64> {
    turned(&[
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (1.0, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ])
}

/// The round walls a tool is cut through, about the axis from height 0 to 2
/// or so.
fn walls() -> [(&'static str, AtRestBody<f64>); 4] {
    let four = |a, b, c, d| turned([a, b, c, d].map(|(r, y)| (r, y, 0.0)).as_slice());
    [
        ("rod", rod()),
        (
            "pipe",
            four((0.55, 0.0), (1.0, 0.0), (1.0, 2.0), (0.55, 2.0)),
        ),
        (
            "cone",
            four((0.75, 0.0), (1.2, 0.0), (0.9, 2.0), (0.45, 2.0)),
        ),
        ("ball", turned(&[(0.0, -0.2, 1.0), (0.0, 2.2, 0.0)])),
    ]
}

/// `profile`, in the plane through the axis square to the azimuth `degrees`
/// at the height `up`, run out four metres from `back` metres behind the
/// axis.
fn tool(degrees: f64, (up, back): (f64, f64), profile: ProfileLoop<f64>) -> AtRestBody<f64> {
    let (s, c) = degrees.to_radians().sin_cos();
    let along = Vec3::new(c, 0.0, -s);
    tool_about(Vec3::unit_y(), along, (up, back), profile)
}

/// [`tool`] through a wall about the axis `y`, run out `along`.
fn tool_about(
    y: Vec3<f64>,
    along: Vec3<f64>,
    (up, back): (f64, f64),
    profile: ProfileLoop<f64>,
) -> AtRestBody<f64> {
    let origin = Point3::origin() - along * back + y * up;
    let sketch = sketch_from_axes(origin, y.cross(along), y, tol());
    at_rest(&extruded(sketch, vec![profile], 4.0, tol()), tol())
}

/// How far an arc of radius `r` tangent to an upright line leaves it over
/// the height `h`.
fn off(r: f64, h: f64) -> f64 {
    r - (r * r - h * h).sqrt()
}

/// **The fin**: up `x = x0` for `h`, a cusp, back down the arc of radius `r`
/// that leaves the top of that line along it, and across the foot.
fn fin(r: f64, h: f64, x0: f64) -> ProfileLoop<f64> {
    let x = off(r, h);
    start(Point2::new(x0 + x, 0.8 + h))
        .angle(PI, tol())
        .unwrap()
        .line(x, tol())
        .unwrap()
        .turn(FRAC_PI_2, tol())
        .unwrap()
        .line(h, tol())
        .unwrap()
        .cusp()
        .arc_to(End { p: Start }, tol())
        .unwrap()
        .into()
}

/// **The crescent** between a circle of radius `r` and one of `by` times that,
/// which touches it from outside.
fn crescent(r: f64, by: f64) -> ProfileLoop<f64> {
    start(Point2::new(0.0, 2.0 * r * by))
        .angle(-FRAC_PI_2, tol())
        .unwrap()
        .line(2.0 * r * (by - 1.0), tol())
        .unwrap()
        .turn(FRAC_PI_2, tol())
        .unwrap()
        .arc_to(
            End {
                p: Point2::new(0.0, 0.0),
            },
            tol(),
        )
        .unwrap()
        .cusp()
        .arc_to(End { p: Start }, tol())
        .unwrap()
        .into()
}

/// `op` of the two finishes.
#[track_caller]
fn finishes(
    what: &str,
    op: BooleanOp,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
) -> AtRestBody<f64> {
    match topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => out.body,
        other => panic!("{what}: {op:?} finishes, not {other:?}"),
    }
}

/// The sweep of fins: arc radii, heights, and where the profile stands on
/// the wall. At a coarse ε the shallowest arcs are no arcs, and are left out.
fn fins() -> impl Iterator<Item = (f64, f64, f64, f64)> {
    let told = Band::linear(tol()).unwrap().escalate();
    let radii = [0.3, 1.0, 3.0, 10.0, 30.0, 100.0];
    radii.into_iter().flat_map(move |r| {
        let heights = [0.05, 0.25, 0.9].into_iter();
        heights
            .filter(move |&h| h < r && off(r, h) > 5.0 * told)
            .flat_map(move |h| [(0.1, 37.0), (0.0, 90.0)].map(|(x0, degrees)| (r, h, x0, degrees)))
    })
}

/// A fin `(r, h, x0)` some result of which is refused at rest, and by what.
type Known = ((f64, f64, f64), fn(&ValidationError) -> bool);

/// Past what a volume is measured of.
fn of_volume(why: &ValidationError) -> bool {
    matches!(why, ValidationError::VolumeUncomputable { .. })
}

/// Tier 3's reading of an edge into a face's corner.
fn of_a_corner(why: &ValidationError) -> bool {
    matches!(why, ValidationError::EdgeIntoCornerUnparted { .. })
}

/// Every fin of [`fins`] cut through the wall named `name`, by all three
/// operations: at least `finished` finish at an ε over the default, at the
/// default and at one under it, which is how many finish with no reading of
/// a curved face's edges against each other. None is built and then refused,
/// but for the fins `(r, h, x0)` of `known`, whose results may be refused by
/// the one finding beside them alone. The operation may refuse a
/// shallow fin before it has a result, whose arc meets the wall too flat for
/// its crossings to be placed.
fn every_fin(name: &str, finished: [usize; 3], known: &[Known]) {
    let walls = walls();
    let wall = &walls.iter().find(|w| w.0 == name).unwrap().1;
    let mut made = 0;
    for (r, h, x0, degrees) in fins() {
        let fin = tool(degrees, (0.0, 0.0), fin(r, h, x0));
        for op in EVERY {
            match topo::boolean_op_with(op, wall, &fin, SweepStrategy::Realized, tol()) {
                Ok(_) => made += 1,
                Err(topo::BooleanError::ResultInvalid { findings, .. }) => {
                    let mut known = known.iter().filter(|(fin, _)| *fin == (r, h, x0));
                    assert!(
                        known.any(|(_, of)| findings.iter().all(of)),
                        "{name}, r {r}, h {h}, x0 {x0}: {op:?}: {findings:?}"
                    );
                }
                Err(_) => {}
            }
        }
    }
    let default = geom_core::tolerance::DEFAULT_EPS;
    let floor = match tol().eps() {
        eps if eps > default => finished[0],
        eps if eps < default => finished[2],
        _ => finished[1],
    };
    assert!(made >= floor, "{name}: {made} finish");
}

#[test]
fn every_fin_through_a_rod_finishes() {
    every_fin("rod", [48, 57, 54], &[]);
}

/// One fin's intersection is refused for an edge that tier 3 reads into a
/// face's corner
/// (`work/embedcorner/a-fins-cut-with-a-pipe-is-refused-for-an-edge-into-a-corner-read-crossing.md`).
#[test]
fn every_fin_through_a_pipe_finishes() {
    every_fin("pipe", [48, 56, 51], &[((0.3, 0.25, 0.0), of_a_corner)]);
}

#[test]
fn every_fin_through_a_cone_finishes() {
    every_fin("cone", [51, 93, 69], &[]);
}

/// Two of the ball's fins, long, deep and run through off its middle, leave a
/// face of the ball whose ring's winding the volume does not resolve
/// (`FaceRead::RingWinding`, `FaceRead::AreaSide`).
#[test]
fn every_fin_through_a_ball_finishes() {
    let long = [30.0, 100.0].map(|r| ((r, 0.9, 0.1), of_volume as fn(&_) -> _));
    every_fin("ball", [60, 87, 96], &long);
}

/// One fin cut out of each wall.
#[test]
fn a_fin_cut_out_of_each_round_wall_finishes() {
    for (name, wall) in walls() {
        let fin = tool(37.0, (0.0, 0.0), fin(1.0, 0.25, 0.1));
        finishes(name, BooleanOp::Subtract, &wall, &fin);
    }
}

/// A fin cut out of a wall that is a rational spline, the unit cylinder
/// lofted: which way is across an edge, and how fast that turns, are read off
/// the spline's own chart.
#[test]
fn a_fin_cut_out_of_a_spline_wall_finishes() {
    let wall = lofted_cylinder(2.0, tol());
    let wall = finished("a lofted rod", wall, tol());
    let along = Vec3::new(0.8, 0.6, 0.0);
    for (r, h) in [(1.0, 0.25), (3.0, 0.9)] {
        let fin = tool_about(Vec3::unit_z(), along, (0.0, 0.0), fin(r, h, 0.1));
        finishes("a spline wall", BooleanOp::Subtract, &wall, &fin);
    }
}

/// The crescent run through the rod.
#[test]
fn a_crescent_through_a_rod_finishes() {
    let pin = tool(37.0, (0.9, 2.0), crescent(0.1, 2.0));
    for op in EVERY {
        finishes("the crescent", op, &rod(), &pin);
    }
}

/// **An edge is cut into parts beside the cusp, and the body finishes**
/// (`topo`'s `loop_crossing`, `wholes_apart`): the arc wall's edge turns so
/// far that it is read as parts, and a cut falls where it is still in the band
/// of the edge it leaves the cusp with. A fin 0.1 m high through a cone and
/// crescents of 30 mm through a rod are so at ε = 1e-6, and at any ε a fin of a
/// hundred escalations is.
#[test]
fn a_cusp_with_a_cut_beside_it_finishes() {
    // A fin's outline by its height, its arc's radius over that and its place.
    let fin_of =
        |h: f64, by: f64, x0: f64, degrees: f64| tool(degrees, (-0.75, 0.0), fin(by * h, h, x0));
    let told = Band::linear(tol()).unwrap().escalate();
    let rod = turned(&[(0.0, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 1.0)].map(|(r, y)| (r, y, 0.0)));
    let cone =
        turned(&[(1.2, -1.0), (0.4, 1.0), (0.0, 1.0), (0.0, -1.0)].map(|(r, y)| (r, y, 0.0)));
    let cut = [BooleanOp::Subtract, BooleanOp::Union];
    for op in cut {
        finishes(
            "a fin through a cone",
            op,
            &cone,
            &fin_of(0.1, 1.25, -0.3, 60.0),
        );
    }
    let small = 100.0 * told;
    if small > 1e-7 {
        for op in cut {
            finishes("a small fin", op, &rod, &fin_of(small, 1.05, 0.1, 37.0));
        }
    }
    for by in [1.05, 1.02, 1.01] {
        let along = Vec3::new(37_f64.to_radians().cos(), 0.0, -37_f64.to_radians().sin());
        let across = Vec3::unit_y().cross(along);
        let sketch = sketch_from_axes(Point3::origin(), Vec3::unit_y(), -across, tol());
        let pin = at_rest(
            &extruded(sketch, vec![crescent(0.03, by)], 4.0, tol()),
            tol(),
        );
        finishes("a crescent", BooleanOp::Subtract, &rod, &pin);
    }
}

/// **The body is the one the tool cuts**: its volume is the integral over
/// the fin's section of the rod's half chord, `√(1 − x²)`, since the tool
/// starts on the axis; and its mesh is closed.
#[test]
fn a_fin_cut_out_of_a_rod_measures_and_meshes() {
    let (r, h, x0) = (1.0, 0.25, 0.1);
    let rod = rod();
    let fin = tool(37.0, (0.0, 0.0), fin(r, h, x0));
    // Simpson's over the height, of the half chord's integral across.
    let across = |v: f64| {
        let g = |x: f64| 0.5 * (x * (1.0 - x * x).sqrt() + x.asin());
        g(x0 + off(r, v)) - g(x0)
    };
    let n = 2000_u32;
    let step = h / f64::from(n);
    let taken = (0..n)
        .map(|k| {
            let (lo, hi) = (step * f64::from(k), step * f64::from(k + 1));
            (across(lo) + 4.0 * across(0.5 * (lo + hi)) + across(hi)) * step / 6.0
        })
        .sum::<f64>();
    for (op, want) in [
        (BooleanOp::Intersect, taken),
        (BooleanOp::Subtract, 2.0 * PI - taken),
    ] {
        let made = finishes("the fin", op, &rod, &fin);
        let volume = topo::test_support::pinned_volume("the fin", &made, tol()).volume;
        assert!((volume - want).abs() < 1e-9, "{op:?}: {volume}, not {want}");
        let mesh = mesh::tessellate(&made, 1e-3, tol()).unwrap();
        mesh::validate::check_mesh(&mesh).unwrap();
    }
}
