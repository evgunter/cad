//! **A split edge joins back on its own carrier** (`Body::join_edges`,
//! `topo::boolean::edge_join`): both children of a split hold their
//! parent's one statement of its curve, so the join carries the killed
//! child's own end parameter as the far parameter, with no inverse and no
//! period.
//! One row per carrier kind splits an edge of a finished body at an
//! interior parameter and joins it back: the one join takes the split
//! vertex, and every edge's carrier and interval come back bit for bit.
//! A reading off the carrier is no exact inverse of the split's
//! parameter, which the grid row sees on every analytic kind. A spline
//! beside a piece of another net reads the far end on its own, and refuses
//! typed where it ends before it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::{Band, Point3, Tol};
use topo::construction::Construct;
use topo::{Body, EdgeKey};

use crate::common::torus_walls::vessel_cavity;
use crate::conic_edge_curved_face::drum_lower;

fn certified(body: &Body<f64>, e: EdgeKey) -> &geom_brep::EdgeCurve<f64> {
    body.get_curve_geom(body.get_edge(e).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
}

fn ends(body: &Body<f64>, e: EdgeKey) -> (Point3<f64>, Point3<f64>) {
    let (start, end) = body.edge_vertices(e).unwrap();
    let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    (p(start), p(end))
}

/// Every edge's carrier and interval, by value, with its description's
/// variant: what a split then a join must give back.
fn curves(body: &Body<f64>) -> Vec<String> {
    let mut out: Vec<String> = body
        .edges()
        .map(|(e, _)| {
            let c = certified(body, e);
            let (t0, t1) = c.params();
            let kind = format!("{:?}", c.description());
            let kind = kind.split([' ', '(', '{']).next().unwrap_or("").to_owned();
            format!(
                "{:?} [{:#x}, {:#x}] {kind}",
                c.carrier(),
                t0.to_bits(),
                t1.to_bits()
            )
        })
        .collect();
    out.sort();
    out
}

/// Splits `edge` at `t` and joins: the one join takes the split vertex,
/// and the body's edges come back as found.
fn splits_and_joins_back(what: &str, mut body: Body<f64>, edge: EdgeKey, t: f64) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let before = curves(&body);
    let (faces, vertices) = (body.faces().count(), body.vertices().count());
    let parent = certified(&body, edge).stored_carrier().clone();
    let split = body.split_edge(edge, t, tol).unwrap();
    for child in [edge, split.new_edge] {
        assert!(
            certified(&body, child).stored_carrier().states_as(&parent),
            "{what}: a child holds its parent's statement"
        );
    }
    let joins = body.join_edges(band, tol).unwrap();
    assert_eq!(joins.len(), 1, "{what}: one join");
    assert_eq!(
        joins[0].vertex, split.vertex,
        "{what}: the join takes the split vertex"
    );
    assert!(
        [edge, split.new_edge].contains(&joins[0].kept)
            && [edge, split.new_edge].contains(&joins[0].gone),
        "{what}: the join makes the two children one"
    );
    assert_eq!(
        curves(&body),
        before,
        "{what}: every carrier and interval as found"
    );
    assert_eq!(
        (body.faces().count(), body.vertices().count()),
        (faces, vertices),
        "{what}: the cells as found"
    );
    assert!(
        topo::joinable_vertices(&body, band).unwrap().is_empty(),
        "{what}: nothing left joinable"
    );
}

fn mid(body: &Body<f64>, e: EdgeKey) -> f64 {
    let (t0, t1) = certified(body, e).params();
    // Off the middle, so the split lands at no value a carrier's
    // structure singles out.
    t0 + 0.37 * (t1 - t0)
}

fn first_of(body: &Body<f64>, kind: geom::CurveKind) -> EdgeKey {
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| certified(body, e).carrier().kind() == kind)
        .unwrap_or_else(|| panic!("the fixture carries a {kind:?} edge"))
}

