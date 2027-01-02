//! **The pieces of a line edge lying in a planar face, at the sweep**
//! ([`super::settle_in_face`]).
//!
//! The poses are an edge in a wall: a triangular prism's apex edge on
//! `y = 0.5`, beside a brick over `y ∈ [0.5, 1.5]` whose face `y = 0.5`
//! holds part of the apex, a face of the brick crossing the apex on that
//! face's edge; and an edge of a lid brick lying in the top of a
//! U-shaped prism, over the notch whose floor stands within a band of
//! the edge's midpoint.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    ContactAcc, InFace, PendingRow, SweepKnobs, SweepStrategy, settle_in_face, sweep_and_settle,
};
use crate::boolean::{
    Cell, EfContact, GluedPairs, Operand, ReductionContacts, VfContact, VvContact,
};
use crate::test_support_fixtures::{brick, prism_z};
use crate::{Backing, Body, EdgeKey, FaceKey, VertexKey};
use geom_core::{Band, Point3, Tol};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn point(body: &Body<f64>, v: VertexKey) -> Point3<f64> {
    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
}

/// The face of `body` whose plane has outward normal `n`.
fn face_along(body: &Body<f64>, n: [f64; 3]) -> FaceKey {
    let hits: Vec<FaceKey> = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&f| {
            crate::face_normal::face_plane(body, f)
                .is_some_and(|p| p.normal.x * n[0] + p.normal.y * n[1] + p.normal.z * n[2] > 0.99)
        })
        .collect();
    assert_eq!(hits.len(), 1, "one face along {n:?}");
    hits[0]
}

/// The edge of `body` from `p` to `q`, either way round.
fn edge_at(body: &Body<f64>, p: Point3<f64>, q: Point3<f64>) -> EdgeKey {
    body.edges()
        .map(|(k, _)| k)
        .find(|&e| {
            let (u, v) = body.edge_vertices(e).unwrap();
            let (pu, pv) = (point(body, u), point(body, v));
            let near = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-12;
            (near(pu, p) && near(pv, q)) || (near(pu, q) && near(pv, p))
        })
        .expect("the edge is in the body")
}

/// Both directions and the settle, on clones, over the records `seed`
/// writes first: the swept clones, the records and the decisions they
/// cite.
fn sweep(
    a: &Body<f64>,
    b: &Body<f64>,
    seed: impl FnOnce(&mut ContactAcc),
) -> ([Body<f64>; 2], ReductionContacts, Vec<PendingRow>) {
    let tips = crate::sector_shape::SlitTips::of_operands(a, b);
    let (mut x, mut y) = (a.clone(), b.clone());
    let mut acc = ContactAcc::default();
    seed(&mut acc);
    sweep_and_settle(
        (&mut x, &mut y),
        [a, b],
        &tips,
        &mut GluedPairs::default(),
        &mut acc,
        band(),
        SweepStrategy::Realized,
        [&SweepKnobs::default(); 2],
        [None, None],
        crate::boolean::InFaceLines::Whole,
        Tol::witness(),
    )
    .expect("the sweep runs");
    let (records, pending) = acc.finish().unwrap();
    ([x, y], records, pending)
}

