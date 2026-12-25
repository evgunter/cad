//! Review probe: a joined edge's carried touch record.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use core::sync::atomic::Ordering::Relaxed;
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, finished, sketch_from_axes};
use topo::boolean::BooleanResult;
use topo::construction::Construct as _;
use topo::{AtRestBody, Cell};

fn tol() -> Tol {
    Tol::witness()
}

type Got = Result<topo::BooleanBody<f64>, String>;

fn show(r: Result<BooleanResult<f64>, topo::BooleanError>) -> Got {
    match r {
        Ok(BooleanResult::Body(b)) => Ok(b),
        Ok(_) => Err("no body".into()),
        Err(e) => Err(format!("{e:?}").chars().take(900).collect()),
    }
}

type Case = (String, Vec<AtRestBody<f64>>);

/// The bodies folded in order, each step's outcome under one arm.
fn fold(bodies: &[AtRestBody<f64>]) -> Got {
    let mut at: Option<topo::BooleanBody<f64>> = None;
    for b in &bodies[1..] {
        let first = at.as_ref().map_or(&bodies[0], |x| &x.body);
        at = Some(show(topo::union(first, b, tol()))?);
    }
    Ok(at.unwrap())
}

fn kinds(r: &Got) -> String {
    match r {
        Err(e) => format!("REFUSED {}", e.chars().take(230).collect::<String>()),
        Ok(b) => {
            let at = |v| {
                let (_, p) = b.body.vertex_points().find(|(w, _)| *w == v).unwrap();
                format!("{:.1e},{:.1e},{:.1e}", p.x, p.y, p.z)
            };
            let cell = |c| match c {
                Cell::Vertex(v) => format!("V({})", at(v)),
                Cell::Edge(e) => {
                    let [p, q] = <[_; 2]>::from(b.body.edge_vertices(e).unwrap()).map(at);
                    format!("E({p} .. {q})")
                }
                Cell::Face(f) => format!("F{:?}", b.body.face_surface(f).unwrap().kind()),
            };
            let mut r: Vec<_> = b
                .contacts()
                .kinds()
                .map(|k| format!("{}", kind_cells(k).map(cell).join(" ~ ")))
                .collect();
            r.sort();
            format!("ok {r:?}")
        }
    }
}

fn kind_cells(k: topo::ContactKind) -> [Cell; 2] {
    use topo::ContactKind as K;
    match k {
        K::VertexVertex(a, b) => [Cell::Vertex(a), Cell::Vertex(b)],
        K::VertexEdge(a, b) => [Cell::Vertex(a), Cell::Edge(b)],
        K::VertexFace(a, b) => [Cell::Vertex(a), Cell::Face(b)],
        K::EdgeEdge(a, b) => [Cell::Edge(a), Cell::Edge(b)],
        K::EdgeFace(a, b) => [Cell::Edge(a), Cell::Face(b)],
        K::FaceFace(a, b) => [Cell::Face(a), Cell::Face(b)],
    }
}

/// Each case by both arms: every case where they differ, and a tally.
fn compare(cases: Vec<Case>) {
    let (mut ok, mut no, mut lost, mut gained, mut moved) = (0, 0, 0, 0, 0);
    let mut refusals = std::collections::BTreeMap::<String, usize>::new();
    for (what, bodies) in cases {
        let [old, new] = [true, false].map(|a| {
            topo::PROBE_OLD_ARM.store(a, Relaxed);
            fold(&bodies)
        });
        let (o, n) = (kinds(&old), kinds(&new));
        match (&old, &new) {
            (Ok(_), Ok(_)) => ok += 1,
            (Err(e), Err(_)) => {
                *refusals.entry(e.chars().take(28).collect()).or_default() += 1;
                no += 1;
            }
            (Ok(_), Err(_)) => lost += 1,
            (Err(_), Ok(_)) => gained += 1,
        }
        if (old.is_ok() || new.is_ok()) && o != n {
            moved += 1;
            println!("{what}\n   main {o}\n   PR   {n}");
        }
    }
    println!(
        "TALLY ok {ok} refused-both {no} LOST {lost} gained {gained} differ {moved} {refusals:?}"
    );
}

fn slab_from(x: f64, y: f64) -> AtRestBody<f64> {
    let b = sweep::test_support::brick::<f64>((x, 2.0), (y, 4.0), (0.0, 1.0), tol());
    finished("slab", b, tol())
}

