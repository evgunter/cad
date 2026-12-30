//! Rows on a pass that describes edges ([`crate::wedge_reach::Describing`],
//! through [`describe_edges`]): what it walks, what it logs, and that what
//! it holds is the body as it stands.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Recorded, detached};
use geom_core::{Band, Point3, Tol};

use crate::Body;
use crate::cover::holds_asked::{self, Asked};
use crate::describe::describe_edges;
use crate::entity::{EdgeKey, FaceKey};
use crate::test_support_fixtures::prism;
use crate::wedge_reach::{Describing, FacePoints, POINTS_WALKED};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A prism over a regular `n`-gon.
fn ngon(n: u32) -> Body<f64> {
    let corner = |k| {
        let (s, c) = (core::f64::consts::TAU * f64::from(k) / f64::from(n)).sin_cos();
        (c, s)
    };
    let profile: Vec<_> = (0..n).map(corner).collect();
    prism::<f64>(&profile, 1.0, Tol::witness()).body
}

/// A box whose front wall is three faces of one plane: the middle one
/// meets its neighbours along two smooth edges.
fn split_wall() -> Body<f64> {
    let front = (0..4).map(|x| (f64::from(x), 0.0));
    let profile: Vec<_> = front.chain([(3.0, 1.0), (0.0, 1.0)]).collect();
    prism::<f64>(&profile, 1.0, Tol::witness()).body
}

fn edges(body: &Body<f64>) -> Vec<EdgeKey> {
    body.edges().map(|(e, _)| e).collect()
}

fn describe(body: &mut Body<f64>, edges: &[EdgeKey]) {
    describe_edges(body, edges.iter().copied(), &[], band(), Tol::witness()).unwrap();
}

/// **A pass walks each face's boundary once**: describing every edge
/// of a prism over an `n`-gon visits its two caps' `n` vertices and
/// its `n` walls' four, once each. Walked for each edge, the caps
/// alone are `4n²`.
#[test]
fn a_pass_walks_each_boundary_once() {
    for n in [12, 24] {
        let mut body = ngon(n);
        let edges = edges(&body);
        let before = POINTS_WALKED.get();
        describe(&mut body, &edges);
        let walked = POINTS_WALKED.get() - before;
        assert_eq!(walked, 6 * n as usize, "a prism over {n} corners");
    }
}

/// **A split walks its edge's two faces once**: a tangent edge's two
/// children are each asked the must-carry rule and certified, all four
/// over one walk.
#[test]
fn a_split_tangent_edge_walks_its_faces_once() {
    let mut body = crate::tier3_tests::cusp_prism(Tol::witness()).body;
    let tangent = body
        .edge_views()
        .find(|e| {
            let described = e.certified().map(geom_brep::EdgeCurve::description);
            matches!(
                described,
                Some(geom_brep::EdgeDescription::TangentIntersection { .. })
            )
        })
        .unwrap()
        .key();
    let points = FacePoints::of(&body);
    let faces = crate::edge_faces(&body, tangent);
    let due: usize = faces.iter().map(|&f| points.points(f).len()).sum();
    let (t0, t1) = body.proven_edge(tangent).certified().unwrap().params();
    let before = POINTS_WALKED.get();
    body.split_edge(tangent, 0.5 * (t0 + t1), Tol::witness())
        .unwrap();
    assert_eq!(POINTS_WALKED.get() - before, due);
}

