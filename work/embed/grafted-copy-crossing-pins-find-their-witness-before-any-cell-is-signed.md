---
id: grafted-copy-crossing-pins-find-their-witness-before-any-cell-is-signed
kind: issue
title: Rows whose doc says what they are red under, and are not: the eight grafted-copy crossing pins sign no cell before their witness, and others in the suite are unaudited
status: open
opened: 2026-12-09
priority: P3
cost: M
---

## Finding

Filed by lane `embedcone/apex-planes` (2026-12-09, PR 8840's fix pass).
A crossing pin guards a certificate arm only where the walk signs some
cell before it reaches the witness: a wrong certificate there would
hide the crossing. A copy grafted as a second shell (`topo::graft_disjoint`)
shares no cell with the first, so its faces are parted by distance
alone, and no arm is asked of them.

Measured with each `Crosses` verdict's receipt printed (hosted
`probe.yml` run `48485327670`, branch `embedcone/apex-planes-fix-measure-b`),
`crates/sweep/tests/self_intersection_proves_injectivity.rs`:

| pin | owner (first commit) | splits | cells certified | `rates_on` calls |
|---|---|---|---|---|
| `footballs_crossing_beside_an_apex_never_read_embedded` | EMBEDWALK | 0 | 0 | 0 |
| `two_half_cones_through_one_another_cross` | EMBEDCONE | 0 | 0 | 0 |
| `two_slivers_cut_through_a_cones_apex_through_one_another_cross` | EMBEDCONE | 0 | 0 | 0 |
| `a_ball_through_a_split_cylinders_wall_and_cut_cap_at_its_section_crosses` | sweep split rows | 1 | 0 | 0 |
| `a_roof_folded_across_a_blocks_corner_crosses_it` | injective wedge plane | 4 | 0 | 0 |
| `a_copy_pushed_through_a_tangent_joint_crosses` | EMBED | 4 | 0 | 0 |
| `two_stepped_rings_through_one_another_cross` | EMBED | 6 | 0 | 9 |
| `two_thin_slabs_through_each_other_cross` | (thin slab rows) | 4 | 0 | 0 |

Every one finds its witness with no cell certified. The two EMBEDCONE
rows say so in their docs on PR 8840. The same lane measured twenty
grafted pairs of cone slivers, turned and shifted about the apex
(`fm_offset_slivers_under_mutants`, run `48488025777`): each reads its
crossing identically under the correct centred rate and under every
wrong form of it, with no `rates_on` call before the witness.

## What is needed

For each row whose doc claims to guard an arm, either a crossing the
arm decides, or a doc that says the row guards only that two shells are
never read embedded. A flap hung from a vertex is not enough: 45 flaps
hung from a cone's apex on its cut plane reach the centred rate (10 to
91 evaluations, 5 to 114 splits before the witness), yet read
`Violated` under every wrong form of it as well as the right one (runs
`48485609081`, `48486800627`), because the flap is found clear of the
apex. The shape that is decided is two faces sharing an edge, with the
crossing inside the cell beside that edge, so the cell is signed only
if the arm reads it wrongly (for the cone, `work/embedcone/a-body-level-crossing-through-a-cone-apex-along-a-planes-second-ruling-is-unbuilt.md`).
`footballs_crossing_beside_an_apex_never_read_embedded` is EMBEDWALK's
(its first commit is `embedwalk: review fixes for the spindle window`).

## Merged from `a-rows-red-if-clause-names-a-failure-it-never-produced` (2026-12-24)

The class is wider than the eight pins. A "Red if X" clause is a claim about
a mutant, and where X was never built and run the row reads as a guard that
it is not. PR 8394's review found one:
`split_section_rings::a_block_through_a_seam_corners_section_face_beside_its_arc_never_holds`
stayed green with every kept run read a thousand times too long, and was
re-worded.

So audit the "never holds" and "never reads embedded" rows beside certifying
arms (`self_intersection_proves_injectivity`, and the rows beside each
departure, carrier and corner arm): run each under the mutant that its clause
names. Where it stays green, re-word it to what it measures, or build a row
that the mutant reaches.
