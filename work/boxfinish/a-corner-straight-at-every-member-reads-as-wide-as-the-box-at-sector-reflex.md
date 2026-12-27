---
id: a-corner-straight-at-every-member-reads-as-wide-as-the-box-at-sector-reflex
kind: issue
title: A corner of a second split that is straight at every member reads as wide as the box at SectorRead::Reflex
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P2
pr: 11227
---

Found by the certification draws (`probe/leaf-draws` on
`boxfinish/probe-section-line-leaf-draws` at 622e7de6d9, never merge): 1,600
random splits, unions and subtracts of prisms over a box, judged by the
drive's own rule. On main d87b462692, eps 1e-9, 1,355 succeed over the box
and 1,282 of those certify. This row is 13 of the other 73. A draw is named
`<seed> #<index>`.

**What happens.** `SectorRead::Reflex` (`crates/geom-brep/src/sector_shape.rs`)
is open in the second split, or in a split after a subtract. At the nominal
and at three other members of each box it reads under 2.2e-15: the corner is
straight at every member. Over the box the expression does not reach the zero
form, and the number is up to three times the half-width.

**It is a reading's width and not the input.** Dividing helps, since the
width goes with the box, but at the cost of many leaves.

**Pose, the narrowest box: 2 #311.** A prism whose top moves by +-4.8e-6,
split twice: 2.7e-9 against a zero of 1e-9, where the members read 8.6e-17.

**Why the form freezes** is the cap, below. The splits' planes carry full mantissas,
as in
`work/sym/a-plane-poses-normal-read-off-a-face-is-opaque-to-the-unit-relation-at-sym.md`.

**It is not the edges' bare chords** (2026-12-25, measured). With each straight
edge leaving its corner on its course, whose direction is read off its two planes
as well, 13 draws still end at this reading, as on the same main without it.

**It is the symbolic tier's 256-bit cap** (2026-12-25, measured on main
`7f737785e56`). With one more attempt at a ring of 384 bits all 13 certify, 2
#311 among them, and nothing in this reading needs to change. What it waits on is
`the-default-ladder-has-no-wider-ring-to-try`.

**Done** when 2 #311 certifies.

**Closed** (2026-12-25): the drive's ladder asks a 1024-bit ring, and all 13
certify at its defaults, 2 #311 among them. Fourteen draws whose operation is
refused over the box still open at this reading first:
`a-straight-corners-reflex-reading-stands-open-at-a-1024-bit-ring`.
