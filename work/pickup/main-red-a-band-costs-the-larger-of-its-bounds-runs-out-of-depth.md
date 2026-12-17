---
id: main-red-a-band-costs-the-larger-of-its-bounds-runs-out-of-depth
kind: issue
title: main red: editor-core m10_5_clearance_interval::a_band_costs_the_larger_of_its_bounds_not_their_sum panics, the lower bound running out of depth
status: closed
opened: 2026-12-12
priority: P1
closed: 2026-12-15
pr: 9430
---


Found by EMBEDCORNER's `embedcorner/coincident-tie-to-gate` (PR 8844).
Its hosted closure probe ran with the slow set on. This row is red on
the branch's merge base with main, `7f7d3e3258`, with that tree's
`crates/topo/src` checked out, so it is main's.

`crates/editor-core/tests/m10_5_clearance_interval.rs:1589`:

```
the lower bound runs out of depth: HOLDS over the whole box and both carrier windows
  1 candidate pair(s); 1 discharged (0 of them vacuously, off the face, 0 by a local certificate, 0 by kind), 0 violated, 0 within, 0 refused, 0 split, 0 abandoned
  discharged at cell diameters 2.24499443206437 … 2.24499443206437 (deepest subdivision 0)
```

It is not traced to a merge. `work/clear/log.md` last describes the
row's bounds (`≥ 0.5 − 2·escalate`, `≤ 0.5 − escalate`, at a depth dial
of six).

## Which merge, and why (PICKUP, 2026-12-15)

Bisected on hosted probes (`probe.yml`, package `editor-core`, the row's
exact name, slow set, default ε), one per first-parent merge of main
over `7a55603c9..6de718b29`: green at `da1ad45344` (PR 8995, run
49623781977), red at `e8d6a1a8bd`, the merge of **PR 8948**
(`embedwalk/radial-depth`, run 49623795305), with this row's text.

PR 8948 gives `topo::clearance`'s distance walk a cell-level reading of
depths about a curved carrier's locus (`apart_about_loci`, decided at
`clearance_radial_gap`), and argues there why it owes none of the
face-level pads (its body, "The pads question"). The tube's two coaxial
walls read their 0.5 gap exactly at the root, so the true lower bound
`≥ 0.5 − 2·escalate` (margin `2·escalate`, past the band) now holds with
no split. Not an eager discharge: the bound is true and its margin is
outside the escalation band. The row's premise, that a bound
`2·escalate` short of 0.5 sits inside the pads, is what moved.

Measured on main at the witness ε (escalate `1e-8`), depth dial six:

| bounds (0.5 less) | lower | upper | band |
|---|---|---|---|
| `2·esc`, `esc` (the row's) | Holds, 0 splits | Depth, 94 | Depth, 94 |
| `esc`, `esc/2` | Depth, 94 | Depth, 94 | Depth, 94 |
| `esc/2`, `esc/4` | Depth, 94 | Depth, 94 | Depth, 94 |

At ε 1e-6 and 1e-12 a bound one `escalate` short is decided at the
band's edge (lower Holds, upper Exceeded, no split), and `esc/2`, `esc/4`
refuse on depth in 94 splits, as at the witness ε.

## Closed

The row's bounds move strictly inside the escalation band, `≥ 0.5 − escalate/2`
and `≤ 0.5 − escalate/4`, where each refuses on depth and the band
splits as its costlier bound does; the doc says why the old lower
bound now holds at the root. Every `m10_5_clearance_interval` row passes
at the default ε, 1e-6 and 1e-12. The P2 sibling
`main-red-m10-5-a-band-costs-the-larger-of-its-bounds-holds-at-the-root-6de718b29`
is the same red and closes with it.
