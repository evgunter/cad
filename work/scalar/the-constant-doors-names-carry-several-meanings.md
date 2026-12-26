---
id: the-constant-doors-names-carry-several-meanings
kind: issue
title: station, fixture, share and Share name several things each
status: open
opened: 2026-12-04
priority: P3
cost: M
---


P2, design (naming). Found by the reviews of PR 8169.

- `station`: `geom_core::Real::station` (`i` of `n` along a span),
  `geom_brep::SubRange::station` and `MappedCurve::at_station` (the same
  on a range), a path sweep's station (a section's place on the path,
  `sweep::skin`), `dihedral`/`edge_wedge`'s `at_station` (an
  escalation's sample index) and a certificate's `held_station`.
- `fixture`: `geom_core::test_support::fixture` (the door a test's
  number enters by) beside the fixtures every `test_support` module
  builds (bodies, loops).
- `share`: `geom_core::Share` (a rounded quotient of two integers that
  `f64` structure holds) beside `sweep::skin`'s chord-length "shares"
  (a section's part of a path's length, computed at `T`).
- `Share` beside `editor_core::Ratio`, an authored quantity's kind.

No wrong answer follows from any of them; a reader meets one word for
several things. What it needs: names chosen together, in one rename
commit.