/// A disc's piece over arc offsets `a0..a1`, its plane's upward direction
/// `up`, its lowest point at (0, 2, 1).
fn piece(a0: f64, a1: f64, up: (f64, f64)) -> AtRestBody<f64> {
    let (r, up) = (0.5, Vec3::new(0.0, up.0, up.1));
    let centre = Point3::new(0.0, 2.0, 1.0) + up * r;
    let plane = sketch_from_axes(centre, Vec3::unit_x(), up, tol());
    let at = |a: f64| Point2::new(r * (a / r).sin(), -r * (a / r).cos());
    let (p, q) = (at(a0), at(a1));
    let l = bulge_loop(vec![
        (p, ((a1 - a0) / r / 4.0).tan()),
        (q, 0.0),
        (Point2::new(q.x, 0.0), 0.0),
        (Point2::new(p.x, 0.0), 0.0),
    ]);
    finished("piece", extruded(plane, vec![l], 0.25, tol()), tol())
}

fn trimmed(a0: f64, w: f64, up: (f64, f64)) -> Option<AtRestBody<f64>> {
    if w >= 0.4 {
        return Some(piece(a0, 0.4, up));
    }
    let b = sweep::test_support::brick::<f64>((w, 4.0), (-3.0, 6.0), (-4.0, 4.0), tol());
    let tool = finished("tool", b, tol());
    topo::PROBE_OLD_ARM.store(true, Relaxed);
    Some(
        show(topo::subtract(&piece(a0, 0.4, up), &tool, tol()))
            .ok()?
            .body,
    )
}

fn arc_unit(sin: f64) -> f64 {
    (2.0 * 0.5 * 0.1 * Band::linear(tol()).unwrap().zero() / sin).sqrt()
}

fn grid(ups: &[(f64, f64)], slabs: &[(f64, f64)]) -> Vec<Case> {
    let mut out = Vec::new();
    let z = Band::linear(tol()).unwrap().zero();
    for &up in ups {
        let s = arc_unit(up.1);
        for &(sx, sy) in slabs {
            let slab = slab_from(if sx < -1.0 { sx } else { sx * s }, sy);
            for v in [-1.5, -0.9, -0.5, -0.1, 0.0, 0.5, 0.9, 1.5]
                .map(|k| k * s)
                .into_iter()
                .chain([-3.0 * z, 5.0 * z, 30.0 * z])
            {
                for w in [0.5, 1.0, 1.5, 3.0, 20.0, 1e9].map(|k| (k * s).min(0.4)) {
                    if w <= v {
                        continue;
                    }
                    let Some(right) = trimmed(v, w, up) else {
                        continue;
                    };
                    let left = piece(-0.4, v, up);
                    let what = format!("up {up:?} slab {sx} {sy} v {:.4}s w {:.1}s", v / s, w / s);
                    out.push((
                        format!("{what} left first"),
                        vec![slab.clone(), left.clone(), right.clone()],
                    ));
                    out.push((
                        format!("{what} right first"),
                        vec![slab.clone(), right.clone(), left.clone()],
                    ));
                    out.push((
                        format!("{what} pieces then slab"),
                        vec![left, right, slab.clone()],
                    ));
                }
            }
        }
    }
    out
}

#[test]
fn p2_tilted() {
    compare(grid(&[(0.6, 0.8)], &[(-2.0, 0.0)]));
}

#[test]
fn p2_upright() {
    compare(grid(&[(0.0, 1.0)], &[(-2.0, 0.0)]));
}

#[test]
fn p2_boundary() {
    compare(grid(
        &[(0.6, 0.8)],
        &[
            (0.3, 0.0),
            (-0.3, 0.0),
            (-1.2, 0.0),
            (-2.0, 2.0),
            (0.3, 2.0),
        ],
    ));
}

