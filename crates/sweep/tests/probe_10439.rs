//! Review probes for PR 10439. Each prints rows; the depth and clearance
//! mutants are chosen by PD / PC (mutant.patch), so rows of two runs diff.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, unused)]

use core::f64::consts::PI;
use geom_core::{Point2, Point3, Tol, Vec3};
use geom_core::test_support::RawEnds as _;
use sweep::Revolution;
use sweep::test_support::{brick, finished, prism, prism_on, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, Body, FaceKey, ShellError};

mod common;
use common::shell_operands as ops;

const MM: f64 = 1e-3;
fn tol() -> Tol { Tol::witness() }
fn fin(b: Body<f64>) -> AtRestBody<f64> { finished("probe operand", b, tol()) }

/// Faces whose surface kind is `kind`, or planar with outward normal `n`
/// at offset `d` (metres).
fn planes(b: &Body<f64>, n: [f64; 3], d: f64) -> Vec<FaceKey> {
    let n = Vec3::new(n[0], n[1], n[2]).normalize();
    b.faces().map(|(k, _)| k).filter(|&f| {
        let s = b.face_surface(f).unwrap();
        let geom::Surface::Plane { frame, .. } = s else { return false };
        let o = geom_brep::implicit_outward_normal(s, b.get_face(f).unwrap().sense, frame.origin()).vec();
        o.dot(n) > 1.0 - 1e-9 && ((frame.origin() - Point3::new(0.0, 0.0, 0.0)).dot(n) - d).abs() < 1e-7
    }).collect()
}
fn kind(b: &Body<f64>, k: geom::SurfaceKind) -> Vec<FaceKey> {
    b.faces().map(|(f, _)| f).filter(|&f| b.face_surface(f).unwrap().kind() == k).collect()
}

fn short(e: &ShellError<f64>) -> String {
    let d = format!("{e:?}");
    let d: String = d.chars().take(230).collect();
    d
}

#[derive(Debug, Clone, PartialEq)]
enum Got { Built { v: f64, pad: f64, area: f64, counts: [usize; 4], pts: Vec<[i64; 3]>, tier3: bool }, No(String) }

fn shell(b: &AtRestBody<f64>, t: f64, open: &[FaceKey]) -> Got {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(b, t, open, tol()))) {
        Err(_) => Got::No("PANIC".into()),
        Ok(Err(e)) => Got::No(short(&e)),
        Ok(Ok(s)) => {
            let b = s.body;
            let tier3 = topo::validate_geometric(&b, tol()).is_ok();
            let (v, pad, area) = match topo::mass_properties(&b, tol(), topo::test_support::pinned_resolution(tol())) {
                Ok(p) => (p.enclosure.volume, p.enclosure.volume_pad, p.enclosure.surface_area),
                Err(_) => (f64::NAN, 0.0, 0.0),
            };
            let mut pts: Vec<[i64; 3]> = b.vertex_points().map(|(_, p)| [p.x, p.y, p.z].map(|c| (c * 1e8).round() as i64)).collect();
            pts.sort();
            Got::Built { v, pad, area, counts: [b.vertices().count(), b.edges().count(), b.faces().count(), b.solids().count()], pts, tier3 }
        }
    }
}

fn row(label: &str, b: &AtRestBody<f64>, t: f64, open: &[FaceKey], want: Option<f64>) {
    let got = shell(b, t, open);
    match got {
        Got::Built { v, pad, area, counts, pts, tier3 } => {
            let verdict = match want {
                None => "-".to_string(),
                Some(w) => format!("{} want {:.6e} rel {:+.2e}", if (v - w).abs() <= 0.006 * w.abs() + pad { "ok" } else { "WRONG" }, w, (v - w) / w),
            };
            let h = pts.iter().flatten().fold(0i64, |h, c| h.wrapping_mul(1_000_003).wrapping_add((c + 5) / 10));
            println!("ROW {label} | n={} BUILT v={v:.9e} a={area:.7e} {counts:?} pts#{h:x} t3={tier3} | {verdict}", open.len());
        }
        Got::No(e) => println!("ROW {label} | n={} REFUSED {e}", open.len()),
    }
}

/// The integral of `len` over a midpoint grid of the square `±m`.
fn plan(m: f64, len: impl Fn(f64, f64) -> f64) -> f64 {
    let n = 900;
    let d = 2.0 * m / n as f64;
    let at = |i: usize| -m + (i as f64 + 0.5) * d;
    (0..n).map(|i| (0..n).map(|j| len(at(i), at(j)).max(0.0)).sum::<f64>()).sum::<f64>() * d * d
}