#[test]
fn each_analytic_carrier_kind_joins_a_split_edge_back_as_found() {
    let tol = Tol::witness();
    let disc = sweep::test_support::disc_of_arcs(4, 1.0, 1.0, tol);
    let arc = first_of(&disc, geom::CurveKind::Circle);
    splits_and_joins_back("a rim arc (Circle)", disc.clone(), arc, mid(&disc, arc));
    let strut = first_of(&disc, geom::CurveKind::Line);
    splits_and_joins_back(
        "a wall strut (Line)",
        disc.clone(),
        strut,
        mid(&disc, strut),
    );

    let drum = drum_lower().into_body();
    let rim = first_of(&drum, geom::CurveKind::Ellipse);
    splits_and_joins_back("a cut rim (Ellipse)", drum.clone(), rim, mid(&drum, rim));

    let (_, cavity) = vessel_cavity(1.0 / 128.0);
    let spiric = first_of(&cavity, geom::CurveKind::Spiric);
    splits_and_joins_back(
        "a torus band's rim (Spiric)",
        cavity.clone(),
        spiric,
        mid(&cavity, spiric),
    );

    let tube = tube();
    let rim = outer_top_rim(&tube);
    splits_and_joins_back("a closed rim (Circle)", tube.clone(), rim, mid(&tube, rim));
}

/// **A moved body's pieces of one curve are pieces of its image**, so a
/// split edge that was moved before it is joined joins by its statement
/// still. Red where the map states each edge's curve on its own.
#[test]
fn a_split_edge_moved_keeps_its_two_pieces_on_one_statement() {
    let tol = Tol::witness();
    let mut drum = drum_lower().into_body();
    let rim = first_of(&drum, geom::CurveKind::Ellipse);
    let split = drum.split_edge(rim, mid(&drum, rim), tol).unwrap();
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.5),
        geom_core::Vec3::new(0.6, 0.0, 0.8),
        0.7,
    );
    let turn = geom_core::test_support::rigid(&turn, tol);
    let moved = topo::transform_rigid(&drum, &turn).unwrap();
    let on = |body: &Body<f64>, e| certified(body, e).stored_carrier().clone();
    assert!(on(&moved, rim).states_as(&on(&moved, split.new_edge)));
    assert!(!on(&moved, rim).states_as(&on(&drum, rim)));
}

