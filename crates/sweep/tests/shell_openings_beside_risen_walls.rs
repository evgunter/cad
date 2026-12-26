//! **An opening that a wall stands up beside**: an L's inner side, a
//! pocket's floor, a plate round its boss. The wall keeps its thickness, so
//! the hollow goes on past the opened face's edge under it, and the wall's
//! end there faces down into the hollow.
//!
//! Each volume is the drawing's less its hollow's, and the hollow is the
//! drawing with every wall moved in by the thickness but the opened one,
//! added up here by hand from boxes. Each body is meshed as well: an edge
//! through empty space can pass tier 3 and the volume, and cannot be
//! meshed. Millimetres throughout.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::blend::fillet_edges;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, RimOutline, Shelled};

/// Two thicknesses.
const WALLS: [f64; 2] = [1.0, 2.0];

type Span = (f64, f64);

/// The prism over `z` of an outline whose sides bulge.
fn bulged(outline: &[(f64, f64, f64)], z: Span) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let verts = outline
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x * 1e-3, y * 1e-3), bulge))
        .collect();
    let body = prism_at(verts, z.0 * 1e-3, (z.1 - z.0) * 1e-3, tol);
    finished("the prism", body, tol)
}

fn bar(outline: &[(f64, f64)], z: Span) -> AtRestBody<f64> {
    let straight: Vec<_> = outline.iter().map(|&(x, y)| (x, y, 0.0)).collect();
    bulged(&straight, z)
}

fn block(x: Span, y: Span, z: Span) -> AtRestBody<f64> {
    bar(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z)
}

/// A round bar standing on `at`.
fn rod(at: (f64, f64), r: f64, z: Span) -> AtRestBody<f64> {
    bulged(&[(at.0 - r, at.1, 1.0), (at.0 + r, at.1, 1.0)], z)
}

fn one(what: topo::BooleanResult<f64>) -> AtRestBody<f64> {
    let body = Body::clone(&what.body().expect("one body").body);
    finished("the part", body, Tol::witness())
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    one(topo::subtract(a, b, Tol::witness()).expect("the cut"))
}

fn with(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    one(topo::union(a, b, Tol::witness()).expect("the join"))
}

/// The flat face of `body` that `at` is on, `axis` its normal's.
fn face(body: &AtRestBody<f64>, at: [f64; 3], axis: [f64; 3]) -> FaceKey {
    let at = at.map(|c| c * 1e-3);
    let found: Vec<FaceKey> = body
        .faces()
        .map(|(face, _)| face)
        .filter(|&face| {
            let Ok(geom::Surface::Plane { frame }) = body.face_surface(face) else {
                return false;
            };
            let (n, o) = (frame.axis(), frame.origin());
            let along = n.x * axis[0] + n.y * axis[1] + n.z * axis[2];
            let off = (at[0] - o.x) * n.x + (at[1] - o.y) * n.y + (at[2] - o.z) * n.z;
            if along.abs() < 1.0 - 1e-9 || off.abs() > 1e-9 {
                return false;
            }
            // Within the box of its edges' ends and middles.
            let bounds = body.edges().filter(|(_, edge)| {
                [edge.he_plus, edge.he_minus]
                    .iter()
                    .any(|&he| body.face_of_half_edge(he) == Some(face))
            });
            let ends: Vec<_> = bounds
                .flat_map(|(edge, _)| {
                    let curve = body.edge(edge).unwrap().certified().unwrap();
                    let (a, b) = curve.params();
                    [a, (a + b) / 2.0, b].map(|t| curve.carrier().eval(t))
                })
                .collect();
            (0..3).all(|i| {
                let on = ends.iter().map(|p| [p.x, p.y, p.z][i]);
                let (low, high) = on.fold((f64::MAX, f64::MIN), |(l, h), c| (l.min(c), h.max(c)));
                low - 1e-9 <= at[i] && at[i] <= high + 1e-9
            })
        })
        .collect();
    let [only] = found[..] else {
        panic!("{at:?} is on {} faces", found.len())
    };
    only
}

fn open(
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
) -> Result<Shelled<f64>, topo::ShellError<f64>> {
    let budget = geom_core::WorkAllowance::ONE;
    topo::shell_open(body, t * 1e-3, faces, Tol::witness(), budget)
}