/// The volume where `f` holds, on a midpoint grid of `box`.
fn grid(lo: [f64; 3], hi: [f64; 3], f: impl Fn([f64; 3]) -> bool) -> f64 {
    let n = 140;
    let d: Vec<f64> = (0..3).map(|i| (hi[i] - lo[i]) / n as f64).collect();
    let mut c = 0u64;
    for i in 0..n { for j in 0..n { for k in 0..n {
        let p = [lo[0] + (i as f64 + 0.5) * d[0], lo[1] + (j as f64 + 0.5) * d[1], lo[2] + (k as f64 + 0.5) * d[2]];
        if f(p) { c += 1 }
    }}}
    c as f64 * d[0] * d[1] * d[2]
}

fn cut(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let r = topo::subtract(a, b, tol()).expect("cuts");
    fin(Body::clone(&r.body().expect("left").body))
}

/// A slab above the plane through `at` with unit normal `n`, 200 mm wide.
fn above(at: [f64; 3], n: [f64; 3]) -> AtRestBody<f64> {
    let n = Vec3::new(n[0], n[1], n[2]).normalize();
    let u = if n.x.abs() < 0.9 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };
    let u = (u - n * u.dot(n)).normalize();
    let v = n.cross(u);
    let s = 200.0 * MM;
    let sk = sketch_from_axes(Point3::new(at[0], at[1], at[2]), u, v, tol());
    fin(prism_on(sk, vec![(Point2::new(-s, -s), 0.0), (Point2::new(s, -s), 0.0), (Point2::new(s, s), 0.0), (Point2::new(-s, s), 0.0)], s, tol()))
}

/// Cylinders and cones cut by a slanted plane, the slanted face opened.
#[test]
fn slanted() {
    let r = 20.0 * MM;
    for tilt in [10.0f64, 30.0, 50.0] {
        for start in [0.0f64, 90.0, 37.0] {
            let a = start.to_radians();
            let p = |s: f64| Point2::new(s * r * a.cos(), s * r * a.sin());
            let cyl = fin(prism(vec![(p(1.0), 1.0), (p(-1.0), 1.0)], 120.0 * MM, tol()));
            let tl = tilt.to_radians();
            let n = [tl.sin(), 0.0, tl.cos()];
            let at = [0.0, 0.0, 40.0 * MM];
            let b = cut(&cyl, &above(at, n));
            let open = planes(&b, n, at[2] * n[2]);
            for t in [1.0, 5.0, 12.0] {
                let t = t * MM;
                let w = PI * r * r * at[2] - PI * (r - t).powi(2) * (at[2] - t);
                row(&format!("cyl tilt={tilt} start={start} t={t}"), &b, t, &open, Some(w));
            }
        }
        // Revolved about y: one closed edge.
        for (r1, tag) in [(20.0, "cyl"), (12.0, "narrows"), (30.0, "widens")] {
            let h = 60.0 * MM;
            let r1 = r1 * MM;
            let c = fin(revolved_about_y(sweep::test_support::corners(&[(0.0, 0.0), (r, 0.0), (r1, h), (0.0, h)]), Revolution::Full, tol()));
            let tl = tilt.to_radians();
            for az in [0.0f64, 90.0] {
                let az = az.to_radians();
                let n = [tl.sin() * az.cos(), tl.cos(), tl.sin() * az.sin()];
                let at = [0.0, 30.0 * MM, 0.0];
                let below = |p: [f64; 3]| p[0] * n[0] + (p[1] - at[1]) * n[1] + p[2] * n[2] <= 0.0;
                let k = (r1 - r) / h;
                let cosw = (1.0 + k * k).sqrt();
                let Ok(res) = topo::subtract(&c, &above(at, n), tol()) else { println!("ROW rev {tag} tilt={tilt} cut refused"); continue };
                let b = fin(Body::clone(&res.body().unwrap().body));
                let open = planes(&b, n, at[1] * n[1]);
                for t in [1.0, 5.0] {
                    let t = t * MM;
                    let (r0, s0) = (r, k);
                    let up = |x: f64, z: f64| at[1] - (x * n[0] + z * n[2]) / n[1];
                    // The heights at which the wall, moved in by `i`, holds (x, z).
                    let span = |x: f64, z: f64, i: f64, floor: f64| {
                        let rho = x.hypot(z) + i * cosw;
                        let (lo, hi) = if s0.abs() < 1e-12 { if rho <= r0 { (0.0, 1.0) } else { (1.0, 0.0) } }
                            else if s0 > 0.0 { ((rho - r0) / s0, 1.0) } else { (0.0, (r0 - rho) / -s0) };
                        up(x, z).min(hi).min(h - i) - lo.max(floor)
                    };
                    let w = plan(60.0 * MM, |x, z| span(x, z, 0.0, 0.0)) - plan(60.0 * MM, |x, z| span(x, z, t, t));
                    row(&format!("rev {tag} tilt={tilt} az={az:.2} t={t}"), &b, t, &open, Some(w));
                }
            }
        }
    }
    // Shallow: the slanted mouth comes down to the moved floor.
    let cyl = fin(revolved_about_y(sweep::test_support::corners(&[(0.0, 0.0), (r, 0.0), (r, 0.04), (0.0, 0.04)]), Revolution::Full, tol()));
    let tl = 10f64.to_radians();
    let at = [0.0, 0.0, 5.0 * MM];
    let n = [tl.sin(), 0.0, tl.cos()];
    let b = cut(&cyl, &above([0.0, at[2], 0.0], [n[0], n[2], 0.0]));
    let open = planes(&b, [n[0], n[2], 0.0], at[2] * n[2]);
    for t in [1.0, 1.4, 1.5, 1.6, 1.7, 1.8, 2.0, 2.5, 4.0] {
        let t = t * MM;
        let below = |p: [f64; 3]| p[0] * n[0] + (p[2] - at[2]) * n[2] <= 0.0;
        let w = PI * r * r * at[2] - plan(r, |x, y| if x.hypot(y) <= r - t { at[2] - x * n[0] / n[2] - t } else { 0.0 });
        row(&format!("shallow slanted cyl t={t} low={:.4e}", at[2] - (r - t) * tl.tan() - t), &b, t, &open, Some(w));
    }
}

