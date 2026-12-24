---
id: main-red-a-prism-moved-half-a-band-off-the-line-leaves-no-vertex-at-meet-at-1e-6
kind: issue
title: main red: three prisms and the plate, one moved 0.5 eps off the line, leave no vertex at MEET in member order [3, 1, 2, 0] at eps 1e-6
status: closed
opened: 2026-12-14
closed: 2026-12-24
priority: P2
---

Found by `conic/poly-torus` (PR 9167) running the whole slow set at three ε for its review. The row is red on `origin/main` df8b29aa and on `origin/conic/polynomial` c49c08cc alike; that PR's diff does not touch it.

Command (from a checkout of main):

```
CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p geom-brep -p topo --profile ci --ignore-default-filter \
  -E 'test(=three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order)'
```

Panic, at `crates/topo/tests/three_solids_on_one_line.rs:502`:

```
assertion `left == right` failed: three prisms and the plate, one moved 0.5ε, member order [3, 1, 2, 0]: vertices at MEET
left: 0
right: 1
```

It passed at the default ε in that PR's slow run. Related rows that name this test for other findings: `work/heldrecords/a-fold-of-prisms-on-one-contact-line-leaves-a-vertex-on-edge-unrecorded-in-its-union.md`, `work/atrest/a-boolean-value-glue-into-one-vertex-records-no-coincidence.md`.

## Closed (2026-12-24, tracker clean-up): merged into `main-red-a-prism-moved-off-the-line-builds-no-vertex-at-meet-at-1e-6`

The same work: one lane would do both in one change. Its text is carried there.
