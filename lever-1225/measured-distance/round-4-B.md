Designer B, round 4: two forms say everything, `clearance(A, B)` for the closest points and `offset(A, from: B)` for the same everywhere; `distance`, `gap` and `miss` go.

`likely` on the two forms, `sure` that today's `gap` has two meanings. Nothing was built or run.

**What moved me**
- **Ev's two formulas are the two forms.** The first is a minimum. The second is "the same everywhere", and is two statements joined by "and": A from B, and B from A. So a `distance` between two flat faces is two offsets, not a primitive. In round 2 I made `distance` speak for both because the word hides its roles. A form that says "from" hides nothing.
- **Ev's second formula needs one change.** With B a trimmed face, a point of A beyond B's edge is farther than 5 from B. So the second operand has to be B *extended*, its whole plane or axis. That was the invisible part, and the form should show it.
- **Ev could not tell minimum from everywhere because `gap` is both.** C5 defines it as the point that "would touch first", a minimum. Our E3 text made it "the same at every point". For an edge over a plane, the code takes the lowest end.
- **`miss` is a minimum over two whole lines**: a clearance with other operands, not a new idea.

## 1. The two forms

⟨B⟩ is B extended: its whole plane, axis, cylinder or sphere. s_B(a) is a's distance from ⟨B⟩, signed where B has sides: positive out of its material, negative in it.

| Form | Formula | Aloud |
|---|---|---|
| `clearance(A, B)` | min { d(a, b) : a ∈ A, b ∈ B } | "at their closest, A and B are c apart" |
| `offset(A, from: B)` | the c with s_B(a) = c for all a ∈ A | "all of A stands c off B" |

- An offset refuses where there is no such c, to within ε. Its test, mean and rate are what we agreed in round 3.
- The word is CAD's own: `offset(A, from: B) = c` says that A lies on the surface you get by offsetting B by c.
- **Where A or B is round, "all of A" means the line or point where the two would be tangent**, the same all along A. That is what `gap` reads today. This is the one place where the short formula needs a second sentence.

| Pair measured today | Becomes |
|---|---|
| `distance` of point and point, axis or plane; vertex and flat face | `offset(point, from: …)`, unsigned from a point or an axis |
| `distance` of two flat faces | one offset, or two where both directions are meant |
| `distance` of two axes, parallel | `offset(axis of A, from: axis of B)`, along A |
| `distance` of two axes, not parallel | `clearance(whole axis of A, whole axis of B)` |
| `distance` of two cylinder faces | goes: the author writes the axes, which is what it read |
| `gap` of flat, round and mixed faces; of a point or vertex from a face or a tool plane | `offset`, signed as now |
| `gap` or `distance` of a line edge and a plane | `offset(edge, from: plane)`; a leaning edge refuses. **Changes** the lowest-end reading against a face |
| `gap` of an edge with a sphere or cylinder; edge and edge; edge and vertex; vertex and vertex | **does not fit**: they touch at one point, so there is no "all along". Becomes `clearance(…) = 0` |

The last row loses a signed number. The only use I found for it is `= 0`, to say that two cells touch, and that is a minimum. `angle` and `solids` are not touched.

## 2. What the author writes

| Case | In the document | In a finding or refusal |
|---|---|---|
| Cap over the wall | `offset(cap, from: wall) = 5 mm` | "the cap is not one distance from the wall: 4.9 to 5.1 mm, at 1.1°" |
| Boss on the beam | `offset(boss top, from: beam top) = 5 mm` | the other order: "the beam's top is not one distance from the boss's. Try the boss from the beam" |
| Rod resting on a plate | `clearance(rod, plate) = 0` for "it touches"; `offset(rod, from: plate)` for a height | "the rod touches the plate, and nothing says so. Assert `clearance(rod, plate) = 0`" |
| Pin in a bore | `offset(pin, from: bore) ≥ 0.02 mm` | "the pin stands 0.015 mm off the bore where it is tightest" |
| Two bores 50 mm apart | `offset(axis of A, from: axis of B) = 50 mm` | "the axes are not parallel along A" |
| Two struts | `clearance(whole axis of A, whole axis of B) = 0` | "the axes of A and B meet, and nothing says so" |
| Kept 1 mm clear | `clearance(part, other) ≥ 1 mm` | "0.8 mm apart, here" |

