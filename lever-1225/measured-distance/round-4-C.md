# Designer C, round 4: three forms, two questions

Ev's question moved me. The four words hid three forms, and the word `distance` cannot carry the meaning we gave it. The semantics moves in one place: nothing reads both operands any more.

## 1. What is independent

A statement about how far `b` is from `a` answers two questions: **which points of `b`** (every one, or the closest), and **what of `a`** (the part as it ends, or its surface carried on past its edges: `⟨a⟩`, the whole plane, axis or cylinder). A sign is no third choice. It follows from `a`: positive outside its material, none where `a` is an axis or a point.

| | `a` carried on | `a` as it ends |
|---|---|---|
| **every point of `b`** | **`offset(b, from a)`**: ∀ q ∈ b: d(q, ⟨a⟩) = h, to ε | Ev's second form. Not offered (below) |
| **the closest point** | **`miss(b, a)`**: min over q ∈ b of d(q, ⟨a⟩) | **`clearance(a, b)`**: min over p ∈ a, q ∈ b of d(p, q) |

An axis has no ends. In `miss` it is the whole line; in `offset` the `b` axis is read beside its own face.

**Ev's `all(min(…) = 5)` is `offset` with one change.** Taken at its word it fails where a cap overhangs its wall: with 2 mm of overhang at height 5, the last point's nearest wall point is on the wall's edge, 5.39 mm off. Carrying `a` on repairs it. Ev's other half, "and all `b`", is `offset` the other way round. An author who means both writes both.

**Today's pairs:**

| Today | Becomes |
|---|---|
| `distance`, `gap` of two flat faces | `offset` |
| either, with a point or vertex and anything | `offset`: `b` is the point, so nothing is asked |
| `distance` of two axes, parallel | `offset` of the axes |
| `distance` of two axes, not parallel | `miss` |
| `distance` of two cylinder faces | **goes**. It reads the axes, so write the axes. The viewer's own code says it "is not how far apart the faces are" |
| `gap` with a round face | `offset`, wall to wall: at each place along `b`, the signed offset where the walls stand closest, the same all along. That is centre or axis distance, plus or minus the radii, as now |
| `gap` of an edge and a flat face | **splits**. `offset` where the edge runs along the face. A leaning edge has no one offset, so ask its vertex. Today it answers with the lowest end, unsaid |
| `gap` of an edge and a ball, a rod, or a crossing edge | `miss`, signed: 0 touches, −1 mm goes 1 mm in. Where they run along each other, `offset` |

## 2. What the author writes

- **`offset(b, from a) = h`**: "every point of `b` stands `h` off `a`".
- **`miss(b, a) = h`**: "where they pass closest, `b` misses `a` by `h`".
- **`clearance(a, b) ≥ h`**: "the two parts are nowhere closer than `h`".
- **`thickness(a, b) = t`**: sugar for an `offset` into material with its sign turned, over two faces that look away from each other. Without it a 10 mm plate reads −10. The viewer carries a note for exactly that today (`LOOK_AWAY`), and I found no absolute value in the formula language.

| Case | Document | Viewer, beside the number | Refusal or finding |
|---|---|---|---|
| Cap over the wall | `offset(cap, from wall) = 5 mm` | "5 mm, everywhere on the cap" | leaning: "no one offset: 4.98 to 5.02 mm across the cap, 0.2° apart. Require a clearance" |
| Boss on the beam | `offset(boss.top, from beam.top) = 5 mm` | "5 mm, everywhere on the boss" | the other way round, off by a hair: "no one offset along the beam. Read the boss from the beam" |
| Rod on a plate | `offset(rod, from plate) = 0` | "touches, all along the rod" | "the rod touches the plate; if meant, `offset(rod, from plate) = 0`" |
| Pin in a bore | `offset(pin, from bore) = 0.1 mm`; centred: `offset(pin.axis, from bore.axis) = 0` | "0.1 mm at the closest side, all along the pin" | overlapping: "the pin goes 0.1 mm into the bore's wall" |
| Two bores 50 mm apart | `offset(b.axis, from a.axis) = 50 mm`; the web between them: `thickness(a, b)` | "50 mm, all along bore b" | leaning: "not parallel; ask how far they miss" |
| The two struts | `miss(s.axis, t.axis) = 0` | "0, closest 100 mm before either strut" | "the axes meet; if meant, `miss(…) = 0`" |
| 1 mm clear of another | `clearance(a, b) ≥ 1 mm` | "holds", or the pair of points that is closer | "0.8 mm here", with the two points |

