---
id: a-round-shell-whose-end-moves-spends-its-cavity-gates-pair-budget-over-a-box
kind: issue
title: Over a box an end disc and a cone's wall, or a scaled torus's, are never parted at the shell's gate, which runs to its pair budget and past 7 GB
status: open
opened: 2026-12-27
priority: P1
cost: H
---


A round bar of radius 0.5 and height 1, shelled with a wall of 0.05 that moves
by ±1e-7. The shell's cavity gate (`topo::shell::cavity_embedded`, asked at the
box scalar alone) does not end: the process passes 7 GB and dies. Of the 65,536
pairs it may read, each reading makes new symbolic nodes, which the drive's
session keeps.

- **Where.** Every pair of the cavity's end discs with its round walls is split
  by `CertificateArm::Departure` at their shared rim, at every depth down to
  the floor of 39 and past it (`crates/topo/src/clearance.rs`, `Bound::pair`):
  81,000 splits, all plane against cylinder, before memory ran out. The disc,
  the rim and the wall's end all move with the wall's thickness.
- **What parts it from the bodies that pass.** With the bar's radius moving and
  its ends still, the same pairs certify at their roots, at ±1e-7 and ±1e-5,
  with six splits in the whole body. With the thickness moving by ±1e-10,
  inside the band, they certify too. So the certificate reads the rim's place
  along the axis as an enclosure on each face, and the two do not cancel. That
  is inferred from these two and not read in `injective.rs`.
- **The same** on a pot and on a dome, closed or open, the wall's thickness or
  the base's height moving: each passes at ±1e-10 and runs past 5 GB at ±1e-7.
  A shelled block, whose ends move too, certifies whole at ±1e-3: two planes
  are parted.

Two things are wanted: the certificate reading a rim that both faces hold as
one, wherever it stands; and a gate that stops before it takes the machine's
memory. Look first at how a plane's pair reads its shared edge there.

## What is left (2026-12-28)

The cause was the carrier arm's distance: the wall's zero side, on the disc's
plane, is read off two enclosures of one height. Tier 3 now proves, as an
identity, that a crease's image on one face lies on the other's surface
(`topo::Tier3Facts::on_surface`), and the arm asks that where the distance does
not show zero. A rod, a pot and a dome are embedded over a box in the pairs that
a member takes, and a rod whose wall moves certifies in 3 to 5 s.

Two walls keep no proof, and are read as they were. Over a box they refuse
`EngineRefusal::Budget`, at the rim of an end disc:

- **A cone's**, in both poses tried (the base's height moves, or the whole
  frustum scales). Its image on the disc's plane does not prove. That the
  slope's sine and cosine square to one does prove, so that is not what is
  missing. Which part does is not traced: the row's height along the slant, by
  the held point and the slope, is the next to ask.
- **A torus's, where the whole body scales.** Where the base alone moves, it
  proves.
