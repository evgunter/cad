---
id: main-red-the-turned-cuts-pads-pass-their-pins-since-a-plane-reads-its-strip
kind: issue
title: Main red: three turned-cut rows read a shell's volume pad about 7% past its pin, since a plane reads its strip
status: open
opened: 2026-12-26
priority: P1
---


Three slow rows of `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs` are red on main:

- `one_solid_in_two_face_orders_carries_nearly_one_pad`
- `a_shells_pad_reads_alike_whichever_quadrature_face_it_stores_first`
- `a_shell_whose_regions_all_lie_near_its_point_reads_as_about_one_point_bit_for_bit`

**Measured** by the lane of PR 11213 on main's own copy at `fb0b155c24`, at ε 1e-9: the widest pad is 3.43e-5 m³ where the row allows 3.2e-5. At 1e-6 the two that are not pinned reds are red too, and at the least ε all three.

**Likely cause, not bisected:** PR 11180 (merged 2026-12-26 00:47 UTC), which levers a plane's flux from another point. The rows passed with main merged in shortly before it landed.

What to decide: whether the wider pad is a loss to cure, or the honest price of the new reading. The pins are to be moved only in the second case, with the reason. PR 11213 edits this file, so its slow set runs the rows; it lands over them.

## Each row (BORDERS, PR 11213)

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

**How PR 11180 would do it:** a plane's flux was levered from its vertices' mean and
is now from the foot of its least corner (`plane_cap`,
`crates/topo/src/props/quad_lane.rs`). That corner lies farther from the middle
of a turned cap, whose vector area has a width in every component, so the pad
grows with the way. PR 11213 met the same thing on a long plane and chose its
point to suit.

## A fourth row, red for something else (SCALAR, 2026-12-27)

`a_region_bounded_off_one_plane_is_carried_about_its_own_point` is red in the
nightly run 52062352842 at ε 1e-9 (main at `654cfd53fab`): its fixture's far region
holds one roof face where the row asks for two (`both roof faces are in the far
region`, left 1, right 2). It stops at its premise, so it reads no pad. PR 11180
is a candidate, since it changed how a region is cut, but that is not bisected.
If the new cut is right, the row needs a fixture whose region leaves one plane.

## A fifth row, a pinned red that stops elsewhere (SHELL, 2026-12-29)

`a_region_near_its_shells_point_is_read_about_it_bit_for_bit` is red on main at
`1e0d0553fc1`, at ε 1e-9: it is pinned to stop on pads of 4.25e-6 and 4.21e-6,
and stops on 1.78e-5 and 1.18e-5. PR 11180 is a candidate, not bisected.

## 2027-01-02: the fourth and fifth rows turned at BOXFINISH's PR 11156, not PR 11180 (GREEN lane B)

Bisected over the 647 first-parent commits between the 12-26 nightly (`8ac85a28f17`) and the 12-27 one (`654cfd53fab`): `a_region_bounded_off_one_plane_is_carried_about_its_own_point` and `a_region_near_its_shells_point_is_read_about_it_bit_for_bit` both pass at `0baf723a35c` and fail at PR 11156's merge `bd104e0bf97` ("A join compares no two pairs whose order moves nothing"); the one commit between renders STATUS.md only. The roofed bar is the same body either side (eleven faces, volume 129,258.8696481247, the same pad); the merge only stores the union's faces in another order, so the shell's two regions swapped which is read as home, and the region that holds both roof faces was read home. Greened in PR 12502: the roof's unions are reordered (the torus astride the ridge first) so that region is read far and carried again, and the near torus's pin moves to main's pads (1.78e-5 and 1.18e-5 at 1e-9, 2.07e-8 and 1.11e-8 at the least ε). Both pass at all three ε. This row's other three rows are NEARPOINT's and are left as they are.