/// The polygon `p` (ccw) with edge `i` moved in by `d[i]`, or `None` where
/// an edge turns over or the outline crosses itself.
fn inset(p: &[(f64, f64)], d: &[f64]) -> Option<Vec<(f64, f64)>> {
    let n = p.len();
    let line = |i: usize| {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy);
        let (nx, ny) = (-dy / l, dx / l);
        ((a.0 + nx * d[i], a.1 + ny * d[i]), (dx / l, dy / l))
    };
    let mut q = Vec::new();
    for i in 0..n {
        let ((a, u), (b, v)) = (line((i + n - 1) % n), line(i));
        let den = u.0 * v.1 - u.1 * v.0;
        if den.abs() < 1e-9 { return None }
        let s = ((b.0 - a.0) * v.1 - (b.1 - a.1) * v.0) / den;
        q.push((a.0 + s * u.0, a.1 + s * u.1));
    }
    for i in 0..n {
        let u = line(i).1;
        let (a, b) = (q[i], q[(i + 1) % n]);
        if (b.0 - a.0) * u.0 + (b.1 - a.1) * u.1 <= 0.0 { return None }
    }
    let cr = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    for i in 0..n { for j in i + 2..n {
        if i == 0 && j == n - 1 { continue }
        let (a, b, c, e) = (q[i], q[(i + 1) % n], q[j], q[(j + 1) % n]);
        if cr(a, b, c) * cr(a, b, e) < 0.0 && cr(c, e, a) * cr(c, e, b) < 0.0 { return None }
    }}
    Some(q)
}
fn area(p: &[(f64, f64)]) -> f64 {
    (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a.0 * b.1 - a.1 * b.0 }).sum::<f64>() / 2.0
}

/// A section (mm, ccw) extruded 40 mm, its sides in `open` opened.
fn section(label: &str, p: &[(f64, f64)], open: &[usize], ts: &[f64]) {
    let w = 40.0 * MM;
    let p: Vec<(f64, f64)> = p.iter().map(|q| (q.0 * MM, q.1 * MM)).collect();
    let b = fin(prism(sweep::test_support::corners(&p), w, tol()));
    let n = p.len();
    let mut faces = Vec::new();
    for &i in open {
        let (a, e) = (p[i], p[(i + 1) % n]);
        let l = (e.0 - a.0).hypot(e.1 - a.1);
        let nn = [(e.1 - a.1) / l, -(e.0 - a.0) / l, 0.0];
        for f in planes(&b, nn, a.0 * nn[0] + a.1 * nn[1]) { if !faces.contains(&f) { faces.push(f) } }
    }
    for &t in ts {
        let t = t * MM;
        let d: Vec<f64> = (0..n).map(|i| if open.contains(&i) { 0.0 } else { t }).collect();
        // The rim must lie in the opened side, clear of its ends.
        let want = inset(&p, &d).filter(|_| w > 2.0 * t).filter(|q| open.iter().all(|&i| {
            let (a, e) = (p[i], p[(i + 1) % n]);
            let l2 = (e.0 - a.0).powi(2) + (e.1 - a.1).powi(2);
            let s = |c: (f64, f64)| ((c.0 - a.0) * (e.0 - a.0) + (c.1 - a.1) * (e.1 - a.1)) / l2;
            s(q[i]) > 0.0 && s(q[(i + 1) % n]) < 1.0
        }));
        let got = shell(&b, t, &faces);
        let verdict = match (&got, want) {
            (Got::Built { v, tier3, .. }, Some(q)) => {
                let w = area(&p) * w - area(&q) * (w - 2.0 * t);
                format!("BUILT {v:.10e} rel {:+.1e} {}", (v - w) / w, if ((v - w) / w).abs() < 1e-6 && *tier3 { "ok" } else { "WRONG" })
            }
            (Got::Built { v, .. }, None) => format!("BUILT {v:.10e} WRONG: no such body"),
            (Got::No(e), Some(_)) => format!("REFUSED though it exists: {e}"),
            (Got::No(e), None) => format!("refused, rightly: {e}"),
        };
        println!("ROW {label} t={t:.10} | {verdict}");
    }
}

