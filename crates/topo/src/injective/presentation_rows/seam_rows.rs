//! Two faces across a parallel of the tube that is two shared edges at a
//! vertex: the graph over the circle, both sides' parameters read on one
//! edge's carrier (`seam_params`, `seam_of`).

use super::*;
use core::f64::consts::{FRAC_PI_2, PI};

/// The top and the bottom of [`ring`]`(2)`'s tube, whose parallels no plane
/// parts the tube along: the circle's own plane is tangent there.
const ENDS: [f64; 2] = [FRAC_PI_2, -FRAC_PI_2];

/// Two arcs of one parallel that meet at vertex 1, `(edge 1, edge 2)` each
/// `(span, ends)`, and the azimuth they meet at: across the circle's own
/// seam either way round, and off it.
type Arcs = [((f64, f64), [u64; 2]); 2];
fn arcs() -> [(Arcs, f64); 4] {
    [
        ([((5.0, TURN), [2, 1]), ((0.0, 1.0), [1, 3])], 0.0),
        ([((0.0, 1.0), [1, 3]), ((5.0, TURN), [2, 1])], TURN),
        ([((0.2, 0.7), [2, 1]), ((0.7, 1.5), [1, 3])], 0.7),
        ([((0.7, 1.5), [1, 3]), ((0.2, 0.7), [2, 1])], 0.7),
    ]
}

/// The face of [`ring`]`(2)` along both `arcs` of the parallel `v`, above it
/// or below it, `0.4` rad wide.
fn along_both(arcs: Arcs, v: f64, above: bool) -> Boundary {
    let [e, o] = [0, 1].map(|k| {
        let (span, ends) = arcs[k];
        parallel(k as u64 + 1, ends, v, span, above)
    });
    let across = if above { (v, v + 0.4) } else { (v - 0.4, v) };
    faced(vec![e, o], [(0.0, TURN), across])
}

/// The face of `edges` whose stored extent is `extent`.
fn faced(edges: Vec<Rim>, extent: [(f64, f64); 2]) -> Boundary {
    let lever = || geom_core::predicate::fixture_lever(iv0(1.0));
    let mut b = closed_torus_face_over(edges, extent);
    b.facts = Some(Facts {
        edge_runs: BTreeMap::from([(edge(1), lever()), (edge(2), lever())]),
        ..Facts::default()
    });
    b
}

/// A face's surface and boundary, and its cell: a chart point and the halves
/// of its sides about it.
type Cell<'a> = (&'a Surface<Interval>, &'a Boundary, (f64, f64), (f64, f64));

/// The cell of face `n`.
fn cell<'a>(n: u64, (surface, boundary, at, half): Cell<'a>, local: &'a Local) -> Piece<'a> {
    Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary,
        u: (at.0 - half.0, at.0 + half.0),
        v: (at.1 - half.1, at.1 + half.1),
        local,
        ball: Ball::holding(origin(), origin()),
    }
}

/// Whether the cells `x` and `y`, both arcs shared in each, are certified;
/// the answer is one either face first.
fn parted(x: Cell<'_>, y: Cell<'_>) -> bool {
    let local = at_the_corner();
    let (x, y) = (cell(1, x, &local), cell(2, y, &local));
    let unposed = Poses::of(Box::leak(Box::default()));
    for p in [&x, &y] {
        let read = present(p, &[0, 1], &[vertex(1)], band(), &unposed).expect("read");
        let Presentation::Of(q) = read else {
            panic!("in one piece");
        };
        assert!(
            matches!(&q.zero, Zero::Side(_, a) if a.edges.len() == 2),
            "by a side along both edges: {:?}",
            q.zero
        );
    }
    let none = FacePoses::default();
    let near = Near {
        edges: vec![(0, 0), (1, 1)],
        vertices: vec![vertex(1)],
    };
    let [a, b] = [(&x, &y), (&y, &x)].map(|(p, q)| {
        matches!(
            departure(p, q, &near, band(), true, (&none, &none)),
            Outcome::Certified { .. }
        )
    });
    assert_eq!(a, b, "either face first");
    a
}

/// **Two faces of one torus across a parallel that is two shared edges are
/// parted at the edges' vertex** ([`seam_params`], [`seam_of`]): at the top
/// and the bottom of the tube, the two arcs meeting at the circle's own
/// seam, either edge first, and off it. Red if two sides offer no
/// graph, if the side's parameters are the one edge's own span alone, or if
/// the piece is not grown to them.
#[test]
fn two_faces_across_a_seam_of_two_shared_edges_are_parted_at_its_vertex() {
    let s = ring(2.0);
    for v in ENDS {
        for (arcs, u) in arcs() {
            let (x, y) = (along_both(arcs, v, true), along_both(arcs, v, false));
            for half in [0.1, 1e-3, 1e-6] {
                assert!(
                    parted(
                        (&s, &x, (u, v), (half, half)),
                        (&s, &y, (u, v), (half, half))
                    ),
                    "v {v}, arcs {arcs:?}, half {half}"
                );
            }
        }
    }
}

