---
id: the-endpoint-census-reads-injectives-count-moved-to-259-and-103
kind: issue
title: The certified-endpoint census reads topo injective.rs at 275 reads, 105 asking (and still moving) against a roster of 223 and 111
status: dispatched
opened: 2026-12-03
priority: P1
cost: E
branch: embedchart/endpoint-census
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
