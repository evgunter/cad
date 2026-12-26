//! Review probe (PR 10761): `ScrewNet::near_line` and the walk over what it
//! lists, against points put at a known distance from a line.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use geom::surfaces::screw_fit::{fit_section, turn_spans, wall};
use geom::{Curve3, Frame, NurbsSurface, Screw, Surface, SweptByScrew};
use geom_brep::curve_face::line_patch::{read_measured, read_on_measured, Measure, PatchRefusal};
use geom_core::{Band, Interval, Point3, Sign, Tol, UnitVec3, Vec3};
use std::sync::Arc;
use std::time::Instant;
use test_utils::fuzz::Rng;

fn env(k: &str, d: usize) -> usize { std::env::var(k).map_or(d, |x| x.parse().unwrap()) }
fn iv(x: f64) -> Interval { Interval::from_bounds(x, x) }
fn way(rng: &mut Rng) -> Vec3<f64> {
    let z = rng.range(-1.0, 1.0);
    let a = rng.range(0.0, core::f64::consts::TAU);
    let r = (1.0_f64 - z * z).sqrt();
    Vec3::new(r * a.cos(), r * a.sin(), z)
}
fn any(rng: &mut Rng, turns: f64, far_off: f64) -> Option<(&'static str, Surface<f64>, SweptByScrew<f64>)> {
    let axis = way(rng);
    let (out, _) = axis.orthonormal_basis();
    let frame = Frame::new(Point3::origin() + way(rng) * far_off, axis, out);
    let hand = if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let far = rng.log_uniform(5e-4, 5e-2);
    let climb = hand * far * rng.log_uniform(1e-2, 30.0);
    let screw = Screw { frame, climb };
    let line = |a: (f64, f64, f64), b: (f64, f64, f64)| {
        let (a, b) = (frame.at_local(a), frame.at_local(b));
        (Curve3::line(a, UnitVec3::squared(b - a)), (0.0, (b - a).norm()))
    };
    let size = (climb.abs() * rng.range(0.1, 0.45)).min(0.8 * far);
    let (name, (curve, span)) = match rng.below(6) {
        0 => ("flank", line((far, 0.0, 0.0), (far - size, 0.0, size * 0.6))),
        1 => ("crest", line((far, 0.0, 0.0), (far, 0.0, size))),
        2 => ("across", line((-0.3 * far, 0.2 * far, 0.0), (far, 0.2 * far, 0.0))),
        3 => ("through", line((-far, 0.0, 0.0), (0.7 * far, 0.0, 0.0))),
        k => {
            let c = Curve3::circle(frame.at_local((far, 0.0, 0.0)), if k == 4 { frame.v_ref() } else { axis },
                geom_core::Size::fixture(size.min(0.4 * far)), frame.u_ref());
            let from = rng.range(0.0, 3.0);
            ("arc", (c, (from, from + rng.range(0.5, 3.0))))
        }
    };
    let s = SweptByScrew { screw, curve, span, rise: climb.abs() * turns };
    let tol = Tol::witness();
    let section = fit_section(&s, tol).ok()?;
    let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).ok()?;
    let spec = wall(&s, &section, spans).ok()?;
    Some((name, Surface::Approx(Arc::new(geom::ApproxSurface::new(spec))), s))
}
fn breaks(c: &NurbsSurface<f64>) -> (Vec<f64>, Vec<f64>) {
    (c.knot_values_u().breakpoint_values().unwrap().to_vec(), c.knot_values_v().breakpoint_values().unwrap().to_vec())
}

