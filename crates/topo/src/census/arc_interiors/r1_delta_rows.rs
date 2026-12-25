//! Probes of review R1 on PR 10814's fix pass. They print and do not assert.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use std::collections::BTreeMap;

use super::*;

/// A curve leaving `q` at angle `th`, turning left at `k`, for a length.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leaf {
    th: f64,
    k: f64,
    len: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Corner(Leaf, Leaf),
    Edge(Leaf),
}

fn dir(th: f64) -> Vec3<f64> {
    let (_, _, u, v) = frame();
    u * th.cos() + v * th.sin()
}

fn eps() -> f64 {
    Tol::witness().eps()
}

fn full(k: f64) -> f64 {
    if k == 0.0 { 0.3 } else { (0.8 / k.abs()).min(0.3) }
}

fn leaf(th: f64, k: f64) -> Leaf {
    Leaf { th, k, len: full(k) }
}

impl Leaf {
    fn carrier(self, q: Point3<f64>, out: bool, before: f64) -> (Curve3<f64>, (f64, f64)) {
        let (_, n, ..) = frame();
        let len = self.len;
        if self.k == 0.0 {
            let d = if out { dir(self.th) } else { -dir(self.th) };
            let c = Curve3::line(q, geom_core::UnitVec3::squared(d));
            return (c, if out { (-before, len) } else { (-len, before) });
        }
        let r = 1.0 / self.k.abs();
        let center = q + dir(self.th + 0.5 * PI) * (1.0 / self.k);
        let turn = if (self.k > 0.0) == out { n } else { -n };
        let x = (q - center).normalize();
        let c = Curve3::circle(center, turn, geom_core::Size::fixture(r), x);
        (c, if out { (-before / r, len / r) } else { (-len / r, before / r) })
    }
    fn angle(self, rho: f64) -> f64 {
        self.th + (0.5 * rho * self.k).clamp(-1.0, 1.0).asin()
    }
}

impl Shape {
    fn rays(self) -> [Leaf; 2] {
        match self {
            Shape::Corner(a, b) => [a, b],
            Shape::Edge(l) => [l, Leaf { th: l.th + PI, k: -l.k, len: l.len }],
        }
    }
    fn add(self, body: &mut Body<f64>, q: Point3<f64>) -> (FaceKey, FaceContainment) {
        let add = super::arc_end_rows::add_two_arcs;
        match self {
            Shape::Corner(from, to) => {
                let f = add(body, [to.carrier(q, false, 0.0), from.carrier(q, true, 0.0)]);
                let v = face_vertices(body, f)
                    .into_iter()
                    .find(|&v| (*body.get_point(body.vertices[v].point).unwrap() - q).norm() < 1e-2 * eps())
                    .unwrap();
                (f, FaceContainment::OnVertex(v))
            }
            Shape::Edge(l) => {
                let by = l.carrier(q, true, l.len);
                let end = by.0.eval(by.1.1);
                let away = Curve3::line(end, geom_core::UnitVec3::squared(dir(l.th + 0.5 * PI + 0.3)));
                let f = add(body, [by, (away, (0.0, 0.4))]);
                let e = body
                    .proven_face(f)
                    .edge_set()
                    .into_iter()
                    .find(|&e| (body.proven_edge(e).certified().unwrap().mid_point() - q).norm() < 1e-2 * eps())
                    .unwrap();
                (f, FaceContainment::OnEdge(e))
            }
        }
    }
}

fn wrap(x: f64) -> f64 {
    (x + PI).rem_euclid(2.0 * PI) - PI
}

/// What two rays do while both run, by their distance at every radius.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pair {
    Tie,
    Side(f64, f64),
    Gap,
}

/// The direction from the point in which `l`, moved by `o`, passes `rho`.
fn seen_at(l: Leaf, o: [f64; 2], rho: f64) -> f64 {
    let t = l.angle(rho);
    (rho * t.sin() + o[1]).atan2(rho * t.cos() + o[0])
}

fn pair(a: Leaf, b: Leaf) -> Pair {
    pair_off((a, [0.0; 2]), (b, [0.0; 2]), 0.8)
}

/// [`pair`], each moved, what they do the other way first forgiven to `lens` ε.
fn pair_off((a, oa): (Leaf, [f64; 2]), (b, ob): (Leaf, [f64; 2]), lens: f64) -> Pair {
    let top = a.len.min(b.len);
    let mut rho = 0.5 * eps();
    let (mut most, mut before) = (0.0f64, [0.0f64; 2]);
    loop {
        let r = rho.min(top);
        let d = wrap(seen_at(b, ob, r) - seen_at(a, oa, r));
        let off = 2.0 * r * (0.5 * d.abs()).sin();
        most = most.max(off);
        if off > 10.5 * eps() {
            // What it did on the other side before, in the band.
            return if before[usize::from(d < 0.0)] > lens * eps() { Pair::Gap } else { Pair::Side(d.signum(), r) };
        }
        let side = &mut before[usize::from(d > 0.0)];
        *side = side.max(off);
        if r >= top {
            break;
        }
        rho *= 1.05;
    }
    if most < 0.9 * eps() { Pair::Tie } else { Pair::Gap }
}

/// Whether the two share material by the point: `None` where a pair is in
/// the band's gap, or no one radius shows every pair as it first parts.
fn truth(x: Shape, y: Shape) -> Option<bool> {
    truth_off(x, y, [0.0; 2], 0.8)
}

/// [`truth`] with the second moved by `o`.
fn truth_off(x: Shape, y: Shape, o: [f64; 2], lens: f64) -> Option<bool> {
    let half = [0.5 * o[0], 0.5 * o[1]];
    let offs = [half.map(|h| -h), half.map(|h| -h), half, half];
    let ([a, b], [c, d]) = (x.rays(), y.rays());
    let rays = [a, b, c, d];
    let mut class = [0, 1, 2, 3];
    let mut at = 0.0f64;
    let mut pairs = Vec::new();
    for i in 0..4 {
        for j in i + 1..4 {
            // One edge's own two halves.
            let same = matches!((x, y, i, j), (Shape::Edge(_), _, 0, 1) | (_, Shape::Edge(_), 2, 3));
            match pair_off((rays[i], offs[i]), (rays[j], offs[j]), lens) {
                _ if same => {}
                Pair::Gap => return None,
                Pair::Tie => {
                    let (one, other) = (class[i], class[j]);
                    class.iter_mut().filter(|c| **c == other).for_each(|c| *c = one);
                }
                Pair::Side(way, r) => {
                    at = at.max(r);
                    pairs.push((i, j, way));
                }
            }
        }
    }
    if class[0] == class[1] || class[2] == class[3] {
        return None;
    }
    let angle = |i: usize| {
        let longest = (0..4).filter(|&j| class[j] == class[i]).max_by(|&j, &k| rays[j].len.total_cmp(&rays[k].len));
        // Held at its end: past it a tight edge would have come round.
        let ray = rays[longest.unwrap()];
        seen_at(ray, offs[longest.unwrap()], at.min(ray.len))
    };
    let seen = |&(i, j, way): &(usize, usize, f64)| {
        class[i] != class[j] && {
            let off = wrap(angle(j) - angle(i));
            off.signum() == way || off.abs() > 2.9
        }
    };
    if !pairs.iter().all(seen) {
        return None;
    }
    let tau = 2.0 * PI;
    let past = |i: usize, j: usize| if class[i] == class[j] { 0.0 } else { (angle(j) - angle(i)).rem_euclid(tau) };
    let (one, off, two) = (past(0, 1), past(0, 2), past(2, 3));
    Some(one.min(off + two) - off > 1e-12 || one.min(off + two - tau) > 1e-12)
}

fn read(x: Shape, y: Shape, angles: Angles) -> [Result<bool, ConesUnread>; 2] {
    read_off(x, y, [0.0; 2], angles)
}

