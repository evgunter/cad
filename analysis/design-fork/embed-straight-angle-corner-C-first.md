## For Ev

**Recommendation (likely).** Where one face's two edges meet at a straight angle, the certificate reads that corner one order up, itself, over the first piece of the next edge. It takes two readings: the sign of the edge's bend off the shared edge's own curve continued past the vertex, and the depth the first order leaves there, decided within ε. Tier 3 keeps nothing new. An edge that bends to the face's side is then read as any convex corner is. One that bends the other way, or whose bend no piece decides, is read with the shared edge as one curve through the vertex, a reading that asks no angle and that plane faces already have. The text you approved on PR 8533 admits both readings; I would add two sentences so that this is stated. The two rows are not one question.

**Terms.**
- *E*: the edge the two faces of a pair share. *V*: a vertex at its end. *O*: the face's next edge at V.
- *E continued*: E's own curve followed past V on the face's surface. It is not part of the body.
- *Height*: how far O stands off E continued, positive toward the face. It is zero at V.
- *Rate*: the height's first derivative along O. *Bend*: its second derivative, O's geodesic curvature relative to E continued.
- *Dip*: how far O can stand on the wrong side of E continued just beside V.
- *Line reading*: "near V the face lies on E's side of E continued and meets it only along E". With it the partner's own surface can serve as the separator.
- *One-run reading*: E up to V and O from V read as one curve, with the face on one side of it. It reads no angle.

**What fact is being established.** The line reading above. It is a fact of position: O stands strictly on the face's side of E continued, off V. The rate was only a means to it. At a transverse corner the 1-jet decides it. At a straight angle the 1-jet is zero and the 2-jet decides it.

**Premise check.**
- This is the ordinary rounded outline (a line running tangent into an arc), not a rare case. It was found on plane faces on 2026-11-21 across about sixty fillet tests and answered there by the one-run reading (PR 7320, a lane's choice, not put to you).
- That answer was never wired for a cylinder's corner of a circle and an ellipse. An open row says so (`a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run`). The witness sits in that hole.
- The second-order reading was weighed then and set aside for two reasons. One: it exists only where O bends to the face's side. Two: it needs a decision that O does not dip back across E continued. PR 8533's decision 2 now supplies the second in kind (a depth, within ε). The first stands, which is why the one-run reading stays as the fallback.

**The answers, as final states.**

1. **The certificate reads the bend and the dip (recommended).**
   - Over O's piece at V: if the rate is one sign, as today. Otherwise the bend is read off its enclosure, held against no band, and the dip is at most (rate at V)² ÷ (2 × least bend over the piece), in metres through the chart's speed, decided within ε.
   - The dip is the concession the corner's vertex already carries (O may start within ε on E's wrong side), now bounded where the rate is not signed. It is held within ε on its own, beside the vertex's gap, as decision 4 holds the depth beside the edge's ε.
   - The enclosure of the bend is new and belongs to the chart curve's stored row, beside its rate. The lift supplies the enclosure; the certificate decides.
   - Left possible that should not be: nothing I can find. It can be reversed at this one site.
2. **The one-run reading alone, wired on every chart.** No new reading, no new enclosure, indifferent to the bend. But it proves a weaker fact: its zero follows O past V, off the shared edge, so the partner's surface cannot be the separator and only a graph separator signs it. On planes that took a second PR. A body whose true reason is "the face lies on one side of the partner's plane" would be proved the long way or not at all. Defensible, but I would not choose it alone.
3. **Tier 3 keeps the bend as a fact of the vertex.** Rejected. A straight corner is valid whichever way it bends, and valid when flat, so tier 3 has nothing to decide and would have to refuse or keep "undecided" on valid bodies. The proof also needs the sign over a piece, not at a point, so the certificate would read it anyway.

Answer 1 with answer 2's wiring as its fallback is the final state I recommend. A corner's side is read at the first order that decides it. A corner on the face's side at either order is read from its shared edge. Any other is read as one run.

