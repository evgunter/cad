---
id: a-cut-by-a-tool-of-two-solids-that-touch-short-of-the-target-parts-over-a-box
kind: issue
title: The names of a cut by a tool of overlapping solids move as the target does, since the tool is joined only where the target's box reaches the overlap
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2027-01-02
pr: 11337
---

**Two faults were found here.** The box that parts though no member differs is
`a-cuts-tool-is-joined-by-boxes-so-a-box-parts-where-no-member-differs` now. This row keeps the names.

**The document** (main f17056fb340). A bar over `x` in [0, 3], `y` in [0, 1], `z` in [0, 1], and a prism (2, 3), (2.6, 0), (4, 0),
(4, 3) over `z` in [0.25, 1] overlap, and are assembled. They are cut from a block over `x` in [-1, end], `y` in [-0.5, 0.5],
`z` in [-0.5, 1.5], which is 0.4 clear of the prism. With the end at 2.001 the block's box meets the prism's, the two are
joined, and 2 of the cut's 51 names are for the prism's edge, where the bar's is meant. At 1.999 they are not joined, and the
names are right. With the prism over `z` in [0, 1], 4 are. `tool_parts` (`crates/topo/src/boolean/nary.rs`) joins two solids
only where their boxes meet in the target's.

**Before PR 11914** (main c5a3ad92638) 9 of the 51 moved, and a drive over the block's end at 2.0001 ± 1e-3 certified one leaf
over members with other names. On main since, none of 120 documents of this kind certifies over such a member.

## Joining them wherever the target is was tried, and does not pay (PR 11981, closed unmerged)

Near and far agreed then, on the wrong names, and cuts were lost. A joined solid's face has a new outline, and the cut may not
be able to read it, though the target meets only the part that it could read before. A ball of radius 1 at the origin with
something through one side, 7 tools, 2 orders, 7 targets each: **main builds 90 of 98, and the PR 62**. None was gained, and the
62 have the same volumes. Lost of 7 targets, in each order:

| Second solid | Lost | Word |
|---|---|---|
| a rod along `x`, its axis at `y` = 0.1 | 4 | `FallbackExtentUnsupported` |
| a rod along `x`, its axis at `y` = 0.2, `z` = 0.1 | 4 | the same |
| a rod along `z`, its axis at `x` = 0.1 | 3 | the same |
| a wedge | 3 | `SectionLoopMixed` |

Main has the same limit once the target's box reaches the overlap
(`a-cut-by-joined-solids-refuses-on-a-face-of-theirs-that-it-could-read-before`).

What the PR's review measured beside that, at `f64`, against main a0439cad325 (tools of 3 to 5 solids, 4 targets each):

| Drawn from | Cuts that main builds | Lost | Tools that lose one |
|---|---|---|---|
| bricks and wedges, whole and half numbers | 5,926 | 11 | 3 of 1,500 |
| the same, general position | 4,800 | 0 | 0 of 1,200 |
| with rods and balls, whole and half numbers | 4,639 | 185 | 58 of 1,200 |
| with rods and balls, general position | 4,796 | 11 | 5 of 1,200 |

- All but five say `ToolFuseRefused`: the union itself refuses. Most often `CurvedPierceUnsupported` (91 cuts) or
  `ClassificationInvariant` (21) stands under it. Not compared: how many of these main refuses with the target near.
- Two solids of which no reading says how they stand refuse the cut too, where a third joins them out of the target's reach
  (2 tools).
- The wrong name reaches plainer tools than the prism above, 2 of 51 names each: two bars of one section over [0, 3] and
  [2, 5], three such bars in a row, and two flush wedge-like prisms.
- A ball and three rods, 3 clear of the target, took 13.9 s, where main takes no time, and 15.3 s with the target near.
- 11,356 cuts of 25 other kinds came out alike, and no body was wrong in about 32,000.

## What cures the names

PRs 11316 and 11337 name each edge that a cut keeps of a joined tool by where it lies. On a trial merge of the two with main,
the names of the document above and of three like it, in both orders of the solids, are right near and far, and the same: 0 of
51 differ in all eight.

## Closed

PRs 11316 and 11337 are on main. **The wider draw** (main f563aab9b16, `f64`): a bar and one or two more parts across its far
end, each a wedge, a triangle, a hooked prism or a rod, flush with the bar or not, in every order of the parts, cut from a
block that ends at 1.999 and at 2.001. 1,600 documents, 6,292 cuts:

| | Before the two PRs (main 405b44efc9d) | Main f563aab9b16 |
|---|---|---|
| the same names near and far | 5,884 | 6,266 |
| other names | 352 | **0** |
| builds far and refuses near | 26 | 26 |
| refuses both | 30 | 0 |

No cut's names follow the order of the parts. The draw says that near and far agree. That the names are right was held against
coordinates for the eight documents above, and for what the two PRs changed in BORDERS' 1,130 scenes.

The 26 are one refusal of the uniting, in 13 documents:
`a-union-refuses-with-the-bar-last-where-a-rod-touches-the-plane-of-a-prisms-bottom`.
