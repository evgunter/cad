---
id: a-selection-asks-for-at-least-a-given-draft-angle
kind: issue
title: A selection cannot ask for the walls with at least a given draft angle
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`GeomPred::FaceLean` answers which way a face leans and no magnitude. A
moulder's rule is "at least one degree on every wall", so the walls that
have some draft and too little cannot be selected: they answer `With`,
among the walls that are well drafted.

## Owed

A selection by the least draft on a face against a stated angle, decided
on a length as the lean is (`docs/SELECT-DESIGN.md` §1, "It is decided on
how far the face runs"), so that a short wall and a tall one are each
held to what the angle moves on them. `topo::query::face_lean` bounds the
run, which is the displacement of a zero draft, so the reading wanted is
the run against the pull tilted by the angle, or a bound on the least
sine over the face: that choice is the design's.