/// **A station on a wrap edge joins back** (DESIGN `[topology]`, the
/// seam clause and maximal edges): a full revolve's curved wall is one
/// face whose seam is its wrap edge, both halves in that face's loop, so
/// a split of the seam leaves a vertex the one loop passes twice,
/// between two pieces of one chart image on one face. Check 11 refuses
/// it at rest; the join takes it back, the joined edge staying the
/// face's wrap edge. Every wrap edge of each body in turn: a drum's seam
/// between two rims, a cone's and a hemisphere's to a tip, a ball's
/// between two tips, and a torus's two closed cuts, whose join closes.
#[test]
fn a_station_on_a_wrap_edge_joins_back_as_found() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let wraps = |body: &Body<f64>, e| certified(body, e).description().is_wrap();
    let p = geom_core::Point2::new;
    let revolved =
        |verts| sweep::test_support::revolved_about_y(verts, sweep::Revolution::Full, tol);
    let bodies = [
        (
            "the drum",
            revolved(vec![
                (p(0.0, 0.0), 0.0),
                (p(1.0, 0.0), 0.0),
                (p(1.0, 2.0), 0.0),
                (p(0.0, 2.0), 0.0),
            ]),
            1,
        ),
        (
            "the cone",
            revolved(vec![
                (p(0.0, 0.0), 0.0),
                (p(1.0, 0.0), 0.0),
                (p(0.0, 1.0), 0.0),
            ]),
            1,
        ),
        (
            "the hemisphere",
            revolved(vec![
                (p(0.0, 0.0), 0.0),
                (p(1.0, 0.0), (core::f64::consts::PI / 8.0).tan()),
                (p(0.0, 1.0), 0.0),
            ]),
            1,
        ),
        (
            "the ball",
            revolved(vec![(p(0.0, -1.0), 1.0), (p(0.0, 1.0), 0.0)]),
            1,
        ),
        (
            "the torus",
            revolved(vec![(p(1.5, 0.0), 1.0), (p(2.5, 0.0), 1.0)]),
            2,
        ),
    ];
    for (what, body, n) in bodies {
        let wrap_edges: Vec<EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| wraps(&body, e))
            .collect();
        assert_eq!(wrap_edges.len(), n, "{what}: its wrap edges");
        let before = curves(&body);
        let cells = |b: &Body<f64>| (b.faces().count(), b.edges().count(), b.vertices().count());
        for e in wrap_edges {
            let mut b = body.clone();
            let split = b.split_edge(e, mid(&b, e), tol).unwrap();
            assert_eq!(
                topo::joinable_vertices(&b, band).unwrap(),
                vec![split.vertex],
                "{what}: the station on {e:?} is joinable"
            );
            assert_eq!(
                topo::validate_geometric(&b, tol),
                Err(vec![topo::ValidationError::JoinableVertexAtRest {
                    vertex: split.vertex
                }]),
                "{what}: check 11 refuses the station on {e:?} at rest"
            );
            let joins = b.join_edges(band, tol).unwrap();
            let [join] = joins[..] else {
                panic!("{what}: one join on {e:?}, got {joins:?}");
            };
            assert_eq!(
                join.vertex, split.vertex,
                "{what}: the join takes the station"
            );
            assert!(
                wraps(&b, join.kept),
                "{what}: the joined edge stays the face's wrap edge"
            );
            assert_eq!(
                curves(&b),
                before,
                "{what}: every carrier and interval as found"
            );
            assert_eq!(cells(&b), cells(&body), "{what}: the cells as found");
            assert_eq!(topo::validate_geometric(&b, tol), Ok(()), "{what}: at rest");
        }
    }
}

/// **A wrap piece beside a same-face piece that is no wrap edge is no
/// station**: mid-construction, a split drum seam whose one child is
/// restated as a plain chart image on the same face (as a merge's
/// bridge is, before the merge glues it) meets its sibling at a valence-2
/// vertex on one carrier, one face on both sides. The join leaves it:
/// the joined edge's wrap claim would be false over the restated span.
/// At rest the two spellings agree (tier 3 holds an edge with one face
/// on both sides to a wrap description), so only construction state
/// tells "both pieces wrap" from "either piece wraps" or "one face".
#[test]
fn a_wrap_piece_beside_a_plain_same_face_piece_is_no_station() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let p = geom_core::Point2::new;
    let mut body = sweep::test_support::revolved_about_y(
        vec![
            (p(0.0, 0.0), 0.0),
            (p(1.0, 0.0), 0.0),
            (p(1.0, 2.0), 0.0),
            (p(0.0, 2.0), 0.0),
        ],
        sweep::Revolution::Full,
        tol,
    );
    let seam = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| certified(&body, e).description().is_wrap())
        .expect("the drum's seam");
    let split = body.split_edge(seam, mid(&body, seam), tol).unwrap();
    let mut spec = certified(&body, split.new_edge).restated_spec();
    let geom_brep::EdgeDescriptionSpec::Chart { surface, .. } = spec.description else {
        panic!("a wrap edge is a chart image")
    };
    spec.description = geom_brep::EdgeDescriptionSpec::chart(surface);
    body.set_edge_curve(split.new_edge, spec, tol)
        .expect("the plain chart image certifies");
    assert!(
        !certified(&body, split.new_edge).description().is_wrap()
            && certified(&body, seam).description().is_wrap(),
        "one wrap piece, one plain piece"
    );
    assert_eq!(
        topo::joinable_vertices(&body, band).unwrap(),
        vec![],
        "a wrap piece and a plain piece are no station"
    );
}

