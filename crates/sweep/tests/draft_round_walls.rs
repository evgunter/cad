//! **`topo::draft_faces` on a round wall**, which becomes a cone about
//! its own axis (`docs/DRAFT-DESIGN.md`, DR1): a boss, a hole, and the
//! rounds on the upright edges of a block drafted with its flat walls.
//!
//! The closed forms are of the section at each height. A round wall
//! drafted by `α` moves in by `δ = z·tan α` all round, and so do the flat
//! walls it runs into, so a section is the section at the neutral plane
//! moved in by `δ`: its corners keep their centres and lose `δ` of radius.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Point3, Vec3};
use sweep::blend::build::fillet_edges;
use sweep::test_support::{extruded, revolved_about_y_at, sketch_from_axes};
use topo::{
    Body, Draft, DraftError, DraftQuestion, FaceKey, LeaveOut, NeighbourLimit, NeutralPlane,
    RoundLean, draft_faces,
};

use super::draft_curved_neighbours::{bar, with};
use super::draft_plane_walls::{
    DEG, Done, Lane, TWO, at_rest, block, from_level, keys, less, normal_of, tol,
};

/// The slab over the loops of `(x, y, bulge)`, from `z.0` to `z.1`.
fn bulged<T: Lane>(loops: &[&[(f64, f64, f64)]], z: (f64, f64)) -> Body<T> {
    let v = |x, y, z| Vec3::new(x, y, z).map(T::from_f64);
    let loops = loops.iter().map(|pts| {
        let at = |&(x, y, b): &(f64, f64, f64)| {
            (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b))
        };
        profile::test_support::bulge_loop(pts.iter().map(at).collect())
    });
    extruded(
        sketch_from_axes(
            Point3::new(0.0, 0.0, z.0).map(T::from_f64),
            v(1.0, 0.0, 0.0),
            v(0.0, 1.0, 0.0),
            tol(),
        ),
        loops.collect(),
        T::from_f64(z.1 - z.0),
        tol(),
    )
}

/// The outline of the `w × d` rectangle with corners of radius `r`.
fn rounded(w: f64, d: f64, r: f64) -> Vec<(f64, f64, f64)> {
    let b = (PI / 8.0).tan();
    vec![
        (r, 0.0, 0.0),
        (w - r, 0.0, b),
        (w, r, 0.0),
        (w, d - r, b),
        (w - r, d, 0.0),
        (r, d, b),
        (0.0, d - r, 0.0),
        (0.0, r, b),
    ]
}

/// Every wall but the caps, flat and round.
fn walls<T: Lane>(body: &Body<T>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| normal_of(body, f).is_none_or(|n| n[2].abs() < 0.5))
        .collect()
}

/// `∫ f` over `z`, exact for the quadratics below.
fn over(z: (f64, f64), f: impl Fn(f64) -> f64) -> f64 {
    (z.1 - z.0) / 6.0 * (f(z.0) + 4.0 * f(0.5 * (z.0 + z.1)) + f(z.1))
}

/// Drafts `walls` and holds the result to `want` and the operand's keys.
#[track_caller]
fn drafts_to<T: Lane>(body: Body<T>, walls: &[FaceKey], z0: f64, angle: f64, want: f64) -> Done<T> {
    let operand = at_rest(body);
    let out = draft_faces(&operand, walls, from_level(z0, angle), tol())
        .unwrap_or_else(|e| panic!("z0 = {z0}, {angle}: {e}\n{e:?}"));
    let v = topo::mass_properties(
        &out.body,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("the drafted body measures")
    .enclosure
    .volume_bracket();
    // A marched rim is a fit, which the body holds within the run's ε.
    let marched = out.body.edges().any(|(_, e)| {
        (out.body.get_curve_geom(e.curve))
            .and_then(|c| c.certified())
            .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Nurbs(_)))
    });
    let slack = 1e-10 + if marched { tol().eps() } else { 0.0 };
    let (lo, hi) = (v.lo() - slack, v.hi() + slack);
    assert!(
        lo <= want && want <= hi && hi - lo <= 1e-4,
        "volume [{lo}, {hi}], closed form {want}"
    );
    assert_eq!(keys::<T>(&operand), keys::<T>(&out.body));
    out.body
}

/// A block with its four upright edges rounded, every wall drafted.
fn a_rounded_block<T: Lane>() {
    let (w, d, r) = (4.0, 3.0, 0.5);
    for (z0, angle) in [(0.0, TWO), (1.0, 5.0 * DEG), (2.0, -TWO)] {
        let body = bulged::<T>(&[&rounded(w, d, r)], (0.0, 2.0));
        let all = walls(&body);
        assert_eq!(all.len(), 8);
        let want = over((0.0, 2.0), |z| {
            let i = (z - z0) * angle.tan();
            (w - 2.0 * i) * (d - 2.0 * i) - (4.0 - PI) * (r - i).powi(2)
        });
        drafts_to(body, &all, z0, angle, want);
    }
}

#[test]
fn a_rounded_block_drafts_with_its_rounds() {
    a_rounded_block::<f64>();
}

#[test]
fn a_rounded_block_drafts_with_its_rounds_at_interval() {
    a_rounded_block::<Interval>();
}

/// The same block, each of its rounds of its own radius.
fn an_unevenly_rounded_block<T: Lane>() {
    let (w, d) = (4.0, 3.0);
    let radii = [0.2, 0.5, 0.9, 1.3];
    let q = (PI / 8.0).tan();
    let [a, b, c, e] = radii;
    let outline = [
        (a, 0.0, 0.0),
        (w - b, 0.0, q),
        (w, b, 0.0),
        (w, d - c, q),
        (w - c, d, 0.0),
        (e, d, q),
        (0.0, d - e, 0.0),
        (0.0, a, q),
    ];
    for (z0, angle) in [(0.0, TWO), (1.0, 5.0 * DEG), (2.0, -TWO)] {
        let body = bulged::<T>(&[&outline], (0.0, 2.0));
        let all = walls(&body);
        assert_eq!(all.len(), 8);
        let want = over((0.0, 2.0), |z| {
            let i = (z - z0) * angle.tan();
            let off: f64 = radii
                .iter()
                .map(|r| (1.0 - PI / 4.0) * (r - i).powi(2))
                .sum();
            (w - 2.0 * i) * (d - 2.0 * i) - off
        });
        drafts_to(body, &all, z0, angle, want);
    }
}

