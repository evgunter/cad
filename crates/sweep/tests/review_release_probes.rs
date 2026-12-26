//! Review probes of `topo::releases_along` and `topo::least_draft`.
//! They print what they find; what is asserted is what should hold.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods)]

use core::f64::consts::PI;
use geom_core::{Angle, Band, Point2, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::{ball_poled_y, corners, extruded, finished, sketch_at};
use topo::{Body, FaceKey, FinishedBody as _, LeastDraft, Release, least_draft, releases_along};

type P = [f64; 3];
type Done = <f64 as topo::AtRestPolicy>::Finished;

fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }
fn eps() -> f64 { band().zero() }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn plus(a: P, b: P, t: f64) -> P { [a[0] + b[0] * t, a[1] + b[1] * t, a[2] + b[2] * t] }
fn unit(a: P) -> P { let n = dot(a, a).sqrt(); [a[0] / n, a[1] / n, a[2] / n] }
fn square_to(p: P) -> [P; 2] {
    let o = if p[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = unit(plus(o, p, -dot(o, p)));
    [u, [p[1] * u[2] - p[2] * u[1], p[2] * u[0] - p[0] * u[2], p[0] * u[1] - p[1] * u[0]]]
}
fn dir(p: P) -> UnitVec3<f64> { UnitVec3::squared(Vec3::new(p[0], p[1], p[2])) }

fn turned(pts: &[(f64, f64, f64)]) -> Option<Body<f64>> {
    let l = bulge_loop(pts.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect());
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![l]).validate(tol()).ok()?;
    let axis = sweep::RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let made = sweep::revolve(&profile, axis, sweep::Revolution::Full, tol()).ok()?;
    Some(topo::LeafBody::into_body(made.body))
}
fn lathe(pts: &[(f64, f64)]) -> Body<f64> {
    turned(&pts.iter().map(|&(x, y)| (x, y, 0.0)).collect::<Vec<_>>()).expect("turns")
}
fn prism(pts: &[(f64, f64)], z: (f64, f64)) -> Body<f64> {
    extruded(sketch_at(z.0), vec![bulge_loop(corners(pts))], z.1 - z.0, tol())
}
fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    sweep::test_support::brick(x, y, z, tol())
}
fn done(b: Body<f64>) -> Done { finished("a part", b, tol()) }
fn all(b: &Body<f64>) -> Vec<FaceKey> { b.face_views().map(|f| f.key()).collect() }
fn say(r: &Release<f64>) -> &'static str {
    match r { Release::Proven => "PROVEN", Release::Refuted(_) => "REFUTED", _ => "OPEN" }
}
fn boxed(op: &str, a: &Done, b: &Done) -> Option<Done> {
    let r = match op {
        "+" => topo::union(a, b, tol()),
        "-" => topo::subtract(a, b, tol()),
        _ => topo::intersect(a, b, tol()),
    };
    Some(r.ok()?.body()?.body.clone())
}

/// The faces of one kind put on one surface record, each side kept, which a
/// body may hold ("one chart, opposed senses").
fn on_one_record(name: &str, part: &Done, kind: geom::SurfaceKind) -> Option<Done> {
    use topo::construction::{Construct as _, Rechart, Redescription};
    let faces: Vec<_> = part.face_views().filter(|f| f.surface().unwrap().kind() == kind).map(|f| (f.key(), f.sense())).collect();
    let key = part.get_face(faces[0].0).unwrap().surface;
    println!("{name}: {} faces on {kind:?}, records {:?}", faces.len(), faces.iter().map(|f| part.get_face(f.0).unwrap().surface).collect::<Vec<_>>());
    let moved: Vec<_> = faces.iter().filter(|f| part.get_face(f.0).unwrap().surface != key).collect();
    if moved.is_empty() { return Some(part.clone()); }
    for flip in [false, true] {
        let mut body: Body<f64> = (**part).clone();
        let mut fine = true;
        for (face, sense) in &moved {
            let chart = Rechart::shared(key, *face, geom_brep::FaceSense::of_same_sense(sense.same_sense() != flip));
            let charts = vec![chart];
            let Ok(specs) = body.carried_redescriptions(&charts) else { fine = false; println!("{name}: no specs"); break };
            if let Err(e) = body.set_face_surfaces_describing(charts, &Redescription::keeping_curves(specs), tol()) { println!("{name} flip {flip}: {e:?}"); fine = false; break }
        }
        if !fine { continue }
        match std::panic::catch_unwind(|| done(body)) { Ok(b) => return Some(b), Err(_) => println!("{name} flip {flip}: does not finish") }
    }
    None
}