#[test]
fn sections() {
    let ts = [1.0, 2.0, 2.4, 2.5, 2.6, 2.9, 2.99, 3.01, 4.0, 4.9, 5.1];
    section("step floor", &[(0., 0.), (30., 0.), (30., 5.), (60., 5.), (60., 10.), (0., 10.)], &[4], &ts);
    section("tee", &[(25., 0.), (35., 0.), (35., 7.), (60., 7.), (60., 10.), (0., 10.), (0., 7.), (25., 7.)], &[4], &ts);
    section("tee tilted flange", &[(25., 0.), (35., 0.), (35., 5.), (60., 8.), (60., 10.), (0., 10.), (0., 8.), (25., 5.)], &[4], &ts);
    section("tee steep flange", &[(20., 0.), (40., 0.), (40., 5.), (44., 15.), (44., 18.), (16., 18.), (16., 15.), (20., 5.)], &[4], &ts);
    for s in [0.1f64, 0.5, 2.0, 5.0, 20.0] {
        let k = s.to_radians().tan() * 30.0;
        section(&format!("sloped mouth {s}"), &[(0., 0.), (60., 0.), (60., 5. + k), (0., 5. - k)], &[2], &ts);
        section(&format!("sloped floor {s}"), &[(0., 0.), (60., 0. + 2. * k), (60., 25.), (0., 25.)], &[2], &[1.0, 5.0, 20.0, 24.0]);
    }
    for lean in [5.0f64, 30.0, 60.0, 78.0] {
        let k = lean.to_radians().tan() * 6.0;
        section(&format!("narrows {lean}"), &[(0., 0.), (100., 0.), (100. - k, 6.), (k, 6.)], &[2], &ts);
        section(&format!("widens {lean}"), &[(k, 0.), (100. - k, 0.), (100., 6.), (0., 6.)], &[2], &ts);
        section(&format!("one side leans {lean}"), &[(0., 0.), (100., 0.), (100. - k, 6.), (0., 6.)], &[2], &ts);
        section(&format!("parallelogram {lean}"), &[(0., 0.), (60., 0.), (60. + k, 6.), (k, 6.)], &[2], &ts);
    }
    section("shed roof", &[(0., 0.), (40., 0.), (40., 12.), (20., 20.), (0., 12.)], &[2], &ts);
    section("undercut arm", &[(0., 0.), (60., 0.), (60., 3.), (20., 3.), (20., 6.), (50., 6.), (50., 9.), (0., 9.)], &[6], &ts);
    section("undercut arm end", &[(0., 0.), (60., 0.), (60., 3.), (20., 3.), (20., 6.), (50., 6.), (50., 9.), (0., 9.)], &[5], &ts);
    section("two ends", &[(0., 0.), (60., 0.), (60., 6.), (0., 6.)], &[1, 3], &ts);
    section("adjacent", &[(0., 0.), (60., 0.), (60., 60.), (0., 60.)], &[1, 2], &[1.0]);
    section("all but one side", &[(0., 0.), (60., 0.), (60., 60.), (0., 60.)], &[1, 2, 3], &[1.0]);
    section("L ledge", &[(0., 0.), (60., 0.), (60., 20.), (30., 20.), (30., 10.), (0., 10.)], &[4], &[1.0, 3.0]);
}

/// Random sections, one or two sides opened.
#[test]
fn fuzz_sections() {
    let seed: u64 = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let count: usize = std::env::var("COUNT").ok().and_then(|s| s.parse().ok()).unwrap_or(150);
    let mut s = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let mut r = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
    let mut done = 0;
    while done < count {
        let n = 4 + (r() * 5.0) as usize;
        let mut p: Vec<(f64, f64)> = (0..n).map(|i| {
            let a = 2.0 * PI * (i as f64 + 0.7 * (r() - 0.5)) / n as f64;
            let m = 10.0 + 25.0 * r();
            (m * a.cos() * 1.5, m * a.sin() * 0.5)
        }).collect();
        let min_edge = (0..n).map(|i| { let (a, b) = (p[i], p[(i + 1) % n]); (a.0 - b.0).hypot(a.1 - b.1) }).fold(1e9, f64::min);
        if min_edge < 3.0 || inset(&p, &vec![0.0; n]).is_none() || area(&p) < 60.0 { continue }
        let i = (r() * n as f64) as usize % n;
        let mut open = vec![i];
        if n > 4 && r() < 0.3 { let j = (i + 2) % n; open.push(j) }
        let ts = [0.5 + 2.0 * r(), 1.0 + 5.0 * r(), 3.0 + 7.0 * r()];
        section(&format!("fuzz{seed}.{done} n={n} open={open:?}"), &p, &open, &ts);
        done += 1;
    }
}

