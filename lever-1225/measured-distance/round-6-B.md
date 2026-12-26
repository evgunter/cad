# Designer B, round 6

**I would sign Ev's form over my own (`likely`), with three repairs: the word `whole` for an axis carried on, a stackup that never prints one rate at a tie, and findings that never mint `min offset` for a flat face.** It is one rule where we had three forms and a special sentence for round faces. Nothing was built; the round rows below are checked by arithmetic (`/tmp/claude-0/s/270476446790/scratchpad/measured/B/r6.py`).

**1. What breaks, row by row**

| Today's rows | In Ev's form |
|---|---|
| flat and flat; point or vertex with a face, plane or axis; edge along a plane; parallel axes | bare `offset` |
| point and point | bare `distance`, and only that, so that it has one spelling |
| edge and flat face, ball or rod | `min offset`: today's number |
| edge or vertex with an edge or vertex | `min offset`, if `a` carried on means its cone of material. That needs saying |
| two round faces, or round and flat | `min` or `max offset`. Two round faces have six nestings; in all six today's number is one end: `min` in three, `max` in three (two bores side by side, a pin or bore nested in one like it) |
| two cylinder faces, `distance` | goes, as agreed |
| two axes not parallel | question 2 |

- **A real break: half walls.** A circle's wall is built as two half faces. Today either half reads the whole cylinder. Over "the points of `b`", a pin of 8 in a bore of 10, 1 off centre, reads 1 on the near half and 1.94 on the far one, so the answer depends on how the wall was split. *Repair:* `b` is a set, so let it be several faces, and have the pick take the whole wall. A finding names the half that touches, which is right.
- **Bare `offset` of a coaxial pin and bore reads**: every point of the pin stands R − r off. It then says "concentric", which is a gain.
- **`min offset` exists at any lean**, so a worst case over a toleranced lean is certified for the first time. It has a value where `b`'s extreme is exact (lines, circles, crests), and refuses on a spline edge.

**2. Two axes.** Yes, an axis is two things, so show it. *Rule:* an operand is what is written and ends where its part ends; `whole` carries it on; `from` always does. The struts are `min distance(whole axis s, whole axis t) = 0`. Their `min offset` is not 0: cut back 100 mm at 20°, the end of `s` is 34 mm off. Without `whole`, the leaning pins read about 10 mm, which is what their author means. A `min distance` has a value between points and whole axes, and a verdict only between parts. I argued against that in round 5; C's `whole` answers it, since the author can see which it is.

**3. Rates: the weakest place.** A rod over a plate has rate 1 for the height and −1 for the radius, at every tied point. For a lean about the middle, its two ends give −L/2 and +L/2, and the minimum falls either way. The dual's `min` takes one side at a tie and marks it like a smooth rate.
- This is worse than for a bare `offset`. A `min` survives the lean, so the coverage is full, and neither refused mass nor round 3's `rss` gate warns of anything.
- *Repair:* print the rate each way, "−50 going down, −50 going up", from the least and greatest rate over the tied points. Smooth parameters show one number twice. The contribution takes the larger size. `rss` should be unavailable at a tie whose rates differ, but what "differ" means under rounding needs a rule, so by default I would carry the larger size and say so. This is a new record that flows to a reader (PR 7141).

**4. Quieting.**

| Finding | Said by |
|---|---|
| contact or flush pair, flat faces; poses that are one | bare `offset = 0` |
| contact at a round face, an edge or a vertex | `min offset = 0`, or `max` where today's nesting reads that end |
| interference | flat: bare `offset ≤ −b`. Round: the same end as its contact |
| two axes meeting | `min distance` of the whole axes `= 0` |

- **Yes, a leaning flat face can say a false overlap.** A wide face `b` leaning over a small `a` goes below `a`'s plane where `a` has no material. If a real, shallow overlap is found elsewhere, `min offset ≤ −b` could hold on the false depth and quiet it. So the rule must take only the bare form for two flat faces, as its parallel requirement does today. The author may still write the `min`.
- **One statement gets weaker:** `min offset(rod, from plate) = 0` also holds for a rod touching at one end. "Rests all along" is `offset(axis of rod, from plate) = r`. After a lean I expect the finding to name other cells and be loud, but I have not checked.

**5. `max distance`:** I know of no reader today. "Fits within 200 mm" is a plausible one. It would be a verdict by a sweep, like the minimum. Leave room and do not build it. `max offset` is needed now, for the three nestings above.

**6. `clearance`:** goes from the language. `min distance(a, b) ≥ 1 mm` says the same and shows its formula, and two spellings would break `[one-way]`. The viewer's tool may keep "clearance" as a search word. E3's rules for it stay as they are, under the new name.

**Against my own form:** `nearest` had no partner for the three nestings that read the far end, and round faces needed the "where the two would be tangent" sentence. Ev's form needs neither. What mine did better is that a round `offset` said "all along"; here that takes the axis.

**For Ev:** the word `whole`, and what a stackup prints at a tie. **To check before building:** which edge and vertex contact rows need `max`, and whether the assertion tool can pick a whole wall as one set.
