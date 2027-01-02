---
id: a-round-face-short-of-its-draft-by-a-hair-is-not-decided
kind: issue
title: topo::least_draft leaves a round face undecided that leans by barely less than was asked over a small part of it
status: open
opened: 2026-12-26
priority: P3
cost: M
---

`topo::least_draft` (`crates/topo/src/least_draft.rs`, `Asked::of_face`)
bounds how far a face falls behind the asked angle from above by the least
lean anywhere on it, over the whole length of its longest steepest line.
From below it takes the part of a line that is short. So a cylinder, a
cone or a torus that passes the asked angle by a hair, over a small part
of it, is `DraftUndecided::Unsettled` though it holds. A plane leans one
way and a sphere has a closed form, so neither is touched, and a cone is
held at its own angle along its axis whatever cuts it.

The least lean itself is loose on some faces too
(`crates/topo/src/lean.rs`, `greatest`): on a cylinder and a cone by how
far an eighth of an edge's cover goes round past the edge, and on a torus
by the chart window, a rectangle about a face that may be cut askew in it.
A sphere's is the face's own support.

It is P3, though DR6's page discloses it: only an angle within a hair of a
face's own is touched, and the angle a wall was drafted by is answered.

## Owed

The shortfall over the part of a steepest line that can lean by less than
was asked, as the sphere's is: on a cylinder and a cone the lean turns on
the way round alone, so that part is a band of azimuths.