/// Two sides of one cylinder: a half rod under a block grooved by the same
/// rod, joined at one end only.
#[test]
fn two_sides_of_one_cylinder() {
    let circle = profile::circle(Point2::new(0.0, 0.0), 1.0, tol()).unwrap();
    let rod = done(extruded(sketch_at(0.0), vec![circle.into()], 2.0, tol()));
    let half = boxed("-", &rod, &done(brick((-3.0, 3.0), (-0.2, 3.0), (-1.0, 3.0)))).expect("half");
    let top = done(brick((-0.8, 0.8), (0.1, 2.0), (0.0, 2.0)));
    let top = boxed("-", &top, &rod).expect("grooved");
    let bridge = done(brick((-0.4, 0.4), (-0.5, 1.5), (1.3, 1.8)));
    let part = boxed("+", &half, &bridge).and_then(|b| boxed("+", &b, &top)).expect("joined");
    let keys: Vec<_> = part.face_views().map(|f| (f.surface().unwrap().kind(), part.get_face(f.key()).unwrap().surface, f.sense())).collect();
    println!("{keys:?}");
    let part = on_one_record("two sides", &part, geom::SurfaceKind::Cylinder).expect("one record");
    for p in [[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]] {
        let r = releases_along(&part, dir(p), band(), tol());
        println!("two sides: {} {r:?}", say(&r));
        assert!(!matches!(r, Release::Proven), "a false proof");
    }
}

/// Two nappes of one cone: a funnel over a ring with the mirror cone cut
/// from under it, joined by a post.
#[test]
fn two_nappes_of_one_cone() {
    let funnel = done(lathe(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));
    let ring = done(lathe(&[(1.0, -1.0), (1.0, -0.4), (0.4, -0.4)]));
    // One double cone for both: the shapes drawn apart, on one apex.
    let post = done(brick((0.65, 0.75), (-0.5, 0.9), (-0.05, 0.05)));
    let part = boxed("+", &ring, &post).and_then(|b| boxed("+", &b, &funnel)).expect("joined");
    let keys: Vec<_> = part.face_views().map(|f| (f.surface().unwrap().kind(), part.get_face(f.key()).unwrap().surface, f.sense())).collect();
    println!("{keys:?}");
    for p in [[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]] {
        let r = releases_along(&part, dir(p), band(), tol());
        println!("two nappes: {} {r:?}", say(&r));
        assert!(!matches!(r, Release::Proven), "a false proof");
    }
}

/// The groove of one solid is filled by two others but for a slit where the
/// search looks: does `reach` hold?
#[test]
fn a_reach_past_another_solid() {
    let groove = [(-1.0, -1.0), (1.0, -1.0), (1.0, -0.4), (0.2, 0.1), (1.0, 0.4), (1.0, 1.0), (-1.0, 1.0)];
    let g = done(prism(&groove, (0.0, 1.0)));
    for h in [0.01, 1e-4, 100.0 * eps(), 15.0 * eps(), 5.0 * eps(), 0.5 * eps()] {
        let mut b = (*g).clone();
        let mut at = Vec::new();
        for k in 0..8 { at.push((2.0 * k as f64 + 1.0) / 16.0); }
        let mut z = -0.1;
        for c in at.iter().copied().chain([1.2]) {
            let filler = done(prism(&[(0.1, -0.7), (1.2, -0.7), (1.2, 0.7), (0.1, 0.7)], (z, c - h)));
            topo::graft_disjoint(&mut b, &filler).unwrap();
            z = c + h;
        }
        let Ok(b) = std::panic::catch_unwind(|| done(b)) else { println!("h {h}: not finished"); continue };
        let r = releases_along(&b, dir([0.0, 1.0, 0.0]), band(), tol());
        match &r {
            Release::Refuted(u) => println!("slit half {h}: REFUTED reach {} gap {} at {:?}", u.reach, u.gap, u.from),
            _ => println!("slit half {h}: {}", say(&r)),
        }
    }
}

