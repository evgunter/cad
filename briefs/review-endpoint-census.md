# EMBEDCHART — review: endpoint-census

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8295, branch `embedchart/endpoint-census`.
- **Frozen head**: `4f9aa6e1a` (fetch it and use the full sha; if the
  branch moved, review the head you fetched and say so).
- **Implementer brief**: `briefs/fix-endpoint-census.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/the-endpoint-census-reads-injectives-count-moved-to-259-and-103.md`.
- **Probe branch**: `embedchart/endpoint-census-review-A`.
- **Review tier: single.**

The `geom-core` certified-endpoint census is now green with no pins:
- `injective.rs` 284 reads / 91 ask;
- `clearance.rs` 65/20;
- `interval.rs` 58/24;
- `lift.rs` new at 4/0.

Of `injective.rs`'s 193 reads that do not ask, each is argued safe at
its site in one of four classes:
- behind an ask where the value was made (51);
- parameter reads (77);
- a chart row's image or rate behind the new bounds ask (27);
- selections, seeds and constants (36).

Two speeds stay counted on an embed row.

Four new one-line `is_certified()` asks, each said to be refusing-only:
- `bounds`: `ChartCurve::at`/`rate` read a refused box as the whole
  line, and `deck` reads it as no deck;
- `away_product`;
- `one_value`;
- `stays_behind`.

The lane claims:
- nothing moved: topo 5047 pass, with 7 failing that are all GREEN's
  filed main reds;
- the tour is byte-identical;
- the census door was not run.

Three rows closed, two noted.

## Claims to falsify

1. **The dispositions are true.** Sample at least 25 of the 193 reads
   across all four classes, weighted to "behind an ask where the value
   was made" and "constants". For each, find the ask the argument cites
   and check that it governs this value (same enclosure, not a
   neighbour's, not one taken after a transform that could widen it).
   Find one read whose argument is false.
2. **Refusing-only.** For each of the four asks, check that a refused
   box or bracket can only turn a reading into a refusal or a split,
   never into a certificate. In particular, check that "a refused box
   reads as the whole line" in `ChartCurve::at`/`rate` cannot make a
   separator, `covered`, `meets` or `vacuous` read *more* (a whole line
   covering a side it did not cover before, or a cell read empty).
   Build the row if it can.
3. **The contract change.** `ChartCurve::at`, `rate` and `deck` now
   refuse a row whose box does not certify (the spiric's clamped f).
   List every caller outside `injective.rs`, among them EMBEDCORNER and
   the walls, and check each handles the refusal.
4. **Nothing moved.**
   - Run the census door (`TMP_GATE`, on a measure branch) on at least
     the spiric witnesses (`germ_plane_torus_spiric`) and the box edge,
     main against head.
   - Check that the 7 topo failures are main's: the names, and the
     same failures on main.
5. **The census itself.** Confirm it is green at the head and goes red
   when a read is added or removed (try one each), and that no pin
   remains.
6. **The closed rows.** Check that the two embedcorner rows' findings
   are really fixed by asks here and not merely re-classed.

## Siblings and main

Live on this track:
- `embedchart/torus-wedge` (PR 8302, `injective.rs` `reading` and
  `curve_onward`);
- `embedchart/grid-on-line` (`clearance.rs` split and window);
- `embedchart/extent-meet-disjoint` (`clearance::extent_of`, main
  red).

Test-merge with 8302 and note conflicts.

Main's red, out of scope: the coaxial-seam `Interval` panic in
`extent_of` (being fixed); GREEN's filed slow-set rows.
