//! A spline wall that comes to a point, beside the strut that ends there: the
//! corner of the strut and the wall's collapsed side, read under the strut's
//! graph ([`sign_on`], "Such a corner under the graph").
//!
//! A wall is `C(v) + u·a(v) + u³·b(v)` over the unit square, `C` the strut, so
//! where two of them meet is read off the formula and off nothing of the
//! question's. A pointed wall's `a` and `b` are zero at `v = 1`, where vertex 1
//! is.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/pointed_wall_rows.rs",
];

/// A cubic in `v` by its Bernstein coefficients.
type Cubic = [Vec3<f64>; 4];

const NONE: Vec3<f64> = Vec3::new(0.0, 0.0, 0.0);

fn way(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// The strut a unit up from the origin, `bow` off straight at its top.
fn strut(bow: f64) -> Cubic {
    [0.0, 1.0, 2.0, 3.0].map(|k: f64| way(0.0, bow * k * (k - 1.0) / 6.0, k / 3.0))
}

/// The strut that lies in no plane, bowed as [`strut`] is and leaving that plane by
/// `v³/5`: main's plane near a spline edge ([`spline_plane`]) holds none of it, so
/// what is parted along it is parted by its graph.
fn twisted() -> Cubic {
    let mut c = strut(0.3);
    c[3].x = 0.2;
    c
}

/// `(1 − v)·(at0 + (at1 − at0)·v)`: the ways of a wall that comes to a point,
/// `at1` the one it leaves the strut in at the point.
fn to_the_point(at0: Vec3<f64>, at1: Vec3<f64>) -> Cubic {
    let q = [at0, (at0 + at1) * 0.5, at1];
    [q[0], q[1] * (2.0 / 3.0), q[2] * (1.0 / 3.0), NONE]
}

/// The one way all along the strut.
fn even(a: Vec3<f64>) -> Cubic {
    [a; 4]
}

fn knots() -> geom_core::spline::KnotVector {
    geom_core::spline::KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).expect("knots")
}

fn carrier(c: Cubic, weights: [f64; 4]) -> Curve3<Interval> {
    let points = c.map(|p| Point3::new(p.x, p.y, p.z));
    let net =
        geom::NurbsCurve3::new(knots(), points.to_vec(), weights.to_vec()).expect("the strut");
    Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed)
}

/// The control points of the wall `c + u·a + u³·b`, a column for each of `u`'s
/// four.
fn net(c: Cubic, a: Cubic, b: Cubic) -> [Cubic; 4] {
    let sum = |p: Cubic, q: Cubic, k: f64| [0, 1, 2, 3].map(|i| p[i] + q[i] * k);
    [
        c,
        sum(c, a, 1.0 / 3.0),
        sum(c, a, 2.0 / 3.0),
        sum(sum(c, a, 1.0), b, 1.0),
    ]
}

fn wall(net: [Cubic; 4]) -> Surface<Interval> {
    weighted(net, [[1.0; 4]; 4])
}

fn weighted(net: [Cubic; 4], weights: [[f64; 4]; 4]) -> Surface<Interval> {
    let knots = || geom_core::spline::Knots::from(knots()).fixture_at(Interval::from_f64);
    let points = net.concat().iter().map(|p| pt3(p.x, p.y, p.z)).collect();
    let net = geom::NurbsSurface::new(
        knots(),
        knots(),
        points,
        weights.concat().into_iter().map(iv0).collect(),
    );
    Surface::Nurbs(std::sync::Arc::new(net.expect("a wall")))
}

/// The strut's edge: its points, the curve stored on them, and where its span ends.
struct Strut {
    c: Cubic,
    curve: Curve3<Interval>,
    end: f64,
}

