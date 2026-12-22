---
id: main-red-the-north-star-audit-cannot-name-a-tour-stop-in-assembly-rs
kind: issue
title: Main red: pncad's the_north_star_audit_has_a_row_for_every_tour_stop cannot resolve a Stop name passed as a parameter in the tour's assembly.rs
status: open
opened: 2026-12-22
priority: P2
cost: E
refs: [9740]
---

`pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`
(`crates/pncad/tests/all.rs`) is red in the closure tests of two PRs that
touch no demo: PR 9751 (run 50989430470) and `sectcone/crossing-node`. It
reports

> the tour builds 1 `Stop` value(s) this scan cannot resolve to a name …
> assembly.rs: `name: &'static str` in a parameter list with no named owner

Inferred, not bisected: `demos/tour/src/assembly.rs` last moved with
PR 9740 (the tour's document scenes). The scan has to learn the new form,
or the stop has to be named where it is built.