- **"Whole axis" is written out** because the axis goes past the part. In an offset, the first operand's axis runs only as far as its part, and the operand after `from` is always extended. The leaning pins then say plainly what was asked: `clearance(whole axis, whole axis)` is 0, "10 km from the parts".
- **In the viewer** there are two tools. *Clearance* takes two picks in any order and draws the closest pair. *Offset* asks "what?" then "from what?", draws the second pick extended, and has a swap button. Where one order refuses and the other reads, it offers the other.
- **In Python**: `offset(a, from_=b)`, since `from` is a keyword, and `clearance(a, b)`.

## 3. What each form gives

- **`offset`: a value with a rate**, so formulas and stackups use it. It is one closed form, and its mean moves linearly.
- **`clearance`: a verdict at a bound only**, as E3 says. Its minimum jumps from one pair of points to another, so it has no rate at the common nominal, and between general faces only a sweep decides it.
- **Whole axes too are a verdict only.** A closed form exists, so a value could be added, but I found no reader for it. A worm's centre distance is asserted against its own variable. This does remove a number that main reports today.

## 4. Ratified sentences that move

- **E3, clearance:** kept. "Each side selects a set of points" gains an edge, a vertex and a whole axis. "The signed quantity is `Gap`" becomes "is the offset". The proposed E3 paragraphs are rewritten around `offset`, and the `miss` paragraph goes.
- **`[assertions.quiet]` and CHECKS.md:**

| Finding | Said by |
|---|---|
| contact, any two cells | `clearance = 0` between them |
| flush pair | `offset = 0` |
| interference | `offset ≤ b` or `= b`, `b` negative |
| a centre on an axis, two axes one, a vertex or edge on a tool | `offset = 0` |
| two axes meeting | `clearance = 0` between the whole axes |

- **What the contact row gains:** the census already calls a contact "two cells touch". `clearance = 0` can also state two contacts that no `gap` can today: two crossed rods, and two large faces touching over a small overlap (open since round 1). If the parts then overlap, the clearance is still 0, but the interference is its own finding and stays loud.
- **C5:** "The gap between two faces is a signed length" becomes "the offset of one face from another". Its sign rules stay. "The point that would touch it first" becomes "where the two would be tangent, the same all along". The vertex and edge bullet keeps only what is measured from a face or a plane. C6's `Gap` becomes `offset`.

## Alternatives

- **Keep four measures and define them better.** Smallest change, but one word would still mean a minimum for edges and "everywhere" for faces.
- **`least(A, from: B)` and `greatest(A, from: B)`**, with "everywhere" being both equal. The purest set form, and it never refuses a lean. It loses on rates, which tie at exactly parallel, and it computes the minimum that E3 retired. A plate leaning under a wide flange would also read a false interference off the flange's *extended* plane.
- **Keep `distance` as sugar for both offsets.** Harmless, and can be added later. I would leave it out until someone needs it.

## For the orchestrator

- **For Ev:** two forms in place of four, and the word `offset`. The kernel already uses it for offset faces and a plane's offset, in the same sense.
- **Least sure:** that `clearance(…) = 0` certifies over a parameter box as well as `Gap = 0` does. A closed form can be read through the identity tier, while a sweep at bound 0 may refuse as a sliver. If it cannot, a flat or tangent contact should offer `offset = 0` instead. Check this before the PR changes.
- **Also check:** whether any census row needs a *leaning* edge's lowest end against a flat face. I expect the row to name the vertex instead.
- **A misfit I kept:** where one rod is nested in another and both face the same way, today's `gap` reads the *farthest* point, not the nearest. "Where the two would be tangent" covers it; "lowest point" would not.