/// The face on `surface`: the strut along `u = 0`, from vertex 2 to vertex 1 at
/// `point`, which check 6 has placed at the wall's point where it has one.
fn face_on(strut: &Strut, point: Vec3<f64>, surface: &Surface<Interval>) -> Boundary {
    let Strut { c, curve, end } = strut;
    let at = |p: Vec3<f64>| pt3(p.x, p.y, p.z);
    let pointed = !geom_brep::chart_singularity::singular_points(surface).is_empty();
    Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges: vec![Rim {
            stated: None,
            key: edge(1),
            arc: Some(RunEdge::new(curve.clone(), (iv0(0.0), iv0(*end)))),
            ends: [vertex(2), vertex(1)],
            uses: vec![Use {
                plus: false,
                image: Some([p2((0.0, 0.0)), p2((0.0, 1.0))]),
                iso: Some(Iso {
                    held: Axis::U,
                    at: iv0(0.0),
                    full: false,
                }),
                curve: None,
            }],
            ..Rim::bare()
        }],
        vertices: BTreeMap::from([(vertex(1), at(point)), (vertex(2), at(c[0]))]),
        extent: Some([(0.0, 1.0), (0.0, 1.0)]),
        walk: None,
        facts: None,
        posed: false,
    }
    .with_singular(&[vertex(1)][..usize::from(pointed)])
}

/// Whether the two walls' cells, each `deep` off the strut and `long` down it
/// from the point, are certified; and by the readings of the first. One answer
/// whichever face is first.
fn parted_on(c: Cubic, point: Vec3<f64>, walls: [&Surface<Interval>; 2], deep: f64) -> bool {
    parted_of(
        &Strut {
            c,
            curve: carrier(c, [1.0; 4]),
            end: 1.0,
        },
        point,
        walls,
        deep,
    )
}

fn parted_of(strut: &Strut, point: Vec3<f64>, walls: [&Surface<Interval>; 2], deep: f64) -> bool {
    on_cells(strut, point, walls, deep, |x, y, near| {
        let none = FacePoses::default();
        let [p, q] = [(x, y), (y, x)].map(|(p, q)| {
            matches!(
                departure(p, q, near, band(), true, (&none, &none)),
                Outcome::Certified { .. }
            )
        });
        assert_eq!(p, q, "either face first");
        p
    })
}

/// `read` of the two walls' cells at the point.
fn on_cells<R>(
    strut: &Strut,
    point: Vec3<f64>,
    walls: [&Surface<Interval>; 2],
    deep: f64,
    read: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near) -> R,
) -> R {
    let faces = walls.map(|w| face_on(strut, point, w));
    let local = Local {
        edges: vec![0],
        vertices: vec![vertex(1)],
    };
    let [x, y] = [0, 1].map(|k| Piece {
        toward: None,
        face: face(k as u64 + 1),
        surface: walls[k],
        whole: false,
        boundary: &faces[k],
        u: (0.0, deep),
        v: (1.0 - deep, 1.0),
        local: &local,
        ball: Ball::holding(origin(), origin()),
    });
    let near = Near {
        edges: vec![(0, 0)],
        vertices: vec![vertex(1)],
    };
    read(&x, &y, &near)
}

/// [`parted_on`], the vertex on the strut's end.
fn parted(c: Cubic, walls: [&Surface<Interval>; 2], deep: f64) -> bool {
    parted_on(c, c[3], walls, deep)
}

/// Cells of any size at the point.
const SIZES: [f64; 4] = [0.25, 1e-2, 1e-4, 1e-6];

/// The wall on the far side of the strut, no point of its own.
fn beside(c: Cubic) -> Surface<Interval> {
    wall(net(c, even(way(-1.0, 0.4, 0.0)), even(NONE)))
}

/// **A wall that comes to a point is parted from its neighbour at the point**,
/// in cells of any size, on a strut that is straight, bowed in a plane, or in no
/// plane; whether the wall's corner there is square, leans down along the strut, or
/// up over its end; and beside a wall like itself.
///
/// Red if the corner is read under a plane alone: on the straight strut and the
/// last, where there is none. (Main's plane near the bowed one parts these walls.)
#[test]
fn a_wall_that_comes_to_a_point_is_parted_from_its_neighbour_there() {
    for (strut, c) in [
        ("straight", strut(0.0)),
        ("bowed", strut(0.3)),
        ("in no plane", twisted()),
    ] {
        for up in [0.0, -1.0, 1.0] {
            let pointed = |side: f64| {
                let ways = to_the_point(way(side, 0.4, up), way(side, 0.3, up));
                wall(net(c, ways, even(NONE)))
            };
            let (one, plain, other) = (pointed(1.0), beside(c), pointed(-1.0));
            for r in SIZES {
                for (what, y) in [("a plain wall", &plain), ("a pointed one", &other)] {
                    assert!(
                        parted(c, [&one, y], r),
                        "strut {strut}, up {up}, cells of {r}, beside {what}"
                    );
                }
            }
        }
    }
}