/// [`read`] with the second moved by `o`, each half that from the point.
fn read_off(x: Shape, y: Shape, o: [f64; 2], angles: Angles) -> [Result<bool, ConesUnread>; 2] {
    let (c, _, u, v) = frame();
    let q = c + v;
    let half = u * (0.5 * o[0]) + v * (0.5 * o[1]);
    let mut body = Body::<f64>::new();
    let fx = x.add(&mut body, q + half * -1.0);
    let fy = y.add(&mut body, q + half);
    // Both vertices are stored at the point, half the way from either's curves.
    if o != [0.0; 2] {
        for (_, at) in [fx, fy] {
            if let FaceContainment::OnVertex(w) = at {
                let key = body.vertices[w].point;
                body.points[key] = q;
            }
        }
    }
    let geo = snapshot(&body);
    [[fx, fy], [fy, fx]].map(|pair| {
        let axis = crate::face_normal::face_outward_normal(&body, pair[0].0).unwrap().vec();
        cones_meet(&body, &geo, pair, (q, angles), axis, Facing::Same, band(), &mut PairFindings::stand_in())
    })
}

/// The first round's poses.
#[test]
fn r1_first_rounds_poses() {
    let e = eps();
    let x = (2.0 * 0.9 * e / 1.5).sqrt();
    let horn = Shape::Corner(leaf(2.5 * x, -2.5), leaf(x, -1.0));
    let (c, _, _, v) = frame();
    let q = c + v;
    for m in [1.05, 1.2, 1.5, 1.8, 2.1, 2.4] {
        let line = Shape::Edge(leaf(m * x, 0.0));
        let mut body = Body::<f64>::new();
        let (fh, at_h) = horn.add(&mut body, q);
        let (fl, at_l) = line.add(&mut body, q);
        let geo = snapshot(&body);
        let FaceContainment::OnVertex(tip) = at_h else { unreachable!() };
        for pair in [(fh, fl), (fl, fh)] {
            let cells = (EntityId::Vertex(tip), EntityId::Face(fl));
            let closure = in_overlap_closure(&body, &geo, pair, cells, Spot::Corner(q), band(), &mut PairFindings::stand_in());
            let pass = super::arc_end_rows::vertex_pass_answers(&body, pair, tip, at_l);
            let faces = face_interiors_meet(&body, &geo, pair.0, pair.1, Facing::Same, band());
            println!("F1 m {m}: want false; cones {:?} closure {closure:?} pass {pass:?} faces {faces:?}", read(horn, line, Angles::Asked));
        }
    }
    let a = (e / 1e-9).sqrt();
    let allbut = Shape::Corner(leaf(0.0, 0.0), leaf(7.443045079676443e-6 * a, -4.053665634235722));
    println!("F2 want true; {:?}", read(allbut, Shape::Edge(leaf(0.0, 0.0)), Angles::Asked));
    let notch = Shape::Corner(leaf(0.0, 0.5883508186004175), leaf(0.0, 0.0));
    println!("F2b want true; {:?}", read(notch, Shape::Edge(leaf(PI, 0.0)), Angles::Asked));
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
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        lo * (hi / lo).powf(self.f())
    }
}

/// Corners and edges at one point, most sides near one line, some of the
/// edges stopping within a few arcs. `R1_TIGHT` is the least radius in `ε`.
#[test]
fn r1_survey() {
    let get = |name: &str, or: f64| std::env::var(name).map_or(or, |s| s.parse().unwrap());
    let (n, seed, tight) = (get("R1_N", 4000.0) as usize, get("R1_SEED", 1.0) as u64, get("R1_TIGHT", 1e5));
    let e = eps();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (seed * 7919));
    let mut table = BTreeMap::<(Option<bool>, String), usize>::new();
    let mut shown = 0;
    for _ in 0..n {
        let mut leaf = |rng: &mut Rng, base: f64| {
            let r = rng.log(tight * e, 2.0);
            let k = match rng.of(4) { 0 => 0.0, 1 => 1.0 / r, 2 => -1.0 / r, _ => (if rng.f() < 0.5 { 1.0 } else { -1.0 }) / rng.log(0.05, 2.0) };
            let bend = k.abs().max(0.5);
            let arc = (2.0 * e / bend).sqrt();
            let th = base + (2.0 * rng.f() - 1.0) * arc * bend * [0.0, 1.0, 1.0, 5.0][rng.of(4)];
            let len = if rng.f() < 0.4 { rng.log(0.3, 30.0) * arc } else { full(k) };
            Leaf { th, k, len: len.min(full(k)).max(15.0 * e) }
        };
        let mut shape = |rng: &mut Rng| {
            // `R1_SIXTHS`: sides at sixths of a turn, so that some touch while a
            // third stands sixty or a hundred and twenty degrees from them.
            let sixths = std::env::var("R1_SIXTHS").is_ok();
            let base = |rng: &mut Rng| match rng.of(6) {
                n if sixths => [0.0, 0.0, 1.0, -1.0, 2.0, 3.0][n] * PI / 3.0,
                0..=2 => 0.0,
                3 | 4 => PI,
                _ => 2.0 * PI * rng.f(),
            };
            let b = base(rng);
            if rng.f() < 0.3 {
                Shape::Edge(leaf(rng, b))
            } else {
                let a = base(rng);
                Shape::Corner(leaf(rng, a), leaf(rng, b))
            }
        };
        let (x, y) = (shape(&mut rng), shape(&mut rng));
        let far = get("R1_SHIFT", 0.0);
        let o = if far > 0.0 {
            let (way, by) = (2.0 * PI * rng.f(), far * e * rng.f());
            [by * way.cos(), by * way.sin()]
        } else {
            [0.0; 2]
        };
        let want = truth_off(x, y, o, if far > 0.0 { 3.0 } else { 0.8 });
        let Ok([got, old]) = std::panic::catch_unwind(|| [Angles::Asked, Angles::Decided].map(|a| read_off(x, y, o, a))) else {
            *table.entry((want, "panic".into())).or_default() += 1;
            continue;
        };
        if std::env::var("R1_DUMP").is_ok() {
            println!("A {want:?} {got:?} | {x:?} | {y:?}");
        }
        for (g, o) in got.into_iter().zip(old) {
            let word = |g: Result<bool, ConesUnread>| match (g, want) {
                (Ok(g), Some(w)) if g == w => "right",
                (Ok(_), Some(_)) => "WRONG",
                (Ok(_), None) => "said",
                _ => "unread",
            };
            *table.entry((want, format!("now {} tangents {}", word(g), word(o)))).or_default() += 1;
        }
        if got[0] != got[1] && got.iter().all(Result::is_ok) {
            println!("ORDERS DISAGREE {got:?}\n   {x:?}\n   {y:?}");
        }
        if want.is_some() && got.iter().any(|g| g.is_ok() && g.ok() != want) && shown < 12 {
            shown += 1;
            let ([a, b], [c, d]) = (x.rays(), y.rays());
            let r = [a, b, c, d];
            let mut pairs = String::new();
            for i in 0..4 { for j in i + 1..4 { pairs += &format!("{i}{j}:{:?} ", pair(r[i], r[j])); } }
            println!("WRONG want {want:?} now {got:?} was {old:?}\n   {x:?}\n   {y:?}\n   {pairs}");
        }
    }
    for (k, n) in table {
        println!("T {k:?} {n}");
    }
}

