//! **The rests of a pair, and how far along each every point is within
//! the band of the other face** ([`crate::clearance::RestsOf`]), on the
//! neck prism ([`super::neck`]) in band and clear, and on the slotted
//! pyramid's walls, which share their apex alone. Compiled once per
//! scalar, under a module that names its `Scalar`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};

use super::{SCALAR, Scalar as T};
use crate::clearance::{RestReads, RestsOf as _, Within};
use crate::rest_rows::neck::{Built, neck};
use crate::{Body, EdgeKey, VertexKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The edge between two vertices.
fn edge_between(body: &Body<T>, a: VertexKey, b: VertexKey) -> EdgeKey {
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(body, e);
            (s, t) == (a, b) || (s, t) == (b, a)
        })
        .expect("an edge between the two")
}

/// A point of the body at `v`, at `f64`.
fn at(body: &Body<T>, v: VertexKey) -> Point3<f64> {
    use geom_core::spline::SpanLocate as _;
    let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    p.map(|x| {
        let (a, b) = x.structure_bracket().unwrap();
        geom::mid_param(a, b)
    })
}

/// The read of edge `e` among `reads`: its span and, per end, what was
/// reached.
fn read_of(reads: &RestReads, e: EdgeKey) -> ((f64, f64), [Option<Within>; 2]) {
    reads
        .iter()
        .find(|(k, ..)| *k == e)
        .map(|&(_, span, ends)| (span, ends))
        .unwrap_or_else(|| panic!("{e:?} is a rest: {reads:?}"))
}

/// **The neck's rests are the edges at its shared arc's ends, and each is
/// read within the band only beside the end it leaves from.** In band
/// and clear (the pinch is past where the edge first leaves, so it moves
/// nothing here):
/// - `X` against `Z`: its edges from `A` to `P` and from `B` to `C`, each
///   on what they share at its one end; `Z` against `X`: its walls'
///   vertical edges at `A` and `B`, each at its top.
/// - `X`'s edge from `A` leaves `Z` at a right angle, its distance to `Z`
///   the distance to `A`: it is read within the band from `A` out to the
///   band and no further, and stopped at the cutter's floor there.
///
/// Red if a shared edge or an edge that meets nothing is read as a rest,
/// if an end is placed wrong, if the reading claims a point past the
/// band (soundness), or stops well short of it.
#[test]
fn the_necks_rests_are_read_within_the_band_only_beside_the_end_they_leave() {
    let k = band().escalate();
    for (what, d) in [("in band", 0.5 * k), ("clear", 100.0 * k)] {
        let Built {
            body,
            faces,
            vertices: v,
        } = neck::<T>(d);
        let [x, z] = body
            .rests_of([faces["X"], faces["Z"]], band())
            .unwrap_or_else(|e| panic!("{what} at {SCALAR}: {e:?}"));
        let keys = |reads: &RestReads| {
            let mut k: Vec<EdgeKey> = reads.iter().map(|(e, ..)| *e).collect();
            k.sort();
            k
        };
        let want = |pairs: [(&str, &str); 2]| {
            let mut k = pairs.map(|(a, b)| edge_between(&body, v[a], v[b])).to_vec();
            k.sort();
            k
        };
        assert_eq!(
            keys(&x),
            want([("At", "Pt"), ("Bt", "Ct")]),
            "{what}: X's rests"
        );
        assert_eq!(
            keys(&z),
            want([("At", "Ab"), ("Bt", "Bb")]),
            "{what}: Z's rests"
        );
        let e = edge_between(&body, v["At"], v["Pt"]);
        let (span, ends) = read_of(&x, e);
        let (from_a, from_p) = {
            let (s, _) = crate::query::edge_ends(&body, e);
            if s == v["At"] {
                (ends[0], ends[1])
            } else {
                (ends[1], ends[0])
            }
        };
        assert!(from_p.is_none(), "{what}: P is off what they share");
        let read = from_a.expect("read from A");
        assert!(
            read.stop.is_some(),
            "{what}: the edge is read past the band: {read:?}"
        );
        // The edge is a line of unit speed from either end.
        let start_is_a = crate::query::edge_ends(&body, e).0 == v["At"];
        let len = if start_is_a {
            read.reached - span.0
        } else {
            span.1 - read.reached
        };
        let (a, p) = (at(&body, v["At"]), at(&body, v["Pt"]));
        assert!(
            ((p - a).norm() - (span.1 - span.0)).abs() < 1e-9,
            "{what}: unit speed"
        );
        assert!(
            (0.9 * k..=1.05 * k).contains(&len),
            "{what} at {SCALAR}: read within the band {len:e} from A, the band {k:e}"
        );
    }
}

