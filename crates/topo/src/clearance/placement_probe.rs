//! REVIEW PROBE (placement review): the part reading's `Clear` beside a
//! plane face against a brute-force distance to the face, on a holed
//! face and on a tilted L-shaped one.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::injective::near_run::{Keyed, PartAt};
use geom_core::Tol;

struct Scene {
    to_world: Box<dyn Fn([f64; 3]) -> [f64; 3]>,
    loops: Vec<Vec<[f64; 2]>>,
}

fn seg2(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let dd = dx * dx + dy * dy;
    let t = if dd > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / dd).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

impl Scene {
    fn edges(&self) -> Vec<([f64; 2], [f64; 2])> {
        let mut out = Vec::new();
        for l in &self.loops {
            for i in 0..l.len() {
                out.push((l[i], l[(i + 1) % l.len()]));
            }
        }
        out
    }
    fn inside(&self, p: [f64; 2]) -> bool {
        let mut odd = false;
        for (a, b) in self.edges() {
            if (a[1] > p[1]) != (b[1] > p[1]) {
                let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if x > p[0] {
                    odd = !odd;
                }
            }
        }
        odd
    }
    fn dist(&self, p: [f64; 3]) -> f64 {
        let q = [p[0], p[1]];
        if self.inside(q) {
            return p[2].abs();
        }
        let bd = self
            .edges()
            .iter()
            .map(|&(a, b)| seg2(q, a, b))
            .fold(f64::INFINITY, f64::min);
        bd.hypot(p[2])
    }
    /// The least sampled distance of the segment `a..z` to the face, and
    /// whether every sampled foot is off the face.
    fn seg_dist(&self, a: [f64; 3], z: [f64; 3]) -> (f64, bool) {
        let n = 4000;
        let (mut least, mut off) = (f64::INFINITY, true);
        for k in 0..=n {
            let t = k as f64 / n as f64;
            let p = [0, 1, 2].map(|i| a[i] + t * (z[i] - a[i]));
            least = least.min(self.dist(p));
            off &= !self.inside([p[0], p[1]]);
        }
        (least, off)
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn sym(&mut self) -> f64 {
        2.0 * self.next() - 1.0
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        (lo.ln() + self.next() * (hi.ln() - lo.ln())).exp()
    }
}

fn verts(body: &Body<f64>, f: FaceKey) -> Vec<[f64; 3]> {
    let view = body.face(f).unwrap();
    view.boundary()
        .map(|m| {
            let p = body.member_point(&m);
            [p.x, p.y, p.z]
        })
        .collect()
}

/// Reads `n` random straight parts (and points) beside `y_face`, and
/// returns (read, clear, cleared by projection, clear with every foot
/// off, wrong clears).
fn fuzz(
    what: &str,
    body: &Body<f64>,
    y_face: FaceKey,
    scene: &Scene,
    seed: u64,
    n: usize,
) -> (usize, usize, u32, usize, Vec<String>) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let b = band.escalate();
    let x_face = body.faces().map(|(k, _)| k).find(|&k| k != y_face).unwrap();
    let x = match window_of(body, x_face, Which::First, None) {
        Ok(w) => w,
        Err(_) => panic!("{what}: x window"),
    };
    let y = match window_of(body, y_face, Which::Second, None) {
        Ok(w) => w,
        Err(_) => panic!("{what}: y window"),
    };
    let mut memo = RegionMemo::at(band);
    let mut locals = LocalMemo::default();
    let mut read = |of: &FaceRead<'_>, ask: RegionAsk| {
        let w = if of.side_b { &y } else { &x };
        match ask {
            RegionAsk::Cell(cell) => RegionAnswer::Cell(memo.ask(of.side_b, 0, w, cell)),
            RegionAsk::Station(uv) => RegionAnswer::Station(memo.station(of.side_b, 0, w, uv)),
            RegionAsk::Near(near, uv) => RegionAnswer::Cell(memo.near(of.side_b, 0, w, &near, uv)),
            RegionAsk::Part(cell, enc, band) => {
                RegionAnswer::Part(part_gap(&mut locals, (of.side_b, 0), w, cell, enc, band))
            }
        }
    };
    let mut regions = Regions { read: &mut read };
    let ky = Keyed::of(&y.boundary);
    let fy = y.face_read(true);
    let edges = scene.edges();
    let mut rng = Rng(seed);
    let at = |x: f64| Interval::from_bounds(x, x);
    let (mut clear, mut clear_off, mut wrong) = (0usize, 0usize, Vec::new());
    let before = part_distance::PROJ_CLEARS.with(|c| c.get());
    for i in 0..n {
        let kind = i % 6;
        let (ea, eb) = edges[(rng.next() * edges.len() as f64) as usize % edges.len()];
        let (tx, ty) = (eb[0] - ea[0], eb[1] - ea[1]);
        let el = tx.hypot(ty);
        let (tx, ty) = (tx / el, ty / el);
        let (nx, ny) = (-ty, tx);
        let s = 0.05 + 0.9 * rng.next();
        let side = if rng.next() < 0.75 { 1.0 } else { -1.0 };
        // A wide spread of in-plane offsets about the band.
        let d = side
            * b
            * match i % 4 {
                0 => 0.9 + 0.2 * rng.next(),
                1 => 0.2 + 2.5 * rng.next(),
                2 => 1.0 + rng.log(1e-6, 1.0),
                _ => rng.log(1.0, 1e5),
            };
        let q = [ea[0] + s * el * tx + d * nx, ea[1] + s * el * ty + d * ny];
        let h = |r: &mut Rng| match (r.next() * 4.0) as u32 {
            0 => 0.0,
            1 => b * 1.5 * r.sym(),
            2 => b * 0.3 * r.sym(),
            _ => b * r.log(1e-3, 30.0) * r.sym().signum(),
        };
        let (a, z): ([f64; 3], [f64; 3]) = match kind {
            // Parallel to the edge.
            0 => {
                let l = rng.log(1e-7, 0.4 * el) * rng.sym().signum();
                ([q[0], q[1], h(&mut rng)], [q[0] + l * tx, q[1] + l * ty, h(&mut rng)])
            }
            // Square to the plane.
            1 => {
                let z0 = h(&mut rng);
                ([q[0], q[1], z0], [q[0], q[1], z0 + rng.log(1e-9, 0.5) * rng.sym().signum()])
            }
            // A point.
            2 => {
                let p = [q[0], q[1], h(&mut rng)];
                (p, p)
            }
            // Oblique, any length.
            3 => {
                let l = rng.log(1e-8, 0.5);
                let (cx, cy) = (rng.sym(), rng.sym());
                let c = cx.hypot(cy).max(1e-3);
                (
                    [q[0], q[1], h(&mut rng)],
                    [q[0] + l * cx / c, q[1] + l * cy / c, h(&mut rng) + l * 0.1 * rng.sym()],
                )
            }
            // Beside a corner.
            4 => {
                let r = b * (0.5 + 2.5 * rng.next());
                let ang = 6.3 * rng.next();
                let p = [ea[0] + r * ang.cos(), ea[1] + r * ang.sin()];
                let l = rng.log(1e-8, 0.3);
                let ang2 = 6.3 * rng.next();
                (
                    [p[0], p[1], h(&mut rng)],
                    [p[0] + l * ang2.cos(), p[1] + l * ang2.sin(), h(&mut rng)],
                )
            }
            // Leaving outward, nearly square to the edge.
            _ => {
                let l = rng.log(1e-6, 0.3) * side;
                let lean = 0.3 * rng.sym();
                (
                    [q[0], q[1], h(&mut rng)],
                    [q[0] + l * (nx + lean * tx), q[1] + l * (ny + lean * ty), h(&mut rng)],
                )
            }
        };
        let (wa, wz) = ((scene.to_world)(a), (scene.to_world)(z));
        let p = |q: [f64; 3]| Point3::new(at(q[0]), at(q[1]), at(q[2]));
        let got = if kind == 2 {
            part_distance::read_to_face(
                &PartAt::Point(p(wa)),
                &fy,
                &ky,
                &mut regions,
                band,
                part_distance::STALL_CUTS,
            )
        } else {
            let (dir, len) = geom_core::UnitVec3::chord(p(wz) - p(wa));
            let line = geom::Curve3::line(p(wa), dir);
            part_distance::read_to_face(
                &PartAt::Edge(&line, (at(0.0), len)),
                &fy,
                &ky,
                &mut regions,
                band,
                part_distance::STALL_CUTS,
            )
        };
        let (least, off) = scene.seg_dist(a, z);
        if matches!(got, part_distance::Read::Clear) {
            clear += 1;
            if off {
                clear_off += 1;
            }
            if least < b * (1.0 - 1e-6) {
                wrong.push(format!(
                    "{what} #{i} kind {kind}: Clear at a sampled {least:e} (band {b:e}), feet off {off}: {a:?} .. {z:?}"
                ));
            }
        }
    }
    let by_projection = part_distance::PROJ_CLEARS.with(|c| c.get()) - before;
    eprintln!(
        "PROBE {what}: read {n}, clear {clear}, by projection {by_projection}, clear with feet off {clear_off}, wrong {}",
        wrong.len()
    );
    (n, clear, by_projection, clear_off, wrong)
}

