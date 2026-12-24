//! **Two faces of one surface sharing two edges that meet at a corner**
//! ([`parted_at_one_edge`]): a patch in a quarter of the vertex's chart, and
//! a wall over the other three, which runs round the patch's corner. Each face
//! lies on the other's carrier. On a cylinder the edges are a ruling and a
//! rim's arc, which no plane holds. On a plane, where they are two lines, the
//! rows ask only what must not be parted: a wall read as the half-plane of the
//! one edge asked near still holds its part of the other.

use super::*;

type P = (f64, f64);
type Cell = (P, P);

/// The surface the two faces lie on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    Cylinder,
    Plane,
}

const EVERY: [On; 2] = [On::Cylinder, On::Plane];

/// How far the faces run from the corner, which is at `(0, 0)`.
const FAR: f64 = 0.4;

/// The shared ruling, or line, `u = 0` below the corner, and the shared arc,
/// or line, `v = 0` past it.
const RULING: u64 = 1;
const ARC: u64 = 2;
/// The corner.
const V: u64 = 1;

/// A face of `on` on the chart polygon `pts`, its loop counter-clockwise,
/// each side along a chart axis: `keys` its edges' keys, the side `k` from
/// `pts[k]`, and `names` its corners' keys.
fn wall(on: On, pts: &[P], keys: &[u64], names: &[u64]) -> Boundary {
    let b = match on {
        On::Cylinder => on_the_cylinder(pts, keys, names),
        On::Plane => {
            let (_, b) = polygon_face(pts);
            let n = pts.len();
            let edges = (b.edges.into_iter().enumerate())
                .map(|(k, e)| Rim {
                    key: edge(keys[k]),
                    ends: [names[k], names[(k + 1) % n]].map(vertex),
                    ..e
                })
                .collect();
            let at = |(u, v): P| Point3::new(iv0(u), iv0(v), iv0(0.0));
            let vertices = (names.iter().zip(pts))
                .map(|(&k, &p)| (vertex(k), at(p)))
                .collect();
            Boundary {
                edges,
                vertices,
                facts: None,
                ..b
            }
        }
    };
    let shared: Vec<VertexKey> = (names.iter().copied())
        .filter(|&k| k <= 3)
        .map(vertex)
        .collect();
    b.with_runs()
        .with_vertex_runs(&shared)
        .with_class(edge(RULING), crate::EdgeClass::Seam)
        .with_class(edge(ARC), crate::EdgeClass::Seam)
}

/// [`wall`] on [`cylinder`], each side a ruling or a parallel's arc, no fact
/// kept.
fn on_the_cylinder(pts: &[P], keys: &[u64], names: &[u64]) -> Boundary {
    let n = pts.len();
    let edges = (0..n)
        .map(|k| {
            let (a, b) = (pts[k], pts[(k + 1) % n]);
            let ends = [names[k], names[(k + 1) % n]];
            let ruling = a.0 == b.0;
            // Stored up its axis, and used down it where the loop runs so.
            let (from, to) = if ruling { (a.1, b.1) } else { (a.0, b.0) };
            let plus = from < to;
            let (lo, hi) = (from.min(to), from.max(to));
            let carrier = if ruling {
                Curve3::line(on_cyl(a.0, 0.0), geom_core::UnitVec3::exact_z())
            } else {
                Curve3::circle(
                    Point3::new(iv0(0.0), iv0(0.0), iv0(a.1)),
                    ez(),
                    geom_core::Size::fixture(iv0(1.0)),
                    ex(),
                )
            };
            let up = |[x, y]: [u64; 2]| if plus { [x, y] } else { [y, x] };
            Rim {
                key: edge(keys[k]),
                arc: Some(RunEdge::new(carrier, (iv0(lo), iv0(hi)))),
                ends: up(ends).map(vertex),
                uses: vec![Use {
                    plus,
                    image: Some(if plus { [p2(a), p2(b)] } else { [p2(b), p2(a)] }),
                    iso: Some(Iso {
                        held: if ruling { Axis::U } else { Axis::V },
                        at: iv0(if ruling { a.0 } else { a.1 }),
                        full: false,
                    }),
                    curve: None,
                }],
                ..Rim::bare()
            }
        })
        .collect();
    let span = |f: fn(&P) -> f64| {
        pts.iter()
            .map(f)
            .fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
    };
    Boundary {
        sense: geom_brep::FaceSense::ALONG,
        edges,
        vertices: names
            .iter()
            .zip(pts)
            .map(|(&k, &(u, v))| (vertex(k), on_cyl(u, v)))
            .collect(),
        extent: Some([span(|p| p.0), span(|p| p.1)]),
        walk: Some(Walk::ringless((0..n).map(|i| (i, true)).collect())),
        ..Boundary::default()
    }
}

