# Designer A: a loft edge whose faces turn from convex to concave

## Recommendation

**An edge ends where the way its two faces meet changes. Where they turn from convex to concave through flat, the kernel puts a vertex at the flat point, and the body builds.** (Likely. That the vertex belongs there: sure.)

The reasons:
1. **The point is a real feature of the geometry.** At a simple turn the two surfaces, extended past the edge, meet in a second curve that crosses the edge there. If x is the distance off the edge and s the distance along it from the flat point, the gap between the surfaces is x·(c·s + k·x) to leading order. That is zero on x = 0 and on a second branch.
2. **It is the rule Ev was already given.** On PR 4907 Ev asked whether crossing cylinders become impossible. The answer was "the correct body has a **vertex** at that point"; an edge running through it is "the wrong topology for that curve".
3. **Every reader already assumes an edge has one class.** With the vertex this holds everywhere, and no reader learns a new case.

**The limit.** This applies to a turn through *flat* (wedge π). A sign can also change in two other ways, and those still refuse, each with its own reason (next section).

**This does go to Ev.** It answers a question Ev left open, and it changes ratified text.

## Corrections to the premise

**1. The refusal was provisional.** Ev on PR 4907, 2026-10-13: "making them illegal and then if they come up later investigating then how to handle this case better/provide the user with the proper recourse sounds good". The census there found that no real construction reached a mixed edge. Lofts now do. So nothing Ev settled is reversed. (Sure.)

**2. "The angle passes through flat" is false for the row's headline witness.** I modelled two-section lofts in numpy (`/tmp/claude-0/s/229924427431/scratchpad/designer-a/q.py`). Take one cross-section between the sections. Let `a` be the end tangent of the wall arriving at the strut and `b` the start tangent of the wall leaving it. The sign is that of a × b, and it can change in three ways:

| At the sign change | Meaning | Example |
|---|---|---|
| `a`, `b` point the same way | **flat**, wedge π; the body is valid on both sides | 40×30 rectangle to an r 8 circle of 4 arcs at phase −30°: heights 0.84 and 0.95. An L whose notch opens into a convex corner: 0.80 |
| `a`, `b` point opposite ways | **fold**, wedge 0 or 2π; beyond it the two walls pass through each other | the row's carvetail, +170° to −170° |
| `a` or `b` is zero | **pinch**: one wall has no normal there, and the sine jumps instead of passing through zero | the same rectangle and circle at **phase 0**, the row's drive |

- At phase 0 each strut joins a rectangle corner to a circle point whose tangent is exactly opposite one of the corner's sides. So that side's speed reaches zero, at heights 0.726 and 0.780. The wall there looks like half a Whitney umbrella: it does not cross itself, but it has no tangent plane at that point.
- The refusal's sentence, "so they turn tangent between them", is therefore untrue there.
- From −60° to −135° (the phases I sampled) nothing turns.

**3. It is not only the seam between two walls.** The tilted D and the elbow turn along a **cap's rim**, a wall against a plane. The D's body is embedded, by the argument in its own test. A rule about struts alone misses these. (Sure.)

**4. The body is not wrong.** Tier 3 asks for a material wedge strictly between 0 and 2π, and a flat point is π. What fails is the kernel's one-class-per-edge reading. Refusing would call valid input invalid, against `[loud-failure]`.

**5. `wrap` never meets this between two sections**, since the body there is a convex hull. It arises under `in_order` and `struts`. `in_order` cannot avoid it: when an L's inner corner becomes convex, some edge has to turn.

## The design

**The rule.**
- An edge is a maximal stretch along which its faces meet in one way: convex, concave or tangent.
- Where that changes through flat, or a crease runs into a tangency, the point is a vertex.
- A vertex stands only where the class *changes*. A crease that only touches flat and returns to the same side gets none.

**C7 already covers the pieces.** By the text Ev approved (PRs 9374 question 4, 9884), an edge's ends are not part of it, and a crease may close to flat at an end, read one order down. PR 9884's own example is an edge starting at such a tangent point. So:
- each piece is an ordinary crease that closes at the new vertex;
- the vertex need not be placed exactly, because C7 concedes a lean of less than ε to the wrong side near an end;
- a contrary stretch leaning by less than ε is no turn, one past K·ε makes two vertices, and one in between refuses.

**"Maximal edges" already leaves such a vertex alone.** `joinable` (`crates/topo/src/boolean/edge_join.rs`) joins two pieces of a crossing only where the surfaces read definitely transverse at the vertex. Here they read smooth. (Sure for a junction described by both walls. For one described on a single wall, read in the code and not run.)

**Where it happens.** One shared door, the inverse of the edge join, with a record of what it cut, run at the end of a build beside the merge and the join.
- Not inside the loft: rims turn too, and an imported file will hold such an edge uncut.
- The reader already returns the stretch where the contact turns (`Contact::Mixed { params }`). The door refines it to a point.
- Tier 3's check stays. At rest, a turn through flat inside an edge then means that a door stopped half way, as `JoinableVertexAtRest` does.

**Finding the point.** Along a strut the sign is that of a polynomial in the loft parameter: a quadratic for a two-section slab between parallel planes. At a box scalar, `f64` proposes the point and the lane checks it for every member of the box (`[scalars]`). If the number of turns is undecided over the box, it splits.