/// A tube of radii 0.5 and 1 over `y ∈ [0, 1]`, revolved about `y`:
/// each rim one closed circle, whose vertex the wall's seam also leaves.
fn tube() -> Body<f64> {
    let profile = vec![
        (geom_core::Point2::new(0.5, 0.0), 0.0),
        (geom_core::Point2::new(1.0, 0.0), 0.0),
        (geom_core::Point2::new(1.0, 1.0), 0.0),
        (geom_core::Point2::new(0.5, 1.0), 0.0),
    ];
    sweep::test_support::revolved_about_y(profile, sweep::Revolution::Full, Tol::witness())
}

fn outer_top_rim(body: &Body<f64>) -> EdgeKey {
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| match certified(body, e).carrier() {
            geom::Curve3::Circle(c) => c.radius() == 1.0 && c.frame().origin().y == 1.0,
            _ => false,
        })
        .expect("the tube's outer top rim")
}

/// The disc's top rim restated on spline carriers: `carrier((p0, p1),
/// m)` gives a top arc running `p0 → p1` through `m` its carrier and
/// interval.
fn spline_rimmed_disc(
    n: usize,
    carrier: impl Fn((Point3<f64>, Point3<f64>), Point3<f64>) -> (geom::NurbsCurve3<f64>, f64, f64),
) -> (Body<f64>, Vec<EdgeKey>) {
    let tol = Tol::witness();
    let mut body = sweep::test_support::disc_of_arcs(n, 1.0, 1.0, tol);
    let top: Vec<EdgeKey> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (p, q) = ends(&body, e);
            p.z == 1.0 && q.z == 1.0
        })
        .collect();
    assert_eq!(top.len(), n, "the top rim's arcs");
    for &e in &top {
        let geom_brep::EdgeDescription::Intersection { pair, .. } =
            *certified(&body, e).description()
        else {
            panic!("a rim arc is the cylinder and cap's intersection");
        };
        let (t0, t1) = certified(&body, e).params();
        let m = certified(&body, e).carrier().mid_point(t0, t1);
        let (net, a, b) = carrier(ends(&body, e), m);
        let witness = net.eval(0.5 * (a + b));
        body.set_edge_curve(
            e,
            topo::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair,
                    selector: geom_brep::CurveSelector::Witness(witness),
                },
                carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(Arc::new(net))),
                param_start: a,
                param_end: b,
            },
            tol,
        )
        .unwrap();
    }
    (body, top)
}

/// The arc `p0 → p1` about the top cap's centre as its exact rational
/// quadratic over `[0, 1]`: its ends, the corner their tangents meet at,
/// and the corner's weight `cos(θ/2)`.
fn rational_quarter((p0, p1): (Point3<f64>, Point3<f64>)) -> (geom::NurbsCurve3<f64>, f64, f64) {
    let centre = Point3::new(0.0, 0.0, 1.0);
    let corner = centre + (p0 - centre) + (p1 - centre);
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let net = geom::NurbsCurve3::new(
        kv,
        vec![p0, corner, p1],
        vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
    )
    .unwrap();
    (net, 0.0, 1.0)
}

#[test]
fn a_split_spline_edge_joins_back_as_found() {
    let (body, top) = spline_rimmed_disc(4, |ends, _| rational_quarter(ends));
    splits_and_joins_back("a rim arc (Nurbs)", body, top[0], 0.37);
}

