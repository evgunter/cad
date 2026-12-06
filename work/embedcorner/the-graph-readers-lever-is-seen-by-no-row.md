---
id: the-graph-readers-lever-is-seen-by-no-row
kind: issue
title: graph_read's lever over its columns is seen by no row: scaled a thousandfold either way, injective's rows all pass
status: open
opened: 2026-12-02
priority: P3
cost: E
---

## Finding

Found by the PR 8024 fix pass (lane `embedcorner/reach-preamble`), which
swept the corner readers' speed levers by mutant after the review showed
that `leaves_line`'s lever was seen by no row. Each mutant scales the
lever in place and runs `cargo nextest run -p topo --lib -E 'test(/injective::/)'`,
257 rows:

| site | ×1e-3 | ×1e3 |
|---|---|---|
| `leaves_line`'s speed, chart frame (`on_vertex` and the rise) | red: the new row `a_curve_starting_off_the_vertex_by_more_than_the_band_is_not_read_as_leaving_it` | all pass |
| `leaves_line`'s speed, affine frame | red: the same row | all pass |
| `leaving`'s speed (`on_vertex`) | red: `an_other_edge_off_the_vertex_is_not_read_through_it` | all pass |
| `graph_read`'s `lever` into `monotone_run` | **all pass** | **all pass** |

`on_vertex` levers a chart gap into metres, so a *smaller* speed is the
unsound direction. All three `on_vertex` levers are now seen in that
direction.

`graph_read`'s `lever` only scales each piece's column advance against
the band (`SELF_INTERSECTION_COLUMN`). The advance's sign is certified
by its interval whatever the lever is, so a wrong lever moves only what
the band decides:
- too small, and runs are refused that should be read;
- too large, and an advance within the band reads decided.

Neither direction is seen. That is a band-calibration gap, not a
soundness one. The ×1e3 survivors of the other three sites are the same
shape (the rise and the gap read against the band at a larger scale).

## What is needed

A row whose curve advances across its columns by a few band widths in
metres on a chart with speed far from 1. It should go red when the
lever is the chart's at the wrong scale, in either direction. Or decide
that the band-relative direction is not worth a row, and close this
issue saying so.
