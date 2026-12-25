//! Review probe: random curved parts, shelled, offset one face at a time and
//! drafted, each outcome printed on one line keyed by the draw, so that two
//! kernels' logs can be compared. A sampler of its own reads each served
//! body: whether two edges of one face, or one edge with itself, come
//! together anywhere but at a shared corner.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use geom_core::{Angle, Point2, Point3, Tol, UnitVec3, Vec3, WorkAllowance};
use sweep::test_support::{extruded, sketch_at, try_revolved_about_y_at};
use test_utils::fuzz::Rng;
use topo::{Body, Draft, EdgeKey, FaceKey, NeutralPlane, VertexKey};

type Done = <f64 as topo::AtRestPolicy>::Finished;

fn tol() -> Tol {
    Tol::witness()
}
fn done(b: Body<f64>) -> Option<Done> {
    topo::finish(topo::Built::of(b), tol()).ok()
}

struct Edge {
    key: EdgeKey,
    ends: [VertexKey; 2],
    span: (f64, f64),
    curve: geom::Curve3<f64>,
}
impl Edge {
    fn at(&self, s: f64) -> Point3<f64> {
        self.curve.eval(self.span.0 + (self.span.1 - self.span.0) * s)
    }
}
fn edges_of(body: &Body<f64>, face: FaceKey) -> Vec<Edge> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = vec![];
    for cycle in topo::test_support::meeting::cycles_of(body, face) {
        for he in cycle {
            let key = body.get_half_edge(he).unwrap().edge;
            if !seen.insert(key) {
                continue;
            }
            let e = body.get_edge(key).unwrap();
            let Some(c) = body.get_curve_geom(e.curve).and_then(topo::CurveGeom::certified) else {
                continue;
            };
            let v = body.edge_vertices(key).unwrap();
            out.push(Edge { key, ends: [v.0, v.1], span: c.params(), curve: c.carrier().clone() });
        }
    }
    out
}

/// The least distance between two edges away from what they share, by a
/// grid and a shrinking search about its best places.
fn nearest(a: &Edge, b: &Edge, same: bool) -> Option<(f64, Point3<f64>)> {
    const N: usize = 160;
    let grid = |e: &Edge| (0..=N).map(|i| e.at(i as f64 / N as f64)).collect::<Vec<_>>();
    let (pa, pb) = (grid(a), grid(b));
    let long = |p: &[Point3<f64>]| p.windows(2).map(|w| (w[1] - w[0]).norm()).sum::<f64>();
    let scale = long(&pa).min(long(&pb));
    let mut shared = vec![];
    for (i, x) in a.ends.iter().enumerate() {
        for (j, y) in b.ends.iter().enumerate() {
            if x == y {
                shared.push((i as f64, j as f64));
            }
        }
    }
    // Away from a shared corner: past a fiftieth of either edge from it.
    let away = |s: f64, t: f64| {
        if same {
            let d = (s - t).abs();
            let round = a.ends[0] == a.ends[1];
            return d > 0.05 && !(round && d > 0.95);
        }
        shared.iter().all(|&(i, j)| (s - i).abs() > 0.002 || (t - j).abs() > 0.002)
    };
    let mut best: Vec<(f64, f64, f64)> = vec![];
    for i in 0..=N {
        for j in 0..=N {
            let (s, t) = (i as f64 / N as f64, j as f64 / N as f64);
            if away(s, t) {
                best.push(((pa[i] - pb[j]).norm(), s, t));
            }
        }
    }
    best.sort_by(|x, y| x.0.total_cmp(&y.0));
    best.truncate(12);
    let mut out: Option<(f64, Point3<f64>)> = None;
    for (mut d, mut s, mut t) in best {
        if d > 0.1 * scale + 0.1 {
            break;
        }
        let mut h = 1.0 / N as f64;
        for _ in 0..70 {
            let mut moved = false;
            for ds in [-1.0, 0.0, 1.0] {
                for dt in [-1.0, 0.0, 1.0] {
                    let (x, y) = ((s + ds * h).clamp(0.0, 1.0), (t + dt * h).clamp(0.0, 1.0));
                    if !away(x, y) {
                        continue;
                    }
                    let e = (a.at(x) - b.at(y)).norm();
                    if e < d {
                        (d, s, t, moved) = (e, x, y, true);
                    }
                }
            }
            if !moved {
                h *= 0.5;
            }
        }
        if out.is_none_or(|o| d < o.0) {
            out = Some((d, a.at(s)));
        }
    }
    out
}

