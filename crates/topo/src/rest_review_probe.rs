//! Reviewer probes of PR 9669 (the rest of an edge), R1. Not for merge.
//!
//! An oracle independent of the reading: on bodies whose faces are all
//! plane polygons, the true distance from a point to a face as trimmed
//! is closed form at f64 (the foot on the plane where it falls in the
//! polygon, else the nearest boundary segment). Every head the census
//! reports is sampled against it, and every rest.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::cast_precision_loss,
    clippy::similar_names,
    clippy::type_complexity
)]

use geom_core::{Band, Point3, Tol};

use crate::clearance::{RestLine, head_level, rest_census};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use crate::{Body, FaceKey};

type V = [f64; 3];

fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}

fn polygon(body: &Body<f64>, f: FaceKey) -> Vec<V> {
    let cycles = crate::test_support_meeting::cycles_of(body, f);
    assert_eq!(cycles.len(), 1, "one loop");
    cycles[0]
        .iter()
        .map(|&he| {
            let p = body.half_edge_start_point(he).unwrap();
            [p.x, p.y, p.z]
        })
        .collect()
}

fn seg_dist(p: V, a: V, b: V) -> f64 {
    let d = sub(b, a);
    let dd = dot(d, d);
    let f = if dd > 0.0 {
        (dot(sub(p, a), d) / dd).clamp(0.0, 1.0)
    } else {
        0.0
    };
    norm(sub(p, add(a, mul(d, f))))
}

