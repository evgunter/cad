//! **A rim through a node, read as its vertex's star**: two unit
//! cylinder walls whose axes meet at right angles, `x`'s about `z` and a
//! rod's about `y`, nodes `±x̂`, where `x` ends its wall at a plane face
//! through both nodes. The node pass reads each operand's vertex there
//! as a star and classes every edge and face corner against the other's
//! material: each change of class is a germ, the section of one face
//! pair (the walls' four rays, the other wall's trace in a cap, two
//! caps' line), and no change at all is a point touch.
//!
//! The class: a rim is convex or reflex, its cap clear of the other wall
//! or crossed by it.
//!
//! - *a bore's square mouth* (crossed, convex): a brick less a rod, the
//!   mouth in the brick's face `z = 0`;
//! - *a rod's foot on a plate* (crossed, reflex), its complement near the
//!   node, so the two swap their tables;
//! - *a rod's end cut steeper than the ellipses* (crossed, convex), at
//!   `z = 2y`;
//! - *a rod on a slab as steep* (clear, reflex);
//! - *the steep-mouthed bore against a rod capped on the far side*: two
//!   rims with opposite gaps, which touch at the nodes alone;
//! - *the square mouth against a foot about `y`*, and *against a rod about
//!   `y` capped obliquely at `z = y/2`*, which shares no ray with the mouth
//!   and still crosses it.
//!
//! Each against a rod through, and capped at the meeting point either
//! side, every operation in both operand orders, as built and re-posed,
//! at the closed forms, with every rod's seams turned off the nodes and,
//! where the pose builds so, at them, as extruded. A seam at a node is
//! one more edge of the vertex there, or two, and the cell answers alike
//! off those edges; where a rim's vertex there would otherwise be joined
//! away, its seam keeps it, and a touch two such vertices make is their
//! vertex–vertex record. A touch at a node is two vertices on one point
//! key (DESIGN.md, the finished body: "two vertices it knows to be one
//! point share a point key"). Where only one operand has a vertex there
//! the touch carries no record; where both do, the sweep's vertex–vertex
//! contact of the two is carried too, a record of the result naming the
//! two vertices on that key
//! (`work/heldrecords/a-node-touch-is-recorded-by-whether-both-operands-have-a-vertex-there.md`).
//! Two rims touching across two solids leave each rim whole, and the
//! union records one edge–edge touch per node.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::common::germ_pair::{repose, repose_map, spin};
use crate::common::touch_union::only_curved_within_reach;
use geom_core::{Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{Body, BooleanResult};

/// The seam turn about each rod's own axis that keeps its seams off the
/// nodes. A turn of `0` puts them at the nodes, as extruded.
const OFF: f64 = 0.4;

thread_local! {
    /// The seam turn [`rod`] gives its rods.
    static PHI: core::cell::Cell<f64> = const { core::cell::Cell::new(OFF) };
}

/// The seam turn [`rod`] gives its rods now.
fn phi() -> f64 {
    PHI.with(core::cell::Cell::get)
}

/// Runs `f` with every rod's seams off the nodes and then at them,
/// telling it which (`true`: at them).
fn seams_off_and_at(f: impl Fn(bool)) {
    for (at, turn) in [(false, OFF), (true, 0.0)] {
        PHI.with(|p| p.set(turn));
        f(at);
    }
    PHI.with(|p| p.set(OFF));
}

/// What `f` builds with every rod's seams at the nodes, as extruded.
fn as_extruded<R>(f: impl FnOnce() -> R) -> R {
    PHI.with(|p| p.set(0.0));
    let out = f();
    PHI.with(|p| p.set(OFF));
    out
}

/// A unit rod about `z` over `z ∈ [z0, z1]`, its seam turned [`phi`].
fn rod(z0: f64, z1: f64) -> Body<f64> {
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let tol = Tol::witness();
    let lp = profile::circle(geom_core::Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol)
        .unwrap();
    let b = extrude(&p, Extrusion::straight(z1 - z0, ExtrudeSide::Along), tol)
        .unwrap()
        .body;
    spin(&b, Vec3::new(0.0, 0.0, 1.0), phi())
}

/// Turned to lie about `y`, `z ∈ [z0, z1]` going to `y ∈ [z0, z1]`.
fn across(b: &Body<f64>) -> Body<f64> {
    spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0)
}

/// The body a boolean built.
fn body(r: Result<BooleanResult<f64>, topo::BooleanError>, what: &str) -> Body<f64> {
    r.unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .body()
        .expect("a body")
        .body
        .clone()
        .into_body()
}

/// A finished axis-aligned brick.
fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        "brick",
        sweep::test_support::brick::<f64>(x, y, z, tol),
        tol,
    )
}

/// A slab `[−3,3]×[−9,9]×z` turned about `x` so its face `z = 0` is
/// `z = tan(a)·y`.
fn slab(z: (f64, f64), a: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        "slab",
        spin(
            &sweep::test_support::brick::<f64>((-3.0, 3.0), (-9.0, 9.0), z, tol),
            Vec3::new(1.0, 0.0, 0.0),
            a,
        ),
        tol,
    )
}

/// `b` finished.
fn fin(b: Body<f64>) -> topo::AtRestBody<f64> {
    finished("x", b, Tol::witness())
}

/// `[−3, 3]² × [0, 3]` less a unit rod about `z`.
fn square_mouth() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::subtract(
            &brick((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0)),
            &fin(rod(-1.0, 4.0)),
            tol,
        ),
        "mouth",
    )
}

/// A plate `[−3, 3]² × [−3, 0]` and a unit rod about `z` over `[0, 3]`.
fn foot() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::union(
            &brick((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0)),
            &fin(rod(0.0, 3.0)),
            tol,
        ),
        "foot",
    )
}

/// A slab with a face at `z = 2y` less a unit rod about `z`.
fn steep_mouth() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::subtract(&slab((0.0, 3.0), 2.0_f64.atan()), &fin(rod(-9.0, 9.0)), tol),
        "steep mouth",
    )
}

/// A unit rod about `z` above `z = 2y`, ended by the slab's far face.
fn steep_end() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::intersect(&slab((0.0, 3.0), 2.0_f64.atan()), &fin(rod(-9.0, 9.0)), tol),
        "steep end",
    )
}

/// A slab below `z = 2y`, `9` thick, and a unit rod about `z` standing
/// on it, sunk into it so no face of the two is glued.
fn steep_foot() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::union(
            &slab((-9.0, 0.0), 2.0_f64.atan()),
            &fin(body(
                topo::intersect(
                    &slab((-1.5, 3.0), 2.0_f64.atan()),
                    &fin(rod(-9.0, 9.0)),
                    tol,
                ),
                "sunk rod",
            )),
            tol,
        ),
        "steep foot",
    )
}

/// A foot about `y`: a plate `y ∈ [−2, 0]` and a rod about `y` over `[0, 4]`.
fn foot_y() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::union(
            &brick((-2.5, 2.5), (-2.0, 0.0), (-2.0, 2.0)),
            &fin(across(&rod(0.0, 4.0))),
            tol,
        ),
        "foot about y",
    )
}

/// A rod about `y` over `[−4, 4]` cut obliquely by `z = y/2`, keeping `z ≤ y/2`.
fn oblique_rod() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::intersect(
            &slab((-3.0, 0.0), 0.5_f64.atan()),
            &fin(across(&rod(-4.0, 4.0))),
            tol,
        ),
        "oblique rod",
    )
}

/// Whether every finding in `errs` is the census's cross-solid frontier
/// where the touch is recorded: a curved face of one solid within reach
/// of another's, and the two solids' pair left unexamined behind them.
fn across_solids(body: &topo::AtRestBody<f64>, errs: &[topo::ValidationError]) -> bool {
    use topo::EntityId::{Face, Solid};
    let solid = |f| body.solid_of_face(f);
    errs.iter().all(|e| match e {
        topo::ValidationError::CensusUndecidable {
            a: Face(a),
            b: Face(b),
            ..
        } => solid(*a).is_some() && solid(*a) != solid(*b),
        topo::ValidationError::CensusUndecidable {
            a: Solid(a),
            b: Solid(b),
            ..
        } => a != b,
        _ => false,
    })
}

