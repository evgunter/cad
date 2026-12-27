//! **What the maximal-faces gate says of two spline faces on one boundary** is
//! what tier 3 and the merge say of them, each by the one face-pair door.

// census-origin: crates/topo/src/boolean/carrier_pair/verdict_rows.rs (these two
// rows, whose bodies' builders stay with the door's own)
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Point3;

use crate::carrier_pair::{PairVerdict, carrier_pair_decided};
use crate::carrier_pair::{band, cap, over_the_square, tol, two_patches};
use crate::entity::FaceKey;

/// **A spline cap closed by a flat spline stands**: tier 3, the boolean's gate
/// and the merge each pass it as two faces. Red where any refuses the pair whose
/// boundary lies on both patches.
#[test]
fn a_spline_cap_on_a_flat_spline_is_no_merge() {
    let b = band();
    let (mut body, _) = two_patches(&cap(0.1), &over_the_square(1, |_, _| 0.0), [(0.0, 1.0); 2]);
    let found = crate::validate::mergeable_at_rest_errors(&body, b, tol());
    assert_eq!(found, [], "tier 3");
    let operand = super::Operand::A;
    let gate = super::maximal_faces_gate(&body, operand, tol());
    assert!(gate.is_ok(), "the gate: {gate:?}");
    let merged = body.merge_coplanar_faces(tol());
    assert!(
        matches!(&merged, Ok(out) if out.groups.is_empty()),
        "the merge: {merged:?}"
    );
}

/// **A hole hides what its face's patch does in it.** A holed face on a
/// flat patch raised a thousand bands inside the hole alone, a whole flat
/// face under it on another net, and a dome in the hole. The first two
/// agree over both faces and share their outer boundary, on nets with no
/// common basis: undecided at the door, and refused so by tier 3, the
/// boolean's gate and the merge. Red where a point of the patch inside the
/// hole is asked, since the raised part stands off the whole face, which
/// covers it, and that face off the raised part.
#[test]
fn a_patch_raised_in_its_faces_hole_parts_nothing() {
    use crate::merge_faces::MergeCoplanarError as Merge;
    use crate::spline_region::rows::{holed_sheet, rect};
    use geom_core::spline::KnotVector;
    let b = band();
    let raise = 1e3 * b.zero();
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap();
    let control = (0..25)
        .map(|k| {
            let z = if k == 12 { raise } else { 0.0 };
            Point3::new(f64::from(k / 5) * 0.25, f64::from(k % 5) * 0.25, z)
        })
        .collect();
    let raised = geom::NurbsSurface::new(kv(), kv(), control, vec![1.0; 25]).unwrap();
    // From the corner beside the outer one its strut leaves, so that the
    // strut runs on the flat part.
    let hole = [(0.8, 0.8), (0.2, 0.8), (0.2, 0.2), (0.8, 0.2)];
    let (mut body, up) = holed_sheet(&raised, &rect((0.0, 1.0), (0.0, 1.0)), &[&hole]);
    assert_eq!(
        body.faces().count(),
        3,
        "the holed face, its back, its plug"
    );
    assert_eq!(body.get_face(up).unwrap().rings.len(), 1, "one hole");

    // The back meets the holed face at its outer corners, the plug at the
    // hole's.
    let corner = Point3::new(0.0, 0.0, 0.0);
    let at_corner = |f: FaceKey| {
        let mut ends = crate::carrier_pair::face_witnesses(&body, f)
            .into_iter()
            .flatten();
        ends.any(|p| (p - corner).norm() < 1e-3)
    };
    let others: Vec<_> = body.faces().map(|(f, _)| f).filter(|&f| f != up).collect();
    let (backs, plugs): (Vec<_>, Vec<_>) = others.into_iter().partition(|&f| at_corner(f));
    let ([down], [plug]) = (&backs[..], &plugs[..]) else {
        panic!("one of each: {backs:?}, {plugs:?}");
    };
    let (down, plug) = (*down, *plug);
    let dome = {
        let kv = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = (0..9)
            .map(|k| {
                let z = if k == 4 { 0.1 } else { 0.0 };
                Point3::new(
                    0.2 + 0.3 * f64::from(k / 3),
                    0.2 + 0.3 * f64::from(k % 3),
                    z,
                )
            })
            .collect();
        geom::NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap()
    };
    for (face, net, sense) in [
        (
            down,
            over_the_square(1, |_, _| 0.0),
            geom_brep::FaceSense::AGAINST,
        ),
        (plug, dome, geom_brep::FaceSense::ALONG),
    ] {
        let surface = geom::Surface::Nurbs(std::sync::Arc::new(net));
        let new = crate::euler::FaceSurface::New { surface, sense };
        body.set_face_surface_unvouched_for_tests(face, new)
            .unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();

    let read = carrier_pair_decided(&body, up, &body, down, b);
    assert!(
        matches!(
            read,
            Ok(Ok(PairVerdict::NetsUndecided(
                geom_brep::one_net::NetsUndecided::NoBasis
            )))
        ),
        "the door: {read:?}"
    );
    let undecided = |refusal: &Merge| {
        matches!(refusal, Merge::NeighbourNetsUndecided { faces, .. }
            if *faces == [up, down] || *faces == [down, up])
    };
    let found = crate::validate::mergeable_at_rest_errors(&body, b, tol());
    assert!(
        found.len() == 4
            && found.iter().all(|e| matches!(e,
                crate::ValidationError::MergeUndecidedAtRest { refusal, .. } if undecided(refusal))),
        "tier 3, at each outer edge: {found:?}"
    );
    let operand = super::Operand::A;
    let gate = super::maximal_faces_gate(&body, operand, tol());
    assert!(
        matches!(&gate, Err(super::BooleanError::Merge(r)) if undecided(r.error())),
        "the gate: {gate:?}"
    );
    let merged = body.merge_coplanar_faces(tol());
    assert!(
        matches!(&merged, Err(refusal) if undecided(refusal)),
        "the merge: {merged:?}"
    );
}