/// The true distance from `p` to the plane polygon `poly`.
fn poly_dist(p: V, poly: &[V]) -> f64 {
    let n = poly.len();
    let mut nrm = [0.0; 3];
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        nrm[0] += (a[1] - b[1]) * (a[2] + b[2]);
        nrm[1] += (a[2] - b[2]) * (a[0] + b[0]);
        nrm[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let nrm = mul(nrm, 1.0 / norm(nrm));
    let h = dot(sub(p, poly[0]), nrm);
    let q = sub(p, mul(nrm, h));
    let drop = (0..3)
        .max_by(|&i, &j| nrm[i].abs().partial_cmp(&nrm[j].abs()).unwrap())
        .unwrap();
    let (i, j) = ((drop + 1) % 3, (drop + 2) % 3);
    let mut inside = false;
    for k in 0..n {
        let (a, b) = (poly[k], poly[(k + 1) % n]);
        if (a[j] > q[j]) != (b[j] > q[j]) {
            let x = a[i] + (q[j] - a[j]) / (b[j] - a[j]) * (b[i] - a[i]);
            if q[i] < x {
                inside = !inside;
            }
        }
    }
    let edge = (0..n)
        .map(|k| seg_dist(p, poly[k], poly[(k + 1) % n]))
        .fold(f64::INFINITY, f64::min);
    if inside { h.abs().min(edge) } else { edge }
}

#[derive(Default, Debug)]
struct Tally {
    rests: usize,
    outcomes: std::collections::BTreeMap<String, usize>,
    /// The worst head sample, as a multiple of the level.
    worst_head: f64,
    /// Heads' chords over the true leave, least and greatest.
    ratio: (f64, f64),
    /// Rests read Clear whose sampled least distance is at most the band.
    clear_in_band: usize,
    /// Rests refused (InBand, AtBand, Undecided) whose true least distance
    /// from the true leave on is more than the band: valid edges refused.
    valid_refused: usize,
    /// NoRest whose edge has a point past the level.
    norest_past: usize,
    /// NoRest count.
    norest: usize,
    both_ends: usize,
}

/// Samples of `[0, 1]`, dense at both ends.
fn samples(n: usize) -> Vec<f64> {
    let mut s: Vec<f64> = (0..=n).map(|k| k as f64 / n as f64).collect();
    for k in 1..60 {
        let t = 0.5f64.powi(k);
        s.push(t);
        s.push(1.0 - t);
    }
    s
}

fn check(name: &str, body: &Body<f64>) -> Tally {
    let (k, level) = (band().escalate(), head_level(band()));
    let lines: Vec<RestLine> = rest_census(body, band());
    let mut t = Tally {
        ratio: (f64::INFINITY, 0.0),
        ..Tally::default()
    };
    for l in &lines {
        t.rests += 1;
        *t.outcomes
            .entry(l.rest.split(' ').next().unwrap().to_owned())
            .or_default() += 1;
        let poly = polygon(body, l.faces.1);
        let (a, b) = (l.ends[0], l.ends[1]);
        let len = norm(sub(b, a));
        let at = |s: f64| add(a, mul(sub(b, a), s / len));
        let d = |s: f64| poly_dist(at(s), &poly);
        if l.head[0].is_some() && l.head[1].is_some() {
            t.both_ends += 1;
        }
        // Each head, sampled; and the true leave from that end.
        let mut cut = [0.0, len];
        for (end, head) in l.head.iter().enumerate() {
            let Some(c) = *head else { continue };
            let from = |s: f64| if end == 0 { s } else { len - s };
            cut[end] = from(c);
            for f in samples(400) {
                let r = d(from(c * f)) / level;
                if r > t.worst_head {
                    t.worst_head = r;
                }
                if r > 1.0 + 1e-6 {
                    println!(
                        "  UNSOUND HEAD {name}: {:?} end {end} chord {c:e} at {:e}: {:e} of the level",
                        l.edge,
                        c * f,
                        r
                    );
                }
            }
            // The true leave: the first sample past the level, on a
            // geometric ladder from the end.
            let mut leave = len;
            let mut s = 1e-12 * len;
            while s < len {
                if d(from(s)) > level {
                    leave = s;
                    break;
                }
                s *= 1.0005;
            }
            let r = c / leave;
            t.ratio = (t.ratio.0.min(r), t.ratio.1.max(r));
            if r < 0.9 {
                println!(
                    "  SHORT HEAD {name}: {:?} {:?}->{:?} end {end}: chord {c:e}, true leave {leave:e}, ratio {r:.4}, stop rest {}",
                    l.edge, a, b, l.rest
                );
            }
        }
        // The rest.
        let (c0, c1) = (cut[0], cut[1]);
        let least = if c0 < c1 {
            samples(2000)
                .into_iter()
                .map(|f| d(c0 + (c1 - c0) * f))
                .fold(f64::INFINITY, f64::min)
        } else {
            f64::NAN
        };
        if l.rest == "Clear" && least <= k {
            t.clear_in_band += 1;
            println!(
                "  UNSOUND REST {name}: {:?} Clear, sampled least {:e} of the band",
                l.edge,
                least / k
            );
        }
        if l.rest == "NoRest" {
            t.norest += 1;
            let most = samples(2000)
                .into_iter()
                .map(|f| d(len * f))
                .fold(0.0, f64::max);
            if most > level * (1.0 + 1e-6) {
                t.norest_past += 1;
                println!(
                    "  UNSOUND NOREST {name}: {:?} greatest {:e} of the level",
                    l.edge,
                    most / level
                );
            }
        }
        if l.rest != "Clear" && l.rest != "NoRest" {
            // Is the edge valid by DESIGN's meaning: past the true leaves,
            // more than the band everywhere?
            let leave = |end: usize| {
                if l.head[end].is_none() {
                    return if end == 0 { 0.0 } else { len };
                }
                let from = |s: f64| if end == 0 { s } else { len - s };
                let mut s = 1e-12 * len;
                while s < len {
                    if d(from(s)) > level {
                        return from(s);
                    }
                    s *= 1.0005;
                }
                from(len)
            };
            let (t0, t1) = (leave(0), leave(1));
            let true_least = samples(2000)
                .into_iter()
                .map(|f| d(t0 + (t1 - t0) * f))
                .fold(f64::INFINITY, f64::min);
            if t0 < t1 && true_least > k {
                t.valid_refused += 1;
                println!(
                    "  VALID REFUSED {name}: {:?} {:?}->{:?} vs {:?}: {} ; heads {:?}; least past the true leaves {:.4} band; sampled least of the reading's rest {:.4} band",
                    l.edge,
                    a,
                    b,
                    l.faces.1,
                    l.rest,
                    l.head,
                    true_least / k,
                    least / k
                );
            }
        }
    }
    println!(
        "ORACLE {name}: {} rests {:?}; worst head sample {:.6} of the level; chord/leave {:.4}..{:.4}; \
         clear-in-band {}; valid-refused {}; norest {} (past level {}); both-ended {}",
        t.rests,
        t.outcomes,
        t.worst_head,
        t.ratio.0,
        t.ratio.1,
        t.clear_in_band,
        t.valid_refused,
        t.norest,
        t.norest_past,
        t.both_ends
    );
    t
}

fn prism(profile: &[(f64, f64)], h: f64) -> Body<f64> {
    let mut body = Body::<f64>::new();
    let _ = prism_ops(
        &mut body,
        profile,
        (0.0, h),
        |x, y, z| Point3::new(x, y, z),
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut body, tol());
    body
}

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

fn bodies(which: &str) -> Vec<(String, Body<f64>)> {
    let k = band().escalate();
    let mut out: Vec<(String, Body<f64>)> = Vec::new();
    if which.contains("cube") {
        let mut cube = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
        describe_as_intersections(&mut cube, tol());
        out.push(("cube".into(), cube));
    }
    if which.contains("pyramid") {
        for s in [1e-3, 1e-4, 1e-5, 1e-6] {
            let f = crate::test_support_meeting::posed_pyramid_at::<f64>(
                &base(s),
                [0.0, 0.0, 1.0],
                &crate::test_support_meeting::Pose::rest(),
                tol(),
            );
            out.push((format!("pyramid s={s:e}"), (*f).clone()));
        }
    }
    if which.contains("tongue") {
        let t = crate::tongue_rows::at_f64::rows::the_tongue(
            5.0 * crate::tongue_rows::at_f64::rows::band(),
            1e-2,
            0.2,
            1.5,
        );
        out.push(("tongue".into(), t.body));
    }
    if which.contains("thin") {
        let mut add = |name: String, profile: Vec<(f64, f64)>| {
            match std::panic::catch_unwind(|| prism(&profile, 1.0)) {
                Ok(body) => out.push((name, body)),
                Err(_) => println!("UNBUILT {name}"),
            }
        };
        // A thin triangle's prism: its long side faces lie within the band
        // of each other over half their length; its caps' short edges
        // stay within the band of the long wall.
        for m in [0.5, 1.05, 1.5, 3.0, 30.0] {
            add(
                format!("thin triangle h={m} band"),
                vec![(0.0, 0.0), (1.0, 0.0), (0.5, m * k)],
            );
        }
        // A needle corner.
        for ang in [1e-3, 1e-5, 1e-7] {
            add(
                format!("needle {ang:e} rad"),
                vec![(0.0, 0.0), (1.0, 0.0), (1.0, ang)],
            );
        }
        // An L whose inner corner is a band-scale step.
        for m in [1.05, 3.0, 30.0] {
            add(
                format!("step {m} band"),
                vec![
                    (0.0, 0.0),
                    (2.0, 0.0),
                    (2.0, 1.0),
                    (1.0, 1.0),
                    (1.0, 1.0 + m * k),
                    (0.0, 1.0 + m * k),
                ],
            );
        }
        // A thin quadrilateral: two long walls a few bands apart over
        // their whole length, joined by short walls at both ends, so a
        // cap's short edge has both ends on a long wall's... and each
        // long wall's cap edge runs the other's length within m bands.
        for m in [0.5, 1.05, 3.0] {
            add(
                format!("thin kite h={m} band"),
                vec![(0.0, 0.0), (0.5, -m * k), (1.0, 0.0), (0.5, m * k)],
            );
        }
        // A sliver trapezoid, obtuse at both ends of its long base.
        for m in [3.0, 30.0] {
            add(
                format!("trapezoid h={m} band"),
                vec![(0.0, 0.0), (1.0, 0.0), (1.2, m * k), (-0.2, m * k)],
            );
        }
    }
    out
}

/// Every head and rest of the planar bodies against the closed-form
/// distance. REVIEW_BODIES picks (default all).
#[test]
#[ignore = "reviewer probe"]
fn heads_and_rests_against_the_closed_form_distance() {
    let which =
        std::env::var("REVIEW_BODIES").unwrap_or_else(|_| "cube pyramid tongue thin".to_owned());
    let mut bad = 0;
    for (name, body) in bodies(&which) {
        let start = std::time::Instant::now();
        let t = check(&name, &body);
        println!("  ({name}: {:.2} s)", start.elapsed().as_secs_f64());
        bad += t.clear_in_band + t.norest_past + usize::from(t.worst_head > 1.0 + 1e-6);
    }
    assert_eq!(bad, 0, "unsound readings");
}

/// The neck's rests at pinches from inside the band to past it: the rest
/// of X's edge from A against Z, by reading.
#[test]
#[ignore = "reviewer probe"]
fn the_necks_rest_by_pinch() {
    use crate::clearance::RestsOf as _;
    use crate::rest_rows::neck::{Built, neck};
    let k = band().escalate();
    for m in [0.5, 0.9, 0.99, 1.0, 1.01, 1.05, 1.09, 1.11, 1.2, 1.5, 2.0, 100.0] {
        let Built { body, faces, .. } = neck::<f64>(m * k);
        let start = std::time::Instant::now();
        let [x, z] = body.rests_of([faces["X"], faces["Z"]], band()).unwrap();
        let says: Vec<String> = x
            .iter()
            .chain(&z)
            .map(|r| format!("{:?}", r.rest))
            .collect();
        println!(
            "NECK d={m} band: {:.2} s: {says:?}",
            start.elapsed().as_secs_f64()
        );
    }
}

mod listed {
    use std::collections::BTreeMap;

    use geom::Curve3;
    use geom_core::{Point3, Vec3};

    use crate::entity::{EdgeKey, VertexKey};
    use crate::injective::near_run::{Keyed, Part};

    fn edge(n: u64) -> EdgeKey {
        EdgeKey::from(slotmap::KeyData::from_ffi(n | (1 << 32)))
    }
    fn vertex(n: u64) -> VertexKey {
        VertexKey::from(slotmap::KeyData::from_ffi(n | (1 << 32)))
    }
    fn at(k: u64) -> Point3<f64> {
        let t = core::f64::consts::FRAC_PI_2 * k as f64;
        Point3::new(t.cos(), t.sin(), 0.0)
    }
    fn arc(from: u64, to: u64, a: u64, b: u64, seam: bool) -> Part<f64> {
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let h = core::f64::consts::FRAC_PI_2;
        Part {
            ends: [vertex(a), vertex(b)],
            arc: Some((circle, (h * from as f64, h * to as f64))),
            seam,
        }
    }
    fn keyed(edges: Vec<(u64, Part<f64>)>, vertices: &[(u64, u64)]) -> Keyed<f64> {
        Keyed {
            edges: edges.into_iter().map(|(k, p)| (edge(k), p)).collect(),
            vertices: vertices.iter().map(|&(v, k)| (vertex(v), at(k))).collect(),
        }
    }
    fn rests(mine: &Keyed<f64>, other: &Keyed<f64>) -> Vec<(EdgeKey, [bool; 2])> {
        mine.rests_beside(other)
            .iter()
            .map(|r| (r.key, r.on))
            .collect()
    }

    /// Cases the author's row does not build: an edge with both ends on
    /// what is shared (the two vertices of one of its own edges held by
    /// the other face without the edge; and two edges between the same
    /// two vertices, one shared); a closed edge on a shared vertex; a
    /// seam at a shared vertex; an edge reversed against its curve.
    #[test]
    fn rests_beside_on_cases_the_authors_row_does_not_build() {
        // The cap: quarters 1 (v1->v2), 2 (v2->v3), 3 (v3->v4), 4 (v4->v1).
        let cap = || {
            keyed(
                vec![
                    (1, arc(0, 1, 1, 2, false)),
                    (2, arc(1, 2, 2, 3, false)),
                    (3, arc(2, 3, 3, 4, false)),
                    (4, arc(3, 4, 4, 1, false)),
                ],
                &[(1, 0), (2, 1), (3, 2), (4, 3)],
            )
        };
        // (a) the other face holds v1 and v2 and not edge 1.
        let two = keyed(vec![], &[(1, 0), (2, 1)]);
        assert_eq!(
            rests(&cap(), &two),
            vec![
                (edge(1), [true, true]),
                (edge(2), [true, false]),
                (edge(4), [false, true]),
            ],
            "both ends of an unshared edge on what is shared"
        );
        // (b) a lens: the other face shares edge 1 and holds no more; the
        // cap has a second edge 9 between v1 and v2.
        let mut lens = cap();
        lens.edges.insert(edge(9), arc(0, 1, 1, 2, false));
        let other = keyed(vec![(1, arc(0, 1, 1, 2, false))], &[(1, 0), (2, 1)]);
        assert_eq!(
            rests(&lens, &other),
            vec![
                (edge(2), [true, false]),
                (edge(4), [false, true]),
                (edge(9), [true, true]),
            ],
            "a second edge between a shared edge's ends"
        );
        // (c) a closed edge whose one vertex is shared.
        let ring = keyed(vec![(7, arc(0, 4, 1, 1, false))], &[(1, 0)]);
        let corner = keyed(vec![], &[(1, 0)]);
        assert_eq!(
            rests(&ring, &corner),
            vec![(edge(7), [true, true])],
            "a closed edge"
        );
        // (d) a seam ending at a shared vertex.
        let seamed = keyed(
            vec![(5, arc(0, 1, 1, 2, true)), (6, arc(1, 2, 2, 3, false))],
            &[(1, 0), (2, 1), (3, 2)],
        );
        println!("SEAM rests: {:?}", rests(&seamed, &corner));
        // (e) an edge whose ends are stored against its curve's sense is
        // not something Keyed can say: ends[0] is taken as the span's
        // start. Printed, for the record.
        let reversed = keyed(vec![(8, arc(0, 1, 2, 1, false))], &[(1, 0), (2, 1)]);
        println!("REVERSED rests: {:?}", rests(&reversed, &corner));
    }
}
