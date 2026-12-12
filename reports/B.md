# Designer B — first report (2026-12-12 20:09Z), verbatim

## For Ev

**Recommendation: none of this needs a new ruling (likely).** All three rows come from one reading that DESIGN already promises and the code doesn't fully have. The reading is in "A side, and the order it is read at", which you approved on PR 8624. It covers a plane face's corner where a line and an arc leave a vertex tangent. There the corner is read from the edge the other one bends onto, at order two:
- At a **straight corner** (the line runs on into the arc) that is "the proof's tangency". It is read by the bend's sign plus a depth decided within ε.
- At a **horn** (the line and the arc leave along one ray, with a sliver of face between them) it is "the body's tangency". Tier 3's kept tie says which way the arc parts.

The code reads the straight corner only on an unmerged branch. It has no horn reader. And it asks the corner reading only when the pair shares the line. So a vertex shared alone reads nothing, and neither does the distance path (where nothing is shared). The fixes are implementation the orchestrator can dispatch. One clause could later need you (last bullet below), but only if a measurement shows it's needed.

**Terms.**
- *Read from the line*: the face's part of the cell is taken as the cell cut to the line's face side.
- *Zero*: the side of that region that lies on what the two faces share. The separator must vanish there.
- *Departure path*: the walk for two cells that touch a shared edge or vertex.
- *Distance path*: the walk for two cells that share nothing, parted by distance.

**Premise corrections.**
1. **The brief misses work in flight.** The unit `a-straight-angle-corner-of-one-face-is-read-one-order-up` builds exactly the straight-corner reading on branch `embed/corner-order-up` (last commit today, no PR yet). The rows were measured on main without it. (sure)
2. **Row 3's "parts only at second order" is about the pair as presented today, not about the body.**
   - The partner B's plane holds the line L. So on A's plane, B's carrier is a fixed multiple of the distance to L's line.
   - Once A's corner is read from L (the arc decided at order two onto A's face side), B's carrier signs A at **order one**: the rate across L is the sine of the crease.
   - The second order lives in A's own corner, not between the faces. I predict the branch clears row 3 as it stands. (likely; not run)
3. **One concept or several:** one reading, plus places it is never asked:
   - **Row 1:** the distance path asks the corner with nothing shared, and no corner is read then.
   - **Row 2, forms 2 and 3:** the vertex is shared alone. The line reading needs the line to be shared, and the quadrant reading needs a transverse corner.
   - **Row 2, forms 1 and 2:** the horn has no order-two reader at a single end. Today it exists only for a lens (tangent at both ends) and reads tier 3's tie there.

**Option A (I lean this way): one corner reading per face and cell, whatever the pair shares.**
- *What it makes true:*
  - The edge whose face side holds the other bounds the face's part of the cell. That is decided at first order, or at order two where the edges are tangent: the bend and depth at a straight corner, tier 3's tie at a horn (read as half a lens).
  - What the pair shares only names the zero:
    - the line's side where the line is shared;
    - the side through the vertex where the vertex is shared alone;
    - nothing on the distance path, which needs only the region.
  - Where neither edge bends onto the other's face side, or the bend is within the band, the two are read as one run through the vertex, as today.
- *Worked example:* row 1's cell holds the line y = 1, the arc, and their vertex (0.8, 1). On the distance path it gets the part y ≤ 1 cut to the cell, instead of the whole cell.
- *What it leaves open:* forms 2 and 3 may still need the faces themselves parted at order two (next bullet).
- *Reversible:* yes. It only adds readings.

**Option B: patch each site.** Add a corner case to the distance path's part, a line reading at a vertex shared alone, and a horn reader. Same outcomes on these witnesses. But it gives three answers to "which edge bounds the face here". Each stays chosen by what is shared, and they can disagree. The open row `a-horn-on-a-curved-faces-chart-is-read-by-no-corner` would become a fourth site. That cuts against `[one-way.readings]`: "the region an entity can occupy is a reading".