/// Every place where a face's boundary meets itself, near enough to count.
pub(crate) fn meets_itself(body: &Body<f64>, only: Option<&[FaceKey]>) -> Vec<String> {
    let mut out = vec![];
    for (face, _) in body.faces() {
        if only.is_some_and(|o| !o.contains(&face)) {
            continue;
        }
        let edges = edges_of(body, face);
        for (i, a) in edges.iter().enumerate() {
            for (j, b) in edges.iter().enumerate().skip(i) {
                if i == j && matches!(a.curve.kind(), geom::CurveKind::Line) {
                    continue;
                }
                if let Some((d, at)) = nearest(a, b, i == j)
                    && d < 1e-7
                {
                    out.push(format!(
                        "{face:?} {:?}/{:?} {:?}/{:?} at ({:.4},{:.4},{:.4}) d {d:.1e}",
                        a.key, b.key, a.curve.kind(), b.curve.kind(), at.x, at.y, at.z
                    ));
                }
            }
        }
    }
    out
}

/// The body's signed volume by its own quadrature's name, for the logs.
fn volume(body: &Done) -> String {
    topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .map_or_else(|_| "?".into(), |p| format!("{:.9}", p.enclosure.volume))
}

fn kind(e: &impl core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let word = |s: &str| s.chars().take_while(|c| c.is_alphanumeric()).collect::<String>();
    let mut out = word(&s);
    if out == "NotValid" {
        return format!("{:.260}", s);
    }
    if let Some(at) = s.find("error: ") {
        let rest = &s[at + 7..];
        let inner = word(rest);
        out = format!("{out}/{inner}");
        if inner == "Op" || inner == "ResultNotClosed" {
            out = format!("{out}:{:.160}", rest);
        }
    }
    out
}

fn arcs(rng: &mut Rng, c: (f64, f64), r: (f64, f64), k: f64, bend: f64) -> Vec<(Point2<f64>, f64)> {
    let n = 3 + rng.below(4);
    let phase = rng.unit();
    (0..n)
        .map(|i| {
            let a = (i as f64 + phase + rng.range(-0.3, 0.3)) / n as f64 * core::f64::consts::TAU;
            let q = rng.range(r.0, r.1);
            let b = if rng.below(2) == 0 { 0.0 } else { rng.range(-bend, bend) };
            (Point2::new(k * (c.0 + q * a.cos()), k * (c.1 + q * a.sin())), b)
        })
        .collect()
}
fn circle(c: (f64, f64), r: f64, k: f64) -> Vec<(Point2<f64>, f64)> {
    vec![
        (Point2::new(k * (c.0 + r), k * c.1), 1.0),
        (Point2::new(k * (c.0 - r), k * c.1), 1.0),
    ]
}
fn prism(ring: Vec<(Point2<f64>, f64)>, z: (f64, f64), k: f64) -> Option<Body<f64>> {
    let ring = vec![profile::test_support::bulge_loop(ring)];
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        extruded(sketch_at(k * z.0), ring, k * (z.1 - z.0), tol())
    }))
    .ok()
}
fn boolean(a: Body<f64>, b: Body<f64>, add: bool) -> Option<Body<f64>> {
    let (a, b) = (done(a)?, done(b)?);
    let out = if add { topo::union(&a, &b, tol()) } else { topo::subtract(&a, &b, tol()) }.ok()?;
    let whole: &Body<f64> = &out.body()?.body;
    Some(whole.clone())
}

