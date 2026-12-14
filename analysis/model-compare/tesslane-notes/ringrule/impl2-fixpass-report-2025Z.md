TESSLANE ring-rule implementer: the fix pass is PUSHED. Head f4a4370abf0, on top of 1582912748e (the second main merge). Hosted: merge ref passed; CI run 49384382426 and closure 49384382431 are in progress. I will send every job's conclusion when the run ends.

Earlier head 1582912748e, hosted [read]:
- closure tests (outside the gate): passed.
- test (kernel): failed on exactly one row, sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row at eps 1e-12 (main's, as you said). 14947 of 14948 passed in that leg.

ITEMS
1. Loss threshold, pinned from both sides.
- New row the_loss_threshold_reads_no_wrong_sign_and_no_needless_none takes both of the reviewer's polygons through `holds`. The literals match the reviewer's digits: I checked the 30 values by parsing them back.
- [ran] The oracle confirms the first polygon is Clockwise, and the bound check confirms the second is above n·2⁻¹⁵⁴⁴·M².
- The oracle row now also reads 2000 scattered polygons:
  - 1 to 12 points each, each exponent uniform over −1074..=1023, random sign and fraction;
  - a fixed splitmix64 seed, written in the file as a fixture name, since the family is too large to write out;
  - the row takes 0.148 s locally in the ci set, under the 0.25 s bar.
2. EXACT_FLOOR, pinned from the other side too.
- New row just_past_the_span_a_lost_residual_reads_none uses your witness with t = pow2(−962) and e1, e2, e3 the next floats above 1.
- [ran] The oracle reads Some(Clockwise), so the exact area is clockwise; the read is None; the row asserts the polygon is past the span.

MUTATION TABLE [all ran on this code, each restored, the file diffed clean afterwards; the many-times row was excluded for speed]:
| mutation | red rows |
|---|---|
| 4.0 → 1e-100 | the_loss_threshold_… |
| 4.0 → 1e100 | the_loss_threshold_…, every_family_… |
| EXACT_FLOOR −486 | just_past_the_span_a_lost_residual_reads_none |
| EXACT_FLOOR −484 (re-check) | just_inside_the_span_…, every_family_… |

Note: after the table ran I changed the scattered family's seed constant (clippy wanted the hex digits grouped evenly). So the every_family_ entries in the table come from the old seed. The dedicated rows do not depend on the seed.

3. One pow2.
- The private pow2 is gone, and so is the inline from_bits. LOSS_PER_POINT = geom_core::pow2(SCALED_TOP − 1071), and the scaling calls geom_core::pow2 twice.
- The rows import geom_core::pow2.
4. No silent fallback.
- `exponent` is now `libm::frexp(x).1 − 1`. frexp is exact for every positive finite input, subnormals included, so there is no fallible conversion and no default. libm is already geom-brep's dependency.
5. LOSS_PER_POINT comment.
- It now says why |rest| < |top|/2: Grow-Expansion keeps the expansion nonadjacent (Shewchuk, Lemma 12), so the lower components sum to less than half the leading one's lowest set bit, and Compress leaves the leading component the rounded sum. The sum therefore lies in [top/2, 3·top/2].
- The arithmetic: the sign is read where |top| > 4B, which means the sum > 2B, which means the sign is right. |2A| > 7B gives a sum > 6B, then top > 4B, so the sign is read. 7B < n·2⁻¹⁵⁴⁴·M², so this agrees with the doc's 8×.
6. planar.rs flip comment.
- "at the band's edge" is gone. The comment now says the flip is false unless the face's width is near its coordinates' own spacing (its reach × 2⁻⁵²), where the projection's rounding can undo it, and that every such face measured went on to refuse BoundaryBoundsNoRegion.
- That last claim is the reviewer's measurement. I did not re-measure it.
7. Docs.
- Module doc: of_polygon is "exact where its coordinates span at most 2⁹⁶¹, and past that never a wrong sign".
- of_polygon's first sentence: None for a zero area, for a non-finite coordinate, and for the small areas the last sentence names.
- The scaling is "a power-of-two scaling", with each coordinate inside the span scaling "exactly", and the doc says a coordinate scaled below the normal range rounds.
- planar.rs module doc: the refusal list now includes the ring rule (TrimLoopOrientation, region::require_ring_against_outer, before the fill).

RUNS on f4a4370abf0 [ran, local, merged tree]:
- `cargo nextest run --profile ci -p mesh -p geom-brep`: 3412 of 3412 passed, 644 skipped.
- The touched rows (a_ring_outside_its_face_refuses, lift_probes, polygon_orientation*, planar::, trimmed::tests, region::), ci profile, at 1e-6 and 1e-12: 94 of 94 each.
- clippy -p mesh -p geom-brep --all-targets --all-features -D warnings: clean. fmt --check: clean. scripts/run-gates.sh: rc 0.
- check-slow-set-names over a geom-brep+mesh+topo listing: clean. It checks the nextest entry I re-merged, including main's new census_words entry.

Not touched, as you ruled: S2, S3, S5, S6, S7, S8, S9, S13, and the chart-lane fixture.