/// One cell's answer: its solids (none where Empty), the valences of
/// the vertices on each node, off any seam's edges, whether tier 3′
/// answers only the cross-solid census frontier
/// (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`),
/// and its records, every one: vertex–vertex and edge–edge, by count;
/// and where the seams at the nodes change the valences or the records,
/// theirs ([`at_seams`]).
#[derive(Clone, Copy, Debug)]
struct Shape {
    solids: usize,
    valences: &'static [usize],
    frontier: bool,
    vertex_vertex: usize,
    edge_edge: usize,
    seamed: Option<Seamed>,
}

/// A cell's valences off the seams' edges and its vertex–vertex and
/// edge–edge records, with the seams at the nodes.
#[derive(Clone, Copy, Debug)]
struct Seamed {
    valences: &'static [usize],
    vertex_vertex: usize,
    edge_edge: usize,
}

const fn one(valences: &'static [usize]) -> Shape {
    Shape {
        solids: 1,
        valences,
        frontier: false,
        vertex_vertex: 0,
        edge_edge: 0,
        seamed: None,
    }
}

const fn two(valences: &'static [usize]) -> Shape {
    Shape {
        solids: 2,
        valences,
        frontier: true,
        vertex_vertex: 0,
        edge_edge: 0,
        seamed: None,
    }
}

const EMPTY: Shape = Shape {
    solids: 0,
    valences: &[],
    frontier: false,
    vertex_vertex: 0,
    edge_edge: 0,
    seamed: None,
};

/// `shape` with `n` vertex–vertex records: two vertices at a node, one
/// in each operand's star, that the sweep recorded touching and the
/// result keeps apart on one point key.
const fn vv(shape: Shape, n: usize) -> Shape {
    Shape {
        vertex_vertex: n,
        ..shape
    }
}

/// `shape` with these valences and vertex–vertex and edge–edge records
/// where the seams stand at the nodes: a rim's vertex there that the
/// seams-off result joins away stands, its seam leaving it (valence 2
/// off the seam), and where both operands then have a vertex at a node
/// the sweep's vertex–vertex contact of the two is carried
/// (`work/heldrecords/a-node-touch-is-recorded-by-whether-both-operands-have-a-vertex-there.md`).
const fn at_seams(shape: Shape, valences: &'static [usize], vv: usize, ee: usize) -> Shape {
    Shape {
        seamed: Some(Seamed {
            valences,
            vertex_vertex: vv,
            edge_edge: ee,
        }),
        ..shape
    }
}

/// A partner of `x`: its name, body, volume, the volume it shares with
/// `x`, and the shapes of `x ∪ y`, `x ∩ y`, `x ∖ y` and `y ∖ x` (either
/// order of `∪` and `∩` alike).
type Partner = (&'static str, Body<f64>, f64, f64, [Shape; 4]);

/// The rods about `y`: through, over `y ≥ 0` and over `y ≤ 0`, each with
/// what it shares and its shapes.
fn rods(shared: [f64; 3], shapes: [[Shape; 4]; 3]) -> Vec<Partner> {
    vec![
        (
            "a rod through",
            across(&rod(-4.0, 4.0)),
            8.0 * PI,
            shared[0],
            shapes[0],
        ),
        (
            "a rod over y ≥ 0",
            across(&rod(0.0, 4.0)),
            4.0 * PI,
            shared[1],
            shapes[1],
        ),
        (
            "a rod over y ≤ 0",
            across(&rod(-4.0, 0.0)),
            4.0 * PI,
            shared[2],
            shapes[2],
        ),
    ]
}

/// **Every operation of `x` (volume `vx`) against each partner**, both
/// operand orders, as built and re-posed: the volume at its closed form
/// (within the certified bracket), the shape, one point key on each
/// node, tier 3, and tier 3′ on the result's own records. `seams`: the
/// rods' seams stand at the nodes.
fn assert_class(what: &str, x: &Body<f64>, vx: f64, partners: Vec<Partner>, seams: bool) {
    let tol = Tol::witness();
    let place = repose_map();
    let direct = [Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0)];
    for (name, y, vy, shared, [u, i, xy, yx]) in partners {
        for (posed, x, y, nodes) in [
            ("as built", x.clone(), y.clone(), direct),
            (
                "re-posed",
                repose(x),
                repose(&y),
                direct.map(|n| place.transform_point(n)),
            ),
        ] {
            let (x, y) = (fin(x), fin(y));
            for (op, r, want, shape) in [
                ("x ∪ y", topo::union(&x, &y, tol), vx + vy - shared, u),
                ("y ∪ x", topo::union(&y, &x, tol), vx + vy - shared, u),
                ("x ∩ y", topo::intersect(&x, &y, tol), shared, i),
                ("y ∩ x", topo::intersect(&y, &x, tol), shared, i),
                ("x ∖ y", topo::subtract(&x, &y, tol), vx - shared, xy),
                ("y ∖ x", topo::subtract(&y, &x, tol), vy - shared, yx),
            ] {
                let at = if seams {
                    "seams at the nodes"
                } else {
                    "seams off"
                };
                let cut = format!("{what} (x), {name} (y), {at}, {posed}, {op}");
                let shape = match shape.seamed {
                    Some(s) if seams => Shape {
                        valences: s.valences,
                        vertex_vertex: s.vertex_vertex,
                        edge_edge: s.edge_edge,
                        ..shape
                    },
                    _ => shape,
                };
                assert_cell(r, want, shape, nodes, &cut);
            }
        }
    }
}

fn assert_cell(
    r: Result<BooleanResult<f64>, topo::BooleanError>,
    want: f64,
    shape: Shape,
    nodes: [Point3<f64>; 2],
    cut: &str,
) {
    let tol = Tol::witness();
    let out = match r {
        Ok(BooleanResult::Body(out)) => out,
        Ok(BooleanResult::Empty) if shape.solids == 0 => return,
        other => panic!("{cut}: builds, got {other:?}"),
    };
    let body = &out.body;
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    assert!(
        (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
        "{cut}: volume {} ± {}, want {want}",
        m.enclosure.volume,
        m.enclosure.volume_pad
    );
    assert_eq!(body.solids().count(), shape.solids, "{cut}: its solids");
    // A seam is an edge between two faces of one carrier; its edges are
    // left out.
    let carrier = |he| {
        body.get_face(body.face_of_half_edge(he).unwrap())
            .unwrap()
            .surface
    };
    let valence = |v| {
        body.half_edges()
            .filter(|&(k, h)| h.start == v && carrier(k) != carrier(body.mate(k).unwrap()))
            .count()
    };
    for n in nodes {
        let on: Vec<_> = body
            .vertex_points()
            .filter(|(_, p)| (*p - n).norm() < 1e-9)
            .map(|(v, _)| v)
            .collect();
        let mut got: Vec<usize> = on.iter().map(|&v| valence(v)).collect();
        got.sort_unstable();
        assert_eq!(got, shape.valences, "{cut}: the vertices on the node {n:?}");
        let keys: std::collections::BTreeSet<_> = body
            .vertices()
            .filter(|(v, _)| on.contains(v))
            .map(|(_, v)| v.point)
            .collect();
        assert!(
            keys.len() <= 1,
            "{cut}: the node's vertices share one point key"
        );
    }
    let (mut vertex_vertex, mut edge_edge) = (0, 0);
    for c in out.contacts().rows() {
        match c.record.kind() {
            topo::ContactKind::VertexVertex(..) => vertex_vertex += 1,
            topo::ContactKind::EdgeEdge(..) => edge_edge += 1,
            other => panic!("{cut}: no record of this kind: {other:?}"),
        }
    }
    assert_eq!(
        (vertex_vertex, edge_edge),
        (shape.vertex_vertex, shape.edge_edge),
        "{cut}: its vertex–vertex and edge–edge records"
    );
    let three = topo::validate_geometric(body, tol);
    assert!(three.is_ok(), "{cut}: tier 3: {three:?}");
    match topo::validate_pseudomanifold(body, out.contacts(), tol) {
        Ok(_) => assert!(
            !shape.frontier,
            "{cut}: tier 3′ reads the frontier's pairs now"
        ),
        Err(e) => assert!(
            shape.frontier && (only_curved_within_reach(body, &e) || across_solids(body, &e)),
            "{cut}: tier 3′ on its own records: {e:?}"
        ),
    }
}

/// **The trace is the rod's seam**, where the rods about `y` are as
/// extruded and the seam lies in `x`'s cap `z = 0`: in every operation,
/// both orders, the straight edges leaving each node along `±ŷ` are as
/// many as with the seams off, where the node mints the trace. One more
/// would be a trace minted beside the seam, one fewer a trace lost.
fn assert_trace_is_the_seam(what: &str, x: fn() -> Body<f64>) {
    let rods = [
        ("a rod through", (-4.0, 4.0)),
        ("a rod over y ≥ 0", (0.0, 4.0)),
        ("a rod over y ≤ 0", (-4.0, 0.0)),
    ];
    for (name, (y0, y1)) in rods {
        let off = straight_along_y(&x(), &across(&rod(y0, y1)));
        let at = as_extruded(|| straight_along_y(&x(), &across(&rod(y0, y1))));
        assert!(
            off.iter().any(|(_, c)| c.iter().any(|&k| k > 0)),
            "{what}, {name}: some result keeps a trace edge at a node"
        );
        for ((cell, off), (_, at)) in off.iter().zip(&at) {
            assert_eq!(
                at, off,
                "{what}, {name}, {cell}: the straight edges along ±ŷ at each node, \
                 seams at the nodes against seams off"
            );
        }
    }
}

/// Per cell of [`every_op`] as built, the straight edges leaving each
/// node along `+ŷ` and `−ŷ`: an edge whose chord from the node runs
/// along `±ŷ`, which an arc tangent to `ŷ` there does not.
fn straight_along_y(x: &Body<f64>, y: &Body<f64>) -> Vec<(String, [usize; 4])> {
    let mut out = Vec::new();
    for (cell, r) in every_op(x, y) {
        if !cell.starts_with("as built") {
            continue;
        }
        let counts = match r {
            Ok(BooleanResult::Body(built)) => {
                let body = &built.body;
                let points: std::collections::BTreeMap<_, _> = body.vertex_points().collect();
                let along = |n: Point3<f64>, dy: f64| {
                    body.half_edges()
                        .filter(|&(k, h)| {
                            let end = body.get_half_edge(body.mate(k).unwrap()).unwrap().start;
                            (points[&h.start] - n).norm() < 1e-9
                                && ((points[&end] - n).normalize() - Vec3::new(0.0, dy, 0.0)).norm()
                                    < 1e-9
                        })
                        .count()
                };
                let (p, m) = (Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0));
                [along(p, 1.0), along(p, -1.0), along(m, 1.0), along(m, -1.0)]
            }
            Ok(BooleanResult::Empty) => [0; 4],
            Err(e) => panic!("{cell}: builds, got {e:?}"),
        };
        out.push((cell, counts));
    }
    out
}