/// A box `h` mm deep with two notches whose backs lean toward the mouth: a
/// neck that narrows upward, `half` its half-width at the mouth.
fn necked(h: f64, lean: f64, half: f64) -> AtRestBody<f64> {
    let slab = fin(brick((-40.0 * MM, 40.0 * MM), (-20.0 * MM, 20.0 * MM), (0.0, h * MM), tol()));
    let k = lean.to_radians().tan();
    let notch = |sg: f64| {
        let (zb, zt) = (-0.5, h + 0.5);
        let y = |z: f64| half + k * (h - z);
        let pl = sketch_from_axes(Point3::new(-10.0 * MM, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), tol());
        let mut v: Vec<(f64, f64)> = [(sg * y(zb), zb), (sg * 60.0, zb), (sg * 60.0, zt), (sg * y(zt), zt)].iter().map(|p| (p.0 * MM, p.1 * MM)).collect();
        if sg < 0.0 { v.reverse() }
        fin(prism_on(pl, sweep::test_support::corners(&v), 20.0 * MM, tol()))
    };
    cut(&cut(&slab, &notch(1.0)), &notch(-1.0))
}

#[test]
fn neck() {
    for (h, lean, half, ts) in [
        (12.0, 30.0f64, 1.5, vec![1.0, 1.2, 1.4, 1.6, 1.7, 2.0]), (12.0, 30.0, 2.0, vec![1.0, 1.7, 1.8, 2.0, 2.2, 2.4]),
        (12.0, 45.0, 2.0, vec![1.0, 1.4, 1.5, 2.0, 2.5, 3.0]),
        // Shallower than two floors: refused while the mouth counted as a wall.
        (3.0, 30.0, 1.5, vec![1.0, 1.2, 1.4, 1.55, 1.6, 1.7]), (3.0, 45.0, 1.2, vec![0.8, 1.2, 1.55, 1.6]), (3.0, 10.0, 1.6, vec![1.55, 1.58, 1.59, 1.6]),
    ] {
        let b = necked(h, lean, half);
        let open = planes(&b, [0.0, 0.0, 1.0], h * MM);
        let (k, c) = (lean.to_radians().tan(), lean.to_radians().cos());
        for t in ts {
            // Half the neck's width at height z, moved in by i, and what the
            // boxes either side add.
            let vol = |i: f64| {
                let n = 20_000;
                let dz = (h - i) / n as f64;
                (0..n).map(|s| { let z = i + (s as f64 + 0.5) * dz;
                    let neck = (half + k * (h - z) - i / c).clamp(0.0, 20.0 - i);
                    (2.0 * (30.0 - 2.0 * i) * (40.0 - 2.0 * i) + 2.0 * (10.0 + i) * 2.0 * neck) * dz }).sum::<f64>() * 1e-9
            };
            // `i` is zero for the solid: its mouth is not moved.
            let want = vol(0.0) - vol(t);
            row(&format!("neck h={h} lean={lean} half={half} t={t} mouth-half={:+.4} mm", half - t / c), &b, t * MM, &open, Some(want));
        }
    }
}

/// The rim's corners about the neck, in the order of its ring.
#[test]
fn neck_rim() {
    let b = necked(3.0, 30.0, 1.5);
    let open = planes(&b, [0.0, 0.0, 1.0], 3.0 * MM);
    let s = topo::shell_open(&b, 1.6 * MM, &open, tol()).expect("opens").body;
    println!("tier 3: {:?}", topo::validate_geometric(&s, tol()));
    let ring: Vec<_> = s.vertex_points().filter(|(_, p)| (p.z - 3.0 * MM).abs() < 1e-9).map(|(_, p)| format!("({:.4}, {:.4})", p.x / MM, p.y / MM)).collect();
    println!("corners at the mouth, mm: {ring:?}");
}

type Iv = geom_core::Interval;
fn shell_iv(label: &str, b: Body<Iv>, y: f64, t: f64, sealed: bool) {
    let b = topo::test_support::finished("interval operand", b, tol());
    let iv = |x: f64| <Iv as geom_core::Real>::from_f64(x);
    let open: Vec<FaceKey> = b.faces().map(|(f, _)| f).filter(|&f| {
        let s = b.face_surface(f).unwrap();
        let geom::Surface::Plane { frame, .. } = s else { return false };
        let n = geom_brep::implicit_outward_normal(s, b.get_face(f).unwrap().sense, frame.origin()).vec();
        n.y.lo() > 0.999 && (frame.origin().y.lo() - y).abs() < 1e-6
    }).collect();
    assert!(!open.is_empty(), "a mouth");
    let open = if sealed { vec![] } else { open };
    let said = match topo::shell_open(&b, iv(t), &open, tol()) {
        Ok(s) => {
            let v = topo::mass_properties(&s.body, tol(), topo::test_support::pinned_resolution(tol())).map(|p| format!("{:?}", p.enclosure.volume));
            format!("BUILT t3={} v={v:?}", topo::validate_geometric(&s.body, tol()).is_ok())
        }
        Err(e) => format!("REFUSED {}", format!("{e:?}").chars().take(200).collect::<String>()),
    };
    println!("ROW interval {label} t={t} | {said}");
}