/// **What a pass logs does not say that its edges share their walks**:
/// describing every edge in one pass and in a pass for each logs the
/// same decisions in the same order, and leaves the same curves. Two
/// edges of the split wall's middle face each read its cover, so a
/// cover held for the pass would be asked of its points once. The cusp's tangent
/// edge is restated as its walls' tangency.
#[test]
fn a_pass_logs_what_a_pass_for_each_edge_logs() {
    let cusp = crate::tier3_tests::cusp_prism(Tol::witness()).body;
    for (name, body, covered) in [("split wall", split_wall(), true), ("cusp", cusp, false)] {
        let edges = edges(&body);
        let logged = |work: &dyn Fn(&mut Body<f64>)| -> ((Recorded, String), Asked) {
            let mut body = body.clone();
            let (((), log), asked) = holds_asked::during(|| detached(|| work(&mut body)));
            let curves: Vec<_> = edges
                .iter()
                .map(|&e| body.proven_edge(e).certified().cloned())
                .collect();
            ((log.recorded().clone(), format!("{curves:?}")), asked)
        };
        let (together, covers) = logged(&|body| describe(body, &edges));
        let (apart, covers_apart) = logged(&|body| {
            for &edge in &edges {
                describe(body, &[edge]);
            }
        });
        assert_eq!(
            covers_apart.held > 0,
            covered,
            "{name}: whether an edge reads a cover"
        );
        let tangent = apart.1.contains("TangentIntersection");
        assert_eq!(tangent, !covered, "{name}: whether an edge is tangent");
        assert_eq!(covers, covers_apart, "{name}: covers");
        assert!(together == apart, "{name}: the logs or the curves differ");
    }
}

/// **An undecided edge is described only where its faces run on**: a wall
/// of a box laid back a hair off its neighbour's plane, over the far side
/// of the edge between them, is stated as the line's row in both; laid over
/// the neighbour itself, a blade, it is refused.
#[test]
fn an_undecided_edge_is_a_row_only_where_its_faces_run_on() {
    let tol = Tol::witness();
    let lean = 3.0 * band().zero();
    for (over, described) in [(-1.0, true), (1.0, false)] {
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let made = prism::<f64>(&square, 1.0, tol);
        let mut body = made.body;
        let walls = [made.side_faces[0], made.side_faces[1]];
        let edge = edges(&body)
            .into_iter()
            .find(|&e| {
                walls
                    .iter()
                    .all(|f| crate::edge_faces(&body, e).contains(f))
            })
            .unwrap();
        let normal = geom_core::Vec3::new(lean.sin(), over * lean.cos(), 0.0);
        let laid = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(1.0, 0.0, 0.0),
                normal,
                geom_core::Vec3::unit_z(),
            ),
        };
        let key = body.get_face(walls[1]).unwrap().surface;
        assert!(body.describe_slot_for_tests(key, laid));
        let got = describe_edges(&mut body, [edge], &[], band(), tol);
        assert_eq!(got.is_ok(), described, "laid {over}: {got:?}");
        let stored = body.proven_edge(edge).certified().unwrap().description();
        assert_eq!(stored.shared_row().is_some(), described, "laid {over}");
    }
}

fn bits(p: &Point3<f64>) -> [u64; 3] {
    [p.x, p.y, p.z].map(f64::to_bits)
}

/// Every face's points as `points` reads them.
fn read(points: &FacePoints<'_, f64>) -> Vec<(FaceKey, Vec<[u64; 3]>)> {
    let faces = points.body().faces();
    faces
        .map(|(f, _)| (f, points.points(f).iter().map(bits).collect()))
        .collect()
}

