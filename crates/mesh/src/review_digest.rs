//! Review probe: a digest of spheres' meshes, run at the base and at the head.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::disallowed_methods)]
use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;

#[test]
fn rd_spheres() {
    let tol = Tol::witness();
    let mut rng = test_utils::fuzz::Rng::from_seed(77);
    let (mut h, mut n, mut tris, mut refused, mut cut) = (0xcbf29ce484222325u64, 0, 0, 0, 0);
    let mut eat = |x: u64| { h = (h ^ x).wrapping_mul(0x100000001b3); h ^= h >> 29; };
    for k in 0..60 {
        let mut l = [rng.range(-FRAC_PI_2, FRAC_PI_2), rng.range(-FRAC_PI_2, FRAC_PI_2)];
        l.sort_by(f64::total_cmp);
        let (lo, hi) = match k % 3 { 0 => (-FRAC_PI_2, FRAC_PI_2), 1 => (l[0], FRAC_PI_2), _ => (l[0], (l[0] + 0.1).max(l[1]).min(1.5)) };
        if hi - lo < 0.02 { continue }
        let r = rng.log_uniform(1e-2, 1e2);
        let at = |v: f64| Point2::new(r * v.cos(), r * v.sin());
        let bulge = ((hi - lo) / 4.0).tan();
        let mut vs = vec![];
        if lo > -FRAC_PI_2 { vs.push((Point2::new(0.0, r * lo.sin()), 0.0)); vs.push((at(lo), bulge)); } else { vs.push((Point2::new(0.0, -r), bulge)); }
        if hi < FRAC_PI_2 { vs.push((at(hi), 0.0)); vs.push((Point2::new(0.0, r * hi.sin()), 0.0)); } else { vs.push((Point2::new(0.0, r), 0.0)); }
        let rev = if k % 2 == 0 { Revolution::Full } else { Revolution::Partial(rng.range(0.1, 6.0)) };
        let b = revolved_about_y(vs, rev, tol);
        let ax = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)).normalize();
        let mut b = topo::test_support::finished("b", topo::transform_rigid(&b, &geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(), ax, 1.0), tol)).unwrap(), tol);
        if k % 4 == 0 {
            // an oblique cut: a tilted circle
            let c = sweep::test_support::brick::<f64>((-5.0 * r, 5.0 * r), (-5.0 * r, 5.0 * r), (0.3 * r, 5.0 * r), tol);
            if let Ok(x) = topo::boolean_op_with(topo::BooleanOp::Subtract, &b, &topo::test_support::finished("c", c, tol), topo::SweepStrategy::Realized, tol) { if let Some(x) = x.body() { b = x.body.clone(); cut += 1; } }
        }
        for part in [0.2, 0.03, 2e-3] {
            match crate::tessellate(&b, part * r, tol) {
                Ok(m) => { n += 1; for p in &m.positions { eat(p.x.to_bits()); eat(p.y.to_bits()); eat(p.z.to_bits()); } for q in &m.patches { for t in &q.triangles { tris += 1; for &i in t { eat(i as u64); } } } }
                Err(_) => { refused += 1; eat(1); }
            }
        }
    }
    eprintln!("== spheres: {h:016x} over {n} meshes, {tris} triangles, {refused} refused, {cut} cut");
}
