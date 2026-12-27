
/// Reviewer's sweep: two straight rows, unevenly run and weighted, whose
/// meetings the lines say.
#[test]
fn review_pairs() {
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
    for eps in [1e-6, 1e-9, 1.37e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for seed in 0..480u64 {
            let mut d = D(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
            let kind = seed % 6;
            let (yaw, pitch) = (d.of(-3.0, 3.0), d.of(-1.2, 1.2));
            let x = Vec3::new(yaw.cos() * pitch.cos(), yaw.sin() * pitch.cos(), pitch.sin());
            let y = Vec3::new(-yaw.sin(), yaw.cos(), 0.0);
            let o = Point3::new(d.of(-1.0, 1.0), d.of(-1.0, 1.0), d.of(-1.0, 1.0));
            // Along `x` from s0 to s1 at height h, and back up by `rise`.
            let (la, lb) = (d.of(0.2, 1.5), d.of(0.2, 1.5));
            let gap = eps * 10f64.powf(d.of(0.0, 8.0));
            let ((a0, a1), (b0, b1), truth) = match kind {
                // One line, end to end.
                0 => (((-la, 0.0), (0.0, 0.0)), ((0.0, 0.0), (lb, 0.0)), "one"),
                // One line, apart along it.
                1 => (((-la, 0.0), (0.0, 0.0)), ((gap, 0.0), (gap + lb, 0.0)), "gap"),
                // Parallel, beside one another.
                2 => (((-la, 0.0), (0.0, 0.0)), ((-0.6 * la, gap), (0.4 * lb, gap)), "gap"),
                // Crossing at a small angle inside both.
                3 => { let r = 10f64.powf(d.of(-6.0, 0.0)); (((-la, 0.0), (la, 0.0)), ((-lb, -r * lb), (0.7 * lb, 0.7 * r * lb)), "cross") }
                // Overlapping on one line.
                4 => (((-la, 0.0), (0.0, 0.0)), ((-0.5 * la, 0.0), (lb, 0.0)), "run"),
                // An end that falls short of the other, square to it.
                _ => (((-la, 0.0), (la, 0.0)), ((0.1 * la, gap), (0.3 * la, gap + lb)), "gap"),
            };
            let row = |p: (f64, f64), q: (f64, f64), d: &mut D| {
                let n = 3;
                let mild = seed % 12 < 6;
                let mut t: Vec<f64> = (0..=n).map(|i| (i as f64 + d.of(-0.35, 0.35) * if mild { 0.2 } else { 1.0 }) / n as f64).collect();
                t[0] = 0.0;
                t[n] = 1.0;
                let u = d.of(0.75, 1.2);
                let w: Vec<f64> = if mild { vec![1.0, u, u, 1.0] } else { (0..=n).map(|_| d.of(0.4, 1.6)).collect() };
                let c = t.iter().map(|&t| o + x * (p.0 + t * (q.0 - p.0)) + y * (p.1 + t * (q.1 - p.1))).collect();
                spline::<f64>(3, c, &w)
            };
            let (a, b) = (row(a0, a1, &mut d), row(b0, b1, &mut d));
            let t = std::time::Instant::now();
            let met = meet(&whole(&a), &whole(&b), band);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            let said = match &met {
                Ok(m) => format!("points {} shared {}", m.points.len(), m.shared.is_some()),
                Err(e) => { let s = format!("{e:?}"); let k = ["Exhausted", "Window", "Basin", "Escalated"].iter().find(|k| s.contains(**k)).copied().unwrap_or("other"); format!("ERR {k}") }
            };
            println!("PAIR {eps:e} {seed} {truth} gap/eps {:.1} | {said} | {ms:.2}", gap / eps);
        }
    }
}

/// Reviewer's sweep: two pieces of one straight row, joined at a cut, or with
/// a stretch of `gap` between them, on random lines, weights and cuts.
#[test]
fn review_pieces() {
    let mut z = 7u64;
    let mut unit = || {
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = z;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    for eps in [1e-6, 1e-9, 1.37e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for seed in 0..600usize {
                        // The PR's own two rows, each point a few roundings off.
            let base: [[f64; 2]; 4] = if seed % 4 < 2 { [[-0.258_819_045_102_521_24, 0.965_925_826_289_068_2], [-0.517_638_090_205_041_9, 0.5_f64.sqrt()], [-0.707_106_781_186_547_7, 0.517_638_090_205_040_8], [-0.965_925_826_289_068_5, 0.258_819_045_102_519_74]] } else { [[0.917_629_534_974_614_9, -0.245_878_092_847_394_42], [0.827_631_906_758_399_4, 0.089_997_628_216_215_6], [0.761_749_070_343_435_3, 0.335_875_721_063_610_24], [0.671_751_442_127_219_8, 0.671_751_442_127_220_4]] };
            let size = [1.0, 10.0, 1e-2][seed % 3];
            let c = base.map(|p| { let mut n = |x: f64| size * x * (1.0 + (unit() * 6.0 - 3.0).round() * 1.1e-16); at::<f64>([n(p[0]), n(p[1]), 1.0]) }).to_vec();
            let (p, q) = ([size * base[0][0], size * base[0][1], 0.0], [size * base[3][0], size * base[3][1], 0.0]);
            let w = 0.910_683_602_522_959_2;
            let row = spline::<f64>(3, c, &[1.0, w, w, 1.0]);
            let cut = 0.05 + 0.9 * unit();
            let long = (0..3).map(|k| (q[k] - p[k]).powi(2)).sum::<f64>().sqrt();
            let gap = if seed % 2 == 0 { 0.0 } else { eps * 10f64.powf(4.0 * unit()) / long };
            let (a, b) = (Span::new(&row, (0.0, cut - gap / 2.0)), Span::new(&row, (cut + gap / 2.0, 1.0)));
            let apart = (row.eval(cut - gap / 2.0) - row.eval(cut + gap / 2.0)).norm() / eps;
            let t = std::time::Instant::now();
            let met = meet(&a, &b, band);
            let said = match &met {
                Ok(m) => format!("points {} {}", m.points.len(), m.points.iter().all(|m| (m.on_a, m.on_b) == (Hit::End(SpanEnd::Stop), Hit::End(SpanEnd::Start)))),
                Err(e) => { let s = format!("{e:?}"); let k = ["Exhausted", "Window", "Basin", "Escalated"].iter().find(|k| s.contains(**k)).copied().unwrap_or("other"); format!("ERR {k}") }
            };
            println!("PIECE {eps:e} {seed} apart {apart:.2} | {said} | {:.2}", t.elapsed().as_secs_f64() * 1e3);
        }
    }
}
