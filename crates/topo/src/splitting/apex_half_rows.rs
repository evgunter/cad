//! **A split reads a cone's apex on the half its face lies on, whichever way its
//! seam leaves it** ([`crate::sector_face::ConeApex::nappe`]): the cone of
//! [`crate::census::apex_seam_rows`], with its seam straight and with one that
//! leaves the apex 14° off its ruling.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::AtRestBody;
use crate::census::apex_seam_rows::{LEAST, cone};
use crate::offset_nappe::Nappe;
use geom_core::{Point3, Tol, Vec3};

fn tol() -> Tol {
    Tol::witness()
}

/// The parts a plane through the origin cuts `cone` into, above it then below:
/// each its volume and its faces.
fn split(cone: &AtRestBody<f64>, normal: Vec3<f64>) -> [(f64, usize); 2] {
    let plane = crate::SplitPlane {
        origin: Point3::origin(),
        normal: geom_core::UnitVec3::along(normal),
    };
    let cut = crate::split(cone, &plane, tol()).unwrap_or_else(|e| panic!("{normal:?}: {e:?}"));
    let part = |body: Option<&AtRestBody<f64>>| {
        let resolution = crate::test_support::pinned_resolution(tol());
        let body = body.unwrap();
        let read = crate::mass_properties(body, tol(), resolution).unwrap();
        (read.enclosure.volume, body.faces().count())
    };
    [part(cut.above.body()), part(cut.below.body())]
}

/// **A plane through the apex splits the cone alike, whichever way the seam
/// leaves.** It did so with the half taken off the seam too: this holds the
/// answer, and no reading of the splitter's is known to turn on it.
#[test]
fn a_plane_through_an_apex_splits_alike() {
    // No spline that ends at an apex certifies at a finer `ε`.
    if tol().eps() < LEAST {
        return;
    }
    for half in [Nappe::Opening, Nappe::Mirror] {
        let pair = [0.0, 14_f64.to_radians()].map(|off| {
            let mut body = cone(off, half);
            crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
            crate::test_support::finished("a cone", body, tol())
        });
        for normal in [Vec3::new(1.0, 0.4, 0.3), Vec3::new(0.1, 1.0, 0.2)] {
            let [want, got] = pair.each_ref().map(|cone| split(cone, normal));
            for ((v, f), (w, g)) in want.into_iter().zip(got) {
                let alike = (v - w).abs() <= 1e-9 && f == g;
                assert!(alike, "{half:?}, {normal:?}: {want:?} {got:?}");
            }
        }
    }
}
