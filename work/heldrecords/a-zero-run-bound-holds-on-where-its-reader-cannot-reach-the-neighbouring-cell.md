---
id: a-zero-run-bound-holds-on-where-its-reader-cannot-reach-the-neighbouring-cell
kind: issue
title: A bound a true Zero run does not decide holds On where its reader cannot yet reach the other body's cell beside it
status: open
opened: 2026-12-18
priority: P2
cost: M
---


Found in the fix pass of PR 9565 (`heldrecords/tangent-lump-shared-run`,
2026-12-18).

## What

Where two glued faces share a length of the locus and do not both run
off it on a bound's side (a true Zero run on that side), the touch does
not decide the bound (`sectors::SideRead::Abstains`, tier 3′: "a face
pair that does not both run there does not decide it"). The side comes
from the other body's cell that does lie beside the bound. The line
cone's membership (`recl.rs`, `resolve_edge_edge`) has that cell in hand
and hands the cone nothing for the abstaining sheet. If every sheet
abstains, it refuses `ClassificationInvariant`. It also takes the sheet as no parity reference.
It cannot drop the sheet from the cone: the parity reading crosses every
face of the cone, and a dropped face would change the count. An `On` or
in-band reading the cone leaves on an abstained sheet refuses, naming
the abstention.

Where the reader cannot yet reach that cell, the bound holds `On` as an
interim (`sectors::TouchSide::FirstOrder`'s doc). Its departure, read
after it, is a stand-in that holds in band:

- `sectors::side_read`, through `touch_or_departure`, at its callers:
  `sectors::pair_search` → `pair_codes`; `insert.rs` `across_tangent`;
  the folded germ in `recl.rs` (`resolve_edge_sector`'s single-on-edge
  germ); and `recl.rs` `flank_keys` (edge–sector site and bisector graze).
- `recl.rs` `recl_sectors`'s coincident-record descent, which holds the
  bound `On` and reads no departure.
- `sectors::tangent_lump` (at its three callers, `recl.rs` ×2 and
  `vtxfac.rs`). It holds one face, so it passes the bound as `On`: a
  sector whose bounds all abstain lumps on its senses (delta review of
  PR 9565, m4). An exact zero takes the side that the glue recorded.

## Owed

At each, reach the other body's cell beside the bound and read the side
off it, or show that the caller's other readings already do. Then drop
the interim `On`. Not measured: on the designers' probe, with `On` held,
14 of the two rods' 16 true-Zero bounds were then decided `Out` by the
line cone's `departure_side`. That path now abstains, and no
interim-caller pose has been built to show what its stand-in reads.

## Poses that meet it (2026-12-29)

A post of radius 0.5 m cut on a slant through its touch with a stub that is
3e-5 m tall about that height, at ε 1e-9; and the same stub in a bore. Of 960
operations 15 lump a sector whose touch abstains, all of the stub from −1e-5 to
2e-5 at slope 2: 10 build with their volumes, and 5 have an odd count
of crossings at the vertex, refused as `BooleanError::TouchEndsBesideEdge`
(`sectors::abstaining_touches`, asked only where the count is odd). To refuse at
every such lump would lose the 10. The poses scale with `√ε`: they are met at
1e-6 and 1.37e-12 with the stub `0.1·√ε` below the crossing and twice that above.
The refused one is pinned in
`crates/sweep/tests/a_short_rod_touching_another_along_a_ruling.rs`.

Pressed in or held apart by up to 1 ε (2,880 operations) 45 lump so and 30 of them
build; in a bore (576) 27 and 18. So 58 right bodies rest on the interim `On`, and
29 operations are refused by the name.

**Two abstaining touches at one vertex** can both be read wrong and leave an even
count. Built with a post whose foot is cut two ways from the touch beside a stub or a
slice cut so too (6,144 operations at each of three ε): no wrong body, on main or
since. 66 unions had an even count and ends that the join could not pair; they are
refused by the same name, where every loose end lies on a face of such a touch
(`CrossedPairs::abstaining`). That no such count can end in a wrong body is not proven.

**The loose ends can be at another record than the touch's.** At ε 1e-9, `x` and `y`
from the touch: a post of radius 0.5 m, seams at π/2, `z` from −3 to 3, kept over
`z = 0.3y`, joined to a block over `x` −0.1 to 0.4, `y` −0.2 to 0, `z` 0 to 1; and a
stub of radius 0.5 m, seams at 0.7, `z` within 3.05e-5 of 0. The touch's vertex pair
has an even count and all its ends pair. The two loose ones are where the block's edges
end in the stub's caps. With the recorded side read for the bound, none is loose, and
the union ends at an in-band finding instead (`EdgeIntoCornerUnparted`). In 3,456
operations about it at each of three ε, 24 unions end so.

## What the reading by the neighbouring cell would take

An estimate, from the code as read and with nothing built. The operand's sectors at the
vertex are in hand at both of `recl.rs`'s callers of `tangent_lump` and at
`flank_keys`; the cell beside the bound is the sector across the reference's bound
on the locus. Where that sector's face is glued `Tangent` to the bound's too, its
recorded side answers (`GluedPairs::cover`); where it leaves the locus at an
angle, the first order does. Those two readers are the ones that the poses above
meet, and are an M. `pair_codes` and `across_tangent` read one pair at a time
and would have to be handed the fan; `vtxfac.rs` holds a face and no fan.

