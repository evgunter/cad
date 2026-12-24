//! Delta review, D4: bodies at a cone's rim and at its apex, on main and on
//! the fix head alike (the same file mounted in both trees), each
//! operation's volume against an oracle that reads no kernel code and none
//! of the lane's: the block's slices square to the axis, each a convex
//! polygon cut by the solid's disc at that height, in closed form.
//!
//! The rim family's bodies are the lane's own (`Stand`, `placed`,
//! `operands`, copied from
//! `a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`), so that what
//! is compared is what the lane counted.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult};

const SIDE: f64 = 0.3;
const LENGTH: f64 = 0.4;

type Placed = (Vec3<f64>, Vec3<f64>, Vec3<f64>, Point3<f64>);

fn block(placed: Placed, tol: Tol) -> AtRestBody<f64> {
    let corners = |of: &[(f64, f64)]| of.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect::<Vec<_>>();
    let section = corners(&[(0.0, 0.0), (SIDE, 0.0), (SIDE, SIDE), (0.0, SIDE)]);
    let (u, v, d, end) = placed;
    let stand = Affine3 { linear: Mat3::from_cols(u, v, d), translation: end - Point3::origin() };
    let moved = topo::transform_rigid(&prism_at(section, -LENGTH, LENGTH, tol), &geom_core::test_support::rigid(&stand, tol)).unwrap();
    finished("the block", moved, tol)
}

/// The solid of revolution about `y` through the profile's `(radius, y)`.
fn turned(profile: &[(f64, f64)], tol: Tol) -> AtRestBody<f64> {
    let wall = profile.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect::<Vec<_>>();
    let seam = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.9);
    let body = topo::transform_rigid(&revolved_about_y(wall, Revolution::Full, tol), &geom_core::test_support::rigid(&seam, tol)).unwrap();
    finished("the turned solid", body, tol)
}

// ---- the oracle

fn cross2(a: (f64, f64), b: (f64, f64)) -> f64 { a.0 * b.1 - a.1 * b.0 }
fn dot2(a: (f64, f64), b: (f64, f64)) -> f64 { a.0 * b.0 + a.1 * b.1 }

/// Signed area of the triangle `(0, a, b)` within the disc of radius `r`
/// about the origin.
fn wedge(a: (f64, f64), b: (f64, f64), r: f64) -> f64 {
    let d = (b.0 - a.0, b.1 - a.1);
    let (qa, qb, qc) = (dot2(d, d), 2.0 * dot2(a, d), dot2(a, a) - r * r);
    let mut cuts = vec![0.0, 1.0];
    let disc = qb * qb - 4.0 * qa * qc;
    if qa > 0.0 && disc > 0.0 {
        let root = disc.sqrt();
        for t in [(-qb - root) / (2.0 * qa), (-qb + root) / (2.0 * qa)] {
            if t > 0.0 && t < 1.0 { cuts.push(t); }
        }
    }
    cuts.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let at = |t: f64| (a.0 + d.0 * t, a.1 + d.1 * t);
    cuts.windows(2).map(|w| {
        let (p, q, m) = (at(w[0]), at(w[1]), at(0.5 * (w[0] + w[1])));
        if dot2(m, m) <= r * r { 0.5 * cross2(p, q) } else { 0.5 * r * r * cross2(p, q).atan2(dot2(p, q)) }
    }).sum()
}

/// The area of the block's slice at height `y` within the disc of radius `r`
/// about the axis.
fn slice((u, v, d, end): Placed, y: f64, r: f64) -> f64 {
    if r <= 0.0 { return 0.0; }
    let corner = |i: usize| end + u * (SIDE * (i & 1) as f64) + v * (SIDE * ((i >> 1) & 1) as f64) + d * (-LENGTH * ((i >> 2) & 1) as f64);
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for i in 0..8usize {
        for bit in [1usize, 2, 4] {
            if i & bit != 0 { continue; }
            let (p, q) = (corner(i), corner(i | bit));
            if (p.y - y) * (q.y - y) <= 0.0 && p.y != q.y {
                let t = (y - p.y) / (q.y - p.y);
                pts.push((p.x + (q.x - p.x) * t, p.z + (q.z - p.z) * t));
            }
        }
    }
    if pts.len() < 3 { return 0.0; }
    let n = pts.len() as f64;
    let c = (pts.iter().map(|p| p.0).sum::<f64>() / n, pts.iter().map(|p| p.1).sum::<f64>() / n);
    pts.sort_by(|p, q| (p.1 - c.1).atan2(p.0 - c.0).partial_cmp(&(q.1 - c.1).atan2(q.0 - c.0)).unwrap());
    (0..pts.len()).map(|i| wedge(pts[i], pts[(i + 1) % pts.len()], r)).sum::<f64>().abs()
}

