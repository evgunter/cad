use crate::common::*;
use crate::draft_curved_neighbours::{bar, with};
use crate::draft_plane_walls::{from_level, slab, rect, upright as flats};
use core::f64::consts::PI;
use geom::SurfaceKind as K;

pub(crate) fn turned<T: Lane>(outline: &[(f64, f64, f64)]) -> Body<T> {
    let pts = outline.iter().map(|&(x, z, b)| (Point2::new(T::from_f64(x), T::from_f64(z)), T::from_f64(b)));
    let b = revolved_about_y_at(pts.collect(), sweep::Revolution::Full, tol());
    let up = Affine3::rotation_about_axis(Point3::new(T::zero(), T::zero(), T::zero()), Vec3::unit_x(), T::from_f64(PI / 2.0));
    topo::transform_rigid(&b, &geom_core::test_support::rigid(&up, tol())).unwrap()
}
fn r_max() -> f64 { 0.31 }
pub(crate) fn sides<T: Lane>(b: &Body<T>) -> Vec<FaceKey> { b.faces().map(|(f, _)| f).filter(|&f| normal_of(b, f).is_none_or(|n| n[2].abs() < 0.5)).collect() }

/// Runs one draft, prints what came, checks points by `slack`.
pub(crate) fn go(name: &str, body: &Body<f64>, walls: &[FaceKey], d: Draft<f64>, z: (f64, f64), reach: f64, slack: Option<&dyn Fn(f64, f64, f64) -> f64>) -> Option<Done<f64>> {
    let op = at_rest(body.clone());
    let before = snapshot::<f64>(&op);
    let t = std::time::Instant::now();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| draft_faces(&op, walls, d, tol())));
    let t = t.elapsed().as_secs_f64();
    let r = match r { Ok(r) => r, Err(_) => { println!("[{name}] PANIC"); return None; } };
    assert_eq!(before, snapshot::<f64>(&op));
    match r {
        Err(e) => { println!("[{name}] {t:.2}s REFUSED {e}\n      {}", format!("{e:?}").chars().take(330).collect::<String>()); None }
        Ok(out) => {
            let v = volume::<f64>(&out.body);
            assert_eq!(keys::<f64>(&op), keys::<f64>(&out.body));
            let mut msg = String::new();
            if let Err(e) = edges_lie(&out.body, 20.0 * tol().eps()) { msg += &format!(" EDGE-OFF {e}"); }
            if let Some(slack) = slack {
                let mut rng = test_utils::fuzz::start(name);
                let (mut bad, mut asked, mut unread, mut inn) = (0, 0, 0, 0);
                for _ in 0..400 {
                    let (x, y, zz) = (rng.range(-reach, reach), rng.range(-reach, reach), rng.range(z.0, z.1));
                    let s = slack(x, y, zz); if s.abs() < 2e-3 { continue; }
                    asked += 1; if s > 0.0 { inn += 1; }
                    match stands(&out.body, Point3::new(x, y, zz)) { None => unread += 1, Some(g) => if g != (s > 0.0) { bad += 1; if bad == 1 { msg += &format!(" WRONG-POINT {:?} want {}", (x, y, zz), s > 0.0); } } }
                }
                msg += &format!(" points {asked} in {inn} bad {bad} unread {unread}");
            }
            println!("[{name}] {t:.2}s SERVED volume {v:?}{msg}");
            Some(out.body)
        }
    }
}
fn rho(x: f64, y: f64) -> f64 { x.hypot(y) }

/// A cone whose apex is past the rim and short of the face that holds: its other nappe crosses it.
#[test] fn other_nappe() {
    for (z0, t) in [(0.0, 1.0_f64 / 2.05), (0.0, 1.0 / 2.3), (0.0, 1.0 / 2.55), (0.0, 1.0 / 2.618), (0.0, 1.0 / 2.65), (0.0, 1.0 / 4.0), (0.0, 0.1), (1.0, 1.0 / 1.3)] {
        // Dome: ball centre (0,1.5), R² = 1.25, top 2.618.
        let ball = 1.25_f64.sqrt();
        let dome = turned::<f64>(&[(0., 0., 0.), (1., 0., 0.), (1., 2., ((1.0 / ball).asin() / 4.0).tan()), (0., 1.5 + ball, 0.)]);
        let a = f64::atan(t);
        go(&format!("dome z0 {z0} apex {:.3}", z0 + 1.0 / t), &dome, &faces_of_kind(&dome, K::Cylinder), from_level(z0, a), (-0.1, 2.7), 1.6,
            Some(&|x, y, z| z.min(1.0 - (z - z0) * t - rho(x, y)).min(ball - (x * x + y * y + (z - 1.5).powi(2)).sqrt())));
        let pencil = turned::<f64>(&[(0., 0., 0.), (1., 0., 0.), (1., 2., 0.), (0., 2.618, 0.)]);
        go(&format!("pencil z0 {z0} apex {:.3}", z0 + 1.0 / t), &pencil, &faces_of_kind(&pencil, K::Cylinder), from_level(z0, a), (-0.1, 2.7), 1.6,
            Some(&|x, y, z| z.min(1.0 - (z - z0) * t - rho(x, y)).min((2.618 - z) / 0.618 - rho(x, y))));
        // A blind hole with a drill point, drafted from the top, narrowing down.
        let hole = turned::<f64>(&[(0., 0., 0.), (2., 0., 0.), (2., 4., 0.), (1., 4., 0.), (1., 2., 0.), (0., 1.382, 0.)]);
        let bore: Vec<_> = faces_of_kind(&hole, K::Cylinder).into_iter().filter(|&f| matches!(hole.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() < 1.5)).collect();
        let zh = 4.0 - z0;
        go(&format!("drill z0 {zh} apex {:.3}", zh - 1.0 / t), &hole, &bore, from_level(zh, a), (-0.1, 4.1), 2.2,
            Some(&|x, y, z| { let empty = (1.0 + (z - zh) * t - rho(x, y)).min((z - 1.382) / 0.618 - rho(x, y)); (-empty).min(z).min(4.0 - z).min(2.0 - rho(x, y)) }));
    }
}