/// Two nappes of one cone, and two sides of one ball, by one turning: a post
/// joins what is under the surface's lower part to what is over its upper.
#[test]
fn two_sides_by_one_turning() {
    let nappes = turned(&[(0.0, 0.0, 0.0), (1.0, -1.0, 0.0), (1.0, -0.1, 0.0), (0.2, -0.1, 0.0), (0.2, 0.2, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)]);
    let arc = |a: (f64, f64), b: (f64, f64)| { let t = b.1.atan2(b.0) - a.1.atan2(a.0); (t / 4.0).tan() };
    let (foot, up, rim) = ((0.8, -0.6), (0.2, 0.96_f64.sqrt()), (0.8, 0.6));
    let ball = turned(&[(0.0, -1.0, arc((0.0, -1.0), foot)), (foot.0, foot.1, 0.0), (0.8, -0.5, 0.0), (0.2, -0.5, 0.0), (up.0, up.1, arc(up, rim)), (rim.0, rim.1, 0.0), (0.8, 1.5, 0.0), (0.0, 1.5, 0.0)]);
    for (name, body) in [("nappes", nappes), ("ball", ball)] {
        let Some(body) = body else { println!("{name}: not built"); continue };
        let Ok(part) = std::panic::catch_unwind(|| done(body)) else { println!("{name}: not finished"); continue };
        for f in part.face_views() { println!("{name}: {:?} {:?} {:?}", f.surface().unwrap().kind(), part.get_face(f.key()).unwrap().surface, f.sense()); }
        let r = releases_along(&part, dir([0.0, 1.0, 0.0]), band(), tol());
        println!("{name}: {} {r:?}", say(&r));
        let kind = if name == "ball" { geom::SurfaceKind::Sphere } else { geom::SurfaceKind::Cone };
        let part = on_one_record(name, &part, kind).expect("one record");
        for p in [[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]] {
            let r = releases_along(&part, dir(p), band(), tol());
            println!("{name}, one record: {} {r:?}", say(&r));
            assert!(!matches!(r, Release::Proven), "{name}: a false proof");
        }
    }
}

// ---- Drawn solids by booleans, held to the material as a formula. ----

type Holds = std::rc::Rc<dyn Fn(P) -> bool>;

fn primitive(rng: &mut test_utils::fuzz::Rng) -> Option<(Done, Holds)> {
    let mut r = |a: f64, b: f64| rng.range(a, b);
    let pick = (r(0.0, 5.0)) as u32;
    Some(match pick {
        0 => {
            let lo = [r(-1.0, 0.2), r(-1.0, 0.2), r(-1.0, 0.2)];
            let hi = [lo[0] + r(0.3, 1.2), lo[1] + r(0.3, 1.2), lo[2] + r(0.3, 1.2)];
            (done(brick((lo[0], hi[0]), (lo[1], hi[1]), (lo[2], hi[2]))), std::rc::Rc::new(move |p| (0..3).all(|i| lo[i] < p[i] && p[i] < hi[i])))
        }
        1 => {
            let (c, rad) = ([r(-0.5, 0.5), r(-0.5, 0.5), r(-0.5, 0.5)], r(0.3, 0.8));
            (done(ball_poled_y(rad, Vec3::new(c[0], c[1], c[2]), tol())), std::rc::Rc::new(move |p| { let d = plus(p, c, -1.0); dot(d, d) < rad * rad }))
        }
        2 => {
            let (c, rad, z0, z1) = ((r(-0.5, 0.5), r(-0.5, 0.5)), r(0.2, 0.6), r(-1.0, -0.2), r(0.2, 1.0));
            let circle = profile::circle(Point2::new(c.0, c.1), rad, tol()).ok()?;
            (done(extruded(sketch_at(z0), vec![circle.into()], z1 - z0, tol())), std::rc::Rc::new(move |p| (p[0] - c.0).powi(2) + (p[1] - c.1).powi(2) < rad * rad && z0 < p[2] && p[2] < z1))
        }
        3 => {
            let (a, b, y0, y1) = (r(0.1, 1.0), r(0.1, 1.0), r(-1.0, -0.2), r(0.2, 1.0));
            let body = turned(&[(0.0, y0, 0.0), (a, y0, 0.0), (b, y1, 0.0), (0.0, y1, 0.0)])?;
            (done(body), std::rc::Rc::new(move |p| y0 < p[1] && p[1] < y1 && p[0].hypot(p[2]) < a + (b - a) * (p[1] - y0) / (y1 - y0)))
        }
        _ => {
            let (big, small) = (r(0.5, 0.9), r(0.1, 0.4));
            let circle = profile::circle(Point2::new(big, 0.0), small, tol()).ok()?;
            let profile = Profile::new(SketchPlane::<f64>::xy(), vec![circle.into()]).validate(tol()).ok()?;
            let axis = sweep::RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
            let made = sweep::revolve(&profile, axis, sweep::Revolution::Full, tol()).ok()?;
            (done(topo::LeafBody::into_body(made.body)), std::rc::Rc::new(move |p| (p[0].hypot(p[2]) - big).powi(2) + p[1] * p[1] < small * small))
        }
    })
}

