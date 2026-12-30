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
use geom_core::{Point2, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::Revolution;
use sweep::blend::fillet_edges;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, RimOutline, RimPlace, ShellError, Shelled};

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
    crate::common::shell_flat(body, t * 1e-3, faces, Tol::witness(), budget)
}

/// `body` opens at `faces`, as [`stands`] has it, and each rim covers what it
/// should, once ([`covers_once`]).
fn opens_in(
    what: &str,
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    whole: (f64, usize),
) -> Shelled<f64> {
    let (made, mesh) = stands(what, body, faces, t, whole);
    let what = format!("{what} at {t} mm");
    let operand =
        mesh::tessellate(body, 1e-4, Tol::witness()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    for rim in &made.naming.rims {
        covers_once(&what, rim, body, &operand, &mesh);
    }
    made
}

/// `body` opens at `faces`: valid at rest, `shells` shells of volume `want`,
/// and it meshes.
fn stands(
    what: &str,
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    (want, shells): (f64, usize),
) -> (Shelled<f64>, mesh::Mesh) {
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
    (made, mesh)
}

/// A triangle flattened onto a rim's surface, in millimetres.
type Flat = [(f64, f64); 3];

/// The triangles of `faces`, flattened: a plane as it is, and a cylinder
/// unrolled about its axis from the way that `about` lies.
fn flattened(
    mesh: &mesh::Mesh,
    faces: &[FaceKey],
    on: &geom::Surface<f64>,
    about: f64,
) -> Vec<Flat> {
    let flat = |i: u32| {
        let p = mesh.positions[i as usize];
        match on {
            geom::Surface::Plane { frame } => {
                let (d, u) = (p - frame.origin(), frame.u_ref());
                (d.dot(u) * 1e3, d.dot(frame.v_ref()) * 1e3)
            }
            geom::Surface::Cylinder { frame, radius } => {
                let (d, u) = (p - frame.origin(), frame.u_ref());
                let (x, y) = (d.dot(u), d.dot(frame.v_ref()));
                let turn = (y.atan2(x) - about + PI).rem_euclid(2. * PI) - PI;
                (turn * radius.get() * 1e3, d.dot(frame.axis()) * 1e3)
            }
            other => panic!("no rim here is on {other:?}"),
        }
    };
    let patches = mesh
        .patches
        .iter()
        .filter(|patch| faces.contains(&patch.face));
    let triangles = patches.flat_map(|patch| &patch.triangles);
    triangles.map(|corners| corners.map(flat)).collect()
}

fn under(at: (f64, f64), triangles: &[Flat]) -> usize {
    let holds = |t: &&Flat| {
        let turn =
            |a: (f64, f64), b: (f64, f64)| (b.0 - a.0) * (at.1 - a.1) - (b.1 - a.1) * (at.0 - a.0);
        let sides = [turn(t[0], t[1]), turn(t[1], t[2]), turn(t[2], t[0])];
        sides.iter().all(|&s| s > 0.) || sides.iter().all(|&s| s < 0.)
    };
    triangles.iter().filter(holds).count()
}

/// **The rim is one sheet**, read off the mesh over a grid of points of its
/// surface: a part of the opened face lies on the face, a rising wall's end
/// off it, and no two parts lie over each other. Two sheets that lie over
/// each other and face opposite ways pass tier 3, the volume and the mesh's
/// own checks.
fn covers_once(
    what: &str,
    rim: &topo::RimNaming,
    body: &AtRestBody<f64>,
    operand: &mesh::Mesh,
    made: &mesh::Mesh,
) {
    let on = body.face_surface(rim.sources[0]).expect("the opened face");
    let about = match on {
        geom::Surface::Cylinder { frame, .. } => {
            let bounds = operand
                .patches
                .iter()
                .filter(|p| rim.sources.contains(&p.face));
            let corners = bounds.flat_map(|p| p.triangles.iter().flatten());
            let (x, y) = corners.fold((0., 0.), |(x, y), &i| {
                let (d, u) = (
                    operand.positions[i as usize] - frame.origin(),
                    frame.u_ref(),
                );
                (x + d.dot(u), y + d.dot(frame.v_ref()))
            });
            y.atan2(x)
        }
        _ => 0.,
    };
    let face = flattened(operand, &rim.sources, on, about);
    let parts = |of| -> Vec<Vec<Flat>> {
        let its = rim.parts.iter().filter(|part| part.of == of);
        its.map(|part| flattened(made, &[part.face], on, about))
            .collect()
    };
    let (opened, ends) = (parts(RimOutline::Opened), parts(RimOutline::Hollow));
    let corners = || {
        face.iter()
            .chain(opened.iter().chain(&ends).flatten())
            .flatten()
    };
    let span = |along: fn(&(f64, f64)) -> f64| {
        let all = corners().map(along);
        all.fold((f64::MAX, f64::MIN), |(l, h), c| (l.min(c), h.max(c)))
    };
    let (across, up) = (span(|c| c.0), span(|c| c.1));
    // Off a round edge by more than the mesh is, a reading is the same all
    // round a point.
    let near = [(0., 0.), (0.2, 0.2), (-0.2, 0.2), (0.2, -0.2), (-0.2, -0.2)];
    let mut read = [0; 2];
    for i in 0..60 {
        for j in 0..60 {
            let part =
                |(low, high): (f64, f64), k: i32| low + (high - low) * (f64::from(k) + 0.47) / 60.;
            let at = (part(across, i), part(up, j));
            let readings = near.map(|(x, y)| {
                let at = (at.0 + x, at.1 + y);
                let on = |parts: &[Vec<Flat>]| -> usize {
                    parts.iter().map(|part| under(at, part).min(1)).sum()
                };
                (under(at, &face) > 0, on(&opened), on(&ends))
            });
            if readings.iter().any(|r| *r != readings[0]) {
                continue;
            }
            let (on_face, opened, ends) = readings[0];
            let right = if on_face {
                ends == 0 && opened <= 1
            } else {
                opened == 0 && ends <= 1
            };
            assert!(
                right,
                "{what}: at {at:?} mm, on the opened face: {on_face}; {opened} of its parts and \
                 {ends} walls' ends lie there"
            );
            read[0] += opened;
            read[1] += ends;
        }
    }
    assert!(read != [0; 2], "{what}: no point read is on the rim");
}

fn opens(what: &str, body: &AtRestBody<f64>, faces: &[FaceKey], t: f64, want: f64) -> Shelled<f64> {
    opens_in(what, body, faces, t, (want, 1))
}

/// How many faces the first rim has: parts of the opened face, and ends of
/// the walls that rise beside it.
fn parts(made: &Shelled<f64>) -> (usize, usize) {
    let rim = &made.naming.rims[0];
    let of = |outline| rim.parts.iter().filter(|p| p.of == outline).count();
    (of(RimOutline::Opened), of(RimOutline::Hollow))
}

/// The opened face's outer frame, and a pocket's wall all of the way round.
const FRAME: (RimOutline, RimPlace) = (RimOutline::Opened, RimPlace::Round);
const WALL: (RimOutline, RimPlace) = (RimOutline::Hollow, RimPlace::Round);

/// Which region each of the first rim's parts is in, and where.
fn kinds(made: &Shelled<f64>) -> Vec<(RimOutline, RimPlace)> {
    let parts = &made.naming.rims[0].parts;
    let mut kinds: Vec<_> = parts.iter().map(|part| (part.of, part.place)).collect();
    kinds.sort_by_key(|(_, place)| *place != RimPlace::Round);
    kinds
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
            assert_eq!(kinds(&made), [WALL], "{what}");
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
    let straight: Vec<_> = outline.iter().map(|&(x, y)| (x, y, 0.0)).collect();
    turned_bulged(&straight, way)
}

/// The same of an outline whose sides bulge.
fn turned_bulged(outline: &[(f64, f64, f64)], way: Revolution<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let verts = outline
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x * 1e-3, y * 1e-3), bulge))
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
        assert_eq!(kinds(&made), [WALL]);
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
            assert_eq!(kinds(&made), [FRAME]);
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
        assert_eq!(kinds(&made), [FRAME, (RimOutline::Hollow, RimPlace::Hole)]);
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
        assert_eq!(kinds(&made), [WALL, (RimOutline::Opened, RimPlace::Hole)]);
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

