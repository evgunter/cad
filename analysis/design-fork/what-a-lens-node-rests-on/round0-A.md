# Designer A: the lens node

## Recommendation (likely)

**Tier 3 reads the lens and keeps its side as a fact of the vertex. The embedding question reads that fact, and proves only that each cell respects it.** A certificate without the fact is not the final state, and neither is refusing every lens.

- **Tier 3** reads, for any two faces whose corners overlap in one tangent plane at a vertex, one sign of their relative curvature over the shared sector. It keeps that sign as a second kind of tied-vertex fact. The lens is the case where both edges bounding the sector are shared. PR 9903's shape is the case where one is.
- **The question** keeps the pencil as its proof over a cell. It drops the pencil's own decision that the curvatures are apart (the sagitta at the pair's extent) and reads tier 3's fact instead.
- **The text** needs two additions and a clarified bullet, because `[topology.tiers]`'s depth formula cannot be met at a shared edge.

## Premise check

1. **Who decides is already settled (sure).**
   - Ev chose tier 3 on PR 8059.
   - On PR 8077 Ev approved resting the lens on that clause, after a comment saying "Under your 8059 decision, tier 3 decides it".
   - Item 3 says the side is "kept as a fact".
   - PR 9753 only exposed that tier 3's half was never built. Its refusal is right for an unread tangency, not a verdict on lenses.
2. **The gap is general, and it is already filed (sure).** The row is `work/embedcorner/two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact.md` (P3). It covers only faces that share no edge and says "No witness is known"; PR 9070's body told Ev the same. The lens is a witness, and a common one. Merge the two rows and raise the priority.
3. **The reading already exists (sure).**
   - `link::second_order::lenses` handles exactly this, documented in `crates/topo/README.md` under **lens** and **lune**. It runs at tied points, not at ordinary vertices.
   - It writes the relative curvature over the sector as `b₀(1−t)² + 2b₁t(1−t) + b₂t²`. Along a shared edge its `b` is zero, because both faces hold that curve. `b₁` then carries the sign.
4. **PR 9903's tie is not enough (sure).**
   - A tie between the two own edges reads one rim of the sector. With `b₀ = 0, b₂ = 1, b₁ = −1` that rim reads positive, yet the faces cross inside the sector.
   - Tier 3 must read `b₁` too. PR 9903 checks this itself (its second plane clears the corner), so I am not claiming it is unsound. That decision belongs in the fact.
5. **The pencil breaks a second rule (sure).** PR 8533 says "No rate in it is multiplied by a length". `curves_off(kappa, extent, band)` does exactly that, and so does PR 9903's sine at the pair's extent.

## Why it is right

**What the fact means.** At the node, the gap between the faces along direction `t` is `D(t)·s²/2`.
- For equal cylinders of radius `r` whose axes meet at angle `α`, `D` is zero along both arcs. Between them it has one sign and peaks at `sin α / r`. I checked this numerically at 90°, 50° and 5°.
- That sign is one fact of the shape. It says which face lies on which side, it is the same for every cell, and it decides legality.
- Tier 3 already owns the same fact at an edge's end and at a tied pair of edges.

**Why the text needs a change.** The depth is (first derivative)² ÷ (2 × the least second derivative over the piece). In a lens the second derivative falls to zero towards each shared arc, so its least is zero and the depth has no bound. Read literally, a lens could never certify, even with the fact.

The pencil avoids this by writing the offset as a product of two planes. Each is zero on one arc and crosses the face at order one. The residual `R` is the conceded distance, decided within ε. PR 8533's body gave Ev this as the lens row ("at most ε … unchanged"), but it never reached the clause.

## Exact DESIGN text (`[topology.tiers]`)

**(1) Item 3**, after "or of the vertex (a **tied vertex**)", as its own sentences:

> Two faces' side at a vertex is one sign of their relative curvature over every direction their corners share. Along an edge they share that curvature is zero, since both faces hold the edge's curve: that zero is what they share, not an undecided reading, and the side is legal only where the curvature leaves zero across the edge at a decided rate. Where the sign changes between those directions the faces cross.

