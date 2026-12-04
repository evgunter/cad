---
id: a-sort-comparator-reads-an-unordered-pair-as-equal
kind: issue
title: Four sorts read a pair their comparator cannot order (an f64 NaN) as Equal, which is no total order: std's sort may panic or misplace
status: open
opened: 2026-12-03
priority: P3
cost: E
---

Found by the review of SPLICE's PR 8039. That PR's own order (a scalar's
proved order, where an undecided pair read `Equal`) is replaced there by
an insertion that never asks a comparator for a total order
(`topo::boolean::stretch_reading::proved_order`). This row is the sweep of
the same shape outside that PR.

## The shape

A `sort_by` whose comparator maps an unordered pair to `Equal`: here
`partial_cmp(..).unwrap_or(Ordering::Equal)` on `f64`. A NaN key is then
"equal" to every other key, so the relation is not transitive. Rust's
sort (1.81 on) may panic on a comparator that is not a total order
("user-provided comparison function does not correctly implement a total
order"), or may leave the slice in an unspecified order.

## Hits (crates/*/src, outside rows)

- `topo::chart_region` (`crates/topo/src/chart_region.rs`, the `idx.sort_by`
  near :3665): `keys[i].partial_cmp(&keys[j]).unwrap_or(Equal)`, then
  certifies the sorted order by margins.
- `geom_brep::props::quad::area` (`crates/geom-brep/src/props/quad/area.rs`,
  `schedule`, near :102): `c.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Equal))`
  over knot-aligned cuts.
- `viewer::app::drive` (`crates/viewer/src/app/drive.rs`, near :1024):
  label rects by rounded `(y, x)`.
- `viewer::pickindex` (`crates/viewer/src/pickindex.rs`, near :2542):
  candidates by `distance`, then a tie-break. Its comment states the
  first key is finite, so this one may not be reachable.

## The sweep and its blind spot

The grep was `sort_by` / `sort_unstable_by` / `min_by` / `max_by` within
four lines of an `Equal`, plus every multi-line `sort_by` closure in
`crates/*/src`. The others found use `total_cmp` or `cmp`. A comparator
built in a named helper away from its `sort_by` call, mapping `None` to
`Equal` (as PR 8039's `order` did), is matched only where the helper
returns `Ordering` with an `Equal` arm within eight lines. Two such
helpers were found in `editor-core`'s name nesting, not on scalar keys.

## Owed

Each comparator made total (`total_cmp`, or a NaN refused before the
sort), or the key proved finite where the sort is called.
