**(i) (T1) "leaves undecided there" → "leaves there": HOLD (my amendment).** It changes meaning:
- At an edge's end, at tier 3's stations, `read_dihedral` has decided the angle Zero (sin θ × folded arm ≤ ε).
- At a tie, `tied_vertex::tied` keeps an angle that lies inside the band.
- So "undecided" is false in both places, and the depth reading encloses the rate over the cell either way.
- If the other two keep the draft, it goes to Ev as a one-word choice.

**(ii) C's parenthesis: REJECT, though the substance is sound.**
- A reading that fails at a point of the contact fails on every cell that holds that point:
  - the relative curvature's least value over the cell is at most its value at the point;
  - a sign that straddles zero there straddles over any cell containing the point.
- So "no smaller cell can resolve it" already covers that case, and the point test is a sound way to find it early. It is worth building, chiefly for an osculating stretch between tier 3's stations.
- But R1's words already say it. The parenthesis adds no rule; it only names a method in the clause, which is the reason I gave for keeping methods out of `[BOUND]` on fork 8.
- B's reading is right: build it under R1 as an optimisation, and record it on the crate page.

**(iii) `Departs::Clear`: P1, C's amended sentence.**
- **Where it is built.** `sign_on` builds `Clear` only for a piece with `Zero::None`, one that holds none of what the faces share. It does so from `interval_sign_as(centred(ψ, …), SELF_INTERSECTION_DEPARTURE, band)`: ψ over the piece's rectangle, a distance in metres, decided past the band.
- **Where it is read.** At 13655 (the carrier arm), 13791 (`apart`, planes and the graph) and 15562 (a test helper), `Clear` alone settles the pair: "one face is more than the band off the separator and the other on its far side". The two pieces are then more than the band apart.
- **Why the band is needed.** That is the clause's own "pieces that do not meet are more than K·ε apart", proved by a distance that only clears (PR 7994's rule). It is not a rate multiplied by a length. `departing`'s argument against holding a band does not apply to it: that argument concerns how one sine is split between two faces under an engine-chosen separator, and `Clear` is no such share.
- **What breaks if it is read by sign alone (P2).** Take a piece that holds nothing shared, lying 1e-12 m on one side of a plane through the shared cell, with the other face's piece on the far side. Those two cells would certify. Nothing else catches it:
  - the asks read boundary parts and wholeness, never an interior point of a face coming near the other face;
  - between cells of meeting faces no distance refuses.
  
  So P2 would certify interior near-touches inside the band, early in the walk, wherever the cells are large.
- **Unchecked.** I did not check that `centred` is in metres for every `Psi` kind. The plane and the graph are; for a carrier I am relying on `Psi::lipschitz`'s worth.

**For Ev: one sentence changes.**
- *Old:* "Each reading it stands on is a sign, read off its enclosure and held against no band, or a distance it concedes beside what the cells share, decided within ε; no rate in it is multiplied by a length."
- *New:* "Each reading it stands on is a sign, read off its enclosure and held against no band, or a distance, decided within ε where the proof concedes it beside what the cells share and past the band where it stands a piece clear of a separator; no rate in it is multiplied by a length."
- Also, in the opening recommendation:
  - *Old:* "a distance it concedes beside what two cells share, decided within ε."
  - *New:* "a distance: conceded beside what two cells share and decided within ε, or showing a piece clear of a separator and decided past the band."

Nothing was built or run.
