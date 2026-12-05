
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rv_fuzz {
    use super::{Cone, Dir, Material, Reading, Sector};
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
    }

    /// D1: one cone in both pictures (every ray a unit at the exact arm 1,
    /// or the same point), every probe read by both.
    #[test]
    fn d1_the_two_pictures_read_one_cone_alike() {
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let rd = Reading::plain(band);
        let p = Point3::origin();
        let mut rng = Lcg(77);
        let arm = LeverBounds::Exact(fixture_lever(1.0));
        let (mut both, mut flips, mut only_pt, mut only_dir, mut neither) = (0, 0, 0, 0, 0);
        let mut shown = Vec::new();
        for _ in 0..400 {
            let k = 3 + (rng.next() % 4) as usize;
            let mut az: Vec<f64> = (0..k).map(|i| (i as f64 + 0.15 + 0.7 * (rng.f() * 0.5 + 0.5)) * core::f64::consts::TAU / k as f64).collect();
            az.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let ring: Vec<Vec3<f64>> = az.iter().map(|&t| {
                let tilt = 0.3 + 0.9 * (rng.f() * 0.5 + 0.5);
                Vec3::new(t.cos() * tilt.sin(), t.sin() * tilt.sin(), tilt.cos()).normalize()
            }).collect();
            let mut pts = Vec::new();
            let mut dirs = Vec::new();
            for i in 0..k {
                let (a, b) = (ring[i], ring[(i + 1) % k]);
                let outward = a.cross(b).normalize();
                pts.push(Sector { outward, apex: p, wedges: vec![(p + a, p + b)], closed: false });
                dirs.push(Sector { outward, apex: p, wedges: vec![(Dir::at(UnitVec3::squared(a), arm), Dir::at(UnitVec3::squared(b), arm))], closed: false });
            }
            let cp: Cone<f64> = Cone::of(p, pts).unwrap();
            let cd: Cone<f64, Dir<f64>> = Cone::of(p, dirs).unwrap();
            for j in 0..40 {
                let q = match j % 4 {
                    0 | 1 => Vec3::new(rng.f(), rng.f(), rng.f()),
                    2 => {
                        // near a sector's plane, inside or outside it
                        let i = (rng.next() % k as u64) as usize;
                        let (a, b) = (ring[i], ring[(i + 1) % k]);
                        let n = a.cross(b).normalize();
                        a * (rng.f() * 0.8 + 0.5) + b * (rng.f() * 0.8 + 0.5) + n * (rng.f() * [0.0, 3e-10, 1.2e-9, 4e-9, 1e-6][(rng.next() % 5) as usize])
                    }
                    _ => {
                        // near a ray
                        let i = (rng.next() % k as u64) as usize;
                        ring[i] + Vec3::new(rng.f(), rng.f(), rng.f()) * [1e-10, 2e-9, 1e-6, 1e-3][(rng.next() % 4) as usize]
                    }
                };
                if q.norm() < 1e-3 {
                    continue;
                }
                let u = q.normalize();
                let a = cp.reads_given(p + u, &[], rd).ok();
                let b = cd.reads_given(Dir::at(UnitVec3::squared(u), arm), &[], rd).ok();
                match (a, b) {
                    (Some(x), Some(y)) if x == y => both += 1,
                    (Some(x), Some(y)) => {
                        flips += 1;
                        if shown.len() < 8 {
                            shown.push(format!("ring {ring:?} q {u:?}: points {x:?}, dirs {y:?}"));
                        }
                    }
                    (Some(_), None) => only_pt += 1,
                    (None, Some(_)) => only_dir += 1,
                    (None, None) => neither += 1,
                }
                let _ = Material::In;
            }
        }
        panic!("D1 both agree {both}, differ {flips}, only points read {only_pt}, only dirs read {only_dir}, neither {neither}\n{shown:#?}");
    }
}
