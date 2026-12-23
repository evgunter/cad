---
id: main-red-the-must-carry-row-counts-samples-the-contact-reader-now-adds
kind: issue
title: main red: must_carry_rule::the_rule_meters_the_schedules_interior_stations_in_lane_or_out counts 21 samples where the contact reader now records 24
status: open
opened: 2026-12-23
priority: P1
cost: E
---

Found while verifying PR 10180, 2026-12-23. Red on main itself
(567b660a3a) at ε 1e-9, on each of four runs.

`crates/sweep/tests/must_carry_rule.rs:944` pins the smooth out-of-lane
pair at (7, 21): seven second-order samples, 21 in all. It now reads
(7, 24). The seven arms, seven wedges and seven second-order readings are
all there. The three more are one `contact_touch` and two
`contact_ruling_apex`, the contact reader's
(`crates/geom-brep/src/contact.rs`), so either the rule now asks that
reader on its way, or the reader records where it did not. Which merge
brought them was not looked for.

Repro: `CAD_TOLERANCE_EPS=1e-9 cargo nextest run -p sweep --all-features --test all -E 'test(=must_carry_rule::the_rule_meters_the_schedules_interior_stations_in_lane_or_out)'`.

## Done when

The three samples are named as meant, and the row says so, or they are
gone and the row passes as it stands.