/// `rim`'s circle as one rational span of degree 6 over `[0, 1]`, from
/// the rim's own start, the way the rim runs: C¹ by its knot structure
/// (no interior knot), as every carrier at rest is (DESIGN, seams). It
/// is the stereographic circle `((1 − τ²), 2τ)/(1 + τ²)` reparametrized
/// by `τ = (2s³ − 3s² − s + 1)/(4s(1 − s))`, which sweeps `τ` over the
/// line once, so the span closes at `s = 0` and `s = 1`, every weight
/// positive. Below, the plane's coordinates are `(−x, −y)` of that
/// circle, so `s = 0` is the rim's start and the run leaves along it.
fn as_one_span_spline(body: &mut Body<f64>, rim: EdgeKey) {
    let c = certified(body, rim).clone();
    let geom::Curve3::Circle(circle) = c.carrier() else {
        panic!("a circle rim");
    };
    let geom_brep::EdgeDescription::Intersection { pair, .. } = *c.description() else {
        panic!("a rim is its faces' intersection");
    };
    let (t0, _) = c.params();
    let centre = circle.frame().origin();
    let u = c.carrier().ders1(t0).0 - centre;
    let v = c.carrier().ders1(t0).1;
    let v = v / v.norm() * circle.radius();
    let at = |x: f64, y: f64| centre + u * (-x) + v * (-y);
    let kv = geom_core::spline::KnotVector::clamped(
        vec![
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
        ],
        6,
    )
    .unwrap();
    let net = geom::NurbsCurve3::new(
        kv,
        vec![
            at(-1.0, 0.0),
            at(-1.0, -2.0),
            at(1.0, -1.5),
            at(21.0 / 11.0, 0.0),
            at(1.0, 1.5),
            at(-1.0, 2.0),
            at(-1.0, 0.0),
        ],
        vec![
            1.0,
            2.0 / 3.0,
            16.0 / 15.0,
            1.1,
            16.0 / 15.0,
            2.0 / 3.0,
            1.0,
        ],
    )
    .unwrap();
    let witness = net.eval(0.5);
    body.set_edge_curve(
        rim,
        topo::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair,
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(Arc::new(net))),
            param_start: 0.0,
            param_end: 1.0,
        },
        Tol::witness(),
    )
    .unwrap();
}

#[test]
fn a_closed_spline_edge_split_once_joins_back_into_one_closed_edge() {
    let mut body = tube();
    let rim = outer_top_rim(&body);
    as_one_span_spline(&mut body, rim);
    splits_and_joins_back("a closed rim (Nurbs)", body, rim, 0.37);
}

/// **A spline beside a piece on another net of its locus**: a split rim
/// arc whose second child is restated on its own clamped piece of the
/// carrier, creased at the split vertex, so the first child is kept. The
/// far end is read on the first child's net where that net runs on to it,
/// and the join gives the arc back; where the net ends before it, no
/// parameter names the far end and the join refuses typed. Red where a
/// clamped spline is not read, and where a station past its end is taken
/// at the end.
#[test]
fn a_spline_beside_a_piece_of_another_net_joins_where_its_own_runs_on() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for ends_at in [1.0, 0.6] {
        let (mut body, top) = spline_rimmed_disc(4, |ends, _| rational_quarter(ends));
        let whole = cells(&body);
        let split = body.split_edge(top[0], 0.37, tol).unwrap();
        let geom::Curve3::Nurbs(net) = certified(&body, top[0]).carrier().clone() else {
            panic!("a spline child");
        };
        let (_, second) = net.split_at(0.37).unwrap();
        restated(&mut body, split.new_edge, Arc::new(second), (0.37, 1.0));
        if ends_at < 1.0 {
            let (first, _) = net.split_at(ends_at).unwrap();
            restated(&mut body, top[0], Arc::new(first), (0.0, 0.37));
        }
        assert_eq!(
            topo::joinable_vertices(&body, band).unwrap(),
            vec![split.vertex],
            "to {ends_at}: the split vertex is joinable"
        );
        let joined = body.join_edges(band, tol);
        if ends_at < 1.0 {
            assert!(
                matches!(
                    joined,
                    Err(topo::BooleanError::JoinCarrierUnsupported {
                        edge,
                        carrier: geom::CurveKind::Nurbs,
                        closed: false,
                    }) if edge == top[0]
                ),
                "{joined:?}"
            );
            continue;
        }
        let joins = joined.expect("the net runs on to the far end");
        assert_eq!((joins.len(), joins[0].kept), (1, top[0]));
        let (a, b) = certified(&body, top[0]).params();
        assert!(a == 0.0 && (b - 1.0).abs() <= 1e-12, "over ({a}, {b})");
        assert_eq!(cells(&body), whole);
    }
}

