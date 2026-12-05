# Design fork: what an iso-rectangle face is meshed from (TESSLANE unit `rectangle-faces-move-to-the-chart-lane`)

- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at `ddd201f411f`.
- Dispatched 2026-12-05T19:50Z by the TESSLANE orchestrator.
- Bytes (`od -An -N2 -tu1 /dev/urandom`): **112, 240**.
  - Arm byte 112 (not below 86): TWO designers. Label byte 240, even: the Opus designer is **A**, the Fable designer is **B**.
- The problem statement: `tesslane-rectangle-faces-on-the-chart-lane-problem.md` (no candidate cures). The measurement it cites is the lane report of 2026-12-05T19:42Z on `tesslane/rectangle-measure` @ `e84e7056f2a`.
- Designers dispatched concurrently 2026-12-05T19:44Z as background subagents of the orchestrator's session, identical prompts (designer.md by path; the problem file; the measurement branch's checkout read-only): A = agent a38451783afd42cad (harness model `opus`), B = agent a6bf7247fd16e46e9 (harness model `fable`). Versions per the session's model list: Opus 5.5, Fable 5.2.

## First reports (recorded before any reconciliation; A delivered 2026-12-05T19:48Z, B 19:51Z)

| | answer | one line of argument | confidence | rejected the framing? | proposes changing ratified text? | tokens / tool uses / seconds |
|---|---|---|---|---|---|---|
| A | Do unit 6 and retire `curved.rs` and the walk, after fixing two chart-lane arms for every face: no lattice rows on any ruled chart (cone as cylinder; certificate and correction decide), and one pole rule (the least count clearing the repeated-id condition, not doubling). `OuterOpen` is not the mesher's: extend Ev's ruling (N) to "every loop of a face closes in its chart" (Ev's to decide; alternative a virtual cut in `topo::face_lift`). `LiftGap` is the at-rest contract's. Replace the unit's stopping rule. | The measurement is evidence of two chart-lane arms breaking `[mesh.sizing]` on all faces (cone rows are extra work since PR 7615 put the correction on every chart), not of anything about rectangles. | likely (cone rows pending a near-apex correction measurement; seamless band unsure) | y (the stopping rule makes the curved lane the standard; "every boundary point on a lattice line" is not the mechanism) | y (`[mesh.sizing]`'s lane list and rim-chord bullet; a line that a ruled chart lays no rows; the unit's stopping rule) | 154,188 / 34 / 241.9 |
| B | Do unit 6, not as stated: one lane, one copy each of the lattice a chart lays and of a loop's place in its chart. A ruled rectangle (two rows) takes the chart lane's existing ruled walk, not the lattice arm the switch measured; least pole count (3); a row floor for the strip (thin lemon) in the table; a winding loop refuses in one place (`OuterOpen`), which both lanes already refuse; unminted faces are outside the finish. Options A (recommended), B stop, C a kept rectangle emitter as a fast path. | Every count difference is a line of the diff between two copies of one statement; the cone column measured an arm no ruled rectangle should take, and the brief's "the curved lane closes it" is contradicted by the data (47 of 48 `OuterOpen` rows refuse on the curved lane too). | likely (sure on the routing and on the `OuterOpen` data) | y (three premise corrections: the cone arm, the open loops, the unminted faces; the cylinder's "1" is arithmetic) | y (`[mesh.sizing]` names no lane: the rule's sentence, the rim-chord bullet, the budget's "on the trimmed and the curved lane"; the unit's stopping rule and its "what it is") | 210,512 / 50 / 409.1 |

Agreement on first reports: both do unit 6 with the chart lane's defects fixed first, both reject the stopping rule and the "boundary points on lattice lines" framing, both re-cut `[mesh.sizing]` to name no lane, both take the least pole count, both put unminted faces outside the finish. They differ on (1) what a cone rectangle is meshed by: A no rows on any ruled chart in the lattice arm; B the ruled walk for two-row faces, the lattice arm's cone rows a separate open issue; (2) the open loops: A reads the curved lane as meshing rim-only caps and asks Ev to extend ruling (N); B reads the data as both lanes refusing and nothing reopened; (3) B alone raises the strip's row floor and option C.

Orchestrator's check of B's correction (19:52Z, `measure/rectangle-lanes/data/mesh-suite.jsonl.gz`, face rows with a chart refusal, by cause and the curved lane's `off.ok`): `OuterOpen` 47 refused on the curved lane too, 1 meshed; `Gap` 24 and 6; `TrimLoopOrientation` 0 and 6. B's count holds; the problem statement's "8 ... the curved lane closes it through the pole or the period" was the measuring lane's reading, passed on unchecked by the orchestrator, and is wrong.

## Round 1 (2026-12-05, sent 19:53Z; each designer resumed and shown the other's first report whole, plus the correction above as `...-round1-sent.md`)

- A (replied 19:53Z): MOVED on the cone: a bare cone rectangle belongs on the chart lane's ruled walk (`Trim::Walked`), which the switch did not choose; its rows-off argument now applies only to non-rectangular lattice-arm cones (the filed issue, not unit 6). WITHDREW the ask to extend ruling (N): with 47 of 48 refused by both lanes it is not needed here. Took B's two-copies framing, the strip's row floor, the torus reading (likely), option C as a later addition. Holds the least pole count over doubling. Tokens, total after round 1: 166,542.
- B (replied 19:56Z): MOVED: fix the arms for every face (a ruled chart lays no rows on any face, pending the running measurement), and its reading of winding loops (a pole inside a face is settled by DESIGN `[topology]`; the only winding loops that pass the finish are seamless cylinder and cone bands). HOLDS: a two-row ruled face is walked, not triangulated (the development's `DevelopedMerge` reads boundary points, not rows; unit 4c measured it); do not extend (N) to refuse the seamless band (it would reverse DESIGN `[topology]`'s "a wall keeps the cuts its author wrote", an `[ev]` commit of 2026-10-06), and the band is not unit 6's question. Would change its recommendation to one emitter if the rowless lattice arm now meshes every two-row face at the walk's count with no merge refusal. Tokens, total: 237,026.

After round 1 both recommend: unit 6; route plane or chart lane; a two-row ruled face walked; no rows on a ruled chart; the least pole count; the strip's row floor; a winding loop refuses at the lift's door; unminted faces outside the finish; `[mesh.sizing]` names no lane; the stopping rule replaced; the seamless band off this question. Left: whether "no rows on every ruled face" is part of unit 6's final state or the open issue's (A) and whether the walk stays if the rowless arm matches it (B), both waiting on the second measurement.

## Round 2 (sent 19:56Z; each shown the other's round-1 reply whole; four open points named)

- A (replied 19:56Z): agrees. Concedes B's check of its mechanism (a cone triangulates in its development; `DevelopedMerge` reads loop points). MOVED on the seamless band to B's position: keep DESIGN `[topology]`'s clause, the band does not ride this question. "No rows on any ruled face" is the page's sentence in this unit and the open cone-rows issue's build. If the rowless arm matches the walk it would still weigh keeping the walk (it has a proof); a build choice, not Ev's. Tokens, total: 173,919.
- B (replied 19:56Z): agrees. Withdraws its hedge on the pole rule (least count; a build note on counting columns by arithmetic). Would retire the walk if the rowless arm meets the bar on every two-row face (expects it not to). Proposes the acceptance text that replaces the stopping rule, and states what each outcome of the running measurement changes (W1 to W3, R1 to R3): the question to Ev is the same in each; only the `[mesh.sizing]` re-cut's ruled-axis sentence and the count of emitters depend on the data. Tokens, total: 245,987.

**Reconciliation ended after round 2: both agree.** Unit 6 is done: every non-planar face is meshed by the chart lane from its stored lift; a ruled face whose loop is two rows is walked (a bare side is a side with no points on it), every other face takes the lattice arm; the chart table states once the lattice steps, no step along a ruling, the pole condition with its least count, and the strip's row floor; `curved.rs`, `walk::loop_polygon`, `pole_columns`, `grid_counts`, the `Rectangle` token and the split-side route fact go; a winding loop refuses at the lift's door and an unminted face refuses typed; `[mesh.sizing]` names no lane; the unit's stopping rule becomes an acceptance line. Off this question, by both: the seamless band (DESIGN's clause stands), the build of "no rows" on non-rectangular cone faces (the open issue, re-banded), whether the walk survives a rowless arm that matches it (a build choice). The seam clause's provenance checked by the orchestrator: `git log --all -S"keeps the cuts its author wrote" -- docs/DESIGN.md` ends at `bfe06c69205`, an `[ev]` commit.

The `[ev]` PR waits for the walk arm of the second measurement (asked first of the measuring lane), since both recommendations rest the cone column on a count "by construction, not yet run".

## Round 3 (sent 22:20Z; the second measurement, one sheet to both: `...-round3-sent.md`)

The measuring lane's second pass reported at 22:18Z on `tesslane/rectangle-measure` @ `148358f8512` with the cone rows off in the lattice arm, the least pole count and the bodies behind the refusals run through the validity tiers. It had NOT run the ruled walk (the arm the orchestrator's addendum asked for first; the lane had taken the addendum as not yet received and started it at 22:18Z). The orchestrator re-derived the cone refusal counts, the pole run and the thin lemon's tiers from the data files before sending. Each designer was asked what moved and for its report in final form, with the sentence that rests on the walk's count marked.

