//! **A loft's straight cap rim comes back as the row of its wall that it
//! is** (`build::cap_row`), stated in advance (`[edges]`) and not found as
//! a crossing of the cap with the wall. A crossing owes the proof that
//! nothing else of the pair runs beside it, and a wall that overshoots its
//! sections between two of them, so that it folds over itself, does not
//! give one. A wall that runs a little past its cap, as a rounded file can
//! print it, does not end in the cap, and there the rim is the crossing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use step_import::{ImportOptions, StepImport, import_step};

/// A rectangle centred on `(x, y)`, its corners rounded by `r` or sharp
/// where `r` is 0, in the plane through height `z` leaned by `lean` about x.
struct Slice {
    centre: (f64, f64),
    size: (f64, f64),
    r: f64,
    z: f64,
    lean: f64,
}

impl Slice {
    fn outline(&self) -> Vec<(Point2<f64>, f64)> {
        let ((cx, cy), (w, h), r) = (self.centre, self.size, self.r);
        let (x, y, b) = (0.5 * w, 0.5 * h, (PI / 8.0).tan());
        let points = if r == 0.0 {
            vec![(-x, -y, 0.0), (x, -y, 0.0), (x, y, 0.0), (-x, y, 0.0)]
        } else {
            vec![
                (-x + r, -y, 0.0),
                (x - r, -y, b),
                (x, -y + r, 0.0),
                (x, y - r, b),
                (x - r, y, 0.0),
                (-x + r, y, b),
                (-x, y - r, 0.0),
                (-x, -y + r, b),
            ]
        };
        points
            .into_iter()
            .map(|(px, py, b)| (Point2::new(cx + px, cy + py), b))
            .collect()
    }

    fn place(&self) -> SketchPlane<f64> {
        let at = RigidMotion::world_at(Point3::new(0.0, 0.0, self.z)).unwrap();
        SketchPlane::from_frame(if self.lean == 0.0 {
            at
        } else {
            at.compose(RigidMotion::rotation(UnitVec3::exact_x(), self.lean).unwrap())
                .unwrap()
        })
    }
}

/// A loft of degree `degree` through `slices`.
fn loft(slices: &[Slice], degree: usize) -> Result<topo::Body<f64>, sweep::LoftError> {
    let (loops, places): (Vec<_>, Vec<_>) = slices
        .iter()
        .map(|s| (vec![bulge_loop(s.outline())], s.place()))
        .unzip();
    let built = sweep::loft_body::<f64>(
        &loops,
        &places,
        &sweep::LoftMatch::InOrder,
        degree,
        Tol::witness(),
    )?;
    Ok(built.body.into_body())
}

/// `body` exported at the uncertainty `stated`, or the run's, and read back.
fn there_and_back(
    what: &str,
    body: &topo::AtRestBody<f64>,
    stated: Option<f64>,
) -> topo::AtRestBody<f64> {
    let options = step_export::StepOptions {
        uncertainty_m: stated,
        ..step_export::StepOptions::default()
    };
    let text = step_export::step_string(body, &options, Tol::witness())
        .unwrap_or_else(|e| panic!("{what} exports: {e}"));
    match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(StepImport::Wireframe { .. }) => panic!("{what} comes back as a solid"),
        Err(e) => panic!("{what} comes back: {e}"),
    }
}

fn volume(body: &topo::AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let measured =
        topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    (measured.enclosure.volume, measured.enclosure.volume_pad)
}

/// The edges between a plane and a spline wall: how many there are, and how
/// many are stated as the wall's own row.
fn cap_rims(body: &topo::Body<f64>) -> (usize, usize) {
    let spline = |face| matches!(body.face_surface(face), Ok(geom::Surface::Nurbs(_)));
    let plane = |face| matches!(body.face_surface(face), Ok(geom::Surface::Plane { .. }));
    let (mut rims, mut rows) = (0, 0);
    for (_, edge) in body.edges() {
        let [a, b] = [edge.he_plus, edge.he_minus].map(|he| {
            body.face_of_half_edge(he)
                .expect("a solid's edge has faces")
        });
        if !((spline(a) && plane(b)) || (plane(a) && spline(b))) {
            continue;
        }
        rims += 1;
        let curve = body
            .get_curve_geom(edge.curve)
            .and_then(topo::CurveGeom::certified)
            .expect("an imported edge is certified");
        if let geom_brep::EdgeDescription::Chart(chart) = curve.description()
            && matches!(body.get_surface(chart.surface), Ok(geom::Surface::Nurbs(_)))
            && matches!(*chart.pcurve, geom_brep::Pcurve::IsoLine { .. })
        {
            rows += 1;
        }
    }
    (rims, rows)
}

#[test]
fn a_loft_whose_walls_overshoot_their_sections_round_trips() {
    // Pinned red at 1e-6 since SHELL PR 12078 (an open conic's offset): the loft of
    // three rounded rectangles stops on a margin that reads as invalid, where the row
    // lets it stop only as not finished (`work/shell/a-loft-of-three-rounded-rectangles-reads-a-nan-margin-at-1e-6-since-open-conic-offset.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a loft whose walls overshoot its sections",
        &[
            "three rounded rectangles builds",
            "margin is invalid (NaN or a refused enclosure)",
        ],
        a_loft_whose_walls_overshoot_their_sections_round_trips_row,
    );
}

