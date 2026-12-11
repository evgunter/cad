
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rv_fuzz2 {
    use super::{Cone, Dir, Reading, Sector};
    use geom_brep::LeverBounds;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Point3, UnitVec3, Vec3};

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            self.0 >> 33
        }
        fn f(&mut self) -> f64 {
            (self.next() % 2_000_001) as f64 / 1_000_000.0 - 1.0
        }
        fn u(&mut self) -> f64 {
            self.f() * 0.5 + 0.5
        }
    }

    fn ring(rng: &mut Lcg) -> Vec<Vec3<f64>> {
        let k = 3 + (rng.next() % 4) as usize;
        let mut az: Vec<f64> = (0..k).map(|i| (i as f64 + 0.15 + 0.7 * rng.u()) * core::f64::consts::TAU / k as f64).collect();
        az.sort_by(|a, b| a.partial_cmp(b).unwrap());
        az.iter().map(|&t| {
            let tilt = 0.3 + 0.9 * rng.u();
            Vec3::new(t.cos() * tilt.sin(), t.sin() * tilt.sin(), tilt.cos()).normalize()
        }).collect()
    }

    fn probe(rng: &mut Lcg, ring: &[Vec3<f64>], j: usize) -> Vec3<f64> {
        let k = ring.len();
        match j % 4 {
            0 | 1 => Vec3::new(rng.f(), rng.f(), rng.f()),
            2 => {
                let i = (rng.next() % k as u64) as usize;
                let (a, b) = (ring[i], ring[(i + 1) % k]);
                let n = a.cross(b).normalize();
                a * (rng.u() * 1.2 + 0.1) + b * (rng.u() * 1.2 + 0.1) + n * (rng.f() * [0.0, 3e-10, 1.2e-9, 4e-9, 1e-6][(rng.next() % 5) as usize])
            }
            _ => {
                let i = (rng.next() % k as u64) as usize;
                ring[i] + Vec3::new(rng.f(), rng.f(), rng.f()) * [1e-10, 2e-9, 1e-6, 1e-3][(rng.next() % 4) as usize]
            }
        }
    }

    /// D2: one cone in both pictures, every ray at its own exact reach
    /// (1e-2 to 1e2), the probe at its own.
    #[test]
    fn d2_unequal_exact_reaches_read_alike() {
        let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
        let p = Point3::origin();
        let mut rng = Lcg(4242);
        let (mut both, mut flips, mut only_pt, mut only_dir, mut neither) = (0, 0, 0, 0, 0);
        let mut shown = Vec::new();
        for _ in 0..400 {
            let ring = ring(&mut rng);
            let k = ring.len();
            let len: Vec<f64> = (0..k).map(|_| 10f64.powf(2.0 * rng.f())).collect();
            let mut pts = Vec::new();
            let mut dirs = Vec::new();
            for i in 0..k {
                let j = (i + 1) % k;
                let (a, b) = (ring[i] * len[i], ring[j] * len[j]);
                let outward = ring[i].cross(ring[j]).normalize();
                pts.push(Sector { outward, apex: p, wedges: vec![(p + a, p + b)], closed: false });
                dirs.push(Sector { outward, apex: p, wedges: vec![(Dir::row(a), Dir::row(b))], closed: false });
            }
            let cp: Cone<f64> = Cone::of(p, pts).unwrap();
            let cd: Cone<f64, Dir<f64>> = Cone::of(p, dirs).unwrap();
            for j in 0..40 {
                let q = probe(&mut rng, &ring, j);
                if q.norm() < 1e-3 {
                    continue;
                }
                let q = q.normalize() * 10f64.powf(2.0 * rng.f());
                let a = cp.reads_given(p + q, &[], rd).ok();
                let b = cd.reads_given(Dir::row(q), &[], rd).ok();
                match (a, b) {
                    (Some(x), Some(y)) if x == y => both += 1,
                    (Some(x), Some(y)) => {
                        flips += 1;
                        if shown.len() < 6 {
                            shown.push(format!("ring {ring:?} len {len:?} q {q:?}: points {x:?}, dirs {y:?}"));
                        }
                    }
                    (Some(_), None) => only_pt += 1,
                    (None, Some(_)) => only_dir += 1,
                    (None, None) => neither += 1,
                }
            }
        }
        panic!("D2 both agree {both}, differ {flips}, only points read {only_pt}, only dirs read {only_dir}, neither {neither}\n{shown:#?}");
    }

    /// D3: every ray's reach known within [l/3, 3l]; where the cone of
    /// directions decides, the cone of points at any lengths inside the
    /// bounds (all below, all above, mixed) must not decide otherwise.
    #[test]
    fn d3_a_decision_at_both_bounds_holds_at_every_length_between() {
        let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
        let p = Point3::origin();
        let mut rng = Lcg(999);
        let (mut decided, mut held, mut unread_pt, mut wrong) = (0, 0, 0, 0);
        let mut shown = Vec::new();
        for _ in 0..300 {
            let ring = ring(&mut rng);
            let k = ring.len();
            let mid: Vec<f64> = (0..k).map(|_| 10f64.powf(1.5 * rng.f())).collect();
            let bounds = |l: f64| LeverBounds::Between { below: fixture_lever(l / 3.0), above: fixture_lever(l * 3.0) };
            let mut dirs = Vec::new();
            for i in 0..k {
                let j = (i + 1) % k;
                let outward = ring[i].cross(ring[j]).normalize();
                dirs.push(Sector { outward, apex: p, wedges: vec![(Dir::at(UnitVec3::squared(ring[i]), bounds(mid[i])), Dir::at(UnitVec3::squared(ring[j]), bounds(mid[j])))], closed: false });
            }
            let cd: Cone<f64, Dir<f64>> = Cone::of(p, dirs).unwrap();
            // five point cones: all below, all above, three mixed
            let mut cones = Vec::new();
            for c in 0..5 {
                let len: Vec<f64> = (0..k).map(|i| match c {
                    0 => mid[i] / 3.0,
                    1 => mid[i] * 3.0,
                    _ => mid[i] * 3f64.powf(rng.f()),
                }).collect();
                let pts: Vec<Sector<f64>> = (0..k).map(|i| {
                    let j = (i + 1) % k;
                    Sector { outward: ring[i].cross(ring[j]).normalize(), apex: p, wedges: vec![(p + ring[i] * len[i], p + ring[j] * len[j])], closed: false }
                }).collect();
                cones.push(Cone::<f64>::of(p, pts).unwrap());
            }
            for j in 0..40 {
                let q = probe(&mut rng, &ring, j);
                if q.norm() < 1e-3 {
                    continue;
                }
                let u = q.normalize();
                let lq = 10f64.powf(1.5 * rng.f());
                let Some(by_dirs) = cd.reads_given(Dir::at(UnitVec3::squared(u), bounds(lq)), &[], rd).ok() else { continue };
                decided += 1;
                for (c, cone) in cones.iter().enumerate() {
                    let l = match c { 0 => lq / 3.0, 1 => lq * 3.0, _ => lq * 3f64.powf(rng.f()) };
                    match cone.reads_given(p + u * l, &[], rd).ok() {
                        Some(x) if x == by_dirs => held += 1,
                        Some(x) => {
                            wrong += 1;
                            if shown.len() < 6 {
                                shown.push(format!("ring {ring:?} mid {mid:?} u {u:?} lq {lq} case {c}: dirs {by_dirs:?}, points {x:?}"));
                            }
                        }
                        None => unread_pt += 1,
                    }
                }
            }
        }
        panic!("D3 directions decided {decided}; point readings alike {held}, unread {unread_pt}, OTHERWISE {wrong}\n{shown:#?}");
    }
}
