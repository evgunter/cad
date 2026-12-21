//! **The census panics on two posed bodies** (found by the delta read of
//! PR 9693 at `187089470e`, its note d5): an L-shaped prism and a brick
//! through one generic rotation, the brick's faces standing off the
//! prism's planes by the band's own thresholds. `census::placed` reads a
//! point "held on its face's carrier (constructed as the touch of a
//! confirmed pair's cells)" and [`crate::held::Held::check`] panics on a
//! `held_on_carrier` margin a hair over the band's zero
//! (`1.0000000614e-9` and `1.0000000089e-9` at the witness band).
//!
//! The two reproducers are `#[ignore]`d: each panics today. The search
//! that found them is here too, ignored, with its seed.

#![allow(clippy::expect_used, clippy::panic, clippy::print_stdout)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};

/// The L-shaped prism's profile, over `z ∈ [0, 1]`.
const ELL: [(f64, f64); 6] = [
    (0.0, 0.0),
    (2.0, 0.0),
    (2.0, 1.0),
    (1.0, 1.0),
    (1.0, 2.0),
    (0.0, 2.0),
];

/// The census's findings over the L-shaped prism and the brick
/// `x × y × z`, both turned about `y` by `a1` and then about `x` by `a2`.
fn posed_census(
    (x, y, z): ((f64, f64), (f64, f64), (f64, f64)),
    (a1, a2): (f64, f64),
) -> Vec<ValidationError> {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let (c1, s1, c2, s2) = (a1.cos(), a1.sin(), a2.cos(), a2.sin());
    let pose = move |px: f64, py: f64, pz: f64| {
        let (x1, z1) = (c1 * px - s1 * pz, s1 * px + c1 * pz);
        Point3::new(x1, c2 * py - s2 * z1, s2 * py + c2 * z1)
    };
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &ELL,
        (0.0, 1.0),
        pose,
        FaceGeometry::Certified,
        tol,
    );
    prism_ops(
        &mut body,
        &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        z,
        pose,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    census_and_certify(
        &body,
        &Default::default(),
        band,
        tol,
        <f64 as crate::props::AtRestPolicy>::region_lane(),
    )
}

/// The band's zero `ε`, the middle of the band and three escalation
/// widths `3k·ε`, spelled as the search spelled them (the panics hang on
/// their last bits): the offsets it draws from.
fn offsets() -> (f64, f64, f64) {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    (eps, 0.5 * (1.0 + k) * eps, 3.0 * k * eps)
}

/// **Case 108 of the search** (seed `0xfeed`): the brick
/// `[-½ − 3k·ε, 1 − ε] × [-1, 3] × [½ + mid, 1 − ε]`, turned 0.81 about
/// `y` and 0.6 about `x`. It overlaps the prism through its thickness.
///
/// Panics on `187089470e` at `census::placed`: "a point held on its
/// face's carrier (constructed as the touch of a confirmed pair's
/// cells) reads Err(Indeterminate { margin: 1.0000000614513328e-9, ..
/// predicate: held_on_carrier })". Not run on main.
#[test]
#[ignore = "panics in census::placed (Held::check, held_on_carrier a hair over the band's zero): the delta read of PR 9693, d5"]
fn a_posed_brick_a_zero_width_under_a_prisms_top_panics_the_census_108() {
    let (zero, mid, three) = offsets();
    let findings = posed_census(
        (
            (-0.5 - three, 1.0 - zero),
            (-1.0, 3.0),
            (0.5 + mid, 1.0 - zero),
        ),
        (0.37 + 0.11 * 4.0, 0.53 + 0.07 * 1.0),
    );
    assert!(
        !findings.is_empty(),
        "the two overlap, so the census says something"
    );
}

/// **Case 1056 of the search** (seed `0xfeed`): the brick
/// `[½ + 3k·ε, 1 − ε] × [1, 3] × [-1 + ε, 3k·ε]`, turned 0.37 about `y`
/// and 0.74 about `x`. It stands under the prism's floor, three
/// escalation widths into it.
///
/// Panics on `187089470e` at `census::placed` as case 108 does, on the
/// margin `1.0000000089062057e-9`. Not run on main.
#[test]
#[ignore = "panics in census::placed (Held::check, held_on_carrier a hair over the band's zero): the delta read of PR 9693, d5"]
fn a_posed_brick_a_zero_width_short_of_a_prisms_wall_panics_the_census_1056() {
    let (zero, _, three) = offsets();
    let findings = posed_census(
        ((0.5 + three, 1.0 - zero), (1.0, 3.0), (-1.0 + zero, three)),
        (0.37 + 0.11 * 0.0, 0.53 + 0.07 * 3.0),
    );
    assert!(
        !findings.is_empty(),
        "the two overlap, so the census says something"
    );
}

/// The search's generator: a 64-bit LCG, its high bits.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn pick(&mut self, xs: &[f64]) -> f64 {
        let len = u64::try_from(xs.len()).expect("a short list");
        xs[usize::try_from(self.next() % len).expect("an index")]
    }
}

/// **The search that found the two cases**: 1200 bodies from seed
/// `0xfeed` (`REVIEW_SEED`, `REVIEW_N` override), each the L-shaped
/// prism and a brick on a half-unit grid with each coordinate off the
/// grid by nought (four draws in ten), the middle of the band, three
/// escalation widths or the band's zero, either sign; three bodies in
/// four turned. It prints each case whose census panics. Shape 1: its
/// seed is in its output and its assertion.
#[test]
#[ignore = "the search behind the two reproducers above: prints each panicking case, and fails while any does"]
fn posed_bodies_never_panic_the_census() {
    let (zero, mid, three) = offsets();
    let offs = [0.0, 0.0, 0.0, 0.0, mid, -mid, three, -three, zero, -zero];
    let env = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(default)
    };
    let (seed, n) = (env("REVIEW_SEED", 0xfeed), env("REVIEW_N", 1200));
    let mut rng = Lcg(seed);
    let grid = [-1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0];
    let zgrid = [-1.0, 0.0, 0.5, 1.0, 2.0];
    let mut panicked = Vec::new();
    for case in 0..n {
        let posed = rng.next() % 4 != 0;
        let (m1, m2) = (rng.next() % 7, rng.next() % 5);
        let mut span = |grid: &[f64]| loop {
            let (a, b) = (
                rng.pick(grid) + rng.pick(&offs),
                rng.pick(grid) + rng.pick(&offs),
            );
            if b - a > 0.2 {
                break (a, b);
            }
        };
        let brick = (span(&grid), span(&grid), span(&zgrid));
        #[allow(clippy::cast_precision_loss)] // m1 < 7, m2 < 5
        let turn = if posed {
            (0.37 + 0.11 * m1 as f64, 0.53 + 0.07 * m2 as f64)
        } else {
            (0.0, 0.0)
        };
        if std::panic::catch_unwind(|| posed_census(brick, turn)).is_err() {
            println!("seed {seed:#x} case {case}: brick {brick:?}, turned {turn:?}");
            panicked.push(case);
        }
    }
    assert!(
        panicked.is_empty(),
        "seed {seed:#x}: the census panicked on cases {panicked:?} of {n}"
    );
}
