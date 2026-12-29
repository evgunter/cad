//! Review only: windows and paths of another draw.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::{Pose, read};
use crate::review_trial::{WIDTHS, both, by};
use geom_core::Interval;

#[test]
fn review_parity_boxes() {
    let sides = both(
        "parity",
        (21, 12_000),
        &WIDTHS,
        |draw, _| {
            let u0 = draw.pick(&[0.3, 0.5, 2.8, -0.2]);
            let window = [
                [by(draw, u0), by(draw, u0 + 0.8)],
                [by(draw, 0.2), by(draw, 0.9)],
            ];
            let ends = [(); 2].map(|()| {
                [
                    draw.pick(&[u0, u0 + 0.8, u0 + 0.4, u0 - 0.5, u0 + 1.4, u0 + 3.0]),
                    draw.pick(&[0.2, 0.9, 0.5, -0.4, 1.4]),
                ]
            });
            let pose: Pose = (window, ends);
            (pose, draw.pick(&[0usize, 1, 2, 3]))
        },
        |p: Interval, (pose, which)| read(p, pose, *which),
        |p: f64, (pose, which)| read(p, pose, *which),
    );
    let new = &sides[0];
    // A pose with no path of that place asks nothing, and is counted silent.
    assert_eq!((new.wrong, new.refused, new.parted), (0, 0, 0), "{:?}", new.shown);
}
