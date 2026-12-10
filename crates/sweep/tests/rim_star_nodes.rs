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
//! at the closed forms. A touch at a node is two vertices on one point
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

/// The seam turn about each rod's own axis.
const PHI: f64 = 0.4;

/// A unit rod about `z` over `z ∈ [z0, z1]`, its seam turned [`PHI`].
fn rod(z0: f64, z1: f64) -> Body<f64> {
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let tol = Tol::witness();
    let lp = profile::circle(geom_core::Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol)
        .unwrap();
    let b = extrude(
        &p,
        Extrusion::Distance {
            depth: z1 - z0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    spin(&b, Vec3::new(0.0, 0.0, 1.0), PHI)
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
/// the vertices on each node, whether tier 3′ answers only the
/// cross-solid census frontier
/// (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`),
/// and its records, every one: vertex–vertex and edge–edge, by count.
#[derive(Clone, Copy, Debug)]
struct Shape {
    solids: usize,
    valences: &'static [usize],
    frontier: bool,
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
    }
}

const fn two(valences: &'static [usize]) -> Shape {
    Shape {
        solids: 2,
        valences,
        frontier: true,
        vertex_vertex: 0,
        edge_edge: 0,
    }
}

const EMPTY: Shape = Shape {
    solids: 0,
    valences: &[],
    frontier: false,
    vertex_vertex: 0,
    edge_edge: 0,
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
/// node, tier 3, and tier 3′ on the result's own records.
fn assert_class(what: &str, x: &Body<f64>, vx: f64, partners: Vec<Partner>) {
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
                let cut = format!("{what} (x), {name} (y), {posed}, {op}");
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
    let valence = |v| body.half_edges().filter(|(_, h)| h.start == v).count();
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

/// **A bore's square mouth** (`108 − 3π`, mouth at `z = 0`), crossed and
/// convex. With the rod through: `∪` is one solid touching itself, the
/// arcs' corner and the rod's trace in the brick's face two valence-2
/// vertices on one point key; `∩` two solids, valence 3 each (the mouth
/// arc tied with the trace, and an arc), on one key; mouth `∖` rod valence
/// 4; rod `∖` mouth valence 6, two tied corners. They share `3π − 8/3`:
/// the rod's half in the brick less the half bicylinder the bore takes.
#[test]
fn a_bores_square_mouth_through_the_nodes_builds() {
    let s = 3.0 * PI - 8.0 / 3.0;
    let capped = [one(&[5]), one(&[3]), one(&[3]), one(&[5])];
    assert_class(
        "the square mouth",
        &square_mouth(),
        108.0 - 3.0 * PI,
        rods(
            [s, s / 2.0, s / 2.0],
            [
                [one(&[2, 2]), two(&[3, 3]), one(&[4]), one(&[6])],
                capped,
                capped,
            ],
        ),
    );
}

/// **A rod's foot on a plate** (`108 + 3π`), crossed and reflex: near the
/// node the complement of the mouth, so the two swap their tables. With
/// the rod through: `∪` valence 4; `∩` valence 6, two tied corners; post
/// `∖` rod two solids, the post's arcs' corner and the plate's trace two
/// valence-2 vertices on one key; rod `∖` post two solids, valence 3
/// each, tied. They share `3π + 8/3`.
#[test]
fn a_rods_foot_on_a_plate_through_the_nodes_builds() {
    let s = 3.0 * PI + 8.0 / 3.0;
    let capped = [one(&[3]), one(&[5]), one(&[5]), one(&[3])];
    assert_class(
        "the foot",
        &foot(),
        108.0 + 3.0 * PI,
        rods(
            [s, s / 2.0, s / 2.0],
            [
                [one(&[4]), one(&[6]), two(&[2, 2]), two(&[3, 3])],
                capped,
                capped,
            ],
        ),
    );
}

/// **A rod's end cut steeper than the ellipses** (`3√5·π`, at `z = 2y`),
/// crossed and convex: the rod about `y` cuts the end in a curve tangent
/// to its rim. With the rod through `∪` valence 6, `∩` 4, end `∖` rod two
/// solids valence 3 each, rod `∖` end two solids on valence-2 corners on
/// one key. Any plane through the axes' meeting point halves the
/// bicylinder: `8/3` through, and `1/3` and `7/3` with the rod over
/// `y ≥ 0` and `y ≤ 0`.
#[test]
fn a_rods_steep_end_through_the_nodes_builds() {
    assert_class(
        "the steep end",
        &steep_end(),
        3.0 * 5.0_f64.sqrt() * PI,
        rods(
            [8.0 / 3.0, 1.0 / 3.0, 7.0 / 3.0],
            [
                [one(&[6]), one(&[4]), two(&[3, 3]), two(&[2, 2])],
                [one(&[5]), one(&[3]), one(&[5]), one(&[3])],
                [
                    one(&[7]),
                    one(&[5]),
                    vv(two(&[3, 4]), 2),
                    vv(two(&[2, 3]), 2),
                ],
            ],
        ),
    );
}

/// **A rod on a slab as steep** (`972 + 3√5·π`), clear and reflex: no
/// trace, rays only. Its wall reaches the two rays on the slab's high
/// side, which the rod's wall crosses into its material, so `∩` is a
/// corner of two arcs (valence 2), as is rod `∖` foot; `∪` and foot `∖`
/// rod valence 4. They share `4π + 8/3` through (the plane halves the
/// rod), `4π` over `y ≥ 0`, where the rod lies in the foot and touches
/// its rim at the nodes alone, and `8/3` over `y ≤ 0`. The touch: no
/// germ, no vertex left on a node, and foot `∖` rod records the two
/// rims' edge–edge touches.
#[test]
fn a_rod_on_a_steep_slab_through_the_nodes_builds() {
    let inside = Shape {
        solids: 1,
        valences: &[],
        frontier: false,
        vertex_vertex: 0,
        edge_edge: 2,
    };
    assert_class(
        "the steep foot",
        &steep_foot(),
        972.0 + 3.0 * 5.0_f64.sqrt() * PI,
        rods(
            [4.0 * PI + 8.0 / 3.0, 4.0 * PI, 8.0 / 3.0],
            [
                [one(&[4]), one(&[2]), one(&[4]), one(&[2])],
                [one(&[]), one(&[]), inside, EMPTY],
                [one(&[4]), one(&[4]), one(&[6]), one(&[2])],
            ],
        ),
    );
}

/// **Two rims with opposite gaps touch at the nodes alone.** The bore
/// whose mouth is cut at `z = 2y` (`324 − 3√5·π`) against a rod over
/// `y ≥ 0`: no ray is left to both walls and the partner's wall crosses
/// neither cap, so no germ leaves either node. `∪` is the two solids, each
/// rim joined back across the node, with one edge–edge record per node;
/// `∩` is Empty; each `∖` returns its operand.
#[test]
fn two_rims_with_opposite_gaps_touch_at_the_nodes() {
    let union = Shape {
        solids: 2,
        valences: &[],
        frontier: true,
        vertex_vertex: 0,
        edge_edge: 2,
    };
    assert_class(
        "the steep mouth",
        &steep_mouth(),
        324.0 - 3.0 * 5.0_f64.sqrt() * PI,
        vec![(
            "a rod over y ≥ 0",
            across(&rod(0.0, 4.0)),
            4.0 * PI,
            0.0,
            [union, EMPTY, one(&[]), one(&[])],
        )],
    );
}

/// **The square mouth against a foot about `y`, and against a rod capped
/// obliquely.** The foot (a plate `[−2.5, 2.5] × [−2, 0] × [−2, 2]` and a
/// rod over `y ≥ 0`, `40 + 4π`) shares `20 + π/2 − 4/3` with the mouth:
/// the plate's part in the brick less the bore, and a quarter of the
/// rod's half less a quarter bicylinder. The oblique rod (`z ≤ y/2`, `4π`)
/// reaches neither ray the mouth's wall does, yet each cap is crossed by
/// the other's wall, so the node is no touch: every operation builds at
/// valence 4. They share `3π/2 − 5/3`.
#[test]
fn the_square_mouth_against_a_foot_and_an_oblique_cap_builds() {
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
    );
}

/// A rod about `z` over `[−9, 9]`, its seam turned `phi`.
fn rod_phi(phi: f64) -> Body<f64> {
    spin(&rod(-9.0, 9.0), Vec3::new(0.0, 0.0, 1.0), phi - PHI)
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
    let r = across(&spin(&rod(-4.0, 4.0), Vec3::new(0.0, 0.0, 1.0), phi - PHI));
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
/// refuse as one plane and the re-posed ones escalate. Never a margin read from a
/// line that is not there.
#[test]
fn two_caps_on_one_plane_at_a_node_refuse_by_name() {
    let tol = Tol::witness();
    let half = 0.5_f64.atan();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    for (what, x) in [
        ("an end", end_at(half, PHI)),
        ("a mouth", mouth_at(half, PHI)),
        ("a foot", foot_at(half, PHI)),
    ] {
        for (side, below) in [("below", true), ("above", false)] {
            for (cell, r) in every_op(&x, &rod_y_cut(half, 0.0, below, PHI)) {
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
    for (cell, r) in every_op(&end_at(half, PHI), &rod_y_cut(half, 0.3 * zero, true, PHI)) {
        let read = match &r {
            Err(topo::BooleanError::Escalated {
                decision: topo::BooleanDecision::VertexOnVertex,
                diag,
            }) => !format!("{diag:?}").contains("Invalid"),
            Err(topo::BooleanError::NodeUnbuilt {
                why: topo::NodeWhy::CoplanarCaps,
                ..
            }) => true,
            _ => false,
        };
        assert!(
            read,
            "an end against a cap 0.3 zeros off its plane, {cell}: got {r:?}"
        );
    }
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
/// `VertexOnVertex`; with the rod first every cell builds. Pinned as
/// found.
#[test]
fn the_steep_foot_off_the_node_answers_by_operand_order() {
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
    let foot =
        topo::transform_rigid(&steep_foot(), &geom_core::test_support::rigid(&lift, tol)).unwrap();
    let (x, y) = (fin(foot), fin(oblique_rod()));
    for (op, r, foot_first) in [
        ("foot ∪ rod", topo::union(&x, &y, tol), true),
        ("rod ∪ foot", topo::union(&y, &x, tol), false),
        ("foot ∩ rod", topo::intersect(&x, &y, tol), true),
        ("rod ∩ foot", topo::intersect(&y, &x, tol), false),
        ("foot ∖ rod", topo::subtract(&x, &y, tol), true),
        ("rod ∖ foot", topo::subtract(&y, &x, tol), false),
    ] {
        if foot_first {
            assert!(
                matches!(
                    r,
                    Err(topo::BooleanError::Escalated {
                        decision: topo::BooleanDecision::VertexOnVertex,
                        ..
                    })
                ),
                "{op}: the foot first escalates, got {r:?}"
            );
        } else {
            assert!(
                matches!(r, Ok(BooleanResult::Body(_))),
                "{op}: the rod first builds, got {r:?}"
            );
        }
    }
}

/// **Three edges in one sector refuse by name**
/// (`work/tang/a-nodes-edges-in-one-sector-refusal-has-no-row-that-reaches-it.md`,
/// which blocks the class's as-extruded case):
///
/// - *two of one star's edges in a row in one sector*: the end cut at
///   `z = 2y` with its seam at the node, against a rod through, refuses
///   `EdgesInOneSector`, naming the end;
/// - *a seam in a sector the partner's rim cuts*: a mouth and a foot at
///   `z = y/2` against a rod about `y` as extruded, its seam at the node,
///   refuse `EdgesInOneSector`, naming the rod;
/// - *two rims tangent at the node*: the square mouth, the end and the
///   foot against a rod about `y` cut lengthwise by `x − z = 1`, whose rim
///   through `+x̂` is the ruling along `ŷ`, refuse `TangentRims`, naming
///   the cut rod, whose rim is straight.
///
/// Every operation, both orders, as built and re-posed: each names one
/// body in either order.
#[test]
fn edges_in_one_sector_and_tangent_rims_refuse_by_name() {
    use topo::NodeWhy::{EdgesInOneSector, TangentRims};
    let tol = Tol::witness();
    let half = 0.5_f64.atan();
    let as_extruded = || across(&spin(&rod(-4.0, 4.0), Vec3::new(0.0, 0.0, 1.0), -PHI));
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
    // Each pose, whether its rims are tangent, and whether it names `x`.
    type Case = (&'static str, Body<f64>, Body<f64>, bool, bool);
    let cases: Vec<Case> = vec![
        (
            "the steep end, its seam at the node",
            end_at(2.0_f64.atan(), 0.0),
            across(&rod(-4.0, 4.0)),
            false,
            true,
        ),
        (
            "a mouth at z = y/2, the rod as extruded",
            mouth_at(half, PHI),
            as_extruded(),
            false,
            false,
        ),
        (
            "a foot at z = y/2, the rod as extruded",
            foot_at(half, PHI),
            as_extruded(),
            false,
            false,
        ),
        (
            "the square mouth, the rod cut lengthwise",
            square_mouth(),
            cut_lengthwise.clone(),
            true,
            false,
        ),
        (
            "a rod's square end, the rod cut lengthwise",
            end_at(0.0, PHI),
            cut_lengthwise.clone(),
            true,
            false,
        ),
        (
            "the foot, the rod cut lengthwise",
            foot(),
            cut_lengthwise,
            true,
            false,
        ),
    ];
    for (what, x, y, tangent, names_x) in cases {
        for (cell, r) in every_op(&x, &y) {
            let named = if names_x == (x_is(&cell) == topo::Operand::A) {
                topo::Operand::A
            } else {
                topo::Operand::B
            };
            let why = match &r {
                Err(topo::BooleanError::NodeUnbuilt { why, .. }) => Some(*why),
                _ => None,
            };
            let want = if tangent {
                TangentRims(Some(named))
            } else {
                EdgesInOneSector(named)
            };
            assert_eq!(why, Some(want), "{what}, {cell}: got {r:?}");
        }
    }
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

/// **A rim through one node touching itself is unread at tier 3′**
/// (`work/censusread/a-self-touch-at-a-vertex-a-seam-passes-through-is-unreadable.md`).
/// The turned end ([`turned_end`] at `(−0.3, −1.2)`) less a rod over
/// `y ≥ 0`, or less a rod about `y` kept above `z = −1.5y`, with the end
/// first: one solid touching itself at `+x̂`, its two vertices there
/// (valence 3 and 4) on one point key and named by one vertex–vertex
/// record; one vertex at `−x̂`, valence 4. Tier 3 passes, and tier 3′
/// answers only `BoundaryCrossesItselfUndecided`, `Curved(Unreadable)`,
/// at `+x̂`. Pinned as found, as built and re-posed.
#[test]
fn a_rim_through_one_node_touching_itself_is_unread_at_tier_3_prime() {
    let tol = Tol::witness();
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
            let cut = format!("the turned end ∖ {what}, {posed}");
            let r = topo::subtract(&fin(x), &fin(y), tol);
            let Ok(BooleanResult::Body(out)) = r else {
                panic!("{cut}: builds, got {r:?}");
            };
            let body = &out.body;
            assert_eq!(body.solids().count(), 1, "{cut}: one solid");
            let valence = |v| body.half_edges().filter(|(_, h)| h.start == v).count();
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
            assert!(
                matches!(
                    prime.as_ref().map_err(Vec::as_slice),
                    Err(&[topo::ValidationError::BoundaryCrossesItselfUndecided { ref why, ref witness, .. }])
                        if format!("{why:?}").contains("Unreadable") && witness_at(witness, nodes[0])
                ),
                "{cut}: tier 3′ reads the self-touch unread, got {prime:?}"
            );
        }
    }
}

/// Whether a finding's witness, written `(x, y, z)`, is the point `p`.
fn witness_at(witness: &str, p: Point3<f64>) -> bool {
    let c: Vec<f64> = witness
        .trim_matches(|c| c == '(' || c == ')')
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    c.len() == 3 && (Point3::new(c[0], c[1], c[2]) - p).norm() < 1e-9
}