/// **A pass's writes leave every walk it holds true**: with every
/// face walked before the first write, what the pass holds after each
/// edge is what a fresh walk of the body reads. And a boundary changed
/// between two passes is read as it is: an edge split halfway through
/// the list puts its new vertex on both its faces, and the pass that
/// describes the rest reads it there.
#[test]
fn a_boundary_is_read_as_it_stands() {
    let tol = Tol::witness();
    for mut body in [split_wall(), crate::tier3_tests::cusp_prism(tol).body] {
        let edges = edges(&body);
        let mut pass = Describing::of(&mut body);
        let _ = read(&pass.points());
        for edge in edges {
            let stored = pass.proven_edge(edge).certified().unwrap();
            let description = stored.restated_description();
            let site = crate::policy_lane::KernelSite::AtRest;
            pass.restate_edge(site, edge, description, tol).unwrap();
            assert_eq!(
                read(&pass.points()),
                read(&FacePoints::of(&pass)),
                "{edge:?}"
            );
        }
    }

    let mut body = split_wall();
    let edges = edges(&body);
    let (first, second) = edges.split_at(edges.len() / 2);
    describe(&mut body, first);
    let cut = first[0];
    let faces = crate::edge_faces(&body, cut);
    let (t0, t1) = body.proven_edge(cut).certified().unwrap().params();
    let made = body.split_edge(cut, 0.5 * (t0 + t1), tol).unwrap();
    let at = bits(&body.resolve_vertex_point(made.vertex, crate::live::Proven));
    let pass = Describing::of(&mut body);
    for face in faces {
        assert!(
            pass.points().points(face).iter().any(|p| bits(p) == at),
            "{face:?}"
        );
    }
    let walked = POINTS_WALKED.get();
    let rest: Vec<_> = second.iter().copied().chain([cut, made.new_edge]).collect();
    describe(&mut body, &rest);
    // Six corners a cap, four a wall of the six, and the new vertex twice.
    assert_eq!(POINTS_WALKED.get() - walked, 2 * 6 + 6 * 4 + 2);
}

/// The unit cube under `net`, its top edge on `y = 0`, and the plane of
/// the wall that the edge rests on moved `off` along its normal and made
/// `wide` either way: the edge's chart as it stood, and what describing it
/// answers.
fn beside_a_moved_plane<T: geom_core::Decide + crate::props::AtRestPolicy>(
    net: &geom::NurbsSurface<f64>,
    off: T,
) -> (bool, Result<(), crate::merge_faces::DescribeRefusal>) {
    beside_a_moved_plane_at(Place::Plane, net, off)
}

/// Where an edge between a net and a plane rests.
#[derive(Clone, Copy, Debug)]
enum Place {
    Plane,
    Net,
    Pair,
}

/// The edge between a net and a plane wall, restated at `place`, and the
/// plane then moved `off` it: the body, the edge, and the keys of the plane
/// and the net.
fn moved_plane_body<T: geom_core::Decide + crate::props::AtRestPolicy>(
    place: Place,
    net: &geom::NurbsSurface<f64>,
    off: T,
) -> (
    crate::Body<T>,
    crate::entity::EdgeKey,
    [crate::geometry::SurfaceKey; 2],
) {
    let net = net.fixture_at(T::from_f64);
    let (mut body, top) = crate::test_support_fixtures::cube_topped_by::<T>(net);
    let on_front = |e| {
        let (a, b) = crate::query::edge_ends(&body, e);
        [a, b].iter().all(|&v| {
            let y = body.resolve_vertex_point(v, crate::live::Proven).y;
            y.point_value() == T::zero().point_value()
        })
    };
    let (edge, wall) = body
        .edges()
        .filter(|&(e, _)| on_front(e))
        .find_map(|(e, _)| {
            let sides = crate::readback::edge_sides_of(&body, e, body.get_edge(e).unwrap());
            match (sides.plus.face, sides.minus.face) {
                (a, b) if a == top => Some((e, b)),
                (a, b) if b == top => Some((e, a)),
                _ => None,
            }
        })
        .expect("the net's edge on the front wall");
    let key = body.get_face(wall).unwrap().surface;
    let net_key = body.get_face(top).unwrap().surface;
    let curve = body.proven_edge(edge).certified().unwrap();
    let pair = geom_brep::SurfacePair::new(key, net_key);
    let restated = match place {
        Place::Plane => None,
        Place::Net => {
            let (t0, t1) = curve.params();
            let along = (curve.carrier().eval(t0).x, curve.carrier().eval(t1).x);
            let row = geom_brep::Pcurve::iso_row(T::zero(), along, (t0, t1));
            Some(geom_brep::EdgeDescriptionSpec::chart_image(net_key, row))
        }
        Place::Pair => {
            let on_pair = geom_brep::RestLocus::Pair(pair);
            Some(curve.restated_at(on_pair).description)
        }
    };
    if let Some(description) = restated {
        body.restate_stored_edge(edge, description, Tol::witness())
            .unwrap();
    }
    let geom::Surface::Plane { frame, .. } = body.proven_face(wall).expect_described() else {
        panic!("a cube's wall is a plane")
    };
    let moved = geom::Frame::new(
        frame.origin() + frame.axis() * off,
        frame.axis(),
        frame.u_ref(),
    );
    body.surfaces[key] = crate::SurfaceSlot::plain(geom::Surface::Plane { frame: moved }).unwrap();
    (body, edge, [key, net_key])
}

