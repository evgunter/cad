//! **A loft's plane walls leave and come back as planes.** A lofted box,
//! a loft of three planes and an arc wall, a barrel whose two plane walls
//! have parabolas for seams, and the loft prism (two of its walls planes,
//! two nets) each written by the export and read back: the
//! same faces, edges and vertices, the same surface kinds, the same
//! volume. A plane beside a net shares the net's column with it, so the
//! seam is one curve on both in the file too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom::Surface;
use geom_core::{Point2, Tol};
use step_import::{StepImport, import_step};
use sweep::Section;
use sweep::test_support::{
    PRISM_V_DEGREE, PRISM_Z, loft_prism_sections, pinned_square, stacked_at,
};
use topo::{AtRestBody, Body};

/// Faces on planes and on nets, and on anything else.
fn kinds(body: &Body<f64>) -> (usize, usize, usize) {
    let mut n = (0, 0, 0);
    for (f, _) in body.faces() {
        match body.face_surface(f).unwrap() {
            Surface::Plane { .. } => n.0 += 1,
            Surface::Nurbs(_) => n.1 += 1,
            _ => n.2 += 1,
        }
    }
    n
}

/// The certified volume and its half-width.
fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (m.volume, m.volume_pad)
}

/// The pinned square with its `+x` side an arc.
fn bulged() -> Section {
    let p = Point2::new;
    vec![profile::test_support::bulge_loop(vec![
        (p(-1.0, -1.0), 0.0),
        (p(1.0, -1.0), 0.4),
        (p(1.0, 1.0), 0.0),
        (p(-1.0, 1.0), 0.0),
    ])]
}

/// The rectangle of half width `w` and half depth 1.
fn across(w: f64) -> Section {
    let corners = [(-w, -1.0), (w, -1.0), (w, 1.0), (-w, 1.0)];
    vec![profile::test_support::bulge_loop(
        corners
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    )]
}

#[test]
fn a_lofts_plane_walls_come_back_as_planes() {
    let tol = Tol::witness();
    let rows = [
        (
            "box",
            vec![pinned_square(); 3],
            &[0.0, 1.0, 2.0][..],
            1,
            (6, 0, 0),
        ),
        ("one arc wall", vec![bulged(); 2], &[0.0, 2.0], 1, (5, 1, 0)),
        (
            "barrel",
            vec![across(1.0), across(1.3), across(1.0)],
            &[0.0, 1.0, 2.0],
            2,
            (4, 2, 0),
        ),
        (
            "loft prism",
            loft_prism_sections(),
            &PRISM_Z,
            PRISM_V_DEGREE,
            (4, 2, 0),
        ),
    ];
    for (name, sections, zs, degree, want) in rows {
        let native = sweep::loft_body::<f64>(
            &sections,
            &stacked_at(zs),
            &sweep::LoftMatch::InOrder,
            degree,
            tol,
        )
        .unwrap_or_else(|e| panic!("{name}: the loft builds: {e}"))
        .body;
        assert_eq!(kinds(&native), want, "{name}: the loft's own kinds");
        let text = step_export::step_string(&native, &step_export::StepOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{name} exports: {e}"));
        let StepImport::Solid { body, .. } = import_step(&text, &common::own_import_options(), tol)
            .unwrap_or_else(|e| panic!("{name} imports: {}", e.render()))
        else {
            panic!("{name}: a solid");
        };
        assert_eq!(
            common::arena_census(&body),
            common::arena_census(&native),
            "{name}: (solids, shells, faces, edges, vertices)"
        );
        // The arc wall may come back a cylinder, as the import promotes it.
        let back = kinds(&body);
        assert_eq!(back.0, want.0, "{name}: its planes come back planes");
        assert_eq!(back.1 + back.2, want.1, "{name}: and nothing else does");
        let ((v, p), (w, q)) = (volume(&native), volume(&body));
        assert!(
            (v - w).abs() <= p + q + 1e-12,
            "{name}: {v} ± {p}, {w} ± {q}"
        );
    }
}
