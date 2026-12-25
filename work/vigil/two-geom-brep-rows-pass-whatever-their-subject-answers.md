---
id: two-geom-brep-rows-pass-whatever-their-subject-answers
kind: issue
title: Two geom-brep rows stay green when their subject refuses everything: the C3 envelope row never counts a certificate, and the three-ulp patch row only prints
status: open
opened: 2026-12-25
priority: P3
cost: E
---


Found by reading (2026-12-25). Nothing was run, so how the rows' subjects
answer today is not known.

**The C3 envelope row.** `c3_body`
(`crates/geom-brep/tests/interior_iso_review.rs:444`, run by
`r1_c3_slack_soundness_f64` and `r1_c3_slack_soundness_interval`) claims
that wherever the door certifies, `envelope ≥ residual`. Both of its loops
assert only inside `if let Ok(c) = certify_line…` (lines 457 and 470) and
neither counts what certified. If `PcurveCache::certify` came to refuse
all seven poses, both tests would pass having compared nothing. The second
loop states that a refusal is allowed ("certified or not, never unsound").
The first loop's comment speaks of the boundary route's slack meeting the
residual "with nothing to spare", which is a claim about a pose that
certifies.

*Fix:* run it once, see which `δ` of `[1e-9, 1e-7, 3e-6, 1e-4]` certify in
each lane, and assert that those do. The count depends on the ε band that
the row runs at, so derive it from the band, not from a literal.

**The three-ulp patch row.** `a_three_ulp_span_against_a_four_ulp_one`
(`crates/geom-brep/tests/review_6092_delta_probes.rs:158`) prints what
`nurbs_patch_face_rounds` answers for four patches and asserts nothing, so
it goes red only on a panic. Its doc comment says so ("whatever it
answers, … printed").

*Fix:* the four-ulp control is there to be compared with. Where both
answer, assert that their flux and area enclosures overlap, once a run has
shown that they do and that the three-ulp patch is expected to answer.
