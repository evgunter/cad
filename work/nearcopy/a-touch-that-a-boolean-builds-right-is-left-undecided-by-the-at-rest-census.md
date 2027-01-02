---
id: a-touch-that-a-boolean-builds-right-is-left-undecided-by-the-at-rest-census
kind: issue
title: A rod touching a block builds at the right volume, and the at-rest census does not finish on the result
status: open
opened: 2026-12-28
priority: P1
cost: M
---

Drawn for the glue door's unread pair (`work/boxfinish/two-tangent-faces-that-no-direction-parts-are-glued-though-the-touch-lies-on-neither.md`):
two bodies on tangent carriers, a plane and a rod or two rods, outside each other or nested, with an edge of one at a
distance `s` from the tangent line, along it, tilted or curved. 972 scenes, four operations each, at `f64`, ε 1e-9.
**86 of the 3,888 results have the right volume, and `topo::validate_pseudomanifold` over the body and its own records
does not say `Ok`** (2026-12-28; 100 of them on main at f563aab9b16, not sorted again). It is the same whether the glue door glues the pair or not.

| What it says | Results | The least scene |
|---|---|---|
| `CensusUndecidable`, `MayOverlap` | 72 | **a rod lying along the top edge of a block**: block x 0 to 1, y 0 to 1, z -0.6 to 0; a rod of radius 0.25 along y from -0.2 to 0.6, its axis at x = 0, z = 0.25; union |
| `CensusEscalated`, edge against edge | 6 | the block with its edge bulged toward the rod, an arc nearest at 0.9 of the glue door's strip; the rod nested (axis z = -0.25) and cut off at that place; union |
| `CensusUnsupported`, `CellOfPair` | 4 | the same bulged edge, on the line; the whole rod nested; union, and block less rod |
| `CensusEscalated`, edge against face | 2 | the block's edge tilted 0.3 over its length, 0.5 ε off the line; the rod cut to the other side; union |
| `BoundaryCrossesItselfUndecided`, `Curved` | 2 | a rod of radius 0.4 less a tilted-edged half of a rod of radius 0.25 inside it, touching |

On 8 more results a second operation, a brick cut out across the line, builds at the right volume and is then left
`MayOverlap`: a union with a bulged edge at 20 ε, the rod cut to the other side.

The first scene is an ordinary pose. The Boolean's own door gates at tier 3 alone
(`work/restfront/a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes.md`), so the result is
handed out. Near it: `work/boxfinish/the-census-leaves-a-rod-resting-in-a-bore-undecided-at-every-turn.md`, which is the same words of a
rod in a bore, and `work/onecopy/unions-of-two-near-flush-prisms-build-and-the-census-leaves-them-undecided.md`, of flat
sides within the band.

**Not looked at:** which reading leaves each pair open.

**Closes when** the first scene's result passes, and each other kind passes or is refused by the operation, with a row
for each.