#[test]
fn a_block_with_uneven_rounds_drafts() {
    an_unevenly_rounded_block::<f64>();
}

#[test]
fn a_block_with_uneven_rounds_drafts_at_interval() {
    an_unevenly_rounded_block::<Interval>();
}

/// A round bar, and a round hole through a block: each a whole turn.
fn whole_turns<T: Lane>() {
    let circle = |x: f64, y: f64, r: f64| [(x - r, y, 1.0), (x + r, y, 1.0)];
    for (z0, angle) in [(0.0, TWO), (0.7, 8.0 * DEG), (2.0, -TWO)] {
        let r = 0.6;
        let disc = |side: f64| {
            over((0.0, 2.0), |z| {
                PI * (r - side * (z - z0) * angle.tan()).powi(2)
            })
        };
        let bar = bulged::<T>(&[&circle(1.0, 0.5, r)], (0.0, 2.0));
        let round = walls(&bar);
        drafts_to(bar, &round, z0, angle, disc(1.0));
        let hole = less(block::<T>(), bulged(&[&circle(2.0, 1.5, r)], (-1.0, 3.0)));
        let round: Vec<FaceKey> = walls(&hole)
            .into_iter()
            .filter(|&f| normal_of(&hole, f).is_none())
            .collect();
        drafts_to(hole, &round, z0, angle, 24.0 - disc(-1.0));
    }
}

#[test]
fn a_bar_and_a_hole_become_cones() {
    whole_turns::<f64>();
}

#[test]
fn a_bar_and_a_hole_become_cones_at_interval() {
    whole_turns::<Interval>();
}

/// Thin bars and holes, turned about either end and between: a rim grows or
/// shrinks by many times what it was, and the small end is still a cone.
fn thin_whole_turns<T: Lane>() {
    for (r, z0, angle) in [
        (0.01, 0.0, 0.5 * DEG),
        (0.01, 1.0, -0.5 * DEG),
        (0.02, 0.0, -30.0 * DEG),
        (0.02, 1.0, 30.0 * DEG),
        (0.05, 0.5, 5.0 * DEG),
        (0.05, 0.5, -5.0 * DEG),
    ] {
        let disc = |side: f64| {
            over((0.0, 1.0), |z| {
                PI * (r - side * (z - z0) * angle.tan()).powi(2)
            })
        };
        let circle = |x: f64, y: f64| [(x - r, y, 1.0), (x + r, y, 1.0)];
        let bar = bulged::<T>(&[&circle(1.0, 0.5)], (0.0, 1.0));
        let outside = round(&bar);
        drafts_to(bar, &outside, z0, angle, disc(1.0));
        let plate = bulged::<T>(
            &[&[
                (0.0, 0.0, 0.0),
                (4.0, 0.0, 0.0),
                (4.0, 3.0, 0.0),
                (0.0, 3.0, 0.0),
            ]],
            (0.0, 1.0),
        );
        let hole = less(plate, bulged(&[&circle(2.0, 1.5)], (-1.0, 2.0)));
        let inside = round(&hole);
        // Its material is outside it, so the same angle opens it.
        drafts_to(hole, &inside, z0, -angle, 12.0 - disc(1.0));
    }
}

#[test]
fn a_thin_bar_and_a_thin_hole_become_cones() {
    thin_whole_turns::<f64>();
}

#[test]
fn a_thin_bar_and_a_thin_hole_become_cones_at_interval() {
    thin_whole_turns::<Interval>();
}

/// The faces of `body` that are no plane.
fn round<T: Lane>(body: &Body<T>) -> Vec<FaceKey> {
    walls(body)
        .into_iter()
        .filter(|&f| normal_of(body, f).is_none())
        .collect()
}

/// An outline whose arcs run into each other, one way and the other: a
/// slab with a bump, of a convex arc between two hollow ones. Moved in by
/// `i`, the convex arc loses `i` and the hollow ones gain it.
fn an_outline_of_arcs<T: Lane>() {
    // Hollow quarter, convex half, hollow quarter, of radii 0.3, 0.5, 0.3.
    let (h, c) = (0.3, 0.5);
    let q = (PI / 8.0).tan();
    let outline = [
        (0.0, 0.0, 0.0),
        (4.0, 0.0, 0.0),
        (4.0, 2.0, 0.0),
        (2.0 + c + h, 2.0, -q),
        (2.0 + c, 2.0 + h, 1.0),
        (2.0 - c, 2.0 + h, -q),
        (2.0 - c - h, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ];
    for (z0, angle) in [(0.0, TWO), (0.4, 7.0 * DEG), (1.0, -4.0 * DEG)] {
        let body = bulged::<T>(&[&outline], (0.0, 1.0));
        let all = walls(&body);
        assert_eq!(all.len(), 8);
        let want = over((0.0, 1.0), |z| {
            let i = (z - z0) * angle.tan();
            let (h, c) = (h + i, c - i);
            // The slab, the box the hollow arcs are cut out of, and the
            // half disc on it.
            (4.0 - 2.0 * i) * (2.0 - 2.0 * i) + 2.0 * (c + h) * h - PI / 2.0 * h * h
                + PI / 2.0 * c * c
        });
        drafts_to(body, &all, z0, angle, want);
    }
}

#[test]
fn an_outline_of_arcs_both_ways_drafts() {
    an_outline_of_arcs::<f64>();
}

#[test]
fn an_outline_of_arcs_both_ways_drafts_at_interval() {
    an_outline_of_arcs::<Interval>();
}

/// A slot through a block, its ends round: a pocket's walls and rounds,
/// which open toward the pull.
fn a_slot<T: Lane>() {
    let r = 0.4;
    let slot = [
        (1.0, 1.5 - r, 0.0),
        (3.0, 1.5 - r, 1.0),
        (3.0, 1.5 + r, 0.0),
        (1.0, 1.5 + r, 1.0),
    ];
    for (z0, angle) in [(0.0, TWO), (0.5, 6.0 * DEG), (2.0, -TWO)] {
        let body = bulged::<T>(
            &[
                &[
                    (0.0, 0.0, 0.0),
                    (4.0, 0.0, 0.0),
                    (4.0, 3.0, 0.0),
                    (0.0, 3.0, 0.0),
                ],
                &slot,
            ],
            (0.0, 2.0),
        );
        let inner: Vec<FaceKey> = walls(&body)
            .into_iter()
            .filter(|&f| {
                topo::face_normal::face_plane(&body, f).is_none_or(|p| {
                    let y = super::draft_plane_walls::mid(p.origin.y);
                    normal_of(&body, f).unwrap()[1].abs() > 0.5 && y > 0.5 && y < 2.5
                })
            })
            .collect();
        assert_eq!(inner.len(), 4);
        let want = over((0.0, 2.0), |z| {
            let r = r + (z - z0) * angle.tan();
            12.0 - PI * r * r - 4.0 * r
        });
        drafts_to(body, &inner, z0, angle, want);
    }
}

#[test]
fn a_slot_with_round_ends_drafts() {
    a_slot::<f64>();
}

#[test]
fn a_slot_with_round_ends_drafts_at_interval() {
    a_slot::<Interval>();
}

/// The cylinder faces of radius `r`.
fn of_radius(body: &Body<f64>, r: f64) -> Vec<FaceKey> {
    round(body)
        .into_iter()
        .filter(|&f| {
            matches!(
                body.face_surface(f),
                Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - r).abs() < 1e-9
            )
        })
        .collect()
}