**A possible later question for you (not now).**
- *The case:* forms 2 and 3, where the line (or the straight corner's line continued) leaves a vertex shared alone, tangent into a cylinder's corner. Even once presented, these may part only at order two between the two faces.
- *The ambiguity:* your text lists "two faces' corners sharing a ray" as a body's tangency, and `[topology.tiers]` keeps tied vertices "as a fact". But tier 3 keeps nothing when one face's edge runs into the other face's interior (open row `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`). The same passage also says "where tier 3 holds no fact, the two readings are the only ones". Read literally, that lets the question decide this contact itself, so the text doesn't settle who reads it.
- *If a body shows it's needed:* I'd recommend tier 3 keep the fact (read by `enters_material_order2`) so every body's-tangency curvature stays tier 3's, with one reading per fact. (unsure; nothing measured reaches it yet)

**Ratified text to change:** none.

## For the orchestrator

- **Measure first.** Merge `embed/corner-order-up` (head `997ad28a6`) with main and re-run the three rows' witnesses:
  - `a_box_along_the_junction_at_rest`, `_turned`, `_an_inflection_ruling`;
  - `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`.

  Expected for row 3: A's cell is presented by `present_plane_corner` (shared line, `Zero::Side` on `26v1`). Then the carrier loop with B's carrier as separator signs it via `sign_on`'s `Zero::Side`, and the crease turn holds. Row 3 may simply close.
- **The branch's own limits** (its unit row and the test at ~line 35015 of the branch's `injective.rs`):
  - It skips the horn ("along the line's own ray … not read") and `OnShared::Both`.
  - It is reached only through `corner_of`, which picks the edge to read from by what is shared.
  - `plane_part_corners` calls `present_plane(piece, &[], &[])`, so `corner_of` returns `None`.
  - When the vertex is shared alone, `reading_in` sends the corner to `alone_run` (curves only), and `vertex_corner` needs a transverse quadrant.
- **Units that can be dispatched now (Option A):**
  1. Choose the edge to read from geometrically (the one the other bends onto). Derive `OnShared` (Read / Alone / none) from how the shared cells meet that region. The line reading then serves the shared-alone vertex (zero `Through(v)` or `Point(v)`) and the distance path (no zero).
  2. A horn at one end: `lens_leaves` with one `LensVertex`, inside `present_plane_corner` where the other edge leaves along the read line's own ray. PR 8142 dropped a plane horn reader for lack of witnesses; these bodies are its witnesses.
  3. Re-measure forms 2 and 3. Only if they still split, take the between-faces question above to Ev as an `[ev]` PR.
- **Row 1 may not be fixed by a part alone (unsure; not run).**
  - The half-plane part still reaches (0.80078, 1, 0), where `12v5`'s cell begins, so the two hulls touch. The face is only about 1.5e-6 below there.
  - Cutting the part also by the arc's tangent at the cell's exit leaves a gap of about 1.5e-6. That is valid for the convex case: the face lies inside the disc.
  - Also: if the walk split A in u, the whole-cell reading would already part the pair. Its vertex half lies 4.9e-4 from B, and its other half is read by the arc alone. So the split policy (A's cell stays at about depth 10 while B goes to 39) is worth reading too. I did not read it.
- **Brief errors and context:**
  - Rows 2 and 3 were measured without the in-flight unit.
  - PR 8844 doesn't bear on this. It concerns two edges on one carrier, and a line beside an arc is a tie, not a coincidence.
  - The checkout is shallow, so `git log -S` dates the clause only to a merge. Provenance came from PR 8624's comments: you asked for the principle, then wrote "sounds good!".
- **Not checked:**
  - whether `tied_apart` reads the horn's own tie (`[24v1, 11v1]`) against a cylinder's corner (form 2);
  - the cylinder's boundary at the form 2 and 3 vertices;
  - whether `join2`'s `14v3` is the fillet arc.

  I ran no builds or tests.
