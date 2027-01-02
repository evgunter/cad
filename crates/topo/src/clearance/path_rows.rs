//! **A head's path of the face's chart** (`super::within_by_path`): its
//! bound and its bow against sampled points, and heads that leave a
//! spline face, cross what a spline chart has that a closed form has not
//! (its domain's end, a crease, a seam, a second sheet), or run past the
//! face's trim, each against its leave in closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::{Band, Interval, Point3, Size, Tol, Vec3, spline::KnotVector};

use super::rows::{carriers, cube_top, on_body};
use super::{
    Feet, Foot, HeadStop, RunStop, Stretch, Way, Window, Within, gives_up, head_least, head_level,
    head_to, hi, path_beside, piece_within, separation, within_band_from,
};
use crate::cell_region::{
    BoundaryStop, FacePath, NearPiece, StopError, lift_boundary, path_on_face,
};
use crate::spline_region::rows::{rect, ruled, sheet, sheet_round_a_point, square_tube, twisted};
use crate::test_support_fixtures::exact_segment;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn at(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// The sheet `v·((1 − u)·a + u·b) + u·v·(1 − v)·c`, its side `v = 0` one
/// point: degree 1 in `u`, 2 in `v`.
fn collapsed() -> NurbsSurface<f64> {
    let (o, a, b) = (
        Point3::new(0.1, 0.2, -0.1),
        Vec3::new(1.0, 0.0, 0.2),
        Vec3::new(0.3, 0.9, 0.0),
    );
    let bulge = Vec3::new(0.0, 0.2, 0.4);
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![o, o + a * 0.5, o + a, o, o + b * 0.5 + bulge * 0.5, o + b],
        vec![1.0, 0.8, 1.0, 1.0, 1.3, 1.0],
    )
    .unwrap()
}

/// **A path's bound holds every point of the stretch, and its bow every
/// point of the path**, on every carrier with a chart of its own: a plane,
/// a sphere, a cylinder, a cone, a torus, a spindle sheet, and splines
/// with a crease, a seam and a collapsed side. The places are random ones
/// of the chart and the stretch a segment beside them or an arc anywhere,
/// so nothing is presumed of the places, which are guesses.
///
/// Red where the stretch's bound is read at the middle alone, where the
/// path's own turning is left out of either, and where a crease between
/// the two places is passed over.
#[test]
fn a_paths_bounds_hold_its_every_point() {
    let mut rng = test_utils::fuzz::start("a_paths_bounds");
    let replay = test_utils::fuzz::replay();
    let window = |what: &str| match what {
        "sphere" => ((-4.0, 4.0), (-1.5, 1.5)),
        "cone" => ((-4.0, 4.0), (-1.0, 1.5)),
        "apple" => ((-4.0, 4.0), (-1.5, 1.5)),
        "lemon" => ((-4.0, 4.0), (-1.0, 1.0)),
        "spline" => ((0.0, 1.0), (0.0, 1.0)),
        _ => ((-4.0, 4.0), (-4.0, 4.0)),
    };
    let spline = |net: NurbsSurface<f64>| ("spline", Surface::Nurbs(std::sync::Arc::new(net)));
    let mut all = carriers();
    all.extend([
        spline(twisted(0.6)),
        spline(ruled(&[(0.0, 0.0), (1.0, 0.0), (1.2, 1.0)])),
        spline(square_tube()),
        spline(collapsed()),
    ]);
    let mut bent = 0;
    for (what, surface) in all {
        let lifted = surface.fixture_at(geom_core::lift::Certified);
        let (us, vs) = window(what);
        for _ in 0..test_utils::fuzz::scaled(60) {
            let near = |rng: &mut test_utils::fuzz::Rng, x: f64, (lo, hi): (f64, f64)| {
                let step = rng.log_uniform(1e-6, 1.0) * if rng.below(2) == 0 { -1.0 } else { 1.0 };
                (x + step * (hi - lo)).clamp(lo, hi)
            };
            let from = (rng.range(us.0, us.1), rng.range(vs.0, vs.1));
            let to = (near(&mut rng, from.0, us), near(&mut rng, from.1, vs));
            let off = rng.log_uniform(1e-9, 0.1);
            let mut beside = |uv: (f64, f64)| {
                let mut step = || rng.range(-off, off);
                surface.eval(uv.0, uv.1) + Vec3::new(step(), step(), step())
            };
            let (a, b) = (beside(from), beside(to));
            let xyz = |p: Point3<f64>| [p.x, p.y, p.z];
            let (curve, t) = if rng.below(2) == 0 && (b - a).norm() > 1e-12 {
                let (line, (_, length)) = exact_segment(xyz(a), xyz(b));
                (line, (0.0, super::place_mid(length)))
            } else {
                let mut side = || rng.range(-1.0, 1.0);
                let n = Vec3::new(side(), side(), side() + 1.5);
                let r = side().abs() + 0.1;
                let arc = Curve3::circle(a, n, Size::fixture(r), n.cross(Vec3::unit_x()));
                let (t0, span) = (side(), side().abs() + 1e-3);
                (arc.fixture_at(geom_core::lift::Certified), (t0, t0 + span))
            };
            let s = Stretch::of(&curve, t).unwrap();
            let feet = [(t.0, from), (t.1, to)].map(|(t, uv)| Foot {
                at: uv,
                off: hi(separation(
                    &curve.eval(at(t)),
                    &lifted.point_eval(uv.0, uv.1),
                )),
            });
            let Some((bound, path)) = path_beside(&s, feet, &lifted) else {
                panic!("a stretch has a path: {what} {replay}");
            };
            let ends = [from, to].map(|(u, v)| surface.eval(u, v));
            for k in 0..=64 {
                let f = f64::from(k) / 64.0;
                let lerp = |a: f64, b: f64| a + (b - a) * f;
                let p = surface.eval(lerp(from.0, to.0), lerp(from.1, to.1));
                let c = curve.eval(at(lerp(t.0, t.1))).map(super::place_mid);
                let chord = ends[0] + (ends[1] - ends[0]) * f;
                let (gap, bows) = ((c - p).norm(), (p - chord).norm());
                bent += usize::from(bows > 1e-3);
                assert!(
                    gap <= bound + 1e-12 && bows <= path.bow + 1e-12,
                    "{what} at {f}, {from:?} to {to:?}: {gap:e} of {bound:e}, bow {bows:e} of \
                     {:e}; {replay}",
                    path.bow
                );
            }
        }
    }
    assert!(bent > 1000, "paths that bow: {bent}; {replay}");
}