/// **So is a rational one**, its weights varying along the strut and away from it,
/// and not one folded onto its neighbour: the wall's last row is still one point,
/// whatever its weights are.
///
/// Red if the corner is read under a plane alone, or signed at its cell's middle.
#[test]
fn a_rational_wall_that_comes_to_a_point_is_parted_unless_folded() {
    let c = twisted();
    let weights = [
        [1.0, 1.4, 0.8, 1.2],
        [1.3, 0.9, 1.5, 0.7],
        [0.8, 1.2, 1.1, 1.6],
        [1.1, 0.7, 1.3, 0.9],
    ];
    let strut = Strut {
        c,
        curve: carrier(c, weights[0]),
        end: 1.0,
    };
    let pointed = |a: Vec3<f64>| weighted(net(c, to_the_point(a, a), even(NONE)), weights);
    let neighbour = weighted(net(c, even(way(-1.0, 0.4, 0.0)), even(NONE)), weights);
    let (clear, folded) = (pointed(way(1.0, 0.4, 0.0)), pointed(way(-1.0, 0.4, 0.0)));
    for r in [1e-2, 1e-4, 1e-6] {
        assert!(
            parted_of(&strut, c[3], [&clear, &neighbour], r),
            "cells of {r}"
        );
        assert!(
            !parted_of(&strut, c[3], [&folded, &neighbour], r),
            "folded, cells of {r}"
        );
    }
}

/// **A wall folded back along its neighbour at the point is never parted**: at
/// 0° all along the strut; at the point alone, square to it at its foot; or
/// from one side of its neighbour to the other, meeting it half way up the cell.
///
/// Red if the corner is signed at the middle of its cell.
#[test]
fn a_wall_folded_onto_its_neighbour_at_the_point_is_never_parted() {
    for bow in [0.0, 0.3] {
        let c = strut(bow);
        for r in SIZES {
            let past = |v: f64| way(-1.0, 0.4 + v - (1.0 - 0.5 * r), 0.0);
            let onto = way(-1.0, 0.4, 0.0);
            for (what, at0, at1) in [
                ("at 0° throughout", onto, onto),
                ("at 0° at the point", way(0.0, 1.0, 0.0), onto),
                ("across it", past(0.0), past(1.0)),
            ] {
                let folded = wall(net(c, to_the_point(at0, at1), even(NONE)));
                assert!(
                    !parted(c, [&folded, &beside(c)], r),
                    "bow {bow}, folded {what}, cells of {r}"
                );
            }
        }
    }
}

/// **A wall that curls back through its neighbour beside the point is never
/// parted.** It leaves the strut away from its neighbour and turns back over
/// it, so that at the far side of its cell it stands `past` the strut, on the
/// neighbour's side of it, all the way up to the point. Curled an eighth as
/// hard it is still leaving there, and is parted.
///
/// Red if the corner is signed by the wall's way off the strut at the strut
/// alone.
#[test]
fn a_wall_that_crosses_its_neighbour_beside_the_point_is_never_parted() {
    let zero = band().zero();
    let c = strut(0.0);
    let neighbour = wall(net(c, even(way(-1.0, 0.0, 0.0)), even(NONE)));
    for r in [0.25, 1e-2] {
        // Its width at the foot of the cell is `r`, times `u`.
        let curled = |by: f64| {
            let away = to_the_point(way(1.0, 0.0, 0.0), way(1.0, 0.0, 0.0));
            let back = away.map(|w| w * (-by / (r * r * r)));
            parted(c, [&wall(net(c, away, back)), &neighbour], r)
        };
        for past in [1.5 * zero, 3.0 * zero] {
            assert!(
                !curled(r + past / r),
                "{past:e} past the strut, cells of {r}"
            );
        }
        assert!(curled(0.125 * r), "still leaving, cells of {r}");
    }
}

