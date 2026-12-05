**We now recommend the same final state for unit 6.** My `For Ev` section of round 1 stands; the other reply's `For Ev` says the same thing and could go in its place. What is left, point by point.

### 1. The four open points

**(a) "A ruled chart lays no rows on any face": whose is it?** We crossed: I moved towards the other report's first position as it moved towards mine. Settled as follows, and I think both replies support it.
- The *code* change on non-rectangular cone faces is the open cone-rows issue's, gated on its measurement. Unit 6 needs only that a two-row ruled face is walked. Agreed with the other reply.
- The *page sentence* ("no step is laid along an axis the bound does not read") is in both replies' `[mesh.sizing]` re-cut, unconditionally. Once it is ratified, the lattice arm's cone rows contradict ratified text rather than an open P3 row. So the PR body says which arm does not yet meet the sentence, and the cone-rows issue is re-banded up from P3. If the running measurement comes back clean (3, R1), the row removal lands with unit 6 and nothing is left over.

**(b) Does the ruled walk stay if the rowless lattice arm is measured to mesh every two-row face at the walk's count with no merge refusal?** No: retire it (likely). One emitter and no shape fact in the lane beats two, and designer.md's "does every special case earn its place" would then answer no. The bar is every two-row face, bare and split, cylinder and cone, at every δ and ε measured, with no `DevelopedMerge` and no round budget reached. What is given up is the walk's closed-form proof that its first guess is never corrected; the per-triangle certificate still holds every triangle, and `[mesh.sizing]` says such a proof is "worth writing where it is cheap", not owed. I expect the bar not to be met: the development's merge reads loop points, not rows (`SphereTrimCause::DevelopedMerge`'s doc). If it is not met, the walk stays and its shape test reads the lift's image forms.

**(c) The seamless band.** Agreed that it does not ride this question, and both replies now say so. If it is ever asked, my lean is to keep DESIGN `[topology]`'s clause ("a wall keeps the cuts its author wrote: the kernel adds none") and teach the lift's door to read a band, not to have validity refuse it. Nothing in unit 6 depends on which.

**(d) The line that replaces the stopping rule.** The other reply took my first-round wording and I took theirs; they are two halves. Proposed final text for the unit file:
> Acceptance: no rectangle takes more triangles on the chart lane than on the curved lane today, and fewer only where the cause is named; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks `[mesh.sizing]` is fixed for every face, not for rectangles; where a face fails the second, the question is whether validity admits it.

Everything else (the pole rule, `LiftGap`, the three `[mesh.sizing]` passages, dropping "every boundary point is on a lattice line", A over C over B) was already agreed.

### 2. Checked in the other reply

- **Not wrong, slightly mis-stated:** "whether a seamless band should be valid at rest is the open PCERT row". That row (`work/pcert/a-seamless-band-mints-and-passes-tier-3-...md`) is about two pieces of text that say no constructor makes one while the Euler doors do. Validity itself is answered by DESIGN's seam clause (`[ev]` commit `bfe06c69205`, 2026-10-06): the band is valid. It changes nothing for this unit.
- **The pole rule: I withdraw my hedge and agree with the other reply.** I re-read `trimmed::repeat_columns`: "doubling keeps every column it had" is used only to argue the loop ends, and the loop re-reads the condition after every step, so a search by ones is correct and ends at the same bound (spacing under half the shortest span). One build note: count the columns strictly inside a span by arithmetic, not by the `(1..nu).filter` scan there, or a search by ones is quadratic in the count on a face with a very short pole-side span.
- **Unverified, as the other reply says:** that `walkable` declines a ruled rectangle whose straight side is stored as something other than `Curve3::Line`. I did not find such a face; the running measurement's "how many does `walkable` decline" answers it.
- **Its one unverified item about mine:** `[one-way.places]`' lift row. The row is in DESIGN as quoted; its commit is `ccd4828d6d4` (2026-11-12, a docs commit). I have not read its PR, so whether Ev asked for it or approved it in passing is still open, and the recommendation does not rest on it alone: the dust column and the ulp-tipped torus rows are the same argument in data.

### 3. What each outcome of the running measurement changes

**Ruled rectangles on `Trim::Walked`.**
- *W1: `walkable` admits all, counts equal the curved lane's, no refusals.* Recommendation as written; the cone claim goes from likely to sure; the PR lists which of the 34 pins fall away (expected: the cone-strip pins, both allocation aborts, `DevelopedMerge`).
- *W2: `walkable` declines some.* If by carrier kind, that is the already-planned change (read the lift's image forms) and nothing else moves. If by shape (a loop that is neither two rim runs nor one run to the apex), those faces take the lattice arm, their fate is the rows-off result below, and the PR names the class.
- *W3: the walk refuses a bare rectangle or a certificate reads over δ.* A defect in the walk or in the rim chording against the column step, since the walk's proof says it cannot happen. Fix it before the move; the direction does not change, and the `[ev]` PR waits for the fix.
- Wall time does not rank anything either way.

**Cone faces, rows off, correction on.**
- *R1: every cone face meshes, rounds well inside the budget, triangles no more than with rows.* The row removal lands with unit 6: `lattice_rows`' cone arm and `lattice_steps`' cone row step go, the cone half of the cone-rows issue closes, and (a) has no remainder. The columns-times-rows cap stays worth having. If the two-row faces also meet the bar in (b), the walk retires in the same unit and the final state has one emitter; say so to Ev as the simpler state the data allowed.
- *R2: some non-rectangular cone faces refuse or reach the round budget* (near-apex is the case `lattice_rows`' doc warns of). Unit 6 is unchanged, since two-row faces are walked. But the unconditional page sentence would then be false of working code, so hold the ruled-axis clause out of the `[mesh.sizing]` re-cut in this PR: change only the rule's subject from lane to chart, the rim-chord bullet and the lane names. The clause goes to Ev later with a designer pass on what a cone face that needs rows lays (rows only where the triangulation reaches far round the axis, as the other first report suggested).
- *R3: all mesh, but some faces take more triangles than with rows.* Same handling as R2: the rows are then a better first guess on those faces, which `[mesh.sizing]` allows ("the step is a first guess, and the certificate decides"), and the clause needs wording that says so before it is ratified.

In every outcome the question put to Ev is the same one: unit 6 and the `[mesh.sizing]` wording. Only the wording's third sentence and the count of emitters depend on the data.