/// **A path's bow holds the risers its ends and its middle miss**: over a
/// staircase of creases, both ends and the middle on treads, where the
/// chart's rate is one and the same, and along one place of `u` and across
/// it. Red where the rate is read at the path's two ends alone.
#[test]
fn a_staircase_paths_bow_holds_its_risers() {
    let stairs = ruled(&[
        (0.0, 0.0),
        (1.0, 0.0),
        (2.0, 1.0),
        (3.0, 1.0),
        (4.0, 2.0),
        (5.0, 2.0),
    ]);
    let lifted =
        Surface::Nurbs(std::sync::Arc::new(stairs.clone())).fixture_at(geom_core::lift::Certified);
    for (u0, u1) in [(0.5, 0.5), (0.25, 0.75), (0.0, 0.0), (1.0, 1.0)] {
        let path = FacePath::between(&lifted, [(u0, 0.1), (u1, 0.9)]);
        let at = |f: f64| stairs.eval(u0 + (u1 - u0) * f, 0.1 + 0.8 * f);
        let (a, b) = (at(0.0), at(1.0));
        let bows = (0..=200)
            .map(|k| f64::from(k) / 200.0)
            .map(|f| (at(f) - (a + (b - a) * f)).norm())
            .fold(0.0, f64::max);
        assert!(
            0.1 < bows && bows <= path.bow + 1e-12,
            "u from {u0} to {u1}: it bows {bows:e} of {:e}",
            path.bow
        );
    }
}

/// **A path is in the face only where its bow clears the trim too**, and
/// every stop of it: on the described cube's top face,
/// - a chord along the front edge `5ε` inside it, whose stop's error is
///   about `ε`: in the face where it is straight, undecided where it may
///   bow `4.5ε`, and so with its chord as far outside;
/// - a path from the middle out across each of the four sides in turn,
///   which no other stop is near: not in the face, though it starts there;
/// - a path in the face's interior through a vertex standing alone.
///
/// Red where the bow is dropped from the clearance, where any one edge of
/// the walk is left out of the stops, and where the vertices are.
#[test]
fn a_path_that_may_bow_to_the_trim_or_crosses_a_stop_is_not_in_the_face() {
    let (body, face) = cube_top(Tol::witness());
    let stored = body.face(face).unwrap().surface().unwrap();
    let Surface::Plane { frame } = *stored else {
        unreachable!()
    };
    let lifted = stored.fixture_at(geom_core::lift::Certified);
    let eps = band().zero();
    let top = frame.origin().z;
    let place = |x: f64, y: f64| {
        let d = Point3::new(x, y, top) - frame.origin();
        (d.dot(frame.u_ref()), d.dot(frame.v_ref()))
    };
    let boundary = lift_boundary(&body, face, band());
    let on = |y: f64, bow: f64| {
        let places = [place(0.3, y), place(0.6, y)];
        let mut path = FacePath::between(&lifted, places);
        path.bow = bow;
        path_on_face(&body, face, (stored, &lifted, &boundary), &path, band())
    };
    assert!(on(5.0 * eps, 0.0), "straight, inside");
    assert!(!on(5.0 * eps, 4.5 * eps), "it may bow to the trim");
    assert!(!on(-5.0 * eps, 0.0), "outside");

    let runs = |stops: &[BoundaryStop], from: (f64, f64), to: (f64, f64)| {
        let path = FacePath::between(&lifted, [place(from.0, from.1), place(to.0, to.1)]);
        path_on_face(&body, face, (stored, &lifted, stops), &path, band())
    };
    let middle = (0.5, 0.5);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let out = |d: f64| (0.5 + d * dx, 0.5 + d * dy);
        assert!(runs(&boundary, middle, out(0.4)), "short of ({dx}, {dy})");
        assert!(!runs(&boundary, middle, out(0.6)), "across ({dx}, {dy})");
    }
    let alone = Point3::new(at(0.5), at(0.5), at(top));
    let mut pierced = boundary.clone();
    pierced.push(BoundaryStop::Vertex(alone, StopError::Certified(eps)));
    let through = [(0.25, 0.5), (0.625, 0.5)];
    assert!(runs(&boundary, through[0], through[1]), "nothing there");
    assert!(!runs(&pierced, through[0], through[1]), "through a vertex");
}

/// **A path stays on one nappe of a cone, wherever the cone is held**: heads
/// down a ruling of a cone's cap, as built and a hundred-millionth off it,
/// through an apex that no vertex of the face marks (tier 3 refuses such a
/// body: it is where the apex is no stop). Each ends at the level past the
/// apex, the cap's nearest point from there on, and not on the other nappe,
/// which is the carrier's and not the face's. A head that stays short of the
/// apex runs its length.
///
/// The cone is held at its apex, and at circles on both of its nappes, each
/// within the heads' reach and past it. Red where a path may cross from one
/// nappe to the other: the heads take all they are asked, 0.4 past the apex.
/// Red too where a nappe is read as the sign of `v`: from a circle past the
/// reach they take all, and from one within it the short head is refused.
#[test]
fn a_head_through_an_apex_stays_on_the_faces_nappe() {
    use crate::test_support_fixtures::{cone_cap, cone_cap_held};
    let level = head_level(band());
    let along = Vec3::new(0.5f64.sin(), 0.0, 0.5f64.cos());
    for held in [0.0, 0.2, 0.8, -0.2, -0.8] {
        let (body, face) = if held == 0.0 {
            cone_cap(0.5, 1.0, Tol::witness())
        } else {
            cone_cap_held(0.5, 1.0, held, Tol::witness())
        };
        let reached = |from: Point3<f64>, to: Point3<f64>| {
            let (line, (_, length)) = exact_segment([from.x, from.y, from.z], [to.x, to.y, to.z]);
            let span = (0.0, super::place_mid(length));
            crate::clearance::head_on(&body, face, &line, span, band())
                .unwrap()
                .reached
        };
        for (slant, tilt) in [(0.5, 0.0), (0.5, 1e-8), (0.1, 0.0)] {
            let from = Point3::origin() + along * slant;
            let to = Point3::origin() - along * 0.4 + Vec3::unit_y() * tilt;
            let got = reached(from, to);
            assert!(
                (0.999 * slant..=slant + 1.001 * level).contains(&got),
                "held at {held}, from the slant {slant}, {tilt:e} off: {got:e}"
            );
        }
        let short = reached(
            Point3::origin() + along * 0.5,
            Point3::origin() + along * 0.05,
        );
        assert!(
            (short - 0.45).abs() <= level,
            "held at {held}, short of the apex: {short:e}"
        );
    }
}

