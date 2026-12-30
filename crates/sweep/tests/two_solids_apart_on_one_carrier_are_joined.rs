//! **Two solids that a run shows apart on one carrier are joined by a third**
//! as two that stand clear of each other are: a ball's cap and a box with a
//! cup of the same ball, and a rod's end and a box with a sleeve of the same
//! rod, all turned so that no box parts the two. Red where a pair shown apart
//! on one carrier is taken for one that meets.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, brick, finished, prism_on, sketch_at};
use topo::{AtRestBody, BooleanError, BooleanResult, NaryEnd, NaryMember, NaryOp, SweepStrategy};

fn tol() -> Tol {
    Tol::witness()
}

type Span = (f64, f64);

fn block(x: Span, y: Span, z: Span) -> AtRestBody<f64> {
    finished("block", brick::<f64>(x, y, z, tol()), tol())
}

fn built(result: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{other:?}"),
    }
}

/// `body` turned ten degrees about y.
fn turned(body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let (origin, y) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let turn = Affine3::rotation_about_axis(origin, y, 10f64.to_radians());
    let turn = geom_core::test_support::rigid(&turn, tol());
    let body = topo::transform_rigid(body, &turn).unwrap();
    finished("turned", body, tol())
}

fn simpson((lo, hi): Span, f: impl Fn(f64) -> f64) -> f64 {
    let n = 200;
    let h = (hi - lo) / f64::from(n);
    let inner: f64 = (1..n)
        .map(|i| f(lo + h * f64::from(i)) * if i % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    h / 3.0 * (f(lo) + inner + f(hi))
}

/// The integral of `f(z, y)` over a rectangle.
fn over(z: Span, y: Span, f: impl Fn(f64, f64) -> f64) -> f64 {
    simpson(z, |z| simpson(y, |y| f(z, y)))
}

#[derive(Clone, Copy, PartialEq)]
enum Round {
    Ball,
    Rod,
}

impl Round {
    /// The whole round body of radius one: the ball, or the rod about z.
    fn whole(self) -> AtRestBody<f64> {
        let body = match self {
            Self::Ball => ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()),
            Self::Rod => {
                let half = |x: f64| (Point2::new(x, 0.0), 1.0);
                prism_on(sketch_at(-1.0), vec![half(1.0), half(-1.0)], 3.0, tol())
            }
        };
        finished("round", body, tol())
    }

    /// How far it reaches along x at `(y, z)`.
    fn reach(self, z: f64, y: f64) -> f64 {
        match self {
            Self::Ball => (1.0 - z * z - y * y).sqrt(),
            Self::Rod => (1.0 - y * y).sqrt(),
        }
    }

    /// The volumes of its part under z = 0.1, of the box less it, and of
    /// what the bar adds to the two.
    fn volumes(self) -> [f64; 3] {
        let cap = match self {
            // The ball's area at z is π(1 − z²).
            Self::Ball => PI * (1.1 - (0.1f64.powi(3) + 1.0) / 3.0),
            Self::Rod => PI * 1.1,
        };
        let cup = over((0.12, 0.7), (-0.4, 0.4), |z, y| 2.0 - self.reach(z, y));
        let beside_the_cap = over((-0.1, 0.1), (-0.1, 0.1), |z, y| 1.3 - self.reach(z, y));
        let between = 0.02 * 0.2 * 0.6;
        let inside_the_cup = over((0.12, 0.65), (-0.1, 0.1), |z, y| self.reach(z, y) - 0.7);
        [cap, cup, beside_the_cap + between + inside_the_cup]
    }
}

fn holds(what: &str, body: &AtRestBody<f64>, solids: usize, volume: f64) {
    assert_eq!(body.solids().count(), solids, "{what}");
    let read = topo::test_support::pinned_volume(what, body, tol());
    let off = (read.volume - volume).abs();
    // What the sums in `volumes` leave out.
    assert!(
        off <= read.volume_pad + 1e-9,
        "{what}: {off:e} off {volume}, {read:?}"
    );
    let mesh = mesh::tessellate(body, 1e-2, tol()).unwrap();
    mesh::validate::check_mesh(&mesh).unwrap();
}

fn joined(round: Round) {
    let whole = round.whole();
    let under = block((-2.0, 2.0), (-2.0, 2.0), (-3.0, 0.1));
    let cap = turned(&built(topo::intersect(&whole, &under, tol())));
    let held = block((0.3, 2.0), (-0.4, 0.4), (0.12, 0.7));
    let cup = turned(&built(topo::subtract(&held, &whole, tol())));
    let bar = turned(&block((0.7, 1.3), (-0.1, 0.1), (-0.1, 0.65)));
    let around = turned(&block((-3.0, 3.0), (-3.0, 3.0), (-3.0, 4.0)));
    let [v_cap, v_cup, v_bar] = round.volumes();

    let members: Vec<NaryMember<f64>> = ([&cap, &cup, &bar].into_iter().zip(0u32..))
        .map(|(body, rank)| NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(NaryOp::Union, &members, SweepStrategy::Realized, tol());
    let NaryEnd::Built = run.end else {
        panic!("{:?}", run.end)
    };
    let one = &run.steps.last().unwrap().body.body;
    holds(
        "the three at once",
        one.finished().unwrap(),
        1,
        v_cap + v_cup + v_bar,
    );

    let two = built(topo::union(&cap, &cup, tol()));
    holds("the two apart", &two, 2, v_cap + v_cup);
    let one = built(topo::union(&two, &bar, tol()));
    holds("the two, then the bar", &one, 1, v_cap + v_cup + v_bar);
    // One block round both, with a hole for each.
    let less = built(topo::subtract(&around, &two, tol()));
    holds("a block less the two", &less, 1, 252.0 - v_cap - v_cup);
}

#[test]
fn a_balls_cap_and_a_cup_of_it() {
    joined(Round::Ball);
}

#[test]
fn a_rods_end_and_a_sleeve_of_it() {
    joined(Round::Rod);
}
