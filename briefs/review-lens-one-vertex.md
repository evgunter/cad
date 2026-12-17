# EMBEDCORNER: review of lens-one-vertex (PR 9520), first review of a sequential DUAL unit (letter M)

**What you review:** PR 9520, `embedcorner/lens-one-vertex`, frozen head `40b7b03c4d` (base main).
Row: `work/embedcorner/a-lens-closed-at-one-named-vertex-is-read-by-no-corner.md`.
Implementer brief: `briefs/lens-one-vertex.md`. Common terms: `briefs/review-duet-common.md`.

The unit lets a lens whose two tangent edges are loops closed on one vertex V be
read at V: `Tie::ends` (from `TiedVertex::from_start`) says which end of each
edge a tie is; `LensVertex::tied` matches by edges and ends; `corner_of` gains
`closed_lens` and `closed_beside`; `through_of` reads a closed lens's shared
loop whole; `chord_on` takes a closed O's far end F as V. Files: injective.rs,
rest_facts.rs, tied_vertex.rs.

## Claims to falsify

1. **Every new corner refuses unless tier 3 holds a tie at V between the two edges
   at the asked ends.** Check `tied` → None → Unpresented on every new path.
   Find a closed loop pair at V with no tie, or a tie at the wrong ends, that is
   still presented.
2. **The two ends of a closed lens are read separately, each from its own tie.**
   A curve's run must never be read twice from one end with the other unread.
   Check `LensVertex::end`, the flip at the far copy in `present_line_corner`,
   `present_plane_corner`, `lens_graph`. Is `from_start` correct for a closed
   edge whose start and end are both V (which end does `Leaving::plus` mean)?
   Mirrored charts and reversed edge orientation.
3. **`through_of` over the whole turn of a closed loop** is sound: the loop is
   read from its start over its whole turn — is the loop's parameter range and
   orientation certified, and is "not as a conic continuation" the right
   distinction?
4. **`chord_on` with F == V** leaves the read edge out of F's walls. Could that
   drop a wall that bounds the face?
5. **Naming is by vertex key, never by distance** (`rf.ends[0] == vertex`).
6. **No verdict moves outside the witness family.** The lane's local run saw three
   unrelated failures (`face_normal::no_source_file_folds_the_bit_by_hand`,
   `every_withdrawn_tolerance_stays_withdrawn`, `square_wall_arm_agrees_with_the_traced_section`)
   not in CI — are they really unrelated (local artefacts) or real on the head?
   Check the census.
7. **Removed pieces.** Three pieces of an earlier version stayed green under every
   mutant and were removed. Is anything left that is equally unpinned?
8. **Coupling** with PR 9515 and 9516 (horn readings in `present_plane_corner`
   and `graph_read`): does the closed-edge `corner_of` change interact with them?
9. **Filed rows**: `work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`
   (outside the fence) and the P3 multi-tie row — honest remainders?
