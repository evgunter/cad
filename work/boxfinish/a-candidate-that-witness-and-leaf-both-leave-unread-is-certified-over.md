---
id: a-candidate-that-witness-and-leaf-both-leave-unread-is-certified-over
kind: issue
title: A candidate that witness and leaf both leave unread is certified over
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-26
---

**By reading, from the review of PR 11155 (2026-12-25). No pose of a whole
document is known.** A drive certifies a leaf whose record is its `f64`
witness's. A candidate left unread (`k_stats::CandidateRead::Unread`) is a mark
of that record, so a leaf that leaves one where its witness did not is split,
and one where both did is no difference and certifies
(`a_candidate_the_leaf_leaves_unread_is_split_and_one_it_answers_turns`,
`crates/editor-core/src/drive.rs`). But a candidate is unread for want of depth
or pieces as well as for what it is, and another member may settle it. Then the
leaf holds a member whose record is another, and whose body may be.

**The pose of one reader.** `stands::certified_in_face` cannot place a point
beside a spline edge that runs 1,000 times to and fro over one segment, at `f64`,
with no escalation
(`a_point_a_spline_edge_ran_out_on_is_undecided_with_no_escalation`). Where no
point of the complex reads a side, `boolean::shell_witness::complex_side`
answers `Against::NoSide` with the candidate unread beside it, at the witness as
over the leaf.

**The readers that can leave one**: `stands` (`climb_cells`, and the shells that
may enclose another), `census`, `loop_crossing`, `kept_reading`, `validate`,
`boolean::{glue, node, ops, point_touch, reduce, vtxfac}`, and `sweep`'s
`blend::reach`. Which of them leave one with no escalation, for a cause that a
member may not share, was not read one by one.

**A cure could stand in two places**:
- the drive, which would take a candidate that the witness leaves unread for a
  question of its own, so that no leaf certifies over it. A split does not
  change the witness, so that refuses the leaf, and every document that now
  certifies over one alike would have to be counted first;
- each reader, which would refuse at the witness where it ran out, or say apart
  "unread, and so at every member" and "ran out".

**Done when** no leaf certifies over one: a leaf that leaves one is split
whatever its witness holds, and a witness that leaves one refuses the drive once,
before any leaf.

## Counted (2026-12-26, main f53f2eb43b, the default ε)

A print in the drive at each certified leaf, and at each `f64` node that builds.

| Run | Certified leaves | Witness holds an unread candidate |
|---|---|---|
| editor-core's fast set | 140, in 55 tests | 0, but for the row that plants one |
| the survey's sketches, cut, ±1e-3, 31 of 37 (6 did not end within 50 s) | 25 | 9 |
| the 35 corpus documents, built at `f64`, not driven | – | 3 documents |

- **All 9 are `bool_glue_pairs`**: a slab's plane across a cylinder wall, in every
  sketch with a curved wall that certified. `glue::distinct` answers unread where
  `verify_distinct` ends `Unsupported`. It gets there past decided readings alone
  (the tilt decided nonzero, no shared rim, no coaxial circle, each of which
  refuses in band) or by the pair's kinds, so every member of the leaf shares it.
- **The corpus**: `boss_union` (3, glue), `axis_projection` (2 glue, 3
  `bool_section_pairs`, 3 `bool_node_pairs`) and `revolves_on_one_axis` (2 and 2).
  The last two searches' refusal is `CoincidentSurfaces`, decided.

So a drive that refused each unread candidate, and nothing else, would lose every
curved wall that certifies once it is cut.

**The readers answer those now.** A pose that is decided to hold no curve of
tangency, and two walls decided one surface, are answers and no longer unread
(`geom_brep::CoaxialRead`, `geom_brep::Crossed`, `section_table::sectionless`).
Counted again on main 8237e5e7b9, the 37 sketches cut at ±1e-3: 33 end, and four
have no body at the nominal. 19 certify whole and two in part, 38 leaves in all,
and none has an unread candidate at its witness. Every sketch that certified
before still does. The three corpus documents hold none at `f64`.

**Not seen by it**: the slow set, topo's and sweep's rows, any other ε, a corpus
document over a box, and a reading that ran out and left no mark
(`an-agreeing-ladder-passes-a-face-whose-search-for-a-point-was-left-open`).
