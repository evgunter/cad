//! **The walk over a box against its members** ([`super::Curve3`]'s
//! `walk_kept`): a member whose piece's reach is within the zero stops there,
//! and may refuse where the box halves the piece and shows it clear.

use crate::Curve3;
use geom_core::lift::Embed;
use geom_core::test_support::members::{Draw, Tally, band, off, trial};
use geom_core::{Decide, Interval, Point3, Tol};

fn said(read: Result<super::Clearance, super::CarrierRefusal>) -> Option<bool> {
    match read {
        Ok(super::Clearance::Clear) => Some(true),
        Ok(super::Clearance::Near(Ok(_))) => Some(false),
        Ok(super::Clearance::Near(Err(_))) | Err(_) => None,
    }
}

/// A straight spline along `z`, `slow` metres a parameter up to its knot at
/// 1 and `fast` past it.
fn two_speeds(slow: f64, fast: f64) -> Curve3<f64> {
    let at = |z: f64| Point3::new(0.0, 0.0, z);
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 2.0], 1).unwrap(),
            vec![at(0.0), at(slow), at(slow + fast)],
            vec![1.0; 3],
        )
        .unwrap(),
    ))
}

/// **A walk whose span ends about a knot answers over a box as its members
/// do.** A member that ends short of the knot reads its piece at the slow
/// span's speed, and may stop within the zero, where the fast one's, which the
/// box needs to bound the piece, is past it. Red where the box reads that bound
/// alone and not the least a member may read
/// ([`crate::SpeedsBySpan::over`]): its reach then does not hold the member's,
/// and it halves, clears and leaves nothing.
#[test]
fn a_span_that_ends_about_a_knot_is_clear_where_its_members_are() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut tally = Tally::default();
    let mut draw = Draw(0x11_234);
    let lines = [1.5, 2.0, 3.0, 30.0].map(|fast| {
        let line = two_speeds(1.0, fast);
        (fast, line.fixture_at::<Interval>(Embed), line)
    });
    for _ in 0..90 {
        let (fast, boxed, line) = &lines[draw.pick(&[0, 1, 2, 3])];
        let half = draw.pick(&[0.01, 0.1]) * eps;
        // The end about the knot, or all of the box on one side of it.
        let c = draw.pick(&[0.3, 0.6, -0.6, 1.5, -1.5]) * half;
        let long = draw.pick(&[1.2, 1.6, 1.8]) * eps;
        let gap = draw.pick(&[10.3, 10.5, 10.8, 11.5, 12.0]) * eps;
        fn read<T: Decide>(
            line: &Curve3<T>,
            p: T,
            (long, gap, c): (f64, f64, f64),
        ) -> Option<bool> {
            let q = Point3::new(T::from_f64(gap), T::zero(), T::from_f64(1.0 - long / 2.0));
            let span = (T::from_f64(1.0 - long), off(p, (1.0, c, 1.0)));
            said(line.clear_of(q, span, band(Tol::witness())))
        }
        let pose = (long, gap, c);
        trial(
            &mut tally,
            (half, tol),
            |p| read(boxed, p, pose),
            |p| read(line, p, pose),
            || format!("fast {fast} long {long:e} gap {gap:e} c {c:e} ±{half:e}"),
        );
    }
    tally.holds("a span that ends about a knot", 5);
    assert!(tally.open > 5, "{tally:?}");
}

/// **A walk whose span ends about a knot answers over a box as its members
/// do.** A member that ends short of the knot reads its piece at the slow
/// span's speed, and may stop within the zero, where the fast one's, which the
/// box needs to bound the piece, is past it. Red where the box reads that bound
/// alone and not the least a member may read
/// ([`crate::SpeedsBySpan::over`]): its reach then does not hold the member's,
/// and it halves, clears and leaves nothing.
#[test]
fn rv2_the_knots_draw_now_longer() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut tally = Tally::default();
    let mut draw = Draw(0x11_234);
    let lines = [1.5, 2.0, 3.0, 30.0].map(|fast| {
        let line = two_speeds(1.0, fast);
        (fast, line.fixture_at::<Interval>(Embed), line)
    });
    for _ in 0..4000 {
        let (fast, boxed, line) = &lines[draw.pick(&[0, 1, 2, 3])];
        let half = draw.pick(&[0.01, 0.1]) * eps;
        // The end about the knot, or all of the box on one side of it.
        let c = draw.pick(&[0.3, 0.6, -0.6, 1.5, -1.5]) * half;
        let long = draw.pick(&[1.2, 1.6, 1.8]) * eps;
        let gap = draw.pick(&[10.3, 10.5, 10.8, 11.5, 12.0]) * eps;
        fn read<T: Decide>(
            line: &Curve3<T>,
            p: T,
            (long, gap, c): (f64, f64, f64),
        ) -> Option<bool> {
            let q = Point3::new(T::from_f64(gap), T::zero(), T::from_f64(1.0 - long / 2.0));
            let span = (T::from_f64(1.0 - long), off(p, (1.0, c, 1.0)));
            said(line.clear_of(q, span, band(Tol::witness())))
        }
        let pose = (long, gap, c);
        trial(
            &mut tally,
            (half, tol),
            |p| read(boxed, p, pose),
            |p| read(line, p, pose),
            || format!("fast {fast} long {long:e} gap {gap:e} c {c:e} ±{half:e}"),
        );
    }
    println!("{tally:?}");
    tally.holds("a span that ends about a knot", 5);
    assert!(tally.open > 5, "{tally:?}");
}

