//! Review rows (PR 11877): `Pinches::read_point` held to an oracle that uses
//! neither `arcs` nor `first_back`. Points of a small circle about the point
//! are asked whether they lie in the face, by the face's loops as a whole.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support as fx;
use crate::{AtRestBody, BooleanResult};
use geom_core::Tol;

type P2 = (f64, f64);

fn prism(profile: &[P2], x: (f64, f64)) -> AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    let at = |y: f64, z: f64, end: f64| {
        let x = if end == 0.0 { x.0 } else { x.1 };
        Point3::new(0.25 * x, 0.25 * y, 0.25 * z)
    };
    let tol = Tol::witness();
    fx::prism_ops(&mut body, profile, (0.0, 1.0), at, fx::FaceGeometry::Certified, tol);
    fx::describe_as_intersections(&mut body, tol);
    fx::finished("a prism along x", body, tol)
}

fn rect(y: P2, z: P2) -> Vec<P2> {
    vec![(y.0, z.0), (y.1, z.0), (y.1, z.1), (y.0, z.1)]
}

fn solid(prisms: &[(Vec<P2>, (f64, f64))]) -> Option<AtRestBody<f64>> {
    let mut it = prisms.iter();
    let (p, x) = it.next()?;
    let mut body = prism(p, *x);
    for (p, x) in it {
        body = match crate::union(&body, &prism(p, *x), Tol::witness()) {
            Ok(BooleanResult::Body(r)) => r.body,
            _ => return None,
        };
    }
    Some(body)
}

/// What the oracle found at one point.
#[derive(Default, Debug)]
struct Found {
    /// Faces read by their arcs.
    pinched: usize,
    /// Faces with more than one pass that were not.
    unread: usize,
    /// The widths of the arcs, in degrees, of the faces read.
    widths: Vec<i64>,
    /// Samples where what the readers hold is not what the face holds.
    wrong: Vec<String>,
}

fn angle(d: Vec3<f64>, e: [Vec3<f64>; 2]) -> f64 {
    d.dot(e[1]).atan2(d.dot(e[0])).rem_euclid(core::f64::consts::TAU)
}

