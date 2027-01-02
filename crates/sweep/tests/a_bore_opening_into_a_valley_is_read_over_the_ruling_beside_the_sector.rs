//! **A ruling the plane leans off beside the sector leaves no edge in it.**
//! A bore of radius 0.01 and length 1 opens into a valley, one slope gentle
//! and one steep, whose line crosses the bore's axis. At the rim's vertex
//! on that line the wall turns past a half turn, so the split reads it as
//! two sectors, and the wall's one ruling there runs in the second alone.
//! Cut by the plane tangent to the bore, leant along it by `c·ε` over its
//! length (`[topo.split-face]`, `crates/topo/README.md`):
//!
//! - at 0.3 the ruling lies on the plane to within the band, and the cut
//!   would leave a knife edge;
//! - at 12 and 20 the plane stands off the ruling's far end past the band,
//!   no edge is left in either sector, and both parts stand.
//!
//! Red, as a knife edge, where a sector is read by the rulings in it alone:
//! the first is then read over the bore's radius, a hundredth of its
//! length.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};

const RADIUS: f64 = 0.01;
const LENGTH: f64 = 1.0;
/// The bar's half-width, and the slopes of the valley's sides.
const WIDE: f64 = 0.03;
const SLOPES: [f64; 2] = [0.18, 1.7];

/// The bar with its bore, along y, and the valley's line along z.
fn bored(tol: Tol) -> topo::AtRestBody<f64> {
    let [gentle, steep] = SLOPES.map(|slope| LENGTH + slope * WIDE);
    let outline = [
        (-WIDE, 0.0),
        (WIDE, 0.0),
        (WIDE, steep),
        (0.0, LENGTH),
        (-WIDE, gentle),
    ];
    let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0));
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(outline.to_vec())]);
    let along = Extrusion::Distance {
        depth: 2.0 * WIDE,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let bar = extrude(&profile.validate(tol).unwrap(), along, tol).unwrap();
    let bar = sweep::test_support::finished("the bar", bar.body, tol);
    let back = Affine3::translation(-Vec3::unit_z() * WIDE);
    let back = geom_core::test_support::rigid(&back, tol);
    let bar = topo::transform_rigid(&bar, &back).expect("the bar about the axis");
    let bar = sweep::test_support::finished("the bar", bar, tol);
    let pin = [(0.0, -1.0), (RADIUS, -1.0), (RADIUS, 2.0), (0.0, 2.0)];
    let pin = pin.map(|(x, y)| (Point2::new(x, y), 0.0));
    let pin =
        sweep::test_support::try_revolved_about_y_at(pin.to_vec(), Revolution::Full, tol).unwrap();
    let pin = sweep::test_support::finished("the pin", pin, tol);
    let topo::BooleanResult::Body(body) = topo::subtract(&bar, &pin, tol).unwrap() else {
        panic!("the pin goes through the bar");
    };
    body.body
}

#[test]
fn a_bore_opening_into_a_valley_is_read_over_the_ruling_beside_the_sector() {
    let tol = Tol::witness();
    let body = bored(tol);
    let volume = |label: &str, part: &topo::AtRestBody<f64>| {
        topo::test_support::pinned_volume(label, part, tol).volume
    };
    let whole = volume("the bar", &body);
    let p = Point3::new(0.0, LENGTH, -RADIUS);
    let near = |q: Point3<f64>| (q - p).norm() < 1e-9;
    assert!(body.vertex_points().any(|(_, q)| near(q)), "a rim vertex");
    for s in [1.0, -1.0] {
        for c in [0.3, 12.0, 20.0] {
            let label = format!("leant {c}·ε over the bore, normal {s}");
            let normal = -Vec3::unit_z() + Vec3::unit_y() * (c * tol.eps() / LENGTH);
            let plane = topo::test_support::split_plane(p, normal.normalize() * s, tol);
            let got = topo::split(&body, &plane, tol);
            if c < 1.0 {
                assert!(
                    got.as_ref().is_err_and(|e| e.knife_edge().is_some()),
                    "{label}: {:.300}",
                    format!("{got:?}")
                );
                continue;
            }
            let cut = got.unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let parts = [&cut.above, &cut.below]
                .map(|part| volume(&label, part.body().expect("two parts")));
            assert!(
                (parts[0] + parts[1] - whole).abs() <= 1e-6 * whole,
                "{label}: {parts:?} against {whole}"
            );
        }
    }
}
