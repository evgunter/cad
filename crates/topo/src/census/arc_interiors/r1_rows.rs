//! Probes of review R1 on PR 10814.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use super::*;

type V2 = (f64, f64);

/// A curve leaving `q` at angle `th` in the frame, turning left at `k`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leaf {
    th: f64,
    k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// Material counterclockwise from `from` to `to`; `whole` where the two
    /// leave one way and it is all but the horn.
    Corner { from: Leaf, to: Leaf },
    /// Material to the left of a curve that runs by.
    Edge(Leaf),
}

fn at(q: Point3<f64>, (x, y): V2) -> Point3<f64> {
    let (_, _, u, v) = frame();
    q + u * x + v * y
}

fn dir(th: f64) -> Vec3<f64> {
    let (_, _, u, v) = frame();
    u * th.cos() + v * th.sin()
}

impl Leaf {
    fn len(self) -> f64 {
        if self.k == 0.0 { 0.3 } else { (0.8 / self.k.abs()).min(0.3) }
    }
    /// The carrier run away from `q` (`out`) or towards it, over
    /// `[-before, len]` of length from `q`.
    fn carrier(self, q: Point3<f64>, out: bool, before: f64) -> (Curve3<f64>, (f64, f64)) {
        let (_, n, ..) = frame();
        let len = self.len();
        if self.k == 0.0 {
            let d = if out { dir(self.th) } else { -dir(self.th) };
            let c = Curve3::line(q, geom_core::UnitVec3::squared(d));
            return (c, if out { (-before, len) } else { (-len, before) });
        }
        let r = 1.0 / self.k.abs();
        let left = dir(self.th + 0.5 * PI);
        let center = q + left * (1.0 / self.k);
        let turn = if (self.k > 0.0) == out { n } else { -n };
        let x = (q - center).normalize();
        let c = Curve3::circle(center, turn, geom_core::Size::fixture(r), x);
        (c, if out { (-before / r, len / r) } else { (-len / r, before / r) })
    }
    /// The angle from `q` at which it passes the distance `rho`.
    fn angle(self, rho: f64) -> f64 {
        self.th + (0.5 * rho * self.k).asin()
    }
}

/// `add_two_arcs`' own way, for any carriers.
fn add_two(body: &mut Body<f64>, arcs: [(Curve3<f64>, (f64, f64)); 2]) -> FaceKey {
    super::arc_end_rows::add_two_arcs(body, arcs)
}

impl Shape {
    fn add(self, body: &mut Body<f64>, q: Point3<f64>) -> (FaceKey, FaceContainment) {
        match self {
            Shape::Corner { from, to } => {
                let f = add_two(body, [to.carrier(q, false, 0.0), from.carrier(q, true, 0.0)]);
                let eps = Tol::witness().eps();
                let v = face_vertices(body, f)
                    .into_iter()
                    .find(|&v| (*body.get_point(body.vertices[v].point).unwrap() - q).norm() < 1e-2 * eps)
                    .unwrap();
                (f, FaceContainment::OnVertex(v))
            }
            Shape::Edge(l) => {
                let by = l.carrier(q, true, l.len());
                let end = by.0.eval(by.1.1);
                let away = Curve3::line(end, geom_core::UnitVec3::squared(dir(l.th + 0.5 * PI + 0.3)));
                let f = add_two(body, [by, (away, (0.0, 0.4))]);
                let eps = Tol::witness().eps();
                let e = body
                    .proven_face(f)
                    .edge_set()
                    .into_iter()
                    .find(|&e| {
                        let c = body.proven_edge(e).certified().unwrap();
                        (c.mid_point() - q).norm() < 1e-2 * eps
                    })
                    .unwrap();
                (f, FaceContainment::OnEdge(e))
            }
        }
    }
    /// Its two sides at the distance `rho`, and which turn it is: the sweep
    /// from the first to the second, a horn's thinner than nothing as nothing.
    fn sweep(self, rho: f64, thin: Option<bool>) -> (f64, f64) {
        match self {
            Shape::Edge(l) => {
                let a = l.angle(rho);
                let b = Leaf { th: l.th + PI, k: -l.k }.angle(rho);
                (a, (b - a).rem_euclid(2.0 * PI))
            }
            Shape::Corner { from, to } => {
                let (a, b) = (from.angle(rho), to.angle(rho));
                let s = (b - a).rem_euclid(2.0 * PI);
                let s = match thin {
                    Some(true) if s > PI => 0.0,
                    Some(false) if s < PI => 2.0 * PI,
                    _ => s,
                };
                (a, s)
            }
        }
    }
    fn radius(self) -> f64 {
        let r = |l: Leaf| if l.k == 0.0 { 1.0 } else { 1.0 / l.k.abs() };
        match self {
            Shape::Corner { from, to } => r(from).min(r(to)),
            Shape::Edge(l) => r(l),
        }
    }
    /// Whether it is a horn (`Some(true)`), all but one, or a plain corner:
    /// from the turn well out.
    fn thin(self) -> Option<bool> {
        let Shape::Corner { from, to } = self else { return None };
        let near = |x: f64| (x + PI).rem_euclid(2.0 * PI) - PI;
        if near(to.th - from.th).abs() > 1e-2 {
            return None;
        }
        let rho = 0.5 * self.radius().min(0.2);
        Some(near(to.angle(rho) - from.angle(rho)) > 0.0)
    }
}

