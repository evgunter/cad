//! **A crossing beside a whole turn's seam is found from either side of it**
//! ([`super::Span::search_run`]): a search for the closest pair ends at no
//! end of a span that goes on at its other.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::Curve3;
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};
use test_utils::fuzz;

use super::{Hit, Meetings, Span, meet};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn circle(c: Point3<f64>, n: Vec3<f64>, u: Vec3<f64>, r: f64) -> Curve3<f64> {
    Curve3::circle(c, n, Size::fixture(r), u)
}

/// Each meeting's point, and that it names a parameter on its own span.
fn places(met: &Meetings<f64>, spans: [&Span<'_, f64>; 2]) -> Vec<Point3<f64>> {
    let on = |span: &Span<'_, f64>, hit: Hit<f64>| {
        if let Hit::On { t, .. } = hit {
            let (t0, t1) = span.params();
            assert!((t0 - 1e-9..=t1 + 1e-9).contains(&t), "{t} off {t0} to {t1}");
        }
    };
    for m in &met.points {
        on(spans[0], m.on_a);
        on(spans[1], m.on_b);
    }
    met.points.iter().map(|m| m.point).collect()
}

/// **Two rims that cross beside one's seam meet twice wherever the seam
/// stands**: two circles of one size, their planes a microradian apart,
/// the first moved along its own zero direction by picometres. They pass 5e-14 m from each other, so each meets
/// the other's plane about 2e-7 m off the crossing, where the search starts,
/// and the seam is 2.3e-7 m off it: the start lands now on one side of the
/// seam and now on the other. Found by the
/// review of PR 11110. Red where a polish is held to a whole turn's ends:
/// 49 of the 61 are refused on `MeetRead::Window`.
#[test]
fn two_rims_that_cross_beside_a_seam_meet_twice() {
    let v = Vec3::new;
    let u = v(-0.297_074_698_028_431, 0.954_854_242_170_665_8, 0.0);
    let r = 3.417_086_288_844_676;
    let b = circle(
        Point3::new(
            -1.049_771_502_801_15,
            -0.902_736_903_989_833_1,
            -2.796_110_969_362_56,
        ),
        v(
            0.874_426_654_404_204_9,
            0.272_052_029_338_641_6,
            -0.401_703_521_767_230_7,
        ),
        v(
            0.484_858_219_535_997_95,
            -0.519_121_312_584_896_8,
            0.703_864_738_261_916,
        ),
        r,
    );
    let on_b = Span::new(&b, (-0.911_250_504_060_629_8, 5.371_934_803_118_957));
    for k in -30..=30 {
        let by = 1.23e-11 * f64::from(k) / 30.0;
        let at = Point3::new(
            1.510_057_660_230_29,
            -0.106_321_196_491_896_03,
            3.315_492_880_836_738,
        );
        let n = v(
            0.874_427_048_674_593,
            0.272_052_152_004_228_94,
            -0.401_702_580_444_921_74,
        );
        let a = circle(at + u * by, n, u, r);
        let on_a = Span::new(&a, (-1.353_685_328_414_433_2, 4.929_499_978_765_153));
        for (x, y) in [(&on_a, &on_b), (&on_b, &on_a)] {
            let met = meet(x, y, band()).unwrap_or_else(|e| panic!("moved by {by:e}: {e:?}"));
            assert_eq!(places(&met, [x, y]).len(), 2, "moved by {by:e}: {met:?}");
        }
    }
}

/// A unit direction square to `n`, drawn, and the one square to both.
fn about(rng: &mut fuzz::Rng, n: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>) {
    let x = n.orthonormal_basis().0;
    let phi = rng.range(-3.1, 3.1);
    let u = x * phi.cos() + n.cross(x) * phi.sin();
    (u, n.cross(u))
}

/// **Where the seam stands changes no meeting.** A whole circle, and a whole
/// circle or a line that pass within a tenth of the zero of each other, their planes from a hundredth
/// of a microradian apart, the crossing at a definite angle. The two are read
/// with the first's seam far from the crossing, and then with it from thirty
/// nanometres to ten microns off the second, either side of where that
/// reading met. The near seam answers with as many meetings, at the same
/// points, in either order. Red where a polish is held to a whole turn's ends.
#[test]
fn where_a_whole_turns_seam_stands_changes_no_meeting() {
    let mut rng = fuzz::start("where_a_whole_turns_seam_stands_changes_no_meeting");
    for _ in 0..fuzz::scaled(300) {
        let n = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.3).normalize();
        let (out, across) = about(&mut rng, n);
        let p = Point3::new(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0), 0.7);
        let (ra, rb) = (rng.log_uniform(0.1, 10.0), rng.log_uniform(0.1, 10.0));
        let (lean, tilt) = (rng.range(0.1, 3.0), rng.log_uniform(1e-8, 1e-3));
        let (axis, _) = about(&mut rng, n);
        let nb = (n + axis * tilt).normalize();
        let ub = out * lean.cos() + across * lean.sin();
        let ub = (ub - nb * ub.dot(nb)).normalize();
        // They pass each other by far less than the zero, and the first meets
        // the other's plane off the crossing by that over the planes' angle.
        let miss = nb * rng.log_uniform(1e-15, 1e-10);
        // The first's zero direction stands off the crossing.
        let (zero, _) = about(&mut rng, n);
        let a = circle(p - out * ra, n, zero, ra);
        let line = rng.below(3) == 0;
        let (b, over) = if line {
            let along = nb.cross(ub).normalize();
            (
                Curve3::line(p + miss, UnitVec3::checked(along)),
                (-1.0, 1.0),
            )
        } else {
            let from = rng.range(-3.0, 3.0);
            (circle(p - ub * rb + miss, nb, ub, rb), (from, from + TAU))
        };
        let on_b = Span::new(&b, over);
        let at = out.dot(n.cross(zero)).atan2(out.dot(zero));
        let from = |t: f64| Span::new(&a, (t, t + TAU));
        // A pair the band refuses, or that meets elsewhere, places no seam.
        let Ok(far) = meet(&from(at + TAU / 4.0), &on_b, band()) else {
            continue;
        };
        let met = far.points.iter().find(|m| (m.point - p).norm() < 1e-3);
        let Some(Hit::On { t, .. }) = met.map(|m| m.on_a) else {
            continue;
        };
        // The seam is an end of the span, so it stands clear of the second.
        let clear = rng.log_uniform(3.0 * band().escalate(), 1e-5);
        let off = clear / (ra * lean.sin()) * [1.0, -1.0][rng.below(2)];
        let near = from(t + off);
        for [x, y] in [[&near, &on_b], [&on_b, &near]] {
            let got = meet(x, y, band()).unwrap_or_else(|e| {
                panic!("seam {off:e} off: {e:?}; {a:?} {b:?}; {}", fuzz::replay())
            });
            let got = places(&got, [x, y]);
            let same = |p: &Point3<f64>| {
                let near = |m: &super::Meeting<f64>| (*p - m.point).norm() < band().escalate();
                far.points.iter().any(near)
            };
            assert!(
                got.len() == far.points.len() && got.iter().all(same),
                "seam {off:e} off: {got:?} and {far:?}; {}",
                fuzz::replay()
            );
        }
    }
}
