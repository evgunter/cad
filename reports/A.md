# Designer A — first report (2026-12-12 21:07Z), verbatim

## For Ev

**Recommendation.** These are not three cases of one missing concept. The rows split by where in the walk the failure showed up, but the causes are two gaps in how a plane face's corner is read, plus one gap that really is a design question.

1. **Implementation, can be dispatched now.** Take a plane corner where a line and a curve leave a vertex tangent: either a straight corner (line runs on into an arc) or a horn (both leave along one ray). Read it from the line, and decide that the curve stays on the line's face side by its height, one order down. Today it is decided by its first-order rate, which is zero at the vertex. For a horn, take that side from the tie tier 3 already keeps, rather than deciding it again. This closes row 3 using the carrier arm that already exists. Measured, below. *Sure.*
2. **Implementation.** Corner readings of a plane face's region should not depend on what the pair shares. Where the face lies near a vertex is a fact of the face and the cell; only the zero (the part of the boundary that is shared) belongs to the pair. This gives a cell a presentation at a vertex shared alone (forms 2 and 3) and on the distance path. *Likely.*
3. **Your call (forms 2 and 3).** One face's edge leaves a shared vertex tangent into the other face's corner, with nothing tied there. My recommendation is **(a)**, *likely*: tier 3 keeps this as a tie of its own (edge against face), legal only where jet-determinate, kept with its arm. The question then reads it as it reads ties now. The alternative is **(b)**: the question decides it alone and tier 3 keeps no fact. Details below.

**Premise check.**
- **Row 3 is not missing a separator.** `A` and `B` are both planes, so they can only meet on the line where their planes cross, which is the shared line's carrier. Past the vertex, `A`'s arc stays strictly off that line: a circle lies on one side of its tangent. That is a fact in `A`'s own plane.
  - Today `A`'s corner is read as one run, line then arc (`present_corner`'s one-run reading). Its zero (the part of the boundary the separator must vanish on) takes in the arc, and `B`'s carrier vanishes on the arc only at second order. That is the dead end the row traced.
  - `A` is read from the line instead when `leaves_line` accepts the arc. Its zero is then the line alone, and `B`'s carrier signs it at first order, since the faces meet at 90°.
  - I checked this on current main (`61a3c92f1`) with EMBEDWALK's gate-log instrument. A stand-in made `leaves_line` accept the vertex's own piece: it reads the rate at the piece's far end once the rate at the vertex reads zero. The stand-in is not sound; it stands in for the second-order reading.
  - Results (only the row-3 asks move in any of the three runs):

| test | before | with the stand-in |
|---|---|---|
| `…_at_rest` (352 asks) | 316 Embedded, 12 Crosses at d ≤ 2.5e-16, 12 `Budget`, 12 `Departure` | the 12 Crosses are all Embedded (328); nothing else moves |
| `…_turned` | the same 12 pairs: Crosses | Embedded |
| `…_an_inflection_ruling` (484 asks) | 20 Plane/Plane Crosses at d < 1e-15 | Embedded |

  The pairs are exactly row 3's six (`6v3/12v5`, `5v1/12v5`, `4v1/12v5`, `3v3/10v3`, `5v3/12v5`, `4v1/6v3`, two asks each). On the inflection ruling, 16 more asks move from refusing at an edge to refusing at a vertex: Plane/Plane pairs, not traced.
- **Current main gives a worse verdict on these bodies than the rows say.** The rows, measured on `2ec87308a4`, recorded the row-3 pairs as refusing. On `61a3c92f1` they come out as **Crosses**: valid bodies reported as self-crossing, 44 asks over the three tests. Fix 1 clears all 44. The orchestrator files it.
- **Row 1 is stale.** On current main neither box witness refuses on a budget. The six turned asks reach the departure path and are the row-3 pairs above. The inflection ruling's 26 budget refusals are gone. `join2_r1_probes` is not re-measured. Fix 2 remains, as the clean-up that presents forms 2 and 3. *Likely.*
- **PR 8142's plane horn reader should stay dropped.** A horn and a straight corner are one reading from the line: the curve on the line's face side at second order. The line reading never asks which way along the line the curve leaves.

