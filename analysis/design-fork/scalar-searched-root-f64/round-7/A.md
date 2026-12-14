**1. Sign or amend.**

**Edit 1: amend.** As drafted it redefines "the enclosure" as the whole piece. The reach channel then hands readers the piece's length as their allowance, which brings back main's wide refusals. "Far" also claims more than was measured. Replacement:
> At `f64` a search shows which root a number stands for, not how near it lies. It shows that a piece of the curve holds exactly one root (for the ring composite today: a piece read monotone, between two places read past the band on opposite sides), and that the number lies in that piece with its residual reading zero within the band. Rounding over the crossing's sine can leave the number past the band, along the curve, from the model's root. The bracket the door admits within (today, two adjacent floats) fixes which number is stored; it is not a bound on that distance.

The claim sentence after it should then read: "this number lies in the piece that holds the true root, and its residual reads zero".

**Edit 2: amend, for three reasons.**
- "Never of the stored number's place" is wrong. Where no feature is within the band of the curve, the side is read at the stored point.
- "At `f64`" should go. If the order of questions differs by scalar, `f64` says "on the edge" and `Interval` says "inside" for the same body.
- Round 6 found three different means, not one reader.

Replacement:
> A decision about where a crossing's root stands against a feature is asked first of the model, in a form the crossing's sine does not enter. Only where that leaves a side open is the side read at the stored number, and it is then the side the model's root stands on. Today: a trim edge by whether the curve comes within the band of the edge; a span end by the end's own point against the surface; two roots by the place between them that reads past the band. The stored number is where the body is split.

**Edit 3: amend lightly.**
- "Has no sine in it" should be "has none of that crossing's sine in it". A curve nearly parallel to the edge has its own pose in the curve-pair reading.
- The last sentence is sound as principle, but the local-frame residual is not on main. See point 4.

**2. Contradictions.**
- **Reach channel** ("for a crossing parameter, the enclosure's length along the edge"): change to "the length of the bracket its search closed on". It bounds which number was drawn, as "another admissible candidate" already means. It is not a distance to the root.
- **"Two solved corners agreeing"** and the re-anchored corner (PR 9134's sentence): these read a foot's place against a feature at the admitted value. Round 6 established nothing about feet. My Edit 2 says "a crossing's root" so that it does not silently cover them. PR 9203's foot needs its own look, and until then this sentence stands.
- **Pole clause, "no re-posing removes it"**: no contradiction. A root is now a case where re-posing the question does remove it. The pole clause keeps the cases where nothing does.
- **Enclosure-scalar paragraph** ("a reader answers for every member or refuses"): stands, with Edit 2's order of questions applying there too.
- **DL5.3** ("a solved value the model does determine … the tangent of the equation it solves"): stands. The tangent is read at the stored number and is insensitive to the miss.
- **Outside the three named sections:** `crates/geom-brep/README.md`'s paragraph on `curve_face::Stored`, "placed … in a face's trim … for every candidate within the reach", states the root-side reader as the trim reading. It needs the matching edit, or the two pages disagree.

**3. PR 8145's example: yes.** At slope 1e-3 the curve passes the edge 0.5ε off the surface, and the edge lies on the surface, so the curve is within the band of the edge.

**4. What Ev must be told.** I did not read the 17:21Z comment itself, so drop any of these it already says.
- **A new refusal zone.** A root between about ε ÷ sine and Kε ÷ sine from a trim edge puts the curve in the band's gap of that edge (neither within ε nor past Kε). That refuses as unresolved, where "yes" and main's closed forms answer "inside". In the 8145 example, a root 1,000 to 10,000 bands inside now refuses. It needs an actual edge in that zone, so aligned landings and clear interiors still answer. It is a class that newly refuses, and Ev's PR 7140 condition asks for a count before landing.
- **It changes closed-form crossings and every scalar**, not only searched roots at `f64`.
- **The text runs ahead of the code.** On main the guard PR 9147 merged (pose and stretch) is still in place, the boundary pass is not wired into `face_crossings`, and the residual is still formed in world coordinates. The design pages are present tense, so either this diff merges with those units or its PR body says which sentences are not yet true.
- **Not established:** feet (PR 9203); the conic and line × chart doors' own structure for two close roots; the `Interval` lane reading an `f64` witness whose number lies outside its bracket.
- **PR 9001 rests on the standard this retires.** ONEROUND should hear before Ev answers it.

**Not checked this round.** The drafts against `origin/main`'s current README line by line, and merged `walk.rs`. My knowledge of the merged guard comes from the round-5 facts.
