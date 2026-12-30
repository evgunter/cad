//! **An offset chooses what two surfaces meet in once for the pair**
//! (`docs/DESIGN.md`, `[one-way.region]`), so two edges on one pair hold
//! parts of one curve whatever their lengths.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::charts::charts;
use geom::{CurveKind, Surface};
use geom_core::{Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, Body, FaceKey};

/// The rod's radius: small enough that the leaned flat's ellipse, of
/// half-length `2·r²/ε`, rounds by less than ε.
fn radius(eps: f64) -> f64 {
    (1e7 * eps).min(0.05)
}

/// `operand` with a slot cut in it over `ys`, from `x = floor` out past
/// everything it holds on that side, as wide as `half`.
fn slotted(
    operand: &AtRestBody<f64>,
    floor: f64,
    half: f64,
    ys: (f64, f64),
    tol: Tol,
) -> AtRestBody<f64> {
    let tool: Body<f64> = brick((floor, half), ys, (-half, half), tol);
    topo::subtract(operand, &finished("the notch", tool, tol), tol)
        .expect("the notch cuts")
        .body()
        .expect("the notch leaves material")
        .body
        .clone()
}

/// The solid of revolution about `+y` of the profile through `points`,
/// less all that lies past the plane through `at` along `normal`.
fn flatted(
    points: &[(f64, f64)],
    (at, normal): (Point3<f64>, Vec3<f64>),
    tol: Tol,
) -> AtRestBody<f64> {
    let profile = points.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    let round = revolved_about_y(profile.collect(), Revolution::Full, tol);
    let plane = topo::test_support::split_plane(at, normal, tol);
    let split = topo::splitting::split(&finished("the solid", round, tol), &plane, tol)
        .expect("the flat cuts");
    let topo::splitting::SplitPart::Body(cut) = split.below else {
        panic!("the axis' side of the flat carries material");
    };
    cut
}

/// A rod of radius `r` about `+y`, `200·r` long, with a flat at `x = r/2`
/// that leans `ε/2r` off the axis, broken by a notch over
/// `y ∈ [0.4·r, 0.8·r]`: a short edge and a long one on each side.
fn notched_flat(r: f64, tol: Tol) -> AtRestBody<f64> {
    let len = 200.0 * r;
    let cut = flatted(
        &[(0.0, 0.0), (r, 0.0), (r, len), (0.0, len)],
        (
            Point3::new(0.5 * r, 0.0, 0.0),
            Vec3::new(1.0, 0.5 * tol.eps() / r, 0.0),
        ),
        tol,
    );
    slotted(&cut, 0.2 * r, 2.0 * r, (0.4 * r, 0.8 * r), tol)
}

/// The kinds of the edges that the wall and the plane that is no
/// notch's side or cap share, nearest the origin first.
fn kinds_on_the_flat(body: &Body<f64>, flat: &[FaceKey]) -> Vec<CurveKind> {
    let mut edges: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let worn = topo::edge_faces(body, e);
            worn.iter().any(|f| flat.contains(f))
                && worn.iter().any(|&f| {
                    matches!(
                        body.face_surface(f).unwrap(),
                        Surface::Cylinder { .. } | Surface::Cone(_)
                    )
                })
        })
        .map(|e| {
            let curve = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .expect("a certified edge");
            let (t0, t1) = curve.params();
            (curve.carrier().mid_point(t0, t1).y, curve.carrier().kind())
        })
        .collect();
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    edges.into_iter().map(|(_, kind)| kind).collect()
}

/// The faces of the one flat of `body` that `normal` is square to.
fn the_flat(body: &Body<f64>, normal: Vec3<f64>) -> (Vec<FaceKey>, f64) {
    let along = |face| match body.face_surface(face).unwrap() {
        Surface::Plane { frame } => frame.axis().dot(normal.normalize()),
        _ => 0.0,
    };
    charts(body)
        .into_iter()
        .map(|faces| (along(faces[0]), faces))
        .filter(|(along, faces)| along.abs() > 0.999 && faces.len() == 2)
        .map(|(along, faces)| (faces, along.signum()))
        .next()
        .expect("FIXTURE: the notch parts the flat")
}

/// The flat of `operand` along `normal` moved out by `by`: its edges on the
/// wall take the kinds `want`, nearest first, and the body finishes.
fn takes_one(operand: &AtRestBody<f64>, normal: Vec3<f64>, by: f64, want: &[CurveKind], tol: Tol) {
    let mut body: Body<f64> = operand.clone().into_body();
    let (flat, sign) = the_flat(&body, normal);
    topo::replace_faces_offset(&mut body, &flat, by * sign, tol, WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("by {by:e}: the flat moves, got {e:?}"));
    assert_eq!(
        kinds_on_the_flat(&body, &flat),
        want,
        "by {by:e}: the edges on one plane and one wall take one curve"
    );
    drop(finished("the moved solid", body, tol));
}

