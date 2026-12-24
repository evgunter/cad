//! The end battery of PR 9591's second review: the arc list from the exact
//! oracle's roots (`REVIEW_ENDS_GEN`).
#![allow(clippy::unwrap_used, clippy::panic, clippy::type_complexity)]

use super::conic_oracle::exact::truth;
use core::f64::consts::TAU;

const PASTS: [f64; 10] = [1e-10, 1e-8, 1e-6, 1e-5, 1e-4, 3.16e-4, 1e-3, 1e-2, 0.1, 1.0];

#[test]
fn zz_ends_gen() {
    use std::io::Write;
    let Ok(out) = std::env::var("REVIEW_ENDS_GEN") else {
        return;
    };
    let step: usize = std::env::var("REVIEW_ENDS_STEP").map_or(5, |s| s.parse().unwrap());
    let rows = super::zz_probe::rows();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    for (i, row) in rows.iter().enumerate() {
        if i % step != 0 {
            continue;
        }
        let Ok(t) = std::panic::catch_unwind(|| truth(&row.carrier, &row.surface)) else {
            continue;
        };
        let speed = row.carrier.conic().unwrap().speed_hi();
        for &root in t.roots.iter().take(2) {
            for end in 0..2 {
                for past in PASTS {
                    for sign in [1.0, -1.0] {
                        // sign +: the root lies outside the arc, `past` metres beyond the end.
                        let along = sign * past / speed;
                        let (t0, t1) = if end == 0 {
                            (root + along, root + along + 2.0)
                        } else {
                            (root - along - 2.0, root - along)
                        };
                        writeln!(
                            f,
                            "{i}\t{:016x}\t{:016x}\t{:016x}\t{end}\t{:e}",
                            t0.to_bits(),
                            t1.to_bits(),
                            root.to_bits(),
                            sign * past
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
}
