---
id: main-red-the-78-degree-node-at-100-escalates-in-place-of-unaccounted-at-1e-12
kind: issue
title: main red: the 78° node at 100 refuses its chain as an escalation at eps 1e-12, where its slow-set row pins Unaccounted
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P2
---

Found by `conic/poly-torus` (PR 9167) when its review asked it to attribute the slow-set rows that are red off the default ε. The row is red on `origin/main` 029b33dc and on `origin/conic/polynomial` 686f5108 alike. That PR's diff does not touch the file.

Command (from a checkout of main):

```
CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p geom-brep --profile ci --ignore-default-filter \
  -E 'test(=pair_section::spline_implicit::node_rows::a_node_is_listed_and_carried_to_at_every_scale)'
```

Panic, at `crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs:985`:

```
the 78° node at 100: refuses its chain at 1e-12: Err(Escalated(Indeterminate { margin: MarginDiag(Enclosure { lo: -348.35069087875013, hi: 260.3027128134271, tag: None, zero: ZeroWord(0) }), terminal_sliver: false, band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("ssi_tube_transversality_straddle") }))
```

The row (`node_rows.rs:981`) pins `SectionError::Unaccounted` for this node at ε 1e-12 ("straddles, as it does on main"). The section now refuses it earlier, as an escalation on `ssi_tube_transversality_straddle`. It is still a refusal, so no answer is lost. Either the pin is stale (re-pin it to the escalation), or something moved the refusal's kind, which would be owed a look. The row's other cases pass. This is the ε 1e-12 sibling of `main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c`, which covers the 1e-6 reds.

- 2026-12-22 — (SECTARMS, `sectarms/spline-node-at-rest`) The row passes at `CAD_TOLERANCE_EPS=1e-12` on main at `cef6ddf28` (48 to 56 s, debug), and the 78° node at 100 is carried there with every arc's chord certifying at rest, which `a_carried_node_arcs_chord_certifies_at_rest` now asks at that ε too. Which merge turned it green was not looked for. Left for GREEN to close.

## Closed (2026-12-24, tracker clean-up): fixed

SECTARMS measured the row passing at 1e-12 on main `cef6ddf28` (2026-12-22; its note is above) and left the closing to GREEN. The two rows on this test close together.