/// The interval lane, whose cavity gate asks about curved walls.
#[test]
fn interval() {
    let iv = |x: f64| <Iv as geom_core::Real>::from_f64(x);
    let c = |p: &[(f64, f64)]| p.iter().map(|q| (Point2::new(iv(q.0 * MM), iv(q.1 * MM)), iv(0.0))).collect::<Vec<_>>();
    let ring = [(10., 0.), (30., 0.), (23., 6.), (17., 6.)];
    for t in [1.0, 1.9, 2.0, 2.5, 3.1, 3.4] {
        shell_iv("ring both lean in", sweep::test_support::revolved_about_y_at::<Iv>(c(&ring), Revolution::Full, tol()), 6.0 * MM, t * MM, false);
    }
    for t in [1.0, 1.6, 2.9, 3.0] {
        shell_iv("low cone under", sweep::test_support::revolved_about_y_at::<Iv>(c(&[(0., 8.), (30., 0.), (30., 11.), (0., 11.)]), Revolution::Full, tol()), 11.0 * MM, t * MM, false);
        shell_iv("disc", sweep::test_support::revolved_about_y_at::<Iv>(c(&[(0., 0.), (30., 0.), (30., 3.), (0., 3.)]), Revolution::Full, tol()), 3.0 * MM, t * MM, false);
        shell_iv("disc narrows", sweep::test_support::revolved_about_y_at::<Iv>(c(&[(0., 0.), (30., 0.), (29., 3.), (0., 3.)]), Revolution::Full, tol()), 3.0 * MM, t * MM, false);
        shell_iv("tray narrows", sweep::test_support::prism::<Iv>(c(&[(0., 0.), (60., 0.), (59.5, 3.), (0.5, 3.)]), iv(40.0 * MM), tol()), 3.0 * MM, t * MM, false);
        shell_iv("tray", sweep::test_support::prism::<Iv>(c(&[(0., 0.), (60., 0.), (60., 3.), (0., 3.)]), iv(40.0 * MM), tol()), 3.0 * MM, t * MM, false);
    }
}

#[test]
fn voids() {
    let b0 = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| fin(brick((x.0 * MM, x.1 * MM), (y.0 * MM, y.1 * MM), (z.0 * MM, z.1 * MM), tol()));
    let o = b0((0., 30.), (0., 30.), (0., 25.));
    let bx = |a: f64, b: f64, c: f64| a.max(0.0) * b.max(0.0) * c.max(0.0) * 1e-9;
    let b = cut(&o, &b0((10., 20.), (10., 20.), (10., 22.)));
    let top = planes(&b, [0., 0., 1.], 25.0 * MM);
    let ceil = planes(&b, [0., 0., -1.], -22.0 * MM);
    for t in [1.0, 1.4, 1.6, 2.0, 2.9, 2.999, 3.0, 3.1, 4.0] {
        let v = bx(10., 10., 12.);
        let vt = bx(10. + 2. * t, 10. + 2. * t, 12. + 2. * t);
        let out = bx(30., 30., 25.);
        let open_top = out - bx(30. - 2. * t, 30. - 2. * t, 25. - t) + vt - v;
        row(&format!("box void, top open t={t}"), &b, t * MM, &top, Some(open_top));
        let cup = bx(10. + 2. * t, 10. + 2. * t, 12. + t) - v;
        row(&format!("box void, ceiling open t={t}"), &b, t * MM, &ceil, Some(out - bx(30. - 2. * t, 30. - 2. * t, 25. - 2. * t) + cup));
        let both: Vec<_> = top.iter().chain(&ceil).copied().collect();
        row(&format!("box void, both open t={t}"), &b, t * MM, &both, Some(out - bx(30. - 2. * t, 30. - 2. * t, 25. - t) + cup));
    }
    let ball = sweep::test_support::ball_poled_z(5.0 * MM, Vec3::new(15.0 * MM, 15.0 * MM, 17.0 * MM), tol());
    let b = cut(&o, &fin(ball));
    let top = planes(&b, [0., 0., 1.], 25.0 * MM);
    let ball = |r: f64| 4.0 / 3.0 * PI * (r * MM).powi(3);
    for t in [1.0, 1.4, 1.6, 2.0, 2.9, 3.1, 4.0] {
        row(&format!("ball void, top open t={t}"), &b, t * MM, &top, Some(bx(30., 30., 25.) - bx(30. - 2. * t, 30. - 2. * t, 25. - t) + ball(5. + t) - ball(5.)));
    }
}