/// `body` opens at `faces`: valid at rest, `shells` shells of volume `want`,
/// and it meshes.
fn opens_in(
    what: &str,
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    (want, shells): (f64, usize),
) -> Shelled<f64> {
    let tol = Tol::witness();
    let what = format!("{what} at {t} mm");
    let made = open(body, faces, t).unwrap_or_else(|e| panic!("{what}: {e}"));
    let cup = &made.body;
    assert_eq!(topo::validate_geometric(cup, tol), Ok(()), "{what}: tier 3");
    assert_eq!(cup.shells().count(), shells, "{what}: the shells");
    let got = topo::mass_properties(cup, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    let want = want * 1e-9;
    assert!(
        (got.volume - want).abs() <= 1e-9 * want + got.volume_pad,
        "{what}: got {} (pad {}), want {want}",
        got.volume,
        got.volume_pad,
    );
    let mesh = mesh::tessellate(cup, 1e-4, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&mesh),
        Ok(()),
        "{what}: the mesh"
    );
    made
}

fn opens(what: &str, body: &AtRestBody<f64>, faces: &[FaceKey], t: f64, want: f64) -> Shelled<f64> {
    opens_in(what, body, faces, t, (want, 1))
}

/// How many faces the first rim is in: parts of the opened face, and ends of
/// the walls that rise beside it.
fn parts(made: &Shelled<f64>) -> (usize, usize) {
    let rim = &made.naming.rims[0];
    let of = |outline| rim.pieces.iter().filter(|p| p.of == outline).count();
    (of(RimOutline::Opened), of(RimOutline::Hollow))
}

const ELL: [(f64, f64); 6] = [
    (0., 0.),
    (40., 0.),
    (40., 15.),
    (15., 15.),
    (15., 40.),
    (0., 40.),
];

/// An L at either inner side.
#[test]
fn an_l_opens_at_its_inner_sides() {
    let body = bar(&ELL, (0., 20.));
    let low = face(&body, [30., 15., 10.], [0., 1., 0.]);
    let high = face(&body, [15., 30., 10.], [1., 0., 0.]);
    for t in WALLS {
        // The foot up to the opened side, and the leg from there on, whose
        // wall is still moved in.
        let hollow = (40. - 2. * t) * (15. - t) + (15. - 2. * t) * (25. - t);
        let want = 975. * 20. - hollow * (20. - 2. * t);
        for (what, side) in [("the low side", low), ("the high side", high)] {
            let made = opens(what, &body, &[side], t, want);
            assert_eq!(parts(&made), (1, 1), "{what}");
            let rim = &made.naming.rims[0];
            assert_eq!(rim.crossings.len(), 2, "{what}: the crossings");
            let enters = rim.crossings.iter().filter(|at| at.enters).count();
            assert_eq!(enters, 1, "{what}: one in and one out");
            // Nothing leaves the L, and the wall beside the opening is `t`
            // thick where it ends.
            let corners: Vec<_> = made
                .body
                .vertex_points()
                .map(|(_, p)| (p.x * 1e3, p.y * 1e3))
                .collect();
            let within = |c: f64| (-1e-9..=40. + 1e-9).contains(&c);
            for &(x, y) in &corners {
                let inside = within(x) && within(y) && x.min(y) <= 15. + 1e-9;
                assert!(inside, "{what} at {t} mm: ({x}, {y}) is off the L");
            }
            let end = if side == low {
                (15. - t, 15.)
            } else {
                (15., 15. - t)
            };
            let ends = corners
                .iter()
                .filter(|c| (c.0 - end.0).hypot(c.1 - end.1) < 1e-9);
            assert_eq!(ends.count(), 2, "{what} at {t} mm: the wall's end");
        }
    }
}

/// The L's leg leaning away from the opened side, and out over it.
#[test]
fn an_l_opens_beside_a_wall_that_leans() {
    for lean in [-0.4, 0.4] {
        let top = 25. + lean * 25.;
        let outline = [
            (0., 0.),
            (50., 0.),
            (50., 15.),
            (25., 15.),
            (top, 40.),
            (0., 40.),
        ];
        let body = bar(&outline, (0., 20.));
        let side = face(&body, [40., 15., 10.], [0., 1., 0.]);
        for t in WALLS {
            // The leg's inner wall moves in by `t` across itself, so by this
            // along the opened side.
            let across = t * f64::hypot(1., lean);
            let rise = 25. - t;
            let leg = (25. - t - across) * rise + lean * rise * rise / 2.;
            let hollow = (50. - 2. * t) * (15. - t) + leg;
            let whole = 50. * 15. + 25. * 25. + lean * 25. * 25. / 2.;
            let want = whole * 20. - hollow * (20. - 2. * t);
            opens(&format!("a lean of {lean}"), &body, &[side], t, want);
        }
    }
}