/// **A wall that leaves the point along the strut is not parted there**: at 0°,
/// or so near it that the bowed strut turns further within the cell. The second
/// stands over the strut at the point and under it lower down, where its
/// neighbour is.
///
/// Red if the slopes of the strut are read at the point alone.
#[test]
fn a_wall_that_leaves_the_point_along_the_strut_is_not_parted() {
    for (bow, lean) in [(0.0, 0.0), (0.3, 0.0), (0.3, 1e-3), (0.3, 0.05), (0.3, 0.1)] {
        let c = strut(bow);
        let along = (c[2] - c[3]) * 3.0 + way(0.0, lean, 0.0);
        let near_it = wall(net(c, to_the_point(along, along), even(NONE)));
        let under = wall(net(c, even(way(0.0, -1.0, 0.0)), even(NONE)));
        assert!(
            !parted(c, [&near_it, &under], 0.25),
            "bow {bow}, leaning {lean:e} off the strut"
        );
    }
    let c = strut(0.3);
    let clear = (c[2] - c[3]) * 3.0 + way(0.0, 0.5, 0.0);
    let clear = wall(net(c, to_the_point(clear, clear), even(NONE)));
    let under = wall(net(c, even(way(0.0, -1.0, 0.0)), even(NONE)));
    assert!(
        parted(c, [&clear, &under], 0.25),
        "leaning further than it turns"
    );
}

/// **Under the strut's graph the corner is read only where its side is the strut's
/// own stored curve, number for number, and the point one stored point.** No band
/// is held against either. On a strut that no plane is near, a wall whose side
/// stands off it is not parted at the point, by 0.6 ε or by a rounding; nor is one
/// whose last row is not one point. Where the shared vertex is stored is nothing the
/// reading takes: 0.6 ε off the point along any axis, the wall is parted as it is on
/// it, and with its side off the strut besides, so that the two together pass ε, it
/// is not. (Beside a strut in a plane, main's plane reads such a side with its own
/// ε.)
///
/// Red if a side within the band of the strut is read as on it.
#[test]
fn a_corner_at_a_point_is_read_only_where_its_side_is_the_struts_own() {
    let slid = 0.6 * band().zero();
    for (strut, c) in [("straight", strut(0.0)), ("in no plane", twisted())] {
        let ways = to_the_point(way(1.0, 0.4, 0.0), way(1.0, 0.3, 0.0));
        let own = net(c, ways, even(NONE));
        // The side alone moved, toward the neighbour, the point left one point.
        let off = |by: f64| {
            let mut moved = own;
            for p in &mut moved[0][..3] {
                p.x -= by;
            }
            wall(moved)
        };
        let mut open = own;
        open[3][3].x -= slid;
        let other = beside(c);
        for r in [0.25, 1e-2] {
            for axis in [
                NONE,
                way(slid, 0.0, 0.0),
                way(0.0, slid, 0.0),
                way(0.0, 0.0, -slid),
            ] {
                let at = c[3] + axis;
                let ask = |x: &Surface<Interval>| parted_on(c, at, [x, &other], r);
                assert!(
                    ask(&wall(own)),
                    "{strut}: the vertex {axis:?} off the point"
                );
                assert!(!ask(&off(slid)), "{strut}: its side 0.6 ε off, {axis:?}");
            }
            assert!(
                !parted(c, [&off(f64::MIN_POSITIVE), &other], r),
                "{strut}: a rounding"
            );
            assert!(
                !parted(c, [&wall(open), &other], r),
                "{strut}: no one point"
            );
        }
    }
}

/// **The graph has to hold the whole of the side**: where the strut's edge ends
/// short of the point, by a tenth of it or by a rounding, though its image runs to
/// the point, the wall is not parted there.
///
/// Red if the side's parameters are not held to the graph's piece.
#[test]
fn a_strut_that_ends_short_of_the_point_parts_nothing_there() {
    for (strut, c) in [("straight", strut(0.0)), ("in no plane", twisted())] {
        let ways = to_the_point(way(1.0, 0.4, 0.0), way(1.0, 0.3, 0.0));
        let one = wall(net(c, ways, even(NONE)));
        for (end, want) in [
            (0.9, false),
            (0.995, false),
            (1.0 - 1e-12, false),
            (1.0, true),
        ] {
            let edge = Strut {
                c,
                curve: carrier(c, [1.0; 4]),
                end,
            };
            for r in [0.25, 1e-2] {
                let got = parted_of(&edge, c[3], [&one, &beside(c)], r);
                assert_eq!(got, want, "{strut}, ending at {end}, cells of {r}");
            }
        }
    }
}