/// The recourse, followed.
#[test] fn ways_through() {
    // A nose: tangent to the floor side, crossing the top one.
    let y = 1.8_f64; let c = (3.0, 1.0); let end = (c.0 + (1.0 - (y - 1.0).powi(2)).sqrt(), y);
    let sweep = PI / 2.0 + (y - 1.0).asin();
    let nose: Loop = vec![(0., 0., 0.), (3., 0., (sweep / 4.0).tan()), (end.0, end.1, 0.), (0., y, 0.)];
    let b = prism::<f64>(&[nose], (0., 1.));
    let all = sides(&b); let round = faces_of_kind(&b, K::Cylinder);
    let flat: Vec<_> = all.iter().copied().filter(|f| !round.contains(f)).collect();
    go("nose all", &b, &all, from_level(0., 2. * DEG), (0., 1.), 1., None);
    go("nose, round left out", &b, &flat, from_level(0., 2. * DEG), (0., 1.), 1., None);
    let not_floor: Vec<_> = flat.iter().copied().filter(|&f| normal_of(&b, f).unwrap()[1] > -0.5).collect();
    go("nose, round and floor out", &b, &not_floor, from_level(0., 2. * DEG), (0., 1.), 1., None);
    // Askew neutral plane: the round "can turn".
    let r = prism::<f64>(&[round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[0.5; 4])], (0., 2.));
    let mut d = from_level::<f64>(1.0, 2. * DEG);
    d.neutral.normal = UnitVec3::squared(Vec3::new(0.1, 0.0, 1.0)); d.neutral.origin = Point3::new(2., 1.5, 1.);
    let all = sides(&r); let round = faces_of_kind(&r, K::Cylinder);
    let flat: Vec<_> = all.iter().copied().filter(|f| !round.contains(f)).collect();
    go("askew flats", &r, &flat, d, (0., 1.), 1., None);
    go("askew all", &r, &all, d, (0., 1.), 1., None);
    // A round that the neutral plane misses: a pocket's round floor-height step.
    let step = with(prism::<f64>(&[round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[0.5; 4])], (0., 1.)),
                    prism(&[round_corners(&[(1., 1.), (3., 1.), (3., 2.), (1., 2.)], &[0.2; 4])], (1., 2.)));
    go("two storeys from the foot", &step, &sides(&step), from_level(0., 2. * DEG), (0., 1.), 1., None);
    go("two storeys from the join", &step, &sides(&step), from_level(1., 2. * DEG), (0., 1.), 1., None);
    // Round alone on the D.
    let q: Loop = vec![(0.5, 0., (1.5 * PI / 4.0).tan()), (0., -0.5, 0.)];
    let db = prism::<f64>(&[q], (0., 1.));
    go("D round alone", &db, &faces_of_kind(&db, K::Cylinder), from_level(0., 2. * DEG), (0., 1.), 1., None);
    // Runs out on a round corner: the flats first.
    go("round runs out", &r, &all, from_level(0., 15. * DEG), (0., 1.), 1., None);
    // A wedge pin: slot across the bar.
    let slot = less(bar([0., 0., 0.], [0., 0., 2.], 0.6), slab(&[&rect((-0.1, 0.1), (-2., 2.))], (1.5, 3.)));
    let bars: Vec<_> = faces_of_kind(&slot, K::Cylinder);
    go("slotted bar", &slot, &bars, from_level(0., 2. * DEG), (0., 1.), 1., None);
    // Bar with a flat keyed level and a step.
    let key = less(bar([0., 0., 0.], [0., 0., 2.], 0.6), slab(&[&rect((0.4, 1.0), (-2., 2.))], (1.5, 3.)));
    let bars: Vec<_> = faces_of_kind(&key, K::Cylinder);
    go("keyed bar", &key, &bars, from_level(0., 2. * DEG), (0., 1.), 1., None);
}

/// The lean near the threshold.
#[test] fn leans() {
    let e = tol().eps();
    for (r, h) in [(0.5, 1.0), (0.01, 1.0), (5.0, 0.1)] {
        let b = bar::<f64>([0., 0., 0.], [0., 0., h], r); let w = faces_of_kind(&b, K::Cylinder);
        for k in [0.0, 0.5, 0.9, 1.1, 3.0, 9.0, 11.0, 100.0] {
            let arm = f64::max(r, h);
            for which in 0..2 {
                let th = k * e / arm;
                let tilt = UnitVec3::squared(Vec3::new(th.sin(), 0.0, th.cos()));
                let mut d = from_level::<f64>(0.0, 2. * DEG);
                if which == 0 { d.pull = tilt } else { d.neutral.normal = tilt }
                let op = at_rest(b.clone());
                match draft_faces(&op, &w, d, tol()) {
                    Ok(o) => {
                        let mut worst = 0.0_f64;
                        for f in &w { if let geom::Surface::Cone { frame, slope } = o.body.face_surface(*f).unwrap() {
                            let a = slope.get().atan(); worst = worst.max((frame.axis().cross(d.pull.get()).norm()) + (a - 2. * DEG).abs()); } }
                        println!("r {r} h {h} {which} k {k}: served, lean off by {worst:e} rad, {:e} at the end", worst * h);
                    }
                    Err(x) => println!("r {r} h {h} {which} k {k}: {x}"),
                }
            }
        }
    }
}