/// **A face that meets the first again beside the seam is never certified**:
/// a face of another tube on the same side of the shared parallel, its
/// circle through the parallel and through a point `lift` rad up the first.
/// With that point in both cells the pair is not certified; with it below
/// the parallel, outside both faces, it is. Red if the graph parts a pair
/// by its sides alone.
#[test]
fn a_face_crossing_beside_a_seam_of_two_shared_edges_is_never_certified() {
    let s = ring(2.0);
    for v in ENDS {
        for (arcs, u) in arcs() {
            let x = along_both(arcs, v, true);
            for (lift, crosses) in [(0.05, true), (1e-6, true), (-0.5, false)] {
                let way = v + 0.5 * lift;
                let (cr, cz) = (2.0 - 0.5 * way.cos(), -0.5 * way.sin());
                let (dr, dz) = (2.0 + 0.5 * v.cos() - cr, 0.5 * v.sin() - cz);
                let (minor, w) = (dr.hypot(dz), dz.atan2(dr));
                let torus = Surface::Torus {
                    frame: geom::Frame::new(Point3::new(iv0(0.0), iv0(0.0), iv0(cz)), ez(), ex()),
                    ring: geom::RingTorus::fixture(iv0(cr), iv0(minor), Tol::witness()),
                };
                let mut edges = along_both(arcs, v, true).edges;
                for rim in &mut edges {
                    let (_, &(a, b)) = rim.over().expect("an arc");
                    let us = &mut rim.uses[0];
                    us.image = Some([p2((a.lo(), w)), p2((b.lo(), w))]);
                    us.iso = Some(Iso {
                        held: Axis::V,
                        at: iv0(w),
                        full: false,
                    });
                    us.curve = Some(ChartCurve::harmonic_for_tests(harmonic(
                        [0.0, w],
                        1.0,
                        (0.0, 0.0, 0.0),
                    )));
                }
                let y = faced(edges, [(0.0, TURN), (w, w + 0.4)]);
                assert_eq!(
                    parted(
                        (&s, &x, (u, v), (0.1, 0.1)),
                        (&torus, &y, (u, w), (0.1, 0.1))
                    ),
                    !crosses,
                    "v {v}, arcs {arcs:?}: meets again {lift:e} rad up"
                );
            }
        }
    }
}

/// **A face that crosses beside one of the two edges alone is never
/// certified**: the partner is a torus whose tube's circle the shared parallel
/// is, so it leaves the first face at another rate at each azimuth, and meets
/// it again higher the farther from `θ = 0`: `0.043` rad up at `0.23` from it,
/// `0.058` at the vertex, `0.5` from it. A cell `0.055` high holds the crossing
/// up to `0.05` rad short of the vertex, along the one edge and not the other;
/// posed on the first edge's side and, mirrored, on the second's. In a cell too
/// low to hold any of it the pair is certified. Red if the graph parts a pair
/// by its sides alone.
#[test]
fn a_face_crossing_beside_one_edge_of_a_seam_alone_is_never_certified() {
    let s = ring(2.0);
    let v = -0.05_f64;
    // The shared circle, and the second tube's axis past it at `x = major`.
    let (c, z) = (2.0 + 0.5 * v.cos(), 0.5 * v.sin());
    let major = c + 0.3;
    let torus = Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(iv0(major), iv0(0.0), iv0(z)),
            Vec3::new(iv0(0.0), iv0(1.0), iv0(0.0)),
            Vec3::new(iv0(-1.0), iv0(0.0), iv0(0.0)),
        ),
        ring: geom::RingTorus::fixture(iv0(major), iv0(c), Tol::witness()),
    };
    for (u, arcs) in [
        (0.5, [((0.0, 0.5), [2, 1]), ((0.5, 1.2), [1, 3])]),
        (-0.5, [((-1.2, -0.5), [2, 1]), ((-0.5, 0.0), [1, 3])]),
    ] {
        let x = along_both(arcs, v, true);
        // On the partner the circle is the meridian `u = 0`, its parameter
        // `θ` run back: `v = π − θ`.
        let mut edges = x.edges.clone();
        for rim in &mut edges {
            let (_, &(a, b)) = rim.over().expect("an arc");
            let us = &mut rim.uses[0];
            us.image = Some([p2((0.0, PI - a.lo())), p2((0.0, PI - b.lo()))]);
            us.iso = Some(Iso {
                held: Axis::U,
                at: iv0(0.0),
                full: false,
            });
            us.curve = Some(ChartCurve::harmonic_for_tests(harmonic(
                [0.0, PI],
                0.0,
                (0.0, 0.0, -1.0),
            )));
        }
        let y = faced(edges, [(0.0, 0.4), (0.0, TURN)]);
        for (half, up, across, crosses) in [(0.27, 0.055, 0.07, true), (0.01, 0.005, 0.005, false)]
        {
            assert_eq!(
                parted(
                    (&s, &x, (u, v), (half, up)),
                    (&torus, &y, (0.0, PI - u), (across, half)),
                ),
                !crosses,
                "about {u}, {half} along and {up} up"
            );
        }
    }
}