/// A line put `within·(1 − hair)` from a point of a part, the point at the
/// part's corners, edges or inside, the line's stretch ending at the foot or
/// not: that part is listed.
#[test]
fn listed() {
    let t0 = Instant::now();
    let mut rng = Rng::from_seed(env("RV_SEED", 7) as u64);
    let (mut asked, mut tight, mut walls) = (0usize, 0usize, 0usize);
    let secs = env("RV_SECS", 40) as f64;
    while t0.elapsed().as_secs_f64() < secs {
        let turns = [rng.range(0.05, 1.0), rng.range(1.0, 6.0), 40.0][rng.below(3)];
        let off = [0.0, 0.05, 1.0, 100.0][rng.below(4)];
        let Some((name, surface, s)) = any(&mut rng, turns, off) else { continue };
        walls += 1;
        let c = surface.spline_chart().unwrap();
        let net = surface.approx().unwrap().screw_net().expect("reads");
        let (ku, kv) = breaks(c);
        for _ in 0..400 {
            let (i, j) = (rng.below(ku.len() - 1), [0, kv.len() - 2, rng.below(kv.len() - 1)][rng.below(3)]);
            let mut f = |a: f64, b: f64| match rng.below(4) { 0 => a, 1 => b, _ => rng.range(a, b) };
            let (u, v) = (f(ku[i], ku[i + 1]), f(kv[j], kv[j + 1]));
            let jet = c.ders(u, v);
            let p = jet.point;
            let axis = s.screw.frame.axis();
            let normal = jet.du.cross(jet.dv).normalize();
            let d = match rng.below(7) {
                0 => way(&mut rng),
                1 => axis,
                2 => axis + way(&mut rng) * rng.log_uniform(1e-9, 1e-2),
                3 => jet.dv.normalize(),
                4 => jet.du.normalize(),
                5 => axis.cross(p - s.screw.frame.origin()).normalize(),
                _ => (jet.du.normalize() * rng.range(-1.0, 1.0) + jet.dv.normalize() * rng.range(-1.0, 1.0)).normalize() + way(&mut rng) * rng.log_uniform(1e-6, 1.0),
            }.normalize();
            // Which way off the point: the wall's normal, the axis, out from
            // it, or any, taken square to the line.
            let n = match rng.below(4) { 0 => normal, 1 => axis, 2 => axis.cross(axis.cross(p - s.screw.frame.origin())), _ => way(&mut rng) } * [1.0, -1.0][rng.below(2)];
            let n = n - d * n.dot(d);
            if !(n.norm() > 1e-9) { continue; }
            let n = n.normalize();
            let within = rng.log_uniform(1e-11, 1e-3).max(off * 1e-12);
            let hair = 1e-6 + off * 1e-15 / within * 10.0;
            // The foot's place on the line, and the stretch: past it, or
            // ending on it or short of it by a share of what is asked.
            let t = rng.range(-0.05, 0.05);
            let short = [0.0, 0.0, 0.6][rng.below(3)];
            let reach = within * (1.0 - hair) * (1.0_f64 - short * short).sqrt();
            let gap = within * (1.0 - hair) * short;
            let origin = p + n * reach - d * t;
            let long = rng.log_uniform(1e-9, 0.1);
            let over = match rng.below(3) { 0 => (t + gap, t + gap + long), 1 => (t - gap - long, t - gap), _ => (t - long, t + long) };
            asked += 1;
            let near = net.near_line((origin.map(iv), d.map(iv)), over, within).expect("finite");
            tight += usize::from(near.len() * 20 < (ku.len() - 1) * (kv.len() - 1));
            assert!(near.contains(&(i, j)), "LEFT OUT ({i}, {j}) of {name} turns {turns} off {off}: at ({u}, {v}), within {within:e}, line {origin:?} {d:?} over {over:?}, {s:?}");
            assert!(near.windows(2).all(|w| w[0] < w[1]));
        }
    }
    println!("LISTED {walls} walls, {asked} asked, {tight} with under a twentieth listed");
}

