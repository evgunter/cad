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

## The cause of the first three, and the cure (2027-01-02)

**The cause is PR 11180, and the wider pad was a loss, not the price of the
strip.** A spiric's vector area is a thin part and `n·r·J`, `J` its one
quadrature. The flux dotted the lever with that sum component by component, so
`J`'s width entered as `Σₖ |leverₖ·nₖ|`, and not as `|lever·n|`. For a cap the
lever lies in the cap's own plane, where `lever·n` is zero: all of that width
was spurious, and it grew with the way from the face's corner to the shell's
point once the plane was turned off the axes. PR 11180 moved the near end of
that lever from the vertices' mean to the face's least corner, which is the
farther one here. The sum was spurious before PR 11180 too, and the cut's torus
walls carried the same one in their chart term (`rotational::chart_term_at`).

**The cure:** `spiric::SpiricArea` keeps the scalar apart and dots the lever
with `n` first, at the cap and at the chart term. It is the same real number
by another grouping, so the enclosure is another one: the flux's midpoint and
the volume reported move within the pad (the turned cut at the least ε reads
1733.4079170097766 where main read 1733.4079170114655), and a wide lever can
read up to 1.28 times main's width at one round (the review of PR 12482).

Measured at ε 1e-9, main at `dead732a88` and with the cure:

| | main | cured |
|---|---|---|
| `T ∪ P` | 1.680e-5 | 4.098e-6 |
| `P ∪ T` | 3.429e-5 | 4.098e-6 |
| the rotations of `P ∖ T`, apart | 2.31× | 1.00002× |
| the long prism of `a_long_plane_turned_off_the_axes…`, widest | 7.8e-7 | 4.0e-7 |

4.1e-6 is what the same cut reads left on the axes. At the least ε the turned
cut reads 1.19e-7 in every order, from 7.9e-8 and 2.39e-7.

**A narrower face can end a walk a round sooner.** At the least ε one of the long
prism's thirteen rotations now meets its resolution at 2.59e-6, where main read
it at 1.64e-6 a round later (its area's pad is 1.2e-6 against 3.8e-8). The other
twelve are narrower, 4.0e-7 to 4.3e-7 against 6.7e-7 to 1.67e-6. What was asked
is met in all. The twelve are pinned at their own bound and the one apart.

**The area's pad is wider at the least ε**: 6.46e-6 against 4.86e-8 on
`T ∪ P`, and 1.196e-6 against 3.76e-8 on the long prism. Main refined those
caps for the spurious width in their flux, and narrowed their area by the way.
Now the volume is met without them. A question names one quantity
(`[tolerance.measure]`), so the area was never promised; what asks for it is
`a-measured-area-has-no-width-asked-of-it`, which has the numbers.

**The cap's floor reads its area as well as its flux** (`AreaRounds::NarrowsBy`).
With its lever in its plane a cap's flux is at its floor at once, and a lane at
its floor runs no later round. So a cap whose first area still reached zero
escalated its extent gate where a later round decides it. The row is
`a_cap_whose_first_area_reaches_zero_refines_to_its_extent`, a near-tangent
oval, which escalates with the area left out of the stop. Main had this already
on a cap square to the axes, where its component sum was zero too. This moves
neither area pad above, since the walk is met before it reaches those caps.

**Left as it was:** a rational rim states no plane, so its area still meets the
lever component by component, at the cap and at the chart term
(`a-rational-rims-vector-area-meets-its-lever-component-by-component`).

## The fourth and fifth rows are not PR 11180's

Both pass at every ε row in the nightly of 2026-12-26 (run 51902506956, on
`8ac85a28f1`, which holds PRs 11180 and 11213 and where the first three are
red), and at the default ε in PR 11213's slow-set job. Both are red from the
nightly of 2026-12-27 (run 52062352842, on `654cfd53fab`) through that of
2027-01-01. So what turned them merged between those two heads, and is not
bisected. The fifth's volume moved with its pads, so its body or its reading
changed there. The cure above moves neither. GREEN has both (2027-01-02).
