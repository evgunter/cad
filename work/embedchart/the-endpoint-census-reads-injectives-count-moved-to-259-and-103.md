---
id: the-endpoint-census-reads-injectives-count-moved-to-259-and-103
kind: issue
title: The certified-endpoint census reads topo injective.rs at 275 reads, 105 asking (and still moving) against a roster of 223 and 111
status: closed
closed: 2026-12-05
pr: 8295
opened: 2026-12-03
priority: P1
cost: E
---

Filed by GREEN (lane `green-p1-batch-a`, PR 8086) from
`work/green/main-red-the-endpoint-census-misses-ssi-certify-and-spline-compose-reads`.

`geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, slow set) measured on
GREEN's probe run 47051226843 (main `d3109c20d6`). The census asks that each new
read either ask `is_certified()` by name, or be argued safe at its site with
the file's remainder note extended.

## Measured

`crates/topo/src/injective.rs`: 275 reads, 105 asking on GREEN's last gate run (47104947896). It read 259/103 and then 273/105 on earlier runs the same day, against a roster line of 223 and 111. That is 52 more reads and 6 fewer that ask. The file moved with EMBEDCHART's PRs 8050, 8044 and 8053 and EMBEDCORNER's 8056, all of 2026-12-02 and 03, and is still moving: count again on the tip before dispositioning. The line's list of asking reads is stale until then.

## Held by

The roster line is pinned at main's count, with a "pinned red" note citing
this row. The census goes red again on the next move in either direction.

## Done when

Each read is dispositioned and the line's note says how, without the pin.

## Closed (EMBEDCHART, 2026-12-05)

PR 8295 (`embedchart/endpoint-census`). Counted on main `2eae29171`:
`injective.rs` read 284 reads, 81 asking, against the pin's 275/105 (the
pin was already stale at its own merge, `b687647d7`, which read 283/81).
Four one-line asks (`bounds`, `away_product`, `one_value`,
`stays_behind`) move it to 284/91. The roster note is rewritten from
the tip by class: the 91 that ask, and the 193 others each safe at its
site (behind an ask where the value was made, a parameter read, a chart
row's image or rate behind `bounds`' ask, or a selection, seed or
constant), with `speeds`' 2 left counted and named as
`work/embed/injective-reads-past-the-trv-census-decide-on-clamped-enclosures`.
The pin is gone. `clearance.rs` (65/20), `interval.rs` (58/24) and the
new `lift.rs` (4/0), also red on main, are named the same way, so the
census is green on its own.

## 2026-12-05 — closed by PR 8295

The census counts `injective.rs` and is green with no pin (284 reads, 95
asking at merge). Each ask is judged at its call site:
- `lies_back` refuses unless the arcs are decided no one conic, or their
  direction product is decided negative. A straddling product reads as
  lying back.
- `curves_lean` gives no lean for a refused row.

The census door (`germ_plane_torus_spiric::*` and the box edge, 951 asks)
is unmoved. Every mutant reds only its own rows. The `whole_line`
sentinel's two meanings are filed as
`a-chart-rows-refused-box-reads-as-the-whole-line-which-means-coverage-elsewhere`
(P2). PR 8302 adds one class-2 read and re-counts on landing.