/// The rounds the fillet verb makes, with the walls beside them, and a
/// second round hole left standing.
#[test]
fn a_filleted_block_drafts_with_its_fillets() {
    let plain = at_rest(less(
        block::<f64>(),
        bulged(&[&[(1.6, 1.5, 1.0), (2.4, 1.5, 1.0)]], (-1.0, 3.0)),
    ));
    let edges: Vec<_> = plain
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            topo::edge_faces(&plain, e)
                .iter()
                .all(|&f| normal_of::<f64>(&plain, f).is_some_and(|n| n[2].abs() < 0.5))
        })
        .collect();
    assert_eq!(edges.len(), 4);
    let r = 0.3;
    let rounded = fillet_edges(&plain, &edges, r, tol())
        .map_err(|e| e.error)
        .unwrap()
        .body;
    let rounded: &Body<f64> = &rounded;
    let bore = of_radius(rounded, 0.4);
    let outside: Vec<FaceKey> = walls(rounded)
        .into_iter()
        .filter(|f| !bore.contains(f))
        .collect();
    assert_eq!(outside.len(), 8);
    let want = over((0.0, 2.0), |z| {
        let i = z * TWO.tan();
        (4.0 - 2.0 * i) * (3.0 - 2.0 * i) - (4.0 - PI) * (r - i).powi(2) - PI * 0.16
    });
    drafts_to(rounded.clone(), &outside, 0.0, TWO, want);
}

/// The solid that the outline of `(distance from the axis, height, bulge)`
/// turns into about the `z` axis.
fn turned<T: Lane>(outline: &[(f64, f64, f64)]) -> Body<T> {
    let pts = outline
        .iter()
        .map(|&(x, z, b)| (Point2::new(T::from_f64(x), T::from_f64(z)), T::from_f64(b)));
    upright(&revolved_about_y_at(
        pts.collect(),
        sweep::Revolution::Full,
        tol(),
    ))
}

/// `body` with its `y` axis turned onto `z`.
fn upright<T: Lane>(body: &Body<T>) -> Body<T> {
    let up = geom_core::Affine3::rotation_about_axis(
        Point3::new(T::zero(), T::zero(), T::zero()),
        Vec3::unit_x(),
        T::from_f64(core::f64::consts::FRAC_PI_2),
    );
    topo::transform_rigid(body, &geom_core::test_support::rigid(&up, tol())).unwrap()
}

/// The faces of `body` whose surface is of `kind`.
fn of_kind<T: Lane>(body: &Body<T>, kind: geom::SurfaceKind) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| body.face_surface(f).unwrap().kind() == kind)
        .collect()
}

/// A round bar whose end opens in a flare about its axis, which holds:
/// the bar is a cone then, and meets the flare in a circle. The flare's
/// radius at a height is the height less a half.
fn flared<T: Lane>() -> (Body<T>, Vec<FaceKey>, f64) {
    let (r, t) = (0.5, TWO.tan());
    let body = turned::<T>(&[
        (0.0, 0.0, 0.0),
        (r, 0.0, 0.0),
        (r, 1.0, 0.0),
        (0.9, 1.4, 0.0),
        (0.0, 1.4, 0.0),
    ]);
    let meet = 1.0 / (1.0 + t);
    let want = over((0.0, meet), |z| PI * (r - z * t).powi(2))
        + over((meet, 1.4), |z| PI * (z - 0.5).powi(2));
    let bar = of_kind(&body, geom::SurfaceKind::Cylinder);
    (body, bar, want)
}

#[test]
fn a_bar_meets_a_flare_that_holds() {
    let (body, bar, want) = flared::<f64>();
    drafts_to(body, &bar, 0.0, TWO, want);
}

/// Two cones about one axis are marched, which the interval scalar has not
/// (`work/sectcone/a-coaxial-cone-pairs-circle-is-marched.md`).
#[test]
fn a_bar_meets_a_flare_only_at_f64() {
    let (body, bar, _) = flared::<Interval>();
    let body = at_rest(body);
    let error = draft_faces(&body, &bar, from_level(0.0, TWO), tol()).expect_err("it is marched");
    assert!(
        matches!(
            error,
            DraftError::NeighbourUnserved {
                why: NeighbourLimit::Scalar("interval"),
                ..
            }
        ) && error.to_string().contains("draft the body at f64"),
        "{error}"
    );
}

