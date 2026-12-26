# Fixes for PR 11343, from its review

The report is `briefs/reports/review-pr-11343.md`; read it in full. Verdict: approve
with fixes. Do these beside the list in
`finish-a-torus-face-of-arcs-is-counted-by-its-closed-form.md`.

1. **Finding 1 is not yours.** It is filed as
   `work/scalar/a-turned-sphere-face-with-an-edge-that-is-no-circle-is-not-counted.md`. Do not
   take the red row into this PR.
2. **Finding 2: pin it.** A unit row that the `f64` claim has width and holds the known area.
   See it go red with the area taken bare.
3. **Finding 3: decide by reading.** If a refused region stays refused without
   `EnteredFaces::counted`, the field only saves a second reading: say that in its doc and in
   the body, or drop the field if the saving is not worth it. No row for a guard that is none.
4. **Finding 4**: reword the doc to what holds.
5. **Finding 6**: the body states the class of bends that main refuses, and not one bend.
6. **The first three style findings (both Q4s and the first Q1): fix.** `torus_claim` calls
   `volume_sign`, or both call one shared rule. Sweep for "entered" and for "no closed form" by
   sense as well as by word.
7. **The second Q2, the two Q7s on `torus_claim` and on `claims`, `hi(length).max(hi(-length))`
   and the `EnteredFaces` header**: fix each where the result is simpler, else one line in your
   report on why not. A new doc sentence is the last resort, and a shorter doc is welcome.
8. **The Q3 on `a_refused_census_is_reported_where_nothing_else_is`**: take the argument out of
   the test's doc, or hold it by a row.
9. Q8: leave GREEN's row where it is.

The PR stays a draft. When all is pushed, report the final head and what ran on it.
