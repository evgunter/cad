---
id: step-import-reads-area-signs-raw-outside-decide
kind: issue
title: step-import reads two area quantities' signs raw, outside Decide: infer_outer's shoelace orientation check and the NURBS-net plane recogniser's Newell alignment
status: closed
opened: 2026-10-25
closed: 2026-12-24
priority: P3
cost: E
---

Found by PRED's S18 sweep (the step-export shell-role pickup, branch
`pred/s18-step-export-volume`), which looked in step-export and
step-import for a volume's or an area's sign read as a raw `f64`
comparison rather than through `Decide`.

## The two sites

- `crates/step-import/src/chart.rs`, `infer_outer`: each ring's
  chart polygon carries a shoelace area (`signed_area`, a local
  helper), and the "independent orientation signal" reads it raw —
  `candidate.area == 0.0 || other.area == 0.0 ||
  candidate.area.is_sign_positive() == other.area.is_sign_positive()`
  refuses `OuternessRefusal::OrientationContradicts`. The containment
  probe before it is band-guarded (`boundary_distance <= tol` refuses
  `UndecidableAtEps`); the area sign is not. A thin ring whose rounded
  shoelace sum lands on the wrong side of zero refuses a valid face
  with the wrong reason. It only ever refuses, so no wrong body is
  built.
- `crates/step-import/src/recognize.rs`, the plane recogniser over a
  NURBS net: `normal_sum` is the Newell area vector of the net's
  boundary ring, and its alignment with the chart normal is read raw
  (`align != 0.0`, then `align < 0.0` flips the normal). On a planar
  net the two are parallel, so `|align|` is near 1 and the read has
  headroom; nothing states that headroom, and a nearly degenerate net
  could orient its plane by rounding.

## Posture

Neither site builds a wrong body today that I know of: the first only
refuses, the second has headroom on every planar net. Hence P3. The
fix is either a band-decided read (`Decide`, with the refusal naming
the margin) or a stated headroom argument at each site.

- 2026-11-02 — moved from FOREIGN to IMPORTGATE by `git mv` when FOREIGN merged into IMPORTGATE, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and FOREIGN had fallen far under it).

## Evidence: the first site's sum is taken about the chart origin (2026-12-14, TESSLANE)

A reviewer of TESSLANE's PR 8777 named `chart.rs`'s `signed_area` again, sweeping for the read that PR fixes in `mesh`. Read on main `a21071356c`: it sums `a.x·b.y − b.x·a.y` about the chart's origin, so each term is of the size of (distance from the origin)² and a thin ring far along its chart cancels to rounding. That is how `mesh`'s copy of this read came to call a retraced ring wound (`work/tesslane/shoelace2-sums-about-the-chart-origin-so-a-thin-face-far-up-a-chart-can-read-the-wrong-orientation.md`). Not run here.

PR 8777 adds `geom_brep::PolygonOrientation::of_polygon`, the sign of the exact area of an `f64` polygon (`None` where it is exactly zero), which is a read this site could take in place of a band.

## Closed (2026-12-24, tracker clean-up): merged into `import-infers-the-outer-loop-from-a-sampled-polygon` and `step-promotion-reads-the-chart-sense-at-an-unchecked-midpoint`

The two sites have different fixes. `infer_outer`'s shoelace sign goes with the outer-loop row, and the plane recognizer's Newell alignment goes with the promotion row, since it is read against the same midpoint jet.
