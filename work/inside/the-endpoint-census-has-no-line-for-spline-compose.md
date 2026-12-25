---
id: the-endpoint-census-has-no-line-for-spline-compose
kind: issue
title: The certified-endpoint census finds one undispositioned read in geom-core spline/compose.rs, which had no roster line
status: closed
opened: 2026-12-03
priority: P2
cost: E
closed: 2026-12-22
---

Filed by GREEN (lane `green-p1-batch-a`, PR 8086) from
`work/green/main-red-the-endpoint-census-misses-ssi-certify-and-spline-compose-reads`.

`geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, slow set) measured on
GREEN's probe run 47051226843 (main `d3109c20d6`). The census asks that each new
read either ask `is_certified()` by name, or be argued safe at its site with
the file's remainder note extended.

## Measured

`crates/geom-core/src/spline/compose.rs`: 1 read, 0 asking, and no roster line. The file last moved with PR 7801 (`inside/face-door-spline-arm`).

## Held by

The roster line is pinned at main's count, with a "pinned red" note citing
this row. The census goes red again on the next move in either direction.

## Done when

Each read is dispositioned and the line's note says how, without the pin.

P2: one read, in a file whose two child modules are fully dispositioned.

## Closed 2026-12-22

The census is deleted. The read asks: `Bounds::ends` answers `None` for a refusal.
