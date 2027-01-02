---
id: a-charts-critical-point-is-read-past-the-band-on-its-greatest-value
kind: issue
title: A chart node's lone critical point is read past the band on its value's greatest magnitude, where its enclosure may straddle zero
status: closed
opened: 2026-12-18
priority: P3
cost: C
closed: 2026-12-26
pr: 11476
---

Filed from the fix pass of PR 9559 (SECTCONE, `sectcone/crossing-tangency`), whose review found the same shape in the cone pairs' tangency reading (`ssi/crossing.rs` `tangency_in`, fixed there).

`crates/geom-brep/src/ssi/node.rs` `read_point` decides the lone zero of `∇φ` against the band on `Read::ceiling`, which `read` takes from the value's greatest magnitude over the box (`phi.ceiling_metres(value.lo().abs().max(value.hi().abs()), q)`). That supremum supports a `Zero` decision. It is also read for `Positive` (`Isolated::Past`, "no point of the section"), and there it says nothing where the enclosure straddles zero: a box the operator stopped contracting wide can read `Past` for a critical point on the partner.

Measured in the sister reading: 45 of 1 600 true crossings of random cone × rod poses read off the partner over a held box `5e-4` wide, value `±4.08e-4` (review A of PR 9559). Not measured here.

The work: decide `Past` on the value's least magnitude (zero where it straddles), as `tangency_in` now does (`ssi_crossing_off_partner`), and read the rest undecided. Whether `Past` is consumed anywhere as a definite exclusion decides the priority.

Sweep for the shape (`Margin::of(…lo().abs().max(…hi().abs()))` read for `Positive`), at PR 9559's head: `ssi/crossing.rs` (fixed), `ssi/certify.rs` `cube_ends`'s `on_partner` (reads `Zero` only: sound), this site. The other `lo().abs().max(hi().abs())` sites in `crates/` read a magnitude for a scale or a slack, not a decision.

That pattern cannot match a supremum taken elsewhere and handed in as a margin. A second pass over every `decide_magnitude` call in `geom-brep/src` found this site's `ceiling` the only one built from an enclosure's greatest magnitude; the others read a point distance (`dihedral_side.rs`), a sine (`enters.rs`), a reach (`spline_implicit`) or a levered touch (`row_contact.rs`), which were not checked further here.

## Closed (PR 11476, 2026-12-26)

`Past` was consumed nowhere as an exclusion: `node::decide` answers no
node there, and `sweep::critical::decide` goes on halving. So no answer
was wrong, and the variant is renamed `NotWithin`, which is what the
reading shows. Reading it undecided would have made the sweep decline a
cell that it halves today.