/// Walls that touch or pass another.
#[test] fn sweeps() {
    let circ = |x: f64, y: f64, r: f64| -> Loop { vec![(x - r, y, 1.0), (x + r, y, 1.0)] };
    // Two holes 0.4 between, both drafted, one drafted.
    let plate = vec![(0., 0., 0.), (4., 0., 0.), (4., 3., 0.), (0., 3., 0.)];
    let two = prism::<f64>(&[plate.clone(), circ(1.3, 1.5, 0.5), circ(2.7, 1.5, 0.5)], (0., 2.));
    let holes = faces_of_kind(&two, K::Cylinder);
    let d2 = |t: f64| from_level::<f64>(0., f64::atan(t));
    for t in [0.05, 0.099, 0.0999, 0.1, 0.101, 0.2, 0.4] {
        go(&format!("two holes t {t}"), &two, &holes, d2(t), (0., 2.), 4., Some(&|x, y, z| {
            let q = |cx: f64| rho(x - cx, y - 1.5) - 0.5 - z * t;
            z.min(2. - z).min(x).min(y).min(4. - x).min(3. - y).min(q(1.3)).min(q(2.7)) }));
    }
    for t in [0.19, 0.2, 0.21, 0.6] { go(&format!("one hole into a held one t {t}"), &two, &holes[..2], d2(t), (0., 2.), 4., None); }
    // Two bosses on a plate that widen into each other below: neutral at the top.
    let bosses = with(prism::<f64>(&[plate.clone()], (0., 1.)), prism(&[circ(1.3, 1.5, 0.5)], (1., 3.)));
    let bosses = with(bosses, prism(&[circ(2.7, 1.5, 0.5)], (1., 3.)));
    let w = faces_of_kind(&bosses, K::Cylinder);
    for t in [0.05, 0.099, 0.101, 0.3] { go(&format!("bosses t {t}"), &bosses, &w, from_level(3., f64::atan(t)), (0., 3.), 4., Some(&|x, y, z| {
        let q = |cx: f64| (0.5 + (3. - z) * t - rho(x - cx, y - 1.5)).min(z - 0.5).min(3. - z);
        z.min(1. - z).min(x).min(y).min(4. - x).min(3. - y).max(q(1.3)).max(q(2.7)) })); }
    // A hole that reaches the plate's side, and a round boss that reaches its edge.
    for t in [0.3, 0.4, 0.41, 0.6] { go(&format!("hole to the side t {t}"), &two, &holes, d2(t), (0., 2.), 4., None); }
    let edge = with(prism::<f64>(&[plate.clone()], (0., 1.)), prism(&[circ(0.8, 1.5, 0.5)], (1., 3.)));
    for t in [0.1, 0.149, 0.151, 0.4] { go(&format!("boss off the plate t {t}"), &edge, &faces_of_kind(&edge, K::Cylinder), from_level(3., f64::atan(t)), (0., 3.), 4., None); }
    // A chamfered bar, and a stepped one, whose rim passes the small face.
    let ch = turned::<f64>(&[(0., 0., 0.), (1., 0., 0.), (1., 1.9, 0.), (0.9, 2., 0.), (0., 2., 0.)]);
    for t in [0.02, 0.049, 0.051, 0.1] { go(&format!("chamfer t {t}"), &ch, &faces_of_kind(&ch, K::Cylinder), d2(t), (0., 2.), 1.2,
        Some(&|x, y, z| z.min(2. - z).min(1. - z * t - rho(x, y)).min(1.0 - (z - 1.9) - rho(x, y)))); }
    let st = turned::<f64>(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.9, 1., 0.), (0.9, 2., 0.), (0., 2., 0.)]);
    let low: Vec<_> = faces_of_kind(&st, K::Cylinder).into_iter().filter(|&f| matches!(st.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() > 0.95)).collect();
    for t in [0.05, 0.099, 0.101, 0.3] { go(&format!("step t {t}"), &st, &low, d2(t), (0., 2.), 1.2, None); }
    // A tube: the bore held.
    let tube = turned::<f64>(&[(0.8, 0., 0.), (1., 0., 0.), (1., 2., 0.), (0.8, 2., 0.)]);
    let outer: Vec<_> = faces_of_kind(&tube, K::Cylinder).into_iter().filter(|&f| matches!(tube.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() > 0.95)).collect();
    for t in [0.05, 0.099, 0.101, 0.3] { go(&format!("tube t {t}"), &tube, &outer, d2(t), (0., 2.), 1.2, Some(&|x, y, z| z.min(2. - z).min(1. - z * t - rho(x, y)).min(rho(x, y) - 0.8))); }
    for t in [0.05, 0.3] { go(&format!("tube both t {t}"), &tube, &faces_of_kind(&tube, K::Cylinder), d2(t), (0., 2.), 1.2, Some(&|x, y, z| z.min(2. - z).min(1. - z * t - rho(x, y)).min(rho(x, y) - 0.8 - z * t))); }
    // A void in a bar, passed whole.
    let v = less(bar([0., 0., 0.], [0., 0., 4.], 1.0), crate::common::Pose { shift: [0.7, 0., 3.5], ..Pose::HOME }.body(prism::<f64>(&[circ(0., 0., 0.1)], (0., 0.2))));
    let ow: Vec<_> = faces_of_kind(&v, K::Cylinder).into_iter().filter(|&f| matches!(v.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() > 0.95)).collect();
    for t in [0.03, 0.07, 0.12, 0.2] { go(&format!("void t {t}"), &v, &ow, d2(t), (0., 4.), 1.2, None); }
    // A pocket's round that swallows a post.
    let post = prism::<f64>(&[plate.clone(), circ(2., 1.5, 1.0)], (0., 2.));
    let post = with(post, prism(&[circ(3.6, 1.5, 0.1)], (2., 3.)));
    let bore = faces_of_kind(&post, K::Cylinder).into_iter().filter(|&f| matches!(post.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() > 0.95)).collect::<Vec<_>>();
    for t in [0.2, 0.24, 0.26, 0.45] { go(&format!("bore under a post t {t}"), &post, &bore, d2(t), (0., 2.), 4., None); }
}