/// The row [`a_loft_whose_walls_overshoot_their_sections_round_trips`] runs, under its pin.
fn a_loft_whose_walls_overshoot_their_sections_round_trips_row() {
    let slice = |centre, size, r, z, lean| Slice {
        centre,
        size,
        r,
        z,
        lean,
    };
    let still = (0.0, 0.0);
    let lofts = [
        (
            "four rectangles",
            vec![
                slice(still, (0.114, 0.06), 0.0, 0.0, 0.284),
                slice(still, (0.055, 0.08), 0.0, 0.108, 0.254),
                slice((0.0027, 0.0016), (0.107, 0.086), 0.0, 0.219, 0.0),
                slice(still, (0.078, 0.083), 0.0, 0.316, 0.0),
            ],
            3,
        ),
        (
            "three rounded rectangles",
            vec![
                slice(still, (0.77, 0.987), 0.15, 0.0, 0.15),
                slice((0.13, 0.105), (0.948, 0.9), 0.15, 0.73, 0.0),
                slice(still, (0.458, 0.703), 0.15, 1.713, 0.0),
            ],
            2,
        ),
    ];
    for (what, slices, degree) in lofts {
        let native = match loft(&slices, degree) {
            Ok(body) => crate::common::at_rest(&body),
            // A run at 1e-6 cannot tell this loft's shallowest creases from
            // tangencies, so there it is no finished body, and nothing is
            // exported.
            Err(sweep::LoftError::NotFinished { .. })
                if what == "three rounded rectangles" && Tol::witness().eps() >= 1e-6 =>
            {
                continue;
            }
            Err(e) => panic!("{what} builds: {e}"),
        };
        let back = there_and_back(what, &native, None);
        assert_eq!(
            crate::common::arena_census(&back),
            crate::common::arena_census(&native),
            "{what}: cells"
        );
        let (rims, rows) = cap_rims(&back);
        assert_eq!(
            (rims, rows),
            (cap_rims(&native).0, rims),
            "{what}: each cap rim is its wall's row"
        );
        let ((was, pad), (is, wide)) = (volume(&native), volume(&back));
        assert!(
            (was - is).abs() <= pad + wide + 1e-12 * was,
            "{what}: {is} ± {wide} is {was} ± {pad}"
        );
    }
}

/// Two bowed walls with planes on every other side: a loft cut by a block
/// through it, whose top is `short` below the walls' last row and whose
/// bottom is clear of the loft, so that the lower cap is the loft's own.
fn trimmed(short: f64) -> topo::AtRestBody<f64> {
    let slice = |size, z| Slice {
        centre: (0.0, 0.0),
        size,
        r: 0.0,
        z,
        lean: 0.0,
    };
    let top = 1.5;
    let slices = [
        slice((0.9, 0.8), 0.0),
        slice((0.5, 0.9), 0.7),
        slice((0.8, 0.7), top),
    ];
    let whole = crate::common::at_rest(&loft(&slices, 2).expect("the loft builds"));
    let across = slice((3.0, 0.4), -1.0);
    let block = sweep::extrude(
        &profile::Profile::new(across.place(), vec![bulge_loop(across.outline())])
            .validate(Tol::witness())
            .expect("the block's profile"),
        sweep::Extrusion::Distance {
            depth: 1.0 + top - short,
            side: sweep::ExtrudeSide::Along,
            slide: None,
        },
        Tol::witness(),
    )
    .expect("the block")
    .body;
    match topo::intersect(&whole, &block, Tol::witness()).expect("the loft is cut") {
        topo::BooleanResult::Body(cut) => cut.body,
        topo::BooleanResult::Empty => panic!("the block meets the loft"),
    }
}

/// **The row is the rim only where the cap holds it at the run's band.** The
/// walls run past the upper cap by less than the file's uncertainty and more
/// than the run's, so there each rim is the section, which stands in both,
/// and the row would stand off the cap.
#[test]
fn a_wall_that_runs_past_its_cap_within_the_files_band_is_cut_at_the_cap() {
    let eps = Tol::witness().eps();
    let native = trimmed(300.0 * eps);
    let back = there_and_back("the trimmed loft", &native, Some(1000.0 * eps));
    assert_eq!(
        crate::common::arena_census(&back),
        crate::common::arena_census(&native),
        "cells"
    );
    // The four rims, two of them at the loft's own cap, and the four edges
    // that the side planes cut.
    assert_eq!(cap_rims(&back), (8, 2), "edges, and rows");
    let ((was, pad), (is, wide)) = (volume(&native), volume(&back));
    assert!(
        (was - is).abs() <= pad + wide + 1e-12 * was,
        "{is} ± {wide} is {was} ± {pad}"
    );
}