/// `body` at exactly the thickness where two walls touch at `at`, and whether
/// the refusal advises a thicker one.
fn touches(what: &str, body: &AtRestBody<f64>, at: FaceKey, t: f64, or_thicker: bool) {
    let touch = refused(what, body, at, t);
    assert!(
        matches!(touch, ShellError::OpeningTouched { thicker, .. } if thicker == or_thicker),
        "{what}: {touch}"
    );
    let said = touch.to_string();
    assert_eq!(said.contains("thinner or thicker"), or_thicker, "{said}");
}

/// Why `body` does not open at `at`.
fn refused(what: &str, body: &AtRestBody<f64>, at: FaceKey, t: f64) -> ShellError<f64> {
    match open(body, &[at], t) {
        Err(refused) => refused,
        Ok(_) => panic!("{what} at {t} mm: it opens"),
    }
}

/// An L with a bore through its foot, `x` along it, the bore's seams turned
/// by `turn`; and the foot's inner side.
fn bored_ell(x: f64, turn: f64) -> (AtRestBody<f64>, FaceKey) {
    let drill = rod((0., 0.), 5., (-5., 20.));
    // The drill along y, at `x` and half way up.
    let lay = RigidMotion::rotation(UnitVec3::exact_z(), turn.to_radians()).expect("a turn");
    let stand = RigidMotion::rotation(UnitVec3::exact_x(), -PI / 2.).expect("a quarter turn");
    let go = RigidMotion::translation(Vec3::new(x * 1e-3, 0., 10e-3)).expect("a move");
    let moved = [lay, stand, go]
        .iter()
        .fold(Body::clone(&drill), |drill, by| {
            topo::transform_rigid(&drill, by).expect("the drill moves")
        });
    let drill = finished("the drill", moved, Tol::witness());
    let body = less(&bar(&ELL, (0., 20.)), &drill);
    let side = face(&body, [38., 15., 10.], [0., 1., 0.]);
    (body, side)
}

/// A bore nearer to the rising wall than the wall is thick: the wall round
/// the bore ends partly in the opened side and partly in the rising wall's
/// end, wherever the bore's seams stand.
#[test]
fn an_l_opens_beside_a_bore_near_its_wall() {
    for turn in [0., 45., 90.] {
        let bores: [(f64, f64); 6] = [
            (20.4, 1.),
            (20.4, 2.),
            (21.3, 2.),
            (21.7, 2.),
            (21.02, 1.),
            (20.98, 1.),
        ];
        for (x, t) in bores {
            let (body, side) = bored_ell(x, turn);
            let base = (40. - 2. * t) * (15. - t) + (15. - 2. * t) * (25. - t);
            let hollow = base * (20. - 2. * t) - PI * (5. + t).powi(2) * (15. - t);
            let want = 975. * 20. - PI * 25. * 15. - hollow;
            let made = opens(&format!("{x}, turned {turn}"), &body, &[side], t, want);
            let crossings = made.naming.rims[0].crossings.len();
            let through = 5. + t > x - 15.;
            assert_eq!(crossings, if through { 4 } else { 2 }, "{x} at {t}");
            // The bore's wall, the frame, and the end of the wall that rises.
            assert_eq!(parts(&made), (2, 1), "{x} at {t}");
        }
        let (body, side) = bored_ell(21., turn);
        touches(
            "a bore just as far as the wall is thick",
            &body,
            side,
            1.,
            true,
        );
    }
}

