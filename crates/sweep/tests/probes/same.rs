//! Drafts of plane walls alone, printed whole: run at the base and at the head and compared.
use crate::common::*;
use crate::draft_curved_neighbours::{bar, with};
use core::hash::{Hash, Hasher};
fn hash(s: &str) -> u64 { let mut h = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut h); h.finish() }
#[test] fn plane_drafts() {
    let mut rng = test_utils::fuzz::Rng::from_seed(5);
    for k in 0..120 {
        let n = 3 + rng.below(5); let turn = rng.range(0.0, 6.28);
        let pts: Loop = (0..n).map(|i| { let a = turn + 6.283185 * (i as f64 + rng.range(-0.2, 0.2)) / n as f64; let r = rng.range(1.0, 2.0); (r * a.cos(), r * a.sin(), 0.0) }).collect();
        let mut b = prism::<f64>(&[pts], (0., 2.));
        let hole = rng.below(3); let (x, h, r) = (rng.range(-0.2, 0.2), rng.range(0.7, 1.3), rng.range(0.05, 0.3));
        if hole == 1 { b = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| less(b.clone(), bar([x, -3., h], [x, 3., h], r)))) { Ok(b) => b, Err(_) => continue }; }
        if hole == 2 { b = less(b, bar([x, x, -1.], [x, x, 3.], r)); }
        let op = at_rest(b); let w: Vec<FaceKey> = crate::draft_plane_walls::upright(&op);
        let mut d = crate::draft_plane_walls::from_level::<f64>(rng.range(0., 2.), rng.range(-12., 12.) * DEG);
        if rng.below(2) == 0 { d.neutral.normal = UnitVec3::squared(Vec3::new(rng.range(-0.2, 0.2), rng.range(-0.2, 0.2), 1.0)); }
        let w = if rng.below(2) == 0 { w[..1 + rng.below(w.len())].to_vec() } else { w };
        match draft_faces(&op, &w, d, tol()) { Ok(o) => println!("SAME {k} ok {:x}", hash(&snapshot::<f64>(&o.body))), Err(e) => println!("SAME {k} {e}") }
    }
}
