---
id: split-finish-arms-the-weld-renders-fall-short-of-the-shape-guard
kind: issue
title: Split/Finish's ResultEscalated runs 94 words with two face keys, and its Merge arm carries the merge's stage label, a key and no recourse
status: closed
opened: 2026-10-20
priority: P4
cost: E
closed: 2026-12-09
pr: 8269
---


Found by `wire-census2`, whose PR welds the feature-tree census's
`Split/Finish/` rows to `topo::SplitFinishError`'s arms
(`every_forwarded_arm_has_a_row`, `crates/editor-core/tests/refusal_concision_chains.rs:1389`). The arms the
roster turned up with no row render short of the standard:

- **`ResultEscalated`** (`crates/topo/src/splitting/finish.rs:655`, its
  `Display` at `:690`) renders 90 words over the 75-word budget, and names the
  aimed ray's two faces by key, on a payload of side `Below`,
  `BooleanDecision::ShellRole { near, far, others: 1 }` and a margin
  of 1e-20 in a ±1e-9 zero band (deep enough that no tolerance a run
  admits decides it, so the length is the same at every eps row; at
  3e-10 it offers a tolerance and runs 94 words at the default row, 83
  at 1e-12): "the piece on the below side of the plane: whether a shell
  of the result bounds material or a cavity is undecided: margin 1e-20
  lies within the zero band (±1e-9). an aimed ray met faces
  FaceKey(null) and FaceKey(null) of the result there. 1 more of the
  result's readings lies in band, decided by the same tolerance.
  Recourse: move the split plane or the geometry so the two faces the
  aimed ray met are clearly apart; no tolerance a run admits decides
  this gap". With `others: 0` it is still over. The row stands on
  `OVER_BUDGET` (`crates/editor-core/tests/refusal_concision_chains.rs:104`)
  at a ceiling of 90 words, citing this file, and its two face keys on
  `ADMISSIONS`.
- **`Merge`** (`finish.rs:673`, `Display` at `:874`; a side's `MergeCoplanarError`, rendered whole) carries
  the merge's stage label, names its edge by key and states no
  recourse, on `MergeCoplanarError::PeriodClosure`: "the piece on the
  above side of the plane: merge_coplanar_faces: killing shared edge
  EdgeKey(null) would close the curved cosurface run's full chart
  period — outside the merge's inventory: …". Admitted on `FILED`
  (the label), `ADMISSIONS` (the key) and `FILED_NO_RECOURSE`, each
  citing this file.

## Repair shape

Bring `ResultEscalated` under the budget and name the faces in words,
then take it off `OVER_BUDGET` and its keys off `ADMISSIONS`. Have `Merge` drop the merge's stage label and key and end
in the merge's recourse (or the kernel-defect or not-yet ending), and
drop its three admissions.

## The form the census no longer measures (WIRE orchestrator, 2026-10-20)

PR 5427 pins `Split/Finish/ResultEscalated` at a margin of 1e-20, where
no tolerance decides it, so the census row renders one length (90 words)
at every eps. The longer form, which offers a tolerance (94 words at the
default eps, 83 at 1e-12), is measured nowhere. Whatever fix lands here
should bring that form under the budget too.

Moved from HONEWORD to CLEAVETAIL on 2026-11-20, by `git mv`, when HONEWORD merged into CLEAVETAIL: HONEWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CLEAVETAIL carries.

## The `Merge` half, fixed (2026-12-09, PR 8269)

PR 8269 (EMBEDCORNER gate-standing) re-worded `MergeCoplanarError`'s sentences at their home (`crates/topo/src/merge_faces.rs`, `MergeCoplanarError::write`) to the at-rest standard: no "merge_coplanar_faces:" label, no keys, and each arm ending in its recourse, the shared defect ending or "no way through yet". `Split/Finish/Merge` (on `PeriodClosure`) now renders "the piece on the above side of the plane: removing an edge between curved faces would close their surface's full period, which the coplanar merge does not do: such a run keeps its cut. There is no way through yet", and its three admissions (`FILED`, `ADMISSIONS`, `FILED_NO_RECOURSE`) are removed.

The `ResultEscalated` half no longer stands on `OVER_BUDGET` or any admission in `crates/editor-core/tests/refusal_concision_chains.rs` (none in the file cites this row, and the chains pass without one), so with the `Merge` half done the row closes in PR 8269.