/// **Of two nets that both run on through the vertex, the one that reaches
/// the other's far end is kept**, whichever edge the arena lists first: a
/// split rim arc with one child, then the other, restated on a net that
/// runs past the vertex and ends short of the far end. With both short, no
/// net reaches and the join refuses typed. Red where the second edge is
/// kept unasked.
#[test]
fn of_two_nets_through_a_vertex_the_one_that_reaches_is_kept() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for short in [[true, false], [false, true], [true, true]] {
        let (mut body, top) = spline_rimmed_disc(4, |ends, _| rational_quarter(ends));
        let whole = cells(&body);
        let split = body.split_edge(top[0], 0.37, tol).unwrap();
        let geom::Curve3::Nurbs(net) = certified(&body, top[0]).carrier().clone() else {
            panic!("a spline child");
        };
        let children = [top[0], split.new_edge];
        if short[0] {
            let (to, _) = net.split_at(0.6).unwrap();
            restated(&mut body, children[0], Arc::new(to), (0.0, 0.37));
        }
        if short[1] {
            let (_, from) = net.split_at(0.2).unwrap();
            restated(&mut body, children[1], Arc::new(from), (0.37, 1.0));
        }
        let joined = body.join_edges(band, tol);
        let Some(reaches) = short.iter().position(|s| !s) else {
            assert!(
                matches!(
                    joined,
                    Err(topo::BooleanError::JoinCarrierUnsupported {
                        carrier: geom::CurveKind::Nurbs,
                        closed: false,
                        ..
                    })
                ),
                "{joined:?}"
            );
            continue;
        };
        let joins = joined.unwrap_or_else(|e| panic!("{short:?}: {e:?}"));
        assert_eq!((joins.len(), joins[0].kept), (1, children[reaches]));
        let (a, b) = certified(&body, children[reaches]).params();
        assert!(
            a.abs() <= 1e-12 && (b - 1.0).abs() <= 1e-12,
            "{short:?}: over ({a}, {b})"
        );
        assert_eq!(cells(&body), whole, "{short:?}");
    }
}

/// **A crease decides before reach**: of two nets, one creased at the vertex
/// and running on over both edges, the other smooth there and short of the
/// far end, the smooth one is still the one to keep, so the join refuses
/// typed and names it; where the smooth one reaches too, it is kept. Either
/// may be the edge the arena lists first. Red where reach is asked of a
/// creased edge.
#[test]
fn a_net_creased_at_the_vertex_is_not_kept_for_its_reach() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for creased in [0, 1] {
        for short in [true, false] {
            let (mut body, top) = spline_rimmed_disc(4, |ends, _| rational_quarter(ends));
            let split = body.split_edge(top[0], 0.37, tol).unwrap();
            let geom::Curve3::Nurbs(net) = certified(&body, top[0]).carrier().clone() else {
                panic!("a spline child");
            };
            let children = [top[0], split.new_edge];
            let over = [(0.0, 0.37), (0.37, 1.0)];
            restated(
                &mut body,
                children[creased],
                Arc::new(creased_at(&net, 0.37)),
                over[creased],
            );
            let smooth = 1 - creased;
            if short {
                let cut = if smooth == 0 {
                    net.split_at(0.6).unwrap().0
                } else {
                    net.split_at(0.2).unwrap().1
                };
                restated(&mut body, children[smooth], Arc::new(cut), over[smooth]);
            }
            let joined = body.join_edges(band, tol);
            if short {
                assert!(
                    matches!(
                        joined,
                        Err(topo::BooleanError::JoinCarrierUnsupported {
                            edge,
                            carrier: geom::CurveKind::Nurbs,
                            closed: false,
                        }) if edge == children[smooth]
                    ),
                    "child {creased} creased: {joined:?}"
                );
                continue;
            }
            let joins = joined.unwrap_or_else(|e| panic!("child {creased} creased: {e:?}"));
            assert_eq!((joins.len(), joins[0].kept), (1, children[smooth]));
        }
    }
}