/// The hole across a bar, varied.
#[test] fn bored() {
    for (i, (r, h, a, off, tilt, z0, t)) in [(0.6, 2.0, 0.2, 0.1, 0.0, 0.0, 0.05), (0.6, 2.0, 0.35, 0.0, 0.4, 1.0, 0.1), (1.0, 2.0, 0.25, 0.3, 0.3, 2.0, -0.08)].into_iter().enumerate() {
        let b = less(bar::<f64>([0., 0., 0.], [0., 0., h], r), bar([-3., off, 0.9 - 3. * tilt], [3., off, 0.9 + 3. * tilt], a));
        let w: Vec<_> = faces_of_kind(&b, K::Cylinder).into_iter().filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - r).abs() < 1e-9)).collect();
        let n = (1.0_f64 + tilt * tilt).sqrt();
        let hole = move |x: f64, y: f64, z: f64| { let (dy, dz) = (y - off, z - 0.9); let along = (x + dz * tilt) / n; ((x * x + dy * dy + dz * dz) - along * along).max(0.).sqrt() };
        go(&format!("bored {i}"), &b, &w, from_level(z0, f64::atan(t)), (0., h), r * 1.2, Some(&|x, y, z| z.min(h - z).min(r - (z - z0) * t - rho(x, y)).min(hole(x, y, z) - a)));
    }
}

/// A plate with rounded or sharp corners, and `n × m` held holes.
#[test] fn plates() {
    for (n, m) in [(3, 2), (6, 5), (10, 8), (14, 10)] {
        for rounds in [false, true] {
            let (w, d) = (n as f64, m as f64);
            let mut loops: Vec<Loop> = vec![if rounds { round_corners(&[(0., 0.), (w, 0.), (w, d), (0., d)], &[0.3; 4]) } else { vec![(0., 0., 0.), (w, 0., 0.), (w, d, 0.), (0., d, 0.)] }];
            for i in 0..n { for j in 0..m { let (x, y) = (i as f64 + 0.5, j as f64 + 0.5); loops.push(vec![(x - 0.2, y, 1.0), (x + 0.2, y, 1.0)]); } }
            let b = prism::<f64>(&loops, (0., 0.5));
            let bores: Vec<_> = faces_of_kind(&b, K::Cylinder).into_iter().filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() < 0.25)).collect();
            let walls: Vec<_> = sides(&b).into_iter().filter(|f| !bores.contains(f)).collect();
            go(&format!("plate {n}x{m} rounds {rounds} faces {} walls {}", b.faces().count(), walls.len()), &b, &walls, from_level(0., 2. * DEG), (0., 0.5), 1., None);
        }
    }
    // Every hole of a plate drafted.
    for (n, m) in [(3, 2), (6, 5)] {
        let mut loops: Vec<Loop> = vec![vec![(0., 0., 0.), (n as f64, 0., 0.), (n as f64, m as f64, 0.), (0., m as f64, 0.)]];
        for i in 0..n { for j in 0..m { let (x, y) = (i as f64 + 0.5, j as f64 + 0.5); loops.push(vec![(x - 0.2, y, 1.0), (x + 0.2, y, 1.0)]); } }
        let b = prism::<f64>(&loops, (0., 0.5)); let bores = faces_of_kind(&b, K::Cylinder);
        go(&format!("all holes {n}x{m} faces {}", b.faces().count()), &b, &bores, from_level(0., 2. * DEG), (0., 0.5), 1., None);
    }
}

/// An arc that meets a flat at a hair off smooth.
#[test] fn near_tangency() {
    for k in [0.0, 0.3, 0.9, 2.0, 5.0, 9.0, 12.0, 1e2, 1e4, 1e6] {
        let off = k * tol().eps();
        // Rounded square whose arc at one corner is swung by `off` rad: its bulge is off.
        let mut l = round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[0.5; 4]);
        let i = l.iter().position(|p| p.2 != 0.0).unwrap();
        l[i].2 = ((PI / 2.0 + 2.0 * off) / 4.0).tan();
        let Ok(b) = std::panic::catch_unwind(|| at_rest(prism::<f64>(&[l], (0., 2.)))) else { println!("k {k}: the prism itself refuses"); continue };
        let w = sides(&b);
        go(&format!("arc off by {k} eps, all"), &b, &w, from_level(0., 2. * DEG), (0., 2.), 1., None);
        let round = faces_of_kind(&b, K::Cylinder);
        go(&format!("arc off by {k} eps, flats"), &b, &w.iter().copied().filter(|f| !round.contains(f)).collect::<Vec<_>>(), from_level(0., 2. * DEG), (0., 2.), 1., None);
    }
}

/// Splits: a grooved bar, a cover that is wide, a leaning top.
#[test] fn splits() {
    let g = turned::<f64>(&[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.7, 1., 0.), (0.7, 1.3, 0.), (1., 1.3, 0.), (1., 2., 0.), (0., 2., 0.)]);
    let big = |b: &Body<f64>| faces_of_kind(b, K::Cylinder).into_iter().filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() > 0.95)).collect::<Vec<_>>();
    let keyed = |b: &Body<f64>| { let mut s: Vec<_> = big(b).iter().map(|&f| b.get_face(f).unwrap().surface).collect(); s.dedup(); s.len() };
        println!("grooved by revolve: {} surfaces", keyed(&g));
    go("grooved by revolve", &g, &big(&g), from_level(0., 2. * DEG), (0., 2.), 1.2, None);
    let ring = turned::<f64>(&[(0.7, 1., 0.), (1.5, 1., 0.), (1.5, 1.3, 0.), (0.7, 1.3, 0.)]);
    let c = less(bar([0., 0., 0.], [0., 0., 2.], 1.0), ring);
    println!("grooved by cut: {} surfaces", keyed(&c));
    go("grooved by cut", &c, &big(&c), from_level(0., 2. * DEG), (0., 2.), 1.2, None);
    go("grooved by cut, from the groove", &c, &big(&c), from_level(1.1, 2. * DEG), (0., 2.), 1.2, None);
    // The least tangent that runs out, against the round's own highest point.
    let block = prism::<f64>(&[round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[0.2; 4])], (0., 4.));
    for lean in [0.1, 0.5, 0.9] {
        let tool = { let up = Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::unit_x(), PI / 2.0);
            topo::transform_rigid(&prism::<f64>(&[vec![(-1., 1. - lean, 0.), (5., 1. + 5. * lean, 0.), (5., 9., 0.), (-1., 9., 0.)]], (-4., 1.)), &geom_core::test_support::rigid(&up, tol())).unwrap() };
        let b = less(block.clone(), tool);
        let all = sides(&b);
        // Each round alone sees its own height; all together the tallest one rules: x = 4.
        let tall = 1. + 4. * lean; // the round's far ruling
        for frac in [0.9, 0.97, 0.99, 0.999] { let t = 0.2 / tall * frac;
            go(&format!("lean {lean} t {frac} of the limit"), &b, &all, from_level(0., f64::atan(t)), (0., 4.), 5., None); }
    }
}