/// `|block ∩ solid|`, the solid's radius at height `y` being `radius(y)`
/// over `(y0, y1)`.
fn overlap(placed: Placed, radius: impl Fn(f64) -> f64, (y0, y1): (f64, f64)) -> f64 {
    let (u, v, d, end) = placed;
    let mut cuts = vec![y0, y1];
    for i in 0..8usize {
        let p = end + u * (SIDE * (i & 1) as f64) + v * (SIDE * ((i >> 1) & 1) as f64) + d * (-LENGTH * ((i >> 2) & 1) as f64);
        if p.y > y0 && p.y < y1 { cuts.push(p.y); }
    }
    cuts.sort_by(|x, y| x.partial_cmp(y).unwrap());
    // 5-point Gauss–Legendre on 400 panels of each stretch.
    let nodes = [(0.0, 0.568_888_888_888_888_9), (0.538_469_310_105_683, 0.478_628_670_499_366_5), (-0.538_469_310_105_683, 0.478_628_670_499_366_5), (0.906_179_845_938_664, 0.236_926_885_056_189_1), (-0.906_179_845_938_664, 0.236_926_885_056_189_1)];
    let mut sum = 0.0;
    for w in cuts.windows(2) {
        let panels = 400;
        let h = (w[1] - w[0]) / f64::from(panels);
        if h <= 0.0 { continue; }
        for k in 0..panels {
            let mid = w[0] + h * (f64::from(k) + 0.5);
            for (x, wt) in nodes {
                let y = mid + 0.5 * h * x;
                sum += 0.5 * h * wt * slice(placed, y, radius(y));
            }
        }
    }
    sum
}

fn kind(why: &BooleanError) -> String {
    let text = format!("{why:?}");
    text.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("").to_string()
}

/// The four operations' lines: built with its volume and whether it is
/// what is owed, or the refusal's kind.
fn report(label: &str, [a, b]: [AtRestBody<f64>; 2], (solid, overlap): (f64, f64), tol: Tol) {
    let block = SIDE * SIDE * LENGTH;
    let owed = [solid + block - overlap, solid - overlap, block - overlap, overlap];
    let got = [topo::union(&a, &b, tol), topo::subtract(&a, &b, tol), topo::subtract(&b, &a, tol), topo::intersect(&a, &b, tol)];
    for ((got, owed), op) in got.into_iter().zip(owed).zip(["union", "solid-block", "block-solid", "common"]) {
        let line = match got {
            Ok(BooleanResult::Empty) => format!("built 0 owed {owed:.9} {}", if owed.abs() < 2e-6 { "ok" } else { "WRONG" }),
            Ok(BooleanResult::Body(got)) => {
                match topo::mass_properties(&got.body, tol, topo::test_support::resolution(1e-6)).ok().and_then(|m| m.met().ok().map(|m| m.volume)) {
                    Some(volume) => format!("built {volume:.9} owed {owed:.9} {}", if (volume - owed).abs() < 2e-6 { "ok" } else { "WRONG" }),
                    None => "built unmeasured".to_string(),
                }
            }
            Err(why) => { let text = format!("{why:?}").replace('\n', " "); format!("refused {} :: {}", kind(&why), text.chars().take(420).collect::<String>()) }
        };
        println!("ROW {label} {op} {line}");
    }
}

// ---- the rim, the lane's bodies

#[derive(Clone, Copy, Debug)]
struct Stand { lean: f64, past: f64, sine: f64, yaw: f64, over: f64, turn: u8 }

fn placed(at: Stand) -> Placed {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    let (sin, cos) = at.lean.sin_cos();
    let (down, out) = (Vec3::new(sin, -cos, 0.0), Vec3::new(cos, sin, 0.0));
    let run = 0.5 * zero / at.sine;
    let end = Point3::new(1.0, 0.0, 0.0) + down * (at.past * run) + out * (at.over * zero);
    let along = (down * at.yaw.cos() + Vec3::unit_z() * at.yaw.sin()).normalize();
    let d = (along + out * (at.sine * at.over.signum())).normalize();
    let y = d.cross(out).normalize();
    let x = y.cross(d);
    let turn = f64::from(at.turn) * core::f64::consts::FRAC_PI_2 + 0.4;
    let u = x * turn.cos() + y * turn.sin();
    (u, d.cross(u), d, end)
}

