//! Two walls across a straight edge that is cut in pieces, in a direction no
//! `f64` vector holds: the plane through the chain of them ([`planes_through`]).
//! Each piece is stored as a line of its own and its direction is lifted as a
//! bracket, so no two are one line as a value.
//!
//! A wall is a spline, straight along the edge, and leaves it by
//! `u·(side·a + lean(v)·n)`, `a` across the edge and `n` square to both. So where
//! two of them meet is read off the formula.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/chain_rows.rs",
];

/// The edge's direction, across it, and square to both.
fn frame() -> [Vec3<f64>; 3] {
    let along = Vec3::new(0.3, -0.5, 0.9);
    let along = along * (1.0 / along.norm());
    let across = along.cross(Vec3::new(0.0, 0.0, 1.0));
    let across = across * (1.0 / across.norm());
    [along, across, along.cross(across)]
}

/// The point `v` along the edge, which is a metre long, and `x` across it.
fn on_the_edge(v: f64, x: f64) -> Point3<f64> {
    let [along, across, _] = frame();
    Point3::new(0.1, 0.2, -0.3) + along * v + across * x
}

fn lifted(p: Point3<f64>) -> Point3<Interval> {
    pt3(p.x, p.y, p.z)
}

/// A wall to `side` of the edge, its own side standing `off` across from the edge
/// at its two ends, lying in the plane of `a` at `v = flat` and turning about the
/// edge from there as `v` runs on.
fn wall(side: f64, off: [f64; 2], flat: f64) -> Surface<Interval> {
    use geom_core::spline::{KnotVector, Knots};
    let knots = || {
        Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots"))
            .fixture_at(Interval::from_f64)
    };
    let [_, across, up] = frame();
    let root = [on_the_edge(0.0, off[0]), on_the_edge(1.0, off[1])];
    let far = [0.0, 1.0].map(|v| across * side + up * (v - flat));
    let points = vec![root[0], root[1], root[0] + far[0], root[1] + far[1]];
    let points = points.into_iter().map(lifted).collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(knots(), knots(), points, vec![iv0(1.0); 4]).expect("a wall"),
    ))
}

/// The edge cut at `cuts` into lines, the `k`-th `off[k]` across from it, along
/// the walls' sides `u = 0`: edge `k + 1`, from vertex `k + 1` to `k + 2`.
fn face_on(cuts: &[f64], off: &[f64]) -> Boundary {
    let edges = cuts.windows(2).zip(off).zip(1..).map(|((c, &x), n)| Rim {
        stated: None,
        key: edge(n),
        arc: Some(run_edge(chord_segment(
            lifted(on_the_edge(c[0], x)),
            lifted(on_the_edge(c[1], x)),
        ))),
        ends: [vertex(n), vertex(n + 1)],
        uses: vec![Use {
            plus: false,
            image: Some([p2((0.0, c[0])), p2((0.0, c[1]))]),
            iso: Some(Iso {
                held: Axis::U,
                at: iv0(0.0),
                full: false,
            }),
            curve: None,
        }],
        ..Rim::bare()
    });
    let vertices = (1..).zip(cuts);
    Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges: edges.collect(),
        vertices: vertices
            .map(|(n, &v)| (vertex(n), lifted(on_the_edge(v, 0.0))))
            .collect(),
        extent: Some([(0.0, 1.0), (0.0, 1.0)]),
        walk: None,
        facts: None,
        posed: false,
    }
    .with_tier_3_read()
}

/// Whether the two walls are certified in cells `deep` off the edge that hold
/// all of its pieces. One answer whichever face is first.
fn parted(cuts: &[f64], off: &[f64], walls: [Surface<Interval>; 2], deep: f64) -> bool {
    let (b, none) = (face_on(cuts, off), FacePoses::default());
    let inner: Vec<VertexKey> = (2..=off.len() as u64).map(vertex).collect();
    let local = Local {
        edges: (0..off.len()).collect(),
        vertices: inner.clone(),
    };
    let [x, y] = [0, 1].map(|k| Piece {
        toward: None,
        face: face(k as u64 + 1),
        surface: &walls[k],
        whole: false,
        boundary: &b,
        u: (0.0, deep),
        v: (0.1, 0.9),
        local: &local,
        ball: Ball::holding(origin(), origin()),
    });
    let near = Near {
        edges: (0..off.len()).map(|i| (i, i)).collect(),
        vertices: inner,
    };
    let [p, q] = [(&x, &y), (&y, &x)].map(|(p, q)| {
        matches!(
            departure(p, q, &near, band(), true, (&none, &none)),
            Outcome::Certified { .. }
        )
    });
    assert_eq!(p, q, "either face first");
    p
}