/// Four lines out of a point, each direction in a box, against its members.
#[test]
fn r1_boxed_lines_answer_as_their_members() {
    use geom_core::Interval;
    fn side<T: geom_core::Real>(d: Vec3<T>) -> crate::validate::WedgeSide<T> {
        let one = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one()));
        crate::validate::WedgeSide::of(&crate::star::corner::Leaving::fixture_from(d, one, Point3::new(T::zero(), T::zero(), T::zero())))
    }
    fn ask<T: geom::StoresFoot>(ds: [Vec3<T>; 4]) -> Result<bool, ConesUnread> {
        let (body, zero) = (Body::<T>::new(), T::zero());
        let geo = snapshot(&body);
        let o = Point3::new(zero, zero, zero);
        let ray = |d: Vec3<T>| Ray { side: side(d), runs: Runs::Line(o, geom_core::UnitVec3::squared(d)), ahead: true };
        let leaving = RayReader {
            body: &body,
            geo: &geo,
            axis: Vec3::new(zero, zero, T::one()),
            angles: Angles::Asked,
            band: Band::linear(Tol::witness()).unwrap(),
            escalated: core::cell::Cell::default(),
        };
        let [a, b, c, d] = ds.map(ray);
        leaving.corners_meet(Corner { from: a, to: b }, Corner { from: c, to: d }, &mut Vec::<Indeterminate>::new())
    }
    let mut rng = Rng(4242);
    let mut table = BTreeMap::<(String, &str), usize>::new();
    let mut shown = 0;
    for _ in 0..60_000 {
        let w = [1e-3, 0.02, 0.1, 0.2, 0.3, 0.45][rng.of(6)];
        let th: [f64; 4] = core::array::from_fn(|_| 2.0 * PI * rng.f());
        let boxed = ask(th.map(|t| {
            let iv = |x: f64| Interval::from_bounds(x - w, x + w);
            Vec3::new(iv(t.cos()), iv(t.sin()), Interval::from_f64(0.0))
        }));
        let key = match boxed {
            Err(_) => "refused",
            Ok(said) => {
                let denied = (0..40).find_map(|i| {
                    let m = th.map(|t| {
                        let mut by = || w * if i % 2 == 0 { if rng.f() < 0.5 { -1.0 } else { 1.0 } } else { 2.0 * rng.f() - 1.0 };
                        Vec3::new(t.cos() + by(), t.sin() + by(), 0.0)
                    });
                    ask(m).is_ok_and(|a| a != said).then_some(m)
                });
                if let Some(m) = denied {
                    if shown < 4 {
                        shown += 1;
                        println!("DENIED w {w} box {said} angles {th:?} member {:?}", m.map(|m| m.y.atan2(m.x)));
                    }
                    "DENIED by a member"
                } else {
                    "held"
                }
            }
        };
        *table.entry((format!("{w}"), key)).or_default() += 1;
    }
    for (k, n) in table {
        println!("T {k:?} {n}");
    }
}

/// Two circles that touch, about a point in a box, against its members, down
/// to how one leaves the point beside the other.
#[test]
fn r1_boxed_touches_answer_as_their_members() {
    use geom_core::Interval;
    fn circle<T: geom_core::Real>(y: T, r: f64) -> Curve3<T> {
        let f = T::from_f64;
        let (z, o) = (T::zero(), T::one());
        Curve3::circle(Point3::new(z, y, z), Vec3::new(z, z, o), geom_core::Size::fixture(f(r)), Vec3::new(o, z, z))
    }
    fn ask<T: geom::StoresFoot>(ends: [(T, T); 2], ats: [T; 2], y: T, r: f64, ways: [bool; 2]) -> String {
        let course = |curve, (lo, hi), at| touch_arc::Course { curve, span: (lo, hi), at, stops: true };
        let a = course(circle(T::zero(), 1.0), ends[0], ats[0]);
        let b = course(circle(y, r), ends[1], ats[1]);
        let band = Band::linear(Tol::witness()).unwrap();
        match touch_arc::about(&a, &b, band) {
            touch_arc::About::Touch(p) => match touch_arc::beside(&p, [&a, &b], ways, Vec3::new(T::zero(), T::zero(), T::one()), band) {
                Ok(l) => format!("{l:?}"),
                Err(_) => "unread".into(),
            },
            touch_arc::About::Tangents => "tangents".into(),
            touch_arc::About::Along => "one curve".into(),
            touch_arc::About::Undecided => "unread".into(),
        }
    }
    let e = eps();
    let mut rng = Rng(31337);
    let mut table = BTreeMap::<(String, &str), usize>::new();
    for _ in 0..4000 {
        let r = rng.log(0.01, 0.8);
        let kiss = rng.f() < 0.5;
        let bend = if kiss { 1.0 / r + 1.0 } else { 1.0 / r - 1.0 };
        let reach = (2.0 * e / bend).sqrt();
        let x = reach * (2.0 * rng.f() - 1.0);
        let (y0, touch) = if kiss { (1.0 + r, 1.5 * PI) } else { (1.0 - r, 0.5 * PI) };
        let dy = 0.6 * e * (2.0 * rng.f() - 1.0);
        let w = [1.0, 0.3, 0.1, 1e-2][rng.of(4)];
        let rate = if kiss { 1.0 / r } else { -1.0 / r };
        // Both leave towards `+x`, for lengths of some arcs.
        let (la, lb) = (rng.log(0.3, 30.0) * reach, rng.log(0.3, 30.0) * reach);
        let ways = [false, kiss];
        let build = |j: [f64; 5]| {
            let s = 0.5 * PI - x + j[0] * w * reach;
            let t = touch + x * rate + j[1] * w * reach / r;
            let ea = 0.5 * PI - x - la + j[2] * w * reach;
            let eb = touch + (x + lb) * rate + j[3] * w * reach / r;
            (s, t, ea, eb, y0 + dy + 0.3 * j[4] * w * e)
        };
        let member = |j| {
            let (s, t, ea, eb, y) = build(j);
            let b = if kiss { (t, eb) } else { (eb, t) };
            ask::<f64>([(ea, s), b], [s, t], y, r, ways)
        };
        let iv = |i: usize| {
            let mut lo = [0.0; 5];
            let mut hi = [0.0; 5];
            lo[i] = -1.0;
            hi[i] = 1.0;
            let pick = |(s, t, ea, eb, y): (f64, f64, f64, f64, f64)| [s, t, ea, eb, y][i];
            Interval::from_bounds(pick(build(lo)), pick(build(hi)))
        };
        let (s, t, ea, eb) = (iv(0), iv(1), iv(2), iv(3));
        let b = if kiss { (t, eb) } else { (eb, t) };
        let boxed = ask::<Interval>([(ea, s), b], [s, t], iv(4), r, ways);
        let key = if boxed == "unread" {
            "refused"
        } else {
            let mut against = None;
            for i in 0..24 {
                let j: [f64; 5] = core::array::from_fn(|_| if i % 2 == 0 { if rng.f() < 0.5 { -1.0 } else { 1.0 } } else { 2.0 * rng.f() - 1.0 });
                let m = member(j);
                if m != boxed && m != "unread" {
                    against = Some(m);
                }
            }
            match against {
                Some(m) => {
                    println!("DENIED w {w} box {boxed} member {m} kiss {kiss} r {r} x {} la {} lb {} arcs dy {} eps", x / reach, la / reach, lb / reach, dy / e);
                    "DENIED by a member"
                }
                None => "held",
            }
        };
        *table.entry((format!("{w}"), key)).or_default() += 1;
    }
    for (k, n) in table {
        println!("T {k:?} {n}");
    }
}

/// An ellipse, a circle or, with no semi-axes, a line along its major axis.
#[derive(Clone, Copy, Debug)]
struct Oval {
    c: [f64; 2],
    turn: f64,
    a: f64,
    b: f64,
}

impl Oval {
    fn curve(self) -> Curve3<f64> {
        let (p, n) = (Point3::new(self.c[0], self.c[1], 0.0), Vec3::new(0.0, 0.0, 1.0));
        let u = Vec3::new(self.turn.cos(), self.turn.sin(), 0.0);
        let size = geom_core::Size::fixture;
        if self.a == 0.0 {
            Curve3::line(p, geom_core::UnitVec3::squared(u))
        } else if self.a == self.b {
            Curve3::circle(p, n, size(self.a), u)
        } else {
            Curve3::ellipse(p, n, size(self.a), size(self.b), u).unwrap()
        }
    }
    /// Signed distance to the left of the curve as it runs, exact for a line
    /// and a circle and to second order for an ellipse, and the parameter.
    fn left(self, q: Point3<f64>) -> (f64, f64) {
        let (x, y) = (q.x - self.c[0], q.y - self.c[1]);
        let (s, c) = self.turn.sin_cos();
        let (x, y) = (x * c + y * s, y * c - x * s);
        if self.a == 0.0 {
            return (y, x);
        }
        if self.a == self.b {
            return (self.a - x.hypot(y), y.atan2(x));
        }
        let mut t = (y / self.b).atan2(x / self.a);
        for _ in 0..12 {
            let (st, ct) = t.sin_cos();
            let (dx, dy) = (x - self.a * ct, y - self.b * st);
            let f = dx * -self.a * st + dy * self.b * ct;
            let df = -(self.a * st).powi(2) - (self.b * ct).powi(2) - dx * self.a * ct - dy * self.b * st;
            t -= f / df;
        }
        let (st, ct) = t.sin_cos();
        let (nx, ny) = (-self.b * ct, -self.a * st);
        (((x - self.a * ct) * nx + (y - self.b * st) * ny) / nx.hypot(ny), t)
    }
}

