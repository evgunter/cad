---
id: sketch-segment-eval-could-be-exact-at-both-ends
kind: issue
title: SketchSegment::eval could be bit-exact at both ends (a comparison-free blend); it is exact only at s = 0
status: open
opened: 2026-09-26
priority: P2
cost: M
---


Found in #3254's dual review (R1, claim C6); filed on the coordinator's
ruling. Not adopted there.

## What stands

`geom_brep::SketchSegment::eval` (`crates/geom-brep/src/mapped.rs`) is
the a-anchored rotation `a + (R(s·Δθ) − I)·(a − centre)`. At `f64` it
returns `a` bit for bit at `s = 0`, and at `s = 1` it returns `a`
turned by the whole sweep, which misses the stored `b` in the last bits.
R1 measured `eval(1) ≠ b` on 379 of 398 arcs.

#3254's first cut said an exact end at `s = 1` was "not possible" over
`Real`, which has no comparison. That was wrong. The comparison-free
blend

```text
eval(s) = (1 − s)·rot_a(s·Δθ) + s·rot_b((s − 1)·Δθ)
  rot_a(φ) = a + (R(φ) − I)·(a − centre)
  rot_b(φ) = b + (R(φ) − I)·(b − centre)
```

is `a` exactly at `s = 0` and `b` exactly at `s = 1` at `f64`. R1
measured it exact on all 398 of the same arcs.

## Why it was not chosen

- **Interval.** The blend evaluates two rotations and sums their
  enclosures, where the anchored form carries one. The anchored form was
  chosen for its width at the endpoints' scale
  (`geom-brep/tests/arc_eval_anchor.rs`, `review_arceval_r1_probes.rs`).
- **Sym.** The blend builds a second rotation's nodes at every
  certification sample.
- **Endpoint authority** is held by the vertices, and certification
  meters `eval` against the carrier at every sample, `s = 1` included.

## What is owed

Measure the blend's Interval widths against the two anchor rows and its
Sym cost on the m10 pins, then decide.

## 2026-10-02 — not resolved by 5b

5b's boundary change does not touch `eval`: `sweep::skin::segment_curve`
now builds its on-arc control points from `eval`'s own points
(`Arc2::point_from`) and its others from the spoke `a − centre`, so the
NURBS and the certified evaluation describe one circle. The far end is
still `a` turned through the sweep, not `b`, in both. The measurement this
row owes is unchanged.

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILEREST (`work/profilerest/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam (PROFILE, PROFILEREST, PROFILETAIL, PROFILEPROSE; `docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

Moved from PROFILEREST to PROFILE on 2026-11-20, by `git mv`, when PROFILEREST merged into PROFILE: PROFILEREST held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

## A second reader of the far end (2026-12-24, tracker clean-up)

`sweep::skin::segment_curve`'s arc column starts on the stored vertex `a`, but its last control point is `eval`'s end, which is `b` only as far as `eval` is exact there. That was LATHE's `loft-arc-columns-end-on-the-carrier-not-the-vertex`, closed on this row. An exact end here makes the column end on its vertex, so re-baseline the `swept_elbow` export and mesh goldens and the loft digests with it.