fn draw(rng: &mut Rng, k: f64) -> Option<(&'static str, Done)> {
    match rng.below(5) {
        // A prism with arcs in its outline and round or arc-sided holes.
        0 | 1 => {
            let mut b = prism(arcs(rng, (0.0, 0.0), (1.5, 3.0), k, 0.5), (0.0, 2.0), k)?;
            for _ in 0..rng.below(3) {
                let c = (rng.range(-1.5, 1.5), rng.range(-1.5, 1.5));
                let ring = if rng.below(2) == 0 {
                    circle(c, rng.range(0.15, 0.7), k)
                } else {
                    arcs(rng, c, (0.2, 0.7), k, 0.6)
                };
                let foot = if rng.below(2) == 0 { -1.0 } else { rng.range(0.3, 1.5) };
                b = boolean(b, prism(ring, (foot, 3.0), k)?, false)?;
            }
            Some(("prism", done(b)?))
        }
        // A box and a round post through or beside a wall of it.
        2 => {
            let b = prism(rect(3.0, 2.0, k), (0.0, 1.0), k)?;
            let c = (rng.range(0.0, 1.8), rng.range(0.0, 1.4));
            let ring = if rng.below(2) == 0 {
                circle(c, rng.range(0.2, 0.9), k)
            } else {
                arcs(rng, c, (0.2, 0.9), k, 0.5)
            };
            let b = boolean(b, prism(ring, (0.4, rng.range(1.2, 2.5)), k)?, true)?;
            Some(("post", done(b)?))
        }
        // A solid about one axis, off it or on it.
        _ => {
            let axis = rng.below(2) == 0;
            let n = 2 + rng.below(4);
            let mut ring = vec![];
            let lo = if axis { 0.0 } else { rng.range(0.3, 1.2) };
            let mut y = 0.0;
            ring.push((Point2::new(k * lo, 0.0), 0.0));
            for i in 0..n {
                let bend = if rng.below(2) == 0 { 0.0 } else { rng.range(-0.6, 0.6) };
                let r = lo + rng.range(0.4, 2.0);
                ring.push((Point2::new(k * r, k * y), bend));
                if i + 1 < n {
                    y += rng.range(0.0, 1.2);
                }
            }
            let last = ring.len() - 1;
            ring[last].1 = 0.0;
            ring.push((Point2::new(k * lo, k * y), 0.0));
            let rev = if rng.below(4) == 0 {
                sweep::Revolution::Partial(rng.range(0.5, 5.5))
            } else {
                sweep::Revolution::Full
            };
            let b = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                try_revolved_about_y_at(ring, rev, tol()).ok()
            }))
            .ok()??;
            Some(("revolved", done(b)?))
        }
    }
}
fn rect(x: f64, y: f64, k: f64) -> Vec<(Point2<f64>, f64)> {
    [(-x, -y), (x, -y), (x, y), (-x, y)]
        .map(|(a, b)| (Point2::new(k * a, k * b), 0.0))
        .to_vec()
}

fn say<T>(what: &str, r: std::thread::Result<Result<T, String>>, good: impl Fn(T) -> String) {
    match r {
        Ok(Ok(t)) => println!("R {what} SERVED {}", good(t)),
        Ok(Err(e)) => println!("R {what} refused {e}"),
        Err(_) => println!("R {what} PANIC"),
    }
}

#[test]
fn r16a_compare() {
    let env = |n: &str, d: f64| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (from, count, k) = (env("R16_FROM", 0.0) as u64, env("R16_COUNT", 5.0) as u64, env("R16_SCALE", 1.0));
    std::panic::set_hook(Box::new(|_| {}));
    for seed in from..from + count {
        let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9).wrapping_add(17));
        let Some((name, part)) = draw(&mut rng, k) else {
            continue;
        };
        if !meets_itself(&part, None).is_empty() {
            println!("P {seed} {name} the operand meets itself: {:?}", meets_itself(&part, None));
        }
        let faces: Vec<FaceKey> = part.faces().map(|(f, _)| f).collect();
        println!("P {seed} {name} faces {}", faces.len());
        for turn in 0..3 {
            let t = k * rng.log_uniform(0.02, 0.6);
            let open = if rng.below(2) == 0 { vec![] } else { vec![faces[rng.below(faces.len())]] };
            let what = format!("{seed} {name} shell{turn} t={t:.4} open={open:?}");
            let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                topo::shell_open(&part, t, &open, tol(), WorkAllowance::ONE).map_err(|e| kind(&e))
            }));
            say(&what, r, |s| format!("v {} meets {:?}", volume(&s.body), meets_itself(&s.body, None)));
        }
        for turn in 0..3 {
            let face = faces[rng.below(faces.len())];
            let d = k * rng.log_uniform(0.02, 0.8) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let what = format!("{seed} {name} offset{turn} {face:?} by {d:.4}");
            let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                let mut b: Body<f64> = (*part).clone();
                topo::replace_face_offset(&mut b, face, d, tol(), WorkAllowance::ONE)
                    .map_err(|e| kind(&e).replace("ReplaceFaceError/", ""))
                    .map(|_| b)
            }));
            say(&what, r, |b| format!("meets {:?}", meets_itself(&b, None)));
        }
        if name != "revolved" {
            for turn in 0..2 {
                let walls: Vec<FaceKey> = faces
                    .iter()
                    .copied()
                    .filter(|&f| matches!(part.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().z.abs() < 0.5))
                    .collect();
                if walls.is_empty() {
                    continue;
                }
                let wall = walls[rng.below(walls.len())];
                let (deg, z) = (rng.range(-25.0, 25.0), k * rng.range(0.0, 2.0));
                let what = format!("{seed} {name} draft{turn} {wall:?} by {deg:.3} at {z:.3}");
                let draft = Draft {
                    pull: UnitVec3::exact_z(),
                    neutral: NeutralPlane { origin: Point3::new(0.0, 0.0, z), normal: UnitVec3::exact_z() },
                    angle: Angle::radians(deg.to_radians()),
                };
                let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                    topo::draft_faces(&part, &[wall], draft, tol()).map_err(|e| kind(&e))
                }));
                say(&what, r, |s| format!("v {} meets {:?}", volume(&s.body), meets_itself(&s.body, None)));
            }
        }
    }
    let _ = Vec3::<f64>::unit_x();
}

