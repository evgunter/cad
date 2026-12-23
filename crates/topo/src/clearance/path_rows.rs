//! **A head's path of the face's chart** (`super::within_by_path`): its
//! bound and its bow against sampled points, and heads that leave a
//! spline face, cross what a spline chart has that a closed form has not
//! (its domain's end, a crease, a seam, a second sheet), or run past the
//! face's trim, each against its leave in closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::{Band, Interval, Point3, Size, Tol, Vec3, spline::KnotVector};

use super::rows::{carriers, cube_top, on_body};
use super::{Feet, Foot, Stretch, head_level, hi, path_beside, piece_within, separation};
use crate::cell_region::{FacePath, lift_boundary, path_on_face};
use crate::spline_region::rows::{rect, ruled, sheet, square_tube, twisted};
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
    let frame = geom::Frame::new(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(1.0, 2.0, 3.0),
        Vec3::new(3.0, 0.0, -1.0),
    );
    let lemon = Surface::Spindle {
        frame,
        sheet: geom::SpindleSheet::fixture(0.4, 1.0, Tol::witness()),
    };
    let window = |what: &str| match what {
        "sphere" => ((-4.0, 4.0), (-1.5, 1.5)),
        "cone" => ((-4.0, 4.0), (-1.0, 1.5)),
        "spindle" => ((-4.0, 4.0), (-1.5, 1.5)),
        "spline" => ((0.0, 1.0), (0.0, 1.0)),
        _ => ((-4.0, 4.0), (-4.0, 4.0)),
    };
    let spline = |net: NurbsSurface<f64>| ("spline", Surface::Nurbs(std::sync::Arc::new(net)));
    let mut all = carriers();
    all.push(("spindle", lemon));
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

/// **A path is in the face only where its bow clears the trim too**: on
/// the described cube's top face, a chord along the front edge `5ε`
/// inside it, whose stop's error is about `ε`: in the face where it is
/// straight, undecided where it may bow `4.5ε`, and so with its chord as
/// far outside. Red where the bow is dropped from the clearance.
#[test]
fn a_path_that_may_bow_to_the_trim_is_not_in_the_face() {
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
    let (body, face) = sheet(chart, uv);
    let q = p + d * len;
    let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [q.x, q.y, q.z]);
    crate::clearance::head_on(&body, face, &line, (0.0, super::place_mid(length)), band())
        .unwrap()
        .reached
}

/// The first length past which `off` is over the level, by halving
/// between `0` and `far`, where it is.
fn leave(off: impl Fn(f64) -> f64, far: f64) -> f64 {
    let level = head_level(band());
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
/// at sines from `1e-4` to 0.8: the wall's leave, by its own form. A trim
/// of a spline face carries no error and is cleared at the band, so where
/// the path is still within the band of a side when the side's own stratum
/// lets the edge go, the head stops there, short of its leave.
///
/// Red where a spline face is not read: the head of the sine `0.04` stops
/// a ninth of the way, where the corner's sides leave the level. Red
/// too where a path close beside the trim is not led on to its station:
/// the far corner's chart runs unevenly, and its shallowest heads stop at
/// the sides.
#[test]
fn a_head_leaving_a_spline_faces_corner_ends_at_its_leave() {
    let c = 0.6;
    let chart = twisted(c);
    let level = head_level(band());
    // Its distance to the wall, to second order in it: far under the
    // rows' margin at the level.
    let off = |p: Point3<f64>| {
        (p.z - c * p.x * p.y).abs() / (1.0 + (c * p.x).powi(2) + (c * p.y).powi(2)).sqrt()
    };
    let mut reached = 0;
    for (corner, turn) in [((0.1, 0.1), 1.0), ((0.9, 0.9), -1.0)] {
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
                let want = leave(|s| off(p + d * s), far);
                let got = head(&chart, &rect((0.1, 0.9), (0.1, 0.9)), p, d, 0.05);
                // Where the nearer side's stratum lets go, the edge a level
                // off that side: how far the path stands from it.
                let turned = a.min(b) * j.du.cross(j.dv).norm()
                    / ((j.du * a + j.dv * b).norm()
                        * if a < b { j.dv.norm() } else { j.du.norm() });
                let flat = (1.0f64 - sine * sine).sqrt() * turned;
                let clear = level * flat / flat.hypot(sine);
                let reaches = clear > 1.02 * band().escalate();
                reached += usize::from(reaches);
                let floor = if reaches { 0.999 * want } else { level };
                assert!(
                    (floor..=1.000_01 * want).contains(&got),
                    "from {corner:?} along ({a}, {b}) at sine {sine}: {got:e} of {want:e}"
                );
            }
        }
    }
    assert!(reached >= 16, "heads held to their leave: {reached}");
}

