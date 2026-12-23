# Fork 5, round 4: Designer B

**Yes, with two wording changes.** Every other sentence holds for each contact in my table. That includes the pencil: |R| is an upper bound on "the most by which the rest can outweigh the leading term".

**1. "unless the two cells share a crease through the point of tangency" can catch an end.**

- An end's shared edge runs through every point of its tangency. A reader who takes "crease" as "shared edge" would exclude ends from the depth.
- Main's code separates the two (`EdgeClass::Crease` against `End`), but the clause never defines "crease".
- Write: "unless the two cells share an edge through the point of tangency along which they are not tangent (a crease)". Then use "crease" as written in the last paragraph.

**2. "from the vertex" is not what the one-shared-arc reading uses.**

- Its second factor is a plane through the vertex that meets the faces' corners only there (`arc_pencil`'s P₂), not the distance from the vertex.
- The mixed derivative is constant against that plane, not against a radial distance.
- Write: "or, where they share only one, from a plane that meets their corners only at the vertex".

**One reading I checked and accept.** "A first derivative left over then concedes the depth" is limited to the same-distance-twice case by "then". That is right: my netted slope at one shared arc is α²/(4μk), not the stated formula, and the general sentence in the second bullet covers it.

Order one holds as written: one derivative, one distance, and the rest is the offset on what is shared.

Designer B
