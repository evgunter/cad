//! Second reading's own draws: returns into the band, curves that hardly leave it.
use super::*;
/// Members near the same curve or crossing back: the first leaves the band by a little and dips.
pub fn run() {
    for (ei, eps) in [1e-6, 1e-9, 1.37e-12].into_iter().enumerate() {
        for ratio in [10.0, 2.0] {
        let e = ratio * eps;
        let band = Band::new(eps, e).unwrap();
        for fam in 0..5u64 {
            let mut g = G(seed() + 7919 * fam + 131 * ei as u64 + ratio as u64);
            for i in 0..count() {
                let ((x, y), (s, t), within) = match fam {
                    // the same shape but for a few e on each axis: rises of about e with dips between
                    0 => {
                        let a = g.lg(20.0 * e, 1e5 * e); let b = a * g.lg(0.05, 1.0);
                        let d = |g: &mut G| g.r(-2.5, 2.5) * e;
                        let y = ((a + d(&mut g)).max(e), (b + d(&mut g)).max(e));
                        let s = g.r(0.0, TAU);
                        (((a, b), y), (s, s + g.r(-1.0, 1.0) * g.lg(1e-7, 0.3)), true)
                    }
                    // a needle some e wide inside or beside a larger conic
                    1 => {
                        let b = g.r(0.3, 3.0) * e; let a = b * g.lg(2.0, 1e6);
                        let c = g.lg(10.0 * e, 1e7 * e);
                        (((a, b), (c, (c * g.lg(1e-3, 1.0)).max(e))), (g.r(0.0, TAU), g.r(0.0, TAU)), g.n(2) == 0)
                    }
                    // a small one that hardly leaves the band
                    2 => {
                        let a = g.r(0.45, 1.6) * e; let b = a * g.r(0.3, 1.0);
                        let c = g.lg(1.0 * e, 1e6 * e);
                        (((a, b), (c, c * g.lg(1e-2, 1.0))), (g.r(0.0, TAU), g.r(0.0, TAU)), g.n(2) == 0)
                    }
                    // the ends of two long ones, tips together, along each other
                    3 => {
                        let b = g.r(0.3, 30.0) * e; let a = b * g.lg(10.0, 1e5);
                        let d = b * g.r(0.8, 1.25); let c = a * g.lg(0.3, 3.0);
                        let s = g.r(-1.0, 1.0) * g.lg(1e-4, 1.5) + 0.25 * TAU;
                        (((a, b), (c, d)), (s, s + g.r(-1.0, 1.0) * g.lg(1e-6, 0.5)), g.n(2) == 0)
                    }
                    // two of one length across each other's shoulders
                    _ => {
                        let a = g.lg(30.0 * e, 1e7 * e); let b = a * g.lg(1e-3, 0.9);
                        let (c, d) = (a * g.r(0.7, 1.5), b * g.r(0.7, 1.5));
                        (((a, b), (c, d)), (g.r(0.0, TAU), g.r(0.0, TAU)), true)
                    }
                };
                if y.1 < 0.2 * eps || x.1 < 0.2 * eps || x.0 > 1e3 || y.0 > 1e3 { continue; }
                let depth = if g.n(2) == 0 { 0.0 } else { g.r(-0.95, 0.95) } * eps;
                let mut o = [put(x, g.n(2) == 0, s, [0.0, 0.0], [0.0, 1.0]), put(y, g.n(2) == 0, t, [0.0, depth], [0.0, if within { 1.0 } else { -1.0 }])];
                if std::env::var("B5_ONLY").is_ok_and(|s| !s.split(',').any(|s| s == format!("{ei}.{ratio}.{fam}.{i}"))) { continue; }
                if g.n(2) == 0 { o.swap(0, 1); }
                let curves = o.map(|o| o.curve(&plain3()));
                let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
                for swap in [false, true] {
                    let out = go(&curves, geom_core::lift::Stated(|x: f64| x), &|t| t, band, runs, swap);
                    println!("REST {ei}.{ratio}.{fam}.{i} {} {}", swap as u8, out.rest);
                    if out.rest.contains("Undecided") {
                        println!("UND x{ratio}:{fam}#{i} {:e} {} 0 {} {}", e / 10.0, swap as u8, dump(&curves[0]), dump(&curves[1]));
                    }
                    for ((arcs, others), side) in out.touches.iter().zip(&out.outside) { for k in 0..2 {
                        say(&format!("x{ratio}:{fam}#{i}~{}", if side[k] { "O" } else { "I" }), e / 10.0, swap, k, &curves[k], &curves[1 - k], arcs[k], &others[k]);
                    } }
                }
            }
        } }
    }
}
/// Boxes of two circles, and of the pairs that hardly leave the band.
pub fn boxes2() {
    let eps = 1e-9;
    for ratio in [10.0, 3.0, 1.5] {
        let e = ratio * eps;
        let band = Band::new(eps, e).unwrap();
        for fam in 0..3u64 {
            let mut g = G(seed() + 31 * fam + ratio as u64);
            for i in 0..count() {
                let inside = g.n(2) == 0;
                let (r, q) = match g.n(3) { 0 => (g.r(0.45, 2.2) * e, g.lg(0.45 * e, 1e6 * e)), 1 => { let r = g.lg(e, 1e6 * e); (r, r + g.r(-2.4, 2.4) * e) } _ => (g.lg(e, 1e8 * e), g.lg(e, 1e8 * e)) };
                if q < 0.3 * e { continue; }
                let sq = |g: &mut G| match fam { 0 => 1.0, 1 => g.r(0.3, 1.0), _ => if g.n(2) == 0 { 1.0 } else { g.r(0.9, 1.0) } };
                let (x, y) = ((r, r * sq(&mut g)), (q, q * sq(&mut g)));
                let depth = g.r(-0.4, 0.4) * eps;
                let o = [put(x, g.n(2) == 0, g.r(0.0, TAU), [0.0, 0.0], [0.0, 1.0]), put(y, g.n(2) == 0, g.r(0.0, TAU), [0.0, depth], [0.0, if inside { 1.0 } else { -1.0 }])];
                let wide = g.lg(0.001, 0.45) * eps;
                let curves = o.map(|o| o.curve(&plain3()));
                let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
                let which: Vec<f64> = o.iter().flat_map(|o| [o.c[0], o.c[1], o.ab.0, o.ab.1]).collect();
                let lift = geom_core::lift::Stated(|x: f64| if which.contains(&x) && x != 0.0 { Interval::from_bounds(x - wide, x + wide) } else { Interval::from_f64(x) });
                for swap in [false, true] {
                let out = go(&curves, &lift, &|t: Interval| t.middle().unwrap(), band, runs, swap);
                let head: String = if out.refused { "Refused".into() } else { ["Touch", "Undecided", "Crossing", "Along"].iter().filter(|k| out.rest.contains(*k)).map(|k| *k).collect::<Vec<_>>().join("+") };
                println!("KIND {ratio} {fam} {i} {} {head}", swap as u8);
                let plain = go(&curves, geom_core::lift::Stated(|x: f64| x), &|t| t, band, runs, swap);
                let head = if plain.refused { "Refused".into() } else { ["Touch", "Undecided", "Crossing", "Along"].iter().filter(|k| plain.rest.contains(*k)).map(|k| *k).collect::<Vec<_>>().join("+") };
                println!("KINDF {ratio} {fam} {i} {} {head} {:.3} {:.3} {:.3} {:.3} {inside}", swap as u8, x.0 / e, x.1 / e, y.0 / e, y.1 / e);
                for ((arcs, others), side) in plain.touches.iter().zip(&plain.outside) { for k in 0..2 {
                    say(&format!("x{ratio}:c{fam}#{i}~{}", if side[k] { "O" } else { "I" }), e / 10.0, swap, k, &curves[k], &curves[1 - k], arcs[k], &others[k]);
                } }
                for ((arcs, others), side) in out.touches.iter().zip(&out.outside) { for m in 0..6 {
                    let member = o.map(|o| {
                        let mut j = |x: f64, g: &mut G| if x == 0.0 { x } else { x + wide * [-1.0, 1.0, 0.0][g.n(3) as usize] };
                        let c = [j(o.c[0], &mut g), j(o.c[1], &mut g)];
                        let a = j(o.ab.0, &mut g);
                        let b = if o.ab.0 == o.ab.1 { a } else { j(o.ab.1, &mut g) };
                        O { c, ab: (a, b), ..o }.curve(&plain3())
                    });
                    for k in 0..2 { say(&format!("box{ratio}:c{fam}#{i}.{m}~{}w{:.3}", if side[k] { "O" } else { "I" }, wide / eps), e / 10.0, swap, k, &member[k], &member[1 - k], arcs[k], &others[k]); }
                } }
                }
            }
        }
    }
}
/// A needle that lies as a chord of a large conic, its two tips by it, the conic one to two and a
/// half escalations off between them: a return into the band that is narrow beside the way to it.
pub fn chords() {
    for eps in [1e-6, 1e-9, 1.37e-12] {
    for ratio in [10.0, 3.0] {
        let e = ratio * eps;
        let band = Band::new(eps, e).unwrap();
        let mut g = G(seed() + ratio as u64);
        for i in 0..count() {
            let big = g.lg(1e2 * e, 1e7 * e);
            let w0 = g.lg(3.0, 40.0) * e; let rise = w0 + g.r(1.3, 2.02) * e;
            let round = g.n(2) == 0;
            // the large one's place at the origin, inside it up
            let (ab, s) = if round { ((big, big), 0.0) } else { ((big, big * g.r(0.3, 0.95)), g.r(0.0, TAU)) };
            let k = bend(ab, s);
            let h = (2.0 * rise / k).sqrt();
            let w = w0.min(0.5 * h);
            let own = put(ab, g.n(2) == 0, s, [0.0, 0.0], [0.0, -1.0]);
            let c = own.curve(&plain3());
            // its places h either side, by its own angle
            let t0 = angle_of(&c, Point3::new(0.0, 0.0, 0.0));
            let speed = (c.eval(t0 + 1e-6) - c.eval(t0 - 1e-6)).norm() / 2e-6;
            let (p, q) = (c.eval(t0 - h / speed), c.eval(t0 + h / speed));
            let d = q - p; let l = d.norm(); let d = d / l;
            let up = Vec3::new(-d.y, d.x, 0.0); let up = if up.y < 0.0 { -up } else { up };
            // how far each tip stands inside
            let (i1, i2) = (g.r(-0.9, 0.9) * eps, if g.n(9) == 0 { g.r(1.0, ratio) } else { g.r(-0.9, 0.9) } * eps);
            let slope = 0.5 * l * k; // the tip leaves along the chord as well
            let (p, q) = (p + up * i1 + d * 0.0 * slope, q + up * i2);
            let m = p + (q - p) * 0.5;
            let u = (q - p).normalize();
            let needle = O { c: [m.x, m.y], u: [u.x, u.y], ab: ((q - p).norm() * 0.5, w), left: g.n(2) == 0 };
            let curves = [own.curve(&plain3()), needle.curve(&plain3())];
            let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
            for swap in [false, true] {
                let out = go(&curves, geom_core::lift::Stated(|x: f64| x), &|t| t, band, runs, swap);
                println!("REST {eps:e}.{ratio}.{i} {} {}", swap as u8, out.rest);
                for ((arcs, others), side) in out.touches.iter().zip(&out.outside) { for k in 0..2 {
                    say(&format!("x{ratio}:ch#{i}~{}", if side[k] { "O" } else { "I" }), e / 10.0, swap, k, &curves[k], &curves[1 - k], arcs[k], &others[k]);
                } }
            }
        }
    } }
}

