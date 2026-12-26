//! A measuring spike for DESIGN `[open.sketch-solver]`: ezpz beside a small
//! hand-written solver, on the same sketches. See REPORT.md.
pub mod cons;
pub mod elim;
pub mod ezp;
pub mod kraw;
pub mod num;
pub mod own;
pub mod path;
pub mod sketches;

use own::Rng;

pub fn rough(x: &[f64], frac: f64, seed: u64) -> Vec<f64> {
    let (mut g, e) = (Rng(seed), own::extent(x));
    x.iter().map(|v| v + frac * e * g.pm()).collect()
}

/// FNV over the bits of every solution from 20 rough starts of each sketch,
/// so that two builds or two machines can be compared by one number.
/// `which`: 0 is ezpz, 1 is the hand-written solver; `kind` indexes `KINDS`.
#[unsafe(no_mangle)]
pub extern "C" fn solve_hash(which: u32, kind: u32) -> u64 {
    let (name, d, _) = sketches::KINDS[kind as usize];
    let s = sketches::build(name, d);
    let mut h = 0xcbf29ce484222325u64;
    for seed in 0..20 {
        let x0 = rough(&s.x, 0.05, seed);
        let x = if which == 0 {
            ezp::solve(&s.cs, &x0, ezp::default())
                .map(|o| o.x)
                .unwrap_or_default()
        } else {
            own::solve(&s.cs, &x0, Default::default()).x
        };
        for v in x {
            for b in v.to_bits().to_le_bytes() {
                h = (h ^ b as u64).wrapping_mul(0x100000001b3);
            }
        }
    }
    h
}