/// The walk on every kind it reads, its span and the point both moving.
#[test]
fn a_walk_over_a_box_is_every_members_on_each_kind() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut draw = Draw(0x11_235);
    let kinds: [(&str, Curve3<f64>); 4] = [
        ("line", two_speeds(1.0, 1.0)),
        ("ellipse", super::rows::ellipse(2.0, 1.0)),
        ("spiric", super::rows::spiric()),
        ("spline", super::rows::spline()),
    ];
    for (what, c) in &kinds {
        let boxed: Curve3<Interval> = c.fixture_at(Embed);
        let mut tally = Tally::default();
        for _ in 0..250 {
            let t0 = 0.2 + 0.001 * f64::from(u32::try_from(draw.word() % 500).unwrap());
            let speed = c.deriv(t0).norm();
            let pieces = f64::from(1u32 << draw.pick(&[1, 2, 3, 4]));
            let long = pieces * draw.pick(&[0.95, 0.999, 1.001, 1.05, 1.9]) * eps / speed;
            let d = c.deriv(t0) / speed;
            let n = d.cross(geom_core::Vec3::new(0.3, 0.5, 0.8)).normalize();
            let gap = draw.pick(&[9.0, 9.9, 10.1, 10.5, 10.9, 11.5]) * eps;
            let at = c.eval(t0) + n * gap;
            let half = draw.pick(&[0.001, 0.02, 0.2]) * eps;
            let (k, m) = (
                draw.pick(&[1.0, -1.0, 3.0]) / speed,
                draw.pick(&[0.0, 0.0, 0.3]),
            );
            let ball = draw.pick(&[None, None, Some(0.5)]);
            let pose = (t0, long, k, m);
            fn read<T: Decide>(
                c: &Curve3<T>,
                p: T,
                (at, n): (Point3<f64>, geom_core::Vec3<f64>),
                ball: Option<f64>,
                (t0, long, k, m): (f64, f64, f64, f64),
            ) -> Option<bool> {
                let f = T::from_f64;
                let out = ball.unwrap_or(0.0);
                let x = |a: f64, n: f64| f(a) + f(n) * (f(out) + f(m) * p);
                let q = Point3::new(x(at.x, n.x), x(at.y, n.y), x(at.z, n.z));
                let span = (f(t0 - long / 2.0), f(t0 + long / 2.0) + f(k) * p);
                let b = band(Tol::witness());
                said(match ball {
                    None => c.clear_of(q, span, b),
                    Some(r) => c.clear_by(q, span, f(r), b),
                })
            }
            trial(
                &mut tally,
                (half, tol),
                |p| read(&boxed, p, (at, n), ball, pose),
                |p| read(c, p, (at, n), ball, pose),
                || format!("{what} {pose:?} gap {gap:e} ball {ball:?} ±{half:e}"),
            );
        }
        tally.holds(what, 10);
    }
}

/// **A piece whose reach straddles the zero is on the record**: a carrier whose
/// length moves with the box, and a point 10 to 11 zeros off it. Red where the
/// reach is asked as a test that prunes: a box then answers clear over a member
/// that refuses.
#[test]
fn a_piece_whose_reach_straddles_the_zero_is_on_the_record() {
    let tol = Tol::witness();
    let eps = tol.eps();
    fn read<T: Decide>(p: T, (pieces, c, gap, along): (f64, f64, f64, f64)) -> Option<bool> {
        let eps = Tol::witness().eps();
        let line = Curve3::Line(crate::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let long = off(p, (eps, c, 1.0)) * T::from_f64(pieces);
        let q = Point3::new(
            T::from_f64(gap),
            T::zero(),
            T::from_f64(along * pieces * eps),
        );
        said(line.clear_of(q, (T::zero(), long), band(Tol::witness())))
    }
    let mut draw = Draw(0x0a0d_1701);
    let mut tally = Tally::default();
    for _ in 0..350 {
        let pieces = f64::from(2u32 << draw.pick(&[0, 1, 2]));
        let c = draw.pick(&[-0.3, -0.05, 0.0, 0.05, 0.3]) * eps;
        let mut unit = || f64::from(u32::try_from(draw.word() % 1000).unwrap()) / 1000.0;
        let pose = (pieces, c, eps * (9.9 + 1.2 * unit()), unit());
        let half = draw.pick(&[0.02, 0.2]) * eps;
        trial(
            &mut tally,
            (half, tol),
            |p| read(p, pose),
            |p| read(p, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    tally.holds("a reach about the zero", 30);
    assert!(tally.open > 30, "{tally:?}");
}
