# Designer C, round 6

**I would sign Ev's form over my own.** It uses one formula per word and shows the quantifier. It also gives real answers where all of ours refused: a leaning plate, and the leaning pins. It needs three repairs: an axis must be one thing (2), a round wall picked as half a wall (1), and one rule for quieting (4). *Sure* on the form, *likely* on the repairs.

**1. What breaks: today's pairs**

| Row today | Under Ev's form |
|---|---|
| point and point | `distance`, bare |
| point, vertex or plane pose, and anything | `offset`, bare; signed where `a` has a side |
| two flat faces; two parallel axes; edge along a plane | `offset`, bare |
| edge and face (leaning or round), edge and edge | `min offset`, which is today's lowest end, now said |
| rod on plate, ball on plate, pin in bore, bore about pin, rods or balls side by side | `min offset` |
| two bores (the web between them), a rod nested in a rod facing the same way | **`max offset`**. The author has to know which, so the tool should offer the one where the walls would touch |
| two cylinder faces, `distance` | goes; write the axes |

- **Gain:** bare `offset` of a pin in a bore exists exactly when they are centred. Off centre, min and max show by how much.
- **Break: half-walls.** Today `gap` reads the inner's whole cylinder; a set reads only the picked face, and an extruded wall is two halves. For a 5 mm pin set 0.03 mm off centre in a 5.05 mm bore, `min offset` is 0.02 mm for the near half and 0.05 mm for the far half. So the number depends on how the wall was split. *Repair:* `b` may be several faces, and a pick takes the whole wall by default.
- **Break: a formula is owed.** A round face trimmed by a free-form edge may have its closest point on that edge. A cover gives only a bound, and no value may come from one. Such a face refuses until there is a formula.

**2. Two axes.** As posed, an axis *is* two things: a stretch in `offset`, a line in `distance`. Make it one: **an axis read off a face is the stretch beside that face, and `whole axis` is the line**, written out. `from a` always carries `a` on.
- *Struts:* `min distance(whole axis s, whole axis t) = 0`. Cut back 100 mm at 20°, the bare stretches come no closer than 34.7 mm, which is also true.
- *Leaning pins, 10 mm apart:* `min offset(axis b, from axis a)` reads 10 mm less some nanometres, so "at least 9 mm" **holds**. This is the right answer to the defect we began with, and none of our forms gave it. Only `whole axis` twice reads 0.

**3. Rates.** At a tie the minimum has one slope on each side. DESIGN `[scalars]` already rules that an `f64` dual carries both, and that the stackup reports both (#8890; `work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md`, open).
- A rod 100 mm long, leaning about its middle, prints "`lean`: falls 50 mm/rad either way". Height and radius print one rate.
- Unlike our mean's 0, this tells the reader that the lean matters. The measure also survives a real lean, so a toleranced ±1 mrad can get a certified worst case and not a refusal.
- Such slopes do not add across parameters, so `rss` is unavailable where the two sides differ. Bare `offset` keeps the mean's rate.

**4. Quieting.**

| Finding | Said by |
|---|---|
| contact or flush pair of flat faces, coaxial walls of one radius | `offset = 0` |
| round or point contact | `min offset = 0` (`max` for the nested and hollow pairs): touches and does not enter |
| interference, flat | `offset = b` or `≤ b`, `b` negative: **bare only** |
| interference, round | `min offset`, the same way, with the axes decided parallel, as now |
| axes that are one; axes that meet | `offset = 0`; `min distance = 0` of the whole axes |

- **Yes, there is a false overlap, and it must be shut out.** A flange leaning under a small plate has a `min offset` of −4 mm at a point far beside the plate. If interference took `min offset` of flat faces, that number could quiet a real overlap elsewhere on the pair. The rule already asks for an opposed pair, whose planes are decided parallel. Keep that.
- **The same trap waits for authors:** `min offset ≥ 0` fails there though nothing overlaps. The tool should mark the point, and where it lies beside `a`, offer `min distance`.
- **One loss:** `min offset(rod, from plate) = 0` also holds for a rod standing on its tip. "Rests all along" is `offset(rod.axis, from plate) = r`.

**5. `max distance`.** Someone would read it: "fits in a 200 mm space". It would be a verdict at a bound between parts, like the minimum. Nothing in the tree needs it, so leave the room and do not offer it. `max offset` is needed now, for the web, the nested rods, and a leaning face held between two heights.

**6. `clearance` goes.** `min distance` is the same formula and says so. E3's rules stay, re-worded: *between two parts, no node holds a `distance`; an assertion bounds it*. Points and axes have formulas, so theirs is a value. This is again one word that sometimes has a value; I accept it because the operand shows which. The open row in `work/clear/` closes as in round 5: `min distance = 0` holds through an overlap, so it never quiets a contact.

**Against my own form:** `offset` for round faces needed a sentence about tangency, and refused every real lean. Ev's needs neither. What mine did better is that a rod's `offset = 0` meant "all along".

**Not checked:** that a `min offset` over a box certifies through its ties; how selections of several faces reach a measure today; each edge and vertex contact row. Nothing was built; the numbers are my arithmetic.
