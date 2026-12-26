---
id: props-cone-region-guards-retire-onto-the-region-arm
kind: issue
title: props' cone and cylinder region guards retire onto tier 3's region arm, and the closed-form lanes say what they compute otherwise
status: open
opened: 2026-10-31
priority: P3
cost: M
refs: [4822, validate-tier3-curved-boundary-containment]
---

## What

By Ev's decision on PR 4822, tier 3 owns "a face's loops bound one
region" on every surface kind, and the closed-form lanes read their loops
as such a boundary rather than half-deciding it. Tier 3's region arm now
refuses a curved face's surface cycle off the face's side of another
(`crates/topo/src/one_region.rs`; rows in
`crates/sweep/tests/one_region_rows.rs`, the cone probes P09, P47 and P49
among them).

So props' own region guards follow, per PR 4822's list:

- the cone's `HolesExceedFace` (`require_cone_holes`,
  `crates/geom-brep/src/props/curved.rs`) and the cylinder's
  (`cylinder_holes`, `require_holes_against`);
- the contractibility, vertex-distinct and once-round guards those lanes
  keep on a hole.

Each retires where the arm covers the class it guards: a hole outside its
face, a hole inside another, a hole whose winding contradicts its role.
What the arm does not read (its residue,
`work/restfront/the-region-arm-is-silent-on-spline-faces-and-off-admits-edges.md`)
keeps its guard until it does.

`cone-holes-outside-their-face-are-subtracted-silently` (merged below) is answered at
tier 3 by the same arm; its lane-side half is this row. Filed by
RESTCURVE's region-arm lane.

Moved from CONEARM to SPIRICARM on 2026-11-20, by `git mv`, when CONEARM merged into SPIRICARM: CONEARM held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one SPIRICARM carries.

## Merged from cone-holes-outside-their-face-are-subtracted-silently and a-cone-face-whose-rings-leave-or-overlap-its-region-measures-silently

Both measured wrong areas from the cone's closed form on faces whose
rings lie outside the outer loop, straddle it or overlap. The lane
decides the holes only in sum (`require_cone_holes`), so a hole wound
right but lying elsewhere is subtracted. Ev's answer (PR 4822, design-fork
log row 122): tier 3 owns "a face's loops bound one region", and

- the cone's guards (`HolesExceedFace`, contractibility, the
  vertex-distinct decide, the once-round bound) retire once the arm covers
  them, never before;
- the closed-form lanes read their loops as such a boundary, and
  **document what they compute otherwise**: an integral over what the
  loops enclose, with multiplicity. That doc is part of this row.

`mass_properties` takes a finished body now, so only the raw doors reach
the lane with such a face.

(2026-12-24) Kept at P3 and not raised to the merged rows' P2: the wrong
answer that they were ranked for is refused at tier 3, and what is left
is the retirement and the docs.
