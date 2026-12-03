---
id: an-off-axis-sphere-body-costs-247-splits-against-its-ceiling-of-129-since-chart-image
kind: issue
title: Since PR 8050 (chart-image) the off-axis sphere body's walk costs 247 splits against its measured ceiling of 129, and the slow-set row is red on main
status: review
pr: 8108
opened: 2026-12-03
priority: P0
cost: M
branch: embedchart/sphere-split-cost
refs: [8050, curved-presentation-reads-plane-and-cylinder-images-only]
---


## Finding

`crates/sweep/tests/self_intersection_proves_injectivity.rs::off_axis_sphere_bodies_hold_within_a_small_walk`, a slow-set row, is red on main:

    head x 0.1: 247 splits, measured 129: CellReceipt { candidates: 3, discharged: 250, violated: 0, within: 0, refused: 0, splits: 247, outside: 75, certified: 40, by_kind: 2, abandoned: 0 }

The body still holds (`refused: 0`, `violated: 0`), so certification is unaffected. What has grown is the walk's cost: it now needs nearly twice its ceiling's splits.

Bisected by the orchestrator, locally at dev opt-level 1:
- **Green at `e284fe3ab9`**, the merge of PR 8046, whose CI ran the slow set.
- **Red at `3869c00125`**, the merge of PR 8050 (`embedchart/chart-image`).
- **Red at main `d4c64ad55c`**, with the same receipt.

So PR 8050 caused it. Its CI did not run this row, because the slow set runs only for files a PR edits. PRs 8044 and 8049 show the same receipt because each merged main after 8050.

Likely mechanism, unconfirmed: PR 8050 reads a curved presentation from the lifted chart row (`chart_box`/`rate_box`) where it used to read a per-kind closed form (`Harmonic::on`/`rate`). On a sphere's off-axis circle the row's enclosures may be wider per cell, so cells certify later. A trace must find which pair and which reading cost the extra splits before anything is changed.

Fix by tightening the reading. Raising the pin is not a fix unless the trace shows 129 was an artefact of an unsound read.

## 2026-12-03 — traced and fixed (`embedchart/sphere-split-cost`, PR 8108)

Not an enclosure width. Since PR 8050 the stored chart reads each sphere's waist circle as a projected row by its enclosures alone (`Form::Row`), and `present` tried a sphere's poses only where the stored chart failed, so the pose was never asked. Along a `Form::Row` side no carrier is read: of the pair `1v3 × 3v3` across `5v1`, 26 cells the carrier arm certified at depths 9–12 split instead, and only the circle's plane parted them, two levels deeper. `present` now tries the poses where the stored reading is by enclosure. The splits are 123 against the ceiling of 169 (measured 129). The trace table is in the PR body.