/// The pull and the neutral normal reversed give the angle's reverse.
#[test] fn reversed() {
    let b = prism::<f64>(&[round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[0.3, 0.4, 0.6, 1.0])], (0., 2.));
    for (p, n, a) in [(1., 1., 3.), (-1., 1., -3.), (1., -1., 3.), (-1., -1., -3.)] {
        let up = |s: f64| UnitVec3::squared(Vec3::new(0., 0., s));
        let d = Draft { pull: up(p), neutral: NeutralPlane { origin: Point3::new(7., -3., 0.5), normal: up(n) }, angle: Angle::radians(a * DEG) };
        go(&format!("reversed {p} {n}"), &b, &sides(&b), d, (0., 2.), 1., None);
    }
}

/// Mixed: a boss of rounds on a plate, holes in the walls and in a round.
#[test] fn mixed() {
    let block = || prism::<f64>(&[round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[0.6; 4])], (0., 2.));
    let outer = |b: &Body<f64>| sides(b).into_iter().filter(|&f| !matches!(b.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - 0.6).abs() > 1e-9)).collect::<Vec<_>>();
    let sq = |p: (f64, f64), i: f64| sdf(&round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[0.6; 4]), p) - i;
    let line = |a: [f64; 3], u: [f64; 3], p: [f64; 3]| { let d = [p[0] - a[0], p[1] - a[1], p[2] - a[2]]; let n = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt(); let h = ((d[0] * u[0] + d[1] * u[1] + d[2] * u[2]) / n); let _ = h; let hh = (d[0] * u[0] + d[1] * u[1] + d[2] * u[2]) / n; let _ = hh; (d[0] * d[0] + d[1] * d[1] + d[2] * d[2] - h * h).max(0.).sqrt() };
    for (name, a, u, r) in [("hole in a wall", [2.0, 1.5, 1.0], [1., 0., 0.], 0.3), ("hole in a round", [2.0, 1.0, 1.0], [2., -1., 0.], 0.1), ("hole at the round's joint", [4.0, 0.6, 1.0], [1., 0.0, 0.], 0.2)] {
        let e = |s: f64| [a[0] + s * u[0], a[1] + s * u[1], a[2] + s * u[2]];
        let b = less(block(), bar(e(-4.0), e(4.0), r));
        for t in [0.03, 0.1] { go(&format!("{name} t {t}"), &b, &outer(&b), from_level(0., f64::atan(t)), (0., 2.), 4., Some(&|x, y, z| z.min(2. - z).min(sq((x, y), z * t)).min(line(a, u, [x, y, z]) .max(0.0) - r).max(-1.0) )); }
    }
}

