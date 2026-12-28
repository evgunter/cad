---
id: an-elliptic-cylinder-face-is-not-read-by-the-embedding-or-clearance
kind: issue
title: The embedding certificate and the clearance do not read an elliptic cylinder's face
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`topo::injective`'s `by_kind` (`crates/topo/src/injective.rs`) and
`clearance`'s region reader (`crates/topo/src/clearance.rs`) refuse an
elliptic cylinder's face as unsupported, and `chart_region` answers
`ArmUnbounded` for a pair of them. So a body with such a wall passes its
tiers at `f64` but has no embedding certificate and no clearance. (Two solids
that such a wall parts may not pass theirs:
`a-rod-cut-in-two-by-a-thin-leaned-post-does-not-pass-validation`.)

The wall is a round cylinder stretched along an axis of its section, so
whether two of its faces meet, and where a chart line runs, are the round
wall's facts. Its distances are not: a bound taken on the stretched wall is
scaled by the ratio of the semi-axes on the side that keeps it a bound.

`census`'s and `cover`'s readings that lean on the rulings alone do take the
kind.