/// How one edge leaves a point beside another in the arc of a touch, a near
/// miss or a slight crossing, against the distances sampled along the run.
#[test]
fn r1_the_distance_at_the_first_end_answers_for_the_run() {
    let get = |name: &str, or: f64| std::env::var(name).map_or(or, |s| s.parse().unwrap());
    let (n, seed, tight) = (get("R1_N", 3000.0) as usize, get("R1_SEED", 1.0) as u64, get("R1_TIGHT", 1e4));
    let e = eps();
    let mut rng = Rng(0x55AA_1234_9876 ^ (seed * 6007));
    let mut table = BTreeMap::<(String, String, String), usize>::new();
    let mut shown = 0;
    for _ in 0..n {
        let oval = |rng: &mut Rng| {
            let a = rng.log(tight * e, 2.0);
            match rng.of(5) {
                0 => Oval { c: [0.0; 2], turn: 0.0, a: 0.0, b: 0.0 },
                1 | 2 => Oval { c: [0.0; 2], turn: 0.0, a, b: a },
                _ => Oval { c: [0.0; 2], turn: 0.0, a, b: a * rng.log(0.1, 0.98) },
            }
        };
        // Each set to pass the origin along +x or -x at a parameter of its own.
        let mut placed = |rng: &mut Rng, up: f64| {
            let bare = oval(rng);
            let t = if bare.a == 0.0 { 0.0 } else { 2.0 * PI * rng.f() };
            let (c, d) = (bare.curve(), bare.curve().deriv(t));
            let back = rng.f() < 0.5;
            let turn = if back { PI } else { 0.0 } - d.y.atan2(d.x);
            let p = c.eval(t);
            let (s, k) = turn.sin_cos();
            let speed = d.norm();
            (Oval { c: [-(p.x * k - p.y * s), up - (p.x * s + p.y * k)], turn, ..bare }, t, !back, speed)
        };
        let up = e * (3.0 * rng.f() - 1.5);
        let ((one, ta, fa, va), (two, tb, fb, vb)) = (placed(&mut rng, 0.0), placed(&mut rng, up));
        let (ca, cb) = (one.curve(), two.curve());
        let bend = |c: &Curve3<f64>, t: f64, fwd: bool| {
            let (d, dd) = (c.deriv(t), c.deriv2(t));
            (d.x * dd.y - d.y * dd.x) / d.norm().powi(3) * if fwd { 1.0 } else { -1.0 }
        };
        let rel = (bend(&ca, ta, fa) - bend(&cb, tb, fb)).abs().max(1e-3);
        let arc = (2.0 * e / rel).sqrt();
        // The point: off the near pass along one, and its foot on the other.
        let sign = |f: bool| if f { 1.0 } else { -1.0 };
        let x = arc * (2.4 * rng.f() - 1.2);
        let s0 = ta + sign(fa) * x / va;
        let q = ca.eval(s0);
        let near = |t: f64, by: f64| if two.a == 0.0 { t } else { by + wrap(t - by) };
        let (gap0, foot) = two.left(q);
        let t0 = near(foot, tb);
        if gap0.abs() > 0.9 * e {
            continue;
        }
        let (la, lb) = (rng.log(0.05, 40.0) * arc, rng.log(0.05, 40.0) * arc);
        let cap = |l: f64, o: Oval| if o.a == 0.0 { l } else { l.min(0.8 * o.b) };
        let (sa, sb) = (cap(la, one) / va, cap(lb, two) / vb);
        let (ea, eb) = (s0 + sign(fa) * sa, t0 + sign(fb) * sb);
        let course = |curve: &Curve3<f64>, at: f64, end: f64| touch_arc::Course { curve: curve.clone(), span: (at.min(end), at.max(end)), at, stops: true };
        let (a, b) = (course(&ca, s0, ea), course(&cb, t0, eb));
        let up_axis = Vec3::new(0.0, 0.0, 1.0);
        let said = |a: &touch_arc::Course<f64>, b: &touch_arc::Course<f64>, ways: [bool; 2]| match touch_arc::about(a, b, band()) {
            touch_arc::About::Touch(p) if (ways[0] == ways[1]) == p.alike() => match touch_arc::beside(&p, [a, b], ways, up_axis, band()) {
                Ok(l) => format!("{l:?}"),
                Err(_) => "unread".into(),
            },
            touch_arc::About::Touch(_) => "opposite".into(),
            touch_arc::About::Undecided => "unread".into(),
            touch_arc::About::Tangents => "tangents".into(),
            touch_arc::About::Along => "one curve".into(),
        };
        // Which side of the first the second is on, sampled while both run.
        let (mut most, mut first, mut wrong_side) = (0.0f64, 0.0f64, 0.0f64);
        for i in 0..=4000 {
            let t = s0 + (ea - s0) * f64::from(i) / 4000.0;
            let (left, foot) = two.left(ca.eval(t));
            if (near(foot, tb) - eb) * sign(fb) > 0.0 {
                break;
            }
            // The first left of the second as it leaves is the second right of the first.
            let by = -left * sign(fb);
            most = most.max(by.abs());
            if first == 0.0 && by.abs() > 10.0 * e {
                first = by.signum();
            }
            if first == 0.0 {
                wrong_side = if by > 0.0 { wrong_side.max(by) } else { wrong_side.min(by) };
            }
        }
        let want = if most < 0.9 * e {
            "Along".to_string()
        } else if first == 0.0 {
            "gap".into()
        } else {
            format!("Beside({})", if first > 0.0 { "Positive" } else { "Negative" })
        };
        let kind = |o: Oval| if o.a == 0.0 { "line" } else if o.a == o.b { "circle" } else { "ellipse" };
        for (order, got) in [("ab", said(&a, &b, [fa, fb])), ("ba", said(&b, &a, [fb, fa]))] {
            let want = match (order, want.as_str()) {
                ("ba", "Beside(Positive)") => "Beside(Negative)",
                ("ba", "Beside(Negative)") => "Beside(Positive)",
                (_, w) => w,
            };
            let verdict = if got == "unread" || got == "tangents" { got.clone() } else if want == "gap" { format!("said {}", &got[..5]) } else if got == want { "right".into() } else { format!("WRONG {got}") };
            if verdict.starts_with("WRONG") && shown < 10 {
                shown += 1;
                println!("{order} {verdict} want {want} most {} eps first {first} other side {} up {} x {} arcs la {} lb {} arcs\n   {one:?} {ta} {fa}\n   {two:?} {tb} {fb}", most / e, wrong_side / e, up / e, x / arc, la / arc, lb / arc);
            }
            let mut kinds = [kind(one), kind(two)];
            kinds.sort_unstable();
            *table.entry((kinds.join("/"), if want.starts_with("Beside") { "Beside".into() } else { want.into() }, verdict)).or_default() += 1;
        }
    }
    for (k, n) in table {
        println!("T {k:?} {n}");
    }
}

