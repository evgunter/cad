---
id: classify-arms-spell-their-ending-and-standing-twice
kind: issue
title: about 61 classify_* arms pair a literal ending (DEFECT, NOT_YET_ENDING) with a literal or foreign standing, two spellings of one decision where End::Defect / End::NotYet would be one
status: open
opened: 2026-12-09
priority: P3
cost: M
---


Filed 2026-12-09 by the EMBEDCORNER gate-standing lane, from R1's re-review of PR 8269 (m3 and S2, `review/gate-standing-fix.md` on `embedcorner/review-gate-standing-fix` at `579b3e941e`).

## Finding

`classify_certify`, `classify_pcurve`, `classify_offset_fit`, `classify_contain` and `classify_mass_props` (`crates/topo/src/validate.rs:3646-4900`), and likewise `classify_census_cause` and `classify_chart_region`, return `(why, words, standing)` tuples. About 61 arms spell the words and the standing separately:
- 30 spell `DEFECT … Err(Aborts)`;
- 18 spell `NOT_YET_ENDING … Ok(Refusal::Limit)`;
- 13 in `classify_mass_props` spell `DEFECT` beside `source.refusal()`, `PropsError`'s ladder table: two sources for one arm, so a re-class of the ladder table would leave the words behind.

`P::SeamRegionCoverUnresolved` there pairs the band-forming words `TOLERANCE` with `Ok(Refusal::InBand)`; neither half fits an in-band half-sphere threshold.

PR 8269's exact agreement row (`finish::standing_tests::a_finding_stands_as_its_ending_reads`, which compares each sample's ending class with its standing's recourse class) guards their agreement meanwhile.

## Fix

Each arm returns one `geom_brep::recourse::End` (`End::Defect`, `End::NotYet(arm)`, or the decision's own), rendered for the words and read for the standing, as the other arms of `ValidationError::refusal` do; `classify_mass_props` reads `PropsError`'s own `End`, not its ladder table.