/// The widest common sweep of the two at `rho`, as a length.
fn common(x: Shape, y: Shape, rho: f64) -> f64 {
    let ((a, s), (b, t)) = (x.sweep(rho, x.thin()), y.sweep(rho, y.thin()));
    let off = (b - a).rem_euclid(2.0 * PI);
    // y's sweep is [off, off + t] in x's own frame, and a turn less.
    let one = (s.min(off + t) - off).max(0.0);
    let two = (s.min(off + t - 2.0 * PI)).max(0.0);
    one.max(two) * rho
}

/// Whether the two share material by `q`: `None` where the distances
/// disagree, or a shape's own two sides cross deeper than the band.
fn truth(x: Shape, y: Shape) -> Option<bool> {
    let eps = Tol::witness().eps();
    let top = 0.5 * x.radius().min(y.radius()).min(0.1);
    for s in [x, y] {
        let Shape::Corner { from, to } = s else { continue };
        let near = |x: f64| (x + PI).rem_euclid(2.0 * PI) - PI;
        let turn = |rho: f64| near(to.angle(rho) - from.angle(rho));
        let last = turn(top);
        let mut rho = eps;
        while rho < top {
            let t = turn(rho);
            if t.abs() < 0.5 * PI && t.signum() != last.signum() && t.abs() * rho > 0.9 * eps {
                return None;
            }
            rho *= 1.15;
        }
    }
    let mut rho = eps;
    let (mut most, mut held) = (0.0f64, true);
    while rho < top {
        let one = common(x, y, rho);
        most = most.max(one);
        if rho > 0.02 * top.max(1e-3) {
            held &= one > 20.0 * eps;
        }
        rho *= 1.15;
    }
    if most < 1.2 * eps {
        Some(false)
    } else if held && common(x, y, 0.5 * top) < common(x, y, 0.9 * top) && early(x, y) {
        Some(true)
    } else {
        None
    }
}

/// Whether the common sweep by `q` is not one that opens only further out:
/// from three hundred bands on it grows without a gap.
fn early(x: Shape, y: Shape) -> bool {
    let eps = Tol::witness().eps();
    let top = 0.5 * x.radius().min(y.radius()).min(0.1);
    // Where a quadratic or a linear opening has passed the band's gap.
    let bend = [x, y].map(|s| 1.0 / s.radius().max(1e-9)).iter().fold(0.5, |a: f64, &b| a.max(b));
    let mut rho = 40.0 * (eps / bend).sqrt() + 1e3 * eps;
    while rho < top {
        if common(x, y, rho) < 3.0 * eps {
            return false;
        }
        rho *= 1.15;
    }
    true
}

