---
id: the-endpoint-census-reads-seven-undispositioned-reads-in-germs-files
kind: issue
title: The certified-endpoint census reads seven new undispositioned endpoint reads in GERM's files (pcurve_cache.rs +2, ssi/certify.rs +4, topo props.rs +1)
status: open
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

- `crates/geom-brep/src/pcurve_cache.rs`: 9 reads, 2 asking, against 7 and 2. The pcurve cache moved with PRs 8014, 8015 and 8043 (`germ/sizes-s4`, `-s3b`, `-s3c`) and EMBEDCHART's 8050; GERM's merges are the likelier source.
- `crates/geom-brep/src/ssi/certify.rs`: 27 and 4, against 23 and 4 (PRs 7998, 8014, 8015, and ONEHOME's 8010).
- `crates/topo/src/props.rs`: 12 and 3, against 11 and 3 (PRs 8015 and 8019, and SPLICE's 7923).

Not bisected per read. Where a read is another program's, hand it on.

## Held by

The roster line is pinned at main's count, with a "pinned red" note citing
this row. The census goes red again on the next move in either direction.

## Done when

Each read is dispositioned and the line's note says how, without the pin.
