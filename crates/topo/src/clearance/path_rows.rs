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
    Feet, Foot, HeadStop, Stretch, Within, gives_up, head_least, head_level, head_to, hi,
    path_beside, piece_within, separation, within_band_from,
};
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
                let least = if reaches {
                    head_least(band())
                } else {
                    level * sine
                };
                assert!(
                    off(p + d * got) >= 0.999 * least && got <= 1.000_01 * want,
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
/// by one side's partials, where a seam stops a head, and where the place
/// an edge runs off the face at is halved to and not guessed.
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
/// failed guess is not cut, and where a guess inside the band is kept.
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
            past >= 0.999 * least - 1e-15 && past <= 1.000_01 * on + 1e-15 && head.stop.is_some(),
            "{what}: {past:e} past the foot of the rise, its leave at {on:e}: {head:?}"
        );
    };
    let read = |curve: &Curve3<Interval>, from_end: bool, guess: Option<Option<f64>>| {
        on_body(&body, face, None, band(), |w, boundary, regions| {
            let span = (0.05, 0.95);
            let mut feet = Feet::on(curve, w.surface, level);
            match guess {
                None => within_band_from(curve, span, from_end, w, boundary, regions, band()),
                Some(goal) => head_to(
                    goal,
                    &mut feet,
                    span,
                    from_end,
                    w,
                    boundary,
                    regions,
                    band(),
                ),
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
            let kept = matches!(how, "unforced" | "at the leave");
            assert_eq!(
                head.stop == Some(HeadStop::Leave),
                kept,
                "{what}, {how}: {head:?}"
            );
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

/// **An undecided piece is given up only where it could not bring the head
/// past the band** (`super::gives_up`), on a line straight up from the
/// middle of the described cube's top face, where a head that reached `t`
/// stands `t` off. Red where the share of the slack alone decides it: a
/// head that could end past the band is left inside it, and its rest
/// refused.
#[test]
fn a_head_inside_the_band_gives_up_no_piece_that_could_bring_it_past() {
    let (body, face) = cube_top(Tol::witness());
    let (line, _) = exact_segment([0.5, 0.5, 1.0], [0.5, 0.5, 2.0]);
    let (top, eps) = (band().escalate(), band().zero());
    on_body(&body, face, None, band(), |w, boundary, _| {
        let mut feet = Feet::on(&line, w.surface, head_level(band()));
        for (from_top, length, want) in [
            (0.02, 0.1, true),
            (0.02, 0.2, false),
            (-0.05, 0.1, false),
            (-0.05, 0.02, true),
        ] {
            let got = gives_up(
                &mut feet,
                boundary,
                top + from_top * eps,
                length * eps,
                band(),
            );
            assert_eq!(
                got, want,
                "{from_top} of the slack from the top, {length} long"
            );
        }
    });
}
