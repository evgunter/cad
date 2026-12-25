---
id: main-red-two-gates-flag-a-marker-in-the-census
kind: issue
title: Main is red on two gates: a question mark in census.rs has no marker, and one in census/curved.rs is stale
status: open
opened: 2026-12-25
priority: P1
---


Read on main a879338041 (2026-12-25), and on BOXFINISH's branch
`boxfinish/a-square-hole-that-slides-certifies-once-cut`, which touches neither
file:

- `scripts/gates/escalation-question-marks.sh`: `crates/topo/src/census.rs`
  (line 16070 there), "a ? in a search loop, on a callee reading the band", with
  no marker.
- `scripts/gates/reader-door-catches.sh`: `crates/topo/src/census/curved.rs`
  (line 158 there), a stale `// reader_door: refusal` marker.

Which merge brought them was not looked for. (BOXFINISH)