/// Four straight rays, each boxed by a width of its own, most pairs about
/// sixty degrees or half a turn round from one another.
#[test]
fn r1_boxed_lines_near_the_bounds() {
    use geom_core::Interval;
    fn ask<T: geom::StoresFoot>(ds: [Vec3<T>; 4]) -> Result<bool, ConesUnread> {
        let (body, zero) = (Body::<T>::new(), T::zero());
        let geo = snapshot(&body);
        let o = Point3::new(zero, zero, zero);
        let one = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one()));
        let ray = |d: Vec3<T>| Ray {
            side: crate::validate::WedgeSide::of(&crate::star::corner::Leaving::fixture_from(d, one, o)),
            runs: Runs::Line(o, geom_core::UnitVec3::squared(d)),
            ahead: true,
        };
        let leaving = RayReader { body: &body, geo: &geo, axis: Vec3::new(zero, zero, T::one()), angles: Angles::Asked, band: Band::linear(Tol::witness()).unwrap(), escalated: core::cell::Cell::default() };
        let [a, b, c, d] = ds.map(ray);
        leaving.corners_meet(Corner { from: a, to: b }, Corner { from: c, to: d }, &mut Vec::<Indeterminate>::new())
    }
    let get = |name: &str, or: f64| std::env::var(name).map_or(or, |s| s.parse().unwrap());
    let mut rng = Rng(0x7777_1234 ^ (get("R1_SEED", 1.0) as u64 * 99_991));
    let mut table = BTreeMap::<(String, &str), usize>::new();
    let mut shown = 0;
    for _ in 0..get("R1_N", 60_000.0) as usize {
        let most = [1e-3, 0.02, 0.05, 0.1, 0.15, 0.2][rng.of(6)];
        let mut th = [2.0 * PI * rng.f(), 0.0, 0.0, 0.0];
        for i in 1..4 {
            let from = th[rng.of(i)];
            let by = [PI / 3.0, 2.0 * PI / 3.0, PI, 5.0 * PI / 6.0, 0.0, 2.0 * PI * rng.f()][rng.of(6)];
            th[i] = from + if rng.f() < 0.5 { by } else { -by } + most * 3.0 * (2.0 * rng.f() - 1.0);
        }
        // Some rays boxed less than others, one or more a point.
        let w: [f64; 4] = core::array::from_fn(|_| most * [1.0, 1.0, 0.3, 0.0][rng.of(4)]);
        let boxed = ask(core::array::from_fn(|i| {
            let iv = |x: f64| Interval::from_bounds(x - w[i], x + w[i]);
            Vec3::new(iv(th[i].cos()), iv(th[i].sin()), Interval::from_f64(0.0))
        }));
        let key = match boxed {
            Err(_) => "refused",
            Ok(said) => {
                let denied = (0..32).find_map(|i| {
                    let m = core::array::from_fn(|j| {
                        let mut by = || w[j] * if i % 2 == 0 { if rng.f() < 0.5 { -1.0 } else { 1.0 } } else { 2.0 * rng.f() - 1.0 };
                        Vec3::new(th[j].cos() + by(), th[j].sin() + by(), 0.0)
                    });
                    ask(m).is_ok_and(|a| a != said).then_some(m)
                });
                match denied {
                    Some(m) => {
                        if shown < 4 {
                            shown += 1;
                            println!("DENIED w {w:?} box {said} angles {th:?} member {:?}", m.map(|m: Vec3<f64>| m.y.atan2(m.x)));
                        }
                        "DENIED by a member"
                    }
                    None => "held",
                }
            }
        };
        *table.entry((format!("{most}"), key)).or_default() += 1;
    }
    for (k, n) in table {
        println!("T {k:?} {n}");
    }
}

/// The order against angles, each pair said by any claim that is true of it.
#[test]
fn r1_any_true_claims_order_as_the_angles_do() {
    use crate::ray_order::{Leave, Pairs};
    use geom_core::NonzeroSign::{Negative, Positive};
    let mut rng = Rng(0x1357_2468);
    let tau = 2.0 * PI;
    let (mut asked, mut said, mut wrong) = (0, 0, 0);
    for _ in 0..3_000_000 {
        let mut th = [0.0f64; 4];
        for i in 1..4 {
            let by = [PI / 3.0, 2.0 * PI / 3.0, PI, tau * rng.f(), tau * rng.f()][rng.of(5)];
            th[i] = th[rng.of(i)] + if rng.f() < 0.5 { by } else { -by } + 0.3 * (2.0 * rng.f() - 1.0);
        }
        let pairs = Pairs::<4>::of(|i, j| {
            let off = wrap(th[j] - th[i]);
            let way = if off > 0.0 { Positive } else { Negative };
            let deg = off.abs().to_degrees();
            let mut may = Vec::new();
            if deg < 60.0 { may.extend([Leave::Beside(way), Leave::Beside(way), Leave::Unread]); }
            if deg > 30.0 && deg < 150.0 { may.push(Leave::Wide(way)); }
            if deg > 60.0 { may.extend([Leave::Round(Some(way)); 2]); }
            if deg > 120.0 { may.extend([Leave::Round(None); 2]); }
            may[rng.of(may.len())]
        });
        asked += 1;
        let past = |i: usize, j: usize| (th[j] - th[i]).rem_euclid(tau);
        let (one, off, two) = (past(0, 1), past(0, 2), past(2, 3));
        let truth = one.min(off + two) > off || one.min(off + two - tau) > 0.0;
        if let Some(got) = pairs.corners_share() {
            said += 1;
            if got != truth {
                wrong += 1;
                if wrong < 5 {
                    println!("WRONG {got} {:?} {pairs:?}", th.map(|t| t.rem_euclid(tau).to_degrees()));
                }
            }
        }
    }
    println!("T asked {asked} said {said} wrong {wrong}");
}

/// A face bounded by one closed cubic that leaves its vertex at `from` and
/// comes back from `to`, its material to its left there.
fn teardrop(body: &mut Body<f64>, q: Point3<f64>, from: f64, to: f64) -> Option<(FaceKey, VertexKey)> {
    let (origin, n, u, _) = frame();
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let net = geom::NurbsCurve3::new(knots, vec![q, q + dir(from) * 0.3, q + dir(to) * 0.3, q], vec![1.0; 4]).unwrap();
    let seed = body.mvfs(q, geom_brep::FaceSense::ALONG).ok()?;
    let plane = body.add_surface(Surface::Plane { frame: geom::Frame::new(origin, n, u) });
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Chart { surface: plane, image: None, wrap: false, declared: None },
        carrier: Curve3::Nurbs(std::sync::Arc::new(net)),
        param_start: 0.0,
        param_end: 1.0,
    };
    let on = FaceSurface::Shared { key: plane, sense: geom_brep::FaceSense::AGAINST };
    match body.mef(MefSite::Lone { r#loop: seed.r#loop }, spec, on, Tol::witness()) {
        Ok(made) => Some((made.face, seed.vertex)),
        Err(e) => {
            println!("no teardrop: {e:?}");
            None
        }
    }
}

/// A face whose boundary is one closed edge with a corner at its vertex,
/// against wedges at that vertex.
#[test]
fn r1_a_closed_edge_with_a_corner() {
    let (c, _, _, v) = frame();
    let q = c + v;
    let mut rng = Rng(0xBEEF);
    let mut table = BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for k in 0..1500 {
        let (from, turn) = if k == 0 { (0.0, 290.0f64.to_radians()) } else { (2.0 * PI * rng.f(), (20.0 + 320.0 * rng.f()).to_radians()) };
        let start = if k == 0 { 65.0f64.to_radians() } else { from + 2.0 * PI * rng.f() };
        let sweep = if k == 0 { 10.0f64.to_radians() } else { (5.0 + [15.0, 160.0][rng.of(2)] * rng.f()).to_radians() };
        let mut body = Body::<f64>::new();
        let Some((fx, vx)) = teardrop(&mut body, q, from, from + turn) else { return };
        let wedge = Shape::Corner(leaf(start, 0.0), leaf(start + sweep, 0.0));
        let (fy, at_y) = wedge.add(&mut body, q);
        let geo = snapshot(&body);
        let tau = 2.0 * PI;
        let off = (start - from).rem_euclid(tau);
        let truth = turn.min(off + sweep) - off > 0.01 || turn.min(off + sweep - tau) > 0.01;
        let axis = crate::face_normal::face_outward_normal(&body, fx).unwrap().vec();
        let pair = [(fx, FaceContainment::OnVertex(vx)), (fy, at_y)];
        let got = cones_meet(&body, &geo, pair, (q, Angles::Asked), axis, Facing::Same, band(), &mut PairFindings::stand_in());
        let word = match got { Ok(g) if g == truth => "right", Ok(_) => "WRONG", Err(_) => "unread" };
        if word == "WRONG" && shown < 5 || k == 0 {
            shown += 1;
            let cells = (EntityId::Vertex(vx), EntityId::Face(fy));
            let closure = in_overlap_closure(&body, &geo, (fx, fy), cells, Spot::Corner(q), band(), &mut PairFindings::stand_in());
            println!("{word}: want {truth} cones {got:?} closure {closure:?}; closed edge {:.1} to {:.1}, wedge {:.1} to {:.1} from it", 0.0, turn.to_degrees(), off.to_degrees(), (off + sweep).to_degrees());
        }
        let size = if turn.to_degrees() > 180.0 { "reflex" } else { "corner" };
        *table.entry(format!("{size} {word}")).or_default() += 1;
    }
    for (k, n) in table {
        println!("T {k} {n}");
    }
}

