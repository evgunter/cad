//! **A plane that stands off a long bore's far end leaves no edge on its
//! wall.** A washer of bore radius 0.01, 0.03 outside and 1 long, cut
//! through a point of its bore's rim by the plane tangent to the bore
//! there, leant along the axis by `0.1·ε` over the radius into the
//! material. At the other rim the plane stands `10·ε` off the wall, so the
//! two share the one point and no ruling: no edge is left to be a knife
//! edge, and both parts stand (`[topo.split-face]`,
//! `crates/topo/README.md`).
//!
//! Red (`KnifeEdge`) where the wedge "from above" is read over the bore's
//! radius and not over the wall's length: the lean is under ε there. Asked
//! at 1e-9 alone: the far rim stands at the band's very edge, where the
//! far vertex itself refuses at 1e-6, and at 1e-12 the join refuses the
//! section.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};

#[test]
fn a_plane_off_a_long_bores_far_end_leaves_no_edge_on_its_wall() {
    let tol = Tol::witness();
    if tol.eps() != 1e-9 {
        return;
    }
    let (r, l) = (0.01, 1.0);
    let ring = [(r, 0.0), (3.0 * r, 0.0), (3.0 * r, l), (r, l)];
    let washer = sweep::test_support::revolved_about_y(
        ring.iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        sweep::Revolution::Full,
        tol,
    );
    let washer = sweep::test_support::finished("the washer", washer, tol);
    let whole = std::f64::consts::PI * 8.0 * r * r * l;
    for s in [1.0, -1.0] {
        let normal = Vec3::new(s, -s * 0.1 * tol.eps() / r, 0.0);
        let plane = topo::test_support::split_plane(Point3::new(r, 0.0, 0.0), normal, tol);
        let cut = topo::split(&washer, &plane, tol).unwrap_or_else(|e| panic!("normal {s}: {e:?}"));
        let volumes = [&cut.above, &cut.below].map(|part| {
            let part = part.body().expect("two halves");
            topo::validate_geometric(part, tol).unwrap_or_else(|e| panic!("normal {s}: {e:?}"));
            topo::test_support::pinned_volume("a half", part, tol).volume
        });
        assert!(
            (volumes[0] + volumes[1] - whole).abs() <= 1e-6 * whole,
            "normal {s}: {volumes:?} against {whole}"
        );
    }
}

/// **A lean along the bore is read over the bore's length.** The bore of a
/// washer of radius 1 mm and 0.1 long, cut as above. Leant by 12, 15 and
/// 20 ε over the length, a fifth of an ε over the radius at the most, the
/// plane cuts the washer in two. Leant by 0.3, 0.6 and 0.9 ε over the
/// radius it stands 30 to 90 ε off the wall at the far rim, so no knife
/// edge is there: what refuses is the rim's own side of the plane, in band.
#[test]
fn a_lean_along_a_bore_is_read_over_its_length() {
    let tol = Tol::witness();
    if tol.eps() < 1e-9 {
        // The join refuses the section, an ellipse 1e10 times as long as
        // the bore is wide.
        return;
    }
    let (r, l) = (1e-3, 0.1);
    let ring = [(r, 0.0), (3.0 * r, 0.0), (3.0 * r, l), (r, l)];
    let washer = sweep::test_support::revolved_about_y(
        ring.iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        sweep::Revolution::Full,
        tol,
    );
    let washer = sweep::test_support::finished("the washer", washer, tol);
    let whole = std::f64::consts::PI * 8.0 * r * r * l;
    let cut = |lean: f64, s: f64| {
        let normal = Vec3::new(s, -s * lean, 0.0).normalize();
        let plane = topo::test_support::split_plane(Point3::new(r, 0.0, 0.0), normal, tol);
        topo::split(&washer, &plane, tol)
    };
    for s in [1.0, -1.0] {
        for c in [12.0, 15.0, 20.0] {
            let label = format!("{c}·ε over the length, normal {s}");
            let got = cut(c * tol.eps() / l, s).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            let volumes = [&got.above, &got.below].map(|part| {
                let part = part.body().expect("two halves");
                topo::test_support::pinned_volume("a half", part, tol).volume
            });
            assert!(
                (volumes[0] + volumes[1] - whole).abs() <= 1e-6 * whole,
                "{label}: {volumes:?} against {whole}"
            );
        }
        for c in [0.3, 0.6, 0.9] {
            let got = cut(c * tol.eps() / r, s);
            assert!(
                got.as_ref().is_err_and(|e| e.knife_edge().is_none()),
                "{c}·ε over the radius, normal {s}: {:.300}",
                format!("{got:?}")
            );
        }
    }
}
