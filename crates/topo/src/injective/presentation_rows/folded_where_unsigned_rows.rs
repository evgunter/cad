//! **A corner of two curves read as one run, and folded back where no separator
//! signs the run** ([`parted_folded`]).
//!
//! The wall is flat, in `y = 0`, its chart `(u, v)` at `(u − ½, 0, v − ½)`. Its
//! face is the quarter `u ≤ ½, v ≥ ½` about the vertex at the origin. The edge
//! it shares runs up `z` from there; its other edge `O` runs out along `−x` and
//! bows past the vertex's level `v = ½`. The partner is the plane `x = 0`,
//! which holds the shared edge and no more of the wall than that.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/folded_where_unsigned_rows.rs",
];

/// How far a cell runs from the vertex across the shared edge.
const REACH: f64 = 1e-4;

/// The wall's net, bilinear over the unit square.
fn flat() -> Surface<Interval> {
    use geom_core::spline::{KnotVector, Knots};
    let knots = || {
        let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots");
        Knots::from(k).fixture_at(Interval::from_f64)
    };
    let points = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)].map(|c| place(c));
    let net = geom::NurbsSurface::new(knots(), knots(), points.to_vec(), vec![iv0(1.0); 4]);
    Surface::Nurbs(std::sync::Arc::new(net.expect("a net")))
}

/// The wall's point at a chart point.
fn place((u, v): (f64, f64)) -> Point3<Interval> {
    pt3(u - 0.5, 0.0, v - 0.5)
}

/// The Bézier on the chart points `ctrl`, as edge `n` of the wall from vertex 1
/// to vertex `n`: its chart curve read by its enclosures, and its curve in space.
fn rim(n: u64, plus: bool, ctrl: &[(f64, f64)]) -> Rim {
    use geom_core::spline::{KnotVector, Knots};
    let degree = ctrl.len() - 1;
    let knots = || {
        let k = [vec![0.0; ctrl.len()], vec![1.0; ctrl.len()]].concat();
        Knots::from(KnotVector::clamped(k, degree).expect("knots")).fixture_at(Interval::from_f64)
    };
    let weights = || vec![iv0(1.0); ctrl.len()];
    let image = ctrl.iter().map(|&c| p2(c)).collect();
    let image = geom::NurbsCurve2::new(knots(), image, weights()).expect("the image");
    let space = ctrl.iter().map(|&c| place(c)).collect();
    let space = geom::NurbsCurve3::new(knots(), space, weights()).expect("the curve");
    Rim {
        stated: None,
        key: edge(n),
        arc: Some(RunEdge::new(
            Curve3::Nurbs(std::sync::Arc::new(space)),
            (iv0(0.0), iv0(1.0)),
        )),
        ends: [vertex(1), vertex(n)],
        uses: vec![Use {
            plus,
            image: None,
            iso: None,
            curve: ChartCurve::of(
                geom_brep::Pcurve::General(std::sync::Arc::new(image)),
                (0.0, 1.0),
                false,
            ),
        }],
        ..Rim::bare()
    }
}

/// The wall's face: the shared edge (10), and `O` (11) from the vertex to
/// `(0.1, ½)` with its inner control points at `near` and `far` off the
/// straight one's.
fn wall(near: (f64, f64), far: (f64, f64)) -> Boundary {
    let shared = rim(10, true, &[(0.5, 0.5), (0.5, 0.7), (0.5, 0.9)]);
    let third = 0.4 / 3.0;
    let other = rim(
        11,
        false,
        &[
            (0.5, 0.5),
            (0.5 - third + near.0, 0.5 + near.1),
            (0.5 - 2.0 * third + far.0, 0.5 + far.1),
            (0.1, 0.5),
        ],
    );
    bounded(vec![shared, other], [(0.0, 1.0), (0.0, 1.0)])
}

/// The wall whose `O` dips past the vertex's level by `dip` at [`REACH`] from it.
fn dipping(dip: f64) -> Boundary {
    // `O` is at `s = REACH/0.4` there, `3s(1 − s)²` of its near point's drop.
    let s = REACH / 0.4;
    wall((0.0, -dip / (3.0 * s * (1.0 - s).powi(2))), (0.0, 0.0))
}

/// The partner's face, the quarter `y ≥ 0, z ≥ 0` of the plane `x = 0`.
fn partner() -> Boundary {
    let mut shared = rim(10, false, &[(0.5, 0.5), (0.5, 0.7), (0.5, 0.9)]);
    shared.uses[0].curve = None;
    let foot = Rim {
        stated: None,
        key: edge(21),
        arc: Some(RunEdge::new(
            Curve3::line(
                pt3(0.0, 0.0, 0.0),
                geom_core::UnitVec3::along(Vec3::new(iv0(0.0), iv0(1.0), iv0(0.0))),
            ),
            (iv0(0.0), iv0(0.4)),
        )),
        ends: [vertex(1), vertex(21)],
        uses: vec![Use {
            plus: true,
            image: None,
            iso: None,
            curve: None,
        }],
        ..Rim::bare()
    };
    let mut b = bounded(vec![shared, foot], [(-1.0, 1.0), (-1.0, 1.0)]);
    b.vertices.insert(vertex(21), pt3(0.0, 0.4, 0.0));
    b
}

