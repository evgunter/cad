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
    faced(vec![e, o], if above { (v, v + 0.4) } else { (v - 0.4, v) })
}

/// The face of `edges` whose stored extent is the whole turn and `v`.
fn faced(edges: Vec<Rim>, v: (f64, f64)) -> Boundary {
    let lever = || geom_core::predicate::fixture_lever(iv0(1.0));
    let mut b = closed_torus_face_over(edges, [(0.0, TURN), v]);
    b.facts = Some(Facts {
        edge_runs: BTreeMap::from([(edge(1), lever()), (edge(2), lever())]),
        ..Facts::default()
    });
    b
}

/// Whether the cells `half` about the chart points `x.2` and `y.2`, both
/// arcs shared in each, are certified; the answer is one either face first.
fn parted(
    x: (&Surface<Interval>, &Boundary, (f64, f64)),
    y: (&Surface<Interval>, &Boundary, (f64, f64)),
    half: f64,
) -> bool {
    let local = at_the_corner();
    let cell = |n: u64, (surface, boundary, at): (_, _, (f64, f64))| Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary,
        u: (at.0 - half, at.0 + half),
        v: (at.1 - half, at.1 + half),
        local: &local,
        ball: Ball::holding(origin(), origin()),
    };
    let (x, y) = (cell(1, x), cell(2, y));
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
                    parted((&s, &x, (u, v)), (&s, &y, (u, v)), half),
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
                    let (_, (a, b)) = rim.arc.clone().expect("an arc");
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
                let y = faced(edges, (w, w + 0.4));
                assert_eq!(
                    parted((&s, &x, (u, v)), (&torus, &y, (u, w)), 0.1),
                    !crosses,
                    "v {v}, arcs {arcs:?}: meets again {lift:e} rad up"
                );
            }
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
        assert!(parted((&s, &x, (3.0, v)), (&s, &y, (3.0, v)), 0.1));
        let (a, b) = seam_params(&x.edges[0], &x.edges[1], (2.9, 3.1)).expect("read");
        assert!(2.9 - 1e-12 < a && b < 3.1 + 1e-12, "the columns': {a}, {b}");
        assert!(
            !parted((&s, &x, (PI, v)), (&s, &y, (PI, v)), PI),
            "a cell over the whole circle"
        );
    }
}

/// **The other edge's row is the lead's map at both its ends, or nothing is
/// read** ([`seam_params`]). The pair as posed is read, its row moved by
/// whole turns too, off either edge. Not read: a row that agrees at the shared vertex alone,
/// winding twice so that its far end is a turn on, or run back; one off by
/// a rounding a chart point would not show, `1e-9`; an edge the face holds
/// twice; the circle restated with another seam; an edge that is no conic.
/// Red if only the shared end is compared, if the turns are rounded to and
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
    let (_, span) = restated.arc.clone().expect("an arc");
    restated.arc = Some((
        Curve3::circle(
            Point3::new(iv0(0.0), iv0(0.0), iv0(0.5 * v.sin())),
            ez(),
            geom_core::Size::fixture(iv0(2.0 + 0.5 * v.cos())),
            Vec3::new(iv0(-1.0), iv0(0.0), iv0(0.0)),
        ),
        span,
    ));
    assert_eq!(read(&restated), None, "another seam");
    let mut line = with(0.0, 1.0);
    line.arc = Some((Curve3::line(origin(), geom_core::UnitVec3::exact_z()), span));
    assert_eq!(read(&line), None, "no conic");
}

/// **Two edges that do not meet at one vertex give the side no parameters
/// across the gap between them** ([`covered`]): the second arc starting
/// `1e-9` rad past the first's end, at a vertex of its own. Joined by one
/// vertex the same gap is that vertex read twice ([`joints`]). Red if the
/// joint is not asked for by key.
#[test]
fn two_edges_that_do_not_meet_give_a_side_no_parameters_across_their_gap() {
    let s = ring(2.0);
    let v = FRAC_PI_2;
    let local = at_the_corner();
    for (gap, start, read) in [(0.0, 1, true), (1e-9, 1, true), (1e-9, 4, false)] {
        let arcs = [((0.2, 0.7), [2, 1]), ((0.7 + gap, 1.5), [start, 3])];
        let b = along_both(arcs, v, true);
        let cell = ((0.6, 0.8), (v - 0.1, v + 0.1));
        let has = match on_wall(&s, &b, &local, (&[0, 1], &[vertex(1)]), cell) {
            Ok(Presentation::Of(q)) => {
                matches!(&q.zero, Zero::Side(_, a) if a.params.is_some())
            }
            _ => false,
        };
        assert_eq!(has, read, "gap {gap:e}, from vertex {start}");
    }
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
