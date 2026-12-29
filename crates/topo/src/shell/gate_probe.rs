//! Review probe of PR 12078: the cut of a face with a spline side, read
//! against a dense walk of the side. A cut that leaves out a stretch of the
//! line that the face covers is a crossing the gate can miss.
use super::{ArcPiece, BoundaryEdge, EdgeArc, MovedWall};
use crate::entity::{EdgeKey, FaceKey, SolidKey, VertexKey};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
struct Rng(u64);
impl Rng {
    fn from_seed(s: u64) -> Self { Rng(s.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1) }
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) }
    fn below(&mut self, n: usize) -> usize { ((self.next() >> 11) % n as u64) as usize }
    fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64) }
}

fn net(rng: &mut Rng, kind: usize) -> Option<geom::NurbsCurve3<f64>> {
    let (degree, n, spread, w) = match kind {
        0 => (1 + rng.below(3), 0, 1.0, 0.0),
        1 => (2, 0, 1.0, 1.0),  // weights over two decades
        2 => (2, 1, 1.0, 1.6),  // one hard rational span
        _ => (2, 0, 1.0, 0.3),
    };
    let n = if n == 1 { 3 } else { degree + 1 + rng.below(5) };
    let mut interior: Vec<f64> = (0..n - degree - 1).map(|_| rng.range(0.05, 0.95)).collect();
    interior.sort_by(f64::total_cmp);
    let mut knots = vec![0.0; degree + 1];
    knots.extend(interior);
    knots.extend(vec![1.0; degree + 1]);
    // `kind 3`: control points at distances that grow, a fast end and a slow one
    let control: Vec<_> = (0..n)
        .map(|i| {
            let s = if kind == 3 { 10f64.powf(-3.0 + 3.0 * i as f64 / (n - 1) as f64) } else { spread };
            Point3::new(s * rng.range(-1.0, 1.0), s * rng.range(-1.0, 1.0), 0.0)
        })
        .collect();
    let weights = (0..n).map(|_| 10f64.powf(rng.range(-w, w))).collect();
    let kv = geom_core::spline::KnotVector::clamped(knots, degree).ok()?;
    geom::NurbsCurve3::new(kv, control, weights).ok()
}

pub fn a_cut_holds_every_stretch_of_the_line_that_the_face_covers() {
    let mut rng = Rng::from_seed(0x12078 + std::env::var("R12078_SEED").ok().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0));
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = Tol::witness().eps();
    let mut keys = slotmap::SlotMap::<VertexKey, ()>::with_key();
    let (va, vb) = (keys.insert(()), keys.insert(()));
    let mut ek = slotmap::SlotMap::<EdgeKey, ()>::with_key();
    let (e0, e1) = (ek.insert(()), ek.insert(()));
    let (mut read, mut undecided, mut missed, mut wide) = (0, 0, 0, 0);
    let mut worst = 0.0f64;
    let mut spent = std::time::Duration::ZERO;
    let mut excess = vec![];
    for i in 0..4000 {
        let kind = rng.below(4);
        let Some(n) = net(&mut rng, kind) else { continue };
        let hull = geom::cover::Cover::net(n.control().to_vec()).map(|x| x.ball());
        let c = geom::Curve3::Nurbs(std::sync::Arc::new(n));
        const N: usize = 20_000;
        let walk: Vec<_> = (0..=N).map(|k| c.eval(k as f64 / N as f64)).collect();
        let (a, b) = (walk[0], walk[N]);
        if (a - b).norm() < 1e-4 { continue; }
        // The line: through two points of the side, or a hair inside a tangent.
        let k = 1 + rng.below(N - 1);
        let (origin, dir) = match rng.below(3) {
            0 => (walk[k], walk[rng.below(N)] - walk[k]),
            1 => (a, walk[k] - a), // through the corner
            _ => {
                let t = walk[k] - walk[k - 1];
                let m = Vec3::new(-t.y, t.x, 0.0).normalize();
                let bend = (walk[(k + 40).min(N)] - walk[k]).dot(m);
                (walk[k] + m * (bend.signum() * 10f64.powf(rng.range(-7.5, -2.0))), t)
            }
        };
        if dir.norm() < 1e-9 { continue; }
        let line = geom::Line { origin, dir: UnitVec3::along(dir) };
        let m = Vec3::unit_z().cross(line.dir.get());
        let speed = geom::carrier_speed::speed_sup(&c);
        let wall = MovedWall::<f64> {
            face: FaceKey::default(), solid: SolidKey::default(), origin: Point3::origin(), normal: Vec3::unit_z(),
            edges: vec![
                BoundaryEdge { edge: e0, start: (va, a), end: (vb, b), curve: EdgeArc::Arc(ArcPiece::along(&c, speed, hull, (0.0, 1.0), true)) },
                BoundaryEdge { edge: e1, start: (vb, b), end: (va, a), curve: EdgeArc::Line },
            ],
            vertices: vec![va, vb], lo: a, hi: b,
        };
        let t0 = std::time::Instant::now();
        let got = wall.cut(line, band);
        spent += t0.elapsed();
        let Ok(got) = got else { undecided += 1; continue };
        read += 1;
        // The truth: the crossings of the walk, by parity.
        let side = |p: Point3<f64>| (p - line.origin).dot(m);
        let mut at = vec![];
        for q in walk.windows(2).chain(std::iter::once(&[b, a][..])) {
            let (s, t) = (side(q[0]), side(q[1]));
            if (s > 0.0) != (t > 0.0) { at.push(line.height(q[0] + (q[1] - q[0]) * (s / (s - t)))); }
        }
        at.sort_by(f64::total_cmp);
        if at.len() % 2 == 1 { continue; }
        let slack = 4.0 * eps + 1e-8; // the walk's own chords
        let mut set: Vec<(f64, f64)> = got.iter().map(|&(x, y)| (x.min(y), x.max(y))).collect();
        set.sort_by(|x, y| x.0.total_cmp(&y.0));
        let held = |x: f64| set.iter().any(|&(lo, hi)| lo - slack <= x && x <= hi + slack);
        for p in at.chunks_exact(2) {
            let w = p[1] - p[0];
            if w < 4.0 * slack { continue; }
            for j in 0..=40 {
                let x = p[0] + w * (j as f64 / 40.0);
                if !held(x) {
                    missed += 1;
                    worst = worst.max((x - p[0]).min(p[1] - x));
                    if missed < 12 { println!("MISS #{i} kind {kind}: at {x} of {p:?}, set {:?}", &set[..set.len().min(4)]); }
                    break;
                }
            }
        }
        // How far the set runs past the truth.
        let past = set.iter().map(|&(lo, hi)| [lo, hi].into_iter().map(|x| {
            let near = at.chunks_exact(2).map(|p| (p[0] - x).max(x - p[1]).max(0.0)).fold(f64::INFINITY, f64::min);
            near
        }).fold(0.0, f64::max)).fold(0.0, f64::max);
        if past.is_finite() { excess.push(past); if past > 100.0 * eps { wide += 1; } }
    }
    excess.sort_by(f64::total_cmp);
    let q = |f: f64| excess.get((f * (excess.len().max(1) - 1) as f64) as usize).copied().unwrap_or(0.0);
    println!("GATE mut={:?} eps {eps:e}: read {read} undecided {undecided} missed {missed} worst {worst:e} past-100eps {wide} excess p50 {:e} p90 {:e} p99 {:e} time {:?}", std::env::var("R12078_MUT").unwrap_or_default(), q(0.5), q(0.9), q(0.99), spent);
    assert_eq!(missed, 0);
    assert!(read > 1000);
}