fn read(x: Shape, y: Shape, shift: V2) -> [Result<bool, ConesUnread>; 2] {
    read_as(x, y, shift, Angles::Asked)
}

fn read_as(x: Shape, y: Shape, shift: V2, angles: Angles) -> [Result<bool, ConesUnread>; 2] {
    let (c, _, _, v) = frame();
    let q = c + v;
    let mut body = Body::<f64>::new();
    let fx = x.add(&mut body, q);
    let fy = y.add(&mut body, at(q, shift));
    let geo = snapshot(&body);
    [[fx, fy], [fy, fx]].map(|pair| {
        let axis = crate::face_normal::face_outward_normal(&body, pair[0].0).unwrap().vec();
        cones_meet(&body, &geo, pair, (q, angles), axis, Facing::Same, band(), &mut Vec::new())
    })
}

/// A horn whose corner is off the extremum, and a line by it that its outer
/// arc touches from outside.
#[test]
fn r1_a_horn_off_its_extremum_by_a_line_that_kisses_it() {
    let eps = Tol::witness().eps();
    let (k1, k2) = (1.0, 2.5);
    let x = (2.0 * 0.9 * eps / (k2 - k1) as f64).sqrt();
    let horn = Shape::Corner { from: Leaf { th: k2 * x, k: -k2 }, to: Leaf { th: k1 * x, k: -k1 } };
    for m in [1.05, 1.2, 1.5, 1.8, 2.1, 2.4] {
        let line = Shape::Edge(Leaf { th: m * x, k: 0.0 });
        let (c, _, _, v) = frame();
        let q = c + v;
        let mut body = Body::<f64>::new();
        let (fh, at_h) = horn.add(&mut body, q);
        let (fl, at_l) = line.add(&mut body, q);
        let geo = snapshot(&body);
        let FaceContainment::OnVertex(tip) = at_h else { unreachable!() };
        for pair in [(fh, fl), (fl, fh)] {
            let mut errors = Vec::new();
            let cells = (EntityId::Vertex(tip), EntityId::Face(fl));
            let closure = in_overlap_closure(&body, &geo, pair, cells, Spot::Corner(q), band(), &mut errors);
            let pass = super::arc_end_rows::vertex_pass_answers(&body, pair, tip, at_l);
            let faces = face_interiors_meet(&body, &geo, pair.0, pair.1, Facing::Same, band());
            println!("m {m}: truth {:?}; cones {:?} (by tangents {:?}) closure {closure:?} pass {pass:?} faces {faces:?}",
                truth(horn, line), read(horn, line, (0.0, 0.0)), read_as(horn, line, (0.0, 0.0), Angles::Decided));
        }
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, n: usize) -> usize {
        (self.f() * n as f64) as usize
    }
    fn k(&mut self, small: f64) -> f64 {
        if self.f() < 0.25 {
            return 0.0;
        }
        let r = small * (2.0 / small).powf(self.f());
        if self.f() < 0.5 { 1.0 / r } else { -1.0 / r }
    }
}

