MOVING-CORNER R5 B

**1. What moved me.** I traced the hold claim and the provenance of "not summed".
- **I accept A's and C's means:** the corner is spelled from the separator's anchor.
- **My round-4 objection, "re-presenting moves the sector and must be re-proved", is answered.** The argument is symmetric for S2. For S3 it extends with no change in kind (§2).
- **I reject A's and C's reading of "not summed".** By its provenance the phrase permits rather than forbids (§3). That does not save my composition of passes, though: the order-zero sentence still asks for one offset decided at the level.
- **My composition loses on size.** It needs recorded values added to the verdict. The anchored spelling needs one existing check per read and no new verdict data.

**2. The sector (traced, `injective.rs` on main).**
- `two_edges` (:8126–8152) builds the frame at `o` = e1's carrier end at the vertex (`segment` :7958). Its axes are `to1 = far1 − o` and `to2 = far2 − o`.
- Every hold claim reads the face's part of the cell as "the corner's sector" spanned by those chords: `corner` (:8207 on), `pieces`' quadrant "superset" bullet (:8355 on), and `cone` (:8445 on).
- e1 is exact on its side, since `o` and `far1` both lie on its carrier.
- e2 is not. Its true line starts at its own carrier end, `v2`, which is not `o`. Its side is therefore the chord `o → far2`. The face's part of the cell can poke past that chord by a sliver no wider than |v2 − o|, two end residuals, tapering to zero at `far2`.
- **No comment states this sliver.** Every arm assumes it silently today, on the non-origin edge.
- **Re-presenting from E** swaps which edge is exact. It concedes e1's sliver instead of e2's, the same in kind and size, so the hold argument is the existing text with the edges' roles swapped.
- **Presenting at `P_F(v)`** (S3) makes both rims chords from `v`. Each rim concedes its own edge's end residual, \|L_e(t_v) − v\|, which is smaller than today's two-residual sliver. Two rims, each held on its own: the same kind, now on both sides.
- **One constraint on building it.** `px` and `py` are presented once, before the separators (`first_order`). So the origin must be chosen from the near-set: E's end where a corner edge is in `near.edges`, otherwise `v` where the vertex alone is shared. That matches `planes_through`, whose vertex-alone arm (`([], [])`) runs only when no shared line exists.
- **To file, off the question:** the silent sliver is a pre-existing, unstated concession in the presentation's superset claim. It should be stated in the comments, with its bound.

**3. "Not summed": the text and its provenance.**
- The text: lower-order crossing "is bounded as one distance and decided within ε … held within ε on its own, beside the error of the shared edge or vertex itself; the two are not summed."
- Provenance: PR 8533 decision 4, approved by Ev on 2026-12-06 ("i think this is good"). The body reads: "*Rejected: holding the sum within ε* (D2), which spends the edge's ε a second time". So "not summed" means two independent errors, the proof's crossing and the shared part's own stored error, are each held within ε and *not* charged against one ε together; up to 2ε is conceded on purpose. It forbids double-charging, not composing.
- PR 9439 (Ev: "yes, good catch!") then made the vertex's offset order zero, "where its offset is decided within ε": one offset, decided.
- So:
  - composing recorded *values* and deciding the sum at the level is a means;
  - composing two recorded *passes* bounds the offset at 2× the level without deciding it. That changes what 9439's sentence decides, so it is Ev's call, though not because of "not summed";
  - the anchored spelling decides one fact per read, within today's level.

**4. Recommendation (likely).**
- **Final state:** unchanged.
- **Means:**
  - the along-part is zero by the constructor's algebra, keyed by constructor;
  - for a line plane through E, the corner is presented from E's end, and the residual comes from check 5 on E;
  - for the vertex-alone plane, the corner is presented at `P_F(v)`, and the residual comes from check 3 for each face;
  - everywhere else, read by value as today;
  - fallback: compose recorded values, never passes.
- **Text:** the "Today's means" rewording lands with the code. It names the anchored spelling, then check 5 or check 3.

**Confidence:**
- the trace and symmetry: sure;
- `P_F(v)` is sound: likely;
- 8533's reading: sure, from the text quoted above.

**Ev's to decide:**
- nothing in this means;
- composing passes, if anyone proposes it;
- separately, the old mismatch between ε (in the principle) and the band (in the means, check 5 and check 3).

— designer B
