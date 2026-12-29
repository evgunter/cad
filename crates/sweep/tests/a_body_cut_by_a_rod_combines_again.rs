//! **What a body and a rod across it leave combines again**
//! (`work/sectarms/a-ball-cut-by-a-rod-combines-with-neither-again.md`).
//!
//! `A` is a body with a curved wall, and `B` is a rod off its axis. The two
//! walls meet in a curve that no conic is, so each of `A ∖ B`, `B ∖ A`,
//! `A ∩ B` and `A ∪ B` keeps a fitted section, and each fits its own. Taken
//! two at a time with `A` and `B`, every solid here has an edge that lies in
//! the other's wall, or that is the other's own edge fitted again. What says
//! so is the glue's record (`crates/topo/README.md`, C4): each edge is a
//! section of the pair of surfaces that its two faces are glued on.
//!
//! The six solids are unions of three parts: `A` past the rod, what the two
//! share, and the rod past `A`. So each answer's volume is a sum of the
//! parts', read against `A`'s chord along the rod, which no part of the
//! kernel computes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled, finished, revolved_about_y};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{AtRestBody, BooleanDecision, BooleanError, BooleanResult, Coincide};

/// A `z` rod from `-2` to `2`: its axis `(x, y)` and its radius.
struct Rod {
    at: (f64, f64),
    r: f64,
}

impl Rod {
    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let disc = profile::circle(Point2::new(self.at.0, self.at.1), self.r, tol).unwrap();
        let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0));
        let p = profile::Profile::new(plane, vec![disc.into()])
            .validate(tol)
            .unwrap();
        let rod = extrude(&p, Extrusion::straight(4.0, ExtrudeSide::Along), tol).unwrap();
        finished("the rod", rod.body.into_body(), tol)
    }

    /// `∫ chord` over the rod's disc, by midpoints in radius and angle.
    fn shares(&self, chord: impl Fn(f64, f64) -> f64) -> f64 {
        let (rings, turns) = (1500, 1500);
        let (dr, da) = (self.r / f64::from(rings), TAU / f64::from(turns));
        (0..rings)
            .map(|i| {
                let r = (f64::from(i) + 0.5) * dr;
                let ring: f64 = (0..turns)
                    .map(|j| {
                        let (s, c) = ((f64::from(j) + 0.5) * da).sin_cos();
                        chord(self.at.0 + r * c, self.at.1 + r * s)
                    })
                    .sum();
                ring * r * dr * da
            })
            .sum()
    }
}

/// `A` and its rod, with `A`'s volume and what the two share.
struct Pose {
    a: AtRestBody<f64>,
    rod: Rod,
    whole: f64,
    shared: f64,
    /// The quadrature's error.
    close: f64,
}

/// One of the six solids, by its place among the parts `[A ∖ B, A ∩ B, B ∖ A]`.
type Parts = [bool; 3];
const A: Parts = [true, true, false];
const B: Parts = [false, true, true];
const A_LESS_B: Parts = [true, false, false];
const B_LESS_A: Parts = [false, false, true];
const BOTH: Parts = [false, true, false];
const EITHER: Parts = [true, true, true];

impl Pose {
    fn solid(&self, of: Parts, tol: Tol) -> AtRestBody<f64> {
        let (a, b) = (&self.a, self.rod.body(tol));
        match of {
            A => a.clone(),
            B => b,
            A_LESS_B => built(topo::subtract(a, &b, tol)),
            B_LESS_A => built(topo::subtract(&b, a, tol)),
            BOTH => built(topo::intersect(a, &b, tol)),
            _ => built(topo::union(a, &b, tol)),
        }
    }

    fn volume(&self, of: Parts) -> f64 {
        let rod = PI * self.rod.r * self.rod.r * 4.0;
        [self.whole - self.shared, self.shared, rod - self.shared]
            .into_iter()
            .zip(of)
            .filter_map(|(v, held)| held.then_some(v))
            .sum()
    }

    /// Each operation on `x` and `y`, in both orders, is the union of the
    /// parts that it keeps, and empty where it keeps none.
    fn combine(&self, x: Parts, y: Parts) {
        assert_eq!(self.combine_past_a_corner(x, y), 0);
    }

