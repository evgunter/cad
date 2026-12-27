//! **The section certificate's verdict rows**: the classifier on
//! surfaces, the per-pair rule on constructed classifications, and the
//! scan over real faces where a row needs a face that no public door
//! builds (a seamless band, a lone-vertex ring). The op-level rows are
//! `crates/sweep/tests/germ_interior_oval.rs`.
//!
//! Every row names the certificate it pins and the mutant that turns it
//! red.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

use super::search_kit::band;
use super::*;
use crate::boolean::fan::FanRead;
use crate::boolean::ops;
use crate::boolean::section_cert::SectionCertRead;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet};
use crate::{Body, FaceKey, Operand};
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Point3, Tol, Vec3};

pub(super) const LEVER: f64 = 5.0;

pub(super) fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

pub(super) fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

pub(super) fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    let normal = normal.normalize();
    Surface::Plane {
        frame: geom::Frame::new(origin, normal, normal.orthonormal_basis().0),
    }
}

pub(super) fn cylinder(origin: Point3<f64>, axis: Vec3<f64>, radius: f64) -> Surface<f64> {
    let axis = axis.normalize();
    Surface::Cylinder {
        frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

pub(super) fn sphere(center: Point3<f64>, radius: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

pub(super) fn torus(center: Point3<f64>, major: f64, minor: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    }
}

/// The donut of the torus doors, about `z` here: `R = 2`, `r = 0.5`.
fn donut() -> Surface<f64> {
    torus(p(0.0, 0.0, 0.0), 2.0, 0.5)
}

/// The rows' reach, a ball of diameter [`LEVER`] about the origin, where
/// every row's torus and walls stand, and their region, the ball of
/// radius [`LEVER`] there, across which two cylinders' pose levers a
/// tilt by [`LEVER`] from an axis through the origin, as the reach's
/// diameter does. A torus pair's section value reads its own ball and
/// neither of these (`geom_brep::pair_section::torus`).
pub(super) fn classify(f: &Surface<f64>, g: &Surface<f64>) -> Section<f64> {
    super::classify(
        f,
        g,
        &geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(
            p(0.0, 0.0, 0.0),
            LEVER / 2.0,
        )),
        Some(geom_brep::ExtentBall::fixture(p(0.0, 0.0, 0.0), LEVER)),
        Some(geom_brep::SsiLane::marched()),
        band(),
    )
}

/// [`classify`] with no march door.
fn unmarched(f: &Surface<f64>, g: &Surface<f64>) -> Section<f64> {
    super::classify(
        f,
        g,
        &geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(
            p(0.0, 0.0, 0.0),
            LEVER / 2.0,
        )),
        None,
        None,
        band(),
    )
}

/// `(count, single, essential on F, essential on G, unbounded)`, per
/// component.
pub(super) type Shape = (usize, bool, Vec<bool>, Vec<bool>, Vec<bool>);

pub(super) fn shape(s: &Section<f64>) -> Shape {
    match s {
        Section::Components { parts, single } => (
            parts.len(),
            *single,
            parts.iter().map(|c| c.essential_f).collect(),
            parts.iter().map(|c| c.essential_g).collect(),
            parts.iter().map(|c| c.unbounded).collect(),
        ),
        other => panic!("not classified: {other:?}"),
    }
}

/// The lone component's witness.
pub(super) fn witness(s: &Section<f64>) -> Point3<f64> {
    match s {
        Section::Components {
            parts,
            single: true,
        } if parts.len() == 1 => parts[0]
            .witness
            .expect("a lone component carries a witness"),
        other => panic!("not a lone component: {other:?}"),
    }
}

/// The witness lies on both carriers.
pub(super) fn on_both(w: Point3<f64>, f: &Surface<f64>, g: &Surface<f64>) {
    for s in [f, g] {
        let r = geom_brep::implicit_residual(s, w);
        assert!(r.abs() < 1e-12, "witness {w:?} is {r} off {s:?}");
    }
}

pub(super) fn tangent(s: &Section<f64>) -> geom_core::Predicate {
    match s {
        &Section::Tangent(name) => name,
        other => panic!("not a tangency: {other:?}"),
    }
}

pub(super) fn touch(s: &Section<f64>) -> Touch<f64> {
    match s {
        Section::Touch(t) => *t,
        other => panic!("not a touch: {other:?}"),
    }
}

// -------------------------------------------------------------------
// Torus × plane
// -------------------------------------------------------------------

/// **Two `(0,1)` ovals: a plane through the hole cuts the tube on both
/// sides** (the bar threading the hole). Essential on the torus, so W2
/// carries it; there is no witness, so without W2 it refuses.
#[test]
fn a_plane_through_the_hole_cuts_two_essential_ovals() {
    let pl = plane(p(0.3, 0.0, 0.0), v(1.0, 0.0, 0.0));
    let s = classify(&donut(), &pl);
    assert_eq!(
        shape(&s),
        (
            2,
            false,
            vec![true, true],
            vec![false, false],
            vec![false, false]
        )
    );
    // The mirror order: the flags swap with the faces.
    let s = classify(&pl, &donut());
    assert_eq!(
        (shape(&s).2, shape(&s).3),
        (vec![false, false], vec![true, true])
    );
}

/// **Two `(1,0)` curves: a plane cutting both tube circles** — the
/// pin's `y = ±0.3` faces against the half donut (axis `y` there, `z`
/// here: the plane `z = 0.3`).
#[test]
fn a_plane_across_the_tube_cuts_two_parallels() {
    let s = classify(&donut(), &plane(p(0.0, 0.0, 0.3), v(0.0, 0.0, 1.0)));
    assert_eq!((shape(&s).0, shape(&s).2), (2, vec![true, true]));
}

/// **The scrape oval, and its side.** `x = 2.45` scrapes the near tube
/// circle and `x = −2.45` the far one: a single null oval whose witness
/// lies on BOTH carriers, on the plane's own side. A classifier that
/// swaps `σ` puts the witness on the other tube circle, which the plane
/// misses: red.
#[test]
fn a_scrape_oval_is_one_null_component_witnessed_on_its_own_side() {
    for x in [2.45, -2.45, 2.2, -1.7] {
        let pl = plane(p(x, 0.0, 0.0), v(1.0, 0.0, 0.0));
        let s = classify(&donut(), &pl);
        assert_eq!(
            shape(&s),
            (1, true, vec![false], vec![false], vec![false]),
            "x = {x}"
        );
        let w = witness(&s);
        on_both(w, &donut(), &pl);
        assert!(
            w.x * x > 0.0,
            "x = {x}: the witness sits on the plane's side"
        );
    }
    // A tilted plane scraping the outer wall off the midplane.
    let pl = plane(p(2.4, 0.0, 0.2), v(1.0, 0.3, 0.4));
    on_both(witness(&classify(&donut(), &pl)), &donut(), &pl);
}

/// **A plane at a saddle of its height, or tangent along a parallel,
/// refuses (R-tan)**: a plane on the inner equator, from either tube
/// circle, meets the torus in a figure eight through a saddle of the
/// height; the plane on the top circle stands along the height's maximum
/// circle, a parallel, whose touch would need the sweep to see edges
/// outside the solid, which the line × torus door does not
/// (`work/germ/the-line-torus-door-misses-silently-within-the-band.md`).
/// Mutant: `σ·d`'s sign read the other way (the saddle a touch).
#[test]
fn a_plane_at_a_saddle_or_on_the_top_circle_refuses_as_a_tangency() {
    let s = classify(&donut(), &plane(p(1.5, 0.0, 0.0), v(1.0, 0.0, 0.0)));
    assert_eq!(tangent(&s), geom_brep::PlaneTorusRead::NearTube.erased());
    let s = classify(&donut(), &plane(p(-1.5, 0.0, 0.0), v(1.0, 0.0, 0.0)));
    assert_eq!(tangent(&s), geom_brep::PlaneTorusRead::FarTube.erased());
    let s = classify(&donut(), &plane(p(0.0, 0.0, 0.5), v(0.0, 0.0, 1.0)));
    assert!(<geom_brep::PlaneTorusRead as geom_core::Decision>::of(tangent(&s)).is_some());
}

/// A length strictly inside the run's band sliver — past `zero`, short
/// of `escalate` — where a margin decides neither way, at whatever
/// eps the run carries.
pub(super) fn in_sliver() -> f64 {
    let b = band();
    0.5 * (b.zero() + b.escalate())
}

/// **A near-axial plane** at the tube's top: tangent or decided, never
/// a wrong class. Its tilt `s` is set so the near-tube margin `s·R` at
/// `h = r` sits in the band's sliver, so the top circle's pinch refuses
/// R-tan at every eps; just inside and just outside, both tube circles
/// are cut or both missed.
#[test]
fn a_near_axial_plane_is_decided_or_tangent_never_wrong() {
    let n = v(in_sliver() / 2.0, 0.0, 1.0);
    for (h, want) in [(0.5, None), (0.4, Some(2)), (0.6, Some(0))] {
        let s = classify(&donut(), &plane(p(0.0, 0.0, h), n));
        match (want, &s) {
            (None, Section::Tangent(_)) => {}
            (Some(k), Section::Components { parts, .. }) => {
                assert_eq!(parts.len(), k, "h = {h}");
            }
            _ => panic!("h = {h}: {s:?}"),
        }
    }
}

// -------------------------------------------------------------------
// Torus × sphere
// -------------------------------------------------------------------

#[test]
fn torus_and_ball_every_class() {
    // A ball on the axis cutting the tube's top: two parallels, W2.
    let s = classify(&donut(), &sphere(p(0.0, 0.0, 1.0), 2.2));
    assert_eq!(shape(&s).2, vec![true, true]);
    // A ball swallowing an arc of the donut: two `(0,1)` loops, W2.
    let s = classify(&donut(), &sphere(p(2.0, 0.0, 0.0), 1.0));
    assert_eq!(shape(&s).2, vec![true, true]);
    // A ball scraping the outer wall: one null loop, on both carriers.
    let ball = sphere(p(2.9, 0.3, 0.1), 0.6);
    on_both(witness(&classify(&donut(), &ball)), &donut(), &ball);
    // The same scrape from the hole's side, operands swapped.
    let ball = sphere(p(1.2, 0.0, 0.0), 0.4);
    on_both(witness(&classify(&ball, &donut())), &donut(), &ball);
    // A ball clear of the tube, and one inside it.
    assert_eq!(
        shape(&classify(&donut(), &sphere(p(4.0, 0.0, 0.0), 0.5))).0,
        0
    );
    assert_eq!(
        shape(&classify(&donut(), &sphere(p(2.0, 0.0, 0.0), 0.2))).0,
        0
    );
    // A ball in the hole tangent to the inner equator, the strict minimum
    // of the distance from its centre: a touch there.
    let ball = sphere(p(1.0, 0.0, 0.0), 0.5);
    let t = touch(&classify(&donut(), &ball));
    assert_eq!(t.name, geom_brep::TorusPairRead::SphereGap.erased());
    assert!((t.at - p(1.5, 0.0, 0.0)).norm() < 1e-12, "{t:?}");
    on_both(t.at, &donut(), &ball);
}

// -------------------------------------------------------------------
// Torus × coaxial and parallel-axis partners
// -------------------------------------------------------------------

#[test]
fn coaxial_partners_meet_the_torus_in_parallels() {
    let s = classify(&donut(), &cylinder(p(0.0, 0.0, -3.0), Vec3::unit_z(), 2.2));
    assert_eq!(
        shape(&s),
        (
            2,
            false,
            vec![true, true],
            vec![true, true],
            vec![false, false]
        )
    );
    let s = classify(&donut(), &torus(p(0.0, 0.0, 0.3), 2.3, 0.5));
    assert_eq!((shape(&s).0, shape(&s).3), (2, vec![true, true]));
    // A coaxial wall on the tube's outer equator: tangent along it.
    let s = classify(&donut(), &cylinder(p(0.0, 0.0, -3.0), Vec3::unit_z(), 2.5));
    assert_eq!(tangent(&s), geom_brep::TorusPairRead::CoaxialWall.erased());
}

#[test]
fn a_parallel_axis_cylinder_every_class() {
    // A pin through the tube: two loops encircling the pin, W2 on it.
    let s = classify(&donut(), &cylinder(p(2.0, 0.0, -1.0), Vec3::unit_z(), 0.2));
    assert_eq!(
        shape(&s),
        (
            2,
            false,
            vec![false, false],
            vec![true, true],
            vec![false, false]
        )
    );
    // A pin straddling the outer equator: the null loop at θ = π.
    let pin = cylinder(p(2.5, 0.0, -1.0), Vec3::unit_z(), 0.2);
    let w = witness(&classify(&donut(), &pin));
    on_both(w, &donut(), &pin);
    assert!((w.x - 2.3).abs() < 1e-12, "{w:?}");
    // A pin straddling the inner equator: the null loop at θ = 0.
    let pin = cylinder(p(1.5, 0.1, -1.0), Vec3::unit_z(), 0.2);
    on_both(witness(&classify(&pin, &donut())), &donut(), &pin);
    // A fat offset cylinder crossing the tube twice: two `(0,1)` loops.
    let s = classify(&donut(), &cylinder(p(2.0, 0.0, -1.0), Vec3::unit_z(), 1.0));
    assert_eq!(shape(&s).2, vec![true, true]);
}

/// **A general torus pose is read from its march**: a torus against an
/// oblique cylinder (the backstop's tilted rod,
/// `union-backstop-catches-a-suspect-body-from-a-tilted-rod-in-a-half-donut`)
/// and a tilted torus, which no closed form counts. Each loop the march
/// lists carries a witness on both surfaces within its pad (the loop's
/// tube), and a lone loop's count is certified; without a march the pose
/// refuses R-lane by the scalar's name.
#[test]
fn a_general_torus_pose_is_read_from_its_march() {
    let rod = cylinder(
        p(1.8, 0.0, 0.0),
        v(-(0.5f64).sin(), 0.0, -(0.5f64).cos()),
        0.15,
    );
    let tilted = |center| Surface::Torus {
        frame: geom::Frame::new(
            center,
            v(0.0, (0.5f64).sin(), (0.5f64).cos()),
            Vec3::unit_x(),
        ),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    };
    for (what, partner, count) in [
        ("the tilted rod", rod.clone(), 2),
        ("the tilted torus", tilted(p(1.0, 0.2, 0.3)), 1),
    ] {
        let s = classify(&donut(), &partner);
        // At ε 1e-6 the tilted torus's march straddles its tube
        // (`work/secttorus/the-torus-doors-tube-straddles-transverse-poses-at-a-coarse-band.md`).
        if matches!(s, Section::Unmarched) && Tol::witness().eps() == 1e-6 {
            continue;
        }
        let Section::Components { parts, single } = &s else {
            panic!("{what}: {s:?}");
        };
        assert_eq!((parts.len(), *single), (count, count == 1), "{what}");
        let Ok(geom_brep::SectionRead::Built(section)) =
            geom_brep::pair_section(&donut(), &partner, None, None::<geom_core::NoLane>, band())
        else {
            panic!("{what}: the value builds the pair");
        };
        let carried = section
            .carry(Some(geom_brep::SsiLane::marched()), band())
            .expect("the march carries");
        for (c, k) in parts.iter().zip(carried.components()) {
            let w = c.witness.expect("a marched loop's witness");
            assert!(
                w.equals_exactly(k.witness),
                "{what}: the witness is the carrier's middle"
            );
            assert_eq!(
                c.pad, k.reach,
                "{what}: the witness's pad is its loop's reach"
            );
            // Closeness: the witness lies on the carrier, within its
            // certified limb-2 bound of each surface.
            let sup = k
                .certificate()
                .expect("a fitted loop")
                .limbs()
                .unwrap()
                .hull_sup;
            for surface in [&donut(), &partner] {
                let d = metric_distance(surface, w);
                assert!(
                    d <= sup + 1e-15,
                    "{what}: witness {w:?} is {d:e} off, past {sup:e}"
                );
            }
        }
    }
    let unmarched = super::classify(
        &donut(),
        &rod,
        &geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(
            p(0.0, 0.0, 0.0),
            LEVER / 2.0,
        )),
        None,
        None,
        band(),
    );
    assert!(
        matches!(unmarched, Section::NoLane("f64")),
        "no march: {unmarched:?}"
    );
    assert_eq!(
        certify_section_pair(&unmarched, false, band(), |_| Sheet::Not, at(None, None)),
        Err(Refusal::NoLane("f64"))
    );
    // A count whose sweep ran out of its cap refuses as the cap, and
    // no tangency: it read no margin.
    let cap = geom_core::work::Cap::new(
        &geom_core::work::Counted {
            name: "a_rows_cells",
            unit: "cells",
        },
        8,
    );
    let out = geom_core::work::Allowed::fixed(cap).ran_out(8);
    let spent = of_pair_section::<f64>(&Err(geom_brep::SectionError::Spent(out)), band(), |_| {
        panic!("a refused section is not marched")
    });
    assert_eq!(
        certify_section_pair(&spent, false, band(), |_| Sheet::Not, at(None, None)),
        Err(Refusal::Spent(out))
    );
    // So does one whose march ran out of a cap, where any other refusal of
    // the march is a march that refused.
    let marched = |stop| {
        of_carried::<f64>(Err(&geom_brep::CarryError::Refused(
            geom_brep::CarryRefusal::March(geom_brep::SsiError::WallImage(stop)),
        )))
    };
    assert!(matches!(
        marched(geom_brep::WallImageStop::Spent(out)),
        Section::Spent(cap) if cap == out
    ));
    assert!(matches!(
        marched(geom_brep::WallImageStop::AmbiguousBranch { t: 0.0, apart: 1.0 }),
        Section::Unmarched
    ));
    // About `(1, 0, 0)` the second core passes `(3, 0, 0)` and
    // `(−1, 0, 0)`, each a unit from the first core along a common normal:
    // the tubes touch there, a tangency the critical gap decides.
    assert_eq!(
        tangent(&classify(&donut(), &tilted(p(1.0, 0.0, 0.0)))),
        geom_brep::TorusPairRead::ToriGap.erased()
    );
}