/// **A foot on a seam is read from either side of it**: on a square ring of
/// square section, closed both ways and flat about its chart's corner, a
/// short segment from the corner's point into each quadrant, read from
/// either end, has its two feet beside each other in the chart. A segment
/// that starts just past the seam and runs across it is no exception to
/// the search: its ends' feet are found, one on either side.
///
/// Red where a search held at the domain's end is not taken on from the
/// other one, or is only where the point across is already within the
/// level, and where a corner is tried across one axis alone.
#[test]
fn a_foot_beside_a_seam_is_found_from_either_side_of_it() {
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let section = [
        (1.5, 0.0),
        (1.5, 0.5),
        (0.5, 0.5),
        (0.5, -0.5),
        (1.5, -0.5),
        (1.5, 0.0),
    ];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| section.map(|(r, z)| Point3::new(x * r, y * r, z)))
        .collect();
    let knots =
        || KnotVector::clamped(vec![0.0, 0.0, 0.125, 0.375, 0.625, 0.875, 1.0, 1.0], 1).unwrap();
    let chart = NurbsSurface::new(knots(), knots(), control, vec![1.0; 36]).unwrap();
    let surface = Surface::Nurbs(std::sync::Arc::new(chart)).fixture_at(geom_core::lift::Certified);
    let level = head_level(band());
    let feet = |from: [f64; 2], to: [f64; 2], from_end: bool| {
        let (line, (_, length)) = exact_segment([1.5, from[0], from[1]], [1.5, to[0], to[1]]);
        let t = (0.0, super::place_mid(length));
        Feet::on(&line, (&surface, &[]), level).of_piece(Way::along(t, from_end))
    };
    for (y, z) in [
        (1.0, 1.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, 0.0),
        (0.0, -1.0),
    ] {
        for from_end in [false, true] {
            let to = [0.02 * y, 0.03 * z];
            let Some([a, b]) = feet([0.0; 2], to, from_end) else {
                panic!("feet toward ({y}, {z}), from its end {from_end}");
            };
            let apart = (a.at.0 - b.at.0).abs().max((a.at.1 - b.at.1).abs());
            assert!(
                apart < 0.02 && a.off.max(b.off) < 1e-12,
                "toward ({y}, {z}), from its end {from_end}: {a:?} {b:?}"
            );
        }
    }
    // Past the level of the seam: nearer it, an end is held to the seam.
    let across = feet([100.0 * level, 0.1], [-0.02, 0.1], false);
    assert!(
        across.is_some_and(|[a, b]| a.off.max(b.off) < 1e-12),
        "across the seam: {across:?}"
    );
}

/// A head's reach along the unit direction `d` from `p`, up to `len`,
/// against the face on `chart` bounded by the chart polygon `uv`.
fn head(
    chart: &NurbsSurface<f64>,
    uv: &[(f64, f64)],
    p: Point3<f64>,
    d: Vec3<f64>,
    len: f64,
) -> f64 {
    head_at(chart, uv, p, d, len, band())
}

/// [`head`], at a band given it.
fn head_at(
    chart: &NurbsSurface<f64>,
    uv: &[(f64, f64)],
    p: Point3<f64>,
    d: Vec3<f64>,
    len: f64,
    band: Band,
) -> f64 {
    let (body, face) = sheet(chart, uv);
    let q = p + d * len;
    let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [q.x, q.y, q.z]);
    crate::clearance::head_on(&body, face, &line, (0.0, super::place_mid(length)), band)
        .unwrap()
        .reached
}

/// The first length past which `off` is over the level, by halving
/// between `0` and `far`, where it is.
fn leaves_at(off: impl Fn(f64) -> f64, far: f64) -> f64 {
    leaves(off, far, head_level(band()))
}

/// [`leaves_at`], at a level given it.
fn leaves(off: impl Fn(f64) -> f64, far: f64, level: f64) -> f64 {
    let (mut a, mut b) = (0.0, far);
    for _ in 0..90 {
        let m = 0.5 * (a + b);
        if off(m) <= level { a = m } else { b = m }
    }
    a
}

/// **A head leaving a spline face from its corner ends at its leave**: a
/// wall that turns along its rulings (`z = 0.6·x·y`, the shape a twisted
/// loft's wall has at its corner), from each of two corners into the face,
/// at sines from `1e-4` to 0.8: the wall's leave, by its own form. At the
/// run's band, and at one of `ε = 2e-12` whatever the run's.
///
/// Red at the finer band where a place beside the trim is placed only past a
/// distance near the whole band, as the run's admission floor is: at a corner
/// no path is then placed, and the head stops inside the band.
///
/// Red where a spline face's stop is cleared at the band: the steep heads
/// stop at the sides' leaves. Red where such a face is not read: the head
/// of the sine `0.04` stops a ninth of the way, where the corner's sides
/// leave the level.
#[test]
fn a_head_leaving_a_spline_faces_corner_ends_at_its_leave() {
    let c = 0.6;
    let chart = twisted(c);
    let fine = Band::new(2e-12, 2e-11).unwrap();
    // Its distance to the wall, to second order in it: far under the
    // rows' margin at the level.
    let off = |p: Point3<f64>| {
        (p.z - c * p.x * p.y).abs() / (1.0 + (c * p.x).powi(2) + (c * p.y).powi(2)).sqrt()
    };
    for (band, corner, turn) in [band(), fine]
        .into_iter()
        .flat_map(|band| [(band, (0.1, 0.1), 1.0), (band, (0.9, 0.9), -1.0)])
    {
        let level = head_level(band);
        for (a, b) in [(1.0, 1.0), (0.4, 1.0)] {
            for sine in [1e-4, 1e-2, 0.04, 0.1, 0.5, 0.8] {
                let p = chart.eval(corner.0, corner.1);
                let j = chart.ders(corner.0, corner.1);
                let along = (j.du * (turn * a) + j.dv * (turn * b)).normalize();
                let n = j.du.cross(j.dv).normalize();
                let d = along * (1.0f64 - sine * sine).sqrt() + n * sine;
                // It bends off the wall's own ruling: the head may leave
                // on either side, so the first leave is walked to.
                let mut far = level;
                while off(p + d * far) <= level {
                    far *= 1.05;
                }
                let want = leaves(|s| off(p + d * s), far, level);
                let got = head_at(&chart, &rect((0.1, 0.9), (0.1, 0.9)), p, d, 0.05, band);
                assert!(
                    off(p + d * got) >= 0.999 * head_least(band) && got <= 1.000_01 * want,
                    "{band:?}, from {corner:?} along ({a}, {b}) at sine {sine}: {got:e} of {want:e}"
                );
            }
        }
    }
}

