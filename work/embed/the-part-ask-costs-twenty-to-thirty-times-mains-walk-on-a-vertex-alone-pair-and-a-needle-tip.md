---
id: the-part-ask-costs-twenty-to-thirty-times-mains-walk-on-a-vertex-alone-pair-and-a-needle-tip
kind: issue
title: The part ask costs 21x and 30x main's walk on a vertex-alone pair and a needle's tip (two of main's rows moved to the slow set)
status: open
opened: 2026-12-20
priority: P3
cost: M
---

Filed by EMBED's orchestrator on 2026-12-20, from the near-run unit's
(PR 8408) fast-set bars on head `c3e36d6d14`.

## Measured

Each row was run alone at opt 1, three passes, keeping the fastest. The
trees were the near-run head and main `6629bfb3b6`, both on the near-run
lane's box. The figures are in `.config/nextest.toml`'s block "Main's
rows in files this diff edits", from `2a4521e974`.

| row | head | main |
|---|---|---|
| `topo clearance::vertex_alone_rows::two_faces_parting_shallowly_from_a_vertex_they_share_alone_are_certified` | 2.26 s | 0.107 s |
| `topo tongue_rows::at_interval::rows::the_control_tongue_is_embedded_in_each_pose_that_builds` | 1.31 s | 0.043 s |

The verdicts are the same on both trees. Both rows were moved to the slow
set, so main's fast set no longer runs them.

## Where the time went

`by_placement` below is gone: `by_feet` reads such a part now, a run of
pieces with one station. The two rows' times have not been taken again.

The near-run lane took 8 and 6 gdb samples. Every one sat in
`part_distance::ask` → `distance_to_face` → `by_placement`, that is the
carrier distance plus the station-region placement
(`RegionMemo::station` → `cell_region::place` → `contain::contfp`). This
runs before the walk.

- The slotted pyramid's walls share only their apex and part at about
  2e-7 per unit. They are therefore within the band of each other out to
  about 0.05 from the apex, and the ask places stations along that whole
  near run at each half-width.
- The needle at Interval opens within the band at its tip.

## Done when

Either the two rows return to the fast set at their main cost, or this
row says why the cost is the price of the asks' order (ruling B, PR
8452) and is left. A pair that meets only at a vertex, or opens only at
a tip, could perhaps place fewer stations: the near run there narrows to
a point. The part
reading has since gained a stop for a bracket that no longer narrows
(`the-part-reading-has-no-stop-for-a-bracket-that-has-stopped-narrowing`,
closed); the costs here were not measured again.

2026-12-23 (PR 8537): the tongue's row is renamed in the table. It now
walks each pair and the body to `Embedded` instead of refusing at the
tip, so its times above are not comparable with the row as it stands.
