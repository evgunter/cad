//! `turned <fixed|random|thin|poles> <seed> <count>`: generated bodies on sheets with
//! two poles (or one), one line a step with its volume, and one line a curved
//! face with what check 6 says of it turned. Two trees' lines are compared.
//! From the generators of PR 11362's two reviews.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, BooleanOp, BooleanResult, FaceKey, ValidationError};
type Solid = AtRestBody<f64>;
fn tol() -> Tol {
    Tol::witness()
}
fn rev(v: &[(f64, f64, f64)], r: Revolution<f64>) -> Solid {
    let v = v.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
    at_rest(&revolved_about_y(v, r, tol()), tol())
}
/// Name, solid, the sheet's singular points' heights.
fn stock(which: usize) -> (&'static str, Solid, Vec<f64>) {
    let f = Revolution::Full;
    match which {
        0 => (
            "ball",
            rev(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)], f),
            vec![1.0, -1.0],
        ),
        1 => {
            let b = (std::f64::consts::PI / 8.0).tan();
            (
                "ball2",
                rev(&[(0.0, -1.0, b), (1.0, 0.0, b), (0.0, 1.0, 0.0)], f),
                vec![1.0, -1.0],
            )
        }
        2 => (
            "lemon",
            rev(&[(0.0, -1.0, 0.6), (0.0, 1.0, 0.0)], f),
            vec![1.0, -1.0],
        ),
        3 => (
            "apple",
            rev(&[(0.0, -0.8, 1.3), (0.0, 0.8, 0.0)], f),
            vec![0.8, -0.8],
        ),
        4 => (
            "cone",
            rev(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (0.0, 1.0, 0.0)], f),
            vec![1.0],
        ),
        5 => (
            "twocone",
            rev(&[(0.0, -1.0, 0.0), (0.9, 0.1, 0.0), (0.0, 1.0, 0.0)], f),
            vec![1.0, -1.0],
        ),
        _ => (
            "ballup",
            rev(&[(0.0, 1.0, -1.0), (0.0, -1.0, 0.0)], f),
            vec![1.0, -1.0],
        ),
    }
}
fn prism(outline: Vec<(Point2<f64>, f64)>, y: [f64; 2]) -> Solid {
    let s = sketch_from_axes(
        Point3::new(0.0, y[0], 0.0),
        Vec3::unit_x(),
        -Vec3::unit_z(),
        tol(),
    );
    at_rest(
        &extruded(s, vec![bulge_loop(outline)], y[1] - y[0], tol()),
        tol(),
    )
}
fn sector(az: [f64; 2], y: [f64; 2], r: [f64; 2]) -> Solid {
    let at = |r: f64, d: f64| {
        let (s, c) = d.to_radians().sin_cos();
        (Point2::new(r * c, r * s), 0.0)
    };
    let n = ((az[1] - az[0]) / 60.0).ceil().max(1.0) as u32;
    let rim = (0..=n).map(|k| at(r[1], az[0] + (az[1] - az[0]) * f64::from(k) / f64::from(n)));
    let mut o = if r[0] > 0.0 {
        vec![at(r[0], az[1]), at(r[0], az[0])]
    } else {
        vec![at(0.0, 0.0)]
    };
    o.extend(rim);
    prism(o, y)
}
fn peg(az: f64, y: f64, r: f64) -> Solid {
    let (s, c) = az.to_radians().sin_cos();
    let along = Vec3::new(c, 0.0, -s);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let sk = sketch_from_axes(Point3::origin() + along * 0.1, up.cross(along), up, tol());
    at_rest(
        &extruded(
            sk,
            vec![bulge_loop(vec![
                (Point2::new(-r, y), 1.0),
                (Point2::new(r, y), 1.0),
            ])],
            3.0,
            tol(),
        ),
        tol(),
    )
}
/// A big box all on one side of the plane through (0, y, 0), leaning.
fn oblique(az: f64, lean: f64, y: f64) -> Solid {
    let (s, c) = az.to_radians().sin_cos();
    let (ls, lc) = lean.to_radians().sin_cos();
    let out = Vec3::new(c, 0.0, -s);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let n = out * lc + up * ls;
    let a = up * lc - out * ls;
    let b = n.cross(a);
    let sk = sketch_from_axes(Point3::new(0.0, y, 0.0), a, b, tol());
    let o = [(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)];
    let way = if n.dot(a.cross(b)) > 0.0 { 1.0 } else { -1.0 };
    let _ = way;
    at_rest(
        &extruded(
            sk,
            vec![bulge_loop(
                o.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
            )],
            5.0,
            tol(),
        ),
        tol(),
    )
}
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f64) / (1u64 << 31) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn n(&mut self, n: usize) -> usize {
        ((self.f() * n as f64) as usize).min(n - 1)
    }
}
fn tool(g: &mut Rng, h: f64) -> (String, Solid) {
    let seam = if g.f() < 0.5 {
        0.0
    } else {
        [180.0, 77.0, 203.0][g.n(3)]
    };
    let az = g.r(15.0, 345.0);
    let w = [20.0, 35.0, 90.0, 200.0][g.n(4)];
    match g.n(8) {
        0 | 1 => {
            let (y, r) = (g.r(-0.6, 0.6), g.r(0.05, 0.18));
            (
                format!("peg({seam},{y:.2},{r:.2})"),
                peg(seam + g.r(-2.0, 2.0), y, r),
            )
        }
        2 => {
            let (y, d) = (g.r(-0.5, 0.4), g.r(4.0, 14.0));
            (
                format!("slot({seam},{y:.2})"),
                sector([seam - d, seam + d * 0.7], [y, y + 0.15], [0.2, 3.0]),
            )
        }
        3 => (
            format!("wedge({az:.0},{w})"),
            sector([az, az + w], [-2.0, 2.0], [0.0, 3.0]),
        ),
        4 => (
            format!("up({az:.0},{w})"),
            sector([az, az + w], [0.5 * h, 2.0], [0.0, 3.0]),
        ),
        5 => (
            format!("low({az:.0},{w})"),
            sector([az, az + w], [-2.0, -0.4 * h], [0.0, 3.0]),
        ),
        6 => {
            let s = if g.f() < 0.5 { 1.0 } else { -1.0 };
            let y = if s > 0.0 {
                [0.3 * h, 2.0]
            } else {
                [-2.0, -0.3 * h]
            };
            (
                format!("petal({s},{az:.0},{w})"),
                sector([az, az + w], y, [0.0, 0.35]),
            )
        }
        _ => {
            let (l, s) = (g.r(20.0, 80.0), if g.f() < 0.5 { 1.0 } else { -1.0 });
            (
                format!("lean({az:.0},{l:.0},{s})"),
                oblique(az, s * l, s * h),
            )
        }
    }
}
fn op(o: BooleanOp, a: &Solid, b: &Solid) -> Result<Option<Solid>, String> {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        topo::boolean_op_with(o, a, b, topo::SweepStrategy::Realized, tol())
    }));
    match r {
        Err(_) => Err("PANIC".into()),
        Ok(Ok(BooleanResult::Body(o))) => Ok(Some(o.body)),
        Ok(Ok(BooleanResult::Empty)) => Ok(None),
        Ok(Err(e)) => Err(format!("{e}").chars().take(230).collect()),
    }
}
/// The face's cycles by their passes of each point, read apart from the PR.
fn passes(b: &topo::Body<f64>, f: FaceKey, poles: &[f64]) -> (Vec<Vec<usize>>, Vec<usize>) {
    let at = |h: topo::HalfEdgeKey, y: f64| {
        (b.half_edge_start_point(h).unwrap() - Point3::new(0.0, y, 0.0)).norm() < 1e-7
    };
    let c = topo::surface_boundary::surface_cycles(b, f).unwrap();
    let on = c
        .iter()
        .map(|c| {
            poles
                .iter()
                .map(|&y| c.iter().filter(|&&h| at(h, y)).count())
                .collect()
        })
        .collect();
    let all: Vec<_> = b
        .half_edges()
        .map(|(h, _)| h)
        .filter(|&h| b.face_of_half_edge(h) == Some(f))
        .collect();
    (
        on,
        poles
            .iter()
            .map(|&y| all.iter().filter(|&&h| at(h, y)).count())
            .collect(),
    )
}
/// Check 6's words on `f`, and whether anything at all is found.
fn said(b: &topo::Body<f64>, f: FaceKey) -> (Option<String>, bool, String) {
    match topo::validate_geometric(b, tol()) {
        Ok(_) => (None, true, String::new()),
        Err(es) => {
            let mut side = None;
            let mut rest = vec![];
            for e in &es {
                match e {
                    ValidationError::CurvedSenseInverted { face } if *face == f => {
                        side = Some("inverted".to_string())
                    }
                    ValidationError::CurvedSideUnread { face, why } if *face == f => {
                        side = Some(format!("{why:?}").chars().take(12).collect())
                    }
                    e => rest.push(
                        format!("{e:?}")
                            .split([' ', '{', '('])
                            .next()
                            .unwrap()
                            .to_string(),
                    ),
                }
            }
            rest.sort();
            rest.dedup();
            (side, false, rest.join("+"))
        }
    }
}
/// What check 6 says of each curved face of `b`, turned.
fn faces_turned(label: &str, b: &Solid, poles: &[f64]) {
    let faces: Vec<_> = b.faces().map(|(f, _)| f).collect();
    for (k, f) in faces.into_iter().enumerate() {
        let kind = match b.face_surface(f) {
            Ok(geom::Surface::Sphere { .. }) => "sphere",
            Ok(geom::Surface::Spindle { .. }) => "spindle",
            Ok(geom::Surface::Cone { .. }) => "cone",
            _ => continue,
        };
        let (on, all) = passes(b, f, poles);
        let Some(turned) = b.flipped_face_sense_for_tests(f, tol()) else {
            continue;
        };
        let lune = if on == [vec![1, 1]] { "lune" } else { "other" };
        let (side, whole, rest) = said(&turned, f);
        let v = side.unwrap_or_else(|| "SILENT".into());
        let whole = if whole { "PASSES".into() } else { rest };
        println!("{label}\tface {k} {kind} {lune} {on:?} corners {all:?}\t{v}\t{whole}");
    }
}
fn main() {
    let arg = |k: usize, d: u64| {
        std::env::args()
            .nth(k)
            .and_then(|a| a.parse().ok())
            .unwrap_or(d)
    };
    let what = std::env::args().nth(1).unwrap_or_default();
    let (seed, count) = (arg(2, 1), arg(3, 50));
    let mut scenes: Vec<(String, usize, Vec<(BooleanOp, String, Solid)>)> = vec![];
    use BooleanOp::{Intersect, Subtract, Union};
    if what == "fixed" {
        let s = |o, n: &str, t: Solid| (o, n.to_string(), t);
        let hole = || s(Subtract, "hole", peg(1.0, 0.1, 0.1));
        let hi = || s(Subtract, "hole-hi", peg(-1.0, 0.45, 0.08));
        let low = |a: f64| {
            s(
                Subtract,
                "low",
                sector([a, a + 30.0], [-2.0, -0.6], [0.0, 3.0]),
            )
        };
        let up = |a: f64| {
            s(
                Subtract,
                "up",
                sector([a, a + 30.0], [0.6, 2.0], [0.0, 3.0]),
            )
        };
        let wedge = |a: f64| {
            s(
                Subtract,
                "wedge",
                sector([a, a + 20.0], [-2.0, 2.0], [0.0, 3.0]),
            )
        };
        let addl = |a: f64| {
            s(
                Union,
                "+low",
                sector([a, a + 30.0], [-2.0, -0.6], [0.0, 3.0]),
            )
        };
        let addu = |a: f64| s(Union, "+up", sector([a, a + 30.0], [0.6, 2.0], [0.0, 3.0]));
        let pet = |y: [f64; 2], a: f64| s(Subtract, "petal", sector([a, a + 40.0], y, [0.0, 0.3]));
        let clear = || s(Subtract, "clear", peg(200.0, 0.1, 0.1));
        for on in [0usize, 1, 6, 2, 3, 5] {
            for (n, l) in [
                ("notch low", vec![hole(), low(60.0)]),
                ("notch up", vec![hole(), up(60.0)]),
                ("notch both", vec![hole(), up(60.0), low(200.0)]),
                ("notch low, two holes", vec![hole(), hi(), low(60.0)]),
                (
                    "notch both, two holes",
                    vec![hole(), hi(), up(60.0), low(100.0)],
                ),
                (
                    "notch both, no hole on the seam",
                    vec![clear(), up(60.0), low(100.0)],
                ),
                ("notch both, no hole", vec![up(60.0), low(100.0)]),
                ("notch then +", vec![hole(), up(30.0), addu(150.0)]),
                ("notch then + low", vec![hole(), low(30.0), addl(150.0)]),
                (
                    "2,2",
                    vec![hole(), up(30.0), low(30.0), addu(150.0), addl(150.0)],
                ),
                (
                    "2,2 no hole",
                    vec![up(30.0), low(30.0), addu(150.0), addl(150.0)],
                ),
                ("wedge, +", vec![hole(), wedge(30.0), addu(150.0)]),
                ("wedge, + low", vec![hole(), wedge(30.0), addl(150.0)]),
                (
                    "wedge, + both",
                    vec![hole(), wedge(30.0), addu(150.0), addl(200.0)],
                ),
                (
                    "wedge, petal low",
                    vec![hole(), wedge(60.0), pet([-2.0, -0.5], 200.0)],
                ),
                (
                    "wedge, petal up",
                    vec![hole(), wedge(60.0), pet([0.5, 2.0], 200.0)],
                ),
                (
                    "petal up, wedge",
                    vec![hole(), pet([0.5, 2.0], 200.0), wedge(60.0)],
                ),
                (
                    "lone lune",
                    vec![s(
                        Union,
                        "wedge",
                        sector([30.0, 120.0], [-2.0, 2.0], [0.0, 3.0]),
                    )],
                ),
                ("two wedges", vec![hole(), wedge(60.0), wedge(200.0)]),
                ("wedge clear", vec![hole(), clear(), wedge(60.0)]),
            ] {
                scenes.push((n.into(), on, l));
            }
        }
    }
    if what == "thin" {
        // Every remainder of the ball's face is `k` eps wide where it is widest.
        let s = |o, n: &str, t: Solid| (o, n.to_string(), t);
        for k in [10.5, 11.0, 12.0, 14.0, 16.0, 20.0, 24.0, 50.0, 100.0, 1e3, 1e5, 1e7] {
            let w = (k * tol().get().eps).to_degrees();
            let tools = || [[0.6, 2.0], [-2.0, -0.6], [-2.0, 2.0]].map(|y| sector([30.0, 30.0 + w], y, [0.0, 3.0]));
            if std::panic::catch_unwind(tools).is_err() {
                println!("{k} eps\tno such tool");
                continue;
            }
            let cut = |o, n: &str, a: f64, y| s(o, n, sector([a, a + w], y, [0.0, 3.0]));
            let (up, low, all) = ([0.6, 2.0], [-2.0, -0.6], [-2.0, 2.0]);
            let hole = || s(Subtract, "hole", peg(1.0, 0.1, 0.1));
            for (n, l) in [
                ("two at each", vec![
                    cut(Subtract, "up", 30.0, up), cut(Subtract, "low", 30.0, low),
                    cut(Subtract, "up", 150.0, up), cut(Subtract, "low", 150.0, low),
                ]),
                ("cut and built", vec![
                    cut(Subtract, "up", 30.0, up), cut(Subtract, "low", 30.0, low),
                    cut(Union, "up", 150.0, up), cut(Union, "low", 150.0, low),
                ]),
                ("one pole inside", vec![
                    hole(), cut(Subtract, "up", 30.0, up), cut(Subtract, "up", 150.0, up),
                ]),
                ("one pole inside, no hole", vec![
                    cut(Subtract, "up", 30.0, up), cut(Subtract, "up", 150.0, up),
                ]),
                ("a wedge, both built", vec![
                    cut(Subtract, "wedge", 30.0, all), cut(Union, "up", 150.0, up),
                    cut(Union, "low", 200.0, low),
                ]),
            ] {
                for on in [0, 6] {
                    scenes.push((format!("{n}, {k} eps"), on, l.clone()));
                }
            }
        }
    }
    if what == "poles" {
        // k corners at each pole by fins and notches in any numbers, square
        // holes and slots on the seam and off it, and leaning walls through a
        // pole; planar tools alone.
        for j in 0..count {
            let mut g = Rng(seed * 7919 + j);
            for _ in 0..7 {
                g.f();
            }
            let on = [0usize, 6, 1][g.n(3)];
            let mut l: Vec<(BooleanOp, String, Solid)> = vec![];
            let boxed = |az: f64, y: f64, w: f64, h: f64, turn: f64| {
                let (sa, ca) = az.to_radians().sin_cos();
                let n = Vec3::new(ca, 0.0, -sa);
                let east = Vec3::new(-sa, 0.0, -ca);
                let up = Vec3::new(0.0, 1.0, 0.0);
                let (st, ct) = turn.to_radians().sin_cos();
                let (a, b) = (up * ct + east * st, up * -st + east * ct);
                let (a, b) = if a.cross(b).dot(n) > 0.0 { (a, b) } else { (b, a) };
                let sk = sketch_from_axes(Point3::origin() + n * 0.2 + up * y, a, b, tol());
                let o = [(-h, -w), (h, -w), (h, w), (-h, w)].map(|(x, y)| (Point2::new(x, y), 0.0));
                at_rest(&extruded(sk, vec![bulge_loop(o.to_vec())], 3.0, tol()), tol())
            };
            let holes = g.n(3);
            let mut hole = |g: &mut Rng, l: &mut Vec<_>| {
                let az = if g.f() < 0.6 { 0.0 } else { g.r(20.0, 340.0) };
                let (y, w, h, t) = (g.r(-0.35, 0.35), g.r(0.02, 0.12), g.r(0.02, 0.12), g.r(0.0, 80.0));
                l.push((Subtract, format!("box({az:.0},{y:.2},{w:.2},{h:.2},{t:.0})"), boxed(az, y, w, h, t)));
            };
            let first = g.f() < 0.5;
            if first {
                for _ in 0..holes {
                    hole(&mut g, &mut l);
                }
            }
            let ups = g.n(4);
            let lows = if g.f() < 0.5 { ups } else { g.n(4) };
            let mut at = g.r(8.0, 20.0);
            let through = g.n(3) == 0;
            if through {
                let o = if g.f() < 0.5 { Subtract } else { Union };
                l.push((o, format!("wedge({at:.0})"), sector([at, at + 25.0], [-2.0, 2.0], [0.0, 3.0])));
                at += 32.0;
            }
            for (n, y, what) in [(ups, [0.6, 2.0], "up"), (lows, [-2.0, -0.6], "low")] {
                let mut a = at;
                for i in 0..n {
                    let w = g.r(12.0, 60.0);
                    // A second notch at a pole does not join.
                    let o = if i == 0 && !through && g.f() < 0.6 { Subtract } else { Union };
                    l.push((o, format!("{what}({a:.0},{w:.0})"), sector([a, a + w], y, [0.0, 3.0])));
                    a += w + g.r(8.0, 25.0);
                }
            }
            if g.f() < 0.25 {
                let (a, lean, s) = (g.r(20.0, 340.0), g.r(30.0, 75.0), if g.f() < 0.5 { 1.0 } else { -1.0 });
                l.insert(0, (Subtract, format!("lean({a:.0},{lean:.0},{s})"), oblique(a, s * lean, s)));
            }
            if !first {
                for _ in 0..holes {
                    hole(&mut g, &mut l);
                }
            }
            scenes.push((format!("P{seed}/{j}"), on, l));
        }
    }
    if what == "random" {
        for k in 0..count {
            let mut g = Rng(seed * 1000 + k);
            for _ in 0..5 {
                g.f();
            }
            let on = [0usize, 0, 0, 1, 2, 3, 4, 5, 6][g.n(9)];
            let h = stock(on).2[0];
            let n = 2 + g.n(3);
            let l = (0..n)
                .map(|i| {
                    let (name, t) = tool(&mut g, h);
                    let o = if i == 0 || g.f() < 0.65 {
                        Subtract
                    } else if g.f() < 0.75 {
                        Union
                    } else {
                        Intersect
                    };
                    (o, name, t)
                })
                .collect();
            scenes.push((format!("#{seed}/{k}"), on, l));
        }
    }
    let vol = |b: &Solid| topo::test_support::pinned_volume("x", b, tol()).volume;
    let mut seen = std::collections::BTreeSet::new();
    for (n, on, l) in scenes {
        let (name, mut a, poles) = stock(on);
        let mut label = format!("{name} [{n}]");
        for (o, t, b) in l {
            let sign = match o {
                Subtract => "-",
                Union => "+",
                _ => "&",
            };
            label = format!("{label} {sign}{t}");
            // A scene that another's first steps made is asked once.
            let new = seen.insert(label.replace(&format!("[{n}] "), ""));
            let c = match op(o, &a, &b) {
                Ok(Some(c)) => c,
                Ok(None) => {
                    if new {
                        println!("{label}\tstep\tempty");
                    }
                    break;
                }
                Err(e) => {
                    if new {
                        println!("{label}\tstep\trefused\t{e}");
                    }
                    break;
                }
            };
            if new {
                println!("{label}\tstep\tbuilt\t{:.9}", vol(&c));
                faces_turned(&label, &c, &poles);
            }
            a = c;
        }
    }
}