/// [`beside_a_moved_plane`], the edge first restated at `place`.
fn beside_a_moved_plane_at<T: geom_core::Decide + crate::props::AtRestPolicy>(
    place: Place,
    net: &geom::NurbsSurface<f64>,
    off: T,
) -> (bool, Result<(), crate::merge_faces::DescribeRefusal>) {
    let (mut body, edge, [key, net_key]) = moved_plane_body(place, net, off);
    let pair = geom_brep::SurfacePair::new(key, net_key);
    let described = describe_edges(&mut body, [edge], &[], band(), Tol::witness());
    let curve = body
        .proven_edge(edge)
        .certified()
        .expect("a described edge");
    let kept = match (curve.description(), place) {
        (geom_brep::EdgeDescription::Chart(chart), Place::Plane) => chart.surface == key,
        (geom_brep::EdgeDescription::Chart(chart), Place::Net) => chart.surface == net_key,
        (geom_brep::EdgeDescription::OnPair { pair: on }, Place::Pair) => *on == pair,
        _ => false,
    };
    (kept, described)
}

/// **An edge on a chart beside a net keeps that description only where the
/// scalar holds no certificate for the crossing, and never where one is
/// read and fails.** With the plane where it was, `f64` describes the edge
/// as the two faces' crossing. A plane a tenth of the tolerance wide has no
/// form for the certificate to read at an enclosure, so the edge stays on
/// its chart. A plane moved off the edge by a thousand tolerances refuses at
/// both, the chart notwithstanding: the edge is read on both faces first.
///
/// Red where every unsupported certificate, or every failed one, keeps the
/// chart.
#[test]
fn a_chart_edge_is_kept_only_where_no_certificate_is_held() {
    use geom_core::Interval;
    let eps = Tol::witness().eps();
    let net = crate::test_support_fixtures::raised_top(0.3);
    let (kept, described) = beside_a_moved_plane::<f64>(&net, 0.0);
    assert!(described.is_ok(), "at f64: {described:?}");
    assert!(!kept, "at f64 the edge is the crossing of its faces");
    let (kept, described) =
        beside_a_moved_plane(&net, Interval::from_bounds(-0.1 * eps, 0.1 * eps));
    assert!(described.is_ok(), "a wide plane: {described:?}");
    assert!(kept, "beside a wide plane the edge keeps its chart");
    let off = 1e3 * eps;
    let (_, described) = beside_a_moved_plane::<f64>(&net, off);
    assert!(described.is_err(), "an edge off its plane at f64");
    let wide = Interval::from_bounds(off - 0.1 * eps, off + 0.1 * eps);
    let (_, described) = beside_a_moved_plane(&net, wide);
    assert!(described.is_err(), "an edge off its plane at an enclosure");
}

