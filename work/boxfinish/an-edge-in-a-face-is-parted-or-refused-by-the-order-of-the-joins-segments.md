---
id: an-edge-in-a-face-is-parted-or-refused-by-the-order-of-the-joins-segments
kind: issue
title: An edge lying in a face is parted or refused EdgeInFace by the order of the join's segments, so a Boolean's other way round can refuse
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found** by the review of PR 11263, and traced to the order on main by its
author. `ring_hunt` is the review's generator, on
`review/ring-goes-with-its-partner`. `f64`, default ε.

**The pose** (`ring_hunt holes 139`, without its turn of 0.3 about `z`):

    // Prisms along z: (corners, bulge of the first side), z.
    let a = ([(0., 1.), (4., 1.), (4., 5.), (0., 5.)], 0.0, (0.0, 1.0));
    let a_less = ([(2., 3.25), (2.25, 3.5), (2., 3.75), (1.75, 3.5)], -0.1, (-2.0, 5.0));
    let b = ([(1., 0.), (4., 0.), (4., 3.), (1., 3.)], 0.0, (0.5, 1.5));
    let b_less = ([(1.5, 1.), (2.5, 1.), (1.5, 2.)], -0.1, (-2.0, 5.0));
    // (a - a_less) meets (b - b_less), either way round.

The hole through `b` has a side on the line of a side of `a`, so an edge of
the one lies in a face of the other.

**How often**: with PRs 11156, 11167 and 11263, about one `holes` document in 110
that main builds in full loses an operation to this. Over seeds 5000 to 5900,
13,802 operations, that is 8, beside 98 that main refuses and they build; and
of 12,308 of `tilt`, 1 beside none. (The same review's re-read. Witnesses:
`holes` 5015, `b ∩ a`, `Shared`, and `tilt` 5158, slab ∖ lump, `Unplaced`; both
build in some drawn order.)

**The order alone decides.** On main at 0b99715ad7, with the join's list armed
in other orders (`topo::join_segments_in_order`, PR 11156's hook, planted
there): `a ∩ b` refuses `EdgeInFace { gap: Shared }` in the list's own order and
builds in others; `b ∩ a` builds. With PRs 11156, 11167 and 11263 the list's
own order is another, and it is `b ∩ a` that refuses.

| document | operation | gap | main, own order | main, drawn orders | the three PRs, own order |
|---|---|---|---|---|---|
| `holes` 139 | `a ∩ b` | `Shared` | refuses | some build | builds |
| `holes` 139 | `b ∩ a` | `Shared` | builds | | refuses |
| `holes` 210 | `b ∩ a` | `Shared` | builds | some refuse | refuses |
| `holes` 759 | `a ∩ b` | `Shared` | builds | some refuse | builds |
| `holes` 759 | `b ∩ a` | `Shared` | builds | | refuses |
| `tilt` 1067 | slab ∖ lump, the second slab | `Unplaced` | builds | some refuse | refuses |

Every body built is one body, by its faces and its volume.

**Not read yet**: what the order leaves different for `slit::part_riders` to
read. `Shared` is an end that lies on the face's loops more than once, or a
face pair that coincides
(`parting/the-boolean-parting-refuses-its-rarer-configurations`).

**Done when** each of these gives one body in every order drawn.