/// **A bore's square mouth** (`108 − 3π`, mouth at `z = 0`), crossed and
/// convex. With the rod through: `∪` is one solid touching itself, the
/// arcs' corner and the rod's trace in the brick's face two valence-2
/// vertices on one point key; `∩` two solids, valence 3 each (the mouth
/// arc tied with the trace, and an arc), on one key; mouth `∖` rod valence
/// 4; rod `∖` mouth valence 6, two tied corners. They share `3π − 8/3`:
/// the rod's half in the brick less the half bicylinder the bore takes.
/// With the seams at the nodes the rod's seam lies in the brick's face
/// along the trace and is the trace ([`assert_trace_is_the_seam`]); the
/// rod's vertex there carries its vertex–vertex record where the mouth's
/// stands beside it, and `∪` touches itself there at tier 3′.
#[test]
fn a_bores_square_mouth_through_the_nodes_builds() {
    let s = 3.0 * PI - 8.0 / 3.0;
    let capped = [one(&[5]), one(&[3]), one(&[3]), one(&[5])];
    seams_off_and_at(|seams| {
        assert_class(
            "the square mouth",
            &square_mouth(),
            108.0 - 3.0 * PI,
            rods(
                [s, s / 2.0, s / 2.0],
                [
                    [
                        at_seams(one(&[2, 2]), &[2, 2], 2, 0),
                        at_seams(two(&[3, 3]), &[3, 3], 2, 0),
                        one(&[4]),
                        one(&[6]),
                    ],
                    capped,
                    capped,
                ],
            ),
            seams,
        );
        if seams {
            assert_trace_is_the_seam("the square mouth", square_mouth);
        }
    });
}

/// **A rod's foot on a plate** (`108 + 3π`), crossed and reflex: near the
/// node the complement of the mouth, so the two swap their tables. With
/// the rod through: `∪` valence 4; `∩` valence 6, two tied corners; post
/// `∖` rod two solids, the post's arcs' corner and the plate's trace two
/// valence-2 vertices on one key; rod `∖` post two solids, valence 3
/// each, tied. They share `3π + 8/3`. With the seams at the nodes the
/// rod's seam is the trace in the plate's face, as at the mouth, and the
/// two-solid touches carry their vertex–vertex records.
#[test]
fn a_rods_foot_on_a_plate_through_the_nodes_builds() {
    let s = 3.0 * PI + 8.0 / 3.0;
    let capped = [one(&[3]), one(&[5]), one(&[5]), one(&[3])];
    seams_off_and_at(|seams| {
        assert_class(
            "the foot",
            &foot(),
            108.0 + 3.0 * PI,
            rods(
                [s, s / 2.0, s / 2.0],
                [
                    [
                        one(&[4]),
                        one(&[6]),
                        at_seams(two(&[2, 2]), &[2, 2], 2, 0),
                        at_seams(two(&[3, 3]), &[3, 3], 2, 0),
                    ],
                    capped,
                    capped,
                ],
            ),
            seams,
        );
        if seams {
            assert_trace_is_the_seam("the foot", foot);
        }
    });
}

/// **A rod's end cut steeper than the ellipses** (`3√5·π`, at `z = 2y`),
/// crossed and convex: the rod about `y` cuts the end in a curve tangent
/// to its rim. With the rod through `∪` valence 6, `∩` 4, end `∖` rod two
/// solids valence 3 each, rod `∖` end two solids on valence-2 corners on
/// one key. Any plane through the axes' meeting point halves the
/// bicylinder: `8/3` through, and `1/3` and `7/3` with the rod over
/// `y ≥ 0` and `y ≤ 0`. With the seams at the nodes the end's seam and
/// the half of its rim on the high side leave into one sector (the
/// orbit's order, `vtxfac::site_fan`), and the differences with the rod
/// through, two vertices at each node, carry their vertex–vertex record.
#[test]
fn a_rods_steep_end_through_the_nodes_builds() {
    seams_off_and_at(|seams| {
        assert_class(
            "the steep end",
            &steep_end(),
            3.0 * 5.0_f64.sqrt() * PI,
            rods(
                [8.0 / 3.0, 1.0 / 3.0, 7.0 / 3.0],
                [
                    [
                        one(&[6]),
                        one(&[4]),
                        at_seams(two(&[3, 3]), &[3, 3], 2, 0),
                        at_seams(two(&[2, 2]), &[2, 2], 2, 0),
                    ],
                    [one(&[5]), one(&[3]), one(&[5]), one(&[3])],
                    [
                        one(&[7]),
                        one(&[5]),
                        vv(two(&[3, 4]), 2),
                        vv(two(&[2, 3]), 2),
                    ],
                ],
            ),
            seams,
        );
    });
}

/// **A rod on a slab as steep** (`972 + 3√5·π`), clear and reflex: no
/// trace, rays only. Its wall reaches the two rays on the slab's high
/// side, which the rod's wall crosses into its material, so `∩` is a
/// corner of two arcs (valence 2), as is rod `∖` foot; `∪` and foot `∖`
/// rod valence 4. They share `4π + 8/3` through (the plane halves the
/// rod), `4π` over `y ≥ 0`, where the rod lies in the foot and touches
/// its rim at the nodes alone, and `8/3` over `y ≤ 0`. The touch: no
/// germ, no vertex left on a node, and foot `∖` rod records the two
/// rims' edge–edge touches. With the seams at the nodes each rim keeps
/// its seam's vertex there: the foot's in `∪`, the rod's in `∩`, and in
/// foot `∖` rod both, a vertex–vertex record each. That last body's
/// self-touch is a lune with a mouth on each sheet: past the edge where
/// each of its two walls ends, the other runs on.
#[test]
fn a_rod_on_a_steep_slab_through_the_nodes_builds() {
    let inside = Shape {
        solids: 1,
        valences: &[],
        frontier: false,
        vertex_vertex: 0,
        edge_edge: 2,
        seamed: None,
    };
    seams_off_and_at(|seams| {
        assert_class(
            "the steep foot",
            &steep_foot(),
            972.0 + 3.0 * 5.0_f64.sqrt() * PI,
            rods(
                [4.0 * PI + 8.0 / 3.0, 4.0 * PI, 8.0 / 3.0],
                [
                    [one(&[4]), one(&[2]), one(&[4]), one(&[2])],
                    [
                        at_seams(one(&[]), &[2], 0, 0),
                        at_seams(one(&[]), &[2], 0, 0),
                        at_seams(inside, &[2, 2], 2, 0),
                        EMPTY,
                    ],
                    [one(&[4]), one(&[4]), one(&[6]), one(&[2])],
                ],
            ),
            seams,
        );
    });
}

