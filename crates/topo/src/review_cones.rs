//! Review only: corners tied within the tolerance, read whole. How often a cone
//! answers at a point and leaves `Unanswered` on the record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::{corner, gathered, unit};
use crate::review_trial::both;
use geom_core::k_stats::{Bracket, review};
use geom_core::test_support::members;
use geom_core::{Interval, Point3, Tol};
use test_utils::fuzz;

#[test]
fn review_tied_corners_leave_unanswered_beside_an_answer() {
    let mut rng = fuzz::Rng::from_seed(0x51);
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = members::band(tol);
    let mut n = [0usize; 6];
    let mut shown = 0;
    for _ in 0..40_000 {
        let p = Point3::origin();
        let mut fans = Vec::new();
        // One corner, or a corner beside its mirror, each at an apex of its own
        // within the tolerance.
        let e0 = unit(&mut rng);
        let e1 = e0.cross(unit(&mut rng)).normalize();
        let e = [e0, e1, e0.cross(e1)];
        let l = [0; 3].map(|_| rng.log_uniform(1e-3, 1.0));
        let apex = p + unit(&mut rng) * (eps * rng.range(0.0, 1.0));
        fans.extend(corner::<f64>(apex, e, l));
        if rng.range(0.0, 1.0) < 0.5 {
            let m = [-e[1], -e[0], -e[2]];
            let apex = p + unit(&mut rng) * (eps * rng.range(0.0, 1.0));
            fans.extend(corner::<f64>(apex, m, l));
        }
        let cone = gathered(p, fans);
        // By a face's plane.
        let (i, j, k) = (0, 1, 2);
        let r = rng.log_uniform(1e-2, 1.0);
        let q = e[i] * rng.range(-1.0, 1.0)
            + e[j] * rng.range(-1.0, 1.0)
            + e[k] * (eps * rng.range(-12.0, 12.0) / r);
        let q = super::Dir::row(q * r);
        let read = |base: bool| {
            review::BASE.with(|b| b.set(base));
            let bracket = Bracket::open();
            let got = cone.reads_over(q, super::ConeReading::ByApexes(band));
            let log = bracket.finish();
            review::BASE.with(|b| b.set(false));
            (got, log)
        };
        let ((new, nl), (old, ol)) = (read(false), read(true));
        assert_eq!(new, old, "the answer");
        n[0] += 1;
        n[1] += usize::from(new.is_some());
        n[2] += usize::from(new.is_some() && ol.escalations.is_empty() && !ol.left_open().any());
        let bad = new.is_some() && nl.escalations.is_empty() && nl.left_open().unanswered;
        n[3] += usize::from(bad);
        n[4] += usize::from(new.is_none() && nl.left_open().unanswered);
        n[5] += usize::from(new.is_some() && ol.left_open().unanswered);
        if bad && shown < 3 {
            shown += 1;
            eprintln!("REVIEW cone at a point: e {e:?} l {l:?} apex {apex:?} q {q:?}: {new:?} new {:?} old {:?}", nl.verdicts, ol.verdicts);
        }
    }
    eprintln!("REVIEW cones eps {eps:e}: read, answered, closed on base, answered beside Unanswered here, refused with Unanswered, answered beside Unanswered on base: {n:?}");
}

