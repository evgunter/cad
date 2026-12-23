# Fork 5, round 3: Designer B

## Answer to Ev's question

**The product reading is not special to the lens; it is the general reading, and the depth is its sharpened form.** Every contact in the clause has the same shape: the piece's offset from the separator is a term of one decided sign plus a remainder the stored data leaves. The plain remainder is already bounded without a length at a lens, and nowhere else at order two. So the text should state one reading and drop "product of factors" as a concept. I move from the round-2 text on that argument.

## 1. Each contact

Write the offset as ψ = F + R, where F is zero on the piece only on what is shared and of one sign elsewhere, and R is the remainder.

| Contact | F | R | Is the product reading applicable? |
|---|---|---|---|
| Order one at a shared edge or vertex | one factor g, leaving at a decided rate | ψ on what is shared (order zero) | It is the reading already in the text. |
| An end (faces tangent along a shared edge), leaving across it by s | (c/2)·s·s | a + b·s | Applicable, but worse: b·s is a rate times a length. |
| A tied vertex of two edges | the same, along the ray | a + b·s | Worse, likewise. |
| The proof's tangency at a straight angle | the same, along the other edge | a + b·s | Worse, likewise. |
| One shared arc (PR 9903) | P_e·P₂ | the arc's offset, plus α·a from a slope at the vertex | Applicable; the vertex slope needs sharpening. |
| A lens | μ·P_e·P_f | the two arcs' offsets | Applicable, and already bounded without a length. |

## 2. How the remainder and the depth relate

**The depth is the most by which the remainder can outweigh F anywhere on the piece.**

- **Along one ray:** ψ ≥ a + b·s + c·s²/2, and the least of b·s + c·s²/2 over all s is −b²/(2c). That is the clause's depth exactly. The plain remainder |b|·L grows with the cell; the depth nets it against F's growth and does not.
- **Across two shared edges** (coordinates a, b: the distance across each): where the mixed derivative is μ, ψ(a,b) = ψ(a,0) + ψ(0,b) − ψ(0,0) + μ·a·b. The remainder is exactly the offsets of the two shared edges and their vertex. Those are order zero, which the clause already concedes, and tier 3 bounds them over each whole edge.
  - No first derivative appears: each direction of leaving runs along the other shared edge, so a slope there is that edge's offset changing along it.
  - A's 5 mm figure is F's own first derivative across the arc, not a lower order.
- **One shared arc:** ψ = a·(μ·b + α) on a corner where b ≥ k·a. Its least is −α²/(4μk), again a depth, for the one direction no shared edge runs along.

**Numeric checks.**
- Ray, slope ε/r with r = 1 cm, c = 1/m: the worst crossing is 5·10⁻¹⁵ m at cell lengths 1 mm and 10 cm, equal to b²/2c. The plain remainder is 10⁻¹⁰ and 10⁻⁸ m, so it would refuse at 10 cm against ε = 10⁻⁹. (At 1 m my grid was too coarse to see the dip.)
- Lens with edge offsets within 10⁻⁹ m: the worst crossing stayed inside the sum of the offsets at 1 cm and 10 cm cells.
- One arc: the grid minimum was 1.66666·10⁻¹⁴ against the formula's 1.66667·10⁻¹⁴.

## 3. Recommendation: one reading (likely)

State once what is conceded: the most the lower orders can outweigh the decided term. The depth is then its value for a direction of leaving that no shared edge runs along. A lens has no such direction, and that is the whole reason it differs. This removes the second mechanism and adds no exception.

## 4. Cost

- **Code:** none beyond the joint recommendation. `order_two::depth_within` is unchanged. `pencil`'s remainder over the cell is a sound upper bound of the same quantity. `arc_pencil` may later net its vertex slope, which would certify more at box scalars; nothing requires it.
- **Behaviour:** nothing certified today refuses, and nothing refused today certifies.
- **Flag, as before:** `pencil` decides the remainder at the band, and the text says ε.

## Text, `[topology.tiers]`

Changes are in **bold**; `[unchanged: …]` stands for text exactly as on main.

> The side is read at the order of contact, by two readings over the piece:
> - The derivative of that order is decided one sign, off its enclosure. **It is taken across what is shared: along the piece's direction of leaving, or, where the piece lies between two shared edges at their vertex, once across each.**
> - The lower orders are zero on what is shared only to within the stored data. **The derivative above gives the piece's offset a term of one sign that grows as the piece leaves; the lower orders add the rest. What is conceded is the most by which the rest can outweigh that term anywhere on the piece,** bounded as one distance and decided within ε. That crossing the proof concedes. `[unchanged: "It is held within ε on its own" … "so a sum holding two passes never decides."]`
>
> `[unchanged: "An order is not enough where" … "is not an order of contact."]`
>
> At order two **a first derivative is among the lower orders. In a direction of leaving that no shared edge runs along, what it concedes** is the **depth**: (the largest first derivative on what is shared)² ÷ (2 × the least second derivative over the piece)**, the most a slope outweighs a curvature at any distance. Along a shared edge a first derivative is no separate term: it is that edge's own offset changing along it, conceded already at order zero. So a piece between two shared edges at their vertex has no depth, and its lower orders are those edges' offsets.**
>
> `[unchanged: "A tangency is the body's or the proof's." … the first three bullets]`
> - **two faces at a vertex:** their corners overlap in one tangent plane, so they are tangent along a whole sector of directions. **They may share one or both of the edges that bound that sector, as the two faces at the node of two equal cylinders with meeting axes share both. Along a shared edge both hold its curve, so their relative curvature is zero there: that zero is what they share, not an undecided reading. Their side is its one sign over the other directions their corners share, and where it changes sign there the faces cross.**
>
> There the second derivative is the two cells' relative curvature across the contact, and the depth is how deep they could cross beside it. A cell where either reading does not resolve is split.

PR 9909's four sentences from "Where two faces also share a crease" to "decided within ε" are dropped. Its edit (c) stays.

**What would change my mind:** a contact where the remainder, taken as the shared cells' offsets plus depths, is not what the code can bound. Then the general sentence would promise more than is built.

Designer B