/// `net`, a quadratic with no interior knot, with its knot at `t` doubled:
/// the same curve, creased there by its knot structure.
fn creased_at(net: &geom::NurbsCurve3<f64>, t: f64) -> geom::NurbsCurve3<f64> {
    let (lo, hi) = net.knot_values().domain();
    let (left, right) = net.split_at(t).unwrap();
    let knots = vec![lo, lo, lo, t, t, hi, hi, hi];
    let scale = left.weights()[2] / right.weights()[0];
    let weights = [
        left.weights().to_vec(),
        right.weights()[1..].iter().map(|w| w * scale).collect(),
    ];
    geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(knots, 2).unwrap(),
        [left.control(), &right.control()[1..]].concat(),
        weights.concat(),
    )
    .unwrap()
}

/// Restates `e` on `net` over `(a, b)`, as its two faces' intersection.
fn restated(
    body: &mut Body<f64>,
    e: EdgeKey,
    net: Arc<geom::NurbsCurve3<f64>>,
    (a, b): (f64, f64),
) {
    let geom_brep::EdgeDescription::Intersection { pair, .. } = *certified(body, e).description()
    else {
        panic!("a rim arc is its faces' intersection");
    };
    let carrier = geom::Curve3::Nurbs(net);
    let witness = carrier.mid_point(a, b);
    let spec = topo::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair,
            selector: geom_brep::CurveSelector::Witness(witness),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: a,
        param_end: b,
    };
    body.set_edge_curve(e, spec, Tol::witness()).unwrap();
}

fn cells(body: &Body<f64>) -> (usize, usize) {
    (body.edges().count(), body.vertices().count())
}

/// Splits `edge` at each of `fractions` of its interval, joins, and
/// returns the fractions at which the joined edge's interval is not
/// the parent's bit for bit.
fn off_grid(body: &Body<f64>, edge: EdgeKey, fractions: &[f64]) -> Vec<(f64, u64, u64)> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (t0, t1) = certified(body, edge).params();
    let mut off = Vec::new();
    for &f in fractions {
        let mut b = body.clone();
        let t = t0 + f * (t1 - t0);
        let split = b.split_edge(edge, t, tol).unwrap();
        let joins = b.join_edges(band, tol).unwrap();
        assert_eq!(joins.len(), 1, "f = {f}: one join");
        assert_eq!(joins[0].vertex, split.vertex, "f = {f}: the split vertex");
        let (a, z) = certified(&b, joins[0].kept).params();
        if (a.to_bits(), z.to_bits()) != (t0.to_bits(), t1.to_bits()) {
            off.push((f, a.to_bits(), z.to_bits()));
        }
    }
    off
}

fn grid() -> Vec<f64> {
    (1..64).map(|i| f64::from(i) / 64.0 + 1e-3).collect()
}

/// Each analytic kind split over a grid of parameters joins back on the
/// parent's interval bit for bit. Without the carry rung, the reading
/// off the carrier lands some ulps off at some fractions (a circle's at 15
/// of the 63, an ellipse's at 3), so this row pins the rung's wiring on
/// those kinds; a line's reading lands exactly at every fraction, so the
/// line's rung is the `carry` unit row's (`topo::boolean::edge_join`).
#[test]
fn each_analytic_kind_joins_back_exactly_across_a_grid_of_splits() {
    let tol = Tol::witness();
    let disc = sweep::test_support::disc_of_arcs(4, 1.0, 1.0, tol);
    let drum = drum_lower().into_body();
    let moved = [
        ("rim arc (Circle)", &disc, geom::CurveKind::Circle),
        ("wall strut (Line)", &disc, geom::CurveKind::Line),
        ("cut rim (Ellipse)", &drum, geom::CurveKind::Ellipse),
    ]
    .map(|(what, body, kind)| (what, off_grid(body, first_of(body, kind), &grid())));
    for (what, off) in &moved {
        assert!(
            off.is_empty(),
            "{what}: joined interval moved at {off:x?} ({moved:x?})"
        );
    }
}

