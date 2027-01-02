//! **Whether a ray goes into a line's wedge, drawn against the exact answer**
//! ([`strictly_inside`]): the angles and the runs say how deep it goes by a sine
//! and a product, and no decision door is asked.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_brep::LeverBounds;
use geom_core::test_support::fixture_lever;
use test_utils::fuzz;

test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/geom-brep/src/extent.rs",
    "crates/geom-core/src/k_stats.rs",
];

/// How far a sheet or a ray runs, from below and from above.
type Run = (f64, f64);

/// A wedge from the angle 0 round to `turn`, its two sheets' runs, and a ray at
/// `angle`.
#[derive(Clone, Copy, Debug)]
struct Pose {
    turn: f64,
    next: Run,
    own: Run,
    angle: f64,
    ray: Run,
}

impl Pose {
    fn exact(turn: f64, [next, own]: [f64; 2], (angle, ray): (f64, f64)) -> Self {
        let run = |r| (r, r);
        Self {
            turn,
            next: run(next),
            own: run(own),
            angle,
            ray: run(ray),
        }
    }

    /// The sine of the sheets' turn over the shorter of them, a magnitude at
    /// each bound.
    fn turned(&self) -> Run {
        let over = |a: f64, b: f64| self.turn.sin().abs() * a.min(b);
        (over(self.next.0, self.own.0), over(self.next.1, self.own.1))
    }

    /// **How deep the ray goes into the wedge**, at the least of its runs and
    /// at the greatest, least first: its distance past a sheet that it runs
    /// beside, over the shorter of the two. Beside neither, all of it is in or
    /// none; beside both, it is in past both of a wedge under a half turn, and
    /// past either of one over it.
    fn deep(&self) -> Run {
        let at = |next: f64, own: f64, ray: f64| {
            let past = |off: f64, sheet: f64| (off.cos() > 0.0).then(|| off.sin() * sheet.min(ray));
            match (past(self.angle, next), past(self.turn - self.angle, own)) {
                (Some(a), Some(b)) if self.turn > PI => a.max(b),
                (Some(a), Some(b)) => a.min(b),
                (Some(a), None) | (None, Some(a)) => a,
                (None, None) if self.angle.rem_euclid(TAU) < self.turn => f64::INFINITY,
                (None, None) => f64::NEG_INFINITY,
            }
        };
        let (a, b) = (
            at(self.next.0, self.own.0, self.ray.0),
            at(self.next.1, self.own.1, self.ray.1),
        );
        (a.min(b), a.max(b))
    }

    /// What the reader says at `T`; `None` for two sheets along one ray, which
    /// [`wedge`] hands on to no one.
    fn asked<T: geom_brep::ScalarLanes>(&self, band: Band) -> Option<Result<bool, WedgeRefusal>> {
        if self.turn.cos() > 0.0 && self.turned().0 < 1.01 * band.escalate() {
            return None;
        }
        let run = |(below, above): Run| {
            let lever = |r| fixture_lever(T::from_f64(r));
            if below == above {
                LeverBounds::Exact(lever(below))
            } else {
                LeverBounds::Between {
                    below: lever(below),
                    above: lever(above),
                }
            }
        };
        let way = |t: f64| Vec3::new(T::from_f64(t.cos()), T::from_f64(t.sin()), T::zero());
        // A ray is read by its direction and run alone, so no face is read.
        let sheet = |dir, far, outward_ccw| Sheet {
            ray: WedgeRay { dir, run: run(far) },
            face: FaceKey::default(),
            outward_ccw,
        };
        let wedge = Wedge {
            axis: Vec3::new(T::zero(), T::zero(), T::one()),
            edge: EdgeKey::default(),
            at: Point3::origin(),
            own: sheet(way(self.turn), self.own, true),
            next: sheet(way(0.0), self.next, false),
            inside: way(0.5 * self.turn),
            tied: None,
        };
        let ray = WedgeRay {
            dir: way(self.angle),
            run: run(self.ray),
        };
        Some(strictly_inside(
            &Body::new(),
            &wedge,
            WedgeProbe::Ray(ray),
            band,
        ))
    }