/// Halves the wall of each shell that the new readings refuse until it
/// serves, or says what it refuses instead; and says whether the face the
/// refusal names bounds both edges that it names.
#[test]
fn r16a_cure() {
    use topo::{ReplaceFaceError as R, ShellError as S};
    let env = |n: &str, d: f64| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (from, count, k) = (env("R16_FROM", 0.0) as u64, env("R16_COUNT", 5.0) as u64, env("R16_SCALE", 1.0));
    std::panic::set_hook(Box::new(|_| {}));
    for seed in from..from + count {
        let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9).wrapping_add(17));
        let Some((name, part)) = draw(&mut rng, k) else { continue };
        let first = k * rng.log_uniform(0.05, 0.6);
        let run = |t: f64| topo::shell_open(&part, t, &[], tol(), WorkAllowance::ONE);
        let Err(e) = run(first) else { continue };
        let S::Face { face, error } = &e else { continue };
        let ours = |e: &R<f64>| matches!(e, R::MovedEdgesMeet { .. } | R::MovedEdgesUnread { .. } | R::MovedCornersPass { .. } | R::Escalated { .. });
        if !ours(error) {
            continue;
        }
        if let R::MovedEdgesMeet { edge, other } = &**error {
            let faces = |e: EdgeKey| -> Vec<FaceKey> {
                part.faces().map(|(f, _)| f).filter(|&f| edges_of(&part, f).iter().any(|x| x.key == e)).collect()
            };
            let (a, b) = (faces(*edge), faces(*other));
            println!("N {seed} {name} face named {} both edges ({face:?} of {a:?} and {b:?})",
                if a.contains(face) && b.contains(face) { "bounds" } else { "MISSES" });
        }
        let mut t = first;
        let mut out = String::new();
        for _ in 0..10 {
            t *= 0.5;
            match run(t) {
                Ok(_) => {
                    out = format!("CURED at {:.5}", t / k);
                    break;
                }
                Err(e) => out = format!("t {:.5} {}", t / k, kind(&e)),
            }
        }
        println!("U {seed} {name} {} at {:.4} -> {out:.200}", kind(&e), first / k);
    }
}

