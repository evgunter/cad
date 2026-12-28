---
id: a-near-equal-pairs-union-escalates-on-another-question-than-its-row-names
kind: issue
title: A slow row on a near-equal pair's union is red on main: it escalates as PierceOnFace, not Containment
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`crossing_equal_rods::a_pair_equal_to_within_the_band_escalates_on_the_partner_wall`
(`crates/sweep/tests/crossing_equal_rods.rs`) fails at ε 1e-9, on its second pose,
"seams across the planes". It is in the slow set, so a PR's gate does not run it
unless the diff edits it.

The union refuses there with an in-band reading, as the row asks, of the same
predicate (`topo::FaceNormalRead::OnChart`, margin −1.66e-9 between 1e-9 and 1e-8).
The question it names is `BooleanDecision::PierceOnFace`, and the row asks for
`BooleanDecision::Containment`.

Seen on `shell/marched-branch-shown` at 8839a6e5f5, whose diff to main is in the
offset doors alone, and with the same margin on `shell/section-once-per-pair`. It
passed at 1e-9 on an earlier head of `shell/marched-branch-shown`, so a merge of main
brought it. Which one has not been looked for.

What would close it: whether a piercing point off the partner wall is now rightly
asked first, and then the row naming either question, or the order put back.
