//! Round 5: one body and one move a case, printed a line each, by public doors alone, so that
//! the head's lines are read beside main's. It never merges.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::all)]
use geom_core::{Band, Point3, Tol, Vec3, WorkAllowance};
use sweep::test_support::{extruded, finished, lofted_cylinder, sketch_from_axes};
use topo::{AtRestBody, Body, FaceKey, SolidContainment};

type V = [f64; 3];
fn tol() -> Tol { Tol::witness() }
fn vec(a: V) -> Vec3<f64> { Vec3::new(a[0], a[1], a[2]) }
fn add(a: V, b: V, t: f64) -> V { [a[0] + t * b[0], a[1] + t * b[1], a[2] + t * b[2]] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn unit(a: V) -> V { let n = dot(a, a).sqrt(); [a[0] / n, a[1] / n, a[2] / n] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn prism(pts: Vec<(f64, f64, f64)>, at: V, u: V, v: V, h: f64) -> Body<f64> {
    let pts = pts.into_iter().map(|(x, y, b)| (geom_core::Point2::new(x, y), b)).collect();
    let unit = |a: V| vec(a);
    extruded(sketch_from_axes(Point3::new(at[0], at[1], at[2]), unit(u), unit(v), tol()), vec![profile::test_support::bulge_loop(pts)], h, tol())
}
fn boxed(lo: V, hi: V) -> Body<f64> {
    prism(vec![(lo[0], lo[1], 0.0), (hi[0], lo[1], 0.0), (hi[0], hi[1], 0.0), (lo[0], hi[1], 0.0)], [0.0, 0.0, lo[2]], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], hi[2] - lo[2])
}
fn rod(from: V, w: V, r: f64, h: f64) -> Body<f64> {
    let w = unit(w);
    let u = unit(if w[2].abs() > 0.9 { cross([1.0, 0.0, 0.0], w) } else { cross([0.0, 0.0, 1.0], w) });
    prism(vec![(-r, 0.0, 1.0), (r, 0.0, 1.0)], from, u, cross(w, u), h)
}
fn done(b: Body<f64>) -> AtRestBody<f64> { finished("a review's body", b, tol()) }
fn less(a: Body<f64>, b: Body<f64>) -> Body<f64> {
    let out = topo::subtract(&done(a), &done(b), tol()).unwrap();
    let b: &Body<f64> = &out.body().unwrap().body;
    b.clone()
}
fn on_plane(b: &Body<f64>, n: V, d: f64) -> Vec<FaceKey> {
    b.faces().filter(|&(f, _)| matches!(b.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if {
        let (o, a) = (frame.origin(), frame.axis());
        (a.x * n[0] + a.y * n[1] + a.z * n[2]).abs() > 1.0 - 1e-9 && (o.x * n[0] + o.y * n[1] + o.z * n[2] - d).abs() < 1e-9
    })).map(|(f, _)| f).collect()
}

fn sub(a: V, b: V) -> V { add(a, b, -1.0) }
fn rot(v: V, k: V, a: f64) -> V {
    let (s, c) = a.sin_cos();
    add(add([v[0] * c, v[1] * c, v[2] * c], cross(k, v), s), k, dot(k, v) * (1.0 - c))
}
/// The lofted unit cylinder from `from` along `w`, its seams turned by `phase` about it.
fn loft(from: V, w: V, h: f64, phase: f64) -> Body<f64> {
    let w = unit(w);
    let o = Point3::new(0.0, 0.0, 0.0);
    let motion = |a: &geom_core::Affine3<f64>| geom_core::test_support::rigid(a, tol());
    let raw = topo::transform_rigid(&lofted_cylinder(h, tol()), &motion(&geom_core::Affine3::rotation_about_axis(o, Vec3::unit_z(), phase))).unwrap();
    let k = cross([0.0, 0.0, 1.0], w);
    let n = dot(k, k).sqrt();
    let raw = if n < 1e-9 { raw } else {
        topo::transform_rigid(&raw, &motion(&geom_core::Affine3::rotation_about_axis(o, vec(unit(k)), n.atan2(w[2])))).unwrap()
    };
    topo::transform_rigid(&raw, &geom_core::RigidMotion::translation(vec(from)).unwrap()).unwrap()
}
#[derive(Clone, Debug)]
enum Tool { Rod(V, V, f64, f64), Loft(V, V, f64, f64), Box(V, V), Ball(V, f64), Cone(V, V, f64, f64) }
impl Tool {
    fn off(&self, q: V) -> f64 {
        let cyl = |from: V, w: V, r: f64, h: f64| { let w = unit(w); let p = sub(q, from); let t = dot(p, w); let o = add(p, w, -t); (dot(o, o).sqrt() - r).max(-t).max(t - h) };
        match *self {
            Tool::Rod(f, w, r, h) => cyl(f, w, r, h),
            Tool::Loft(f, w, h, _) => cyl(f, w, 1.0, h),
            Tool::Box(l, h) => (0..3).map(|i| (l[i] - q[i]).max(q[i] - h[i])).fold(f64::MIN, f64::max),
            Tool::Cone(a, w, k, h) => { let w = unit(w); let p = sub(q, a); let t = dot(p, w); let o = add(p, w, -t); ((dot(o, o).sqrt() - k * t) / (1.0 + k * k).sqrt()).max(t - h) }
            Tool::Ball(c, r) => { let p = sub(q, c); dot(p, p).sqrt() - r }
        }
    }
    fn body(&self) -> Body<f64> {
        match *self {
            Tool::Rod(f, w, r, h) => rod(f, w, r, h),
            Tool::Loft(f, w, h, p) => loft(f, w, h, p),
            Tool::Box(l, h) => boxed(l, h),
            Tool::Cone(a, w, k, h) => {
                let at = |x: f64, y: f64| (geom_core::Point2::new(x, y), 0.0);
                let raw = sweep::test_support::revolved_about_y_at(vec![at(0.0, 0.0), at(h * k, h), at(0.0, h)], sweep::Revolution::Full, tol());
                let w = unit(w);
                let axis = cross([0.0, 1.0, 0.0], w);
                let turn = geom_core::Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), vec(unit(axis)), dot(axis, axis).sqrt().atan2(w[1]));
                let raw = topo::transform_rigid(&raw, &geom_core::test_support::rigid(&turn, tol())).unwrap();
                topo::transform_rigid(&raw, &geom_core::RigidMotion::translation(vec(a)).unwrap()).unwrap()
            }
            Tool::Ball(c, r) => sweep::test_support::ball_poled_y(r, vec(c), tol()),
        }
    }
}
fn quiet<R>(f: impl FnOnce() -> R) -> Option<R> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok() }
/// What a moved body says against the formula: `tools` off a box whose x = `wall`.
fn judged(moved: Body<f64>, tools: &[Tool], (lo, hi): (V, V), near: (V, V)) -> String {
    let Some(b) = quiet(|| done(moved)) else { return "served, unfinished".into() };
    let b: &Body<f64> = &b;
    let out = |q: V| tools.iter().map(|t| -t.off(q)).chain((0..3).flat_map(|i| [lo[i] - q[i], q[i] - hi[i]])).fold(f64::MIN, f64::max);
    let (mut wrong, mut asked) = (0, 0);
    let k = 14;
    for i in 0..k * k * k {
        let f = |j: usize, a: usize| near.0[a] + (near.1[a] - near.0[a]) * ((j as f64 + 0.37) / k as f64);
        let q = [f(i % k, 0), f(i / k % k, 1), f(i / k / k, 2)];
        if out(q).abs() < 2e-3 { continue; }
        if let Ok(c) = topo::point_in_solid(b, Point3::new(q[0], q[1], q[2]), Band::linear(tol()).unwrap(), tol()) {
            asked += 1;
            if (c == SolidContainment::In) != (out(q) < 0.0) { wrong += 1; }
        }
    }
    if wrong == 0 { "SERVED right".into() } else { format!("SERVED WRONG {wrong}/{asked}") }
}
/// The whole body, by `replace_faces_offset` and by every chart at once.
fn run(label: &str, tools: &[Tool], lo: V, hi: V, moves: &[f64], near: (V, V)) {
    let Some(operand) = quiet(|| done(tools.iter().fold(boxed(lo, hi), |b, t| less(b, t.body())))) else { println!("{label}: unbuilt"); return };
    let wall = on_plane(&operand, [1.0, 0.0, 0.0], hi[0]);
    for &d in moves {
        let mut moved: Body<f64> = { let b: &Body<f64> = &operand; b.clone() };
        let got = quiet(|| topo::replace_faces_offset(&mut moved, &wall, d, tol(), WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e:?}")));
        let said = match got {
            None => "PANIC".into(),
            Some(Err(e)) => e.split([' ', '(', '{']).next().unwrap().to_string() + &(e.find("cause").map_or(String::new(), |i| e[i..].chars().take(40).collect())),
            Some(Ok(())) => judged(moved, tools, (lo, [hi[0] + d, hi[1], hi[2]]), ([near.0[0], near.0[1], near.0[2]], [near.1[0].max(hi[0] + d + 0.05), near.1[1], near.1[2]])),
        };
        println!("{label}, out {d:.3}: {said}");
    }
}
fn env(name: &str, or: u64) -> u64 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or) }