/// **A head runs no farther than the face, and through what is no edge of
/// it**:
/// - past the end of the chart's domain, where the wall's form goes on and
///   the face does not, and past a trim inside the domain: to the level
///   off that side;
/// - over a crease, the floor of a roof whose other half rises at half a
///   right angle: to the level off the rising half;
/// - across a closed chart's seam, on it and three tenths of the level off it: to
///   the level past the face's far side.
///
/// Red where a path may leave the domain, where one is read across a crease
/// by one side's partials, and where a seam stops a head.
#[test]
fn a_head_ends_where_a_spline_face_does_and_not_at_a_seam() {
    let level = head_level(band());
    let ends = |what: &str, got: f64, want: f64, over: f64| {
        assert!(
            (want + 0.99 * over..=want + 1.000_01 * over + 1e-15).contains(&got),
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
        let got = head(&wall, &rect((0.1, 0.9), (0.1, side)), from, d, 1.0);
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
    // Off it by less than `√(1 − (K/(K + 1))²)` of the level, so that the far
    // side's own stratum takes the head up a band before it, where the path
    // stops being cleared.
    for lift in [0.0, 0.3] {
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
            let mut feet = Feet::on(&line, w.surface, level);
            let t = (0.0, super::place_mid(length));
            piece_within(&mut feet, t, false, w, boundary, regions)
        })
    };
    assert!(!within(level + 0.3 * eps), "over the other sheet");
    assert!(within(0.3 * eps - level), "under the face's");
    assert!(!within(-0.3 * eps - level), "past the level under it");
}

/// Reviewer probes.
mod review_probe {
    use super::*;

    fn seg_dist(p: Point3<f64>, a: Point3<f64>, b: Point3<f64>) -> f64 {
        let d = b - a;
        let f = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
        (p - (a + d * f)).norm()
    }