/// Two faces with straight edges alone, at angles of whole steps from one
/// another, the lot turned at random.
#[test]
fn r1_straight_corners() {
    let mut rng = Rng(0xFACE);
    let mut table = BTreeMap::<&str, usize>::new();
    let mut listed = std::collections::BTreeSet::new();
    for step in [15usize, 5] {
        for _ in 0..4000 {
            let n = 360 / step;
            let deg: [usize; 4] = [0, rng.of(n) * step, rng.of(n) * step, rng.of(n) * step];
            if deg[1] == 0 || deg[2] == deg[3] {
                continue;
            }
            let by = 2.0 * PI * rng.f();
            let at = |i: usize| Leaf { th: by + (deg[i] as f64).to_radians(), k: 0.0, len: 0.3 };
            let (x, y) = (Shape::Corner(at(0), at(1)), Shape::Corner(at(2), at(3)));
            let (b, c) = (deg[1], deg[2]);
            let two = (deg[3] + 360 - c) % 360;
            let truth = b.min(c + two) > c || (c + two > 360 && b.min(c + two - 360) > 0);
            for got in read(x, y, Angles::Asked) {
                let word = match got { Ok(g) if g == truth => "right", Ok(_) => "WRONG", Err(_) => "unread" };
                *table.entry(word).or_default() += 1;
                if word == "unread" && step == 15 {
                    listed.insert(format!("0..{b} and {c}..{} {}", deg[3], if truth { "share" } else { "apart" }));
                }
            }
        }
    }
    println!("T {table:?}");
    println!("L {} {:?}", listed.len(), listed.iter().take(12).collect::<Vec<_>>());
}

/// The two checks that `c0af32a86d` drops: whether a point in a touch's arc on
/// one curve is in it on the other, and whether two near edges leave a touch
/// alike. Edges that run out of the arc often stop where they meet the other's
/// carrier again. What [`touch_arc::beside`] says is held against distances.
#[test]
fn r1_the_dropped_checks() {
    let get = |name: &str, or: f64| std::env::var(name).map_or(or, |s| s.parse().unwrap());
    let (n, seed, tight) = (get("R1_N", 6000.0) as usize, get("R1_SEED", 1.0) as u64, get("R1_TIGHT", 3.0));
    let (e, slack) = (eps(), get("R1_SLACK", 0.95));
    let mut rng = Rng(0x0DD_BA11 ^ (seed * 7717));
    let mut table = BTreeMap::<String, usize>::new();
    let mut shown = BTreeMap::<String, usize>::new();
    for _ in 0..n {
        let mut placed = |rng: &mut Rng, up: f64| {
            let a = if rng.f() < 0.6 { rng.log(tight * e, 1e5 * e) } else { rng.log(1e3 * e, 1.0) };
            let bare = match rng.of(5) {
                0 | 1 => Oval { c: [0.0; 2], turn: 0.0, a, b: a },
                _ => Oval { c: [0.0; 2], turn: 0.0, a, b: a * rng.log(0.02, 0.98) },
            };
            let t = if rng.f() < 0.4 { [0.0, PI][rng.of(2)] + 0.3 * (2.0 * rng.f() - 1.0) } else { 2.0 * PI * rng.f() };
            let (c, d) = (bare.curve(), bare.curve().deriv(t));
            let back = rng.f() < 0.5;
            let turn = if back { PI } else { 0.0 } - d.y.atan2(d.x);
            let p = c.eval(t);
            let (s, k) = turn.sin_cos();
            (Oval { c: [-(p.x * k - p.y * s), up - (p.x * s + p.y * k)], turn, ..bare }, t, !back)
        };
        let up = e * (2.0 * rng.f() - 1.0);
        let ((one, ta, fa), (two, tb, _)) = (placed(&mut rng, 0.0), placed(&mut rng, up));
        let (ca, cb) = (one.curve(), two.curve());
        // The point: some way along the first where the two are in the zero.
        let kink = one.b.powi(2) / one.a;
        let reach = (4.0 * e * kink.min(two.b.powi(2) / two.a)).sqrt() / ca.deriv(ta).norm();
        let s0 = ta + reach * 3.0 * (2.0 * rng.f() - 1.0);
        let q = ca.eval(s0);
        let (gap0, t0) = two.left(q);
        if gap0.abs() > slack * e || (cb.eval(t0) - q).norm() > 1.1 * slack * e {
            continue;
        }
        let t0 = tb + wrap(t0 - tb);
        // Leaving `q` within a right angle of one another.
        let wb_same = ca.deriv(s0).dot(cb.deriv(t0)) > 0.0;
        let ways = [fa, if wb_same { fa } else { !fa }];
        // Out along each, where it stands thirty bands off and then comes back.
        let stop = |rng: &mut Rng, c: &Curve3<f64>, other: Oval, from: f64, ahead: bool| {
            let sign = if ahead { 1.0 } else { -1.0 };
            let (mut out, mut last) = (None::<f64>, 0.0);
            let back = rng.f() < 0.7;
            let top = 1.9 * PI;
            if back {
                for i in 1..=1500 {
                    let u = top * (f64::from(i) / 1500.0).powi(2);
                    let off = other.left(c.eval(from + sign * u)).0;
                    if out.is_none() && off.abs() > 30.0 * e {
                        out = Some(off.signum());
                    }
                    if out.is_some_and(|s| s != off.signum()) {
                        let (mut lo, mut hi) = (last, u);
                        for _ in 0..70 {
                            let m = 0.5 * (lo + hi);
                            if Some(other.left(c.eval(from + sign * m)).0.signum()) == out { lo = m } else { hi = m }
                        }
                        return (lo, true);
                    }
                    last = u;
                }
            }
            (rng.log(1e-3, 1.0).min(top), false)
        };
        let ((ra, back_a), (rb, back_b)) = (stop(&mut rng, &ca, two, s0, ways[0]), stop(&mut rng, &cb, one, t0, ways[1]));
        let end = |at: f64, run: f64, ahead: bool| if ahead { at + run } else { at - run };
        let course = |curve: &Curve3<f64>, at: f64, end: f64| touch_arc::Course { curve: curve.clone(), span: (at.min(end), at.max(end)), at, stops: true };
        let (a, b) = (course(&ca, s0, end(s0, ra, ways[0])), course(&cb, t0, end(t0, rb, ways[1])));
        // The truth: the first definite distance while both run, by length.
        let (mut la, mut lb) = (0.0, 0.0);
        for i in 1..=400 {
            let f = f64::from(i) / 400.0;
            la += ca.deriv(end(s0, ra * f, ways[0])).norm() * ra / 400.0;
            lb += cb.deriv(end(t0, rb * f, ways[1])).norm() * rb / 400.0;
        }
        let top = la.min(lb);
        let (mut u, mut run, mut most, mut first) = (0.0, 0.0, 0.0f64, 0.0);
        while run < top && first == 0.0 {
            let du = (0.02 * u).max(0.05 * e / one.a).min(0.01);
            run += ca.deriv(end(s0, u, ways[0])).norm() * du;
            u += du;
            let left = two.left(ca.eval(end(s0, u.min(ra), ways[0]))).0;
            let by = -left * if ways[1] { 1.0 } else { -1.0 };
            most = most.max(by.abs());
            if by.abs() > 10.5 * e {
                first = by.signum();
            }
        }
        let want = if first > 0.0 { "Beside(Positive)" } else if first < 0.0 { "Beside(Negative)" } else if most < 0.9 * e { "Along" } else { "gap" };
        for (order, p, r, w) in [("ab", &a, &b, ways), ("ba", &b, &a, [ways[1], ways[0]])] {
            let slow = touch_arc::bend_slowly(p, r, band());
            let touch_arc::About::Touch(parting) = touch_arc::about(p, r, band()) else { continue };
            let (on_p, on_r) = (parting.inside_first_by(p.at, p.curve.period()) > 0.0, parting.swapped().inside_first_by(r.at, r.curve.period()) > 0.0);
            let alike = (w[0] == w[1]) == parting.alike();
            let cos = {
                let along = |c: &touch_arc::Course<f64>, ahead: bool| c.curve.deriv(c.at).normalize() * if ahead { 1.0 } else { -1.0 };
                along(p, w[0]).dot(along(r, w[1]))
            };
            let want = match (order, want) { ("ba", "Beside(Positive)") => "Beside(Negative)", ("ba", "Beside(Negative)") => "Beside(Positive)", (_, w) => w };
            let got = match touch_arc::beside(&parting, [p, r], w, Vec3::new(0.0, 0.0, 1.0), band()) { Ok(l) => format!("{l:?}"), Err(_) => "unread".into() };
            let verdict = if got == "unread" { "unread" } else if want == "gap" { "unscored" } else if got == want { "right" } else { "WRONG" };
            let key = format!("{} {} {}{} {verdict}", if slow { "slow " } else { "tight" }, if on_p && on_r { "in on both" } else { "IN ON ONE " }, if alike { "alike  " } else { "UNALIKE" }, if cos > 0.5 { " near" } else { " far " });
            if (verdict == "WRONG" || !alike && cos > 0.5 || slow && !(on_p && on_r)) && { let k = shown.entry(key.clone()).or_default(); *k += 1; *k < 3 } {
                println!("{key} {order}: got {got} want {want} most {:.3} eps, gap at the point {:.3} eps, ends come back {back_a} {back_b}\n   {one:?} at {s0} runs {ra} {}\n   {two:?} at {t0} runs {rb} {}\n   ends {:?}", most / e, gap0 / e, ways[0], ways[1], parting.ends);
            }
            *table.entry(key).or_default() += 1;
        }
    }
    for (k, n) in table {
        println!("T {k} {n}");
    }
}


