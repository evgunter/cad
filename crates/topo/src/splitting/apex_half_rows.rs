//! **A split reads a cone's apex on the half its face lies on, whichever way its
//! seam leaves it** ([`crate::sector_face::ConeApex::nappe`]): the cone of
//! [`crate::census::apex_seam_rows`], with its seam straight and with one that
//! leaves the apex 14° off its ruling.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::AtRestBody;
use crate::census::apex_seam_rows::{HIGH, LEAST, WIDE, cone};
use crate::offset_nappe::Nappe;
use geom_core::{Point3, Tol, Vec3};

fn tol() -> Tol {
    Tol::witness()
}

/// The parts a plane through the origin cuts `cone` into, above it then below:
/// each its volume and its faces, none where all of it is on the other side.
fn split(cone: &AtRestBody<f64>, normal: Vec3<f64>) -> [(f64, usize); 2] {
    let plane = crate::SplitPlane {
        origin: Point3::origin(),
        normal: geom_core::UnitVec3::along(normal),
    };
    let cut = crate::split(cone, &plane, tol()).unwrap_or_else(|e| panic!("{normal:?}: {e:?}"));
    let part = |body: Option<&AtRestBody<f64>>| {
        let resolution = crate::test_support::pinned_resolution(tol());
        let Some(body) = body else { return (0.0, 0) };
        let read = crate::mass_properties(body, tol(), resolution).unwrap();
        (read.enclosure.volume, body.faces().count())
    };
    [part(cut.above.body()), part(cut.below.body())]
}

/// The cone with its seam straight and leaning `off`, on `half`.
fn pair(off: f64, half: Nappe) -> [AtRestBody<f64>; 2] {
    [0.0, off].map(|off| {
        let mut body = cone(off, half);
        crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
        crate::test_support::finished("a cone", body, tol())
    })
}

/// Both halves' cones split alike, whichever way the seam leaves.
fn alike(off: f64, normals: &[Vec3<f64>]) {
    // No spline that ends at an apex certifies at a finer `ε`.
    if tol().eps() < LEAST {
        return;
    }
    for half in [Nappe::Opening, Nappe::Mirror] {
        let pair = pair(off, half);
        for &normal in normals {
            let [want, got] = pair.each_ref().map(|cone| split(cone, normal));
            for ((v, f), (w, g)) in want.into_iter().zip(got) {
                let alike = (v - w).abs() <= 1e-9 && f == g;
                assert!(alike, "{off}, {half:?}, {normal:?}: {want:?} {got:?}");
            }
        }
    }
}

/// How far the seam leans toward the cone's other half.
fn toward_the_other_half() -> f64 {
    14_f64.to_radians()
}

/// The normal of the plane that holds the seam's ruling, turned about it by
/// `by` from the plane that holds the axis too.
fn on_the_seam(by: f64) -> Vec3<f64> {
    let ruling = Vec3::new(WIDE.sin(), 0.0, WIDE.cos());
    let (sin, cos) = by.sin_cos();
    Vec3::unit_y() * cos + ruling.cross(Vec3::unit_y()) * sin
}

/// **A plane through the apex splits the cone alike, whichever way the seam
/// leaves.** The third and fourth are the reviews': refused on `main` before
/// a face's half was read off its corners. Tests nothing at an `ε` finer than
/// 1e-9.
#[test]
fn a_plane_through_an_apex_splits_alike() {
    alike(
        toward_the_other_half(),
        &[
            Vec3::new(1.0, 0.4, 0.3),
            Vec3::new(0.1, 1.0, 0.2),
            Vec3::new(-0.1557, -0.1275, -0.9795),
            Vec3::new(0.1604, -0.0352, 1.0),
            Vec3::new(0.3, -0.2, 1.0),
        ],
    );
}

/// **A plane that holds the seam splits along it.** Red where a bound in the
/// plane is the seam's slope and not its ruling: `ruling_pairs` then takes the
/// opposite ruling for it, and the split refuses. Tests nothing at an `ε`
/// finer than 1e-9.
#[test]
fn a_plane_along_the_seam_splits_alike() {
    alike(
        toward_the_other_half(),
        &[on_the_seam(0.0), on_the_seam(0.3)],
    );
    if tol().eps() < LEAST {
        return;
    }
    // Through the axis, each part is half the cone.
    let half = core::f64::consts::PI / 6.0 * (HIGH * WIDE.tan()).powi(2) * HIGH;
    for nappe in [Nappe::Opening, Nappe::Mirror] {
        let [_, leaning] = pair(toward_the_other_half(), nappe);
        for (held, _) in split(&leaning, on_the_seam(0.0)) {
            assert!((held - half).abs() <= 1e-9, "{nappe:?}: {held} of {half}");
        }
    }
}

/// The same all the way round the ruling, and wherever the seam leaves.
#[test]
fn every_plane_along_the_seam_splits_alike() {
    let normals: Vec<_> = (0..16).map(|k| on_the_seam(0.2 * f64::from(k))).collect();
    for off in [0.1, 0.17, 0.25] {
        alike(off, &normals);
    }
}

/// **A leaning seam between the cone and a plane reads alike in both**: the
/// half of the cone on one side of a plane that holds its seam, split again
/// by planes through the apex. Tests nothing at an `ε` finer than 1e-9.
#[test]
fn a_half_cone_beside_its_leaning_seam_splits_alike() {
    if tol().eps() < LEAST {
        return;
    }
    for by in [0.0, 0.3, 1.0] {
        let halves = pair(toward_the_other_half(), Nappe::Opening).map(|cone| {
            let plane = crate::SplitPlane {
                origin: Point3::origin(),
                normal: geom_core::UnitVec3::along(on_the_seam(by)),
            };
            crate::split(&cone, &plane, tol()).unwrap()
        });
        for normal in [
            Vec3::new(1.0, 0.4, 0.3),
            Vec3::new(0.1, 1.0, 0.2),
            on_the_seam(by + 0.4),
        ] {
            let read = halves.each_ref().map(|cut| {
                [cut.above.body(), cut.below.body()].map(|half| split(half.unwrap(), normal))
            });
            let [want, got] = read;
            for ((v, f), (w, g)) in want.into_iter().flatten().zip(got.into_iter().flatten()) {
                let alike = (v - w).abs() <= 1e-9 && f == g;
                assert!(alike, "{by}, {normal:?}: {want:?} {got:?}");
            }
        }
    }
}
