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

## The cause of the first three, and a draft cure (2027-01-02)

**The cause is PR 11180, and the wider pad is a loss, not the price of the
strip.** A spiric's vector area is a thin part and `n·r·J`, `J` its one
quadrature. The flux dotted the lever with that sum component by component, so
`J`'s width entered as `Σₖ |leverₖ·nₖ|`, and not as `|lever·n|`. For a cap the
lever lies in the cap's own plane, where `lever·n` is zero: all of that width
is spurious, and it grows with the way from the face's corner to the shell's
point once the plane is turned off the axes. PR 11180 moved the near end of
that lever from the vertices' mean to the face's least corner, which is the
farther one here.

The sum was already spurious before PR 11180, and the cut's torus walls carry
the same one in their chart term (`rotational::chart_term_at`), levered from
the torus's centre.

**Modelled, not run on the kernel.** The rule's widths at round 0 over each
oval's two arcs, computed apart from the kernel, against the pads of the
nightlies and of PR 11213's slow-set job, at ε 1e-9:

| | `T ∪ P` | `P ∪ T` |
|---|---|---|
| before PR 11180, measured | 8.96e-6 | 3.01e-5 |
| before PR 11180, modelled | 9.00e-6 | 3.02e-5 |
| main, measured | 1.680e-5 | 3.429e-5 |
| main, modelled | 1.687e-5 | 3.445e-5 |
| cap and walls dotted with `n` first, modelled | 4.1e-6 | 4.1e-6 |

4.1e-6 is also what the file records for the same cut left on the axes, where
each product but one is an exact zero.

**The cure, drafted on `claude/project-thread-98wdez`, neither compiled nor
run:** `spiric::SpiricArea` keeps the scalar apart and dots the lever with `n`
first, at the cap and at the chart term. Interval products are subdistributive,
so no pad can widen by it but by rounding, at one resolution. The unit row that
pinned the component-wise reading is restated.

What its run has to settle:

- The rows' pins. At 1e-9 and 1e-6 the first two should pass and can be
  tightened. At the least ε the walk may stop a round sooner on the narrower
  faces, so `one_solid_in_two_face_orders_carries_nearly_one_pad`'s 1.02e-7 may
  not hold (the model's round 1 is 1.2e-7).
- The third's pinned stop, whose two pads both move.
- `every_op_far_off_and_turned_keeps_its_pads_at_home`'s header, which calls the
  axis-aligned pad luck.
- A cap at its flux's floor is not refined, so its area keeps its first round's
  width. Whether a caller reads that is to be checked.
- A rational rim states no plane, so its area still meets the lever component
  by component, in both places.

## The fourth and fifth rows are not PR 11180's

Both pass at every ε row in the nightly of 2026-12-26 (run 51902506956, on
`8ac85a28f1`, which holds PRs 11180 and 11213 and where the first three are
red), and at the default ε in PR 11213's slow-set job. Both are red from the
nightly of 2026-12-27 (run 52062352842, on `654cfd53fab`) through that of
2027-01-01. So what turned them merged between those two heads, and is not
bisected. The fifth's volume moved with its pads, so its body or its reading
changed there. The cure above is not expected to mend either.
