---
id: a-lofts-junction-is-described-by-what-its-certificate-answers
kind: issue
title: A loft states a junction on one wall where the shared row's certificate refuses, so an undecided class picks another description
status: parked
opened: 2026-12-23
priority: P1
cost: M
blocked_on: [a-rows-certificate-and-the-check-at-rest-read-its-contact-over-different-lengths, an-unread-edge-is-left-unmarked-not-refused-at-rest]
---

`state_junction` (`crates/sweep/src/loft.rs`) first states a junction as the row of both its walls. Where that description's certificate refuses (`ContactTurns`, `NotTransverse`, or an escalated `Transversality`), it writes the junction again as a curve of one wall. So a certificate's verdict selects a construction, which `crates/geom-core/README.md` forbids in those words.

**What goes wrong.** Over a box of parameters the class may be undecided where the `f64` witness decides it. The box then builds another description than its witness, and the leaf is lost. At one scalar, an undecided class passes with no finding.

**What closes it.** The junction is always stated as the row that it is by construction. An undecided or mixed class is then what the certificate says: a typed refusal, or an escalation over a box. Some lofts may build today only through the fallback, so take a census first (`sweep`'s loft rows, the tour's lofts cell, klein, the ducts, the teapot): which bodies reach the second write, and by which of the three answers.

Found by a designer weighing C7's rule on two copies of one row (PR 9843's question). Read, not run.

## Census, 2026-12-23: not built, because it would refuse valid bodies

Taken on `main` at `c0ebea16df` and again with PR 9707 (`15ca9d2c42`) merged. Every loft was logged with its junctions, its answer and its finish. **PR 9707 empties none of the list.**

**Bodies in the tree that reach the second write.** No valid one does.

| Body | Answer | Today |
|---|---|---|
| `degree1_loft_slabs`, the arc refined at non-uniform breaks at v-degree 2 | `ContactTurns` ×3, `ContactUndecided` ×2 | refused `MixedDihedral` |
| `self_intersection_proves_injectivity`, the carvetail (2 rows, `f64` and `Interval`) | `ContactTurns` ×5 | only constructed, never finished; the rows read it as crossing itself |
| `a_loft_refusal_asks_for_what_the_loop_can_take` (left the tree; `git show f89a44d0aeb:crates/editor-core/tests/<it>.rs`), a circle split in 4 against a rectangle, either way up | `ContactTurns` ×4 | refused `MixedDihedral` |
| the same file, a round of 2 arcs (circle, split circle, semicircles) against the keyhole, either way up | `NotTransverse` ×2 | builds, but its walls cross each other between the sections, so it is no valid body (`the-at-rest-gate-certifies-embedding`) |

The demo tour's 33 lofts (skinned, klein, project box, teapot, lily) state every junction as a shared row, on both trees.

**Valid bodies outside the tree that would be refused**, each built and finished, by a probe, alike on both trees (instrument, probe and logs in `/root/.local/share/cad-work/loft-junction/census/`):

| Body | Answer | At rest today | The reading that is missing |
|---|---|---|---|
| A slot bar (stadium, r 5 mm, straights 20 mm, 1 m long) written through the path doors, its second straight 1e-11 to 4.6e-11 m too long; also r 50 mm, straights 100 mm, 1 m long, 1e-10 to 4.6e-10 m | `NotTransverse` | valid, the junction unmarked | the first, below |
| A rod of 4 arcs, r 10 mm, 1 m long, one bulge off by 1e-9 to 4.6e-9 | `NotTransverse` | valid; smooth at 1e-9, unmarked above | the first |
| The same with r 1 m, 0.1 m long, one bulge off by 2e-8 to 4.6e-8 | `ContactUndecided` | valid, transverse | the first |
| The first rods tapering by 1.2, 30 m long, a bulge off by 2e-10 | `ContactTurns` | valid, unmarked | the first |
| A square with a fifth vertex leaving a side's middle as `0.05·v²`, v-degree 3 | `ContactUndecided` | valid, unmarked | the second |

1. **The row's certificate levers the contact at the edge's own extent and at no other arm** (`row_contact` in `crates/geom-brep/src/row_contact.rs` passes `extent` as both the crossing's arm and the touch's reach). The fold at rest levers a crossing at the reach of the wedge folded with each chart's curvature arm (`WedgeWalk::crossing_arm`), and a touch at the wedge's reach. So the two decide one junction differently: the 1e-9 rod reads smooth at rest and 1.7e-9 m, in band, at the certificate. A sine between ε and 10ε over the edge's length has no class there at any depth.
2. **A crease that closes at an end whose first order leans the other way by less than ε as a distance** (2.7e-10 m here, from the skin's chord-length parameters). C7 calls it a crease. When the census was taken the reader conceded lower orders only where they were within the band as a sine, and halved 10 times at most. Since PR 10403 it reads the lean over the whole edge and halves 31 times, and what is left is a lean past ε at the reach that is within it as a distance.

The first is the smaller step, and it alone does not close the row: some of those junctions are unmarked at rest too, so the fold cannot read them either. With an unread junction the certificate has to answer something other than a refusal, or the reader has to read it (`an-unread-edge-is-left-unmarked-not-refused-at-rest`).

**One correction to the finding.** Over a box a strut held in values with width does not reach the second write: `one_row` answers `Nets` first. The box parts from its witness there, not at the certificate.
