//! Review probes: the records at a line touch's ends against the ends the
//! body's own material has along the line.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::PI;

use crate::line_contact_support::{circle, records_of, rect, tol};
use geom_core::{Affine3, Band, Point2, Point3, UnitVec3, Vec3};
use profile::{ProfileLoop, SketchPlane};
use sweep::test_support::{ball_poled_z, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, Body, BooleanResult, Built, Cell, SolidContainment};

/// The touch's line: a point, its direction, and the normal from one side
/// to the other.
#[derive(Clone, Copy)]
pub(crate) struct Line {
    pub(crate) o: Point3<f64>,
    pub(crate) d: Vec3<f64>,
    pub(crate) n: Vec3<f64>,
}
pub(crate) const Z: fn() -> Line = || Line {
    o: Point3::new(1.0, 0.0, 0.0),
    d: Vec3::new(0.0, 0.0, 1.0),
    n: Vec3::new(1.0, 0.0, 0.0),
};
pub(crate) type S = AtRestBody<f64>;
pub(crate) fn done(b: Body<f64>) -> S {
    topo::finish(Built::of(b), tol()).unwrap()
}
pub(crate) fn prism(l: Vec<ProfileLoop<f64>>, z: f64, h: f64) -> S {
    let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    done(extruded(at, l, h, tol()))
}
pub(crate) fn along_x(l: Vec<ProfileLoop<f64>>, x: f64, z: f64, h: f64) -> S {
    let at = Point3::new(x, 0.0, z);
    let p = sketch_from_axes(at, Vec3::unit_y(), Vec3::unit_z(), tol());
    done(extruded(p, l, h, tol()))
}
fn big() -> ProfileLoop<f64> {
    rect(-5.0, -5.0, 5.0, 5.0)
}