/// **A head from a corner where the chart's side is a point ends at its
/// leave**: two flat triangles that meet in a crease, their chart the fan of
/// rays from their shared corner, so that every place of one side is that
/// corner. A straight edge leaves the corner with a foot on each triangle, the
/// nearer one the second's; it is nearer to both than to any of their sides.
/// Its distance grows as it goes, by the least over the fan's rays.
///
/// Red where a search held at the corner does not go on from the nearest ray:
/// it finds the first triangle's foot, and the head ends as at a leave inside
/// the band. Red where a path beside the corner is led on only eight times:
/// none is placed, and the head stops short. Red in time, ten minutes for a
/// second, where a foot's side is read by its point in space.
#[test]
fn a_head_from_a_side_that_is_a_point_ends_at_its_leave() {
    let o = Point3::new(0.1, 0.2, -0.1);
    // Rays at a slope to the edge's direction `x`, turned about it.
    let ray = |slope: f64, turn: f64| Vec3::new(1.0, slope * turn.cos(), slope * turn.sin());
    let (sin, cos) = 0.3_f64.sin_cos();
    let pose = |v: Vec3<f64>| Vec3::new(cos * v.x - sin * v.y, sin * v.x + cos * v.y, v.z);
    for slope in [0.2, 1.0, 1.5] {
        let rays = [0.0, 1.5, 3.8].map(|turn| pose(ray(slope, turn)));
        let fan = NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            vec![o, o, o, o + rays[0], o + rays[1], o + rays[2]],
            vec![1.0; 6],
        )
        .unwrap();
        let turn = [(0.0, 0.0), (0.9, 0.0), (0.9, 0.5), (0.9, 1.0), (0.0, 1.0)];
        let (body, face) = sheet_round_a_point(&fan, &turn);
        let d = pose(Vec3::unit_x());
        // The least sine to a ray, each a place on a triangle's far side.
        let sine = (0..=4000)
            .map(|k| {
                let at = fan.eval(1.0, f64::from(k) / 4000.0) - o;
                at.cross(d).norm() / at.norm()
            })
            .fold(f64::INFINITY, f64::min);
        let q = o + d * 0.05;
        let (line, (_, length)) = exact_segment([o.x, o.y, o.z], [q.x, q.y, q.z]);
        let span = (0.0, super::place_mid(length));
        let head = crate::clearance::head_on(&body, face, &line, span, band()).unwrap();
        let off = head.reached * sine;
        assert!(
            off >= 0.999 * head_least(band())
                && off <= 1.000_01 * head_level(band())
                && head.stop == Some(HeadStop::Leave),
            "rays at a slope of {slope}, the least sine {sine}: {off:e} off, {head:?}"
        );
    }
}

/// The clamped knots of a chart's axis cut into `cells` even ones, simple
/// inside, and the places between them.
fn even(degree: usize, cells: u32) -> (KnotVector, Vec<f64>) {
    let inner: Vec<f64> = (1..cells)
        .map(|k| f64::from(k) / f64::from(cells))
        .collect();
    let ends = |x: f64| vec![x; degree + 1];
    let knots = [ends(0.0), inner.clone(), ends(1.0)].concat();
    (KnotVector::clamped(knots, degree).unwrap(), inner)
}

/// The flat triangles from `o` between each two of `rays`, on one chart: the
/// fan's side `u = 0` is `o`.
fn creased_fan(o: Point3<f64>, rays: &[Vec3<f64>]) -> NurbsSurface<f64> {
    let far = rays.iter().map(|&ray| o + ray);
    let control = vec![o; rays.len()].into_iter().chain(far).collect();
    let cells = u32::try_from(rays.len() - 1).unwrap();
    let weights = vec![1.0; 2 * rays.len()];
    NurbsSurface::new(even(1, 1).0, even(1, cells).0, control, weights).unwrap()
}

/// Asserts that heads along each of `edges`, straight from the corner that is
/// the side `u = 0` of `fan`, end at their leaves of the face out to `u = 0.9`,
/// or run the edge out short of it. The distance grows by the least sine to a
/// ray that the fan leaves the corner by.
fn heads_leave_the_fan(what: &str, fan: &NurbsSurface<f64>, cells: u32, edges: &[Vec3<f64>]) {
    let far = even(1, cells).1.into_iter().map(|v| (0.9, v));
    let near = [(0.0, 0.0), (0.9, 0.0)];
    let turn: Vec<_> = (near.into_iter().chain(far))
        .chain([(0.9, 1.0), (0.0, 1.0)])
        .collect();
    let (body, face) = sheet_round_a_point(fan, &turn);
    let o = fan.eval(0.0, 0.0);
    for (k, &d) in edges.iter().enumerate() {
        // On a grid, and then closer about the least.
        let (mut sine, mut at) = (1.0, 0.5);
        for wide in [0.5, 0.01, 1e-4, 1e-6] {
            let about: f64 = at;
            for k in -100..=100 {
                let v = (about + wide * f64::from(k) / 100.0).clamp(0.0, 1.0);
                let ray = fan.ders(0.0, v).du.normalize();
                let (cos, across) = (ray.dot(d), ray.cross(d).norm());
                if cos > 0.0 && across < sine {
                    (sine, at) = (across, v);
                }
            }
        }
        let q = o + d * 0.2;
        let (line, (_, length)) = exact_segment([o.x, o.y, o.z], [q.x, q.y, q.z]);
        let span = (0.0, super::place_mid(length));
        let head = crate::clearance::head_on(&body, face, &line, span, band()).unwrap();
        let off = head.reached * sine;
        let left = off >= 0.999 * head_least(band()) && head.stop == Some(HeadStop::Leave);
        assert!(
            (left || head.stop.is_none()) && off <= 1.01 * head_level(band()),
            "{what}, edge {k}, the least sine {sine}: {off:e} off, {head:?}"
        );
    }
}