/// **The corner is read under its own edge's graph alone, and under that only where
/// it has no step**: not under one that lists another edge, nor one that runs on
/// past the point along the next edge, nor one that runs through a closed edge's
/// join. At either of those the graph steps by the gap between two ends, which may
/// be 0.6 ε, toward a neighbour that is itself 0.6 ε off.
///
/// Red if any of the three is not asked.
#[test]
fn a_corner_is_read_under_no_other_graph_and_none_that_runs_on() {
    let c = twisted();
    let ways = to_the_point(way(1.0, 0.4, 1.0), way(1.0, 0.3, 1.0));
    let (one, other) = (wall(net(c, ways, even(NONE))), beside(c));
    let strut = Strut {
        c,
        curve: carrier(c, [1.0; 4]),
        end: 1.0,
    };
    on_cells(&strut, c[3], [&one, &other], 1e-2, |x, y, near| {
        let unposed = FacePoses::default();
        let unposed = Poses::of(&unposed);
        let [px, py] = [x, y].map(|p| match present(p, &[0], &[vertex(1)], band(), &unposed) {
            Ok(Presentation::Of(q)) => q,
            _ => panic!("in one piece"),
        });
        let (psi, on) = graph_of(x, y, near, &px, &py).expect("a graph");
        let signed = |on: &On| sign_on(&psi, Some(on), &px, Some(&py), band()).is_some();
        assert!(signed(&on), "its own graph");
        let another = On {
            edges: vec![edge(2)],
            ..on.clone()
        };
        assert!(!signed(&another), "another edge's");
        let onward = On {
            run: Some(RunEnd {
                edge: edge(2),
                vertex: vertex(1),
                at: 1.0,
                end: End::Finish,
            }),
            ..on.clone()
        };
        assert!(!signed(&onward), "one that runs on");
    });
    // Through a closed edge's join, past the end of its domain.
    let own = Own {
        t: (0.9, 1.0),
        domain: (0.0, 1.0),
    };
    assert!(own.under_graph((0.8, 1.0), None), "up to the join");
    assert!(!own.under_graph((0.8, 1.1), None), "through it");
}

/// **A wall's side is an edge's own curve only where its chart's boundary there is
/// the edge's stored spline** ([`Own::of`]): on each of the four sides, that
/// side's and no other's, and not on a line inside the chart.
///
/// Red if either axis or either end is taken for the other.
#[test]
fn a_walls_side_is_an_edges_own_curve_on_that_side_alone() {
    let c = strut(0.3);
    let ways = [
        way(1.0, 0.4, 0.0),
        way(1.0, 0.2, 0.1),
        way(0.9, 0.3, 0.0),
        way(1.0, 0.5, 0.0),
    ];
    let surface = wall(net(c, ways, even(way(0.0, 0.1, 0.0))));
    let Surface::Nurbs(of) = &surface else {
        panic!("a spline wall");
    };
    let sides = [Side::XLo, Side::XHi, Side::YLo, Side::YHi];
    let curves = [
        boundary_iso_u(of, false),
        boundary_iso_u(of, true),
        boundary_iso_v(of, false),
        boundary_iso_v(of, true),
    ];
    for (i, curve) in curves.into_iter().enumerate() {
        let curve = Curve3::Nurbs(std::sync::Arc::new(curve.expect("a side")));
        let rim = Rim {
            arc: Some(RunEdge::new(curve, (iv0(0.0), iv0(1.0)))),
            ..Rim::bare()
        };
        for (j, &side) in sides.iter().enumerate() {
            let end = if side.low() { 0.0 } else { 1.0 };
            assert_eq!(
                Own::of(&surface, (side, end), (0.0, 1.0), &rim).is_some(),
                i == j,
                "{side:?} against the curve of {:?}",
                sides[i]
            );
            assert!(
                Own::of(&surface, (side, 0.5), (0.0, 1.0), &rim).is_none(),
                "inside, {side:?}"
            );
        }
    }
}