/// Thickness at and about the depth of the tray.
#[test]
fn near_depth() {
    for lean in [0.0f64, 5.0, -5.0] {
        let k = lean.to_radians().tan() * 3.0;
        let p = if k >= 0.0 { vec![(k, 0.), (60. - k, 0.), (60., 3.), (0., 3.)] } else { vec![(0., 0.), (60., 0.), (60. + k, 3.), (-k, 3.)] };
        let lim = if k < 0.0 { 3.0 / (1.0 + (-lean).to_radians().sin()) } else { 3.0 };
        for d in [1e-3, 1e-5, 1e-6, 5e-7, 2e-7, 1e-7, 0.0, -1e-7, -1e-6, -1e-3] {
            section(&format!("depth 3, lean {lean}, below limit by {d:e} mm"), &p, &[2], &[lim - d]);
        }
    }
    let b = fin(brick((0.0, 0.06), (0.0, 0.04), (0.0, 0.003), tol()));
    let m = planes(&b, [0., 0., 1.], 0.003);
    for d in [1e-6, 1e-8, 5e-9, 2e-9, 1e-9, 5e-10, 1e-10, 0.0, -1e-10, -1e-9, -1e-8] {
        let t = 0.003 - d;
        println!("SAID d={d:e}: {}", match topo::shell_open(&b, t, &m, tol()) { Ok(s) => format!("built {:?}", topo::validate_geometric(&s.body, tol()).is_ok()), Err(e) => e.to_string() });
    }
}

/// Walls that lean by a distance in and about the band.
#[test]
fn in_band() {
    let e = tol().eps();
    for m in [0.1, 0.5, 0.9, 1.1, 2.0, 3.0, 5.0, 9.0, 20.0, 100.0] {
        let k = m * e / (1.0 * MM) * 3.0; // t sin a = m eps at t = 1 mm
        section(&format!("lean t·sin a = {m} eps"), &[(0., 0.), (60., 0.), (60. - k, 3.), (k, 3.)], &[2], &[1.0, 1.4, 1.6, 2.5]);
    }
}

