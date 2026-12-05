//! **A wedge flush on a block's top, tilted over the two faces: within
//! the band over its own face it rests on the block, and past it every op
//! refuses at its corner's coplanar lump, on its bounds' margin.**
//!
//! `test_support::wedge_on_a_block_top`: a wedge of opening φ cornered on
//! a block's top, its face in the block's top plane tilted about the
//! wedge's edge by `θ = k·ε`, standing on the block (height 1) or sunk
//! 0.5 into it: at 5° with `k ∈ {±1.2, ±2}`, and at φ ∈ {2°, 5°, 20°,
//! 60°, 90°} with `k = ±0.5`.
//!
//! Read over both faces (the consumed extent, topo README C2), the two
//! carriers stand apart in the sliver band: the block's far corners stand
//! off the wedge's plane by more than θ. The glue door reads each face
//! against the other's record over that face alone
//! (`[topo.one-record.kept]`): at `k = ±0.5` the wedge's face reads Zero
//! against the block's record over itself, which holds it, so the pair is
//! glued and every op builds on the block's record. At `|k| ≥ 1.2` the
//! wedge's face reads undecided against the block's record, and the
//! block's top against the wedge's, so the pair is left unglued and every
//! op meets it at the wedge's corner, in `vtxfac`'s coplanar lump, where
//! its bounds lie on the block's plane by `θ·sin φ`, Zero. Carrier
//! identity is the glue door's alone, so the corner refuses on its own
//! reading: `Coincidence(CornerBound)`, the steeper bound's first-order
//! tie, which a smaller tolerance reads off the plane. `offer_rows`'
//! `thin_wedge_in_band_over_its_faces` row executes the offer.
//!
//! `wedge_flush_review_probes.rs` holds the ignored battery over other
//! openings, wedge lengths, blocks and tilts.

#![allow(clippy::expect_used, clippy::panic)]

use geom_brep::{CarrierEqError, PlaneRung};
use geom_core::test_support::upper;
use geom_core::{Band, SizedPass, Tol};
use topo::test_support::{face_facing, finished, wedge_on_a_block_top};
use topo::{BooleanDecision, BooleanError, Coincide, DeclarationRead};

