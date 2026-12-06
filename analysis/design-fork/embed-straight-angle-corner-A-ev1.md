## For Ev

**Answer: there is one principle, and the paragraph you were shown stated one case of it as if it were a rule of its own.** You were right to call it too specific. I would replace it, and recast the tangent-contact sentences you signed today as the other case of the same principle. Their content does not change.

**1. The principle (likely).** Many readings in the certificate establish a *side*: that one thing lies on one side of another near where the two meet. Each has a **height**, a signed distance that is zero where they meet: a face's distance off a separator, or an edge's distance off a curve. Read along any line leaving the place where they meet:
- The **rate** (the height's first derivative there) decides the side wherever its enclosure is one sign.
- Where the geometry makes the rate zero (a tangency), its enclosure holds zero at every size, and halving never decides it. The **bend** (the second derivative) then decides the side, by the sign of its enclosure over the piece.
- The rate is zero only to the body's precision. The worst it can push the height against the bend is the **depth**, at most rate² ÷ (2 × least bend). That is a distance, conceded within ε.

This is Taylor's theorem with the remainder enclosed, and the lower order conceded as a distance. `curving`'s doc already argues the tangent contact this way, "along every line of R across the zero". The corner is the same argument along the second edge.

**The asymmetry is real, and it is why tier 3 treats the two cases differently.** At a contact the height is between two faces: a bend the wrong way means the faces cross, so tier 3 checks the bend. At a corner the height is off a curve that only scaffolds the proof: a bend the wrong way is a valid body read another way, as one curve through the vertex, so tier 3 keeps nothing.

**The test for a site you have not seen.** The principle applies only where the reading's consumer needs a side. Where the consumer needs a bounded slope, or a chart that is one-to-one, the next order does not prove what is needed.

**2. Where else** (read in `injective.rs` and the rows):

| Site | Same reading? | What happens today when the first order vanishes |
|---|---|---|
| `leaves_line`: an edge leaving a chart line at a corner | Same | The witness. Splits without end today; the corner lane is building the fix. |
| `leaving`: a straight edge leaving a curve read through the corner (a fillet's straight foot) | Same | On planes, the one-curve reading takes it (PR 7320). Elsewhere it splits. |
| `leaves_curve`: a curve leaving a curve | Same | On a periodic chart, a tangent joint of two curves gets no reading at all; `reading_in` withholds it by the lean. I found no pinned body. |
| `curving`, `tied_parted`, `cusp`: an edge's end, a tied vertex | Same; this is the case PR 8533 ratified | Being built (the contact-depth lane). |
| The lens node | Same: parted at second order (PR 8236) | Ev's ruling concedes the pencil's residual, within the band, at the node. |
| `column_advance`, `monotone_run`, `advance`, `wedge_advances`, `graph_slope`: a curve advances along a chart axis, or is a graph | **Different question** | At a curve tangent to the axis's columns (the sibling row; a torus wall arc turning in `u`), the next order does show the curve is monotone on one side. But the graph separator needs a bounded slope (`graph_slope` hulls `m·c′ / advance`), and the slope is unbounded there at every order. The answer is another axis or pose. |
| `monotone`: a chart one-to-one over a cell | **Different** | Its eigenvalue vanishes at a pole or an apex. Those are vertices, read by tier 3 and by poses; no next order makes a chart injective there. |
| A face tangent to its separator away from what the pair shares (`Departs::Clear`) | **Not this** | That is a distance held past the band, with no shared zero to concede beside, so nothing may be conceded. When it fails, the cure is a different separator. |
| `on_vertex`, `tied`, `read_dihedral` | Not rates | `on_vertex` is already a distance. `tied` and `read_dihedral` are tier 3's facts, read and never re-decided. |

**3. How far (likely).** The principle recurses: read the lowest derivative whose enclosure over the piece is one sign, and bound everything below it as a distance. What I would make true:
- The code reads up to order 2. Order 2 is all any measured body needs, and the second-derivative enclosures exist (`Psi::second`, and the chart curves' closed forms).
- A site whose bend is also zero by the geometry is named and refused. Examples are a curvature-continuous joint, such as a spline blend at a straight angle, and two faces osculating along an end.
- At a contact it refuses with today's recourse. At a corner it falls back to the one-curve reading, then refuses as unread.
- File the recursion. Build it when a valid body reaches order 3. No pinned body does.

**4. The words.** Replace the passage, and the second half of the tangent-contact sentence from "the angle between them is zero" to "these readings are the only ones", with:

> **Reading one order up.** Some readings ask on which side of a curve or a surface something lies, near where they meet. Each has a **height**: a signed distance, zero where they meet.
> - Its **rate** is its first derivative there. Where the rate's enclosure is one sign, it decides the side.
> - Where the geometry makes the rate zero, no piece decides it. The **bend**, the second derivative, decides the side instead. Its sign is read off its enclosure over the piece.
> - The rate is zero only to the body's precision. The **depth** is how far it could carry the height against the bend. It is a distance, decided within ε, and conceded.
> - A site whose bend the geometry makes zero as well is not read.
>
> There are two cases.
> - **A tangent contact**: two faces leave what they share along one tangent ray. Examples are an edge's end, a tied vertex, and a lens node. The height is each face's distance off the separator, and the bend is their relative curvature. That the curvatures are apart is tier 3's fact where it holds one. Where a cell does not resolve, it is split. Where no smaller cell resolves it, the question refuses naming the contact. The recourse is the relative curvature's reciprocal.
> - **A straight angle**: one face's two edges leave a vertex along opposite rays. The height is the second edge's distance off the first edge's curve, continued past the vertex. If it bends to the face's side, the corner is read from the first edge. Otherwise, the two edges are read as one curve through the vertex, which asks no angle. If neither reading presents the corner, the question refuses naming the two faces and what they share. The body is valid either way, so tier 3 keeps no fact of it.
>
> The principle does not apply where a reading needs more than a side. For example, a curve tangent to a chart axis is a graph over that axis with no bounded slope.

**What this changes in the text you signed.**
- "Their relative curvature … decided one sign" and "how deep the two could cross … decided within ε" become the general bullets, and the contact case keeps your meaning.
- The two-face contact keeps its tier 3 fact and its recourse unchanged.
- The tie of one face's two edges along one ray stays a contact.
- Why the change: one argument stated once, and the reason the cases differ (who keeps a fact, what an unread site gets) stated as such rather than left implicit.

**Confidence.** One principle: likely. The inventory: likely (read, not run). That nothing reaches order 3: likely.

## For the orchestrator

- **The units.** Neither unit changes what it builds.
  - Ask the corner-order-up lane and the contact-depth lane for one shared function: (the rate's enclosure at the zero, the bend's enclosure over the piece, the speed) → side or unread, with the depth decided within ε. Both `walk_from_vertex` and `curving`/`tied_parted` call it, so the principle has one home in the code, as it will in the text.
  - The corner lane covers `leaves_line`, `leaving` and `leaves_curve` through the shared walk.
  - `reading_in` gives two curves on a periodic chart no reading where their lean is undecided. That guard becomes removable once the walk reads order 2. Remove it in this unit only if a body reaches it; otherwise file it.
- **Text placement.** The rewrite replaces part of sentences Ev signed on PR 8533. Put it on PR 8624 as a revision, with the old and new text side by side.
- **Not checked.**
  - Whether the lens's conceded residual is the same depth or a band reading. Its comment says "within the band"; PR 8533's table says ε. Reconcile the two words before this text lands.
  - Whether any pinned body has a curvature-continuous joint at a vertex.
  - The inventory is from reading only, not run.
- **Not filed yet.** A row "order 3 at a corner or a contact", ahead of any body that reaches it.
