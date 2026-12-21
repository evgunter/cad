---
id: the-wall-images-foot-and-miss-readings-catch-a-logged-undecided-outcome
kind: issue
title: The wall image's foot and miss readings catch a logged undecided outcome
status: open
opened: 2026-12-21
---


`scripts/gates/reader-door-catches.sh` (hold 3, the logged-catch debt,
`work/attempts/a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered.md`)
counts `crates/geom-brep/src/ssi/certify.rs` at 5 on PR 7537's branch
after main was merged in, against 3 on main. The two new catches are the
one image function's readings, which the scanner's wider forms (main's
`f240e9f42f3`) see and the branch's earlier base did not:

- `ssi::certify::off_wall` (certify.rs, the `decide_reported` on
  `ssi_on_locus_foot`): an in-band reading (`Err(_) => None`) is carried
  on as a foot within the band. The foot path (`carrier_image::follow`),
  the entry and `off_at` take it as "not off the wall", and limb 1 later
  reads the same predicate on the image's feet. The escalation stays on
  the node where the question was answered.
- `ssi::certify::image_miss` (the `decide_reported` on
  `CHART_IMAGE_HULL.value`): an undecided reading becomes
  `SsiError::CertificateEscalated`, a refusal the function returns as a
  value rather than an `Err`, so the scanner reads it as caught.

What it needs: `image_miss` hands its refusal out as a propagated `Err`
(behaviour unchanged); `off_wall` either reads through
`geom_core::k_stats::read_in_turn`, or is argued out of the log
(`check_unlogged`, with its row in `docs/predicate-dimension-audit.md`)
as structure the image's certificate decides again at limb 1. Until
then the gate is red on the branch.
