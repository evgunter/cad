---
id: the-cone-pair-rows-cut-end-bound-is-the-band-or-the-branchs-pad
kind: issue
title: the cone-pair carried-components row reads a cut end against a fixed 1e-6; whether its bound is the band or the branch's pad
status: dispatched
opened: 2026-12-17
priority: P1
cost: M
branch: sectcone/cone-cut-end-bound
---



Filed by GREEN's lane A (`green/eps-1e-6-trio`), which pinned the row red
at ε 1e-6 (`work/green/main-red-a-cone-pairs-cut-end-stands-a-micron-off-the-marchs-ends-at-1e-6.md`).

## Measured

`geom-brep::all cone_pair_section::a_cone_pairs_components_are_carried_on_both_surfaces`
(`crates/geom-brep/tests/cone_pair_section.rs:2292`; its bound, the literal `off < 1e-6`, at `:2355`), at `CAD_TOLERANCE_EPS=1e-6`:

```
the bite cut open: a cut end Point3 { x: -0.44721264987008313, y: 0.900031442771859, z: 1.0050152994764885 } 0.000001032539273878303 off the march's ends
```

- Red at its own landing: hosted probe 50000136669 on PR 7457's merge
  `dcc7f8041e` (`sectcone/cone-sphere-cone-doors`, which added the row) reads
  the same figure. The PR gate ran it at the default ε only (it is a slow row).
- Red with the same figure on main `5e043ae29` (probe 49999632623, 2026-12-17).
- Green at the default ε.

The row compares each listed cut end with the march's nearer end against a
literal `1e-6`, and the gap is `1.03e-6`: three hundredths over, at a band
of the same width.

## The question

Read whether the march's end or the listed cut end is the one a micron off
the region's sphere at this band, and whether the row's bound should be the
band, or the branch's pad that the carry itself reads a cut end against
(`PairSection::ended_by`, `crates/geom-brep/src/pair_section.rs:2492`). When it is settled, take the pin off the row
(`test_utils::pinned_red::row` at `&[1e-6]`) in the same PR.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p geom-brep --ignore-default-filter -E 'test(=cone_pair_section::a_cone_pairs_components_are_carried_on_both_surfaces)'`