/// The same over boxes of the tie.
#[test]
fn review_a_tied_corner_over_a_box() {
    fn read<T: geom_core::Decide>(p: T, (e, l, gap, q, r): &([geom_core::Vec3<f64>; 3], [f64; 3], (geom_core::Vec3<f64>, f64), (geom_core::Vec3<f64>, (f64, f64, f64)), f64)) -> Option<super::Material> {
        let mut fans = corner::<T>(Point3::origin(), *e, *l);
        let by = super::lift::<T>(gap.0) * (T::from_f64(gap.1) + p * T::from_f64(0.3));
        for f in &mut fans {
            f.apex = f.apex + by;
        }
        let cone = gathered(Point3::origin(), fans);
        let q = (super::lift::<T>(q.0) + super::lift::<T>(e[2]) * members::off(p, q.1)) * T::from_f64(*r);
        cone.reads_over(super::Dir::row(q), super::ConeReading::ByApexes(members::band(Tol::witness())))
    }
    let mut rng = fuzz::Rng::from_seed(0x52);
    let sides = both(
        "a tied corner",
        (13, 6_000),
        &[0.02, 0.1, 0.45, 2.0],
        |draw, _| {
            let e0 = unit(&mut rng);
            let e1 = e0.cross(unit(&mut rng)).normalize();
            let e = [e0, e1, e0.cross(e1)];
            let l = [0; 3].map(|_| rng.log_uniform(1e-3, 1.0));
            let gap = (unit(&mut rng), rng.range(0.0, 0.9) * Tol::witness().eps());
            let flat = e[0] * rng.range(-1.0, 1.0) + e[1] * rng.range(-1.0, 1.0);
            (e, l, gap, (flat, crate::review_trial::by(draw, 0.0)), draw.pick(&[1.0, 0.3]))
        },
        read::<Interval>,
        read::<f64>,
    );
    let _ = <f64 as geom_core::Real>::zero();
    assert_eq!((sides[0].wrong, sides[0].refused), (0, 0), "{:?}", sides[0].shown);
}

/// Two mirrored corners apart by several ε, as `two_partners_off_the_point`
/// draws them, read here and as on the base.
#[test]
fn review_two_partners_apart_leave_a_question_open() {
    let mut rng = fuzz::Rng::from_seed(0x53);
    let zero = members::band(Tol::witness()).zero();
    let mut n = [0usize; 5];
    for _ in 0..12_000 {
        let tie = rng.log_uniform(3.0 * zero, 300.0 * zero);
        let base = unit(&mut rng);
        let e0 = unit(&mut rng);
        let e1 = e0.cross(unit(&mut rng)).normalize();
        let first = [e0, e1, e0.cross(e1)];
        let second = [first[0], first[2], first[1]].map(|e| -e);
        let other = if rng.below(2) == 0 { -base } else { unit(&mut rng) };
        let o = Point3::<f64>::origin();
        let solid = [(o + base * tie, first), (o + other * tie, second)];
        let fans = (solid.iter())
            .flat_map(|&(at, e)| corner(at, e, [0; 3].map(|_| rng.log_uniform(1e-6, 10.0))))
            .collect();
        let cone = gathered(o, fans);
        let e = solid[rng.below(2)].1;
        let (k, r) = (rng.below(3), rng.log_uniform(1e-6, 10.0));
        let (y, z) = (rng.range(-1.0, 1.0), rng.range(-3.0, 3.0) * tie / r);
        let y = if rng.below(2) == 0 { y } else { rng.range(-3.0, 3.0) * tie / r };
        let u = (e[k] + e[(k + 1) % 3] * y + e[(k + 2) % 3] * z).normalize();
        let q = super::Dir::row(u * r);
        let read = |base: bool| {
            review::BASE.with(|b| b.set(base));
            let bracket = Bracket::open();
            let got = cone.reads_over(q, super::ConeReading::ByApexes(members::band(Tol::witness())));
            let log = bracket.finish();
            review::BASE.with(|b| b.set(false));
            (got, log.left_open())
        };
        let ((new, nl), (old, ol)) = (read(false), read(true));
        assert_eq!(new, old, "the answer");
        n[0] += 1;
        n[1] += usize::from(new.is_some());
        n[2] += usize::from(new.is_some() && !ol.any());
        n[3] += usize::from(new.is_some() && !ol.any() && nl.any());
        n[4] += usize::from(new.is_none() && nl.unanswered);
    }
    eprintln!("REVIEW two partners eps {zero:e}: read, answered, closed on the base, of those open here, refused with Unanswered: {n:?}");
}