/// Random corners and edges at one point, most of whose sides leave along one
/// line, one way or the other, within a few arcs' angle.
#[test]
fn r1_survey() {
    let eps = Tol::witness().eps();
    let n: usize = std::env::var("R1_N").map_or(20_000, |s| s.parse().unwrap());
    let seed: u64 = std::env::var("R1_SEED").map_or(1, |s| s.parse().unwrap());
    let small: f64 = std::env::var("R1_SMALL").map_or(1e-3, |s| s.parse().unwrap());
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (seed * 7919));
    // [truth][answer]; answers false, true, undecided, escalated, unbuilt
    let mut table = std::collections::BTreeMap::<(String, bool, String), usize>::new();
    let mut shown = 0;
    let mut last = None;
    for _ in 0..n {
        let scale = (2.0 * eps).sqrt();
        let mut leaf = |rng: &mut Rng, base: f64| {
            let k = rng.k(small);
            let bend = k.abs().max(0.5);
            Leaf { th: base + (2.0 * rng.f() - 1.0) * scale * bend.sqrt() * [0.0, 1.0, 3.0][rng.of(3)], k }
        };
        let mut shape = |rng: &mut Rng| {
            let mut base = |rng: &mut Rng| match rng.of(5) {
                0 | 1 => 0.0,
                2 | 3 => PI,
                _ => 2.0 * PI * rng.f(),
            };
            if rng.f() < 0.35 {
                let b = base(rng);
                Shape::Edge(leaf(rng, b))
            } else {
                let (a, b) = (base(rng), base(rng));
                Shape::Corner { from: leaf(rng, a), to: leaf(rng, b) }
            }
        };
        let (x, y) = (shape(&mut rng), shape(&mut rng));
        let Some(want) = truth(x, y) else { continue };
        let made = std::panic::catch_unwind(|| [Angles::Asked, Angles::Decided].map(|a| read_as(x, y, (0.0, 0.0), a)));
        let Ok([got, old]) = made else {
            *table.entry(("panic".into(), want, String::new())).or_default() += 1;
            continue;
        };
        let name = |s: Shape| match (s, s.thin()) {
            (Shape::Edge(_), _) => "edge",
            (_, None) => "corner",
            (_, Some(true)) => "horn",
            (_, Some(false)) => "allbut",
        };
        let mut names = [name(x), name(y)];
        names.sort();
        for (g, o) in got.into_iter().zip(old) {
            let word = |g: Result<bool, ConesUnread>| match g { Ok(g) if g == want => "right", Ok(_) => "WRONG", Err(ConesUnread::Escalated) => "esc", Err(_) => "unread" };
            let key = (names.join("/"), want, format!("now {} was {}", word(g), word(o)));
            *table.entry(key).or_default() += 1;
            if g.is_ok_and(|g| g != want) && shown < 24 && last != Some((x, y)) {
                last = Some((x, y));
                shown += 1;
                println!("WRONG want {want} now {got:?} was {old:?} {}\n   {x:?}\n   {y:?}", names.join("/"));
            }
        }
    }
    for (k, n) in table {
        println!("{k:?} {n}");
    }
}

fn say(a: &touch_arc::About<f64>) -> &'static str {
    match a {
        touch_arc::About::Tangents => "tangents",
        touch_arc::About::Touch(_) => "touch",
        touch_arc::About::Along(_) => "along",
        touch_arc::About::Undecided => "undecided",
    }
}

/// Short arcs of large circles in planes tilted within the band over the arcs.
#[test]
fn r1_large_circles_tilted_in_band() {
    let eps = Tol::witness().eps();
    let (c, n, u, v) = frame();
    let mut table = std::collections::BTreeMap::<(String, String), usize>::new();
    let mut rng = Rng(77);
    for _ in 0..4000 {
        let len = 10f64.powf(-2.0 + 1.5 * rng.f());
        let most: f64 = std::env::var("R1_TILT").map_or(0.5, |s| s.parse().unwrap());
        let tilt = most * eps / len * rng.f();
        let (ra, rb) = (len * 10f64.powf(3.0 * rng.f()), len * 10f64.powf(3.0 * rng.f()));
        let kiss = rng.f() < 0.5;
        let (ka, kb) = (-1.0 / ra, if kiss { 1.0 / rb } else { -1.0 / rb });
        let bend = (ka - kb).abs();
        let arc = (2.0 * 0.9 * eps / bend).sqrt();
        if arc > 0.3 * len {
            continue;
        }
        let x = arc * (2.0 * rng.f() - 1.0);
        let about_axis = if rng.f() < 0.5 { u } else { v };
        let q = c + v;
        // b touches a at q + x along u; a circle about n, b about the tilted normal.
        let a = Curve3::circle(q - v * ra, n, geom_core::Size::fixture(ra), v);
        let nb = (n + about_axis.cross(n) * tilt).normalize();
        let up = nb.cross(u).normalize();
        let foot = q;
        let cb = if kiss { foot + up * rb } else { foot - up * rb };
        let b = Curve3::circle(cb, nb, geom_core::Size::fixture(rb), if kiss { -up } else { up });
        // the end: x along
        let ta = -x / ra;
        let tb = if kiss { x / rb } else { -x / rb };
        let gap = (a.eval(ta) - b.eval(tb)).norm();
        if gap > eps {
            continue;
        }
        let on = |curve: &Curve3<f64>, at: f64, r: f64| touch_arc::Course { curve: curve.clone(), span: (at, at + len / r), at };
        let (x1, y1) = (on(&a, ta, ra), on(&b, tb, rb));
        let got = say(&touch_arc::about(&x1, &y1, band()));
        let size = (ra.max(rb) / len).log10().floor();
        let off = if x.abs() < 0.3 * arc { "near" } else { "off" };
        *table.entry((format!("R/L 1e{size} {off} kiss {kiss}"), got.into())).or_default() += 1;
    }
    for (k, n) in table {
        println!("{k:?} {n}");
    }
}

