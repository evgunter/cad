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
enum Tool { Rod(V, V, f64, f64), Loft(V, V, f64, f64), Box(V, V), Ball(V, f64) }
impl Tool {
    fn off(&self, q: V) -> f64 {
        let cyl = |from: V, w: V, r: f64, h: f64| { let w = unit(w); let p = sub(q, from); let t = dot(p, w); let o = add(p, w, -t); (dot(o, o).sqrt() - r).max(-t).max(t - h) };
        match *self {
            Tool::Rod(f, w, r, h) => cyl(f, w, r, h),
            Tool::Loft(f, w, h, _) => cyl(f, w, 1.0, h),
            Tool::Box(l, h) => (0..3).map(|i| (l[i] - q[i]).max(q[i] - h[i])).fold(f64::MIN, f64::max),
            Tool::Ball(c, r) => { let p = sub(q, c); dot(p, p).sqrt() - r }
        }
    }
    fn body(&self) -> Body<f64> {
        match *self {
            Tool::Rod(f, w, r, h) => rod(f, w, r, h),
            Tool::Loft(f, w, h, p) => loft(f, w, h, p),
            Tool::Box(l, h) => boxed(l, h),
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
