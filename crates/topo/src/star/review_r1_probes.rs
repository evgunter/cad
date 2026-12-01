//! Review r1 probes on PR 7942's frozen head (not for merging as is):
//! each row states what the head decides, and the doc says what is true.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::LeverBounds;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Vec3};

use super::corner::{Holds, Leaving, corner_holds};

fn exact(l: f64) -> LeverBounds<f64> {
    LeverBounds::Exact(fixture_lever(l))
}

fn band() -> Band {
    Band::new(1e-9, 1.5e-9).unwrap()
}

/// **The first-order tilt and the second-order parting are decided apart.**
/// A corner of two line bounds (+x, +y) reaching 1e-3; a circle arc `d`
/// leaving at `−a` below +x (`a·l = 0.9e-9`, inside the band's zero) and
/// bending toward +y (`κ·l²/2 = 1.6e-9`, past its escalation). The head
/// reads the tilt Zero, then the parting alone Positive: In. The arc's
/// stand-off from the +x line is `−a·x + κx²/2`, which over `[0, l]` lies
/// in `[−0.127e-9, 0.7e-9]`: every point within the band's zero of the
/// bound. Truth: along the bound in band (refuse or Along), not In.
#[test]
fn r1_jet_decided_in_two_parts_reads_in_where_every_point_is_in_band() {
    let l = 1e-3;
    let a = 0.9e-9 / l;
    let kappa = 2.0 * 1.6e-9 / (l * l);
    let out = Leaving::fixture(Vec3::new(1.0, 0.0, 0.0), exact(l), Some(Vec3::zero()));
    let back = Leaving::fixture(Vec3::new(0.0, 1.0, 0.0), exact(l), Some(Vec3::zero()));
    let d = Leaving::fixture(
        Vec3::new(a.cos(), -a.sin(), 0.0),
        exact(l),
        Some(Vec3::new(0.0, kappa, 0.0)),
    );
    // Every point of the arc over [0, l] against the +x line.
    let worst = (0..=1000)
        .map(|k| {
            let x = l * f64::from(k) / 1000.0;
            (-a * x + kappa * x * x / 2.0).abs()
        })
        .fold(0.0_f64, f64::max);
    assert!(worst < 1e-9, "every point within the zero: {worst:e}");
    let got = corner_holds(
        &crate::rows::FATE_CORNER,
        d.ray(),
        (out, back),
        || Ok::<bool, geom_core::Indeterminate>(false),
        |e| e,
        Vec3::new(0.0, 0.0, 1.0),
        band(),
    );
    assert_eq!(got.unwrap(), Holds::In, "the head reads it In");
    // Through tier 3's pinch reading too (validate::wedge_holds_named):
    let pinch = crate::validate::wedge_holds_named(
        &crate::rows::PINCH_CORNER,
        Vec3::new(0.0, 0.0, 1.0),
        out,
        back,
        d.ray(),
        band(),
    );
    assert_eq!(pinch, Ok(true), "the pinch corner reads it inside");
}

/// **Tier 3's pinch corner moved its lever from the direction's own length
/// to the lesser reach.** Corner (+x reaching 1e-3, +y reaching 1e-3); a
/// line `d` out of the corner reaching 1 at `t` above +x, `1·sin t = 5e-9`
/// past the band and `1e-3·sin t` inside its zero. The base levered
/// `d`'s side of `a` at `d`'s length (`n·(a×d)/|a|`): crossed. The head
/// levers at the lesser (1e-3): Zero, then two lines' partings Zero:
/// `Tied`, "two lines coincide and never part", and the pinch reads NOT
/// crossed. `d`'s far end is a known point straight out of the corner
/// standing 5e-9 across the +x line. The PR's per-decision probe compared
/// against the star's lever (the lesser), never this site's base lever.
#[test]
fn r1_pinch_corner_reads_two_parting_lines_as_tied() {
    let t = 5e-9_f64;
    let a = Leaving::fixture(Vec3::new(1.0, 0.0, 0.0), exact(1e-3), Some(Vec3::zero()));
    let b = Leaving::fixture(Vec3::new(0.0, 1.0, 0.0), exact(1e-3), Some(Vec3::zero()));
    let d = Leaving::fixture(
        Vec3::new(t.cos(), t.sin(), 0.0),
        exact(1.0),
        Some(Vec3::zero()),
    );
    let got = corner_holds(
        &crate::rows::PINCH_CORNER,
        d.ray(),
        (a, b),
        || Ok::<bool, geom_core::Indeterminate>(false),
        |e| e,
        Vec3::new(0.0, 0.0, 1.0),
        band(),
    );
    assert_eq!(got.unwrap(), Holds::Tied { along_out: true });
    let pinch = crate::validate::wedge_holds_named(
        &crate::rows::PINCH_CORNER,
        Vec3::new(0.0, 0.0, 1.0),
        a,
        b,
        d.ray(),
        band(),
    );
    assert_eq!(pinch, Ok(false), "head: not crossed (base: crossed)");
}

/// **A direction placed at another point keeps its own origin's offset
/// out of the reading** (`Aim::placed_at`, `EdgeReach::read_from`). A
/// corner at O (+x, +y, reaching 1); a line `d` leaving `A` along
/// `−t` below +x, `sin t = 1.6e-9`, reaching 1. Placed at O, the head
/// widens `d`'s reach by `|A − O|` and reads `d` definitely outside. With
/// `A = O + 1e-9·ŷ` every point of `d` stands within `1e-9` of the +x
/// bound (`1e-9 − 1.6e-9·x` over `[0, 1]`), so the truth there is in the
/// band; the head reads the same Out at both origins: the offset the
/// triangle inequality widens the lever by is never added to the datum.
#[test]
fn r1_a_placed_direction_reads_the_same_whatever_its_origin() {
    use geom_core::Point3;
    let s = 1.6e-9_f64;
    let t = s.asin();
    let out = Leaving::fixture(Vec3::new(1.0, 0.0, 0.0), exact(1.0), Some(Vec3::zero()));
    let back = Leaving::fixture(Vec3::new(0.0, 1.0, 0.0), exact(1.0), Some(Vec3::zero()));
    let read = |origin: Point3<f64>| {
        let d = Leaving {
            dir: geom_core::UnitVec3::squared(Vec3::new(t.cos(), -t.sin(), 0.0)),
            reach: geom_brep::EdgeReach::fixture_at(exact(1.0), origin),
            bend: Some(Vec3::zero()),
        };
        corner_holds(
            &crate::rows::FATE_CORNER,
            d.ray().placed_at(Point3::origin()),
            (out, back),
            || Ok::<bool, geom_core::Indeterminate>(false),
            |e| e,
            Vec3::new(0.0, 0.0, 1.0),
            band(),
        )
    };
    let worst = (0..=100)
        .map(|k| (1e-9 - s * f64::from(k) / 100.0).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        worst <= 1e-9,
        "every point of d from A within the zero: {worst:e}"
    );
    assert_eq!(read(Point3::origin()), Ok(Holds::Out));
    assert_eq!(
        read(Point3::new(0.0, 1e-9, 0.0)),
        Ok(Holds::Out),
        "offset not read"
    );
}
