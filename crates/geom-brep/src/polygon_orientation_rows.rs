//! **[`PolygonOrientation::of_polygon`] against its contract**: the sign
//! read off each float's bits in big integers, over families written
//! down here, and the rows at the edge of its exact span.
#![allow(clippy::unwrap_used, clippy::panic)]

use num_bigint::{BigInt, Sign};

use geom_core::pow2;

use super::PolygonOrientation;

use PolygonOrientation::{Clockwise, CounterClockwise};

/// `1 + ε` and `1 + 2ε`, ε the spacing of floats at 1.
const ONE_UP: f64 = 1.0_f64.next_up();
const TWO_UP: f64 = ONE_UP.next_up();

/// `x` as `m·2^e` with `m` an integer (zero for zero).
fn parts(x: f64) -> (i64, i32) {
    let bits = x.to_bits();
    let biased = i32::try_from((bits >> 52) & 0x7ff).unwrap();
    let fraction = i64::try_from(bits & ((1 << 52) - 1)).unwrap();
    let (m, e) = if biased == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1 << 52), biased - 1075)
    };
    (if x < 0.0 { -m } else { m }, e)
}

/// Twice the polygon's exact area, times `2^(−2·base)`, and `base`.
fn exact_twice(points: &[[f64; 2]]) -> (BigInt, i32) {
    let base = points.iter().flatten().map(|&c| parts(c).1).min().unwrap();
    let int = |c: f64| {
        let (m, e) = parts(c);
        BigInt::from(m) << usize::try_from(e - base).unwrap()
    };
    let n = points.len();
    let mut sum = BigInt::from(0);
    for i in 0..n {
        let ([pu, pv], [qu, qv]) = (points[i], points[(i + 1) % n]);
        sum += int(pu) * int(qv) - int(qu) * int(pv);
    }
    (sum, base)
}

/// The orientation the exact area has.
fn oracle(points: &[[f64; 2]]) -> Option<PolygonOrientation> {
    match exact_twice(points).0.sign() {
        Sign::Plus => Some(CounterClockwise),
        Sign::Minus => Some(Clockwise),
        Sign::NoSign => None,
    }
}

/// Whether every nonzero coordinate is at least `2⁻⁹⁶¹` times the
/// largest: the span inside which the doc promises the exact sign.
/// Scaling by a power of two is exact short of overflow, and one that
/// overflows is past the largest anyway.
fn inside_the_span(points: &[[f64; 2]]) -> bool {
    let largest = points.iter().flatten().fold(0.0_f64, |m, c| m.max(c.abs()));
    points
        .iter()
        .flatten()
        .all(|&c| c == 0.0 || c.abs() * pow2(961) >= largest)
}

/// Whether twice the exact area is below `n·2⁻¹⁵⁴⁴` times the largest
/// coordinate squared: the area the doc says may read as none.
fn may_read_none(points: &[[f64; 2]]) -> bool {
    let (twice, base) = exact_twice(points);
    let largest = points.iter().flatten().fold(0.0_f64, |m, c| m.max(c.abs()));
    let (m, e) = parts(largest);
    let square = (BigInt::from(m) * BigInt::from(m)) << usize::try_from(2 * (e - base)).unwrap();
    (twice.magnitude().clone() << 1544_usize)
        < (square * BigInt::from(points.len())).magnitude().clone()
}

/// What the doc says of `points`: inside the span the exact sign; past
/// it the exact sign, or none for an area the doc's bound admits.
fn holds(what: &str, points: &[[f64; 2]]) {
    let read = PolygonOrientation::of_polygon(points);
    let exact = oracle(points);
    if inside_the_span(points) {
        assert_eq!(read, exact, "{what}: inside the exact span, the exact sign");
    } else if read.is_some() {
        assert_eq!(
            read, exact,
            "{what}: past the span, a sign read is the exact one"
        );
    } else {
        assert!(
            may_read_none(points),
            "{what}: past the span, none read for an area above the doc's bound"
        );
    }
}

/// `n` points round a circle of radius `r` about `c`, from angle `t0`.
fn circle(c: [f64; 2], r: f64, n: usize, t0: f64) -> Vec<[f64; 2]> {
    (0..n)
        .map(|k| {
            #[allow(clippy::cast_precision_loss)]
            let t = t0 + core::f64::consts::TAU * k as f64 / n as f64;
            [c[0] + r * libm::cos(t), c[1] + r * libm::sin(t)]
        })
        .collect()
}

