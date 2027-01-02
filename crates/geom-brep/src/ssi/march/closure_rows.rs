//! **A loop is traced once round**, whatever its wall's chart is like and
//! wherever its seed stands, and closes on its seed and on no other strand
//! that passes near it.
//!
//! The lengths are held to what this file reads off the shapes itself: a
//! level curve followed ray by ray, or a closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::jet::Poly3;
use super::super::system::{ImplicitChartR2, ImplicitPairR3, LocalSystem, SectionSystem};
use super::{
    Ahead, Exit, HeldExit, MarchContext, MarchTol, Meeting, NormalPair, RectEnd, RectExit,
    SpaceEnd, StepperMode, TransversalityData, march, meeting,
};
use crate::ssi::ends::Ends;
use crate::ssi::{BranchEnd, SsiError, SsiOperand, TraceDecision};
use core::cell::Cell;
use core::f64::consts::{PI, TAU};
use geom::{Frame, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Vec3};

fn band() -> Band {
    Band::new(1.0e-9, 1.0e-8).unwrap()
}

fn context<const N: usize>(domain: [[f64; 2]; N]) -> MarchContext<N> {
    MarchContext {
        domain,
        extent: 1.0,
        tol: MarchTol::of(band()),
        max_steps: 60_000,
        spent: Default::default(),
    }
}

fn length(points: impl Iterator<Item = Point3<f64>>) -> f64 {
    let points: Vec<_> = points.collect();
    points.windows(2).map(|w| (w[1] - w[0]).norm()).sum()
}

/// A hill of height 1 near `u = 0.2`, the rest of the wall flat but for a
/// ramp at `u = 1`, biquadratic with its knots a fifth apart; its chart
/// laid in the plane by `at`.
fn hill(at: impl Fn(f64, f64) -> (f64, f64)) -> NurbsSurface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (0..49)
        .map(|n| {
            let (i, j) = (n / 7, n % 7);
            let raised = ((1..=2).contains(&i) && (2..=4).contains(&j)) || i == 6;
            let (x, y) = at(f64::from(i) / 6.0, f64::from(j) / 6.0);
            Point3::new(x, y, if raised { 1.0 } else { 0.0 })
        })
        .collect();
    NurbsSurface::new(k.clone(), k, control, vec![1.0; 49]).unwrap()
}

/// Where the ray at `angle` from the hill's top comes down to one half.
fn half_way_down(wall: &NurbsSurface<f64>, angle: f64) -> [f64; 2] {
    let on = |r: f64| [0.24 + r * angle.cos(), 0.5 + r * angle.sin()];
    let (mut inside, mut outside) = (0.0, 0.4);
    for _ in 0..60 {
        let r = 0.5 * (inside + outside);
        let [u, v] = on(r);
        if wall.eval(u, v).z > 0.5 {
            inside = r;
        } else {
            outside = r;
        }
    }
    on(inside)
}

/// The loop round the hill halfway up is one lap long on a chart laid
/// square, sheared either way, or stretched a hundredfold either way, from
/// seeds all round it and from one on a knot line.
///
/// Red where a return is read as the seed's distance through the chart's
/// scales against the step's length in metres: five laps from some seeds.
#[test]
fn a_loop_round_a_steep_hill_is_one_lap() {
    type Lay = fn(f64, f64) -> (f64, f64);
    let charts: [(&str, Lay); 6] = [
        ("square", |u, v| (u, v)),
        ("sheared along u", |u, v| (u + 8.0 * v, v)),
        ("sheared along v", |u, v| (u, v + 8.0 * u)),
        ("sheared both ways", |u, v| (u + 0.9 * v, v + 0.9 * u)),
        ("long in u", |u, v| (100.0 * u, v)),
        ("long in v", |u, v| (u, 100.0 * v)),
    ];
    let level = Surface::Plane {
        frame: Frame::new(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), Vec3::unit_x()),
    };
    for (chart, lay) in charts {
        let wall = hill(lay);
        let n = 20_000;
        let lap = length((0..=n).map(|k| {
            let [u, v] = half_way_down(&wall, TAU * f64::from(k) / f64::from(n));
            wall.eval(u, v)
        }));
        // The ray on which the loop crosses the knot line `u = 0.2`.
        let (mut before, mut after) = (0.5 * PI, PI);
        for _ in 0..60 {
            let m = 0.5 * (before + after);
            if half_way_down(&wall, m)[0] > 0.2 {
                before = m;
            } else {
                after = m;
            }
        }
        let rays = (0..12).map(|k| TAU * f64::from(k) / 12.0);
        for angle in rays.chain([before]) {
            let sys = ImplicitChartR2::new(&level, &wall);
            for direction in [1.0, -1.0] {
                let trace = march(
                    &sys,
                    &RectExit::chart_with(&[]),
                    half_way_down(&wall, angle),
                    context([[0.0, 1.0]; 2]),
                    StepperMode::Realized,
                    direction,
                    band(),
                )
                .unwrap_or_else(|e| panic!("{chart}, from {angle:.3}: {e:?}"));
                assert!(
                    matches!(trace.end, RectEnd::Closed),
                    "{chart}, from {angle:.3}: the level cut is a loop"
                );
                let went = length(trace.states.iter().map(|x| sys.point(x)));
                assert!(
                    (went / lap - 1.0).abs() < 1e-3,
                    "{chart}, from {angle:.3}: {:.4} laps",
                    went / lap
                );
            }
        }
    }
}