/// **Each edge-face record cites the decisions at its own piece's two
/// ends, and no others**, in either operand order. The apex is
/// recorded once, the piece the wall face holds; every decision behind
/// that record names an end of that piece, never the apex's end off the
/// face. Upright, the brick's bottom face splits the apex before the
/// wall face reads it; laid along `x`, the wall face reads the whole
/// apex before the brick's end face splits it.
///
/// Each apex vertex on the wall's plane also carries decoys written
/// before the sweep, a record on the wall's far face and a tie with a
/// wall vertex there, which the record must not cite.
///
/// Mutants: citing the decisions at the ends of the fragment the wall
/// face read names the laid apex's far end; citing an end's record on
/// another face of the wall, or its tie with a wall vertex off the
/// face, names a decoy.
#[test]
fn each_edge_face_record_cites_its_own_pieces_ends() {
    let tol = Tol::witness();
    let tri = [(0.5, 0.0), (0.0, 0.5), (-0.5, 0.0)];
    let laid = |z0, z1| {
        let along_x = geom_core::Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::Vec3::unit_y(),
            core::f64::consts::FRAC_PI_2,
        );
        crate::transform::transform_rigid(
            &prism_z::<f64>(&tri, z0, z1, tol).body,
            &geom_core::test_support::rigid(&along_x, tol),
        )
        .unwrap()
    };
    let p = Point3::new;
    let poses = [
        (
            "upright",
            prism_z::<f64>(&tri, 0.6, 1.3, tol).body,
            brick((-1.0, 1.0), (0.5, 1.5), (1.0, 2.0), tol),
            [p(0.0, 0.5, 1.0), p(0.0, 0.5, 1.3)],
        ),
        (
            "laid out past x = 1",
            laid(0.5, 1.5),
            brick((-1.0, 1.0), (0.5, 1.5), (-1.0, 1.0), tol),
            [p(0.5, 0.5, 0.0), p(1.0, 0.5, 0.0)],
        ),
        (
            "laid out past x = -1",
            laid(-1.5, -0.5),
            brick((-1.0, 1.0), (0.5, 1.5), (-1.0, 1.0), tol),
            [p(-1.0, 0.5, 0.0), p(-0.5, 0.5, 0.0)],
        ),
    ];
    for (pose, apex, wall, ends) in &poses {
        for (x_is, a, b) in [(Operand::A, apex, wall), (Operand::B, wall, apex)] {
            let what = format!("{pose}, apex {x_is:?}");
            let far = face_along(wall, [0.0, 1.0, 0.0]);
            let off = wall
                .vertices()
                .map(|(k, _)| k)
                .find(|&k| point(wall, k).y > 1.0)
                .unwrap();
            let decoys = |acc: &mut ContactAcc| {
                let on_plane = apex.vertices().map(|(k, _)| k);
                for w in on_plane.filter(|&w| (point(apex, w).y - 0.5).abs() < 1e-12) {
                    let mine = (x_is, Cell::Vertex(w));
                    let vf = VfContact {
                        vertex: w,
                        face: far,
                    };
                    acc.vf(
                        x_is,
                        vf,
                        PendingRow::on(mine, (x_is.other(), Cell::Face(far)), None),
                    );
                    let vv = match x_is {
                        Operand::A => VvContact { a: w, b: off },
                        Operand::B => VvContact { a: off, b: w },
                    };
                    acc.vv(
                        vv,
                        PendingRow::on(mine, (x_is.other(), Cell::Vertex(off)), None),
                    );
                }
            };
            let ([sa, sb], records, pending) = sweep(a, b, decoys);
            let (x, y, list, other) = match x_is {
                Operand::A => (
                    &sa,
                    &sb,
                    records.lying_in(Operand::A).collect::<Vec<_>>(),
                    records.lying_in(Operand::B).collect::<Vec<_>>(),
                ),
                Operand::B => (
                    &sb,
                    &sa,
                    records.lying_in(Operand::B).collect::<Vec<_>>(),
                    records.lying_in(Operand::A).collect::<Vec<_>>(),
                ),
            };
            assert!(
                other.is_empty(),
                "{what}: the wall lies in no face of the apex: {other:?}"
            );
            let face = face_along(y, [0.0, -1.0, 0.0]);
            let [c] = list.as_slice() else {
                panic!("{what}: one piece of the apex is recorded: {list:?}");
            };
            assert_eq!(c.face, face, "{what}: the piece lies in the wall face");
            let (u, v) = x.edge_vertices(c.edge).unwrap();
            let near = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-12;
            let (pu, pv) = (point(x, u), point(x, v));
            assert!(
                (near(pu, ends[0]) && near(pv, ends[1]))
                    || (near(pu, ends[1]) && near(pv, ends[0])),
                "{what}: the piece runs {ends:?}: {pu:?} {pv:?}"
            );
            let piece_end = |cell| cell == Cell::Vertex(u) || cell == Cell::Vertex(v);
            let bounding = super::face_vertices(y, face);
            let on_face = |cell| match cell {
                Cell::Face(f) => f == face,
                Cell::Vertex(w) => bounding.contains(&w),
                _ => false,
            };
            for backing in c.cites.iter() {
                let Backing::Decided(i) = backing else {
                    panic!("{what}: the sweep cites its own decisions: {backing:?}");
                };
                let row = pending[usize::try_from(i).unwrap()];
                let cells = |side: Operand| -> Vec<Cell> {
                    row.cells
                        .iter()
                        .filter(|&&(o, _)| o == side)
                        .map(|&(_, cell)| cell)
                        .collect()
                };
                let (mine, theirs) = (cells(x_is), cells(x_is.other()));
                assert!(
                    !mine.is_empty() && mine.into_iter().all(piece_end),
                    "{what}: cited row {i} names the apex at the piece's ends only: {row:?}"
                );
                assert!(
                    !theirs.is_empty() && theirs.into_iter().all(on_face),
                    "{what}: cited row {i} names the wall at the face or a vertex bounding it: {row:?}"
                );
            }
        }
    }
}

