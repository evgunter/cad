//! **A wall whose rim row stands a fraction of ε off its partner.** The
//! rim is a quarter circle of radius [`R`] about `z`, and every partner here
//! holds the whole circle: a plane level with it, a cone and a ring torus
//! about `z`. The row's distance is the partner's own whatever its kind, and
//! the section does not read it so
//! (`work/sectarms/the-boundary-pass-reads-a-sides-distance-from-a-cone-or-torus-many-times-too-far.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/spline_implicit.rs",
    "crates/geom-brep/src/pair_section/spline_implicit/curved.rs",
    "crates/geom-brep/src/pair_section/spline_implicit/sides.rs",
    "crates/geom-brep/src/ssi/boundary.rs",
    "crates/geom-brep/src/ssi/residual.rs",
    "crates/geom-brep/src/ssi/section.rs",
    "crates/geom-core/src/spline/compose.rs",
];

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};
use geom::{NurbsSurface, Surface};
use geom_core::Vec3;
use geom_core::spline::KnotVector;

use super::carry_rows::{band, pt};
use crate::intersect::SectionError;
use crate::pair_section::{Components, SectionRead, SsiLane, pair_section};

/// The rim's radius.
const R: f64 = 0.225;

/// The cone's half-angle, and the angle up the torus's tube, at the rim.
const RISE: f64 = 0.5;

/// A partner that holds the rim, and the angle its meridian leans in by
/// from `z` there; a plane's normal is `z`, so its meridian leans by a
/// right angle.
struct Rim {
    what: &'static str,
    partner: Surface<f64>,
    rise: f64,
}

fn rims() -> [Rim; 3] {
    let (sin, cos) = RISE.sin_cos();
    let minor = 0.1;
    let upright = |z: f64| geom::Frame::new(pt(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x());
    [
        Rim {
            what: "the plane",
            partner: Surface::Plane {
                frame: upright(0.0),
            },
            rise: FRAC_PI_2,
        },
        Rim {
            what: "the cone",
            partner: Surface::Cone(geom::Cone::at_apex(
                upright(R * cos / sin),
                geom::ConeSlope::fixture_half_angle(RISE),
            )),
            rise: RISE,
        },
        Rim {
            what: "the torus",
            partner: Surface::Torus {
                frame: upright(-minor * sin),
                ring: geom::RingTorus::fixture(R - minor * cos, minor, geom_core::Tol::witness()),
            },
            rise: RISE,
        },
    ]
}

/// The wall over the rim whose rows stand `(h, d)` off it: `h` metres up
/// the partner's meridian line at the rim and `d` out along its normal.
fn wall(rim: &Rim, rows: &[(f64, f64)]) -> Surface<f64> {
    let clamped = |p: usize| {
        let knots = [0.0, 1.0].into_iter().flat_map(|k| vec![k; p + 1]);
        KnotVector::clamped(knots.collect(), p).unwrap()
    };
    let (sin, cos) = rim.rise.sin_cos();
    let control = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .into_iter()
        .flat_map(|(x, y)| rows.iter().map(move |&(h, d)| (x, y, h, d)))
        .map(|(x, y, h, d)| {
            let r = R - h * sin + d * cos;
            pt(r * x, r * y, h * cos + d * sin)
        })
        .collect();
    let weights = [1.0, FRAC_1_SQRT_2, 1.0]
        .into_iter()
        .flat_map(|w| vec![w; rows.len()])
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(clamped(2), clamped(rows.len() - 1), control, weights).unwrap(),
    ))
}

/// A wall that leaves the rim outward, `off` metres off the partner there,
/// and crosses the partner higher up.
fn arched(rim: &Rim, off: f64) -> Surface<f64> {
    wall(
        rim,
        &[(0.0, off), (0.015, 0.008 + off), (0.03, -0.02 + off)],
    )
}

/// The section's answer: its reaches; or how it refuses.
fn answer(rim: &Rim, wall: &Surface<f64>) -> String {
    match pair_section(&rim.partner, wall, None, Some(SsiLane::marched()), band()) {
        Ok(SectionRead::Built(section)) => match section.components() {
            Components::Reaching(reached) => format!("{reached:?}"),
            other => format!("another section: {other:?}"),
        },
        Ok(SectionRead::Elsewhere(_)) => "elsewhere".into(),
        Err(SectionError::Escalated(_)) => "in band".into(),
        Err(other) => format!("another refusal: {other:?}"),
    }
}

/// **What the section answers today, which is wrong**
/// (`the-boundary-pass-reads-a-sides-distance-from-a-cone-or-torus-many-times-too-far`):
/// an arched wall's row within ε of a cone or a torus is left out, and the
/// section lists only the arc the wall crosses the partner in, as if the row
/// stood far off. On a plane the row is a contact beside the arc, which is
/// the right answer on all three. Red when the row is read: the cure turns
/// this into "every partner answers as the plane does".
#[test]
fn today_a_row_within_eps_of_a_cone_or_a_torus_is_left_out_beside_the_arc() {
    let [plane, cone, torus] = rims();
    let eps = band().zero();
    let arc_alone = answer(&plane, &arched(&plane, 1e4 * eps.min(1e-7)));
    assert!(arc_alone.starts_with("Reached"), "{arc_alone}");
    for (rim, k) in [(&cone, 0.9), (&torus, 0.3), (&torus, 0.6)] {
        let with_the_row = answer(&plane, &arched(&plane, k * eps));
        assert!(with_the_row.starts_with("Reached"), "{with_the_row}");
        assert_ne!(with_the_row, arc_alone, "{k} ε off the plane");
        assert_eq!(
            answer(rim, &arched(rim, k * eps)),
            arc_alone,
            "{k} ε off {}",
            rim.what
        );
    }
}