In the viewer the first pick is `a`. If only the other order reads, the tool offers that. Each choice shows its sentence and marks the points it speaks for: the whole face, or the one place. In Python: `offset(b, from_=a)`, `miss(b, a)`, `clearance(a, b, at_least=…)`.

## 3. What each gives

| Form | Gives | Why |
|---|---|---|
| `offset` | a value and a rate, or a refusal | one number is true of every point; its rate is the mean's (round 3, unchanged) |
| `miss` | a value, a rate and the place | one closed-form place. An unsigned `miss` has no single rate at 0 |
| `clearance` | a verdict at a bound | the closest pair may be anywhere on two whole parts, and jumps. A sweep decides the bound without finding it |

So `miss` and `clearance` are both minima. They keep two words because one has a value that formulas can read, and the other has none.

## What moved me

- **Ev could not tell a minimum from "everywhere".** In mathematics the distance of two sets *is* the minimum, and we had given that word to the other meaning. So I retire it, and say the quantifier in every sentence.
- **`gap` also mixed the two**: "everywhere" for flat faces, "closest" for edges. B and I had each filed that as off the question, and it was the question.
- **Reading both operands goes.** I held that against A because `distance` had no roles. `offset … from` has them, so A's reading is right. Two pads 2 m apart then give two offsets, each true as written.

**Alternatives, and why each lost:**
- *One word with an adverb*, `distance(every b, a)` and `distance(closest b, a)`: closest to Ev's notation, and my second choice. The bare word will be written and needs a default. If that is the minimum, two pins 10 mm apart whose axes meet 10 km off read 0 again.
- *Set notation itself*: exact, but the author must write `⟨a⟩`, the part that is easy to miss.
- *Keep the four words and document them*: that is what Ev has just read.
- *Fold `clearance` into `miss`*: one word would sometimes have a value and sometimes not.

## 4. Ratified sentences that move

- **E3, measures.** The "between two parts" paragraphs (proposed in PR 11282) become:
  > **How far `b` is from `a` is asked in one of three ways.** An `offset` says that every point of `b` stands one distance from `a`, with `a`'s surface carried on past its edges. A `miss` says how far off `b` passes where it comes closest to `a`, carried on likewise. A `clearance` bounds how close the two parts come, each as it ends. The first two are numbers, positive outside `a`'s material and negative inside it. An `offset` that is not one number to within ε refuses, and gives the least and the greatest.

  The mean, the spread test and *today's means* stay, for `b` alone. "`distance` and `gap` a length" becomes "`offset` and `miss`".
- **E3, clearance.** The rules stay. "The signed quantity is `Gap`" becomes "is an `offset` or a `miss`".
- **`[assertions.quiet]`.** The finding offers the right form, so the author never chooses. CHECKS.md's table follows.
  - Contact: "`offset = 0`, or `miss = 0` where they touch at one point".
  - Flush pair: `offset = 0`.
  - Interference: `offset ≤ b` or `= b`, `b` negative.
  - Poses that coincide: `offset = 0`; two axes that meet: `miss = 0`.
- **C5** is retitled "The offset of one face from another is signed". Its "point that would touch it first" stays for round faces. "It reads the same whichever is called the outer" holds only where both orders read. `outer` and `inner` become `from a` and `b`.

## Confidence and gaps

- *Sure*: the two questions, and that `distance` is the wrong word. *Likely*: `offset` and `thickness` as names. *Unsure*: the name `miss` for an edge and a ball, though the form is right.
- **To check before building:** that every contact row between two edges, or an edge and a round face, falls cleanly to `offset` or `miss`. I read the table and not each row.
- I checked the round-face rule by arithmetic for seven nestings of rods, bores and pins; each matches today's formula. Nothing was built.
- `offset` already names a plane's stored distance in the pose code. That is internal, but wants a look.