/// Where the line meets the wall by Newton's method from a grid of the whole
/// chart, no part named by the section.
fn oracle(c: &NurbsSurface<f64>, o: Point3<f64>, d: Vec3<f64>) -> Vec<(f64, f64)> {
    let (ku, kv) = breaks(c);
    let mut met: Vec<(f64, f64, f64, f64)> = Vec::new();
    for i in 0..ku.len() - 1 { for j in 0..kv.len() - 1 { for k in 0..4 {
        let (mut u, mut v) = (ku[i] + (ku[i + 1] - ku[i]) * [0.25, 0.75][k / 2], kv[j] + (kv[j + 1] - kv[j]) * [0.25, 0.75][k % 2]);
        // Only a seed that the line passes at all near is run on.
        let at = c.eval(u, v);
        let r = at - o;
        let cell = (c.eval(ku[i], kv[j]) - c.eval(ku[i + 1], kv[j + 1])).norm() + (c.eval(ku[i + 1], kv[j]) - c.eval(ku[i], kv[j + 1])).norm();
        if (r - d * r.dot(d)).norm() > 1.5 * cell { continue; }
        for _ in 0..12 {
            let q = c.ders(u, v);
            let det = d.dot(q.du.cross(q.dv));
            let off = o - q.point;
            u += d.dot(off.cross(q.dv)) / det;
            v += d.dot(q.du.cross(off)) / det;
            if !(ku[0] <= u && u <= ku[ku.len() - 1] && kv[0] <= v && v <= kv[kv.len() - 1]) { u = f64::NAN; break; }
        }
        if u.is_nan() || v.is_nan() { continue; }
        let q = c.ders(u, v);
        let off = q.point - o;
        let t = off.dot(d);
        if (off - d * t).norm() > 1e-13 * (1.0 + (o - Point3::origin()).norm()) { continue; }
        if met.iter().all(|m| (m.2 - u).abs() > 1e-7 || (m.3 - v).abs() > 1e-7) { met.push((t, d.dot(q.du.cross(q.dv)), u, v)); }
    } } }
    met.into_iter().map(|m| (m.0, m.1)).collect()
}

/// The walk over the listed parts, against Newton's method over the whole
/// wall, and against the walk of the whole wall, at `f64` and enclosures.
#[test]
fn walked() {
    let t0 = Instant::now();
    let mut rng = Rng::from_seed(env("RV_SEED", 7) as u64 + 1000);
    let secs = env("RV_SECS", 40) as f64;
    let (mut lines, mut met, mut wrong, mut refused, mut lanes) = (0, 0, 0, [0usize; 3], 0);
    while t0.elapsed().as_secs_f64() < secs {
        let turns = [rng.range(0.05, 1.0), rng.range(1.0, 6.0), 40.0][rng.below(3)];
        let off = [0.0, 0.05, 1.0, 100.0][rng.below(4)];
        let Some((name, surface, s)) = any(&mut rng, turns, off) else { continue };
        let c = surface.spline_chart().unwrap();
        let ((_, _), (_, e)) = (c.knot_values_u().domain(), c.knot_values_v().domain());
        for l in 0..10 {
            let jet = c.ders(rng.range(0.0, 1.0), rng.range(0.0, e));
            let axis = s.screw.frame.axis();
            let d = match rng.below(5) {
                0 => way(&mut rng), 1 => jet.du.cross(jet.dv).normalize(),
                2 => axis + way(&mut rng) * rng.log_uniform(1e-6, 0.3),
                3 => jet.dv.normalize() + way(&mut rng) * rng.log_uniform(1e-4, 0.3),
                _ => jet.du.normalize() + way(&mut rng) * rng.log_uniform(1e-4, 0.3),
            };
            let line = geom::Line { origin: jet.point + way(&mut rng) * rng.log_uniform(1e-10, 1e-3), dir: UnitVec3::squared(d) };
            let eps = [1e-6, 1e-9, 1e-12][rng.below(if off > 1.0 { 2 } else { 3 })];
            let band = Band::linear_at(Tol::witness(), eps).unwrap();
            let span = (-rng.log_uniform(1e-3, 0.5), rng.log_uniform(1e-3, 0.5));
            let own = read_on_measured(&line, span, &surface, band, &mut Measure::default());
            let (found, unread) = match &own {
                Ok(f) => (f.clone(), vec![]),
                Err(PatchRefusal::Stretches { found, unread }) => (found.clone(), unread.clone()),
                Err(PatchRefusal::Whole(_)) => { refused[2] += 1; continue }
            };
            refused[usize::from(!unread.is_empty())] += 1;
            lines += 1;
            let gap = 3.0 * band.escalate();
            for (t, side) in oracle(c, line.origin, line.dir.get()) {
                if !(span.0 + gap < t && t < span.1 - gap) { continue; }
                met += 1;
                let held = found.iter().any(|x| { let (p, q) = x.advance.ends(); p - gap <= t && t <= q + gap && (side > 0.0) == (x.incidence == Sign::Positive) })
                    || unread.iter().any(|w| w.window.0 - gap <= t && t <= w.window.1 + gap);
                if !held { wrong += 1; let every = read_measured(&line, span, c, band, &mut Measure::default()); let tight = oracle(c, line.origin, line.dir.get()); println!("READ {found:?} UNREAD {:?}\nWHOLE WALK {every:?}\nORACLE {tight:?}", unread.iter().map(|w| w.window).collect::<Vec<_>>()); println!("DROPPED {name} turns {turns} off {off} eps {eps:e} t {t:e} side {side:e}: {line:?} over {span:?}, {s:?}"); }
            }
            if turns < 6.0 && l < 2 {
                let lifted = surface.fixture_at(geom_core::lift::Embed);
                let li = geom::Line { origin: line.origin.map(iv), dir: UnitVec3::squared(line.dir.get().map(iv)) };
                let got = read_on_measured(&li, (iv(span.0), iv(span.1)), &lifted, band, &mut Measure::default());
                if let Ok(g) = &got {
                    lanes += 1;
                    if unread.is_empty() && g.len() != found.len() { println!("LANES PART {name} eps {eps:e}: {} at f64, {} enclosed, {line:?}", found.len(), g.len()); wrong += 1; }
                }
            }
        }
    }
    println!("WALKED {lines} lines, {met} meetings, {wrong} wrong, clean/part/whole {refused:?}, {lanes} enclosed answers");
    assert_eq!(wrong, 0);
}

