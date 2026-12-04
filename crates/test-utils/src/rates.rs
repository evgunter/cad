//! **A chart image's sampled per-axis speed**: the one sampler the rows
//! that hold a speed bound to its image read.

/// The largest difference quotient per axis of `eval` over `[t0, t1]` on
/// `n` steps, an angle channel's differences read in `(−π, π]` (`angles`
/// says which channels are angles: an image's azimuth is named on one
/// branch per piece, so one step can cross its cut while the angle moves
/// a little). By the mean value theorem it never exceeds the true sup.
pub fn sampled(
    eval: impl Fn(f64) -> (f64, f64),
    (t0, t1): (f64, f64),
    n: u32,
    angles: (bool, bool),
) -> (f64, f64) {
    use core::f64::consts::{PI, TAU};
    let wrap = |d: f64, angle: bool| {
        if angle {
            (d + PI).rem_euclid(TAU) - PI
        } else {
            d
        }
    };
    let h = (t1 - t0) / f64::from(n);
    let mut prev = eval(t0);
    let (mut su, mut sv) = (0.0f64, 0.0f64);
    for i in 1..=n {
        let p = eval(t0 + (t1 - t0) * f64::from(i) / f64::from(n));
        su = su.max(wrap(p.0 - prev.0, angles.0).abs() / h);
        sv = sv.max(wrap(p.1 - prev.1, angles.1).abs() / h);
        prev = p;
    }
    (su, sv)
}