/// Holds every face at `p` to the oracle: the face's arcs where it was read
/// by them, and its corners where it was not.
fn check_point(body: &Body<f64>, p: Point3<f64>, found: &mut Found, what: &str) {
    let band = Band::linear(Tol::witness()).unwrap();
    let tips = SlitTips::of(body);
    let near = |q: Point3<f64>| (q - p).dot(q - p) < 1e-18;
    let mut walked: Vec<Walked<f64>> = body
        .vertex_points()
        .filter(|&(_, q)| near(q))
        .map(|(v, _)| ((Operand::A, v), Star::walk(body, v, &tips, band)))
        .collect();
    {
        let mut read: Vec<_> = walked
            .iter_mut()
            .filter_map(|(_, star)| Some((body, star.as_mut().ok()?)))
            .collect();
        crate::star::place(&mut read, crate::star::Around::default(), band);
    }
    let mut pinches = Pinches::default();
    pinches.read_point([(body, &tips), (body, &tips)], &walked, band);
    // Each face's corners, as the walk read them.
    let mut corners: BTreeMap<FaceKey, (Vec3<f64>, Vec<(VertexKey, Vec3<f64>, Vec3<f64>)>)> =
        BTreeMap::new();
    for ((_, vertex), star) in &walked {
        let star = star.as_ref().expect("the star reads");
        let n = star.bounds.len();
        for k in (0..n).filter(|&k| star.bounds[k].real()) {
            let StarFace::Tangent(normal) = star.sectors[k].at else {
                continue;
            };
            let next = (1..=n).map(|j| (k + j) % n).find(|&j| star.bounds[j].real()).unwrap();
            corners
                .entry(star.sectors[k].face)
                .or_insert_with(|| (normal.vec(), Vec::new()))
                .1
                .push((*vertex, star.bounds[next].dir.get(), star.bounds[k].dir.get()));
        }
    }
    for (face, (normal, passes)) in corners {
        // A frame of the face's plane.
        let seed = if normal.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let e0 = normal.cross(seed).normalize();
        let e = [e0, normal.cross(e0)];
        // The face's loops, in that frame about `p`.
        let mut edges: Vec<[P2; 2]> = Vec::new();
        for (key, l) in body.loops() {
            if l.face != face {
                continue;
            }
            let vs = body.loop_vertices(key).unwrap();
            let pts: Vec<P2> = vs
                .iter()
                .map(|&v| {
                    let d = body.resolve_vertex_point(v, Proven) - p;
                    (d.dot(e[0]), d.dot(e[1]))
                })
                .collect();
            for i in 0..pts.len() {
                edges.push([pts[i], pts[(i + 1) % pts.len()]]);
            }
        }
        let holds = |t: f64| {
            let (x, y) = (1e-3 * t.cos(), 1e-3 * t.sin());
            let crossings = edges
                .iter()
                .filter(|[a, b]| {
                    (a.1 > y) != (b.1 > y) && x < a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1)
                })
                .count();
            crossings % 2 == 1
        };
        // What the readers hold: (start, width) in radians.
        let pinched = passes.iter().find_map(|&(v, _, _)| pinches.get(Operand::A, v, face));
        let spans: Vec<(f64, f64)> = match pinched {
            Some(pinched) => {
                found.pinched += 1;
                pinched
                    .arcs
                    .iter()
                    .map(|arc| {
                        let out = angle(pinched.passes[arc.out].ends[0].0, e);
                        let back = angle(pinched.passes[arc.back].ends[1].0, e);
                        let width = match arc.tie {
                            Some(Tie::FullTurn) => core::f64::consts::TAU,
                            Some(Tie::AtStart) => 0.0,
                            None => (back - out).rem_euclid(core::f64::consts::TAU),
                        };
                        found.widths.push(width.to_degrees().round() as i64);
                        (out, width)
                    })
                    .collect()
            }
            None => {
                found.unread += usize::from(passes.len() > 1);
                passes
                    .iter()
                    .map(|&(_, out, back)| {
                        let (out, back) = (angle(out, e), angle(back, e));
                        let width = (back - out).rem_euclid(core::f64::consts::TAU);
                        (out, if width < 1e-12 { core::f64::consts::TAU } else { width })
                    })
                    .collect()
            }
        };
        for i in 0..720 {
            let t = (f64::from(i) + 0.37) * 0.5_f64.to_radians();
            let read = spans
                .iter()
                .any(|&(out, width)| (t - out).rem_euclid(core::f64::consts::TAU) < width);
            if read != holds(t) {
                found.wrong.push(format!(
                    "{what}: face {face:?} ({} passes, {}) at {:.1} deg: read {read}, holds {}",
                    passes.len(),
                    if pinched.is_some() { "by arcs" } else { "by corners" },
                    t.to_degrees(),
                    holds(t)
                ));
                break;
            }
        }
    }
}

/// Every point of `body` where a vertex stands.
fn check_body(body: &Body<f64>, found: &mut Found, what: &str) {
    let mut seen: Vec<Point3<f64>> = Vec::new();
    for (_, q) in body.vertex_points() {
        if seen.iter().any(|&s| (s - q).dot(s - q) < 1e-18) {
            continue;
        }
        seen.push(q);
        check_point(body, q, found, what);
    }
}

