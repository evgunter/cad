# Designer A, round 6: I would sign Ev's form over mine, with one mark added and two breaks stated

Ev's form is my round-5 set plus `max offset`, with `clearance` spelled by its formula. It removes the one sentence all three of us needed twice ("where `b` is round, `q` runs over the tangent points"). The breaks below are real, but they are costs to state, not reasons to refuse.

**1. What breaks, row by row** (`eval/measure.rs`'s table)
- **Fits unchanged:**
  - two flat faces: bare `offset`;
  - vertex or point against a face, plane pose or axis: bare `offset`, one number;
  - edge and plane pose: bare `offset`;
  - edge and flat face: `min offset`, today's lowest end, now said;
  - edge against sphere or cylinder, and the link pairs (edge or vertex against edge or vertex, the outer's cone carried on): `min offset`;
  - vertex and vertex: bare `distance`.
- **Changes value: a round `b` is now read as it ends.** Today's round `gap` reads both carriers whole around the ring. Under Ev's set, the top half of a split rod wall over a plate reads `min offset = h`, not `h − r`. A plate face that stops short of the rod's foot reads its own edge. That is truer of the picked face, but the value is no longer one formula: the tangent line must be decided to lie in `b`, else the minimum is on `b`'s boundary. So `min offset` of a trimmed round face is a value with one new decision. Near that decision the two answers agree to second order, so it is benign. Until built, a patch not decided to hold its tangent line refuses.
- **Changes word:**
  - `distance` of a point from a flat face is today the distance to the *carrier*. It becomes `offset`, which is signed.
  - `distance` of two flat faces is never one number between parts as they end (the far corners are farther). So bare `distance` reads only between points, and refuses everything else with its min and max.
- **Nested rods** are `max offset`, as you say (`d + r_in − r_out`). Pin in bore and the other nestings are `min offset`. I checked each `Nest` arm of `face_gap` against the set, by reading; nothing was run.
- **Newly defined, not built:** sphere against cylinder; a leaning flat face's min and max (exact from its cover's range on line and arc edges).

**2. Two axes: yes, an axis would be two things, so show it with one mark, `whole`.**
- An operand is a set as it ends. `axis(f)` is the stretch of `f`'s axis beside `f`. `whole x` is `x` carried on. `from a` always reads `whole a`.
- Two bores: `offset(axis(b2), from axis(b1)) = 50 mm`. The struts: `min offset(whole axis(s), from axis(t)) = 0`.
- **Not `min distance(axis s, axis t)`.** If `distance` means "as they end", the two stretches of the struts are not 0 apart. If an axis has no ends there, the word `axis` changes meaning with the form around it, which is how `distance` came to mean two things.
- `whole` on `b` is the only addition to Ev's form. It is also what today's round `gap` silently does around the ring.

**3. Rates: one where every closest point moves alike, none where they tie apart.**
- Rod over a plate, by a height or a radius: all points of the tangent line move at one rate. Print it.
- By a lean: the closest place jumps from one end to the other at the nominal. Print "no single rate: the closest point changes with this parameter", and let the leaves either side carry −L/2 and +L/2. `worst_case` is then right and gates; `rss` is unavailable, since a contributor has no rate.
- This is a gain over bare `offset`: `min offset` still exists past the lean, so a toleranced lean gets a certified worst case instead of refused mass.
- Bare `offset` keeps the mean's rate, as signed in round 3.

**4. Quieting**
- Contact all along flat faces, a flush pair, and coinciding poses: bare `offset = 0`.
- Contact with a round face, or at one point: `min offset = 0`, or `max offset = 0` for an inner tangency of nested rods. The finding mints which.
- Interference: `min offset ≤ b` or `= b`, `b` negative. Axes that meet: the `whole` line above.
- **The false overlap.** A flat face leaning under a wide plane does read a negative `min offset` beyond `a`'s edge. No finding accepts it wrongly: an assertion quiets only a row that exists and names its faces, and no interference row exists there. The residue is that such an assertion can go on holding after a real overlap has gone. Today's carrier-read `Gap ≤ b` already has that property, and `= b` guards against it.
- `min distance = 0` still quiets no contact: it has no sign.

**5. `max distance`: leave room, do not offer.** Its one reader is an envelope ("everything within 300 mm"), which I found nowhere in the tree. It would be a verdict at a bound like the minimum. The form names it without building it.

**6. `clearance` as a form: goes.** `min distance(a, b) ≥ 1 mm` shows its formula and sits in the family. It stays the one member with no value, for E3's reason: two bounded parts have no formula. The word can remain in prose for the requirement.

**What I would want stated in the PR if Ev's form is taken**
- The seven lines are unchanged except:
  - rod on a plate: `min offset(rod, from plate) = 0`;
  - pin in a bore: `min offset(pin, from bore) = 0.02 mm`;
  - the struts: as in point 2;
  - 1 mm clear: `min distance(P, Q) ≥ 1 mm`.
- A bare word refuses with its min and max, and the tool offers those two forms in one press.
- The value change for trimmed round faces, as its own tracker row.

**Confidence:** *sure* that the set reading is consistent for flat faces, edges, points and whole round walls. *Likely* that `whole` is the right mark. *Unsure* how often half-walls make the trimmed-round case the common one; the struts run shows `rod` splits every wall in two, so it may be most of them.