/// One draw's shells in full: the refusal, or, where one is served, how
/// near each two edges of a cavity face come away from a shared corner.
#[test]
fn r16a_why() {
    let env = |n: &str, d: f64| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (seed, k, only) = (env("R16_FROM", 0.0) as u64, env("R16_SCALE", 1.0), env("R16_TURN", 0.0) as usize);
    let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9).wrapping_add(17));
    let Some((name, part)) = draw(&mut rng, k) else { return };
    let faces: Vec<FaceKey> = part.faces().map(|(f, _)| f).collect();
    for turn in 0..3 {
        let t = k * rng.log_uniform(0.02, 0.6);
        let open = if rng.below(2) == 0 { vec![] } else { vec![faces[rng.below(faces.len())]] };
        if turn != only {
            continue;
        }
        println!("W {seed} {name} t {t:e} open {open:?}");
        match topo::shell_open(&part, t, &open, tol(), WorkAllowance::ONE) {
            Err(e) => {
                println!("W refused {e:?}");
                println!("W says {e}");
                if let topo::ShellError::Face { error, .. } = &e
                    && let topo::ReplaceFaceError::MovedEdgesUnread { edge, other, .. } | topo::ReplaceFaceError::MovedEdgesMeet { edge, other } = &**error
                {
                    for (f, _) in part.faces() {
                        let es = edges_of(&part, f);
                        for x in es.iter().filter(|x| x.key == *edge || x.key == *other) {
                            println!("W {f:?} {:?} {:?} {:?}->{:?} ends {:?}", x.key, x.curve.kind(), x.at(0.0), x.at(1.0), x.ends);
                        }
                    }
                }
            }
            Ok(s) => {
                println!("W served, rest of pairs nearer than 100 eps away from a shared corner:");
                for (f, _) in s.body.faces() {
                    let es = edges_of(&s.body, f);
                    for (i, a) in es.iter().enumerate() {
                        for b in &es[i + 1..] {
                            if let Some((d, at)) = nearest(a, b, false) && d < 100.0 * tol().eps() {
                                let joined = a.ends.iter().any(|v| b.ends.contains(v));
                                println!("W {f:?} {:?}/{:?} {:?}/{:?} joined {joined} {:.2} eps at {at:?}; lengths {:.1e} {:.1e}", a.key, b.key, a.curve.kind(), b.curve.kind(), d / tol().eps(), (a.at(0.5) - a.at(0.0)).norm() * 2.0, (b.at(0.5) - b.at(0.0)).norm() * 2.0);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The plainest round parts, over sizes: a rod, a tube, a cone, a dome and
/// a post on a block, each shelled at a tenth of its radius, with the
/// closed form of the wall's volume beside it for the rod.
#[test]
fn r16a_round() {
    let say = |name: &str, r: f64, b: Option<Body<f64>>, t: f64, want: Option<f64>| {
        let Some(b) = b.and_then(done) else {
            return println!("O {name} r {r:e} no part");
        };
        for open in [false, true] {
            let top = b.faces().map(|(f, _)| f).filter(|&f| matches!(b.face_surface(f),
                Ok(geom::Surface::Plane { frame, .. }) if frame.axis().z.abs() > 0.9 || frame.axis().y.abs() > 0.9)).last();
            let open: Vec<FaceKey> = if open { top.into_iter().collect() } else { vec![] };
            let how = match topo::shell_open(&b, t, &open, tol(), WorkAllowance::ONE) {
                Ok(s) => {
                    let v = topo::mass_properties(&s.body, tol(), topo::test_support::pinned_resolution(tol())).map(|p| p.enclosure.volume);
                    let off = want.filter(|_| open.is_empty()).zip(v.ok()).map(|(w, v)| format!("volume off by {:.1e} of it", (v - w).abs() / w));
                    format!("SERVED {}", off.unwrap_or_default())
                }
                Err(e) => kind(&e),
            };
            println!("O {name} r {r:e} t {t:e} {} {how}", if open.is_empty() { "closed" } else { "open" });
        }
    };
    let pi = core::f64::consts::PI;
    for r in [1.0, 0.1, 0.01, 1e-3, 3e-4, 1e-4] {
        let t = 0.1 * r;
        say("rod", r, prism(circle((0.0, 0.0), 1.0, r), (0.0, 2.0), r), t,
            Some(pi * r * r * 2.0 * r - pi * (r - t).powi(2) * (2.0 * r - 2.0 * t)));
        let ring = |v: &[(f64, f64, f64)]| v.iter().map(|&(x, y, b)| (Point2::new(r * x, r * y), b)).collect::<Vec<_>>();
        let turned = |v: &[(f64, f64, f64)]| try_revolved_about_y_at(ring(v), sweep::Revolution::Full, tol()).ok();
        say("tube", r, turned(&[(0.4, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.5, 0.0), (0.4, 1.5, 0.0)]), 0.5 * t, None);
        say("frustum", r, turned(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.6, 1.5, 0.0), (0.0, 1.5, 0.0)]), t, None);
        say("dome", r, turned(&[(0.0, 0.0, 0.0), (1.0, 0.0, (pi / 8.0).tan()), (0.0, 1.0, 0.0)]), t, None);
        let block = prism(rect(3.0, 2.0, r), (0.0, 1.0), r);
        let post = prism(circle((0.5, 0.2), 1.0, r), (0.4, 2.5), r);
        say("post on a block", r, block.zip(post).and_then(|(a, b)| boolean(a, b, true)), t, None);
        let block = prism(rect(3.0, 2.0, r), (0.0, 1.0), r);
        let hole = prism(circle((0.5, 0.2), 1.0, r), (-1.0, 2.5), r);
        say("bored block", r, block.zip(hole).and_then(|(a, b)| boolean(a, b, false)), t, None);
    }
}