/// A boss nearer to the plate's edge than the wall is thick: its wall and the
/// plate's run into each other, so it does not float.
#[test]
fn a_plate_opens_round_a_boss_near_its_edge() {
    let built = |d: f64| {
        let body = with(
            &block((0., 40.), (0., 40.), (0., 10.)),
            &rod((5. + d, 20.), 5., (5., 25.)),
        );
        let top = face(&body, [38., 38., 10.], [0., 0., 1.]);
        (body, top)
    };
    for (d, t) in [(0.4f64, 2.0f64), (1.98, 2.), (0.4, 1.), (0.98, 1.)] {
        let (body, top) = built(d);
        let hollow = (40. - 2. * t).powi(2) * (10. - t) + PI * (5. - t).powi(2) * (15. - t);
        let want = 16_000. + PI * 25. * 15. - hollow;
        let made = opens(&format!("a boss {d} in"), &body, &[top], t, want);
        assert_eq!(parts(&made), (1, 1), "{d} at {t}");
        assert_eq!(made.naming.rims[0].crossings.len(), 2, "{d} at {t}");
    }
    let (body, top) = built(1.);
    touches(
        "a boss just as far as the wall is thick",
        &body,
        top,
        1.,
        true,
    );
    let (body, top) = built(1.02);
    let floats = refused("a boss clear of the edge", &body, top, 1.);
    assert!(floats.to_string().contains("into 2 pieces"), "{floats}");
}

/// Two bosses near opposite edges: the frame's inner boundary is made of three
/// outlines, the hollow's and both bosses'.
#[test]
fn a_plate_opens_round_two_bosses_near_its_edges() {
    let plate = block((0., 40.), (0., 40.), (0., 10.));
    let body = [5.4, 34.6]
        .iter()
        .fold(plate, |body, &x| with(&body, &rod((x, 20.), 5., (5., 25.))));
    let top = face(&body, [38., 38., 10.], [0., 0., 1.]);
    for t in WALLS {
        let boss = PI * (5. - t).powi(2) * (15. - t);
        let hollow = (40. - 2. * t).powi(2) * (10. - t) + 2. * boss;
        let want = 16_000. + 2. * PI * 25. * 15. - hollow;
        let made = opens("two bosses", &body, &[top], t, want);
        assert_eq!(parts(&made), (1, 2), "at {t}");
        assert_eq!(made.naming.rims[0].crossings.len(), 4, "at {t}");
    }
}

/// A pocket's floor round a pillar that an arm ties to the pocket's wall: the
/// pillar's end stands inside the pocket's wall's, so its hole lies in two
/// outer boundaries, and is in the nearer. With a bore through the floor as
/// well, the floor has two holes, and neither part is at its one hole.
#[test]
fn a_pocket_opens_round_a_pillar() {
    let pocket = less(
        &block((0., 60.), (0., 40.), (0., 30.)),
        &block((10., 50.), (5., 35.), (10., 40.)),
    );
    let pillar = with(&pocket, &block((25., 35.), (15., 25.), (5., 25.)));
    let body = with(&pillar, &block((30., 55.), (15., 25.), (20., 25.)));
    let floor = face(&body, [12., 7., 10.], [0., 0., 1.]);
    for t in WALLS {
        let round = (60. - 2. * t) * (40. - 2. * t) * (30. - 2. * t)
            - (40. + 2. * t) * (30. + 2. * t) * (20. - t);
        let pillar = (10. - 2. * t).powi(2) * (15. - t);
        let arm = (15. + 2. * t) * (10. - 2. * t) * (5. - 2. * t);
        let whole = 72_000. - 24_000. + 1500. + 750.;
        let want = whole - round - pillar - arm;
        let made = opens("a pillar", &body, &[floor], t, want);
        assert_eq!(kinds(&made), [WALL, (RimOutline::Hollow, RimPlace::Hole)]);
        let bored = less(&body, &rod((18., 14.), 3., (-5., 15.)));
        let floor = face(&bored, [12., 7., 10.], [0., 0., 1.]);
        let want = want - PI * 90. + PI * (3. + t).powi(2) * (10. - t);
        let made = opens("a pillar and a bore", &bored, &[floor], t, want);
        let found = kinds(&made);
        assert_eq!((found.len(), found[0]), (3, WALL), "at {t}: {found:?}");
        for of in [RimOutline::Opened, RimOutline::Hollow] {
            let part = (of, RimPlace::Between);
            assert!(found.contains(&part), "at {t}: {found:?}");
        }
    }
}

/// The arm's foot nearer to the plate's edge than the wall is thick, so the
/// opened face's hole crosses the hollow's outer boundary.
#[test]
fn a_plate_opens_round_an_arms_foot_near_its_edge() {
    let built = |d: f64| {
        let arm = [
            ((40., 50.), (5., 30.)),
            ((40., 80.), (20., 30.)),
            ((70., 80.), (2., 30.)),
            ((55., 80.), (2., 8.)),
        ];
        let body = arm
            .iter()
            .fold(plate(), |body, &(x, z)| with(&body, &block(x, (d, 30.), z)));
        let top = face(&body, [5., 5., 10.], [0., 0., 1.]);
        (body, top)
    };
    for (d, t) in [
        (1.5, 2.),
        (1., 2.),
        (0.5, 1.),
        (0.5, 2.),
        (0.98, 1.),
        (1.02, 1.),
    ] {
        let (body, top) = built(d);
        let within = 10. - 2. * t;
        let arm = within * (10. + t)
            + (40. - 2. * t) * within
            + within * 18.
            + (10. + 2. * t) * (6. - 2. * t);
        let hollow = (60. - 2. * t) * (40. - 2. * t) * (10. - t) + arm * (30. - d - 2. * t);
        let whole = 24_000. + 740. * (30. - d);
        let made = opens(&format!("an arm {d} in"), &body, &[top], t, whole - hollow);
        assert_eq!(parts(&made), (1, 1), "{d} at {t}");
        assert_eq!(
            made.naming.rims[0].crossings.len(),
            if d < t { 2 } else { 0 }
        );
    }
    let (body, top) = built(1.);
    touches(
        "an arm just as far as the wall is thick",
        &body,
        top,
        1.,
        true,
    );
}