/// Two bars end to end over the slab, their lowest edge rising `rise` over
/// one metre.
#[test]
fn p2_bars() {
    let z = Band::linear(tol()).unwrap().zero();
    let mut cases = Vec::new();
    for slope in [0.0, 0.1 * z, 0.5 * z, 5.0 * z, 1e3 * z, 1e-3, 0.3] {
        for (a, m, b) in [
            (-1.0, 0.0, 1.0),
            (0.0, 0.5, 1.0),
            (0.0, 100.0 * z, 1.0),
            (0.0, 1.0, 3.0),
            (-3.0, 1.0, 1.5),
        ] {
            for half in [1.0, 0.0] {
                let bar = |x0: f64, x1: f64| {
                    let n = Vec3::new(1.0, 0.0, slope);
                    let w = Vec3::new(-slope, 0.0, 1.0);
                    let o = Point3::new(0.0, 2.0, 1.0) + n * x0;
                    let plane = sketch_from_axes(o, Vec3::unit_y(), w, tol());
                    let p = |y, h| (Point2::new(y, h), 0.0);
                    let l = bulge_loop(vec![p(0.0, 0.0), p(1.0, 1.0), p(0.0, 2.0), p(-half, 1.0)]);
                    finished(
                        "bar",
                        extruded(plane, vec![l], (x1 - x0) * n.norm(), tol()),
                        tol(),
                    )
                };
                let (l, r) = (bar(a, m), bar(m, b));
                let what = format!("slope {slope:.1e} {a} {m:.1e} {b} half {half}");
                for (order, v) in [
                    ("lr", vec![slab_from(-2.0, 0.0), l.clone(), r.clone()]),
                    ("rl", vec![slab_from(-2.0, 0.0), r, l]),
                ] {
                    cases.push((format!("{what} {order}"), v));
                }
            }
        }
    }
    compare(cases);
}

fn recs(body: &topo::Body<f64>, pairs: &[(Cell, Cell)]) -> topo::ContactRecords {
    pairs
        .iter()
        .map(|&(x, y)| {
            topo::Cited::new(
                topo::Contact::new(body, x, y).unwrap(),
                topo::Cites::decided(0),
            )
        })
        .collect()
}

/// A short piece of an arc, both ends joined to its touch, whose record is
/// the piece's own; a join lengthens it on one side.
#[test]
fn p3_lengthened() {
    use crate::point_touch_records::{angle_past_the_end, disc_on_its_rim};
    let h = 0.1 * Band::linear(tol()).unwrap().zero();
    for (fx, fy) in [(2.0, 2.0), (2.0, 0.0)] {
        for before in [0.4, 0.9] {
            for old in [true, false] {
                topo::PROBE_OLD_ARM.store(old, Relaxed);
                let (mut body, arc, end) = disc_on_its_rim(|_| (fx, fy), h);
                let top = body
                    .faces()
                    .map(|(f, _)| f)
                    .find(|&f| {
                        format!("{:?}", body.face_surface(f).unwrap().kind()) == "Plane" && {
                            let on = topo::test_support::face_holds(
                                &body,
                                f,
                                Point3::new(3.0, 3.0, 1.0),
                                Band::linear(tol()).unwrap(),
                            );
                            matches!(on, Ok(Some(topo::FaceContainment::In)))
                        }
                    })
                    .unwrap();
                let (t0, t1) = body
                    .get_curve_geom(body.get_edge(arc).unwrap().curve)
                    .unwrap()
                    .certified()
                    .unwrap()
                    .params();
                let past = angle_past_the_end(h) * (1.0 + before);
                let from_start = body.edge_vertices(arc).unwrap().0 == end;
                let at = if from_start { t0 + past } else { t1 - past };
                let split = body.split_edge(arc, at, tol()).unwrap();
                let short = body
                    .edges()
                    .map(|(k, _)| k)
                    .find(|&k| {
                        let e = <[_; 2]>::from(body.edge_vertices(k).unwrap());
                        e.contains(&end) && e.contains(&split.vertex)
                    })
                    .unwrap();
                let on = if fy > 0.0 {
                    Cell::Face(top)
                } else {
                    let near = |v| {
                        let (_, p) = body.vertex_points().find(|(w, _)| *w == v).unwrap();
                        p.y.abs() < 1e-9 && (p.z - 1.0).abs() < 1e-9 && (p.x < 1e-9 || p.x > 3.9)
                    };
                    Cell::Edge(
                        body.edges()
                            .map(|(k, _)| k)
                            .find(|&k| {
                                <[_; 2]>::from(body.edge_vertices(k).unwrap())
                                    .into_iter()
                                    .all(near)
                            })
                            .unwrap(),
                    )
                };
                let records = recs(
                    &body,
                    &[
                        (Cell::Edge(short), on),
                        (Cell::Vertex(end), on),
                        (Cell::Vertex(split.vertex), on),
                    ],
                );
                let gate = |b: &topo::Body<f64>, r: topo::ContactRecords| match topo::finish(
                    topo::Built::of(b.clone()).recording(r),
                    tol(),
                ) {
                    Ok(b) => Ok(b),
                    Err(e) => Err(format!("{e:?}").chars().take(300).collect::<String>()),
                };
                println!("on {on:?} before {before} old {old}");
                let input = gate(&body, records.clone());
                println!("  input gate {:?}", input.as_ref().map(|_| ()));
                if let Ok(input) = &input {
                    let far = sweep::test_support::brick::<f64>(
                        (20.0, 21.0),
                        (0.0, 1.0),
                        (0.0, 1.0),
                        tol(),
                    );
                    let u = show(topo::union(input, &finished("far", far, tol()), tol()));
                    println!("  union far {}", kinds(&u));
                    for (n, lo, hi) in [
                        ("at slab side", (3.0, 0.5), (5.0, 1.5)),
                        ("on the top", (3.0, 3.0), (3.5, 3.5)),
                    ] {
                        let z = if n == "on the top" {
                            (1.0, 1.2)
                        } else {
                            (0.2, 0.7)
                        };
                        let b =
                            sweep::test_support::brick::<f64>((lo.0, hi.0), (lo.1, hi.1), z, tol());
                        let b = finished("b", b, tol());
                        println!(
                            "  union {n} {}",
                            kinds(&show(topo::union(input, &b, tol())))
                        );
                        println!(
                            "  less {n} {}",
                            kinds(&show(topo::subtract(input, &b, tol())))
                        );
                    }
                }
                let merged = body.merge_coplanar_faces(tol()).unwrap();
                println!("  joins {}", merged.joins.len());
                let carried = merged.carry_contacts(
                    &records,
                    &body,
                    Band::linear(tol()).unwrap(),
                    Some(topo::RegionLane::certified()),
                );
                match carried {
                    Err(e) => println!("  merge carry REFUSED {e:?}"),
                    Ok(c) => {
                        println!("  carried {:?}", c.kinds().collect::<Vec<_>>());
                        println!("  output gate {:?}", gate(&body, c).map(|_| ()));
                    }
                }
            }
        }
    }
}