/// What one line costs by turns, listing and walking, for four ways that a
/// line lies to a long M6 flank.
#[test]
fn cost() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::new(1.0, 0.0, 0.0));
    let (a, b) = (Point3::new(3e-3, 0.0, 1.25e-4), Point3::new(2.458_734_123e-3, 0.0, 4.375e-4));
    for turns in [5.0, 10.0, 20.0, 40.0, 80.0, 160.0] {
        let s = SweptByScrew { screw: Screw { frame, climb: 1e-3 }, curve: Curve3::line(a, UnitVec3::squared(b - a)), span: (0.0, (b - a).norm()), rise: 1e-3 * turns };
        let tol = Tol::witness();
        let sec = fit_section(&s, tol).unwrap();
        let n = turn_spans(&s.screw, s.rise, sec.reach(), tol).unwrap();
        let surface = Surface::Approx(Arc::new(geom::ApproxSurface::new(wall(&s, &sec, n).unwrap())));
        let c = surface.spline_chart().unwrap();
        let from = Instant::now();
        let net = surface.approx().unwrap().screw_net().unwrap();
        let read = from.elapsed().as_secs_f64();
        for (what, o, d) in [
            ("10 degrees off, out of the end", Point3::new(0.0, 0.0, -1e-3), Vec3::new(0.1736, 0.0, 0.985)),
            ("beside the axis, in the thread", Point3::new(2.7e-3, 0.0, -1e-3), Vec3::new(1e-6, 0.0, 1.0)),
            ("skimming the crest", Point3::new(3e-3, 0.0, -1e-3), Vec3::new(0.0, 0.0, 1.0)),
            ("across", Point3::new(-0.01, 1e-3, 5e-4 * turns), Vec3::new(1.0, 0.0, 0.01)),
        ] {
            let line = geom::Line { origin: o, dir: UnitVec3::squared(d) };
            for eps in [1e-6, 1e-9] {
                let band = Band::linear_at(tol, eps).unwrap();
                let from = Instant::now();
                let near = net.near_line((o.map(iv), line.dir.get().map(iv)), (0.0, 1.0), band.escalate()).unwrap().len();
                let listing = from.elapsed().as_secs_f64();
                let (mut m, mut w) = (Measure::default(), Measure::default());
                let from = Instant::now();
                let got = read_on_measured(&line, (0.0, 1.0), &surface, band, &mut m);
                let on = from.elapsed().as_secs_f64();
                let from = Instant::now();
                let _ = read_measured(&line, (0.0, 1.0), c, band, &mut w);
                let whole = from.elapsed().as_secs_f64();
                let say = match &got { Ok(f) => format!("{} found", f.len()), Err(PatchRefusal::Stretches { found, unread }) => format!("{} found, {} unread", found.len(), unread.len()), Err(_) => "whole refusal".into() };
                println!("COST {turns:>4} turns {eps:e} {what}: {near} parts, listed {:.2} ms, read {:.2} ms, {} visits; whole wall {:.1} ms, {} visits; {say}; net read {:.1} ms", 1e3 * listing, 1e3 * on, m.visits, 1e3 * whole, w.visits, 1e3 * read);
            }
        }
    }
}