/// An ellipse that touches a circle at one place and stands by it, or crosses
/// it shallowly, at the place across: what is said there.
#[test]
fn r1_a_touch_does_not_answer_for_a_place_across() {
    let eps = Tol::witness().eps();
    let (c, n, u, v) = frame();
    let mut rng = Rng(5);
    let mut table = std::collections::BTreeMap::<(String, String), usize>::new();
    let size = geom_core::Size::fixture;
    for _ in 0..3000 {
        let r = 10f64.powf(-3.0 + 3.0 * rng.f());
        let b = r * 0.999;
        let a = r * (1.05 + 3.0 * rng.f());
        // An ellipse about c of semi-axes a (u), b (v); a circle touching at the top and deeper
        // at the bottom by d ε.
        let d = 60.0 * rng.f() - 10.0;
        let rc = b + 0.5 * d * eps;
        let e = Curve3::ellipse(c, n, size(a), size(b), u).unwrap();
        let o = Curve3::circle(c - v * (0.5 * d * eps), n, size(rc), u);
        let bend = (1.0 / rc - b / (a * a)).abs();
        if d < 0.0 {
            continue;
        }
        // Where they cross by the bottom.
        let x = (2.0 * d * eps / bend).sqrt();
        let te = -0.5 * PI + (x / a).asin();
        let to = -0.5 * PI + (x / rc).asin();
        let gap = (e.eval(te) - o.eval(to)).norm();
        let on = |curve: &Curve3<f64>, at: f64| touch_arc::Course { curve: curve.clone(), span: (at - 0.5, at), at };
        for (p, q) in [(on(&e, te), on(&o, to)), (on(&o, to), on(&e, te))] {
            let got = say(&touch_arc::about(&p, &q, band()));
            *table.entry((format!("depth {:>3} gap {}", (d / 5.0).floor() * 5.0, gap < eps), got.into())).or_default() += 1;
        }
    }
    for (k, n) in table {
        println!("{k:?} {n}");
    }
}