fn rod(half: f64) -> AtRestBody<f64> {
    let plane = sketch_from_axes(
        Point3::new(0.0, -half, -1.0),
        Vec3::unit_z(),
        Vec3::unit_x(),
        tol(),
    );
    let q = core::f64::consts::FRAC_PI_2;
    let c = crate::line_contact_support::circle((0.0, 0.0), 1.0, q);
    finished("rod", extruded(plane, vec![c], 2.0 * half, tol()), tol())
}

/// A bar on its lowest edge along x at `y`, z = 0.
fn low_bar(x0: f64, x1: f64) -> AtRestBody<f64> {
    let plane = sketch_from_axes(
        Point3::new(x0, 0.0, 0.0),
        Vec3::unit_y(),
        Vec3::unit_z(),
        tol(),
    );
    let p = |y, z| (Point2::new(y, z), 0.0);
    let l = bulge_loop(vec![p(0.0, 0.0), p(1.0, 1.0), p(0.0, 2.0), p(-1.0, 1.0)]);
    finished("bar", extruded(plane, vec![l], x1 - x0, tol()), tol())
}

#[test]
fn p3_rods() {
    let z = Band::linear(tol()).unwrap().zero();
    let s = (2.0 * 0.1 * z).sqrt();
    let mut cases = Vec::new();
    for (host, body) in [("rod", rod(2.0)), ("ball", ball())] {
        for v in [-3.5, -2.0, -0.9, -0.5, 0.0, 0.5, 0.9, 2.0, 3.5] {
            for w in [0.4, 1.0, 2.0, 4.0, 1e9] {
                if w <= v {
                    continue;
                }
                let (v, w) = (v * s, (w * s).min(1.5));
                let (l, r) = (low_bar(-1.5, v), low_bar(v, w));
                let what = format!("{host} v {:.1}s w {:.1}s", v / s, w / s);
                cases.push((
                    format!("{what} lr"),
                    vec![body.clone(), l.clone(), r.clone()],
                ));
                cases.push((
                    format!("{what} rl"),
                    vec![body.clone(), r.clone(), l.clone()],
                ));
                cases.push((format!("{what} pieces"), vec![l, r, body.clone()]));
            }
        }
    }
    compare(cases);
}

fn ball() -> AtRestBody<f64> {
    let b = sweep::test_support::ball_poled_y(1.0, Vec3::new(0.0, 0.0, -1.0), tol());
    finished("ball", b, tol())
}