/// The distance in metres of `q` from a cylinder or a torus.
fn metric_distance(s: &Surface<f64>, q: Point3<f64>) -> f64 {
    match *s {
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let w = q - origin;
            ((w - axis * w.dot(axis)).norm() - radius.get()).abs()
        }
        Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (frame.origin(), frame.axis());
            let w = q - center;
            let z = w.dot(axis);
            (((w - axis * z).norm() - major_radius).hypot(z) - minor_radius).abs()
        }
        _ => unreachable!("a cylinder or a torus"),
    }
}

/// **A marched witness is placed against the band padded by twice its
/// pad**, a closed-form one against the band itself: the placement is
/// handed the band it reads, so a certificate that dropped the pad reads
/// the marched witness at the bare band and this row goes red.
#[test]
fn a_marched_witness_is_placed_padded() {
    let pad = 1e-3;
    for (what, pad, want) in [
        ("marched", pad, band().zero() + 2.0 * pad),
        ("closed form", 0.0, band().zero()),
    ] {
        let s: Section<f64> = Section::Components {
            parts: vec![Component {
                unbounded: false,
                essential_f: false,
                essential_g: false,
                witness: Some(p(0.0, 0.0, 0.0)),
                reaches: None,
                pad,
            }],
            single: true,
        };
        let mut seen = Vec::new();
        let got = certify_section_pair(
            &s,
            false,
            band(),
            |_| Sheet::Not,
            |_, b| {
                seen.push(b.zero());
                [OUT, IN]
            },
        );
        assert_eq!(got, Ok(vec![Cleared::Out(Side::F)]), "{what}");
        assert_eq!(seen, [want], "{what}: the band it is placed against");
    }
}

/// **R-reach**: a cone whose apex lies on a torus off its axis (a node,
/// which no march ends a branch at). (A cone against a torus
/// clear of its apex is the section value's, marched; a
/// cone against a cylinder or another cone is the section value's,
/// `section_cert_cone_pair_rows`; a torus on a
/// parallel axis is `section_cert_parallel_tori_rows`'; a cone against a
/// spline is [`a_cone_over_a_bump_meets_it_in_one_loop_about_its_axis`].)
#[test]
fn intractable_poses_refuse_on_reach() {
    let cone = Surface::Cone {
        frame: geom::Frame::new(p(0.0, 0.0, 3.0), Vec3::unit_z(), Vec3::unit_x()),
        slope: geom::ConeSlope::fixture_half_angle(0.4),
    };
    let partner = torus(p(-2.5, 0.0, 3.0), 2.0, 0.5);
    for (what, f, g) in [
        ("the cone and a torus its apex lies on", &cone, &partner),
        (
            "a torus the cone's apex lies on, and the cone",
            &partner,
            &cone,
        ),
    ] {
        assert!(matches!(classify(f, g), Section::Intractable), "{what}");
    }
}

/// **A cone over a bump meets it in one loop about its axis.** The apex
/// stands at `z = 3`, over the bump's top at `1.125`, so only the lower
/// nappe reaches the bump, and there it is the graph `z = 3 − ρ/tan 0.4`,
/// falling by 2.36 per unit of `ρ`. The bump is the graph
/// `z = 18·(¼ − x²/16)·(¼ − y²/16)`, whose slope is under 1.6 everywhere.
/// So along every ray from the axis the cone starts above the bump and
/// crosses it once: one loop, about the axis, reaching no side of the
/// bump, whose corners the cone passes under. The loop is essential on the
/// cone, and claimed on it alone.
#[test]
fn a_cone_over_a_bump_meets_it_in_one_loop_about_its_axis() {
    let angle = 0.4;
    let cone = Surface::Cone {
        frame: geom::Frame::new(p(0.0, 0.0, 3.0), Vec3::unit_z(), Vec3::unit_x()),
        slope: geom::ConeSlope::fixture_half_angle(angle),
    };
    for (what, s, essential) in [
        (
            "the cone and the bump",
            classify(&cone, &bump()),
            (true, false),
        ),
        (
            "the bump and the cone",
            classify(&bump(), &cone),
            (false, true),
        ),
    ] {
        let Section::Components { parts, single } = &s else {
            panic!("{what}: {s:?}")
        };
        let [part] = &parts[..] else {
            panic!("{what}: {s:?}")
        };
        assert!(
            *single && !part.unbounded && part.reaches.is_none(),
            "{what}: {s:?}"
        );
        assert_eq!(
            (part.essential_f, part.essential_g),
            essential,
            "{what}: {s:?}"
        );
        let w = part.witness.expect("a loop has its witness");
        let off_cone = w.x.hypot(w.y) * angle.cos() - (3.0 - w.z) * angle.sin();
        let off_bump = w.z - 18.0 * (0.25 - w.x * w.x / 16.0) * (0.25 - w.y * w.y / 16.0);
        let room = part.pad + 1e-12;
        assert!(
            off_cone.abs() <= room,
            "{what}: {off_cone:e} off the cone, {s:?}"
        );
        assert!(
            off_bump.abs() <= 2.0 * room,
            "{what}: {off_bump:e} off the bump, {s:?}"
        );
    }
}

/// A bicubic bump over `[−2, 2]²`: boundary rows in `z = 0`, the inner
/// four control points at `z = 2`.
fn bump() -> Surface<f64> {
    use geom_core::spline::KnotVector;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let mut control = Vec::new();
    for i in 0..4 {
        for j in 0..4 {
            let inner = (1..3).contains(&i) && (1..3).contains(&j);
            control.push(p(
                -2.0 + 4.0 * f64::from(i) / 3.0,
                -2.0 + 4.0 * f64::from(j) / 3.0,
                if inner { 2.0 } else { 0.0 },
            ));
        }
    }
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 16]).unwrap(),
    ))
}

/// **NURBS × plane with no march door: W0 on the control net, else
/// R-lane**, in both orders. A plane clear of every control point, on
/// either side and either orientation, is apart before any reading; a
/// plane that cuts the net and one that touches its top row are read
/// whole (`section_cert_spline_rows`), which a scalar with no march door
/// does not; a net that is not finite is refused at the hull, with or
/// without a door (R-reach). Two spline patches are read whole too
/// (`section_cert_spline_pair_rows`), so with no door they are R-lane.
/// Red against W0 reading any one point clear rather than all (the cut
/// and touching planes), against W0 dropped (the clear ones), and against
/// the poison read past the hull (R-lane).
#[test]
fn a_nurbs_patch_and_a_plane_are_apart_by_the_net_or_refuse_with_no_lane() {
    let poisoned = crate::fixtures::poisoned_net(|_| true);
    let apart =
        |s: &Section<f64>| matches!(s, Section::Components { parts, .. } if parts.is_empty());
    for (what, pl, want_apart) in [
        ("above", plane(p(0.0, 0.0, 2.5), v(0.0, 0.0, 1.0)), true),
        (
            "above, flipped",
            plane(p(0.0, 0.0, 2.5), v(0.0, 0.0, -1.0)),
            true,
        ),
        ("below", plane(p(0.0, 0.0, -0.1), v(0.0, 0.0, 1.0)), true),
        ("oblique", plane(p(0.0, 0.0, 2.4), v(-0.3, 0.0, 1.0)), true),
        ("cutting", plane(p(0.0, 0.0, 0.8), v(0.0, 0.0, 1.0)), false),
        ("touching", plane(p(0.0, 0.0, 2.0), v(0.0, 0.0, 1.0)), false),
    ] {
        for s in [unmarched(&bump(), &pl), unmarched(&pl, &bump())] {
            if want_apart {
                assert!(apart(&s), "{what}: {s:?}");
            } else {
                assert!(matches!(s, Section::NoLane("f64")), "{what}: {s:?}");
            }
        }
    }
    let pl = plane(p(0.0, 0.0, 2.5), v(0.0, 0.0, 1.0));
    assert!(matches!(unmarched(&poisoned, &pl), Section::Intractable));
    assert!(matches!(
        unmarched(&bump(), &bump()),
        Section::NoLane("f64")
    ));
}

// -------------------------------------------------------------------
// Cylinder × cylinder and × plane
// -------------------------------------------------------------------

/// **The P0 saddle loop**: `r₁ = 1` about `z`, `r₂ = 0.5` about `x` at
/// `y = 1.3`. One null loop, witnessed on both walls by the ruling
/// sweep. Reading the middle row as the first (two thin-essential loops)
/// would let W2 clear it on the arc face.
#[test]
fn the_p0_saddle_loop_is_one_null_component() {
    let a = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 1.0);
    let b = cylinder(p(-3.0, 1.3, 0.0), Vec3::unit_x(), 0.5);
    let s = classify(&a, &b);
    assert_eq!(shape(&s), (1, true, vec![false], vec![false], vec![false]));
    on_both(witness(&s), &a, &b);
    // Tilted 0.15 rad about y: the same class, the angle never read.
    let b = cylinder(
        p(0.0, 1.3, 0.0),
        v(0.15f64.cos(), 0.0, -(0.15f64).sin()),
        0.5,
    );
    on_both(witness(&classify(&a, &b)), &a, &b);
}

/// **The saddle witness lies on both walls, per sign of `δ₀`.**
/// Cylinder 2 crosses cylinder 1's axis at `y = ±1.3`, running along `+x`
/// or `−x`; `m = d₁ × d₂` turns with the run, so the four poses give `δ₀`
/// of each sign on each side of the axis, taken with either wall the
/// thinner. The thinner is the ruled wall, so the sweep's frame (its
/// foot, normal and signed gap) is read from either axis and either sign
/// of the gap, and a frame read wrong puts its witness off a wall.
#[test]
fn the_saddle_witness_lies_on_both_walls_for_either_sign() {
    for (r1, r2) in [(1.0, 0.5), (0.5, 1.0)] {
        let a = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), r1);
        for oy in [1.3, -1.3] {
            for run in [1.0, -1.0] {
                let (o2, d2) = (p(-3.0 * run, oy, 0.0), v(run, 0.0, 0.0));
                let b = cylinder(o2, d2, r2);
                on_both(witness(&classify(&a, &b)), &a, &b);
            }
        }
    }
}

#[test]
fn cylinder_pairs_every_class() {
    let a = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 1.0);
    let rod = cylinder(p(0.0, 0.3, 0.0), Vec3::unit_x(), 0.2);
    // A thin rod through the fat wall: two loops encircling the rod.
    let s = classify(&a, &rod);
    assert_eq!(
        shape(&s),
        (
            2,
            false,
            vec![false, false],
            vec![true, true],
            vec![false, false]
        )
    );
    assert_eq!(shape(&classify(&rod, &a)).2, vec![true, true]);
    // Parallel walls: two rulings, each unbounded.
    let s = classify(&a, &cylinder(p(1.2, 0.0, 0.0), Vec3::unit_z(), 0.5));
    assert_eq!(shape(&s).4, vec![true, true]);
    // Coaxial walls of different radii: nested, nothing shared.
    let s = classify(&a, &cylinder(p(0.0, 0.0, 3.0), Vec3::unit_z(), 0.5));
    assert_eq!(shape(&s).0, 0);
    // ONE carrier (same axis, same radius): the section is the surface
    // itself, not a curve, so it refuses as a tangency rather than
    // clearing as rulings.
    let s = classify(&a, &cylinder(p(0.0, 0.0, 3.0), v(0.0, 0.0, -1.0), 1.0));
    assert_eq!(tangent(&s), SectionCertRead::PairCoincident.erased());
    // Apart.
    let s = classify(&a, &cylinder(p(0.0, 2.0, 0.0), Vec3::unit_x(), 0.5));
    assert_eq!(shape(&s).0, 0);
    // The tangent pose |δ₀| = r₁ + r₂: a touch at (0, 1, 0).
    let t = touch(&classify(
        &a,
        &cylinder(p(0.0, 1.5, 0.0), Vec3::unit_x(), 0.5),
    ));
    assert_eq!(t.name, geom_brep::CcDecision::CrossingGap.erased());
    assert!(
        (t.at - p(0.0, 1.0, 0.0)).norm() < 1e-12,
        "touch at {:?}",
        t.at
    );
}

/// **Two equal walls whose axes meet** cut each other in the two
/// bisector-plane ellipses, which cross at the nodes `p ± r·n̂`: one
/// component, the four arcs joined at the nodes, essential on both
/// walls, witnessed on an arc, at a right angle and at a slant, the
/// second axis through a point off the first wall's origin. A nest
/// pinch at unequal radii — the thinner wall inside the fatter,
/// touching — still refuses R-tan.
#[test]
fn equal_walls_with_meeting_axes_are_one_component_essential_on_both() {
    let a = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 1.0);
    for (o2, d2) in [
        (p(-2.0, 0.0, 0.4), Vec3::unit_x()),
        (p(0.0, 0.0, 0.4) - v(0.0, 0.8, 0.6) * 3.0, v(0.0, 0.8, 0.6)),
    ] {
        let b = cylinder(o2, d2, 1.0);
        let s = classify(&a, &b);
        assert_eq!(
            shape(&s),
            (1, true, vec![true], vec![true], vec![false]),
            "axis {d2:?}"
        );
        on_both(witness(&s), &a, &b);
    }
    let thin = cylinder(p(0.0, 0.5, 0.0), Vec3::unit_x(), 0.5);
    assert_eq!(
        tangent(&classify(&a, &thin)),
        geom_brep::CcDecision::CrossingNest.erased()
    );
}

/// **The `|d₁ × d₂|` decision**: two walls whose tilt, levered by the
/// pair's extent, sits in the band's sliver — neither parallel nor
/// definitely tilted, at whatever eps the run carries — offset so the
/// long saddle loop exists, refuse R-tan. A decision that let the
/// undecided tilt through would classify a loop the band cannot place.
#[test]
fn near_parallel_walls_refuse_as_a_tangency() {
    let a = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 1.0);
    let b = cylinder(p(1.3, 0.0, 0.0), v(0.0, in_sliver() / LEVER, 1.0), 0.5);
    assert_eq!(
        tangent(&classify(&a, &b)),
        geom_brep::CcDecision::Parallel.erased()
    );
}

/// **A cylinder pair the region cuts is counted, and its cut arcs clear
/// as unbounded.** A wall of radius `0.5` about `z` and one `0.05` rad
/// off it, `0.1` apart: their own ball (about `20` across) straddles a
/// region of radius `1.5` about the origin, and the ruling sweep counts
/// two arcs that end on the region, each unbounded (W1), with no march.
#[test]
fn a_cylinder_pair_the_region_cuts_counts_two_unbounded_arcs() {
    let a = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 0.5);
    let b = cylinder(p(0.1, 0.0, 0.0), v(0.0, 0.05f64.sin(), 0.05f64.cos()), 0.5);
    let s = super::classify(
        &a,
        &b,
        &geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(p(0.0, 0.0, 0.0), 1.5)),
        Some(geom_brep::ExtentBall::fixture(p(0.0, 0.0, 0.0), 1.5)),
        Some(geom_brep::SsiLane::marched()),
        band(),
    );
    let (count, _, _, _, unbounded) = shape(&s);
    assert_eq!(count, 2, "two arcs: {s:?}");
    assert_eq!(unbounded, vec![true, true], "each cut by the region: {s:?}");
}

/// **A tangent ruling is an unbounded component, not a tangency.** Two
/// parallel walls touching along one ruling, outside (`r₁ + r₂ = d`) and
/// inside (`|r₁ − r₂| = d`): the ruling runs out of the region at both
/// ends, so W1 clears it whatever the touch, which the tangent locus
/// reads (C7).
#[test]
fn a_tangent_ruling_reads_as_an_unbounded_component() {
    let a = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 1.0);
    for (what, b) in [
        ("outside", cylinder(p(1.5, 0.0, 0.0), Vec3::unit_z(), 0.5)),
        ("inside", cylinder(p(0.5, 0.0, 0.0), Vec3::unit_z(), 0.5)),
    ] {
        let s = classify(&a, &b);
        assert_eq!(
            shape(&s),
            (1, true, vec![false], vec![false], vec![true]),
            "{what}: {s:?}"
        );
    }
}

/// **A plane cuts a wall in one loop essential on the wall, certified
/// single, or in two rulings the region cuts, each unbounded.**
#[test]
fn a_plane_cuts_a_wall_in_one_essential_loop_or_unbounded_rulings() {
    let a = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 1.0);
    let s = classify(&a, &plane(p(0.0, 0.0, 0.5), v(0.2, 0.1, 1.0)));
    assert_eq!(
        shape(&s),
        (1, true, vec![true], vec![false], vec![false]),
        "the tilted ellipse: {s:?}"
    );
    let s = classify(&a, &plane(p(0.0, 0.0, 0.5), v(1.0, 0.0, 0.0)));
    assert_eq!(
        shape(&s),
        (
            2,
            false,
            vec![false, false],
            vec![false, false],
            vec![true, true]
        ),
        "the rulings: {s:?}"
    );
}

// -------------------------------------------------------------------
// The sphere
// -------------------------------------------------------------------

#[test]
fn sphere_pairs_every_class() {
    let ball = sphere(p(0.0, 0.0, 0.0), 1.0);
    // Plane and sphere: one circle, on both carriers, either order.
    let pl = plane(p(0.0, 0.0, 0.4), v(0.1, 0.2, 1.0));
    on_both(witness(&classify(&ball, &pl)), &ball, &pl);
    on_both(witness(&classify(&pl, &ball)), &ball, &pl);
    let other = sphere(p(0.9, 0.5, 0.2), 0.7);
    on_both(witness(&classify(&ball, &other)), &ball, &other);
    assert_eq!(shape(&classify(&ball, &sphere(p(0.1, 0.0, 0.0), 0.3))).0, 0);
    // Cylinder: one loop off the axis, witnessed by the ruling sweep.
    let wall = cylinder(p(0.8, 0.0, -2.0), Vec3::unit_z(), 0.5);
    on_both(witness(&classify(&ball, &wall)), &ball, &wall);
    on_both(witness(&classify(&wall, &ball)), &ball, &wall);
    // Two loops, each encircling the cylinder: essential on it.
    let s = classify(&ball, &cylinder(p(0.1, 0.0, -2.0), Vec3::unit_z(), 0.3));
    assert_eq!(
        (shape(&s).2, shape(&s).3),
        (vec![false, false], vec![true, true]),
        "essential on the cylinder, and NOT claimed on the sphere"
    );
    // Viviani's pinch: tangent.
    let s = classify(&ball, &cylinder(p(0.5, 0.0, -2.0), Vec3::unit_z(), 0.5));
    assert_eq!(tangent(&s), geom_brep::CsDecision::FarReach.erased());
}