/// A dome that the cone crosses well inside: the ball's top is far past the crossing, the apex farther.
#[test] fn domes() {
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for (r, h, rise) in [(0.5_f64, 1.0_f64, 0.2_f64), (1.0, 2.0, 0.618), (0.5, 1.0, 0.05), (0.5, 3.0, 0.4)] {
        // The cap's ball: radius (r² + rise²) / 2 rise.
        let ball = (r * r + rise * rise) / (2.0 * rise); let c = h + rise - ball;
        let b = turned::<f64>(&[(0., 0., 0.), (r, 0., 0.), (r, h, ((r / ball).asin() / 4.0).tan()), (0., h + rise, 0.)]);
        let w = faces_of_kind(&b, K::Cylinder);
        for deg in [-20.0, -10.0, -5.0, -2.0, -1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0, 15.0] {
            let t = f64::tan(deg * DEG); if r - (h + rise) * t < 0.02 { continue; }
            // The crossing of the cone and the ball's upper part, and the volume.
            let (qa, qb, qc) = (1.0 + t * t, -2.0 * (r * t + c), r * r + c * c - ball * ball);
            let meet = (-qb + (qb * qb - 4.0 * qa * qc).sqrt()) / (2.0 * qa);
            let want = integral(0., meet, 200, |z| PI * (r - z * t).powi(2)) + integral(meet, h + rise, 200, |z| PI * (ball * ball - (z - c).powi(2)));
            let op = at_rest(b.clone());
            match draft_faces(&op, &w, from_level(0., deg * DEG), tol()) {
                Ok(o) => { let v = volume::<f64>(&o.body).unwrap(); let ok = v.0 - 1e-7 < want && want < v.1 + 1e-7; println!("dome r {r} h {h} rise {rise} {deg}°: served {}", if ok { "right".into() } else { format!("WRONG {v:?} want {want}") }); }
                Err(e) => println!("dome r {r} h {h} rise {rise} {deg}° (rim {meet:.3} of radius {:.3}): {}", r - meet * t, e.to_string().chars().take(170).collect::<String>()),
            }
        }
    }
}
/// A block with rounded upright edges under a top that leans, by angle and lean.
fn wedge(rad: f64, lean: f64, h: f64) -> Body<f64> {
    let block = prism::<f64>(&[if rad == 0.0 { vec![(0., 0., 0.), (4., 0., 0.), (4., 3., 0.), (0., 3., 0.)] } else { round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[rad; 4]) }], (0., h + 4. * lean + 1.));
    let up = Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::unit_x(), PI / 2.0);
    let tool = topo::transform_rigid(&prism::<f64>(&[vec![(-1., h - lean, 0.), (5., h + 5. * lean, 0.), (5., h + 9. * lean + 9., 0.), (-1., h + 9. * lean + 9., 0.)]], (-4., 1.)), &geom_core::test_support::rigid(&up, tol())).unwrap();
    less(block, tool)
}
#[test] fn wedges() {
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for rad in [0.2, 0.5, 1.0] { for lean in [0.05, 0.1, 0.2, 0.3, 0.5] {
        let b = at_rest(wedge(rad, lean, 1.0)); let w = sides(&b);
        assert_eq!(w.len(), 8);
        let mut line = String::new();
        let sharp = at_rest(wedge(0.0, lean, 1.0));
        for deg in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, -2.0, -5.0] {
            let r = match draft_faces(&b, &w, from_level(0., deg * DEG), tol()) { Ok(_) => { let s = draft_faces(&sharp, &sides(&sharp), from_level(0., deg * DEG), tol()); if let Err(e) = s { println!("sharp {deg}: {e}"); } "ok".to_string() }, Err(e) => format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string() };
            line += &format!(" {deg}:{r}"); *tally.entry(r).or_default() += 1;
        }
        println!("round {rad} lean {lean}:{line}");
        // The same block with sharp edges, which the base serves.
    } }
    println!("wedges {tally:?}");
}
/// The heights are read from the plane's origin along the pull.
#[test] fn far_origin() {
    let b = bar::<f64>([0., 0., 0.], [0., 0., 2.], 0.5); let w = faces_of_kind(&b, K::Cylinder);
    for (lean, away, z0) in [(5.0 * DEG, 0.0, 1.0), (5.0 * DEG, 100.0, 1.0), (-5.0 * DEG, 100.0, 1.0), (0.4 * tol().eps(), 1e3, 1.0), (0.4 * tol().eps(), 1e3, 0.0), (0.4 * tol().eps(), 1e4, 2.0)] {
        let mut d = from_level::<f64>(z0, 2. * DEG);
        d.pull = UnitVec3::squared(Vec3::new(lean.sin(), 0., lean.cos())); d.neutral.origin = Point3::new(away, 0., z0);
        go(&format!("pull leans {lean:e}, origin {away} away, z0 {z0}"), &b, &w, d, (0., 2.), 1., None);
    }
}