/// **Such a head ends at its leave whichever cell of the chart it is
/// nearest**: a fan of three flat triangles, creased along two rays, and one
/// smooth over three cells, which bulges either way between the corner and a
/// straight far side. The edges stand beside each of five rays, to either
/// side of the fan.
///
/// Red where a cell's nearest ray is taken from the seeds' alone and not closed
/// in on. Red, but at `ε = 1e-6`, where a path of one place is not led on: where the edge passes
/// from one flat triangle to the next no piece has both its feet on one, and
/// the head stops at the crease.
#[test]
fn a_head_from_a_point_side_ends_at_its_leave_beside_any_cell() {
    let o = Point3::new(0.1, 0.2, -0.1);
    let rays = [
        (1.0, 0.0, 0.5),
        (0.7, 0.8, -0.4),
        (0.3, 1.0, 0.5),
        (-0.4, 0.8, -0.3),
    ];
    let creased = creased_fan(o, &rays.map(|(x, y, z)| Vec3::new(x, y, z)));
    let smooth = {
        // `o + u·l + u·(0.9 − u)·b`: `l` runs straight across, and `b` is
        // nothing on either side.
        let l = [0.0, 1.0 / 6.0, 0.5, 5.0 / 6.0, 1.0]
            .map(|v| Vec3::new(1.0 - 1.4 * v, 0.2 + 0.8 * v, 0.0));
        let b = [0.0, 0.9, -0.9, 0.9, 0.0].map(|z| Vec3::new(0.0, 0.0, z));
        let row = |on: f64, bulge: f64| [0, 1, 2, 3, 4].map(|k| o + l[k] * on + b[k] * bulge);
        let control = [row(0.0, 0.0), row(0.5, 0.45), row(1.0, -0.1)].concat();
        NurbsSurface::new(even(2, 1).0, even(2, 3).0, control, vec![1.0; 15]).unwrap()
    };
    // The smooth fan leaves its rays by its own bend, which a head beside one
    // at a sine of a thousandth is long enough to meet.
    for (what, fan, tilts) in [
        ("creased", creased, &[1e-3, 0.03, 0.3][..]),
        ("smooth", smooth, &[0.03, 0.3]),
    ] {
        let ray = |v: f64| fan.ders(0.0, v).du.normalize();
        let beside = |k: u32| {
            let v = f64::from(k) / 6.0;
            let normal = ray(v).cross(ray(v + 1e-3)).normalize();
            let tilts = tilts.iter().flat_map(|&tilt| [-tilt, tilt]);
            tilts.map(move |tilt| (ray(v) + normal * tilt).normalize())
        };
        let edges: Vec<_> = (1..=5).flat_map(beside).collect();
        heads_leave_the_fan(what, &fan, 3, &edges);
    }
}

/// **A head along a crease of the fan ends at its leave**, the edge turned off
/// the crease by a fifty-thousandth to either side: its foot is in one of the
/// crease's two cells, and its nearest ray of either is all but the crease.
///
/// Red at `ε = 1e-9` where one search is started for the whole fan, and stays
/// in the cell it starts in, and where none is, and the foot is taken at the
/// nearest ray's own place.
#[test]
fn a_head_along_a_crease_of_a_point_side_ends_at_its_leave() {
    let rays = [
        (0.618, 1.3368, 0.2171),
        (-0.5853, 0.9827, 0.5769),
        (-0.6212, 0.4601, -0.1098),
        (-0.8031, -0.2655, 0.3655),
    ]
    .map(|(x, y, z)| Vec3::new(x, y, z));
    let fan = creased_fan(Point3::new(0.1, 0.2, -0.1), &rays);
    let off = Vec3::new(0.623, 0.057, 0.781) * 1.85e-5;
    let edges =
        [1, 2].map(|k| [-1.0, 1.0].map(|side| (rays[k].normalize() + off * side).normalize()));
    heads_leave_the_fan("creased", &fan, 3, &edges.concat());
}

/// **A head from a slanted chart's sharp corner ends at its leave**: a wall
/// whose two chart directions stand a thirtieth of a radian apart, from each
/// of its two sharp corners, where a margin metered by the chart falls short
/// of the trim's distance by about that slant. Red where the path's station
/// is placed at the band and not led on (`cell_region::path_on_face`).
#[test]
fn a_head_from_a_slanted_charts_sharp_corner_ends_at_its_leave() {
    let slant = 0.03;
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, slant, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(2.0, slant, 0.6 * slant),
    ];
    let chart = NurbsSurface::new(knots(), knots(), control, vec![1.0; 4]).unwrap();
    let sine = 1e-3;
    let least = head_least(band()) / head_level(band());
    // The wall is `z = 0.6·y·(x − y/slant)`: a point's distance to it, to
    // second order in it.
    let off = |p: Point3<f64>| {
        let u = p.x - p.y / slant;
        let slope = (0.6 * p.y).hypot(0.6 * (u - p.y / slant));
        (p.z - 0.6 * p.y * u).abs() / slope.hypot(1.0)
    };
    for (corner, a, b) in [((0.9, 0.1), -1.0, 1.0), ((0.1, 0.9), 1.0, -1.0)] {
        for (a, b) in [(0.5 * a, b), (a, 0.5 * b)] {
            let j = chart.ders(corner.0, corner.1);
            let along = (j.du * a + j.dv * b).normalize();
            let n = j.du.cross(j.dv).normalize();
            let d = along * (1.0f64 - sine * sine).sqrt() + n * sine;
            let from = chart.eval(corner.0, corner.1);
            let got = head(&chart, &rect((0.1, 0.9), (0.1, 0.9)), from, d, 0.05);
            // At a wide ε the wall bends off the edge before the sine alone
            // would bring it to the level.
            let mut far = head_level(band());
            while off(from + d * far) <= head_level(band()) {
                far *= 1.05;
            }
            let want = leaves_at(|s| off(from + d * s), far);
            assert!(
                (0.99 * least * want..=1.01 * want).contains(&got),
                "from {corner:?} along ({a}, {b}): {got:e} of {want:e}"
            );
        }
    }
}

/// **A segment between two loose points reads no farther than twice its
/// length off them**: its ends enclosed to a tenth of its length up to
/// just under the half that leaves the length no low end. Red where the
/// segment is read as a line though its length is decided to no better than
/// a factor of three: with ends to a fifth it reads 2.7 lengths past them,
/// and to 0.499 more than two thousand.
#[test]
fn a_chord_of_loose_ends_reads_no_farther_than_twice_its_length() {
    let end = |x: f64, w: f64| {
        let about = |x: f64| Interval::from_bounds(x - w, x + w);
        Point3::new(about(x), about(0.0), about(0.0))
    };
    for w in [1e-13, 0.1, 0.15, 0.2, 0.3, 0.4, 0.499] {
        let read = match NearPiece::chord([end(0.0, w), end(1.0, w)]) {
            NearPiece::Point(hull) => hull,
            NearPiece::Span(edge) => {
                let (t0, t1) = edge.span();
                let (a, b) = (super::place(t0).0, super::place(t1).1);
                edge.carrier().eval(Interval::from_bounds(a, b))
            }
        };
        let far = [hi(read.x) - 1.0, hi(read.y), hi(read.z)];
        assert!(
            far.iter().all(|far| *far <= 2.0),
            "ends to {w}: past them by {far:?}"
        );
    }
}