/// A tower beside a square hole through the plate, a wall of each in line: the
/// hole's own outline runs round the tower's foot, and crosses the outline
/// of the wall round the hole.
#[test]
fn a_plate_opens_beside_a_tower_at_its_hole() {
    let (wide, deep) = ((0., 60.), (0., 40.));
    let plate = less(
        &block(wide, deep, (0., 10.)),
        &block((20., 40.), (10., 30.), (-5., 40.)),
    );
    let body = with(&plate, &block((12., 20.), (15., 25.), (5., 30.)));
    let top = face(&body, [3., 3., 10.], [0., 0., 1.]);
    for t in WALLS {
        let round_the_hole = (20. + 2. * t).powi(2);
        let low = ((60. - 2. * t) * (40. - 2. * t) - round_the_hole) * (10. - t);
        let tower = (8. - 2. * t) * (10. - 2. * t) * (20. - t);
        let want = (60. * 40. - 400.) * 10. + 8. * 10. * 20. - low - tower;
        let made = opens("a tower at a hole", &body, &[top], t, want);
        let found = kinds(&made);
        assert_eq!(found.len(), 3, "at {t}: {found:?}");
        assert_eq!(found[0], FRAME, "at {t}");
        for of in [RimOutline::Opened, RimOutline::Hollow] {
            let part = (of, RimPlace::Hole);
            assert!(found.contains(&part), "at {t}: {found:?}");
        }
    }
}

/// A counterbore whose bore is off its centre, so that the bore's wall runs
/// under the wide one's.
#[test]
fn an_uneven_counterbore_opens_at_its_shoulder() {
    let whole = block((0., 60.), (0., 40.), (0., 30.));
    for off in [5.7, 6.5] {
        let bored = less(&whole, &rod((30. + off, 20.), 3., (-5., 35.)));
        let body = less(&bored, &rod((30., 20.), 10., (20., 40.)));
        let shoulder = face(&body, [25., 20., 20.], [0., 0., 1.]);
        for t in WALLS {
            let hollow = (60. - 2. * t) * (40. - 2. * t) * (30. - 2. * t)
                - PI * (10. + t).powi(2) * (10. - t)
                - PI * (3. + t).powi(2) * (20. - t);
            let want = 72_000. - PI * 9. * 20. - PI * 100. * 10. - hollow;
            let made = opens(&format!("{off} off"), &body, &[shoulder], t, want);
            let through = off + 3. + t > 10.;
            assert_eq!(parts(&made), (1, 1), "{off} off, at {t}");
            assert_eq!(
                made.naming.rims[0].crossings.len(),
                if through { 2 } else { 0 }
            );
        }
    }
}

/// A foot that is longer than the leg by less than its walls are thick: the
/// end wall fills the opening.
#[test]
fn a_foot_no_longer_than_the_wall_is_thick_is_filled() {
    let built = |past: f64| {
        let foot = 15. + past;
        let outline = [
            (0., 0.),
            (foot, 0.),
            (foot, 15.),
            (15., 15.),
            (15., 40.),
            (0., 40.),
        ];
        let body = bar(&outline, (0., 20.));
        let side = face(&body, [15. + past / 2., 15., 10.], [0., 1., 0.]);
        (body, side)
    };
    for past in [0.3, 0.8, 0.98] {
        let (body, side) = built(past);
        let filled = refused(&format!("{past} past"), &body, side, 1.);
        assert!(
            matches!(filled, ShellError::OpeningFilled { .. }),
            "{past}: {filled}"
        );
        assert!(
            filled.to_string().contains("use a thinner wall"),
            "{past}: {filled}"
        );
    }
    let (body, side) = built(1.);
    // A thicker wall fills it, so none is advised.
    touches("as far past as the wall is thick", &body, side, 1., false);
    // Past that, it opens by what the wall leaves.
    let (body, side) = built(3.);
    let hollow = 16. * 14. + 13. * 24.;
    let made = opens(
        "3 past",
        &body,
        &[side],
        1.,
        (18. * 15. + 15. * 25.) * 20. - hollow * 18.,
    );
    assert_eq!(parts(&made), (1, 1));
}

/// Half a stepped shaft with a slot by its step. Where the slot's wall runs
/// into the step's, three outlines cross on a cylinder, and which way a loop
/// of their arcs turns there is not read.
#[test]
fn half_a_stepped_shaft_opens_beside_a_slot_by_its_step() {
    let outline = [
        (0., 0.),
        (20., 0.),
        (20., 10.),
        (10., 10.),
        (10., 40.),
        (0., 40.),
    ];
    let shaft = turned(&outline, Revolution::Partial(PI));
    // Under the round wall and above the flat one moved in by `t`, across a
    // slot of half-width `w`.
    let under = |w: f64, t: f64| w * (100. - w * w).sqrt() + 100. * (w / 10.).asin() - 2. * w * t;
    for (off, t) in [
        (1.5, 1.),
        (6., 1.),
        (6., 2.),
        (0.5, 1.),
        (0.5, 2.),
        (1.5, 2.),
    ] {
        let slot = block((-3., 3.), (10. + off, 18. + off), (-30., 30.));
        let body = less(&shaft, &slot);
        let wall = round_wall(&body, 10.);
        if off < t {
            let unread = refused(&format!("a slot {off} off"), &body, wall, t);
            assert!(
                unread.to_string().contains("which outlines bound"),
                "{unread}"
            );
            continue;
        }
        let past = |r: f64| r * r * (t / r).acos() - t * (r * r - t * t).sqrt();
        let hollow =
            past(20. - t) * (10. - 2. * t) + past(10.) * 30. - under(3. + t, t) * (8. + 2. * t);
        let whole = PI / 2. * (400. * 10. + 100. * 30.) - under(3., 0.) * 8.;
        let made = opens(
            &format!("a slot {off} off"),
            &body,
            &[wall],
            t,
            whole - hollow,
        );
        assert_eq!(parts(&made), (2, 1), "{off} at {t}");
    }
}