**Worked example (the witness).** On the cylinder face, the circle is v = v₀ and the ellipse is v = v₀ + b(1 − cos s), s measured from V. The height is b(1 − cos s). Its rate, b·sin s, is zero at s = 0, so its enclosure over [0, w] touches zero for every w, and no piece is ever signed. Its bend, b·cos s, is positive over the whole piece, so the rate is positive off V and so is the height. The rate at V reads zero to the last bit, so the dip is zero.

**What a body gets when it cannot be established.**
- Bends away from the face: the face really does cross E continued, the line reading is false, and the corner is read as one run. On a cylinder, cone or sphere that reading is not wired yet, so the body refuses at once, naming the vertex, until the open row lands.
- Bend not decided at any piece (a joint flat to second order, such as a line into a spline that starts with zero curvature): a valid body. It is read as one run or refuses as uncertified. It does not get the tangent-contact refusal, whose recourse (the relative curvature's reciprocal) would tell the user to change a valid shape.

**Bodies that must still refuse, and what tells them from the witness.**
- The same joint with V slid off the ellipse's lowest point, so the ellipse starts downward and dips below the circle's line before rising. A dip within ε is conceded and the body certifies. Deeper, a small enough piece reads the rate negative: a reflex corner. Where the partner face lies under the dip the two faces cross and nothing certifies. What tells them apart is the depth, in metres, against ε.
- The same two curves leaving V along one ray (a horn) and not opposite rays: a tied vertex, tier 3's and decision 2's.

**Are the two rows one question? No (likely).** They share a symptom: a first-order sign asked over a piece that ends where the rate is zero.
- The witness is a fact of the body: a straight corner, and which way it bends.
- The sibling is a fact of the proof's coordinates. Its four corners are decided reflex corners (about a right angle between the edges) whose curve happens to be tangent to a chart axis's columns. A second-order reading would make that axis a graph with unbounded slope at V, which no separator can use.
- The sibling moves no verdict; it asks only for an earlier refusal. An earlier refusal concedes nothing, so its "new ε concession" framing is stale after PR 8533.

**Ratified text: partly decided.**
- The sentence of principle ("each reading is a sign, read off its enclosure and held against no band, or a distance, decided within ε where the proof concedes it beside what the cells share") admits both readings. (sure)
- The tangent-contact sentence lists contacts of two faces, or of one face's two edges along one ray. A straight angle is neither, so the text is silent on it, and its refusal clause would be wrong here.
- Provenance: agent-written text you approved on PR 8059 ("sounds good!") and PR 8533 (today, "may turn out to need to be revisited later").
- Words I would add after "Where tier 3 holds no fact, these readings are the only ones.":

> "A reading of one face alone goes one order up the same way: where a face's two edges meet at a straight angle, which side of the first edge's curve, continued past the vertex, the second stands on is read by the sign of its bend off that curve over its piece at the vertex, and the depth the first order leaves there is decided within ε. No such fact is tier 3's: the body is valid whichever way the edge bends."

**Confidence.**
- The recommendation: likely.
- The principle sentence admits it: sure.
- Tier 3 keeps nothing: likely.
- The rows are two questions: likely.
- The witness certifies once the corner is read: unsure. Nothing was run.

## For the orchestrator

**Corrections and context the brief lacked.**
- The finding is the third sighting of one class. The earlier rows are `work/embed/a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation` (PR 7320), `work/embedcorner/a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving` (PR 8036) and the open `work/embedchart/a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run` (P2, E). The new row should cite all three.
- The first of those records why the second-order reading was not built: "Why not the second-order reading". The second records, under "What a fix needs", that the cylinder was "likely the same reading; not measured".
- `present_corner`'s doc ("One run through the vertex") already says what a corner not decided at first order gets. In `reading_in`, `Reflex::Unread` is what withholds it on a cylinder, a cone and a sphere, by a table of surface kinds.
- PR 7320's choice of the run was the lane's. I found no ruling of Ev's on it (its PR comments concern a pin only).

**What I assumed or could not check (I ran nothing).**
- That face `12v1` is a cylinder. I inferred it from the ellipse, the chart-line circle and the `Reflex::Unread` exit. If it is a cone, its ellipse is a focal image, which `Form::of` reads as no curve, so the fallback run is further off.
- The finding's "crease of 5.2e-7 rad" does not fit a section circle of a cylinder lying in a plane, which would be a right angle. It may be the lean or the arc's length. Worth one line from the lane.
- That the bend is toward the face on the witness. I took this from "the rise is positive at every scale" and the 0.1 second derivative.
- That the pair `2v1` against `12v1` certifies once the corner is read. The probe can settle it before any build: let the piece at the vertex pass on the lane's `f64` second-derivative estimate and ask the body.
- Whether the one-run reading alone would certify the witness. Its zero is not read under a plane or the carrier arm, and the partner is a plane, so I doubt it.

**For the unit.**
- The reading belongs in the walk that `leaves_line` and `leaves_curve` share (`walk_from_vertex`'s `rises`), on the piece at the vertex only. `leaving` (a straight edge off a curve) has the same hole and is the fillet's straight foot case.
- `geom_brep::Pcurve` has `rate_box` and no enclosure of the rate's rate. A row with none (a projected spline) should read the whole line, so the corner falls to the run.
- A bend decided negative with the rate not signed is `Walked::Reflex`. That is safe unsound-wise: it only refuses or sends the corner to the run, which argues its own region.
- Mutants worth asking for: the dip bound dropped (a joint a real small angle off straight must stop certifying past ε); the bend read at V only and not over the piece; the sign taken with the face's side flipped.
- Must-refuse neighbours: the slid-vertex body above at a dip past ε with the partner under it; the horn.
- Whether "each within ε" or "the sum within ε" for the dip beside the vertex's gap is the one sub-choice. I followed decision 4 (each). If the lane finds `on_vertex` already spends the whole ε, say so on the PR.

**Whether this goes to Ev.** By your own rule (18:27Z) a lane may build it, since the principle sentence allows both readings. The two added sentences are new ratified text and need an `[ev]` PR. I would send them: the log shows this site sorted three different ways in two hours (17:29Z, 18:13Z, 18:27Z).

**A number worth a look.** In the five-more row's census table `leaves_line` has 745,450 undecided reads, of which 275,526 are on a signed rate. Decision 1 (signs) can only reach the 275,526. The other 469,924 straddle zero and are candidates for this class; a count of how many are the piece at a vertex would size the unit.

**Off the question, to file.**
- `corner_lean`'s doc calls itself "the one reading of a corner's angle". `leaves_line`, `leaves_curve`, `leaving`, `ray_inside`, `away_product` and tier 3's `tied` and `sense` each read it too, at their own levers. One row: a corner's turn is decided at several sites, and none of them owns it.
- The sibling row's "What it would take" paragraph should be restated after PR 8533. Its remedy sits with the reflex-run work (PR 8450's direction square to both edges), not with a tangency band. It stays P3.
- `on_vertex`'s doc says a dropped point lies "within the band" of the other edge, while PR 8533's body calls the vertex gap a distance within ε. One of the two wordings is loose.

**Files read.** `/root/embed-design/statement-corner.md`, `/home/user/cad/docs/prompts/designer.md`, `/home/user/cad/crates/topo/src/injective.rs` (`present_corner`, `reading_in`, `present_line_corner`, `leaves_line`, `walk_from_vertex`, `leaves_curve`, `leaving`, `line_onward`, `present_curved`, `on_vertex`, `ChartCurve::rate`), `/home/user/cad/crates/topo/src/tied_vertex.rs`, `/home/user/cad/crates/topo/src/rest_facts.rs`, `origin/embed/ev-lengths:docs/DESIGN.md`, PR 8533's body and comments, and `/home/user/cad/work/embed/log.md` from 16:30Z.
