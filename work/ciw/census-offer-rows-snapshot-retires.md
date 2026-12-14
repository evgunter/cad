---
id: census-offer-rows-snapshot-retires
kind: unit
title: the offer_rows site snapshot is retired
status: open
opened: 2026-12-11
priority: P4
cost: E
refs: [8965]
---

Ev approved on PR 8965 (Q6, 2026-12-11). Delete `SITES` and `every_site_names_the_decision_it_raises` from `crates/topo/src/boolean/offer_rows.rs`: each row restates the source line that names its `Decision` variant, so a key swap shows in the diff as it does in the snapshot. The per-decision executed census stays. The fix that closes the class is `census-a-witness-yields-its-own-decision`.
