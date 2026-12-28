//! Two spline walls across two shared edges that are two pieces of one stored
//! spline, as a loft's strut is where it turns: the graph over the one carrier
//! ([`one_spline`], [`seam_of`]).
//!
//! Every wall leaves the strut `C(v)` by `u·a(v) + u³·b(v)`, so how two of them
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

/// The wall `C(v) + u·a(v) + u³·b(v)` over the unit square.
fn wall(c: Quadratic, a: Quadratic, b: Quadratic) -> Surface<Interval> {
    use geom_core::spline::{KnotVector, Knots};
    let across = KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).expect("knots");
    let knots = |k: KnotVector| Knots::from(k).fixture_at(Interval::from_f64);
    let sum = |p: Quadratic, q: Quadratic| [0, 1, 2].map(|i| p[i] + q[i]);
    let part = |k: f64| a.map(|x| x * k);
    let columns = [
        c,
        sum(c, part(1.0 / 3.0)),
        sum(c, part(2.0 / 3.0)),
        sum(sum(c, a), b),
    ];
    let points = columns
        .into_iter()
        .flat_map(bernstein)
        .map(|p| pt3(p.x, p.y, p.z))
        .collect();
    let (across, along) = (knots(across), knots(quadratic_knots()));
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(across, along, points, vec![iv0(1.0); 12]).expect("a wall"),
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

/// `read` of the two walls' cells beside the vertex: `deep` off the strut, and
/// over `spans` of it, each about the vertex.
fn on_cells<R>(
    c: Quadratic,
    walls: [&Surface<Interval>; 2],
    deep: f64,
    spans: [(f64, f64); 2],
    read: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near) -> R,
) -> R {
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
    read(&x, &y, &near)
}

/// Whether the two walls' cells ([`on_cells`]) are certified. One answer
/// whichever face is first.
fn parted(c: Quadratic, walls: [&Surface<Interval>; 2], deep: f64, spans: [(f64, f64); 2]) -> bool {
    let none = FacePoses::default();
    let [a, b] = on_cells(c, walls, deep, spans, |x, y, near| {
        [(x, y), (y, x)].map(|(p, q)| {
            matches!(
                departure(p, q, near, band(), true, (&none, &none)),
                Outcome::Certified { .. }
            )
        })
    });
    assert_eq!(a, b, "either face first");
    a
}

/// Cells of either size about the vertex.
const SIZES: [f64; 3] = [0.1, 1e-3, 1e-6];

/// The two walls that lie flat against each other `off` from the vertex.
fn turning(c: Quadratic, off: f64) -> [Surface<Interval>; 2] {
    [1.0, -1.0].map(|side| wall(c, leaving(side, 1.0, TURN_AT + off), [NONE; 3]))
}

/// **Two walls that lie flat against each other where their crease turns are
/// parted there**, on a bowed strut.
///
/// Red if two pieces of one spline offer no graph.
#[test]
fn two_walls_are_parted_where_their_crease_turns() {
    let c = strut(0.3);
    let r = 1e-3;
    assert!(parted(c, turning(c, 0.0).each_ref(), r, [(-r, r); 2]));
}

/// **And so they are from every cell about the turn**: large and small, on a
/// straight strut and a bowed one, whether the two hold the same stretch of it
/// or one runs above the vertex and one below; and where the walls lie flat some
/// rounding or some bands to either side of the vertex, since which way the
/// crease turns, and where, is nothing the graph asks.
///
/// Red if two pieces of one spline offer no graph.
#[test]
fn two_walls_are_parted_from_every_cell_about_the_turn() {
    for bow in [0.0, 0.3] {
        let c = strut(bow);
        let ask = |off: f64, r: f64, spans| {
            assert!(
                parted(c, turning(c, off).each_ref(), r, spans),
                "bow {bow}, flat {off:e} off the vertex, cells of {r}: {spans:?}"
            );
        };
        for r in SIZES {
            for spans in [
                [(-r, r), (-r, r)],
                [(-r, 0.1 * r), (-0.1 * r, r)],
                [(-r, 0.0), (0.0, r)],
            ] {
                ask(0.0, r, spans);
            }
        }
        for off in [1e-16, -1e-16, 1e-12, -1e-12, 1e-8, -1e-8] {
            ask(off, 1e-3, [(-1e-3, 1e-3); 2]);
        }
    }
}

