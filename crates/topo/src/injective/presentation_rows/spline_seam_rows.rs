//! Two spline walls across two shared edges that are two pieces of one stored
//! spline, as a loft's strut is where it turns: the graph over the one carrier
//! ([`one_spline`], [`seam_of`]).
//!
//! Every wall leaves the strut `C(v)` by `u·a(v) + u²·b(v)`, so how two of them
//! meet is read off the formula and off nothing of the question's. The strut is
//! cut at [`TURN_AT`], where vertex 1 is.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/spline_seam_rows.rs",
];

/// The strut's parameter at the vertex between its two pieces.
const TURN_AT: f64 = 0.4;

/// A quadratic in `v` by its three powers' coefficients.
type Quadratic = [Vec3<f64>; 3];

const NONE: Vec3<f64> = Vec3::new(0.0, 0.0, 0.0);

/// The Bernstein coefficients, of degree 2, of a quadratic.
fn bernstein([a, b, c]: Quadratic) -> [Vec3<f64>; 3] {
    [a, a + b * 0.5, a + b + c]
}

fn quadratic_knots() -> geom_core::spline::KnotVector {
    geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("knots")
}

/// The strut from the origin a unit up, `bow` off straight at its top.
fn strut(bow: f64) -> Quadratic {
    [NONE, Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, bow, 0.0)]
}

fn carrier(c: Quadratic) -> Curve3<Interval> {
    let points = bernstein(c).map(|p| Point3::new(p.x, p.y, p.z));
    let net = geom::NurbsCurve3::new(quadratic_knots(), points.to_vec(), vec![1.0; 3]);
    Curve3::Nurbs(std::sync::Arc::new(net.expect("the strut"))).fixture_at(geom_core::lift::Embed)
}

/// The wall `C(v) + u·a(v) + u²·b(v)` over the unit square.
fn wall(c: Quadratic, a: Quadratic, b: Quadratic) -> Surface<Interval> {
    let knots = || geom_core::spline::Knots::from(quadratic_knots()).fixture_at(Interval::from_f64);
    let sum = |p: Quadratic, q: Quadratic| [0, 1, 2].map(|i| p[i] + q[i]);
    let half = a.map(|x| x * 0.5);
    let columns = [c, sum(c, half), sum(sum(c, a), b)];
    let points = columns
        .into_iter()
        .flat_map(bernstein)
        .map(|p| pt3(p.x, p.y, p.z))
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(knots(), knots(), points, vec![iv0(1.0); 9]).expect("a wall"),
    ))
}

/// The way a wall leaves the strut: `side` along `x`, and along `y` as far as
/// `v` is past `flat`, `lean` times.
fn leaving(side: f64, lean: f64, flat: f64) -> Quadratic {
    [
        Vec3::new(side, -lean * flat, 0.0),
        Vec3::new(0.0, lean, 0.0),
        NONE,
    ]
}

/// Edge `n` of `curve` over `span`, from vertex `ends[0]` to `ends[1]`, along
/// the wall's side `u = 0`.
fn piece_of_strut(n: u64, curve: Curve3<Interval>, span: (f64, f64), ends: [u64; 2]) -> Rim {
    Rim {
        stated: None,
        key: edge(n),
        arc: Some(RunEdge::new(curve, (iv0(span.0), iv0(span.1)))),
        ends: ends.map(vertex),
        uses: vec![Use {
            plus: false,
            image: Some([p2((0.0, span.0)), p2((0.0, span.1))]),
            iso: Some(Iso {
                held: Axis::U,
                at: iv0(0.0),
                full: false,
            }),
            curve: None,
        }],
        ..Rim::bare()
    }
}

/// The strut's two pieces, edge 1 below the vertex 1 and edge 2 above it.
fn pieces(c: Quadratic) -> [Rim; 2] {
    [
        piece_of_strut(1, carrier(c), (0.0, TURN_AT), [2, 1]),
        piece_of_strut(2, carrier(c), (TURN_AT, 1.0), [1, 3]),
    ]
}

