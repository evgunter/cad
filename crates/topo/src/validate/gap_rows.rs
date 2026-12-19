//! Check 9's gap read against the real gap, on stored points across the
//! session box and past it (`lines_meet`'s [`super::gaps_apart`]). Its own file so
//! that its `Interval` oracle's bracket read stays out of
//! `validate.rs`, whose bracket reads the `Bounds` scope rule counts
//! (`tests/r1_lane1_bracket_read_census.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Real};

use super::gaps_apart;

/// One draw of the two rows below: two segments in one plane, `a`
/// starting at `a0` and running `len` along `d`, `b` starting a step of
/// `10⁻¹³` … `10⁻⁷` m (either sign) along `a`'s line past its end and in
/// band across it, `b_len` long and turned in their plane. `None` where
/// [`gaps_apart`] does not read them apart at the band; else the
/// segments' points, and whether the `Interval` enclosure of the real gap
/// (the stored points against either segment's real unit chord, the
/// larger) lies past the band's zero, as the reading claims.
fn read_apart(
    rng: &mut test_utils::fuzz::Rng,
    (a0, d, len): (Point3<f64>, geom_core::Vec3<f64>, f64),
    b_len: f64,
    band: Band,
) -> Option<([Point3<f64>; 4], bool)> {
    use geom_core::{Bounds, Interval};
    let n = d.cross(unit(rng)).normalize();
    let a1 = a0 + d * len;
    let step = rng.range(-1.0, 1.0) * 10f64.powf(rng.range(-13.0, -7.0));
    let across = n.cross(d) * (rng.range(-1.0, 1.0) * 5e-12);
    let b0 = a1 + d * step + across;
    let turn = (d + n.cross(d) * rng.range(-1.0, 1.0)).normalize();
    let b1 = b0 + turn * b_len;
    let (ea, eb) = ((a1 - a0).normalize(), (b1 - b0).normalize());
    if !gaps_apart((ea, (a0, a1)), (eb, (b0, b1)), band) {
        return None;
    }
    let iv = |p: Point3<f64>| p.map(Interval::from_f64);
    // The real gap between the two spans' projections on one's real
    // unit chord, whichever side the other lies: the reading may have
    // found either axis apart, so the pair's real gap is the larger.
    let real_gap = |(p0, p1): (Point3<f64>, Point3<f64>), (q0, q1): (Point3<f64>, Point3<f64>)| {
        let (ip0, ip1) = (iv(p0), iv(p1));
        let chord = ip1 - ip0;
        let unit = chord * (Interval::one() / chord.norm());
        let along = |q: Point3<Interval>| (q - ip0).dot(unit);
        let (t0, t1, len) = (along(iv(q0)), along(iv(q1)), along(ip1));
        (t0.min(t1) - len).max(Interval::zero() - t0.max(t1))
    };
    let gap = real_gap((a0, a1), (b0, b1)).max(real_gap((b0, b1), (a0, a1)));
    Some(([a0, a1, b0, b1], gap.lo() > band.zero()))
}

/// A unit direction drawn over the cube's directions.
fn unit(rng: &mut test_utils::fuzz::Rng) -> geom_core::Vec3<f64> {
    geom_core::Vec3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    )
    .normalize()
}

/// Whether every point lies in the session box.
fn in_box(points: &[Point3<f64>]) -> bool {
    let extent = geom_core::tolerance::SESSION_BOX_EXTENT;
    points
        .iter()
        .all(|p| [p.x, p.y, p.z].iter().all(|c| c.abs() <= extent))
}

/// **A gap read apart is a real gap, across the session box** (the
/// non-exact companion of `validate::tests`' T-junction row,
/// `an_end_touching_the_middle_of_a_square_segment_is_never_read_apart_by_the_gap`).
/// [`read_apart`]'s segments, `a` from a centimetre to the box's
/// diagonal long and placed anywhere it fits in the box, `b` up to a
/// third of `a`'s length, every point in the box:
/// wherever [`gaps_apart`] reads them apart at the fine band, the
/// segments are apart in ℝ by more than `ε`, as the reading claims. The
/// projections are read from a segment's own start, so their rounding
/// stays within [`geom_core::tolerance::ADMISSION_FLOOR`], under the
/// `(K − 1)ε` between a gap read apart and `ε` (`geom_core::one_line`'s
/// own fit row measures it).
#[test]
fn a_gap_read_apart_is_a_real_gap_across_the_box() {
    let band = Band::new(1e-12, 1e-11).unwrap();
    let mut rng = test_utils::fuzz::start("check-9-gap-far");
    let (mut drawn, mut fired, mut long) = (0usize, 0usize, 0usize);
    while drawn < test_utils::fuzz::scaled(20_000) {
        let len = 10f64.powf(rng.range(-2.0, 3.54));
        let d = unit(&mut rng);
        // `a0` per axis where `a`'s far end stays in the box too.
        let axis = |c: f64, rng: &mut test_utils::fuzz::Rng| {
            let (lo, hi) = (-1e3 - (c * len).min(0.0), 1e3 - (c * len).max(0.0));
            (lo < hi).then(|| rng.range(lo, hi))
        };
        let (Some(x), Some(y), Some(z)) = (
            axis(d.x, &mut rng),
            axis(d.y, &mut rng),
            axis(d.z, &mut rng),
        ) else {
            continue;
        };
        let b_len = len * rng.range(0.01, 0.33);
        let read = read_apart(&mut rng, (Point3::new(x, y, z), d, len), b_len, band);
        let Some((points, sound)) = read else {
            drawn += 1;
            continue;
        };
        if !in_box(&points) {
            continue;
        }
        drawn += 1;
        fired += 1;
        long += usize::from(len > 1500.0);
        assert!(
            sound,
            "read apart, but the real gap is within ε: {points:?} — {}",
            test_utils::fuzz::replay()
        );
    }
    assert!(
        fired > 100 && long > 10,
        "only {fired} draws read apart, {long} past 1.5 km: the sweep does not reach the gap"
    );
}

/// **Past the session box a gap read apart can be no real gap, and check
/// 9 never reads one there.** [`read_apart`]'s segments up to `10⁶` m out
/// and `3·10⁶` m long: there a projection's rounding, about `u` of the
/// segment's length, passes the band, and the plain gap reads some
/// pairs apart whose real gap is within `ε`. Every such pair has a point
/// past the box, and a body holding one is refused at the finished-body
/// gate, alone, before check 9 runs
/// (`session_box::tests::a_body_past_the_session_box_is_refused_at_the_finished_body_gate`).
#[test]
fn past_the_box_a_gap_read_apart_may_be_no_real_gap() {
    let band = Band::new(1e-12, 1e-11).unwrap();
    let mut rng = test_utils::fuzz::start("check-9-gap-past-the-box");
    let mut misread = 0usize;
    for _ in 0..test_utils::fuzz::scaled(20_000) {
        let far = 10f64.powf(rng.range(0.0, 6.0));
        let a0 = Point3::new(
            far * rng.range(-1.0, 1.0),
            far * rng.range(-1.0, 1.0),
            far * rng.range(-1.0, 1.0),
        );
        let len = 10f64.powf(rng.range(-2.0, 6.5));
        let d = unit(&mut rng);
        let Some((points, sound)) = read_apart(&mut rng, (a0, d, len), len, band) else {
            continue;
        };
        if sound {
            continue;
        }
        misread += 1;
        assert!(
            !in_box(&points),
            "a misread with every point in the box: {points:?} — {}",
            test_utils::fuzz::replay()
        );
    }
    assert!(
        misread > 0,
        "no misread past the box: the plain gap holds there too, and this row's claim is stale"
    );
}