/// Stretches past `least` long, of material and of air between.
fn stretches(holds: &dyn Fn(P) -> bool, at: P, p: P, far: f64, n: usize) -> usize {
    let (mut c, mut was) = (0, false);
    for k in 0..=n {
        let is = holds(plus(at, p, far * (2.0 * k as f64 / n as f64 - 1.0)));
        c += usize::from(is && !was);
        was = is;
    }
    c
}

#[test]
fn drawn_booleans() {
    let mut rng = test_utils::fuzz::start("review_release_drawn_booleans");
    let (mut n, mut proven, mut refuted, mut open, mut wrong, mut open_false) = (0, 0, 0, 0, 0, 0);
    let want = std::env::var("DRAWS").ok().and_then(|x| x.parse().ok()).unwrap_or(150);
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    while n < want {
        let Some((mut body, mut holds)) = primitive(&mut rng) else { continue };
        for _ in 0..rng.below(3) {
            let Some((next, other)) = primitive(&mut rng) else { continue };
            let op = ["+", "-", "-", "*"][rng.below(4) as usize];
            let Ok(Some(b)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| boxed(op, &body, &next))) else { continue };
            body = b;
            let was = holds.clone();
            holds = match op { "+" => std::rc::Rc::new(move |p| was(p) || other(p)), "-" => std::rc::Rc::new(move |p| was(p) && !other(p)), _ => std::rc::Rc::new(move |p| was(p) && other(p)) };
        }
        n += 1;
        // Now and then moved far off, with its pull.
        let far_off = rng.below(3) == 0;
        let turn = geom_core::RigidMotion::rotation(dir([rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(0.1, 1.0)]), rng.range(0.0, 3.0)).unwrap();
        let shift = Vec3::new(rng.range(-300.0, 300.0), rng.range(-300.0, 300.0), rng.range(-300.0, 300.0));
        for _ in 0..3 {
            let a = rng.range(0.0, 6.28);
            let p = match rng.below(5) { 0 => [1.0, 0.0, 0.0], 1 => [0.0, 1.0, 0.0], 2 => [0.0, 0.0, 1.0], 3 => [a.cos(), a.sin(), 0.0], _ => unit([a.cos(), a.sin(), rng.range(-2.0, 2.0)]) };
            let r = releases_along(&body, dir(p), band(), tol());
            let back = releases_along(&body, dir([-p[0], -p[1], -p[2]]), band(), tol());
            if say(&r) != say(&back) { wrong += 1; println!("WRONG back: {} {} p {p:?}", say(&r), say(&back)); }
            if far_off && let Ok(moved) = body.moved(&turn, tol()).and_then(|b| b.moved(&geom_core::RigidMotion::translation(shift).unwrap(), tol())) {
                let m = releases_along(&moved, turn.turn(dir(p)), band(), tol());
                *kinds.entry("moves".into()).or_default() += 1;
                if say(&m) != say(&r) { println!("MOVED: {} becomes {} p {p:?} {r:?} {m:?}", say(&r), say(&m)); *kinds.entry(format!("moved {} {}", say(&r), say(&m))).or_default() += 1; }
            }
            let [u, v] = square_to(p);
            let doubled = || { let mut most = 0; for i in 0..41 { for j in 0..41 {
                let q = plus(plus([0.0; 3], u, (i as f64 + 0.4142) / 20.5 * 2.2 - 2.2), v, (j as f64 + 0.3711) / 20.5 * 2.2 - 2.2);
                most = most.max(stretches(&*holds, q, p, 2.6, 520)); } } most };
            match &r {
                Release::Proven => { proven += 1; let d = doubled(); if d > 1 { wrong += 1; println!("WRONG proven, {d}, p {p:?}"); } }
                Release::Refuted(f) => {
                    refuted += 1;
                    let at = |p: geom_core::Point3<f64>| [p.x, p.y, p.z];
                    let (from, to) = (at(f.from), at(f.to));
                    let mut bad = |what: &str| { wrong += 1; println!("WRONG {what}: {f:?} p {p:?}"); };
                    let near = 1e-7_f64.min(f.gap * 1e-3).max(1e-12);
                    if !holds(plus(from, p, -near)) || holds(plus(from, p, near)) || holds(plus(to, p, -near)) || !holds(plus(to, p, near)) { if f.reach > 1e-5 { bad("ends"); } }
                    for k in 0..36 { let t = k as f64 * PI / 18.0; for part in [0.995, 0.6, 0.25] {
                        let q = plus(plus(plus(from, p, f.gap * 0.5), u, f.reach * part * t.cos()), v, f.reach * part * t.sin());
                        // Out from either end by steps of a fiftieth of the way come,
                        // since the material there can be as thin as it likes.
                        let solid = |way: f64| { let end = plus(q, p, way * f.gap / 2.0); (0..1100).any(|k| { let off = 2.0 * f.gap * 0.98_f64.powi(k); holds(plus(end, p, way * off)) || off < f.gap / 2.0 && holds(plus(end, p, -way * off)) }) };
                        let (solid_before, solid_after) = (solid(-1.0), solid(1.0));
                        let air = (0..400).any(|i| !holds(plus(q, p, f.gap * (i as f64 / 400.0 - 0.5))));
                        if !(solid_before && solid_after && air) { bad(&format!("reach {k} {part} {solid_before} {solid_after} {air}")); }
                    } }
                }
                Release::NotDecided { against, with } => { open += 1; if doubled() > 1 { open_false += 1; }
                    let k = |u: &topo::Unproven| format!("{u:?}").split(|c: char| !c.is_alphabetic()).next().unwrap().to_owned();
                    *kinds.entry(format!("{}/{}", k(against), k(with))).or_default() += 1; }
            }
        }
    }
    println!("{n} bodies: proven {proven} refuted {refuted} open {open} (of which doubled {open_false}), wrong {wrong}; {kinds:?}");
    assert_eq!(wrong, 0);
}