/// A wall's face, on the strut's two `pieces`.
fn face_on(pieces: [Rim; 2], c: Quadratic) -> Boundary {
    let at = |v: f64| {
        let p = c[0] + c[1] * v + c[2] * (v * v);
        pt3(p.x, p.y, p.z)
    };
    Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges: pieces.to_vec(),
        vertices: BTreeMap::from([
            (vertex(1), at(TURN_AT)),
            (vertex(2), at(0.0)),
            (vertex(3), at(1.0)),
        ]),
        extent: Some([(0.0, 1.0), (0.0, 1.0)]),
        walk: None,
        facts: None,
        posed: false,
    }
    .with_tier_3_read()
}

/// Whether the two walls' cells beside the vertex are certified: `deep` off the
/// strut, and over `spans` of it, each about the vertex. One answer whichever
/// face is first.
fn parted(c: Quadratic, walls: [&Surface<Interval>; 2], deep: f64, spans: [(f64, f64); 2]) -> bool {
    let (b, local) = (face_on(pieces(c), c), at_the_corner());
    let [x, y] = [0, 1].map(|k| Piece {
        toward: None,
        face: face(k as u64 + 1),
        surface: walls[k],
        whole: false,
        boundary: &b,
        u: (0.0, deep),
        v: (TURN_AT + spans[k].0, TURN_AT + spans[k].1),
        local: &local,
        ball: Ball::holding(origin(), origin()),
    });
    let near = Near {
        edges: vec![(0, 0), (1, 1)],
        vertices: vec![vertex(1)],
    };
    let none = FacePoses::default();
    let [a, b] = [(&x, &y), (&y, &x)].map(|(p, q)| {
        matches!(
            departure(p, q, &near, band(), true, (&none, &none)),
            Outcome::Certified { .. }
        )
    });
    assert_eq!(a, b, "either face first");
    a
}

/// Cells of either size about the vertex.
const SIZES: [f64; 3] = [0.1, 1e-3, 1e-6];

/// **Two walls that lie flat against each other where their crease turns are
/// parted there**, on a straight strut and on a bowed one, whether the cells hold the same
/// stretch of it or one runs above the vertex and one below. The walls lie flat
/// at the vertex, or some rounding or some bands to either side of it: which
/// way the crease turns, and where, is nothing the graph asks.
///
/// Red if two pieces of one spline offer no graph, or the graph is one piece's.
#[test]
fn two_walls_are_parted_where_their_crease_turns() {
    for bow in [0.0, 0.3] {
        let c = strut(bow);
        for off in [0.0, 1e-16, -1e-16, 1e-12, -1e-12, 1e-8, -1e-8] {
            let walls =
                [1.0, -1.0].map(|side| wall(c, leaving(side, 1.0, TURN_AT + off), [NONE; 3]));
            let walls = walls.each_ref();
            for r in SIZES {
                for spans in [
                    [(-r, r), (-r, r)],
                    [(-r, 0.1 * r), (-0.1 * r, r)],
                    [(-r, 0.0), (0.0, r)],
                ] {
                    assert!(
                        parted(c, walls, r, spans),
                        "bow {bow}, flat {off:e} off the vertex, cells of {r}: {spans:?}"
                    );
                }
            }
        }
    }
}

/// **A fold is never parted**: the walls lie together at the vertex, at 0°, and
/// leave the strut to one side. They meet all along the line out of it there.
///
/// Red if the graph parts a pair by its sides alone.
#[test]
fn two_walls_that_fold_together_at_the_vertex_are_never_parted() {
    for bow in [0.0, 0.3] {
        let c = strut(bow);
        let walls = [1.0, -1.0].map(|lean| wall(c, leaving(1.0, lean, TURN_AT), [NONE; 3]));
        for r in SIZES {
            assert!(
                !parted(c, walls.each_ref(), r, [(-r, r); 2]),
                "bow {bow}, cells of {r}"
            );
        }
    }
}

