---
id: main-red-the-torus-shells-pads-spread-186-times-since-the-seams-dropped
kind: issue
title: Main red (slow set): The volume pads of two tori on a bar spread 186 times over the rotations since PR 10527, where 2.52 is pinned
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
---


## Finding

`a_spiric_cut_far_off_and_turned_reads_as_at_home::a_shell_whose_tori_meet_along_circles_keeps_each_torus_a_region`
(sweep's slow set) is red on main at the default ε since PR 10527 merged. A
bisect over main's merges, each built and run on one machine:

| Tree | The row |
|---|---|
| `df475323ee2`, a merge before it | passes |
| `91b1e93a097`, PR 10527 merged | red |
| `fd87bd8bc91`, main on the evening of 2026-12-25 | red |

The pads are 186.39 times apart, and the widest is 6.31e-3. The pins are 2.52
and 8.55e-5. Three of the six pairs of rotations read about 6.3e-3, and the
other three still read 3.4e-5 to 8.5e-5.

**This is the reading that the row was written against.** Its doc says that a
region joined across the circles on which the home torus's walls meet spans
the bar together with the far torus's, and that the pads are then 186 times
apart. So the two tori are probably measured as one region again, about one
point. If so, the volume is still right within its pad, and the pad is about
74 times as wide as it was: a loss of the kernel's, and no stale pin.

**Not shown:** that the regions are joined, and why. PR 10527 merges faces of
one surface across a dropped seam, so the faces that the partition walks are
not the ones that it was. The partition is `topo::props`'
(`topo::test_support::region_carries_of` prints it), and the first step is to
print it on both trees.

`main-red-two-donut-in-ball-rows-want-the-seams-that-the-merge-drops` has two
other rows that the same merge turned red.

## Reproduce

`cargo nextest run -p sweep --test all --ignore-default-filter -E
'test(a_shell_whose_tori_meet_along_circles)'`: about 3 s once built.

## Done when

The tori are regions of their own again and the row passes at its pins, or it
is shown why the wider pads are right for the body as it is now built.

Found by SECT (PR 11177's slow rows).

## Shown

The partition, printed on both trees (branch `borders/tori-are-regions-again`):

| Tree | Quadrature faces | Regions |
|---|---|---|
| `df475323ee2`, before | 12 of 16 | two: the far torus, the top face and one half of the end-edge torus's wall, 5 faces; the home torus, the end cap and the wall's other half, 7 faces |
| `c39d9e4881`, main | 8 of 12 | one, of all 8, read about one point |

The end-edge torus's wall was two faces, one meeting each plane, and is now one
that meets both, each along a spiric. A spiric's vector area does not read, so
the faces on its two sides were one region, and the wall joined all that the
end cap touches to all that the top face touches. The partition did as it was
written.

A spiric states the plane that it lies in, so two faces that meet along it can
be read about two points of that plane with nothing left between them but
rounding. `topo::props`' `References` ("Cut where an edge states its plane")
now cuts a long region there. The pads
are then within 1.00001 times of each other, and the widest is 3.39e-5: less
than the 8.55e-5 before PR 10527, because the top face is read about a point of
its own plane.

Closed by PR 11213 (`4b251e8b27`): the tori are regions of their own again, and the row passes at its pins in the hosted slow set.