fn slab_x(x0: f64, x1: f64) -> AtRestBody<f64> {
    let b = sweep::test_support::brick::<f64>((x0, x1), (0.0, 4.0), (0.0, 1.0), tol());
    finished("slab", b, tol())
}

/// The short arc's record, then a union that lengthens the arc.
#[test]
fn p4_lengthening_unions() {
    let up = (0.6, 0.8);
    let s = arc_unit(up.1);
    let mut t = std::collections::BTreeMap::<String, usize>::new();
    for (v, w) in [(-0.4, 0.4), (-0.9, 0.9), (-0.9, 0.3), (-0.5, 1.0)] {
        for u in [v, -0.2, 0.1, w, 1.0, 1.8, 30.0] {
            for (slabs, (a, b)) in [
                ("no", (None, Some((-2.0, 2.0)))),
                ("same", (Some((-2.0, 2.0)), Some((-2.0, 2.0)))),
                ("halves at 1", (Some((-2.0, 1.0)), Some((1.0, 2.0)))),
                ("overlap", (Some((-2.0, 1.0)), Some((-1.0, 2.0)))),
                ("left half", (Some((-2.0, v * s)), Some((v * s, 2.0)))),
                ("split at -s", (Some((-2.0, -s)), Some((-s, 2.0)))),
                (
                    "split at -2s",
                    (Some((-2.0, -2.0 * s)), Some((-2.0 * s, 2.0))),
                ),
            ] {
                let run = |old: bool, flip: bool| -> (String, bool) {
                    topo::PROBE_OLD_ARM.store(old, Relaxed);
                    let on = |x: Option<(f64, f64)>, p: AtRestBody<f64>| match x {
                        None => Ok(p),
                        Some((x0, x1)) => {
                            show(topo::union(&slab_x(x0, x1), &p, tol())).map(|b| b.body)
                        }
                    };
                    let right = match on(b, trimmed(v * s, w * s, up).unwrap()) {
                        Ok(r) => r,
                        Err(e) => return (format!("right {}", &e[..30.min(e.len())]), false),
                    };
                    topo::PROBE_OLD_ARM.store(old, Relaxed);
                    let left = match on(a, piece(-0.4, u * s, up)) {
                        Ok(l) => l,
                        Err(e) => return (format!("left {}", &e[..30.min(e.len())]), false),
                    };
                    let r = if flip {
                        show(topo::union(&left, &right, tol()))
                    } else {
                        show(topo::union(&right, &left, tol()))
                    };
                    (kinds(&r), r.is_ok())
                };
                for flip in [false, true] {
                    let (o, n) = (run(true, flip), run(false, flip));
                    let tag = match (o.1, n.1) {
                        (true, false) => "LOST".into(),
                        (false, true) => "GAINED".into(),
                        (true, true) => "both".into(),
                        _ => format!("neither {}", o.0.chars().take(38).collect::<String>()),
                    };
                    if o.1 || n.1 {
                        println!(
                            "{tag} v {v} w {w} u {u} slabs {slabs} flip {flip}\n   main {}\n   PR   {}",
                            o.0, n.0
                        );
                    }
                    *t.entry(tag).or_default() += 1;
                }
            }
        }
    }
    println!("TALLY {t:?}");
}

/// The slab begins between the short arc's far end and its touch, so that
/// the join is off the slab.
#[test]
fn p5_past_the_slab() {
    let up = (0.6, 0.8);
    let s = arc_unit(up.1);
    for old in [true, false] {
        topo::PROBE_OLD_ARM.store(old, Relaxed);
        println!("old {old}");
        for (v, w) in [(-0.9, 0.5), (-0.5, 0.9), (-0.9, 0.9)] {
            for x0 in [-0.45, -0.3, -0.1, 0.1] {
                let slab = slab_x(x0 * s, 2.0);
                let right = trimmed(v * s, w * s, up).unwrap();
                topo::PROBE_OLD_ARM.store(old, Relaxed);
                let one = show(topo::union(&slab, &right, tol()));
                println!(" v {v} w {w} x0 {x0}\n   right {}", kinds(&one));
                if let Ok(one) = &one {
                    let l = piece(-0.4, v * s, up);
                    println!(
                        "   left {}",
                        kinds(&show(topo::union(&one.body, &l, tol())))
                    );
                    println!(
                        "   flip {}",
                        kinds(&show(topo::union(&l, &one.body, tol())))
                    );
                }
            }
        }
    }
}
