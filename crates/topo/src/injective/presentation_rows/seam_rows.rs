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
    closed_torus_face_over(edges, extent).with_tier_3_read()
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

/// A face of another tube on the same side of the parallel `v` of [`ring`]`(2)`
/// as the face above it, along the same `arcs` of it: the tube whose circle runs
/// through the parallel and through the point `lift` rad up the first's. Its
/// surface, the face, and where the parallel is on its chart.
fn meeting_again(arcs: Arcs, v: f64, lift: f64) -> (Surface<Interval>, Boundary, f64) {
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
    (torus, faced(edges, [(0.0, TURN), (w, w + 0.4)]), w)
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
                let (torus, y, w) = meeting_again(arcs, v, lift);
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

/// **Rows that may agree but do not certify no crossing pair**: the second arc's
/// row stands three bands from the first's on the circle, and is known to a
/// bracket just wide enough that this is not decided. The side has its
/// parameters, and the pair of
/// [`a_face_crossing_beside_a_seam_of_two_shared_edges_is_never_certified`] that
/// meets again is not certified; the one that does not is.
///
/// Red if the rows' spread is dropped with the pair certified, or if the side is
/// refused, which leaves the crossing pair unasked.
#[test]
fn a_crossing_pair_whose_rows_may_agree_and_do_not_is_not_certified() {
    let s = ring(2.0);
    let v = FRAC_PI_2;
    // On this parallel a radian is two metres: 1.5 is three bands.
    let eps = band().zero();
    let (low, high) = (0.99 * eps, 2.01 * eps);
    let stood_off = |b: &mut Boundary, w: f64| {
        let mut row = harmonic([0.0, w], 1.0, (0.0, 0.0, 0.0));
        row.p0[0] = iv((low, high));
        b.edges[1].uses[0].curve = Some(ChartCurve::harmonic_for_tests(row));
    };
    for (arcs, u) in arcs() {
        let mut x = along_both(arcs, v, true);
        stood_off(&mut x, v);
        for (e, o) in [(0, 1), (1, 0)] {
            let got = seam_params(&x.edges[e], &x.edges[o], (u - 0.1, u + 0.1), band());
            assert!(got.is_some(), "{arcs:?}, by {e}: the side is read");
        }
        for (lift, crosses) in [(0.05, true), (1e-3, true), (-0.5, false)] {
            let (torus, mut y, w) = meeting_again(arcs, v, lift);
            stood_off(&mut y, w);
            assert_eq!(
                parted(
                    (&s, &x, (u, v), (0.1, 0.1)),
                    (&torus, &y, (u, w), (0.1, 0.1))
                ),
                !crosses,
                "arcs {arcs:?}: meets again {lift:e} rad up"
            );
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
        let (a, b) = seam_params(&x.edges[0], &x.edges[1], (2.9, 3.1), band()).expect("read");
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
/// run back; one farther off than two rows of one circle can be, three bands;
/// an edge the face holds twice; the circle restated with another seam, or
/// known to a bracket; an edge that is no conic. Red if only the shared end is
/// compared, if the rows may be any distance apart, or if a second use or
/// another statement is let through.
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
    let read = |o: &Rim| seam_params(&e, o, range, band());
    let (a, b) = read(&with(0.0, 1.0)).expect("one map");
    assert!(a <= 0.65 && 0.75 <= b && b - a < 0.1 + 1e-12, "{a}, {b}");
    let near = |(p, q): (f64, f64)| (p - a).abs() < 1e-12 && (q - b).abs() < 1e-12;
    assert!(seam_params(&with(0.0, 1.0), &e, range, band()).is_some_and(near));
    for k in [-1.0, 1.0] {
        assert!(read(&with(k * TURN, 1.0)).is_some(), "{k} turns on");
    }
    // A row whose phase stands turns off the span is read on the span's lap.
    let off = with(3.0 * TURN, 1.0);
    let (p, q) = seam_params(&off, &e, range, band()).expect("one map");
    assert!(near((p, q)), "{p}, {q}");
    // Winding `n` times: `phase + n·t` is `t` at `0.7`.
    let winding = |n: f64| with(0.7 * (1.0 - n), n);
    assert_eq!(read(&winding(2.0)), None, "half a turn off at the far end");
    assert_eq!(read(&winding(3.0)), None, "a whole turn off at the far end");
    assert_eq!(read(&winding(-1.0)), None, "run back, a turn off");
    // The circle's radius is 2, so a radian is two metres on it. Two rows of
    // one circle are within two bands: just short of it, at every ε (a
    // hundredth short of 1e-9 radians at ε 1e-9), and three bands off.
    let eps = band().zero();
    assert!(
        read(&with(0.99 * eps, 1.0)).is_some(),
        "two rows of one circle"
    );
    assert_eq!(read(&with(1.5 * eps, 1.0)), None, "beside the map");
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
        seam_params(&wide(&e), &wide(&with(0.0, 1.0)), range, band()),
        None,
        "a circle within a bracket"
    );
    // The turns nearest, and what is past them; none for an enclosure that
    // could be nearest two.
    let (k, past) = past_turns(iv((TURN + 0.1, TURN + 0.2))).expect("one turn");
    assert!(k == 1.0 && past.lo() < 0.1 + 1e-12 && past.hi() > 0.2 - 1e-12);
    assert!(past_turns(iv((-0.1, TURN + 0.1))).is_none(), "two");
    let mut line = with(0.0, 1.0);
    line.recut(|carrier, _| *carrier = Curve3::line(origin(), geom_core::UnitVec3::exact_z()));
    assert_eq!(read(&line), None, "no conic");
}

/// **A side along two arcs of one circle has its parameters whichever arc
/// is read first** ([`seam_params`]): on a circle of radius 0.3, arcs over
/// `[0, 4.7]` and `[4.8, 2π]` meeting at its start, whose rows are parted
/// by nothing, by a rounding either way, and by a lap and a rounding, or are
/// known to a bracket, as a body's are at `Interval`. In
/// both orders the parameters hold what each row reads over the side, up
/// to whole turns, and are no wider than the side by more than what parts
/// the rows. Where the rows are farther apart than two bands on the
/// circle, or the second runs back, there are none in either order.
///
/// Red where the two rows must agree exactly: the arc whose end is at 0
/// has no rounding there to hold the other's.
#[test]
fn a_side_along_two_arcs_has_parameters_whichever_is_read_first() {
    const RADIUS: f64 = 0.3;
    // An arc over `span` whose row moves along `u` as `phase + rate·t`, the
    // phase known to `wide`.
    let arc =
        |key: u64, ends: [u64; 2], (a, b): (f64, f64), phase: f64, wide: f64, rate: f64| Rim {
            key: edge(key),
            arc: Some(RunEdge::new(
                Curve3::circle(origin(), ez(), geom_core::Size::fixture(iv0(RADIUS)), ex()),
                (iv0(a), iv0(b)),
            )),
            ends: ends.map(vertex),
            uses: vec![Use {
                plus: true,
                image: Some([p2((phase + rate * a, 1.0)), p2((phase + rate * b, 1.0))]),
                iso: Some(Iso {
                    held: Axis::V,
                    at: iv0(1.0),
                    full: false,
                }),
                curve: Some(ChartCurve::harmonic_for_tests(Harmonic {
                    p0: [iv((phase - wide, phase + wide)), iv0(1.0)],
                    pa: [iv0(0.0); 2],
                    pb: [iv0(0.0); 2],
                    pl: [iv0(rate), iv0(0.0)],
                })),
            }],
            ..Rim::bare()
        };
    let start = |phase, wide, rate| arc(17, [2, 3], (0.0, 4.7), phase, wide, rate);
    let end = |phase, wide| arc(13, [1, 2], (4.8, TURN), phase, wide, 1.0);
    // The side, across the circle's start.
    let range = (-0.01, 0.02);
    let holds = |(lo, hi): (f64, f64), read: f64| {
        (-2..=2).any(|k| {
            let read = read + f64::from(k) * TURN;
            lo <= read + 1e-14 && read - 1e-14 <= hi
        })
    };
    let rounding = 4.625929269271486e-17;
    for (what, p, q, wide) in [
        ("one row", 0.0, 0.0, 0.0),
        ("a rounding", -rounding, 0.0, 0.0),
        ("a rounding the other way", rounding, 0.0, 0.0),
        (
            "a lap and its rounding",
            TURN + 4.0 * f64::EPSILON,
            0.0,
            0.0,
        ),
        ("a lap back", 0.0, TURN, 0.0),
        ("a bracket", rounding, 0.0, 1e-13),
    ] {
        let (a, b) = (start(p, wide, 1.0), end(q, wide));
        for (order, e, o) in [("the first arc", &a, &b), ("the second", &b, &a)] {
            let got = seam_params(e, o, range, band());
            let (lo, hi) = got.unwrap_or_else(|| panic!("{what}, by {order}: none"));
            for phase in [p, q] {
                for at in [range.0, range.1] {
                    assert!(
                        holds((lo, hi), at - phase),
                        "{what}, by {order}: ({lo}, {hi}) holds what phase {phase} reads at {at}"
                    );
                }
            }
            assert!(
                hi - lo < range.1 - range.0 + 1e-13 + 10.0 * wide,
                "{what}, by {order}: ({lo}, {hi}) is the side"
            );
        }
    }
    let apart = 2.0 * band().zero() / RADIUS;
    for (what, p, rate, read) in [
        ("within two bands", 0.99 * apart, 1.0, true),
        ("within them the other way", -0.99 * apart, 1.0, true),
        ("past two bands", 1.01 * apart, 1.0, false),
        ("past them the other way", -1.01 * apart, 1.0, false),
        ("run back", 0.0, -1.0, false),
    ] {
        let (a, b) = (start(p, 0.0, rate), end(0.0, 0.0));
        for (order, e, o) in [("the first arc", &a, &b), ("the second", &b, &a)] {
            let got = seam_params(e, o, range, band());
            assert_eq!(got.is_some(), read, "{what}, by {order}: {got:?}");
            // Each row's reading is held, though they part by all but two bands.
            for (phase, at) in [p, 0.0]
                .into_iter()
                .flat_map(|p| [(p, range.0), (p, range.1)])
            {
                assert!(
                    got.is_none_or(|t| holds(t, at - phase)),
                    "{what}, by {order}: {got:?} holds what phase {phase:e} reads at {at}"
                );
            }
        }
    }
}

/// The arcs `[0.2, 0.7]` and `[0.7, 1.5]` of the parallel `v`, the far end of
/// the one numbered `wide` known to `by` either way, for the face above it or
/// below.
fn with_a_far_end_known_to(by: f64, wide: usize, v: f64, above: bool) -> Boundary {
    let mut b = along_both([((0.2, 0.7), [2, 1]), ((0.7, 1.5), [1, 3])], v, above);
    let far = [0.2, 1.5][wide];
    let far = iv((far - by, far + by));
    let rim = &mut b.edges[wide];
    rim.recut(|_, span| *(if wide == 0 { &mut span.0 } else { &mut span.1 }) = far);
    if let Some(ends) = &mut rim.uses[0].image {
        ends[1 - usize::from(wide == 0)].x = far;
    }
    b
}

/// **An arc's far end known to a bracket is no disagreement of the two rows**
/// ([`seam_params`]): on two arcs of one row, either's far end known to nothing
/// or to as much as a fifth of a radian, the side has its columns' parameters by
/// either arc, and the two faces along them are parted at the vertex. So where
/// the rows' phases are known to one bracket: they may agree. Where the rows are
/// apart by just over two bands the side has none, however wide the end.
///
/// Red where the end's bracket is charged to the rows, which refuses a body
/// built over a box that is certified member by member.
#[test]
fn an_arcs_far_end_known_to_a_bracket_parts_no_rows() {
    let (s, v, range) = (ring(2.0), FRAC_PI_2, (0.65, 0.75));
    // On this parallel a radian is two metres.
    let eps = band().zero();
    for by in [0.0, eps, 1e-6, 1e-3, 0.2] {
        for wide in [0, 1] {
            let [x, y] = [true, false].map(|above| with_a_far_end_known_to(by, wide, v, above));
            let mut apart = x.clone();
            apart.edges[1].uses[0].curve = Some(ChartCurve::harmonic_for_tests(harmonic(
                [1.01 * eps, v],
                1.0,
                (0.0, 0.0, 0.0),
            )));
            for (e, o) in [(0, 1), (1, 0)] {
                let of = |b: &Boundary| seam_params(&b.edges[e], &b.edges[o], range, band());
                let got = of(&x).unwrap_or_else(|| panic!("{by:e} on {wide}, by {e}: none"));
                assert!(
                    got.0 <= range.0 && range.1 <= got.1 && got.1 - got.0 < 0.1 + 1e-12,
                    "{by:e} on {wide}, by {e}: {got:?}"
                );
                assert_eq!(of(&apart), None, "{by:e} on {wide}, by {e}: rows apart");
            }
            // The cells reach neither far end.
            let half = (0.1, 0.1);
            assert!(
                parted((&s, &x, (0.7, v), half), (&s, &y, (0.7, v), half)),
                "{by:e} on {wide}"
            );
        }
    }
    let mut phased = with_a_far_end_known_to(0.0, 0, v, true);
    for rim in &mut phased.edges {
        let mut row = harmonic([0.0, v], 1.0, (0.0, 0.0, 0.0));
        row.p0[0] = iv((-1e-3, 1e-3));
        rim.uses[0].curve = Some(ChartCurve::harmonic_for_tests(row));
    }
    for (e, o) in [(0, 1), (1, 0)] {
        let got = seam_params(&phased.edges[e], &phased.edges[o], range, band());
        assert!(
            got.is_some_and(|(lo, hi)| lo <= range.0 - 1e-3 && range.1 + 1e-3 <= hi),
            "phases known to a bracket, by {e}: {got:?}"
        );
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
        Some(Seam {
            edges: [edge(1), edge(2)],
            span: None,
        })
    );
    assert_eq!(seam_of(&x, &near, &px, &read(&other)), None, "another edge");
}

/// **A side of no width has no parameters** ([`has_width`]): in a cell
/// sixteen ulps of one wide [`covered`] answers without reading an edge, so the
/// side is said to lie on the two arcs where it runs eight ulps past the end
/// of the second. It is given no parameters there, nor inside the arcs, so the
/// graph over their circle does not read it ([`Along::under_graph`]); a side on
/// them forty ulps wide has them. A cell as narrow a tenth of a radian past
/// them names neither: no arc reaches it ([`reach`]). Red if the side's
/// width is not asked, or if a narrow cell is taken as reached by every edge.
#[test]
fn a_side_of_no_width_has_no_parameters() {
    let s = ring(2.0);
    let v = FRAC_PI_2;
    let b = along_both([((0.2, 0.7), [2, 1]), ((0.7, 1.5), [1, 3])], v, true);
    let local = at_the_corner();
    let read = |at: f64, ulps: i32| {
        let cell = (
            (at, at + f64::from(ulps) * f64::EPSILON),
            (v - 0.1, v + 0.1),
        );
        on_wall(&s, &b, &local, (&[0, 1], &[vertex(1)]), cell)
    };
    assert!(
        matches!(
            read(1.6, 16),
            Ok(Presentation::Of(q)) if matches!(q.zero, Zero::None)
        ),
        "past both arcs, neither is a side"
    );
    let end = 1.5 - 8.0 * f64::EPSILON;
    for (at, ulps, has) in [(end, 16, false), (1.0, 16, false), (1.0, 40, true)] {
        let read = read(at, ulps);
        let Ok(Presentation::Of(q)) = read else {
            panic!("at {at}, {ulps}: not read: {:?}", read.err());
        };
        let Zero::Side(_, a) = &q.zero else {
            panic!("at {at}, {ulps}: {:?}", q.zero);
        };
        assert_eq!(
            (a.edges.len(), a.on_edges, a.params.is_some()),
            (2, true, has),
            "at {at}, {ulps} ulps"
        );
    }
}
