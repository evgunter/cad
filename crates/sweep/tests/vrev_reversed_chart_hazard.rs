//! **What a reversed chart costs a body that already has edges on it.**
//!
//! `NurbsSurface::reversed_v` preserves the POINT SET, not the
//! parameterization: the reversed chart answers at `v` what the source
//! answered at `−v`, on `[−hi, −lo]`. Every parameter already recorded against
//! the old chart therefore means something else once the chart is
//! swapped under its face. The swap disposes of one kind and not the
//! other. The face's pcurve rows are stated IN the chart, so
//! `Body::set_face_surface` drops them when the new surface is not the
//! chart they were stated in, and the face arrives rowless for the
//! caller to re-mint. An edge description names the old chart by key,
//! so the swap would strand it: the keys-only setter refuses that
//! (`EulerOpError::RechartStrandsDescriptions`), and
//! `Body::set_face_surfaces_describing` takes the re-description and
//! certifies it on the reversed chart.
//!
//! This row is the hazard those refusals stand in front of, built on
//! purpose through the test-only unvouched door: structural validation
//! stays green over the surgery, no pcurve survives to be stranded, and
//! the geometric-structural tier reports the stranded description on
//! every reversed wall, and the wall rowless. (A seam on a reversed
//! wall runs against its neighbour's `v` map, and re-derives as the
//! column that runs the other way, so the rows are not lost for good:
//! a re-mint restores them.) The reversal turns each chart's normal
//! round too, so a wall whose rows are re-minted and whose sense the
//! swap states unchanged is inside out, and the sense check refuses it. It exists so that a caller who reads
//! `reversed_v`'s "What this does not do" paragraph can see what the
//! door does not do, rather than take its word for it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::Point3;
use geom_core::Tol;
use profile::SketchPlane;
use std::sync::Arc;
use topo::construction::Construct;
use topo::construction::FaceSurface;
use topo::{Body, ValidationError};

/// The offset square prism, its two flat walls held as nets.
fn prism() -> Body<f64> {
    let square = || crate::common::quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
    let sections = vec![square(), square(), square()];
    let places = vec![
        SketchPlane::xy(),
        SketchPlane::xy_at(Point3::new(0.5, 0.0, 1.0)),
        SketchPlane::xy_at(Point3::new(0.0, 0.0, 2.0)),
    ];
    sweep::test_support::loft_body_on_nets::<f64>(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the offset square prism builds")
    .body
    .into_body()
}

#[test]
fn reversing_a_chart_under_its_face_strands_the_parameters_on_it() {
    let tol = Tol::witness();
    let mut body = prism();
    assert!(
        topo::validate(&body).is_ok(),
        "the lofted body validates structurally before the surgery"
    );
    assert_eq!(
        topo::validate_geometric(&body, tol),
        Ok(()),
        "and geometrically too: the pcurves match their charts"
    );

    let faces: Vec<_> = body.faces().map(|(fk, f)| (fk, f.surface)).collect();
    let mut reversed = 0usize;
    for (fk, sk) in faces {
        let Ok(Surface::Nurbs(n)) = body.get_surface(sk) else {
            continue;
        };
        let r = n.reversed_v();
        // Lifts RechartStrandsDescriptions: the reversed chart under its face is the hazard the row measures.
        body.set_face_surface_unvouched_for_tests(
            fk,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(r)),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the face key resolves");
        reversed += 1;
    }
    assert_eq!(reversed, 4, "the prism's four walls are NURBS charts");

    assert!(
        topo::validate(&body).is_ok(),
        "structural validation stays green: nothing structural moved, which is \
         exactly why a caller can be surprised here"
    );

    // The two halves ask different doors, and on purpose. The premise
    // above is "this body is valid", which on NURBS walls only the
    // composed door can say: it alone makes check 7 through the certified
    // quadrature, and the `_structural` door's closed form refuses those
    // walls typed. This half is about check 2's stale descriptions, and
    // the `_structural` door reports them with check 7 gated behind them
    // and without the composed door's certified plane × NURBS lane, whose
    // own re-derivations would join a list this row pins exactly.
    let errs = topo::validate_geometric_structural(&body, tol)
        .expect_err("the reversed charts stranded the edge descriptions recorded against them");
    let mut stale_descriptions = 0usize;
    let mut stale_pcurves = 0usize;
    let mut unread_sides = 0usize;
    for e in &errs {
        match e {
            ValidationError::DescriptionNotAdjacent { .. } => stale_descriptions += 1,
            ValidationError::Pcurve {
                finding: topo::PcurveMintError::Unminted { .. },
            } => stale_pcurves += 1,
            ValidationError::CurvedSideUnread {
                why: topo::CurvedSideWhy::Unlifted,
                ..
            } => unread_sides += 1,
            other => panic!("an unexpected finding after a chart reversal: {other:?}"),
        }
    }
    assert_eq!(
        stale_descriptions, 4,
        "one per reversed wall: the edge description's interval means what it \
         meant in the OLD chart ({errs:?})"
    );
    assert_eq!(
        stale_pcurves, 4,
        "one per reversed wall: `set_face_surface` drops a face's rows when the \
         new surface is not the chart they were stated in, so each reversed \
         wall arrives rowless and is reported unminted ({errs:?})"
    );
    assert_eq!(
        unread_sides, 4,
        "one per reversed wall: with no rows its loops are not read on its chart, so check 6 \
         reads no side of it ({errs:?})"
    );

    // The rows are not lost for good: a re-mint restores every reversed
    // wall's, and what is left is the stranded descriptions and, now that
    // each wall's loops read on its chart again, each wall inside out: the
    // swap stated `ALONG` on a chart whose normal the reversal turned.
    assert_eq!(
        topo::mint_pcurves(&mut body, tol),
        Ok(()),
        "a re-mint re-derives the reversed walls' rows"
    );
    let after = topo::validate_geometric_structural(&body, tol)
        .expect_err("the stranded descriptions are still there");
    let mut inside_out: Vec<_> = after
        .iter()
        .filter_map(|e| match e {
            ValidationError::CurvedSenseInverted { face } => Some(*face),
            _ => None,
        })
        .collect();
    inside_out.sort();
    let mut walls: Vec<_> = body
        .faces()
        .filter(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Nurbs(_))))
        .map(|(fk, _)| fk)
        .collect();
    walls.sort();
    assert_eq!(
        inside_out, walls,
        "each reversed wall is inside out: {after:?}"
    );
    assert!(
        after.len() == 8
            && after.iter().all(|e| matches!(
                e,
                ValidationError::DescriptionNotAdjacent { .. }
                    | ValidationError::CurvedSenseInverted { .. }
            )),
        "only the four stranded descriptions and the four walls are left: {after:?}"
    );
}