/// **Two rims with opposite gaps touch at the nodes alone.** The bore
/// whose mouth is cut at `z = 2y` (`324 − 3√5·π`) against a rod over
/// `y ≥ 0`: no ray is left to both walls and the partner's wall crosses
/// neither cap, so no germ leaves either node. `∪` is the two solids, each
/// rim joined back across the node, with one edge–edge record per node;
/// `∩` is Empty; each `∖` returns its operand. With the seams at the
/// nodes each rim keeps its seam's vertex there, and the union's touch is
/// the two vertices' vertex–vertex record.
#[test]
fn two_rims_with_opposite_gaps_touch_at_the_nodes() {
    let union = Shape {
        solids: 2,
        valences: &[],
        frontier: true,
        vertex_vertex: 0,
        edge_edge: 2,
        seamed: None,
    };
    let operand = at_seams(one(&[]), &[2], 0, 0);
    seams_off_and_at(|seams| {
        assert_class(
            "the steep mouth",
            &steep_mouth(),
            324.0 - 3.0 * 5.0_f64.sqrt() * PI,
            vec![(
                "a rod over y ≥ 0",
                across(&rod(0.0, 4.0)),
                4.0 * PI,
                0.0,
                [at_seams(union, &[2, 2], 2, 0), EMPTY, operand, operand],
            )],
            seams,
        );
    });
}

/// **The square mouth and the foot against a foot about `y`, and against
/// a rod capped obliquely.** The foot about `y` (a plate
/// `[−2.5, 2.5] × [−2, 0] × [−2, 2]` and a rod over `y ≥ 0`, `40 + 4π`)
/// shares `20 + π/2 − 4/3` with the mouth: the plate's part in the brick
/// less the bore, and a quarter of the rod's half less a quarter
/// bicylinder; and `20 + 5π/2 + 4/3` with the foot: the plates' common
/// part, the rod's half under the plate, the post's half in the other
/// plate, and a quarter bicylinder. The oblique rod (`z ≤ y/2`, `4π`)
/// reaches neither ray the mouth's wall does, yet each cap is crossed by
/// the other's wall, so the node is no touch: every operation builds at
/// valence 4. It shares `3π/2 − 5/3` with the mouth and `3π/2 + 5/3` with
/// the foot. With the seams at the nodes each rod's seam lies in the
/// other part's cap, and every cell answers as with them off.
#[test]
fn the_square_mouth_and_the_foot_against_a_foot_and_an_oblique_cap_build() {
    seams_off_and_at(|seams| {
        assert_class(
            "the square mouth",
            &square_mouth(),
            108.0 - 3.0 * PI,
            vec![
                (
                    "a foot about y",
                    foot_y(),
                    40.0 + 4.0 * PI,
                    20.0 + PI / 2.0 - 4.0 / 3.0,
                    [
                        vv(one(&[3, 3]), 2),
                        vv(two(&[3, 3]), 2),
                        one(&[4]),
                        one(&[8]),
                    ],
                ),
                (
                    "an obliquely capped rod",
                    oblique_rod(),
                    4.0 * PI,
                    1.5 * PI - 5.0 / 3.0,
                    [one(&[4]); 4],
                ),
            ],
            seams,
        );
        assert_class(
            "the foot",
            &foot(),
            108.0 + 3.0 * PI,
            vec![
                (
                    "a foot about y",
                    foot_y(),
                    40.0 + 4.0 * PI,
                    20.0 + 2.5 * PI + 4.0 / 3.0,
                    [
                        one(&[4]),
                        one(&[8]),
                        vv(two(&[3, 3]), 2),
                        vv(two(&[3, 3]), 2),
                    ],
                ),
                (
                    "an obliquely capped rod",
                    oblique_rod(),
                    4.0 * PI,
                    1.5 * PI + 5.0 / 3.0,
                    [one(&[4]); 4],
                ),
            ],
            seams,
        );
    });
}

/// **A mouth and a foot cut at `z = y/2`**, shallower than the ellipses,
/// through the nodes: the rim leaves into the sectors about `±ŷ`, and with
/// the seams at the nodes the rod about `y`'s seam leaves into them too,
/// on the side of the cap the sweep read where it split the seam at the
/// node (`reduce::LineSides`). The mouth (`324 − 3√5·π/2`) shares
/// `4π − 8/3` with the rod through, its half on the slab's side less half
/// the bicylinder; the foot (`972 + 3√5·π/2`) shares `4π + 8/3`, the same
/// half and the other half of the bicylinder. Each answers as the square
/// mouth and the foot do. With the seams at the nodes the rod's seam is
/// its vertex at each node, so each touch there is two vertices and their
/// vertex–vertex record, and tier 3′ reads the mouth `∪` rod's self-touch
/// across the seam.
#[test]
fn a_mouth_and_a_foot_at_half_slope_through_the_nodes_build() {
    let half = 0.5_f64.atan();
    let r5 = 5.0_f64.sqrt();
    seams_off_and_at(|seams| {
        for (what, x, vx, shared, shapes) in [
            (
                "a mouth at z = y/2",
                mouth_at(half, phi()),
                324.0 - 1.5 * r5 * PI,
                4.0 * PI - 8.0 / 3.0,
                [
                    at_seams(one(&[2, 2]), &[2, 2], 2, 0),
                    at_seams(two(&[3, 3]), &[3, 3], 2, 0),
                    one(&[4]),
                    one(&[6]),
                ],
            ),
            (
                "a foot at z = y/2",
                foot_at(half, phi()),
                972.0 + 1.5 * r5 * PI,
                4.0 * PI + 8.0 / 3.0,
                [
                    one(&[4]),
                    one(&[6]),
                    at_seams(two(&[2, 2]), &[2, 2], 2, 0),
                    at_seams(two(&[3, 3]), &[3, 3], 2, 0),
                ],
            ),
        ] {
            assert_class(
                what,
                &x,
                vx,
                vec![(
                    "a rod through",
                    across(&rod(-4.0, 4.0)),
                    8.0 * PI,
                    shared,
                    shapes,
                )],
                seams,
            );
        }
    });
}

/// A rod about `z` over `[−9, 9]`, its seam turned `phi`.
fn rod_phi(phi: f64) -> Body<f64> {
    spin(&rod(-9.0, 9.0), Vec3::new(0.0, 0.0, 1.0), phi - self::phi())
}

/// A bore whose mouth is the slab's face `z = tan(a)·y`.
fn mouth_at(a: f64, phi: f64) -> Body<f64> {
    body(
        topo::subtract(&slab((0.0, 3.0), a), &fin(rod_phi(phi)), Tol::witness()),
        "mouth at",
    )
}

/// A rod about `z` ended at the slab's face `z = tan(a)·y`.
fn end_at(a: f64, phi: f64) -> Body<f64> {
    body(
        topo::intersect(&slab((0.0, 3.0), a), &fin(rod_phi(phi)), Tol::witness()),
        "end at",
    )
}

/// A rod about `z` standing on a slab whose face is `z = tan(a)·y`.
fn foot_at(a: f64, phi: f64) -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::union(
            &slab((-9.0, 0.0), a),
            &fin(body(
                topo::intersect(&slab((-1.5, 3.0), a), &fin(rod_phi(phi)), tol),
                "sunk",
            )),
            tol,
        ),
        "foot at",
    )
}

/// A rod about `y` over `[−4, 4]` (seam turn `phi`) kept below (`below`)
/// or above the plane `z' = o` of a slab turned by `a`.
fn rod_y_cut(a: f64, o: f64, below: bool, phi: f64) -> Body<f64> {
    let tol = Tol::witness();
    let r = across(&spin(
        &rod(-4.0, 4.0),
        Vec3::new(0.0, 0.0, 1.0),
        phi - self::phi(),
    ));
    let s = if below {
        slab((-3.0, o), a)
    } else {
        slab((o, 3.0), a)
    };
    body(topo::intersect(&s, &fin(r), tol), "rod y cut")
}