/// A bar of radius `r` and height `h` with a dome on its end, `rise` high at
/// its middle, of a ball about the bar's axis.
fn domed<T: Lane>([r, h, rise]: [f64; 3]) -> (Body<T>, Vec<FaceKey>) {
    let ball = (r * r + rise * rise) / (2.0 * rise);
    let body = turned::<T>(&[
        (0.0, 0.0, 0.0),
        (r, 0.0, 0.0),
        (r, h, ((r / ball).asin() / 4.0).tan()),
        (0.0, h + rise, 0.0),
    ]);
    let bar = of_kind(&body, geom::SurfaceKind::Cylinder);
    (body, bar)
}

/// The volume of [`domed`]'s bar drafted by `angle` from its foot.
fn domed_volume([r, h, rise]: [f64; 3], angle: f64) -> f64 {
    let t = angle.tan();
    let ball = (r * r + rise * rise) / (2.0 * rise);
    let centre = h + rise - ball;
    // (r − z·t)² + (z − centre)² = ball², the upper root.
    let (a, b, c) = (
        1.0 + t * t,
        -2.0 * (r * t + centre),
        r * r + centre * centre - ball * ball,
    );
    let meet = (-b + (b * b - 4.0 * a * c).sqrt()) / (2.0 * a);
    over((0.0, meet), |z| PI * (r - z * t).powi(2))
        + over((meet, h + rise), |z| {
            PI * (ball * ball - (z - centre).powi(2))
        })
}

/// Shallow domes and steep ones: on a steep one the corner moves far along
/// the ball's seam, and a Newton from the old corner steps past the crossing.
fn a_bar_meets_a_dome<T: Lane>() {
    for (size, angles) in [
        ([0.5, 1.0, 0.2], &[2.0, 15.0, -20.0][..]),
        ([0.5, 3.0, 0.4], &[2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0]),
        ([1.0, 2.0, 0.618], &[-2.0, 12.0, 15.0]),
    ] {
        for deg in angles {
            let (body, bar) = domed::<T>(size);
            let angle = deg * DEG;
            drafts_to(body, &bar, 0.0, angle, domed_volume(size, angle));
        }
    }
}

#[test]
fn a_bar_meets_a_dome_that_holds() {
    a_bar_meets_a_dome::<f64>();
}

#[test]
fn a_bar_meets_a_dome_that_holds_at_interval() {
    a_bar_meets_a_dome::<Interval>();
}

/// A cone whose apex is over the rim and under the dome's top ends before the
/// dome does. The refusal says so, and names the bar.
#[test]
fn a_bar_that_runs_out_under_its_dome_says_where() {
    let (body, bar) = domed::<f64>([0.5, 3.0, 0.4]);
    let body = at_rest(body);
    for tip in [3.05, 3.2, 3.35] {
        let (error, said) = refused(&body, &bar, from_level(0.0, (0.5_f64 / tip).atan()));
        let DraftError::RunsOut { wall, height } = error else {
            panic!("{tip}: {said}")
        };
        assert!(bar.contains(&wall) && (height - tip).abs() < 1e-9, "{said}");
    }
}

/// The same under a point: a cone that holds, its tip at 1.5.
#[test]
fn a_bar_that_runs_out_under_a_point_says_where() {
    let body = at_rest(turned::<f64>(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.5, 1.0, 0.0),
        (0.0, 1.5, 0.0),
    ]));
    let bar = of_kind(&body, geom::SurfaceKind::Cylinder);
    let (error, said) = refused(&body, &bar, from_level(0.0, (0.5_f64 / 1.25).atan()));
    assert!(
        matches!(error, DraftError::RunsOut { wall, height }
            if bar.contains(&wall) && (height - 1.25).abs() < 1e-9),
        "{said}"
    );
}

/// The volume of a `4 × 3` block with upright edges of radius `r`, drafted
/// all round by `angle` from its foot, under the top `z = h + lean·x`. The
/// sharp block is a section at each height, in pieces that `over` sums
/// exactly. What each round takes off it is a cone to the round's own apex:
/// at a radius `ρ` of it, all of a square of side `ρ` but a quarter disc.
fn under_a_leaning_top([r, h, lean]: [f64; 3], angle: f64) -> f64 {
    let (w, d, t) = (4.0, 3.0, angle.tan());
    let deep = |z: f64| d - 2.0 * z * t;
    // The top meets the low wall and the high one at these heights.
    let (low, high) = (h / (1.0 - lean * t), (h + lean * w) / (1.0 + lean * t));
    let sharp = over((0.0, low), |z| (w - 2.0 * z * t) * deep(z))
        + over((low, high), |z| (w - z * t - (z - h) / lean) * deep(z));
    // Over `ξ = sin φ` of a corner whose centre is at `x`, on the side `s`.
    let corner = |x: f64, s: f64| {
        let left = |xi: f64| (r / t - h - lean * x) / (1.0 / t + s * lean * xi);
        let n = 400_u32;
        let step = PI / 2.0 / f64::from(n);
        let slice = |phi: f64| {
            (1.0 - phi.cos()) * phi.cos() * (r.powi(3) - left(phi.sin()).powi(3)) / (3.0 * t)
        };
        (0..n)
            .map(|k| over((f64::from(k) * step, f64::from(k + 1) * step), slice))
            .sum::<f64>()
    };
    sharp - 2.0 * corner(r, -1.0) - 2.0 * corner(w - r, 1.0)
}

/// A block with rounded upright edges under a top that leans: each round
/// meets the top in an arc of an ellipse.
fn a_rounded_block_under_a_leaning_top<T: Lane>(poses: &[([f64; 3], f64)]) {
    for &(size, deg) in poses {
        let [r, h, lean] = size;
        let over_it = upright(&bulged::<T>(
            &[&[
                (-1.0, h - lean, 0.0),
                (5.0, h + 5.0 * lean, 0.0),
                (5.0, 5.0, 0.0),
                (-1.0, 5.0, 0.0),
            ]],
            (-4.0, 1.0),
        ));
        let body = less(bulged(&[&rounded(4.0, 3.0, r)], (0.0, 4.0)), over_it);
        let all = walls(&body);
        assert_eq!(all.len(), 8);
        let angle = deg * DEG;
        drafts_to(body, &all, 0.0, angle, under_a_leaning_top(size, angle));
    }
}