/// **An edge that keeps its chart beside a net is held to its plane**: at
/// `f64` where the two faces meet smoothly, whose tangency no rule reads
/// beside a spline, and at a dual, which reads no dihedral there at all. The
/// edge stays as it is described only while its curve lies on the plane that
/// is its other face. On it, and 0.9 tolerances off, it stays; 3 off is
/// undecided; 30, and a millimetre, are off.
///
/// Red where the edge keeps its chart and nothing reads it on the plane.
#[test]
fn an_edge_that_keeps_its_chart_is_held_to_its_plane() {
    use crate::merge_faces::DescribeRefusal;
    use geom_core::{Dual64, Real};
    type At = fn(f64) -> (bool, Result<(), DescribeRefusal>);
    let smooth: At = |off| {
        let net = crate::test_support_fixtures::overhung_top(0.3);
        beside_a_moved_plane::<f64>(&net, off)
    };
    let dual: At = |off| {
        let net = crate::test_support_fixtures::raised_top(0.3);
        beside_a_moved_plane(&net, Dual64::from_f64(off))
    };
    let eps = Tol::witness().eps();
    for (what, at) in [("smooth at f64", smooth), ("at a dual", dual)] {
        for off in [0.0, 0.9 * eps] {
            let (kept, described) = at(off);
            assert!(described.is_ok(), "{what}, {off:e} off: {described:?}");
            assert!(kept, "{what}, {off:e} off");
        }
        let (_, described) = at(3.0 * eps);
        assert!(
            matches!(described, Err(DescribeRefusal::OffFace { .. })),
            "{what}, in the band: {described:?}"
        );
        for off in [30.0 * eps, 1e-3] {
            let (_, described) = at(off);
            assert!(
                matches!(
                    described,
                    Err(DescribeRefusal::Failed {
                        failure: crate::merge_faces::EdgeDescribeFailure::Pair,
                        ..
                    })
                ),
                "{what}, {off:e} off: {described:?}"
            );
        }
    }
}

/// **An edge whose faces are too near flat to classify keeps its place**, on
/// the net's chart, the plane's or the pair, as one keeps it where they are
/// flat: it lies on both, whichever way the reading would have gone. The
/// net leaves the plane a few tolerances off straight, on either side.
///
/// Red where an undecided reading refuses.
#[test]
fn an_edge_whose_faces_are_nearly_flat_keeps_its_place() {
    let eps = Tol::witness().eps();
    for by in [-6.0, -4.0, -2.0, 2.0, 4.0, 6.0] {
        let net = crate::test_support_fixtures::leaning_top(0.3, by * eps);
        for place in [Place::Net, Place::Plane, Place::Pair] {
            let (kept, described) = beside_a_moved_plane_at::<f64>(place, &net, 0.0);
            assert!(
                described.is_ok() && kept,
                "{place:?}, {by} tolerances: {described:?}, kept {kept}"
            );
        }
    }
}

/// **An edge whose faces turn through flat along it keeps its place**, on
/// either chart or on the pair: they cross at its middle and lie in one plane
/// at two of its stations, so no certificate shows a crossing, and where an
/// edge rests is a lane choice. It is held to the plane as where the faces
/// meet smoothly ([`an_edge_that_keeps_its_chart_is_held_to_its_plane`]).
///
/// Red where a crossing not shown refuses, where the plane is not read, and
/// where an edge on its pair has no place.
#[test]
fn an_edge_whose_faces_turn_through_flat_keeps_its_place() {
    use crate::merge_faces::DescribeRefusal;
    let eps = Tol::witness().eps();
    let turning = crate::test_support_fixtures::turning_top(0.3);
    let smooth = crate::test_support_fixtures::overhung_top(0.3);
    for (what, net, place) in [
        ("turning", &turning, Place::Net),
        ("turning", &turning, Place::Plane),
        ("turning", &turning, Place::Pair),
        ("smooth", &smooth, Place::Pair),
    ] {
        for off in [0.0, 0.9 * eps] {
            let (kept, described) = beside_a_moved_plane_at::<f64>(place, net, off);
            assert!(
                described.is_ok() && kept,
                "{what}, {place:?}, {off:e} off: {described:?}, kept {kept}"
            );
        }
        let (_, described) = beside_a_moved_plane_at::<f64>(place, net, 3.0 * eps);
        assert!(
            matches!(described, Err(DescribeRefusal::OffFace { .. })),
            "{what}, {place:?}, in the band: {described:?}"
        );
        let (_, described) = beside_a_moved_plane_at::<f64>(place, net, 1e-3);
        assert!(described.is_err(), "{what}, {place:?}, off its plane");
    }
}