/// The pocket with a round floor and a slot through that floor by its wall.
/// Where the two walls run into each other the floor's edge crosses the
/// hollow's outline of the slot, and no third outline is there; which way a
/// loop of the two turns on a cylinder is not read either.
#[test]
fn a_round_floored_pocket_opens_beside_a_slot_by_its_wall() {
    let (pocket, _) = round_floored();
    // Under a chord of half-width `w`, down to the floor.
    let deep = |w: f64| w * (400. - w * w).sqrt() + 400. * (w / 20.).asin();
    let t = 1.;
    for off in [1.5, 6., 0.5] {
        let what = format!("a slot {off} off");
        let slot = block((-2., 2.), (10. + off, 14. + off), (-50., 5.));
        let body = less(&pocket, &slot);
        let floor = round_wall(&body, 20.);
        if off < t {
            let unread = refused(&what, &body, floor, t).to_string();
            assert!(unread.contains("which outlines bound"), "{unread}");
            continue;
        }
        let wide = 8. + t;
        let round = (deep(wide) - 2. * wide * t) * (20. + 2. * t);
        // From the floor down to the far wall moved in.
        let slot = |w: f64, t: f64| 2. * w * (40. - t) - deep(w);
        let hollow = (40. - 2. * t).powi(3) - round - slot(2. + t, t) * (4. + 2. * t);
        let want = 64_000. - deep(8.) * 20. - slot(2., 0.) * 4. - hollow;
        let made = opens(&what, &body, &[floor], t, want);
        assert_eq!(kinds(&made), [WALL, (RimOutline::Opened, RimPlace::Hole)]);
    }
}

/// The volume that an outline sweeps, turned all the way round.
fn swept(outline: &[(f64, f64)]) -> f64 {
    let next = outline.iter().cycle().skip(1);
    let slab = |(&(r, y), &(s, z)): (&(f64, f64), &(f64, f64))| {
        PI / 3. * (z - y) * (r * r + r * s + s * s)
    };
    outline.iter().zip(next).map(slab).sum()
}

/// `body` opens at `wall`, which goes all the way round, and the wall ends in
/// a band at each boundary: which region each lies in, and the heights that
/// it is between, from below. The record has them from the seam's start, which
/// is at either end.
fn ends_in_bands(
    what: &str,
    body: &AtRestBody<f64>,
    wall: FaceKey,
    t: f64,
    whole: (f64, usize),
    mut bands: [(RimOutline, Span); 2],
) -> Shelled<f64> {
    let (made, _) = stands(what, body, &[wall], t, whole);
    let what = format!("{what} at {t} mm");
    let rim = &made.naming.rims[0];
    assert_eq!(rim.parts.len(), 2, "{what}");
    assert_eq!(rim.seam_pieces.len(), 2, "{what}: a seam to each");
    assert!(rim.crossings.is_empty(), "{what}: nothing crosses");
    // The side whose shell the wall is on keeps its face where a band lies in
    // its region.
    let (kept, key) = match rim.side {
        topo::RimShell::Outer => (RimOutline::Opened, Some(wall)),
        topo::RimShell::Void => (RimOutline::Hollow, made.naming.inner_of(wall)),
    };
    if bands.iter().any(|(of, _)| *of == kept) {
        let on = rim.parts.iter().find(|part| part.of == kept);
        assert_eq!(on.map(|part| part.face), key, "{what}: the kept face");
    }
    let height = |v| {
        made.body
            .vertex_points()
            .find(|(k, _)| *k == v)
            .unwrap()
            .1
            .y
            * 1e3
    };
    let first = made.body.edge_vertices(rim.seam_pieces[0].piece).unwrap().0;
    if height(first) > (bands[0].1.1 + bands[1].1.0) / 2. {
        bands.reverse();
    }
    for (((part, seam), place), (of, (low, high))) in (rim.parts.iter())
        .zip(&rim.seam_pieces)
        .zip([RimPlace::Round, RimPlace::Hole])
        .zip(bands)
    {
        assert_eq!((part.of, part.place), (of, place), "{what}");
        assert_eq!(
            seam.of, of,
            "{what}: a band is cut from its own region's seam"
        );
        assert!(
            boundary(&made.body, part.face).contains(&seam.piece),
            "{what}"
        );
        let ends = made.body.edge_vertices(seam.piece).unwrap();
        let (a, b) = (height(ends.0), height(ends.1));
        assert!(
            (a.min(b) - low).abs() < 1e-9 && (a.max(b) - high).abs() < 1e-9,
            "{what}: a band from {a} to {b}, not {low} to {high}"
        );
    }
    made
}

const FLANGED: [(f64, f64); 6] = [
    (4., 0.),
    (20., 0.),
    (20., 10.),
    (10., 10.),
    (10., 40.),
    (4., 40.),
];

/// A tube with a flange, at its narrow wall: the hollow goes on past the wall
/// under the flange, whose end faces into it, and at the plain end the wall
/// ends in the opened face.
#[test]
fn a_flanged_tube_opens_at_its_narrow_wall() {
    use RimOutline::{Hollow, Opened};
    let body = turned(&FLANGED, Revolution::Full);
    // The other way up, so that the flange is at the seam's other end.
    let over = [
        (4., 0.),
        (10., 0.),
        (10., 30.),
        (20., 30.),
        (20., 40.),
        (4., 40.),
    ];
    let turned_over = turned(&over, Revolution::Full);
    for t in WALLS {
        let hollow = [
            (4. + t, t),
            (20. - t, t),
            (20. - t, 10. - t),
            (10., 10. - t),
            (10., 40. - t),
            (4. + t, 40. - t),
        ];
        let want = swept(&FLANGED) - swept(&hollow);
        let low = [(Hollow, (10. - t, 10.)), (Opened, (40. - t, 40.))];
        let high = [(Opened, (0., t)), (Hollow, (30., 30. + t))];
        for (what, body, bands) in [
            ("a flange below", &body, low),
            ("a flange above", &turned_over, high),
        ] {
            let wall = round_wall(body, 10.);
            let made = ends_in_bands(what, body, wall, t, (want, 1), bands);
            // A circle at each corner of the outline and of the hollow's, a
            // seam to each round wall left, and one to each band.
            let counts = (
                made.body.vertices().count(),
                made.body.edges().count(),
                made.body.faces().count(),
            );
            assert_eq!(counts, (12, 18, 12), "{what} at {t} mm");
            assert!(made.naming.edge_joins.is_empty(), "{what} at {t} mm");
        }
    }
}