/// The poses are ones that the clearance engine alone left undecided, and at
/// a small ε ones whose slim cones it is hard to see the top's edge touch.
#[test]
fn a_rounded_block_under_a_leaning_top_drafts() {
    a_rounded_block_under_a_leaning_top::<f64>(&[
        ([0.5, 1.0, 0.3], 0.1),
        ([0.5, 1.0, 0.3], 0.5),
        ([0.5, 1.0, 0.3], 1.0),
        ([0.5, 1.0, 0.3], 2.0),
        ([0.5, 1.0, 0.3], -2.0),
        ([0.2, 1.0, 0.05], 0.5),
        ([1.0, 1.0, 0.5], 2.0),
    ]);
}

#[test]
fn a_rounded_block_under_a_leaning_top_drafts_at_interval() {
    a_rounded_block_under_a_leaning_top::<Interval>(&[
        ([0.5, 1.0, 0.3], 1.0),
        ([0.5, 1.0, 0.3], -2.0),
    ]);
}

/// A bar whose top leans: the cone meets it in an ellipse.
fn a_leaning_top<T: Lane>(r: f64, turns: &[(f64, f64)]) {
    let (h, lean) = (1.0, 0.3);
    // The half space over `z = h + lean·x`, near the bar.
    let over_it = upright(&bulged::<T>(
        &[&[
            (-1.0, h - lean, 0.0),
            (1.0, h + lean, 0.0),
            (1.0, 3.0, 0.0),
            (-1.0, 3.0, 0.0),
        ]],
        (-1.0, 1.0),
    ));
    let body = less(
        bulged(&[&[(-r, 0.0, 1.0), (r, 0.0, 1.0)]], (0.0, 2.0)),
        over_it,
    );
    for &(z0, angle) in turns {
        let t = angle.tan();
        // The apex is `a` over the top along the axis, and the top's trace
        // on the cone is an ellipse, seen along the axis.
        let apex = z0 + r / t;
        let a = apex - h;
        let across = PI * (t * a).powi(2) / (1.0 - (t * lean).powi(2)).powf(1.5);
        let want = PI * (t * apex).powi(2) * apex / 3.0 - a * across / 3.0;
        let outside = round(&body);
        drafts_to(body.clone(), &outside, z0, angle, want);
    }
}

#[test]
fn a_bar_with_a_leaning_top_drafts() {
    a_leaning_top::<f64>(0.5, &[(0.0, TWO), (0.6, 6.0 * DEG)]);
}

/// A thin bar's rim in the leaning top is an ellipse whose middle moves by
/// several times the old one's half-width, uphill or down.
const THIN: [(f64, f64); 4] = [
    (0.0, DEG),
    (0.0, -30.0 * DEG),
    (1.0, 30.0 * DEG),
    (0.5, -20.0 * DEG),
];

#[test]
fn a_thin_bar_with_a_leaning_top_drafts() {
    a_leaning_top::<f64>(0.03, &THIN[..3]);
    a_leaning_top::<f64>(0.2, &THIN);
}

#[test]
fn a_thin_bar_with_a_leaning_top_drafts_at_interval() {
    a_leaning_top::<Interval>(0.03, &THIN[..3]);
}

#[test]
fn a_bar_with_a_leaning_top_drafts_at_interval() {
    a_leaning_top::<Interval>(0.5, &[(0.0, TWO), (0.6, 6.0 * DEG)]);
}

/// At angle zero a round wall is what it was.
#[test]
fn angle_zero_leaves_a_round_wall() {
    let body = bulged::<f64>(&[&rounded(4.0, 3.0, 0.5)], (0.0, 2.0));
    let all = walls(&body);
    let out = drafts_to(body, &all, 0.0, 0.0, 24.0 - (4.0 - PI) * 0.5);
    assert_eq!(of_kind(&out, geom::SurfaceKind::Cylinder).len(), 4);
}

/// What a level hole of radius `a` at height `h` takes out of the bar of
/// radius `r` drafted by `angle` from its base: the chord along the hole at
/// each point of its section, by Simpson's rule out from its axis and the
/// midpoint rule round it, each past the bracket's width here.
fn bored_out(a: f64, h: f64, r: f64, angle: f64) -> f64 {
    let (n, m) = (200, 64);
    let ring = |rho: f64| {
        (0..m)
            .map(|j| {
                let (sin, cos) = (2.0 * PI * f64::from(j) / f64::from(m)).sin_cos();
                let at = r - (h + rho * sin) * angle.tan();
                2.0 * (at * at - (rho * cos).powi(2)).sqrt() * rho
            })
            .sum::<f64>()
            * 2.0
            * PI
            / f64::from(m)
    };
    let at = |i: u32| a * f64::from(i) / f64::from(n);
    (0..n).map(|i| over((at(i), at(i + 1)), ring)).sum()
}

/// A level hole through a bar holds, and its rims are the sections of the
/// cone by its cylinder.
#[test]
fn a_bar_keeps_the_hole_through_it() {
    let r = 0.6;
    let body = less(
        bulged::<f64>(&[&[(-r, 0.0, 1.0), (r, 0.0, 1.0)]], (0.0, 2.0)),
        super::draft_curved_neighbours::bar([-2.0, 0.0, 0.9], [2.0, 0.0, 0.9], 0.2),
    );
    let outside = of_radius(&body, r);
    let angle = 4.0 * DEG;
    let want =
        over((0.0, 2.0), |z| PI * (r - z * angle.tan()).powi(2)) - bored_out(0.2, 0.9, r, angle);
    drafts_to(body, &outside, 0.0, angle, want);
}