/// The pose of the changed row, met as `about` meets it.
pub fn atrest() {
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let al = |t: f64| Vec3::new(t.cos(), t.sin(), 0.0);
    let p = |x: f64, y: f64| Point3::new(x * eps, y * eps, 0.0);
    let sz = |x: f64| geom_core::Size::fixture(x * eps);
    let c = Curve3::circle(p(0.0, 9758.568542621657), z, sz(9758.568542621657), al(-2.9454089059933226));
    let e = Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(p(-3656.404008937317, 787.2315313476677), z, al(-0.20959609644054258)), sz(3760.193275664195), sz(83.14154649749722)));
    let (x, y) = (1.3752071049214245, -0.0879145094763721);
    let m = meet(&Span::new(&c, (x - 3.0, x + 3.0)), &Span::new(&e, (y - 3.0, y + 3.0)), band).unwrap();
    for q in &m.points { if let MeetingKind::Touch { parting } = q.kind { println!("touch at {:?} {:?} ends {:?}; the point {x} {y}; inside first by {} second by {}", q.on_a, q.on_b, parting.ends, parting.inside_first_by(x, c.period()), parting.swapped().inside_first_by(y, e.period())); } else { println!("{:?}", q.kind); } }
}
fn dist((a, b): (f64, f64), x: f64, y: f64) -> f64 {
    let (x, y, a, b) = if a >= b { (x.abs(), y.abs(), a, b) } else { (y.abs(), x.abs(), b, a) };
    let r = (a / b).powi(2); let (z0, z1) = (x / a, y / b);
    if z1 == 0.0 { let q = a * x / (a * a - b * b); return if a > b && q < 1.0 { (a * q - x).hypot(b * (1.0 - q * q).sqrt()) } else { (x - a).abs() }; }
    let (mut lo, mut hi) = (z1 - 1.0, (r * z0).hypot(z1) - 1.0);
    for _ in 0..200 { let s = 0.5 * (lo + hi); if (r * z0 / (s + r)).powi(2) + (z1 / (s + 1.0)).powi(2) > 1.0 { lo = s } else { hi = s } }
    let s = 0.5 * (lo + hi); (x * s / (s + r)).hypot(y * s / (s + 1.0))
}
/// A line beside a conic, over boxes: the least distance of any end at any corner, in e.
pub fn lines() {
    let eps = 1e-9;
    for ratio in [10.0, 3.0, 1.5] {
        let e = ratio * eps; let band = Band::new(eps, e).unwrap();
        let mut g = G(seed());
        let (mut worst, mut far, mut n, mut kinds) = ([9.0_f64; 2], [0.0_f64; 2], 0, std::collections::BTreeMap::<String, usize>::new());
        for _ in 0..count() * 4 {
            let a = if g.n(2) == 0 { g.r(0.4, 2.5) * e } else { g.lg(e, 1e8 * e) };
            let b = (a * if g.n(3) == 0 { 1.0 } else { g.lg(1e-3, 1.0) }).max(0.3 * e).min(a);
            let s = g.r(0.0, TAU);
            let o = put((a, b), g.n(2) == 0, s, [0.0, g.r(-0.5, 0.5) * eps], [0.0, if g.n(2) == 0 { 1.0 } else { -1.0 }]);
            let wide = if std::env::var("B5_FLAT").is_ok() { 0.0 } else { g.lg(1e-3, 0.45) * eps };
            let c = o.curve(&plain3());
            let which = [o.c[0], o.c[1], o.ab.0, o.ab.1];
            let lift = geom_core::lift::Stated(|x: f64| if which.contains(&x) && x != 0.0 { Interval::from_bounds(x - wide, x + wide) } else { Interval::from_f64(x) });
            let l = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
            let at = angle_of(&c, Point3::new(0.0, 0.0, 0.0));
            let (li, ci) = (l.fixture_at(&lift), c.fixture_at(&lift));
            let f = Interval::from_f64;
            let met = meet(&Span::new(&li, (f(-3.0 * a), f(3.0 * a))), &Span::new(&ci, (f(at - 3.1), f(at + 3.1))), band);
            let Ok(met) = met else { *kinds.entry("refused".into()).or_default() += 1; continue };
            for q in &met.points {
                *kinds.entry(format!("{:?}", q.kind).chars().take(5).collect()).or_default() += 1;
                let MeetingKind::Touch { parting } = q.kind else { continue }; n += 1;
                for (x, t) in parting.ends { for _ in 0..8 {
                    let mut j = || wide * [-1.0, 0.0, 1.0][g.n(3) as usize];
                    let (cx, cy, da) = (o.c[0] + j(), o.c[1] + j(), j());
                    let (aa, bb) = (o.ab.0 + da, if a == b { o.ab.1 + da } else { o.ab.1 + j() });
                    let (x, t) = (x.middle().unwrap(), t.middle().unwrap());
                    let (dx, dy) = (x - cx, -cy);
                    let on_line = dist((aa, bb), dx * o.u[0] + dy * o.u[1], dy * o.u[0] - dx * o.u[1]);
                    let turn = if o.left { 1.0 } else { -1.0 };
                    let on_c = (cy + o.u[1] * aa * t.cos() + turn * o.u[0] * bb * t.sin()).abs();
                    if on_line > 2.2 * e && far[0] < on_line / e { println!("line far: {:.3} of e, {:.4} x {:.4} e at {s:.5}, end {:.4} e along", on_line / e, a / e, b / e, x / e); }
                    for (i, d) in [on_line / e, on_c / e].into_iter().enumerate() { worst[i] = worst[i].min(d); far[i] = far[i].max(d); }
                } }
            }
        }
        println!("LINE ratio {ratio}: touches {n}, ends least off (line, conic) {worst:?} farthest {far:?} of e; {kinds:?}");
    }
}
/// Two circles of about the escalation, one inside the other.
pub fn tiny() {
    let eps = 1e-9;
    for ratio in [10.0, 3.0] { let e = ratio * eps; let band = Band::new(eps, e).unwrap();
        for i in 1..60 { for j in 1..40 {
            let (rb, ra) = (0.05 * i as f64 * e, 0.05 * i as f64 * e * j as f64 / 40.0);
            let o = [put((ra, ra), true, 0.3, [0.0, 0.0], [0.0, 1.0]), put((rb, rb), j % 2 == 0, 0.3, [0.0, 0.0], [0.0, 1.0])];
            let curves = o.map(|o| o.curve(&plain3())); let mut g = G(9);
            let runs = runs_about(&mut g, &curves, Point3::new(0.0, 0.0, 0.0));
            for swap in [false, true] {
                let out = go(&curves, geom_core::lift::Stated(|x: f64| x), &|t| t, band, runs, swap);
                println!("REST {ratio}.{i}.{j} {} {}", swap as u8, out.rest);
                for ((arcs, others), side) in out.touches.iter().zip(&out.outside) { for k in 0..2 {
                    say(&format!("x{ratio}:t#{i}.{j}~{}", if side[k] { "O" } else { "I" }), e / 10.0, swap, k, &curves[k], &curves[1 - k], arcs[k], &others[k]);
                } } } } } }
}
