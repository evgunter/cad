---
id: census-source-reading-tests-leave-the-slow-set
kind: unit
title: every source-reading census test becomes a gate or a lint, out of the slow set
status: open
opened: 2026-12-11
priority: P4
cost: M
refs: [8965]
---

From PR 8965 (the census rule: a source-reading check is a gate or a clippy lint, never a slow-set test — the slow set runs a test only on PRs that edit its file, so the PR that adds a site never runs it). Each census test still in `.config/nextest.toml`'s slow set after its table conversion (`certified_endpoint_census`, `bounds_census`, `face_normal`'s fold ban, the recourse rosters, `node_standing`, `review_m1_pr5_internal`, `lift_agreement_rows`, `on_carrier/rows`, `prose_census`, `sym_rule_f_rows`) either goes with its type change or moves to `scripts/gates/`.