// -------------------------------------------------------------------
// Touches
// -------------------------------------------------------------------

/// The touch `classify` gives `f` against `g`, and `g` against `f`:
/// one and the same point, on both carriers within the band.
fn touch_both_ways(f: &Surface<f64>, g: &Surface<f64>, name: geom_core::Predicate) -> Touch<f64> {
    let t = touch(&classify(f, g));
    let u = touch(&classify(g, f));
    assert_eq!((t.name, u.name), (name, name), "{f:?} against {g:?}");
    assert!(
        (t.at - u.at).norm() < 1e-12,
        "{:?} against {:?}",
        t.at,
        u.at
    );
    for s in [f, g] {
        let r = geom_brep::implicit_residual(s, t.at);
        assert!(
            r.abs() <= band().escalate(),
            "touch {:?} is {r} off {s:?}",
            t.at
        );
    }
    t
}

/// `at` lies at the centre of the sampled loop `section`: the loop's
/// centroid (each loop here is symmetric about its centre, and sampled
/// symmetrically) stands within a hundredth of the loop's reach from
/// `at`, so `at` is inside it.
fn centres(label: &str, t: &Touch<f64>, section: &[Point3<f64>]) {
    assert!(
        section.len() > 8,
        "{label}: the sampled loop is {} points",
        section.len()
    );
    let n = section.len() as f64;
    let centroid = section
        .iter()
        .fold(Vec3::new(0.0, 0.0, 0.0), |acc, q| acc + (*q - t.at))
        / n;
    let reach = section
        .iter()
        .map(|q| (*q - t.at).norm())
        .fold(0.0, f64::max);
    assert!(
        centroid.norm() <= 0.01 * reach,
        "{label}: the loop's centroid is {} from the touch, against a loop reach of {reach}",
        centroid.norm()
    );
}

/// The angles `0, 2π/n, …`.
fn turns(n: usize) -> impl Iterator<Item = f64> {
    (0..n).map(move |i| TAU * i as f64 / n as f64)
}

/// The circle about `c` of radius `rad` in the plane normal to `k`.
fn circle_points(c: Point3<f64>, k: Vec3<f64>, rad: f64) -> Vec<Point3<f64>> {
    let (b1, b2) = k.orthonormal_basis();
    turns(64)
        .map(|a| c + b1 * (rad * a.cos()) + b2 * (rad * a.sin()))
        .collect()
}

/// `n + 1` angles evenly across `[−max, max]`.
fn span(max: f64, n: usize) -> impl Iterator<Item = f64> {
    (0..=n).map(move |i| max * (2.0 * i as f64 / n as f64 - 1.0))
}

/// The section of a ball `(e, 0, 0)`, radius `rho`, with the wall of
/// radius `rc` about z: per ruling `θ`, `t² = ρ² − |c − foot(θ)|²`,
/// over the rulings it reaches.
fn ball_wall_loop(rc: f64, e: f64, rho: f64) -> Vec<Point3<f64>> {
    let reach = (1.0 - (rho * rho - (e - rc).powi(2)) / (2.0 * e * rc)).acos();
    span(reach, 512)
        .flat_map(|th| {
            let t2 = rho * rho - (e * e + rc * rc - 2.0 * e * rc * th.cos());
            let h = t2.max(0.0).sqrt();
            [h, -h]
                .into_iter()
                .filter(move |_| t2 >= 0.0)
                .map(move |h| p(rc * th.cos(), rc * th.sin(), h))
        })
        .collect()
}

/// The section of wall 1 (radius 1 about z) with wall 2 (radius 0.5
/// along `u` through `(0, δ, 0)`), per ruling of wall 2 that reaches
/// wall 1.
fn walls_loop(u: Vec3<f64>, delta: f64) -> Vec<Point3<f64>> {
    let w = u.cross(Vec3::unit_y());
    span((1.0 - 2.0 * (1.5 - delta)).acos(), 512)
        .flat_map(|ph| {
            let q = p(0.0, delta, 0.0) + (w * ph.sin() - Vec3::unit_y() * ph.cos()) * 0.5;
            let reach = 1.0 - q.y * q.y;
            let root = reach.max(0.0).sqrt();
            [root, -root]
                .into_iter()
                .filter(move |_| reach >= 0.0)
                .map(move |x| q + u * ((x - q.x) / u.x))
        })
        .collect()
}

/// **A touch reads the point the clearance argument needs**: on both
/// carriers, and at the centre of the loop the carriers share in a pose
/// the decided margin admits where they cross — here pushed `0.9·zero`
/// deep, with each loop solved in closed form or per ruling. In the
/// exact pose it is the tangent point. The poses include a ball deep in
/// a wall (`ρc/e = 50`) and walls 5.7° apart. Mutants: the far ruling,
/// a point on the partner's axis, the wrong foot all leave the loop or
/// the carriers.
#[test]
fn a_touch_is_the_centre_of_every_loop_its_margin_admits() {
    let push = 0.9 * band().zero();
    let k = v(0.3, -0.4, 0.5).normalize();
    let origin = p(0.0, 0.0, 0.0);
    let ball = sphere(origin, 1.0);
    // Sphere × plane.
    let t = touch_both_ways(
        &ball,
        &plane(origin + k, k),
        geom_brep::SectionPoseRead::PlaneSphereGap.erased(),
    );
    assert!(
        (t.at - (origin + k)).norm() < 1e-12,
        "tangent at {:?}",
        t.at
    );
    let t = touch_both_ways(
        &ball,
        &plane(origin + k * (1.0 - push), k),
        geom_brep::SectionPoseRead::PlaneSphereGap.erased(),
    );
    let rad = (1.0 - (1.0 - push).powi(2)).sqrt();
    centres(
        "sphere × plane",
        &t,
        &circle_points(origin + k * (1.0 - push), k, rad),
    );
    // Sphere × sphere, outside and inside, the ball as F and as the
    // larger or the smaller.
    for (label, r2, d, name) in [
        (
            "outside",
            0.3,
            1.3,
            geom_brep::SectionPoseRead::SpheresExternal.erased(),
        ),
        (
            "inside",
            0.4,
            0.6,
            geom_brep::SectionPoseRead::SpheresInternal.erased(),
        ),
    ] {
        let t = touch_both_ways(&ball, &sphere(origin + k * d, r2), name);
        assert!(
            (t.at - (origin + k)).norm() < 1e-12,
            "{label}: tangent at {:?}",
            t.at
        );
        let d = if name == geom_brep::SectionPoseRead::SpheresExternal.erased() {
            d - push
        } else {
            d + push
        };
        let t = touch_both_ways(&ball, &sphere(origin + k * d, r2), name);
        let x = (d * d + 1.0 - r2 * r2) / (2.0 * d);
        centres(
            label,
            &t,
            &circle_points(origin + k * x, k, (1.0 - x * x).sqrt()),
        );
    }
    // Sphere × cylinder, beside, inside, and deep inside the wall.
    for (label, rc, e, rho) in [
        ("ball beside a wall", 0.5, 1.5, 1.0),
        ("ball in a wall", 1.0, 0.3, 0.7),
        ("ball deep in a wall", 1.0, 0.02, 0.98),
    ] {
        let wall = cylinder(origin, Vec3::unit_z(), rc);
        let t = touch_both_ways(
            &sphere(p(e, 0.0, 0.0), rho),
            &wall,
            geom_brep::CsDecision::NearReach.erased(),
        );
        assert!(
            (t.at - p(rc, 0.0, 0.0)).norm() < 1e-12,
            "{label}: tangent at {:?}",
            t.at
        );
        let t = touch_both_ways(
            &sphere(p(e, 0.0, 0.0), rho + push),
            &wall,
            geom_brep::CsDecision::NearReach.erased(),
        );
        centres(label, &t, &ball_wall_loop(rc, e, rho + push));
    }
    // Skew walls outside one another, square and 5.7° apart.
    for tilt in [0.0, 0.1_f64.acos()] {
        let u = v(tilt.cos(), 0.0, tilt.sin());
        let one = cylinder(origin, Vec3::unit_z(), 1.0);
        let pair = |delta: f64| (one.clone(), cylinder(p(0.0, delta, 0.0), u, 0.5));
        let (a, b) = pair(1.5);
        let t = touch_both_ways(&a, &b, geom_brep::CcDecision::CrossingGap.erased());
        assert!(
            (t.at - p(0.0, 1.0, 0.0)).norm() < 1e-12,
            "walls {tilt}: tangent at {:?}",
            t.at
        );
        let (a, b) = pair(1.5 - push);
        let t = touch_both_ways(&a, &b, geom_brep::CcDecision::CrossingGap.erased());
        centres(
            &format!("walls tilted {tilt}"),
            &t,
            &walls_loop(u, 1.5 - push),
        );
    }
}

/// **Only a decided `Zero` on a touching arm is a touch.** An undecided
/// reach margin, a girdle pinch, an inner skew tangency (where the
/// thinner wall leaves the fatter on both sides of the touch), a
/// coincident wall pair, a ball about a wall's axis and two nested
/// spheres about one centre stay R-tan.
#[test]
fn pinches_and_undecided_tangencies_are_not_touches() {
    let ball = sphere(p(0.0, 0.0, 0.0), 1.0);
    let pl = plane(p(0.0, 0.0, 1.0 - in_sliver()), Vec3::unit_z());
    assert_eq!(
        tangent(&classify(&ball, &pl)),
        geom_brep::SectionPoseRead::PlaneSphereGap.erased()
    );
    let girdle = cylinder(p(0.5, 0.0, -2.0), Vec3::unit_z(), 0.5);
    assert_eq!(
        tangent(&classify(&ball, &girdle)),
        geom_brep::CsDecision::FarReach.erased()
    );
    let fat = cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 1.0);
    let inner = cylinder(p(0.0, 0.8, 0.0), Vec3::unit_x(), 0.2);
    assert_eq!(
        tangent(&classify(&fat, &inner)),
        geom_brep::CcDecision::CrossingNest.erased()
    );
    let same = cylinder(p(0.0, 0.0, 3.0), Vec3::unit_z(), 1.0);
    assert_eq!(
        tangent(&classify(&fat, &same)),
        SectionCertRead::PairCoincident.erased()
    );
    // A ball about a wall's axis touches it all round, and two spheres
    // one inside the other about one centre stand within the band of
    // each other everywhere: neither is the extreme of a level clear of
    // the next.
    let off = 0.3 * band().zero();
    assert_eq!(
        tangent(&classify(&sphere(p(off, 0.0, 0.0), 1.0), &fat)),
        geom_brep::CsDecision::WallReach.erased()
    );
    assert_eq!(
        tangent(&classify(&ball, &sphere(p(off, 0.0, 0.0), 1.0 - off))),
        SectionCertRead::PairCoincident.erased()
    );
}

/// The rows' donut at `(u, v)`.
fn donut_at(u: f64, v: f64) -> Point3<f64> {
    let rho = 2.0 + 0.5 * v.cos();
    p(rho * u.cos(), rho * u.sin(), 0.5 * v.sin())
}