/// Bodies of revolution and other curved openings.
#[test]
fn curved() {
    let c = |p: &[(f64, f64)]| { let q: Vec<_> = p.iter().map(|q| (q.0 * MM, q.1 * MM)).collect(); sweep::test_support::corners::<f64>(&q) };
    let rev = |p: &[(f64, f64)]| fin(revolved_about_y(c(p), Revolution::Full, tol()));
    // Pappus on a section, for solids off or on the axis.
    let pap = |p: &[(f64, f64)]| { let n = p.len(); (0..n).map(|i| { let (a, b) = (p[i], p[(i + 1) % n]); (a.0 + b.0) * (a.0 * b.1 - b.0 * a.1) }).sum::<f64>() * PI / 3.0 * 1e-9 };
    let run = |label: &str, p: &[(f64, f64)], open: &[usize], ts: &[f64]| {
        let b = rev(p);
        let n = p.len();
        for &t in ts {
            // An edge on the axis does not move.
            let d: Vec<f64> = (0..n).map(|i| if open.contains(&i) || (p[i].0 == 0.0 && p[(i + 1) % n].0 == 0.0) { 0.0 } else { t }).collect();
            let want = inset(p, &d).map(|q| pap(p) - pap(&q));
            let mut faces = Vec::new();
            for &i in open {
                let (a, e) = (p[i], p[(i + 1) % n]);
                for (f, _) in b.faces() {
                    let s = b.face_surface(f).unwrap();
                    let on = |q: (f64, f64)| {
                        b.vertex_points().next().map(|_| geom_brep::implicit_residual(s, Point3::new(q.0 * MM, q.1 * MM, 0.0)).abs() < 1e-9).unwrap()
                    };
                    if on(a) && on(e) && on(((a.0 + e.0) / 2., (a.1 + e.1) / 2.)) && !faces.contains(&f) { faces.push(f) }
                }
            }
            row(&format!("rev {label} t={t}{}", if want.is_none() { " NO SUCH BODY" } else { "" }), &b, t * MM, &faces, want);
        }
    };
    let ts = [1.0, 1.4, 1.6, 2.0, 2.5, 2.9, 3.1, 4.0];
    run("disc", &[(0., 0.), (30., 0.), (30., 3.), (0., 3.)], &[2], &ts);
    run("disc narrows", &[(0., 0.), (30., 0.), (28., 3.), (0., 3.)], &[2], &ts);
    run("disc widens", &[(0., 0.), (28., 0.), (30., 3.), (0., 3.)], &[2], &ts);
    run("disc both", &[(0., 0.), (30., 0.), (28., 3.), (0., 3.)], &[0, 2], &ts);
    run("ring", &[(10., 0.), (30., 0.), (30., 3.), (10., 3.)], &[2], &ts);
    run("ring bore leans in", &[(10., 0.), (30., 0.), (30., 6.), (14., 6.)], &[2], &ts);
    run("ring both lean in", &[(10., 0.), (30., 0.), (26., 6.), (14., 6.)], &[2], &ts);
    run("ring both lean in, narrow", &[(10., 0.), (30., 0.), (23., 6.), (17., 6.)], &[2], &ts);
    run("flange, flat under", &[(0., 0.), (10., 0.), (10., 7.), (30., 7.), (30., 10.), (0., 10.)], &[4], &ts);
    run("flange, cone under", &[(0., 0.), (10., 0.), (10., 5.), (30., 8.), (30., 10.), (0., 10.)], &[4], &ts);
    run("flange, steep cone", &[(0., 0.), (10., 0.), (10., 5.), (18., 15.), (18., 18.), (0., 18.)], &[4], &ts);
    run("mushroom, cone up inside", &[(0., 6.), (20., 0.), (30., 0.), (30., 10.), (0., 10.)], &[3], &ts);
    run("low cone under", &[(0., 8.), (30., 0.), (30., 11.), (0., 11.)], &[2], &ts);
    run("cone frustum whose tip is just off", &[(0., 0.), (30., 0.), (3., 27.), (0., 27.)], &[2], &ts);
    run("drum wall", &[(5., 0.), (30., 0.), (30., 12.), (5., 12.)], &[1], &ts);
    run("drum bore", &[(10., 0.), (30., 0.), (30., 12.), (10., 12.)], &[3], &ts);
    run("disc wall and nothing else", &[(0., 0.), (30., 0.), (30., 12.), (0., 12.)], &[1], &[1.0]);
    run("cone opened", &[(0., 0.), (30., 0.), (30., 5.), (0., 20.)], &[2], &ts);
    run("cone opened over widening wall", &[(0., 0.), (25., 0.), (30., 5.), (0., 20.)], &[2], &ts);
    run("low cone opened", &[(0., 0.), (30., 0.), (30., 3.), (0., 5.)], &[2], &ts);
    run("cone opened down", &[(0., 5.), (30., 2.), (30., 20.), (0., 20.)], &[0], &ts);
    // Half a cone, opened at its flat side; its edges run through the apex.
    let half = fin(revolved_about_y(c(&[(0., 0.), (20., 0.), (0., 30.)]), Revolution::Partial(PI), tol()));
    for f in kind(&half, geom::SurfaceKind::Plane) {
        for t in [1.0, 3.0] { row(&format!("half cone plane {f:?} t={t}"), &half, t * MM, &[f], None); }
    }
    for (l, b) in [("dome", ops::domed_vessel(0.02, 0.01)), ("nearly dome", ops::nearly_domed_vessel(0.02, 0.01, 1e-4).0), ("cap60", ops::capped_vessel(0.02, 0.003, 60.0).0), ("cap20 low", ops::capped_vessel(0.02, 0.0005, 20.0).0)] {
        let b = fin(b);
        for t in [0.3, 1.0, 1.7, 2.0, 2.3] { row(&format!("{l} sphere opened t={t}"), &b, t * MM, &kind(&b, geom::SurfaceKind::Sphere), None); }
        for t in [0.3, 1.0, 1.7, 2.0, 2.3] { row(&format!("{l} foot opened t={t}"), &b, t * MM, &kind(&b, geom::SurfaceKind::Plane), None); }
    }
    let d = fin(ops::d_section(0.02, 0.05));
    for t in [1.0, 5.0, 9.9, 10.1, 15.0] {
        // Flat side opened, then the cylinder.
        for (l, fs) in [("flat", planes(&d, [-1., 0., 0.], 0.0)), ("round", kind(&d, geom::SurfaceKind::Cylinder))] {
            row(&format!("D {l} t={t}"), &d, t * MM, &fs, None);
        }
    }
}

/// Spline walls and spline openings.
#[test]
fn splines() {
    for bump in [0.0, 0.01, 0.1, -0.1] {
        let (b, cap) = common::approx::box_with_bumped_cap(bump);
        let b = fin(b);
        for t in [0.05, 0.1, 0.4, 0.6, 0.9, 1.05] { row(&format!("spline cap bump={bump} cap opened t={t}"), &b, t, &[cap], None); }
        for t in [0.05, 0.1, 0.4, 0.6, 0.9, 1.05] {
            row(&format!("spline cap bump={bump} foot opened t={t}"), &b, t, &planes(&b, [0., 0., -1.], 0.0), None);
        }
        row(&format!("spline cap bump={bump} side opened"), &b, 0.1, &planes(&b, [-1., 0., 0.], 0.0), None);
    }
    for (l, b) in [("loft", sweep::test_support::loft_prism(tol())), ("lofted cyl", sweep::test_support::lofted_cylinder(1.0, tol())), ("elbow", sweep::test_support::swept_elbow(tol()))] {
        let b = fin(b);
        for f in kind(&b, geom::SurfaceKind::Plane) {
            for t in [0.02, 0.1, 0.2] { row(&format!("{l} plane {f:?} t={t}"), &b, t, &[f], None); }
        }
    }
}