/// **Two arcs that close the circle are parted at either vertex, and a cell
/// that holds both is not read past them unseen**: the arcs `(0, 3)` and
/// `(3, 2π)`, sharing both ends. The cell about `u = 3` holds that vertex
/// alone and its side's parameters are its own columns', nowhere near the
/// far vertex. A cell over the whole turn holds the circle in both sides
/// and no direction it advances along, and is not certified. Red if the
/// side's parameters are the two edges' whole spans.
#[test]
fn two_arcs_that_close_the_circle_are_read_over_the_cells_columns_alone() {
    let s = ring(2.0);
    for v in ENDS {
        let arcs = [((0.0, 3.0), [2, 1]), ((3.0, TURN), [1, 2])];
        let (x, y) = (along_both(arcs, v, true), along_both(arcs, v, false));
        assert!(parted(
            (&s, &x, (3.0, v), (0.1, 0.1)),
            (&s, &y, (3.0, v), (0.1, 0.1))
        ));
        let (a, b) = seam_params(&x.edges[0], &x.edges[1], (2.9, 3.1)).expect("read");
        assert!(2.9 - 1e-12 < a && b < 3.1 + 1e-12, "the columns': {a}, {b}");
        assert!(
            !parted((&s, &x, (PI, v), (PI, PI)), (&s, &y, (PI, v), (PI, PI))),
            "a cell over the whole circle"
        );
    }
}

/// **The other edge's row is the lead's map at both its ends, or nothing is
/// read** ([`seam_params`]). The pair as posed is read, its row moved by
/// whole turns too, off either edge. Not read: a row that agrees at the
/// shared vertex alone, winding twice so that its far end is a turn on, or
/// run back; one off by a rounding a chart point would not show, `1e-9`; an
/// edge the face holds twice; the circle restated with another seam, or known
/// to a bracket; an edge that is no conic. Red if only the shared end is compared, if the turns are rounded to and
/// not held, or if a second use or another statement is let through.
#[test]
fn a_second_edge_whose_row_agrees_at_the_vertex_alone_gives_a_side_no_parameters() {
    let (v, range) = (FRAC_PI_2, (0.65, 0.75));
    let e = parallel(1, [2, 1], v, (0.2, 0.7), true);
    let with = |phase: f64, rate: f64| {
        let mut o = parallel(2, [1, 3], v, (0.7, 0.7 + TURN / 2.0), true);
        o.uses[0].curve = Some(ChartCurve::harmonic_for_tests(harmonic(
            [phase, v],
            rate,
            (0.0, 0.0, 0.0),
        )));
        o
    };
    let read = |o: &Rim| seam_params(&e, o, range);
    let (a, b) = read(&with(0.0, 1.0)).expect("one map");
    assert!(a <= 0.65 && 0.75 <= b && b - a < 0.1 + 1e-12, "{a}, {b}");
    assert_eq!(seam_params(&with(0.0, 1.0), &e, range), Some((a, b)));
    for k in [-1.0, 1.0] {
        assert!(read(&with(k * TURN, 1.0)).is_some(), "{k} turns on");
    }
    // A row whose phase stands turns off the span is read on the span's lap.
    let off = with(3.0 * TURN, 1.0);
    let (p, q) = seam_params(&off, &e, range).expect("one map");
    assert!((p - a).abs() < 1e-12 && (q - b).abs() < 1e-12, "{p}, {q}");
    // Winding `n` times: `phase + n·t` is `t` at `0.7`.
    let winding = |n: f64| with(0.7 * (1.0 - n), n);
    assert_eq!(read(&winding(2.0)), None, "half a turn off at the far end");
    assert_eq!(read(&winding(3.0)), None, "a whole turn off at the far end");
    assert_eq!(read(&winding(-1.0)), None, "run back, a turn off");
    assert_eq!(read(&with(1e-9, 1.0)), None, "beside the map");
    let mut twice = with(0.0, 1.0);
    let back = twice.uses[0].clone();
    twice.uses.push(back);
    assert_eq!(read(&twice), None, "held twice");
    let mut restated = with(0.0, 1.0);
    restated.recut(|carrier, _| {
        *carrier = Curve3::circle(
            Point3::new(iv0(0.0), iv0(0.0), iv0(0.5 * v.sin())),
            ez(),
            geom_core::Size::fixture(iv0(2.0 + 0.5 * v.cos())),
            Vec3::new(iv0(-1.0), iv0(0.0), iv0(0.0)),
        );
    });
    assert_eq!(read(&restated), None, "another seam");
    // One statement of a wide bracket is no one circle, even with itself.
    let wide = |rim: &Rim| {
        let mut rim = rim.clone();
        rim.recut(|carrier, _| {
            *carrier = Curve3::circle(
                Point3::new(iv0(0.0), iv0(0.0), iv((0.4, 0.5))),
                ez(),
                geom_core::Size::fixture(iv0(2.0)),
                ex(),
            );
        });
        rim
    };
    assert_eq!(
        seam_params(&wide(&e), &wide(&with(0.0, 1.0)), range),
        None,
        "a circle within a bracket"
    );
    // An enclosure that could hold two whole turns, or holds none.
    assert_eq!(whole_turns(iv((-0.1, 0.1))), Some(0.0));
    assert_eq!(whole_turns(iv((-0.1, TURN + 0.1))), None, "two");
    assert_eq!(whole_turns(iv((0.1, 0.2))), None, "none");
    let mut line = with(0.0, 1.0);
    line.recut(|carrier, _| *carrier = Curve3::line(origin(), geom_core::UnitVec3::exact_z()));
    assert_eq!(read(&line), None, "no conic");
}

