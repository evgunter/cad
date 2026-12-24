---
id: a-pull-is-named-for-a-body-with-no-flat-face-that-faces-it
kind: issue
title: A pull direction cannot be named for a body with no flat face that faces it
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`GeomPred::FaceLean` takes its pull as the outward normal of one of the
body's own planar faces (`docs/SELECT-DESIGN.md` §1, GS-Q6). A body with
no flat face square to the pull has nothing to name: a turned part with a
domed end pulled along its axis, or a part whose flats are all walls.

## Owed

A pull read off the body another way. GS-Q6 wants a direction of the
body's own and never a world vector, so the axis of one of its turned
faces is the likely answer, with the end of the axis meant said by
something of the body too. Which spelling is a design choice, and
SELECT-DESIGN's to state.