fn bounded(edges: Vec<Rim>, extent: [(f64, f64); 2]) -> Boundary {
    Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges,
        vertices: BTreeMap::from([
            (vertex(1), place((0.5, 0.5))),
            (vertex(10), place((0.5, 0.9))),
            (vertex(11), place((0.1, 0.5))),
        ]),
        extent: Some(extent),
        walk: None,
        facts: None,
        posed: false,
    }
    .with_tier_3_read()
}

fn piece<'a>(
    surface: &'a Surface<Interval>,
    boundary: &'a Boundary,
    local: &'a Local,
    n: u64,
    (u, v): ChartRect,
) -> Piece<'a> {
    Piece {
        toward: None,
        folded: false,
        face: slotmap::KeyData::from_ffi((1u64 << 32) | n).into(),
        surface,
        whole: false,
        boundary,
        u,
        v,
        local,
        ball: Ball::holding(origin(), origin()),
    }
}

/// Both edges and the vertex they meet at.
fn corner() -> Local {
    Local {
        edges: vec![0, 1],
        vertices: vec![vertex(1)],
    }
}

/// The share of ε past the vertex's level at which a cell ends that an `O`
/// dipping farther crosses, whole: what of `O` it holds dips no more than that.
const CROSSED: f64 = 0.1;

/// The wall's cell that ends `past` shares of ε past the vertex's level.
fn cell(past: f64) -> ChartRect {
    let past = past * band().zero();
    ((0.5 - REACH, 0.5 + REACH), (0.5 - past, 0.5 + REACH))
}

/// How a wall's corner is presented in the [`cell`] `past`: `Some(true)` as one run,
/// `Some(false)` as the shared edge alone, `None` not at all.
fn runs(b: &Boundary, past: f64, folded: bool) -> Option<bool> {
    let (s, local) = (flat(), corner());
    let x = Piece {
        folded,
        ..piece(&s, b, &local, 1, cell(past))
    };
    let read = present_chart(&x, &[0], &[vertex(1)], band()).ok()?;
    let [q] = read.pieces()[..] else {
        panic!("one piece");
    };
    match &q.zero {
        Zero::Curve(_, c) => Some(c.run.is_some()),
        zero => panic!("met along a curve: {zero:?}"),
    }
}

/// The wall in the [`cell`] `past` against the plane that holds its shared edge,
/// in either order.
fn parted(b: &Boundary, past: f64) -> [bool; 2] {
    let (s, local, other) = (flat(), corner(), partner());
    let plane = Surface::Plane {
        frame: geom::Frame::new(pt3(0.0, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
    };
    let near = Near {
        edges: vec![(0, 0)],
        vertices: vec![vertex(1)],
    };
    let x = piece(&s, b, &local, 1, cell(past));
    let y = piece(
        &plane,
        &other,
        &local,
        2,
        ((-REACH, REACH), (-REACH, REACH)),
    );
    [(&x, &y), (&y, &x)]
        .map(|(x, y)| matches!(certify_pair(x, y, &near, band()), Outcome::Certified { .. }))
}

/// **A wall whose corner is one run is parted from the plane that holds the
/// shared edge alone**: `O` dips 0.3 ε past the vertex's level in the cell. As a
/// run the wall's zero goes on along `O`, which the plane does not hold. Folded
/// back it is the shared edge's. Red if the pair is not asked again, or if the
/// fold-back is held to all of `O`'s first piece, which dips tens of ε.
#[test]
fn a_corner_whose_run_is_unsigned_is_parted_folded_back() {
    let b = dipping(0.3 * band().zero());
    assert_eq!(runs(&b, CROSSED, false), Some(true), "read as one run");
    assert_eq!(
        runs(&b, CROSSED, true),
        Some(false),
        "and folded back, where asked"
    );
    assert_eq!(parted(&b, CROSSED), [true; 2]);
}

/// **The fold-back hides no part of the face past ε**: `O` dips 0.9 ε, 1.5 ε and
/// 3 ε past the vertex's level, in a cell that holds the dip. Past ε the corner is
/// not folded back and the pair is not parted. Red if the fold-back drops its test
/// of how far `O` reaches.
#[test]
fn a_corner_that_dips_past_eps_in_its_cell_is_not_folded_back() {
    for (share, folds) in [(0.9, true), (1.5, false), (3.0, false)] {
        let b = dipping(share * band().zero());
        let past = 10.0 * share;
        assert_eq!(runs(&b, past, true) == Some(false), folds, "{share} ε");
        assert_eq!(parted(&b, past), [folds; 2], "{share} ε");
    }
}

/// **A wall that crosses the plane beside the vertex is not parted from it**:
/// `O` leaves the vertex to the plane's far side, so the face stands past `x = 0`
/// below the vertex's level, 2 ε and more of it in the cell. Red if the fold-back
/// is taken where `O` does not leave onto the face's side.
#[test]
fn a_wall_that_crosses_the_plane_past_the_vertex_is_not_parted() {
    let s = REACH / 0.4;
    for share in [2.0, 200.0] {
        let out = share * band().zero() / (3.0 * s);
        let b = wall((0.4 / 3.0 + out, -out), (0.0, 0.0));
        for past in [CROSSED, 10.0 * share] {
            let what = format!("{share} ε, a cell {past} ε past");
            assert_ne!(runs(&b, past, true), Some(false), "{what}: not folded back");
            assert_eq!(parted(&b, past), [false; 2], "{what}");
        }
    }
}
