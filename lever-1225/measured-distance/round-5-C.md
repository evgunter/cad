# Designer C, round 5: two words, and `whole`

**I would sign two words, and one mark on an operand.**
- **`offset(b, from a)`** is *everywhere*.
- **`clearance(b, a)`** is *at the closest*.
- **`whole a`** is `a` carried on past its edges: the full plane, axis, cylinder or ball. `from a` always reads the whole of `a`.

The word says which points, and `whole` says of what. The page then shows the two questions we all found. `distance`, `gap` and `miss` go.

## What moved me

- **I give up `miss`.** A and B are right that it is a minimum on other operands. My objection to one word was that it would sometimes have a value and sometimes not. A's rule answers it (a value exists where the far side is a carrier, a verdict where it is a part), provided the author can *see* which it is. B's written-out "whole axis" shows it.
- **B's reading of `offset`** improves on my second sentence for round faces: `offset(b, from a) = h` says that `b` rests, all along, on the surface you get by offsetting `a` by `h`. A flat face lies in that surface and a rod is tangent to it, so one sentence covers both.

## The four questions

**1. One form, one direction: `offset`.**
- *Distance*: a mathematician reads the minimum. A CAD user reads the minimum in a measure tool and "everywhere" in a distance mate. A bare `distance` meaning "everywhere" is what Ev has just misread, and `least` in front helps only a reader who already knows the default.
- *Offset*: a CAD user reads a parallel surface at a signed distance from a reference. A mathematician reads the same.
- *Clearance*: both read the closest approach.
- `distance` as sugar for two offsets can come later, if someone needs it.

**2. A value, under the one word `clearance`.** E3's reason is that the minimum between two bounded parts is found only by a sweep, which decides a bound and never computes it. That does not reach two whole axes, whose minimum is a formula. A worm's centre distance is a number that main reports today, and verdict-only would take it away for no gain. So "no node holds the value" becomes "…between two parts". The pins then say what was asked: "0, closest 10 km from the parts".

**3. `clearance(b, whole a)`, signed by `a`'s material.** 0 touches; −1 mm goes 1 mm in. "Negative clearance" is already the engineer's phrase for interference.
- It also gives the leaning edge a home. `clearance(edge, whole plane)` is its lowest end, today's reading, now under a word that says so. `offset(edge, from plane)` refuses the lean.
- Beside an edge or a vertex, `whole` is its material carried out as a cone, as the link already reads it.
- It reads axes, edges and vertices, and not a leaning flat face. There the extended plane would report a false interference (B's flange), and `clearance` between the parts is what is meant.

*Why `clearance = 0` between the parts cannot quiet a contact.* It holds over a touch and over an overlap alike, so it says less than the finding, and `[assertions.quiet]` asks for the same thing. B is right that the overlap would be loud as its own finding. But the assertion would go on holding over a contact that is gone, and CHECKS.md relies on its staleness being its own verdict.

*The open row* closes as "both claims exist, and say different things". Between the parts, `clearance = 0` says only that there is no space between them. `offset = 0`, or `clearance(…, whole …) = 0` at a point, says that they touch without entering. The contact stays loud under the first and is quieted by the second. The tool should say so when someone writes the first over a contact, and offer the other in one press. The finding already mints the right one.

**4. The lines I sign**

| Case | Line |
|---|---|
| Cap over the wall | `offset(cap, from wall) = 5 mm` |
| Boss on the beam | `offset(boss.top, from beam.top) = 5 mm` |
| Rod on a plate | `offset(rod, from plate) = 0`: it rests all along, and does not enter |
| Pin in a bore | `offset(pin, from bore) ≥ 0.02 mm`: at its tightest side, all along |
| Two bores 50 mm apart | `offset(b.axis, from a.axis) = 50 mm` |
| The two struts | `clearance(whole s.axis, whole t.axis) = 0` |
| 1 mm clear | `clearance(part, other) ≥ 1 mm` |

I keep `thickness(a, b)` as sugar for an `offset` into material, sign turned, so that a 10 mm plate does not read −10. It is separable, and Ev can strike it.

## E3, as I would now write it

> **How far one thing is from another is asked in two ways, and the word says which.** `s(q, whole a)` is how far a point `q` stands from `a` carried on past its edges, its whole plane, axis, cylinder or ball: positive outside `a`'s material, negative inside it, and unsigned where `a` has no material side.
>
> - **`offset(b, from a)` is the same everywhere**: the one `h` with `s(q, whole a) = h`, to within ε, for all `q ∈ b`. Where `a` or `b` is round, `q` runs over the line or point of `b` where the two would be tangent. Where no one `h` is true it refuses, and gives the least and the greatest.
> - **`clearance(b, a)` is at the closest.** Between two parts it is `min { d(p, q) : p ∈ a, q ∈ b }`, each as it ends: 0 where they touch or overlap. Between whole axes it is the same minimum over the two lines. An edge or a vertex against `whole a` reads `min { s(q, whole a) : q ∈ b }`, so it says how deep `b` goes in.
>
> **A value exists where the far side is whole**, since its carrier is a formula. Between two parts no node holds the value, and an assertion bounds it: a sweep decides the bound and never computes the minimum.

The mean, the spread test and the rest of *today's means* follow unchanged, for `b` alone.

## What I would sign though it is not my first choice

- **`miss`, or A's `least distance`,** for `clearance` with a `whole` operand. The cost of my choice is that one word is signed against a whole carrier and unsigned between parts. If Ev dislikes that, a second word is right.
- **B's verdict-only** for two whole axes: it loses a number and says nothing false.
- **A's `gap` and `distance`** only if the written form says "everywhere". Not bare.
- **Not** `clearance = 0` between the parts as what quiets a contact.

## Confidence and gaps

*Sure*: one direction, retiring `distance`, and that a part-to-part `= 0` says less than a contact. *Likely*: `clearance` with `whole` over `miss`. *Unsure*: the spelling of `whole`.

- **Not checked:** each census row between edges and vertices; and B's worry whether a sweep at bound 0 certifies at all over a box. My answer does not lean on the second.
- **Still unsayable, as on main:** two large leaning faces that touch over a small overlap. Two crossed rods that touch could later read as a `clearance` of whole cylinders, which has a formula.
- Nothing was built or run this round.