/// The donut's section with `partner` about `at`, on 64 rays out of
/// `at`'s parameters, evenly in angle at unit speed: each ray's first
/// change of the partner's residual from its sign at `at`, by bisection.
fn donut_loop(partner: &Surface<f64>, at: Point3<f64>) -> Vec<Point3<f64>> {
    let (u0, v0) = (at.y.atan2(at.x), at.z.atan2(at.x.hypot(at.y) - 2.0));
    let g = |q| geom_brep::implicit_residual(partner, q).signum();
    let deep = g(donut_at(u0, v0));
    turns(64)
        .map(|phi| {
            let at_t = |t: f64| {
                donut_at(
                    u0 + t * phi.cos() / (2.0 + 0.5 * v0.cos()),
                    v0 + t * phi.sin() / 0.5,
                )
            };
            let (mut lo, mut hi) = (0.0, 1e-10);
            while g(at_t(hi)) == deep {
                (lo, hi) = (hi, 2.0 * hi);
                assert!(hi < 0.5, "no crossing on the ray at {phi} from {at:?}");
            }
            for _ in 0..100 {
                let mid = 0.5 * (lo + hi);
                if g(at_t(mid)) == deep {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            at_t(0.5 * (lo + hi))
        })
        .collect()
}

/// **A torus touch is at the extreme, and at the centre of
/// every loop its margin admits**: a plane on the outer equator on
/// either tube circle and tilted onto the tube's outer half, a ball
/// outside the tube, one about the whole torus and one inside the tube,
/// and a wall parallel to the axis beside the torus and about it. In
/// the exact pose `at` is the tangent point; pushed `0.9·zero` across,
/// it centres the section loop, sampled on the torus. Mutants: the foot
/// on the other side of the tube circle, the farthest point for the
/// nearest, the wall's far ruling.
#[test]
fn a_torus_touch_is_the_centre_of_every_loop_its_margin_admits() {
    let push = 0.9 * band().zero();
    let x = Vec3::unit_x();
    let z = Vec3::unit_z();
    let k = v(0.6f64.cos(), 0.0, 0.6f64.sin());
    let foot = p(2.0, 0.0, 0.0) + k * 0.5;
    let about = p(0.5, 0.0, 0.3);
    let d_far = 2.5f64.hypot(0.3);
    let in_tube = p(2.2, 0.0, 0.1);
    let d_near = 0.2f64.hypot(0.1);
    const PLANE_NEAR: geom_core::Predicate = geom_brep::PlaneTorusRead::NearTube.erased();
    // A sphere's or a wall's touch is decided by its pair's critical gap.
    const SPHERE_NEAR: geom_core::Predicate = geom_brep::TorusPairRead::SphereGap.erased();
    const WALL: geom_core::Predicate = geom_brep::TorusPairRead::CylinderGap.erased();
    // (label, the margin, the exact pose, the pose pushed across, the
    // tangent point)
    type Row = (
        &'static str,
        geom_core::Predicate,
        Surface<f64>,
        Surface<f64>,
        Point3<f64>,
    );
    let rows: [Row; 8] = [
        (
            "plane on the outer equator",
            PLANE_NEAR,
            plane(p(2.5, 0.0, 0.0), x),
            plane(p(2.5 - push, 0.0, 0.0), x),
            p(2.5, 0.0, 0.0),
        ),
        (
            "plane on the far tube's outer equator",
            geom_brep::PlaneTorusRead::FarTube.erased(),
            plane(p(-2.5, 0.0, 0.0), x),
            plane(p(-2.5 + push, 0.0, 0.0), x),
            p(-2.5, 0.0, 0.0),
        ),
        (
            "tilted plane",
            PLANE_NEAR,
            plane(foot, k),
            plane(foot - k * push, k),
            foot,
        ),
        (
            "ball outside the tube",
            SPHERE_NEAR,
            sphere(foot + k * 0.7, 0.7),
            sphere(foot + k * 0.7, 0.7 + push),
            foot,
        ),
        (
            "ball about the torus",
            SPHERE_NEAR,
            sphere(about, d_far + 0.5),
            sphere(about, d_far + 0.5 - push),
            p(-2.0 - 0.5 * 2.5 / d_far, 0.0, -0.5 * 0.3 / d_far),
        ),
        (
            "ball inside the tube",
            SPHERE_NEAR,
            sphere(in_tube, 0.5 - d_near),
            sphere(in_tube, 0.5 - d_near + push),
            p(2.0 + 0.5 * 0.2 / d_near, 0.0, 0.5 * 0.1 / d_near),
        ),
        (
            "wall beside the torus",
            WALL,
            cylinder(p(3.0, 0.0, -1.0), z, 0.5),
            cylinder(p(3.0, 0.0, -1.0), z, 0.5 + push),
            p(2.5, 0.0, 0.0),
        ),
        (
            "wall about the torus",
            WALL,
            cylinder(p(0.3, 0.0, -1.0), z, 2.8),
            cylinder(p(0.3, 0.0, -1.0), z, 2.8 - push),
            p(-2.5, 0.0, 0.0),
        ),
    ];
    for (label, name, exact, pushed, tangent_at) in rows {
        let t = touch_both_ways(&donut(), &exact, name);
        assert!(
            (t.at - tangent_at).norm() < 1e-12,
            "{label}: tangent at {:?}",
            t.at
        );
        let t = touch_both_ways(&donut(), &pushed, name);
        centres(label, &t, &donut_loop(&pushed, t.at));
    }
}

/// **A torus tangency at a point extreme of the partner's level function
/// is a touch, wherever on the tube it stands**: a plane near the top
/// circle tilted by a margin the axis-normal reading decides; a wall in
/// the hole on the inner equator; a ball inside the tube against its
/// inner half. Each `at` stands on both carriers. Mutant: the elliptic
/// margin restored (the inner-half poses red).
#[test]
fn torus_tangencies_at_an_extreme_are_touches_off_the_outer_half_too() {
    let z = Vec3::unit_z();
    let s = in_sliver() / 0.5;
    let n = v(s, 0.0, (1.0 - s * s).sqrt());
    let tilted = plane(p(0.0, 0.0, 0.0) + n * (2.0 * s + 0.5), n);
    let rows = [
        (
            "tilted plane on the top",
            tilted,
            geom_brep::PlaneTorusRead::NearTube.erased(),
            None,
        ),
        (
            "wall in the hole",
            cylinder(p(1.0, 0.0, -1.0), z, 0.5),
            geom_brep::TorusPairRead::CylinderGap.erased(),
            Some(p(1.5, 0.0, 0.0)),
        ),
        (
            "ball in the tube",
            sphere(p(1.7, 0.0, 0.0), 0.2),
            geom_brep::TorusPairRead::SphereGap.erased(),
            Some(p(1.5, 0.0, 0.0)),
        ),
    ];
    for (label, partner, name, at) in rows {
        let t = touch(&classify(&donut(), &partner));
        assert_eq!(t.name, name, "{label}");
        if let Some(at) = at {
            assert!((t.at - at).norm() < 1e-12, "{label}: {t:?}");
        }
        on_both(t.at, &donut(), &partner);
    }
}

/// **A torus tangency at a saddle, along a parallel or a meridian, or
/// against a wall through the tube stays R-tan**: a ball at a saddle of
/// the distance from its centre (the farthest point of the near tube
/// circle, on the inner equator); a ball centred on the axis on the outer
/// equator all round and a coaxial torus on the top circle, along a
/// parallel; a wall beside the torus whose
/// nearest ruling meets the inner equator and one in the hole whose
/// farthest meets the outer, both saddles of the distance from its axis;
/// a ball centred on the core circle, tangent along a whole meridian; a
/// wall whose axis pierces the tube, tangent on the outer equator, where
/// the distance from its axis has two more critical points. Mutants: a
/// saddle read as an extreme; the core offset or the axis-off-tube margin
/// dropped.
#[test]
fn torus_tangencies_at_a_saddle_or_along_a_circle_stay_r_tan() {
    let z = Vec3::unit_z();
    for (label, partner, row) in [
        (
            "ball at a saddle",
            sphere(p(3.5, 0.0, 0.0), 2.0),
            geom_brep::TorusPairRead::SphereGap.erased(),
        ),
        (
            "ball on the core",
            sphere(p(2.0, 0.0, 0.0), 0.5),
            geom_brep::TorusPairRead::SphereGap.erased(),
        ),
        (
            "ball on the axis",
            sphere(p(0.0, 0.0, 0.0), 2.5),
            geom_brep::TorusPairRead::SphereTube.erased(),
        ),
        (
            "coaxial torus on the top circle",
            torus(p(0.0, 0.0, 1.0), 2.0, 0.5),
            geom_brep::TorusPairRead::TubeReach.erased(),
        ),
        (
            "wall beside, nearest on the inner equator",
            cylinder(p(4.0, 0.0, -1.0), z, 2.5),
            geom_brep::TorusPairRead::CylinderGap.erased(),
        ),
        (
            "wall in the hole, farthest on the outer equator",
            cylinder(p(0.5, 0.0, -1.0), z, 2.0),
            geom_brep::TorusPairRead::CylinderGap.erased(),
        ),
        (
            "wall through the tube",
            cylinder(p(2.2, 0.0, -1.0), z, 0.3),
            geom_brep::TorusPairRead::CylinderGap.erased(),
        ),
    ] {
        assert_eq!(tangent(&classify(&donut(), &partner)), row, "{label}");
    }
}

/// **A touch clears out of a face on a pair with no event, or at a
/// vertex of both faces.** `Out` of either face clears on that side; a
/// touch of two cones at their common apex, a vertex each face holds, is
/// that vertex pair's, its event the pair's own, so it clears evented or
/// not, and no other touch at a vertex does; a touch inside both
/// faces, or at a vertex of one alone, or one no face places, refuses
/// R-tan; and any other event on the
/// pair refuses whatever the placement — the clearance argument needs
/// the pair's own silence (mutant: reading the placement on an evented
/// pair).
#[test]
fn a_touch_clears_only_out_of_a_face_on_a_silent_pair() {
    let s: Section<f64> = Section::Touch(Touch {
        name: geom_brep::SectionPoseRead::PlaneSphereGap.erased(),
        at: p(0.0, 0.0, 1.0),
        apex: false,
    });
    let tan = Err(Refusal::Tangent(
        geom_brep::SectionPoseRead::PlaneSphereGap.erased(),
    ));
    let rule = |evented: bool, place: [Option<FaceContainment>; 2]| {
        certify_section_pair(&s, evented, band(), |_| Sheet::Not, |_, _| place)
    };
    assert_eq!(rule(false, [OUT, IN]), Ok(vec![Cleared::TouchOut(Side::F)]));
    assert_eq!(rule(false, [IN, OUT]), Ok(vec![Cleared::TouchOut(Side::G)]));
    assert_eq!(rule(false, [IN, IN]), tan);
    assert_eq!(rule(false, [None, None]), tan);
    let vertex = Some(FaceContainment::OnVertex(
        crate::entity::VertexKey::default(),
    ));
    // A touch at a vertex both faces hold is not cleared as a vertex
    // pair's unless it is two cones' at their common apex, which the
    // touch says by its type, not its name.
    assert_eq!(rule(false, [vertex, vertex]), tan);
    assert_eq!(rule(true, [vertex, vertex]), tan);
    assert_eq!(rule(false, [vertex, IN]), tan);
    assert_eq!(rule(true, [vertex, OUT]), tan);
    for name in [
        SectionCertRead::ConeApexes.erased(),
        FanRead::ShareApex.erased(),
    ] {
        let apex: Section<f64> = Section::Touch(Touch {
            name,
            at: p(0.0, 0.0, 1.0),
            apex: true,
        });
        let rule = |evented: bool, place: [Option<FaceContainment>; 2]| {
            certify_section_pair(&apex, evented, band(), |_| Sheet::Not, |_, _| place)
        };
        for evented in [false, true] {
            assert_eq!(
                rule(evented, [vertex, vertex]),
                Ok(vec![Cleared::TouchAtVertex]),
                "{name}, evented {evented}"
            );
        }
        assert_eq!(rule(true, [vertex, IN]), Err(Refusal::Tangent(name)));
    }
    assert_eq!(rule(true, [OUT, OUT]), tan);
    assert_eq!(rule(true, [OUT, IN]), tan);
}

// -------------------------------------------------------------------
// The per-pair rule
// -------------------------------------------------------------------

fn lone_at(w: Point3<f64>) -> Section<f64> {
    Section::Components {
        parts: vec![Component::closed_form(false, [false, false], Some(w))],
        single: true,
    }
}

pub(super) fn at(
    f: Option<FaceContainment>,
    g: Option<FaceContainment>,
) -> impl FnMut(Point3<f64>, Band) -> [Option<FaceContainment>; 2] {
    move |_, _| [f, g]
}

pub(super) const IN: Option<FaceContainment> = Some(FaceContainment::In);
pub(super) const OUT: Option<FaceContainment> = Some(FaceContainment::Out);

/// **The no-event decision.** A lone component with no event: `Out` of
/// either face clears (W3, whichever face); `In` both is R-loop; a
/// point with no verdict or on a boundary is R-undec.
#[test]
fn the_no_event_decision_reads_one_point() {
    let s = lone_at(p(0.0, 0.0, 0.0));
    let ok = |r| certify_section_pair(&s, false, band(), |_| Sheet::Not, r);
    assert_eq!(ok(at(OUT, IN)), Ok(vec![Cleared::Out(Side::F)]));
    assert_eq!(ok(at(IN, OUT)), Ok(vec![Cleared::Out(Side::G)]));
    assert_eq!(ok(at(IN, IN)), Err(Refusal::Loop));
    assert_eq!(ok(at(IN, None)), Err(Refusal::Undecided));
    assert_eq!(
        ok(at(
            IN,
            Some(FaceContainment::OnVertex(crate::VertexKey::default()))
        )),
        Err(Refusal::Undecided)
    );
}

/// **W4 needs a CERTIFIED single component.** With an event, a lone
/// component clears whatever its point says; a two-component section
/// with an event and no other witness refuses, and so does one whose
/// count is not certified. No tractable arm reaches the two-component
/// case on faces that describe (every multi-component section is
/// essential or unbounded), so this row is on the rule.
#[test]
fn w4_clears_only_a_certified_single_component() {
    let s = lone_at(p(0.0, 0.0, 0.0));
    assert_eq!(
        certify_section_pair(&s, true, band(), |_| Sheet::Not, at(IN, IN)),
        Ok(vec![Cleared::LoneEvented])
    );
    let c = Component::closed_form(false, [false, false], Some(p(0.0, 0.0, 0.0)));
    let two = Section::Components {
        parts: vec![c, c],
        single: false,
    };
    assert_eq!(
        certify_section_pair(&two, true, band(), |_| Sheet::Not, at(IN, IN)),
        Err(Refusal::Undecided)
    );
    let uncounted = Section::Components {
        parts: vec![c],
        single: false,
    };
    assert_eq!(
        certify_section_pair(&uncounted, true, band(), |_| Sheet::Not, at(IN, IN)),
        Err(Refusal::Undecided)
    );
}

/// **W2 asks the face, and only for the side the component is
/// essential on.** A face whose walk is unread refuses under its own
/// name, R-unread, not R-undec (mutant: folding `Unread` into `Not`).
#[test]
fn w2_clears_only_where_the_face_describes() {
    let s = classify(
        &cylinder(p(0.0, 0.0, 0.0), Vec3::unit_z(), 1.0),
        &plane(p(0.0, 0.0, 0.5), v(0.2, 0.0, 1.0)),
    );
    let only = |on: Side, other: Sheet| move |side| if side == on { Sheet::One } else { other };
    assert_eq!(
        certify_section_pair(&s, false, band(), only(Side::F, Sheet::Not), at(None, None)),
        Ok(vec![Cleared::Essential(Side::F)])
    );
    assert_eq!(
        certify_section_pair(&s, false, band(), only(Side::G, Sheet::Not), at(None, None)),
        Err(Refusal::Undecided)
    );
    assert_eq!(
        certify_section_pair(
            &s,
            false,
            band(),
            only(Side::G, Sheet::Unread),
            at(None, None)
        ),
        Err(Refusal::Unread)
    );
    let witnessed = Section::Components {
        parts: vec![Component::closed_form(
            false,
            [true, false],
            Some(p(1.0, 0.0, 0.5)),
        )],
        single: false,
    };
    assert_eq!(
        certify_section_pair(&witnessed, false, band(), |_| Sheet::Unread, at(None, OUT)),
        Ok(vec![Cleared::Out(Side::G)]),
        "an unread face leaves W3 to clear the component"
    );
}

// -------------------------------------------------------------------
// The scan over real faces
// -------------------------------------------------------------------

/// The unit wall's full circle at height `z`, as the intersection of
/// `cyl` and the rim plane there, whose normal is `normal`; and that
/// plane's key, for the cap the circle bounds.
fn full_rim(
    body: &mut Body<f64>,
    cyl: crate::geometry::SurfaceKey,
    z: f64,
    normal: Vec3<f64>,
) -> (EdgeCurveSpec<f64>, crate::geometry::SurfaceKey) {
    let rim_plane = body.add_surface(plane(p(0.0, 0.0, z), normal));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(cyl, rim_plane),
            selector: geom_brep::CurveSelector::Witness(p(-1.0, 0.0, z)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            p(0.0, 0.0, z),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        param_start: 0.0,
        param_end: TAU,
    };
    (spec, rim_plane)
}

/// **A seamless band**: one face on the unit cylinder over
/// `z ∈ [z0, z1]`, bounded by its two full rim circles and carrying no
/// meridian edge. Each rim circle splits off a cap disc, a strut joins
/// the two, and the strut's kill leaves the band's boundary as two
/// loops.
fn seamless_band(z0: f64, z1: f64) -> (Body<f64>, FaceKey) {
    let tol = Tol::witness();
    let frame = CylFrame::canonical(1.0);
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(frame.at(0.0, z0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let cyl = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: frame.surface(geom_core::Tol::witness()),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let (bottom, bottom_plane) = full_rim(&mut body, cyl, z0, v(0.0, 0.0, -1.0));
    let cap_b = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            bottom,
            FaceSurface::Shared {
                key: bottom_plane,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: cap_b.he_plus,
                he2: cap_b.he_plus,
            },
            frame.at(0.0, z1),
            tol,
        )
        .unwrap();
    let (top, top_plane) = full_rim(&mut body, cyl, z1, v(0.0, 0.0, 1.0));
    body.mef(
        MefSite::Chords {
            he1: strut.he_minus,
            he2: strut.he_minus,
        },
        top,
        FaceSurface::Shared {
            key: top_plane,
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )
    .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    (body, seed.face)
}

/// **A table that holds no pair, over a region holding the rows'
/// bodies**: the region a pair with no bounded side (a plane and a
/// cylinder) is read over, as the glue door's table hands it.
fn regioned() -> crate::boolean::section_table::SectionTable<f64> {
    crate::boolean::section_table::SectionTable::reader(
        None,
        Some(geom_brep::ExtentBall::fixture(p(0.0, 0.0, 0.0), LEVER)),
        band(),
    )
    .finish()
}

/// The verdict of every pair of `a`'s `face` against `b`'s faces on the
/// crossings path, with no events.
pub(super) fn scan(
    a: &Body<f64>,
    face: FaceKey,
    b: &Body<f64>,
) -> Vec<Result<Vec<Cleared>, Refusal>> {
    ops::section_pairs(
        &crate::face_boxes::Indexed::fresh(a, band()),
        &crate::face_boxes::Indexed::fresh(b, band()),
        &regioned(),
        crate::boolean::spline_known::SplineSettled::default(),
        band(),
        ops::SectionPath::Crossings,
        ops::Exempt::Nothing,
        |_, _| false,
        false,
    )
    .unwrap()
    .into_iter()
    .filter(|pv| pv.a_face == face)
    .map(|pv| pv.verdict)
    .collect()
}

/// A slab tilted by 0.2 rad about `y`, crossing the unit wall about `z`
/// in ellipses through `z ∈ [−0.3, 0.3]`.
pub(super) fn tilted_slab() -> Body<f64> {
    let b = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-0.1, 0.1), Tol::witness());
    let tilt = geom_core::Affine3::rotation_about_axis(p(0.0, 0.0, 0.0), Vec3::unit_y(), 0.2);
    crate::transform::transform_rigid(&b, &geom_core::test_support::rigid(&tilt, Tol::witness()))
        .unwrap()
}

/// **W2 reads the loop windings per face, never the kind.** A seamless
/// band cut by a tilted slab in ellipses inside both faces refuses:
/// nothing about the kind forbids such a face, and the meridian-edge
/// premise the old wall gate assumed fails on it. A W2 that took
/// "cylinder" for "describes" clears it: red. The banded wall of the
/// same carrier, which carries its meridians, clears by W2.
#[test]
fn w2_refuses_a_seamless_band_and_clears_a_banded_wall() {
    let (band_body, band_face) = seamless_band(-1.0, 1.0);
    let surface = band_body.proven_face(band_face).surface().unwrap().clone();
    let read = crate::pcurves::loop_windings(&band_body, band_face, &surface, band())
        .expect("the seamless band's loops read");
    assert!(
        !read.is_empty() && read.iter().all(|w| !w.zero && !w.singular),
        "the seamless band's loops each close a period off: {read:?}"
    );
    let slab = tilted_slab();
    let verdicts = scan(&band_body, band_face, &slab);
    assert!(
        verdicts.contains(&Err(Refusal::Undecided)),
        "the band's ellipse pairs refuse: {verdicts:?}"
    );
    let mut wall_body = Body::<f64>::new();
    let wall = cyl_wall_sheet(
        &mut wall_body,
        CylFrame::canonical(1.0),
        (0.0, PI),
        (-1.0, 1.0),
        Tol::witness(),
    );
    let verdicts = scan(&wall_body, wall, &slab);
    assert!(!verdicts.is_empty());
    assert!(
        verdicts
            .iter()
            .all(|v| *v == Ok(vec![Cleared::Essential(Side::F)])),
        "{verdicts:?}"
    );
}

/// **A face carrying a lone-vertex loop refuses every pair it enters.**
/// The sweep never examines a lone vertex (it is edge-driven), so the
/// certificate refuses rather than rest an answer on the argument that
/// such a vertex hides no component (module docs). The same wall
/// without the ring clears. The strut that leaves the ring is a secant
/// of the cylinder, so `mev` leaves the wall storing no row; the wall is
/// re-minted once the ring is made, so both scans read a minted wall.
#[test]
fn a_lone_vertex_ring_refuses_the_pair() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let wall = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.0, PI),
        (-1.0, 1.0),
        tol,
    );
    let slab = tilted_slab();
    let before = scan(&body, wall, &slab);
    assert!(!before.is_empty());
    assert!(
        before
            .iter()
            .all(|v| *v == Ok(vec![Cleared::Essential(Side::F)]))
    );
    let crate::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(wall).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("the wall's outer loop is a cycle")
    };
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: first,
                he2: first,
            },
            CylFrame::canonical(1.0).at(0.5, 0.0),
            tol,
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    assert!(
        body.get_face(wall).unwrap().rings.iter().any(|&l| matches!(
            body.get_loop(l).unwrap().boundary,
            crate::LoopBoundary::Empty { .. }
        )),
        "the kill leaves a lone-vertex ring"
    );
    let after = scan(&body, wall, &slab);
    assert_eq!(after.len(), before.len());
    assert!(
        after.iter().all(|v| *v == Err(Refusal::LoneVertex)),
        "{after:?}"
    );
}

// -------------------------------------------------------------------
// The lever's pivot: the same carrier line, whatever its stored origin
// -------------------------------------------------------------------

/// A carrier line through `through` with direction `d`, stored with its
/// origin `far` metres along `d` from there.
fn far_cylinder(through: Point3<f64>, d: Vec3<f64>, radius: f64, far: f64) -> Surface<f64> {
    let d = d.normalize();
    cylinder(through + d * far, d, radius)
}

/// **Case A: a pin's offset is read near the torus, not at its stored
/// origin.** A pin of radius `0.2` whose axis passes `x = 2.7 − 8e-8`
/// at the torus's midplane — so `ρ_min = 2.5 − 8e-8`, just inside the
/// outer equator: one null loop, the scrape — tilted `5e-11` rad
/// (decided `Zero` at the pair's lever down to the default ε) with its
/// origin 3.8 km along the axis, where the axis has drifted `1.9e-7`
/// further out. Read at the origin, the offset puts `ρ_min` beyond the
/// tube and the pair would clear W0 with a true loop in it.
///
/// Where the band takes in both offsets (ε = 1e-6) the pin touches the
/// outer equator, and the touch is the actual pose's deepest point (module
/// docs, "A touch"): the torus point nearest the pin's axis as it stands
/// there, `(R + r cos t, 0, −r sin t)` for the tilt `t`. A reading off the
/// parallel pose's pivot drops the tilt's `r·t` around the tube; one off
/// the pin's nearest ruling stands `8e-8` inside. The pose refuses where
/// the `8e-8` stands in the sliver (R-tan, ε = 1e-8), and below the
/// default ε, where the tilt is no longer `Zero` and the pose is the
/// march's (R-march); at the default ε it is read.
#[test]
fn a_far_origin_does_not_move_a_pins_offset() {
    let eps = Tol::witness().eps();
    let tilt = 5e-11;
    let pin = far_cylinder(p(2.7 - 8e-8, 0.0, 0.0), v(tilt, 0.0, 1.0), 0.2, 3800.0);
    let s = classify(&donut(), &pin);
    match &s {
        Section::Components { parts, .. } => {
            assert!(!parts.is_empty(), "a true scrape loop cleared as apart")
        }
        Section::Touch(t) => {
            let deepest = p(2.0 + 0.5 * tilt.cos(), 0.0, -0.5 * tilt.sin());
            assert!(
                (t.at - deepest).norm() < 1e-12,
                "the touch is not the deepest point {deepest:?}: {t:?}"
            );
        }
        Section::Tangent(_)
        | Section::Unordered(_)
        | Section::Intractable
        | Section::NoLane(_)
        | Section::Unmarched
        | Section::Spent(_) => {
            assert!(
                !test_utils::kernel_limit::at_row(eps, &[geom_core::tolerance::DEFAULT_EPS]),
                "the parallel reading refused at the default ε: {s:?}"
            );
            test_utils::vacuity::stood_down(
                "the pose refuses off the default ε",
                "the pin's offset read at the pivot",
            );
        }
    }
}

