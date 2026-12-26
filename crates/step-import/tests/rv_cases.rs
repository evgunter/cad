use super::*;
/// The zoo: name, body, half-angle(s) for tilts, reference radius.
pub fn zoo() -> Vec<(String, Result<(Body<f64>, S), String>, f64)> {
    let f = |r0: f64, r1: f64| rev(&[(r0, 0.0), (r1, 1.0)]);
    let a = 0.5f64.atan();
    let w = || f(0.5, 1.0);
    let mut z: Vec<(String, Result<(Body<f64>, S), String>, f64)> = vec![
        ("wide".into(), Ok(w()), a), ("narrow".into(), Ok(f(1.0, 0.5)), a),
        ("whole".into(), Ok(rev(&[(1.0, 0.0), (0.0, 1.0)])), 1f64.atan()),
        ("needle".into(), Ok(rev(&[(0.05, 0.0), (0.0, 1.0)])), 0.05f64.atan()),
        ("needle-frustum".into(), Ok(f(0.02, 0.04)), 0.02f64.atan()),
        ("flat".into(), Ok(rev(&[(1.0, 0.0), (0.0, 0.05)])), 20f64.atan()),
        ("flat-frustum".into(), Ok(rev(&[(1.0, 0.0), (0.4, 0.03)])), 20f64.atan()),
        ("hourglass".into(), Ok(rev(&[(1.0, 0.0), (0.2, 0.8), (0.2, 1.2), (1.0, 2.0)])), 1f64.atan()),
        ("waist".into(), Ok(rev(&[(1.0, 0.0), (0.2, 0.8), (1.0, 1.6)])), 1f64.atan()),
        ("spindle".into(), Ok(rev(&[(0.0, 0.0), (0.8, 0.8), (0.0, 1.6)])), 1f64.atan()),
        ("wedge100".into(), Ok(rev_by(&[(0.5, 0.0), (1.0, 1.0)], Some(1.8))), a),
        ("wedge60-apex".into(), Ok(rev_by(&[(1.0, 0.0), (0.0, 1.0)], Some(1.0))), 1f64.atan()),
    ];
    z.push(("wide-zhole".into(), op('-', w(), cylz(0.2, 0.5, 0.12, (-3.0, 3.0))), a));
    z.push(("wide-zhole-on-arc".into(), op('-', w(), cylz(0.45, 0.6, 0.1, (-3.0, 3.0))), a));
    z.push(("wide-2zholes".into(), op('-', w(), cylz(0.45, 0.3, 0.08, (0.0, 3.0))).and_then(|b| op('-', b, cylz(0.45, 0.7, 0.08, (0.0, 3.0)))), a));
    z.push(("wide-ybore".into(), op('-', w(), rev(&[(0.25, -1.0), (0.25, 2.0)])), a));
    z.push(("wide-conebore".into(), op('-', w(), rev(&[(0.35, -0.5), (0.05, 1.5)])), a));
    let pocket = |y0: f64, y1: f64, out: f64| bx([(-3.0, 3.0), (y0, y1), (out, 3.0)]);
    z.push(("wide-slot".into(), op('-', w(), pocket(0.4, 0.5, 0.1)), a));
    z.push(("wide-2slots".into(), op('-', w(), pocket(0.25, 0.35, 0.1)).and_then(|b| op('-', b, pocket(0.6, 0.7, 0.15))), a));
    z.push(("wide-3slots".into(), op('-', w(), pocket(0.2, 0.3, 0.1)).and_then(|b| op('-', b, pocket(0.45, 0.55, 0.15))).and_then(|b| op('-', b, pocket(0.7, 0.8, 0.2))), a));
    z.push(("wide-3slots-both".into(), op('-', w(), pocket(0.2, 0.3, 0.1)).and_then(|b| op('-', b, pocket(0.45, 0.55, 0.15))).and_then(|b| op('-', b, bx([(-3.0, 3.0), (0.6, 0.7), (-3.0, -0.2)]))), a));
    z.push(("wide-tiltslot".into(), op('-', w(), { let m = Affine3::rotation_about_axis(Point3::new(0.4, 0.5, 0.0), Vec3::unit_z(), 0.4); let (b, _) = pocket(0.4, 0.55, 0.2);
        let (c, s) = (0.4f64.cos(), 0.4f64.sin()); // local y = -s (x-.4) + c (y-.5) + .5
        let k = |y: f64| y - 0.5 + (-s * 0.4 + c * 0.5);
        (mv(&b, &m), S::Half([0., 0., -1.], -0.2).and(S::Half([-s, c, 0.], k(0.55))).and(S::Half([s, -c, 0.], -k(0.4)))) }), a));
    z.push(("wide-bar".into(), op('+', w(), bx([(0.2, 0.5), (0.4, 0.6), (-1.5, 1.5)])), a));
    z.push(("wide-xbar".into(), op('+', w(), bx([(-1.5, 1.5), (0.4, 0.6), (-0.2, 0.2)])), a));
    z.push(("wide-zpeg".into(), op('+', w(), cylz(0.4, 0.5, 0.1, (-1.5, 1.5))), a));
    z.push(("wide-ball".into(), op('+', w(), ball([0.4, 0.5, 0.6], 0.2)), a));
    z.push(("wide-dimple".into(), op('-', w(), ball([0.4, 0.5, 0.65], 0.2)), a));
    z.push(("cone+cone".into(), op('+', rev(&[(1.0, 0.0), (0.0, 1.0)]), rev(&[(0.2, -0.5), (0.7, 1.5)])), 1f64.atan()));
    z.push(("cone+box".into(), op('+', rev(&[(1.0, 0.0), (0.0, 1.0)]), bx([(0.1, 1.2), (-0.2, 0.3), (0.1, 1.2)])), 1f64.atan()));
    z.push(("cone-in-box".into(), op('*', rev(&[(1.0, 0.0), (0.0, 1.0)]), bx([(-0.4, 2.0), (-0.1, 2.0), (-0.3, 0.5)])), 1f64.atan()));
    z
}
fn env(k: &str, d: usize) -> usize { std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d) }
fn only() -> String { std::env::var("RV_ONLY").unwrap_or_default() }

