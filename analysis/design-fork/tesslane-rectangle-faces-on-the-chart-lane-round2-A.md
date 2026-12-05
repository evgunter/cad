**We now recommend the same final state**, apart from two scope details below that change no code.

**(1) Point by point**

- **"A ruled chart lays no rows on any face."** We agree on it as the final state of the chart table. It belongs in this unit's text, because `[mesh.sizing]`'s re-cut already says it ("along an axis the bound does not read, no step is laid"). Building it for non-rectangular cone faces belongs to the open cone-rows issue, and it waits on that issue's measurement. Unit 6 does not depend on it: a cone rectangle is walked, and lays no rows either way.

- **Whether the walk stays.** The other reply checked my "rowless CDT in the lattice metric" mechanism and is right (below), and I concede it.
  - Final state: a ruled face whose loop is two rows is walked, a bare side counting as a side with no points on it. Every other ruled face goes to the lattice arm.
  - We agree on the condition for retiring the walk: if the rowless lattice arm meshes every two-row face at the walk's count, with no `DevelopedMerge`, the walk goes and one emitter remains.
  - The walk has a proof (`ruled_walk`'s module doc) and needs no correction, so if the two are equal it is a smaller, proved emitter. I would then still weigh keeping it over the lattice arm as the general one. That is a build choice, not Ev's, since the page names no emitter.

- **The seamless band.** I move to the other reply's position.
  - DESIGN `[topology]` says "a wall keeps the cuts its author wrote: the kernel adds none". I confirmed the clause in `docs/DESIGN.md`. With `git log --all -S`, this checkout returns `73d30b0ea87` (a design-fork restore commit). That is not the other reply's `bfe06c69205`, which may be the shallow checkout's doing, so its `[ev]` origin is unconfirmed by me.
  - That clause is later than (N) and contains (N) as its exception, with a wrap edge added at a singularity. So extending (N) to refuse the band would reverse it. My first report's lean is withdrawn.
  - I lean to keeping the clause: `topo::face_lift` reads a winding outer loop on a chart with no singular row as the strip between its two loops, cut where the reader chooses and stored nowhere.
  - It does not ride this question, because both lanes refuse the band today. It goes on the `pcert` row, as the other reply says.

- **The acceptance line.** I agree with the merged text:
  - no rectangle takes more triangles than on the curved lane today, and fewer only where the cause is named;
  - where the chart lane is denser on a face, find the arm that breaks `[mesh.sizing]` and fix it for every face;
  - where it is coarser and within δ, the curved lane was the one too fine;
  - where it refuses a face the curved lane meshes, ask whether validity admits that face.

**(2) Checked and found wrong in the other reply**
- Nothing.
- The development claim checks out: `AnalyticRow::development` exists in `chart_table.rs`. The DESIGN seam clause is present as quoted. Only its commit hash differs here, as noted above.
- Its data reading, that the D9 `LiftGap` faces are refused by both lanes, corrects my "possible finish defect". I withdraw that.
- The rim-only-cap file calling (N) "provisional, out of DESIGN" is now stale, as the other reply says.

**(3) What each result of the running measurement changes**

*Ruled rectangles on `Trim::Walked`:*
- **If every face is admitted and the count is equal:** the text stands as written ("two-row ruled faces are walked"), and the cone column of the table becomes "1, by construction, measured".
- **If `walkable` declines some faces** (it reads carrier kinds: Line/Circle):
  - The final state has `walkable` read the lift's image forms instead (two `v`-constant rows joined by `u`-constant sides).
  - The declined faces are named. If any is valid and the lattice arm refuses or inflates it, that face is a unit-6 blocker until the walk reads lifts.
- **If any walked count exceeds the curved lane's:** trace it before the `[ev]` PR. Under the acceptance line, a higher count is a defect, not a pass.

*Cone faces with rows off and the correction on:*
- **If they mesh with no new refusals and rounds stay well under 6:** "a ruled chart lays no rows on any face" is built with the cone-rows issue. The columns × rows cap issue becomes moot for cones but stays as a structural cap.
- **If they also match the walk on two-row faces with no `DevelopedMerge`:** the retire-the-walk option above opens. That is a build choice, and the `[ev]` text is unchanged.
- **If near-apex or short faces refuse, or spend the round budget:** non-rectangular cones keep their rows until a lemma or a graded rule earns them. The `[mesh.sizing]` sentence then needs a named exception, "on a ruled chart no step along a ruling, except the cone's [named rule], until [lemma]". That one exception would need Ev, as ratified text.
  - Unit 6 is unaffected, because rectangles are walked.

*Recommendation unchanged in direction*, so there is no new For Ev section.