/// The patch below the arc and past the ruling: `u > 0`, `v < 0`.
fn patch(on: On) -> Boundary {
    wall(
        on,
        &[(0.0, 0.0), (0.0, -FAR), (FAR, -FAR), (FAR, 0.0)],
        &[RULING, 10, 11, ARC],
        &[V, 2, 12, 3],
    )
}

/// The wall round it: every other quarter about the corner.
fn round(on: On) -> Boundary {
    wall(
        on,
        &[
            (0.0, -FAR),
            (0.0, 0.0),
            (FAR, 0.0),
            (FAR, FAR),
            (-FAR, FAR),
            (-FAR, -FAR),
        ],
        &[RULING, ARC, 20, 21, 22, 23],
        &[2, V, 3, 21, 22, 23],
    )
}

/// `(a, b)` in their cells near `at` of the two shared edges and the corner,
/// in both orders: whether one edge alone parts them, and the pair's answer.
fn asked(
    on: On,
    (a, ca): (&Boundary, Cell),
    (b, cb): (&Boundary, Cell),
    at: &[u64],
) -> [(bool, Outcome); 2] {
    let s = match on {
        On::Cylinder => cylinder(),
        On::Plane => polygon_face(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]).0,
    };
    let own = [a, b].map(|f| {
        let slot = |k: u64| f.index(edge(k)).expect("a shared edge");
        Local {
            edges: vec![slot(RULING), slot(ARC)],
            vertices: vec![vertex(V)],
        }
    });
    let piece = |n: u64, boundary, (u, v): Cell, local| Piece {
        toward: None,
        face: face(n),
        surface: &s,
        whole: false,
        boundary,
        u,
        v,
        local,
        ball: chart_ball(&s, u, v),
    };
    let (x, y) = (piece(1, a, ca, &own[0]), piece(2, b, cb, &own[1]));
    let ask = |x: &Piece<'_>, y: &Piece<'_>| {
        let slot = |p: &Piece<'_>, k: u64| p.boundary.index(edge(k)).expect("a shared edge");
        let near = Near {
            edges: at.iter().map(|&k| (slot(x, k), slot(y, k))).collect(),
            vertices: vec![vertex(V)],
        };
        let fresh = (FacePoses::default(), FacePoses::default());
        let poses = (&fresh.0, &fresh.1);
        let alone = match near.edges[..] {
            [one] => {
                let alone = Near::along(x.boundary, one, &near.vertices);
                Some(first_order(x, y, &alone, band(), true, poses, None))
                    .filter(|read| matches!(read, Outcome::Certified { .. }))
            }
            _ => parted_at_one_edge(x, y, &near, band(), poses, None),
        }
        .is_some();
        (alone, certify_pair(x, y, &near, band()))
    };
    [ask(&x, &y), ask(&y, &x)]
}

const BOTH: [u64; 2] = [RULING, ARC];

/// Each surface with each of the sizes `of`.
fn cells(of: &[f64]) -> impl Iterator<Item = (On, f64)> {
    EVERY
        .into_iter()
        .flat_map(move |on| of.iter().map(move |&s| (on, s)))
}

fn certified(got: &Outcome) -> bool {
    matches!(got, Outcome::Certified { .. })
}

/// **Cells that meet along one of a corner's two shared edges are parted
/// there**: the patch's cell at the corner against the wall's cell across
/// the ruling, and against its cell across the arc, from a tenth of the face
/// down to thirty ε. Red where the pair is asked near both edges alone, or
/// where edges that share an end are left out.
#[test]
fn two_faces_of_one_cylinder_are_parted_at_the_edge_their_cells_meet_on() {
    let on = On::Cylinder;
    for s in [4e-2, 1e-3, 1e-5, 30.0 * Tol::witness().eps()] {
        let (patch, round) = (patch(on), round(on));
        let mine = ((0.0, s), (-s, 0.0));
        for (across, theirs) in [
            ("the ruling", ((-s, 0.0), (-s, 0.0))),
            ("the arc", ((0.0, s), (0.0, s))),
        ] {
            for (alone, got) in asked(on, (&patch, mine), (&round, theirs), &BOTH) {
                assert!(alone, "{s}, {across}: one edge alone parts it");
                assert!(certified(&got), "{s}, {across}: {got:?}");
            }
        }
    }
}