/// Every operation of `x` and `y`, both orders, as built and re-posed,
/// each named by its pose and order.
fn every_op(
    x: &Body<f64>,
    y: &Body<f64>,
) -> Vec<(String, Result<BooleanResult<f64>, topo::BooleanError>)> {
    let tol = Tol::witness();
    let mut out = Vec::new();
    for (posed, x, y) in [
        ("as built", x.clone(), y.clone()),
        ("re-posed", repose(x), repose(y)),
    ] {
        let (x, y) = (fin(x), fin(y));
        for (op, r) in [
            ("x ∪ y", topo::union(&x, &y, tol)),
            ("y ∪ x", topo::union(&y, &x, tol)),
            ("x ∩ y", topo::intersect(&x, &y, tol)),
            ("y ∩ x", topo::intersect(&y, &x, tol)),
            ("x ∖ y", topo::subtract(&x, &y, tol)),
            ("y ∖ x", topo::subtract(&y, &x, tol)),
        ] {
            out.push((format!("{posed}, {op}"), r));
        }
    }
    out
}

/// The operand `x` is in a cell [`every_op`] names.
fn x_is(cell: &str) -> topo::Operand {
    if cell.ends_with("x ∪ y") || cell.ends_with("x ∩ y") || cell.ends_with("x ∖ y") {
        topo::Operand::A
    } else {
        topo::Operand::B
    }
}

/// **Two caps on one plane at a node refuse by name.** An end, a mouth
/// and a foot whose face is `z = y/2`, against a rod about `y` cut by
/// that same plane on either side: the caps' normals are parallel, read
/// before their line is formed (`geom_brep::directions_parallel`), and
/// every cell refuses `NodeUnbuilt(CoplanarCaps)`. The same rod's cap
/// `0.3` zeros off that plane meets the end's rim within the band: the
/// sweep escalates `VertexOnVertex` on a margin it read, or the two rims
/// read through the node and the caps refuse as one plane. At the
/// default ε every cell escalates; at 1e-6 and 1e-12 the cells as built
/// refuse as one plane and the re-posed ones escalate. With every seam at
/// the nodes the rod's seam meets the end's rim within the band, on a run
/// along the cap's plane to the seam's end: that end's meeting (C5's end
/// rule), so every cell reads on to the caps and refuses as one plane. Since PR
/// 9336 built C5's end rule (agree or escalate, `[ev]` PR 9359), at
/// 1e-12 with the seams off the nodes the three cells as built with the
/// rod first escalate `Crossing(OnEdge)` on the end's chord in the band
/// instead (`geom_brep::SpanRead::EndChord`, margin `1.0002e-12` against the
/// `1e-12` zero). Never a margin read from a line that is not there.
#[test]
fn two_caps_on_one_plane_at_a_node_refuse_by_name() {
    let tol = Tol::witness();
    let half = 0.5_f64.atan();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    for (what, x) in [
        ("an end", end_at(half, OFF)),
        ("a mouth", mouth_at(half, OFF)),
        ("a foot", foot_at(half, OFF)),
    ] {
        for (side, below) in [("below", true), ("above", false)] {
            for (cell, r) in every_op(&x, &rod_y_cut(half, 0.0, below, OFF)) {
                assert!(
                    matches!(
                        r,
                        Err(topo::BooleanError::NodeUnbuilt {
                            why: topo::NodeWhy::CoplanarCaps,
                            ..
                        })
                    ),
                    "{what} against a rod cut {side} on its plane, {cell}: got {r:?}"
                );
            }
        }
    }
    seams_off_and_at(|seams| {
        let near = rod_y_cut(half, 0.3 * zero, true, phi());
        for (cell, r) in every_op(&end_at(half, phi()), &near) {
            let read = match &r {
                Err(topo::BooleanError::NodeUnbuilt {
                    why: topo::NodeWhy::CoplanarCaps,
                    ..
                }) => true,
                Err(e) => e.escalated().is_some_and(|(decision, diag)| {
                    let on_edge = topo::BooleanDecision::Crossing(topo::CrossingDecision::OnEdge);
                    let want = topo::BooleanDecision::VertexOnVertex;
                    let said = format!("{diag:?}");
                    // Since PR 9336 (C5's end rule), at 1e-12 the three
                    // cells as built with the rod first (`y ∪ x`, `y ∩ x`,
                    // `y ∖ x`), their seams off the nodes, read the rod's end
                    // chord in the band first and escalate on it.
                    let end_chord = !seams
                        && tol.eps() == test_utils::least_eps()
                        && ["as built, y ∪ x", "as built, y ∩ x", "as built, y ∖ x"]
                            .contains(&cell.as_str())
                        && decision == on_edge
                        && said.contains(geom_brep::SpanRead::EndChord.key());
                    !seams && (decision == want || end_chord) && !said.contains("Invalid")
                }),
                Ok(_) => false,
            };
            assert!(
                read,
                "an end against a cap 0.3 zeros off its plane, seams at the nodes {seams}, \
                 {cell}: got {r:?}"
            );
        }
    });
}

/// **A corner at a node refuses by name.** A half rod (a rod about `z`
/// over `[0, 2]` kept to `y ≤ 0`) has at each node a vertex of its wall,
/// its cap and its flat side: two plane faces, and against a rod about
/// `y` through every cell refuses `NodeUnbuilt(Corner)`, naming the half
/// rod in either order.
#[test]
fn a_corner_at_a_node_refuses_by_name() {
    let tol = Tol::witness();
    let half_rod = body(
        topo::intersect(
            &brick((-3.0, 3.0), (-3.0, 0.0), (-1.0, 3.0)),
            &fin(rod(0.0, 2.0)),
            tol,
        ),
        "the half rod",
    );
    for (cell, r) in every_op(&half_rod, &across(&rod(-4.0, 4.0))) {
        let named = x_is(&cell);
        assert!(
            matches!(
                r,
                Err(topo::BooleanError::NodeUnbuilt {
                    why: topo::NodeWhy::Corner(operand),
                    ..
                }) if operand == named
            ),
            "the half rod, {cell}: naming {named:?}, got {r:?}"
        );
    }
}

/// **The steep foot `0.9` zeros off the node answers by operand order**
/// against the obliquely capped rod
/// (`work/tang/a-seam-near-a-node-on-a-rim-refuses-by-sweep-order.md`):
/// the foot's rim passes within the zero of the node and the rod's cap
/// within the band of the foot's rim, and the sweep raises whichever it
/// reads first. With the foot first every cell escalates
/// `VertexOnVertex`; with the rod first every cell builds. With every
/// seam at the nodes the rod's seam meets the foot's rim within the band,
/// on a run along the foot's rim plane to the seam's end: that end's
/// meeting (C5's end rule), and every cell builds in either order, the
/// volumes those the rod first builds with its seams off the nodes.
/// Pinned as found.
#[test]
fn the_steep_foot_off_the_node_answers_by_operand_order() {
    fn volume(b: &impl topo::FinishedBody<Scalar = f64>) -> (f64, f64) {
        let tol = Tol::witness();
        let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap();
        (m.enclosure.volume, m.enclosure.volume_pad)
    }
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    let lift = geom_core::Affine3::from_parts(
        geom_core::Affine3::<f64>::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            0.0,
        )
        .linear,
        Vec3::new(0.0, 0.0, 0.9 * zero),
    );
    let lifted = || {
        topo::transform_rigid(&steep_foot(), &geom_core::test_support::rigid(&lift, tol)).unwrap()
    };
    let built = |op: &str, r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(BooleanResult::Body(out)) => volume(&out.body),
        other => panic!("{op}: builds, got {other:?}"),
    };
    let alike = |what: &str, (a, pa): (f64, f64), (b, pb): (f64, f64)| {
        assert!(
            (a - b).abs() <= pa + pb + 1e-9,
            "{what}: {a} ± {pa} against {b} ± {pb}"
        );
    };
    let (x, y) = as_extruded(|| (fin(lifted()), fin(oblique_rod())));
    let (foot, rod) = (volume(&x), volume(&y));
    let extruded = [
        ("foot ∪ rod", topo::union(&x, &y, tol)),
        ("rod ∪ foot", topo::union(&y, &x, tol)),
        ("foot ∩ rod", topo::intersect(&x, &y, tol)),
        ("rod ∩ foot", topo::intersect(&y, &x, tol)),
        ("foot ∖ rod", topo::subtract(&x, &y, tol)),
        ("rod ∖ foot", topo::subtract(&y, &x, tol)),
    ]
    .map(|(op, r)| (op, built(&format!("{op}, as extruded"), r)));
    // The volumes are one body's: union and intersection add to the two
    // operands, and each difference is an operand less the intersection.
    let [(_, union), _, (_, common), _, (_, foot_less), (_, rod_less)] = extruded;
    alike(
        "union and intersection, as extruded, against foot and rod",
        (union.0 + common.0, union.1 + common.1),
        (foot.0 + rod.0, foot.1 + rod.1),
    );
    alike(
        "foot ∖ rod and foot ∩ rod against the foot, as extruded",
        (foot_less.0 + common.0, foot_less.1 + common.1),
        foot,
    );
    alike(
        "rod ∖ foot and foot ∩ rod against the rod, as extruded",
        (rod_less.0 + common.0, rod_less.1 + common.1),
        rod,
    );
    let (x, y) = (fin(lifted()), fin(oblique_rod()));
    for (k, (op, r, foot_first)) in [
        ("foot ∪ rod", topo::union(&x, &y, tol), true),
        ("rod ∪ foot", topo::union(&y, &x, tol), false),
        ("foot ∩ rod", topo::intersect(&x, &y, tol), true),
        ("rod ∩ foot", topo::intersect(&y, &x, tol), false),
        ("foot ∖ rod", topo::subtract(&x, &y, tol), true),
        ("rod ∖ foot", topo::subtract(&y, &x, tol), false),
    ]
    .into_iter()
    .enumerate()
    {
        if foot_first {
            assert!(
                matches!(
                    r.as_ref().err().and_then(topo::BooleanError::escalated),
                    Some((topo::BooleanDecision::VertexOnVertex, _))
                ),
                "{op}: the foot first escalates, got {r:?}"
            );
        } else {
            // The rod first builds the volumes built as extruded.
            let (_, as_extruded) = extruded[k];
            alike(op, built(&format!("{op}: the rod first"), r), as_extruded);
        }
    }
}