/// A flange at each end: both ends of the wall are the hollow's, and nothing
/// of the opened face is left.
#[test]
fn a_bobbin_opens_at_its_narrow_wall() {
    let bobbin = [
        (4., 0.),
        (20., 0.),
        (20., 10.),
        (10., 10.),
        (10., 40.),
        (20., 40.),
        (20., 50.),
        (4., 50.),
    ];
    let body = turned(&bobbin, Revolution::Full);
    let wall = round_wall(&body, 10.);
    for t in WALLS {
        let hollow = [
            (4. + t, t),
            (20. - t, t),
            (20. - t, 10. - t),
            (10., 10. - t),
            (10., 40. + t),
            (20. - t, 40. + t),
            (20. - t, 50. - t),
            (4. + t, 50. - t),
        ];
        let want = swept(&bobbin) - swept(&hollow);
        let ends = [(10. - t, 10.), (40., 40. + t)].map(|span| (RimOutline::Hollow, span));
        let made = ends_in_bands("a bobbin", &body, wall, t, (want, 1), ends);
        assert!(
            made.body.get_face(wall).is_none(),
            "the opened face is gone"
        );
    }
}

/// A neck in a cone and one in a ball, each above a flange: the hollow goes on
/// along the cone, and round the ball.
#[test]
fn a_flanged_neck_that_is_no_cylinder_opens() {
    use RimOutline::{Hollow, Opened};
    let kind = |body: &AtRestBody<f64>, on: fn(&geom::Surface<f64>) -> bool| {
        let found = body.faces().map(|(face, _)| face);
        let found: Vec<_> = found
            .filter(|&face| on(body.face_surface(face).unwrap()))
            .collect();
        let [only] = found[..] else {
            panic!("{} faces of the kind", found.len())
        };
        only
    };
    let neck = |y: f64| 13. - y / 10.;
    let outline = [
        (4., 0.),
        (20., 0.),
        (20., 10.),
        (neck(10.), 10.),
        (neck(40.), 40.),
        (4., 40.),
    ];
    let cone = turned(&outline, Revolution::Full);
    let on_cone = kind(&cone, |s| matches!(s, geom::Surface::Cone { .. }));
    // The ball of radius 25 about 25 up the axis, from 10 to 40.
    let bulge = (0.6f64.asin() / 2.).tan();
    let belly = [
        (4., 0., 0.),
        (30., 0., 0.),
        (30., 10., 0.),
        (20., 10., bulge),
        (20., 40., 0.),
        (4., 40., 0.),
    ];
    let ball = turned_bulged(&belly, Revolution::Full);
    let on_ball = kind(&ball, |s| matches!(s, geom::Surface::Sphere { .. }));
    let zone = |low: f64, high: f64| {
        let below = |y: f64| 625. * (y - 25.) - (y - 25.).powi(3) / 3.;
        PI * (below(high) - below(low))
    };
    let ring = |inner: f64, outer: f64, high: f64| PI * (outer * outer - inner * inner) * high;
    for t in WALLS {
        let bands = [(Hollow, (10. - t, 10.)), (Opened, (40. - t, 40.))];
        let hollow = [
            (4. + t, t),
            (20. - t, t),
            (20. - t, 10. - t),
            (neck(10. - t), 10. - t),
            (neck(40. - t), 40. - t),
            (4. + t, 40. - t),
        ];
        let want = swept(&outline) - swept(&hollow);
        ends_in_bands("a cone's neck", &cone, on_cone, t, (want, 1), bands);
        let whole = ring(4., 30., 10.) + zone(10., 40.) - ring(0., 4., 30.);
        let hollow =
            ring(4. + t, 30. - t, 10. - 2. * t) + zone(10. - t, 40. - t) - ring(0., 4. + t, 30.);
        ends_in_bands("a ball's", &ball, on_ball, t, (whole - hollow, 1), bands);
    }
}

/// A bore with a lip at its end, from inside: the hollow goes on into the lip.
#[test]
fn a_lipped_bore_opens_at_its_wall() {
    use RimOutline::{Hollow, Opened};
    let outline = [
        (8., 0.),
        (20., 0.),
        (20., 40.),
        (4., 40.),
        (4., 30.),
        (8., 30.),
    ];
    let body = turned(&outline, Revolution::Full);
    let wall = round_wall(&body, 8.);
    for t in WALLS {
        let hollow = [
            (8., t),
            (20. - t, t),
            (20. - t, 40. - t),
            (4. + t, 40. - t),
            (4. + t, 30. + t),
            (8., 30. + t),
        ];
        let want = swept(&outline) - swept(&hollow);
        let bands = [(Opened, (0., t)), (Hollow, (30., 30. + t))];
        ends_in_bands("a lipped bore", &body, wall, t, (want, 1), bands);
    }
}

/// A void of the flanged tube's shape: the wall is round the void, and it is
/// the opened face that goes on past the flange's wall.
#[test]
fn a_flanged_void_opens_at_its_narrow_wall() {
    use RimOutline::{Hollow, Opened};
    let block = [(0., -20.), (40., -20.), (40., 60.), (0., 60.)];
    let body = less(
        &turned(&block, Revolution::Full),
        &turned(&FLANGED, Revolution::Full),
    );
    let wall = round_wall(&body, 10.);
    for t in WALLS {
        let inset = [
            (0., -20. + t),
            (40. - t, -20. + t),
            (40. - t, 60. - t),
            (0., 60. - t),
        ];
        let round = [
            (4. - t, -t),
            (20. + t, -t),
            (20. + t, 10. + t),
            (10., 10. + t),
            (10., 40. + t),
            (4. - t, 40. + t),
        ];
        let want = swept(&block) - swept(&inset) + swept(&round) - swept(&FLANGED);
        let bands = [(Opened, (10., 10. + t)), (Hollow, (40., 40. + t))];
        ends_in_bands("a flanged void", &body, wall, t, (want, 3), bands);
    }
}