/// **An end recorded inside the face holds its piece without its
/// midpoint being read.** The face is the top of a U whose notch floor
/// stands half a band past the edge's midpoint, so that midpoint reads
/// in band of the floor; both ends are recorded strictly inside the face
/// (as the sweep would have recorded them), and the piece is recorded.
///
/// Mutant: holding a piece by its midpoint alone loses the record.
#[test]
fn an_end_resting_in_the_face_holds_its_piece() {
    let tol = Tol::witness();
    let d = 0.5 * band().zero();
    let u: Body<f64> = prism_z(
        &[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 2.0),
            (2.0, 2.0),
            (2.0, 1.5 + d),
            (1.0, 1.5 + d),
            (1.0, 2.0),
            (0.0, 2.0),
        ],
        -1.0,
        0.0,
        tol,
    )
    .body;
    let lid: Body<f64> = brick((0.5, 2.5), (0.0, 1.5), (0.0, 1.0), tol);
    let top = face_along(&u, [0.0, 0.0, 1.0]);
    let edge = edge_at(&lid, Point3::new(0.5, 1.5, 0.0), Point3::new(2.5, 1.5, 0.0));
    let (w0, w1) = lid.edge_vertices(edge).unwrap();
    let mut acc = ContactAcc::default();
    for w in [w0, w1] {
        acc.vf(
            Operand::A,
            VfContact {
                vertex: w,
                face: top,
            },
            PendingRow::on(
                (Operand::A, Cell::Vertex(w)),
                (Operand::B, Cell::Face(top)),
                None,
            ),
        );
    }
    acc.in_face.push(InFace {
        place: [0, 0],
        x_is: Operand::A,
        fragment: edge,
        mark: acc.splits.mark(Operand::A),
        face: top,
    });
    settle_in_face([&lid, &u], &mut acc, band()).expect("the settle reads no midpoint");
    let (records, _) = acc.finish().unwrap();
    assert_eq!(
        records
            .lying_in(Operand::A)
            .map(|c| c.record)
            .collect::<Vec<_>>(),
        [EfContact { edge, face: top }],
        "the edge is recorded in the U's top"
    );
}

