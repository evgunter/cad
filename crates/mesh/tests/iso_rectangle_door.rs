//! **The iso-rectangle SHAPE door (`geom_brep::props::require_iso_rectangle`)
//! on bodies the Euler doors assemble** (issues 727 and 726), and what
//! the chart lane, which reads a face's domain from its stored lift and
//! asks no door, makes of them.
//!
//! * **the keyway**: a cylinder wall whose iso domain is a U (a notch
//!   cut into the top rim) — iso-bounded, every edge a rim or a
//!   generator, and not a rectangle;
//! * **the oblique lens**: a sphere face bounded by two plane sections
//!   that are neither coaxial rims nor great circles, meeting off the
//!   axis.
//!
//! A notched iso domain is decided no rectangle at the shape door with
//! props' predicate name; the lens is decided no rectangle there too. A
//! rimless lune (the partial sphere wedge) meshes and measures: the
//! door is the shape predicate, and the flux lane reads the lune's own
//! width.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use topo::construction::Construct;

use common::witness_bodies::{keyway, minted, oblique_lens, slit};
use common::*;
use geom::Surface;
use geom_brep::props::PropsError;
use geom_core::Tol;
use mesh::TessellateError;

/// The shape door's verdict on `face`'s outer loop.
fn door(body: &topo::Body<f64>, face: topo::FaceKey) -> Result<(), PropsError> {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let (outer, _) = topo::props::loop_edges(
        body.cycle_loop(body.get_face(face).unwrap().outer)
            .expect("a cycle loop"),
    )
    .unwrap();
    geom_brep::props::require_iso_rectangle(body.face_surface(face).unwrap(), &outer, band)
}

/// Direction 1 — **a notched iso domain is decided no rectangle at the
/// SHAPE door, with props' own predicate name.** The chart lane asks no
/// door and reads its domain from the stored chart images: with them
/// minted the keyway face meshes there, and the first refusal in arena
/// order is the sheet's other face
/// (`r2_mesh7_probes::the_keyway_meshes_on_the_chart_lane_and_its_complement_refuses`).
#[test]
fn the_keyway_is_decided_no_rectangle_by_props_rim_level() {
    let (body, face) = keyway();
    assert_eq!(
        door(&body, face),
        Err(PropsError::NotIsoRectangle {
            what: "props_rim_level"
        }),
        "a U-shaped iso domain is decided by the ONE named predicate"
    );
    let got = mesh::tessellate(
        &topo::test_support::finished("the body", minted(body), geom_core::Tol::witness()),
        0.05,
        Tol::witness(),
    )
    .map(|_| ());
    assert!(
        matches!(got, Err(TessellateError::TrimLoopOrientation { face: other }) if other != face),
        "the keyway face meshes on the chart lane: {got:?}"
    );
}

/// Direction 2 — **the oblique lens is no iso rectangle, by the shape
/// door and by its stored images**: props' sphere classification admits
/// a circle only as a coaxial rim or a great circle, and a tilted section
/// is neither, so the door decides `props_rim_axis_parallel`; the mint
/// stores each arc's projected image. The chart lane's domain read finds
/// the lens's outer loop open in the chart.
#[test]
fn the_oblique_lens_is_decided_no_rectangle_at_the_shape_door() {
    let (body, face) = oblique_lens();
    assert_eq!(
        door(&body, face),
        Err(PropsError::NotIsoRectangle {
            what: "props_rim_axis_parallel"
        }),
        "a tilted plane section of a sphere is not an iso curve"
    );
    let got = mesh::tessellate(
        &topo::test_support::finished("the body", minted(body), geom_core::Tol::witness()),
        0.05,
        Tol::witness(),
    )
    .map(|_| ());
    assert!(
        matches!(
            &got,
            Err(TessellateError::DomainUnread { face: f, cause })
                if *f == face
                    && matches!(**cause, topo::pcurves::RingPlacementError::OuterOpen { .. })
        ),
        "{got:?}"
    );
}