// ---- Least draft. ----

fn angle(a: f64) -> Angle<f64> { Angle::radians(a) }

/// A drafted boss with a round foot and a round rim, on a plate.
fn boss(th: f64, r: f64, h: f64, f: f64) -> Vec<(f64, f64, f64)> {
    let (s, c) = th.sin_cos();
    let xc = r + f * (1.0 - s) / c;
    let xt = r - (f + (h - f) * s) / c;
    let b = ((PI / 2.0 - th) / 4.0).tan();
    vec![(0.0, -1.0, 0.0), (3.0 * r, -1.0, 0.0), (3.0 * r, 0.0, 0.0), (xc, 0.0, -b), (xc - f * c, f - f * s, 0.0), (xt + f * c, h - f + f * s, b), (xt, h, 0.0), (0.0, h, 0.0)]
}

#[test]
fn a_boss_asked_its_own_draft() {
    let mut open = 0; let mut asked = std::collections::BTreeMap::<String, usize>::new();
    for deg in [0.5, 1.0, 2.0, 3.0, 5.0, 10.0] { for (r, h, f) in [(0.02, 0.03, 0.002), (0.5, 0.4, 0.05), (5.0, 3.0, 0.4)] {
        let th = f64::to_radians(deg);
        let pts = boss(th, r, h, f);
        for (what, body) in [("turned", turned(&pts)), ("drawn", Some(extruded(sketch_at(0.0), vec![bulge_loop(pts.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect())], r, tol())))] {
            let Some(body) = body else { println!("{what} {deg} {r}: not built"); continue };
            let tilt = geom_core::RigidMotion::rotation(dir([1.0, 2.0, 0.5]), 0.7).unwrap();
            let body2 = topo::transform_rigid(&body, &tilt).unwrap();
            for (pose, b, p) in [("as drawn", &body, dir([0.0, 1.0, 0.0])), ("turned", &body2, tilt.turn(dir([0.0, 1.0, 0.0])))] {
                for face in b.face_views() {
                    let kind = face.surface().unwrap().kind();
                    let n = |q: f64| match least_draft(b, &[face.key()], p, angle(q), band()).unwrap() { LeastDraft::Held => "held".to_owned(), LeastDraft::Short(s) => format!("SHORT by {}..{}", s.short.below, s.short.above), LeastDraft::NotDecided { why, .. } => format!("OPEN {why:?}") };
                    let none = n(0.01 * th);
                    *asked.entry(format!("{kind:?} {none}").chars().take(16).collect::<String>()).or_default() += 1;
                    if none != "held" { continue; } // an upright side, or an end
                    for (q, at) in [(1.0, "its own"), (0.99, "0.99"), (0.9, "0.9"), (0.5, "half")] {
                        let said = n(q * th);
                        if said != "held" { open += 1; println!("{what} {pose} {deg} deg r {r} f {f} {kind:?} asked {at}: {said}"); }
                    }
                }
            }
        }
    } }
    println!("{open} not held; faces {asked:?}");
}

