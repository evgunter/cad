//! **The rests of a pair, and how far along each every point is within
//! the band of the other face** ([`crate::clearance::RestsOf`]), on the
//! neck prism ([`super::neck`]) in band and clear, and on the slotted
//! pyramid's walls, which share their apex alone. Compiled once per
//! scalar, under a module that names its `Scalar`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};

use super::{SCALAR, Scalar as T};
use crate::clearance::head_level;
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
        .find(|r| r.edge == e)
        .map(|r| (r.span, r.heads))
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
    let level = head_level(band());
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
            let mut k: Vec<EdgeKey> = reads.iter().map(|r| r.edge).collect();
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
            (0.9 * level..=1.05 * level).contains(&len),
            "{what} at {SCALAR}: a head {len:e} from A, the head's level {level:e}"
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
    let level = head_level(band());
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
        for r in &reads {
            let (e, span, ends) = (&r.edge, &r.span, &r.heads);
            let (start, end) = crate::query::edge_ends(body, *e);
            let (read, len) = match (start == apex, ends) {
                (true, [Some(r), None]) => (r, r.reached - span.0),
                (false, [None, Some(r)]) => (r, span.1 - r.reached),
                _ => panic!("s = {s}: {e:?} is read from the apex alone: {ends:?}"),
            };
            let far = at(body, if start == apex { end } else { start });
            let dir: Vec3<f64> = (far - o) * (1.0 / (far - o).norm());
            let plane = level / normal.dot(dir).abs();
            let along = pb - o;
            let along = along * (1.0 / along.norm());
            let to_edge = level / dir.cross(along).norm();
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

/// **Whether the head and the rest hand over, and what they cost**
/// (measurement, `docs/DESIGN.md` `[topology.tiers]`'s proposed two
/// levels): every rest of every pair that shares a vertex, on the cube,
/// the slotted pyramid, the neck prism in band and clear, and the
/// control tongue, beside the verdict door's time over the body. Ignored:
/// it asserts nothing.
#[test]
#[ignore = "a measurement: prints each body's rests"]
fn the_head_and_the_rest_hand_over() {
    let k = band().escalate();
    let level = head_level(band());
    let mut cube = crate::test_support_fixtures::geometric_cube::<T>(tol()).body;
    crate::test_support_fixtures::describe_as_intersections(&mut cube, tol());
    let pyramid = |s: f64| -> Body<T> {
        let f = crate::test_support_meeting::posed_pyramid_at::<T>(
            &base(s),
            [0.0, 0.0, 1.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        );
        (*f).clone()
    };
    let bodies: Vec<(String, Body<T>)> = vec![
        ("cube".into(), cube),
        ("pyramid s=1e-3".into(), pyramid(1e-3)),
        ("pyramid s=1e-6".into(), pyramid(1e-6)),
        ("neck 0.5 band".into(), neck::<T>(0.5 * k).body),
        ("neck 100 band".into(), neck::<T>(100.0 * k).body),
    ];
    let tongue = if SCALAR == "f64" {
        let t = crate::tongue_rows::at_f64::rows::the_tongue(
            5.0 * crate::tongue_rows::at_f64::rows::band(),
            1e-2,
            0.2,
            1.5,
        );
        // The tongue is built at f64 alone here.
        Some(t.body)
    } else {
        None
    };
    for (name, body) in bodies {
        report(&name, &body, level);
    }
    if let Some(t) = tongue {
        report_f64("control tongue", &t, level);
    }
}

fn report(name: &str, body: &Body<T>, level: f64) {
    let start = std::time::Instant::now();
    let lines = crate::clearance::rest_census(body, band());
    let census = start.elapsed().as_secs_f64();
    print_lines(name, &lines, level, census, door_secs(body));
}

fn report_f64(name: &str, body: &Body<f64>, level: f64) {
    let start = std::time::Instant::now();
    let lines = crate::clearance::rest_census(body, band());
    let census = start.elapsed().as_secs_f64();
    let g = crate::geometric(body, tol()).unwrap();
    let all: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let start = std::time::Instant::now();
    let tally = crate::clearance::ask_times::armed(|| {
        let _ = crate::clearance::embedded(&g, all, band(), budgets());
    });
    let door = (
        start.elapsed().as_secs_f64(),
        tally.iter().map(|t| t.2).sum(),
    );
    print_lines(name, &lines, level, census, door);
}

fn budgets() -> crate::clearance::Budgets {
    crate::clearance::Budgets {
        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 1 << 16,
    }
}

/// The verdict door over the whole body: its seconds, and those of its
/// asks' readings.
fn door_secs(body: &Body<T>) -> (f64, f64) {
    let Ok(g) = crate::geometric(body, tol()) else {
        return (f64::NAN, f64::NAN);
    };
    let all: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let start = std::time::Instant::now();
    let tally = crate::clearance::ask_times::armed(|| {
        let _ = crate::clearance::embedded(&g, all, band(), budgets());
    });
    (
        start.elapsed().as_secs_f64(),
        tally.iter().map(|t| t.2).sum(),
    )
}

fn print_lines(
    name: &str,
    lines: &[crate::clearance::RestLine],
    level: f64,
    census: f64,
    door: (f64, f64),
) {
    let mut outcomes = std::collections::BTreeMap::<String, usize>::new();
    let (mut lo, mut hi) = (f64::INFINITY, 0.0_f64);
    let (mut heads, mut rests) = (0.0, 0.0);
    for l in lines {
        let kind = l.rest.split(' ').next().unwrap_or("").to_owned();
        *outcomes.entry(kind).or_default() += 1;
        for h in l.head.iter().flatten() {
            lo = lo.min(*h / level);
            hi = hi.max(*h / level);
        }
        heads += l.secs.0;
        rests += l.secs.1;
        if l.rest != "Clear"
            || l.secs.1 > 0.1
            || (name.starts_with("pyramid") && l.ends[0][2] == 0.0 && l.ends[0][0] == -1.0)
        {
            println!(
                "  {name} at {SCALAR}: {:?} {:?} {:?} {:?} head {:?} rest {} secs {:?}",
                l.faces, l.kinds, l.edge, l.ends, l.head, l.rest, l.secs
            );
        }
    }
    println!(
        "REST {name} at {SCALAR}: {} rests {outcomes:?}; heads {lo:.3}..{hi:.3} of the level; \
         heads {heads:.3} s, rests {rests:.3} s, census {census:.3} s; the door {:.3} s, its part asks {:.3} s",
        lines.len(),
        door.0,
        door.1
    );
}

/// **The hand-over** (measurement): each body's rests read at the head
/// level the rest ask reads at ([`crate::clearance::head_level`]), with
/// placement at the trim's certified error. Per body: the readings,
/// the heads' and the rests' seconds, the rests' seconds again from a
/// head at two bands, where the rests' cuts went, and the head's chord
/// on the edges whose true leave is known in closed form. Ignored: it
/// asserts nothing.
#[test]
#[ignore = "a measurement: prints each body's rests under placement at certified error"]
fn the_hand_over_under_placement_at_certified_error() {
    use crate::clearance::{RestLine, rest_census};
    let k = band().escalate();
    let level = crate::clearance::head_level(band());
    let mut cube = crate::test_support_fixtures::geometric_cube::<T>(tol()).body;
    crate::test_support_fixtures::describe_as_intersections(&mut cube, tol());
    let pyramid = |s: f64| -> Body<T> {
        (*crate::test_support_meeting::posed_pyramid_at::<T>(
            &base(s),
            [0.0, 0.0, 1.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        ))
        .clone()
    };
    let bodies: Vec<(&str, Body<T>)> = vec![
        ("cube", cube),
        ("pyramid s=1e-3", pyramid(1e-3)),
        ("pyramid s=1e-6", pyramid(1e-6)),
        ("neck 100 band", neck::<T>(100.0 * k).body),
        ("neck 0.5 band", neck::<T>(0.5 * k).body),
    ];
    let summary = |name: &str, how: &str, lines: &[RestLine]| {
        let mut outcomes = std::collections::BTreeMap::<String, usize>::new();
        let mut two = std::collections::BTreeMap::<String, usize>::new();
        let (mut heads, mut rests, mut rests2) = (0.0, 0.0, 0.0);
        let mut cuts = [0u64; 4];
        for l in lines {
            *outcomes
                .entry(l.rest.split(' ').next().unwrap_or("").to_owned())
                .or_default() += 1;
            if let Some((r2, s2)) = &l.two_bands {
                *two.entry(r2.split(' ').next().unwrap_or("").to_owned())
                    .or_default() += 1;
                rests2 += s2;
            }
            heads += l.secs.0;
            rests += l.secs.1;
            for (sum, c) in cuts.iter_mut().zip(l.cuts) {
                *sum += c;
            }
            if l.rest != "Clear" {
                println!(
                    "    {name} {how} at {SCALAR}: {:?} {:?} {:?} head {:?} rest {} rate {:?}",
                    l.kinds, l.ends, l.edge, l.head, l.rest, l.rate
                );
            }
            let (a, b) = (l.ends[0], l.ends[1]);
            // The neck's B→C edges against the cylinder: their distance
            // to it is s·sin 45°.
            let neck_bc = name.starts_with("neck 100")
                && l.kinds.1.starts_with("Cylinder")
                && (a[0] + 1.0).abs() < 1e-12
                && (b[0] + 2.0).abs() < 1e-9;
            // The pyramid's lateral edge from (−1, −1, 0) against the base:
            // its height is s/√3.
            let base_corner = name.starts_with("pyramid")
                && a == [-1.0, -1.0, 0.0]
                && b[2] > 0.9
                && l.kinds.1.starts_with("Plane")
                && l.head[0].is_some()
                && l.secs.0 > 0.0;
            if neck_bc || base_corner {
                let truth = if neck_bc {
                    level / core::f64::consts::FRAC_1_SQRT_2
                } else {
                    level * 3f64.sqrt()
                };
                if let Some(h) = l.head[0] {
                    println!(
                        "    {name} {how} at {SCALAR}: head {h:e}, true leave {truth:e}, ratio {:.4}",
                        h / truth
                    );
                }
            }
        }
        println!(
            "TABLE {name} {how} at {SCALAR}: {} rests {outcomes:?}; heads {heads:.3} s; rests {rests:.3} s; \
             from two bands {two:?} {rests2:.3} s; cuts [inside far, near, fringe far, near] {cuts:?}",
            lines.len()
        );
    };
    for (name, body) in &bodies {
        summary(name, "wired", &rest_census(body, band()));
    }
    if SCALAR == "f64" {
        let t = crate::tongue_rows::at_f64::rows::the_tongue(
            5.0 * crate::tongue_rows::at_f64::rows::band(),
            1e-2,
            0.2,
            1.5,
        );
        summary("control tongue", "wired", &rest_census(&t.body, band()));
    }
}

// ---- REVIEW PROBE (embed/rest-of-an-edge-review-fac2b0) ----

/// Exact distance from `p` to a planar polygon `poly` (in loop order).
fn review_dist_to_polygon(p: [f64; 3], poly: &[[f64; 3]]) -> f64 {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    };
    // Newell normal.
    let mut n = [0.0; 3];
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let nn = dot(n, n).sqrt();
    let n = [n[0] / nn, n[1] / nn, n[2] / nn];
    let h = dot(sub(p, poly[0]), n);
    let q = [p[0] - h * n[0], p[1] - h * n[1], p[2] - h * n[2]];
    // In-plane frame.
    let e1 = sub(poly[1], poly[0]);
    let l1 = dot(e1, e1).sqrt();
    let e1 = [e1[0] / l1, e1[1] / l1, e1[2] / l1];
    let e2 = cross(n, e1);
    let uv = |x: [f64; 3]| {
        let d = sub(x, poly[0]);
        (dot(d, e1), dot(d, e2))
    };
    let (qu, qv) = uv(q);
    let mut inside = false;
    for i in 0..poly.len() {
        let (a, b) = (uv(poly[i]), uv(poly[(i + 1) % poly.len()]));
        if (a.1 > qv) != (b.1 > qv) && qu < a.0 + (qv - a.1) * (b.0 - a.0) / (b.1 - a.1) {
            inside = !inside;
        }
    }
    if inside {
        return h.abs();
    }
    let mut best = f64::INFINITY;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let ab = sub(b, a);
        let t = (dot(sub(p, a), ab) / dot(ab, ab)).clamp(0.0, 1.0);
        let c = [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]];
        best = best.min(dot(sub(p, c), sub(p, c)).sqrt());
    }
    best
}