/// **A piece shorter than twice the band reads at the corner it leaves,
/// never at its midpoint.** A slab `(0,1)×(0.5,0.8)×(0.5,0.5+w)` and a
/// fill flush with it on five faces from `y = 0.5 + w`, `w = 12ε`, no
/// pair glued: every piece lying in the other's face plane has an end
/// at a corner of that face, and the short ones, across the slab's end
/// faces, hold no point off the band of their ends. The fill's edge
/// where its face toward the channel meets each end face, or the
/// slab's floor or roof, runs across that face of the slab, which holds
/// it; every piece of the slab runs along a boundary of the fill's face
/// it lies in, or off it.
///
/// The corner read's own escalations, and the guard's at `w/2`, are
/// superseded by what it decides, so the frame's log holds none of them.
///
/// Mutants: reading every piece by its midpoint refuses
/// `ContainRead::Vertex` `w/2` from a corner; splicing the corner read
/// with its escalations logs `ReduceUnraisedRead::PieceMidpointAtEnd` at `w/2`.
#[test]
fn a_short_piece_reads_at_its_corner() {
    let tol = Tol::witness();
    let w = 12.0 * tol.eps();
    let slab = brick((0.0, 1.0), (0.5, 0.8), (0.5, 0.5 + w), tol);
    let fill = brick((0.0, 1.0), (0.5 + w, 0.8), (0.5, 0.5 + w), tol);
    for (x_is, a, b) in [(Operand::A, &slab, &fill), (Operand::B, &fill, &slab)] {
        let (([sa, sb], records, _), log) = geom_core::k_stats::detached(|| sweep(a, b, |_| {}));
        let escalated: Vec<geom_core::Predicate> = log
            .recorded()
            .escalations
            .iter()
            .map(geom_core::k_stats::Escalation::predicate)
            .collect();
        assert!(
            escalated.is_empty(),
            "slab {x_is:?}: every piece decided, so the log holds no escalation: {escalated:?}"
        );
        let (in_slab, in_fill, cut) = match x_is {
            Operand::A => (
                records.lying_in(Operand::B).collect::<Vec<_>>(),
                records.lying_in(Operand::A).collect::<Vec<_>>(),
                &sb,
            ),
            Operand::B => (
                records.lying_in(Operand::A).collect::<Vec<_>>(),
                records.lying_in(Operand::B).collect::<Vec<_>>(),
                &sa,
            ),
        };
        assert!(
            in_fill.is_empty(),
            "slab {x_is:?}: no piece of the slab lies inside a face of the fill: {in_fill:?}"
        );
        let mut runs: Vec<[f64; 4]> = in_slab
            .iter()
            .map(|c| {
                let (u, v) = cut.edge_vertices(c.edge).unwrap();
                let (p, q) = (point(cut, u), point(cut, v));
                assert!(
                    (p.y - 0.5 - w).abs() < 1e-15 && (q.y - 0.5 - w).abs() < 1e-15,
                    "slab {x_is:?}: a held piece runs along y = 0.5 + w: {p:?} {q:?}"
                );
                [p.x.min(q.x), p.x.max(q.x), p.z.min(q.z), p.z.max(q.z)]
            })
            .collect();
        runs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(
            runs,
            [
                [0.0, 0.0, 0.5, 0.5 + w],
                [0.0, 1.0, 0.5, 0.5],
                [0.0, 1.0, 0.5 + w, 0.5 + w],
                [1.0, 1.0, 0.5, 0.5 + w],
            ],
            "slab {x_is:?}: the fill's four edges along its face toward the channel"
        );
    }
}

/// The top face of the prism over `profile` (counter-clockwise), and its
/// vertex at `(x, y)`.
fn top_corner(profile: &[(f64, f64)], (x, y): (f64, f64)) -> (Body<f64>, FaceKey, VertexKey) {
    let body: Body<f64> = prism_z(profile, -1.0, 0.0, Tol::witness()).body;
    let top = face_along(&body, [0.0, 0.0, 1.0]);
    let at = Point3::new(x, y, 0.0);
    let v = body
        .vertices()
        .map(|(k, _)| k)
        .find(|&k| (point(&body, k) - at).norm() < 1e-15)
        .expect("the corner is a vertex of the prism");
    (body, top, v)
}

