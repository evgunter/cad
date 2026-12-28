---
id: main-red-a-rim-off-by-one-and-a-half-epsilon-refuses-by-its-incidence-now
kind: issue
title: Main red: a rim one and a half epsilon off its partner refuses by its incidence, where the row wants the locus check's escalation
status: open
opened: 2026-12-26
priority: P2
cost: E
---


`pair_section::spline_implicit::rim_rows::a_rim_within_eps_of_its_partner_certifies_on_either_side`
(`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs:581`, slow set) is red at the
default ε. At lean 0.06 and 1.5 ε off it wants
`CertifyError::Escalated { check: CertCheck::PlaneNurbsOnLocus, .. }` and gets

    Err(Incidence(IncidenceRefusal(Undecided { sample: 0, .. margin 1.500000013e-9,
    band (1e-9, 1e-8), predicate geom_brep::SplineChartRead::Foot })))

It passed in the nightly of main at 8ac85a28f1 and is red on a tree made from bc21b6a51d7 (hosted run
51981053308).

**Cause, by reading; neither side of the merge was run.** PR 11579 (merge 37b2fd3dc39, commit
d08c2c054ab), which is between the two, ranks an incidence reading shown in band above the lane's own
escalation (`spline_lane_refusal`, `Judged`). The refusal is still typed and still right: the rim is
1.5 ε off. The row's expectation is what is stale.

**Closes when** the row wants the refusal that the ranking gives, or the ranking is changed and says why.
