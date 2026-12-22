---
id: main-red-the-endpoint-census-reads-injective-at-450-and-185-and-sym-rs-unlisted
kind: issue
title: Main red: certified_endpoint_census reads topo injective.rs at (450, 185) against a pin of (435, 181), and sym.rs (2, 0) is on no roster line
status: closed
opened: 2026-12-20
priority: P0
cost: E
refs: [9689]
branch: embed/endpoint-census-1222
closed: 2026-12-22
---

## Finding

On main at 1f6c5958fc, `geom-core`'s
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
fails:

- It reads `crates/topo/src/injective.rs` at (450, 185), but the roster pins
  (435, 181). The pin is the `"crates/topo/src/injective.rs"` row of
  `crates/geom-core/tests/certified_endpoint_census.rs:943`.
- It reads a sym.rs file at (2, 0), which is on no roster line.

The EMBEDGATE gate lane found this while merging main into the gate
(PR 9689). The same test fails there identically, on main's numbers
alone. No open row names it.

Not bisected. These are the first-parent merges into main touching
`injective.rs` since 12-19:

| PR | branch |
|---|---|
| 9650 | boxfinish/spline-sense-gate |
| 9666 | embed/moving-corner-order-zero |
| 9654 | embed/collapsed-side-certificate |
| 9647 | embed/section-edge-point |
| 9104 | boxfinish/two-doors |
| 9639 | embed/docbox-pair-chart |
| 9617 | embedcorner/horns-tip-to-tip |
| 8408 | embed/near-run |
| 9614 | embedcorner/horn-far-corner |

Most are EMBED's, so the row is filed there.

Every PR whose slow set reaches this test shows the red until the pin
moves.

## Fix

Find the new reads:

- 15 more endpoint reads in `injective.rs`;
- 4 more of the second count;
- the 2 reads in the unlisted sym.rs file.

Disposition each, either by asking `is_certified()` by name or by arguing
it safe at its site. Then re-pin the `injective.rs` row and add a roster
line for sym.rs.

**Re-measured on main `91c6261f7c1` (2026-12-22):** `injective.rs` reads (469, 191) against a pin of (441, 181), `geom-brep`'s `props/quad/trimmed.rs` (11, 3) against (9, 3), and `geom-core`'s `sym.rs` (2, 0) and `geom`'s `surfaces/along.rs` (2, 2) are on no line.

**Review tier: the orchestrator's read** (dispositions of reads and their counts). If a read needs a code change, that change takes a single review. (EMBED orchestrator)

## Closed

The roster reads `injective.rs` at (469, 191), `trimmed.rs` at (11, 3),
and has lines for `sym.rs` (2, 0) and `surfaces/along.rs` (2, 2), with
each new read dispositioned by name. All are safe as they stand; no code
changed. Where the reads came from:

| PR | reads | where |
|---|---|---|
| 9617 | +3, 2 asking | `present_plane_corner`, `rise_from_vertex` |
| 9647 | +8 | `ChartCurve::boxes` (was `raw`), `lapped`, `rate_lap` |
| 9654 | +4, 2 asking | `side_line`, `unled_at_collapse` |
| 9666 | 0 | `planes_through`'s 2 moved to `anchored::line` |
| 9679 | +7 | `CarrierLaps` (`of_rim`, `parts`, `eval`), `graph_pieces` |
| 9652 | +6, 6 asking | `dotted_to`; and `surfaces/along.rs`'s 2 |
| 9639 | +2 | `sym.rs`'s `door_bracket` |
| 7537 | +2 | `trimmed.rs`'s `area_settled` |
