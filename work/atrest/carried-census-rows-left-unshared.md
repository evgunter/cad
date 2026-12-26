---
id: carried-census-rows-left-unshared
kind: issue
title: Two review findings on the carried census rows: no one carried-row type, and an overlap that has no sentence
status: open
opened: 2026-10-19
priority: P3
cost: M
refs: [5810, 5325]
---

Left untaken by the two reviews of PR 5325
(`docs/dual-review-log/rows/PR-5325.md`). The two others they raised are
gone: the solids of a finding have one reading in topo
(`census_finding_solids`), and the seam's per-pair boolean that ignored
cancel (`seam_verdict`) no longer exists.

1. **One carried-row type.** `CarriedInterference`,
   `CarriedAtRestFinding` and `CarriedCoincidence`
   (`crates/editor-core/src/checks/at_rest/carried.rs`) are each a route
   and a payload. `carried_row!` shares their `same_row`, and
   `crates/pncad-py/src/py/assembly.rs` still writes the same
   `through`/`of`/`via` getters once per class. A generic `Carried<X>`,
   with one Python route mixin, would remove the repeat.
2. **A carried overlap has no sentence.** `CarriedInterference` and
   `InterferenceFinding` have no `Say` or `Display` in Rust and no
   `__str__` in Python, where `CarriedAtRestFinding` has one.