/// **Two walls that lie flat at the turn and cross beside it are never
/// parted.** One leaves the strut as in
/// [`two_walls_are_parted_where_their_crease_turns`] and curls back over it, so
/// at the far side of its cell it stands `past` the strut on the other wall's
/// side: at the vertex's height the two then meet. Curled back no farther than
/// to half the cell's depth on its own side, it is parted.
///
/// Red if a side is signed off the strut alone.
#[test]
fn two_walls_that_cross_beside_the_turn_are_never_parted() {
    let c = strut(0.0);
    let zero = band().zero();
    let one = wall(c, leaving(1.0, 1.0, TURN_AT), [NONE; 3]);
    for r in [0.1, 1e-3] {
        for (past, crosses) in [(1.5 * zero, true), (3.0 * zero, true), (-0.6 * r, false)] {
            let curl = [Vec3::new((r + past) / (r * r), 0.0, 0.0), NONE, NONE];
            let other = wall(c, leaving(-1.0, 1.0, TURN_AT), curl);
            assert_eq!(
                parted(c, [&one, &other], r, [(-r, r); 2]),
                !crosses,
                "{past:e} past the strut at {r} from it"
            );
        }
    }
}

/// **Two edges are one spline's only end to end on one stored net**
/// ([`one_spline`]): not where a number of the net differs by a rounding, nor
/// where the net is known to a bracket alone, nor where they overlap, leave a
/// gap, or meet at the vertex at two parameters or at the wrong ends.
///
/// Red if the numbers of the nets, the vertex or the parameter there is not
/// compared.
#[test]
fn two_edges_are_one_spline_only_end_to_end_on_one_net() {
    let c = strut(0.3);
    let [low, high] = pieces(c);
    assert_eq!(one_spline(&low, &high), Some((0.0, 1.0)));
    assert_eq!(one_spline(&high, &low), Some((0.0, 1.0)), "either first");

    let on = |curve, span, ends| piece_of_strut(2, curve, span, ends);
    let up = |x: f64| f64::from_bits(x.to_bits() + 1);
    let run_back = [c[0] + c[1] + c[2], -(c[1] + c[2] * 2.0), c[2]];
    let mut wide = carrier(c);
    if let Curve3::Nurbs(net) = &wide {
        let slack = Interval::from_bounds(-1e-12, 1e-12);
        wide = Curve3::Nurbs(std::sync::Arc::new(
            net.map_points(|p| p.map(|x| x + slack)),
        ));
    }
    for (what, other) in [
        (
            "another net",
            on(carrier(strut(up(0.3))), (TURN_AT, 1.0), [1, 3]),
        ),
        (
            "run back",
            on(carrier(run_back), (1.0 - TURN_AT, 1.0), [1, 3]),
        ),
        ("held in brackets", on(wide.clone(), (TURN_AT, 1.0), [1, 3])),
        ("overlapping", on(carrier(c), (0.3, 1.0), [1, 3])),
        ("a gap", on(carrier(c), (up(TURN_AT), 1.0), [1, 3])),
        ("another vertex", on(carrier(c), (TURN_AT, 1.0), [4, 3])),
        ("met at its far end", on(carrier(c), (TURN_AT, 1.0), [3, 1])),
        ("met again further on", on(carrier(c), (0.7, 1.0), [1, 3])),
    ] {
        assert_eq!(one_spline(&low, &other), None, "{what}");
        assert_eq!(one_spline(&other, &low), None, "{what}, first");
    }
    let brackets = [(0.0, TURN_AT, [2, 1]), (TURN_AT, 1.0, [1, 3])]
        .map(|(a, b, ends)| on(wide.clone(), (a, b), ends));
    assert_eq!(
        one_spline(&brackets[0], &brackets[1]),
        None,
        "two brackets alike are not one spline"
    );
}