/// A half-round standing on a bar, the bar opened beside it: the wall that
/// rises is round.
#[test]
fn a_bar_opens_beside_a_round_wall() {
    let outline = [
        (0., 0., 0.),
        (60., 0., 0.),
        (60., 15., 0.),
        (45., 15., 1.),
        (15., 15., 0.),
        (0., 15., 0.),
    ];
    let body = bulged(&outline, (0., 20.));
    let side = face(&body, [55., 15., 10.], [0., 1., 0.]);
    for t in WALLS {
        let r = 15. - t;
        // The other shoulder moves down by `t`, and the round's wall goes
        // on below its centre to meet it.
        let below = (t * (r * r - t * t).sqrt() + r * r * (t / r).asin()) / 2.;
        let hollow = (60. - 2. * t) * (15. - 2. * t) + PI * r * r / 2. + below + (30. - t) * t;
        let whole = 60. * 15. + PI * 15. * 15. / 2.;
        let want = whole * 20. - hollow * (20. - 2. * t);
        let made = opens("a round wall", &body, &[side], t, want);
        assert_eq!(parts(&made), (1, 1));
    }
}

/// A T's undersides, one and both: two faces on one plane, a stem between.
#[test]
fn a_t_opens_at_its_undersides() {
    let outline = [
        (20., -30.),
        (40., -30.),
        (40., 0.),
        (60., 0.),
        (60., 15.),
        (0., 15.),
        (0., 0.),
        (20., 0.),
    ];
    let body = bar(&outline, (0., 20.));
    let left = face(&body, [10., 0., 10.], [0., 1., 0.]);
    let right = face(&body, [50., 0., 10.], [0., 1., 0.]);
    for t in WALLS {
        // With neither open; each open side adds what lies over it.
        let hollow = (60. - 2. * t) * (15. - 2. * t) + 30. * (20. - 2. * t);
        for (what, faces, open) in [
            ("one side", vec![right], 1.),
            ("both sides", vec![left, right], 2.),
        ] {
            let want = 1500. * 20. - (hollow + open * 20. * t) * (20. - 2. * t);
            opens(what, &body, &faces, t, want);
        }
    }
}

/// A cross at one side of an arm, and at a side of each of two arms.
#[test]
fn a_cross_opens_at_the_sides_of_its_arms() {
    let outline = [
        (20., 0.),
        (40., 0.),
        (40., 20.),
        (60., 20.),
        (60., 40.),
        (40., 40.),
        (40., 60.),
        (20., 60.),
        (20., 40.),
        (0., 40.),
        (0., 20.),
        (20., 20.),
    ];
    let body = bar(&outline, (0., 20.));
    let right = face(&body, [50., 40., 10.], [0., 1., 0.]);
    let left = face(&body, [10., 20., 10.], [0., 1., 0.]);
    for t in WALLS {
        let hollow = (60. - 2. * t) * (20. - 2. * t) + 40. * (20. - 2. * t);
        for (what, faces) in [("one arm", vec![right]), ("two arms", vec![right, left])] {
            let open = faces.len() as f64 * 20. * t;
            let want = 2000. * 20. - (hollow + open) * (20. - 2. * t);
            opens(what, &body, &faces, t, want);
        }
    }
}

/// A channel's floor, with an inside corner at each end.
#[test]
fn a_channel_opens_at_its_floor() {
    let outline = [
        (0., 0.),
        (60., 0.),
        (60., 40.),
        (45., 40.),
        (45., 15.),
        (15., 15.),
        (15., 40.),
        (0., 40.),
    ];
    let body = bar(&outline, (0., 20.));
    let floor = face(&body, [30., 15., 10.], [0., 1., 0.]);
    for t in WALLS {
        let hollow = (60. - 2. * t) * (15. - t) + 2. * (15. - 2. * t) * (25. - t);
        let want = 1650. * 20. - hollow * (20. - 2. * t);
        let made = opens("the floor", &body, &[floor], t, want);
        assert_eq!(parts(&made), (2, 2));
        assert_eq!(made.naming.rims[0].crossings.len(), 4);
    }
}