/// The SHAPE door and the flux lane answer the same rimless lune on
/// their own premises: the partial sphere wedge is a chart rectangle
/// `[0, θ] × [−π/2, π/2]`, so the door admits it and it meshes, and
/// `mass_properties` measures it by the flux lane's Gauss–Bonnet
/// reading of its loop — the wedge of the
/// unit ball over `θ = 2`, volume `(2/3)·θ`. The door's answer is the
/// shape's and does not depend on which lunes the flux lane measures.
#[test]
fn a_rimless_lune_meshes_through_the_door_and_measures() {
    let body = sphere_wedge(2.0);
    let mesh = mesh::tessellate(&body, 0.05, Tol::witness()).expect("the lune meshes");
    mesh::validate::check_mesh(&mesh).expect("watertight");
    let sphere_face = body
        .faces()
        .find(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Sphere { .. })))
        .map(|(fk, f)| (fk, f.outer))
        .expect("the wedge has a sphere face");
    let (outer, _) =
        topo::props::loop_edges(body.cycle_loop(sphere_face.1).expect("a cycle loop")).unwrap();
    let surface = body.face_surface(sphere_face.0).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    assert_eq!(
        geom_brep::props::iso_rectangle_sides(surface, &outer, band),
        Ok(vec![geom_brep::IsoFamily::U; outer.len()]),
        "a rimless lune is a chart rectangle, every side of it a meridian"
    );
    let volume = topo::test_support::pinned_volume(
        "the flux lane measures the lune by its meridian pair",
        &topo::test_support::finished("the measured body", body.clone(), Tol::witness()),
        Tol::witness(),
    )
    .volume;
    let exact = 2.0 / 3.0 * 2.0;
    assert!(
        (volume - exact).abs() / exact < 1e-12,
        "the wedge of the unit ball over θ = 2: volume {volume:.15e} != {exact:.15e}"
    );
}

/// The tour donut with its seam meridian (edge 0: a minor circle,
/// radius 0.5, spanning `0..π`) split at the given fractions of its
/// stored interval, plus that edge's unsplit stored interval.
fn split_seam_donut(fracs: &[f64]) -> (topo::Body<f64>, (f64, f64)) {
    let tol = Tol::witness();
    let mut body = donut().into_body();
    let (seam, edge) = body.edges().next().unwrap();
    let curve = body
        .get_curve_geom(edge.curve)
        .unwrap()
        .certified()
        .unwrap();
    assert!(
        matches!(curve.carrier(), geom::Curve3::Circle(k) if (k.radius() - 0.5).abs() < 1e-12),
        "the fixture's first edge is the seam minor circle"
    );
    let (t0, t1) = curve.params();
    for f in fracs {
        body.split_edge(seam, t0 + f * (t1 - t0), tol)
            .expect("splitting the seam meridian");
    }
    (body, (t0, t1))
}

/// What every props consumer answers on each face of `body`, keyed by
/// face: the shape door, the flux lane's `(flux, area)` bit patterns,
/// and the boundary's material side.
type FaceReceipt = (
    topo::FaceKey,
    Result<(), PropsError>,
    Result<(u64, u64), PropsError>,
    Result<geom_brep::props::MaterialSign, PropsError>,
);
fn receipts(body: &topo::Body<f64>) -> Vec<FaceReceipt> {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    body.faces()
        .map(|(fk, f)| {
            let (outer, _) =
                topo::props::loop_edges(body.cycle_loop(f.outer).expect("a cycle loop")).unwrap();
            let surface = body.face_surface(fk).unwrap();
            (
                fk,
                geom_brep::props::require_iso_rectangle(surface, &outer, band),
                geom_brep::props::curved_face(surface, &outer, f.sense, band)
                    .map(|c| (c.flux.to_bits(), c.area.to_bits())),
                geom_brep::props::boundary_material_sign(surface, &outer, band),
            )
        })
        .collect()
}

