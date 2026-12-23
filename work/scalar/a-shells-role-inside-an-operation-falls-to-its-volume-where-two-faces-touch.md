---
id: a-shells-role-inside-an-operation-falls-to-its-volume-where-two-faces-touch
kind: issue
title: Inside an operation a shell's role falls to the sign of its volume where two of its faces read as touching, before any gate has searched the body
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by the designers of `[ev]` PR 10034 (which way a loop turns), 2026-12-23. Read in the code, not run.

`side_reader::aimed_ray` counts a ray's signed crossings of a shell. Two crossings on faces that do not meet refuse where their gap lies in band, but a gap that reads Zero is a graze (`RayHit::pair_as`, `crates/topo/src/solid_contain.rs:3033`): the ray is set aside, and where every ray is, the shell takes its role from the sign of its volume (DESIGN `[coincidence.booleans]`, "A shell's role is read from outside it", Ev on PR 5119).

At rest that is safe as far as it goes: two faces that touch, or nearly, are the gate's to find. But `crates/topo/src/pieces.rs` reads the same role to sort an operation's pieces into solids, before any gate has read the result. A lens-shaped piece thinner than ε, whose two faces touch, then becomes an outer shell or a void by the sign of a volume that may be rounding.

PR 10034 gives a loop's reading one condition that a shell's does not have: the sign of the area answers only where no movement within ε could reverse it. The question here is whether the shell's reading owes the same where an operation acts on it. The three designers differed: two would ask it of the shell as well, one held that a shell always bounds something. The clause for a shell is ratified as it stands, so changing it is Ev's. An earlier fork left the role reader as it is for a shell *wound the wrong way* (`a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10`, closed 2026-12-20); this is a shell with no definite side.

The same condition would also free the other side. A shell whose two faces stand 5ε apart is refused today, since their crossings lie in band of each other, although no movement within ε turns it inside out. Ev asked that of a loop on PR 10034 (2026-12-23), and there the strip reads. The clause has "It refuses only on two faces that do not meet whose crossings lie in band of each other", so this too is Ev's.

**Measure first:** build such a piece through a public door (a brick less a lens whose faces come within ε, or two bricks that overlap by less than ε), and see whether `pieces.rs` reaches the volume at all, or an earlier step refuses.