/// The overlap door on the survey's shapes, as it reads now and as it read
/// before the carriers were asked.
#[test]
fn r1_overlap_door() {
    let n: usize = std::env::var("R1_N").map_or(4_000, |s| s.parse().unwrap());
    let eps = Tol::witness().eps();
    let mut rng = Rng(0xABCDEF);
    let (c, _, _, v) = frame();
    let q = c + v;
    let mut table = std::collections::BTreeMap::<(Option<bool>, String), usize>::new();
    let mut shown = 0;
    for _ in 0..n {
        let scale = (2.0 * eps).sqrt();
        let k = |rng: &mut Rng| rng.k(1e-3);
        let a = Shape::Edge(Leaf { th: 0.0, k: k(&mut rng) });
        let kb = k(&mut rng);
        let bend = kb.abs().max(0.5);
        let th = PI * rng.of(2) as f64 + (2.0 * rng.f() - 1.0) * scale * bend.sqrt() * [0.0, 1.0, 3.0][rng.of(3)];
        let near = Leaf { th, k: kb };
        let far = Leaf { th: th + 0.4 + 5.0 * rng.f(), k: 0.0 };
        let b = match rng.of(3) {
            0 => Shape::Edge(near),
            1 => Shape::Corner { from: near, to: far },
            _ => Shape::Corner { from: far, to: near },
        };
        let want = truth(a, b);
        let made = std::panic::catch_unwind(|| {
            let (mut x, mut y) = (Body::<f64>::new(), Body::<f64>::new());
            let (fx, _) = a.add(&mut x, q);
            let (fy, _) = b.add(&mut y, q);
            [false, true].map(|old| {
                touch_arc::R1_OLD.store(old, core::sync::atomic::Ordering::Relaxed);
                [((&x, fx), (&y, fy)), ((&y, fy), (&x, fx))].map(|(p, q)| crate::overlap(p, q, band()).map_err(|e| format!("{e:?}").chars().take(60).collect::<String>()))
            })
        });
        touch_arc::R1_OLD.store(false, core::sync::atomic::Ordering::Relaxed);
        let Ok([now, was]) = made else {
            *table.entry((want, "panic".into())).or_default() += 1;
            continue;
        };
        for (g, o) in now.into_iter().zip(was) {
            let word = |g: &Result<bool, String>| match g { Ok(g) => format!("{g}"), Err(_) => "unread".into() };
            let key = (want, format!("now {} was {}", word(&g), word(&o)));
            *table.entry(key).or_default() += 1;
            if g != o && shown < 8 {
                shown += 1;
                println!("MOVED want {want:?} now {g:?} was {o:?}\n   {a:?}\n   {b:?}");
            }
        }
    }
    for (k, n) in table {
        println!("{k:?} {n}");
    }
}

/// What two circles do about a point over a box of poses, against the box's
/// members: a box may leave it undecided, and never answers otherwise.
#[test]
fn r1_a_box_answers_as_its_members() {
    use geom_core::Interval;
    let eps = Tol::witness().eps();
    let mut rng = Rng(31337);
    let mut table = std::collections::BTreeMap::<(i32, String), usize>::new();
    // Circle centre height `y`, radius `r`, axis up or down.
    fn circle<T: geom_core::Real>(y: T, r: f64, up: bool) -> Curve3<T> {
        let f = T::from_f64;
        let axis = Vec3::new(T::zero(), T::zero(), f(if up { 1.0 } else { -1.0 }));
        let x = Vec3::new(T::one(), T::zero(), T::zero());
        Curve3::circle(Point3::new(T::zero(), y, T::zero()), axis, geom_core::Size::fixture(f(r)), x)
    }
    let side = |a: &touch_arc::About<f64>| match a {
        touch_arc::About::Touch(p) => format!("touch {:?} {:?}", p.of_first, p.of_second),
        a => say(a).to_string(),
    };
    for _ in 0..1500 {
        let r = 10f64.powf(-2.0 + 1.9 * rng.f());
        let kiss = rng.f() < 0.5;
        let bend = if kiss { 1.0 / r + 1.0 } else { 1.0 / r - 1.0 };
        let reach = (2.0 * eps / bend).sqrt();
        let x = reach * 4.0 * (2.0 * rng.f() - 1.0);
        let (y0, touch) = if kiss { (1.0 + r, 1.5 * PI) } else { (1.0 - r, 0.5 * PI) };
        let dy = 0.4 * eps * (2.0 * rng.f() - 1.0);
        let w = 10f64.powi(-(rng.of(5) as i32)); // of an arc, and of eps
        let (s, t) = (0.5 * PI - x, touch + if kiss { x / r } else { -x / r });
        let member = |rng: &mut Rng, first: bool| {
            let j = |rng: &mut Rng| if first { 0.0 } else { 2.0 * rng.f() - 1.0 };
            let (ds, dt, d) = (j(rng), j(rng), j(rng));
            let a = touch_arc::Course { curve: circle(0.0, 1.0, true), span: (s - 0.5, s + ds * w * reach), at: s + ds * w * reach };
            let b = touch_arc::Course {
                curve: circle(y0 + dy + 0.1 * d * w * eps, r, true),
                span: (t + dt * w * reach / r, t + 0.5),
                at: t + dt * w * reach / r,
            };
            side(&touch_arc::about(&a, &b, band()))
        };
        let iv = |m: f64, h: f64| Interval::from_bounds(m - h, m + h);
        let (sa, tb) = (iv(s, w * reach), iv(t, w * reach / r));
        let a = touch_arc::Course { curve: circle(Interval::from_f64(0.0), 1.0, true), span: (iv(s - 0.5, 0.0), sa), at: sa };
        let b = touch_arc::Course { curve: circle(iv(y0 + dy, 0.1 * w * eps), r, true), span: (tb, iv(t + 0.5, 0.0)), at: tb };
        let boxed = match touch_arc::about(&a, &b, band()) {
            touch_arc::About::Touch(p) => format!("touch {:?} {:?}", p.of_first, p.of_second),
            touch_arc::About::Tangents => "tangents".into(),
            touch_arc::About::Along(_) => "along".into(),
            touch_arc::About::Undecided => "undecided".into(),
        };
        let members: std::collections::BTreeSet<_> = (0..12).map(|i| member(&mut rng, i == 0)).collect();
        let key = if boxed == "undecided" {
            "box undecided"
        } else if members.iter().all(|m| *m == boxed) {
            "box agrees"
        } else if members.iter().any(|m| *m != boxed && m != "undecided") {
            println!("DISAGREE w {w} box {boxed} members {members:?} x/reach {} r {r} kiss {kiss}", x / reach);
            "box DISAGREES"
        } else {
            "box answers, a member is undecided"
        };
        *table.entry((w.log10().round() as i32, key.to_string())).or_default() += 1;
    }
    for (k, n) in table {
        println!("{k:?} {n}");
    }
}

