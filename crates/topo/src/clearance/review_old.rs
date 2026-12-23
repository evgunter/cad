//! Review probe: the head as `9f57c4e773f` read it, ported.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
use super::*;
use crate::cell_region::{Near, NearPiece, lift_boundary, near_region_lifted, station_region};
use crate::{Body, FaceKey};

pub(crate) fn old_head_on<
    T: geom_core::Certifies + geom_core::CertifiedBounds + geom_brep::ScalarLanes,
>(
    body: &Body<T>,
    face: FaceKey,
    carrier: &geom::Curve3<Interval>,
    span: (f64, f64),
    band: Band,
) -> Option<f64> {
    let w = super::super::window_of(body, face, Which::First, None).ok()?;
    let fr = w.face_read(false);
    let keyed = Keyed::of(&w.boundary);
    let level = head_level(band);
    let stored = body.face(face)?.surface().ok()?;
    let lifted = lift_boundary(body, face, band);
    let surface_reads = |s: &Stretch<'_>| -> bool {
        if farthest_from_carrier(fr.surface, s).is_none_or(|d| d > level) {
            return false;
        }
        let feet = match (is_plane(fr.surface), s.straight_ends(), s.over) {
            (true, Some(ends), _) => plane_feet(&fr, *ends),
            (_, _, Some((c, (t0, t1)))) => Some((
                NearPiece::Span(Box::new((
                    c.clone(),
                    (Interval::from_f64(t0), Interval::from_f64(t1)),
                ))),
                s.mid,
            )),
            _ => Some((NearPiece::Point(s.mid), s.mid)),
        };
        let Some((piece, mid)) = feet else { return false };
        let (Some(uv), Some(within)) = (
            foot_station(fr.surface, mid, band),
            piece_farthest_from_carrier(fr.surface, &piece),
        ) else {
            return false;
        };
        near_region_lifted(
            body,
            face,
            (stored, fr.surface, &lifted),
            &Near { piece, within },
            uv,
            band,
        ) == CellRegion::Inside
    };
    let station_near = |p: &Point3<Interval>| {
        let (u, v) = foot_station(fr.surface, *p, band)
            .unwrap_or_else(|| nearest_in(fr.surface, fr.root, p));
        let inside =
            (fr.root.u.0..=fr.root.u.1).contains(&u) && (fr.root.v.0..=fr.root.v.1).contains(&v);
        (inside && station_region(body, face, (u, v), band) == Some(FaceContainment::In))
            .then(|| fr.surface.point_jet(u, v).point)
    };
    let within = |d: f64| d <= level;
    let reads = |t: (f64, f64)| -> bool {
        let Some(s) = Stretch::of(carrier, t) else { return false };
        if keyed.vertices.values().any(|v| within(farthest_from_vertex(v, &s))) {
            return true;
        }
        let arcs = || keyed.edges.values().filter_map(|p| p.arc.as_ref());
        if arcs().any(|(e, sp)| farthest_from_edge(e, *sp, &s, level).is_some_and(within))
            || surface_reads(&s)
        {
            return true;
        }
        let mid = Stretch::point(s.mid);
        let reach = hi(separation(&s.enc, &s.mid));
        let near = keyed
            .vertices
            .values()
            .map(|v| farthest_from_vertex(v, &mid))
            .chain(arcs().filter_map(|(e, sp)| farthest_from_edge(e, *sp, &mid, level)))
            .chain(station_near(&s.mid).map(|x| hi(separation(&s.mid, &x))))
            .fold(f64::INFINITY, f64::min);
        hi(Interval::from_f64(near) + Interval::from_f64(reach)) <= level
    };
    let (mut stack, mut reached, mut cuts) = (vec![span], span.0, 0);
    while let Some((a, b)) = stack.pop() {
        if reads((a, b)) {
            reached = b;
            continue;
        }
        let m = geom::mid_param(a, b);
        if !(a < m && m < b) || cuts >= RUN_CUTS {
            return Some(reached);
        }
        cuts += 1;
        stack.push((m, b));
        stack.push((a, m));
    }
    Some(span.1)
}

mod spline {
    use super::*;
    use crate::spline_region::rows::{rect, sheet, square_tube, twisted};
    use crate::test_support_fixtures::exact_segment;
    use geom_core::{Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }
    type P = geom_core::Point3<f64>;