/// `touch_arc::shares`' four rays over the same poses, each edge running both
/// ways from the point: its answer as `parts` stands, its answer with the
/// dropped `inside_first_by` check, and the answer by distances.
#[test]
fn r1_shares_without_the_check() {
    use crate::ray_order::{Leave, Pairs};
    let get = |name: &str, or: f64| std::env::var(name).map_or(or, |s| s.parse().unwrap());
    let (n, seed, tight) = (get("R1_N", 3000.0) as usize, get("R1_SEED", 1.0) as u64, get("R1_TIGHT", 3.0));
    let (e, slack) = (eps(), get("R1_SLACK", 0.95));
    let mut rng = Rng(0x0DD_BA11 ^ (seed * 7717));
    let mut table = BTreeMap::<String, usize>::new();
    let mut shown = 0;
    let stub = get("R1_STUB", 0.0) > 0.0;
    // The two poses whose one pair reads `Along` where it parts.
    let k = e / 1e-9;
    let known = [
        (Oval { c: [-1.3839621168373929e-6 * k, -4.7651527260968233e-7 * k], turn: 3.4680496231319164, a: 1.4747535875903548e-6 * k, b: 6.153333953226534e-8 * k }, 3.230777357075664, false,
         Oval { c: [0.0, -3.0681833229006078e-6 * k], turn: 5.805365563855215, a: 3.0679585732163924e-6 * k, b: 3.0679585732163924e-6 * k }, 2.0467931809635656, false, [2.1326169135782003, 5.5702898545894906]),
        (Oval { c: [0.0, 9.758568542621657e-6 * k], turn: -2.9454089059933226, a: 9.758568542621657e-6 * k, b: 9.758568542621657e-6 * k }, 1.3752071049214245, true,
         Oval { c: [-3.656404008937317e-6 * k, 7.872315313476677e-7 * k], turn: -0.20959609644054258, a: 3.7601932756641952e-6 * k, b: 8.314154649749722e-8 * k }, -0.0879145094763721, true, [5.82254745091887, 1.8483390660159407]),
    ];
    for nth in 0..n {
        let mut placed = |rng: &mut Rng, up: f64| {
            let a = if rng.f() < 0.6 { rng.log(tight * e, 1e5 * e) } else { rng.log(1e3 * e, 1.0) };
            let bare = match rng.of(5) {
                0 | 1 => Oval { c: [0.0; 2], turn: 0.0, a, b: a },
                _ => Oval { c: [0.0; 2], turn: 0.0, a, b: a * rng.log(0.02, 0.98) },
            };
            let t = if rng.f() < 0.4 { [0.0, PI][rng.of(2)] + 0.3 * (2.0 * rng.f() - 1.0) } else { 2.0 * PI * rng.f() };
            let (c, d) = (bare.curve(), bare.curve().deriv(t));
            let back = rng.f() < 0.5;
            let turn = if back { PI } else { 0.0 } - d.y.atan2(d.x);
            let p = c.eval(t);
            let (s, k) = turn.sin_cos();
            (Oval { c: [-(p.x * k - p.y * s), up - (p.x * s + p.y * k)], turn, ..bare }, t, !back)
        };
        let up = e * (2.0 * rng.f() - 1.0);
        let ((one, ta, fa), (two, tb, _)) = (placed(&mut rng, 0.0), placed(&mut rng, up));
        let (ca, cb) = (one.curve(), two.curve());
        // The point: some way along the first where the two are in the zero.
        let kink = one.b.powi(2) / one.a;
        let reach = (4.0 * e * kink.min(two.b.powi(2) / two.a)).sqrt() / ca.deriv(ta).norm();
        let s0 = ta + reach * 3.0 * (2.0 * rng.f() - 1.0);
        let q = ca.eval(s0);
        let (gap0, t0) = two.left(q);
        if gap0.abs() > slack * e || (cb.eval(t0) - q).norm() > 1.1 * slack * e {
            continue;
        }
        let t0 = tb + wrap(t0 - tb);
        // Leaving `q` within a right angle of one another.
        let wb_same = ca.deriv(s0).dot(cb.deriv(t0)) > 0.0;
        let ways = [fa, if wb_same { fa } else { !fa }];
        // Out along each, where it stands thirty bands off and then comes back.
        let stop = |rng: &mut Rng, c: &Curve3<f64>, other: Oval, from: f64, ahead: bool| {
            let sign = if ahead { 1.0 } else { -1.0 };
            let (mut out, mut last) = (None::<f64>, 0.0);
            let back = rng.f() < 0.7;
            let top = 1.9 * PI;
            if back {
                for i in 1..=1500 {
                    let u = top * (f64::from(i) / 1500.0).powi(2);
                    let off = other.left(c.eval(from + sign * u)).0;
                    if out.is_none() && off.abs() > 30.0 * e {
                        out = Some(off.signum());
                    }
                    if out.is_some_and(|s| s != off.signum()) {
                        let (mut lo, mut hi) = (last, u);
                        for _ in 0..70 {
                            let m = 0.5 * (lo + hi);
                            if Some(other.left(c.eval(from + sign * m)).0.signum()) == out { lo = m } else { hi = m }
                        }
                        return (lo, true);
                    }
                    last = u;
                }
            }
            (rng.log(1e-3, 1.0).min(top), false)
        };
        let fb = ways[1];
        let mut ra = [stop(&mut rng, &ca, two, s0, false).0, stop(&mut rng, &ca, two, s0, true).0];
        let mut rb = [stop(&mut rng, &cb, one, t0, false).0, stop(&mut rng, &cb, one, t0, true).0];
        if stub {
            // One way out of the point both edges stop short.
            let side = rng.f() < 0.5;
            for (r, o, w) in [(&mut ra, one, if side { fa } else { !fa }), (&mut rb, two, if side { fb } else { !fb })] {
                r[usize::from(w)] = rng.log(get("R1_LO", 0.02), get("R1_HI", 4.0)) * e / o.curve().deriv(if o.a == one.a { s0 } else { t0 }).norm();
            }
        }
        let (mut one, mut two, mut s0, mut t0, mut fa, mut fb) = (one, two, s0, t0, fa, fb);
        if get("R1_KNOWN", 0.0) > 0.0 {
            let (o, s, f, w, t, g, runs) = known[nth % 2];
            (one, s0, fa, two, t0, fb) = (o, s, f, w, t, g);
            let away = |rng: &mut Rng, o: Oval, at: f64| rng.log(get("R1_LO", 0.02), get("R1_HI", 4.0)) * e / o.curve().deriv(at).norm();
            ra[usize::from(fa)] = runs[0];
            rb[usize::from(fb)] = runs[1];
            ra[usize::from(!fa)] = away(&mut rng, one, s0);
            rb[usize::from(!fb)] = away(&mut rng, two, t0);
        }
        let (ca, cb) = (one.curve(), two.curve());
        if ra[0] + ra[1] > 1.98 * PI || rb[0] + rb[1] > 1.98 * PI { continue; }
        let course = |curve: &Curve3<f64>, at: f64, r: [f64; 2]| touch_arc::Course { curve: curve.clone(), span: (at - r[0], at + r[1]), at, stops: true };
        let (a, b) = (course(&ca, s0, ra), course(&cb, t0, rb));
        let touch_arc::About::Touch(parting) = touch_arc::about(&a, &b, band()) else { continue };
        if parting.alike() != (fa == fb) { continue; }
        let on_a = parting.inside_first_by(a.at, a.curve.period()) > 0.0;
        let on_b = parting.swapped().inside_first_by(b.at, b.curve.period()) > 0.0;
        let ahead = |r: f64, w: bool| if w { r } else { -r };
        let truth = |w: [bool; 2]| -> Option<Leave> {
            let (ra, rb) = (ra[usize::from(w[0])], rb[usize::from(w[1])]);
            let (mut la, mut lb) = (0.0, 0.0);
            for i in 1..=400 {
                let f = f64::from(i) / 400.0;
                la += ca.deriv(s0 + ahead(ra * f, w[0])).norm() * ra / 400.0;
                lb += cb.deriv(t0 + ahead(rb * f, w[1])).norm() * rb / 400.0;
            }
            let (mut u, mut run, mut most) = (0.0, 0.0, 0.0f64);
            while run < la.min(lb) {
                let du = (0.02 * u).max(0.05 * e / one.a).min(0.01);
                run += ca.deriv(s0 + ahead(u, w[0])).norm() * du;
                u += du;
                let by = -two.left(ca.eval(s0 + ahead(u.min(ra), w[0]))).0 * if w[1] { 1.0 } else { -1.0 };
                most = most.max(by.abs());
                if by.abs() > 10.5 * e {
                    return Some(Leave::Beside(if by > 0.0 { NonzeroSign::Positive } else { NonzeroSign::Negative }));
                }
            }
            (most < 0.9 * e).then_some(Leave::Along)
        };
        // Whether the dropped check would have refused this pair.
        let refused = |w: [bool; 2]| {
            let of = [(parting, &a, on_a, w[0]), (parting.swapped(), &b, on_b, w[1])];
            of.into_iter().any(|(p, on, inside, w)| {
                let period = on.curve.period().unwrap();
                let run = |to: f64| if w { period.run_from(on.at, to) } else { period.run_from(to, on.at) };
                let out = run(if w { p.ends[1].0 } else { p.ends[0].0 });
                let len = run(if w { on.span.1 } else { on.span.0 });
                len <= out && !inside
            })
        };
        let slow = touch_arc::bend_slowly(&a, &b, band());
        for from in [[true, true], [true, false]] {
            let ways = [from[0], !from[0], from[1], !from[1]];
            let share = |leave: &dyn Fn([bool; 2]) -> Leave| {
                Pairs::<4>::of(|i, j| match (i, j) {
                    (0, 1) | (2, 3) => Leave::Round(None),
                    _ if (ways[i] == ways[j]) == parting.alike() => leave([ways[i], ways[j]]),
                    _ => Leave::Round(None),
                })
                .corners_share()
            };
            let z = Vec3::new(0.0, 0.0, 1.0);
            let new = |w: [bool; 2]| touch_arc::beside(&parting, [&a, &b], w, z, band()).unwrap_or(Leave::Unread);
            let now = share(&new);
            let old = share(&|w| if refused(w) { Leave::Unread } else { new(w) });
            let gap = std::cell::Cell::new(false);
            let want = share(&|w| truth(w).unwrap_or_else(|| { gap.set(true); Leave::Unread }));
            let grade = |got: Option<bool>| match (got, want) {
                (None, _) => "unread",
                _ if gap.get() || want.is_none() => "unscored",
                (g, w) if g == w => "right",
                _ => "WRONG",
            };
            let key = format!("{} {} now {} with the check {}", if slow { "slow " } else { "tight" }, if on_a && on_b { "in on both" } else { "IN ON ONE " }, grade(now), grade(old));
            if grade(now) == "WRONG" && grade(old) != "WRONG" && shown < 3 {
                shown += 1;
                let least = [one, two].map(|o| o.b.min(o.a).powi(2) / o.a.max(o.b) / e);
                println!("CAUGHT {key} got {now:?} want {want:?} from {from:?} least radii {least:.2?} eps\n   {one:?} at {s0} runs {ra:?}\n   {two:?} at {t0} runs {rb:?}\n   ends {:?}", parting.ends);
            }
            *table.entry(key).or_default() += 1;
        }
    }
    for (k, n) in table {
        println!("S {k} {n}");
    }
}

