---
id: footballs-crossing-beside-an-apex-run-out-of-cell-pairs-at-1e-6
kind: issue
title: footballs_crossing_beside_an_apex_never_read_embedded refuses Budget (1024 cell pairs) on R = -0.9 against -0.5 at ε 1e-6 since PR 7769 wrote it
status: open
opened: 2026-12-02
priority: P1
cost: E
---

Moved here from GREEN's main-red row
(`main-red-three-embedding-suite-rows-at-1e-6-and-1e-12-on-2f92f7ad`,
closed by PR 8085). EMBED's merge lane found it on 11-30.

## Measured

At `CAD_TOLERANCE_EPS=1e-6`, `sweep`'s
`self_intersection_proves_injectivity::footballs_crossing_beside_an_apex_never_read_embedded`
(slow set) fails. Probe run 47049820759 on main `d21a7a0eb7`:

> footballs of R = -0.9 and -0.5 moved 1.3019022789855246 read their crossing at f64: EmbeddingReport { verdict: Refused(Budget { stop: Pairs { max_cell_pairs: 1024 }, a: FaceKey(1v3), b: FaceKey(2v1) }), receipt: CellReceipt { candidates: 3, discharged: 461, violated: 0, within: 0, refused: 1, splits: 1021, outside: 0, certified: 0, by_kind: 2, abandoned: 562 } }

The default ε and 1e-12 pass. The walk runs out of cell pairs before it
reads the crossing. That is a refusal, not a wrong `Embedded`.

## Cause

The row came in with PR 7769 (`embedwalk/spindle-window`, merged
11-25): the reviewer's guard on the spindle sheet's window. It has been
red at 1e-6 in every nightly since (first 45761344079, `cb4ff30253`). A
partial bisect, cancelled to save CI, had `88596554c4` (after 7769)
red. The PR's gate ran the row only at the default ε.

## Held

Since PR 8085 the row is `test_utils::pinned_red::row` at 1e-6 on that
refusal.

## Owed

Make the crossing read at 1e-6 within the pair budget (or size the
budget for it), or say that the refusal is right and re-pin the row
per ε. Then lift the pin.