/// **Two rims tangent at a node refuse by name**: the square mouth, the
/// end and the foot against a rod about `y` cut lengthwise by
/// `x − z = 1`, whose rim through `+x̂` is the ruling along `ŷ`, refuse
/// `TangentRims`, naming the cut rod, whose rim is straight. Every
/// operation, both orders, as built and re-posed: each names the cut rod
/// in either order.
#[test]
fn tangent_rims_at_a_node_refuse_by_name() {
    use topo::NodeWhy::TangentRims;
    let tol = Tol::witness();
    let cut_lengthwise = body(
        topo::intersect(
            &finished(
                "the half-space",
                spin(
                    &sweep::test_support::brick::<f64>(
                        (-9.0, 0.5_f64.sqrt()),
                        (-9.0, 9.0),
                        (-9.0, 9.0),
                        tol,
                    ),
                    Vec3::new(0.0, 1.0, 0.0),
                    PI / 4.0,
                ),
                tol,
            ),
            &fin(across(&rod(-4.0, 4.0))),
            tol,
        ),
        "the rod cut lengthwise",
    );
    let cases = [
        ("the square mouth", square_mouth()),
        ("a rod's square end", end_at(0.0, OFF)),
        ("the foot", foot()),
    ];
    for (what, x) in cases {
        for (cell, r) in every_op(&x, &cut_lengthwise) {
            let named = x_is(&cell).other();
            let why = match &r {
                Err(topo::BooleanError::NodeUnbuilt { why, .. }) => Some(*why),
                _ => None,
            };
            assert_eq!(
                why,
                Some(TangentRims(Some(named))),
                "{what}, the rod cut lengthwise, {cell}: got {r:?}"
            );
        }
    }
}

/// **A seam near a node beside a rim answers alike in either operand
/// order**, and never ends in a kernel fault. The steep end's own seam,
/// and the rod about `y`'s against the mouth and the foot cut at
/// `z = y/2` and at `z = 0` (where at the node it lies along the trace),
/// each turned `k` zeros of the band about its axis, so it
/// passes that far from the node: at it, in band of it, and just past the
/// band, either side. `∪` and `∩` build in both orders or refuse in both
/// with one kind of refusal, and where both build they stand at one
/// volume; no cell of any operation is a kernel fault. Listed apart: the
/// rod's seam past the zero and within ten of it, in band both of passing
/// through the node and of lying in the cap's plane, where each order
/// escalates the reading it reaches first: `VertexOnVertex` with the
/// rim's operand first and `VertexOnCurvedFace` with the rod first at
/// `z = y/2`; at `z = 0`, from one zero off to ten either side,
/// `VertexOnVertex` (to four zeros) or `Containment` (past them) with the
/// rim's operand first and, with the rod first, `EdgeEnd` on the cap's
/// plane where the rod's end lies in the band's gap of it (read as its
/// vertex's since PR 10851; the square mouth at every ε, the foot at the
/// default ε) and `Crossing(OnEdge)` where the foot's crossing is read
/// first (`work/tang/a-seam-near-a-node-on-a-rim-refuses-by-sweep-order.md`).
#[test]
fn a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    let half = 0.5_f64.atan();
    let kind = |e: &topo::BooleanError| match e.escalated() {
        Some((decision, _)) => format!("{decision:?}"),
        None => format!("{:?}", e.kind()),
    };
    let volume = |r: &Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(BooleanResult::Body(out)) => {
            let m =
                topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap();
            Some((m.enclosure.volume, m.enclosure.volume_pad))
        }
        _ => None,
    };
    let rod_y = |turn: f64| {
        across(&spin(
            &rod(-4.0, 4.0),
            Vec3::new(0.0, 0.0, 1.0),
            turn - phi(),
        ))
    };
    let mut unlike = Vec::new();
    for k in [0.0, 0.3, 0.9, 3.0, 12.0, 40.0, -0.9, -12.0] {
        let turn = k * zero;
        for (what, x, y) in [
            ("the steep end", end_at(2.0_f64.atan(), turn), rod_y(OFF)),
            ("a mouth at z = y/2", mouth_at(half, OFF), rod_y(turn)),
            ("a foot at z = y/2", foot_at(half, OFF), rod_y(turn)),
            ("the square mouth", mouth_at(0.0, OFF), rod_y(turn)),
            ("the foot", foot_at(0.0, OFF), rod_y(turn)),
        ] {
            let (x, y) = (fin(x), fin(y));
            let cut = format!("{what}, its seam {k} zeros off the node");
            for (op, ab, ba) in [
                ("∪", topo::union(&x, &y, tol), topo::union(&y, &x, tol)),
                (
                    "∩",
                    topo::intersect(&x, &y, tol),
                    topo::intersect(&y, &x, tol),
                ),
                (
                    "∖",
                    topo::subtract(&x, &y, tol),
                    topo::subtract(&y, &x, tol),
                ),
            ] {
                for r in [&ab, &ba] {
                    assert!(
                        !r.as_ref().is_err_and(|e| e.refusal().is_err()),
                        "{cut}, {op}: a kernel fault: {r:?}"
                    );
                }
                if op == "∖" {
                    continue;
                }
                let kinds = [&ab, &ba].map(|r| r.as_ref().err().map(kind));
                // Since PR 10851 the rod's end in the band's gap of the cap's
                // plane is read as its vertex's, `EdgeEnd` on that plane,
                // where it read `Crossing(OnEdge)` before. Against the square
                // mouth it is in the gap at every ε; against the foot at the
                // default ε, and at `1e-6` and the least ε the foot's crossing
                // is read first.
                const END: &str = "EdgeEnd(EndAtFace { operand: A, ";
                let by_order: Option<&[&str]> =
                    if what.ends_with("z = y/2") && (0.5..10.0).contains(&k.abs()) {
                        Some(&["Coincidence(VertexOnCurvedFace, Moot)"])
                    } else if what == "the square mouth" && (1.0..=10.0).contains(&k.abs()) {
                        Some(&[END])
                    } else if what == "the foot" && (1.0..=10.0).contains(&k.abs()) {
                        Some(&[END, "Crossing(OnEdge)"])
                    } else if what != "the steep end" && (1.0..=10.0).contains(&k.abs()) {
                        Some(&["Crossing(OnEdge)"])
                    } else {
                        None
                    };
                if let Some(rod_first) = by_order {
                    let rim_first = if k.abs() > 4.5 {
                        "Containment { decision: None, escalation: Margin }"
                    } else {
                        "VertexOnVertex"
                    };
                    let reads = |g: &str| {
                        rod_first.iter().any(|&want| {
                            g == want
                                || (want == END
                                    && g.starts_with(END)
                                    && g.ends_with("read: Plane })"))
                        })
                    };
                    let got = [kinds[0].as_deref(), kinds[1].as_deref()];
                    assert!(
                        got[0] == Some(rim_first) && got[1].is_some_and(reads),
                        "{cut}, {op}: the rim's operand first, then the rod: got {got:?}, \
                         want {rim_first} and one of {rod_first:?}"
                    );
                } else if kinds[0] != kinds[1] {
                    unlike.push(format!("{cut}, {op}: {kinds:?}"));
                }
                if let (Some((va, pa)), Some((vb, pb))) = (volume(&ab), volume(&ba)) {
                    assert!(
                        (va - vb).abs() <= pa + pb,
                        "{cut}, {op}: the two orders' volumes {va} and {vb}"
                    );
                }
            }
        }
    }
    assert!(
        unlike.is_empty(),
        "the two orders answer alike:\n{}",
        unlike.join("\n")
    );
}

