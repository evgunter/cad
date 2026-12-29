//! **`Body::split_edge`'s pcurve-row carry on a DESCRIBED-NURBS chart**,
//! and the re-mint beside it.
//!
//! `loft_body`'s prism walls are spline charts, and their rows are the
//! two kinds a cylinder-wall fixture never presents: `Pcurve::IsoLine`
//! (a square profile's flat walls) and `Pcurve::IsoArc` (a bulged
//! profile's arc rims). The carry restricts both exactly, like any
//! other kind, and the split body is tier-3 valid with no caller mint.
//!
//! `mint_pcurves` — the pass every "this face is left rowless" caveat
//! names — re-derives both split bodies: the square prism's straight
//! sub-edges take the row their end feet measure, and the bulged
//! prism's half-rims the row over the arc the row measures. That pass
//! CLEARS the map before it derives, so no row this op wrote is an input
//! to it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::stacked_at;
use topo::construction::Construct;
use topo::{Body, EdgeKey, Pcurve};

fn tol() -> Tol {
    Tol::witness()
}

/// A square-profile prism: flat walls, so every wall row is `IsoLine`.
fn line_prism() -> Body<f64> {
    let v = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let sq = || {
        vec![bulge_loop(vec![
            v(0.0, 0.0),
            v(2.0, 0.0),
            v(2.0, 2.0),
            v(0.0, 2.0),
        ])]
    };
    sweep::loft_body::<f64>(
        &[sq(), sq()],
        &stacked_at(&[0.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the prism builds")
    .body
    .into_body()
}

/// A bulged-profile prism: one profile edge is an arc, so that wall's
/// rims carry `IsoArc` rows — the chart's own rational-quadratic
/// parameter rather than the arc angle. The bulge is chosen so the arc
/// is a THREE-span rational quadratic (`breaks` has interior knots at
/// 1/3 and 2/3): a restriction that re-parameterized the map rather
/// than restricting it would move the image at a break first, and a
/// single-span arc could not tell the two apart.
fn bulged_prism() -> Body<f64> {
    let v = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
    let bulged = || {
        vec![bulge_loop(vec![
            v(0.0, 0.0, 0.0),
            v(2.0, 0.0, 1.6),
            v(2.0, 2.0, 0.0),
            v(0.0, 2.0, 0.0),
        ])]
    };
    sweep::loft_body::<f64>(
        &[bulged(), bulged()],
        &stacked_at(&[0.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the bulged prism builds")
    .body
    .into_body()
}

fn kind(p: &Pcurve<f64>) -> &'static str {
    match p {
        Pcurve::Harmonic { .. } => "Harmonic",
        Pcurve::IsoLine { .. } => "IsoLine",
        Pcurve::IsoArc { .. } => "IsoArc",
        Pcurve::Fitted(_) => "Fitted",
        Pcurve::General(_) => "General",
        Pcurve::Spiric { .. } => "Spiric",
        Pcurve::FocalSection(_) => "FocalSection",
        Pcurve::Projected(_) => "Projected",
    }
}

fn on_spline(body: &Body<f64>, he: topo::HalfEdgeKey) -> bool {
    let face = body.face_of_half_edge(he).unwrap();
    let surface = body.get_face(face).unwrap().surface;
    body.get_surface(surface).unwrap().spline_chart().is_some()
}

fn body_of(which: &str) -> Body<f64> {
    match which {
        "IsoLine" => line_prism(),
        "IsoArc" => bulged_prism(),
        other => panic!("no fixture for {other}"),
    }
}

/// An edge one of whose half-edges stores a row of `want`, with the
/// edge's own certified parameter interval.
fn edge_with_kind(body: &Body<f64>, want: &str) -> (EdgeKey, (f64, f64)) {
    for (he, c) in body.pcurves() {
        if kind(c.pcurve()) != want {
            continue;
        }
        let h = body.get_half_edge(he).unwrap();
        let params = body
            .get_curve_geom(body.get_edge(h.edge).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap()
            .params();
        return (h.edge, params);
    }
    panic!("this fixture stores no {want} row");
}

/// The chart image an edge's description states, where it states one.
fn described_image(body: &Body<f64>, edge: EdgeKey) -> Option<String> {
    let curve = body
        .get_curve_geom(body.get_edge(edge).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap();
    curve
        .description()
        .chart()
        .map(|c| format!("{:?}", c.pcurve))
}

/// **A split edge's description carries the parent's image too.** Every
/// edge of the two prisms whose description is an iso image on a spline
/// wall (a wall–wall seam), split at a third: both children describe
/// themselves by the parent's image, the same `Debug` bytes.
///
/// Red under `EdgeCurve::split_specs` handing a child an image that
/// differs from the parent's in any bit.
///
/// Since PR 9677 minted a loft's wall–wall junctions as shared rows of
/// both walls' charts, the two prisms hold no edge described by an iso
/// image, so the row reads nothing and is pinned there.
#[test]
fn a_split_edges_description_carries_the_parents_image() {
    // Pinned red at every ε
    // (`work/embedsmooth/split-edge-loft-charts-holds-no-iso-image-edge-since-pr-9677.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &test_utils::pinned_red::every_row(),
        "a split edge's description carries the parent's image",
        &["the fixtures hold an edge described by an iso image: 0"],
        a_split_edges_description_carries_the_parents_image_row,
    );
}

/// The row [`a_split_edges_description_carries_the_parents_image`] runs, under its pin.
fn a_split_edges_description_carries_the_parents_image_row() {
    let mut read = 0;
    for which in ["IsoLine", "IsoArc"] {
        let edges: Vec<EdgeKey> = {
            let body = body_of(which);
            let mut edges: Vec<EdgeKey> = body
                .pcurves()
                .map(|(he, _)| body.get_half_edge(he).unwrap().edge)
                .filter(|&e| described_image(&body, e).is_some_and(|d| d.starts_with("Iso")))
                .collect();
            edges.sort();
            edges.dedup();
            edges
        };
        for edge in edges {
            let mut body = body_of(which);
            let parent = described_image(&body, edge);
            let (t0, t1) = body
                .get_curve_geom(body.get_edge(edge).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap()
                .params();
            let created = body.split_edge(edge, t0 + (t1 - t0) / 3.0, tol()).unwrap();
            for child in [edge, created.new_edge] {
                assert_eq!(
                    described_image(&body, child),
                    parent,
                    "{which} {edge:?}: {child:?} describes itself by the parent's image"
                );
                read += 1;
            }
        }
    }
    assert!(
        read >= 2,
        "the fixtures hold an edge described by an iso image: {read}"
    );
}

/// **The carry is exact on a spline chart too.** Splitting a wall edge
/// whose row is `IsoLine` or `IsoArc` leaves each child half-edge the
/// PARENT's chart map, with only the interval moved, and the body tier-3
/// valid with no caller mint.
///
/// A child is the parent's image, the same `Debug` bytes: an iso image
/// holds a line of its chart and one map along it, and states no ends, so
/// a split has nothing of the image to move.
///
/// Red under `EdgeCurve::split_specs` or the site mint's split restating a
/// child's image over its own span (a re-minted `at0`/`rate`, or any
/// field read through the map at the cut).
///
/// Split near `t₀`, at mid-parameter, near `t₁`, and at fractions whose
/// sub-intervals straddle the arc chart's interior `breaks` knots
/// (1/3 and 2/3 — see the fixture).
#[test]
fn a_split_on_a_spline_chart_carries_the_parents_image() {
    for which in ["IsoLine", "IsoArc"] {
        for frac in [0.02_f64, 0.3, 0.5, 0.7, 0.98] {
            let mut body = body_of(which);
            let (edge, (t0, t1)) = edge_with_kind(&body, which);
            let parent: Vec<Option<Pcurve<f64>>> = {
                let e = body.get_edge(edge).unwrap();
                [e.he_plus, e.he_minus]
                    .into_iter()
                    .map(|he| body.pcurve(he).map(|c| c.pcurve().clone()))
                    .collect()
            };
            let t = t0 + (t1 - t0) * frac;
            let created = body.split_edge(edge, t, tol()).unwrap();
            assert_eq!(
                topo::validate_geometric(&body, tol()),
                Ok(()),
                "{which} @{frac}: tier 3 after the split"
            );
            let e = body.get_edge(edge).unwrap();
            for (i, (parent_half, new_half)) in
                [(e.he_plus, created.he_plus), (e.he_minus, created.he_minus)]
                    .into_iter()
                    .enumerate()
            {
                for (he, want) in [(parent_half, (t0, t)), (new_half, (t, t1))] {
                    let stored = body.pcurve(he).map(|c| c.pcurve().clone());
                    let what = format!("{which} @{frac}: {he:?}");
                    assert_eq!(
                        stored.as_ref().map(|c| format!("{c:?}")),
                        parent[i].as_ref().map(|c| format!("{c:?}")),
                        "{what}: the image is the parent's"
                    );
                    if parent[i].is_some() {
                        assert_eq!(body.pcurve(he).unwrap().params(), want, "{what}'s interval");
                    }
                }
            }
        }
    }
}

/// **The mint pass re-derives a split spline-chart wall.** `mint_pcurves`
/// mints either loft body UNSPLIT, the control. After a split of one of
/// their wall edges, each sub-edge no longer spans its boundary row, so
/// the closed-form candidates miss it at the probe: a straight sub-edge
/// takes the row its end feet measure, and a half-rim the row over the
/// arc the row measures. Every wall row stored is exact and of the
/// parent's kind, and tier 3 re-certifies them.
#[test]
fn the_mint_pass_re_derives_a_split_spline_wall() {
    for which in ["IsoLine", "IsoArc"] {
        let mut control = body_of(which);
        assert_eq!(
            topo::mint_pcurves(&mut control, tol()),
            Ok(()),
            "{which}: the control — the mint pass on the UNSPLIT loft body"
        );

        let mut body = body_of(which);
        let (edge, (t0, t1)) = edge_with_kind(&body, which);
        let split = body.split_edge(edge, (t0 + t1) * 0.5, tol()).unwrap();
        // Beside a spline face the edge falls outside the must-carry
        // rule, so the split keeps each piece's image unasked.
        for piece in [edge, split.new_edge] {
            let curve = body.get_edge(piece).unwrap().curve;
            let c = body.get_curve_geom(curve).unwrap().certified().unwrap();
            assert!(
                matches!(c.description(), geom_brep::EdgeDescription::Chart(ch) if !ch.wrap),
                "{which}: a piece beside the spline wall keeps its image: {:?}",
                c.description()
            );
        }
        assert_eq!(
            topo::mint_pcurves(&mut body, tol()),
            Ok(()),
            "{which}: the mint pass after a split"
        );
        let kinds: Vec<_> = body
            .pcurves()
            .filter(|(he, _)| on_spline(&body, *he))
            .map(|(_, c)| kind(c.pcurve()))
            .collect();
        assert!(
            kinds.iter().filter(|k| **k == which).count() >= 2
                && kinds.iter().all(|k| *k == "IsoLine" || *k == "IsoArc"),
            "{which}: every wall row the re-mint stores is exact: {kinds:?}"
        );
        assert_eq!(
            topo::validate_geometric(&body, tol()),
            Ok(()),
            "{which}: tier 3 after the re-mint"
        );
    }
}
