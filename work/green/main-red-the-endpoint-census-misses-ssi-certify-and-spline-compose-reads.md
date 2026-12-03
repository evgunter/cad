---
id: main-red-the-endpoint-census-misses-ssi-certify-and-spline-compose-reads
kind: issue
title: Main red: the certified-endpoint census finds four undispositioned reads in ssi/certify.rs and one unrostered in spline/compose.rs
status: closed
opened: 2026-11-25
priority: P1
cost: E
closed: 2026-12-03
pr: 8086
---



## Finding

Found by lane `embedwalk-trimmed` (PR 7787), re-running the census its
review named.

`geom-core certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, slow set) is
red on `origin/main` (`8c24e8e6a2`, after PR 7779):

- `crates/geom-brep/src/ssi/certify.rs`: found 27 reads, 4 asking;
  the roster pins 23, 4. Four new reads have no disposition.
- `crates/geom-core/src/spline/compose.rs`: found 1 read, 0 asking;
  no roster row.
- `crates/topo/src/clearance.rs` was red too (57 found against 54
  pinned: one read from PR 7769's `sheet_latitude`, two from PR 7779's
  support ends in `window_of`); PR 7787 brings its row to 57/16 and
  dispositions all three.

The census is a slow-set row, so the PRs that moved these counts were
not gated on it.

## What is needed

Disposition the new reads in each file (ask `is_certified()` by name,
or argue each safe at its site and extend the file's note), and add a
roster row for `spline/compose.rs`.

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

Held in the roster, the way the census's own precedent does it: each line
that moved is pinned at main's count (GREEN's probe run 47051226843, main
`d3109c20d6`), with a "pinned red" note citing the owner's row.

- GERM: `pcurve_cache.rs` 9/2, `ssi/certify.rs` 27/4 (this row's four) and
  topo `props.rs` 12/3.
  `work/germ/the-endpoint-census-reads-seven-undispositioned-reads-in-germs-files`
  (P1).
- QUAD: `props/quad/net.rs` 7/2, `rotational.rs` 22/19 and `trimmed.rs` 9/3.
  `work/quad/the-endpoint-census-reads-eight-undispositioned-reads-in-the-quadrature-lane`
  (P1).
- EMBEDCHART: topo `injective.rs` 273/105 (it moved again between two of GREEN's runs).
  `work/embedchart/the-endpoint-census-reads-injectives-count-moved-to-259-and-103`
  (P1).
- INSIDE: `spline/compose.rs` 1/0, a new line (this row's other ask).
  `work/inside/the-endpoint-census-has-no-line-for-spline-compose` (P2).

These were updated without a hold, because every read in them asks:
`pcurve_cache/projected.rs` 3/3 and `ssi/residual.rs` 8/8. `interval.rs`
went to 54/20; both new reads ask, and its note says the list does not
name them yet. The lines for `curve_face/composite.rs` and
`props/quad/rational.rs` are deleted: neither file reads any longer.