/// One pair at a time: what the reader says of two boxed directions is true of
/// each member's angle, and each member's own reading.
#[test]
fn r1_each_boxed_pair_says_what_its_members_do() {
    use crate::ray_order::Leave;
    use geom_core::{Interval, NonzeroSign::Positive};
    fn ask<T: geom::StoresFoot>(ds: [Vec3<T>; 2]) -> Leave {
        let (body, zero) = (Body::<T>::new(), T::zero());
        let geo = snapshot(&body);
        let o = Point3::new(zero, zero, zero);
        let one = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one()));
        let ray = |d: Vec3<T>| Ray {
            side: crate::validate::WedgeSide::of(&crate::star::corner::Leaving::fixture_from(d, one, o)),
            runs: Runs::Line(o, geom_core::UnitVec3::squared(d)),
            ahead: true,
        };
        let reader = RayReader { body: &body, geo: &geo, axis: Vec3::new(zero, zero, T::one()), angles: Angles::Asked, band: Band::linear(Tol::witness()).unwrap(), escalated: core::cell::Cell::default() };
        reader.of(ray(ds[0]), ray(ds[1]))
    }
    // The angles a reading claims, by its own words.
    let says = |l: Leave, a: f64| {
        let on = |w| if w == Positive { a } else { -a };
        match l {
            Leave::Along => a.abs() < 1e-6,
            Leave::Beside(w) => on(w) > 0.0 && on(w) < 60.0 + 1e-6,
            Leave::Round(Some(w)) => on(w) > 60.0 - 1e-6 && on(w) < 150.0 + 1e-6,
            Leave::Round(None) => a.abs() > 143.13,
            Leave::Half(w) => on(w) > 60.0 - 1e-6,
            Leave::Across => a.abs() > 120.0 - 1e-6,
            Leave::Wide(w) => on(w) > 30.0 - 1e-6 && on(w) < 150.0 + 1e-6,
            Leave::Unread => a.abs() < 60.0 + 1e-6,
            Leave::Open => true,
        }
    };
    let mut rng = Rng(0x2468_ACE1);
    let mut table = BTreeMap::<String, [usize; 2]>::new();
    for _ in 0..60_000 {
        let most = [0.0, 1e-3, 0.02, 0.05, 0.1, 0.2, 0.3][rng.of(7)];
        let x = 2.0 * PI * rng.f();
        let by = [60.0f64, 120.0, 143.1301, 150.0, 180.0, 360.0 * rng.f()][rng.of(6)].to_radians() * if rng.f() < 0.5 { 1.0 } else { -1.0 };
        let th = [x, x + by + 2.0 * most * (2.0 * rng.f() - 1.0)];
        let w = [most, most * [1.0, 0.3, 0.0][rng.of(3)]];
        let said = ask(core::array::from_fn(|i| {
            let iv = |v: f64| Interval::from_bounds(v - w[i], v + w[i]);
            Vec3::new(iv(th[i].cos()), iv(th[i].sin()), Interval::from_f64(0.0))
        }));
        let mut bad = false;
        for k in 0..40 {
            let m: [Vec3<f64>; 2] = core::array::from_fn(|j| {
                let mut by = || w[j] * if k % 2 == 0 { if rng.f() < 0.5 { -1.0 } else { 1.0 } } else { 2.0 * rng.f() - 1.0 };
                Vec3::new(th[j].cos() + by(), th[j].sin() + by(), 0.0)
            });
            let a = wrap(m[1].y.atan2(m[1].x) - m[0].y.atan2(m[0].x)).to_degrees();
            let own = ask(m);
            bad |= !says(said, a) || !says(own, a) || matches!(own, Leave::Half(_) | Leave::Across | Leave::Open);
        }
        let one = table.entry(format!("{said:?}")).or_default();
        one[usize::from(bad)] += 1;
    }
    for (k, [ok, bad]) in table {
        println!("P {k} true {ok} FALSE {bad}");
    }
}
