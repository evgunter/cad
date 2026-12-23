//! **A chart image's sampled per-axis speed**: the one sampler the rows
//! that hold a speed bound to its image read.

/// The largest difference quotient per axis of `eval` over `[t0, t1]` on
/// `n` steps. A channel with a period (an angle, the caller's to state)
/// has its differences read nearest zero across the period: an image's
/// azimuth is named on one branch per piece, so one step can cross its
/// cut while the angle moves a little. By the mean value theorem the
/// answer never exceeds the true sup.
pub fn sampled(
    eval: impl Fn(f64) -> (f64, f64),
    (t0, t1): (f64, f64),
    n: u32,
    periods: (Option<f64>, Option<f64>),
) -> (f64, f64) {
    let near_zero = |d: f64, period: Option<f64>| period.map_or(d, |p| d - p * (d / p).round());
    let h = (t1 - t0) / f64::from(n);
    let mut prev = eval(t0);
    let (mut su, mut sv) = (0.0f64, 0.0f64);
    for i in 1..=n {
        let p = eval(t0 + (t1 - t0) * f64::from(i) / f64::from(n));
        su = su.max(near_zero(p.0 - prev.0, periods.0).abs() / h);
        sv = sv.max(near_zero(p.1 - prev.1, periods.1).abs() / h);
        prev = p;
    }
    (su, sv)
}
