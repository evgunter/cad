---
id: census-a-witness-yields-its-own-decision
kind: unit
title: a boolean witness yields its own Decision, so a site cannot raise another's key
status: open
opened: 2026-12-11
priority: P4
cost: M
design: true
refs: [8965, census-offer-rows-snapshot-retires]
---

From PR 8965 (Q6). The MY5 class: a site raises one decision under another's key (a declared-Tangent witness raised as `Rim`). Final state: the reading or witness that asks the question yields its own `Decision` variant, so a site cannot choose its key. Open: whether every variant has such a witness (all three designers were unsure). Ev, on PR 8965: the type changes of this family need no `[ev]` PR unless the design turns out unclear.