/// REVIEW PROBE: every head of every rest on the cube and the slotted
/// pyramid, sampled along its chord, against the exact distance to the
/// other (planar) face. Red if any sampled head point is farther than
/// `head_level` from the face (no slack).
#[test]
fn review_every_head_point_is_within_the_head_level_by_exact_distance() {
    use geom_core::spline::SpanLocate as _;
    let level = head_level(band());
    let mut cube = crate::test_support_fixtures::geometric_cube::<T>(tol()).body;
    crate::test_support_fixtures::describe_as_intersections(&mut cube, tol());
    let pyr = |s: f64| -> Body<T> {
        (*crate::test_support_meeting::posed_pyramid_at::<T>(
            &base(s),
            [0.0, 0.0, 1.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        ))
        .clone()
    };
    let mut bodies: Vec<(String, Body<T>, Option<f64>)> = vec![("cube".into(), cube, None)];
    for s in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6] {
        bodies.push((format!("pyramid s={s}"), pyr(s), Some(s)));
    }
    let mut worst = 0.0_f64;
    let mut over = f64::NEG_INFINITY;
    let mut heads = 0usize;
    for (name, body, s) in &bodies {
        let point = |v: VertexKey| -> [f64; 3] {
            let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let m = |x: T| {
                let (a, b) = x.structure_bracket().unwrap();
                geom::mid_param(a, b)
            };
            [m(p.x), m(p.y), m(p.z)]
        };
        let polygon = |f: crate::FaceKey| -> Vec<[f64; 3]> {
            let vs: Vec<[f64; 3]> = body
                .vertices()
                .map(|(v, _)| v)
                .filter(|&v| body.faces_of_vertex(v).unwrap().contains(&f))
                .map(point)
                .collect();
            if vs.len() == 8 {
                let b = base(s.unwrap());
                return b.to_vec();
            }
            // Convex: sort by angle about the centroid in the face's plane.
            let c = vs.iter().fold([0.0; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]);
            let c = [c[0] / vs.len() as f64, c[1] / vs.len() as f64, c[2] / vs.len() as f64];
            let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
            let (a, b) = (sub(vs[0], c), sub(vs[1], c));
            let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let e1 = a;
            let e2 = [n[1] * e1[2] - n[2] * e1[1], n[2] * e1[0] - n[0] * e1[2], n[0] * e1[1] - n[1] * e1[0]];
            let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
            let mut vs = vs;
            vs.sort_by(|p, q| {
                let ang = |x: [f64; 3]| dot(sub(x, c), e2).atan2(dot(sub(x, c), e1));
                ang(*p).total_cmp(&ang(*q))
            });
            vs
        };
        let lines = crate::clearance::rest_census(body, band());
        let mut body_worst = 0.0_f64;
        for l in &lines {
            let poly = polygon(l.faces.1);
            for (i, h) in l.head.iter().enumerate() {
                let Some(len) = *h else { continue };
                heads += 1;
                let (a, b) = (l.ends[i], l.ends[1 - i]);
                let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let dn = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let n = 4000;
                for j in 0..=n {
                    let tau = len * j as f64 / n as f64;
                    let p = [a[0] + tau * d[0] / dn, a[1] + tau * d[1] / dn, a[2] + tau * d[2] / dn];
                    let dist = review_dist_to_polygon(p, &poly);
                    body_worst = body_worst.max(dist / level);
                    over = over.max(dist - level);
                    assert!(
                        dist <= level + 1e-13, // absolute: the probe rebuilds points from rounded ends
                        "{name} at {SCALAR}: head point {p:?} of {:?} is {dist:e} from face {:?}, past the level {level:e} ({})",
                        l.edge,
                        l.faces.1,
                        dist / level
                    );
                }
            }
        }
        println!("REVIEW {name} at {SCALAR}: {} rests, worst head point {body_worst:.6} of the level", lines.len());
        worst = worst.max(body_worst);
    }
    println!("REVIEW all at {SCALAR}: {heads} heads, worst {worst:.9} of the level, worst excess {over:e} m");
    assert!(heads > 0, "heads were read");
}
