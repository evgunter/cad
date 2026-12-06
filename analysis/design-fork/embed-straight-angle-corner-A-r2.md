## For Ev

**Recommendation (likely). My answer has changed.** At a corner where one face's two edges meet at a straight angle, the certificate first reads one order up, over the next edge's piece at the vertex. It reads two things:
- the sign of the edge's bend off the shared edge's line continued past the vertex, from its enclosure, held against no band;
- how far the first order lets the edge dip to the wrong side of that line: at most (rate at the vertex)² ÷ (2 × the least bend over the piece), in metres, decided within ε.

Where the bend is toward the face, the corner is read like any convex corner, from its shared edge. Where it bends away, or no piece decides the bend, the two edges are read as one run through the vertex, a reading that reads no angle. That fallback is wired on every chart: the table of surface kinds in `reading_in` (`Reflex`) goes. Tier 3 keeps nothing new.

**What moved me.** Both other reports argued that the one-run reading moves the zero but not the separator. Here, "the zero" is the curve the presentation pins on the shared edge; "the separator" is the function that puts the two faces on opposite sides. I checked this in the tree.
- With the run reading, the face's zero runs past the vertex along the next edge.
- `past_read` reads such a zero only against a partner's presentation, "never in the carrier arm". So the partner's own surface (here plane `2v1`'s carrier) cannot be the separator.
- Only a graph separator (`graph_run`) can sign the pair. On planes that took a second PR, 8036.

So the run proves a weaker fact: the face lies on one side of its own boundary. The proof wants a positional fact: the face stands on the shared edge's side of that edge continued. The witness has the positional fact, and the 2-jet decides it. I had dismissed the order-up reading because it concedes a distance against a line "that is no geometry". That was wrong: the continued line is exactly what lets the partner's carrier separate. The vertex already concedes the next edge starting within ε of the wrong side (`on_vertex`), and the dip bound extends that concession to where the rate has no sign. Reading both in order is a hierarchy of facts, the same as today's line reading with the run behind it, not one fact stored twice.

**The three points.**
1. **Final state: changed, to the order-up reading first with the run as the fallback on every chart.** What decides it: the stronger fact should be proved wherever it holds. A body should not be pushed onto the harder graph separator when its real reason is "the face lies on one side of the partner's plane". I keep from my first answer that the table goes. I drop my point-sign dispatch: a rate at the vertex that has no sign no longer means the corner reading fails.
2. **The sibling row is not the same question: agree (with the report that said no), and disagree with the one that said yes.** The sibling row is the curve tangent to an axis's columns at a vertex. What decides it: the witness is a fact of the body (which way the joint bends). The sibling's four corners are decided reflex corners whose curve happens to be tangent to a chart axis. Read one order up over that axis, the curve is a graph only with an unbounded slope at the vertex, which no graph separator can use, and the row moves no verdict. The shared tool (a mean-value form on the piece at the vertex) does not make them one question. The row's claim that a "new ε concession" is needed is stale after PR 8533.
3. **Words in the ratified text: changed from "none" to "one sentence, optional for soundness".** What decides it: PR 8533's principle sentence already admits a sign and a distance conceded within ε beside a shared vertex (sure). But the one-order-up sentence lists only one-ray contacts, and its refusal names "the relative curvature's reciprocal" as the recourse. That recourse would tell a user to change a valid shape here. This site was also sorted three different ways in two hours. I would add, roughly, the sentence proposed in the second-round reports: a reading of one face alone at a straight angle goes one order up the same way, and no such fact is tier 3's, since the body is valid whichever way the edge bends. That is new ratified text, so it is yours to sign off.

**What changes this answer** (a lane is measuring both readings now):
- **Run alone certifies the witness pair with no separator work, and no measured body needs the order-up reading:** I go back to the run alone everywhere. A new enclosure and a new conceded distance that nothing needs are a flaw. The order-up reading is filed until a body needs it.
- **The run presents the corner but the pair stays unsigned, and the order-up reading lets the plane's carrier sign it:** this answer stands, confirmed.
- **The `f64` bend is not one sign over the first piece of any size:** the order-up reading does not reach this body. The run fallback carries it and the order-up reading's place is unproven.
- **Neither reading certifies:** the next exit decides it. The witness is then evidence for neither.

Confidence: recommendation likely; not one question likely; one optional sentence likely; that the witness certifies, unsure.

## For the orchestrator

**Checked in the tree** (`/home/user/cad`, read-only):
- `past_read`: its doc says a past side or curve is read only against a partner's presentation; with `against: None` (the carrier arm) it returns false.
- `through_read`: "Never in the carrier arm".
- `graph_run`'s doc: the graph separator runs on along the corner's other edge.
- `reading_in`: `Reflex::Unread` covers a cylinder's harmonic or projected curve, and the torus wall image gets `OneRun`.
- `line_onward` (a straight next edge's run) has no periodic gate; `curve_onward` (a curved next edge) is gated by `runs_through`.
- `leaves_line` holds `on_vertex` at the band before it walks.
- Together these back the other reports' claims that the run reading reaches the cylinder and that its zero is past the vertex.

**Not checked:**
- PR 7320's recorded reasons against the order-up reading.
- Whether `geom_brep::Pcurve` kinds can carry an enclosure of a chart curve's second derivative.
- Whether `graph_run` can sign plane `2v1` against cylinder `12v1`.
- That `12v1` is a cylinder. All three reports infer it, and the finding's "crease of 5.2e-7 rad" still does not fit.

**For the unit, if it is built:**
- The order-up reading goes in `walk_from_vertex`'s rise, on the piece at the vertex only.
- A bend decided away from the face is `Walked::Reflex`, which sends the corner to the run.
- Mutants:
  - drop the dip bound;
  - read the bend at the vertex point only, not over the piece;
  - flip the face's side.
- Must-refuse neighbour: the vertex slid along the ellipse until the dip passes ε, with the partner face under it.
- The vertex's gap and the dip are each held within ε, as decision 4 holds the depth beside the edge's own ε. If `on_vertex` already spends ε, raise that on the PR.
- `leaving` (a straight edge off a curve) has the same hole.
