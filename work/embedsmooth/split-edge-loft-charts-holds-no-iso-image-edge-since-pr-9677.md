---
id: split-edge-loft-charts-holds-no-iso-image-edge-since-pr-9677
kind: issue
title: Since PR 9677, split_edge_loft_charts' fixtures hold no edge described by an iso image, so the split-carries-the-parent's-image row reads nothing
status: closed
opened: 2026-12-22
closed: 2026-12-24
priority: P2
cost: E
---

Found by GREEN lane B on 2026-12-22, sorting `work/green/main-red-six-sweep-loft-rows-are-red-on-main-at-5d6d276dc2.md`.

## What

`split_edge_loft_charts::a_split_edges_description_carries_the_parents_image` (`crates/sweep/tests/split_edge_loft_charts.rs:138`, its pin there, the row at :151) splits every edge of its loft fixtures whose description is an iso image (`Iso…`). It asserts that both children describe themselves by the parent's image, and guards against reading nothing (`read >= 2`, :185). Since PR 9677 (`embedsmooth/loft-shared-row`, merge f243c72b6e), a loft's struts and interior line rims are shared rows of both walls' charts, not iso images of one wall. So the fixtures hold no such edge and the row reads 0: "the fixtures hold an edge described by an iso image: 0".

It passes at f2a51e8cb0 (the merge's first parent) and fails at f243c72b6e. Both builds were local, sweep's `all` at opt-level 1, as CI. The nightly shows it green on 12-20 and red on 12-21. The move is PR 9677's deliberate reading, and what is lost is the fixture. The row is pinned red (`test_utils::pinned_red::row`) on this item.

## Fix

Give the row a fixture whose edge is still an iso image, which leaves PR 9677 an edge on one wall. One example is an interior arc rim, which PR 9677 keeps on one wall (`OneWall::ArcRim`, its images `IsoArc`). Or carry the same claim to a shared row's description, if a split shared row carries its parent's row. Then lift the pin.

Reproduce: `cargo nextest run -p sweep --ignore-default-filter -E 'test(=split_edge_loft_charts::a_split_edges_description_carries_the_parents_image)'` (passes under the pin; remove it to see the count of 0).

## Closed 2026-12-24 (SECTARMS)

A loft stores its flat walls as planes now, and the seam between a plane
wall and a spline wall is a column of the spline's chart alone, described
by its iso image. The row reads the bulged prism's two such seams, and
its pin is gone.
