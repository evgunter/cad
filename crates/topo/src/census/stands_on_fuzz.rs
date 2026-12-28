//! **What clears comes into the band from an end alone**: a shape-1 search
//! over spline curves with their control heights at the scale of the band,
//! half of them with a foot that is level or falls a little, each against a
//! fine sample. A point within a zero of the plane has a way to an end of the
//! curve that stays within three, and no point is more than a zero below. The
//! cells that each way of clearing is met by are written out in
//! `super::stands_on::rows`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::stands_on::rows::{band, bezier, clears};

test_utils::gated_to![
    "crates/topo/src/census/stands_on.rs",
    "crates/topo/src/spline_trim.rs",
];

#[test]
fn a_curve_that_clears_is_in_the_band_beside_its_ends_alone() {
    let heights = [-0.95, 0.95, 0.0, 5.0, 11.5, 40.0, 200.0, -30.0];
    let steps = [0.0, 0.0, -0.1, 0.1, 4.0, 4.0, 40.0];
    let mut draws = test_utils::fuzz::start("stands_on::a_curve_that_clears");
    for draw in 0..test_utils::fuzz::scaled(200) {
        let p = 3 + draws.below(4);
        let mut at = 0.0;
        let zeros: Vec<f64> = (0..=p)
            .map(|i| {
                if draw % 2 == 0 {
                    return heights[draws.below(heights.len())];
                }
                if i > 0 {
                    at += steps[draws.below(steps.len())];
                }
                at
            })
            .collect();
        let c = bezier(&zeros);
        // An end below the plane is the vertex's to refuse.
        if zeros[0] < -1.0 || zeros[p] < -1.0 || !clears(&c, (0.0, 1.0)) {
            continue;
        }
        let sample: Vec<f64> = (0..=1000)
            .map(|k| c.eval(f64::from(k) / 1e3).z / band().zero())
            .collect();
        let near = |part: &[f64]| part.iter().all(|&h| h <= 3.0 + 1e-6);
        for (k, &h) in sample.iter().enumerate() {
            assert!(
                h >= -1.0 - 1e-6,
                "{zeros:?}: {h} at {k} of 1000; {}",
                test_utils::fuzz::replay()
            );
            assert!(
                h > 1.0 || near(&sample[..=k]) || near(&sample[k..]),
                "{zeros:?}: in the band at {k} of 1000, off its ends; {}",
                test_utils::fuzz::replay()
            );
        }
    }
}
