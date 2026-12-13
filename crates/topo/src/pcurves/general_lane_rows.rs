//! **A fitted general image is admitted where it is derived**: the walk,
//! and every other reader of the derivation, reads only the admitted row.
//!
//! The fixture is the triangle lamina `(0, 0) → (1, 0) → (1, 1)` on the
//! bilinear identity chart, its chord the diagonal `u = v`, off every iso
//! line, so the mint's derivation takes its general lane
//! (`tests/an_off_iso_straight_edge_takes_its_general_row.rs`'s fixture).
//! The diagonal's derived image is a `General` row with its certificate
//! ([`ChartImage::Certified`]), at `f64` and at `Interval`.
//!
//! Built with `PCERT_RADIAL_PAIR_MUTANT=fit-walked-unadmitted` (the lane's
//! fit handed to the walk as an image not yet certified, the old order),
//! both rows go red.

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_brep::{ChartImage, Pcurve};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Point3, Real, Tol};

use crate::body::Body;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::entity::HalfEdgeKey;
use crate::props::AtRestPolicy;

/// The lamina at `T` and its diagonal chord's `he_plus`.
fn lamina<T: AtRestPolicy>() -> (Body<T>, HalfEdgeKey) {
    let tol = Tol::witness();
    let pt = |(x, y): (f64, f64)| Point3::new(T::from_f64(x), T::from_f64(y), T::zero());
    let mut body = Body::<T>::new();
    let seed = body.mvfs(pt((0.0, 0.0)), true).unwrap();
    let unit = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = NurbsSurface::new(
        Knots::from(unit()).lift(Real::from_f64),
        Knots::from(unit()).lift(Real::from_f64),
        [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .into_iter()
            .map(pt)
            .collect(),
        vec![Real::one(); 4],
    )
    .unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(net)),
            sense: true,
        },
    )
    .unwrap();
    let row = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            pt((1.0, 0.0)),
            tol,
        )
        .unwrap();
    let column = body
        .mev_line(
            MevSite::Fan {
                he1: row.he_minus,
                he2: row.he_minus,
            },
            pt((1.0, 1.0)),
            tol,
        )
        .unwrap();
    let back = body
        .find_half_edge(seed.face, column.vertex, row.vertex)
        .unwrap();
    let closed = body
        .mef_chord(
            MefSite::Chords {
                he1: back,
                he2: row.he_plus,
            },
            tol,
        )
        .unwrap();
    let diagonal = body.get_edge(closed.edge).unwrap().he_plus;
    (body, diagonal)
}

fn the_diagonal_is_derived_admitted<T: AtRestPolicy>() {
    let (body, diagonal) = lamina::<T>();
    let band = Band::linear(Tol::witness()).unwrap();
    let got = super::derived_pcurve_of(&body, diagonal, band);
    assert!(
        matches!(
            &got,
            Ok(ChartImage::Certified(cache)) if matches!(cache.pcurve(), Pcurve::General(_))
        ),
        "the diagonal's general image comes back admitted, at {}: {got:?}",
        T::NAME
    );
}

#[test]
fn the_diagonal_is_derived_admitted_at_f64() {
    the_diagonal_is_derived_admitted::<f64>();
}

#[test]
fn the_diagonal_is_derived_admitted_at_interval() {
    the_diagonal_is_derived_admitted::<geom_core::Interval>();
}