#[test]
fn a_wedge_tilted_over_a_block_top_rests_on_it_or_refuses_every_op_on_its_bounds_margin() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    // (opening, k): the tilt in band at the arm, and inside the zero band
    // there at every opening.
    let tilts = [1.2, -1.2, 2.0, -2.0].map(|k| (5.0, k)).into_iter().chain(
        [2.0, 5.0, 20.0, 60.0, 90.0]
            .into_iter()
            .flat_map(|opening| [(opening, 0.5), (opening, -0.5)]),
    );
    // (pose, height, depth, the wedge face's facing)
    let poses = [("standing", 1.0, 0.0, -1.0), ("sunk", 0.5, 0.5, 1.0)];
    for ((opening, k), (pose, height, depth, facing)) in
        tilts.flat_map(|tilt| poses.map(|pose| (tilt, pose)))
    {
        let phi = f64::to_radians(opening);
        let theta = k * band.zero();
        let (block, tool) = wedge_on_a_block_top(opening, theta, height, depth, tol);
        let (block, tool) = (finished("block", block, tol), finished("tool", tool, tol));
        let label = format!("{pose} at {opening}°, θ = {k}ε");
        let glue = topo::flush_pair_relation(
            &block,
            face_facing(&block, 1.0),
            &tool,
            face_facing(&tool, facing),
            band,
        );
        // The pair door's carrier reading, over the two faces, is in band
        // at every tilt here: where the tilt is inside the zero band at the
        // arm the glue door's rule still holds the pair (each face read
        // against the other's record over itself) and the op builds;
        // past it the corner refuses on its own reading, never on the
        // door's.
        assert!(
            matches!(
                glue,
                Ok(Err(CarrierEqError::Escalated {
                    rung: PlaneRung::Parallel,
                    ..
                }))
            ),
            "{label}: the glue door reads the pair's tilt in band: {glue:?}"
        );
        let bounds = theta.abs() * phi.sin();
        let ops = [
            ("A ∪ B", topo::union(&block, &tool, tol)),
            ("B ∪ A", topo::union(&tool, &block, tol)),
            ("A ∩ B", topo::intersect(&block, &tool, tol)),
            ("B ∩ A", topo::intersect(&tool, &block, tol)),
            ("A ∖ B", topo::subtract(&block, &tool, tol)),
            ("B ∖ A", topo::subtract(&tool, &block, tol)),
        ];
        if k.abs() < 1.0 {
            // Certified volumes, per op, against the closed forms: the
            // block is 18, the standing wedge sin φ on the block's top, the
            // sunk one half in the block.
            let s = phi.sin();
            let (union, inter, a_less, b_less) = if pose == "standing" {
                (18.0 + s, 0.0, 18.0, s)
            } else {
                (18.0, 0.5 * s, 18.0 - 0.5 * s, 0.0)
            };
            let want = [union, union, inter, inter, a_less, b_less];
            for ((op, out), want) in ops.into_iter().zip(want) {
                let got = match out {
                    Ok(topo::BooleanResult::Body(bb)) => {
                        topo::validate_geometric(&bb.body, tol)
                            .unwrap_or_else(|e| panic!("{label}, {op}: tier 3: {e:?}"));
                        if pose == "sunk" && op.contains('∪') {
                            top_on_the_blocks_record(&label, op, &bb.body, &block);
                        }
                        topo::test_support::volume_at(op, &bb.body, tol, tol.eps()).volume
                    }
                    Ok(_) => 0.0,
                    Err(e) => panic!("{label}, {op}: the wedge rests on the block: {e:?}"),
                };
                assert!(
                    (got - want).abs() <= 1e-6_f64.max(10.0 * tol.eps()) * (18.0 + s),
                    "{label}, {op}: volume {got}, the closed form {want}"
                );
            }
            continue;
        }
        for (op, out) in ops {
            let Err(BooleanError::Escalated {
                decision: BooleanDecision::Coincidence(Coincide::CornerBound, DeclarationRead::Moot),
                diag,
            }) = out
            else {
                panic!("{label}, {op}: refuses on the corner's own reading: {out:?}");
            };
            assert_eq!(
                diag.predicate,
                Some("bool_chord_side"),
                "{label}, {op}: the steeper bound's first-order tie"
            );
            // A Zero rejected by the gate either definite side passes.
            assert_eq!(
                diag.margin.rejected_sign(),
                Some(geom_core::Sign::Zero),
                "{label}, {op}: a Zero tie"
            );
            assert_eq!(
                diag.margin.rejected_passing(),
                Some(SizedPass::NonZero),
                "{label}, {op}: either side passes: {:?}",
                diag.margin
            );
            // The far vertex's coordinates round at the block's few metres,
            // which at ε 1e-12 is a part in a hundred of the smallest rise.
            let m = upper(diag.margin).abs();
            assert!(
                (m - bounds).abs() <= 1e-3 * bounds + 1e-15,
                "{label}, {op}: quotes the bound's margin {bounds}, got {m}"
            );
        }
    }
}

/// **A sunk wedge's union leaves the block's top on the block's record,
/// in either order**: the wedge's face flush with the block's top faces
/// the same way, and the glue door holds the pair. Where the wedge is
/// written first its record is the first candidate, but the block's top,
/// 4.5 deep, reads the wedge's tilt in band over itself, so that
/// candidate is passed over; the block's record holds, the wedge's face
/// reading Zero against it. Read by value: the result's arena numbers
/// records its own way, so its faces on the top plane carry the block's
/// level description.
fn top_on_the_blocks_record(
    label: &str,
    op: &str,
    out: &topo::Body<f64>,
    block: &topo::AtRestBody<f64>,
) {
    let first = block;
    let up = |body: &topo::Body<f64>| -> Vec<[f64; 3]> {
        let mut out: Vec<[f64; 3]> = Vec::new();
        for (f, face) in body.faces() {
            let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(f) else {
                continue;
            };
            let n = frame.axis();
            let outward = if face.sense { n.z } else { -n.z };
            let n = [n.x, n.y, n.z];
            if outward > 0.9 && (frame.origin().z - 1.0).abs() < 0.25 && !out.contains(&n) {
                out.push(n);
            }
        }
        out
    };
    let kept = up(first);
    assert_eq!(
        kept.len(),
        1,
        "{label}, {op}: the block has one top record: {kept:?}"
    );
    assert_eq!(
        up(out),
        kept,
        "{label}, {op}: the result's top carries the block's top description"
    );
}
