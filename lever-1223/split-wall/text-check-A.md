# Split-wall text check — designer A

I checked only the `AllOnSide` bullet and `[topo.split-face]`, not the two-edges bullet or the `DESIGN.md` hunks. Nothing in them is false, and the six cases come out as agreed. There are five faults of wording or omission, each with replacement words.

**Cases against the acts, in order:**
- **Rod along a ruling:** not `AllZero`; material inside, so no knife edge; wall `AllOnSide` on the neighbours' side, so the ruling goes there. Right.
- **Round hole along a ruling:** the knife edge is read before the side act and refuses. Right, and it depends on "in order".
- **D-shaped hole at 45°:** the edge has a corner, so the side act does not take it; the parting is about a quarter of the radius, a crease, so silent. Right.
- **Cone along a ruling:** solid goes to its side, socket refuses, but only once fault 3 is fixed.
- **Cone at its apex alone:** nothing lies on the plane, so nothing is asked. Right.
- **Oblique crossing wall:** owes nothing. Right.

**Faults:**
1. **geom-core, the `AllOnSide` bullet: "a bound over the cover" does not say which way.** Replace with: "proved by a bound from above over the cover on how far the extent stands the other way, decided Zero or on the side."
2. **geom-core: "an All claim its cover" omits the side, which is why it is a type of its own.** Replace with: "an All claim its cover, `AllOnSide` its side besides,".
3. **topo, knife edge: the apex and the exactly tangent plane are not covered.** At a cone's apex there is no tangent plane, and where the plane does not lean across the face there is no "edge the cut would leave". Add after "over the face's own run from the vertex.": "Where the plane does not lean across the face there is no such edge, and it is a tangency. At a cone's apex it is read along each ruling bounding the face that lies on the plane."
4. **topo, first sentence: "only" can be read with "at a vertex".** Replace with: "Where a face meets a split's plane at a vertex, the split acts on it only on a claim about the face's own points (…), or on the edge the cut would leave there."
5. **topo, side act: an edge with a corner is excluded but nothing says where it goes, and "Nothing else is asked of a face" then reads as if nothing decides it.** Add after the third bullet: "An edge with a corner goes by its own wedge, as tier 3 reads it."

**Not faults:**
- "none stands off the other way by more than ε" is the ε we agreed.
- "alone it proves neither a contact nor a definite sign" is right and needed.
- The second proof (tilt times far distance, plus the vertex's offsets) is left out. That is correct for ratified text: it is a means, and "What a tilt proves" already carries the offset as "what the datum reads there".