/// A plane cuts a thin cylinder lengthwise in an ellipse: from a seed in
/// the middle of one long side the other side runs back past it, nearer
/// than a step. The trace goes on to the seed.
///
/// Red where any strand within a step of the seed is read as a return: the
/// one going back refuses as the locus near itself.
#[test]
fn a_strand_that_runs_back_past_the_seed_does_not_close_the_loop() {
    for narrow in [5.0e-3, 1.0e-3] {
        let (sin, cos) = (narrow, (1.0f64 - narrow * narrow).sqrt());
        let cylinder = Surface::Cylinder {
            frame: Frame::new(
                Point3::origin(),
                Vec3::new(cos, 0.0, sin),
                Vec3::new(-sin, 0.0, cos),
            ),
            radius: geom::Radius::fixture(narrow, geom_core::Tol::witness()),
        };
        let plane = Surface::Plane {
            frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let sys = ImplicitPairR3 {
            a: &cylinder,
            b: &plane,
        };
        let trace = march(
            &sys,
            &HeldExit,
            [0.0, narrow, 0.0],
            context([[-2.0, 2.0]; 3]),
            StepperMode::Realized,
            1.0,
            band(),
        )
        .unwrap_or_else(|e| panic!("{narrow:e} wide: {e:?}"));
        assert_eq!(trace.end, SpaceEnd::Closed, "{narrow:e} wide");
        // The ellipse of half-axes 1 and `narrow`.
        let n = 200_000;
        let lap = length((0..=n).map(|k| {
            let (s, c) = (TAU * f64::from(k) / f64::from(n)).sin_cos();
            Point3::new(c, narrow * s, 0.0)
        }));
        let went = length(trace.states.iter().map(|x| sys.point(x)));
        assert!(
            (went / lap - 1.0).abs() < 1e-3,
            "{narrow:e} wide: {:.4} laps",
            went / lap
        );
    }
}

/// A flat wall across `z = height`, `side` wide and `stretch` times as long,
/// its chart one by `reach`.
fn oblong(height: f64, side: f64, (stretch, reach): (f64, f64)) -> NurbsSurface<f64> {
    let k = |reach| KnotVector::clamped(vec![0.0, 0.0, reach, reach], 1).unwrap();
    let (h, w) = (0.5 * side, 0.5 * side * stretch);
    let control = [(-w, -h), (-w, h), (w, -h), (w, h)]
        .map(|(x, y)| Point3::new(x, y, height))
        .to_vec();
    NurbsSurface::new(k(1.0), k(reach), control, vec![1.0; 4]).unwrap()
}

/// The unit ball cut in a circle by a flat wall whose chart is a hundred and
/// a thousand times longer one way, from seeds about where the circle runs
/// along the long way: one lap each. The chart's directions swing right
/// round there within a step.
///
/// Red where the way a march goes on, or the way it came back, is read off
/// the chart's directions and not the trace's in space: the trace turns
/// round, or refuses as the locus near itself.
#[test]
fn a_march_runs_on_where_its_chart_swings_round() {
    let ball = Surface::Sphere {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    for (eps, sin, stretch) in [
        (1.0e-6, 0.01f64, 100.0),
        (1.0e-6, 0.3, 1000.0),
        (1.0e-9, 0.3, 1000.0),
    ] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let (side, lap) = (3.0 * sin, TAU * sin);
        let wall = oblong((1.0 - sin * sin).sqrt(), side, (stretch, 1.0));
        let sys = ImplicitChartR2::new(&ball, &wall);
        for k in 0..60 {
            let angle = 0.5 * PI + 0.004 * (f64::from(k) - 29.5);
            let (s, c) = angle.sin_cos();
            let what = format!("ε {eps:e}, {sin} about, {stretch} to 1, from {angle:.3}");
            let trace = march(
                &sys,
                &RectExit::chart_with(&[]),
                [0.5 + sin * c / (side * stretch), 0.5 + sin * s / side],
                MarchContext {
                    tol: MarchTol::of(band),
                    ..context([[0.0, 1.0]; 2])
                },
                StepperMode::Realized,
                if k % 2 == 0 { 1.0 } else { -1.0 },
                band,
            )
            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert!(matches!(trace.end, RectEnd::Closed), "{what}: a loop");
            let went = length(trace.states.iter().map(|x| sys.point(x)));
            assert!(
                (went / lap - 1.0).abs() < 1e-2,
                "{what}: {:.4} laps",
                went / lap
            );
        }
    }
}

/// **A trace that goes round twice certifies**, its carrier two laps long:
/// the limbs prove one arc from span to span, and none reads the whole. So
/// it is the march alone that keeps a loop to one lap.
///
/// *Not yet*: a carrier that runs its arc more than once is to be refused.
/// Row: `work/sectarms/a-carrier-that-runs-its-arc-twice-certifies.md`.
#[test]
fn a_trace_that_goes_twice_round_is_not_refused_yet() {
    let ball = Surface::Sphere {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let sin = 0.3f64;
    let wall = oblong((1.0 - sin * sin).sqrt(), 3.0 * sin, (1.0, 1.0));
    let sys = ImplicitChartR2::new(&ball, &wall);
    let band = Band::new(1.0e-6, 1.0e-5).unwrap();
    let context = MarchContext {
        tol: MarchTol::of(band),
        ..context([[0.0, 1.0]; 2])
    };
    let exit = RectExit::chart_with(&[]);
    let seed = [0.5 + 1.0 / 3.0, 0.5];
    let lap = march(&sys, &exit, seed, context, StepperMode::Realized, 1.0, band).unwrap();
    assert!(matches!(lap.end, RectEnd::Closed));
    let operand = SsiOperand::nurbs(&wall).unwrap();
    let ends = Ends::implicit(&sys, context, &operand, band, (&[], &[]));
    for laps in [1, 2] {
        let mut states = lap.states.clone();
        for _ in 1..laps {
            states.extend_from_slice(&lap.states[1..]);
        }
        let branch = ends.finish(&states, BranchEnd::Closed).unwrap();
        let (from, to) = branch.params();
        let went = length((0..=20_000).map(|k| {
            let at = f64::from(k) / 20_000.0;
            branch.carrier().eval(from + (to - from) * at)
        }));
        assert!(
            (went / (TAU * sin) - f64::from(laps)).abs() < 1e-3,
            "{laps} laps traced: {:.4} carried",
            went / (TAU * sin)
        );
    }
}

/// The chart lane's exit, keeping the last sample it is asked of: a closed
/// trace drops those near its seed.
#[derive(Default)]
struct LastSample(Cell<[f64; 2]>);

impl LastSample {
    const EXIT: RectExit<'static> = RectExit::chart_with(&[]);
}

impl<S: SectionSystem<1, 2>> Exit<1, 2, S> for LastSample {
    type End = RectEnd<2>;
    const CLOSED: RectEnd<2> = RectEnd::Closed;

    fn seed(
        &self,
        sys: &S,
        x: &[f64; 2],
        ctx: &MarchContext<2>,
        mode: StepperMode,
        band: Band,
    ) -> Result<(), SsiError> {
        Self::EXIT.seed(sys, x, ctx, mode, band)
    }

    fn after_step(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 2]>,
        inside: [f64; 2],
        next: [f64; 2],
        ctx: &MarchContext<2>,
        band: Band,
    ) -> Result<Option<RectEnd<2>>, SsiError> {
        self.0.set(next);
        Self::EXIT.after_step(sys, states, inside, next, ctx, band)
    }

    fn holds(&self, x: &[f64; 2], ctx: &MarchContext<2>) -> bool {
        Exit::<1, 2, S>::holds(&Self::EXIT, x, ctx)
    }

    fn unsettled(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 2]>,
        inside: [f64; 2],
        predicted: [f64; 2],
        ctx: &MarchContext<2>,
    ) -> Result<Option<RectEnd<2>>, SsiError> {
        Self::EXIT.unsettled(sys, states, inside, predicted, ctx)
    }
}