/// Traces steepest lines over a surface given by its normal and its foot,
/// and gives the most that one falls behind and the heights that are short.
fn traced(under: &dyn Fn(P) -> (P, P), on: &dyn Fn(P) -> bool, starts: &[P], p: P, th: f64, dl: f64) -> (f64, f64, f64) {
    let mut most = 0.0_f64; let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for &s in starts {
        let mut total = 0.0;
        for way in [1.0, -1.0] {
            let mut x = under(s).0;
            for _ in 0..200_000 {
                let (q, n) = under(x); x = q;
                if !on(x) { break; }
                let sine = dot(n, p);
                let lean = sine.abs().min(1.0).asin();
                if lean < th { total += (th - lean).sin() / th.cos() * dl; let h = dot(x, p); lo = lo.min(h); hi = hi.max(h); }
                let t = plus(p, n, -sine); let l = dot(t, t).sqrt();
                if l < 1e-4 { break; }
                x = plus(x, t, way * dl / l);
            }
        }
        most = most.max(total);
    }
    (most, lo, hi)
}

#[test]
fn least_drafts_traced() {
    let mut rng = test_utils::fuzz::start("review_least_drafts");
    let (mut bad, mut tally) = (0, [0; 3]);
    for draw in 0..60 {
        let (a, b, h) = (rng.range(0.3, 1.0), rng.range(0.3, 1.0), rng.range(0.3, 1.5));
        let p = if draw % 3 == 0 { [0.0, 1.0, 0.0] } else { unit([rng.range(-1.0, 1.0) * if draw % 3 == 1 { 0.15 } else { 1.0 }, rng.range(0.2, 1.0), 0.0]) };
        let k = (b - a) / h; let c = 1.0 / (1.0 + k * k).sqrt();
        let y0 = -a / k; // the apex's height
        let under = move |x: P| -> (P, P) {
            let r = x[0].hypot(x[2]); let o = [x[0] / r, 0.0, x[2] / r];
            let n = unit([o[0], -k, o[2]]);
            let off = dot([o[0] * r, x[1] - y0, o[2] * r], n); // distance to cone
            (plus(x, n, -off), n)
        };
        let _ = c;
        let on = move |x: P| x[1] >= -1e-9 && x[1] <= h + 1e-9;
        let body = lathe(&[(0.0, 0.0), (a, 0.0), (b, h), (0.0, h)]);
        let wall: Vec<_> = body.face_views().filter(|f| f.surface().unwrap().kind() == geom::SurfaceKind::Cone).map(|f| f.key()).collect();
        let least_sin = (0..720).map(|i| { let t = i as f64 * PI / 360.0; dot(unit([t.cos(), -k, t.sin()]), p) }).fold((f64::MAX, f64::MIN), |(l, m), s| (l.min(s), m.max(s)));
        let least = if least_sin.0 > 0.0 { least_sin.0 } else if least_sin.1 < 0.0 { -least_sin.1 } else { 0.0 }.asin();
        for th in [least, least * 1.0001, least * 0.999, rng.range(0.01, 0.6), rng.range(0.6, 1.4)] {
            if th <= 0.0 { continue; }
            let starts: Vec<P> = (0..48).flat_map(|i| (0..5).map(move |j| { let t = i as f64 * PI / 24.0; let y = h * (0.02 + 0.24 * j as f64); [(a + k * y) * t.cos(), y, (a + k * y) * t.sin()] })).collect();
            let (most, lo, hi) = traced(&under, &on, &starts, p, th, 2e-3);
            match least_draft(&body, &wall, dir(p), angle(th), band()).unwrap() {
                LeastDraft::Held => { tally[0] += 1; if most > 2.0 * eps() { bad += 1; println!("WRONG held: {most} th {th} least {least} p {p:?} {a} {b} {h}"); } }
                LeastDraft::Short(s) => { tally[1] += 1;
                    if s.short.below > most * 1.02 + 1e-5 || s.short.above < most * 0.98 || (hi > lo && (s.tall.above < (hi - lo) * 0.99 - 4e-3 || s.tall.below > (hi - lo) * 1.02 + 4e-3)) { bad += 1; println!("WRONG short: {s:?} traced {most} tall {} th {th} p {p:?} {a} {b} {h}", hi - lo); } }
                LeastDraft::NotDecided { why, .. } => { tally[2] += 1; if most > 1e-3 || most < eps() { println!("open: traced {most} th {th} least {least} p {p:?} {a} {b} {h}: {why:?}"); } }
            }
        }
    }
    println!("held {} short {} open {}, wrong {bad}", tally[0], tally[1], tally[2]);
    assert_eq!(bad, 0);
}

