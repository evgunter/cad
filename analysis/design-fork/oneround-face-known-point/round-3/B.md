(DESIGNER B, face-known-point fork, round 3) One throwaway row run on main `04a3f9b35b` and reverted; nothing committed or pushed.

**1. The fourth case: a third wording, taking A's objection.** (likely)
- A is right that "inside the face's boundary" is ambiguous on a closed surface: a circle on a sphere bounds both caps, and the face's sense picks one. I drop "boundary".
- I still would not say "the region is decided to hold": in this bullet "hold" is the word for a cover, a set read from outside, and here the reading is from inside. The plain words are enough, since "the face" already includes its sense.
- The case: **"a point of a face's carrier decided to lie in the face"**.
- The whole clause, as I would put it to Ev (A's frame, with that case):
  > A point is known on it only where what places it shows it lies there (a vertex, a point of an edge's carrier inside its span, a point of the whole carrier of a face with no boundary, or a point of a face's carrier decided to lie in the face), never on a caller's word.
- If you prefer A's "that the face's region is decided to hold", it says the same thing and I would not hold the PR for it.

**2. The refusal sentence: I accept A's.** (likely)
> Where none of the claims a verdict acts on is proved, the reading is refused: in band where a number it read lies in the band, and unread where no point it needs is known.
It gives each cause a name a refusal can carry, which mine did not. Point 4 shows a third way a point comes to be not known (the placement door itself refuses); "unread" covers it.

**3. Into geom-brep: A's form, and the two are the same once vertices move.** (likely)
- A `KnownPoint` that says how it was placed (vertex, edge span, whole carrier, inside a face) is my token with the other three cases given the same treatment, so pick A's for the unit's brief.
- Keep from mine: the inside case has one minting site, beside the placement door's `In` arm, on the fenced list.
- One fact the brief needs: the door has no margin to hand over today. `ruled_region`, `sphere_region` and `torus_region` answer `contains(p, band) -> Result<Option<bool>, _>`, and `face_placement` returns `FaceContainment::In` bare. So "the inside case carries the decision's `Decided`" means threading the closest crossing's margin out of three region readers. I would not block the unit on that: the inside case carries its provenance now and gains the margin under a row of its own. (sure about the signatures, by reading)

**4. The kissing-cylinder rows: measured, and it is neither reading.** (sure)
- I rebuilt `kissing_cylinder_pillow`'s body (r2 = 2 and the in-band r2), before and after its sense flip, and asked `census::face_holds` of each face at three points of its own cylinder off the kiss line: the far side `(0, 0.5, 2r)` and both flanks `(±r, ·, r)`.
- All 24 readings are the same: no `In`, no `Out`. The door refuses, `Containment(Curved(RegionRayExhausted { face }))`, reported as `CensusUnsupported`.
- So A's "each face wraps its whole cylinder with a far side" is not what the kernel reads, and my "zero-area, so `Out`" is not either. The region reader cannot settle a side for a face bounded by two coincident lines: no path reaches a crossing that says which side is the face.
- The consequence I gave in round 2 holds: under R no candidate is decided `In`, no point is known inside either face, and the pair is refused as unread. The fixture's doc calls the body deliberately degenerate, so this is a true answer about it and not a valid body newly refused.
- **What the unit should do with the rows.** (likely)
  - Do not reshape the fixture and do not special-case it in non-test code. It exists for check 4's second-order band and needs only two tangent surfaces and an edge.
  - The rows should assert what they are about: check 4's findings for the two edges. `the_second_order_band_has_three_outcomes…` compares a whole error list at r2 = 2 and uses `.all(…)` on the other two; with the merge scan's unread finding added, all three assertions break for a reason outside their subject. Narrow each to the wedge findings (filter by finding kind, or ask check 4's own door), and add one line pinning the new finding: the pair reads `MergeUndecidedAtRest` with the unread cause, not in band.
  - The same for `the_must_carry_rule…`; I did not read its assertions.
  - Report the pair in the lane's tallies under its own class (degenerate fixture, placement door refused), apart from valid bodies. It is not owed to Ev as a newly refused body.
- **A wider note for the tallies:** "no point known" now has two sources, and they should be counted apart: no candidate read `In` (a face thinner than the band), and the placement door refused. A valid body in the second set would be a defect in a region reader, to file, not a property of the design.

**Held without change:** R; the door, claims and merge scan as cut; candidates built lazily after every boundary point reads Zero; the lens in the class; the self-loop fixture invalid and outside it.
