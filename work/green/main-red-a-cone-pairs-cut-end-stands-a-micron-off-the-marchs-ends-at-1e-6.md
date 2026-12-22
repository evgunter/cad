---
id: main-red-a-cone-pairs-cut-end-stands-a-micron-off-the-marchs-ends-at-1e-6
kind: issue
title: main red at eps 1e-6: cone_pair_section's carried-components row reads a cut end 1.03e-6 off the march's ends
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-12-17
---



Filed by SECTARMS's `sectarms/limb3-halves-cover` lane (PR 7776), which met the row red while running its own.

## Measured

`geom-brep::all cone_pair_section::a_cone_pairs_components_are_carried_on_both_surfaces`
(`crates/geom-brep/tests/cone_pair_section.rs`) at
`CAD_TOLERANCE_EPS=1e-6`:

```
the bite cut open: a cut end Point3 { x: -0.44721264987008313, y: 0.900031442771859, z: 1.0050152994764885 } 0.000001032539273878303 off the march's ends
```

- Red on main `6617da35a4` (2026-11-25), run alone, 5.4 s.
- Red with the same message on PR 7776's merge with main `5c8dcc4210`
  (2026-11-30). The PR does not move it: the message and the figure are
  main's.
- It passes at the default ε on both.

The row asks a listed cut end within the band of one of the march's
ends, and the gap is 1.03e-6 at a band of 1e-6: three hundredths of the
band over.

## What would answer it

Read whether the march's end or the listed cut end is the one off the
region's sphere by a micron at this band, and whether the row's bound
should be the band or the branch's pad, which the carry itself reads a
cut end against (`PairSection::ended_by`).

## Re-read on main (PICKUP, 2026-12-15)

Still red at ε 1e-6 on main `8b86c811aa` (hosted probe 49638768357). Not taken: whether the row's bound is the band or the branch's pad (`PairSection::ended_by`) is the row's open question.

## Closed (2026-12-17)

Pinned red at ε 1e-6 by GREEN's lane A (PR 9523) with `test_utils::pinned_red::row` on the row's message and its margin; it runs as written at every other ε. Red since the merge that added it, SECTCONE's PR 7457 (probe 50000136669 on `dcc7f8041e`), and the same on main `5e043ae29` (probe 49999632623). The bound question and the pin's lifting are SECTCONE's: `work/sectcone/the-cone-pair-rows-cut-end-bound-is-the-band-or-the-branchs-pad.md`.

## Pin lifted (2026-12-21)

SECTCONE's `sectcone/cone-cut-end-bound` takes the 1e-6 pin off: the cut
end is the one off the sphere (the ruling sweep places it to the band's
escalation edge), and the row reads it against that placement, not a
literal `1e-6` (`work/sectcone/the-cone-pair-rows-cut-end-bound-is-the-band-or-the-branchs-pad.md`).