/// **A side read on past the second edge's far end has no parameters**
/// ([`covered`]): a meridian ends the face there, read `1e-9` rad wide, so
/// the rectangle's side runs that far past the arc. The cell that stops
/// short of it has them. Red if the side is given them without lying on its
/// edges.
#[test]
fn a_side_run_on_past_its_second_edge_has_no_parameters() {
    let s = ring(2.0);
    let v = FRAC_PI_2;
    let mut b = along_both([((0.2, 0.7), [2, 1]), ((0.7, 1.5), [1, 3])], v, true);
    let mut end = meridian(3, [3, 5], 1.5, (v, v + 0.4));
    end.uses[0].iso = Some(Iso {
        held: Axis::U,
        at: iv((1.5, 1.5 + 1e-9)),
        full: false,
    });
    b.edges.push(end);
    let whole = Local {
        edges: vec![0, 1, 2],
        vertices: vec![vertex(1), vertex(3)],
    };
    for (to, has) in [(1.4, true), (1.6, false)] {
        let local = if has { &at_the_corner() } else { &whole };
        let cell = ((0.6, to), (v - 0.1, v + 0.1));
        let read = on_wall(&s, &b, local, (&[0, 1], &[vertex(1), vertex(3)]), cell);
        let Ok(Presentation::Of(q)) = read else {
            panic!("to {to}: not read: {:?}", read.err());
        };
        let Zero::Side(_, a) = &q.zero else {
            panic!("to {to}: {:?}", q.zero);
        };
        assert_eq!(
            (a.edges.len(), a.params.is_some()),
            (2, has),
            "to {to}: {:?}",
            q.x
        );
    }
}

/// **A graph over two edges is offered only where each face's side is along
/// the two the pair shares** ([`seam_of`], [`lists_both`]): a partner whose
/// side is along the first of them and an edge of its own is read along both,
/// and not as the pair's seam. Red if the edges' keys are not compared.
#[test]
fn a_side_along_an_edge_the_pair_does_not_share_is_no_seam_of_it() {
    let s = ring(2.0);
    let v = FRAC_PI_2;
    let arcs = [((0.2, 0.7), [2, 1]), ((0.7, 1.5), [1, 3])];
    let x = along_both(arcs, v, true);
    let same = along_both(arcs, v, false);
    let mut other = same.clone();
    other.edges[1].key = edge(4);
    let local = at_the_corner();
    let cell = ((0.6, 0.8), (v - 0.1, v + 0.1));
    let read = |b| match on_wall(&s, b, &local, (&[0, 1], &[vertex(1)]), cell) {
        Ok(Presentation::Of(q)) => q,
        _ => panic!("in one piece"),
    };
    let near = Near {
        edges: vec![(0, 0), (1, 1)],
        vertices: vec![vertex(1)],
    };
    let px = read(&x);
    assert_eq!(
        seam_of(&x, &near, &px, &read(&same)),
        Some([edge(1), edge(2)])
    );
    assert_eq!(seam_of(&x, &near, &px, &read(&other)), None, "another edge");
}