/// The overlap door at a middle beside a split in the arc.
#[test]
fn r1_overlap_beside_a_split() {
    let eps = Tol::witness().eps();
    let (c, n, u, v) = frame();
    let size = geom_core::Size::fixture;
    let mut rng = Rng(99);
    let mut table = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..1200 {
        let r = 10f64.powf(-2.0 + 1.9 * rng.f());
        let share = rng.f() < 0.5;
        let (up, touch, bend) = if share { (1.0 - r, 0.5 * PI, 1.0 / r - 1.0) } else { (1.0 + r, 1.5 * PI, 1.0 / r + 1.0) };
        let arc = (2.0 * 0.9 * eps / bend).sqrt();
        let (split, middle) = (6.0 * rng.f() - 3.0, 6.0 * rng.f() - 3.0);
        let unit = Curve3::circle(c, n, size(1.0), u);
        let at = 0.5 * PI - split * arc;
        let (mut x, mut y) = (Body::<f64>::new(), Body::<f64>::new());
        let fx = add_two(&mut x, [(unit.clone(), (0.3, at)), (unit, (at, PI - 0.3))]);
        let mid = touch + (touch.sin() * -middle * arc) / r;
        let fy = add_piece(&mut y, c + v * up, r, (mid - 1.2, mid + 1.2));
        let out = [false, true].map(|old| {
            touch_arc::R1_OLD.store(old, core::sync::atomic::Ordering::Relaxed);
            [((&x, fx), (&y, fy)), ((&y, fy), (&x, fx))].map(|(p, q)| crate::overlap(p, q, band()).ok())
        });
        touch_arc::R1_OLD.store(false, core::sync::atomic::Ordering::Relaxed);
        for (g, o) in out[0].into_iter().zip(out[1]) {
            let place = if split.abs() < 1.05 && middle.abs() < 1.05 { "in band" } else { "past" };
            *table.entry(format!("share {share} {place}: now {g:?} was {o:?}")).or_default() += 1;
        }
    }
    for (k, n) in table {
        println!("{k} {n}");
    }
}