    fn inside(poly: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
        let mut c = false;
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            if (a.1 > y) != (b.1 > y) && x < a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1) {
                c = !c;
            }
        }
        c
    }

    /// The distance from `p` to the face on `z = c·x·y` over the chart
    /// polygon `poly` (iso sides, straight in space).
    fn to_face(c: f64, poly: &[(f64, f64)], p: Point3<f64>) -> f64 {
        let s = |x: f64, y: f64| Point3::new(x, y, c * x * y);
        let sides = (0..poly.len())
            .map(|k| {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                seg_dist(p, s(a.0, a.1), s(b.0, b.1))
            })
            .fold(f64::INFINITY, f64::min);
        // The foot, by Newton on the squared distance.
        let (mut x, mut y) = (p.x, p.y);
        for _ in 0..50 {
            let r = s(x, y) - p;
            let (sx, sy) = (Vec3::new(1.0, 0.0, c * y), Vec3::new(0.0, 1.0, c * x));
            let (g, h) = (sx.dot(r), sy.dot(r));
            let (a, b, d) = (sx.dot(sx), sx.dot(sy) + c * r.z, sy.dot(sy));
            let det = a * d - b * b;
            x -= (d * g - b * h) / det;
            y -= (a * h - b * g) / det;
        }
        if inside(poly, (x, y)) {
            (s(x, y) - p).norm().min(sides)
        } else {
            sides
        }
    }

    #[test]
    fn review_no_head_runs_past_a_spline_face_as_trimmed() {
        let mut rng = test_utils::fuzz::start("review_spline_head_sound");
        let replay = test_utils::fuzz::replay();
        let level = head_level(band());
        let c = 0.6;
        let chart = twisted(c);
        let ell = vec![(0.1, 0.1), (0.9, 0.1), (0.9, 0.5), (0.5, 0.5), (0.5, 0.9), (0.1, 0.9)];
        let slot = vec![
            (0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.6, 0.9), (0.6, 0.3), (0.4, 0.3), (0.4, 0.9), (0.1, 0.9),
        ];
        let thin = vec![(0.1, 0.5), (0.9, 0.5), (0.9, 0.5 + 1e-4), (0.1, 0.5 + 1e-4)];
        let _ = thin;
        let polys = [rect((0.1, 0.9), (0.1, 0.9)), rect((0.0, 1.0), (0.0, 1.0)), ell, slot, rect((0.1, 0.9), (0.5, 0.5078125))];
        let (mut asked, mut crossed, mut short, mut bad) = (0, 0, 0, Vec::new());
        let mut shorts = Vec::new();
        for poly in &polys {
            let made = std::panic::catch_unwind(|| sheet(&chart, poly));
            let Ok((body, face)) = made else {
                println!("no sheet on {poly:?}");
                continue;
            };
            println!("sheet on {} sides: asked {asked} so far, bad {}", poly.len(), bad.len());
            for _ in 0..test_utils::fuzz::scaled(60) {
                // A start near a corner, a side, or anywhere.
                let k = rng.below(poly.len());
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                let f = match rng.below(3) { 0 => 0.0, 1 => rng.unit(), _ => rng.log_uniform(1e-9, 0.5) };
                let off = rng.range(-1.0, 1.0) * rng.log_uniform(1e-10, 0.2);
                let (mut u, mut v) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                if rng.below(2) == 0 { u += off } else { v += off }
                if rng.below(4) == 0 {
                    (u, v) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
                }
                let (u, v) = (u.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
                let j = chart.ders(u, v);
                let n = j.du.cross(j.dv).normalize();
                let phi = match rng.below(3) {
                    0 => [0.0, 0.5, 1.0, 1.5][rng.below(4)] * std::f64::consts::PI
                        + rng.range(-1.0, 1.0) * rng.log_uniform(1e-9, 0.1),
                    _ => rng.range(-3.2, 3.2),
                };
                let along = (j.du * phi.cos() + j.dv * phi.sin()).normalize();
                let sine = rng.range(-1.0, 1.0).signum() * rng.log_uniform(1e-10, 0.3);
                let d = along * (1.0 - sine * sine).sqrt() + n * sine;
                let lift = rng.range(-1.0, 1.0) * level * [0.0, 0.3, 0.9][rng.below(3)];
                let p = chart.eval(u, v) + n * lift;
                let len = rng.log_uniform(1e-6, 1.0);
                let q = p + d * len;
                let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [q.x, q.y, q.z]);
                let Ok(h) = crate::clearance::head_on(&body, face, &line, (0.0, super::super::place_mid(length)), band()) else {
                    continue;
                };
                asked += 1;
                let got = h.reached;
                let dist = |s: f64| to_face(c, poly, p + d * s);
                let mut worst = (0.0_f64, 0.0);
                for k in 0..=400 {
                    let s = got * f64::from(k) / 400.0;
                    if dist(s) > worst.0 { worst = (dist(s), s) }
                }
                for k in 0..60 {
                    let s = got * (1.0 - 0.5_f64.powi(k));
                    if dist(s) > worst.0 { worst = (dist(s), s) }
                }
                let at = |s: f64| { let x = p + d * s; inside(poly, (x.x, x.y)) };
                if got > 0.0 && (0..=50).any(|k| at(got * f64::from(k) / 50.0) != at(0.0)) {
                    crossed += 1;
                }
                if got > 0.0 && worst.0 > level * (1.0 + 1e-6) + 1e-14 {
                    bad.push(format!(
                        "poly {poly:?} uv=({u}, {v}) phi={phi} sine={sine} lift={lift:e} len={len}: head {got:e}, {:e} off at {:e} ({:?})",
                        worst.0, worst.1, h.stop
                    ));
                }
                if got < 0.999 * len && dist(got) < band().escalate() && dist(0.0) <= level {
                    short += 1;
                    if shorts.len() < 12 {
                        shorts.push(format!(
                            "n={} uv=({u:.5}, {v:.5}) phi={phi:.4} sine={sine:e} lift={lift:e}: head {got:e} of {len:e}, {:e} off there ({:?})",
                            poly.len(), dist(got), h.stop
                        ));
                    }
                }
            }
        }
        println!("asked {asked}, crossed the trim {crossed}, ended inside the band {short}");
        for s in &shorts { println!("  short: {s}") }
        assert!(bad.is_empty(), "{} heads past the face; {replay}: {bad:#?}", bad.len());
    }

    /// A path over a staircase of creases, its ends and its middle on treads:
    /// the chart's rate is the same at all three, and the path bows by the
    /// risers between. Also along one place of `u` (a rectangle one place wide).
    #[test]
    fn review_a_staircase_paths_bow_holds_its_risers() {
        let stairs = ruled(&[(0.0, 0.0), (1.0, 0.0), (2.0, 1.0), (3.0, 1.0), (4.0, 2.0), (5.0, 2.0)]);
        let surface = Surface::Nurbs(std::sync::Arc::new(stairs.clone()));
        let lifted = surface.fixture_at(geom_core::lift::Certified);
        for (u0, u1) in [(0.5, 0.5), (0.25, 0.75), (1.0, 1.0), (0.0, 0.0)] {
            let (from, to) = ((u0, 0.1), (u1, 0.9));
            let path = FacePath::between(&lifted, [from, to]);
            let ends = [from, to].map(|(u, v)| stairs.eval(u, v));
            let mut worst = 0.0_f64;
            for k in 0..=200 {
                let f = f64::from(k) / 200.0;
                let p = stairs.eval(from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f);
                worst = worst.max((p - (ends[0] + (ends[1] - ends[0]) * f)).norm());
            }
            println!("staircase u {u0}..{u1}: bows {worst:e} of {:e}", path.bow);
            assert!(worst > 0.1 && worst <= path.bow + 1e-12, "{worst:e} of {:e}", path.bow);
        }
    }

    /// What a head costs: shallow leaves, a long trim, a dense net.
    #[test]
    fn review_what_a_head_costs() {
        let level = head_level(band());
        let c = 0.6;
        let chart = twisted(c);
        let timed = |what: &str, chart: &NurbsSurface<f64>, poly: &[(f64, f64)], p: Point3<f64>, d: Vec3<f64>, len: f64| {
            let (body, face) = sheet(chart, poly);
            let q = p + d * len;
            let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [q.x, q.y, q.z]);
            let start = std::time::Instant::now();
            let (h, cuts) = super::super::probe::head_cuts_of(|| {
                crate::clearance::head_on(&body, face, &line, (0.0, super::super::place_mid(length)), band()).unwrap()
            });
            println!("{what}: {:.1} ms, {cuts} cuts, reached {:e} of {len:e} ({:?})", start.elapsed().as_secs_f64() * 1e3, h.reached, h.stop);
        };
        let from = |chart: &NurbsSurface<f64>, (u, v): (f64, f64), (a, b): (f64, f64), sine: f64| {
            let j = chart.ders(u, v);
            let along = (j.du * a + j.dv * b).normalize();
            let n = j.du.cross(j.dv).normalize();
            (chart.eval(u, v), along * (1.0f64 - sine * sine).sqrt() + n * sine)
        };
        let square = rect((0.1, 0.9), (0.1, 0.9));
        for sine in [0.5, 1e-2, 1e-4, 1e-6, 1e-8, 0.0] {
            let (p, d) = from(&chart, (0.1, 0.1), (1.0, 1.0), sine);
            timed(&format!("corner, sine {sine}"), &chart, &square, p, d, 0.5);
        }
        // Along a side, a little inside it, a little off the wall.
        for inset in [2.0, 20.0, 200.0] {
            let (p, d) = from(&chart, (0.1, 0.1 + inset * level), (1.0, 0.0), 1e-9);
            timed(&format!("beside a side, {inset} levels in"), &chart, &square, p, d, 0.7);
        }
        // A long trim: a comb of 40 teeth.
        let mut comb = vec![(0.05, 0.05), (0.95, 0.05), (0.95, 0.9)];
        let teeth = 40;
        for k in (0..teeth).rev() {
            let (x0, x1) = (0.05 + 0.9 * f64::from(k) / f64::from(teeth), 0.05 + 0.9 * (f64::from(k) + 0.5) / f64::from(teeth));
            comb.extend([(x1, 0.9), (x1, 0.5), (x0, 0.5), (x0, 0.9)]);
        }
        comb.dedup();
        if comb.last() == comb.first() { comb.pop(); }
        for sine in [1e-2, 1e-6] {
            let (p, d) = from(&chart, (0.05, 0.05), (1.0, 0.3), sine);
            timed(&format!("a comb of {} sides, sine {sine}", comb.len()), &chart, &comb, p, d, 0.5);
        }
        // A dense net: a degree-1 roof of 200 rows on an arc.
        let rows: Vec<(f64, f64)> = (0..200).map(|k| (f64::from(k) * 0.005, 0.0)).collect();
        let dense = ruled(&rows);
        for sine in [1e-2, 1e-6] {
            let j = dense.ders(0.3, 0.2);
            let n = j.du.cross(j.dv).normalize();
            let along = (j.du * 0.3 + j.dv).normalize();
            let d = along * (1.0f64 - sine * sine).sqrt() + n * sine;
            timed(&format!("a net of 200 rows, sine {sine}"), &dense, &rect((0.25, 0.75), (0.1, 0.9)), dense.eval(0.3, 0.1), d, 0.5);
        }
    }
}
