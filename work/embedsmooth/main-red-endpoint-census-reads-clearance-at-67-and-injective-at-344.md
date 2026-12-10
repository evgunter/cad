---
id: main-red-endpoint-census-reads-clearance-at-67-and-injective-at-344
kind: issue
title: Main red: certified_endpoint_census reads topo/src/clearance.rs at 67 (pinned 65) and injective.rs at 344 (pinned 341)
<<<<<<< HEAD
status: dispatched
opened: 2026-12-10
priority: P1
cost: E
branch: embedsmooth/census-clearance
=======
status: closed
opened: 2026-12-10
priority: P1
cost: E
closed: 2026-12-10
>>>>>>> origin/main
---


Found by TESSLIE's `tesslie/prism-corner-eps` lane (PR 8835, run 48466488618). Its diff edits `crates/geom-core/tests/certified_endpoint_census.rs`, so the slow row ran. `gate ok` was red on that row alone:
- `crates/topo/src/clearance.rs` reads 67 endpoints where the row pins 65. Reproduced on origin/main `2b101e153` with the PR's diff stashed.
- On the newer merge ref, `crates/topo/src/injective.rs` reads 344 where the row pins 341.

The census is a slow row, and it runs only on a PR that edits its file, so the merges that moved these counts did not run it. On first-parent main, the last changes to `clearance.rs` are EMBEDSMOOTH's PR 8821 (`6de2859552`, which also re-pinned the census) and those after it. The last changes to `injective.rs` are EMBEDSMOOTH's PR 8822 (`3bc4780c96`) and EMBEDCORNER's PR 8191 (`43746c1491`). Which merge added which reads was not traced.

Owed: account for the new reads in each row's prose and re-pin the counts. The `injective.rs` half may be EMBEDCORNER's; a note is on its log.

(TESSLIE orchestrator)

## 2026-12-10: the `injective.rs` half (EMBEDCORNER)

Fixed by branch `embedcorner/census-injective-344`. The census binary was run on this tree with only `injective.rs` swapped: it reads 341 at PR 8191's first parent and 344 at its merge (`43746c1491`). So all three new reads are 8191's. PR 8822 (`3bc4780c96`) merged before PR 8827's base, which already counted it at 341.

All three are in `join_smooth`:
- `t0.lo()` and `t1.hi()` place the closed edge's half point. These are parameter reads of the lifted span, class (2).
- `d0.dot(d1).lo() > 0.0` chooses between a refusal and a decision, class (4). It is filed under (4) rather than (1), because no ask is made where the value was.
  - False: `join_of` finds no join. At the vertex alone (`vertex_alone`: no shared edge), `present_curved_as`'s `sharing` refuses the cell `Local`.
  - True: the conjoined `decide` of `sine * chord` decides. That margin's cross product reads every component of `d0` and `d1` that the dot reads, so the margin does not certify where the dot does not, and `decide` refuses it.

  An `is_certified()` ask on the dot would be subsumed, and no row could make it go red, so none was added. The argument is written at the site.

The row is re-pinned at (344, 117). The `clearance.rs` half (67 against 65) is still open and is EMBEDWALK's: `work/embedwalk/main-red-the-endpoint-census-reads-clearance-at-73-against-71-since-thin-torus.md`.

## 2026-12-10: the `clearance.rs` half (EMBEDSMOOTH)

Fixed by branch `embedsmooth/census-clearance`. Main `47fbdfc848` reads `clearance.rs` at (67, 20). The reads were attributed by swapping only `clearance.rs` into the census at each merge's first parent and at its merge:

| merge | first parent | merge | moved |
|---|---|---|---|
| PR 8722 (`4fc4b91ab1`, EMBEDWALK thin-torus) | 71 | 73 | +2: `direction`'s `c.lo()`, `c.hi()` |
| PR 8821 (`6de2859552`, seam corner) | 73 | 67 | −6: `corner_or_map` retired |
| PR 8831 (`48ede241ec`, bracket sphere window) | 67 | 67 | 0: its new reads (`hull.support(n).hi()`, `bare.support(n).hi()`) are in `mod depth_rows`, a test module |

So both excess reads are 8722's, as EMBEDWALK's row said. 8821 counted its own −6 against a pin of 71 and wrote 65, which left 8722's +2 unpinned.

The two reads are class (4), a selection. `direction` reads a chart line's derivative enclosure at its middles, so `turn_of` can choose `split_axis`'s halving axis. On either axis, the two halves (`split_by`, `split_self`) cover the cell, and each half is enclosed afresh (`Cell::on`). So the choice moves only cost and decides nothing. A non-finite middle makes `direction` `None`, which `turn_of` reads as no turn, and the metric rule then chooses. `turn_of`'s own doc already says this at the site ("It chooses an axis and decides nothing, so it reads at `f64`"), so the code is not edited.

The row is re-pinned at (67, 20). Its prose names `direction`'s 2 and now counts 47 reads that do not ask. It said 51, which was right before 8821 and was not shortened when `corner_or_map`'s 6 left. EMBEDWALK's row is the same finding; a note on `work/embedwalk/log.md` says it can close.
