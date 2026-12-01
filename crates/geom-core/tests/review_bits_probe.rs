//! Review probe (PR 7652 delta): a hash of every value and bound bit over a
//! deterministic family of `Rounded::step` / `Tracked` chains, printed so
//! two trees can be compared. Not an assertion.
use geom_core::running::{Rounded, Tracked};

fn draws(mut seed: u64) -> impl FnMut() -> f64 {
    move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        #[allow(clippy::cast_precision_loss)]
        let x = (seed >> 11) as f64 / (1u64 << 53) as f64;
        2.0 * x - 1.0
    }
}

#[test]
fn review_bits_of_step_and_tracked_chains() {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |x: f64| {
        h ^= x.to_bits();
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    let mut next = draws(0x5eed);
    for k in 0..200_000 {
        let s = [1e-9, 1e-3, 1.0, 1e3, 1e6][k % 5];
        let x = Rounded::exact(next() * s).with_charge(next().abs() * 1e-16 * s);
        let y = Rounded::exact(next() * s).with_charge(next().abs() * 1e-16 * s);
        let t = match k % 4 {
            0 => Rounded::exact(0.5),
            1 => Rounded::exact(next() * 3.0),
            2 => Rounded::exact(2f64.powi((k % 61) as i32 - 30)),
            _ => Rounded::exact(next()).with_charge(3.0 * f64::EPSILON * 0.5 * next().abs()),
        };
        let r = x.step(y, t);
        mix(r.value);
        mix(r.error);
    }
    // Chains through Tracked<f64>: construction, ratio insertions, halvings, out of homogeneous form.
    for case in 0..3000 {
        let n = 3 + case % 10;
        let mut row: Vec<[Tracked<f64>; 2]> = (0..=n)
            .map(|_| {
                let w = Tracked::exact(1.0 + next().abs());
                [(Tracked::exact(next() * 1e3) - Tracked::exact(next())) * w, w]
            })
            .collect();
        for level in 0..30 {
            let t = if level % 3 == 0 {
                let (u, lo, hi) = (0.3 + 0.4 * next().abs(), 0.0, 1.0 + next().abs());
                Tracked::ratio((u - lo) / (hi - lo))
            } else {
                Tracked::exact(0.5)
            };
            let mut r = row.clone();
            for l in 1..=n {
                for i in 0..=n - l {
                    r[i] = [r[i][0].step(r[i + 1][0], t), r[i][1].step(r[i + 1][1], t)];
                }
            }
            row = r;
            for p in &row {
                if let Some([q, _]) = Tracked::dehomogenized(*p, "review_bits_divisor") {
                    mix(q.value());
                    mix(q.rounding());
                }
                mix(p[0].rounding());
            }
        }
    }
    println!("[review-bits] {h:016x}");
}