/// **An edge on the pair of a plane and a net stays there when it is split,
/// and its pieces when they are joined**: the must-carry rule reads no pair
/// with a net, so it is not asked. Each piece is proved on both faces by the
/// door that attaches it, so one whose plane has moved off it refuses. Two
/// pieces that meet where the corner turns stay two.
///
/// Red where a piece's pair is asked the must-carry rule, and where the turn
/// at the vertex is not read.
#[test]
fn a_piece_of_an_edge_on_its_pair_stays_on_the_pair() {
    let tol = Tol::witness();
    let turning = crate::test_support_fixtures::turning_top(0.3);
    let smooth = crate::test_support_fixtures::overhung_top(0.3);
    for (what, net, place, joins) in [
        ("between two turns", &turning, 0.5, 1),
        ("at a turn", &turning, 0.25, 0),
        ("smooth", &smooth, 0.5, 1),
    ] {
        let split = |off: f64| {
            let (mut body, edge, keys) = moved_plane_body::<f64>(Place::Pair, net, off);
            let (t0, t1) = body.proven_edge(edge).certified().unwrap().params();
            let split = body.split_edge(edge, t0 + place * (t1 - t0), tol);
            (body, keys, split)
        };
        let (body, [plane, net_key], pieces) = split(0.0);
        let on = geom_brep::SurfacePair::new(plane, net_key);
        let resting = |body: &crate::Body<f64>| {
            body.edges()
                .filter(|&(e, _)| {
                    matches!(
                        body.proven_edge(e).certified().map(|c| c.description()),
                        Some(geom_brep::EdgeDescription::OnPair { pair }) if *pair == on
                    )
                })
                .count()
        };
        let pieces = pieces.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        assert_eq!(resting(&body), 2, "{what}: each piece rests on the pair");
        // A Boolean joins before its edges' images are minted.
        for minted in [true, false] {
            let mut body = body.clone();
            if !minted {
                body.pcurves.clear();
            }
            let (joined, ..) = crate::edge_join::join_all(
                &mut body,
                band(),
                tol,
                &|_| true,
                &crate::edge_join::Freed {
                    alone: [pieces.vertex].into(),
                    ..Default::default()
                },
            )
            .unwrap_or_else(|e| panic!("{what}, minted {minted}, joined: {e:?}"));
            assert_eq!(
                (joined.len(), resting(&body)),
                (joins, 2 - joins),
                "{what}, minted {minted}: one edge again, or two"
            );
        }
        let (_, _, off) = split(1e-3);
        assert!(off.is_err(), "{what}: a piece off its plane");
    }
}