/// A cube with a corner cut out, opened at the cut's floor: two walls rise
/// from it, and meet.
#[test]
fn a_cut_out_corner_opens_at_its_floor() {
    let body = less(
        &block((0., 40.), (0., 40.), (0., 40.)),
        &block((20., 50.), (20., 50.), (20., 50.)),
    );
    let floor = face(&body, [30., 30., 20.], [0., 0., 1.]);
    for t in WALLS {
        let hollow = (40. - 2. * t).powi(3) - 400. * (20. - t);
        let made = opens("the floor", &body, &[floor], t, 56_000. - hollow);
        assert_eq!(parts(&made), (1, 1));
    }
}

/// A pocket at its floor, square and round: every wall beside it rises.
#[test]
fn a_pocket_opens_at_its_floor() {
    let whole = block((0., 60.), (0., 40.), (0., 30.));
    for (what, cutter, area) in [
        (
            "a square pocket",
            block((20., 40.), (10., 30.), (10., 40.)),
            (|r: f64| 4. * r * r) as fn(f64) -> f64,
        ),
        ("a round pocket", rod((30., 20.), 10., (10., 40.)), |r| {
            PI * r * r
        }),
    ] {
        let body = less(&whole, &cutter);
        let floor = face(&body, [30., 20., 10.], [0., 0., 1.]);
        for t in WALLS {
            let hollow =
                (60. - 2. * t) * (40. - 2. * t) * (30. - 2. * t) - area(10. + t) * (20. - t);
            let want = 72_000. - area(10.) * 20. - hollow;
            let made = opens(what, &body, &[floor], t, want);
            assert_eq!(made.naming.rims[0].around, RimOutline::Hollow, "{what}");
            assert!(made.naming.rims[0].pieces.is_empty(), "{what}");
        }
    }
}

/// The only cylinder of radius `r` on `body`.
fn round_wall(body: &AtRestBody<f64>, r: f64) -> FaceKey {
    let found: Vec<FaceKey> = body
        .faces()
        .map(|(face, _)| face)
        .filter(|&face| {
            matches!(body.face_surface(face), Ok(geom::Surface::Cylinder { radius, .. })
                if (radius.get() - r * 1e-3).abs() < 1e-9)
        })
        .collect();
    assert_eq!(found.len(), 1, "one wall of radius {r}");
    found[0]
}

/// The turning of an outline about the y axis.
fn turned(outline: &[(f64, f64)], way: Revolution<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let verts = outline
        .iter()
        .map(|&(x, y)| (Point2::new(x * 1e-3, y * 1e-3), 0.0))
        .collect();
    finished("the turned part", revolved_about_y(verts, way, tol), tol)
}

/// A cube with a pocket whose floor is part of a cylinder of radius 20, and
/// that floor.
fn round_floored() -> (AtRestBody<f64>, FaceKey) {
    let round = [(0., -50.), (20., -50.), (20., 90.), (0., 90.)];
    let cutter = topo::intersect(
        &turned(&round, Revolution::Full),
        &block((-8., 8.), (10., 30.), (-30., 5.)),
        Tol::witness(),
    );
    let whole = block((-20., 20.), (0., 40.), (-40., 0.));
    let body = less(&whole, &one(cutter.expect("the pocket's shape")));
    let floor = round_wall(&body, 20.);
    (body, floor)
}

/// A pocket whose floor is round: the same as a flat one, on a cylinder.
#[test]
fn a_pocket_opens_at_its_round_floor() {
    let (body, floor) = round_floored();
    // Under a chord of half-width `w`, down to the floor.
    let deep = |w: f64| w * (400. - w * w).sqrt() + 400. * (w / 20.).asin();
    for t in WALLS {
        let wide = 8. + t;
        let round = (deep(wide) - 2. * wide * t) * (20. + 2. * t);
        let hollow = (40. - 2. * t).powi(3) - round;
        let want = 64_000. - deep(8.) * 20. - hollow;
        let made = opens("the round floor", &body, &[floor], t, want);
        assert_eq!(made.naming.rims[0].around, RimOutline::Hollow);
    }
}