fn holed(described: bool) -> (Body<f64>, FaceKey, Scene) {
    let tol = Tol::witness();
    let mut body = crate::test_support_fixtures::holed_block::<f64>(4.0, &[1.0, 2.6], tol);
    if described {
        crate::test_support_fixtures::describe_as_intersections(&mut body, tol);
    }
    let top = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            let v = verts(&body, k);
            v.len() >= 12 && v.iter().all(|p| (p[2] - 2.0).abs() < 1e-12)
        })
        .next()
        .expect("the holed top");
    let sq = |x0: f64, x1: f64, y0: f64, y1: f64| vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    let scene = Scene {
        to_world: Box::new(|p| [p[0], p[1], p[2] + 2.0]),
        loops: vec![
            sq(0.0, 4.0, 0.0, 2.0),
            sq(0.5, 1.5, 0.5, 1.5),
            sq(2.1, 3.1, 0.5, 1.5),
        ],
    };
    (body, top, scene)
}

#[test]
fn probe_no_part_beside_a_holed_plane_face_clears_within_the_band() {
    for described in [true, false] {
        let (body, top, scene) = holed(described);
        let what = if described { "holed, described" } else { "holed, scaffold" };
        let (_, _, by_projection, _, wrong) = fuzz(what, &body, top, &scene, 0x9E37_79B9_7F4A_7C15, 1800);
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(by_projection > 50, "{what}: the projection reading is exercised: {by_projection}");
    }
}