/// **A head runs no farther than the face, and through what is no edge of
/// it**:
/// - past the end of the chart's domain, where the wall's form goes on and
///   the face does not, and past a trim inside the domain: to the level
///   off that side;
/// - over a crease, the floor of a roof whose other half rises at half a
///   right angle: to the level off the rising half;
/// - across a closed chart's seam, on it, three tenths and eight tenths of
///   the level off it: to the level past the face's far side. From eight
///   tenths the far side's own stratum takes the edge up only six and a half
///   `ε` past that side, so the path has to be cleared of the side to within
///   the reading about a piece's middle, 2.2 `ε`, and not at the band;
/// - from a vertex on the seam and from a side beside it, into the face on
///   either hand: to the edge's leave.
///
/// Red where a path may leave the domain, where one is read across a crease
/// by one side's partials, where a seam stops a head, where a spline face's
/// stop is cleared at the band, where a search held at the seam does not go
/// on from its other side, and where the place an edge runs off the face at
/// is halved to and not guessed.
#[test]
fn a_head_ends_where_a_spline_face_does_and_not_at_a_seam() {
    let level = head_level(band());
    let ends = |what: &str, got: f64, want: f64, over: f64| {
        assert!(
            (want + 0.999 * over * head_least(band()) / level..=want + 1.000_01 * over + 1e-15)
                .contains(&got),
            "{what}: {got:e}, {:e} past {want:e}, of {over:e}",
            got - want
        );
    };
    let c = 0.6;
    let wall = twisted(c);
    let d = Vec3::new(0.0, 1.0, 0.5 * c).normalize();
    let from = wall.eval(0.5, 0.5);
    for (what, side) in [("the domain's end", 1.0), ("a trim", 0.9)] {
        let far = wall.eval(0.5, side);
        let along = Vec3::new(1.0, 0.0, c * side).normalize();
        let (got, pieces) = crate::clearance::head_pieces_of(|| {
            head(&wall, &rect((0.1, 0.9), (0.1, side)), from, d, 1.0)
        });
        assert!(pieces <= 4, "{what}: {pieces} pieces");
        let past = level / (1.0 - d.dot(along).powi(2)).sqrt();
        ends(what, got, (far - from).norm(), past);
    }
    let roof = ruled(&[(0.0, 0.0), (1.0, 0.0), (2.0, 1.0)]);
    let got = head(
        &roof,
        &[
            (0.25, 0.25),
            (0.75, 0.25),
            (0.75, 0.5),
            (0.75, 0.75),
            (0.25, 0.75),
            (0.25, 0.5),
        ],
        Point3::new(0.0, 0.6, 0.0),
        Vec3::unit_y(),
        0.9,
    );
    ends("a crease", got, 0.4, level * 2f64.sqrt());
    let tube = square_tube();
    let across = [
        (0.9, 0.2),
        (1.0, 0.2),
        (1.1, 0.2),
        (1.1, 0.8),
        (1.0, 0.8),
        (0.9, 0.8),
    ];
    for lift in [0.0, 0.3, 0.8] {
        let start = Point3::new(1.0 + lift * level, -0.37, 0.5);
        let got = head(&tube, &across, start, Vec3::unit_y(), 1.5);
        let past = level * (1.0f64 - lift * lift).sqrt();
        ends(
            &format!("a seam, {lift} of the level off it"),
            got,
            1.17,
            past,
        );
    }
    let least = head_least(band()) / level;
    for y in [0.0, -0.051, 1e-6] {
        for (hand, sine) in [1.0, -1.0]
            .into_iter()
            .flat_map(|hand| [1e-4, 1e-2, 0.1].map(|sine| (hand, sine)))
        {
            let flat = ((1.0f64 - sine * sine) / 2.0).sqrt();
            let d = Vec3::new(sine, hand * flat, flat);
            // The far side is past the edge's end, and at a wide ε the
            // shallowest edge ends before it leaves.
            let len = 0.5;
            let got = head(&tube, &across, Point3::new(1.0, y, 0.2), d, len);
            let want = (level / sine).min(len);
            assert!(
                (0.999 * least * want..=1.000_01 * want).contains(&got),
                "from the side at y = {y}, toward {hand}, sine {sine}: {got:e} of {want:e}"
            );
        }
    }
}

/// **A head off a spline face's side ends at its leave, and names it so**,
/// where the foot beside the trim is placed on neither side: along the wall
/// over its side, and rising steeply along the side, where the path has to be
/// cleared of the side to nearer than the band.
///
/// Red where such a foot is read as the face's, or as off it, alone, and
/// where a spline face's stop is cleared at the band: the steep head then
/// stops short, inside the band.
#[test]
fn a_head_off_a_spline_faces_side_ends_at_its_leave() {
    let wall = twisted(0.6);
    let (body, face) = sheet(&wall, &rect((0.1, 0.9), (0.1, 0.9)));
    let (p, j) = (wall.eval(0.5, 0.9), wall.ders(0.5, 0.9));
    let (n, along) = (j.du.cross(j.dv).normalize(), j.du.normalize());
    let (sin, cos) = 1.2_f64.sin_cos();
    let out = n.cross(along);
    let from = p - out * (20.0 * band().zero());
    for sine in [0.0_f64, 0.3] {
        let d = (out * cos + along * sin) * (1.0 - sine * sine).sqrt() + n * sine;
        let q = from + d * 0.05;
        let (line, (_, length)) = exact_segment([from.x, from.y, from.z], [q.x, q.y, q.z]);
        let span = (0.0, super::place_mid(length));
        let head = crate::clearance::head_on(&body, face, &line, span, band()).unwrap();
        assert_eq!(head.stop, Some(HeadStop::Leave), "sine {sine}: {head:?}");
    }
}

