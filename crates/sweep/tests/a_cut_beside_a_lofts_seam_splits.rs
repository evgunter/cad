//! **A plane a hair inside a loft's narrowest seam point splits it.** The
//! round loft is two half-circle walls a slab, meeting along seams at
//! `y = 0`, and narrowest at its middle section. Cut there just short of
//! its radius, each wall's section runs in from an end section and leaves
//! by the middle one within a hair of the seam, a corner of the wall's
//! chart. One march step can go over the middle section, come back and end
//! past the seam, and the section still has to end where it left.
//!
//! The volumes are circular segments integrated here along the height.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Section;
use sweep::test_support::{finished, stacked_at};
use topo::{AtRestBody, SplitError, SplitReduceError};

/// The loft of circles of radius 1.4, 1, 1.4 at `z = 0, 1, 2`, straight
/// between them.
fn waisted(tol: Tol) -> AtRestBody<f64> {
    let circle = |r: f64| -> Section {
        vec![bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 1.0),
        ])]
    };
    let sections = [1.4, 1.0, 1.4].map(circle);
    let body = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("the loft builds")
    .body
    .into_body();
    finished("the loft", body, tol)
}

/// The loft's volume past a plane `d` from its axis, and its whole: the
/// midpoint rule on one slab, twice.
fn volumes(d: f64) -> (f64, f64) {
    const STEPS: u32 = 40_000;
    let h = 1.0 / f64::from(STEPS);
    let slab = |area: &dyn Fn(f64) -> f64| -> f64 {
        (0..STEPS)
            .map(|k| 2.0 * h * area(1.0 + 0.4 * h * (f64::from(k) + 0.5)))
            .sum()
    };
    (
        slab(&|r| r * r * (d / r).min(1.0).acos() - d * (r * r - d * d).max(0.0).sqrt()),
        slab(&|r| core::f64::consts::PI * r * r),
    )
}

/// Splits the loft `short` of its waist's radius at the seam on the side
/// `sign` of `x`: `[past the plane, the rest]`.
fn cut(
    body: &AtRestBody<f64>,
    (sign, short): (f64, f64),
    tol: Tol,
) -> Result<[AtRestBody<f64>; 2], SplitError> {
    let plane = topo::test_support::split_plane(
        Point3::new(sign * (1.0 - short), 0.0, 0.0),
        Vec3::new(sign, 0.0, 0.0),
        tol,
    );
    let got = topo::split(body, &plane, tol)?;
    Ok([got.above, got.below].map(|part| part.body().expect("the plane cuts the loft").clone()))
}

/// At 100, 30 and 10 ε short of the seam: both halves have their volumes
/// and closed meshes. At 10 ε and ε = 1e-6 the middle section's seam
/// vertex stands in the plane's band, and the split says so instead.
#[test]
fn a_cut_a_hair_inside_a_waists_seam_splits() {
    let tol = Tol::witness();
    let body = waisted(tol);
    for k in [100.0, 30.0, 10.0] {
        let short = k * tol.eps();
        let halves = match cut(&body, (1.0, short), tol) {
            Ok(halves) => halves,
            Err(SplitError::Reduce(SplitReduceError::SliverVertex { .. }))
                if k == 10.0 && tol.eps() > 1e-7 =>
            {
                continue;
            }
            Err(e) => panic!("{k} ε short: {e:?}"),
        };
        let (past, whole) = volumes(1.0 - short);
        for (half, want) in halves.iter().zip([past, whole - past]) {
            let m = topo::mass_properties(half, tol, topo::test_support::pinned_resolution(tol))
                .expect("the half has a volume")
                .enclosure;
            assert!(
                (m.volume - want).abs() <= m.volume_pad + 1e-7
                    && m.volume_pad <= 5e-6 + 3e4 * tol.eps(),
                "{k} ε short: {} ± {:e}, and the segments integrate to {want}",
                m.volume,
                m.volume_pad
            );
            let mesh = mesh::tessellate(half, 0.02, tol).expect("the half tessellates");
            mesh::validate::check_mesh(&mesh).expect("the half's mesh is closed");
        }
    }
}

/// The loft splits, into halves of their volumes, at eight places from
/// 12 ε short of the seam on the side `sign` to a tenth short of it. The
/// volumes are read to a hundredth of a millimetre of the boundary: that
/// tells a half with a piece missing, and is quick.
fn scanned(sign: f64) {
    let tol = Tol::witness();
    let body = waisted(tol);
    let coarse = topo::test_support::resolution(1e-5);
    let from = 12.0 * tol.eps();
    let ratio = (0.1 / from).powf(1.0 / 7.0);
    let mut failed = Vec::new();
    for short in (0..8).map(|i| from * ratio.powi(i)) {
        let halves = match cut(&body, (sign, short), tol) {
            Ok(halves) => halves,
            Err(e) => {
                failed.push(format!("{short:e}: {e:?}"));
                continue;
            }
        };
        let (past, whole) = volumes(1.0 - short);
        for (half, want) in halves.iter().zip([past, whole - past]) {
            let m = topo::mass_properties(half, tol, coarse)
                .expect("the half has a volume")
                .enclosure;
            if !((m.volume - want).abs() <= m.volume_pad + 1e-7 && m.volume_pad <= 1e-3) {
                failed.push(format!(
                    "{short:e}: {} ± {:e}, and the segments integrate to {want}",
                    m.volume, m.volume_pad
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// The match is no one pose's: the cut's place scanned off the seam where
/// each wall's chart starts.
#[test]
fn a_cut_scanned_off_the_seam_the_walls_start_at_splits() {
    scanned(1.0);
}

/// The same off the seam where each wall's chart ends.
#[test]
fn a_cut_scanned_off_the_seam_the_walls_end_at_splits() {
    scanned(-1.0);
}