/// The face points beside `v` at azimuth `at`, past both arcs of the row's
/// parallel, have no arc by them: `0.19` and more from every point of both.
/// The parallel's radius is 2 at the tube's top, and of the arcs' points the
/// one at 1.5 is the nearest to azimuth 1.6; a face point `0.1` rad of the
/// tube off the parallel is no nearer to it.
fn no_arc_beside(at: f64, v: f64) {
    for off in [0.0, 0.05, 0.1] {
        let gap = (on_ring(at, v + off) - on_ring(1.5, v)).norm();
        assert!(certified_lo(gap) > 0.19, "no arc is there: {gap:?}");
    }
}

/// The cell `ulps` of one wide from azimuth `at`, `0.1` rad either side of
/// `v`.
fn narrow(at: f64, ulps: u32, v: f64) -> ChartRect {
    let wide = f64::from(ulps) * f64::EPSILON;
    ((at, at + wide), (v - 0.1, v + 0.1))
}

/// **A cell past both arcs wide enough for their reach to be read claims no
/// side** ([`meets`], [`reaching_ranges`]): neither arc reaches into its
/// azimuths, so their line is no line of the cell, and it is presented with
/// no zero, over every face point it holds and none outside itself. That is
/// what holds there: the face runs on, and no point of an arc is by it
/// ([`no_arc_beside`]). Red if every range is read as reaching the cell: the
/// line then cuts it, on a side no arc covers.
#[test]
fn a_wide_cell_past_both_arcs_claims_no_side() {
    let s = ring(2.0);
    let v = FRAC_PI_2;
    let b = along_both([((0.2, 0.7), [2, 1]), ((0.7, 1.5), [1, 3])], v, true);
    let local = at_the_corner();
    no_arc_beside(1.6, v);
    let cell = narrow(1.6, 40, v);
    let read = on_wall(&s, &b, &local, (&[0, 1], &[vertex(1)]), cell);
    let Ok(Presentation::Of(q)) = read else {
        panic!("not read: {:?}", read.err());
    };
    assert!(matches!(q.zero, Zero::None), "{:?}", q.zero);
    assert_eq!(q.x, cell.0, "the cell's azimuths");
    assert!(
        q.y.0 <= v && v + 0.1 <= q.y.1,
        "the face's points: {:?}",
        q.y
    );
    assert!(
        cell.1.0 <= q.y.0 && q.y.1 <= cell.1.1,
        "the cell: {:?}",
        q.y
    );
}

/// **A side of no width has no parameters** ([`has_width`]): in a cell
/// sixteen ulps of one wide [`covered`] reads the side's middle alone, so the
/// side on the two arcs is said to lie on them and nothing is said of its ends.
/// It is given no parameters, so the graph over their circle does not read it
/// ([`Along::under_graph`]); a side on them forty ulps wide has them. Red if the
/// side's width is not asked. As thin a cell a tenth of a radian past the arcs
/// has no side on them, and is a cell not read, [`Unpresented::Local`] and no
/// axis named ([`sides_are_the_faces`]), so it certifies nothing: the face runs
/// on there with no arc by it ([`no_arc_beside`]).
#[test]
fn a_side_of_no_width_has_no_parameters() {
    let s = ring(2.0);
    let v = FRAC_PI_2;
    let b = along_both([((0.2, 0.7), [2, 1]), ((0.7, 1.5), [1, 3])], v, true);
    let local = at_the_corner();
    no_arc_beside(1.6, v);
    let read = |at: f64, ulps: u32| {
        let near: (&[usize], &[VertexKey]) = (&[0, 1], &[vertex(1)]);
        on_wall(&s, &b, &local, near, narrow(at, ulps, v))
    };
    let past = read(1.6, 16);
    assert!(
        matches!(past, Err(Unpresented::Local(None))),
        "past the arcs"
    );
    for (ulps, has) in [(16, false), (40, true)] {
        let read = read(1.0, ulps);
        let Ok(Presentation::Of(q)) = read else {
            panic!("{ulps} ulps: not read: {:?}", read.err());
        };
        let Zero::Side(_, a) = &q.zero else {
            panic!("{ulps} ulps: {:?}", q.zero);
        };
        assert_eq!(
            (a.edges.len(), a.on_edges, a.params.is_some()),
            (2, true, has),
            "{ulps} ulps"
        );
    }
}
