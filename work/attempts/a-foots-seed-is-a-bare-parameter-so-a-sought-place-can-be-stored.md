---
id: a-foots-seed-is-a-bare-parameter-so-a-sought-place-can-be-stored
kind: issue
title: A foot's seed is a bare parameter, so a place that was only sought can be stored
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## The finding

`geom::Foot::seed` hands out the parameter a foot's search ended at as a bare
`T`. It certifies nothing (its doc says so), and nothing but the doc keeps a
caller from storing it as the point's parameter.

One did. `boolean/edge_join`'s `joined_spec`, on a join that no reading of the
carrier had walked to, stored the last foot's seed as the joined edge's far
parameter, and never read that the point lies on the carrier. PR 10502 found
it by reading and closed that site: the parameter is `OnCarrier::On`'s now.

`Curve3::seek_foot` has the shape already (PR 10502). It returns
`geom::Sought`, whose parameter is had only inside a reading
(`Sought::read_by`), so what a caller can store is that reading's answer.

## What it touches

Six production sites take a seed:

- `geom-brep` `curve_pair/pose.rs`, `foot`, whose result about nine readers in
  that file take on;
- `curve_pair/pose/window.rs`, `along_b`;
- `curve_pair/span.rs`, `Span::beside`;
- `curve_pair/walk.rs`, `polished_feet`;
- `topo` `boolean/edge_join.rs`, `walk`, as the next station's seed;
- `solid_contain/curved_edges.rs`, `passes`.

And 38 uses in tests. Each production site reads on from the place, as the
sort in `a-foot-taken-for-a-seed-or-a-place-logs-its-search` has it.

## What a unit owes

`Foot::seed` returns a place of a type of its own, `Sought` or one like it,
that a search can start from and a curve can be evaluated at, with no way to a
storable parameter but a reading. Its size is mostly `curve_pair`'s, so it
waits for the open PRs on `pose.rs` (#10340, #10287) to land.