/// A spline with an interior knot of full multiplicity, split off the
/// knot, joins back across it (the parent spanned it already), and split
/// AT it keeps the vertex (both children crease there). Such a carrier
/// breaks the ruling that every carrier at rest is C¹ by its knot
/// structure (DESIGN, seams), so this row pins today's behaviour only,
/// until `measuredoor/tier-3-refuses-a-carrier-with-an-interior-c0-knot`
/// refuses the carrier at rest; it then goes red, and goes.
#[test]
fn a_spline_with_a_c0_knot_joins_across_it_and_keeps_the_vertex_split_at_it() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = sweep::test_support::disc_of_arcs(4, 1.0, 1.0, tol);
    let arc = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let c = certified(&body, e);
            matches!(c.carrier(), geom::Curve3::Circle(_))
                && matches!(
                    c.description(),
                    geom_brep::EdgeDescription::Intersection { .. }
                )
                && {
                    let (start, end) = body.edge_vertices(e).unwrap();
                    let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                    p(start).z == 1.0 && p(end).z == 1.0
                }
        })
        .unwrap();
    let c = certified(&body, arc).clone();
    let geom_brep::EdgeDescription::Intersection { pair, .. } = *c.description() else {
        unreachable!()
    };
    let (t0, t1) = c.params();
    let at = |t: f64| c.carrier().ders1(t).0;
    let (p0, p1, pm) = (at(t0), at(t1), at(0.5 * (t0 + t1)));
    let geom::Curve3::Circle(circle) = c.carrier() else {
        unreachable!()
    };
    let centre = circle.frame().origin();
    // The arc as two rational quadratic halves joined at a knot of
    // multiplicity two (C0 in its parameter), over [0, 2].
    let corner = |a: geom_core::Point3<f64>, b: geom_core::Point3<f64>| {
        let (u, v) = (a - centre, b - centre);
        let half = (u.dot(v) / (u.norm() * v.norm())).acos() / 2.0;
        centre + (u + v) * (0.5 / half.cos().powi(2))
    };
    let half_w = {
        let (u, v) = (p0 - centre, pm - centre);
        ((u.dot(v) / (u.norm() * v.norm())).acos() / 2.0).cos()
    };
    let kv =
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0], 2)
            .unwrap();
    let net = geom::NurbsCurve3::new(
        kv,
        vec![p0, corner(p0, pm), pm, corner(pm, p1), p1],
        vec![1.0, half_w, 1.0, half_w, 1.0],
    )
    .unwrap();
    body.set_edge_curve(
        arc,
        topo::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair,
                selector: geom_brep::CurveSelector::Witness(net.eval(1.0)),
            },
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(Arc::new(net))),
            param_start: 0.0,
            param_end: 2.0,
        },
        tol,
    )
    .expect("a spline with an interior C0 knot is accepted at rest");
    // Split off the knot then join: the carry spans the C0 knot that
    // the parent already spanned.
    let mut b = body.clone();
    b.split_edge(arc, 0.6, tol).unwrap();
    let joins = b.join_edges(band, tol).unwrap();
    assert_eq!(joins.len(), 1, "off the knot: joins");
    assert_eq!(
        certified(&b, joins[0].kept).params(),
        (0.0, 2.0),
        "the parent's interval"
    );
    // Split AT the knot: both children crease there, the vertex stays.
    let split = body.split_edge(arc, 1.0, tol).unwrap();
    assert!(
        !topo::joinable_vertices(&body, band)
            .unwrap()
            .contains(&split.vertex),
        "the knot's vertex is not joinable"
    );
    assert!(body.join_edges(band, tol).unwrap().is_empty(), "no join");
}