/// Out along `out` and back through the same points.
fn retraced(out: &[[f64; 2]]) -> Vec<[f64; 2]> {
    out.iter()
        .copied()
        .chain(out[1..out.len() - 1].iter().rev().copied())
        .collect()
}

/// Up an ulp, unchanged, or down an ulp, by `k`.
fn nudged(x: f64, k: usize) -> f64 {
    match k % 3 {
        0 => x.next_up(),
        1 => x,
        _ => x.next_down(),
    }
}

/// `count` polygons of 1 to 12 points, each coordinate of random sign
/// and fraction with its exponent uniform over −1074..=1023: spans of
/// every width. Some land near the loss threshold, where a threshold
/// set too high reads none for an area above the doc's bound; none here
/// is read wrong by one set too low, which the written-out
/// `the_loss_threshold_reads_no_wrong_sign_and_no_needless_none` holds. A
/// fixed seed, as a fixture's name: the polygons are too many to write
/// out, and each is read against the oracle, not against a stored
/// answer.
fn scattered(count: usize) -> Vec<(String, Vec<[f64; 2]>)> {
    let mut state: u64 = 0x5eed_0fa4_ea00;
    let mut next = || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let mut coordinate = || {
        let bits = next();
        let exponent = i32::try_from(bits % 2098).unwrap() - 1074;
        #[allow(clippy::cast_precision_loss)]
        let fraction = 1.0 + (bits >> 12) as f64 * pow2(-52);
        let magnitude = fraction * pow2(exponent);
        if bits & 1 == 0 { magnitude } else { -magnitude }
    };
    (0..count)
        .map(|k| {
            let n = 1 + k % 12;
            let points = (0..n).map(|_| [coordinate(), coordinate()]).collect();
            (format!("scattered polygon {k}"), points)
        })
        .collect()
}

/// **Every family reads as the doc says**, against the sign the
/// coordinates' own bits give in big integers. Families written down:
/// side counts about the expansion's compress boundary (every 32
/// points), retraced loops exact and an ulp off, collinear runs an ulp
/// off their line far from the origin, tiny circles far out, mixed
/// magnitudes inside the span, subnormal coordinates, and spans just
/// inside and past `2⁹⁶¹`; and 2000 seeded polygons whose coordinates
/// span every width ([`scattered`]). Each polygon is also read reversed. Red where a sign is read that the area does not
/// have, or none for an area the doc's bound does not admit.
#[test]
fn every_family_reads_its_exact_sign_or_the_docs_none() {
    let mut family: Vec<(String, Vec<[f64; 2]>)> = Vec::new();
    for n in [31, 32, 33, 34, 64, 65] {
        family.push((
            format!("{n}-gon far out"),
            circle([977.1, -883.9], 1e-3, n, 0.1),
        ));
        family.push((
            format!("{n}-gon about the origin"),
            circle([0.0, 0.0], 2.5, n, 0.3),
        ));
        let line: Vec<[f64; 2]> = (0..n)
            .map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let t = k as f64 / n as f64;
                [nudged(1e6 + 3.0 * t, k), nudged(-2e5 + 7.0 * t, k + 1)]
            })
            .collect();
        family.push((format!("{n} points an ulp off a line far out"), line));
        let out = circle([-640.0, 512.5], 0.37, n / 2 + 2, 0.7);
        let back = retraced(&out);
        family.push((format!("{n}: a retraced arc"), back.clone()));
        for at in [1, back.len() / 2, back.len() - 1] {
            let mut off = back.clone();
            off[at][at % 2] = off[at][at % 2].next_up();
            family.push((format!("{n}: a retraced arc, point {at} an ulp off"), off));
        }
    }
    for r in [1e-9, 1e-12, 3e-15] {
        for n in [3, 5, 8] {
            family.push((
                format!("a circle of radius {r:e} at 1e6, {n} points"),
                circle([1e6, 1e6], r, n, 0.2),
            ));
        }
    }
    for (big, small) in [(1e100, 1e-100), (1e150, 1.0), (1.0, 1e-280)] {
        family.push((
            format!("magnitudes {big:e} and {small:e}"),
            vec![
                [big, 0.0],
                [big, small],
                [small, small],
                [-small, big],
                [-big, -small],
            ],
        ));
    }
    let q = pow2(-1022) * pow2(-52);
    family.push((
        "subnormal".into(),
        vec![[0.0, 0.0], [3.0 * q, 0.0], [q, 5.0 * q]],
    ));
    family.push((
        "subnormal, retraced".into(),
        retraced(&[[q, 2.0 * q], [7.0 * q, 3.0 * q], [9.0 * q, 11.0 * q]]),
    ));
    family.push((
        "subnormal beside 1".into(),
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, q], [q, q]],
    ));
    for t in [pow2(-960), pow2(-961), pow2(-962), pow2(-1000)] {
        let (a, b) = (t * ONE_UP, t * TWO_UP);
        family.push((
            format!("a square of side {t:e} beside a spike to 1"),
            vec![
                [0.0, 0.0],
                [1.0, 0.0],
                [0.0, 0.0],
                [a, 0.0],
                [a, b],
                [0.0, b],
            ],
        ));
        family.push((
            format!("a sliver at {t:e} beside a spike to 1"),
            vec![[0.0, 0.0], [1.0, 0.0], [0.0, 0.0], [a, t], [b, a]],
        ));
    }
    family.extend(scattered(2000));
    for (what, points) in &family {
        holds(what, points);
        let reversed: Vec<[f64; 2]> = points.iter().rev().copied().collect();
        holds(&format!("{what}, reversed"), &reversed);
    }
}