/// Where no point of the hollow's outline is placed, the walls beside the
/// opening are taken to move in. Beside walls that rise that is wrong, and
/// the closing checks refuse the body: the ring nesting on a plane, and the
/// face's side on a cylinder. Where it is right the opening builds.
#[test]
fn a_rim_taken_the_wrong_way_round_refuses() {
    let whole = block((0., 60.), (0., 40.), (0., 30.));
    let flat = less(&whole, &block((20., 40.), (10., 30.), (10., 40.)));
    let floor = face(&flat, [30., 20., 10.], [0., 0., 1.]);
    let (round, round_floor) = round_floored();
    for t in WALLS {
        for (what, body, at, finding) in [
            ("a flat floor", &flat, floor, "RingOutsideOuter"),
            ("a round floor", &round, round_floor, "CurvedSenseInverted"),
        ] {
            assert!(open(body, &[at], t).is_ok(), "{what} at {t} mm, as read");
            let Err(refused) = topo::test_support::with_rim_sides_unread(|| open(body, &[at], t))
            else {
                panic!("{what} at {t} mm: it opens the wrong way round");
            };
            let topo::ShellError::NotValid { findings } = &refused else {
                panic!("{what} at {t} mm: {refused}");
            };
            let found = format!("{findings:?}");
            assert!(found.contains(finding), "{what} at {t} mm: {found}");
        }
        let top = face(&whole, [30., 20., 30.], [0., 0., 1.]);
        let made = topo::test_support::with_rim_sides_unread(|| open(&whole, &[top], t));
        assert!(made.is_ok(), "a box's top at {t} mm");
    }
}

/// A round wall that goes more than half way round, with walls beside it
/// that all move in: the hollow's outline is inside the wall's.
#[test]
fn a_round_wall_past_half_way_round_opens() {
    // The part of a disc of radius 20 below a chord at `c`.
    let below = |c: f64| 400. * (PI - (c / 20.).acos()) + c * (400. - c * c).sqrt();
    for turn in [30f64, 60.] {
        let (y, x) = turn.to_radians().sin_cos();
        let bulge = ((180. - turn) / 4.).to_radians().tan();
        let outline = [
            (20. * x, 20. * y, bulge),
            (-20., 0., bulge),
            (20. * x, -20. * y, 0.),
        ];
        let body = bulged(&outline, (0., 30.));
        let wall = round_wall(&body, 20.);
        for t in WALLS {
            let want = below(20. * x) * 30. - below(20. * x - t) * (30. - 2. * t);
            let made = opens("the round wall", &body, &[wall], t, want);
            assert_eq!(made.naming.rims[0].around, RimOutline::Opened);
        }
    }
}

/// Half a stepped shaft, at its narrow round wall: the step rises from it,
/// and the two outlines cross on a cylinder.
#[test]
fn half_a_stepped_shaft_opens_at_its_narrow_wall() {
    let outline = [
        (0., 0.),
        (20., 0.),
        (20., 10.),
        (10., 10.),
        (10., 40.),
        (0., 40.),
    ];
    let body = turned(&outline, Revolution::Partial(PI));
    let wall = round_wall(&body, 10.);
    for t in WALLS {
        // The part of a disc past the flat wall moved in.
        let past = |r: f64| r * r * (t / r).acos() - t * (r * r - t * t).sqrt();
        let hollow = past(20. - t) * (10. - 2. * t) + past(10.) * 30.;
        let want = PI / 2. * (400. * 10. + 100. * 30.) - hollow;
        let made = opens("the narrow wall", &body, &[wall], t, want);
        assert_eq!(parts(&made), (1, 1));
    }
}

/// The plate that the boss rows stand on, `10` thick.
fn plate() -> AtRestBody<f64> {
    block((0., 60.), (0., 40.), (0., 10.))
}

/// A plate round the foot of an arm that reaches over its edge and back to
/// its side: the arm's wall rises from a hole in the opened face, and what
/// is left hangs together by the arm's other end.
#[test]
fn a_plate_opens_round_the_foot_of_an_arm() {
    let arm = [
        ((40., 50.), (5., 30.)),
        ((40., 80.), (20., 30.)),
        ((70., 80.), (2., 30.)),
        ((55., 80.), (2., 8.)),
    ];
    let body = arm.iter().fold(plate(), |body, &(x, z)| {
        with(&body, &block(x, (10., 30.), z))
    });
    let top = face(&body, [5., 5., 10.], [0., 0., 1.]);
    for t in WALLS {
        // Up the foot, along the top, down past it and back to the plate.
        let within = 10. - 2. * t;
        let arm = within * (10. + t)
            + (40. - 2. * t) * within
            + within * 18.
            + (10. + 2. * t) * (6. - 2. * t);
        let hollow = (60. - 2. * t) * (40. - 2. * t) * (10. - t) + arm * (20. - 2. * t);
        let whole = 24_000. + (100. + 400. + 180. + 60.) * 20.;
        let made = opens("the plate", &body, &[top], t, whole - hollow);
        let rim = &made.naming.rims[0];
        assert_eq!(rim.around, RimOutline::Opened);
        assert_eq!(rim.holes[0].of, RimOutline::Hollow);
    }
}

