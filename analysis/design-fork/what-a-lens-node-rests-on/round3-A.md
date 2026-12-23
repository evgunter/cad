# Designer A, round 3

**Ev's question finds a real flaw in our text: it is one bound, not two.** The depth and the product's remainder both bound the same distance, which is how far the stored data could carry a piece across the separator. I recommend stating that one rule for every contact, with the depth and the lens as its two worked forms. (likely; the mathematics: sure)

## 1 and 2. The mathematics

Let `f` be a piece's offset from the separator, taken positive on its proved side. Write **`f = G + R`**. The *form* `G` is one sign over the piece and zero only on what is shared. The *rest* `R` is what the stored data leaves over. The crossing is then at most the greatest value of `−(G + R)`, and so never more than the greatest `|R|`.

**The depth is that bound at order two.** With `s` the distance from what is shared, `r` the size of the leftover first derivative and `k` the least second derivative:
- `G = k·s²/2`, which is a product with the factor `s` taken twice.
- `R = −r·s`.
- The greatest `r·s − k·s²/2` is `r²/2k`, exactly the depth.

`|R|` alone gives `r·L` on a cell of length `L`: valid, but looser. The depth sets the rest against the form; the pencil bounds the rest by itself.

| Contact | Form | Conceded | A product with different factors? |
|---|---|---|---|
| Order one, at an edge or vertex | slope · `s` | the offset on what is shared | same thing: one factor |
| An edge's end | ½ curvature · `s²` | depth | same factor twice; bounding by `\|R\|` alone is worse |
| Two tied edges; an edge in a face's corner | the same along the edge | depth | the same |
| Two faces tangent at a vertex, no shared edge | ½ curvature along the ray · `s²` | depth | not needed: the curvature is non-zero on every shared ray |
| Straight angle (the proof's) | ½ bend · `s²` | depth | no second place to factor on |
| Lens | `μ·P_e·P_f` | `\|R\|` | **needed** |
| One shared arc (PR 9903) | `μ·P_e·P₂` | `\|R\|` | **needed** |

**Why only the last two need different factors.** Everywhere else, the first non-zero derivative is non-zero everywhere on what is shared, so one repeated factor serves. At a node, a crease passes through the tangency. The pair is order two at the vertex and order one along the crease, so the second derivative is zero there.

**Checked numerically (metres):**

| Case | True crossing | Depth | `\|R\|` |
|---|---|---|---|
| End: `r` = 1e-5, `k` = 1, 0.1 m cell | 5e-11 | 5e-11 | 1e-6 |
| Lens: one unit cylinder moved 5e-10, 0.1 m cell | 5e-10 | 5e-3 | 5e-10 |

So neither calculation replaces the other. Used for an end, `|R|` alone would refuse a pair the depth passes. Used for a lens, the depth never passes a cell of ordinary size.

**Where the pencil could also help.** For two quadrics tangent along a conic, the same algebra with one plane squared may give a tighter enclosure on a tilted body. PR 8533 measured the box reading there giving 1 to 2 cm. That is an implementation choice under the same rule, and no reason to build it now.

## 3. The text: one rule

This replaces our earlier (b), and removes "a second way to bound". Keep our (a) and (c). The whole passage, on PR 9909's branch text, is in `/tmp/claude-0/s/722363827275/scratchpad/fork5-A-round3-passage.md`. Four places change.

**[Changed]** The opening, up to "a shared vertex or edge lies on each of its faces' surfaces":

> The side is read at the order of contact. The piece's offset from the separator is written as a *form* and a *rest*, and each is read over the piece:
> - The form is a coefficient times as many factors as the order. Each factor is zero on the piece only on what is shared, and leaves it at order one. The coefficient and each factor are decided one sign, off their enclosures, so the form lies strictly to one side off what is shared.
> - The rest is what the stored data leaves over; on exact data it is zero. How far it could carry the piece across the separator, against the form, is bounded as one distance and decided within ε. That crossing the proof concedes. It is held within ε on its own, beside the error of the shared edge or vertex itself; the two are not summed. Order zero is in the rest: a shared vertex

**[Unchanged]** From "or edge lies on each of its faces' surfaces" through "…is not an order of contact."

**[Changed]** The depth paragraph:

> Where one factor serves for all, it is the distance from what is shared: the coefficient is then the derivative of that order over its factorial, and the rest is the lower orders. At order two the distance conceded is then the **depth**. Take the derivatives of the piece's distance off the separator. The depth is (the largest first derivative on what is shared)² ÷ (2 × the least second derivative over the piece).

**[New]** after it:

> Where two faces tangent at a vertex also share a crease there, one factor does not serve: the second derivative is zero along the crease, where the faces part at order one. The two factors are then different: one is zero on the crease, and the other on the second crease they share there or, where they share only one, at the vertex alone.

**[Unchanged]** "A tangency is the body's or the proof's…" and the four bullets, with our (a).

**[Changed: our (b) deleted]**

> There the second derivative is the two cells' relative curvature across the contact, and the depth is how deep they could cross beside it. A cell where either reading does not resolve is split.

**Why this is more than moving words:** the rule now has one concession, and "depth" becomes its value when the factors are equal. A new shape needs a form, not a new exception.

**Alternative: keep two readings and state the reason.** That is defensible and shorter. But the text would still present as two rules what is provably one, and the next mixed contact would invite a third.

## 4. Cost

- **Code: none required by the wording.** `curving` and `pencil` are already two ways of supplying a form and a rest. I would not merge them, because each gives the tight bound in its own case.
- **Verdicts: the rewording moves none.** The bounds stay as they were: the depth where one factor serves, and `|R|` within ε at nodes.
- **Already owed, and unchanged by this:** PR 8533's depth is not yet in main's edge-end reading, which still levers the curvature at the extent (`curves_off`). Tier 3's fact for two faces is also still to build.

**What would change my mind:** a covered contact whose offset has no such form, or Ev finding form-and-rest harder to follow than two named readings.

Designer A