/// **The reviewer's triangle, alone and beside a spike.** The triangle
/// (0, 0), (x(1+ε), x), (x(1+2ε), x(1+ε)) at x = 2⁻¹⁰⁰⁰ has twice the
/// area x²ε² = 2⁻²¹⁰⁴: alone its coordinates span nothing and it reads
/// counter-clockwise; out along a retraced spike to (1, 0) they span
/// 2¹⁰⁰⁰, and an area that far below the doc's bound reads none.
#[test]
fn the_reviewers_triangle_reads_ccw_alone_and_none_beside_a_spike() {
    let x = pow2(-1000);
    let triangle = [[0.0, 0.0], [x * ONE_UP, x], [x * TWO_UP, x * ONE_UP]];
    assert_eq!(
        oracle(&triangle),
        Some(CounterClockwise),
        "the fixture's own area"
    );
    assert_eq!(
        PolygonOrientation::of_polygon(&triangle),
        Some(CounterClockwise),
        "alone"
    );
    let spiked = [
        [0.0, 0.0],
        [1.0, 0.0],
        triangle[0],
        triangle[1],
        triangle[2],
    ];
    assert!(
        may_read_none(&spiked),
        "the fixture is under the doc's bound"
    );
    assert_eq!(
        PolygonOrientation::of_polygon(&spiked),
        None,
        "beside the spike"
    );
}

/// **Past the exact span a sign is never wrong.** Beside a spike to
/// (1, 0), scaled so 1 is `2⁴⁷⁶`, three products are 0.49, 0.49 and
/// 0.51 of the least subnormal: their sum 0.47 is positive, and each
/// rounds to the subnormal grid (0, 0 and 1), which sums to one
/// clockwise step. Red where the loss bound is not read.
#[test]
fn past_the_exact_span_a_rounded_sum_does_not_read_its_sign() {
    let s = pow2(-1013);
    let (lo, hi) = (0.49 * s, 0.51 * s);
    let points = [
        [0.0, 0.0],
        [1.0, 0.0],
        [0.0, 0.0],
        [lo, 0.0],
        [lo, s],
        [hi, s],
    ];
    assert_eq!(
        oracle(&points),
        Some(CounterClockwise),
        "the fixture's own area"
    );
    assert_eq!(PolygonOrientation::of_polygon(&points), None);
}

/// **A polygon past the span with a plain area reads its sign**: the
/// unit square with one coordinate 1e-300, both ways round.
#[test]
fn a_plain_area_past_the_span_reads_its_sign() {
    let square = [[0.0, 0.0], [1.0, 1e-300], [1.0, 1.0], [0.0, 1.0]];
    assert!(!inside_the_span(&square), "the fixture is past the span");
    assert_eq!(
        PolygonOrientation::of_polygon(&square),
        Some(CounterClockwise)
    );
    let mut reversed = square;
    reversed.reverse();
    assert_eq!(PolygonOrientation::of_polygon(&reversed), Some(Clockwise));
}

/// **Just inside the span the sign is exact, however small the area.**
/// A rectangle of sides `2⁻⁹⁶¹(1+ε)` and `2⁻⁹⁶¹(1+2ε)` beside a spike to
/// (1, 0): twice its area is about `2⁻¹⁹²¹`, far below the bound past
/// the span, and its products keep residuals of `2⁻¹⁰⁷³` scaled. Red
/// where the span is drawn a bit short.
#[test]
fn just_inside_the_span_a_tiny_area_reads_its_sign() {
    let t = pow2(-961);
    let (a, b) = (t * ONE_UP, t * TWO_UP);
    let points = [
        [0.0, 0.0],
        [1.0, 0.0],
        [0.0, 0.0],
        [a, 0.0],
        [a, b],
        [0.0, b],
    ];
    assert!(inside_the_span(&points), "the fixture is inside the span");
    assert!(
        may_read_none(&points),
        "the fixture is under the bound past the span"
    );
    assert_eq!(
        PolygonOrientation::of_polygon(&points),
        Some(CounterClockwise)
    );
}