/// **The graph is over both pieces of the strut**: it lists the two edges, and
/// its piece holds every parameter that either cell holds, below the vertex and
/// above it.
///
/// Red if the piece is searched for on one edge's span alone.
#[test]
fn the_graph_over_two_pieces_holds_both_cells_parameters() {
    let c = strut(0.3);
    let walls = turning(c, 0.0);
    for r in SIZES {
        for spans in [[(-r, r); 2], [(-r, 0.0), (0.0, r)]] {
            on_cells(c, walls.each_ref(), r, spans, |x, y, near| {
                let unposed = FacePoses::default();
                let unposed = Poses::of(&unposed);
                let [px, py] = [x, y].map(|p| {
                    let read = present(p, &[0, 1], &[vertex(1)], band(), &unposed);
                    match read {
                        Ok(Presentation::Of(q)) => q,
                        _ => panic!("in one piece"),
                    }
                });
                let (psi, on) = graph_of(x, y, near, &px, &py).expect("a graph");
                assert_eq!(on.edges, [edge(1), edge(2)]);
                let Psi::Graph { piece, .. } = psi else {
                    panic!("a graph");
                };
                assert!(
                    piece.0 <= TURN_AT - r && TURN_AT + r <= piece.1,
                    "{piece:?} over cells of {r}, {spans:?}"
                );
            });
        }
    }
}

/// **A fold is never parted**: the walls lie together at the vertex, at 0°, and
/// leave the strut to one side. They meet all along the line out of it there,
/// and cross each other on it. Neither is it where the cells run farther one
/// way from the vertex than the other, so that their middles are off the fold
/// and the walls stand apart there.
///
/// Red if a wall is signed at the middle of its cell.
#[test]
fn two_walls_that_fold_together_at_the_vertex_are_never_parted() {
    for bow in [0.0, 0.3] {
        let c = strut(bow);
        let walls = [1.0, -1.0].map(|lean| wall(c, leaving(1.0, lean, TURN_AT), [NONE; 3]));
        for r in SIZES {
            for spans in [[(-r, r); 2], [(-r, 0.3 * r); 2], [(-0.3 * r, r); 2]] {
                assert!(
                    !parted(c, walls.each_ref(), r, spans),
                    "bow {bow}, cells of {r}, {spans:?}"
                );
            }
        }
    }
}

/// **Two walls that lie flat at the turn and cross beside it are never
/// parted.** One leaves the strut as in
/// [`two_walls_are_parted_where_their_crease_turns`] and curls back over it, so
/// at the far side of its cell it stands `past` the strut on the other wall's
/// side: at the vertex's height the two then meet. Curled back an eighth as
/// hard it is still leaving there, and is parted.
///
/// Red if the walls' ways off the strut are read along the strut alone.
#[test]
fn two_walls_that_cross_beside_the_turn_are_never_parted() {
    let c = strut(0.0);
    let zero = band().zero();
    let one = wall(c, leaving(1.0, 1.0, TURN_AT), [NONE; 3]);
    let curled = |r: f64, by: f64| {
        let curl = [Vec3::new(by / (r * r * r), 0.0, 0.0), NONE, NONE];
        let other = wall(c, leaving(-1.0, 1.0, TURN_AT), curl);
        parted(c, [&one, &other], r, [(-r, r); 2])
    };
    for r in [0.1, 1e-3] {
        for past in [1.5 * zero, 3.0 * zero] {
            assert!(
                !curled(r, r + past),
                "{past:e} past the strut at {r} from it"
            );
        }
        assert!(curled(r, 0.125 * r), "still leaving at {r}");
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