/// A leaning hole of splines whose mouth passes a thin round hole's, by the turn of its seams.
#[test]
#[ignore = "a review probe"]
fn a_spline_passes() {
    for lean in [1.0_f64, 2.0, 3.0, 5.0] {
        let a = (1.0 + lean * lean).sqrt();
        for turn in [0.0, 15.0, 30.0, 45.0, 60.0, 75.0_f64] {
            let (r2, deep) = (0.05, 1.3);
            let start = 1.05 * a + r2;
            let w = [1.0, -lean, 0.0];
            let from = [4.0 - deep, start + deep * lean, 0.1];
            let tools = [Tool::Rod([-0.5, 0.0, 0.1], [1.0, 0.0, 0.0], r2, 20.0), Tool::Loft(from, w, 12.0 * a, turn.to_radians())];
            let moves = [0.01, 2.05, 2.15, 2.3, 2.6, 3.2].map(|s| if s < 1.0 { s } else { (s * a + 2.0 * r2) / lean });
            run(&format!("lean {lean} turn {turn}"), &tools, [0.0, -45.0, -3.0], [4.0, 45.0, 3.0], &moves, ([2.5, -0.2, -0.1], [4.0, 0.2, 0.3]));
        }
    }
}
/// Parts with one to three cuts in the wall, and the wall moved either way.
#[test]
#[ignore = "a review probe"]
fn many() {
    let mut rng = test_utils::fuzz::Rng::from_seed(env("REVIEW_SEED", 1));
    let (t0, secs) = (std::time::Instant::now(), env("REVIEW_SECS", 300));
    for case in 0..env("REVIEW_CASES", 150) {
        if t0.elapsed().as_secs() > secs { println!("stopped at {case}"); break; }
        let hi = [4.0, 6.0, 4.0];
        let mut tools = Vec::new();
        for _ in 0..1 + rng.below(3) {
            let c = [4.0, rng.range(0.0, 6.0), rng.range(0.3, 3.7)];
            let w = [1.0, rng.range(-3.0, 3.0), if rng.below(2) == 0 { 0.0 } else { rng.range(-1.0, 1.0) }];
            let back = rng.range(0.3, 1.5);
            let r = rng.range(0.05, 0.6);
            tools.push(match rng.below(6) {
                0 | 1 | 2 => Tool::Rod(add(c, w, -back), w, r, 30.0),
                3 => Tool::Loft([2.7, rng.range(1.5, 4.5), 2.0], [1.0, rng.range(-1.0, 1.0), 0.0], 20.0, rng.range(0.0, 1.57)),
                4 => Tool::Box([4.0 - back, c[1] - r, c[2] - 0.25], [20.0, c[1] + r, c[2] + 0.25]),
                _ => Tool::Ball([4.0 + rng.range(-0.3, 0.1), c[1], c[2]], r + 0.35),
            });
        }
        let moves = [0.02, -0.05, rng.range(0.1, 0.5), rng.range(0.5, 2.5), -rng.range(0.1, 0.8)];
        run(&format!("case {case}"), &tools, [0.0; 3], hi, &moves, ([2.5, 0.0, 0.0], [4.1, 6.0, 4.0]));
    }
}
/// [`a_spline_passes`] over more sizes, leans and turns, told by the answer alone: each of these moves
/// makes the two holes cross.
#[test]
#[ignore = "a review probe"]
fn a_spline_passes_by_size() {
    for lean in [0.5_f64, 1.0, 1.5, 2.0, 3.0, 5.0, 8.0] {
        let a = (1.0 + lean * lean).sqrt();
        for r2 in [0.05, 0.3, 1.0, 2.0] {
            for turn in [0.0, 20.0, 45.0_f64] {
                for z in [0.0, 0.3] {
                    let deep = 1.0 / lean + 0.1;
                    let start = 1.05 * a + r2;
                    let y = start + 0.0;
                    let from = [4.0 - deep, y + deep * lean, z];
                    let tools = [Tool::Rod([-0.5, 0.0, 0.0], [1.0, 0.0, 0.0], r2, 40.0), Tool::Loft(from, [1.0, -lean, 0.0], 30.0 * a, turn.to_radians())];
                    let Some(part) = quiet(|| done(tools.iter().fold(boxed([0.0, -60.0, -5.0], [4.0, 60.0, 5.0]), |b, t| less(b, t.body())))) else { println!("lean {lean} r {r2} turn {turn} z {z}: unbuilt"); continue };
                    let wall = on_plane(&part, [1.0, 0.0, 0.0], 4.0);
                    for past in [1.08, 1.5] {
                        let d = (y + past * (a + r2)) / lean;
                        let mut moved: Body<f64> = { let b: &Body<f64> = &part; b.clone() };
                        let got = quiet(|| topo::replace_faces_offset(&mut moved, &wall, d, tol(), WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e:?}")));
                        let said = match got { None => "PANIC".into(), Some(Err(e)) => e.chars().take(70).collect::<String>(), Some(Ok(())) => match quiet(|| done(moved)) { Some(_) => "SERVED, FINISHED, CROSSED".into(), None => "served raw, unfinished".into() } };
                        println!("lean {lean} r {r2} turn {turn} z {z} out {d:.3}: {said}");
                    }
                }
            }
        }
    }
}

/// A hole whose move main refuses and the head serves, beside a leaning hole of splines that passes a
/// thin straight one: by itself each half, and then both in one wall.
#[test]
#[ignore = "a review probe"]
fn a_cut_laid_beside_splines_that_pass() {
    let pass = |lean: f64| {
        let a = (1.0 + lean * lean).sqrt();
        let (r2, deep) = (0.1, 1.0 / lean + 0.1);
        let start = 1.05 * a + r2;
        let d = (start + 1.2 * (a + r2)) / lean;
        (vec![Tool::Rod([-0.5, 0.0, 0.0], [1.0, 0.0, 0.0], r2, 40.0), Tool::Loft([4.0 - deep, start + deep * lean, 0.0], [1.0, -lean, 0.0], 30.0 * a, 0.3)], d)
    };
    for lean in [0.5_f64, 1.0] {
        let (two, d) = pass(lean);
        for bore_lean in [0.0, 0.5, 1.0, 2.0, 3.0, 5.0] {
            for r in [0.2, 0.8] {
                for roll in [1.0, -1.0] {
                    let bore = Tool::Rod([3.3, 0.0, 6.0 * roll], unit([1.0, bore_lean * roll, 0.0]), r, 60.0);
                    for (name, tools) in [("alone", vec![bore.clone()]), ("with", two.iter().cloned().chain([bore.clone()]).collect())] {
                        let Some(part) = quiet(|| done(tools.iter().fold(boxed([0.0, -80.0, -12.0], [4.0, 80.0, 12.0]), |b, t| less(b, t.body())))) else { println!("lean {lean} bore {bore_lean} {r} {roll} {name}: unbuilt"); continue };
                        let wall = on_plane(&part, [1.0, 0.0, 0.0], 4.0);
                        let mut moved: Body<f64> = { let b: &Body<f64> = &part; b.clone() };
                        let got = quiet(|| topo::replace_faces_offset(&mut moved, &wall, d, tol(), WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e:?}")));
                        let said = match got { None => "PANIC".into(), Some(Err(e)) => e.chars().take(90).collect::<String>(), Some(Ok(())) => judged(moved, &tools, ([0.0, -80.0, -12.0], [4.0 + d, 80.0, 12.0]), ([3.0, -0.2, -0.2], [4.0 + d, 0.2, 0.2])) };
                        println!("lean {lean} bore {bore_lean} {r} {roll} {name}: {said}");
                    }
                }
            }
        }
    }
}
/// A round post with a wide radial hole and a thin one that leans to it along the post: the wall moved
/// out until the thin one's rim is past. The holes are turned about the post, so that its seam parts
/// either rim, both or none.
#[test]
#[ignore = "a review probe"]
fn past_in_a_round_wall() {
    for lean in [1.0_f64, 2.0, 3.0] {
        for r in [0.05, 0.2] {
            for turn in [0.0, 8.0, 90.0, 170.0, 180.0, 188.0_f64] {
                let wide = 0.5;
                let (c, s) = (turn.to_radians().cos(), turn.to_radians().sin());
                let a = (1.0 + lean * lean).sqrt();
                let start = wide + 1.3 * r * a + 0.05;
                let w = unit([c, s, -lean]);
                let deep = 0.2_f64.max(r / lean + 0.05);
                let from = [c * (3.0 - deep), s * (3.0 - deep), start + lean * deep];
                let tools = [Tool::Rod([0.0; 3], [c, s, 0.0], wide, 30.0), Tool::Rod(from, w, r, 60.0)];
                let post = rod([0.0, 0.0, -8.0], [0.0, 0.0, 1.0], 3.0, 16.0);
                let Some(part) = quiet(|| done(tools.iter().fold(post, |b, t| less(b, t.body())))) else { println!("lean {lean} r {r} turn {turn}: unbuilt"); continue };
                let wall: Vec<_> = part.faces().filter(|&(f, _)| matches!(part.face_surface(f), Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - 3.0).abs() < 1e-9)).map(|(f, _)| f).collect();
                let over = (start + wide + 1.3 * r * a) / lean;
                for d in [0.01, -0.01, 0.5 * over, over, 1.2 * over] {
                    let mut moved: Body<f64> = { let b: &Body<f64> = &part; b.clone() };
                    let got = quiet(|| topo::replace_faces_offset(&mut moved, &wall, d, tol(), WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e:?}")));
                    let said = match got { None => "PANIC".into(), Some(Err(e)) => e.chars().take(60).collect::<String>(), Some(Ok(())) => match quiet(|| done(moved)) {
                        None => "served raw, unfinished".to_string(),
                        Some(b) => {
                            let b: &Body<f64> = &b;
                            let (mut wrong, mut asked) = (0, 0);
                            for i in 0..2000 {
                                let t = 2.4 + (0.55 + d) * (i % 40) as f64 / 40.0;
                                let z = 0.9 * (start + r * a) * ((i / 40) as f64 + 0.31) / 50.0 - 0.3;
                                let q = [c * t - s * 0.011, s * t + c * 0.011, z];
                                let off = tools.iter().map(|k| -k.off(q)).fold((q[0] * q[0] + q[1] * q[1]).sqrt() - 3.0 - d, f64::max);
                                if off.abs() < 2e-3 { continue; }
                                if let Ok(k) = topo::point_in_solid(b, Point3::new(q[0], q[1], q[2]), Band::linear(tol()).unwrap(), tol()) { asked += 1; if (k == SolidContainment::In) != (off < 0.0) { wrong += 1; } }
                            }
                            if wrong == 0 { format!("SERVED right of {asked}") } else { format!("SERVED WRONG {wrong}/{asked}") }
                        }
                    } };
                    println!("lean {lean} r {r} turn {turn} out {d:.3}: {said}");
                }
            }
        }
    }
}

/// The answer to one move of the wall x = 4, without a judgement.
fn told(tools: &[Tool], (lo, hi): (V, V), d: f64) -> String {
    let Some(part) = quiet(|| done(tools.iter().fold(boxed(lo, hi), |b, t| less(b, t.body())))) else { return "unbuilt".into() };
    let wall = on_plane(&part, [1.0, 0.0, 0.0], hi[0]);
    let mut moved: Body<f64> = { let b: &Body<f64> = &part; b.clone() };
    match quiet(|| topo::replace_faces_offset(&mut moved, &wall, d, tol(), WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e:?}"))) {
        None => "PANIC".into(),
        Some(Err(e)) => e.chars().take(60).collect(),
        Some(Ok(())) => if quiet(|| done(moved)).is_some() { "SERVED".into() } else { "served raw, unfinished".into() },
    }
}
/// A thing of the wall, far off, that main may refuse to move, alone and beside a hole of splines that
/// the same move takes past a thin hole: every `with` is a crossed body.
#[test]
#[ignore = "a review probe"]
fn far_things() {
    for lean in [1.0_f64, 1.5, 0.5] {
        if std::env::var("LEAN").is_ok_and(|l| l.parse::<f64>().unwrap() != lean) { continue; }
        let a = (1.0 + lean * lean).sqrt();
        let (r2, deep) = (0.1, 1.0 / lean + 0.1);
        let start = 1.05 * a + r2;
        let d = (start + 1.2 * (a + r2)) / lean;
        let two = vec![Tool::Rod([-0.5, 0.0, 0.0], [1.0, 0.0, 0.0], r2, 40.0), Tool::Loft([4.0 - deep, start + deep * lean, 0.0], [1.0, -lean, 0.0], 30.0 * a, 0.3)];
        let (lo, hi) = ([0.0, -60.0, -5.0], [4.0, 60.0, 30.0]);
        let z = 15.0;
        let mut far: Vec<(String, Vec<Tool>)> = Vec::new();
        for f in [0.1, 0.4, 0.8, 0.95, 1.05] {
            for r in [0.5, 2.0] {
                let k = f * r / d;
                for (name, w) in [("y", [1.0, k, 0.0]), ("z", [1.0, 0.0, k]), ("-z", [1.0, 0.0, -k])] {
                    far.push((format!("bore slid {f} of r {r} to {name}"), vec![Tool::Rod([-2.0, 0.0, z], w, r, 60.0)]));
                    far.push((format!("blind bore slid {f} of r {r} to {name}"), vec![Tool::Rod([2.0, 0.0, z], w, r, 60.0)]));
                    far.push((format!("notch slid {f} of r {r} to {name}"), vec![Tool::Rod([-2.0, 0.0, 30.0], w, r, 60.0)]));
                    far.push((format!("slant bores slid {f} of r {r} to {name}, and a straight one beside"), vec![Tool::Rod([-2.0, 0.0, z], w, r, 60.0), Tool::Rod([-2.0, 2.5 * r + 1.0, z], [1.0, 0.0, 0.0], r, 60.0)]));
                    far.push((format!("bore slid {f} of r {r} to {name} by a bore along y"), vec![Tool::Rod([-2.0, 0.0, z], w, r, 60.0), Tool::Rod([1.5, -50.0, z + 0.3 * r], [0.0, 1.0, 0.0], 0.6 * r, 100.0)]));
                }
            }
        }
        // Long rims: the slide is `f` of half the rim's length.
        for steep in [1.5_f64, 2.0, 3.0, 5.0] {
            for f in [0.15, 0.3, 0.45, 0.6, 0.75, 0.9] {
                let r = steep * d / (f * (1.0 + steep * steep).sqrt());
                if r > 9.0 { continue; }
                for (name, w) in [("y", [1.0, steep, 0.0]), ("-y", [1.0, -steep, 0.0]), ("yz", [1.0, steep * 0.9, steep * 0.436])] {
                    if name == "yz" && r > 5.0 { continue; }
                    far.push((format!("steep {steep} to {name} slid {f} of half"), vec![Tool::Rod(add([4.0, 0.0, z], w, -12.0), w, r, 300.0)]));
                }
            }
        }
        for c in [-1.0, 0.0, 1.0, 3.0] {
            far.push((format!("ball {c}"), vec![Tool::Ball([4.0 + c, 0.0, z], d + 1.5 + c.abs())]));
            far.push((format!("ball {c} on top"), vec![Tool::Ball([4.0 + c, 0.0, 30.0], d + 1.5 + c.abs())]));
            far.push((format!("groove along y {c}"), vec![Tool::Rod([4.0 + c, -50.0, z], [0.0, 1.0, 0.0], d + 1.5 + c.abs(), 100.0)]));
        }
        for (k, b) in [(0.2, 0.0), (0.2, 0.1), (0.5, 0.05), (0.5, 0.2)] {
            far.push((format!("cone opening {k} {b}"), vec![Tool::Cone([1.0, 0.0, z], [1.0, b, 0.0], k, 30.0)]));
            far.push((format!("cone closing {k} {b}"), vec![Tool::Cone([4.0 + d + 3.0, 0.0, z], [-1.0, b, 0.0], k, d + 5.0)]));
            far.push((format!("cone closing {k} {b} on top"), vec![Tool::Cone([4.0 + d + 3.0, 0.0, 29.9], [-1.0, b, 0.0], k, d + 5.0)]));
            far.push((format!("cone opening {k} {b} on top"), vec![Tool::Cone([1.0, 0.0, 29.9], [1.0, b, 0.0], k, 30.0)]));
        }
        for (name, more) in far {
            if !std::env::var("FAR").unwrap_or_default().split(',').any(|k| name.contains(k)) { continue; }
            let alone = told(&more, (lo, hi), d);
            println!("lean {lean} {name} alone: {alone}");
            let with: Vec<_> = two.iter().cloned().chain(more).collect();
            println!("lean {lean} {name} with: {}", told(&with, (lo, hi), d));
        }
    }
}
/// Walls with a groove, a hole of splines and one or two leaning bores, each judged by the formula.
#[test]
#[ignore = "a review probe"]
fn grooved() {
    let mut rng = test_utils::fuzz::Rng::from_seed(env("REVIEW_SEED", 1));
    let (t0, secs) = (std::time::Instant::now(), env("REVIEW_SECS", 300));
    for case in 0..env("REVIEW_CASES", 400) {
        if t0.elapsed().as_secs() > secs { println!("stopped at {case}"); break; }
        let hi = [4.0, 9.0, 6.0];
        let mut tools = vec![Tool::Loft([2.5, rng.range(3.5, 5.5), 3.0], [1.0, if rng.below(2) == 0 { 0.0 } else { rng.range(-0.8, 0.8) }, 0.0], 25.0, rng.range(0.0, 1.57))];
        if rng.below(3) > 0 {
            let r = rng.range(0.4, 1.0);
            let x = 4.0 + rng.range(-0.3, 0.6);
            tools.push(if rng.below(2) == 0 { Tool::Rod([x + 1.0, 1.2, -1.0], [0.0, 0.0, 1.0], r + 1.0, 9.0) } else { Tool::Rod([x + 1.0, -1.0, 0.5], [0.0, 1.0, 0.0], r + 1.0, 12.0) });
        }
        for _ in 0..1 + rng.below(2) {
            let back = rng.range(0.3, 1.5);
            let w = [1.0, rng.range(-2.0, 2.0), rng.range(-1.0, 1.0)];
            tools.push(Tool::Rod(add([4.0, rng.range(1.0, 8.0), rng.range(1.0, 5.5)], w, -back), w, rng.range(0.05, 0.5), 30.0));
        }
        let moves = [0.02, rng.range(0.1, 0.5), rng.range(0.3, 1.0), -rng.range(0.05, 0.25)];
        run(&format!("case {case}"), &tools, [0.0; 3], hi, &moves, ([2.5, 0.0, 0.0], [4.1, 9.0, 6.0]));
    }
}
/// Random parts, one random chart of each moved by random distances, told by the answer alone. With
/// `REVIEW_LOUD` the head prints what it read of each rim before the answer's line.
#[test]
#[ignore = "a review probe"]
fn broad() {
    let seed = env("REVIEW_SEED", 1);
    let (t0, secs) = (std::time::Instant::now(), env("REVIEW_SECS", 600));
    for case in 0..env("REVIEW_CASES", 100000) {
        if t0.elapsed().as_secs() > secs { println!("stopped at {case}"); break; }
        let mut rng = test_utils::fuzz::Rng::from_seed(seed * 1_000_000 + case);
        let (lo, hi) = ([0.0; 3], [4.0, 6.0, 5.0]);
        let mut part = Some(boxed(lo, hi));
        let mut names = Vec::new();
        for _ in 0..1 + rng.below(3) {
            let c = [4.0, rng.range(0.0, 6.0), rng.range(0.0, 5.0)];
            let s = [0.0, 0.4, 1.5, 4.0][rng.below(4)];
            let w = [1.0, rng.range(-1.0, 1.0) * s, rng.range(-1.0, 1.0) * s];
            let r = rng.range(0.1, 1.2);
            let back = rng.range(0.3, 3.0);
            let tool = match rng.below(8) {
                0..=2 => Tool::Rod(add(c, w, -back), w, r, 30.0),
                3 => Tool::Ball([4.0 + rng.range(-1.0, 1.0), c[1], c[2]], r + 0.6),
                4 => Tool::Cone(add(c, w, -back), w, rng.range(0.1, 0.6), 12.0),
                5 => Tool::Cone(add(c, w, 4.0), [-w[0], -w[1], -w[2]], rng.range(0.1, 0.4), 5.0),
                6 => Tool::Rod([c[0] + rng.range(-1.0, 1.0), -1.0, c[2]], [0.0, 1.0, rng.range(-0.2, 0.2)], r, 9.0),
                _ => Tool::Rod([-1.0, c[1], c[2]], w, r, 30.0),
            };
            names.push(format!("{tool:.3?}"));
            part = part.and_then(|p| quiet(|| { done(p.clone()); less(p, tool.body()) }));
        }
        let Some(part) = part.and_then(|p| quiet(|| done(p))) else { continue };
        let faces: Vec<FaceKey> = part.faces().map(|(f, _)| f).collect();
        let wall = on_plane(&part, [1.0, 0.0, 0.0], 4.0);
        for k in 0..4 {
            let group = if k < 3 && !wall.is_empty() { wall.clone() } else {
                let f = faces[rng.below(faces.len())];
                let its = part.get_face(f).unwrap().surface;
                faces.iter().copied().filter(|&g| part.get_face(g).unwrap().surface == its).collect()
            };
            let d = [rng.range(0.02, 0.2), rng.range(0.2, 2.0), -rng.range(0.02, 0.8), rng.range(-0.4, 0.4)][k];
            let mut moved: Body<f64> = { let b: &Body<f64> = &part; b.clone() };
            let said = match quiet(|| topo::replace_faces_offset(&mut moved, &group, d, tol(), WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e:?}"))) {
                None => "PANIC".into(),
                Some(Err(e)) => e.chars().take(60).collect::<String>(),
                Some(Ok(())) => if quiet(|| done(moved)).is_some() { "SERVED".into() } else { "served raw, unfinished".into() },
            };
            println!("case {case}.{k}: {said}");
            if k == 0 { println!("   {}", names.join(" ; ")); }
        }
    }
}
/// A leaning bore whose rim slides past its own middle, and far from it a STRAIGHT hole of splines with
/// a straight thing beside it that it does not touch: every one is a right body before and after.
#[test]
#[ignore = "a review probe"]
fn kept() {
    let mut rng = test_utils::fuzz::Rng::from_seed(env("REVIEW_SEED", 1));
    let t0 = std::time::Instant::now();
    let (lo, hi) = ([0.0, -20.0, -4.0], [4.0, 20.0, 30.0]);
    let spline = Tool::Loft([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 30.0, 0.0);
    let beside = [
        ("a thin hole at the diagonal", Tool::Rod([-1.0, 0.85, 0.85], [1.0, 0.0, 0.0], 0.1, 30.0)),
        ("a thin hole beside", Tool::Rod([-1.0, 1.6, 0.0], [1.0, 0.0, 0.0], 0.1, 30.0)),
        ("a groove along y", Tool::Rod([5.0, -25.0, 2.4], [0.0, 1.0, 0.0], 1.25, 50.0)),
        ("a groove along z", Tool::Rod([5.0, 2.4, -5.0], [0.0, 0.0, 1.0], 1.25, 8.0)),
    ];
    for case in 0..env("REVIEW_CASES", 1000) {
        if t0.elapsed().as_secs() > env("REVIEW_SECS", 600) { println!("stopped at {case}"); break; }
        let (s, turn) = (rng.range(0.5, 4.0), rng.range(0.0, core::f64::consts::TAU));
        let w = [1.0, s * turn.cos(), s * turn.sin()];
        let (r, d) = (rng.range(0.1, 1.0), rng.range(0.2, 1.0));
        let f = d * s / (r * (1.0 + s * s).sqrt());
        if !(1.01..1.8).contains(&f) { continue; }
        let bore = Tool::Rod(add([4.0, 0.0, 30.0 + rng.range(-1.0, 1.0) * r], w, -2.5), w, r, 30.0);
        let alone = told(&[bore.clone()], (lo, hi), d);
        println!("case {case} lean {s:.3} turn {turn:.3} r {r:.3} d {d:.3} slid {f:.3} alone: {alone}");
        if alone != "SERVED" { continue; }
        for (name, by) in &beside {
            println!("case {case} with {name}: {}", told(&[spline.clone(), by.clone(), bore.clone()], (lo, hi), d));
        }
    }
}
/// The same in round numbers, and judged: a block with a straight hole of splines, a groove beside it
/// that it does not touch, and a leaning notch in the far edge, whose rim slides past its own middle.
#[test]
#[ignore = "a review probe"]
fn lost() {
    let (lo, hi) = ([0.0, -8.0, -4.0], [4.0, 8.0, 8.0]);
    let spline = Tool::Loft([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 30.0, 0.0);
    let along_y = Tool::Rod([5.0, -25.0, 2.4], [0.0, 1.0, 0.0], 1.25, 50.0);
    let along_z = Tool::Rod([5.0, 2.4, -5.0], [0.0, 0.0, 1.0], 1.25, 8.0);
    let notch = |s: f64, r: f64| Tool::Rod(add([4.0, -3.0, 8.0], [1.0, s, 0.0], -2.0), [1.0, s, 0.0], r, 30.0);
    let near = ([2.0, -3.9, -1.3], [4.0, 4.0, 8.0]);
    run("lean plain", &[spline.clone(), along_y.clone()], lo, hi, &[0.5], near);
    for (s, r) in [(2.0, 0.3), (1.0, 0.3), (3.0, 0.3), (2.0, 0.6)] {
        run(&format!("lean {s} r {r}, notch alone"), &[notch(s, r)], lo, hi, &[0.5], near);
        run(&format!("lean {s} r {r}, by a groove along y"), &[spline.clone(), along_y.clone(), notch(s, r)], lo, hi, &[0.5], near);
        run(&format!("lean {s} r {r}, by a groove along z"), &[spline.clone(), along_z.clone(), notch(s, r)], lo, hi, &[0.5], near);
        run(&format!("lean {s} r {r}, no groove"), &[spline.clone(), notch(s, r)], lo, hi, &[0.5], near);
    }
    // A notch that leaves the block as it slides.
    for c in [-0.9, -0.5, 0.0, 0.5] {
        let r = 0.159;
        run(&format!("lean up {c}"), &[Tool::Rod(add([4.0, 0.0, 8.0 + c * r], [1.0, 0.0, 0.711], -2.5), [1.0, 0.0, 0.711], r, 30.0)], lo, hi, &[0.451], ([2.0, -0.3, 6.0], [4.0, 0.3, 8.0]));
    }
}
/// A leaning cone that closes as the wall moves out, its rim slid by less than half its own width, by
/// itself and beside a hole of splines that the same move takes past a thin one.
#[test]
#[ignore = "a review probe"]
fn cones() {
    for lean in [1.0_f64, 0.5] {
        let a = (1.0 + lean * lean).sqrt();
        let (r2, deep) = (0.1, 1.0 / lean + 0.1);
        let start = 1.05 * a + r2;
        let d = (start + 1.2 * (a + r2)) / lean;
        let two = vec![Tool::Rod([-0.5, 0.0, 0.0], [1.0, 0.0, 0.0], r2, 40.0), Tool::Loft([4.0 - deep, start + deep * lean, 0.0], [1.0, -lean, 0.0], 30.0 * a, 0.3)];
        let (lo, hi) = ([0.0, -60.0, -5.0], [4.0, 60.0, 40.0]);
        for (k, s) in [(0.25, 0.75), (0.25, 0.5), (0.25, 1.0), (0.4, 1.0), (0.4, 0.6), (0.15, 0.4)] {
            for past in [1.5, 2.0, 3.0] {
                for (name, way) in [("z", [0.0, 0.0, 1.0]), ("y", [0.0, 1.0, 0.0])] {
                    // The apex stands `past` moves out of the wall.
                    let apex = [4.0 + past * d, way[1] * s * past * d, 18.0 + way[2] * s * past * d];
                    let cone = Tool::Cone(apex, [-1.0, -s * way[1], -s * way[2]], k, (past * d + 5.0) * (1.0 + s * s).sqrt());
                    let label = format!("lean {lean} cone {k} to {name} by {s}, apex {past}");
                    let alone = told(&[cone.clone()], (lo, hi), d);
                    println!("{label} alone: {alone}");
                    if alone != "SERVED" { continue; }
                    println!("{label} with: {}", told(&two.iter().cloned().chain([cone]).collect::<Vec<_>>(), (lo, hi), d));
                }
            }
        }
    }
}
/// A notch that all but leaves its edge as it slides up, judged where it is.
#[test]
#[ignore = "a review probe"]
fn leaving() {
    for c in [-1.05, -1.0, -0.95, -0.9, -0.85, -0.8, -0.7] {
        for (s, r, d) in [(0.711, 0.159, 0.451), (1.0, 0.2, 0.4), (0.5, 0.4, 0.9)] {
            let top = 8.0 + c * r + s * d - r * (1.0_f64 + s * s).sqrt();
            let tool = Tool::Rod(add([4.0, 0.0, 8.0 + c * r], [1.0, 0.0, s], -2.5), [1.0, 0.0, s], r, 30.0);
            run(&format!("lean {s} r {r} c {c}, {:.4} deep after", 8.0 - top), &[tool], [0.0, -8.0, 4.0], [4.0, 8.0, 8.0], &[d], ([3.5, -r, 7.8], [4.0, r, 8.0]));
        }
    }
}
/// The scene of the PR's own row with a closing cone for the far bore, in round numbers, and judged.
#[test]
#[ignore = "a review probe"]
fn a_cone_for_the_far_bore() {
    let (lo, hi) = ([0.0, -12.0, -3.0], [4.0, 12.0, 30.0]);
    let thin = Tool::Rod([-0.5, 0.0, 0.0], [1.0, 0.0, 0.0], 0.1, 20.0);
    let splines = Tool::Loft([2.9, 2.685, 0.0], [1.0, -1.0, 0.0], 40.0, 0.3);
    let near = ([3.0, -0.2, -0.2], [4.0, 0.2, 0.2]);
    for (k, s, h) in [(0.4, 0.6, 5.0), (0.4, 1.0, 5.0), (0.25, 0.5, 7.0)] {
        let cone = Tool::Cone([4.0 + h, 0.0, 18.0 + s * h], [-1.0, 0.0, -s], k, (h + 5.0) * (1.0 + s * s).sqrt());
        run(&format!("lean cone {k} by {s} from {h}, alone"), &[cone.clone()], lo, hi, &[3.4], ([2.0, -3.0, 12.0], [4.0, 3.0, 24.0]));
        run(&format!("lean cone {k} by {s} from {h}, with"), &[thin.clone(), splines.clone(), cone], lo, hi, &[3.4], near);
    }
}
