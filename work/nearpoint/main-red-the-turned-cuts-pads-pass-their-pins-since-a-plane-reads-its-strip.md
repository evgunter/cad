---
id: main-red-the-turned-cuts-pads-pass-their-pins-since-a-plane-reads-its-strip
kind: issue
title: "Main red (slow set): The pads of a torus cut far off and turned pass their pins by 7% at 1e-9, and by more at the least ε"
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [11180, 11213]
---

## Finding

Three rows of sweep's slow suite `a_spiric_cut_far_off_and_turned_reads_as_at_home`
are red on main `fb0b155c24`. The body is a torus and a half-space, turned about a
skew axis and moved 890 m.

| Row | ε | Main | Pin |
|---|---|---|---|
| `one_solid_in_two_face_orders_carries_nearly_one_pad` | 1e-9, 1e-6 | widest 3.43e-5 | 3.2e-5 |
| | least | widest 2.39e-7 | 1.02e-7 |
| `a_shells_pad_reads_alike_whichever_quadrature_face_it_stores_first` | 1e-9, 1e-6 | widest 3.43e-5 | 3.2e-5 |
| | least | 3.20 times apart | 2.2 |
| `a_shell_whose_regions_all_lie_near_its_point_reads_as_about_one_point_bit_for_bit` (a pinned red) | 1e-9 | stops on 3.43e-5 and 1.82e-5 | 3.01e-5 and 1.40e-5 |
| | least | stops on `T ∪ P`, 7.87e-8 and 1.57e-8 | `P ∪ T`, 2.83e-8 and 1.97e-8 |

At 1e-9 and at 1e-6 the three pass on PR 11213's branch with main merged at
`534930f8b2b`, and are red with main merged at `eb22d577bfa`, with main's numbers.
At the least ε the second was red there already, at 3.39 times.

**Likely, not bisected:** PR 11180. It is the one change to how a plane face is
measured in that window. A plane's flux is now levered from the foot of the
face's least corner, where it was from its vertices' mean (`plane_cap`,
`crates/topo/src/props/quad_lane.rs`). A corner of the face's box lies farther
from the middle of a turned cap than the mean does, and a turned cap's vector
area has a width in every component, so the flux's pad grows with that way.

## Done when

The rows pass, by a reading whose lever is as short as it was, or the wider pad
is shown to be the price of the strip and the pins say so.

Found by BORDERS (PR 11213).
