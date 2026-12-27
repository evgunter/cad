use crate::*;
fn signed_perm(r: &mut Rng) -> [V; 3] {
    let mut p = [0usize, 1, 2];
    for k in (1..3).rev() { p.swap(k, r.below(k as u64 + 1) as usize); }
    std::array::from_fn(|k| { let mut v = [0.;3]; v[p[k]] = if r.below(2)==0 {1.} else {-1.}; v })
}
pub fn case(fam: &str, seed: u64) -> Option<(Solid, Solid)> {
    let mut r = Rng(seed.wrapping_mul(0x1234_5678_9ABC_DEF1) ^ 0x55);
    let a = touching(r.int(6,7), r.int(2,3));
    let id = [[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]];
    let (a, b) = match fam {
        "cone" => (a, Solid(vec![drawn(&mut r, 2)])),
        "twice" => { let b = touching(r.int(6,7), r.int(2,3)).mapped(signed_perm(&mut r), P, [0.;3]); (a, b) }
        "three" => { let a = (0..300).find_map(|_| { let mut t = a.clone(); t.0.push(drawn(&mut r, 1)); t.disjoint().then_some(t) })?; (a, Solid(vec![drawn(&mut r, 1)])) }
        "shear" => {
            let m = [[1.,0.,0.],[r.int(-1,1)*0.5,1.,r.int(-1,1)*0.25],[r.int(-1,1)*0.5,r.int(-1,1)*0.25,1.]];
            (a.mapped(m, P, [0.;3]), Solid(vec![drawn(&mut r, 1)])) }
        "pair" => { let b = (0..300).find_map(|_| { let t = Solid(vec![drawn(&mut r, 1), drawn(&mut r, 1)]); t.disjoint().then_some(t) })?; (a.mapped(id, P, [0.;3]), b) }
        // Both solids touch themselves at P, one turned by a drawn rotation.
        "spin" => {
            let [w, x, y, z]: [f64; 4] = std::array::from_fn(|_| r.int(-3, 3));
            let n = w * w + x * x + y * y + z * z;
            if n < 1. { return None; }
            let m = [
                [w * w + x * x - y * y - z * z, 2. * (x * y + w * z), 2. * (x * z - w * y)],
                [2. * (x * y - w * z), w * w - x * x + y * y - z * z, 2. * (y * z + w * x)],
                [2. * (x * z + w * y), 2. * (y * z - w * x), w * w - x * x - y * y + z * z],
            ].map(|c| mul(c, 1. / n));
            (a, touching(r.int(6, 7), r.int(2, 3)).mapped(m, P, [0.; 3]))
        }
        _ => panic!("family"),
    };
    Some((a, b))
}