/// **Case B: a wall's coaxiality is read near the torus.** A wall of
/// radius `2.5 − 1e-7`, its axis tilted `1.5e-10` rad and meeting the
/// torus axis 1000 m up, where its origin is stored: at the torus the
/// axes stand `1.5e-7` apart, so the wall pokes out past the outer
/// equator on one side and the section is ONE null loop. Read at the
/// origin the pair is coaxial, and two essential parallels would clear
/// it by W2.
#[test]
fn a_far_origin_does_not_make_a_wall_coaxial() {
    let tilt = 1.5e-10;
    let wall = cylinder(p(0.0, 0.0, 1000.0), v(-tilt, 0.0, -1.0), 2.5 - 1e-7);
    let s = classify(&donut(), &wall);
    if let Section::Components { parts, .. } = &s {
        assert!(
            !(parts.len() == 2 && parts.iter().all(|c| c.essential_f && c.essential_g)),
            "one null loop classified as two essential parallels: {s:?}"
        );
    }
}

// -------------------------------------------------------------------
// The scan's per-face plumbing
// -------------------------------------------------------------------

/// The verdict of every pair of `b`'s `face` against `a`'s faces.
pub(super) fn scan_b(
    a: &Body<f64>,
    b: &Body<f64>,
    face: FaceKey,
) -> Vec<Result<Vec<Cleared>, Refusal>> {
    ops::section_pairs(
        &crate::face_boxes::Indexed::fresh(a, band()),
        &crate::face_boxes::Indexed::fresh(b, band()),
        &regioned(),
        crate::boolean::spline_known::SplineSettled::default(),
        band(),
        ops::SectionPath::Crossings,
        ops::Exempt::Nothing,
        |_, _| false,
        false,
    )
    .unwrap()
    .into_iter()
    .filter(|pv| pv.b_face == face)
    .map(|pv| pv.verdict)
    .collect()
}

/// **W2 asks the face the component is essential ON, from its own
/// operand.** The seamless band as operand B against a slab as A: the
/// ellipses are essential on the band (G), which does not describe, so
/// every such pair refuses. A W2 that asked F's (the slab plane's)
/// chart for a G claim clears them: red.
#[test]
fn w2_asks_the_partner_operands_face_for_a_g_claim() {
    let (band_body, band_face) = seamless_band(-1.0, 1.0);
    let verdicts = scan_b(&tilted_slab(), &band_body, band_face);
    assert!(!verdicts.is_empty());
    assert!(verdicts.contains(&Err(Refusal::Undecided)), "{verdicts:?}");
    assert!(
        !verdicts
            .iter()
            .any(|v| matches!(v, Ok(c) if c.contains(&Cleared::Essential(Side::G)))),
        "{verdicts:?}"
    );
}

/// **The chart cache is keyed by operand.** The two arenas mint keys
/// independently: a describing face of A and the seamless band of B can
/// share a key, and the band must not inherit A's answer.
#[test]
fn the_chart_cache_does_not_share_a_key_across_operands() {
    let (band_body, band_face) = seamless_band(-1.0, 1.0);
    let mut wall_body = Body::<f64>::new();
    let _ = cyl_wall_sheet(
        &mut wall_body,
        CylFrame::canonical(1.0),
        (0.0, PI),
        (-1.0, 1.0),
        Tol::witness(),
    );
    // The sheet's seed face is the band's key in its own arena.
    assert!(wall_body.get_face(band_face).is_some(), "the keys coincide");
    let surface = |b: &Body<f64>, f| b.proven_face(f).surface().unwrap().clone();
    let mut cache = ops::ChartCache::default();
    assert!(matches!(
        cache.describes(
            Operand::A,
            &wall_body,
            band_face,
            &surface(&wall_body, band_face),
            band()
        ),
        Ok(Sheet::One)
    ));
    assert!(matches!(
        cache.describes(
            Operand::B,
            &band_body,
            band_face,
            &surface(&band_body, band_face),
            band()
        ),
        Ok(Sheet::Not)
    ));
}

/// The unit sphere cut into two faces along the circle the plane through
/// `c`, normal to the unit `k`, meets it in: the seed face and the face
/// the cut splits off, both on the sphere, and the sphere.
fn sphere_cut(c: Point3<f64>, k: Vec3<f64>) -> (Body<f64>, [FaceKey; 2], Surface<f64>) {
    let tol = Tol::witness();
    let surface = sphere(p(0.0, 0.0, 0.0), 1.0);
    let (u_ref, _) = k.orthonormal_basis();
    let rho = (1.0 - (c - p(0.0, 0.0, 0.0)).norm_squared()).sqrt();
    let start = c + u_ref * rho;
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(start, geom_brep::FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: surface.clone(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let cut_plane = body.add_surface(plane(c, k));
    let rim = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(key, cut_plane),
            selector: geom_brep::CurveSelector::Witness(c - u_ref * rho),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            c,
            k,
            geom_core::Size::fixture(rho),
            u_ref,
        )),
        param_start: 0.0,
        param_end: TAU,
    };
    let other = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            rim,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
    (body, [seed.face, other.face], surface)
}

/// **W2 is not asked of a face on which no arm marks a component
/// essential.** A sphere face (the unit sphere cut along `z = 0.5`),
/// and a face asked in a plane chart, are each a kernel defect to ask,
/// not a face that does or does not lift: S² is simply connected, so a
/// latitude winding round the axis is null there, and the walk's
/// windings would not say which side holds the poles. The mutant that
/// reads a sphere face's walk lifts the small side of a cut away from
/// the poles and the polar cap alike.
#[test]
fn w2_asked_of_a_sphere_or_a_plane_face_is_a_defect() {
    let (body, faces, surface) = sphere_cut(p(0.0, 0.0, 0.5), Vec3::unit_z());
    for face in faces {
        assert!(
            matches!(
                ops::ChartCache::default().describes(Operand::A, &body, face, &surface, band()),
                Err(crate::boolean::BooleanError::ClassificationInvariant { .. })
            ),
            "sphere face {face:?}"
        );
    }
    let flat = plane(p(0.0, 0.0, 0.5), Vec3::unit_z());
    assert!(matches!(
        ops::ChartCache::default().describes(Operand::A, &body, faces[0], &flat, band()),
        Err(crate::boolean::BooleanError::ClassificationInvariant { .. })
    ));
}

/// **W2's loop clauses, row by row**: a loop off the singular set lifts
/// only when it winds nothing, and one loop at most may meet the set:
/// two loops through the apex leave neither out of the homology sum.
/// The mutant that drops the count lifts such a face.
#[test]
fn at_most_one_loop_meets_the_singular_set() {
    use crate::pcurves::ChartWinding;
    let off = |zero| ChartWinding {
        r#loop: crate::LoopKey::default(),
        singular: false,
        zero,
    };
    let on = ChartWinding {
        r#loop: crate::LoopKey::default(),
        singular: true,
        zero: false,
    };
    for (loops, lifts) in [
        (vec![], true),
        (vec![off(true)], true),
        (vec![off(false)], false),
        (vec![on], true),
        (vec![on, off(true), off(true)], true),
        (vec![on, off(false)], false),
        (vec![on, on], false),
    ] {
        assert_eq!(ops::loops_lift(&loops), lifts, "{loops:?}");
    }
}

/// **A witness placed OFF a curved face's carrier is the section's
/// defect, never `Out`.** Every witness is built on both carriers to
/// within the band, so a definite off-carrier answer contradicts its
/// construction; reading it as `Out` would clear a component by W3 on a
/// point that is not on the component at all. A debug build stops at the
/// held point's own check; a release build answers the invariant, which
/// `ops::witness_rows` pins in every build.
#[test]
#[cfg_attr(debug_assertions, should_panic(expected = "(read in band) reads"))]
fn an_off_carrier_witness_is_a_defect() {
    let wall = half_wall();
    let got = ops::place_witness(&wall.0, wall.1, p(0.0, 1.5, 0.0), band());
    assert!(
        matches!(
            got,
            Err(crate::BooleanError::ClassificationInvariant { .. })
        ),
        "release: 0.5 off the unit wall is the section's defect: {got:?}"
    );
}

/// **A witness on a wall's carrier, outside its window, is `Out`.**
#[test]
fn an_on_carrier_witness_outside_the_window_is_out() {
    let wall = half_wall();
    assert_eq!(
        ops::place_witness(&wall.0, wall.1, p(0.0, -1.0, 0.0), band()).expect("no defect"),
        Some(FaceContainment::Out)
    );
}

/// The unit cylinder's half-wall `u ∈ (0, π)`, `z ∈ (−1, 1)`.
fn half_wall() -> (Body<f64>, FaceKey) {
    let mut body = Body::<f64>::new();
    let wall = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.0, PI),
        (-1.0, 1.0),
        Tol::witness(),
    );
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        wall,
        geom_brep::FaceSense::ALONG,
        Tol::witness(),
    );
    (body, wall)
}

/// **A lone-vertex ring on operand B's face refuses too.** The wall is
/// re-minted once the ring is made, as in the A-side row.
#[test]
fn a_lone_vertex_ring_on_the_b_side_refuses_the_pair() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let wall = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.0, PI),
        (-1.0, 1.0),
        tol,
    );
    let crate::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(wall).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("the wall's outer loop is a cycle")
    };
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: first,
                he2: first,
            },
            CylFrame::canonical(1.0).at(0.5, 0.0),
            tol,
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let verdicts = scan_b(&tilted_slab(), &body, wall);
    assert!(!verdicts.is_empty());
    assert!(
        verdicts.iter().all(|v| *v == Err(Refusal::LoneVertex)),
        "{verdicts:?}"
    );
}

/// **A glued pair speaks for itself only.** A face of A glued to B's
/// face `Y` meets B's other faces unglued, and B's `Y` meets A's other
/// faces unglued.
#[test]
fn a_glued_pair_exempts_itself_only() {
    let a = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    let b = brick::<f64>((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), Tol::witness());
    let fa: Vec<FaceKey> = a.faces().map(|(k, _)| k).collect();
    let fb: Vec<FaceKey> = b.faces().map(|(k, _)| k).collect();
    let glued = [(fa[0], fb[0])];
    let exempt = ops::Exempt::Glued(&glued);
    assert!(exempt.answers(fa[0], fb[0]));
    assert!(!exempt.answers(fa[0], fb[1]));
    assert!(!exempt.answers(fa[1], fb[0]));
}

// -------------------------------------------------------------------
// W2 on apex-closed cone faces: the apex closure
// -------------------------------------------------------------------

