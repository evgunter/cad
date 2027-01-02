---
id: a-round-shell-whose-end-moves-spends-its-cavity-gates-pair-budget-over-a-box
kind: issue
title: Over a box a plane and a round wall that share a moving rim are never parted at the shell's gate, which runs to its pair budget and past 7 GB
status: closed
opened: 2026-12-27
closed: 2027-01-02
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

## Closed (2027-01-02)

PR 12089 cured it. Tier 3 holds how far a cap's rim stands from the cap's plane
and how far the wall's image stands from the rim, and the embedding question reads
their sum where the wall's own value is as wide as the box (`injective`'s `Rests`).

On main 6290b964f24, in the pairs that a member takes: a rod whose height moves by
±1e-7 to ±1e-3, a dome's base to ±1e-3, a pot's and a barrel's to ±1e-5, a
frustum's to ±1e-7. And each shells over ±1e-7, its wall moving or its base: the
rod, the dome and the frustum in 3 to 5 s, the pot in 3 to 8 s.

The second thing wanted, a gate that stops before it takes the memory, is not
done: `a-domes-shell-beside-its-walls-critical-thickness-spends-the-gates-whole-pair-budget`.

Rows: `sweep`'s `a_round_bodys_moving_rim_is_signed_off_its_cap`, beside
`a_boxed_pins_caps_are_signed`.
