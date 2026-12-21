//! **A touch of a confirmed pair's cells, a hair past the band's zero
//! from one face's carrier, is placed and not a panic**: an L-shaped
//! prism and a brick through one generic rotation, the brick's faces
//! standing off the prism's planes by the band's own thresholds. The
//! touch is a point of one cell, and its offset from the other face's
//! plane, read by another evaluation than the touch was, stands an ulp or
//! so past the zero (`1.0000000614e-9` and `1.0000000089e-9` at the
//! witness band).

#![allow(clippy::expect_used)]

// Gated to the census, the held point's check and the band they read at.
test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/held.rs",
    "crates/topo/src/contain.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/tolerance.rs",
];

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use test_utils::fuzz;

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
/// widths `3k·ε`. The two rows hang on the last bits of these spellings.
fn offsets() -> (f64, f64, f64) {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    (eps, 0.5 * (1.0 + k) * eps, 3.0 * k * eps)
}

/// How many edges the census finds piercing a face.
fn pierces(findings: &[ValidationError]) -> usize {
    let pierce = |e: &&ValidationError| {
        matches!(
            e,
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeFacePierce { .. },
                ..
            }
        )
    };
    findings.iter().filter(pierce).count()
}

/// The brick `[-½ − 3k·ε, 1 − ε] × [-1, 3] × [½ + mid, 1 − ε]`, turned
/// 0.81 about `y` and 0.6 about `x`: it overlaps the prism through its
/// thickness, its top `ε` under the prism's. Three edges pierce clear of
/// the band: the prism's uprights at `(0, 0)` and `(0, 2)` its floor, and
/// its floor's edge at `x = 1 − ε` the prism's wall `y = 0`. Red where the
/// census holds the touch on the faces' carriers by construction.
#[test]
fn a_posed_brick_a_zero_width_under_a_prisms_top_is_read() {
    let (zero, mid, three) = offsets();
    let findings = posed_census(
        (
            (-0.5 - three, 1.0 - zero),
            (-1.0, 3.0),
            (0.5 + mid, 1.0 - zero),
        ),
        (0.37 + 0.11 * 4.0, 0.53 + 0.07 * 1.0),
    );
    assert_eq!(pierces(&findings), 3, "{findings:#?}");
}

/// The brick `[½ + 3k·ε, 1 − ε] × [1, 3] × [-1 + ε, 3k·ε]`, turned 0.37
/// about `y` and 0.74 about `x`: it stands under the prism's floor, three
/// escalation widths into it. Three edges pierce clear of the band: its
/// upright at `(½, 1)` the prism's floor, its top's edge at `x = ½` the
/// prism's wall `y = 2`, and the floor's edge on that wall its side
/// `x = ½`. Red as the row above is.
#[test]
fn a_posed_brick_a_zero_width_short_of_a_prisms_wall_is_read() {
    let (zero, _, three) = offsets();
    let findings = posed_census(
        ((0.5 + three, 1.0 - zero), (1.0, 3.0), (-1.0 + zero, three)),
        (0.37 + 0.11 * 0.0, 0.53 + 0.07 * 3.0),
    );
    assert_eq!(pierces(&findings), 3, "{findings:#?}");
}

/// **The search over posed bodies**: 1200 bodies, each the L-shaped
/// prism and a brick on a half-unit grid with each coordinate off the
/// grid by nought (six draws in fourteen) or, either sign, by the band's
/// zero, its middle, its edge (`k·ε`) or three escalation widths; three
/// bodies in four turned. None panics the census.
#[test]
fn posed_bodies_never_panic_the_census() {
    let (zero, mid, three) = offsets();
    let edge = Tol::witness().k() * Tol::witness().eps();
    let offs = [
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, zero, -zero, mid, -mid, edge, -edge, three, -three,
    ];
    let mut rng = fuzz::start("posed_bodies_never_panic_the_census");
    let grid = [-1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0];
    let zgrid = [-1.0, 0.0, 0.5, 1.0, 2.0];
    let mut panicked = Vec::new();
    for case in 0..fuzz::scaled(1200) {
        let mut pick = |xs: &[f64]| xs[rng.below(xs.len())];
        let mut span = |grid: &[f64]| loop {
            let (a, b) = (pick(grid) + pick(&offs), pick(grid) + pick(&offs));
            if b - a > 0.2 {
                break (a, b);
            }
        };
        let brick = (span(&grid), span(&grid), span(&zgrid));
        let turn = if rng.below(4) == 0 {
            (0.0, 0.0)
        } else {
            (0.37 + rng.range(0.0, 0.77), 0.53 + rng.range(0.0, 0.35))
        };
        if std::panic::catch_unwind(|| posed_census(brick, turn)).is_err() {
            panicked.push((case, brick, turn));
        }
    }
    assert!(
        panicked.is_empty(),
        "the census panicked on {panicked:?}; {}",
        fuzz::replay()
    );
}