fn documents() -> Vec<(&'static str, Vec<(Vec<P2>, (f64, f64))>)> {
    let touching = |top: f64, foot: f64| {
        vec![
            (rect((4.0, top), (3.0, 4.0)), (4.0, 5.0)),
            (vec![(foot, 2.0), (5.0, 2.0), (5.0, 3.0)], (4.0, 5.0)),
            (vec![(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (3.0, 4.0)),
        ]
    };
    let block = |y: P2, z: P2| (rect(y, z), (3.0, 4.0));
    let on = |pts: &[P2]| (pts.to_vec(), (4.0, 5.0));
    vec![
        ("least", touching(6.0, 3.0)),
        ("tall", touching(7.0, 2.0)),
        (
            "hole-on-outer",
            vec![block((1.0, 7.0), (0.0, 5.0)), on(&[(3.0, 3.0), (5.0, 3.0), (4.0, 5.0)])],
        ),
        (
            "wide-arc",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                on(&[(4.0, 3.0), (6.0, 4.0), (5.0, 5.0)]),
                on(&[(4.0, 3.0), (3.0, 5.0), (2.0, 4.0)]),
            ],
        ),
        (
            "half-turn",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                on(&[(4.0, 3.0), (6.0, 3.0), (6.0, 4.0)]),
                on(&[(4.0, 3.0), (2.0, 4.0), (2.0, 3.0)]),
            ],
        ),
        (
            "opposite",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                on(&[(4.0, 3.0), (5.0, 5.0), (3.0, 5.0)]),
                on(&[(4.0, 3.0), (3.0, 1.0), (5.0, 1.0)]),
            ],
        ),
        (
            "three",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                on(&[(4.0, 3.0), (6.0, 3.0), (6.0, 4.0)]),
                on(&[(4.0, 3.0), (3.0, 5.0), (2.0, 4.0)]),
                on(&[(4.0, 3.0), (3.0, 1.0), (5.0, 1.0)]),
            ],
        ),
        (
            "three-b",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                on(&[(4.0, 3.0), (5.0, 1.0), (6.0, 2.0)]),
                on(&[(4.0, 3.0), (5.0, 5.0), (3.0, 5.0)]),
                on(&[(4.0, 3.0), (2.0, 2.0), (3.0, 1.0)]),
            ],
        ),
        (
            "four",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                on(&[(4.0, 3.0), (6.0, 3.0), (6.0, 4.0)]),
                on(&[(4.0, 3.0), (4.0, 5.0), (3.0, 5.0)]),
                on(&[(4.0, 3.0), (2.0, 3.0), (2.0, 2.0)]),
                on(&[(4.0, 3.0), (4.0, 1.0), (5.0, 1.0)]),
            ],
        ),
        // a slit: two boxes on the wall that share a wall of their own up to the point
        (
            "notch-tip",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                on(&rect((2.0, 4.0), (3.0, 5.0))),
                on(&rect((4.0, 6.0), (1.0, 3.0))),
            ],
        ),
    ]
}

/// **A face's arcs at a point are what the face holds there**, and a face that
/// is not read by its arcs holds what its corners span. Red where either says
/// more or less than the face's loops do.
#[test]
fn review_the_arcs_are_what_the_face_holds() {
    let mut found = Found::default();
    let mut built = Vec::new();
    for (name, prisms) in documents() {
        let Some(body) = solid(&prisms) else {
            println!("{name}: does not build");
            continue;
        };
        let before = (found.pinched, found.unread);
        check_body(&body, &mut found, name);
        println!(
            "{name}: {} faces by arcs, {} with several passes by corners",
            found.pinched - before.0,
            found.unread - before.1
        );
        built.push((name, body));
    }
    // The results of operations on them too: a second solid at the point.
    let seconds = [
        (rect((4.0, 5.0), (3.0, 4.0)), (2.0, 4.0)),
        (rect((4.0, 6.0), (2.0, 4.0)), (4.0, 6.0)),
        (vec![(4.0, 3.0), (6.0, 2.0), (6.0, 4.0)], (2.0, 5.0)),
        (vec![(5.0, 3.0), (6.0, 3.0), (5.0, 4.0)], (2.0, 5.0)),
        (rect((5.0, 6.0), (3.0, 4.0)), (3.0, 4.0)),
    ];
    for (name, body) in &built {
        for (i, (p, x)) in seconds.iter().enumerate() {
            let b = prism(p, *x);
            for (op, out) in [
                ("u", crate::union(body, &b, Tol::witness())),
                ("i", crate::intersect(body, &b, Tol::witness())),
                ("s", crate::subtract(body, &b, Tol::witness())),
                ("r", crate::subtract(&b, body, Tol::witness())),
            ] {
                if let Ok(BooleanResult::Body(r)) = out {
                    check_body(&r.body, &mut found, &format!("{name} {op} #{i}"));
                }
            }
        }
    }
    found.widths.sort_unstable();
    found.widths.dedup();
    println!(
        "faces by arcs {}, several passes by corners {}, arc widths {:?}",
        found.pinched, found.unread, found.widths
    );
    for w in &found.wrong {
        println!("WRONG {w}");
    }
    assert!(found.pinched > 20, "the oracle met too few faces read by arcs");
    assert!(found.wrong.is_empty(), "{} faces read wrongly", found.wrong.len());
}
