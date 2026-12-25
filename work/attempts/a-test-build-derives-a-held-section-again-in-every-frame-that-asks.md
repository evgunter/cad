---
id: a-test-build-derives-a-held-section-again-in-every-frame-that-asks
kind: issue
title: A test build derives a held section again in every frame that asks, and a marched one costs a slow row an hour
status: open
opened: 2026-12-25
priority: P1
---

`topo`'s `Kept::get` (`crates/topo/src/kept_reading.rs`) hands each later ask to
`replay_or_derive`, whose test builds derive the value again and compare. An ask
is checked once in each decision frame, and a Boolean opens one for each pair of
faces, germ or attempt that asks. Where the value is a marched section, each check
is a whole march. Release builds carry no check, and replay the record.

**What it costs.** `sweep`
`verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly`
at the default ε, on `attempts/kept-deferred` at `9d92253f0a`: stopped after 80
minutes with no end and no panic. Earlier it took 75 s hosted (run 45594701363,
2026-11-25) and 216 s in a local debug run. Four stacks taken 20 s apart
were each in `march_cylinder_cylinder` or its caller under `replay_or_derive`,
asked for by `join::germ_section` three times and `join::carried_component` once.
Before PR 10503 the section table held these in plain cells and checked nothing,
so this is that merge's. PR 11105 names two donuts slowed in the same way.

Not measured: how much of the slow set's time this is, and whether anything else
slowed the row since November.

## Done

A held reading is checked against a derivation once, as a locus certificate is
(`proved_again` in `crates/geom-brep/src/locus_certificate.rs`), and later asks
replay its record. The row above ends in about its old time, and a planted
difference between the held value and the derived one is still red. What once gives
up is a derivation that differs only from its second ask on: each `Kept` has one
site that derives it, so say why that is enough, or keep the check where it is cheap.