    /// Holds the reader to the exact answer at `T`: past K·ε is inside, no more
    /// than ε is not, and it refuses only where that depth or the turn of the
    /// sheets is between the two.
    fn hold<T: geom_brep::ScalarLanes>(&self, lane: &str) {
        let band = Band::linear(Tol::witness()).unwrap();
        let Some(said) = self.asked::<T>(band) else {
            return;
        };
        // A hundredth for what the angles and their sines are rounded by.
        let (zero, wide) = (0.99 * band.zero(), 1.01 * band.escalate());
        let between = |(low, high): Run| high > zero && low < wide;
        let deep = self.deep();
        let holds = match said {
            Ok(true) => deep.0 > 0.99 * band.escalate(),
            Ok(false) => deep.1 < 1.01 * band.zero(),
            Err(_) => between(deep) || between(self.turned()),
        };
        assert!(
            holds,
            "{lane}: {self:?} goes {deep:?} in, and reads {said:?}; {}",
            fuzz::replay()
        );
    }
}

/// **The reader answers as the angles and the runs do**, over turns near a
/// quarter, a half, three quarters and a whole one and anywhere, runs of the
/// two sheets and of the ray up to 1000 times apart, known exactly and between
/// two bounds, and rays near a sheet, opposite to one, square to one and
/// anywhere. Near is by up to 200 zeros over one of the three runs.
#[test]
fn a_ray_is_inside_a_wedge_where_the_angles_and_the_runs_say() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    let mut draws = fuzz::start("census::strictly_inside");
    for _ in 0..fuzz::scaled(40_000) {
        let runs = [(); 3].map(|()| {
            let run = draws.log_uniform(2e-3, 2.0);
            let above = if draws.below(4) == 0 {
                run * draws.range(1.0, 3.0)
            } else {
                run
            };
            (run, above)
        });
        let quarter = f64::from(1 + u32::try_from(draws.below(4)).unwrap()) * FRAC_PI_2;
        let turn = if draws.below(5) == 0 {
            draws.range(0.0, TAU)
        } else {
            near_to(&mut draws, &runs, zero, quarter)
        };
        if !(0.0..TAU).contains(&turn) {
            continue;
        }
        let from = [0.0, turn][draws.below(2)];
        let by = f64::from(u32::try_from(draws.below(4)).unwrap()) * FRAC_PI_2;
        let angle = if draws.below(5) == 0 {
            draws.range(0.0, TAU)
        } else {
            near_to(&mut draws, &runs, zero, from + by)
        };
        let [next, own, ray] = runs;
        let pose = Pose {
            turn,
            next,
            own,
            angle,
            ray,
        };
        pose.hold::<f64>("f64");
        pose.hold::<geom_core::Interval>("Interval");
    }
}

/// An angle within 200 zeros of `middle`, over one of `runs`.
fn near_to(draws: &mut fuzz::Rng, runs: &[Run; 3], zero: f64, middle: f64) -> f64 {
    let over = runs[draws.below(3)].0;
    let zeros = draws.log_uniform(0.1, 200.0);
    let way = [-1.0, 0.0, 1.0][draws.below(3)];
    middle + way * zeros * zero / over
}

/// **A half turn's wedge holds a ray past the sheet that it runs beside**: 90
/// zeros past the long sheet, which is 0.9 over the short one, and the other
/// way about, 0.9 past the short sheet with a long one opposite.
#[test]
fn a_half_turn_is_read_by_the_sheet_beside_the_ray() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (long, short) = (2.0, 0.02);
    let off = |zeros: f64, run: f64| zeros * band.zero() / run;
    for (sheets, angle, ray, inside) in [
        ([short, long], PI - off(90.0, long), long, true),
        ([long, short], off(90.0, long), long, true),
        ([long, short], PI - off(0.9, short), long, false),
        ([short, long], off(0.9, short), long, false),
    ] {
        let pose = Pose::exact(PI, sheets, (angle, ray));
        for said in [
            pose.asked::<f64>(band),
            pose.asked::<geom_core::Interval>(band),
        ] {
            assert_eq!(said, Some(Ok(inside)), "{pose:?}");
        }
    }
}

/// **The middle of the material about a slit is inside**, for a ray so short
/// that the slit is open by 0.4 zeros over it.
#[test]
fn a_short_ray_opposite_to_a_slit_is_inside() {
    let band = Band::linear(Tol::witness()).unwrap();
    let pose = Pose::exact(TAU - 40.0 * band.zero(), [1.0, 1.0], (PI, 0.01));
    for said in [
        pose.asked::<f64>(band),
        pose.asked::<geom_core::Interval>(band),
    ] {
        assert_eq!(said, Some(Ok(true)), "{pose:?}");
    }
}
