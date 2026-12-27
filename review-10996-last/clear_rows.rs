
/// Reviewer's sweep: random walls at a known height over a plane, from under
/// the band to a thousand times it.
#[test]
fn review_clear() {
    struct D(u64);
    impl D {
        fn unit(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        }
        fn of(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.unit() }
    }
    let eps = Tol::witness().eps();
    for seed in 0..600u64 {
        let mut d = D(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
        let (p, q) = (1 + (d.unit() * 4.0) as usize, 1 + (d.unit() * 3.0) as usize);
        let kv = |p: usize, d: &mut D| {
            let mut k = vec![0.0; p + 1];
            for i in 0..(d.unit() * 3.0) as usize { k.push(0.2 + 0.3 * i as f64 + d.of(0.0, 0.2)) }
            k.extend(vec![1.0; p + 1]);
            KnotVector::clamped(k, p).unwrap()
        };
        let (ku, kv) = (kv(p, &mut d), kv(q, &mut d));
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let rough = [0.0, 1e-3, 0.1, 0.6][seed as usize % 4];
        // Bulged toward the plane, tilted to a corner, or neither.
        let (bulge, tilt) = match seed % 3 { 0 => (d.of(0.1, 1.0), 0.0), 1 => (0.0, d.of(0.01, 1.0)), _ => (-d.of(0.1, 1.0), d.of(0.0, 0.3)) };
        let mut pts = vec![];
        for i in 0..nu { for j in 0..nv {
            let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
            pts.push([x, y, bulge * ((x - 0.4).powi(2) + (y - 0.6).powi(2)) + tilt * (x + 0.7 * y) + rough * d.of(0.0, 0.3)]);
        } }
        let w: Vec<f64> = (0..nu * nv).map(|_| d.of(0.4, 1.6)).collect();
        let (yaw, pitch) = (d.of(-3.0, 3.0), d.of(-1.4, 1.4));
        let n = Vec3::new(yaw.cos() * pitch.cos(), yaw.sin() * pitch.cos(), pitch.sin());
        let e = Vec3::new(-yaw.sin(), yaw.cos(), 0.0);
        let f = n.cross(e);
        let o = Point3::new(d.of(-2.0, 2.0), d.of(-2.0, 2.0), d.of(-2.0, 2.0));
        let wall = NurbsSurface::new(ku, kv, pts.iter().map(|c| o + e * c[0] + f * c[1] + n * c[2]).collect(), w).unwrap();
        let h = |u: f64, v: f64| (wall.eval(u, v) - o).dot(n);
        // Its lowest height, by a lattice and then ever smaller ones.
        let (mut at, mut low) = ((0.5, 0.5), f64::MAX);
        for i in 0..=60 { for j in 0..=60 { let c = (i as f64 / 60.0, j as f64 / 60.0); let x = h(c.0, c.1); if x < low { low = x; at = c } } }
        let mut r = 1.0 / 60.0;
        while r > 1e-9 { let c = at; for i in -4..=4 { for j in -4..=4 { let c = ((c.0 + r * i as f64 / 4.0).clamp(0.0, 1.0), (c.1 + r * j as f64 / 4.0).clamp(0.0, 1.0)); let x = h(c.0, c.1); if x < low { low = x; at = c } } } r *= 0.5; }
        let k = [-20.0, 0.0, 0.3, 1.1, 3.0, 9.0, 12.0, 19.0, 21.0, 25.0, 40.0, 1e3, 1e5][(d.unit() * 13.0) as usize];
        let base = o + n * (low - k * eps);
        let t = std::time::Instant::now();
        let said = [1.0, -1.0].map(|s| stands_clear(&wall.included(), base.included(), (n * s).included(), band()));
        println!("CLEAR {seed} k {k} deg {p} {q} rough {rough} at {:.3} {:.3} | {} {} | {:.2}{}", at.0, at.1, said[0], said[1], t.elapsed().as_secs_f64() * 500.0,
            if said[0] && k < 10.0 { " WRONG" } else if said[0] != said[1] { " SIDES" } else { "" });
    }
}