/// The end of review 1's m4: a unit rod about `z` ended by a slab's
/// face turned `c` about `x` and then `b` about the line through `+x̂`
/// along `(0, cos c, sin c)`, so its rim passes `+x̂` with its tangent
/// turned in the walls' tangent plane, and misses `−x̂`.
fn turned_end(b: f64, c: f64) -> Body<f64> {
    let tol = Tol::witness();
    let xf = |body: &Body<f64>, m: geom_core::Affine3<f64>| {
        topo::transform_rigid(body, &geom_core::test_support::rigid(&m, tol)).unwrap()
    };
    let o = Point3::new(0.0, 0.0, 0.0);
    let slab = sweep::test_support::brick::<f64>((-3.0, 3.0), (-9.0, 9.0), (0.0, 3.0), tol);
    let slab = xf(
        &slab,
        geom_core::Affine3::rotation_about_axis(o, Vec3::new(1.0, 0.0, 0.0), c),
    );
    let slab = xf(
        &slab,
        geom_core::Affine3::rotation_about_axis(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, c.cos(), c.sin()),
            b,
        ),
    );
    body(
        topo::intersect(&fin(slab), &fin(rod(-9.0, 9.0)), tol),
        "the turned end",
    )
}

/// **A rim through one node touching itself passes tier 3′.** The turned
/// end ([`turned_end`] at `(−0.3, −1.2)`) less a rod over `y ≥ 0`, or less
/// a rod about `y` kept above `z = −1.5y`, with the end first: one solid
/// touching itself at `+x̂`, its two vertices there (valence 3 and 4) on
/// one point key and named by one vertex–vertex record; one vertex at
/// `−x̂`, valence 4. Tier 3 passes, and tier 3′ reads the two sheets that
/// run on past the rim's and the partner's edges cut there, across the
/// rod's seam where the seams stand at the nodes. As built and re-posed, the
/// valences off the seams' edges.
#[test]
fn a_rim_through_one_node_touching_itself_passes_tier_3_prime() {
    let tol = Tol::witness();
    seams_off_and_at(|seams| {
        let x = turned_end(-0.3, -1.2);
        let oblique = {
            let sl = finished(
                "the slab",
                spin(
                    &sweep::test_support::brick::<f64>((-3.0, 3.0), (-9.0, 9.0), (0.0, 3.0), tol),
                    Vec3::new(1.0, 0.0, 0.0),
                    (-1.5_f64).atan(),
                ),
                tol,
            );
            body(
                topo::intersect(&sl, &fin(across(&rod(-4.0, 4.0))), tol),
                "the partner",
            )
        };
        let place = repose_map();
        let direct = [Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0)];
        for (what, y) in [
            ("a rod over y ≥ 0", across(&rod(0.0, 4.0))),
            ("a rod about y kept above z = −1.5y", oblique),
        ] {
            for (posed, x, y, nodes) in [
                ("as built", x.clone(), y.clone(), direct),
                (
                    "re-posed",
                    repose(&x),
                    repose(&y),
                    direct.map(|n| place.transform_point(n)),
                ),
            ] {
                let cut = format!("the turned end ∖ {what}, {posed}, seams at the nodes {seams}");
                let r = topo::subtract(&fin(x), &fin(y), tol);
                let Ok(BooleanResult::Body(out)) = r else {
                    panic!("{cut}: builds, got {r:?}");
                };
                let body = &out.body;
                assert_eq!(body.solids().count(), 1, "{cut}: one solid");
                // Off any seam's edges: a seam is an edge between two faces
                // of one carrier.
                let carrier = |he| {
                    body.get_face(body.face_of_half_edge(he).unwrap())
                        .unwrap()
                        .surface
                };
                let valence = |v| {
                    body.half_edges()
                        .filter(|&(k, h)| {
                            h.start == v && carrier(k) != carrier(body.mate(k).unwrap())
                        })
                        .count()
                };
                let at = |n: Point3<f64>| {
                    let mut v: Vec<usize> = body
                        .vertex_points()
                        .filter(|(_, p)| (*p - n).norm() < 1e-9)
                        .map(|(v, _)| valence(v))
                        .collect();
                    v.sort_unstable();
                    v
                };
                assert_eq!(
                    (at(nodes[0]), at(nodes[1])),
                    (vec![3, 4], vec![4]),
                    "{cut}: the nodes"
                );
                let kinds: Vec<_> = out
                    .contacts()
                    .rows()
                    .iter()
                    .map(|c| c.record.kind())
                    .collect();
                assert!(
                    matches!(kinds[..], [topo::ContactKind::VertexVertex(..)]),
                    "{cut}: one vertex–vertex record, got {kinds:?}"
                );
                let three = topo::validate_geometric(body, tol);
                assert!(three.is_ok(), "{cut}: tier 3: {three:?}");
                let prime = topo::validate_pseudomanifold(body, out.contacts(), tol);
                assert!(prime.is_ok(), "{cut}: tier 3′: {prime:?}");
            }
        }
    });
}