#[test]
fn probe_delta_rim() {
    let tol = Tol::witness();
    let part: usize = std::env::var("PROBE_PART").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let parts: usize = std::env::var("PROBE_PARTS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let mut i = 0;
    for lean in [0.2, 0.7] {
        for past in [0.0, 1.0, 3.0] {
            for sine in [1e-3, 1e-2, 0.1] {
                for yaw in [0.0, 0.3] {
                    for over in [0.5, -0.5] {
                        for turn in 0..4u8 {
                            i += 1;
                            if i % parts != part { continue; }
                            let at = Stand { lean, past, sine, yaw, over, turn };
                            let p = placed(at);
                            let top = 1.0 - lean.tan();
                            let solid = core::f64::consts::PI / 3.0 * (1.0 + top + top * top);
                            let overlap = overlap(p, |y| 1.0 - y * lean.tan(), (0.0, 1.0));
                            let frustum = turned(&[(0.0, 0.0), (1.0, 0.0), (top, 1.0), (0.0, 1.0)], tol);
                            let label = format!("rim lean={lean} past={past} sine={sine} yaw={yaw} over={over} turn={turn}");
                            report(&label, [frustum, block(p, tol)], (solid, overlap), tol);
                        }
                    }
                }
            }
        }
    }
}

// ---- the apex: a cone of radius 1 at `y = 0`, its apex at `(0, H, 0)`

#[test]
fn probe_delta_apex() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    let part: usize = std::env::var("PROBE_PART").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let parts: usize = std::env::var("PROBE_PARTS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let mut i = 0;
    for lean in [0.7f64, 0.2] {
        let high = 1.0 / lean.tan();
        let apex = Point3::new(0.0, high, 0.0);
        let (sin, cos) = lean.sin_cos();
        // Up the ruling to the apex, and the wall's outward normal.
        let (up, out) = (Vec3::new(-sin, cos, 0.0), Vec3::new(cos, sin, 0.0));
        for tilt in [0.01f64, -0.01, 0.1, -0.3] {
            for way in [1.0, -1.0] {
                for aside in [0.0, 0.5, 30.0] {
                    for past in [0.0, 0.9, 50.0, 500.0, 5000.0] {
                        for turn in [0u8, 2] {
                            i += 1;
                            if i % parts != part { continue; }
                            let d = (up * tilt.cos() + out * tilt.sin()) * way;
                            let y = d.cross(Vec3::unit_z()).normalize();
                            let x = y.cross(d);
                            let end = apex + d * (past * zero) + Vec3::unit_z() * (aside * zero);
                            let angle = f64::from(turn) * core::f64::consts::FRAC_PI_2 + 0.4;
                            let u = x * angle.cos() + y * angle.sin();
                            let p = (u, d.cross(u), d, end);
                            let solid = core::f64::consts::PI / 3.0 * high;
                            let overlap = overlap(p, |y| (high - y) * lean.tan(), (0.0, high));
                            let cone = turned(&[(0.0, 0.0), (1.0, 0.0), (0.0, high)], tol);
                            let label = format!("apex lean={lean} tilt={tilt} way={way} aside={aside} past={past} turn={turn}");
                            report(&label, [cone, block(p, tol)], (solid, overlap), tol);
                        }
                    }
                }
            }
        }
    }
}

// ---- D3 on bodies: the block's edge ending in the band's gap off the wall
// (2 or 5 zero bands in or out), at the rim and half way up the wall

#[test]
fn probe_delta_gap() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    for lean in [0.2, 0.7] {
        for up in [0.0, 0.5] {
            for sine in [1e-2, 0.1] {
                for yaw in [0.0, 0.3] {
                    for over in [0.5, 2.0, 5.0, -0.5, -2.0, -5.0] {
                        for turn in [0u8, 1, 2, 3] {
                            // `past` in runs: `up` metres back up the wall.
                            let past = -up / (0.5 * zero / sine);
                            let at = Stand { lean, past, sine, yaw, over, turn };
                            let p = placed(at);
                            let top = 1.0 - lean.tan();
                            let solid = core::f64::consts::PI / 3.0 * (1.0 + top + top * top);
                            let overlap = overlap(p, |y| 1.0 - y * lean.tan(), (0.0, 1.0));
                            let frustum = turned(&[(0.0, 0.0), (1.0, 0.0), (top, 1.0), (0.0, 1.0)], tol);
                            let label = format!("gap lean={lean} up={up} sine={sine} yaw={yaw} over={over} turn={turn}");
                            report(&label, [frustum, block(p, tol)], (solid, overlap), tol);
                        }
                    }
                }
            }
        }
    }
}