    fn seg(a: P, b: P, p: P) -> f64 {
        let d = b - a;
        (p - (a + d * ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0))).norm()
    }

    /// Distance to `z = c·x·y` over the rectangle `[a, b]²`.
    fn to_wall(c: f64, (a, b): (f64, f64), p: P) -> f64 {
        let s = |u: f64, v: f64| P::new(u, v, c * u * v);
        let c4 = [s(a, a), s(b, a), s(b, b), s(a, b)];
        let trim = (0..4).map(|i| seg(c4[i], c4[(i + 1) % 4], p)).fold(f64::INFINITY, f64::min);
        let (mut u, mut v) = (p.x, p.y);
        for _ in 0..60 {
            let r = s(u, v) - p;
            let (du, dv) = (Vec3::new(1.0, 0.0, c * v), Vec3::new(0.0, 1.0, c * u));
            let (g, h) = (du.dot(r), dv.dot(r));
            let (e, f, k) = (du.dot(du), du.dot(dv), dv.dot(dv));
            let det = e * k - f * f;
            u -= (k * g - f * h) / det;
            v -= (e * h - f * g) / det;
        }
        let inside = (a..=b).contains(&u) && (a..=b).contains(&v);
        if inside { trim.min((s(u, v) - p).norm()) } else { trim }
    }

    fn to_rect(p: P) -> f64 {
        let (y, z) = (p.y.clamp(-0.8, 0.8), p.z.clamp(0.2, 0.8));
        (p - P::new(1.0, y, z)).norm()
    }

    fn fuzz(
        what: &str,
        (body, face): &(Body<f64>, FaceKey),
        on: impl Fn(f64, f64) -> (P, Vec3<f64>, Vec3<f64>),
        window: ((f64, f64), (f64, f64)),
        dist: impl Fn(P) -> f64,
    ) {
        let mut rng = test_utils::fuzz::start(what);
        let level = head_level(band());
        let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
        let (mut bad, mut full, mut worst, mut total) = (0, 0, 0.0f64, 0.0);
        let mut short: Vec<(f64, String)> = Vec::new();
        for k in 0..n {
            let mut pick = |(a, b): (f64, f64)| {
                let off = rng.log_uniform(1e-9, 0.2);
                match rng.below(4) {
                    0 => a,
                    1 => b - off,
                    2 => a + off,
                    _ => rng.range(a, b),
                }
            };
            let (u, v) = (pick(window.0), pick(window.1));
            let (p, a, b) = on(u, v);
            let nor = a.cross(b).normalize();
            let phi = rng.range(0.0, core::f64::consts::TAU);
            let t = (a * phi.cos() + b * phi.sin()).normalize();
            let sine = rng.log_uniform(1e-7, 1.0) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let d = t * (1.0 - sine * sine).sqrt() + nor * sine;
            let p = p + nor * (rng.range(-0.8, 0.8) * level * f64::from(u8::from(rng.below(2) == 0)));
            let q = p + d * rng.log_uniform(1e-2, 1.5);
            let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [q.x, q.y, q.z]);
            let len = super::super::place_mid(length);
            let start = std::time::Instant::now();
            let got = crate::clearance::head_on(body, *face, &line, (0.0, len), band()).unwrap();
            let took = start.elapsed().as_secs_f64();
            total += took;
            worst = worst.max(took);
            let at = |s: f64| p + (q - p) * (s / len);
            for i in 0..=300 {
                let f = f64::from(i) / 300.0;
                let s = if i % 2 == 0 { f * got.reached } else { got.reached * (1.0 - 10f64.powf(-8.0 * f)) };
                if dist(at(s)) > level + 5e-14 {
                    bad += 1;
                    println!("BAD {what} #{k} ({u}, {v}) phi {phi} sine {sine:e}: head {:e} but {:e} off at {s:e}", got.reached, dist(at(s)));
                    break;
                }
            }
            let end = dist(at(got.reached)) / band().zero();
            if end > 10.99 || got.reached >= len { full += 1 } else {
                short.push((end, format!("({u:.6}, {v:.6}) phi {phi:.3} sine {sine:.2e}: {:.3e}, {:?}", got.reached, got.stop)));
            }
        }
        short.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{what}: {full}/{n} at the leave, {} inside 10 eps, bad {bad}; mean {:.1} ms worst {:.0} ms", short.iter().filter(|s| s.0 <= 10.0).count(), total / n as f64 * 1e3, worst * 1e3);
        for (end, s) in short.iter().take(8) { println!("  SHORT at {end:.2} eps {s}"); }
        assert_eq!(bad, 0);
    }

    #[test]
    fn rv_a_twisted_wall() {
        let c = 0.6;
        let f = sheet(&twisted(c), &rect((0.1, 0.9), (0.1, 0.9)));
        let on = |u: f64, v: f64| (P::new(u, v, c * u * v), Vec3::new(1.0, 0.0, c * v), Vec3::new(0.0, 1.0, c * u));
        fuzz("wall", &f, on, ((0.1, 0.9), (0.1, 0.9)), |p| to_wall(c, (0.1, 0.9), p));
    }

    #[test]
    fn rv_a_tube_across_its_seam() {
        let f = sheet(&square_tube(), &[(0.9, 0.2), (1.0, 0.2), (1.1, 0.2), (1.1, 0.8), (1.0, 0.8), (0.9, 0.8)]);
        let on = |y: f64, z: f64| (P::new(1.0, y, z), Vec3::unit_y(), Vec3::unit_z());
        fuzz("tube", &f, on, ((-0.8, 0.8), (0.2, 0.8)), to_rect);
    }

    /// Claim 13: a staircase trim of `n` steps, an edge leaving low.
    #[test]
    fn rv_cost_of_a_long_trim() {
        let c = 0.6;
        for n in [1usize, 10, 40] {
            let mut uv = vec![(0.1, 0.1), (0.9, 0.1)];
            for i in 0..n {
                let (a, b) = (0.9 - 0.7 * (i as f64) / n as f64, 0.9 - 0.7 * (i as f64 + 1.0) / n as f64);
                let y = 0.2 + 0.7 * (i as f64 + 1.0) / n as f64;
                uv.push((a, y));
                uv.push((b, y));
            }
            uv.push((0.1, 0.9));
            if n >= 1 { let l = uv.len(); let y = uv[l - 2].1; uv[l - 1] = (0.1, y); }
            // Merge the last run: it ends at u = 0.2, then runs on to 0.1.
            let l = uv.len();
            uv.remove(l - 2);
            let f = sheet(&twisted(c), &uv);
            for sine in [1e-5, 1e-3, 0.1] {
                let p = P::new(0.1, 0.1, c * 0.01);
                let (a, b) = (Vec3::new(1.0, 0.0, c * 0.1), Vec3::new(0.0, 1.0, c * 0.1));
                let d = (a + b).normalize() * (1.0f64 - sine * sine).sqrt() + a.cross(b).normalize() * sine;
                let q = p + d * 0.3;
                let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [q.x, q.y, q.z]);
                let t = std::time::Instant::now();
                let (h, cuts) = super::super::probe::head_cuts_of(|| crate::clearance::head_on(&f.0, f.1, &line, (0.0, super::super::place_mid(length)), band()).unwrap());
                println!("COST {} sides, sine {sine:e}: {:.0} ms, {cuts} cuts, reached {:e} {:?}", uv.len(), t.elapsed().as_secs_f64() * 1e3, h.reached, h.stop);
            }
        }
    }

    /// Claim 9 on splines: heads from the face's own corners.
    #[test]
    fn rv_spline_heads_from_corners() {
        let mut rng = test_utils::fuzz::start("rv_spline_corners");
        let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(150);
        let c = 0.6;
        let wall = sheet(&twisted(c), &rect((0.1, 0.9), (0.1, 0.9)));
        let tube = sheet(&square_tube(), &[(0.9, 0.2), (1.0, 0.2), (1.1, 0.2), (1.1, 0.8), (1.0, 0.8), (0.9, 0.8)]);
        for (what, f) in [("wall", &wall), ("tube", &tube)] {
            let (mut full, mut inside, mut bad) = (0, 0, 0);
            let mut worst: Vec<(f64, f64, String)> = Vec::new();
            for _ in 0..n {
                let (iu, iv) = (rng.below(2) == 0, rng.below(2) == 0);
                let q = rng.range(0.02, core::f64::consts::FRAC_PI_2 - 0.02);
                let (su, sv) = (if iu { 1.0 } else { -1.0 }, if iv { 1.0 } else { -1.0 });
                let sine = rng.log_uniform(1e-7, 0.5);
                let (p, a, b) = if what == "wall" {
                    let (u, v) = (if iu { 0.1 } else { 0.9 }, if iv { 0.1 } else { 0.9 });
                    (P::new(u, v, c * u * v), Vec3::new(1.0, 0.0, c * v), Vec3::new(0.0, 1.0, c * u))
                } else {
                    (P::new(1.0, if iu { -0.8 } else { 0.8 }, if iv { 0.2 } else { 0.8 }), Vec3::unit_y(), Vec3::unit_z())
                };
                let d = (a * (su * q.cos()) + b * (sv * q.sin())).normalize() * (1.0f64 - sine * sine).sqrt() + a.cross(b).normalize() * sine;
                let e = p + d * 0.1;
                let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [e.x, e.y, e.z]);
                let len = super::super::place_mid(length);
                let h = crate::clearance::head_on(&f.0, f.1, &line, (0.0, len), band()).unwrap().reached;
                let at = p + (e - p) * (h / len);
                let off = if what == "wall" { to_wall(c, (0.1, 0.9), at) } else { to_rect(at) } / band().zero();
                if off > 11.0 + 1e-4 { bad += 1 }
                if off > 10.99 || h >= len { full += 1 } else if off <= 10.0 { inside += 1 }
                worst.push((off, sine, format!("corner ({iu}, {iv}) q {q:.3} sine {sine:.2e} head {h:.3e}")));
            }
            worst.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!("CORNER {what}: {full} at leave of {n}, {inside} inside 10 eps ({} at a sine under 0.05), bad {bad}", worst.iter().filter(|w| w.0 <= 10.0 && w.1 < 0.05).count());
            for (d, _, s) in worst.iter().take(8).filter(|w| w.0 <= 10.0) { println!("   {d:.2} eps {s}"); }
        }
    }

    /// The tube's head that stops at 1.8e-8 on a side, said path by path.
    #[test]
    fn rv_say() {
        let f = sheet(&square_tube(), &[(0.9, 0.2), (1.0, 0.2), (1.1, 0.2), (1.1, 0.8), (1.0, 0.8), (0.9, 0.8)]);
        for y in [-0.051011, 0.051011, -0.5] {
            let (phi, sine) = (2.485f64, 7.87e-5f64);
            let p = P::new(1.0, y, 0.2);
            let e = p + (Vec3::unit_y() * phi.cos() + Vec3::unit_z() * phi.sin()) * (1.0 - sine * sine).sqrt() * 0.1 + Vec3::unit_x() * (sine * 0.1);
            let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [e.x, e.y, e.z]);
            println!("SAY y {y}");
            let h = crate::clearance::head_on(&f.0, f.1, &line, (0.0, super::super::place_mid(length)), band()).unwrap();
            println!("SAY reached {:e}", h.reached);
        }
    }

    /// Claim 7: heads that leave a closed spline's own seam vertex, and a
    /// corner of a face beside the seam, to either side of it.
    #[test]
    fn rv_seam_vertex() {
        let tube = square_tube();
        let seam = sheet(&tube, &[(0.9, 0.2), (1.0, 0.2), (1.1, 0.2), (1.1, 0.8), (1.0, 0.8), (0.9, 0.8)]);
        let near = sheet(&tube, &[(0.95, 0.2), (1.0, 0.2), (1.1, 0.2), (1.1, 0.8), (1.0, 0.8), (0.95, 0.8)]);
        let far = sheet(&tube, &[(0.9, 0.2), (1.0, 0.2), (1.05, 0.2), (1.05, 0.8), (1.0, 0.8), (0.9, 0.8)]);
        for (what, f, y, sides) in [
            ("seam vertex", &seam, 0.0, [1.0, -1.0]),
            ("corner u 0.95", &near, -0.4, [1.0, 1.0]),
            ("corner u 0.05", &far, 0.4, [-1.0, -1.0]),
        ] {
            for side in sides {
                for sine in [1e-4f64, 1e-2, 0.1] {
                    let r = core::f64::consts::FRAC_1_SQRT_2 * (1.0 - sine * sine).sqrt();
                    let p = P::new(1.0, y, 0.2);
                    let e = p + Vec3::new(sine, side * r, r) * 0.3;
                    let (line, (_, length)) = exact_segment([p.x, p.y, p.z], [e.x, e.y, e.z]);
                    let h = crate::clearance::head_on(&f.0, f.1, &line, (0.0, super::super::place_mid(length)), band()).unwrap();
                    println!("SEAM {what} toward y {side:+}, sine {sine:e}: head {:.4e} of {:.4e}, {:.2} eps off, {:?}", h.reached, 1.1e-8 / sine, h.reached * sine / 1e-9, h.stop);
                }
            }
        }
    }
}
