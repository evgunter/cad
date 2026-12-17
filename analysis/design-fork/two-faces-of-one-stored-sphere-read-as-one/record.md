# Design fork: two faces of one stored sphere read as one (EMBEDWALK)

- **protocol:** `docs/DESIGN-FORK-PROTOCOL.md` (`e4f7f90fbd`).
- **row:** `the-one-chart-reading-is-never-asked-of-the-lune-witnesses-whose-sphere-axis-is-no-point` (P1). It was filed on PR 9479's branch by lane `lune-column`.
- **draw:** two `/dev/urandom` bytes at 2026-12-16T23:55Z, **141 159**.
  - Byte 1 is 141, which is ≥ 86: **two designers**, one Opus 5.5 and one Fable 5.2.
  - Byte 2 is 159, which is odd: **A is Fable, B is Opus**.
- **brief:** `brief.txt`, the one problem statement, with no candidate solutions. Both designers were dispatched concurrently, differing only in label and workspace.

## First reports

- **A-1 (Fable), at about 2026-12-17T01:40Z:** key identity. Two faces lie on one carrier iff `Face::surface` (the `SurfaceKey`) is equal. This applies the ratified `[one-way.places]` and `[coincidence.door]` (PR 6427, ratified by Ev) and `[topo.one-record.rest]`. `one_sphere_value` and `surface_bits_equal` go from the walk, and `exact_pair` is kept as is. Not an Ev question.
  - Measured on lune-column's head with the key read: run 49939422393. `union` and `unit − off` are Embedded, with 2,124 and 482 splits, the same as the relaxed measurement.
  - The three `seam_siblings` blockers are a separate decline that the key will not fix.
- **B-1 (Opus):** record identity. `Window` keeps its `SurfaceKey`; `one_sphere` asks `body.same_chart` (one key, or one shared spline payload); `one_sphere_value` is deleted. It applies `[coincidence.door]` (`48c16fc295`, the `[ev]` commit of PR 6427) and `[topo.one-record]`. Not an Ev question.
  - Run 49940480690, on lune-column merged with gate-main: every witness pair has `same_record=true` and `by_value=false`. The two `door…` blockers pass; the three `seam_siblings` tests still refuse.

## Reconciliation

The designers converged in their first reports: **the walk reads "one carrier" as "one surface record"; lifted values are never compared.** It is the D3 `[one-way.readings]` and `[coincidence.door]` rule already ratified. Neither designer finds it an Ev question, so there is no `[ev]` PR and no fork row.

The one difference, the key alone (A) or `same_chart` (B), is identical for spheres. The orchestrator takes **the key alone**, because `[coincidence.door]` reads "two distinct records at rest are two surfaces". This is an implementation choice, logged here.

There were no rounds.

**Not settled by this fork:** the three `seam_siblings_flipped_together` gate blockers. They reach the reading and it declines at the north pole, and that decline is untraced.