- A (replied 22:21Z; `...-round3-A.md`): direction unchanged. MOVED: "a ruled chart lays no rows on any face" comes out of this unit and out of the `[mesh.sizing]` re-wording (rows off refuses 43 of 95 ordinary non-rectangular cone faces at the correction budget's end); the cone's rows on non-rectangular faces go into the page's list of other constants as "quality, and a debt"; the thin lemon's fix is a precondition of the unit. Tokens, total: 182,744.
- B (replied 22:22Z; `...-round3-B.md`): direction unchanged. MOVED: the ruled-axis sentence is held out of the page (the outcome it named in round 2); the walk stays (the rowless lattice arm misses its bar: two `DevelopedMerge` bands and 44 full-turn frusta with a fold-guard row); the thin lemon is a condition of the unit. Adds nothing to the page about the cone's rows: a design pass of their own. Tokens, total: 268,196.

Same final state of the code. One difference in the text put to Ev: A adds a debt entry for the cone's rows to the page; B adds nothing.

## Round 4 (sent 22:23Z; each shown the other's round-3 report whole; `...-round4-sent.md` names the one difference)

- A (replied by 22:24Z; `...-round4-A.md`): MOVED: adopts B's acceptance line ("no face of a body valid at rest that the curved lane meshes is refused"). HOLDS the debt entry, and writes the difference as a ruling for Ev: (i) record the cone's rows under the page's other constants as "quality, and a debt"; (ii) leave the page silent until their design pass. Leans (i): after the re-cut the rule's subject is every lattice step, and rows no cell bound asks for would be unannounced. Checked B's figures (98 of 249; 44 frusta; 4%) and found nothing wrong. Tokens, total: 193,255.
- B (replied by 22:24Z; `...-round4-B.md`): MOVED to (i): its argument was against ratifying "no step along a ruling", which A's entry never contained; a page silent on rows that come from no cell bound is false by omission, and the page already carries one debt in the present tense (`BOUNDARY_CLEARANCE`). Adds to the entry `trimmed::GAP_TURNS` and one clause on what breaks without the rows, and gives the entry's text. Corrects A's "471 of 643": 597 of 643 cone rectangles are equal with rows off (44 keep the fold-guard row, 2 refuse). Confirms the seam clause's commit `bfe06c69205`. Tokens, total: 284,493.

**Reconciliation ended after round 4: both agree, on the code and on the text.** As after round 2, with three changes the second measurement made: (1) "no step along a ruling" is NOT added to `[mesh.sizing]`, and the chart table keeps the cone's rows on faces it does not walk; those rows get an entry under the page's other constants as "quality, and a debt"; (2) the walk stays (the rowless lattice arm misses the bar on 46 of 643 cone rectangles); (3) the thin lemon meshing on the chart lane is a condition of the unit, carried by the acceptance line's second clause. A's round-4 `For Ev` still frames (i)/(ii) as a ruling with a lean to (i); B's adopts (i).

Open before the `[ev]` PR: the walk's count on cone and cylinder rectangles (one marked sentence in each `For Ev`), in flight on the measuring lane since 22:18Z.

## Round 5 (sent 23:19Z; the walk's count, one sheet to both: `...-round5-sent.md`)

The measuring lane reported the walk arm at 23:18Z (`tesslane/rectangle-measure` @ `d320a346190`). The orchestrator re-derived the face rows from the two 4way data files before sending: at δ the walk's triangle count equals the curved lane's on every cylinder and cone rectangle meshed on both (`mesh` 4,671 and 1,105 face rows, `sweep` 3,033 and 210), no face the curved lane meshes refuses on the walk, one decline shared with the curved lane.

- A (replied 23:20Z; `...-round5-A.md`): no position moved; the marked sentence becomes the measured count; `For Ev` re-issued in final form. Tokens, total: 199,090.
- B (replied 23:21Z; `...-round5-B.md`): no position moved; the marked sentence is gone; the debt entry's wording changes by one clause (ordinary cone faces that mesh rowless take about as many triangles, not fewer). Tokens, total: 293,713.

Both agreed, as after round 4.

## Round 5b (sent ~23:21Z, identical to both: `...-round5b-sent.md`)

An orchestrator's miss: re-reading the 4way data after the round-5 replies, the orchestrator found two torus face families on which the chart lane takes MORE triangles than the curved lane (a full-turn half-tube torus at δ 0.18 to 0.7, 2.5 to 7.6 times, with 146 to 474 fold-cure points; a full-turn band, 4 more at every δ). Both `For Ev` sections said torus counts fall on the bands and hold elsewhere. The first pass had carried these only as "max 6.17" in a table and the orchestrator had not surfaced them.

- A (replied 23:24Z; `...-round5b-A.md`): direction unchanged. Both families are defects of the lattice arm under the acceptance line's first clause, traced and fixed for every torus face before the move; names them, with the thin lemon, as the unit's conditions. `For Ev` re-issued whole. Tokens, total: 204,766.
- B (replied 23:24Z; `...-round5b-B.md`): direction unchanged. Read the tree: the 4-triangle family is measured under `join::tests::FORCED` (every inside side split; both lanes lay the same nodes; two more forced-split sides, a difference of diagonals), and the half-tube family is the suite's `extreme_torus` (radii 10 and 0.05) at δ of 3.6 to 14 tube radii, where the chart lane reads each triangle's winding against the surface and cures it and `curved.rs` "reads no fold": which lane is right is not known. Changes the acceptance line ("before the join's split"; "greater only where the page requires it"), adds a third thing written twice (whether a triangle's winding is read against its surface) and a condition that the thin torus is traced and does not go from a mesh to a refusal. `For Ev` re-issued whole. Tokens, total: 322,340.

The orchestrator checked B's three cited facts in the tree (the `FORCED` block of `join.rs` and the test's doc; the comment in `curved.rs`'s emit pass; `extreme_torus` in `review_m2_pr6_errors.rs`): they hold.

Positions moved and did not meet: the two replies differ on whether the two families are defects fixed first (A) or one a test hook's diagonals and the other an unknown between two lanes (B), and on the acceptance line.

## Round 6 (sent 23:25Z; each shown the other's round-5b reply whole; `...-round6-sent.md` names four differences)

- A (replied 23:26Z; `...-round6-A.md`): MOVED to B's round-5b position on all four points after checking the tree (the `FORCED` switch; `curved.rs` reads no fold; `tessellate.rs` reads resolution only; `wound_against` is called from `trimmed.rs` and `join.rs` only): the band is not a defect; the thin torus's condition is that the cause is traced and no face goes from a mesh to a refusal; takes B's acceptance wording; adds the third thing written twice. `For Ev` re-issued whole. Tokens, total: 220,356.
- B (replied 23:28Z; `...-round6-B.md`): HOLDS on the band (vertex counts: 2 forced-split vertices on the curved lane, 4 on the chart lane; both 27 at δ 0.3). MOVED on the thin torus, most of the way to A's round-5b position: it is a defect of the chart lane fixed for every face, and names a cause from the code (likely, by arithmetic, not run): the fold read takes the carrier's normal at the point of the whole carrier nearest a triangle's flat centroid (`AnalyticRow::outward`, `geom_brep::implicit_outward_normal`), which on a tube thinner than the chord's sag is on the far side of the tube. Takes A's acceptance wording plus "before the join's split". `For Ev` re-issued whole. Tokens, total: 344,504.

The orchestrator checked B's two code citations (the read at `validate::centroid(tri)` in `trimmed.rs`; `outward`'s doc "at the foot of `p`"): they hold. The measuring lane was sent the run that settles the cause (`briefs/rectangle-measure-follow-up-3-addendum.md` on `tesslane/review-brief-ruled` @ `5900615bbec`).

Crossed: each now held roughly the other's round-5b position on the thin torus and on the acceptance line.

## Round 7 (sent 23:28Z; each shown the other's round-6 reply whole; `...-round7-sent.md`)

- A (replied 23:29Z; `...-round7-A.md`): MOVED to B's round-6 position: the fold read is the defect, read at a point of the triangle's own patch, fixed for every face (re-did the arithmetic by hand; likely); takes B's round-6 acceptance wording and its wording of the third thing. `For Ev` re-issued whole; this is A's final full text. Tokens, total: 230,757.
- B (replied 23:30Z; `...-round7-B.md`): HOLDS the fold read as the defect; corrects its own depth figures (about 0.29 at δ 0.7 and 0.074 at δ 0.18, against a tube radius of 0.05); adds that the curved lane's lattice-cell triangles are outward by algebra at any δ, so which lane is right no longer rests on the run; MOVED back to its round-5b acceptance wording. `For Ev` re-issued whole, with the one sentence that rests on the run marked; this is B's final full text. Tokens, total: 360,781.

Agreed on everything but the acceptance line's first clause, on which they had crossed: X ("no rectangle takes more triangles on the chart lane, before the join's split, than on the curved lane today, and fewer only where the cause is named") in A's section, Y ("a rectangle's triangle count before the join's split differs from the curved lane's today only where the cause is named, and is greater only where the page requires it") in B's.

## Round 8 (sent 23:30Z; the one sentence, both wordings named; `...-round8-sent.md`)

- A (`...-round8-A.md`): chose Y (the page is the standard, X puts the curved lane back as a ceiling; the algebra covers cell triangles only). Tokens, total: 234,874.
- B (`...-round8-B.md`): chose X (Y's clause has no known case; "no more" is a count and "where the page requires it" a judgement; a face that fails X comes back as a question). Tokens, total: 363,189.

Crossed again.

## Round 9 (sent 23:31Z; both arguments side by side; `...-round9-sent.md`)

- A (`...-round9-A.md`): the other's argument answers its own; takes X; would have accepted Y. Tokens, total: 237,187.
- B (`...-round9-B.md`): the other's argument answers its own; takes Y; would also accept X; "if the other reply has moved to X this round, take Y anyway". Adds a reading note: "the page requires it" means a promise of the page shown broken by the curved lane's mesh of that face, with the triangle named. Tokens, total: 366,551.

**Reconciliation ended after round 9.** Both agree on the code, the page's text and the unit's conditions. On the acceptance line's first clause each has argued for each wording on its merits, each says it accepts either, and neither wants the sentence put to Ev as a split. The orchestrator took Y, on B's stated tie-break and A's acceptance, with B's reading note in the unit file. The `For Ev` sections that go in the PR are the round-7 texts, verbatim: A's quotes X and B's quotes Y, and the PR body says so above them.

Token totals at the end: A 154,188 first report / 237,187 total; B 210,512 first report / 366,551 total.