/// A plate round a boss that stands on it alone, and a pocket's floor round
/// an island: what is left of the boss would float, and that is what the
/// refusal says.
#[test]
fn a_boss_alone_would_float_and_refuses() {
    let boss = with(&plate(), &block((20., 40.), (10., 30.), (5., 25.)));
    let cut = less(
        &block((0., 60.), (0., 40.), (0., 30.)),
        &block((10., 50.), (5., 35.), (10., 40.)),
    );
    let island = with(&cut, &block((25., 35.), (15., 25.), (5., 20.)));
    for (what, body, at) in [
        ("a boss", boss, [5., 5., 10.]),
        ("an island", island, [12., 7., 10.]),
    ] {
        let side = face(&body, at, [0., 0., 1.]);
        match open(&body, &[side], 1.) {
            Err(e) => assert!(e.to_string().contains("into 2 pieces"), "{what}: {e}"),
            Ok(_) => panic!("{what}: it opens"),
        }
    }
}

/// A counterbore's shoulder: the wide bore's wall rises from it, and the
/// narrow one's goes down.
#[test]
fn a_counterbore_opens_at_its_shoulder() {
    let whole = block((0., 60.), (0., 40.), (0., 30.));
    let bored = less(&whole, &rod((30., 20.), 5., (-5., 35.)));
    let body = less(&bored, &rod((30., 20.), 10., (20., 40.)));
    let shoulder = face(&body, [30., 20., 20.], [0., 0., 1.]);
    for t in WALLS {
        let hollow = (60. - 2. * t) * (40. - 2. * t) * (30. - 2. * t)
            - PI * (10. + t).powi(2) * (10. - t)
            - PI * (5. + t).powi(2) * (20. - t);
        let want = 72_000. - PI * 25. * 20. - PI * 100. * 10. - hollow;
        let made = opens("the shoulder", &body, &[shoulder], t, want);
        let rim = &made.naming.rims[0];
        assert_eq!(rim.around, RimOutline::Hollow);
        assert_eq!(rim.holes[0].of, RimOutline::Opened);
    }
}

/// An L-shaped void, opened at an inner side: the wall is round the void, and
/// its own outline crosses the void's.
#[test]
fn an_l_shaped_void_opens_at_its_inner_side() {
    let whole = block((-20., 60.), (-20., 60.), (-20., 40.));
    let body = less(&whole, &bar(&ELL, (0., 20.)));
    let side = face(&body, [30., 15., 10.], [0., 1., 0.]);
    for t in WALLS {
        let outer = 80. * 80. * 60. - (80. - 2. * t).powi(2) * (60. - 2. * t);
        let round = (40. + 2. * t) * (15. + t) + (15. + 2. * t) * (25. + t);
        let want = outer + round * (20. + 2. * t) - 975. * 20.;
        let made = opens_in("the void", &body, &[side], t, (want, 3));
        assert_eq!(parts(&made), (1, 1));
    }
}

/// An L with its outer corner rounded first, then opened at an inner side.
#[test]
fn an_l_with_a_rounded_corner_opens_at_its_inner_side() {
    let tol = Tol::witness();
    let sharp = bar(&ELL, (0., 20.));
    let at = |v| sharp.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let corner: Vec<EdgeKey> = sharp
        .edges()
        .map(|(edge, _)| edge)
        .filter(|&edge| {
            let (a, b) = sharp.edge_vertices(edge).unwrap();
            [a, b].iter().all(|&v| at(v).x.hypot(at(v).y) < 1e-9)
        })
        .collect();
    let round = fillet_edges(&sharp, &corner, 4e-3, tol).expect("the round");
    let body = finished("the round L", Body::clone(&round.body), tol);
    let side = face(&body, [30., 15., 10.], [0., 1., 0.]);
    for t in WALLS {
        // What a round of radius `r` takes off a square corner.
        let off = |r: f64| r * r * (1. - PI / 4.);
        let hollow = (40. - 2. * t) * (15. - t) + (15. - 2. * t) * (25. - t) - off(4. - t);
        let want = (975. - off(4.)) * 20. - hollow * (20. - 2. * t);
        opens("the low side", &body, &[side], t, want);
    }
}