/// **The short edge and the long one take one curve.** The flat moves by
/// `r/10`, either way. Over a short edge the lean is within ε, and over a
/// long one it is `50·ε`: chosen for each edge alone, the short ones take
/// the wall's rulings and the long ones the ellipse, which part by
/// `100·ε` where the long edge ends.
#[test]
fn a_short_and_a_long_edge_on_a_leaned_flat_take_one_section() {
    let tol = Tol::witness();
    let r = radius(tol.eps());
    let operand = notched_flat(r, tol);
    for by in [-0.1 * r, 0.1 * r] {
        takes_one(&operand, Vec3::unit_x(), by, &[CurveKind::Ellipse; 4], tol);
    }
}

/// **A cone's flat a hair off a ruling's slope takes one conic**, short edge
/// and long. The flat stands `ε/2s` off parallel to a generator of a cone of
/// 45°, and over the short edges alone the section reads as the parabola,
/// where over the long ones it is an ellipse or a hyperbola: `lean` says
/// which.
#[test]
fn a_flat_a_hair_off_a_generators_slope_takes_one_conic() {
    let tol = Tol::witness();
    let s = (1e6 * tol.eps()).min(1.0);
    for (lean, want) in [(-0.5, CurveKind::Nurbs), (0.5, CurveKind::Ellipse)] {
        let slope = core::f64::consts::FRAC_PI_4 + lean * tol.eps() / s;
        let normal = Vec3::new(slope.cos(), -slope.sin(), 0.0);
        let cone = [(0.0, 0.25), (0.25, 0.25), (30.0, 30.0), (0.0, 30.0)];
        let cut = flatted(
            &cone.map(|(x, y)| (x * s, y * s)),
            (Point3::origin() + normal * (-0.1 * s), normal),
            tol,
        );
        let operand = slotted(&cut, -0.05 * s, 40.0 * s, (0.6 * s, 0.8 * s), tol);
        takes_one(&operand, normal, -0.02 * s, &[want; 4], tol);
    }
}

/// **A flat moved to a few ε off a cone's apex takes one curve.** It leans
/// `0.005` off a ruling of a cone of 60°, and moves to `0.06·ε` off the
/// apex. The short edges begin beside the apex and the long ones far out.
#[test]
fn a_flat_moved_up_to_an_apex_takes_one_section() {
    let tol = Tol::witness();
    let lean: f64 = 0.005;
    let slope = core::f64::consts::FRAC_PI_3 - lean.asin();
    let normal = Vec3::new(slope.cos(), -slope.sin(), 0.0);
    let (near, tan) = (0.0125, core::f64::consts::FRAC_PI_3.tan());
    let cut = flatted(
        &[
            (0.0, near),
            (near * tan, near),
            (4.0 * tan, 4.0),
            (0.0, 4.0),
        ],
        (Point3::origin() + normal * -0.005, normal),
        tol,
    );
    let operand = slotted(&cut, -0.05, 8.0, (2.0 * near, 3.0), tol);
    let by = 0.005 - 12.0 * lean * tol.eps();
    takes_one(&operand, normal, by, &[CurveKind::Nurbs; 4], tol);
}

/// **Edges far apart are read no nearer the apex than they are.** A flat on a
/// cone of `tan α = 0.3` moves to `ε/2` off its axis, and all four edges, the
/// nearest `0.5` from the apex, take rulings. A ball round the four holds the
/// apex, and over it the section reads as neither the rulings nor the
/// hyperbola.
#[test]
fn a_flat_moved_up_to_a_cones_axis_takes_its_rulings() {
    let tol = Tol::witness();
    let cut = flatted(
        &[(0.0, 0.5), (0.15, 0.5), (1.5, 5.0), (0.0, 5.0)],
        (Point3::new(0.05, 0.0, 0.0), Vec3::unit_x()),
        tol,
    );
    let operand = slotted(&cut, -0.2, 4.0, (1.5, 2.5), tol);
    let by = 0.5 * tol.eps() - 0.05;
    takes_one(&operand, Vec3::unit_x(), by, &[CurveKind::Line; 4], tol);
}

/// **An edge that leaves the region its pair was read over is read again with
/// the pair.** A flat on a cone of 45°, `0.05` steeper than its side and `0.4`
/// from the apex, moves out by `0.02`. Its nearest edge is one arc, over the
/// hyperbola's tip. It slides farther than its middle says, out of the first
/// region, and the pair is read over what all three became.
#[test]
fn a_flat_whose_edge_slides_past_its_region_takes_one_section() {
    let tol = Tol::witness();
    let slope = core::f64::consts::FRAC_PI_4 - 0.05;
    let normal = Vec3::new(slope.cos(), -slope.sin(), 0.0);
    let cut = flatted(
        &[(0.0, 0.05), (0.05, 0.05), (6.0, 6.0), (0.0, 6.0)],
        (Point3::origin() + normal * -0.4, normal),
        tol,
    );
    let operand = slotted(&cut, -0.05, 40.0, (1.0, 1.4), tol);
    takes_one(&operand, normal, 0.02, &[CurveKind::Nurbs; 3], tol);
}