/// The leaning top's undecided pair: does the operand's own pair embed, and does a finish of the drafted part?
#[test] fn wedge_messages() {
    let b = at_rest(wedge(0.5, 0.3, 1.0));
    for deg in [0.0, 1e-6, 0.1, 0.5, 1.0, -2.0] { go(&format!("wedge {deg}"), &b, &sides(&b), from_level(0., deg * DEG), (0., 2.), 1., None); }
    // From other neutral heights, tilted the other way.
    for z0 in [0.0, 0.3, 0.6, 0.9] { for lean in [0.1, 0.3] { let b = at_rest(wedge(0.5, lean, 1.0)); go(&format!("wedge lean {lean} 2° from {z0}"), &b, &sides(&b), from_level(z0, 2. * DEG), (0., 2.), 1., None); } }
    // The bar with a leaning top, whole and at other proportions.
    for (r, lean) in [(0.5, 0.3), (0.5, 0.1), (0.5, 0.05), (0.5, 0.7), (1.5, 0.3), (0.1, 0.3)] {
        let up = Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::unit_x(), PI / 2.0);
        let tool = topo::transform_rigid(&prism::<f64>(&[vec![(-3., 2. - 3. * lean, 0.), (3., 2. + 3. * lean, 0.), (3., 9., 0.), (-3., 9., 0.)]], (-4., 4.)), &geom_core::test_support::rigid(&up, tol())).unwrap();
        for turn in [0.0, 0.7] {
        let circle = vec![(-r * f64::cos(turn), -r * f64::sin(turn), 1.0), (r * f64::cos(turn), r * f64::sin(turn), 1.0)];
        let b = at_rest(less(prism::<f64>(&[circle], (0., 5.)), tool.clone()));
        let mut line = String::new();
        for deg in [0.5, 1.0, 2.0, 3.0, -1.0, -2.0, -5.0] { let x = draft_faces(&b, &sides(&b), from_level(0., deg * DEG), tol()); line += &format!(" {deg}:{}", match x { Ok(_) => "ok".into(), Err(e) => format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string() }); }
        println!("bar r {r} lean {lean} turn {turn}:{line}");
        }
    }
}
/// The keyed parts' ways through: a round pin that leans, a dome's by its own recourses.
#[test] fn dome_ways() {
    let (r, h, rise) = (0.5_f64, 3.0_f64, 0.4_f64);
    let ball = (r * r + rise * rise) / (2.0 * rise);
    let b = turned::<f64>(&[(0., 0., 0.), (r, 0., 0.), (r, h, ((r / ball).asin() / 4.0).tan()), (0., h + rise, 0.)]);
    let w = faces_of_kind(&b, K::Cylinder);
    for (z0, deg) in [(3.0, 3.0), (3.0, 5.0), (2.5, 5.0), (1.5, 5.0), (0.0, 3.0), (0.0, 4.0), (0.0, 5.0), (0.0, 2.5)] { go(&format!("pin z0 {z0} {deg}°"), &b, &w, from_level(z0, deg * DEG), (0., 3.4), 1., None); }
}
/// A circle of two arcs, one past a half turn: a bar, a hole, by the short arc's sweep.
#[test] fn uneven() {
    for kind in ["bar", "hole"] { for s in [3.0, 2.5, 2.0, 1.5, 1.0, 0.7, 0.4, 0.2] {
        let (r, a) = (0.5, 0.3_f64);
        let at = |a: f64| (2.0 + r * a.cos(), 1.5 + r * a.sin());
        let (p, q) = (at(a), at(a + s));
        let c: Loop = vec![(p.0, p.1, f64::tan(s / 4.0)), (q.0, q.1, f64::tan((2.0 * PI - s) / 4.0))];
        let b = if kind == "bar" { prism::<f64>(&[c], (0., 2.)) } else { prism::<f64>(&[vec![(0., 0., 0.), (4., 0., 0.), (4., 3., 0.), (0., 3., 0.)], c], (0., 2.)) };
        let op = at_rest(b); let w = faces_of_kind(&op, K::Cylinder);
        let mut line = String::new();
        for deg in [0.3, 1.0, 2.0, 5.0, 12.0, -2.0] { let t = std::time::Instant::now(); let x = draft_faces(&op, &w, from_level(0., deg * DEG), tol());
            line += &format!(" {deg}:{}({:.1}s)", match x { Ok(o) => { let i = (deg * DEG).tan(); let sg = if kind == "bar" { -1. } else { 1. }; let disc = integral(0., 2., 1, |z| PI * (r + sg * z * i).powi(2)); let want = if kind == "bar" { disc } else { 24. - disc }; let v = volume::<f64>(&o.body).unwrap(); if v.0 - 1e-8 < want && want < v.1 + 1e-8 { "ok".to_string() } else { "WRONG".into() } }, Err(e) => format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string() }, t.elapsed().as_secs_f64()); }
        println!("{kind} short arc {:.0}°:{line}", s / DEG);
    } }
}
/// A stadium, and a slot, of rounds past a half turn (a keyhole's teardrop).
#[test] fn teardrops() {
    for (r1, r2) in [(0.4, 0.4), (0.4, 0.2), (0.6, 0.1), (0.8, 0.1)] { for hole in [false, true] {
        let d = 1.0_f64; let tilt = f64::asin((r1 - r2) / d);
        let on = |x: f64, r: f64, b: f64| (2.0 + x + r * b.cos(), 1.5 + r * b.sin());
        let (br, bl) = (-PI / 2.0 + tilt, PI / 2.0 - tilt); let s2 = PI - 2.0 * tilt;
        let v = [on(-0.5, r1, br), on(0.5, r2, br), on(0.5, r2, bl), on(-0.5, r1, bl)];
        let c: Loop = vec![(v[0].0, v[0].1, 0.), (v[1].0, v[1].1, (s2 / 4.0).tan()), (v[2].0, v[2].1, 0.), (v[3].0, v[3].1, ((2.0 * PI - s2) / 4.0).tan())];
        let b = if !hole { prism::<f64>(&[c.clone()], (0., 1.)) } else { prism::<f64>(&[vec![(0., 0., 0.), (4., 0., 0.), (4., 3., 0.), (0., 3., 0.)], c.clone()], (0., 1.)) };
        let op = at_rest(b); let w: Vec<_> = sides(&op).into_iter().filter(|&f| !hole || normal_of::<f64>(&op, f).is_none_or(|n| n[0].abs() < 0.99 && n[1].abs() < 0.9999) || r1 == r2 && op.face_surface(f).is_ok_and(|s| matches!(s, geom::Surface::Plane { frame } if (frame.origin().y - 1.5).abs() < 0.9))).collect();
        for deg in [2.0, -2.0, 5.0] { let sg = if hole { 1.0 } else { -1.0 };
            go(&format!("teardrop {r1} {r2} hole {hole} walls {} {deg}°", w.len()), &op, &w, from_level(0.5, deg * DEG), (0., 1.), 4., Some(&|x, y, z| { let d = sdf(&c, (x, y)) + sg * (z - 0.5) * (deg * DEG).tan(); let m = if hole { (-d).min(x).min(4. - x).min(y).min(3. - y) } else { d }; m.min(z).min(1. - z) })); }
    } }
}
/// A drafted body whose cones lean by a hair: what a point asks of it.
#[test] fn hair_lean() {
    let b = at_rest(prism::<f64>(&[round_corners(&[(0., 0.), (4., 0.), (4., 3.), (0., 3.)], &[0.5; 4])], (0., 2.)));
    let band = Band::linear(tol()).unwrap();
    for deg in [0.01, 0.03, 0.09, 0.2, 0.5, 1.0, 2.0] {
        let o = match draft_faces(&b, &sides(&b), from_level(0.7, deg * DEG), tol()) { Ok(o) => o, Err(e) => { println!("{deg}: {e}"); continue } };
        let mut unread = 0; let mut why = String::new();
        for i in 0..60 { let q = Point3::new(0.1 + 0.06 * i as f64, 0.21 + 0.043 * i as f64, 0.03 + 0.032 * i as f64);
            if let Err(e) = topo::point_in_solid(&o.body, q, band, tol()) { unread += 1; why = format!("{e:?}").chars().take(300).collect(); } }
        let cut = topo::subtract(&o.body, &at_rest(bar::<f64>([2., 1.5, -1.], [2., 1.5, 3.], 0.3)), tol()).map(|_| "cuts").map_err(|e| format!("{e}").chars().take(200).collect::<String>());
        println!("lean {deg}°: unread {unread} of 60 {why}; a hole then: {cut:?}");
    }
}
/// Level rounded outlines whose wall pair the engine leaves open, and the cost.
#[test] fn many_rounds() {
    let mut rng = test_utils::fuzz::Rng::from_seed(11);
    let (mut n, mut open, mut worst) = (0, 0, 0.0_f64);
    for k in 0..200 {
        let m = 3 + rng.below(4);
        let pts: Vec<_> = (0..m).map(|i| { let a = 0.3 + 6.283185 * (i as f64 + rng.range(-0.2, 0.2)) / m as f64; let r = rng.range(1.5, 2.0); (r * a.cos(), r * a.sin()) }).collect();
        let radii: Vec<f64> = (0..m).map(|_| rng.range(0.1, 0.5)).collect();
        let b = at_rest(prism::<f64>(&[round_corners(&pts, &radii)], (0., 1.)));
        let deg = [0.5, 1.0, 2.0, 3.0][rng.below(4)];
        let t = std::time::Instant::now(); n += 1;
        if let Err(e) = draft_faces(&b, &sides(&b), from_level(0., deg * DEG), tol()) { if !matches!(e, DraftError::RunsOut { .. }) { open += 1; println!("{k} {m} corners {deg}°: {e}"); } }
        worst = worst.max(t.elapsed().as_secs_f64());
    }
    println!("convex rounded prisms: {open} of {n} open, the slowest {worst:.1}s");
}
/// A held end that grows over a loose rod, where the round wall itself passes it.
#[test] fn held_grows_into_held() {
    let two = |x: f64, z: (f64, f64)| with(bar::<f64>([0., 0., 0.], [0., 0., 2.], 1.0), bar([x, 0., z.0], [x, 0., z.1], 0.05));
    let big = |b: &Body<f64>| faces_of_kind(b, K::Cylinder).into_iter().filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() > 0.95)).collect::<Vec<_>>();
    for (x, z, t) in [(1.2, (1.97, 2.5), -0.25), (1.2, (1.5, 2.5), -0.25), (1.2, (1.97, 2.5), -0.05), (1.3, (1.99, 2.01), -0.25)] {
        let b = two(x, z);
        go(&format!("rod at {x} from {z:?} under t {t}"), &b, &big(&b), from_level(0., f64::atan(t)), (0., 2.5), 2., None);
    }
    let b = bar::<f64>([0., 0., 0.], [0., 0., 2.], 1.0);
    for deg in [90.0, 100.0, 180.0, f64::NAN, f64::INFINITY, 89.9999, -26.0] { go(&format!("angle {deg}"), &b, &big(&b), from_level(1., deg * DEG), (0., 2.), 2., None); }
}
/// A plain bar in millimetres, by its size, turn and angle: the two halves of its own cone.
#[test] fn small_bars() {
    for size in [0.003, 0.01, 0.03, 0.1, 1.0] { for turn in [0.0, 1.265] { let r = size;
        let c: Loop = vec![(-r * f64::cos(turn), -r * f64::sin(turn), 1.0), (r * f64::cos(turn), r * f64::sin(turn), 1.0)];
        let b = at_rest(prism::<f64>(&[c], (0., 1.2 * size))); let mut line = String::new();
        for deg in [-0.22, 0.5, 1.0, 2.0] { let t = std::time::Instant::now(); let x = draft_faces(&b, &sides(&b), from_level(0., deg * DEG), tol());
            line += &format!(" {deg}:{}({:.1}s)", match x { Ok(_) => "ok".into(), Err(e) => format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string() }, t.elapsed().as_secs_f64()); }
        println!("bar of radius {size} turn {turn}:{line}");
    } }
}
#[test] fn wedge_least() { let b = at_rest(wedge(0.5, 0.3, 1.0)); for d in [2.0, 3.0, 5.0] { go(&format!("wedge {d}"), &b, &sides(&b), from_level(0., d * DEG), (0., 2.), 1., None); }
    let s = at_rest(wedge(0.0, 0.3, 1.0)); for d in [2.0, 3.0, 5.0] { go(&format!("sharp wedge {d}"), &s, &sides(&s), from_level(0., d * DEG), (0., 2.), 1., None); } }
