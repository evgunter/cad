//! **A wall whose rim row stands a fraction of ε off its partner**: the
//! row's distance is the partner's own, so the section answers one way
//! whatever the partner's kind. The rim is a quarter circle of radius
//! [`R`] about `z`, and every partner here holds the whole circle: a plane
//! level with it, a cone and a ring torus about `z`. A quarter circle's
//! control box reaches in to `R/√2` from the axis and its middle control
//! point out to `√2·R`, so a distance read over the box alone is several
//! times the row's against a partner whose divisor varies over it.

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
            partner: Surface::Cone {
                frame: upright(R * cos / sin),
                half_angle: geom::HalfAngle::fixture(RISE),
            },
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

/// A wall that leaves the rim outward, `off` metres off the partner there.
fn leaning(rim: &Rim, off: f64) -> Surface<f64> {
    wall(rim, &[(0.0, off), (0.03, 0.006 + off)])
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

/// Every partner answers as the plane does, on each wall `off` ε off it.
fn answers_as_the_plane(walls: &str, wall: fn(&Rim, f64) -> Surface<f64>, offs: &[f64]) {
    let [plane, others @ ..] = rims();
    for &k in offs {
        let off = k * band().zero();
        let expect = answer(&plane, &wall(&plane, off));
        for rim in &others {
            assert_eq!(
                answer(rim, &wall(rim, off)),
                expect,
                "{walls} {k} ε off {}",
                rim.what
            );
        }
    }
}

/// **An arched wall's row within ε of its partner is a contact beside the
/// arc the wall crosses it in**, on a cone and a torus as on a plane. Red
/// against the row's distance read over its control box, which puts a cone's
/// row at twice its distance and this torus's at fourteen times: at 0.9 ε
/// off the cone and 0.3 ε off the torus the section lists the arc and says
/// nothing of the row.
#[test]
fn an_arched_walls_row_within_eps_is_a_contact_on_a_cone_and_a_torus() {
    let [plane, ..] = rims();
    let eps = band().zero();
    let two = answer(&plane, &arched(&plane, 0.3 * eps));
    let one = answer(&plane, &arched(&plane, 1e4 * eps.min(1e-7)));
    assert_ne!(two, one, "the plane's row is a contact beside the arc");
    answers_as_the_plane("arched", arched, &[0.3, -0.3, 0.9, -0.9]);
}

/// **A leaning wall's row answers on a cone and a torus as on a plane**: a
/// contact where it stands outside, and in band where the wall crosses the
/// partner within the band beyond it. Red against the row's distance read
/// over its control box, which reads the row 0.9 ε inside the cone as a
/// crossing.
#[test]
fn a_leaning_walls_row_within_eps_answers_on_a_cone_and_a_torus_as_on_a_plane() {
    answers_as_the_plane("leaning", leaning, &[0.3, -0.3, 0.9, -0.9]);
}

/// **A strip beside a row is cut no finer than its answer needs**: the wall
/// 0.9 ε off the torus leaves the row so slowly that no cover of any rung
/// comes within ε, and a few points of each strip show it. Read on to the
/// last cut at every rung the section spends 2,434 partial readings here,
/// and answers the same.
#[test]
fn a_strip_whose_cover_cannot_come_within_eps_is_not_cut_on() {
    let [.., torus] = rims();
    let wall = arched(&torus, 0.9 * band().zero());
    let (before, _) = crate::ssi::boundary::partial_reads();
    let got = answer(&torus, &wall);
    let (after, _) = crate::ssi::boundary::partial_reads();
    assert!(got.starts_with("Reached"), "{got}");
    assert!(after - before < 400, "{} readings", after - before);
}

/// **A row in band is not decided, whatever else the section holds** (C5):
/// 3 ε outside its partner, an arched wall's row escalates beside the arc
/// the wall crosses the partner in, on the plane, the cone and the torus.
/// Red against a section that asks its wall's sides only where it would be
/// empty, which lists the arc and says nothing of the row.
#[test]
fn an_arched_walls_row_in_band_escalates_beside_the_arc() {
    for rim in rims() {
        let wall = arched(&rim, 3.0 * band().zero());
        assert_eq!(answer(&rim, &wall), "in band", "off {}", rim.what);
    }
}