/// The unit ball cut in a circle of radius 0.3 by a flat wall whose chart is
/// much longer one way than the other, from seeds that the lap's last sample
/// lands on: one lap each, at either side of each such seed.
///
/// On such a chart the settle moves a step's end along the circle by many ε,
/// so whether the seed is short of that end has to be read where the next
/// step starts. Red where it is read off the approximant's end: up to
/// fourteen laps, or the whole step budget.
#[test]
fn a_seed_that_a_step_ends_at_is_not_passed_between_two_steps() {
    let ball = Surface::Sphere {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let sin = 0.3f64;
    let height = (1.0 - sin * sin).sqrt();
    let side = 3.0 * sin;
    let lap = TAU * sin;
    for (eps, stretch, reach, (first, step)) in [
        (1.0e-6, 100.0, 1.0, (1.45, 4.0e-3)),
        (1.0e-6, 1.0, 100.0, (1.45, 4.0e-3)),
        (1.0e-6, 10.0, 1.0, (1.52, 1.0e-2)),
        (1.0e-9, 100.0, 1.0, (1.453, 4.0e-4)),
    ] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let what = format!("ε {eps:e}, {stretch} times as wide, over {reach}");
        let wall = oblong(height, side, (stretch, reach));
        let sys = ImplicitChartR2::new(&ball, &wall);
        // Marches from the seed at `angle`, and answers how far short of the
        // seed its last sample is.
        let short_of_seed = |angle: f64| {
            let (s, c) = angle.sin_cos();
            let last = LastSample::default();
            let trace = march(
                &sys,
                &last,
                [
                    0.5 + sin * c / (side * stretch),
                    reach * (0.5 + sin * s / side),
                ],
                MarchContext {
                    tol: MarchTol::of(band),
                    ..context([[0.0, 1.0], [0.0, reach]])
                },
                StepperMode::Realized,
                1.0,
                band,
            )
            .unwrap_or_else(|e| panic!("{what}, from {angle}: {e:?}"));
            assert!(
                matches!(trace.end, RectEnd::Closed),
                "{what}, from {angle}: a loop"
            );
            let went = length(trace.states.iter().map(|x| sys.point(x)));
            assert!(
                (went / lap - 1.0).abs() < 2e-3,
                "{what}, from {angle}: {:.4} laps",
                went / lap
            );
            (sys.point(&last.0.get()) - sys.point(&trace.states[0])).norm()
        };
        // That falls to nothing as a sample comes to land on the seed, and
        // jumps to a step's length as it passes. It jumps too where a step
        // elsewhere in the lap comes to be halved.
        let mut landed = 0;
        let mut before = short_of_seed(first);
        for k in 1..60 {
            if landed == 3 {
                break;
            }
            let (mut lo, mut hi) = (first + step * f64::from(k - 1), first + step * f64::from(k));
            let after = short_of_seed(hi);
            let (from, to) = (before, after);
            before = after;
            if (to - from).abs() < 0.3 * from.max(to) {
                continue;
            }
            for _ in 0..45 {
                let m = 0.5 * (lo + hi);
                let at = short_of_seed(m);
                if (at - from).abs() < (at - to).abs() {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            if short_of_seed(lo).min(short_of_seed(hi)) > eps {
                continue;
            }
            for off in [1.0e-12, 3.0e-12, 1.0e-11, 1.0e-10, 1.0e-9, 1.0e-8] {
                short_of_seed(lo - off);
                short_of_seed(hi + off);
            }
            landed += 1;
        }
        assert_eq!(landed, 3, "{what}: seeds that a sample lands on");
    }
}

/// Two unit spheres a hair apart cross in a circle at an angle as small,
/// where two settled states of one place stand a thousand ε apart along the
/// surfaces: the residuals over the angle's sine. The loop closes after one
/// lap, by a chord no shorter than the one before it.
///
/// Red where the last sample before the seed is kept however near it is.
#[test]
fn a_loop_at_a_shallow_angle_closes_on_its_seed() {
    for apart in [1.0e-2, 1.0e-4, 1.0e-5] {
        let at = |z: f64| Surface::Sphere {
            frame: Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let (a, b) = (at(0.0), at(apart));
        let sys = ImplicitPairR3 { a: &a, b: &b };
        for angle in [0.0f64, 0.7, 2.3, 4.0] {
            let (s, c) = angle.sin_cos();
            let trace = march(
                &sys,
                &HeldExit,
                [c, s, 0.5 * apart],
                context([[-2.0, 2.0]; 3]),
                StepperMode::Realized,
                1.0,
                band(),
            )
            .unwrap_or_else(|e| panic!("{apart:e} apart, from {angle}: {e:?}"));
            assert_eq!(trace.end, SpaceEnd::Closed, "{apart:e} apart, from {angle}");
            let turns = length(trace.states.iter().map(|x| sys.point(x))) / TAU;
            assert!(
                (turns - 1.0).abs() < 1e-3,
                "{apart:e} apart, from {angle}: {turns:.4} turns"
            );
            let [.., p, q, r] = trace.states.as_slice() else {
                panic!("a trace of samples")
            };
            let [before, closing] =
                [(p, q), (q, r)].map(|(a, b)| (sys.point(b) - sys.point(a)).norm());
            assert!(
                closing > 0.99 * before,
                "{apart:e} apart, from {angle}: closes by {closing:e} after {before:e}"
            );
        }
    }
}

/// A flat square wall across `z = height`, `side` on a side about the
/// origin, its chart `reach` long either way.
fn flat(height: f64, side: f64, reach: f64) -> NurbsSurface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, reach, reach], 1).unwrap();
    let h = 0.5 * side;
    let control = [(-h, -h), (-h, h), (h, -h), (h, h)]
        .map(|(x, y)| Point3::new(x, y, height))
        .to_vec();
    NurbsSurface::new(k.clone(), k, control, vec![1.0; 4]).unwrap()
}