// ---- Times. ----

#[test]
fn times() {
    use std::time::Instant;
    let say_time = |name: &str, body: &Done, p: P| {
        let n = body.face_views().count();
        let t = Instant::now();
        let r = releases_along(body, dir(p), band(), tol());
        let a = t.elapsed();
        let t = Instant::now();
        let d = least_draft(body, &all(body), dir(p), angle(0.05), band()).unwrap();
        let what = match d { LeastDraft::Held => "held", LeastDraft::Short(_) => "short", _ => "open" };
        println!("{name}: {n} faces, release {} {a:?}, draft {what} {:?}", say(&r), t.elapsed());
    };
    for n in [100usize, 1000, 5000] {
        let star: Vec<(f64, f64)> = (0..n).map(|k| { let t = k as f64 * 2.0 * PI / n as f64; let r = if k % 2 == 0 { 1.0 } else { 1.0 - 3.0 / n as f64 }; (r * t.cos(), r * t.sin()) }).collect();
        let ngon: Vec<(f64, f64)> = (0..n).map(|k| { let t = (k as f64 + 0.3) * 2.0 * PI / n as f64; (t.cos(), t.sin()) }).collect();
        for (name, pts) in [("star", star), ("n-gon", ngon)] {
            let t = Instant::now();
            let b = done(prism(&pts, (0.0, 1.0)));
            println!("{name} {n} built in {:?}", t.elapsed());
            for p in [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], unit([0.1, 0.2, 1.0])] { say_time(name, &b, p); }
        }
        let m = (n as f64).sqrt() as usize;
        let mut loops = vec![bulge_loop(corners(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]))];
        for i in 0..m { for j in 0..m { loops.push(profile::circle(Point2::new((i as f64 + 0.5) / m as f64, (j as f64 + 0.5) / m as f64), 0.3 / m as f64, tol()).unwrap().into()); } }
        let t = Instant::now();
        let b = done(extruded(sketch_at(0.0), loops, 0.1, tol()));
        println!("holes {n} built in {:?}", t.elapsed());
        for p in [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], unit([0.1, 0.2, 1.0])] { say_time("holes", &b, p); }
    }
}