/// A ring of a void in the flange. The wall round it and the flange's own have
/// room between them at 0.5 mm. At 1 mm the one's round wall is outside the
/// other's, while every flat wall has room still, and no two of them are near
/// with air between: the hollow crosses itself, and is asked.
#[test]
fn a_ring_in_the_flange_too_near_its_edge_crosses_the_hollow() {
    let ring = |r0: f64, r1: f64, y0: f64, y1: f64| [(r0, y0), (r1, y0), (r1, y1), (r0, y1)];
    let void = ring(12., 18.5, 3.8, 6.2);
    let body = less(
        &turned(&FLANGED, Revolution::Full),
        &turned(&void, Revolution::Full),
    );
    let wall = round_wall(&body, 10.);
    let hollow = [
        (4.5, 0.5),
        (19.5, 0.5),
        (19.5, 9.5),
        (10., 9.5),
        (10., 39.5),
        (4.5, 39.5),
    ];
    let round = ring(11.5, 19., 3.3, 6.7);
    let want = swept(&FLANGED) - swept(&hollow) + swept(&round) - swept(&void);
    stands("a ring in the flange", &body, &[wall], 0.5, (want, 3));
    let crossed = refused("a ring in the flange", &body, wall, 1.);
    assert!(
        matches!(crossed, ShellError::CavityCrosses { .. }),
        "{crossed}"
    );
}

/// A narrow wall no longer than the wall is thick: the hollow under the flange
/// comes up level with its foot, or stops short of it.
#[test]
fn a_flanged_tubes_short_wall_is_filled() {
    let short = |y: f64| {
        let mut outline = FLANGED;
        outline[4].1 = y;
        outline[5].1 = y;
        turned(&outline, Revolution::Full)
    };
    let body = short(11.5);
    let wall = round_wall(&body, 10.);
    touches("a short wall", &body, wall, 1.5, false);
    let filled = refused("a short wall", &body, wall, 2.);
    assert!(
        matches!(filled, ShellError::OpeningFilled { .. }),
        "{filled}"
    );
    let hollow = [
        (5., 1.),
        (19., 1.),
        (19., 9.),
        (10., 9.),
        (10., 10.5),
        (5., 10.5),
    ];
    let mut whole = FLANGED;
    whole[4].1 = 11.5;
    whole[5].1 = 11.5;
    let want = swept(&whole) - swept(&hollow);
    let bands = [
        (RimOutline::Hollow, (9., 10.)),
        (RimOutline::Opened, (10.5, 11.5)),
    ];
    ends_in_bands("a short wall", &body, wall, 1., (want, 1), bands);
}

/// A dome and a cone's tip on a wider disc, and a void of each shape. The wall
/// goes round a pole, so it ends in one band: the hollow goes on past the
/// dome's foot into the disc, and round the void it is the opened face that
/// goes on past the wall's.
#[test]
fn a_dome_on_a_wider_disc_opens() {
    let quarter = (PI / 8.).tan();
    // What each sweeps from `y` over its foot, up to its pole.
    let round = |y: f64| PI * (100. * (10. - y) - (1000. - y.powi(3)) / 3.);
    let tip = |y: f64| PI * (10. - y).powi(3) / 3.;
    let disc = |r: f64, high: f64| PI * r * r * high;
    let block = [(0., -20.), (40., -20.), (40., 30.), (0., 30.)];
    for (what, bulge, above) in [
        ("a dome", quarter, &round as &dyn Fn(f64) -> f64),
        ("a tip", 0., &tip),
    ] {
        let outline = [
            (0., 0., 0.),
            (20., 0., 0.),
            (20., 5., 0.),
            (10., 5., bulge),
            (0., 15., 0.),
        ];
        let body = turned_bulged(&outline, Revolution::Full);
        let void = less(&turned(&block, Revolution::Full), &body);
        let whole = disc(20., 5.) + above(0.);
        for t in WALLS {
            let opened = |body: &AtRestBody<f64>, (want, shells): (f64, usize), of, wall: Span| {
                let found = body.faces().map(|(face, _)| face).find(|&face| {
                    let on = body.face_surface(face).unwrap();
                    matches!(
                        on,
                        geom::Surface::Sphere { .. } | geom::Surface::Cone { .. }
                    )
                });
                let face = found.expect("the face at the pole");
                let (made, _) = stands(what, body, &[face], t, (want, shells));
                let rim = &made.naming.rims[0];
                let kinds: Vec<_> = rim.parts.iter().map(|part| (part.of, part.place)).collect();
                assert_eq!(kinds, [(of, RimPlace::Round)], "{what} at {t} mm");
                assert!(rim.seam_pieces.is_empty(), "{what} at {t} mm");
                let ends = boundary(&made.body, rim.parts[0].face);
                let height = |v| {
                    made.body
                        .vertex_points()
                        .find(|(k, _)| *k == v)
                        .unwrap()
                        .1
                        .y
                };
                let at = ends.iter().flat_map(|&edge| {
                    let (a, b) = made.body.edge_vertices(edge).unwrap();
                    [height(a) * 1e3, height(b) * 1e3]
                });
                let (low, high) = at.fold((f64::MAX, f64::MIN), |(l, h), y| (l.min(y), h.max(y)));
                assert!(
                    (low - wall.0).abs() < 1e-9 && (high - wall.1).abs() < 1e-9,
                    "{what} at {t} mm: a band from {low} to {high}"
                );
            };
            let hollow = disc(20. - t, 5. - 2. * t) + above(-t);
            opened(&body, (whole - hollow, 1), RimOutline::Hollow, (5. - t, 5.));
            let outer = disc(40., 50.) - disc(40. - t, 50. - 2. * t);
            let round = disc(20. + t, 5. + 2. * t) + above(t);
            opened(
                &void,
                (outer + round - whole, 3),
                RimOutline::Opened,
                (5., 5. + t),
            );
        }
    }
}

