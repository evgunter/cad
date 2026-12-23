//! REVIEW PROBE: torus faces trimmed by marched edges, placed under main's
//! plane and under the square surface, station by station.
#![allow(warnings, clippy::all)]
mod revolve_common;
use geom_core::Point2;
use profile::{ProfileLoop, RawLoop};
use sweep::ExtrudeSide;
use sweep::test_support::finished;
use topo::{Body, BooleanError, BooleanResult};
use geom_brep::curve_pair::on_surface::MUTANT;
use geom_core::{Band, Point3, Tol, Vec3};
use revolve_common::{axis_y, validated};
use sweep::{Revolution, revolve};
use topo::FaceContainment;

static OTHER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.unit() }
}

#[test]
fn placements_on_built_torus_faces() {
    let tol = Tol::witness();
    let donut = revolve(&validated(vec![revolve_common::donut_profile()]), axis_y(), Revolution::Full, tol).unwrap().body;
    let seed: u64 = std::env::var("PROBE_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let secs: u64 = std::env::var("PROBE_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(45);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let tallies: Vec<_> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..4u64).map(|k| { let donut = &donut; s.spawn(move || run(donut, Rng(seed * 100 + k), end)) }).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut sum = [0usize; 12];
    for t in tallies { for i in 0..12 { sum[i] += t[i]; } }
    println!("BUILT rods {} bodies {} faces with splines {} (spline edges {}) stations {}", sum[0], sum[1], sum[2], sum[3], sum[4]);
    println!("BUILT out of this face, in the kept part {}", OTHER.load(std::sync::atomic::Ordering::Relaxed));
    println!("BUILT head right {} wrong {} none {} | main right {} wrong {} none {} | differ {}", sum[5], sum[6], sum[7], sum[8], sum[9], sum[10], sum[11]);
}

fn run(donut: &topo::Body<f64>, mut r: Rng, end: std::time::Instant) -> [usize; 12] {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut n = [0usize; 12];
    while std::time::Instant::now() < end {
        n[0] += 1;
        let (th, ph, s) = (r.of(0.0, 6.28), r.of(0.0, 6.28), 0.45 * r.unit().sqrt());
        let rho = 2.0 + s * ph.cos();
        let p = Point3::new(rho * th.cos(), s * ph.sin(), rho * th.sin());
        // Half the rods near square to the axis, so their edges run by a crest.
        let z = r.of(-1.0, 1.0);
        let az = r.of(0.0, 6.28);
        let q = (1.0 - z * z).sqrt();
        let d = Vec3::new(q * az.cos(), z, q * az.sin());
        if d.cross(Vec3::new(0.0, 1.0, 0.0)).norm() < 0.05 { continue; }
        let w = r.of(0.02, 0.4);
        let rod = framed_bar(p, d, -4.0, 4.0, w);
        let u = d.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
        let v = d.cross(u);
        let gap = |x: Point3<f64>| { let g = x - p; w / 2.0 - g.dot(u).abs().max(g.dot(v).abs()) };
        for (op, got) in subtract_both_orders_and_intersect(donut, &rod) {
            if std::time::Instant::now() > end { break; }
            let Ok(got) = got else { continue };
            let Some(held) = got.body() else { continue };
            n[1] += 1;
            let body: &topo::Body<f64> = &held.body;
            for face in topo::query::all_faces(body) {
                let Ok(surface) = body.face_surface(face) else { continue };
                let geom::Surface::Torus { .. } = surface else { continue };
                let splines = topo::query::all_faces(body).into_iter()
                    .flat_map(|g| topo::query::edges_between(body, face, g).unwrap_or_default())
                    .filter(|&e| topo::query::edge_carrier_kind(body, e) == Some(geom::CurveKind::Nurbs)).count();
                if splines == 0 { continue; }
                n[2] += 1;
                n[3] += splines;
                for i in 0..60 {
                    let vv = match i % 4 {
                        0 => 1.570_796_326_794_896_6 * if i % 8 == 0 { 1.0 } else { -1.0 } + 10f64.powf(r.of(-8.0, -1.0)) * (r.unit() - 0.5),
                        1 => (if i % 8 == 1 { 0.0 } else { 3.141592653589793 }) + 10f64.powf(r.of(-8.0, -1.0)) * (r.unit() - 0.5),
                        _ => r.of(-3.14, 3.14),
                    };
                    // Toward the rod: the azimuths it meets, by rejection.
                    let mut uu = r.of(-3.14, 3.14);
                    if i % 3 != 0 {
                        for _ in 0..400 {
                            let x = r.of(-3.14, 3.14);
                            if gap(surface.eval(x, vv)).abs() < 0.03 { uu = x; break; }
                        }
                    }
                    let x = surface.eval(uu, vv);
                    let g = gap(x);
                    if g.abs() < 2e-7 { continue; }
                    let in_rod = g > 0.0;
                    // The torus face kept: outside the rod for A∖B, inside for ∩ and B∖A.
                    let want = (op == "A ∖ B") != in_rod;
                    n[4] += 1;
                    let mut got = [None; 2];
                    for m in [0u32, 1] {
                        MUTANT.with(|c| c.set(m));
                        got[m as usize] = topo::test_support::face_holds(body, face, x, band).ok().flatten();
                        let at = 5 + 3 * m as usize;
                        match got[m as usize] {
                            Some(FaceContainment::In) => n[at + usize::from(!want)] += 1,
                            // Out where the point is in the kept part: another face of it holds it.
                            Some(FaceContainment::Out) => { n[at] += 1; if want && m == 0 { n[0] += 0; OTHER.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
                            _ => n[at + 2] += 1,
                        }
                    }
                    MUTANT.with(|c| c.set(0));
                    if got[0] != got[1] { n[11] += 1; if n[11] < 4 { println!("DIFFER {op} v {vv:e} gap {g:e} head {:?} main {:?} want in {want}", got[0], got[1]); } }
                }
            }
        }
    }
    n
}
pub fn framed_bar(o: Point3<f64>, d: geom_core::Vec3<f64>, t0: f64, t1: f64, w: f64) -> Body<f64> {
    use geom_core::{Affine3, Mat3, Vec3};
    let d = d.normalize();
    let u = d.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
    let v = d.cross(u);
    let h = w / 2.0;
    let lp = ProfileLoop::polygon([
        Point2::new(-h, -h),
        Point2::new(h, -h),
        Point2::new(h, h),
        Point2::new(-h, h),
    ]);
    let start = o + d * t0;
    let plane = profile::SketchPlane::from_frame(geom_core::test_support::rigid(
        &Affine3::from_parts(Mat3::from_cols(u, v, d), start - Point3::origin()),
        geom_core::Tol::witness(),
    ));
    let vp = profile::Profile::new(plane, vec![lp])
        .validate(Tol::witness())
        .expect("the framed bar's profile validates");
    sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: t1 - t0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the framed bar extrudes")
    .body
    .into_body()
}
pub fn subtract_both_orders_and_intersect(
    a: &Body<f64>,
    b: &Body<f64>,
) -> [(&'static str, Result<BooleanResult<f64>, BooleanError>); 3] {
    let tol = Tol::witness();
    let a = &finished("operand A", a.clone(), tol);
    let b = &finished("operand B", b.clone(), tol);
    [
        ("A ∖ B", topo::subtract(a, b, tol)),
        ("B ∖ A", topo::subtract(b, a, tol)),
        ("A ∩ B", topo::intersect(a, b, tol)),
    ]
}
