//! **The impeller's ring is a pattern writer's call, and stands where
//! the hand-written ring stood**: its product digested by bits — the
//! enclosure's volume and every point — against the digest the scene
//! had when its ring was a hand-written `Axis` mate with a slide along
//! the target's `z` (the ring now slides along the mated direction, the
//! hub's `+z` exactly), and read back as a ring.

#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use pncad::document::{CancelToken, EvalOptions, evaluate};
    use pncad::geom_core::Tol;
    use pncad::topo::mass_properties;

    /// The product's enclosure volume's bits and an FNV digest of its
    /// points' bits, sorted.
    fn digest() -> (u64, u64, usize) {
        let tol = Tol::witness();
        let doc = demo_tour::impeller::gallery_document(tol);
        let evaluation = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        )
        .expect("nothing stops the run");
        let product = pncad::document::product(&doc, &evaluation, tol).expect("gathers");
        let mass = mass_properties(
            &demo_tour::booleans::at_rest(&product, tol),
            tol,
            demo_tour::printed(),
        )
        .expect("mass");
        let mut points: Vec<[u64; 3]> = product
            .points()
            .map(|(_, p)| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
            .collect();
        points.sort_unstable();
        let mut h: u64 = 1_469_598_103_934_665_603;
        for w in points.iter().flatten() {
            h ^= *w;
            h = h.wrapping_mul(1_099_511_628_211);
        }
        (mass.enclosure.volume.to_bits(), h, points.len())
    }

    /// *Breaks if* the mated slide along the hub's axis places a blade
    /// anywhere but where the carried `z` slide did, by any bit.
    #[test]
    fn the_impellers_product_is_the_hand_written_rings_bit_for_bit() {
        let tol = Tol::witness();
        let doc = demo_tour::impeller::gallery_document(tol);
        assert!(
            doc.placements().into_iter().any(|p| matches!(
                pncad::pattern::recognise(&doc, p),
                Some(pncad::pattern::Recognised::Circular { .. })
            )),
            "the ring reads back as a ring"
        );
        // Pinned red at main's digest, the same at every ε row, while
        // `work/germ/the-impellers-product-digest-moved-with-a-germ-merge-on-2026-12-02`
        // stays open: one of GERM's merges of 2026-12-02 (PRs 7818, 7999,
        // 8020, 8021, 8022) moved the volume one ulp and the points' digest.
        // Then BOXFINISH PR 10738 read a line's end on a plane by one shared
        // height: 20 of the 108 points (ten at each height, all at one
        // distance from the axis) moved one or two ulp in `x` or `y`, and
        // the volume went back to `WANT`'s bits; the points' digest is a
        // third value. Then nearpoint's PR 11180 read a planar face by its
        // strip, inside the feet of its stored boundary, and not at its
        // edges' mean height: the volume rose one ulp again, and the points
        // held.
        test_utils::pinned_red::row(
            tol.eps(),
            &test_utils::pinned_red::every_row(),
            "the impeller's digest",
            &[
                "the impeller's product moved",
                "left: (4614309978810060333, 8480486460173044205, 108)",
            ],
            || {
                let got = digest();
                assert_eq!(got, WANT, "the impeller's product moved");
            },
        );
    }

    /// The digest at the hand-written ring, which both reviews of PR 6394
    /// measured bit-identical to this one. Re-cut when the extrude's
    /// walls began carrying the sketch frame's turned direction instead
    /// of their placed ends' difference: against that change's merge
    /// base the volume's bits held, and two of the 108 points — one blade
    /// wall's crossing with the hub, at both heights,
    /// `(0.5880219070489814, 0.7984838189723796, z)` — moved one ulp in
    /// `y`.
    const WANT: (u64, u64, usize) = (4_614_309_978_810_060_332, 3_530_927_026_014_514_401, 108);
}