/// Plain bars and rounded blocks turned any way.
#[test] fn turned_bars() {
    let mut rng = test_utils::fuzz::Rng::from_seed(77);
    for kind in ["bar", "block"] {
        let (mut n, mut open, mut slow, mut worst) = (0, 0, 0, 0.0_f64); let t0 = std::time::Instant::now();
        for k in 0..60 { if t0.elapsed().as_secs() > 220 { break; }
            let r = [0.01, 0.1, 1.0][k % 3]; let deg = [0.5, 1.0, 2.0, -2.0][k % 4];
            let c: Loop = if kind == "bar" { vec![(-r, 0., 1.0), (r, 0., 1.0)] } else { round_corners(&[(0., 0.), (4. * r, 0.), (4. * r, 3. * r), (0., 3. * r)], &[0.5 * r; 4]) };
            let pose = Pose { axis: [rng.range(-1., 1.), rng.range(-1., 1.), rng.range(-1., 1.)], angle: rng.range(-3., 3.), shift: [rng.range(-1., 1.), rng.range(-1., 1.), rng.range(-1., 1.)] };
            let b = at_rest(pose.body(prism::<f64>(&[c], (0., 2. * r)))); let axis = pose.draft::<f64>(0., 0.).pull.get();
            let w: Vec<_> = b.faces().map(|(f, _)| f).filter(|&f| normal_of::<f64>(&b, f).is_none_or(|m| (m[0] * axis.x + m[1] * axis.y + m[2] * axis.z).abs() < 0.5)).collect();
            let t = std::time::Instant::now(); n += 1;
            if let Err(e) = draft_faces(&b, &w, pose.draft(0., deg * DEG), tol()) { open += 1; println!("{kind} r {r} {deg}° [{:.1}s] {pose:?}: {}", t.elapsed().as_secs_f64(), e.to_string().chars().take(150).collect::<String>()); }
            let s = t.elapsed().as_secs_f64(); if s > 5.0 { slow += 1; } worst = worst.max(s);
        }
        println!("TURNED {kind}: {open} of {n} refused, {slow} over 5 s, slowest {worst:.1}s");
    }
}