/// The unit cone about `z`, apex at the origin, half-angle π/4: the
/// rim at `z = 1` has radius 1.
pub(super) fn unit_cone() -> Surface<f64> {
    Surface::Cone {
        frame: geom::Frame::new(p(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        slope: geom::ConeSlope::fixture_half_angle(PI / 4.0),
    }
}

/// The rim point at azimuth `t`.
fn rim_at(t: f64) -> Point3<f64> {
    p(t.cos(), t.sin(), 1.0)
}

/// **A bow-tie**: one face of the unit cone whose outline runs through
/// the apex twice, bounding the sectors `[π/2, 3π/4]` and `[0, π/4]`,
/// beside the two single-sector faces cut from it. Returns the body,
/// the bow-tie and one sector.
fn cone_bow_tie() -> (Body<f64>, FaceKey, FaceKey) {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(p(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let cone = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: unit_cone(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let arc = |body: &mut Body<f64>, t0: f64, t1: f64| {
        let rim_plane = body.add_surface(plane(p(0.0, 0.0, 1.0), Vec3::unit_z()));
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(cone, rim_plane),
                selector: geom_brep::CurveSelector::Witness(rim_at(0.5 * (t0 + t1))),
            },
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                p(0.0, 0.0, 1.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            param_start: t0,
            param_end: t1,
        }
    };
    let e1 = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            rim_at(0.0),
            tol,
        )
        .unwrap();
    let spec = arc(&mut body, 0.0, PI / 4.0);
    let e2 = body
        .mev(
            MevSite::Fan {
                he1: e1.he_minus,
                he2: e1.he_minus,
            },
            rim_at(PI / 4.0),
            spec,
            tol,
        )
        .unwrap();
    let e3 = body
        .mev_line(
            MevSite::Fan {
                he1: e1.he_plus,
                he2: e1.he_plus,
            },
            rim_at(PI / 2.0),
            tol,
        )
        .unwrap();
    let spec = arc(&mut body, PI / 2.0, 0.75 * PI);
    let e4 = body
        .mev(
            MevSite::Fan {
                he1: e3.he_minus,
                he2: e3.he_minus,
            },
            rim_at(0.75 * PI),
            spec,
            tol,
        )
        .unwrap();
    let sector = body
        .mef(
            MefSite::Chords {
                he1: e2.he_minus,
                he2: e3.he_plus,
            },
            EdgeCurveSpec::line_between(rim_at(PI / 4.0), p(0.0, 0.0, 0.0)),
            FaceSurface::Shared {
                key: cone,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap()
        .face;
    body.mef(
        MefSite::Chords {
            he1: e4.he_minus,
            he2: e1.he_plus,
        },
        EdgeCurveSpec::line_between(rim_at(0.75 * PI), p(0.0, 0.0, 0.0)),
        FaceSurface::Shared {
            key: cone,
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )
    .unwrap();
    (body, seed.face, sector)
}

/// **A face through the apex twice lifts to one sheet.** The face is two
/// sectors meeting at the apex, each a disc off it, so no closed curve
/// in its interior winds. A single sector cut
/// from the same sheet lifts too. The mutant that reads a loop through
/// the apex as winding refuses both.
#[test]
fn a_bow_tie_through_the_apex_twice_lifts_to_one_sheet() {
    let (body, bow_tie, sector) = cone_bow_tie();
    let cone = unit_cone();
    let crate::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(bow_tie).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("the bow-tie's outline is a cycle");
    };
    let apex_visits = body
        .loop_cycle(first)
        .unwrap()
        .into_iter()
        .filter(|&he| {
            let v = body.get_half_edge(he).unwrap().start;
            crate::readback::vertex_point(&body, v)
                .unwrap()
                .equals_exactly(p(0.0, 0.0, 0.0))
        })
        .count();
    assert_eq!(
        apex_visits, 2,
        "the fixture's outline visits the apex twice"
    );
    let mut charts = ops::ChartCache::default();
    assert!(
        matches!(
            charts.describes(Operand::A, &body, bow_tie, &cone, band()),
            Ok(Sheet::One)
        ),
        "the bow-tie lifts to one sheet"
    );
    assert!(
        matches!(
            charts.describes(Operand::A, &body, sector, &cone, band()),
            Ok(Sheet::One)
        ),
        "a single sector lifts to one sheet"
    );
}

/// One step of a [`cone_sheet`] chain.
#[derive(Clone, Copy)]
pub(super) enum Step {
    /// A straight edge to the point.
    Line(Point3<f64>),
    /// A rim arc at height `h` (radius `|h|`), azimuth `t0` to `t1`,
    /// either way round.
    Arc(f64, f64, f64),
}

/// The point at height `h` and azimuth `t` on [`unit_cone`] (either
/// nappe: `h < 0` is the mirror one).
pub(super) fn cone_at(h: f64, t: f64) -> Point3<f64> {
    p(h.abs() * t.cos(), h.abs() * t.sin(), h)
}

/// **One face of `surface`, bounded by a chain of `n` edges grown by
/// `mev` from `start` and closed back to it by `mef`.** `step(body,
/// key, i)` is the `i`-th edge: its end point, and its spec (`None` for
/// a straight edge). `close(body, key, end)` is the closing edge, which
/// runs from `start` to the chain's last vertex `end`, as `mef` states
/// it. The face returned is the region the chain bounds, its sense
/// `true` with the loop that agrees with it
/// ([`crate::test_support_fixtures::set_sheet_sense`]).
fn chain_sheet(
    surface: Surface<f64>,
    start: Point3<f64>,
    n: usize,
    mut step: impl FnMut(
        &mut Body<f64>,
        crate::geometry::SurfaceKey,
        usize,
    ) -> (Point3<f64>, Option<EdgeCurveSpec<f64>>),
    close: impl FnOnce(&mut Body<f64>, crate::geometry::SurfaceKey, Point3<f64>) -> EdgeCurveSpec<f64>,
) -> (Body<f64>, FaceKey) {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(start, geom_brep::FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let mut edges: Vec<crate::construction::MevCreated> = Vec::new();
    for i in 0..n {
        let site = match edges.last() {
            None => MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Some(e) => MevSite::Fan {
                he1: e.he_minus,
                he2: e.he_minus,
            },
        };
        let (to, spec) = step(&mut body, key, i);
        edges.push(match spec {
            None => body.mev_line(site, to, tol).unwrap(),
            Some(spec) => body.mev(site, to, spec, tol).unwrap(),
        });
    }
    let (first, last) = (edges[0], edges[edges.len() - 1]);
    let end = crate::readback::vertex_point(&body, last.vertex).unwrap();
    let spec = close(&mut body, key, end);
    let face = body
        .mef(
            MefSite::Chords {
                he1: first.he_plus,
                he2: last.he_minus,
            },
            spec,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap()
        .face;
    crate::test_support_fixtures::set_sheet_sense(
        &mut body,
        face,
        geom_brep::FaceSense::ALONG,
        tol,
    );
    (body, face)
}

/// **One face of the unit cone, bounded by a chain of [`Step`]s from
/// `start` closed back to it by a straight edge** ([`chain_sheet`]).
pub(super) fn cone_sheet(start: Point3<f64>, steps: &[Step]) -> (Body<f64>, FaceKey) {
    chain_sheet(
        unit_cone(),
        start,
        steps.len(),
        |body, cone, i| match steps[i] {
            Step::Line(to) => (to, None),
            Step::Arc(h, t0, t1) => {
                let rim_plane = body.add_surface(plane(p(0.0, 0.0, h), Vec3::unit_z()));
                let spec = EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(cone, rim_plane),
                        selector: geom_brep::CurveSelector::Witness(cone_at(h, 0.5 * (t0 + t1))),
                    },
                    // A descending arc runs forward on the reversed
                    // axis, its seam moved to `t0`.
                    carrier: geom_brep::StatedCurve::new(Curve3::circle(
                        p(0.0, 0.0, h),
                        if t1 > t0 {
                            Vec3::unit_z()
                        } else {
                            -Vec3::unit_z()
                        },
                        geom_core::Size::fixture(h.abs()),
                        if t1 > t0 {
                            Vec3::unit_x()
                        } else {
                            v(t0.cos(), t0.sin(), 0.0)
                        },
                    )),
                    param_start: if t1 > t0 { t0 } else { 0.0 },
                    param_end: if t1 > t0 { t1 } else { t0 - t1 },
                };
                (cone_at(h, t1), Some(spec))
            }
        },
        |_, _, end| EdgeCurveSpec::line_between(start, end),
    )
}

pub(super) fn contain_at(
    body: &Body<f64>,
    face: FaceKey,
    q: Point3<f64>,
) -> Option<FaceContainment> {
    crate::curved_face_containment(body, face, q, band()).unwrap()
}

/// **An L-shaped cone face reads its notch out, never trims by its
/// hull.** The face covers `z < 1` over `[0, w]` and `z < 2` over
/// `[w, 2w]`; the notch `1 < z < 2` over `[0, w]` has the same hull, so
/// a window read off the hull answers `In` there. The region, read from
/// the boundary edges, puts the notch outside and the L's two arms
/// inside. Narrow (`w = π/8`) and wide (`w = 3π/4`), and one clear of
/// the apex (the notch cut from a frustum band), with the band itself.
#[test]
fn an_l_shaped_cone_face_reads_its_notch_out() {
    let o = p(0.0, 0.0, 0.0);
    for w in [PI / 8.0, 0.75 * PI] {
        let (body, face) = cone_sheet(
            o,
            &[
                Step::Line(cone_at(1.0, 0.0)),
                Step::Arc(1.0, 0.0, w),
                Step::Line(cone_at(2.0, w)),
                Step::Arc(2.0, w, 2.0 * w),
            ],
        );
        for (at, want, what) in [
            (cone_at(1.5, 0.5 * w), FaceContainment::Out, "the notch"),
            (cone_at(0.5, 0.5 * w), FaceContainment::In, "the low arm"),
            (cone_at(1.5, 1.5 * w), FaceContainment::In, "the high arm"),
        ] {
            assert_eq!(contain_at(&body, face, at), Some(want), "w {w}: {what}");
        }
    }
    let (body, face) = cone_sheet(
        cone_at(0.5, 0.0),
        &[
            Step::Arc(0.5, 0.0, PI / 2.0),
            Step::Line(cone_at(2.0, PI / 2.0)),
            Step::Arc(2.0, PI / 2.0, PI / 4.0),
            Step::Line(cone_at(1.0, PI / 4.0)),
            Step::Arc(1.0, PI / 4.0, 0.0),
        ],
    );
    for (at, want, what) in [
        (
            cone_at(1.5, 0.1),
            FaceContainment::Out,
            "the frustum L's notch",
        ),
        (cone_at(0.75, 0.1), FaceContainment::In, "its low arm"),
        (cone_at(1.5, 1.2), FaceContainment::In, "its high arm"),
    ] {
        assert_eq!(contain_at(&body, face, at), Some(want), "{what}");
    }
    let (body, face) = cone_sheet(
        cone_at(0.5, 0.0),
        &[
            Step::Arc(0.5, 0.0, PI / 2.0),
            Step::Line(cone_at(2.0, PI / 2.0)),
            Step::Arc(2.0, PI / 2.0, 0.0),
        ],
    );
    assert_eq!(
        contain_at(&body, face, cone_at(1.5, 0.1)),
        Some(FaceContainment::In),
        "the band holds the point"
    );
    assert_eq!(
        contain_at(&body, face, cone_at(1.5, PI / 2.0 + 0.1)),
        Some(FaceContainment::Out),
        "the band ends at its generator"
    );
}

/// The face door's answer at `q`, an escalation included: the
/// small-notch rows require a definite answer, not an in-band one.
fn door(
    body: &Body<f64>,
    face: FaceKey,
    q: Point3<f64>,
) -> Result<Option<FaceContainment>, crate::ContainError> {
    crate::curved_face_containment(body, face, q, band())
}

/// The notch sizes the small-notch rows cut, in metres: three decades
/// up from `10·K·ε`, a notch the band reads definitely, plus the sizes
/// the review measured wherever they clear that floor. The run's ε
/// picks the row.
fn notch_sizes() -> Vec<f64> {
    let tol = Tol::witness();
    let floor = 10.0 * tol.k() * tol.eps();
    let mut sizes: Vec<f64> = [1.0, 10.0, 100.0].iter().map(|k| k * floor).collect();
    for s in [1e-6, 1e-5, 1e-4] {
        if s >= floor && sizes.iter().all(|&t| (t / s).log10().abs() > 0.1) {
            sizes.push(s);
        }
    }
    sizes
}

/// The point at chart `(u, t)` on the ring torus `(R, r)` about `z`:
/// major angle `u` from `x`, minor angle `t` from the outer equator
/// towards `+z`.
fn torus_at((major, minor): (f64, f64), (u, t): (f64, f64)) -> Point3<f64> {
    let rho = major + minor * t.cos();
    p(rho * u.cos(), rho * u.sin(), minor * t.sin())
}

/// The iso arc of the ring torus `(R, r)` from chart point `a` to chart
/// point `b`, which share a coordinate: a parallel (a horizontal
/// section) when they share `t`, a meridian (an axial section) when they
/// share `u`. Either runs forward from `a` on the carrier whose `u_ref`
/// points at `a`.
fn torus_iso(
    body: &mut Body<f64>,
    torus: crate::geometry::SurfaceKey,
    (major, minor): (f64, f64),
    a: (f64, f64),
    b: (f64, f64),
) -> EdgeCurveSpec<f64> {
    let mid = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
    let (center, axis, radius, u_ref, sweep, cut) = if a.1 == b.1 {
        let h = minor * a.1.sin();
        let axis = if b.0 > a.0 {
            Vec3::unit_z()
        } else {
            -Vec3::unit_z()
        };
        (
            p(0.0, 0.0, h),
            axis,
            major + minor * a.1.cos(),
            v(a.0.cos(), a.0.sin(), 0.0),
            (b.0 - a.0).abs(),
            plane(p(0.0, 0.0, h), Vec3::unit_z()),
        )
    } else {
        assert_eq!(a.0, b.0, "an iso arc shares a coordinate");
        let r_hat = v(a.0.cos(), a.0.sin(), 0.0);
        let n = r_hat.cross(Vec3::unit_z());
        (
            p(0.0, 0.0, 0.0) + r_hat * major,
            if b.1 > a.1 { n } else { -n },
            minor,
            r_hat * a.1.cos() + Vec3::unit_z() * a.1.sin(),
            (b.1 - a.1).abs(),
            plane(p(0.0, 0.0, 0.0), n),
        )
    };
    let cut = body.add_surface(cut);
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(torus, cut),
            selector: geom_brep::CurveSelector::Witness(torus_at((major, minor), mid)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::Circle(geom::Circle::new(
            geom::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(radius),
        ))),
        param_start: 0.0,
        param_end: sweep,
    }
}

/// **One face of the ring torus `(R, r)` bounded by iso arcs through
/// the chart corners**, in order ([`chain_sheet`]): the torus face a
/// boolean mints where parallels and meridians cut the tube.
pub(crate) fn torus_sheet(ring: (f64, f64), corners: &[(f64, f64)]) -> (Body<f64>, FaceKey) {
    chain_sheet(
        torus(p(0.0, 0.0, 0.0), ring.0, ring.1),
        torus_at(ring, corners[0]),
        corners.len() - 1,
        |body, key, i| {
            let spec = torus_iso(body, key, ring, corners[i], corners[i + 1]);
            (torus_at(ring, corners[i + 1]), Some(spec))
        },
        |body, key, _| torus_iso(body, key, ring, corners[0], corners[corners.len() - 1]),
    )
}

/// **An L-shaped torus face reads its notch, never its hull.** The face
/// covers `t ∈ [−a, 0]` over `u ∈ [0, a]` and `t ∈ [−a, a]` over
/// `u ∈ [a, 2a]`; the notch `t ∈ (0, a)` over `u ∈ (0, a)` has the same
/// hull, so a window read off the hull answers `In` there. The region
/// reading answers `Out` in the notch and `In` in the arm; the U,
/// notched from the middle of its top side, likewise; the rectangle
/// holds the point and trims past its window.
#[test]
fn an_l_shaped_torus_face_reads_its_notch_not_its_hull() {
    let ring = (2.0, 0.5);
    let a = PI / 4.0;
    let l = [
        (0.0, -a),
        (2.0 * a, -a),
        (2.0 * a, a),
        (a, a),
        (a, 0.0),
        (0.0, 0.0),
    ];
    let notch = torus_at(ring, (0.5 * a, 0.5 * a));
    let (body, face) = torus_sheet(ring, &l);
    assert_eq!(
        contain_at(&body, face, notch),
        Some(FaceContainment::Out),
        "the L's notch"
    );
    assert_eq!(
        contain_at(&body, face, torus_at(ring, (1.5 * a, 0.5 * a))),
        Some(FaceContainment::In),
        "the L's arm"
    );
    let u = [
        (0.0, -a),
        (3.0 * a, -a),
        (3.0 * a, a),
        (2.0 * a, a),
        (2.0 * a, 0.0),
        (a, 0.0),
        (a, a),
        (0.0, a),
    ];
    let (body, face) = torus_sheet(ring, &u);
    assert_eq!(
        contain_at(&body, face, torus_at(ring, (1.5 * a, 0.5 * a))),
        Some(FaceContainment::Out),
        "the U's notch"
    );
    assert_eq!(
        contain_at(&body, face, torus_at(ring, (0.5 * a, 0.5 * a))),
        Some(FaceContainment::In),
        "the U's arm"
    );
    let (body, face) = torus_sheet(ring, &[(0.0, -a), (2.0 * a, -a), (2.0 * a, a), (0.0, a)]);
    assert_eq!(
        contain_at(&body, face, notch),
        Some(FaceContainment::In),
        "the rectangle holds the point"
    );
    assert_eq!(
        contain_at(&body, face, torus_at(ring, (2.5 * a, 0.5 * a))),
        Some(FaceContainment::Out),
        "the rectangle trims past its window"
    );
}

/// The ring tori the small-notch rows cut: `(R, r)`, a fat and a thin
/// tube, a near-horn one and a wide one.
const RINGS: [(f64, f64); 4] = [(2.0, 0.5), (10.0, 0.1), (1.0, 0.9), (100.0, 1.0)];

/// The chart rectangle `[0, π/2] × [−π/4, π/4]` less a `du × dv` notch
/// cut from its top-right corner (`corner`, an L) or from the middle of
/// its top side (a U), and the notch's centre.
fn notched_chart(du: f64, dv: f64, corner: bool) -> (Vec<(f64, f64)>, (f64, f64)) {
    let (w, a) = (PI / 2.0, PI / 4.0);
    if corner {
        (
            vec![
                (0.0, -a),
                (w, -a),
                (w, a - dv),
                (w - du, a - dv),
                (w - du, a),
                (0.0, a),
            ],
            (w - 0.5 * du, a - 0.5 * dv),
        )
    } else {
        let m = 0.5 * w;
        (
            vec![
                (0.0, -a),
                (w, -a),
                (w, a),
                (m + 0.5 * du, a),
                (m + 0.5 * du, a - dv),
                (m - 0.5 * du, a - dv),
                (m - 0.5 * du, a),
                (0.0, a),
            ],
            (m, a - 0.5 * dv),
        )
    }
}

/// **A small notch reads `Out` at every size the band reads, on every
/// ring.** Each notch is `s` metres on a side (`s/ρ` of major angle at
/// its own parallel's radius `ρ`, `s/r` of minor angle), cut as an L
/// and as a U from `[0, π/2] × [−π/4, π/4]`, and each is asked at its
/// centre, which is `s/2` from the face: the answer is `Out`, never `In`
/// (the hull's answer) and never an escalation (a margin that shrinks
/// faster than the notch), on every ring. Two thin notches ride along,
/// `s` by `π/8` each way.
#[test]
fn a_small_notch_in_a_torus_face_reads_out_at_every_size() {
    test_utils::kernel_limit::pinned_row(
        geom_core::Tol::witness().eps(),
        &[],
        "a_small_notch_in_a_torus_face_reads_out_at_every_size",
        || {
            let eps = Tol::witness().eps();
            let mut bad = Vec::new();
            let a = PI / 4.0;
            for ring in RINGS {
                let rho = ring.0 + ring.1 * a.cos();
                for s in notch_sizes() {
                    let (du, dv) = (s / rho, s / ring.1);
                    for (what, du, dv, corner) in [
                        ("L", du, dv, true),
                        ("U", du, dv, false),
                        ("thin deep L", du, PI / 8.0, true),
                        ("thin wide L", PI / 8.0, dv, true),
                    ] {
                        let (corners, centre) = notched_chart(du, dv, corner);
                        let (body, face) = torus_sheet(ring, &corners);
                        let got = door(&body, face, torus_at(ring, centre));
                        if !matches!(got, Ok(Some(FaceContainment::Out))) {
                            bad.push(format!("ring {ring:?}, {what} notch {s:e} m: {got:?}"));
                        }
                    }
                }
            }
            assert!(
                bad.is_empty(),
                "ε {eps:e}: {} cells answer other than Out:\n{}",
                bad.len(),
                bad.join("\n")
            );
        },
    );
}

/// **The rectangle still trims on every ring**: `In` at its centre, and
/// `Out` a tenth of a radian past its major window, at every ε.
#[test]
fn a_torus_rectangle_trims_on_every_ring() {
    test_utils::kernel_limit::pinned_row(
        geom_core::Tol::witness().eps(),
        &[],
        "a_torus_rectangle_trims_on_every_ring",
        || {
            let a = PI / 4.0;
            for ring in RINGS {
                let (body, face) =
                    torus_sheet(ring, &[(0.0, -a), (2.0 * a, -a), (2.0 * a, a), (0.0, a)]);
                assert_eq!(
                    door(&body, face, torus_at(ring, (a, 0.0))).unwrap(),
                    Some(FaceContainment::In),
                    "ring {ring:?}: the centre"
                );
                assert_eq!(
                    door(&body, face, torus_at(ring, (2.0 * a + 0.1, 0.0))).unwrap(),
                    Some(FaceContainment::Out),
                    "ring {ring:?}: past the window"
                );
            }
        },
    );
}

/// **A gap anywhere in a torus face's boundary refuses.** The rectangle
/// `[−π/2, 0] × [−π/4, π/4]` reads its region; with any one of its four
/// edges made null scaffolding between its two distinct end points, the
/// region refuses (`None`, the door's `PartialTorusFace`) rather than
/// read the other three as the boundary.
#[test]
fn a_gap_in_the_torus_boundary_refuses() {
    use crate::null::{CurveGeom, NullEdge};
    let ring = (2.0, 0.5);
    let (w, a) = (PI / 2.0, PI / 4.0);
    let (body, face) = torus_sheet(ring, &[(-w, -a), (0.0, -a), (0.0, a), (-w, a)]);
    let region =
        |body: &Body<f64>| crate::torus_region::torus_face_region(body, face).map(|r| r.is_some());
    assert!(
        matches!(region(&body), Ok(true)),
        "the whole rectangle reads"
    );
    let crate::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(face).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("a cycle")
    };
    let cycle = body.loop_cycle(first).unwrap();
    assert_eq!(cycle.len(), 4, "four edges");
    let mut bad = Vec::new();
    for (i, &he) in cycle.iter().enumerate() {
        let mut gapped = body.clone();
        let key = gapped.get_half_edge(he).unwrap().edge;
        let curve = gapped.get_edge(key).unwrap().curve;
        let ends = gapped.edge_vertices(key).unwrap();
        gapped.curves[curve] = CurveGeom::NoCarrier(crate::null::NoCarrier::Null(NullEdge {
            below_end: ends.0,
            above_end: ends.1,
        }));
        let got = region(&gapped);
        if !matches!(got, Ok(false)) {
            bad.push(format!("edge {i} of the boundary skipped: {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The frusta the small-notch cone rows cut: `(h0, h1)` on the unit
/// cone.
const FRUSTA: [(f64, f64); 2] = [(1.0, 2.0), (10.0, 20.0)];

/// **A small notch in a cone face reads out at every size the band
/// reads.** Each notch is `s` metres on a side (`s/√2` of height on the
/// unit cone, whose slant is `h·√2`; `s/h1` of azimuth at the top
/// rim), cut from the frustum `[h0, h1] × [0, π/4]` as an L at its
/// top-right corner and as a U from the middle of its top rim, and from
/// the apex sector `[0, h1] × [0, π/4]` as an L, which the apex closure
/// walks. Each is asked at the notch's centre, `5·K·ε` or more from its
/// edges: definitely `Out`, never `In`, never an escalation.
#[test]
fn a_small_notch_in_a_cone_face_reads_out_at_every_size() {
    let eps = Tol::witness().eps();
    let mut bad = Vec::new();
    let w = PI / 4.0;
    for (h0, h1) in FRUSTA {
        for s in notch_sizes() {
            let (dh, dt) = (s / 2f64.sqrt(), s / h1);
            let centre = cone_at(h1 - 0.5 * dh, w - 0.5 * dt);
            let l = cone_sheet(
                cone_at(h0, 0.0),
                &[
                    Step::Arc(h0, 0.0, w),
                    Step::Line(cone_at(h1 - dh, w)),
                    Step::Arc(h1 - dh, w, w - dt),
                    Step::Line(cone_at(h1, w - dt)),
                    Step::Arc(h1, w - dt, 0.0),
                ],
            );
            let m = 0.5 * w;
            let u = cone_sheet(
                cone_at(h0, 0.0),
                &[
                    Step::Arc(h0, 0.0, w),
                    Step::Line(cone_at(h1, w)),
                    Step::Arc(h1, w, m + 0.5 * dt),
                    Step::Line(cone_at(h1 - dh, m + 0.5 * dt)),
                    Step::Arc(h1 - dh, m + 0.5 * dt, m - 0.5 * dt),
                    Step::Line(cone_at(h1, m - 0.5 * dt)),
                    Step::Arc(h1, m - 0.5 * dt, 0.0),
                ],
            );
            // Counter-clockwise about the chart normal: the flux lane reads
            // no side off a loop through the apex at every size, so the
            // chain's own order is the face's side.
            let apex = cone_sheet(
                p(0.0, 0.0, 0.0),
                &[
                    Step::Line(cone_at(h1 - dh, w)),
                    Step::Arc(h1 - dh, w, w - dt),
                    Step::Line(cone_at(h1, w - dt)),
                    Step::Arc(h1, w - dt, 0.0),
                ],
            );
            for (what, (body, face), q) in [
                ("L", l, centre),
                ("U", u, cone_at(h1 - 0.5 * dh, m)),
                ("apex L", apex, centre),
            ] {
                let got = door(&body, face, q);
                if !matches!(got, Ok(Some(FaceContainment::Out))) {
                    bad.push(format!("frustum {h0}..{h1}, {what} notch {s:e} m: {got:?}"));
                }
            }
        }
        let (body, face) = cone_sheet(
            cone_at(h0, 0.0),
            &[
                Step::Arc(h0, 0.0, w),
                Step::Line(cone_at(h1, w)),
                Step::Arc(h1, w, 0.0),
            ],
        );
        let mid = 0.5 * (h0 + h1);
        assert_eq!(
            door(&body, face, cone_at(mid, 0.5 * w)).unwrap(),
            Some(FaceContainment::In),
            "frustum {h0}..{h1}: the rectangle holds its centre"
        );
        assert_eq!(
            door(&body, face, cone_at(mid, w + 0.1)).unwrap(),
            Some(FaceContainment::Out),
            "frustum {h0}..{h1}: the rectangle trims past its window"
        );
    }
    assert!(
        bad.is_empty(),
        "ε {eps:e}: {} cells answer other than Out:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// **The smallest notch the builders mint never reads `In`.**
/// A notch `1.5·K·ε` on a side, on the cone at its top rim and on the
/// torus at its outer equator, where each region reads the notch on its
/// edges' own carriers. The face door at either notch's centre,
/// `0.75·K·ε` from the face, escalates on that graze, in the boundary
/// pass; the direction is pinned beside it: two notch-widths past the
/// notch, off the face, reads `Out`, and two into the face past the
/// notch's inner corner reads `In`. A probe may escalate where the
/// band does not resolve a far ring's own rows (the ring `(100, 1)` at
/// `ε = 10⁻¹²`), but each side reads definitely somewhere, and never
/// the other way.
#[test]
fn the_smallest_notch_never_reads_in() {
    test_utils::kernel_limit::pinned_row(
        geom_core::Tol::witness().eps(),
        &[],
        "the_smallest_notch_never_reads_in",
        || {
            let tol = Tol::witness();
            let s = 1.5 * tol.k() * tol.eps();
            let mut bad = Vec::new();
            let (mut outs, mut ins) = (0, 0);
            let mut door_reads = |what: String,
                                  [notch, out, inside]: [Result<Option<FaceContainment>, crate::ContainError>;
                                      3]| {
                if !matches!(notch, Err(crate::ContainError::Escalated { .. })) {
                    bad.push(format!("{what}: the notch reads {notch:?}"));
                }
                match out {
                    Ok(Some(FaceContainment::Out)) => outs += 1,
                    Err(crate::ContainError::Escalated { .. }) => {}
                    other => bad.push(format!("{what}: past the notch reads {other:?}")),
                }
                match inside {
                    Ok(Some(FaceContainment::In)) => ins += 1,
                    Err(crate::ContainError::Escalated { .. }) => {}
                    other => bad.push(format!("{what}: inside the notch's corner reads {other:?}")),
                }
            };
            for ring in RINGS {
                let (du, dv) = (s / (ring.0 + ring.1), s / ring.1);
                let (w, a) = (PI / 2.0, PI / 4.0);
                let corners = [
                    (0.0, -a),
                    (w, -a),
                    (w, -dv),
                    (w - du, -dv),
                    (w - du, 0.0),
                    (0.0, 0.0),
                ];
                let (body, face) = torus_sheet(ring, &corners);
                door_reads(
                    format!("ring {ring:?}"),
                    [
                        (w - 0.5 * du, -0.5 * dv),
                        (w - 0.5 * du, 2.0 * dv),
                        (w - 3.0 * du, -3.0 * dv),
                    ]
                    .map(|at| door(&body, face, torus_at(ring, at))),
                );
            }
            let w = PI / 4.0;
            for (h0, h1) in FRUSTA {
                let (dh, dt) = (s / 2f64.sqrt(), s / h1);
                let (body, face) = cone_sheet(
                    cone_at(h0, 0.0),
                    &[
                        Step::Arc(h0, 0.0, w),
                        Step::Line(cone_at(h1 - dh, w)),
                        Step::Arc(h1 - dh, w, w - dt),
                        Step::Line(cone_at(h1, w - dt)),
                        Step::Arc(h1, w - dt, 0.0),
                    ],
                );
                door_reads(
                    format!("frustum {h0}..{h1}"),
                    [
                        (h1 - 0.5 * dh, w - 0.5 * dt),
                        (h1 + 2.0 * dh, w - 0.5 * dt),
                        (h1 - 3.0 * dh, w - 3.0 * dt),
                    ]
                    .map(|(h, u)| door(&body, face, cone_at(h, u))),
                );
            }
            assert!(
                outs > 0 && ins > 0,
                "no definite side: {outs} Out, {ins} In"
            );
            assert!(
                bad.is_empty(),
                "notch {s:e} m at ε {:e}:\n{}",
                tol.eps(),
                bad.join("\n")
            );
        },
    );
}

/// **A ringed apex-closed face still lifts to one sheet.** W2 reads the
/// quarter sector's lone-vertex ring as a point off the apex, about
/// which no circle winds. The pair refuses on the ring
/// before W2 is asked (`Refusal::LoneVertex`).
#[test]
fn a_ringed_apex_face_lifts_to_one_sheet() {
    let (mut body, face) = cone_sheet(
        p(0.0, 0.0, 0.0),
        &[Step::Line(cone_at(1.0, 0.0)), Step::Arc(1.0, 0.0, PI / 2.0)],
    );
    let cone = unit_cone();
    let crate::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(face).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("a cycle")
    };
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: first,
                he2: first,
            },
            cone_at(0.5, PI / 4.0),
            Tol::witness(),
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    assert!(
        !body.get_face(face).unwrap().rings.is_empty(),
        "the kill leaves a ring"
    );
    assert!(matches!(
        ops::ChartCache::default().describes(Operand::A, &body, face, &cone, band()),
        Ok(Sheet::One)
    ));
}

/// **An apex face reaching both nappes does not lift to one sheet.** Its
/// outline leaves the apex on the upper nappe, crosses to the mirror
/// nappe along one straight line through the apex (no vertex there), and
/// returns: one apex visit, vertices on both nappes. W2 does not clear
/// it: the line crosses the apex inside an edge,
/// so its loop's winding is not a winding about the apex.
#[test]
fn an_apex_face_on_both_nappes_does_not_lift() {
    let (body, face) = cone_sheet(
        p(0.0, 0.0, 0.0),
        &[
            Step::Line(cone_at(1.0, 0.0)),
            Step::Arc(1.0, 0.0, PI / 4.0),
            Step::Line(cone_at(-1.0, 1.25 * PI)),
            Step::Arc(-1.0, 1.25 * PI, 1.5 * PI),
        ],
    );
    let cone = unit_cone();
    assert!(matches!(
        ops::ChartCache::default().describes(Operand::A, &body, face, &cone, band()),
        Ok(Sheet::Not)
    ));
}

/// **A face wound past a full turn lifts to one sheet.** Its rim runs
/// `[0, 5π/2]` in two arcs, a sector that overlaps itself. Its interior
/// less its edges is two sectors, so no closed curve in it winds. It is
/// no face a region reading serves, so no containment is pinned here.
#[test]
fn an_apex_face_wound_past_a_turn_lifts_to_one_sheet() {
    let (body, face) = cone_sheet(
        p(0.0, 0.0, 0.0),
        &[
            Step::Line(cone_at(1.0, 0.0)),
            Step::Arc(1.0, 0.0, 1.5 * PI),
            Step::Arc(1.0, 1.5 * PI, 2.5 * PI),
        ],
    );
    let cone = unit_cone();
    assert!(matches!(
        ops::ChartCache::default().describes(Operand::A, &body, face, &cone, band()),
        Ok(Sheet::One)
    ));
}

// -------------------------------------------------------------------
// Torus touches against a sampling oracle
// -------------------------------------------------------------------

/// A ring torus about any axis, with the frame its sampling reads.
#[derive(Clone, Copy)]
struct Tor {
    c: Point3<f64>,
    e1: Vec3<f64>,
    e2: Vec3<f64>,
    a: Vec3<f64>,
    big_r: f64,
    r: f64,
}

impl Tor {
    fn new(c: Point3<f64>, a: Vec3<f64>, big_r: f64, r: f64) -> Self {
        let a = a.normalize();
        let (e1, e2) = a.orthonormal_basis();
        Self {
            c,
            e1,
            e2,
            a,
            big_r,
            r,
        }
    }

    fn at(&self, u: f64, v: f64) -> Point3<f64> {
        let rho = self.big_r + self.r * v.cos();
        self.c + (self.e1 * u.cos() + self.e2 * u.sin()) * rho + self.a * (self.r * v.sin())
    }

    fn normal(&self, u: f64, v: f64) -> Vec3<f64> {
        (self.e1 * u.cos() + self.e2 * u.sin()) * v.cos() + self.a * v.sin()
    }

    fn uv(&self, x: Point3<f64>) -> (f64, f64) {
        let w = x - self.c;
        let (px, py, z) = (w.dot(self.e1), w.dot(self.e2), w.dot(self.a));
        (py.atan2(px), z.atan2(px.hypot(py) - self.big_r))
    }

    /// The distance from `x` to the torus.
    fn off(&self, x: Point3<f64>) -> f64 {
        let (u, v) = self.uv(x);
        (self.at(u, v) - x).norm()
    }

    fn surface(&self) -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(self.c, self.a, self.e1),
            ring: geom::RingTorus::fixture(self.big_r, self.r, geom_core::Tol::witness()),
        }
    }
}

/// A partner of the torus arms, with its signed level `g`: the plane's
/// height, or the distance from the sphere's centre or the wall's axis
/// less the radius.
#[derive(Clone, Copy, Debug)]
enum Partner {
    Plane(Point3<f64>, Vec3<f64>),
    Sphere(Point3<f64>, f64),
    Wall(Point3<f64>, Vec3<f64>, f64),
}

impl Partner {
    fn g(&self, x: Point3<f64>) -> f64 {
        match *self {
            Self::Plane(o, n) => n.dot(x - o),
            Self::Sphere(c, rho) => (x - c).norm() - rho,
            Self::Wall(o, d, rc) => {
                let w = x - o;
                (w - d * w.dot(d)).norm() - rc
            }
        }
    }

    fn surface(&self) -> Surface<f64> {
        match *self {
            Self::Plane(o, n) => plane(o, n),
            Self::Sphere(c, rho) => sphere(c, rho),
            Self::Wall(o, d, rc) => cylinder(o, d, rc),
        }
    }
}

/// A pattern-search descent of `f` from `(u, v)` at step `h`.
fn descend(f: &impl Fn(f64, f64) -> f64, mut u: f64, mut v: f64, mut h: f64) -> (f64, f64, f64) {
    let mut best = f(u, v);
    while h > 1e-15 {
        let step = [
            (h, 0.0),
            (-h, 0.0),
            (0.0, h),
            (0.0, -h),
            (h, h),
            (-h, -h),
            (h, -h),
            (-h, h),
        ]
        .into_iter()
        .map(|(du, dv)| (u + du, v + dv))
        .find(|&(x, y)| f(x, y) < best);
        match step {
            Some((x, y)) => {
                (u, v, best) = (x, y, f(x, y));
            }
            None => h *= 0.5,
        }
    }
    (u, v, best)
}

/// **The oracle on one touch**, from the torus and the partner alone:
/// `at` stands on both carriers within `k`, and on one side of the
/// partner `g` has no other local minimum at or
/// below `k` over the torus (refined from an `n × n/2` grid) that a
/// barrier above `k` parts from `at`, and none deeper near `at` — the
/// partner touches there and nowhere else. A minimum the straight path
/// in `(u, v)` joins to `at` below `k` and `g`'s own rounding is the
/// touch's region, not a second one: near the top parallel the touch's
/// region is long and flat below the rounding at ×1e3, where descent
/// stalls short of `at`.
fn touch_holds(
    t: &Tor,
    partner: &Partner,
    at: Point3<f64>,
    k: f64,
    n: usize,
) -> Result<(), String> {
    let scale = t.big_r + t.r;
    let slack = k + 1e-12 * scale;
    let (off_t, off_p) = (t.off(at), partner.g(at).abs());
    if off_t > slack || off_p > slack {
        return Err(format!(
            "at off a carrier: torus {off_t:e}, partner {off_p:e}"
        ));
    }
    let (ua, va) = t.uv(at);
    let noise = 64.0 * f64::EPSILON * ((t.c - Point3::origin()).norm() + scale);
    let (nu, nv) = (n, n / 2);
    let (du, dv) = (TAU / nu as f64, TAU / nv as f64);
    let mut why = Vec::new();
    for side in [1.0, -1.0] {
        let f = |u: f64, v: f64| side * partner.g(t.at(u, v));
        let (_, _, here) = descend(&f, ua, va, 1e-3);
        if here < -k {
            why.push(format!("side {side}: {here:e} below the touch"));
            continue;
        }
        let grid: Vec<f64> = (0..nu * nv)
            .map(|i| f((i % nu) as f64 * du, (i / nu) as f64 * dv))
            .collect();
        let at_grid = |i: usize, j: usize| grid[(j % nv) * nu + i % nu];
        let other = (0..nv)
            .flat_map(|j| (0..nu).map(move |i| (i, j)))
            .filter(|&(i, j)| {
                let y = at_grid(i, j);
                [
                    (nu - 1, 0),
                    (1, 0),
                    (0, nv - 1),
                    (0, 1),
                    (1, 1),
                    (nu - 1, nv - 1),
                    (1, nv - 1),
                    (nu - 1, 1),
                ]
                .into_iter()
                .all(|(a, b)| at_grid(i + a, j + b) >= y)
            })
            .map(|(i, j)| descend(&f, i as f64 * du, j as f64 * dv, du))
            .find(|&(u, v, m)| {
                let du = (u - ua + PI).rem_euclid(TAU) - PI;
                let dv = (v - va + PI).rem_euclid(TAU) - PI;
                let parted = (1..200).any(|i| {
                    let w = f64::from(i) / 200.0;
                    f(ua + du * w, va + dv * w) > k + noise
                });
                m <= k && parted && (t.at(u, v) - at).norm() > 1e-4 * scale
            });
        match other {
            Some((u, v, m)) => why.push(format!(
                "side {side}: another minimum {m:e} at {:?}",
                t.at(u, v)
            )),
            None => return Ok(()),
        }
    }
    Err(why.join("; "))
}

/// **A plane touch near the top parallel stands on both carriers**
/// (`Touch::at`'s contract): a plane tangent to the donut at
/// `v = π/2 − t`, `t` from 1e-4 down to 1e-8 rad, about a generic axis,
/// at ×1 and ×1e3. Its `at` is read in the meridian half-plane through
/// the plane's normal, whose direction is that normal's small part
/// square to the axis. Mutant: that part taken as `n − a·(a·n)`, whose
/// component along the axis is `n`'s rounding over `s` and stands `at`
/// 8.9ε off each carrier at ×1e3 and 1e-5 rad, 1.2e4ε at 1e-8 rad.
#[test]
fn a_plane_touch_near_the_top_parallel_stands_on_both_carriers() {
    let band = band();
    let k = band.zero();
    for scale in [1.0, 1e3] {
        let mut touches = 0;
        for (u, axis) in [
            (0.9, v(0.0, 0.0, 1.0)),
            (0.9, v(1.0, 2.0, 3.0)),
            (2.3, v(-0.3, 0.2, 1.0)),
        ] {
            let tor = Tor::new(p(0.0, 0.0, 0.0), axis, 2.0 * scale, 0.5 * scale);
            for t in [1e-4, 1e-5, 1e-6, 1e-7, 1e-8] {
                let x = tor.at(u, PI / 2.0 - t);
                let pl = Partner::Plane(x, tor.normal(u, PI / 2.0 - t));
                let reach =
                    geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(tor.c, 5.0 * scale));
                let label = format!("×{scale:e}, axis {axis:?}, u {u}, t {t:e}");
                match super::classify(
                    &tor.surface(),
                    &pl.surface(),
                    &reach,
                    None,
                    Some(geom_brep::SsiLane::marched()),
                    band,
                ) {
                    Section::Touch(touch) => {
                        touches += 1;
                        let (off_t, off_p) = (tor.off(touch.at), pl.g(touch.at).abs());
                        assert!(
                            off_t <= k && off_p <= k,
                            "{label}: at {:?} stands {off_t:e} off the torus, {off_p:e} off \
                             the plane (ε = {k:e})",
                            touch.at
                        );
                    }
                    Section::Tangent(_) => {}
                    other => panic!("{label}: neither a touch nor a pinch: {other:?}"),
                }
            }
        }
        assert!(touches > 0, "×{scale:e}: no touch decided");
    }
}

/// **A ball touching a wall from inside, nearly coaxial, stands its
/// touch on both carriers** (`Touch::at`'s contract): the ball of
/// radius `ρc − e` about a centre `e` off the wall's axis, `e` from
/// twice the band's escalation threshold (a centre the pose decides off
/// the axis, `geom_brep::CsDecision::Coaxial`) to 1e3ε, about 16 axes spread over the sphere, the wall's origin at
/// the ball or 1e3 along the axis, at ×1e-3, ×1 and ×1e3, both operand
/// orders. `at` is read on the ruling through the centre's part square
/// to the axis, of norm `e`: it stands within ε of each carrier, plus 8
/// ulps of the coordinates the distances are read in. Mutant: that part
/// taken as `cs − (o + d·(w·d))`, whose component along the axis is
/// `w`'s rounding over `e`: at ε = 1e-9 it stands `at` 1.2ε off the
/// wall at ×1e3, and at 1e-12 4.5e3ε off it at ×1e-3.
#[test]
fn a_ball_touching_a_wall_near_its_axis_stands_on_both_carriers() {
    let band = band();
    let eps = band.zero();
    for scale in [1e-3, 1.0, 1e3] {
        let rc = scale;
        let base = Point3::origin() + v(0.3, -0.2, 0.1) * scale;
        let reach = geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(base, 2.0 * scale));
        let (mut touches, mut poses) = (0, 0);
        for i in 0..16 {
            let z = 1.0 - (f64::from(i) + 0.5) / 8.0;
            let phi = 2.4 * f64::from(i);
            let s = (1.0 - z * z).sqrt();
            let d = v(s * phi.cos(), s * phi.sin(), z);
            let (b1, b2) = d.orthonormal_basis();
            let q = b1 * phi.cos() + b2 * phi.sin();
            for far in [0.0, 1e3] {
                let o = base - d * far;
                let wall = Partner::Wall(o, d, rc);
                let ulps = 8.0 * f64::EPSILON * (far + 2.0 * scale);
                // The ball's radius `ρc − e` must stay definitely positive:
                // a radius the band cannot tell from zero is a degenerate
                // operand, which the pose refuses rather than touches.
                for e in [2.0 * band.escalate(), 100.0 * eps, 1e3 * eps]
                    .into_iter()
                    .filter(|&e| rc - e > 2.0 * band.escalate())
                {
                    poses += 1;
                    let ball = Partner::Sphere(base + q * e, rc - e);
                    let label = format!("×{scale:e}, axis {i}, origin {far:e} along, e {e:e}");
                    for section in [
                        super::classify(
                            &ball.surface(),
                            &wall.surface(),
                            &reach,
                            None,
                            Some(geom_brep::SsiLane::marched()),
                            band,
                        ),
                        super::classify(
                            &wall.surface(),
                            &ball.surface(),
                            &reach,
                            None,
                            Some(geom_brep::SsiLane::marched()),
                            band,
                        ),
                    ] {
                        let Section::Touch(touch) = section else {
                            panic!("{label}: not a touch: {section:?}");
                        };
                        touches += 1;
                        let (off_b, off_w) = (ball.g(touch.at).abs(), wall.g(touch.at).abs());
                        assert!(
                            off_b <= eps + ulps && off_w <= eps + ulps,
                            "{label}: at {:?} stands {:.3}ε off the ball, {:.3}ε off the wall \
                             (8 ulps {:.3}ε)",
                            touch.at,
                            off_b / eps,
                            off_w / eps,
                            ulps / eps
                        );
                    }
                }
            }
        }
        assert!(touches >= 128, "×{scale:e}: {touches} touches");
        assert_eq!(touches, poses * 2, "×{scale:e}: every pose a touch");
    }
}

/// **Every torus touch holds against a sampling oracle** (a bounded cut
/// of the review's 900-torus fuzz): random ring tori, any axis, `r/R`
/// from 0.02 to 0.98, at ×1e-3, ×1 and ×1e3, against a plane, three
/// spheres (outside, inside the tube, about the torus) and three walls
/// parallel to the axis (beside, about, in the hole), each tangent at a
/// random point biased to the equators and the top and bottom parallels
/// and pushed by up to ±100ε; a push that would take a radius to zero
/// or below, off the carriers' convention, is not drawn. Every `Touch`
/// either operand order answers passes [`touch_holds`]: an extreme of
/// the partner's level function, on the tube's inner half as well as its
/// outer. Mutants, each red here: the plane's or the sphere's saddle read
/// as an extreme (the sign of `σ·d`, or of the nearest point, flipped),
/// and [`super::perp_to`] as `v − a·(a·v)`.
#[test]
fn every_torus_touch_holds_against_a_sampling_oracle() {
    use core::f64::consts::FRAC_PI_2;
    use geom_brep::curve_face::conic_oracle::unit;
    use test_utils::fuzz;
    let band = band();
    let eps = band.zero();
    let k = band.escalate();
    let mut rng = fuzz::start("section_cert::every_torus_touch_holds_against_a_sampling_oracle");
    let (mut touches, mut bad) = (0, Vec::new());
    for scale in [1e-3, 1.0, 1e3] {
        for case in 0..fuzz::scaled(60) {
            let big_r = rng.range(0.5, 3.0) * scale;
            let ratio = match rng.below(3) {
                0 => rng.range(0.02, 0.1),
                1 => rng.range(0.85, 0.98),
                _ => rng.range(0.1, 0.85),
            };
            let c = p(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            let t = Tor::new(
                Point3::origin() + (c - Point3::origin()) * scale,
                unit(|lo, hi| rng.range(lo, hi)),
                big_r,
                ratio * big_r,
            );
            let u = rng.range(-3.2, 3.2);
            let jitter = [0.0, eps, 10.0 * eps, 1e-6, 1e-4, 1e-2][rng.below(6)];
            let jitter = if rng.below(2) == 0 { jitter } else { -jitter };
            let vv = match rng.below(6) {
                0 => jitter,
                1 => FRAC_PI_2 + jitter,
                2 => -FRAC_PI_2 + jitter,
                3 => PI + jitter,
                _ => rng.range(-3.2, 3.2),
            };
            let delta = [0.0, 1.0, -1.0, 10.0, -10.0, 100.0, -100.0, 0.5, -0.5][rng.below(9)] * eps;
            let (x, nrm) = (t.at(u, vv), t.normal(u, vv));
            let mut partners = vec![Partner::Plane(x + nrm * delta, nrm)];
            for (side, rho) in [
                (1.0, rng.range(0.05, 3.0) * scale),
                (-1.0, rng.range(0.05, 0.99) * t.r),
                (-1.0, rng.range(1.0, 4.0) * (t.big_r + t.r)),
            ] {
                if rho + delta > 0.0 {
                    partners.push(Partner::Sphere(x + nrm * (side * rho), rho + delta));
                }
            }
            for v_eq in [0.0, PI] {
                let (x, nrm) = (t.at(u, v_eq), t.normal(u, v_eq));
                for (side, rc) in [
                    (1.0, rng.range(0.05, 2.0) * scale),
                    (-1.0, rng.range(1.0, 3.0) * (t.big_r + t.r)),
                    (-1.0, rng.range(0.05, 0.99) * (t.big_r - t.r)),
                ] {
                    let o = x + nrm * (side * rc) + t.a * (rng.range(-1.0, 1.0) * scale);
                    if rc + delta > 0.0 {
                        partners.push(Partner::Wall(o, t.a, rc + delta));
                    }
                }
            }
            let reach =
                geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(t.c, 2.0 * (t.big_r + t.r)));
            for partner in partners {
                for section in [
                    super::classify(
                        &t.surface(),
                        &partner.surface(),
                        &reach,
                        None,
                        Some(geom_brep::SsiLane::marched()),
                        band,
                    ),
                    super::classify(
                        &partner.surface(),
                        &t.surface(),
                        &reach,
                        None,
                        Some(geom_brep::SsiLane::marched()),
                        band,
                    ),
                ] {
                    if let Section::Touch(touch) = section {
                        touches += 1;
                        if let Err(why) = touch_holds(&t, &partner, touch.at, k, 120) {
                            bad.push(format!(
                                "×{scale:e} case {case} v {vv} δ {delta:e} {}: {why} :: {partner:?}",
                                touch.name
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(touches > 0, "no touch drawn: {}", fuzz::replay());
    assert!(
        bad.is_empty(),
        "{} of {touches} touches fail:\n{}\n{}",
        bad.len(),
        bad.join("\n"),
        fuzz::replay()
    );
}

/// **Two cones through one apex whose axes the pose leaves in band, and
/// the pairings then read coaxial or undecided at the reach, are R-tan by
/// the axes' name** (`section_cert::cone_cone`, `SectionCertRead::ConePairAxes`):
/// the unit cone against its copy turned `0.3ε` and `1.2ε` about `x`
/// through the apex. The axes' pose (`axis_pose`, levered across the
/// ball) leaves the tilt undecided, and the pairings' own pose at the
/// apex's reach reads it coaxial (`0.3ε`) or in band (`1.2ε`): no pairing
/// divides by the axes' sine, and the section is the axes' tangency.
#[test]
fn cones_through_one_apex_too_near_coaxial_to_pair_are_r_tan_by_their_axes() {
    let e = band().zero();
    for t in [0.3 * e, 1.2 * e] {
        let turned = Surface::Cone {
            frame: geom::Frame::new(
                p(0.0, 0.0, 0.0),
                Vec3::new(0.0, -t.sin(), t.cos()),
                Vec3::unit_x(),
            ),
            slope: geom::ConeSlope::fixture_half_angle(PI / 4.0),
        };
        let got = classify(&unit_cone(), &turned);
        assert!(
            matches!(got, Section::Tangent(read) if read == SectionCertRead::ConePairAxes.erased()),
            "tilt {t:e}: {got:?}"
        );
    }
}

/// **Two walls decided one surface stand, and two that lie in band of one
/// surface are left unread.** A cap of a ball beside itself, and beside itself
/// moved by less than the band: the certificate refuses both pairs, and the
/// first alone on a definite answer. Red with every refusal read unread, and
/// with every tangency taken for the answer.
#[test]
fn a_pair_on_one_surface_stands_and_one_in_band_of_it_is_unread() {
    use geom_core::k_stats::{Bracket, CandidateRead};
    let (body, face) = crate::test_support_fixtures::sphere_cap(0.3, Tol::witness());
    let at = body.faces().position(|(f, _)| f == face).unwrap();
    let place = u32::try_from(at).unwrap();
    for (off, want) in [
        (0.0, CandidateRead::Stands),
        (in_sliver(), CandidateRead::Unread),
    ] {
        let by = geom_core::Affine3::translation(v(off, 0.0, 0.0));
        let by = geom_core::test_support::rigid(&by, Tol::witness());
        let moved = crate::transform::transform_rigid(&body, &by).unwrap();
        let bracket = Bracket::open();
        let verdicts = scan(&body, face, &moved);
        let log = bracket.finish();
        assert!(verdicts.iter().any(Result::is_err), "{off:e}: it refuses");
        let reads: Vec<_> = (log.marks.iter())
            .filter(|m| m.site.name == "bool_walk_pairs")
            .filter_map(|m| m.candidate())
            .filter(|&(_, pair)| pair == [place, place])
            .map(|(read, _)| read)
            .collect();
        assert_eq!(reads, [want], "{off:e}");
    }
}

/// **A pair that the certificate refuses rests on the separating test in front
/// of it, which stands first** (`ops::walk_pairs`): a unit wall, and a brick
/// beside it whose near side is in the band's gap off the wall's nearest
/// ruling, its underside `v` past the pads above the wall's top. Over a box
/// where `v` turns sign the walk leaves the test's own reading open ahead of the
/// certificate's: the members above the wall are clear by it, and a smaller box
/// says which they are. Red where a refusal counts as the pair's answer, and
/// where the test is left behind it.
#[test]
fn a_refused_certificate_leaves_the_test_open_ahead_of_it() {
    use geom_core::k_stats::Bracket;
    use geom_core::{Interval, ParamSymbol, RigidMotion, Sym, SymBudget, sym::with_session};
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls section_pairs, which
    // carries the bound; reads no bracket of its own
    fn left<T: Decide + geom_core::Bounds + crate::props::AtRestPolicy>(v: T) -> Vec<String> {
        let tol = Tol::witness();
        let near = 1.0 + 0.5 * (band().zero() + band().escalate());
        let mut wall = Body::<T>::new();
        cyl_wall_sheet(
            &mut wall,
            CylFrame::canonical(1.0),
            (-1.0, 1.0),
            (0.0, 1.0),
            tol,
        );
        let brick = brick::<T>((near, near + 1.0), (-2.0, 2.0), (1.0, 2.0), tol);
        let up = v + T::from_f64(2.0 * crate::boxes::sweep_pad(band()));
        let up = RigidMotion::translation(Vec3::new(T::zero(), T::zero(), up)).unwrap();
        let brick = crate::transform::transform_rigid(&brick, &up).unwrap();
        let ball = geom_brep::ExtentBall::fixture(Point3::origin(), T::from_f64(LEVER));
        let table = crate::boolean::section_table::SectionTable::reader(None, Some(ball), band());
        let bracket = Bracket::open();
        let _ = ops::section_pairs(
            &crate::face_boxes::Indexed::fresh(&wall, band()),
            &crate::face_boxes::Indexed::fresh(&brick, band()),
            &table.finish(),
            crate::boolean::spline_known::SplineSettled::default(),
            band(),
            ops::SectionPath::Crossings,
            ops::Exempt::Nothing,
            |_, _| false,
            false,
        );
        let left = bracket.finish().escalations;
        left.iter().map(|e| e.predicate().to_string()).collect()
    }
    let apart = "topo::SeparatingRead::Apart";
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let (lo, hi) = (-1e-3, 1e-3);
    let over = || {
        let v = ParamSymbol::new(test_utils::symbol_id("up"));
        left(Sym::param_over(v, Interval::from_bounds(lo, hi), lo, hi))
    };
    let (open, _) = with_session(budget, over);
    assert_eq!(open.first().map(String::as_str), Some(apart), "{open:?}");
    assert!(
        open.iter().any(|name| name != apart),
        "the certificate refuses: {open:?}"
    );
    assert_eq!(left(hi), Vec::<String>::new(), "a member above the wall");
    let beside = left(lo);
    assert!(!beside.is_empty(), "a member beside it is refused");
    assert!(!beside.iter().any(|name| name == apart), "{beside:?}");
}

/// **A pair that the certificate refuses with nothing read still rests on the
/// separating test in front of it**: a unit wall and a broad slab, whose
/// underside is `v` past the pads above the wall's top and holds a lone vertex.
/// The certificate reads no such face at any `v`. The members with the slab
/// above the wall are clear by the test, so over a box where `v` turns sign the
/// test is left open, though the refusal leaves nothing. Red where a refusal
/// counts as the pair's answer.
#[test]
fn a_refusal_that_reads_nothing_leaves_the_test_open() {
    use geom_core::k_stats::Bracket;
    use geom_core::{Interval, ParamSymbol, RigidMotion, Sym, SymBudget, sym::with_session};
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls section_pairs, which
    // carries the bound; reads no bracket of its own
    fn walked<T: Decide + geom_core::Bounds + crate::props::AtRestPolicy>(
        v: T,
    ) -> (Vec<Refusal>, Vec<String>) {
        let tol = Tol::witness();
        let mut wall = Body::<T>::new();
        let round = CylFrame::canonical(1.0);
        cyl_wall_sheet(&mut wall, round, (-1.0, 1.0), (0.0, 1.0), tol);
        let mut slab = brick::<T>((-3.0, 3.0), (-3.0, 3.0), (1.0, 2.0), tol);
        let faces: Vec<FaceKey> = slab.faces().map(|(key, _)| key).collect();
        for face in faces {
            let he = slab.proven_face(face).half_edges()[0];
            let corners = slab.face(face).unwrap().boundary().map(|m| m.vertex());
            let corners: Vec<_> = corners
                .map(|v| slab.resolve_vertex_point(v, crate::live::Proven))
                .collect();
            // The corners are a rectangle's in turn, so its middle is midway
            // between two of them across it.
            let middle = corners[0] + (corners[2] - corners[0]) * T::from_f64(0.5);
            let site = MevSite::Fan { he1: he, he2: he };
            let strut = slab.mev_line(site, middle, tol).unwrap();
            slab.kemr(strut.he_plus, strut.he_minus).unwrap();
        }
        let up = v + T::from_f64(2.0 * crate::boxes::sweep_pad(band()));
        let up = RigidMotion::translation(Vec3::new(T::zero(), T::zero(), up)).unwrap();
        let slab = crate::transform::transform_rigid(&slab, &up).unwrap();
        let ball = geom_brep::ExtentBall::fixture(Point3::origin(), T::from_f64(LEVER));
        let table = crate::boolean::section_table::SectionTable::reader(None, Some(ball), band());
        let bracket = Bracket::open();
        let pairs = ops::section_pairs(
            &crate::face_boxes::Indexed::fresh(&wall, band()),
            &crate::face_boxes::Indexed::fresh(&slab, band()),
            &table.finish(),
            crate::boolean::spline_known::SplineSettled::default(),
            band(),
            ops::SectionPath::Crossings,
            ops::Exempt::Nothing,
            |_, _| false,
            false,
        );
        let left = bracket.finish().escalations;
        let refused = pairs.unwrap().into_iter().filter_map(|p| p.verdict.err());
        let names = left.iter().map(|e| e.predicate().to_string());
        (refused.collect(), names.collect())
    }
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let (lo, hi) = (-1e-3, 1e-3);
    let over = || {
        let v = ParamSymbol::new(test_utils::symbol_id("up"));
        walked(Sym::param_over(v, Interval::from_bounds(lo, hi), lo, hi))
    };
    let (boxed, _) = with_session(budget, over);
    // One for each side of the wall, a sheet.
    let lone = || vec![Refusal::LoneVertex; 2];
    let apart = vec!["topo::SeparatingRead::Apart".to_string(); 2];
    assert_eq!(boxed, (lone(), apart), "over the box");
    assert_eq!(walked(hi), (Vec::new(), Vec::new()), "above the wall");
    assert_eq!(walked(lo), (lone(), Vec::new()), "across the wall");
}