/// **A path is placed on its own sheet**: a chart folded back on itself,
/// its upper sheet rising nine tenths of `ε` over the unit run, and the
/// face on its lower one. A piece a level over the lower sheet and more,
/// within the level of the upper one, is not within the level of the
/// face, though every point of its path is within `ε` of it in space. A
/// piece under the lower sheet, whose nearest sheet is the face's, is
/// within it to a level and no farther. Red where the path's station is
/// placed as a point in space.
#[test]
fn a_path_over_another_sheet_than_the_faces_is_not_in_the_face() {
    let (level, eps) = (head_level(band()), band().zero());
    let fold = ruled(&[(1.0, 0.0), (0.0, 0.0), (1.0, 0.9 * eps)]);
    let (body, face) = sheet(&fold, &rect((0.1, 0.9), (0.05, 0.45)));
    let within = |z: f64| {
        let (line, (_, length)) = exact_segment([-3.0 / 7.0, 4.0 / 7.0, z], [0.0, 0.6, z]);
        on_body(&body, face, None, band(), |w, boundary, regions| {
            let mut feet = Feet::on(&line, (w.surface, w.singular), level);
            let t = (0.0, super::place_mid(length));
            piece_within(&mut feet, Way::along(t, false), w, boundary, regions)
        })
    };
    assert!(!within(level + 0.3 * eps), "over the other sheet");
    assert!(within(0.3 * eps - level), "under the face's");
    assert!(!within(-0.3 * eps - level), "past the level under it");
}

/// The curve `(t, 1/2, 1 + z)` over `[0, 1]`, `z` the piecewise linear
/// height through `knees`, level outside them.
fn over_the_top(knees: &[(f64, f64)]) -> Curve3<Interval> {
    let mut knots = vec![0.0, 0.0];
    let first = knees.first().map_or(0.0, |k| k.1);
    let mut net = vec![Point3::new(0.0, 0.5, 1.0 + first)];
    for &(t, z) in knees {
        knots.push(t);
        net.push(Point3::new(t, 0.5, 1.0 + z));
    }
    let last = knees.last().map_or(0.0, |k| k.1);
    knots.extend([1.0, 1.0]);
    net.push(Point3::new(1.0, 0.5, 1.0 + last));
    let weights = vec![1.0; net.len()];
    let net = geom::NurbsCurve3::new(KnotVector::clamped(knots, 1).unwrap(), net, weights).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Certified)
}

/// **A head ends at its first leave whatever is guessed for it**, against
/// the described cube's top face, from either end:
/// - an edge that rises off the face, comes back to it and rises again: the
///   first rise's leave, where the guess is the second's, or the place
///   between two that stand on the face;
/// - one that rises once, guessed past its leave, inside the band, at its
///   start, at no number and off its span.
///
/// Red where a guess is taken as the head with nothing certified (the
/// return is passed over, a guess past the leave is the head), where a
/// failed guess is not cut, and where a guess inside the band, or past it and
/// short of the window of a leave, ends a head.
#[test]
fn a_head_ends_at_its_first_leave_whatever_is_guessed() {
    let (body, face) = cube_top(Tol::witness());
    let level = head_level(band());
    let (rise, high) = (0.02, 100.0 * level);
    // Each rise from `t` leaves the level at this far past it.
    let on = rise * level / high;
    let returns = over_the_top(&[
        (0.2, 0.0),
        (0.2 + rise, high),
        (0.3, high),
        (0.3 + rise, 0.0),
        (0.6, 0.0),
        (0.6 + rise, high),
    ]);
    let once = over_the_top(&[(0.2, 0.0), (0.2 + rise, high)]);
    let down = over_the_top(&[(0.7 - rise, high), (0.7, 0.0)]);
    let holds = |what: &str, head: Within, from_end: bool, foot: f64| {
        let past = if from_end {
            foot - head.reached
        } else {
            head.reached - foot
        };
        let least = head_least(band()) / level * on;
        assert!(
            past >= 0.999 * least - 1e-15
                && past <= 1.000_01 * on + 1e-15
                && head.stop == Some(HeadStop::Leave),
            "{what}: {past:e} past the foot of the rise, its leave at {on:e}: {head:?}"
        );
    };
    let read = |curve: &Curve3<Interval>, from_end: bool, guess: Option<Option<f64>>| {
        on_body(&body, face, None, band(), |w, boundary, regions| {
            let span = (0.05, 0.95);
            let mut feet = Feet::on(curve, (w.surface, w.singular), level);
            match guess {
                None => within_band_from(curve, span, from_end, w, boundary, regions, band()),
                Some(goal) => {
                    let way = Way::along(span, from_end);
                    head_to(goal, &mut feet, way, (w, boundary), regions, band())
                }
            }
        })
    };
    let leaves = 0.997 * on;
    for (what, guess) in [
        ("unforced", None),
        ("the second leave", Some(Some(0.6 + leaves))),
        ("on the face between the two", Some(Some(0.5))),
        ("the end", Some(Some(0.95))),
    ] {
        holds(
            &format!("an edge that returns, {what}"),
            read(&returns, false, guess),
            false,
            0.2,
        );
    }
    for (what, curve, from_end, foot) in [("up", &once, false, 0.2), ("down", &down, true, 0.7)] {
        let out = |x: f64| if from_end { foot - x } else { foot + x };
        for (how, guess) in [
            ("unforced", None),
            ("no guess", Some(None)),
            ("at the leave", Some(Some(out(leaves)))),
            ("just past the leave", Some(Some(out(1.1 * on)))),
            ("far past the leave", Some(Some(out(0.1)))),
            (
                "past the band, short of the window",
                Some(Some(out(0.97 * on))),
            ),
            ("inside the band", Some(Some(out(0.5 * on)))),
            ("on the face", Some(Some(out(-0.05)))),
            (
                "at its start",
                Some(Some(if from_end { 0.95 } else { 0.05 })),
            ),
            ("no number", Some(Some(f64::NAN))),
            ("off its span", Some(Some(2.0))),
        ] {
            let head = read(curve, from_end, guess);
            holds(&format!("{what}, {how}"), head, from_end, foot);
        }
    }
    let flat = over_the_top(&[(0.5, 0.0)]);
    let head = read(&flat, false, None);
    assert_eq!(
        (head.reached, head.stop),
        (0.95, None),
        "level with the face"
    );
}