/// **A rod about `y` built of two pieces, its seams at the nodes, builds
/// at its closed form or refuses by name.** Each rod stands for the rod
/// through and shares with each partner what that rod does:
///
/// - two rods over `[0, 4]` united, one turned `π` about its cross axis,
///   so that both seams leave the node with their carriers;
/// - a rod over `[0, 4]` and one over `[−4, 0]` united, the ring their
///   caps glue at passing through the node.
///
/// A seam's side of a cap is read for its own edge alone, never for
/// another edge at the node. Against the mouth and the foot cut at
/// `z = y/2` every cell builds at its closed form. Against the steep end
/// every cell refuses `EdgesInOneSector`, naming the rod: an edge of its
/// star other than its seams (the turned piece's cap ring, or the glued
/// one) leaves into a sector the end's rim cuts, and has no side of the
/// end's cap read. Every operation in both orders, as built and re-posed.
#[test]
fn a_rod_of_two_pieces_through_the_nodes_builds_or_refuses_by_name() {
    let tol = Tol::witness();
    let r5 = 5.0_f64.sqrt();
    let half = 0.5_f64.atan();
    let rods = as_extruded(|| {
        let flipped = spin(&rod(0.0, 4.0), Vec3::new(1.0, 0.0, 0.0), PI);
        let turned = body(
            topo::union(&fin(rod(0.0, 4.0)), &fin(flipped), tol),
            "two rods, one turned",
        );
        let glued = body(
            topo::union(&fin(rod(0.0, 4.0)), &fin(rod(-4.0, 0.0)), tol),
            "two rods glued",
        );
        [
            ("two rods, one turned", across(&turned)),
            ("two rods glued at their caps", across(&glued)),
        ]
    });
    let partners = [
        ("the steep end", steep_end(), 3.0 * r5 * PI, 8.0 / 3.0),
        (
            "a mouth at z = y/2",
            mouth_at(half, OFF),
            324.0 - 1.5 * r5 * PI,
            4.0 * PI - 8.0 / 3.0,
        ),
        (
            "a foot at z = y/2",
            foot_at(half, OFF),
            972.0 + 1.5 * r5 * PI,
            4.0 * PI + 8.0 / 3.0,
        ),
    ];
    let vy = 8.0 * PI;
    for (rod_is, y) in &rods {
        for (what, x, vx, shared) in &partners {
            for (cell, r) in every_op(x, y) {
                let cut = format!("{what} against {rod_is}, {cell}");
                let want = match cell.rsplit(", ").next().unwrap() {
                    "x ∪ y" | "y ∪ x" => vx + vy - shared,
                    "x ∩ y" | "y ∩ x" => *shared,
                    "x ∖ y" => vx - shared,
                    _ => vy - shared,
                };
                if *what == "the steep end" {
                    let rod = x_is(&cell).other();
                    assert!(
                        matches!(
                            r,
                            Err(topo::BooleanError::NodeUnbuilt {
                                why: topo::NodeWhy::EdgesInOneSector(named),
                                ..
                            }) if named == rod
                        ),
                        "{cut}: refuses naming the rod, got {r:?}"
                    );
                    continue;
                }
                match &r {
                    Ok(BooleanResult::Body(out)) => {
                        let m = topo::mass_properties(
                            &out.body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        )
                        .unwrap();
                        assert!(
                            (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
                            "{cut}: volume {} ± {}, want {want}",
                            m.enclosure.volume,
                            m.enclosure.volume_pad
                        );
                        let three = topo::validate_geometric(&out.body, tol);
                        assert!(three.is_ok(), "{cut}: tier 3: {three:?}");
                    }
                    other => panic!("{cut}: builds, got {other:?}"),
                }
            }
        }
    }
}

/// **Two edges of one star in a sector the partner's rim cuts, on its
/// cap's two sides, have the partner's trace between them.** A mouth and
/// a foot at slope `1/4` against a rod about `y` kept below `z = 0.4y`,
/// every seam at the nodes: the rod's seam and the half of its rim the
/// mouth's (the foot's) rim passes between leave into one sector. Every
/// operation, both orders, as built and re-posed, answers as with the
/// seams off the nodes: both build, at one volume and one solid count.
#[test]
fn a_trace_between_two_edges_in_one_sector_answers_as_seams_off() {
    let tol = Tol::witness();
    let (quarter, cut) = (0.25_f64.atan(), 0.4_f64.atan());
    let poses = |turn: f64| {
        [
            ("a mouth at slope 1/4", mouth_at(quarter, turn)),
            ("a foot at slope 1/4", foot_at(quarter, turn)),
        ]
        .map(|(what, x)| (what, x, rod_y_cut(cut, 0.0, true, turn)))
    };
    let answer = |r: &Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(BooleanResult::Body(out)) => {
            let m =
                topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap();
            Ok((
                m.enclosure.volume,
                m.enclosure.volume_pad,
                out.body.solids().count(),
            ))
        }
        Ok(BooleanResult::Empty) => Ok((0.0, 0.0, 0)),
        Err(e) => Err(format!("{:?}", e.kind())),
    };
    let off = poses(OFF);
    let at = poses(0.0);
    for ((what, x_off, y_off), (_, x_at, y_at)) in off.iter().zip(&at) {
        for ((cell, r_off), (_, r_at)) in every_op(x_off, y_off).iter().zip(every_op(x_at, y_at)) {
            let cut = format!("{what}, {cell}");
            match (answer(r_off), answer(&r_at)) {
                (Ok((v0, p0, s0)), Ok((v1, p1, s1))) => {
                    assert!(
                        (v0 - v1).abs() <= p0 + p1,
                        "{cut}: volume {v1} at the seams, {v0} off them"
                    );
                    assert_eq!(s0, s1, "{cut}: its solids");
                }
                (off, at) => panic!("{cut}: seams off {off:?}, at the nodes {at:?}"),
            }
        }
    }
}

/// **Two flat faces whose rims both run on through a node they share
/// alone are embedded**: on each of three bodies above, every pair of
/// plane faces, asked alone (`topo::clearance::embedded`). Such a pair's
/// planes meet along `x`, square to both rims, and one rim bends across
/// the plane that holds both tangents, so each face is parted from the
/// other in pieces cut at the node (`topo::injective`). Red if either is
/// read there whole.
#[test]
fn flat_faces_whose_rims_run_on_through_a_shared_node_are_embedded() {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let half = || fin(across(&rod(0.0, 4.0)));
    for (what, built) in [
        ("foot ∖ rod", topo::subtract(&fin(foot()), &half(), tol)),
        (
            "mouth ∪ rod",
            topo::union(&fin(square_mouth()), &half(), tol),
        ),
        (
            "mouth ∪ oblique rod",
            topo::union(&fin(square_mouth()), &fin(oblique_rod()), tol),
        ),
    ] {
        let b = fin(body(built, what));
        let flat: Vec<_> = b
            .faces()
            .filter(|(_, face)| {
                matches!(b.get_surface(face.surface), Ok(geom::Surface::Plane { .. }))
            })
            .map(|(f, _)| f)
            .collect();
        for (i, &f) in flat.iter().enumerate() {
            for &g in &flat[i + 1..] {
                let got = embedded(&b.geometric(), vec![f, g], band, budgets).verdict;
                assert_eq!(got, Embedding::Embedded, "{what}: {f:?} and {g:?}");
            }
        }
    }
}

/// **A rod whose seam passes within the zero band of a node joins a bore's
/// slanted mouth in either order**, one body that touches itself at both nodes
/// and has a clean census. With the rod first the touch is placed at the rod's
/// own vertex, a fraction of the zero off the node, where the two walls'
/// tangent planes stand that far apart over a metre. Red where the self-touch
/// is read over its edges' reach alone, which leaves it in band.
#[test]
fn a_rods_seam_a_fraction_of_the_zero_off_a_node_joins_a_mouth_in_either_order() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    let mouth = fin(mouth_at(0.5_f64.atan(), OFF));
    for (k, rod_first) in [(0.4, true), (0.4, false), (-0.3, true)] {
        let about = Vec3::new(0.0, 0.0, 1.0);
        let rod = fin(across(&spin(&rod(-4.0, 4.0), about, k * zero - phi())));
        let joined = if rod_first {
            topo::union(&rod, &mouth, tol)
        } else {
            topo::union(&mouth, &rod, tol)
        };
        let joined = match joined {
            Ok(BooleanResult::Body(joined)) => joined.body,
            other => panic!("{k} zeros, the rod first {rod_first}: {other:?}"),
        };
        let census = joined.validate_pseudomanifold(joined.records(), tol);
        assert_eq!(census, Ok(()), "{k} zeros, the rod first {rod_first}");
    }
}

#[test]
#[ignore]
fn review_orders() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    fn vol<B: topo::FinishedBody<Scalar = f64>>(b: &B) -> (f64, f64) {
        let tol = Tol::witness();
        let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap();
        (m.enclosure.volume, m.enclosure.volume_pad)
    }
    for a in [0.5_f64.atan(), 0.0] {
        let mouth = fin(mouth_at(a, OFF));
        for k in [
            0.0, 0.1, 0.2, 0.3, 0.4, 0.45, 0.5, 0.7, -0.1, -0.2, -0.3, -0.4, -0.5,
        ] {
            let rod = fin(across(&spin(
                &rod(-4.0, 4.0),
                Vec3::new(0.0, 0.0, 1.0),
                k * zero - phi(),
            )));
            let say = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
                Ok(BooleanResult::Body(j)) => {
                    let j = j.body;
                    let c = j.validate_pseudomanifold(j.records(), tol);
                    format!(
                        "vol {:?} F{} E{} V{} census {c:?}",
                        vol(&j),
                        j.faces().count(),
                        j.edges().count(),
                        j.vertices().count()
                    )
                }
                Ok(_) => "other".into(),
                Err(e) => format!("ERR {:.200}", format!("{e:?}")),
            };
            println!(
                "a {a:.3} k {k}\n   rod first   {}\n   mouth first {}",
                say(topo::union(&rod, &mouth, tol)),
                say(topo::union(&mouth, &rod, tol))
            );
        }
    }
}
#[test]
fn review_driver_orders() {
    for (eps, m) in [
        ("1e-9", ""),
        ("1e-6", ""),
        ("1.37e-12", ""),
        ("1e-9", "main"),
        ("1e-9", "noseam"),
        ("1e-9", "tie"),
        ("1e-9", "straight"),
        ("1e-9", "reach"),
        ("1e-9", "whole"),
    ] {
        let mut c = std::process::Command::new(std::env::current_exe().unwrap());
        c.args([
            "rim_star_nodes::review_orders",
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env("CAD_TOLERANCE_EPS", eps)
        .env("RIM_MUT", m);
        let o = c.output().unwrap();
        println!(
            "=== eps {eps} mutant {m:?}\n{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
                .lines()
                .take(5)
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    panic!("shown");
}