#[test]
fn probe_no_part_beside_a_tilted_ell_cap_clears_within_the_band() {
    use crate::test_support_meeting::{ell, poses, posed_prism};
    let tol = Tol::witness();
    for (k, pose) in poses().into_iter().enumerate() {
        let h = ell();
        let finished = posed_prism(&h, &pose, tol);
        let body: &Body<f64> = &finished;
        let [o, u, v, n] = h.frame();
        let len = h.length;
        let label = pose.label;
        let to_world = move |p: [f64; 3]| {
            let w = pose.at([0, 1, 2].map(|i| o[i] + p[0] * u[i] + p[1] * v[i] + (p[2] + len) * n[i]));
            [w.x, w.y, w.z]
        };
        let profile: Vec<[f64; 2]> = h.profile().iter().map(|&(x, y)| [x, y]).collect();
        let tops: Vec<[f64; 3]> = profile.iter().map(|q| to_world([q[0], q[1], 0.0])).collect();
        let near = |p: &[f64; 3]| {
            tops.iter().any(|t| (0..3).map(|i| (p[i] - t[i]).powi(2)).sum::<f64>().sqrt() < 1e-9)
        };
        let cap = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                let vs = verts(body, f);
                vs.len() == profile.len() && vs.iter().all(near)
            })
            .expect("the cap");
        let scene = Scene {
            to_world: Box::new(to_world),
            loops: vec![profile],
        };
        let what = format!("ell cap, pose {k} {label}");
        let (_, _, by_projection, _, wrong) = fuzz(&what, body, cap, &scene, 0xD1B5_4A32_D192_ED03 + k as u64, 900);
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(by_projection > 20, "{what}: the projection reading is exercised: {by_projection}");
    }
}
