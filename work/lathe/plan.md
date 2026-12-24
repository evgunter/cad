# LATHE — the plan

what extrude and revolve build, and the readings they refuse by

Opened 2026-10-31 by CARVE's fourth priority-seam cut (`work/README.md`,
Track size). CARVETAIL merged in on 2026-11-02
(`docs/doc-ledger/carvetail-leaves-the-tracker.md`), CARVE's last parked
rows on 2026-11-03 (`docs/doc-ledger/carve-leaves-the-tracker.md`), and
STRUT's extrusion rows on 2026-12-23
(`docs/doc-ledger/strut-leaves-the-tracker.md`).

The rows, with their bands and costs, are the files beside this one;
`python3 scripts/work.py status --program lathe` lists them.

## Order

**Leaning extrusions come first**, since a leaning extrusion is a normal
verb that nobody can author (P0). There are three parts:

1. an all-line profile along any lean, in the kernel
   (`an-extrusion-along-a-tilted-direction-refuses`, its first half);
2. the lean in a document, in Python and in the viewer, as two slides
   (`a-document-cannot-extrude-along-a-tilted-direction`). It stacks on
   the first;
3. the wall of an arc leg along a lean, which is the elliptic cylinder
   that PR 10337 asks Ev about. It closes
   `extrude-arc-walls-are-ruled-in-n-not-w`, and is built after OVOID's
   ellipse segment, whose extrusion mints the same wall.

**The creasing loft** (`a-lofts-refined-arc-sub-walls-crease-between-their-sections`)
goes to Ev once the probe on `lathe/loft-probe` has measured the wall that
its designers agreed on. `loft-arc-columns-end-on-the-carrier-not-the-vertex`
and `loft-corresponds-sections-by-segment-not-by-run` touch the same walls
and follow it.

**The tier-3 side reading**
(`tier3-lane-side-reading-costs-a-second-per-transversal-body`) is
independent of the rest.

`sweep-dihedral-readers-drop-the-arm-rung` and
`a-smooth-joint-whose-walls-part-in-band-refuses-sliver-join` read the same
dihedral arms at the same sites, and the second carries a design question.
The refusal-text rows (the shape guard, the tube's word budget, the
revolve angle's recourse) can run together.

## Waiting on another track

- `self-overlapping-spines-build-and-validate` (P0), on EMBEDGATE's
  `the-at-rest-gate-certifies-embedding`. The certificate's door shape is in
  the row's "Measured" section: one helper after `assemble`,
  `SelfIntersecting` for a verified violation and `EmbeddingUncertified` for
  an engine refusal, the fold's Zero arm kept before the skin, and inside
  derived from slab 0's sign. It also inherits what PR 6141's clearance
  leaves to it (the row's evidence sections). The pinned-corner door
  (`crates/sweep/src/loft/stacking.rs`) is where the fold's retiring arms
  go. `loft-between-opposite-turning-joints-reverses-a-seam-between-stations`
  waits on this one.
- `the-tours-die-with-a-pip-run-into-its-neighbour-refuses-its-fold-at-member-five-since-7414`
  (P1), on ORBIT's
  `a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune`.

## Review posture

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch.