    /// [`Self::combine`], but where an operation stops at a corner that two
    /// copies of one cut edge bound
    /// (`work/splice/two-copies-of-one-cut-edge-are-measured-as-sector-bounds.md`):
    /// how many do.
    fn combine_past_a_corner(&self, x: Parts, y: Parts) -> usize {
        let tol = Tol::witness();
        let (p, q) = (self.solid(x, tol), self.solid(y, tol));
        type Keeps = fn(bool, bool) -> bool;
        let ops: [(&str, _, Keeps); 6] = [
            ("x ∪ y", topo::union(&p, &q, tol), |x, y| x || y),
            ("y ∪ x", topo::union(&q, &p, tol), |x, y| x || y),
            ("x ∖ y", topo::subtract(&p, &q, tol), |x, y| x && !y),
            ("y ∖ x", topo::subtract(&q, &p, tol), |x, y| y && !x),
            ("x ∩ y", topo::intersect(&p, &q, tol), |x, y| x && y),
            ("y ∩ x", topo::intersect(&q, &p, tol), |x, y| x && y),
        ];
        let mut stopped = 0;
        for (what, got, keeps) in ops {
            let at_a_corner = matches!(&got, Err(BooleanError::Escalated(asked)) if matches!(
                asked.decision(),
                BooleanDecision::Coincidence(Coincide::SectorSide, _)
            ));
            if at_a_corner {
                stopped += 1;
                continue;
            }
            let want: Parts = core::array::from_fn(|i| keeps(x[i], y[i]));
            if want == [false; 3] {
                assert!(matches!(got, Ok(BooleanResult::Empty)), "{what}: {got:?}");
                continue;
            }
            // Its two shells share edges on one sphere and no area
            // (`work/sectarms/two-shells-that-touch-along-an-edge-of-one-carrier-refuse-as-spheres-that-meet.md`).
            if want == [true, false, true] && [x, y].contains(&BOTH) {
                assert!(
                    matches!(got, Err(BooleanError::SpheresMeet { .. })),
                    "{what}: {got:?}"
                );
                continue;
            }
            let got = built(got);
            let read = topo::mass_properties(&got, tol, topo::test_support::pinned_resolution(tol))
                .unwrap()
                .enclosure;
            let want = self.volume(want);
            assert!(
                (read.volume - want).abs() <= read.volume_pad + self.close,
                "{what}: {} ± {:e} against {want}",
                read.volume,
                read.volume_pad
            );
        }
        stopped
    }
}

fn built(r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the operation builds: {other:?}"),
    }
}

/// A ball of radius 1 whose poles stand along `pole`, and a rod through it.
fn ball(pole: Vec3<f64>) -> Pose {
    let tol = Tol::witness();
    let rod = Rod {
        at: (0.3, 0.0),
        r: 0.4,
    };
    Pose {
        a: finished("the ball", ball_poled(1.0, Vec3::zero(), pole, tol), tol),
        shared: rod.shares(|x, y| 2.0 * (1.0 - x * x - y * y).sqrt()),
        rod,
        whole: 4.0 / 3.0 * PI,
        close: 1e-6,
    }
}

/// A body of revolution about `y`, its profile given corner by corner with
/// each side's bulge.
fn revolved(what: &str, side: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let side = side.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let body = revolved_about_y(side.collect(), Revolution::Full, tol);
    finished(what, body, tol)
}