/// A closed cut of `surface` by a flat wall goes round once, `lap` long,
/// however large the wall is and however long its chart.
fn cut_once_round(
    what: &str,
    surface: &Surface<f64>,
    (height, on): (f64, [f64; 2]),
    size: f64,
    lap: f64,
) {
    for side in [4.0 * size, 100.0 * size, 1.0e4 * size] {
        for reach in [1.0, 1.0e3, side] {
            let wall = flat(height, side, reach);
            let sys = ImplicitChartR2::new(surface, &wall);
            for direction in [1.0, -1.0] {
                let trace = march(
                    &sys,
                    &RectExit::chart_with(&[]),
                    on.map(|x| reach * (0.5 + x / side)),
                    context([[0.0, reach]; 2]),
                    StepperMode::Realized,
                    direction,
                    band(),
                )
                .unwrap_or_else(|e| panic!("{what}, {side} wide over {reach}: {e:?}"));
                assert!(
                    matches!(trace.end, RectEnd::Closed),
                    "{what}, {side} wide over {reach}: a loop"
                );
                let went = length(trace.states.iter().map(|x| sys.point(x)));
                assert!(
                    (went / lap - 1.0).abs() < 1e-2,
                    "{what}, {side} wide over {reach}: {:.4} laps",
                    went / lap
                );
            }
        }
    }
}

