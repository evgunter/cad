---
id: main-red-a-prism-moved-off-the-line-builds-no-vertex-at-meet-at-1e-6
kind: issue
title: Main red at ε 1e-6: three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order builds a union with no vertex at MEET
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [a-fold-of-prisms-on-one-contact-line-leaves-a-vertex-on-edge-unrecorded-in-its-union]
---



Found by SCALAR's lane for PR 9225 (a stretched line keeps its general image), which does not touch the test or its subject. It was first met at that PR's merge base `a5b01a29e3`, then measured on `origin/main` at `3db76965f` (the 9225 merge), 2026-12-14.

**Command:** `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p topo --test all --no-fail-fast --no-capture -E 'test(=three_solids_on_one_line::a_prism_moved_off_the_line_builds_or_escalates_typed_in_every_member_order)'`

**Result:**
- At ε 1e-6 it fails in 52 s.
- At 1e-9 and 1e-12 it passes, in 114 s and 111 s.

**The failure** (`crates/topo/tests/three_solids_on_one_line.rs:502`):

```
assertion `left == right` failed: three prisms and the plate, one moved 0.5ε, member order [3, 1, 2, 0]: vertices at MEET
  left: 0
 right: 1
```

- The case: three prisms and the plate, one prism moved 0.5ε off the line, member order `[3, 1, 2, 0]`.
- Before the assertion, the union passes its counts, tier 3 and tier 3′, its volume within slack, and `corners_disjoint`. So the body builds and validates; only the vertex the `if plate` block expects at `MEET` is missing, or stands off it by more than the test's `at()` absorbs.
- This was the first failing case. Later member orders and cases were not reached, since nextest stops at the first panic.
- Whether the red at `a5b01a29e3` failed on the same assertion is not known.

**Not known:**
- when it turned red;
- whether `at()`'s rounding or the build moved;
- whether it is the same cause as `a-fold-of-prisms-on-one-contact-line-leaves-a-vertex-on-edge-unrecorded-in-its-union` (P2, HELDRECORDS). That row names this test among a fold's fixtures whose union holds an unrecorded vertex on an edge.

No bisect was run.

## Merged from `main-red-a-prism-moved-half-a-band-off-the-line-leaves-no-vertex-at-meet-at-1e-6`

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