/// **The split-seam donut is the unsplit donut to every consumer of
/// its faces.** A donut whose seam meridian is carried by two edges
/// after `split_edge` is the chart rectangle it always was, and props
/// folds the pieces of a split edge back into the meridian they carry
/// — identity through the split lineage, never through the stored
/// circle's values — so the shape door, the flux lane and
/// `boundary_material_sign` answer for the split body exactly what
/// they answer for the unsplit one, BITWISE (each face's flux and
/// area, each face's side: zero ulps apart). The split body itself is
/// construction state (the split vertex is a station, tier 3's check
/// 11), so `mass_properties`, which reads finished bodies, measures
/// only the unsplit donut. The mesh is the unsplit donut's up to the
/// seam column, which is chorded per sub-edge: every position the two
/// meshes do not share lies on the seam minor circle, and both are
/// watertight. The split column carries the split vertex, which the
/// unsplit column carries only when its chord schedule happens to
/// sample that parameter (an even chord count halved lands on it
/// bitwise — the same `t0 + span·f` the split evaluates), so the
/// position COUNT is the unsplit's plus one or plus zero — read off
/// the unsplit mesh rather than assumed — while the seam column's
/// other points still differ in their last ulps either way.
#[test]
fn a_split_seam_donut_meshes_and_measures_as_the_unsplit_donut() {
    let tol = Tol::witness();
    let base = donut();
    let (body, (t0, t1)) = split_seam_donut(&[0.5]);
    let split_point = {
        let (_, edge) = base.edges().next().unwrap();
        let curve = base
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap();
        curve.carrier().eval(t0 + 0.5 * (t1 - t0))
    };
    let mp0 = topo::mass_properties(
        &topo::test_support::finished("the measured body", base.clone(), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("the unsplit donut measures");
    construction_state(&body, &[split_point]);
    assert!(
        (mp0.enclosure.volume - 9.869_604_401_089_358).abs() < 1e-12,
        "V = π² for R = 2, r = 0.5"
    );
    let (r0, r) = (receipts(&base), receipts(&body));
    assert_eq!(r.len(), r0.len(), "the split mints no face");
    for ((fk, door, flux, side), (fk0, door0, flux0, side0)) in r.iter().zip(&r0) {
        assert_eq!(fk, fk0);
        assert_eq!(
            door,
            &Ok(()),
            "face {fk:?}: the door admits the split-seam face"
        );
        assert_eq!(door0, &Ok(()));
        assert_eq!(
            flux, flux0,
            "face {fk:?}: the flux lane's (flux, area) bitwise"
        );
        assert_eq!(side, side0, "face {fk:?}: the material side");
        assert!(matches!(
            side,
            Ok(geom_brep::props::MaterialSign::Encoded(_))
        ));
    }
    let m0 = mesh::tessellate(&base, 0.1, tol).expect("the unsplit donut meshes");
    let m = mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        0.1,
        tol,
    )
    .expect("the split-seam donut meshes");
    mesh::validate::check_mesh(&m).expect("watertight");
    let bits = |m: &mesh::Mesh| {
        let mut v: Vec<[u64; 3]> = m
            .positions
            .iter()
            .map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    let (a, b) = (bits(&m0), bits(&m));
    let on_seam = |x: &[u64; 3]| {
        let (px, py, pz) = (
            f64::from_bits(x[0]),
            f64::from_bits(x[1]),
            f64::from_bits(x[2]),
        );
        pz.abs() < 1e-12 && (((px - 2.0).powi(2) + py * py).sqrt() - 0.5).abs() < 1e-12
    };
    let off: Vec<_> = a
        .iter()
        .filter(|x| b.binary_search(x).is_err())
        .chain(b.iter().filter(|x| a.binary_search(x).is_err()))
        .filter(|x| !on_seam(x))
        .collect();
    assert!(
        off.is_empty(),
        "{} positions differ off the seam column (of {} / {} distinct): {off:?}",
        off.len(),
        a.len(),
        b.len()
    );
    // The split column carries the split vertex; the unsplit column
    // carries it iff its schedule sampled the split parameter.
    let sampled_unsplit = a
        .binary_search(&[
            split_point.x.to_bits(),
            split_point.y.to_bits(),
            split_point.z.to_bits(),
        ])
        .is_ok();
    assert_eq!(
        m.positions.len(),
        m0.positions.len() + usize::from(!sampled_unsplit),
        "the split adds the split vertex and nothing else (unsplit schedule sampled it: \
         {sampled_unsplit})"
    );
}

/// **The fold's premise, pinned.** The pieces of a split edge partition
/// the parent's OWN parametrisation: at a halving split and at a
/// three-piece split, every piece carries the unsplit edge's identity,
/// the pieces are loop-consecutive, the chain's `[lowest t0, highest
/// t1]` is the unsplit edge's stored interval bitwise, and the piece
/// at the `t0` end evaluates its carrier there to the unsplit edge's
/// own `t0` point bitwise. That is what makes the folded meridian the
/// unsplit meridian's record exactly, at every split fraction. The
/// premise is ENFORCED, not assumed: a child restated through
/// `set_edge_curve` with its interval shifted by a period on its own
/// carrier (every piece still certifies) no longer meets its sibling,
/// and the shape door refuses `props_meridian_pieces_meet` — this row
/// reds if the fold ever admits it. Every split body here is
/// construction state (each split vertex a station, tier 3's check 11),
/// so no finished-body door measures it.
#[test]
fn split_children_partition_the_parent_edges_own_parametrisation() {
    let tol = Tol::witness();
    let base = donut();
    let (f0, _) = base.faces().next().unwrap();
    let (outer0, _) = topo::props::loop_edges(
        base.cycle_loop(base.get_face(f0).unwrap().outer)
            .expect("a cycle loop"),
    )
    .unwrap();
    for fracs in [&[0.5][..], &[0.3129, 0.15645][..]] {
        let (body, (t0, t1)) = split_seam_donut(fracs);
        let (outer, _) = topo::props::loop_edges(
            body.cycle_loop(body.get_face(f0).unwrap().outer)
                .expect("a cycle loop"),
        )
        .unwrap();
        // The seam is the one minor circle on this face's boundary,
        // traversed once in each direction; take its forward chain.
        let seam0 = outer0
            .iter()
            .find(|e| e.forward && matches!(e.carrier, geom::Curve3::Circle(k) if (k.radius() - 0.5).abs() < 1e-12))
            .expect("the unsplit seam, forward");
        assert!(
            seam0.carrier_id.is_some(),
            "topo stamps every edge's lineage"
        );
        assert_eq!(
            (seam0.t0.to_bits(), seam0.t1.to_bits()),
            (t0.to_bits(), t1.to_bits())
        );
        let idx: Vec<usize> = (0..outer.len())
            .filter(|&i| outer[i].forward && outer[i].carrier_id == seam0.carrier_id)
            .collect();
        assert_eq!(
            idx.len(),
            fracs.len() + 1,
            "{fracs:?}: one piece per sub-interval"
        );
        assert!(
            idx.windows(2).all(|w| w[1] == w[0] + 1),
            "{fracs:?}: the pieces are loop-consecutive: {idx:?}"
        );
        let lo = idx
            .iter()
            .map(|&i| &outer[i])
            .min_by(|a, b| a.t0.total_cmp(&b.t0))
            .unwrap();
        let hi = idx
            .iter()
            .map(|&i| &outer[i])
            .max_by(|a, b| a.t1.total_cmp(&b.t1))
            .unwrap();
        assert_eq!(
            (lo.t0.to_bits(), hi.t1.to_bits()),
            (t0.to_bits(), t1.to_bits()),
            "{fracs:?}: the chain's interval is the unsplit edge's stored interval"
        );
        let (p, p0) = (lo.carrier.eval(lo.t0), seam0.carrier.eval(seam0.t0));
        assert_eq!(
            [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()],
            [p0.x.to_bits(), p0.y.to_bits(), p0.z.to_bits()],
            "{fracs:?}: the anchor point"
        );
        let (seam_key, _) = base.edges().next().unwrap();
        construction_state(&body, &split_points(&base, seam_key, fracs));
        // The enforcement: shift the last-minted child by a period.
        let mut shifted = body.clone();
        let child = shifted.edges().last().unwrap().0;
        let cert = shifted
            .get_curve_geom(shifted.get_edge(child).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .clone();
        let mut spec = cert.restated_spec();
        spec.param_start += core::f64::consts::TAU;
        spec.param_end += core::f64::consts::TAU;
        shifted
            .set_edge_curve(child, spec, tol)
            .expect("the identical arc, one period along its own carrier, certifies");
        let meet = PropsError::SpanUncertified {
            what: "props_meridian_pieces_meet",
        };
        assert!(
            shifted
                .faces()
                .any(|(fk, _)| door(&shifted, fk) == Err(meet.clone())),
            "{fracs:?}: the shape door refuses the shifted child"
        );
        let mesh = mesh::tessellate(
            &topo::test_support::finished("the body", shifted.clone(), geom_core::Tol::witness()),
            0.1,
            tol,
        )
        .unwrap_or_else(|e| panic!("{fracs:?}: the chart lane reads the stored lift: {e:?}"));
        mesh::validate::check_mesh(&mesh)
            .unwrap_or_else(|e| panic!("{fracs:?}: a closed manifold: {e:?}"));
    }
}

/// **The zero-width slit.** Every rim at an extreme and every carrier a
/// rim circle or an axial line, so the shape door says `Ok`. The slit is
/// a spur, which no finished body holds (`topo::validate_closed`); with
/// its rows minted the chart lane reads the domain from them, and the
/// first refusal in arena order is the witness's complement face, whose
/// polygon winds against it (`TrimLoopOrientation`).
#[test]
fn a_zero_width_slit_passes_the_door_and_refuses_at_its_complement() {
    let (body, face) = slit();
    let f = body.get_face(face).unwrap();
    let (outer, _) =
        topo::props::loop_edges(body.cycle_loop(f.outer).expect("a cycle loop")).unwrap();
    let surface = body.face_surface(face).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    assert_eq!(
        geom_brep::props::require_iso_rectangle(surface, &outer, band),
        Ok(()),
        "every rim of the slit face is at an extreme; the door cannot see a slit"
    );
    let got = mesh::tessellate(
        &topo::test_support::finished("the body", minted(body), geom_core::Tol::witness()),
        0.05,
        Tol::witness(),
    )
    .map(|_| ());
    assert!(
        matches!(got, Err(TessellateError::TrimLoopOrientation { face: f }) if f != face),
        "{got:?}"
    );
}
