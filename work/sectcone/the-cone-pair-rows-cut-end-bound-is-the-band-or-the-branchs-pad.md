---
id: the-cone-pair-rows-cut-end-bound-is-the-band-or-the-branchs-pad
kind: issue
title: the cone-pair carried-components row reads a cut end against a fixed 1e-6; whether its bound is the band or the branch's pad
status: closed
opened: 2026-12-17
priority: P1
cost: M
branch: sectcone/cone-cut-end-bound
closed: 2026-12-21
pr: 9723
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

## Settled (2026-12-21, `sectcone/cone-cut-end-bound`)

**The listed cut end is the one off the sphere; the march's end is on
it.** On the bite cut open (both components, both operand orders, local,
this box):

| ε | march's ends off the sphere | cut ends off the sphere | gap | cosine at the crossing |
|---|---|---|---|---|
| 1e-6 | ≤ 3.6e-12 | 7.0e-7, 1.15e-6 (inside) | 1.03e-6, 1.62e-6 | 0.68, 0.71 |
| 1e-9 | ≤ 7.1e-13 | 2.0e-9 (outside), 9.5e-9 (inside) | 2.9e-9, 1.34e-8 | 0.68, 0.71 |
| 1e-12 | ≤ 1.4e-13 | 2.8e-12, 3.2e-12 | 4.1e-12 to 4.4e-12 | 0.68, 0.71 |

Both lie on both surfaces (cut end residuals ~1e-16, the march's to its
Newton tolerance). The march ends where `ssi_branch_open_end` decides
`Zero` or past and bisects its last chord onto the section inside the
ball (`ssi/march.rs`, `open_end`, `push_boundary`): within the band's
zero. The ruling sweep's `settle` (`pair_section/ruling.rs`) stops where
the side of the sphere stops deciding at the band's **escalation edge**
`K·ε`, not its zero: up to `0.95·K·ε` off here, and `1.18·K·ε` on a
grazing pose (the reading's own width). Along the section the gap is the
radial difference over the crossing's cosine (gap over that, measured:
0.986 at most, with the band's zero added). So the row's literal `1e-6`
was neither the band nor a bound on anything: at ε `1e-6` it was the
band's zero where the cut end may stand `K·ε` off, at `1e-9` a thousand
bands wide.

**Not the branch's pad either.** The carry reads a cut end against the
band padded by the branch's pad (`PairSection::ended_by`): `0.13` to
`0.16` m on these arcs, a quarter of the region's radius, so it does not
test the placement at all. Near a grazing crossing that width answers a
desync (filed: `a-cut-end-near-a-grazing-crossing-lies-on-two-branches-within-their-pads`).

**The row now** reads each end against its own placement (the march's
within the zero, the cut end within twice the escalation edge, the
measured case: `settle` bounds it by the edge plus a reading's width it
does not cap) and their gap along the section against `(2·K·ε + zero) /
cos + zero`, the farthest apart two ends of one crossing stand at those
placements (`cut_ends_meet_the_marchs_ends`; at first the gap was read
against the two ends' own radial difference over the cosine, which grows
with a misplaced cut end's offset and so could not go red on one: PR
9723's review). The 1e-6 pin is off. A new slow row,
`a_listed_cut_end_meets_its_marchs_end_where_the_ball_cuts_obliquely`,
reads two balls near a sheet's farthest point (cosines 0.17 and 0.26)
and the bite cut open under two rigid motions, both orders. The code is
not changed; the docs of `settle`, `Swept::ends` and
`SectionComponent::cut_ends` now say where a cut end stands.