/// **Cells that both hold a stretch of each shared edge are never parted at
/// one**: the patch's cell at the corner against the wall's cell about it, of
/// several lengths along each edge. The points of the other edge they both
/// hold are common points off the one asked. Red where the other edge is
/// still read as shared near one alone.
#[test]
fn cells_that_hold_both_edges_of_a_corner_are_never_parted_at_one() {
    for (on, s) in cells(&[1e-1, 1e-3, 1e-5]) {
        let (patch, round) = (patch(on), round(on));
        for (du, dv) in [(s, s), (0.1 * s, s), (s, 0.1 * s)] {
            let (mine, theirs) = (((0.0, du), (-dv, 0.0)), ((-s, du), (-dv, s)));
            for (alone, got) in asked(on, (&patch, mine), (&round, theirs), &BOTH) {
                assert!(
                    !alone && !certified(&got),
                    "{on:?}, {s}, {du}, {dv}: {got:?}"
                );
            }
        }
    }
}

/// **A patch that runs on past the shared arc, over the wall, is never parted
/// near the ruling where both cells hold a point of the overlap.** The two
/// share the ruling's line, and past the corner the patch covers what the
/// wall covers. It is told that the arc bounds it, which is false, so nothing
/// is asked near the arc. Cells drawn at random about the overlap's corner,
/// each pair holding a common point off the ruling. Red where a certificate
/// near one edge says nothing of the rest of the two cells.
#[test]
fn a_patch_run_past_its_shared_arc_is_never_parted_at_the_ruling() {
    let mut rng = test_utils::fuzz::pinned_sweep("two_edges_of_a_corner", 0x5eed_2512_2300_0001);
    for (on, over) in cells(&[1e-1, 1e-2, 1e-4]) {
        let round = round(on);
        let past = wall(
            on,
            &[
                (0.0, over),
                (0.0, 0.0),
                (0.0, -FAR),
                (FAR, -FAR),
                (FAR, over),
            ],
            &[30, RULING, 10, 11, ARC],
            &[31, V, 2, 12, 3],
        );
        for _ in 0..25 {
            // A point of both faces off the ruling, and a cell of each about it.
            let at = (over * (0.1 + 0.9 * rng.unit()), over * rng.unit());
            let mut about = |by: f64| {
                let mut r = |x: f64| (x - by * rng.unit(), x + by * rng.unit());
                (r(at.0), r(at.1))
            };
            let (mine, theirs) = (about(over), about(over));
            for (alone, got) in asked(on, (&past, mine), (&round, theirs), &[RULING]) {
                assert!(
                    !alone && !certified(&got),
                    "{on:?}, {over}, {mine:?}, {theirs:?}: {got:?}"
                );
            }
        }
    }
}

/// **A patch folded back over the wall from the shared ruling is never
/// parted**: both leave the ruling to one side, `u < 0`, so they cover one
/// region of the surface. Near the ruling alone and near both edges, in
/// cells at the corner. Red where a separator stands the two on two sides.
#[test]
fn a_patch_folded_over_the_wall_from_the_ruling_is_never_parted() {
    for (on, s) in cells(&[4e-2, 1e-3, 1e-5]) {
        let round = round(on);
        let folded = wall(
            on,
            &[(0.0, -FAR), (0.0, 0.0), (-FAR, 0.0), (-FAR, -FAR)],
            &[RULING, ARC, 11, 10],
            &[2, V, 3, 12],
        );
        let cell = ((-s, 0.0), (-s, 0.0));
        for at in [&BOTH[..], &[RULING]] {
            for (alone, got) in asked(on, (&folded, cell), (&round, cell), at) {
                assert!(!alone && !certified(&got), "{on:?}, {s}, {at:?}: {got:?}");
            }
        }
    }
}