/// Whether the draft is undecided for a rim that is traced to a coarse ε:
/// the cone against the hole's cylinder is not certified then, about the
/// rim they share. Any other answer, and any at a finer ε, is the row's
/// (`work/newverbs/a-draft-of-a-bar-spends-its-time-on-the-cones-pairs.md`).
fn undecided_at_a_coarse_eps(body: &Body<f64>, walls: &[FaceKey], angle: f64) -> bool {
    if tol().eps() < 1e-6 {
        return false;
    }
    let answer = draft_faces(&at_rest(body.clone()), walls, from_level(0.0, angle), tol());
    let undecided = matches!(answer, Err(DraftError::InterferenceUncertified { .. }));
    if undecided {
        test_utils::vacuity::stood_down(
            "a rim traced to a coarse eps",
            "the cone against the hole's cylinder is not certified about their rim",
        );
    }
    undecided
}

/// A thin hole's rims slide along it by many times its width, as the bar
/// round it grows or shrinks.
#[test]
fn a_bar_keeps_the_thin_hole_through_it() {
    let (r, a, h) = (0.6, 0.02, 0.9);
    let body = less(
        bulged::<f64>(&[&[(-r, 0.0, 1.0), (r, 0.0, 1.0)]], (0.0, 2.0)),
        super::draft_curved_neighbours::bar([-2.0, 0.0, h], [2.0, 0.0, h], a),
    );
    let outside = of_radius(&body, r);
    for angle in [10.0 * DEG, -20.0 * DEG] {
        if undecided_at_a_coarse_eps(&body, &outside, angle) {
            continue;
        }
        let whole = over((0.0, 2.0), |z| PI * (r - z * angle.tan()).powi(2));
        drafts_to(
            body.clone(),
            &outside,
            0.0,
            angle,
            whole - bored_out(a, h, r, angle),
        );
    }
}

/// What a hole of radius `a` that climbs by `slope` takes out of the bar of
/// radius `r` drafted by `angle` from its base, its axis through the bar's
/// at height `h`.
fn bored_out_at_a_slant(a: f64, h: f64, slope: f64, r: f64, angle: f64) -> f64 {
    let (n, m) = (200, 64);
    let (rise, run) = slope.sin_cos();
    let t = angle.tan();
    let chord = |p: f64, q: f64| {
        // From the point `p` across the hole and `q` up it, along its axis:
        // where the distance from the bar's axis is its radius there.
        let (x, wide) = (-q * rise, r - (h + q * run) * t);
        let square = run * run - (t * rise).powi(2);
        let half = x * run + wide * t * rise;
        2.0 * (half * half - square * (x * x + p * p - wide * wide)).sqrt() / square
    };
    let ring = |rho: f64| {
        let about = (0..m).map(|j| {
            let (sin, cos) = (2.0 * PI * f64::from(j) / f64::from(m)).sin_cos();
            chord(rho * cos, rho * sin) * rho
        });
        about.sum::<f64>() * 2.0 * PI / f64::from(m)
    };
    let at = |i: u32| a * f64::from(i) / f64::from(n);
    (0..n).map(|i| over((at(i), at(i + 1)), ring)).sum()
}

/// A hole at a steep slant meets the bar in long thin rims, and the bar's
/// growth carries their tips farther than their middles.
#[test]
fn a_bar_keeps_the_slanted_hole_through_it() {
    let (r, a, h, slope) = (0.6, 0.1, 3.0, 60.0 * DEG);
    let (rise, run) = slope.sin_cos();
    let end = |s: f64| [s * 9.0 * run, 0.0, h + s * 9.0 * rise];
    let body = less(
        bulged::<f64>(&[&[(-r, 0.0, 1.0), (r, 0.0, 1.0)]], (0.0, 6.0)),
        super::draft_curved_neighbours::bar(end(-1.0), end(1.0), a),
    );
    let outside = of_radius(&body, r);
    for angle in [-8.0 * DEG, 4.0 * DEG] {
        if undecided_at_a_coarse_eps(&body, &outside, angle) {
            continue;
        }
        let whole = over((0.0, 6.0), |z| PI * (r - z * angle.tan()).powi(2));
        let want = whole - bored_out_at_a_slant(a, h, slope, r, angle);
        drafts_to(body.clone(), &outside, 0.0, angle, want);
    }
}

// ---- What it refuses. ----

/// The refusal of drafting `walls` as `draft` asks, said.
#[track_caller]
fn refused(body: &Done<f64>, walls: &[FaceKey], draft: Draft<f64>) -> (DraftError<f64>, String) {
    let error = draft_faces(body, walls, draft, tol()).expect_err("the draft refuses");
    let said = error.to_string();
    (error, said)
}

/// A bar that leans from the pull, and one that the neutral plane cuts
/// askew.
#[test]
fn a_bar_askew_to_the_pull_or_the_neutral_plane_refuses() {
    let bar = at_rest(bulged::<f64>(
        &[&[(-0.5, 0.0, 1.0), (0.5, 0.0, 1.0)]],
        (-1.0, 1.0),
    ));
    let outside = round(&bar);
    let askew = geom_core::UnitVec3::along(Vec3::new(0.1, 0.0, 1.0));
    let straight = from_level::<f64>(0.0, TWO);
    let pulled = Draft {
        pull: askew,
        ..straight
    };
    let cut = Draft {
        neutral: NeutralPlane {
            normal: askew,
            ..straight.neutral
        },
        ..straight
    };
    for (draft, leans) in [(pulled, RoundLean::Axis), (cut, RoundLean::Neutral)] {
        let (error, said) = refused(&bar, &outside, draft);
        assert!(
            matches!(error, DraftError::RoundLeans { lean, .. } if lean == leans),
            "{said}"
        );
    }
    drop(draft_faces(&bar, &outside, straight, tol()).expect("upright, it drafts"));
}

