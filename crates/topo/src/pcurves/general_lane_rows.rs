//! **A fitted general image is admitted where it is derived**: the walk,
//! and every other reader of the derivation, reads only the admitted row.
//!
//! The fixture is the triangle lamina `(0, 0) → (1, 0) → (1, 1)` on the
//! bilinear identity chart, its chord the diagonal `u = v`, off every iso
//! line, so the mint's derivation takes its general lane
//! (`tests/an_off_iso_straight_edge_takes_its_general_row.rs`'s fixture).
//! The diagonal's derived image is a `Fitted` row with its certificate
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

/// The lamina at `T`, lifted `lift` off its chart along the normal, and
/// the `he_plus` of its boundary row and of its diagonal chord.
pub(super) fn lamina<T: AtRestPolicy>(lift: f64) -> (Body<T>, [HalfEdgeKey; 2]) {
    let tol = Tol::witness();
    let pt = |(x, y): (f64, f64)| Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(lift));
    let chart = |(x, y): (f64, f64)| Point3::new(T::from_f64(x), T::from_f64(y), T::zero());
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(pt((0.0, 0.0)), geom_brep::FaceSense::ALONG)
        .unwrap();
    let unit = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = NurbsSurface::new(
        Knots::from(unit()).fixture_at(Real::from_f64),
        Knots::from(unit()).fixture_at(Real::from_f64),
        [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .into_iter()
            .map(chart)
            .collect(),
        vec![Real::one(); 4],
    )
    .unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(net)),
            sense: geom_brep::FaceSense::ALONG,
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
    let plus = |e| body.get_edge(e).unwrap().he_plus;
    let halves = [plus(row.edge), plus(closed.edge)];
    (body, halves)
}

fn the_diagonal_is_derived_admitted<T: AtRestPolicy>() {
    let (body, [_, diagonal]) = lamina::<T>(0.0);
    let band = Band::linear(Tol::witness()).unwrap();
    let got = super::derived_pcurve_of(&body, diagonal, band);
    assert!(
        matches!(
            &got,
            Ok(ChartImage::Certified(cache)) if matches!(cache.pcurve(), Pcurve::Fitted(_))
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

/// **A seam half whose fit its door refuses is read unplaced**
/// (`seam_face`): the lamina lifted a band's width off its chart, so its
/// boundary row is undecided against every iso and takes the general
/// lane, whose door refuses it in band where it is derived. `pcurve_of`
/// answers that refusal, and `seam_face` reads no witness off an image
/// that was never admitted: `None`, unplaced. At rest the same half reads
/// its row, and is placed.
fn a_seam_half_whose_fit_is_refused_reads_unplaced<T: AtRestPolicy>() {
    let band = Band::linear(Tol::witness()).unwrap();
    let tol = Tol::witness();
    let placed = |lift: f64| {
        let (body, [row, _]) = lamina::<T>(lift);
        let face = body.face_of_half_edge(row).unwrap();
        let surface = body.proven_face(face).expect_described().clone();
        let edge = body.get_half_edge(row).unwrap().edge;
        let curve = body.proven_edge(edge).certified().cloned();
        let image = super::pcurve_of(&body, row, band);
        let side = super::seam_face(&body, row, &surface, curve.as_ref(), band).is_some();
        (image, side)
    };
    let (image, side) = placed(0.0);
    assert!(
        image.is_ok() && side,
        "at rest the row reads its image and is placed, at {}: {image:?}",
        T::NAME
    );
    let (image, side) = placed(tol.eps() * tol.k().sqrt());
    assert!(
        crate::test_support::refused_in_band(&image),
        "a band off its chart the row's fit is refused in band, at {}: {image:?}",
        T::NAME
    );
    assert!(
        !side,
        "a seam half whose fit is refused is read unplaced, at {}",
        T::NAME
    );
}

#[test]
fn a_seam_half_whose_fit_is_refused_reads_unplaced_at_f64() {
    a_seam_half_whose_fit_is_refused_reads_unplaced::<f64>();
}

#[test]
fn a_seam_half_whose_fit_is_refused_reads_unplaced_at_interval() {
    a_seam_half_whose_fit_is_refused_reads_unplaced::<geom_core::Interval>();
}