fn sides_in(b: &Body<f64>, l: Line, s: f64) -> Option<bool> {
    let band = Band::linear(tol()).unwrap();
    let at = l.o + l.d * s;
    let mut both = true;
    for k in [1e-5, -1e-5] {
        match topo::point_in_solid(b, at + l.n * k, band, tol()) {
            Ok(SolidContainment::In) => {}
            Ok(SolidContainment::Out) => both = false,
            _ => return None,
        }
    }
    Some(both)
}
/// The ends of the line's stretches with material on both sides, but where
/// the line itself is inside (welded) the stretch still counts.
fn ends(b: &Body<f64>, l: Line) -> Vec<f64> {
    let n = 61;
    let (lo, hi) = (-0.5317, 1.6123);
    let at = |i: usize| lo + (hi - lo) * i as f64 / f64::from(n);
    let touching = |s: f64| {
        let line_in = topo::point_in_solid(b, l.o + l.d * s, Band::linear(tol()).unwrap(), tol());
        sides_in(b, l, s) == Some(true) && !matches!(line_in, Ok(SolidContainment::In))
    };
    let mut out = Vec::new();
    let mut was = touching(at(0));
    for i in 1..=(n as usize) {
        let now = touching(at(i));
        if now != was {
            let (mut a, mut c) = (at(i - 1), at(i));
            for _ in 0..13 {
                let m = 0.5 * (a + c);
                if touching(m) == was {
                    a = m;
                } else {
                    c = m;
                }
            }
            out.push(0.5 * (a + c));
        }
        was = now;
    }
    out
}
/// Where `cell` passes the line.
fn passes(b: &Body<f64>, l: Line, cell: Cell) -> Vec<f64> {
    let m = l.d.cross(l.n);
    let on = |p: Point3<f64>| {
        let r = p - l.o;
        r.dot(l.n).hypot(r.dot(m)) < 2e-8
    };
    let s = |p: Point3<f64>| (p - l.o).dot(l.d);
    let mut at = Vec::new();
    let along = |a: Point3<f64>, b: Point3<f64>| on(a) && on(b);
    match cell {
        Cell::Vertex(v) => {
            let (_, p) = b.vertex_points().find(|(k, _)| *k == v).unwrap();
            at.extend(on(p).then_some(s(p)));
        }
        Cell::Edge(e) => {
            let c = b.get_curve_geom(b.get_edge(e).unwrap().curve).unwrap();
            let c = c.certified().unwrap();
            let (t0, t1) = c.params();
            let p = |t: f64| c.carrier().eval(t);
            at.extend([t0, t1].map(p).into_iter().filter(|&p| on(p)).map(s));
            if along(p(t0 + 0.3 * (t1 - t0)), p(t0 + 0.6 * (t1 - t0))) {
                return at;
            }
            let y = |t: f64| (p(t) - l.o).dot(m);
            let k = 511;
            let step = (t1 - t0) / f64::from(k);
            for i in 0..k {
                let (mut a, mut c) = (t0 + step * f64::from(i), t0 + step * f64::from(i + 1));
                if y(a) == 0.0 {
                    at.extend(on(p(a)).then_some(s(p(a))));
                } else if y(a) * y(c) < 0.0 {
                    for _ in 0..60 {
                        let h = 0.5 * (a + c);
                        if y(a) * y(h) <= 0.0 {
                            c = h;
                        } else {
                            a = h;
                        }
                    }
                    at.extend(on(p(a)).then_some(s(p(a))));
                }
            }
        }
        Cell::Face(_) => {}
    }
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    at
}
fn recorded(b: &S, l: Line) -> Vec<f64> {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-7;
    let mut out = Vec::new();
    for (x, y) in topo::FinishedBody::records(b).cell_pairs() {
        let p = |c| passes(b, l, c);
        let mut at = || match (x, y) {
            (Cell::Vertex(_), _) => p(x),
            (_, Cell::Vertex(_)) => p(y),
            (Cell::Edge(_), Cell::Edge(_)) => {
                // An edge along the line meets the other where that passes.
                let along = |c| {
                    let Cell::Edge(e) = c else { return false };
                    let c = b.get_curve_geom(b.get_edge(e).unwrap().curve).unwrap();
                    let c = c.certified().unwrap();
                    let (t0, t1) = c.params();
                    [0.3, 0.6].iter().all(|k| {
                        let r = c.carrier().eval(t0 + k * (t1 - t0)) - l.o;
                        r.cross(l.d).norm() < 2e-8
                    })
                };
                match (along(x), along(y)) {
                    (true, _) => return p(y),
                    (_, true) => return p(x),
                    _ => {}
                }
                let o = p(y);
                p(x).into_iter()
                    .filter(|a| o.iter().any(|b| near(*a, *b)))
                    .collect()
            }
            (Cell::Edge(e), Cell::Face(_)) | (Cell::Face(_), Cell::Edge(e)) => {
                let (u, v) = b.edge_vertices(e).unwrap();
                let ends = [p(Cell::Vertex(u)), p(Cell::Vertex(v))].concat();
                p(Cell::Edge(e))
                    .into_iter()
                    .filter(|a| !ends.iter().any(|b| near(*a, *b)))
                    .collect()
            }
            _ => Vec::new(),
        };
        out.extend(at());
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| near(*a, *b));
    out
}
pub(crate) fn judge(what: &str, b: &S, l: Line) {
    let (want, got) = (ends(b, l), recorded(b, l));
    let has = |v: &[f64], a: f64| v.iter().any(|b| (a - b).abs() < 2e-4);
    let missing: Vec<_> = want.iter().copied().filter(|&a| !has(&got, a)).collect();
    let extra: Vec<_> = got.iter().copied().filter(|&a| !has(&want, a)).collect();
    let mark = match (missing.is_empty(), extra.is_empty()) {
        (true, true) => "ok",
        (false, _) => "MISSING",
        _ => "extra",
    };
    let count = b.records().rows().len();
    println!("== {what}: {mark} n={count} ends={want:.5?} recorded={got:.5?}");
    if mark != "ok" || std::env::var_os("RALL").is_some() {
        for r in records_of(b) {
            println!("      {r}");
        }
    }
}
pub(crate) fn say(
    what: &str,
    got: Result<BooleanResult<f64>, topo::BooleanError>,
    l: Line,
) -> Option<S> {
    match got {
        Ok(BooleanResult::Body(r)) => {
            judge(what, &r.body, l);
            Some(r.body)
        }
        Ok(_) => {
            println!("== {what}: EMPTY");
            None
        }
        Err(e) => {
            let e = format!("{e:?}").chars().take(220).collect::<String>();
            println!("== {what}: REFUSES {e}");
            None
        }
    }
}
pub(crate) fn split(what: &str, b: &S, l: Line, s: f64, n: Vec3<f64>) {
    let plane = topo::splitting::SplitPlane {
        origin: l.o + l.d * s,
        normal: UnitVec3::squared(n),
    };
    match topo::split(b, &plane, tol()) {
        Ok(cut) => {
            for (side, b) in [("above", cut.above.body()), ("below", cut.below.body())] {
                if let Some(b) = b {
                    judge(&format!("{what} {side}"), b, l);
                }
            }
        }
        Err(e) => {
            let e = format!("{e:?}").chars().take(220).collect::<String>();
            println!("== {what}: REFUSES {e}");
        }
    }
}
pub(crate) fn half(l: Line, s: f64, n: Vec3<f64>) -> S {
    // A block on the side n of the plane through the line's point at s.
    let n = n.normalize();
    let u = l.n.cross(n);
    let u = if u.norm() < 1e-3 { l.d.cross(n) } else { u }.normalize();
    let v = n.cross(u);
    let p = sketch_from_axes(l.o + l.d * s, u, v, tol());
    done(extruded(p, vec![big()], 5.0, tol()))
}
/// The cuts of one touching body whose touch is over `[lo, hi]`.
fn battery(name: &str, b: &S, l: Line, (lo, hi): (f64, f64)) {
    let m = l.d.cross(l.n);
    let len = hi - lo;
    let at = |k: f64| lo + k * len;
    let ortho = |s: f64, n: Vec3<f64>| half(l, s, n);
    let mut tools: Vec<(String, S)> = vec![
        ("square".into(), ortho(at(0.6), l.d)),
        ("square down".into(), ortho(at(0.4), -l.d)),
        ("short 1e-3".into(), ortho(hi - 1e-3, l.d)),
        ("short 1e-6".into(), ortho(hi - 1e-6, l.d)),
        ("short 3e-9".into(), ortho(hi - 3e-9, l.d)),
        ("tilt m".into(), ortho(at(0.5), l.d + m)),
        ("tilt n".into(), ortho(at(0.5), l.d + l.n * 0.5)),
        ("tilt -n".into(), ortho(at(0.5), l.d - l.n * 0.5)),
        ("tilt mn".into(), ortho(at(0.5), l.d + m * 0.7 + l.n * 0.3)),
        ("steep m".into(), ortho(at(0.5), l.d * 0.1 + m)),
    ];
    // Round tools through the touch, their axes square to the line.
    for (w, x, y, off, r) in [
        ("bore n", m, l.d, 0.0, 0.1),
        ("bore n off", m, l.d, 0.03, 0.1),
        ("bore m", l.n, l.d, 0.0, 0.1),
        ("bore m off", l.n, l.d, 0.03, 0.1),
    ] {
        let axis = x.cross(y);
        let o = l.o + l.d * at(0.5) + x * off + axis * -3.0;
        let p = sketch_from_axes(o, x, y, tol());
        tools.push((
            w.into(),
            done(extruded(p, vec![circle((0.0, 0.0), r, 0.4)], 6.0, tol())),
        ));
    }
    let notch = |s0: f64, s1: f64| {
        let p = sketch_from_axes(l.o + l.d * s0, l.n, m, tol());
        let flip = if l.n.cross(m).dot(l.d) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let p = if flip > 0.0 {
            p
        } else {
            sketch_from_axes(l.o + l.d * s0, m, l.n, tol())
        };
        done(extruded(
            p,
            vec![rect(-0.05, -0.06, 0.07, 0.08)],
            s1 - s0,
            tol(),
        ))
    };
    tools.push(("notch".into(), notch(at(0.4), at(0.6))));
    tools.push((
        "ball".into(),
        done(ball_poled_z(
            0.1,
            l.o + l.d * at(0.5) - Point3::origin(),
            tol(),
        )),
    ));
    let ball = tools.last().unwrap().1.clone();
    tools.rotate_left(10);
    let only = std::env::var("ONLY").unwrap_or_default();
    for (w, t) in tools
        .iter()
        .filter(|(w, _)| w.contains(&only) && (!only.is_empty() || !w.starts_with("bore")))
    {
        let less = say(&format!("{name} less {w}"), topo::subtract(b, t, tol()), l);
        say(&format!("{name} meet {w}"), topo::intersect(b, t, tol()), l);
        if w == "square" || w == "tilt m" {
            say(&format!("{w} meet {name}"), topo::intersect(t, b, tol()), l);
        }
        if let (Some(b), true) = (less, ["square", "tilt mn", "bore n"].contains(&w.as_str())) {
            let next = ortho(at(0.2), -l.d);
            say(
                &format!("{name} less {w} less bottom"),
                topo::subtract(&b, &next, tol()),
                l,
            );
            let next = ortho(at(0.25), l.n * 0.2 - l.d + m * 0.4);
            say(
                &format!("{name} less {w} less tilted bottom"),
                topo::subtract(&b, &next, tol()),
                l,
            );
            split(&format!("{name} less {w} split"), &b, l, at(0.3), l.d);
        }
    }
    if !only.is_empty() {
        return;
    }
    say(
        &format!("{name} plus notch"),
        topo::union(b, &notch(at(0.4), at(0.6)), tol()),
        l,
    );
    say(
        &format!("{name} plus ball"),
        topo::union(b, &ball, tol()),
        l,
    );
    say(
        &format!("{name} plus notch over the end"),
        topo::union(b, &notch(at(0.8), hi + 0.05), tol()),
        l,
    );
    for (w, n) in [
        ("square", l.d),
        ("tilt m", l.d + m),
        ("tilt n", l.d + l.n * 0.5),
        ("tilt mn", l.d + m * 0.7 + l.n * 0.3),
        ("steep", l.d * 0.1 + m),
    ] {
        split(&format!("{name} split {w}"), b, l, at(0.45), n);
    }
}
fn both(name: &str, a: &S, b: &S, l: Line, range: (f64, f64)) {
    let order = std::env::var("ORDER").unwrap_or_default();
    for (o, p, q) in [("ab", a, b), ("ba", b, a)] {
        if !o.contains(&order) {
            continue;
        }
        let name = format!("{name}/{o}");
        if let Some(u) = say(&name, topo::union(p, q, tol()), l) {
            battery(&name, &u, l, range);
        }
    }
}
pub(crate) fn disc() -> S {
    prism(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0)
}
#[test]
fn r3_discs() {
    let other = prism(vec![circle((2.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0);
    both("discs off", &disc(), &other, Z(), (0.0, 1.0));
}
#[test]
fn r3_discs_on() {
    let a = prism(vec![circle((0.0, 0.0), 1.0, 0.0)], 0.0, 1.0);
    let other = prism(vec![circle((1.5, 0.0), 0.5, PI)], 0.2, 1.0);
    both("discs on", &a, &other, Z(), (0.2, 1.0));
}
#[test]
fn r3_boss() {
    for (n, seam) in [("boss off", 0.0), ("boss on", PI / 2.0)] {
        let b = along_x(vec![circle((0.0, 0.0), 0.3, seam)], 1.0, 0.5, 1.0);
        both(n, &disc(), &b, Z(), (0.2, 0.8));
    }
}
#[test]
fn r3_bore() {
    for (n, seam) in [("rod in bore off", PI / 2.0), ("rod in bore on", 0.0)] {
        let ring = prism(
            vec![
                rect(-3.0, -3.0, 3.0, 3.0),
                circle((0.0, 0.0), 1.0, PI / 2.0),
            ],
            0.0,
            1.0,
        );
        let rod = prism(vec![circle((0.7, 0.0), 0.3, seam)], 0.2, 0.6);
        both(n, &ring, &rod, Z(), (0.2, 0.8));
    }
}
#[test]
fn r3_block() {
    let b = prism(vec![rect(1.0, -0.5, 1.8, 0.4)], 0.2, 0.6);
    both("block", &disc(), &b, Z(), (0.2, 0.8));
}
pub(crate) fn cone() -> S {
    let at = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let p = vec![at(0.0, 0.0), at(1.0, 0.0), at(0.5, 1.0), at(0.0, 1.0)];
    let b = revolved_about_y(p, sweep::Revolution::Full, tol());
    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.7);
    done(topo::transform_rigid(&b, &geom_core::test_support::rigid(&spin, tol())).unwrap())
}
pub(crate) fn cone_line() -> Line {
    let k = 1.25f64.sqrt();
    Line {
        o: Point3::new(1.0, 0.0, 0.0),
        d: Vec3::new(-0.5 / k, 1.0 / k, 0.0),
        n: Vec3::new(1.0 / k, 0.5 / k, 0.0),
    }
}
#[test]
fn r3_cone_block() {
    let l = cone_line();
    let m = l.d.cross(l.n);
    let p = sketch_from_axes(l.o, l.d, m, tol());
    let flip = l.d.cross(m).dot(l.n) > 0.0;
    let p = if flip {
        p
    } else {
        sketch_from_axes(l.o, m, l.d, tol())
    };
    let r = if flip {
        rect(0.2, -0.3, 0.8, 0.4)
    } else {
        rect(-0.3, 0.2, 0.4, 0.8)
    };
    let b = done(extruded(p, vec![r], 0.6, tol()));
    both("cone block", &cone(), &b, l, (0.2, 0.8));
}
#[test]
fn r3_cones() {
    let l = cone_line();
    let turn = Affine3::translation(l.d * 0.1)
        * Affine3::rotation_about_axis(l.o, UnitVec3::squared(l.d).get(), PI);
    let b = done(
        topo::transform_rigid(&cone(), &geom_core::test_support::rigid(&turn, tol())).unwrap(),
    );
    let k = 1.25f64.sqrt();
    both("cones", &cone(), &b, l, (0.1, k));
}
/// Many teeth on one body, for the cost of the twins' reading.
#[test]
fn r3_cost() {
    let n = 24;
    let mut loops = vec![rect(-1.0, -1.0, f64::from(n) * 3.0, 3.0)];
    loops.extend((0..n).map(|i| circle((f64::from(i) * 3.0 + 1.0, 1.0), 1.0, 0.3)));
    let plate = prism(loops, 0.0, 1.0);
    for k in [0.0, 0.3] {
        let l = Line {
            o: Point3::new(0.0, 0.0, 0.5),
            d: Vec3::unit_z(),
            n: Vec3::unit_x(),
        };
        let t = half(l, 0.0, Vec3::new(k, 0.1 * k, 1.0));
        let start = std::time::Instant::now();
        let got = topo::subtract(&plate, &t, tol());
        println!("cost k={k}: {:?} ok={}", start.elapsed(), got.is_ok());
    }
}
/// A circle of one closed arc, its vertex at `at`.
pub(crate) fn whole(c: (f64, f64), r: f64, at: f64) -> ProfileLoop<f64> {
    let turn = geom_core::Arc2 {
        centre: Point2::new(c.0, c.1),
        radius: r,
        sweep: 2.0 * PI,
    };
    let start = Point2::new(c.0 + r * at.cos(), c.1 + r * at.sin());
    profile::RawLoop::new([(start, profile::Segment::Arc(turn))])
}
#[test]
fn r3_mixed() {
    let one = |s: f64| prism(vec![circle((0.0, 0.0), 1.0, s)], 0.0, 1.0);
    let two = |s: f64| prism(vec![circle((1.5, 0.0), 0.5, s)], 0.2, 0.6);
    both(
        "disc on, rod off",
        &one(0.0),
        &two(PI / 2.0),
        Z(),
        (0.2, 0.8),
    );
    both(
        "disc off, rod on",
        &one(PI / 2.0),
        &two(PI),
        Z(),
        (0.2, 0.8),
    );
}
#[test]
fn r3_whole() {
    let d = prism(vec![whole((0.0, 0.0), 1.0, 2.0)], 0.0, 1.0);
    let e = prism(vec![whole((2.0, 0.0), 1.0, 1.0)], 0.2, 0.6);
    both("whole discs", &d, &e, Z(), (0.2, 0.8));
}
#[test]
fn r3_whole_boss() {
    let d = prism(vec![whole((0.0, 0.0), 1.0, 2.0)], 0.0, 1.0);
    for (n, s) in [("off", 0.3), ("on", PI / 2.0)] {
        let b = along_x(vec![whole((0.0, 0.0), 0.3, s)], 1.0, 0.5, 1.0);
        both(&format!("whole boss {n}"), &d, &b, Z(), (0.2, 0.8));
    }
}
/// The disc grown out of a plate whose top is at `z = 0.5`, so a cut there
/// runs on from the plate's own arc round the disc, between its two ends.
#[test]
fn r3_plate() {
    let seams = [2.5, 3.7];
    let ring = |l| prism(vec![l], 0.0, 1.0);
    for (n, l) in [
        (
            "plate",
            crate::line_contact_support::circle_at((0.0, 0.0), 1.0, &seams),
        ),
        ("plate whole", whole((0.0, 0.0), 1.0, 3.0)),
    ] {
        let plate = prism(vec![rect(-3.0, -1.5, -0.5, 1.5)], 0.0, 0.5);
        let a = say(n, topo::union(&ring(l), &plate, tol()), Z());
        let Some(a) = a else { continue };
        let b = prism(vec![circle((1.4, 0.0), 0.4, PI / 2.0)], 0.2, 0.6);
        both(n, &a, &b, Z(), (0.2, 0.8));
        for (o, p, q) in [("ab", &a, &b), ("ba", &b, &a)] {
            let Some(u) = say(n, topo::union(p, q, tol()), Z()) else {
                continue;
            };
            for (w, dir) in [("up", 1.0), ("down", -1.0)] {
                let t = half(Z(), 0.5, Z().d * dir);
                say(
                    &format!("{n}/{o} less level {w}"),
                    topo::subtract(&u, &t, tol()),
                    Z(),
                );
                say(
                    &format!("{n}/{o} meet level {w}"),
                    topo::intersect(&u, &t, tol()),
                    Z(),
                );
            }
            split(&format!("{n}/{o} split level"), &u, Z(), 0.5, Z().d);
        }
    }
}
/// Bores across a round bar, no touch anywhere: the cost of the twins'
/// reading on spline sections.
#[test]
fn r3_tee() {
    let bar = prism(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 4.0);
    for n in [1, 3] {
        let loops = (0..n)
            .map(|i| circle((0.03, 0.7 + f64::from(i)), 0.3, 0.4))
            .collect();
        let at = sketch_from_axes(
            Point3::new(-2.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_z(),
            tol(),
        );
        let tool = if n == 1 {
            done(extruded(at, loops, 4.0, tol()))
        } else {
            // A comb: the bores on one block beside the bar.
            let block = extruded(at, vec![rect(-0.9, 0.1, 0.9, 3.9)], 0.5, tol());
            let mut whole = done(block);
            for l in loops {
                let one = done(extruded(at, vec![l], 4.0, tol()));
                match topo::union(&whole, &one, tol()) {
                    Ok(BooleanResult::Body(r)) => whole = r.body,
                    other => panic!("{other:?}"),
                }
            }
            whole
        };
        let start = std::time::Instant::now();
        let got = topo::subtract(&bar, &tool, tol());
        println!("tee {n}: {:?} ok={}", start.elapsed(), got.is_ok());
    }
}
/// A rod lying on a round (or, tilted, an elliptic) cap, and a block on the
/// cap flush with its rim: the cap is divided along its own curved
/// boundary, so the section's true twin there is a curve. The block's wall
/// is off the cap's by a part of the band.
#[test]
fn r3_flush() {
    for tilt in [0.0, 0.3] {
        let up = Vec3::new(0.0, -tilt, 1.0).normalize();
        let line = Line {
            o: Point3::new(0.0, 0.0, 1.0),
            d: Vec3::unit_x(),
            n: up,
        };
        for wall in ["whole", "seamed"] {
            let col = |r: f64| {
                if wall == "whole" {
                    whole((0.0, 0.0), r, 4.5)
                } else {
                    circle((0.0, 0.0), r, 0.2)
                }
            };
            let below = half(line, 0.0, -up);
            let above = half(line, 0.0, up);
            let body = |what: &str, r| match r {
                Ok(BooleanResult::Body(r)) => Some(r.body),
                Ok(_) => {
                    println!("{what}: empty");
                    None
                }
                Err(e) => {
                    println!(
                        "{what}: {}",
                        format!("{e:?}").chars().take(200).collect::<String>()
                    );
                    None
                }
            };
            let Some(plate) = body(
                "plate",
                topo::intersect(&prism(vec![col(2.0)], -1.0, 5.0), &below, tol()),
            ) else {
                continue;
            };
            let m = up.cross(line.d);
            let at = sketch_from_axes(line.o + up * 0.5 - line.d * 0.5, m, up, tol());
            let at = if m.cross(up).dot(line.d) > 0.0 {
                at
            } else {
                sketch_from_axes(line.o + up * 0.5 - line.d * 0.5, up, m, tol())
            };
            let rod = done(extruded(at, vec![circle((0.0, 0.0), 0.5, 0.7)], 1.0, tol()));
            let Some(both) = body("rod on cap", topo::union(&plate, &rod, tol())) else {
                continue;
            };
            for off in [0.0, 2e-10, 5e-10, 8e-10, -5e-10, 9.9e-10] {
                let seg = prism(vec![col(2.0 + off)], -1.0, 5.0);
                let side = prism(vec![rect(-3.0, 1.0, 3.0, 3.0)], -2.0, 5.0);
                let Some(seg) = body("seg", topo::intersect(&seg, &side, tol())) else {
                    continue;
                };
                let Some(seg) = body("seg", topo::intersect(&seg, &above, tol())) else {
                    continue;
                };
                let what = format!("tilt {tilt} {wall} off {off:e}");
                for (o, p, q) in [("ab", &both, &seg), ("ba", &seg, &both)] {
                    for (op, got) in [
                        ("∪", topo::union(p, q, tol())),
                        ("−", topo::subtract(p, q, tol())),
                    ] {
                        let got = got.map(|r| match r {
                            BooleanResult::Body(r) => r.body.records().rows().len(),
                            _ => 0,
                        });
                        println!(
                            "flush {what} {o} {op}: {}",
                            format!("{got:?}").chars().take(230).collect::<String>()
                        );
                    }
                }
                let members: Vec<topo::NaryMember<'_, f64>> = [&rod, &seg, &plate]
                    .into_iter()
                    .zip(0..)
                    .map(|(body, rank)| topo::NaryMember { body, rank })
                    .collect();
                let run = topo::nary_boolean(
                    topo::NaryOp::Union,
                    &members,
                    topo::SweepStrategy::Realized,
                    tol(),
                );
                println!(
                    "flush {what} nary: {}",
                    format!("{:?}", run.end)
                        .chars()
                        .take(260)
                        .collect::<String>()
                );
            }
        }
    }
}

pub(crate) fn sides(what: &str, b: &S, l: Line, s: f64, n: Vec3<f64>) -> Vec<S> {
    split(what, b, l, s, n);
    let plane = topo::splitting::SplitPlane {
        origin: l.o + l.d * s,
        normal: UnitVec3::squared(n),
    };
    let Ok(cut) = topo::split(b, &plane, tol()) else {
        return Vec::new();
    };
    [cut.above.body(), cut.below.body()]
        .into_iter()
        .flatten()
        .cloned()
        .collect()
}
/// Splits of touches with seams on the ruling, one after another, beside
/// subtracts, and through what is already in the plane.
fn seams(name: &str, a: &S, b: &S, range: (f64, f64)) {
    seams_on(name, a, b, Z(), range);
}
pub(crate) fn seams_on(name: &str, a: &S, b: &S, l: Line, (lo, hi): (f64, f64)) {
    let (d, n, m) = (l.d, l.n, l.d.cross(l.n));
    for (o, p, q) in [("ab", a, b), ("ba", b, a)] {
        let name = format!("{name}/{o}");
        let Some(u) = say(&name, topo::union(p, q, tol()), l) else {
            continue;
        };
        let mid = 0.5 * (lo + hi);
        for (w, s, k) in [
            ("m", mid, d + m),
            ("-m", 0.6, d - m),
            ("n", 0.55, d + n * 0.5),
            ("-n", 0.55, d - n * 0.5),
            ("mn", 0.45, d + m * 0.7 + n * 0.3),
            ("m-n", 0.45, d + m * 0.2 - n * 0.9),
            ("steep", mid, d * 0.1 + m),
            ("shallow", mid, d + m * 1e-3),
            ("level", mid, d),
            ("graze hi", hi, d),
            ("graze lo", lo, d),
            ("m hi", hi, d + m),
            ("m lo", lo, d + m),
            ("rim vertex", 0.6, d * 0.3 + m * 0.1),
            ("near hi", hi - 1e-4, d + m),
        ] {
            let what = format!("{name} {w}");
            let parts = sides(&what, &u, l, s, k);
            if !["m", "steep", "n"].contains(&w) {
                continue;
            }
            for (i, part) in parts.iter().enumerate() {
                let s = if i == 0 {
                    0.5 * (s + hi)
                } else {
                    0.5 * (s + lo)
                };
                split(&format!("{what} #{i} again m"), part, l, s, d - m * 0.6);
                split(&format!("{what} #{i} again level"), part, l, s, d);
                let t = half(l, s, d - m * 0.6);
                say(
                    &format!("{what} #{i} less"),
                    topo::subtract(part, &t, tol()),
                    l,
                );
                say(
                    &format!("{what} #{i} meet"),
                    topo::intersect(part, &t, tol()),
                    l,
                );
            }
        }
        for (w, k) in [
            ("level", d),
            ("m", d + m),
            ("n", d + n * 0.5),
            ("steep", d * 0.1 + m),
        ] {
            let t = half(l, 0.65, k);
            for (op, got) in [
                ("less", topo::subtract(&u, &t, tol())),
                ("meet", topo::intersect(&u, &t, tol())),
            ] {
                let what = format!("{name} {op} {w}");
                if let Some(r) = say(&what, got, l) {
                    let s = if op == "less" { 0.4 } else { 0.7 };
                    split(&format!("{what} split"), &r, l, s, d - m * 0.6);
                }
            }
        }
        // A tool that takes no more than one wall's side of the cut.
        for (w, x) in [
            ("left", (-3.0, 1.0)),
            ("right", (1.0, 4.0)),
            ("left short", (-3.0, 0.5)),
        ] {
            let t = prism(vec![rect(x.0, -4.0, x.1, 4.0)], 0.55, 2.0);
            say(
                &format!("{name} less {w}"),
                topo::subtract(&u, &t, tol()),
                l,
            );
        }
    }
}
pub(crate) fn rod(c: f64, r: f64, seam: f64) -> S {
    prism(vec![circle((c, 0.0), r, seam)], 0.2, 0.6)
}
pub(crate) const ON: f64 = 0.0;
pub(crate) const OFF: f64 = PI / 2.0;
pub(crate) fn seamed(s: f64) -> S {
    prism(vec![circle((0.0, 0.0), 1.0, s)], 0.0, 1.0)
}
#[test]
fn r4_rods() {
    for (w, s, t) in [
        ("wall", ON, OFF),
        ("rod", OFF, ON),
        ("both", ON, ON),
        ("none", OFF, OFF),
    ] {
        seams(
            &format!("rod {w}"),
            &seamed(s),
            &rod(1.5, 0.5, t),
            (0.2, 0.8),
        );
    }
}
#[test]
fn r4_bore() {
    for (w, s, t) in [("bore", ON, OFF), ("rod", OFF, ON), ("both", ON, ON)] {
        let ring = prism(
            vec![rect(-3.0, -3.0, 3.0, 3.0), circle((0.0, 0.0), 1.0, s)],
            0.0,
            1.0,
        );
        seams(&format!("inside {w}"), &ring, &rod(0.7, 0.3, t), (0.2, 0.8));
    }
}
#[test]
fn r4_block() {
    let b = prism(vec![rect(1.0, -0.5, 1.8, 0.4)], 0.2, 0.6);
    for (w, s) in [("on", ON), ("off", OFF)] {
        seams(&format!("block {w}"), &seamed(s), &b, (0.2, 0.8));
    }
}
#[test]
fn r4_boss() {
    for (w, s, t) in [
        ("wall", ON, 0.0),
        ("both", ON, PI / 2.0),
        ("rim", OFF, PI / 2.0),
        ("none", OFF, 0.0),
    ] {
        let b = along_x(vec![circle((0.0, 0.0), 0.3, t)], 1.0, 0.5, 1.0);
        seams(&format!("boss {w}"), &seamed(s), &b, (0.2, 0.8));
    }
    let b = along_x(vec![whole((0.0, 0.0), 0.3, 0.4)], 1.0, 0.5, 1.0);
    seams("boss whole", &seamed(OFF), &b, (0.2, 0.8));
}
/// Two line touches of one wall, at `x = 1` and `x = -1`: a disc between
/// two discs, and a disc in a slot, the middle seams on both rulings or
/// off them. Each cut is judged on both lines.
#[test]
fn r4_two() {
    let r = Z();
    let l = Line {
        o: r.o - r.n * 2.0,
        ..Z()
    };
    let (d, n, m) = (r.d, r.n, r.d.cross(r.n));
    let slot = || {
        prism(
            vec![rect(-3.0, -3.0, 3.0, 3.0), rect(-1.0, -2.0, 1.0, 2.0)],
            0.0,
            1.0,
        )
    };
    let disc = |x: f64, s: f64| prism(vec![circle((x, 0.0), 1.0, s)], 0.0, 1.0);
    for (w, s) in [("on", ON), ("off", OFF)] {
        let mid = disc(0.0, s);
        for (o, bodies) in [
            ("chain", vec![disc(-2.0, OFF), mid.clone(), disc(2.0, OFF)]),
            (
                "chain seams",
                vec![disc(-2.0, ON), mid.clone(), disc(2.0, OFF)],
            ),
            ("slot", vec![slot(), mid.clone()]),
            ("slot first", vec![mid.clone(), slot()]),
        ] {
            let name = format!("two {w} {o}");
            let mut u = bodies[0].clone();
            let mut whole = true;
            for b in &bodies[1..] {
                match say(&name, topo::union(&u, b, tol()), r) {
                    Some(next) => u = next,
                    None => whole = false,
                }
            }
            if !whole {
                continue;
            }
            for (w, k) in [
                ("m", d + m),
                ("n", d + n * 0.3),
                ("mn", d + m * 0.7 + n * 0.2),
                ("steep", d * 0.2 + m),
                ("level", d),
            ] {
                for part in sides(&format!("{name} {w} right"), &u, r, 0.5, k) {
                    split(
                        &format!("{name} {w} right again"),
                        &part,
                        r,
                        0.5,
                        d - m * 0.6,
                    );
                }
                // The same plane, read on the other line.
                let at = 0.5 + 2.0 * k.dot(n) / k.dot(d);
                if at > 0.0 && at < 1.0 {
                    split(&format!("{name} {w} left"), &u, l, at, k);
                }
            }
        }
    }
}