/// The lean is told of a pull that leans, wherever the neutral plane's origin
/// is, and a pull that leans by nothing drafts however far that is: the heights
/// are over the plane, along its own normal.
#[test]
fn a_far_origin_says_nothing_of_a_lean() {
    let bar = at_rest(bulged::<f64>(
        &[&[(-0.5, 0.0, 1.0), (0.5, 0.0, 1.0)]],
        (0.0, 2.0),
    ));
    let outside = round(&bar);
    let from = |lean: f64, away: f64, z0: f64| {
        let mut draft = from_level::<f64>(z0, TWO);
        draft.pull = geom_core::UnitVec3::along(Vec3::new(lean.sin(), 0.0, lean.cos()));
        draft.neutral.origin = Point3::new(away, 0.0, z0);
        draft
    };
    for away in [0.0, 100.0] {
        let (error, said) = refused(&bar, &outside, from(5.0 * DEG, away, 1.0));
        assert!(
            matches!(error, DraftError::RoundLeans { wall, lean: RoundLean::Axis }
                if outside.contains(&wall)),
            "{away}: {said}"
        );
    }
    let hair = 0.1 * tol().eps();
    drop(draft_faces(&bar, &outside, from(hair, 1e4, 2.0), tol()).expect("it stands upright"));
}

/// A thin bar comes to nothing before its top. From its middle the same
/// angle serves, as the refusal says.
#[test]
fn a_bar_that_runs_out_refuses_and_says_where() {
    let r = 0.1;
    let bar = at_rest(bulged::<f64>(
        &[&[(-r, 0.0, 1.0), (r, 0.0, 1.0)]],
        (0.0, 2.0),
    ));
    let outside = round(&bar);
    let angle = 5.0 * DEG;
    let (error, said) = refused(&bar, &outside, from_level(0.0, angle));
    let DraftError::RunsOut { height, .. } = error else {
        panic!("{said}")
    };
    assert!((height - r / angle.tan()).abs() < 1e-12, "{height}");
    assert!(
        said.contains("move the neutral plane toward the narrow end"),
        "{said}"
    );
    drop(draft_faces(&bar, &outside, from_level(1.0, angle), tol()).expect("from its middle"));
}

/// A bar whose radius at one end is above zero and within the band is
/// undecided, at whichever end it narrows and wherever between them the
/// neutral plane is. Past the band it drafts, down to a small end.
#[test]
fn a_bar_that_ends_within_the_band_of_nothing_is_undecided() {
    let r = 0.1;
    let bar = at_rest(bulged::<f64>(
        &[&[(-r, 0.0, 1.0), (r, 0.0, 1.0)]],
        (0.0, 2.0),
    ));
    let outside = round(&bar);
    let band = tol().k() * tol().eps();
    for (z0, run) in [(0.0, 2.0), (0.5, 1.5), (1.5, -1.5), (2.0, -2.0)] {
        // `r − run·tan α` at the narrow end.
        let leaves = |left: f64| from_level::<f64>(z0, ((r - left) / run).atan());
        let (error, said) = refused(&bar, &outside, leaves(band / 2.0));
        assert!(
            matches!(
                error,
                DraftError::Undecided {
                    question: DraftQuestion::Radius,
                    ..
                }
            ),
            "{z0}: {said}"
        );
        let (error, said) = refused(&bar, &outside, leaves(-2.0 * band));
        assert!(matches!(error, DraftError::RunsOut { .. }), "{z0}: {said}");
        drop(draft_faces(&bar, &outside, leaves(0.01), tol()).expect("a small end"));
    }
}

/// The two halves of one bar are one wall, and one of them alone would
/// leave the other.
#[test]
fn half_a_bar_refuses() {
    let bar = at_rest(bulged::<f64>(
        &[&[(-0.5, 0.0, 1.0), (0.5, 0.0, 1.0)]],
        (0.0, 1.0),
    ));
    let halves = round(&bar);
    assert_eq!(halves.len(), 2);
    let (error, said) = refused(&bar, &halves[..1], from_level(0.0, TWO));
    assert!(matches!(error, DraftError::WallInPart { .. }), "{said}");
}

/// The neutral plane has to cross a round wall, as it has a flat one.
#[test]
fn a_neutral_plane_past_a_bar_refuses() {
    let bar = at_rest(bulged::<f64>(
        &[&[(-0.5, 0.0, 1.0), (0.5, 0.0, 1.0)]],
        (0.0, 1.0),
    ));
    let outside = round(&bar);
    for z0 in [-0.5, 1.5] {
        let (error, said) = refused(&bar, &outside, from_level(z0, TWO));
        assert!(
            matches!(error, DraftError::PivotMissesWall { .. }),
            "{said}"
        );
    }
}

/// A wall and the round it runs into are drafted together or not at all,
/// whichever is named. A rim's round cannot turn, and says so.
#[test]
fn a_wall_without_its_round_refuses() {
    let body = at_rest(bulged::<f64>(&[&rounded(4.0, 3.0, 0.5)], (0.0, 2.0)));
    let round = round(&body);
    let flat: Vec<FaceKey> = walls(&body)
        .into_iter()
        .filter(|f| !round.contains(f))
        .collect();
    for some in [&flat[..], &round[..]] {
        let (error, said) = refused(&body, some, from_level(0.0, TWO));
        assert!(
            matches!(error, DraftError::NeighbourTangent { can_turn: true, .. })
                && said.contains("select it too"),
            "{said}"
        );
    }
    // Where the neutral plane is not square to the rounds they cannot turn
    // either, and are not offered.
    let mut askew = from_level::<f64>(0.0, TWO);
    askew.neutral.normal = geom_core::UnitVec3::along(Vec3::new(0.0, 0.1, 1.0));
    askew.neutral.origin = Point3::new(0.0, 0.0, 1.0);
    let (error, said) = refused(&body, &flat, askew);
    assert!(
        matches!(error, DraftError::NeighbourTangent { wall, neighbour, can_turn: false, .. }
            if flat.contains(&wall) && round.contains(&neighbour))
            && !said.contains("select it too"),
        "{said}"
    );
    let bar = at_rest(bulged::<f64>(
        &[&[(-0.5, 0.0, 1.0), (0.5, 0.0, 1.0)]],
        (0.0, 1.0),
    ));
    let outside = self::round(&bar);
    let rim: Vec<_> = bar
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            topo::edge_faces(&bar, e)
                .iter()
                .any(|&f| normal_of::<f64>(&bar, f).is_some_and(|n| n[2] > 0.5))
        })
        .collect();
    let domed = fillet_edges(&bar, &rim, 0.1, tol())
        .map_err(|e| e.error)
        .unwrap()
        .body;
    let (error, said) = refused(&domed, &outside, from_level(0.0, TWO));
    assert!(
        matches!(
            error,
            DraftError::NeighbourTangent {
                can_turn: false,
                kind: geom::SurfaceKind::Torus,
                ..
            }
        ) && !said.contains("select it too"),
        "{said}"
    );
}

