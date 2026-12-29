---
id: a-strip-sharing-both-long-sides-with-one-partner-is-read-by-no-presentation
kind: issue
title: A plane strip sharing both its long line edges with one partner (a cylinder it is tangent to along a ruling) is read by no presentation: no one side holds the zero, so the conic-tip pairs still spend the pair budget
status: open
opened: 2026-12-12
priority: P2
cost: M
refs: [a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget, no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth]
---


## Finding

From `embedcorner/strip-middle` (2026-12-12), measured through the
gate's ask logged and passed (`embedwalk/budget-remeasure-instrument`'s
hook, on `embedcorner/strip-middle-measure`, MEASUREMENT ONLY), with a
count of each `Unpresented::Local` exit by its line.

`present_plane` (`crates/topo/src/injective.rs`) now reads a strip's
middle (two line edges with no common end) on the shared edge, capped at
the other. Where **both** edges are shared it answers
`Unpresented::Local`: no one side of the rectangle holds the zero, and
a presentation's zero is one side, a corner of two adjacent sides, or a
point, never two opposite sides.

The four `sweep` `a_closed_conic_in_the_partners_face` tests of the
strip-middle row's 2026-12-11 section are that case. The plane face
(`3v1` against cylinder `4v1`, and `8v1` against `7v1`) is a strip
`6e-6` wide that shares both long line edges with the cylinder. After
the strip-middle unit every refusing ask is unchanged, `Budget(Pairs)`
on the same pair, and 65,226 to 65,354 of its departure reads refuse
at the strip-middle arm. On `review3_a_meeting_off_the_carrier_says_so`'s
two refusing asks, traced by line, all 65,312 are the both-shared
return. The three long tests were read from their first 20 to 28 asks
(stopped past 27 minutes), each refusing ask the same pair and count
as before the unit.

## What a fix needs

A presentation with two opposite zero sides, which every separator
then reads as vanishing on both. Even then the pair may not part: the
plane lies on the cylinder's tangent plane along the ruling between
its sides, and bounds with it a sliver at most `(3e-6)² / (2 · 0.3) ≈
1.5e-11` thick. A first-order separator between a plane and a cylinder
tangent to it there is
`embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth`'s
shape. So this row is that row's ground first: decide there whether
the pair parts at all before a two-sided zero is built.

## Correction and what reads it (2026-12-23)

The `1.5e-11` above is the strip's distance to the whole cylinder. The
partner face is the rest of the turn, not the short piece over the strip, so
the strip is clear of it but at the two shared edges, and leaves each at
nearly a straight angle. No two-sided zero is needed: near one edge alone the
strip is a strip's middle, on that edge and capped at the other, and the
pair is parted there. `injective::parted_at_one_edge` asks so
(`embedgate/two-shared-sides`).

That passes the tests' operand. The bodies the tests build from it still
refuse, on other pairs not yet traced: `7v1`/`8v1`, `11v1`/`12v1`,
`12v1`/`13v1`, `9v3`/`12v1`.