/// Two openings that share an edge: no wall ends at it, and the refusal says
/// so, and nothing of a wall's thickness.
#[test]
fn two_openings_that_share_an_edge_refuse_by_that() {
    let body = block((0., 40.), (0., 40.), (0., 20.));
    let (top, side) = (
        face(&body, [20., 20., 20.], [0., 0., 1.]),
        face(&body, [40., 20., 10.], [1., 0., 0.]),
    );
    match open(&body, &[top, side], 1.) {
        Err(e) => {
            let e = e.to_string();
            assert!(e.contains("shares an edge with another open face"), "{e}");
        }
        Ok(_) => panic!("it opens"),
    }
}

/// An L whose top is stored as a spline, opened at an inner side: one of the
/// hollow's edges there is on the spline's own carrier.
#[test]
fn an_l_under_a_spline_top_opens_at_its_inner_side() {
    let tol = Tol::witness();
    let ell = {
        let (foot, leg) = (2., 2.);
        [
            (0., 0.),
            (foot, 0.),
            (foot, 0.75),
            (0.75, 0.75),
            (0.75, leg),
            (0., leg),
        ]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec()
    };
    let flat = sweep::test_support::prism(ell, 1.0, tol);
    let top = crate::common::approx::top_face(&flat);
    let patch = geom::Surface::Nurbs(std::sync::Arc::new(crate::common::approx::planar_patch(
        1.0,
    )));
    let capped =
        crate::common::approx::with_spline_cap(flat, top, crate::common::approx::plain(patch));
    let body = finished("the L", capped, tol);
    let side = face(&body, [1500., 750., 500.], [0., 1., 0.]);
    for t in [50., 100.] {
        let hollow = (2000. - 2. * t) * (750. - t) + (750. - 2. * t) * (1250. - t);
        let want = 2_437_500. * 1000. - hollow * (1000. - 2. * t);
        let made = opens("the L", &body, &[side], t, want);
        assert_eq!(parts(&made), (1, 1));
        assert_eq!(made.naming.rims[0].crossings.len(), 2);
    }
}

/// **An opening whose outline the inset parts otherwise**, a seam having slid
/// past a corner of it: two arcs of the hollow's outline are one, or one is
/// two ([`slid_seam`]). A wall rises beside each, and its end meets the arc.
/// The rim says of each edge what the cavity's rows say, whether or not a
/// crossing has cut it, and of each crossing's edge the same.
#[test]
fn an_end_opens_where_a_seam_slides_past_its_corner() {
    use sweep::test_support::slid_seam::{Across, slid_end, slid_seam};
    use topo::{EdgeOrigin, VertexOrigin};
    let (tol, t) = (Tol::witness(), 10.);
    for across in [Across::Groove, Across::Bar] {
        let what = format!("{across:?}");
        let body = slid_seam(across, 0., tol);
        let volume = |body: &AtRestBody<f64>| {
            let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol));
            read.unwrap().enclosure.volume * 1e9
        };
        let end = slid_end(&body);
        let want = volume(&body) - volume(&slid_seam(across, t * 1e-3, tol));
        let made = opens(&what, &body, &[end], t, want);
        assert_eq!(parts(&made), (1, 1), "{what}");
        let naming = &made.naming;
        let said = topo::test_support::SaidOrigins::of_shell(naming);
        let stand = topo::test_support::origins_stand(&body, &made.body, &said, 5e-3 * t, tol);
        assert_eq!(stand, Ok(()), "{what}");

        let rim = &naming.rims[0];
        let own = boundary(&body, end);
        // Every edge of the end's that has a twin is said by some row.
        let arcs: Vec<EdgeKey> = own
            .iter()
            .copied()
            .filter(|&edge| {
                let curve = body.edge(edge).unwrap().certified().unwrap();
                matches!(curve.carrier(), geom::Curve3::Circle { .. })
            })
            .collect();
        let slid = |origin: &EdgeOrigin| match (across, origin) {
            (Across::Groove, EdgeOrigin::Whole(of)) => {
                of.len() == 2 && of.iter().all(|edge| arcs.contains(edge))
            }
            (Across::Bar, EdgeOrigin::PartOf(of)) => of[..] == arcs[..],
            _ => false,
        };
        for part in &rim.parts {
            assert_eq!(part.place, RimPlace::Round, "{what}: {:?}", part.of);
            for (edge, origin) in &part.hollow_edges {
                let mut rows = naming.inner_edges.iter().chain(&rim.cut_twins);
                let row = rows.any(|row| row.0 == *edge && row.1 == *origin);
                assert!(
                    row,
                    "{what}: {edge:?} ← {origin:?} is no row of the cavity's"
                );
                let on_end = origin.edges().iter().all(|edge| own.contains(edge));
                assert!(on_end, "{what}: {origin:?} is off the end's outline");
            }
            let has = part.hollow_edges.iter().any(|(_, origin)| slid(origin));
            assert!(has, "{what}: {:?} is on the arc that slid", part.of);
        }
        let new = rim.parts.iter().flat_map(|part| &part.hollow_vertices);
        let new =
            new.filter(|(_, at)| matches!(at, VertexOrigin::Crossing { face, .. } if *face == end));
        let corners = usize::from(across == Across::Bar);
        assert_eq!(
            new.count(),
            corners,
            "{what}: the seam's corners on the rim"
        );
        assert_eq!(rim.crossings.len(), 2, "{what}");
        assert!(
            rim.crossings.iter().any(|at| slid(&at.hollow)),
            "{what}: {:?}",
            rim.crossings
        );
    }
}

/// The edges that bound `face`.
fn boundary(body: &AtRestBody<f64>, face: FaceKey) -> Vec<EdgeKey> {
    let bounds = body.edges().filter(|(_, edge)| {
        let halves = [edge.he_plus, edge.he_minus];
        halves
            .iter()
            .any(|&he| body.face_of_half_edge(he) == Some(face))
    });
    bounds.map(|(edge, _)| edge).collect()
}
