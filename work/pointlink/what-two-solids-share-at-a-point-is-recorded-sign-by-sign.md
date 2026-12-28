---
id: what-two-solids-share-at-a-point-is-recorded-sign-by-sign
kind: issue
title: What two solids share at a point is recorded as signs against planes, and not as one answer for each pair of cells
status: parked
opened: 2026-12-27
priority: P1
cost: H
blocked_on: [a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations, a-corner-is-divided-by-a-direction-that-the-kernel-draws]
---

Where two solids meet at a point, the record holds an edge's side of a face's
*plane*, one sign at a time, wherever that face is about the point. Such a sign
may turn over inside a box while what the two solids share there does not
change, and the box is then refused as one whose members differ.

The design is decided: `probe/briefs/design/what-a-point-holds-decision.md` on
`boxfinish/briefs` at 606c565d19e, with the two designers' reports beside it.

**What to do** (its step 6): the record holds one answer for each pair of
cells: a face's arc against a face's arc, an edge against a face's arc, an edge
against the material. The signs under it, and whether a corner is over half a
turn, are its route (ERROR-DESIGN E6). What it certifies today is not false;
it refuses more than it has to.

**Done when** a box over which only the sign against a plane turns, the face
being elsewhere, certifies, and a drawn search finds no box whose record
differs from a member's with nothing open.