/// The flat of a D-shaped bar, and a second round wall that a round one
/// crosses, would meet the cone in a curve no edge is made of. What the refusal
/// says to leave out is what the rest drafts without, and where that is every
/// wall it says that this is not built yet.
#[test]
fn a_round_wall_that_crosses_an_upright_one_refuses() {
    let r = 0.5;
    let b = (1.5 * PI / 4.0).tan();
    // Three quarters of a turn, and the chord across the last.
    let d = at_rest(bulged::<f64>(&[&[(r, 0.0, b), (0.0, -r, 0.0)]], (0.0, 1.0)));
    // Two arcs that cross at a corner.
    let lens = at_rest(bulged::<f64>(
        &[&[(-0.5, 0.0, 0.5), (0.5, 0.0, 0.5)]],
        (0.0, 1.0),
    ));
    // An arc about `(1, 1)`, a sixth of a turn, that runs smoothly into the
    // side at `x = 2` and crosses the lowest one.
    let low = 1.0 - (PI / 3.0).sin();
    let fin = at_rest(bulged::<f64>(
        &[&[
            (1.5, low, (PI / 12.0).tan()),
            (2.0, 1.0, 0.0),
            (2.0, 2.0, 0.0),
            (0.0, 2.0, 0.0),
            (0.0, low, 0.0),
        ]],
        (0.0, 1.0),
    ));
    let into_the_arc: Vec<FaceKey> = walls(&fin)
        .into_iter()
        .filter(|&f| normal_of::<f64>(&fin, f).is_none_or(|n| n[0] > 0.5))
        .collect();
    assert_eq!(into_the_arc.len(), 2);
    for (body, some, leave, going) in [
        (&d, round(&d), LeaveOut::All, None),
        (&d, walls(&d), LeaveOut::Wall, Some(round(&d))),
        (&lens, walls(&lens), LeaveOut::All, None),
        (&fin, walls(&fin), LeaveOut::WithOthers, Some(into_the_arc)),
    ] {
        let (error, said) = refused(body, &some, from_level(0.0, TWO));
        assert!(
            matches!(error, DraftError::NeighbourUnserved { wall, neighbour, leave_out, .. }
                if leave_out == leave
                    && round(body).contains(&wall)
                    && wall != neighbour
                    && walls(body).contains(&neighbour)),
            "{error:?}: {said}"
        );
        assert_eq!(said.contains("leave"), going.is_some(), "{said}");
        let Some(going) = going else { continue };
        let rest: Vec<FaceKey> = (some.into_iter()).filter(|f| !going.contains(f)).collect();
        drop(draft_faces(body, &rest, from_level(0.0, TWO), tol()).expect("the rest drafts"));
    }
}

/// A bar that spreads into a loose rod beside it, and a held end that spreads
/// into one over the bar where the cone itself passes the rod by: each names
/// the bar and the rod.
#[test]
fn a_bar_that_spreads_into_a_rod_refuses() {
    for (x, z, slope) in [(1.2, (0.5, 1.5), -0.25), (1.2, (1.97, 2.5), -0.25)] {
        let body = at_rest(with(
            bar::<f64>([0.0, 0.0, 0.0], [0.0, 0.0, 2.0], 1.0),
            bar([x, 0.0, z.0], [x, 0.0, z.1], 0.05),
        ));
        let (big, rod) = (of_radius(&body, 1.0), of_radius(&body, 0.05));
        assert!(!big.is_empty() && !rod.is_empty());
        let (error, said) = refused(&body, &big, from_level(0.0, f64::atan(slope)));
        assert!(
            matches!(error, DraftError::Interfere { wall, other, .. }
                if big.contains(&wall) && !big.contains(&other)),
            "{said}"
        );
    }
}

/// A rounded block that spreads over a whole loose cube beside one of its flat
/// walls, close to a round. The flat wall turned over the cube, and whether the
/// round did is not read, so no wall is said to have.
#[test]
fn a_block_that_spreads_over_a_cube_beside_its_round_names_no_wall() {
    let cube = [
        (3.3, -0.2, 0.0),
        (3.4, -0.2, 0.0),
        (3.4, -0.1, 0.0),
        (3.3, -0.1, 0.0),
    ];
    let body = at_rest(with(
        bulged::<f64>(&[&rounded(4.0, 3.0, 0.5)], (0.0, 2.0)),
        bulged(&[&cube], (1.8, 1.9)),
    ));
    let loose = (body.solids())
        .filter_map(|(solid, _)| body.faces_of_solid(solid))
        .find(|faces| faces.len() == 6)
        .expect("the cube is a solid of its own");
    let block: Vec<FaceKey> = (walls(&body).into_iter())
        .filter(|f| !loose.contains(f))
        .collect();
    assert_eq!(block.len(), 8);
    let (error, said) = refused(&body, &block, from_level(0.0, f64::atan(-0.15)));
    assert!(
        matches!(error, DraftError::Passes { wall: None, feature } if loose.contains(&feature)),
        "{error:?}: {said}"
    );
}

/// A cone is no wall to draft yet.
#[test]
fn a_cone_wall_refuses_by_its_kind() {
    let body = at_rest(turned::<f64>(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.3, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ]));
    let cone = of_kind(&body, geom::SurfaceKind::Cone);
    let (error, said) = refused(&body, &cone, from_level(0.0, TWO));
    assert!(
        matches!(
            error,
            DraftError::WallKind {
                kind: geom::SurfaceKind::Cone,
                ..
            }
        ),
        "{said}"
    );
}