/// **The sum does not overflow at any length**: a square at the largest
/// finite scale walked round `2²⁰` times. Each side adds twice its
/// corner's coordinate squared, so the sum grows with the count; with
/// the largest coordinate scaled to `[2⁵⁰⁰, 2⁵⁰¹)` it passed `2¹⁰²⁴` at
/// `2²²` sides.
#[test]
fn a_loop_wound_round_many_times_reads_its_sign() {
    let m = f64::MAX;
    let corners = [[m, m], [-m, m], [-m, -m], [m, -m]];
    let points: Vec<[f64; 2]> = corners.iter().copied().cycle().take(1 << 22).collect();
    assert_eq!(
        PolygonOrientation::of_polygon(&points),
        Some(CounterClockwise)
    );
}

/// **The loss threshold is four times the loss, neither less nor more**:
/// two polygons whose coordinates span the whole exponent range. Read
/// against a threshold far below the loss, the first reads
/// counter-clockwise where its area is clockwise; read against one far
/// above it, the second reads none for an area above the doc's bound.
#[test]
fn the_loss_threshold_reads_no_wrong_sign_and_no_needless_none() {
    let wrong_sign = [
        [5.836_787_145_748_743_6e-248, 5.115_783_369_439_569e-287],
        [1.391_867_736_515_619_6e-106, 2.210_367_487_192_876_5e227],
        [-5.094_076_205_988_781_6e-172, 5.110_383_548_863_945e21],
        [-2.896_726_300_460_46e-74, 6.217_550_341_634_604e-60],
        [-5.136_528_659_811_456e-265, 2.759_919_281_423_357e97],
        [2.521_602_983_305_560_6e-186, -1.511_157_274_518_286_5e23],
        [-2.932_235_342_902_765_7e-117, -7.833_138_320_634_66e281],
    ];
    assert_eq!(
        oracle(&wrong_sign),
        Some(Clockwise),
        "the first fixture's own area"
    );
    holds("the first", &wrong_sign);
    let needless_none = [
        [2.085_924_839_766_513_8e93, -1.848_519_040_885_585_5e-273],
        [-1.052_027_180_309_674_7e211, 2.475_880_078_570_760_5e27],
        [-1.323_836_658_528_823_3e-72, 8.079_938_515_820_432e-305],
        [-2.101_653_745_824_694_2e189, -5.653_910_607_290_83e73],
        [-3.925_593_227_096_992e-149, 1.142_987_391_282_275e-100],
        [4.000_481_670_964_358e307, 287_716_596_231.0],
        [-1.878_834_066_219_066_6e109, 3.430_964_277_000_937e-222],
        [-5.915_260_930_833_874e-272, 1.320_138_978_415_434e-162],
    ];
    assert!(
        !may_read_none(&needless_none),
        "the second fixture is above the bound"
    );
    holds("the second", &needless_none);
}

/// **Just past the exact span a product's residual is lost**: a polygon
/// whose smallest coordinates are `2⁻⁹⁶²` times its largest, out along
/// a spike to (1, 0), whose twice-area is `−t²ε²` with `t = 2⁻⁹⁶²`.
/// Its products' residuals underflow, so it reads none, not
/// counter-clockwise. Red where the exact span is drawn one step wide.
#[test]
fn just_past_the_span_a_lost_residual_reads_none() {
    let t = pow2(-962);
    let e1 = ONE_UP;
    let (e2, e3) = (e1.next_up(), e1.next_up().next_up());
    let o = [0.0, 0.0];
    let points = [
        o,
        [1.0, 0.0],
        o,
        [t * e1, 0.0],
        [0.0, t * e3],
        o,
        [0.0, t * e2],
        [t * e1, 0.0],
        o,
        [0.0, t * e2],
        [t * e1, 0.0],
        o,
        [t, 0.0],
        [0.0, t * e2],
    ];
    assert!(!inside_the_span(&points), "the fixture is past the span");
    assert_eq!(oracle(&points), Some(Clockwise), "the fixture's own area");
    assert_eq!(PolygonOrientation::of_polygon(&points), None);
}