**What the options are for row 3, as final states.**
- **(A) Read from the line at second order (recommended).** The decision of which side the curve goes is made once, inside the face, by the existing curve-against-plane second-order reading (`geom_brep::enters_material_order2`), with the line's in-plane normal as the plane. After that every first-order separator works unchanged. The cost is one more conceded first-order term, the rate at the vertex taken as zero within the band, the same concession the second-order arm already lists. It also reaches `present_line_corner` on curved charts, since both share `leaves_line`. That case was raised in an earlier row and never measured.
- **(B) Keep the one-run reading and add a second-order carrier arm on the arc past the vertex.** This is a new separator for a fact that is only first order once the face is read correctly. The arc stays in the zero, and so does every fact about the partner that depends on it. Not recommended.
- **(C) Split `B`'s piece at `A`'s plane** (the row's second candidate). The half on `A`'s side still holds the line past the vertex, so it still needs (A)'s fact, and has more pieces. Rejected.

**Forms 2 and 3: the decision that is yours.**
- **The case.** Take a plane face's line or arc leaving a vertex shared alone, along a ray `d` that runs inside a cylinder face's corner, tangent to the cylinder. On the inflection ruling the cylinder bends off the line as `(x − 0.8)²/0.4`.
- **Why first order cannot settle it.** The plane's tangent cone at the vertex is a half-plane with `±d` on its rim. A plane through the vertex that leaves it on one side must contain `d`. But `d` lies inside the cylinder's corner, so any such plane cuts the cylinder's face both ways. *Sure.*
- **What current main does with it.** These pairs (`4v3/6v1`, `6v1/9v3`, `6v1/14v1` and others, 20 asks) come out as **Crosses at d ≈ 2.28e-10**, before any arm reads them. Fix 1 does not change that. The likely reason: the faces part at second order, so just past the vertex they stand closer than the clearance over a short run. The walk does not know that run belongs to the contact at the vertex, so it reads two nearby cells as a crossing. *Likely; not traced.* For a tie, tier 3's facts give the question how far each tie's contact runs.
- **(a) Tier 3 keeps an edge–face tie (recommended).** The fact holds the edge, the other face, which side the edge parts to and the arm it parts at, and is legal only where jet-determinate. Ties and ends then share one discipline: a tangency is decided once, by tier 3, and read by the question.
  - **What it changes:** DESIGN `[topology.tiers]` item 3, adding this third kind of tie. Your PR 8208 ruling on coincidences is untouched: the edge and the face are not on one carrier. ERROR-DESIGN E7's third item also changes. It now reads "second order where two faces, or a face's two edges, leave a shared edge or vertex along one tangent ray". It would add "or one face's edge leaves along a ray inside the other's corner, tangent to it".
  - **Reversible?** Yes: only the fact's producer and its reader depend on it.
- **(b) The question decides it alone; tier 3 keeps no fact.** No ratified text changes beyond E7's wording. But the question would need its own reading of the contact's run before the walk reaches the arm, which is a second home for something tier 3 already does for ties. It also leaves `tied_vertex`'s "a face tangent to another's edge is not a pair of sides" as a known gap.

`git log -S` cannot trace who wrote E7's line or `[topology.tiers]` item 3: this checkout is shallow, and both reach back only to the graft at `e64620a03`. Item 3's coincidence sentence is yours (PR 8208).

**Confidence.** Recommendation 1: *sure* (measured with a stand-in). Recommendation 2: *likely*. Option (a) over (b): *likely*, resting on the untraced Crosses mechanism.

## For the orchestrator

- **File a P0 now (wrong verdict).** On `61a3c92f1`, with `embedwalk/budget-remeasure-instrument` (`c35a079c5`, `e8fce50e3`, `d134adc17`) cherry-picked on top, `clearance::embedded` reports `Crosses` at d between 0 and 2.7e-15 on valid bodies. That is 12 asks at rest, 12 turned and 20 on the inflection ruling, all Plane/Plane on row 3's pairs. They were `Uncertified { Departure }` on `2ec87308a4`.
  - Suspects, unverified: PR 8991 (`embedwalk/loft-crosses`: "the verdict door's witness passes over a pair its face joins", "withdraw a self-crossing exhibit") and PR 8948 (radial-depth).
  - Also confirm the instrument's hook still asks what main's gate would ask.
- **The other 20 Crosses** (d ≈ 2.28e-10, Plane/Cylinder at the inflection's cylinder `6v1`) are forms 2 and 3. Route them to the Ev fork above, and trace the mechanism before the `[ev]` PR. My "the run of the contact is unread" is inferred, not traced.
- **Errors and gaps in the brief.**
  - Row 1's witnesses no longer refuse `Budget` on main.
  - Row 2's form-1 table (horn/partner Plane/Plane, 10 asks) does not appear among main's refusals on the at-rest test. What is left there is 24 Plane/Cylinder asks (12 `Budget`, 12 `Departure`), probably the seam-ruling row's. Neither is traced.
  - All three rows should be re-measured on main before anything is dispatched.
- **Implementing fix 1.**
  - Read `enters_material_order2`-style: the curve's second derivative against the line's in-plane toward-face normal, levered at the piece. Concede the vertex's rate as zero within the band.
  - `ChartCurve` has no second-derivative accessor. Harmonic rows have a closed form; rows read by their enclosures only would stay unread.
  - Horn side: from `Facts::ties`. `Tie`'s documentation warns its `parting_dir` is the whole parting, "never a horn's part of it in its face's plane". On a plane both edges lie in the face, so check that this is the same thing before reading it.
  - It also changes `present_line_corner`: run the cylinder line-corner suites.
  - Update the module docs' second-order concession list.
- **Fix 2:** `corner_of` returns `None` when nothing is shared and the vertex is not shared alone. `reading_in` at `OnShared::Alone` reads only two conics (`alone_run`), so a line and an arc at a vertex shared alone get no reading.
- **Probe artifacts.** My stand-in patch and logs were in my session's scratchpad; nothing was pushed.
- **Not run:** `join2_r1_probes`, and any ε other than the default.