/// The slotted base of `clearance::vertex_alone_rows`.
fn base(s: f64) -> [[f64; 3]; 8] {
    [
        [-1.0, -1.0, 0.0],
        [3.0, -1.0, 0.0],
        [3.0, -s, 0.0],
        [0.5, -s, 0.0],
        [0.5, s, 0.0],
        [3.0, s, 0.0],
        [3.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
    ]
}

/// **Walls that share their apex alone and part from it shallowly are
/// read within the band of each other out to where they part, from the
/// apex.** The slotted pyramid over half-widths `s` from `1e-3` to `1e-6`
/// (apex height 1): the wall over `y = −s` against the one over `y = s`.
/// Each of the first wall's edges at the apex is a rest, read from the
/// apex. Its distance to the other wall is at least its distance to that
/// wall's plane and at most its distance to the other wall's edge from
/// the apex to `(½, s)`, both linear from the apex, so the stretch
/// within the band ends between the two lengths at which they reach the
/// band. Red past the plane's length (a point read within the band that
/// is not), or short of the edge's by more than a tenth (the reading
/// stops short of a stretch its boundary bounds).
#[test]
fn walls_parting_shallowly_from_a_shared_apex_are_read_within_the_band_to_where_they_part() {
    let k = band().escalate();
    for s in [1e-3, 1e-4, 1e-5, 1e-6] {
        let finished = crate::test_support_meeting::posed_pyramid_at::<T>(
            &base(s),
            [0.0, 0.0, 1.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        );
        let body: &Body<T> = &finished;
        let vertex = |p: [f64; 3]| {
            body.vertices()
                .map(|(v, _)| v)
                .find(|&v| (at(body, v) - Point3::new(p[0], p[1], p[2])).norm() < 1e-12)
                .unwrap()
        };
        let (apex, near_a, far_a, near_b, far_b) = (
            vertex([0.0, 0.0, 1.0]),
            vertex([0.5, -s, 0.0]),
            vertex([3.0, -s, 0.0]),
            vertex([0.5, s, 0.0]),
            vertex([3.0, s, 0.0]),
        );
        let wall = |n: VertexKey, f: VertexKey| {
            let of = |v| body.faces_of_vertex(v).unwrap();
            let (a, b, c) = (of(apex), of(n), of(f));
            *a.iter().find(|x| b.contains(x) && c.contains(x)).unwrap()
        };
        let [reads, _] = body
            .rests_of([wall(near_a, far_a), wall(near_b, far_b)], band())
            .unwrap_or_else(|e| panic!("s = {s} at {SCALAR}: {e:?}"));
        assert_eq!(
            reads.len(),
            2,
            "s = {s}: the first wall's two edges at the apex"
        );
        let (o, pb, fb) = (at(body, apex), at(body, near_b), at(body, far_b));
        let normal = (pb - o).cross(fb - o);
        let normal = normal * (1.0 / normal.norm());
        for (e, span, ends) in &reads {
            let (start, end) = crate::query::edge_ends(body, *e);
            let (read, len) = match (start == apex, ends) {
                (true, [Some(r), None]) => (r, r.reached - span.0),
                (false, [None, Some(r)]) => (r, span.1 - r.reached),
                _ => panic!("s = {s}: {e:?} is read from the apex alone: {ends:?}"),
            };
            let far = at(body, if start == apex { end } else { start });
            let dir: Vec3<f64> = (far - o) * (1.0 / (far - o).norm());
            let plane = k / normal.dot(dir).abs();
            let along = pb - o;
            let along = along * (1.0 / along.norm());
            let to_edge = k / dir.cross(along).norm();
            assert!(
                read.stop.is_some(),
                "s = {s}: the edge leaves the band: {read:?}"
            );
            assert!(
                len <= 1.05 * plane,
                "s = {s} at {SCALAR}: read within the band {len:e} from the apex, past {plane:e}"
            );
            assert!(
                len >= 0.9 * to_edge.min(plane),
                "s = {s} at {SCALAR}: read within the band {len:e}, short of {to_edge:e}"
            );
        }
    }
}