/// **An edge on a chart that is neither of its faces' is not kept there**:
/// the crossing of its faces, asked beside the two walls that it does not
/// lie on, is restated and not left on the third face's chart.
///
/// Nor is one between two splines, one record or two, where a chart holds
/// the edge to one alone.
///
/// Red where a chart is kept whatever surface it cites, or beside any spline.
#[test]
fn a_chart_that_cites_neither_face_is_not_kept() {
    let net = crate::test_support_fixtures::overhung_top(0.3);
    let (body, top) = crate::test_support_fixtures::cube_topped_by::<f64>(net);
    let (edge, home) = body
        .edges()
        .find_map(|(e, _)| {
            let curve = body.proven_edge(e).certified()?;
            let geom_brep::EdgeDescription::Chart(chart) = curve.description() else {
                return None;
            };
            let sides = crate::readback::edge_sides_of(&body, e, body.get_edge(e).unwrap());
            let on_top = sides.plus.face == top || sides.minus.face == top;
            on_top.then_some((e, chart.surface))
        })
        .expect("an edge of the net on a chart");
    let halves = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
    let half = if halves.plus.face == top {
        halves.plus
    } else {
        halves.minus
    }
    .half_edge;
    let surface = |f| {
        let key = body.get_face(f).unwrap().surface;
        (half, key, body.proven_face(f).expect_described())
    };
    let net = surface(top);
    let mut asked = [false; 2];
    for (face, _) in body.faces().filter(|&(f, _)| f != top) {
        let wall = surface(face);
        let cited = home == net.1 || home == wall.1;
        let kept = crate::describe::keeps_smooth(&body, edge, [net, wall], band());
        if !cited {
            assert!(matches!(kept, Ok(false)), "{face:?}: {kept:?}");
        } else if home == wall.1 {
            assert!(matches!(kept, Ok(true)), "{face:?}: {kept:?}");
        }
        asked[usize::from(cited)] = true;
    }
    assert_eq!(asked, [true; 2], "a wall of each sort is asked");
    // On a net's chart, with the same net or another across it.
    let other = body.faces().map(|(f, _)| surface(f).1).find(|&k| k != home);
    for across in [home, other.expect("a cube has other walls")] {
        let kept = crate::describe::keeps_smooth(
            &body,
            edge,
            [(half, home, net.2), (half, across, net.2)],
            band(),
        );
        assert!(matches!(kept, Ok(false)), "two splines: {kept:?}");
    }
}

/// **An edge that keeps its chart is held to the spline beside it too**: the
/// edge of an overhung net, smooth, and of one that turns through flat along
/// it rests on the plane wall's chart, and the net is then moved off it. On the net, and 0.5 tolerances off, the edge
/// stays; 100 off, and a millimetre, refuse.
///
/// Red where the chart of the plane is kept and nothing reads the net.
#[test]
fn an_edge_on_the_planes_chart_is_held_to_the_net() {
    let eps = Tol::witness().eps();
    let nets = [
        crate::test_support_fixtures::overhung_top(0.3),
        crate::test_support_fixtures::turning_top(0.3),
    ];
    let up = |net: &geom::NurbsSurface<f64>, off: f64| {
        let control = net.control().iter();
        let moved = control
            .map(|&p| p + geom_core::Vec3::new(0.0, 0.0, off))
            .collect();
        let (ku, kv) = (net.knots_u_f64_interim(), net.knots_v_f64_interim());
        geom::NurbsSurface::new(
            ku.clone(),
            kv.clone(),
            moved,
            vec![1.0; net.control().len()],
        )
        .unwrap()
    };
    let asked = [
        (0.0, true),
        (0.5 * eps, true),
        (100.0 * eps, false),
        (1e-3, false),
    ];
    for (stood, (off, stays)) in nets.iter().flat_map(|net| asked.map(|ask| (net, ask))) {
        let (mut body, top) = crate::test_support_fixtures::cube_topped_by::<f64>(up(stood, 0.0));
        let on_front = |v| body.resolve_vertex_point(v, crate::live::Proven).y == 0.0;
        let edge = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let sides = crate::readback::edge_sides_of(&body, e, body.get_edge(e).unwrap());
                let (a, b) = crate::query::edge_ends(&body, e);
                (sides.plus.face == top || sides.minus.face == top) && on_front(a) && on_front(b)
            })
            .expect("the net's edge on the front wall");
        let key = body.get_face(top).unwrap().surface;
        let net = geom::Surface::Nurbs(std::sync::Arc::new(up(stood, off)));
        body.surfaces[key] = crate::SurfaceSlot::plain(net).unwrap();
        let described = describe_edges(&mut body, [edge], &[], band(), Tol::witness());
        assert_eq!(described.is_ok(), stays, "{off:e} off: {described:?}");
    }
}