/// A cylinder of radius 1 about `y`, and a thinner rod across it.
fn cylinder() -> Pose {
    let side = [
        (0.0, -1.0, 0.0),
        (1.0, -1.0, 0.0),
        (1.0, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    let rod = Rod {
        at: (0.3, 0.1),
        r: 0.4,
    };
    Pose {
        a: revolved("the cylinder", &side),
        shared: rod.shares(|x, _| 2.0 * (1.0 - x * x).sqrt()),
        rod,
        whole: 2.0 * PI,
        close: 1e-6,
    }
}

/// A cone's frustum about `y`, and a rod across it.
fn cone() -> Pose {
    let side = [
        (0.0, -1.0, 0.0),
        (1.5, -1.0, 0.0),
        (0.5, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    let rod = Rod {
        at: (0.3, 0.1),
        r: 0.3,
    };
    Pose {
        a: revolved("the cone", &side),
        shared: rod.shares(|x, y| 2.0 * ((1.0 - 0.5 * y).powi(2) - x * x).sqrt()),
        rod,
        whole: PI * 2.0 / 3.0 * (1.5 * 1.5 + 1.5 * 0.5 + 0.5 * 0.5),
        close: 1e-6,
    }
}

/// A torus about `y`, and a rod across its tube.
fn torus() -> Pose {
    let rod = Rod {
        at: (2.0, 0.1),
        r: 0.2,
    };
    // At `(x, y)` the tube is `2 − h ≤ √(x² + z²) ≤ 2 + h`.
    let chord = |x: f64, y: f64| {
        let h = (0.25 - y * y).sqrt();
        let up_to = |r: f64| (r * r - x * x).max(0.0).sqrt();
        up_to(2.0 + h) - up_to(2.0 - h)
    };
    Pose {
        a: revolved("the torus", &[(1.5, 0.0, 1.0), (2.5, 0.0, 1.0)]),
        // The rod reaches both sides of the tube, each once.
        shared: rod.shares(|x, y| 2.0 * chord(x, y)),
        rod,
        whole: 2.0 * PI * PI * 2.0 * 0.25,
        close: 1e-4,
    }
}

macro_rules! combine {
    ($($name:ident: $pose:expr, $x:ident, $y:ident;)*) => {$(
        #[test]
        fn $name() {
            $pose.combine($x, $y);
        }
    )*};
}
// Every pair of the six for the ball, but the two that it starts from, which
// no fitted edge bounds.
combine! {
    the_ball_and_the_ball_cut: ball(Vec3::unit_z()), A, A_LESS_B;
    the_ball_and_the_rod_cut: ball(Vec3::unit_z()), A, B_LESS_A;
    the_ball_and_the_shared: ball(Vec3::unit_z()), A, BOTH;
    the_ball_and_the_union: ball(Vec3::unit_z()), A, EITHER;
    the_rod_and_the_ball_cut: ball(Vec3::unit_z()), B, A_LESS_B;
    the_rod_and_the_rod_cut: ball(Vec3::unit_z()), B, B_LESS_A;
    the_rod_and_the_shared: ball(Vec3::unit_z()), B, BOTH;
    the_rod_and_the_union: ball(Vec3::unit_z()), B, EITHER;
    the_ball_cut_and_the_rod_cut: ball(Vec3::unit_z()), A_LESS_B, B_LESS_A;
    the_ball_cut_and_the_shared: ball(Vec3::unit_z()), A_LESS_B, BOTH;
    the_ball_cut_and_the_union: ball(Vec3::unit_z()), A_LESS_B, EITHER;
    the_rod_cut_and_the_shared: ball(Vec3::unit_z()), B_LESS_A, BOTH;
    the_rod_cut_and_the_union: ball(Vec3::unit_z()), B_LESS_A, EITHER;
    the_shared_and_the_union: ball(Vec3::unit_z()), BOTH, EITHER;
}

// The rod tilted against the ball's own axis, and round walls of the other
// kinds. Each takes one pair where an edge of one solid lies inside the
// other's wall, and one where the two have one edge fitted twice.
combine! {
    a_rod_tilted_in_a_ball_and_the_shared: ball(TILTED), B, BOTH;
    a_ball_and_a_rod_tilted_in_it_each_cut: ball(TILTED), A_LESS_B, B_LESS_A;
    a_rod_across_a_cylinder_and_the_shared: cylinder(), B, BOTH;
    a_rod_across_a_cone_and_the_shared: cone(), B, BOTH;
    a_rod_across_a_torus_and_the_shared: torus(), B, BOTH;
    a_rod_across_a_torus_cut_and_the_shared: torus(), B_LESS_A, BOTH;
}

/// An axis of the ball's that the rod is neither along nor across.
const TILTED: Vec3<f64> = Vec3::new(0.6, 0.48, 0.64);

/// At the least ε, and there alone, some of these stop at a corner.
fn each_cut(pose: &Pose) {
    let least = test_utils::eps_row(Tol::witness().eps()) == "least";
    let stopped = pose.combine_past_a_corner(A_LESS_B, B_LESS_A);
    assert_eq!(stopped > 0, least, "{stopped} stop at a corner");
}

#[test]
fn a_cylinder_and_a_rod_each_cut() {
    each_cut(&cylinder());
}

#[test]
fn a_cone_and_a_rod_each_cut() {
    each_cut(&cone());
}