/// Claims 1, 8: each zoo body at steep and parallel planes.
#[test]
fn zoo_open() {
    let (si, so, mvd) = (env("RV_IN", 0) == 1, env("RV_OUT", 0) == 1, env("RV_MOVE", 0) == 1);
    let o = Opt { step_in: si, step_out: so, pose: mvd.then(askew), pts: env("RV_PTS", 30) };
    for (name, b, a) in zoo() {
        if !name.contains(&only()) { continue; }
        let b = match b { Ok(b) => b, Err(e) => { say(&name, &format!("BUILD {e}")); continue; } };
        let e = [("body")].map(|w| sound(w, &fin(b.0.clone()), &b.1, &Affine3::identity(), &[], None));
        if !e[0].is_empty() { say(&name, &format!("ORACLE {:?}", e)); }
        let (sa, ca) = (a.sin(), a.cos());
        let rr = match name.as_str() { n if n.starts_with("needle-f") => 0.025, n if n.starts_with("needle") => 0.03, _ => 0.45 };
        let y = if name.starts_with("flat") { 0.012 } else if name.starts_with("hour") { 0.4 } else { 0.5 };
        // normals (tilt from axis-parallel): beta = angle of plane to the axis, open where beta <= a
        let mut planes = vec![];
        for (k, x) in [0.1, 0.45, 0.9, 1.35].into_iter().enumerate() { planes.push((format!("par{k}"), [1.0, 0.0, 0.0], [x * rr, y, 0.0])); }
        planes.push(("parz".into(), [0.0, 0.0, 1.0], [0.0, y, 0.7 * rr]));
        planes.push(("parxz".into(), [0.6, 0.0, 0.8], [0.0, y, 0.6 * rr]));
        for s in [1.0, -1.0] { for t in [0.0, 0.6 * rr] {
            planes.push((format!("parab{s}@{t:.2}"), [ca, s * sa, 0.0], [t, y, 0.0]));
            planes.push((format!("parabxz{s}@{t:.2}"), [0.6 * ca, s * sa, 0.8 * ca], [0.0, y, t]));
            let h = a * 0.6; planes.push((format!("hyp{s}@{t:.2}"), [h.cos(), s * h.sin(), 0.0], [t, y, 0.0]));
            planes.push((format!("hypz{s}@{t:.2}"), [0.0, s * h.sin(), h.cos()], [0.0, y, t]));
        } }
        for (pn, n, at) in planes { let t = std::time::Instant::now(); let (r, _) = judge(&b, n, at, o); say(&format!("{name}/{pn} ({:.1}s)", t.elapsed().as_secs_f64()), &r); }
    }
}
/// Claim 10: a random survey over every tilt, for main against head.
#[test]
fn survey() {
    let seed = env("RV_SEED", 1) as u64; let n = env("RV_N", 8);
    for (name, b, a) in zoo() {
        if !name.contains(&only()) { continue; }
        let Ok(b) = b else { continue };
        let mut g = Rng(seed ^ name.bytes().fold(7u64, |h, c| h.wrapping_mul(131).wrapping_add(c as u64)));
        let scale = if name.starts_with("needle") { 0.03 } else { 0.8 };
        let mut ys = vec![]; b.1.ys(&mut ys); let top = if name.starts_with("flat") { 0.04 } else { 1.0 };
        for i in 0..n {
            let th = g.r(0.0, 6.283); let kind = i % 4;
            let ph = match kind { 0 => core::f64::consts::FRAC_PI_2, 1 => g.r(0.0, core::f64::consts::FRAC_PI_2 - a), 2 => 0.0, _ => g.r(0.0, 3.1416) };
            let mut at = [g.r(-0.6, 0.6) * scale, g.r(0.05, 0.95) * top, g.r(-0.6, 0.6) * scale];
            let nn = [ph.sin() * th.cos(), ph.cos(), ph.sin() * th.sin()];
            if i % 8 == 4 { at = [0.0, at[1], 0.0]; } // through the axis: rulings
            let (r, _) = judge(&b, nn, at, Opt { pts: 12, ..PLAIN });
            let open = nn[1].abs() < a.sin();
            say(&format!("{name}#{seed}.{i} k{kind} {}", if open { "open" } else { "closed" }), &r);
        }
    }
}