**(2) The body's tangency, fourth bullet**, append:

> They may also share one or both of the edges that bound that sector: at the node of two equal cylinders with meeting axes, the two faces between the shared arcs share both.

**(3)** After "the depth is how deep they could cross beside it.":

> Where the two cells are faces that also share an edge at the vertex, their relative curvature falls to zero toward that edge, so no depth bounds a cell that holds it. The offset of one face from the other's surface is read there as a product of factors, each zero on the face only on what the two share and each leaving it at order one. Each factor is decided one sign, and the distance conceded is how far the product stands from that offset, decided within ε.

"Where tier 3 has not read a tangency of the body, the question refuses" stays as it is.

## What it costs to build

- **Tier 3:** seed the existing lens/lune reading at ordinary vertices.
  - Two shared edges leaving along different rays make the faces tangent by construction, so no angle is read.
  - Otherwise the normals' angle is read and, as `tied` does today, an undecided pair counts as tied.
  - The link's reading covers opposed normals and particular sector ends. The general case (partial overlap, normals the same way) needs extending, or refuses typed.
  - One new kind of fact and one finding, sharing the tied vertex's recourse.
- **Question:** `pencil` and `arc_pencil` require the fact, check the side they prove against it, and lose their sagitta and extent readings. The residual, the factors' signs and the turn check stay. The `ball` that stops splitting uses `κ`, so it reads the fact's `κ`.
- **Rows:** the lens in every pose. Must-refuse neighbours: a near-zero `sin α`, a second ellipse inside the corner, and a node opened past ε.

**What it refuses**
- At tier 3, naming the vertex: a relative curvature in band, or a third-order contact.
- As a crossing: a sign that changes inside the sector.
- At the question, typed and at once: a sector tier 3 has read but the question has no product for (cone or sphere lenses today).
- Ordinary equal-tube copes still pass. At `r` = 1 cm, taking the extent as about `r`, a refusal needs `sin α` below about 2·10⁻⁶.

**Sequencing.** Land the tier 3 reading and the pencil's switch together. Don't turn lenses into refusals meanwhile: I found no wrong certificate in the pencil, which decides the same curvature itself, and copes are common. PR 9903 should then read the sector fact, not the edge tie.

## Alternatives

- **Refuse every lens, as the text reads today.** Coherent only as an interim. Valid copes could never finish, and item 3's "legal where jet-determinate" would mean nothing here.
- **Exempt the lens: the question decides, with no fact.** This reverses PR 8059, reopens the sentence PR 9753 closed, and decides one shape fact again at every cell pair. A true crossing would read as "uncertified" rather than as a finding.
- **Derive the side from the arcs' crease turns, with no new fact.** The closest rival. Beside a shared arc, the crease's turn does imply the sign. But it does not show that the curvature is non-zero at the vertex, so third-order contact passes. It also gives nothing where no edge is shared. It remains a good cross-check, and the pencil already makes it.
- **A fact for the lens alone.** It would leave PR 9903's shape and the no-shared-edge case as further special cases of one reading.

## Framing and ratified text

- **Framing:** partly rejected. What tier 3 should do was already decided. The live questions are the missing general reading and the depth clause.
- **Ratified text:** yes, I propose changing it. All three edits need Ev's sign-off. (3) is the real decision; (1) and (2) make explicit what already follows. The surrounding text is agent-written and was approved by Ev on PRs 8533, 9070 and 9753.

## Confidence

- Tier 3 owns the fact: sure.
- One general sector reading rather than a lens-only one: likely.
- The depth formula fails at a shared edge: sure.
- The exact wording of (3): likely.
- The link's reading can be reused without major change: likely. I read its documentation, not every premise in its code.

## For the orchestrator

- I built and ran nothing in the kernel.
- `tied_vertex.rs`'s "What is not read" paragraph should also name the sector case.
- `work/embedgate/tier-3-reads-no-edge-tangent-to-a-face-inside-its-corner-at-a-vertex.md`, which PR 9753 cites, is not on `origin/main`. The case is on main as `work/embedcorner/a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair.md`.

Designer A
