# EMBEDCORNER: review of horn-beside-vertex (PR 9516), first review of a sequential DUAL unit (letter M)

**What you review:** PR 9516, `embedcorner/horn-beside-vertex`, frozen head `3292b18592` (base main).
Row: `work/embedcorner/a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure.md` (P0).
Implementer brief: `briefs/horn-beside-vertex.md`. Common terms: `briefs/review-duet-common.md`.

The unit adds `horn_graph`, a read-alone arm in `graph_read`'s straight-other-edge
branch: for a plane face whose curve is the shared edge and whose other edge is a
line (one use) that runs back across the columns the curve came by, and where
tier 3's tie at V (`lens_leaves`) puts the curve on the line's face side, the
cell is read from the curve alone. This changes which arm `graph_read` chooses.

## Claims to falsify

1. **The read-alone arm is sound.** The argument: every column of R the line
   meets holds the curve's own run from V; `lens_leaves` puts that run strictly
   past the line toward the line's face in every column of R; the loop turns back
   along the ray at V so the face lies between the edges; so the line lies on the
   curve's face side wherever it is in R. Check: is "every column the line meets
   holds the curve's run" decided, or assumed from the cell shape? Is
   `lens_leaves` decided over the whole cell rectangle (`cell`), at second order,
   with certified rounding? What if the curve leaves R through a side the line
   doesn't, or turns past a quarter? A face where the line is NOT on the curve's
   face side somewhere in R and the arm still fires is a MAJOR.
2. **The `Undecided` precondition is really redundant with the tie.** The PR keeps
   it as a filter with no mutant. Try to red something by dropping it.
3. **The one-use line and `line_advances(.., toward(!onward))` guards** — pinned
   by `a_line_continuing_its_curve_is_not_admitted_by_the_tie`. Is a line that
   advances back but bends (a polyline of several lines, a line with two uses on
   a seam) excluded correctly?
4. **No verdict moves outside the witness family.** editor-core refusing unions
   went 19 → 9, none newly failing; verify that the ten unions that now pass are
   right (no Crosses masked), at the gate. Check the census.
5. **The owed body row.** The unit owes a topo body row for the witness shape in
   the program's poses; the lane built none (no builder for a line–arc cusp
   solid). Is that an acceptable deviation? Is it scheduled (style Q6)? Could a
   body row be built from existing fixtures (the witness's own solids, turned)?
6. **The new refusal and filed rows.** The witness now refuses at
   `Uncertified{10v3,16v1,Vertex(14v1),Departure}` (two coplanar horns tip to
   tip), filed as P0 `two-plane-horns-meeting-tip-to-tip-at-a-vertex-shared-alone-are-not-parted`,
   and P3 `a-plane-horn-of-two-arcs-is-read-by-no-corner`. Are those traces right?
   Does PR 9515 (horn cut at a vertex alone) already part the tip-to-tip pair
   when merged? Try the merge with 9515.
7. **`cover-kind-match` rename** (`reach`/`shared` → `cell`): is the rename
   honest (the region is the cell, not a bound read off the kind), or does it
   dodge the gate?
