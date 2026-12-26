---
id: two-bodies-outside-a-document-have-no-clearance-door
kind: issue
title: Two kernel bodies have no plain clearance door: the sweep takes windows, budgets and a verifier, and min_separation answers 0 below for coaxial walls
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by DEMOS' scene on an imported part (`demos/tour/src/bearingplate.rs`).

A person who has made a part to fit another asks whether the two clear each
other by a stated gap. In a document that is one clearance assertion. An
imported body cannot be in a document
(`work/export/a-document-cannot-hold-an-imported-body.md`), so the scene asks
it of two bodies through `pncad::topo::clearance`, and has two ways to:

- **`Sweep::run`** decides it, and at once. But the caller writes the windows
  of both sides, the budgets (the only named set is `Budgets::MIN_SEPARATION`,
  the other door's) and a verifier closure, to ask a yes-or-no question:
  `spigot_clears`, some 20 lines.
- **`min_separation`** takes two sides and a band, and is the shape a caller
  wants. On a spigot 0.1 mm under its bore, coaxial and radius 15.9 mm in
  16 mm, it answers a lower end of 0:

  | pairs | bracket (mm) | time |
  |---|---|---|
  | 512 (shipped) | [0, 0.1179] | 0.01 s |
  | 8192 | [0, 0.1012] | 0.1 s |
  | 65536 | [0, 0.10008] | 1.2 s |

  On the same walls the sweep holds at least 0.1 mm and refutes 0.11 mm, in
  under 10 ms. `min-separation-floors-by-boxes-not-directions` was closed as
  not wanted because only tests call the door. This is a caller that is not a
  test, and it could not use it.

**Done when** two finished bodies (or faces of them) and a gap answer a
verdict in one call, with the shipped budgets and the witness verified inside,
as a clearance assertion's does, and the scene uses it. If an imported part can
stand in a document first, the scene asks a clearance assertion instead, and
this row is only about callers that hold bodies.