/// A drafted round boss, cut by a slanted plane or bored across, asked for
/// its own angle and for less: every point of its wall leans by its own.
#[test]
fn a_cut_boss_asked_its_own_draft() {
    for deg in [1.0, 3.0, 10.0] { for (r, h) in [(0.02, 0.03), (0.5, 0.4)] {
        let th = f64::to_radians(deg);
        let raw = done(lathe(&[(0.0, 0.0), (r, 0.0), (r - h * th.tan(), h), (0.0, h)]));
        let slant = done(prism(&[(-3.0 * r, 0.9 * h), (3.0 * r, 0.6 * h), (3.0 * r, 3.0 * h), (-3.0 * r, 3.0 * h)], (-3.0 * r, 3.0 * r)));
        let bore = done(extruded(sketch_at(-3.0 * r), vec![profile::circle(Point2::new(0.0, 0.5 * h), 0.2 * h, tol()).unwrap().into()], 6.0 * r, tol()));
        for (name, body) in [("level", Some(raw.clone())), ("slanted top", boxed("-", &raw, &slant)), ("cross bore", boxed("-", &raw, &bore))] {
            let Some(body) = body else { println!("{name}: not built"); continue };
            let wall: Vec<_> = body.face_views().filter(|f| f.surface().unwrap().kind() == geom::SurfaceKind::Cone).map(|f| f.key()).collect();
            let said: Vec<String> = [1.0, 0.999, 0.99, 0.95, 0.9, 1.001, 1.01].iter().map(|q| format!("{q}: {}", match least_draft(&body, &wall, dir([0.0, 1.0, 0.0]), angle(q * th), band()).unwrap() { LeastDraft::Held => "held".to_owned(), LeastDraft::Short(_) => "short".to_owned(), LeastDraft::NotDecided { why: topo::DraftUndecided::Unsettled(w), .. } => format!("OPEN {:.1e}..{:.1e}", w.below, w.above), _ => "unread".to_owned() })).collect();
            println!("{name} {deg} deg r {r}: {}", said.join(", "));
        }
    } }
}

/// How often a refutation is lost as the body and its pull move together.
#[test]
fn moved_bodies() {
    let mut rng = test_utils::fuzz::start("review_release_moved");
    let mut lost = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..120 {
        let Some((mut body, _)) = primitive(&mut rng) else { continue };
        for _ in 0..rng.below(3) {
            let Some((next, _)) = primitive(&mut rng) else { continue };
            let op = ["+", "-", "-"][rng.below(3)];
            if let Ok(Some(b)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| boxed(op, &body, &next))) { body = b; }
        }
        let turn = geom_core::RigidMotion::rotation(dir([rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(0.1, 1.0)]), rng.range(0.1, 3.0)).unwrap();
        let ways: Vec<P> = (0..6).map(|k| { let a = rng.range(0.0, 6.28); match k { 0 => [1.0, 0.0, 0.0], 1 => [0.0, 1.0, 0.0], 2 => [0.0, 0.0, 1.0], _ => unit([a.cos(), a.sin(), rng.range(-1.0, 1.0)]) } }).collect();
        let by = |x: f64| geom_core::RigidMotion::translation(Vec3::new(x, 0.7 * x, -0.4 * x)).unwrap();
        let moved = [("turned", body.moved(&turn, tol()).ok(), Some(turn)), ("1 m", body.moved(&by(1.0), tol()).ok(), None), ("100 m", body.moved(&by(100.0), tol()).ok(), None), ("5 km", body.moved(&by(5000.0), tol()).ok(), None)];
        for p in ways {
            let was = releases_along(&body, dir(p), band(), tol());
            *lost.entry(format!("as drawn: {}", say(&was))).or_default() += 1;
            for (name, b, turn) in &moved {
                let Some(b) = b else { *lost.entry(format!("{name}: not moved")).or_default() += 1; continue };
                let q = turn.map_or(dir(p), |t| t.turn(dir(p)));
                let is = releases_along(b, q, band(), tol());
                if say(&is) != say(&was) {
                    *lost.entry(format!("{name}: {} to {}", say(&was), say(&is))).or_default() += 1;
                    if *name == "turned" || *name == "1 m" { println!("{name}: {} to {} {p:?} {was:?} {is:?}", say(&was), say(&is)); }
                }
            }
        }
    }
    println!("{lost:#?}");
}

/// The author's rows, for the mutants.
#[path = "a_body_releases_along_a_pull.rs"]
mod a_body_releases_along_a_pull;
#[path = "faces_have_a_least_draft.rs"]
mod faces_have_a_least_draft;