const TWO: [f64; 3] = [0.0, 0.4, 1.0];
const THREE: [f64; 4] = [0.0, 0.3, 0.6, 1.0];

/// **Two walls are parted across a straight edge in pieces whose stored lines
/// are one to a rounding**, as the side of a loft's middle section is where the
/// walls below and above it lie flat: in two pieces and in three, the walls flat
/// against each other at a cut, off it, or nowhere in the cell.
///
/// Red if the chain asks one direction as a value: no two of these are.
#[test]
fn two_walls_are_parted_across_a_straight_edge_in_pieces() {
    for (cuts, off) in [(&TWO[..], &[0.0; 2][..]), (&THREE[..], &[0.0; 3][..])] {
        let b = face_on(cuts, off);
        let lines: Vec<_> = b.edges.iter().map(|r| anchored::line(r).unwrap()).collect();
        assert!(
            lines.windows(2).all(|l| !one_line(l[0].1, l[1].1)),
            "the pieces are no one line as a value"
        );
        for deep in [1.0, 1e-3, 1e-6] {
            for flat in [0.4, 0.55, 3.0] {
                let walls = [1.0, -1.0].map(|side| wall(side, [0.0; 2], flat));
                assert!(
                    parted(cuts, off, walls, deep),
                    "{} pieces, {deep} deep, flat at {flat}",
                    off.len()
                );
            }
        }
    }
}

/// **Two walls on one side of the edge are never parted across it**: they lie on
/// each other, or cross each other on the edge at the cut.
///
/// Red if the chain's plane signs a face by where its cell's middle stands.
#[test]
fn two_walls_folded_together_across_a_straight_edge_in_pieces_are_never_parted() {
    for (cuts, off) in [(&TWO[..], &[0.0; 2][..]), (&THREE[..], &[0.0; 3][..])] {
        for deep in [1.0, 1e-3, 1e-6] {
            for (what, other) in [("on each other", 0.4), ("crossing", 0.6)] {
                let walls = [0.4, other].map(|flat| wall(1.0, [0.0; 2], flat));
                assert!(
                    !parted(cuts, off, walls, deep),
                    "{} pieces, {deep} deep, {what}",
                    off.len()
                );
            }
        }
    }
}

/// **A piece off the first one's line is held to it by the band**, and the
/// distance is the whole one: counted from the first line and not from the last
/// piece's, and with what the faces themselves stand off the piece.
///
/// - Two walls whose one common side drifts off the first piece's line along the
///   chain are parted where it ends 0.8 ε off, in steps of 0.4 ε, and not where
///   it ends 1.8 ε off, in steps of 0.9.
/// - A second piece 0.6 ε off the first's line, with one wall on it and the other
///   0.6 ε past that, over the first wall, is not read: that side is 1.2 ε off.
/// - Two walls that lap over each other by 1.2 ε, 0.6 ε to either side of the
///   line, are not parted. By 0.6 ε in all they are: that is the one distance
///   conceded.
/// - Two walls whose common side stands off the first piece's line all along,
///   on a second piece that does, are parted at 0.8 ε and not at 1.2.
///
/// Red if every piece is listed as on the first's line (the last), or if none
/// but such a piece is taken.
#[test]
fn a_piece_off_the_first_ones_line_is_held_to_it_by_the_band() {
    // A side `x` off at the cell's upper end stands that much more at the wall's.
    let zero = band().zero();
    let end = |x: f64| [0.0, x * zero / 0.9];
    for deep in [1.0, 1e-3] {
        for (step, want) in [(0.4, true), (0.9, false)] {
            let off = [0.0, step * zero, 2.0 * step * zero];
            let walls = [1.0, -1.0].map(|side| wall(side, end(2.0 * step), 0.4));
            let got = parted(&THREE, &off, walls, deep);
            assert_eq!(got, want, "three pieces {step} ε apart, {deep} deep");
        }
        let off = [0.0, 0.6 * zero];
        let walls = [wall(1.0, end(0.6), 0.4), wall(-1.0, end(1.2), 0.4)];
        assert!(!parted(&TWO, &off, walls, deep), "0.6 ε past 0.6 ε");
        for (x, want) in [(0.8, true), (1.2, false)] {
            let walls = [1.0, -1.0].map(|side| wall(side, [x * zero; 2], 0.4));
            let got = parted(&TWO, &[0.0, x * zero], walls, deep);
            assert_eq!(got, want, "both sides {x} ε off, {deep} deep");
        }
        for (lap, want) in [(0.3, true), (0.6, false)] {
            let walls = [wall(1.0, end(-lap), 0.4), wall(-1.0, end(lap), 0.4)];
            let got = parted(&TWO, &[0.0; 2], walls, deep);
            assert_eq!(got, want, "lapping {lap} ε either way, {deep} deep");
        }
    }
}