**Names.** The pieces are named by the existing rule: the strut's name plus the names of its ends (N2, `Ends`). The vertex needs one new role, citing its edge and which way it turns. An edit that creates or removes a turn changes these names at a recorded flip, as any topology change does.

**What each reader gets.**
- *Fillet or chamfer:* one piece has one side to roll on, and both pieces together refuse as a convexity flip. That is true to the definition, since a blend shrinks to nothing at a flat point.
- *Selectors:* SELECT-DESIGN reserves "convex edge" because an edge "that changes sign has no single class". At rest there would be none.
- *Boolean and embedding readings:* they keep reading one sign per edge.
- *Mesh and export:* one more vertex and nothing else.

**What still refuses, and what it says.** Each message names the two sections and the strut or rim, by what the author wrote, and never a sample number.
- **Fold:** the two walls pass through each other. This is invalid input. The lever is the match, or the sections' turn.
- **Pinch:** a side reverses direction between the sections, so its wall has no normal at that strut. This is valid but unbuilt (`Refusal::Unbuilt`). The lever is the match or the start, and for convex sections in parallel planes `wrap` is a true recourse.
- **In band:** too close to tell. Move a section.

**Worked example.** The rectangle to the circle at phase −30°, 10 mm apart:
- Today: four findings, no edge named.
- Proposed: it builds with four walls, and each strut is two edges meeting at 8.4 or 9.5 mm.
- At phase 0 it still refuses, saying that the rectangle's side runs opposite to the arc it is joined to, and offering `wrap`.

## Ratified text to change

- **`docs/DESIGN.md` `[topology.conventions]`, "Maximal faces and maximal edges"**, add: "An edge ends where the way its faces meet changes. The faces are tangent there, so the point is a vertex of the body and no join removes it."
- **`[edges]`**, "…and so does one that reads definitely transverse at some stations and definitely smooth at others…": keep it for a body at rest, and say that a door which makes such a locus ends an edge at the change.
- **`crates/geom-brep/README.md` C7**, "So the edge refuses (`MixedDihedral`)": add the vertex, and the difference between flat, fold and pinch.
- **`docs/SELECT-DESIGN.md` GS-Q2**: its stated reason goes. The atom itself stays that row's question.

## The alternatives

**B. The loft door refuses, with a better message.** Coherent, and easy to reverse later. It makes the kernel's convenience a rule about shapes: an L to a convex outline, a tight-bend tube and a tilted D are sound solids with no other spelling as a loft. Imported copies would still need an answer. It loses except as the ending for folds and pinches.

**C. One edge may turn, and its class becomes a function along it.** Topology would then match what the author drew, one edge per strut, with no extra vertex to see. It loses because:
- every reader of the sign gains a case;
- the edge runs through a point where its two surfaces' intersection branches, so "the curve where these meet" no longer picks one curve;
- it reverses PR 9374's "the class is a fact of the whole edge".

It is the strongest rival. Choose it if the visible extra vertex matters more than one class per edge.

**D. Drop the refusal and leave the edge unmarked.** This was the state before PR 4907. Readers would then trust or guess a sign. It loses on `[loud-failure]`.

**E. Split inside the loft only.** The same bodies for struts, but a second home for one rule, and rims, imports and later constructions stay refused. It loses on `[one-way.places]`.

**F. Change the walls so that no turn arises** (other rulings, or triangles). The match says which points correspond, so this builds something the author did not write. An L to a convex outline has to turn anyway.

**What A costs.** One strut can be two edges, so edge counts and names can change when a dimension crosses a threshold. The vertex can be removed later (moving to C) without moving any surface.

## Confidence

- The turning point is where a second branch crosses: sure for a simple turn. A higher-order one is rarer and gets the same vertex.
- The three kinds of turn, and phase 0 being a pinch: sure in the numpy model. The kernel's own wall was not evaluated there.
- Pieces pass tier 3 with no new reading: likely. Read in `contact.rs` (`end_read`), not run. The case to test first is a piece that closes at *both* ends, such as the upper piece of a strut that ends on a circle.
- A pinched body cannot be served by the vertex alone: likely. A wall without a normal at a strut's interior point has no reading today.

## For the orchestrator

- **PR 10406** decides the surface, and this decides its edges, so neither waits on the other. If its question 1 ends in a fitted wall, the turn must be read from the surface the fit describes. A fit's own normals would move the point, and can invent turns on a nearly flat strut. Please tell LATHE.
- **Not reproduced:** the circle, hexagon, square witness. I modelled the hexagon–square slab with six placements of the two added points, and the circle–square slab with some of them. Only a circle–square slab turned, through flat at 0.41. Before the PR cites this witness, log which edge turns and how.
- **The split circle's phase advice** is overtaken by the match (PR 9154). The refusal should name `wrap`, not a phase.
- **To build:** separate flat from fold with the alignment reading that already exists (`MaterialPairing`). `MixedStations::Sign` does not tell them apart today.
- **Defects off the question, not filed:**
  - `MixedStations`' sentence claims a tangency at a pinch, where there is none.
  - `MixedDihedral` prints sample indices to users.
- **After it lands,** `refused_mixed`'s witnesses re-pin one by one as flat (builds) or fold and pinch (refuses). The hexagon's radius of 0.7 in `three_sections_of_different_counts_come_to_one` can go back to 1.0 if that witness turns out to be flat.
- I ran no cargo probe, and changed nothing in the repo.

