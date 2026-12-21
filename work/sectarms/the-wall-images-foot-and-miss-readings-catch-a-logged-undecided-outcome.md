---
id: the-wall-images-foot-and-miss-readings-catch-a-logged-undecided-outcome
kind: issue
title: The wall image's foot and miss readings catch a logged undecided outcome
status: closed
opened: 2026-12-21
closed: 2026-12-21
pr: 7537
branch: sectarms/one-image-function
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

**Closed in PR 7537's fifth fix pass.** Both readings take
`k_stats::check_unlogged` at `f64`, each under a name of its own
(`ssi_wall_image_miss`, `ssi_wall_image_off_wall`) and not the
certificate's, with a ledger row each in
`docs/predicate-dimension-audit.md`: F56 (`image_miss`, F21's shape: it
names a refusal already made) and F57 (`off_wall`, a steering read
limb 1 decides again). The gate is green; the row
`ssi::certify::tests::a_wall_images_miss_and_standoff_readings_are_off_the_log`
holds both off the log. The `from_computed` sites went with the lift
into `T`.