/// **A reflex corner holds a germ that only one of its bounds has on
/// its inner side.** An L's top, its reflex corner at `(1, 1)` between
/// `+x` and `+y`: a germ `w = 12ε` long toward `(−1, 0.5)` runs into the
/// L's upper arm, left of the `+y` bound and on the outer side of the
/// `+x` bound's line; one toward `(0.5, −1)` runs into its lower bar, and
/// one toward `(1, 1)`, off the L, is not held.
///
/// Mutant: reading the corner as convex (both bounds' inner sides)
/// drops the first.
#[test]
fn a_reflex_corner_holds_a_germ_one_bound_alone_reads_inside() {
    let tol = Tol::witness();
    let w = 12.0 * tol.eps();
    let l = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let (body, top, corner) = top_corner(&l, (1.0, 1.0));
    let at = Point3::new(1.0, 1.0, 0.0);
    for ((dx, dy), want) in [
        ((-1.0, 0.5), true),
        ((0.5, -1.0), true),
        ((1.0, 1.0), false),
    ] {
        let to = at + geom_core::Vec3::new(dx, dy, 0.0).normalize() * w;
        let got =
            super::held_at_corners(&body, top, [(Some(corner), at, to), (None, to, at)], band())
                .expect("the face resolves");
        assert_eq!(got, Some(want), "a germ toward ({dx}, {dy})");
    }
}

/// **A straight corner holds a germ whatever its angle to square.** A
/// side of a square with a vertex at its middle, and germs `100ε` and
/// `12ε` long into the square, square to the side and off that by `1` to
/// `30ε` at their tips either way; one along the side is not held.
///
/// Mutant: reading the corner in two halves cut square to the side
/// leaves the germs `2` to `9ε` off square unread.
#[test]
fn a_straight_corner_holds_a_germ_near_square_to_it() {
    let eps = Tol::witness().eps();
    let square = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let (body, top, corner) = top_corner(&square, (1.0, 0.0));
    let at = Point3::new(1.0, 0.0, 0.0);
    let held = |dx: f64, dy: f64| {
        let to = at + geom_core::Vec3::new(dx, dy, 0.0);
        super::held_at_corners(&body, top, [(Some(corner), at, to), (None, to, at)], band())
            .expect("the face resolves")
    };
    for long in [12.0, 100.0] {
        for off in [0.0, 1.0, 2.0, 5.0, 9.0, 30.0] {
            for off in [off * eps, -off * eps] {
                assert_eq!(held(off, long * eps), Some(true), "{long} ε, {off} off");
                assert_eq!(
                    held(off, -long * eps),
                    Some(false),
                    "{long} ε out, {off} off"
                );
            }
        }
        assert_eq!(held(long * eps, 0.0), Some(false), "along the side");
    }
}

/// **A corner whose boundary folds back on itself reads nothing.** A
/// square's top notched to a cusp at `(1, 1)`, its two walls meeting
/// the top edge a fifth of the zero band apart: the corner is a spike
/// at its metering arm, which `sector_shape` refuses, so a germ into
/// the square below the cusp is left to the midpoint.
///
/// Mutant: reading the refused corner as straight (subdivided square to
/// its next bound) holds the germ.
#[test]
fn a_corner_folding_back_on_itself_reads_nothing() {
    let tol = Tol::witness();
    let (w, d) = (12.0 * tol.eps(), 0.1 * band().zero());
    let notched = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 2.0),
        (1.0 + d, 2.0),
        (1.0, 1.0),
        (1.0 - d, 2.0),
        (0.0, 2.0),
    ];
    let (body, top, corner) = top_corner(&notched, (1.0, 1.0));
    let at = Point3::new(1.0, 1.0, 0.0);
    let to = at + geom_core::Vec3::new(0.0, -w, 0.0);
    let got = super::held_at_corners(&body, top, [(Some(corner), at, to), (None, to, at)], band())
        .expect("the face resolves");
    assert_eq!(got, None, "the cusp reads nothing");
}