/// **An undecided piece is given up only where it could bring the head past
/// neither the band's top nor the least a leave stands off the face**
/// (`super::gives_up`), on a line straight up from the middle of the
/// described cube's top face, where a head that reached `t` stands `t` off.
/// Red where the share of the slack alone decides it, or either bar does: a
/// head that could end past the band is left inside it, and its rest refused,
/// or left short of the room its rest is to have.
#[test]
fn a_head_gives_up_no_piece_that_could_bring_it_past_the_band_or_to_its_leave() {
    let (body, face) = cube_top(Tol::witness());
    let (line, _) = exact_segment([0.5, 0.5, 1.0], [0.5, 0.5, 2.0]);
    let (top, eps) = (band().escalate(), band().zero());
    on_body(&body, face, None, band(), |w, boundary, regions| {
        let mut feet = Feet::on(&line, (w.surface, w.singular), head_level(band()));
        for (from_top, length, want) in [
            (0.02, 0.1, true),
            (0.02, 0.2, false),
            (-0.05, 0.1, false),
            (-0.05, 0.02, true),
            (0.8, 0.1, false),
            (0.8, 0.05, true),
            (0.9, 0.1, true),
        ] {
            let (reached, length) = (top + from_top * eps, length * eps);
            let window = Window::of(band());
            let rest = Way {
                from: reached,
                to: 1.0,
            };
            let got = gives_up(&mut feet, (w, boundary), regions, rest, length, window);
            assert_eq!(
                got, want,
                "{from_top} of the slack from the top, {length:e} long"
            );
        }
    });
}

/// **Which side of the trim a foot is on is asked only where the answer hangs
/// on it** (`super::Feet::off_face`), on the line straight up from the
/// middle of the described cube's top face, whose sides are far off: past the
/// least of a leave the end is one whichever side the foot is on, and under it
/// only where the foot is off the face. Red where the side is asked either way.
#[test]
fn a_foots_side_is_asked_only_where_the_answer_hangs_on_it() {
    let (body, face) = cube_top(Tol::witness());
    let (line, _) = exact_segment([0.5, 0.5, 1.0], [0.5, 0.5, 2.0]);
    let window = Window::of(band());
    on_body(&body, face, None, band(), |w, boundary, regions| {
        for (share, left, asks) in [(1.0, true, 0), (0.5, false, 1)] {
            let mut sides = 0;
            let mut counted = |of: &super::super::FaceRead<'_>, ask| {
                sides += u32::from(matches!(ask, super::super::RegionAsk::Side(_)));
                (regions.read)(of, ask)
            };
            let mut feet = Feet::on(&line, (w.surface, w.singular), head_level(band()));
            let on = Way {
                from: share * 0.5 * (window.least + window.level),
                to: 1.0,
            };
            let got = feet.off_face(
                (w, boundary),
                &mut super::super::Regions { read: &mut counted },
                on,
                |[off, _]| off >= window.least,
            );
            assert_eq!((got, sides), (left, asks), "at {share} of a leave");
        }
    });
}

/// **A head's stop says where it ended** (`super::Window::ended`): in the
/// window of a leave whatever stopped it, past the band and short of the
/// window, or inside the band; and not inside it by a foot of neither side.
/// Red where an end inside the band and one past it are named alike.
#[test]
fn a_heads_stop_says_whether_it_ended_past_the_band() {
    let (top, eps) = (band().escalate(), band().zero());
    let window = Window::of(band());
    for by in [RunStop::Cuts, RunStop::Floor] {
        for (from_top, want) in [
            (-1.0, HeadStop::Inside(by)),
            (-0.01, HeadStop::Inside(by)),
            (0.01, HeadStop::Past(by)),
            (0.8, HeadStop::Past(by)),
            (0.9, HeadStop::Leave),
        ] {
            let got = window.ended([top + from_top * eps; 2], by);
            assert_eq!(got, want, "{from_top} of the slack from the top");
        }
        let got = window.ended([0.0, top + 0.9 * eps], by);
        assert_eq!(got, HeadStop::Past(by), "a foot of neither side");
    }
}

/// **A rest that starts just past a spline face's side clears**
/// (`super::read_to_face`): straight edges off two sides of the wall
/// `z = 0.6·x·y`, from the side or 20 `ε` inside it, square off it in the
/// wall's tangent plane or rising from that, whose heads end within a level
/// of the side. Red where a spline face's stop is cleared at the band: the
/// cells beside the side stay undecided within a band past it, where the
/// rest starts, and the reading stalls there.
///
/// **Under `ε = 2e-12` one may stop at the cutter's floor instead**: the rest
/// starts a tenth of the band past it, about as much as the enclosures there
/// tell apart, so which of them clear turns on last digits. Each clears or
/// stops, a refusal by its budget, and none is read in the band
/// (`a-rest-that-starts-beside-a-spline-faces-side-does-not-clear`).
#[test]
fn a_rest_that_starts_beside_a_spline_faces_side_clears() {
    use super::{Read, STALL_CUTS, read_to_face};
    use crate::injective::near_run::PartAt;
    use geom_brep::RunEdge;
    let wall = twisted(0.6);
    let (body, face) = sheet(&wall, &rect((0.1, 0.9), (0.1, 0.9)));
    for (u, v) in [(0.5, 0.9), (0.9, 0.3)] {
        let (p, j) = (wall.eval(u, v), wall.ders(u, v));
        let n = j.du.cross(j.dv).normalize();
        let out = if v == 0.9 {
            n.cross(j.du.normalize())
        } else {
            j.dv.normalize().cross(n)
        };
        for (inside, sine) in [
            (0.0, 0.0),
            (20.0, 0.0),
            (0.0, 1e-3),
            (20.0, 0.3),
            (0.0, 0.3_f64),
        ] {
            let from = p - out * (inside * band().zero());
            let q = from + (out * (1.0 - sine * sine).sqrt() + n * sine) * 0.05;
            let (line, (_, length)) = exact_segment([from.x, from.y, from.z], [q.x, q.y, q.z]);
            let span = (0.0, super::place_mid(length));
            let (head, rest) = on_body(&body, face, None, band(), |w, boundary, regions| {
                let head = within_band_from(&line, span, false, w, boundary, regions, band());
                let rest = RunEdge::new(line.clone(), (at(head.reached), at(span.1)));
                let read = read_to_face(
                    &PartAt::Edge(&rest),
                    w,
                    boundary,
                    regions,
                    band(),
                    STALL_CUTS,
                );
                (head, read)
            });
            let right = match rest {
                Read::Clear => true,
                Read::Undecided(RunStop::Floor, _) => band().zero() < 2e-12,
                _ => false,
            };
            assert!(
                right && head.stop == Some(HeadStop::Leave),
                "from ({u}, {v}), {inside} ε inside, sine {sine}: {head:?}, {rest:?}"
            );
        }
    }
}
