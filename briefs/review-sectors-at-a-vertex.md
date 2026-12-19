# EMBEDCORNER: review of sectors-at-a-vertex (PR 9515), first review of a sequential DUAL unit (letter M)

**What you review:** PR 9515, `embedcorner/sectors-at-a-vertex`, head `a9ec510863` (base main; the unit froze at `c0e6f717e0`, and the two commits since are merges of main only).
Row: `work/embedcorner/two-plane-faces-at-a-vertex-alone-a-corner-sector-against-a-side-through-it-are-parted-by-no-separator.md`.
Implementer brief: `briefs/sectors-at-a-vertex.md`. Common terms: `briefs/review-duet-common.md`.

The brief expected a new separator; the lane instead changed the presentation:
in `present_plane_corner`'s `OnShared::Alone`, a horn's reach along its line is
cut at V (zero `Point` instead of `Through`) under three guards: (1) O leaves
the line forward (`leaves_line`, start conceded within the band), (2) no wall
beside, (3) no far corner in reach. `planes_through`'s `([],[])` branch
(`wedges_apart`) then parts the horn from a coplanar sector.

## Claims to falsify

1. **The cut region holds the face's whole part of the cell.** The argument:
   with (2),(3) only E and O are in reach; E lies on its own side of V; by (1)
   O in R lies at x > vx past its start; so R ∩ {x < vx} holds no boundary and,
   connected to R's below-the-line part, lies outside the face. Check each step,
   especially: is "connected without crossing a boundary" true when R's part
   below the line is empty or thin; does `leaves_line` decide over the whole R,
   not at a sample; what about the conceded start within the band (can O's
   start sit at x < vx by up to the band and the face poke into the cut part)?
   Mutant A reddens `every_sampled_face_point_lies_in_its_quadrant`; try to
   find an input that passes all three guards and still reddens it.
2. **`Point(XLo|XHi, YLo, V)` is the right zero, for both `vertex_first`
   orientations**, mirrored charts included.
3. **The never-parted rows are the right negatives.** Sectors overlapping the
   horn (−30°–30°, −90°–10°) must never be parted. Is there an overlapping
   sector, or a non-coplanar partner, that the cut lets `wedges_apart` part
   wrongly? A wrong-way Embedded is a MAJOR.
4. **No verdict moves outside the witness family**, at 1e-6 / default / 1e-12.
   The PR reports full kernel suites green; check the census and at least one
   suite on a run of your own where you can.
5. **Coupling with PR 9516 (horn-beside-vertex)**, which adds `horn_graph` in
   `graph_read` for a horn whose curve is shared, and PR 9520, which changes
   `corner_of` for closed edges. Both touch horn/corner readings in
   injective.rs. Does merging 9515 with 9516 change either's argument (e.g. a
   horn now read alone at V reaching `wedges_apart` from `horn_graph`)? Try
   the merge.
6. **The filed follow-ups are honest.** `a-horns-line-read-from-both-ends-keeps-its-reach-past-a-vertex-alone`
   (P2) and the 1e-12 Interval refusal row: are they real remainders, and is
   any of them a soundness gap rather than a liveness one?
