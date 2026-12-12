//! Rows a fix pass can lift into
//! `crates/geom-brep/tests/a_plane_is_read_wherever_it_is_stated.rs`
//! (they use that file's `exact_offset`; here it is spelled out).
#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Frame, Surface};
use geom_brep::intersect::{PlaneConeSection, plane_cone_section};
use geom_brep::{PlaneSite, Reach, SectionError};
use geom_core::exact::Expansion;
use geom_core::{Band, Point3, Vec3};

fn needle(axis: [f64; 3], radial: [f64; 3]) -> Surface<f64> {
    Surface::Cone {
        frame: Frame::new(
            Point3::origin(),
            Vec3::new(axis[0], axis[1], axis[2]),
            Vec3::new(radial[0], radial[1], radial[2]),
        ),
        half_angle: geom::HalfAngle::fixture(1e-4),
    }
}

fn gap(q: [f64; 3], n: [f64; 3]) -> f64 {
    Expansion::difference_dot([0.0; 3], q, n).estimate()
}

fn site(q: [f64; 3], n: [f64; 3]) -> PlaneSite<f64> {
    PlaneSite::new(Point3::new(q[0], q[1], q[2]), Vec3::new(n[0], n[1], n[2]))
}

/// **A grazing plane stated 1 km along itself with rounded coordinates
/// refuses at the 1e-12 row where its stored numbers put the section's
/// start in band**: the stored plane misses the apex by `4.3e-16 m`,
/// which over `M = sin 2α = 2e-4` is a start `2.15e-12 m` out, in
/// `(1e-12, 1e-11)`. (The in-band row beside it pins `(1e-9, 1e-8)` and
/// says no such start is representable at 1 km on the 1e-12 row.)
#[test]
fn a_grazing_plane_stated_a_kilometre_out_refuses_in_band_at_1e_12() {
    let q: [f64; 3] = [-631.7773158180614, 666.3859090397177, 395.9636895613466];
    let n: [f64; 3] = [-0.2985309790167537, 0.2622450809241072, -0.9176637576467794];
    let cone = needle(
        [-0.8306785671117028, -0.5448204589817033, 0.11464635020886771],
        [0.5525665091586505, -0.7815617589853812, 0.2895366468133181],
    );
    let band = Band::new(1e-12, 1e-11).unwrap();
    let start = gap(q, n).abs() / 2e-4_f64.sin();
    assert!(start > 1.5e-12 && start < 5e-12, "the fixture's start {start:e} is in band");
    let got = plane_cone_section(&site(q, n), &cone, &Reach::fixture(Point3::origin(), 100.0), band);
    assert!(
        matches!(got, Err(SectionError::Escalated(ref d)) if d.predicate == Some("pn_apex_tangent_reach")),
        "{got:?}"
    );
}

/// **A plane stated one metre from a needle's apex is in the class at
/// 1e-12**: it clears the cone by `D = −5e-5`, its stored numbers miss
/// the apex by `1.0e-16 m`, and the ellipse would reach `2.0e-12 m`.
#[test]
fn a_clearing_plane_stated_a_metre_out_refuses_in_band_at_1e_12() {
    let q: [f64; 3] = [-0.17305247937071547, 0.7958978723731172, -0.5801718849923645];
    let n: [f64; 3] = [0.15546636360680566, -0.5596007236627043, -0.8140499001062861];
    let cone = needle(
        [0.9096852651684706, -0.24002227494372314, 0.3389130063396934],
        [0.362183124871633, 0.059190601066275, -0.9302257020764542],
    );
    let band = Band::new(1e-12, 1e-11).unwrap();
    let reach = gap(q, n).abs() / 5e-5;
    assert!(reach > 1.5e-12 && reach < 5e-12, "the fixture's reach {reach:e} is in band");
    let got = plane_cone_section(&site(q, n), &cone, &Reach::fixture(Point3::origin(), 1.0), band);
    assert!(
        matches!(got, Err(SectionError::Escalated(ref d)) if d.predicate == Some("pn_apex_point_reach")),
        "{got:?}"
    );
}

/// **The verdict, not only the size, is read off the exact gap**: a
/// plane stated 1 km along itself whose plain dot product
/// `(apex − q)·n` reads exactly zero while the stored numbers put the
/// apex `1.9e-14 m` off it, a reach `|δ|/|D| = 1.9e-7 m`, 188 zero
/// bands at ε 1e-9: the tilted ellipse, where the plain reading (with
/// or without its charge) serves the apex point or refuses.
#[test]
fn a_far_stated_plane_is_decided_on_its_exact_gap() {
    let q: [f64; 3] = [-491.50408275481277, 845.6312023245594, 208.16245168250316];
    let n: [f64; 3] = [-0.7504551416905149, -0.2899879837734196, -0.5939057581614245];
    let cone = needle(
        [-0.23255210334896562, 0.9570251745886893, -0.1732695427115239],
        [-0.26264670171795357, 0.1097385770055635, 0.9586313967284162],
    );
    let band = Band::new(1e-9, 1e-8).unwrap();
    let plain: f64 = (0.0 - q[0]) * n[0] + (0.0 - q[1]) * n[1] + (0.0 - q[2]) * n[2];
    assert!(plain.abs() < 1e-15, "the plain reading {plain:e} is rounding");
    let reach = gap(q, n).abs() / 1e-7;
    assert!(reach > 1e-7, "the exact reach {reach:e} is far past the band");
    let got = plane_cone_section(&site(q, n), &cone, &Reach::fixture(Point3::origin(), 100.0), band);
    assert!(matches!(got, Ok(PlaneConeSection::TiltedEllipse(_))), "{got:?}");
}