/// The unit ball just under its pole, cut at an angle of a thousandth and
/// of a ten-thousandth.
///
/// Red where the angle the surfaces cross at is read on a normal as long as
/// the chart makes it: they are then taken to touch.
#[test]
fn a_grazed_ball_is_cut_once_round_on_a_wall_of_any_size() {
    let ball = Surface::Sphere {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    for angle in [1.0e-3f64, 1.0e-4] {
        let (sin, cos) = angle.sin_cos();
        let what = format!("a ball at {angle:e}");
        cut_once_round(&what, &ball, (cos, [sin, 0.0]), sin, TAU * sin);
    }
}

/// A thin cylinder cut lengthwise, 2 cm by a tenth of a millimetre, from a
/// long side.
///
/// Red where the angle the surfaces cross at is read on a normal as long as
/// the chart makes it: they are then taken to touch.
#[test]
fn a_strand_opposite_is_not_the_seed_on_a_wall_of_any_size() {
    let (r, sin) = (5.0e-5, 5.0e-3);
    let cos = (1.0f64 - sin * sin).sqrt();
    let cylinder = Surface::Cylinder {
        frame: Frame::new(
            Point3::origin(),
            Vec3::new(cos, 0.0, sin),
            Vec3::new(-sin, 0.0, cos),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let half = r / sin;
    let n = 200_000;
    let lap = length((0..=n).map(|k| {
        let (s, c) = (TAU * f64::from(k) / f64::from(n)).sin_cos();
        Point3::new(half * c, r * s, 0.0)
    }));
    let (across, along) = 1.0f64.sin_cos();
    let on = [half * along, r * across];
    cut_once_round("a thin ellipse", &cylinder, (0.0, on), half, lap);
}

/// A torus cut a tolerance off its inner equator's tangent plane, from
/// seeds near where the section all but crosses itself. Steps there grow
/// short, and a trace that closes keeps them: its length is a lap, and no
/// chord cuts across.
///
/// Red where a sample that came near the seed many steps back still says
/// from where the loop closes.
#[test]
fn a_loop_near_a_crossing_closes_over_no_steps_it_took() {
    let (ring, tube) = (1.0f64, 0.4f64);
    let donut = Surface::Torus {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(ring, tube, geom_core::Tol::witness()),
    };
    for inside in [-1.0e-9, 1.0e-9] {
        let x = ring - tube + inside;
        let plane = Surface::Plane {
            frame: Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
        };
        let sys = ImplicitPairR3 {
            a: &donut,
            b: &plane,
        };
        let at = |v: f64| {
            let rho = ring + tube * v.cos();
            Point3::new(x, (rho * rho - x * x).max(0.0).sqrt(), tube * v.sin())
        };
        // One loop on either side of `y = 0`, or one across it.
        let (last, sides) = if inside > 0.0 {
            (((x - ring) / tube).acos(), 2.0)
        } else {
            (PI, 1.0)
        };
        let n = 20_000;
        let lap =
            sides * length((0..=n).map(|k| at(last * (2.0 * f64::from(k) / f64::from(n) - 1.0))));
        let mut closed = 0;
        for k in 0..20 {
            let seed = at(last * (1.0 - 0.03 * (f64::from(k) + 0.5) / 20.0));
            let Ok(trace) = march(
                &sys,
                &HeldExit,
                seed.to_array(),
                context([[-3.0, 3.0]; 3]),
                StepperMode::Realized,
                1.0,
                band(),
            ) else {
                continue;
            };
            if trace.end != SpaceEnd::Closed {
                continue;
            }
            closed += 1;
            let went = length(trace.states.iter().map(|x| sys.point(x)));
            assert!(
                (went / lap - 1.0).abs() < 1e-3,
                "{inside:e} in, from {seed:?}: {:.5} laps",
                went / lap
            );
        }
        assert!(closed > 10, "{inside:e} in: {closed} of 20 traces close");
    }
}

/// A locus of two equations in space written as series, with every
/// derivative read off them: near `y = z = 0` on the side of positive `x`
/// unless its rows say otherwise.
struct Written<F>(F);

impl<F: Fn([Poly3; 3]) -> [Poly3; 2]> Written<F> {
    fn along(&self, x: &[f64; 3], d1: &[f64; 3], d2: &[f64; 3]) -> [Poly3; 2] {
        (self.0)(core::array::from_fn(|i| {
            Poly3::new(x[i], d1[i], 0.5 * d2[i], 0.0)
        }))
    }
}

impl<F: Fn([Poly3; 3]) -> [Poly3; 2]> LocalSystem<2, 3> for Written<F> {
    fn residual(&self, x: &[f64; 3]) -> [f64; 2] {
        self.along(x, &[0.0; 3], &[0.0; 3]).map(Poly3::value)
    }

    fn jacobian(&self, x: &[f64; 3]) -> [[f64; 3]; 2] {
        let by = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
            .map(|e| self.along(x, &e, &[0.0; 3]).map(Poly3::d1));
        core::array::from_fn(|row| core::array::from_fn(|k| by[k][row]))
    }

    fn rhs2(&self, x: &[f64; 3], d1: &[f64; 3]) -> [f64; 2] {
        self.along(x, d1, &[0.0; 3]).map(|f| -f.d2())
    }

    fn rhs3(&self, x: &[f64; 3], d1: &[f64; 3], d2: &[f64; 3]) -> [f64; 2] {
        self.along(x, d1, d2).map(|f| -f.d3())
    }

    fn point(&self, x: &[f64; 3]) -> Point3<f64> {
        Point3::from_array(*x)
    }

    fn coordinate_scale(&self, _x: &[f64; 3]) -> [f64; 3] {
        [1.0; 3]
    }

    fn tangent_speed(&self, _x: &[f64; 3], d: &[f64; 3]) -> f64 {
        Vec3::from_array(*d).norm()
    }

    fn carrier_jet(
        &self,
        _x: &[f64; 3],
        d1: &[f64; 3],
        d2: &[f64; 3],
        d3: &[f64; 3],
    ) -> [Vec3<f64>; 3] {
        [*d1, *d2, *d3].map(Vec3::from_array)
    }
}

impl<F: Fn([Poly3; 3]) -> [Poly3; 2]> TransversalityData<3> for Written<F> {
    fn normals(&self, x: &[f64; 3]) -> NormalPair {
        let [a, b] = self.jacobian(x).map(|row| {
            let n = Vec3::from_array(row);
            n / n.norm()
        });
        (a, b)
    }

    fn max_curvature(&self, _x: &[f64; 3]) -> f64 {
        1.0
    }
}

fn round_radius([x, y, _]: [Poly3; 3]) -> Poly3 {
    x.mul(x).add(y.mul(y)).sqrt()
}

/// A curve that goes twice round the unit circle before it closes, on a
/// ring of radius `ring` about it: after one turn it passes its seed on the
/// far side of the ring, running the same way. The trace goes on for the
/// second turn.
///
/// Red where a strand within a step of the seed that runs its way is read
/// as the seed: one turn, closed by a chord across the ring.
#[test]
fn a_strand_that_runs_on_past_the_seed_does_not_close_the_loop() {
    for ring in [1.0e-3, 1.0e-4, 1.0e-6] {
        // With `q = (r − 1) + i·z`: `|q| = ring`, and `q²` runs along
        // `x + i·y`, so `q` turns once while the point goes round twice.
        let sys = Written(move |p: [Poly3; 3]| {
            let [x, y, z] = p;
            let r = round_radius(p);
            let out = r.sub(Poly3::constant(1.0));
            let (oo, zz) = (out.mul(out), z.mul(z));
            let tube = oo.add(zz).sub(Poly3::constant(ring * ring));
            let turn = out.mul(z).mul(x).scale(2.0).sub(oo.sub(zz).mul(y));
            [tube.scale(0.5 / ring), turn.scale(0.5 / ring)]
        });
        let trace = march(
            &sys,
            &HeldExit,
            [1.0 + ring, 0.0, 0.0],
            context([[-2.0, 2.0]; 3]),
            StepperMode::Realized,
            1.0,
            band(),
        )
        .unwrap_or_else(|e| panic!("a ring of {ring:e}: {e:?}"));
        assert_eq!(trace.end, SpaceEnd::Closed, "a ring of {ring:e}");
        let turns = length(trace.states.iter().map(|x| sys.point(x))) / TAU;
        assert!(
            (turns - 2.0).abs() < 1e-2,
            "a ring of {ring:e}: {turns:.4} turns"
        );
    }
}

/// A circle with a bump a thousand ε high, narrower than a step, the seed
/// on top of it. The step that would come to the seed runs under it, off
/// the locus there and on it again at its end: the march steps shorter
/// until it is led up the bump, and closes after one turn.
///
/// Red where such a step is taken as it stands: it passes the seed unread.
#[test]
fn a_step_that_does_not_show_where_it_meets_the_seed_is_taken_shorter() {
    let (high, wide) = (1.0e-6, 2.0e-3);
    let sys = Written(move |p: [Poly3; 3]| {
        let [x, y, z] = p;
        let across = y.scale(1.0 / wide);
        let bump = if x.value() > 0.0 && across.value().abs() < 1.0 {
            let left = Poly3::constant(1.0).sub(across.mul(across));
            left.mul(left).mul(left).scale(high)
        } else {
            Poly3::constant(0.0)
        };
        [round_radius(p).sub(Poly3::constant(1.0)).sub(bump), z]
    });
    let trace = march(
        &sys,
        &HeldExit,
        [1.0 + high, 0.0, 0.0],
        context([[-2.0, 2.0]; 3]),
        StepperMode::Realized,
        1.0,
        band(),
    )
    .unwrap();
    assert_eq!(trace.end, SpaceEnd::Closed);
    let turns = length(trace.states.iter().map(|x| sys.point(x))) / TAU;
    assert!((turns - 1.0).abs() < 1e-3, "{turns:.4} turns");
}

/// A circle with a spike up to twice as high as it is wide, far narrower
/// than a step, seeds on its top and down both its sides: the lap is one,
/// whatever of the spike the first step over it runs past. One that leans over
/// is not read yet
/// (`work/sectarms/a-seed-on-a-leaning-spike-narrower-than-a-step-is-passed.md`).
///
/// Red where a step that does not show where it meets the seed is taken as
/// it stands.
#[test]
fn a_seed_on_a_spike_narrower_than_a_step_is_met_after_one_lap() {
    let wide = 2.0e-3;
    for high in [1.0e-4, 1.0e-3, 4.0e-3] {
        let sys = Written(move |p: [Poly3; 3]| {
            let [x, y, z] = p;
            let across = y.scale(1.0 / wide);
            let spike = if x.value() > 0.0 && across.value().abs() < 1.0 {
                let left = Poly3::constant(1.0).sub(across.mul(across));
                left.mul(left).mul(left).scale(high)
            } else {
                Poly3::constant(0.0)
            };
            [round_radius(p).sub(Poly3::constant(1.0)).sub(spike), z]
        });
        let on = |y: f64| {
            let left = (1.0 - (y / wide).powi(2)).max(0.0);
            let r = 1.0 + high * left.powi(3);
            Point3::new((r * r - y * y).sqrt(), y, 0.0)
        };
        let n = 20_000;
        let spike = length((0..=n).map(|k| on(wide * (2.0 * f64::from(k) / f64::from(n) - 1.0))));
        let lap = TAU - 2.0 * wide.asin() + spike;
        for at in [-0.9, -0.6, -0.3, -0.01, 0.0, 0.01, 0.3, 0.6, 0.9] {
            for direction in [1.0, -1.0] {
                let trace = march(
                    &sys,
                    &HeldExit,
                    on(at * wide).to_array(),
                    context([[-2.0, 2.0]; 3]),
                    StepperMode::Realized,
                    direction,
                    band(),
                )
                .unwrap_or_else(|e| panic!("{high:e} high, from {at}: {e:?}"));
                assert_eq!(trace.end, SpaceEnd::Closed, "{high:e} high, from {at}");
                let went = length(trace.states.iter().map(|x| sys.point(x)));
                assert!(
                    (went / lap - 1.0).abs() < 1e-3,
                    "{high:e} high, from {at}: {:.4} laps",
                    went / lap
                );
            }
        }
    }
}

/// What a step of `0.1` along the `x` axis meets of a seed.
fn met(seed: [f64; 3], bend: f64) -> Result<Meeting, SsiError> {
    met_within(seed, bend, 0.0)
}

/// [`met`], the seed settled to `residual`.
fn met_within(seed: [f64; 3], bend: f64, residual: f64) -> Result<Meeting, SsiError> {
    let axis = Written(move |[x, y, z]: [Poly3; 3]| [y.sub(x.mul(x).scale(bend)), z]);
    let ahead = Ahead {
        from: [0.0; 3],
        to: [0.1, bend * 0.01, 0.0],
        jet: [[1.0, 0.0, 0.0], [0.0; 3], [0.0; 3]],
        h_meters: 0.1,
        reach: Some(1.0e-9),
    };
    meeting(
        &axis,
        &ahead,
        (&seed, residual),
        MarchTol::of(band()),
        band(),
    )
}

/// The strand a step runs along is the seed's within ε, another past ten,
/// and neither between: that refuses, and does not go on. A seed behind the
/// step is past, one beyond its end is the next step's, and a step whose
/// approximant is off the locus there shows nothing.
#[test]
fn a_step_meets_its_seed_within_eps_of_it() {
    for off in [0.0, 0.5e-9, 0.9e-9] {
        let m = met([0.05, off, 0.0], 0.0).unwrap();
        assert!(matches!(m, Meeting::Seed), "{off:e} off is the seed");
    }
    // The seed's own residual of 2ε at a right angle stands for 4ε of place.
    for off in [0.0, 1.0e-9, 3.9e-9, 4.9e-9] {
        assert!(
            matches!(met_within([0.05, off, 0.0], 0.0, 2.0e-9), Ok(Meeting::Seed)),
            "{off:e} off a seed known to 4e-9 is the seed"
        );
    }
    for along in [1.0e-7, 0.0999, 0.1 - 1.0e-12, 0.1] {
        assert!(
            matches!(met([along, 0.0, 0.0], 0.0), Ok(Meeting::Seed)),
            "{along} along a step of 0.1"
        );
    }
    for off in [2.0e-9, 9.0e-9] {
        assert!(
            matches!(
                met([0.05, off, 0.0], 0.0),
                Err(SsiError::Escalated {
                    decision: TraceDecision::ClosureReturn,
                    ..
                })
            ),
            "{off:e} off is undecided"
        );
    }
    assert!(
        matches!(met([0.05, 2.0e-8, 0.0], 0.0), Ok(Meeting::Past)),
        "another strand"
    );
    assert!(
        matches!(met([-0.05, 0.0, 0.0], 0.0), Ok(Meeting::Past)),
        "behind"
    );
    assert!(
        matches!(met([0.15, 0.0, 0.0], 0.0), Ok(Meeting::Away)),
        "beyond the step"
    );
    assert!(
        matches!(met([0.05, 2.5e-5, 0.0], 0.01), Ok(Meeting::Unread)),
        "off the locus there"
    );
}

/// A wall that comes back to itself across `u`, its chart running on: the
/// state is the chart's `u`, a turn a unit, and a height that is zero on
/// the locus. A turn on it stands `0` farther out: nil where the wall closes,
/// and a few ε where it gapes by that.
struct ComesRound(f64);

impl LocalSystem<1, 2> for ComesRound {
    fn residual(&self, x: &[f64; 2]) -> [f64; 1] {
        [x[1]]
    }

    fn jacobian(&self, _x: &[f64; 2]) -> [[f64; 2]; 1] {
        [[0.0, 1.0]]
    }

    fn rhs2(&self, _x: &[f64; 2], _d1: &[f64; 2]) -> [f64; 1] {
        [0.0]
    }

    fn rhs3(&self, _x: &[f64; 2], _d1: &[f64; 2], _d2: &[f64; 2]) -> [f64; 1] {
        [0.0]
    }

    fn point(&self, x: &[f64; 2]) -> Point3<f64> {
        let (s, c) = (TAU * x[0]).sin_cos();
        let out = 1.0 + self.0 * x[0];
        Point3::new(out * c, out * s, x[1])
    }

    fn coordinate_scale(&self, _x: &[f64; 2]) -> [f64; 2] {
        [TAU, 1.0]
    }

    fn tangent_speed(&self, _x: &[f64; 2], d: &[f64; 2]) -> f64 {
        TAU * d[0].abs()
    }

    fn carrier_jet(
        &self,
        x: &[f64; 2],
        d1: &[f64; 2],
        _d2: &[f64; 2],
        _d3: &[f64; 2],
    ) -> [Vec3<f64>; 3] {
        let (s, c) = (TAU * x[0]).sin_cos();
        let along = Vec3::new(-s, c, 0.0) * (TAU * d1[0]) + Vec3::unit_z() * d1[1];
        [along, Vec3::zero(), Vec3::zero()]
    }
}

impl TransversalityData<2> for ComesRound {
    fn normals(&self, x: &[f64; 2]) -> NormalPair {
        let (s, c) = (TAU * x[0]).sin_cos();
        (Vec3::new(c, s, 0.0), Vec3::unit_z())
    }

    fn max_curvature(&self, _x: &[f64; 2]) -> f64 {
        1.0
    }
}

/// How far apart two settled states of one place may stand is read on the
/// angle the surfaces cross at, and not on the length that a chart gives its
/// wall's normal: across a flat wall ten times and a tenth as wide as its
/// chart is long, a seed known to `4e-9` is met `3.9e-9` off and another
/// strand `5e-8` off is not.
///
/// Red where that normal is taken as long as the chart makes it.
#[test]
fn a_chart_does_not_say_how_far_apart_two_states_of_a_place_may_stand() {
    let across = Surface::Plane {
        frame: Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
    };
    for (side, reach) in [(1.0, 1.0), (10.0, 0.1), (0.1, 10.0)] {
        let wall = flat(0.0, side, reach);
        let sys = ImplicitChartR2::new(&across, &wall);
        let at = |x: f64, y: f64| [x, y].map(|x| reach * (0.5 + x / side));
        let ahead = Ahead {
            from: at(0.0, 0.0),
            to: at(0.01, 0.0),
            jet: [[1.0, 0.0], [0.0; 2], [0.0; 2]],
            h_meters: 0.01,
            reach: Some(1.0e-9),
        };
        let met = |off: f64| {
            let seed = (&at(0.005, off), 2.0e-9);
            meeting(&sys, &ahead, seed, MarchTol::of(band()), band())
        };
        assert!(
            matches!(met(3.9e-9), Ok(Meeting::Seed)),
            "{side} wide over {reach}: the seed"
        );
        assert!(
            matches!(met(5.0e-8), Ok(Meeting::Past)),
            "{side} wide over {reach}: another strand"
        );
    }
}

/// The seed's point met again a turn on in the chart is not the seed: a
/// state there is another place of the wall's chart, and closing onto the
/// seed would jump back across it. So it is where the wall gapes by 3 ε,
/// which is not decided closed: the two places are a turn apart in the chart
/// however near they stand.
///
/// Red against: the distance in space asked first (the gaping wall refuses
/// `ClosureReturn`).
#[test]
fn a_point_met_across_a_walls_seam_is_not_the_seed() {
    let gap = 3.0 * band().zero();
    for (turns, gap, back) in [(0.0, 0.0, true), (1.0, 0.0, false), (1.0, gap, false)] {
        let ahead = Ahead {
            from: [turns - 0.005, 0.0],
            to: [turns + 0.005, 0.0],
            jet: [[1.0, 0.0], [0.0; 2], [0.0; 2]],
            h_meters: 0.01 * TAU,
            reach: Some(1.0e-9),
        };
        let met = meeting(
            &ComesRound(gap),
            &ahead,
            (&[0.0; 2], 0.0),
            MarchTol::of(band()),
            band(),
        )
        .unwrap();
        assert_eq!(
            matches!(met, Meeting::Seed),
            back,
            "{turns} turns on in the chart, {gap:e} apart there"
        );
    }
}
