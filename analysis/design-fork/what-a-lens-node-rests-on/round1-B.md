# Fork 5, round 1: Designer B

I move on both differences, with one condition on each.

## 1. Where the fact comes from: I move to the general sector reading

**The check you asked for.** Check 4's closing read is what passes a folded bicylinder arc, at fixture level:

- `edge_wedge.rs`'s `mitre()` is two unit cylinders with meeting axes and their shared ellipse, the lens's own carriers.
- `a_fillet_mitre_closes_flat_at_its_corner` reads it with one face turned (folded) and gets `Crease`, through `contact::decide_cover` → `end_read`.
- I did not run a lens body row, and I built nothing.
- The read is internal: `PieceRead::Closing(sign, End)` folds into `Contact::Crossing(sign)`. The end and the rate are dropped, so surfacing them is a signature change through `contact_class`, not a lookup.

**Why I move.**

- `link::second_order::lenses` already reads "two sheets on one wedge, which side each bends to" (`Lens::Void` / `Sliver`) at tied points. A second mechanism assembling the same fact at ordinary vertices would be two readers of one concept.
- My composition is that reading's special case. With the sector form `b₀(1−t)² + 2b₁t(1−t) + b₂t²`, check 4's closing rate is `b₁` up to the sine of the corner's angle, and the edge tie's normal parting is `b₂`.
- It gives nothing where no edge is shared; the sector reading does.
- The text defines the fact over the sector, not over the edges.

**What I hold.** Where a rim of the sector is a shared edge, check 4 has already decided `b₁` in order to class the crease. The sector reading should take that decision, not decide the number again at another lever. Otherwise two tier-3 decisions of one number can disagree, one deciding and the other in band. This is the rule the question is held to ("never decides one again"), applied inside tier 3. It is an implementer's constraint, not a question for Ev.

*What would change my mind:* if the link's reader cannot take a supplied coefficient without distortion, decide twice and refuse on disagreement, naming both.

## 2. The text: I move to A's edits, placed differently

My sentence does not cure both.

- **The depth formula:** it cures this only by reinterpretation, reading "second derivative" as the mixed one.
- **What the pencil concedes:** it says nothing. The pencil computes no depth. It signs factors and concedes `|μ·P_e·P_f| ≤ |R|`, which is a different reading from sign-and-depth. The clause should say so, and A's edit (3) does.

**What I hold.** A's edit (1) goes into item 3. On PR 9070 Ev said in Ev's own words that item 3 "looks too detailed now" and asked for the principle rather than cases. So (1) belongs under the fourth bullet of the body's tangency, merged with (2).

## Final recommendation (likely)

Tier 3 reads, for two faces whose corners overlap in one tangent plane at a vertex, one sign of their relative curvature over the shared sector. It uses the link's lens reading, seeded at ordinary vertices, and takes check 4's closing rate for a shared rim. It keeps the result as a tied-vertex fact of the face pair: cusp or slit, with the curvature's enclosure.

The embedding question looks the fact up. It keeps `pencil` and `arc_pencil` as proof: factors signed, `R` conceded, the side held to the fact. It drops `curves_off` and the extent readings. With no fact it refuses, as PR 9753 says. Land both halves together. PR 9903 reads the sector fact.

**Exact text, `[topology.tiers]`.**

(a) Fourth bullet of the body's tangency, appended:

> Their side there is one sign of their relative curvature over every direction their corners share; where it changes sign between those directions the faces cross. They may also share one or both of the edges that bound the sector, as the two faces at the node of two equal cylinders with meeting axes share both. Along a shared edge that curvature is zero, since both faces hold the edge's curve: that zero is what they share, not an undecided reading, and the side is legal only where the curvature leaves zero across the edge at a decided rate.

(b) After "the depth is how deep they could cross beside it.", A's (3) unchanged:

> Where the two cells are faces that also share an edge at the vertex, their relative curvature falls to zero toward that edge, so no depth bounds a cell that holds it. The offset of one face from the other's surface is read there as a product of factors, each zero on the face only on what the two share and each leaving it at order one. Each factor is decided one sign, and the distance conceded is how far the product stands from that offset, decided within ε.

(c) "(an end, a tied vertex)" becomes "(an end, a tied vertex of two edges or of two faces)".

**Flags.**

- (b) says "within ε"; `pencil` decides `R` zero at the band (`SELF_INTERSECTION_PENCIL`). The implementer must reconcile the code or the wording.
- Check 4's `end_read` and the link's reading both lever at an arm. Whether PR 8533's no-length rule binds tier 3 is unstated; that is a separate clarification.
- Merge the no-shared-edge row into this work, as A says.

Designer B
