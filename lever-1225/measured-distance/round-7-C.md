# Designer C, round 7

**I would sign it over `whole axis`.** One change to the brief: an endless axis can be read at `f64`, over the session box.

**1. Better? Yes (sure).**
- An axis is then one thing, a line, as everyone reads it. My bare "axis" was secretly a segment.
- The stretch says whose it is, and can be another part's.
- *It avoids the madness of intersections.* A bore's axis lies in no material, so axis ∩ solid is empty exactly where it is wanted. A projection is never empty and decides no crossing.

*Best argument against:* the short form is now the trap. For the leaning pins, `min offset(axis of b, from axis of a)` is 0, 10 km away. "At most 1 mm" holds, which is the defect we began with. It is at least true of what is written. The tool must insert the projection when a round face is picked, and show the closest place when it lies off the parts.

**2. Endless from endless: read over the session box (likely).**
- The model has no points outside the box (`[tolerance.units]`), and `geom-core/README.md` already levers over it where no geometry is in hand.
- Rounding does not defeat this. A lean of 1e-16 to 1e-15 rad over 1.7 km is about 1e-13 to 1e-12 m, well under ε = 1e-9. Axes parallel by construction read. Any real lean past about 6e-13 rad refuses, and the refusal offers the projected form.
- Do not require a proof: `f64` has no expressions, so the answer would depend on the scalar.
- An endless line has no middle, so a *rate by a lean* does not exist there. Only the projected form has one. How a dual detects this is open (a guess: `UnavailableBecause`).

*"Two axes are one"* must mint the **projected** form, `offset(project(b, onto axis of b), from axis of a) = 0`. The kernel decided the row over a region, and a lean within ε there can fail over the box. Accept it in either order, and the endless form too, which says more (likely).

**3. Is `project` harmless? Onto a line, yes (sure).**
- *Image:* one closed interval for each connected piece. For several pieces keep the gaps: a `min` could otherwise be read where there is no part. `max` needs only the outer ends.
- *Ends:* the part's furthest points along the line. They have a formula for straight and circular edges. For free-form ones a cover only bounds them, which is sound for the parallel test and not for a reported `min` at an end.
- *Rates of the ends:* they can have two slopes at a tie. Near parallel they enter the value only multiplied by the tilt.
- *Where it stops:* the nearest point is unique for every `q` only on a closed convex set, so a point, a line or a plane, and never a circle or a cylinder. That is the reason, and it admits planes. Offer lines alone because nothing reads a plane's yet.
- *Its kind:* it reads built geometry, so it is observed. Only a measure may take it, never a construction.

**4. What else changes (likely).**
- E3: "an axis is read beside its part" goes. The mean of a projected stretch is its middle, by length, not the face's centroid.
- Quieting: axes that meet are `min distance(axis, axis) = 0`; axes that are one, as above.
- "The rod rests all along" is `offset(project(rod, onto its axis), from plate) = r`.
- Between two endless axes, `min offset` and `min distance` are the same number. Mint only `min distance`.
- `max offset` of an endless axis refuses unless the two are parallel over the box.

Nothing was run.
