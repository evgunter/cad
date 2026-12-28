//! **Which curves get clear of the line they leave** ([`stands_clear`]), on a
//! plane: the line `v = 0`, its edge running up `u` from the origin.

use core::f64::consts::FRAC_PI_2;

use super::*;

/// The curve `h` read off the line over a square of half-side `size` about the
/// vertex, from its parameter `from` over `run`.
fn off(h: Harmonic, (from, run): (f64, f64), size: f64) -> Result<(), Unpresented> {
    let plane = floor();
    let reach = Presented::corner_rect(&plane, Map::Chart, ((-size, size), (-size, size)));
    leaves_line(
        vertex(1),
        &reach,
        false,
        &ChartCurve::harmonic_for_tests(h),
        (from, from + run),
        End::Start,
        (Axis::V, 1.0),
        Some(Sign::Positive),
        [iv0(0.0); 2],
        band(),
    )
}

/// `p0 + pa·cos t + pb·sin t + pl·t`, moved so that `from` is at the origin.
fn curve(from: f64, [pa, pb, pl]: [[f64; 2]; 3]) -> Harmonic {
    let (sin, cos) = from.sin_cos();
    let p0 = [0, 1].map(|i| -(pa[i] * cos + pb[i] * sin + pl[i] * from));
    let of = |p: [f64; 2]| p.map(iv0);
    Harmonic {
        p0: of(p0),
        pa: of(pa),
        pb: of(pb),
        pl: of(pl),
    }
}

fn refused() -> Result<(), Unpresented> {
    Err(Unpresented::Structural(Stuck::at(vertex(1))))
}

/// **A straight edge's own gap is its far end's**: rising by a tenth of the band
/// over its whole length it is on no side of the line, and by a hundred times the
/// band it is, in a cell of any size. Leaving **the other way** along the line it is
/// read however little it rises: the corner is a hair short of straight, and its
/// edges run apart. Red if the height alone is asked.
#[test]
fn a_curve_along_the_line_is_read_where_it_ends_past_the_band() {
    for size in [1.0, 1e-3, 1e-9] {
        for (rise, reads) in [
            (0.1 * band().zero(), false),
            (10.0 * band().escalate(), true),
        ] {
            let along = |way: f64| curve(0.0, [[0.0; 2], [0.0; 2], [way, rise]]);
            let want = if reads { Ok(()) } else { refused() };
            let what = format!("rising {rise:e} over a metre, a cell {size}");
            assert_eq!(off(along(1.0), (0.0, 1.0), size), want, "{what}");
            assert_eq!(off(along(-1.0), (0.0, 1.0), size), Ok(()), "back, {what}");
        }
    }
}

/// **Only the stretch before the first turn counts**: `v = sin t + t/10` from a
/// millionth of a radian before its first crest is under the band there at ε `1e-9`,
/// though it comes back up to `0.6` off the line further on. From a tenth of a
/// radian before the crest it is past the band at once. Red if the curve's greatest
/// height is asked, or its far end's.
#[test]
fn a_curve_that_turns_twice_is_read_by_its_first_stretch() {
    // The crest of `sin t + t/10`.
    let crest = FRAC_PI_2 + 0.1_f64.asin();
    for (before, reads) in [(0.1, true), (band().zero().sqrt() * 0.1, false)] {
        let from = crest - before;
        let h = curve(from, [[0.0; 2], [0.0, 1.0], [1.0, 0.1]]);
        let want = if reads { Ok(()) } else { refused() };
        assert_eq!(off(h, (from, 6.5), 0.1 * before), want, "{before:e} before");
    }
}

/// **A curve square to the line is read with its turn along the line beside the
/// vertex**: a circle's top or foot, which runs up or down the line's axis and
/// turns in `u` on the vertex and up to a rounding either side. Red if the turn is
/// looked for along the line.
#[test]
fn a_curve_square_to_the_line_is_read_whatever_it_does_along_it() {
    for by in [0.0, 1e-15, -1e-15, 1e-12, -1e-12, 1e-6, -1e-6] {
        for bulge in [1.0, -1.0] {
            let h = curve(by, [[bulge, 0.0], [0.0, 1.0], [0.0; 2]]);
            for size in [0.1, 1e-6] {
                assert_eq!(off(h.clone(), (by, 1.0), size), Ok(()), "{by:e}, {bulge}");
            }
        }
    }
}
