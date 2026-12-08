# Design fork: a triangle past a rim's chord folds, and neither lane takes it apart (TESSLANE, fork 11)

Protocol: `ddd201f411f` (`docs/DESIGN-FORK-PROTOCOL.md`).

Rows: `work/tesslane/a-shallow-frustum-walks-into-a-fold.md` (P1), `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2); owed before `how-few-pieces-a-turn-the-angular-cap-can-allow` moves N (`[ev]` PR 8752, fork 10).

## Draw (2026-12-08T02:17Z)

`od -An -tu1 -N2 /dev/urandom` → **181, 69**.
- First byte 181 ≥ 86 → two designers.
- Second byte 69, odd → Fable is A.

**Mapping: A = Fable 5.2, B = Opus 5.5.** Both dispatched concurrently as background subagents of the orchestrator's session with the identical statement (`...-problem.md`), reading checkout `tesslane-fork8` detached at main `d8a49d378ae`. Fresh agents, not fork 10's designers, who have seen each other's remarks on the cure.

Dispatched 2026-12-08T02:18Z: A = agent a022490e8f0915c44 (Fable 5.2), B = agent aa483df15466452af (Opus 5.5).

## First reports (recorded before any reconciliation; B delivered 2026-12-08T02:25Z, A 02:33Z; files `...-report-A.md`, `...-report-B.md`)

| | A | B |
|---|---|---|
| Answer | Two defects sharing one picture, each fixed at its cause. (1) A lane-placed point that the triangulation joins to a boundary chord it stands past is removed and the face rebuilt (after a fold, in `TrimmedFace::attempt`; never a point added). (2) The frustum's two rims' chords cross, so the chord pass owes the face a boundary that can be triangulated: (a) a cut at the offending point's azimuth (lean, `unsure` against b), (b) one count for both rims of a walked face, (c) refusal only. (3) What neither reaches refuses under its own name ("this face's chords cross at this δ"), not `FoldedTriangle`. | One missing idea, the *lens* of a boundary chord (the sliver between arc and chord), tested up front in two places. (1) The chord pass refines an edge until no boundary point of either face it bounds lies in a lens of its chords (a fixpoint). (2) The lattice lays no node in a lens. The walk is unchanged; the fold cure stays for pole folds; a fold over a boundary chord refuses at once. |
| One line of argument | The face the mesher fills is the one its chords bound, not the one its chart draws; a crossing boundary has no one-way triangulation, and the centre of a fold past a chord is past it too. | The chart counts the lens inside the face and the mesh's boundary puts it outside; neither the rim-chord rule nor the clearance reads the sag, so decide it before the first triangulation, as the clearance was ratified. |
| Confidence | likely (the (a)/(b) choice unsure) | likely (termination of the fixpoint near tangent corners unsure) |
| Framing rejected? | Yes: the frustum is not a lane's missing cure (the boundary crosses itself; the chart arm would refuse it too); the torus cure cannot converge at any budget; the torus node is not an accident of that box. | Yes: the frustum is not a defect of the walk (the boundary alone has winding −1; no lane can mesh it); the torus cure cannot converge by construction; the two refusals are one case (a chord's sag reaches across most of the face). |
| Ratified text challenged? | Extends, does not contradict: `[mesh.sizing]` "The lattice keeps clear of the boundary" (PR 6966) gains a sentence; the rim-chord rule gains the floor of (a) or (b). (b) would change PR 8752's input. | Extends, does not contradict: "Rim chords use the face's grid step" (S29) gains the lens clause; "The lattice keeps clear of the boundary" (PR 6966) gains the lens beside the clearance box. |
| Tokens / tool uses / seconds | 252,057 / 25 / 866 | 188,985 / 20 / 391 |

**Agreement on first reports** (orchestrator's reading, judged on the final state): they agree that the frustum is a matter for the chord pass and not for a lane, that the torus's cure cannot converge, that a fold over a boundary chord should not be handed to the centre cure, and that both README bullets gain a sentence, which is Ev's. They differ on (i) the lattice node: not laid in a lens, decided before the first triangulation (B), or removed after a fold and the face rebuilt (A; B's runner-up is close to it); (ii) the chord-pass rule's shape: refine an edge until no boundary point of either face lies in a lens, over every face (B), against a cut at the offending azimuth or one count for both rims, scoped to walked faces (A); (iii) A adds a refusal of its own name for what neither reaches, B refuses a fold over a boundary chord at once under the existing name. Not agreed: reconciliation opens.

## Round 1 (sent 2026-12-08T02:36Z; B replied 02:37Z, A 02:40Z)

Dispatched: both designers, resumed. Shown: each the other's first report whole, and the same seven questions (`...-round1-questions.md`). Replies: `...-round1-A.md`, `...-round1-B.md`. Tokens in total after the round: A 276,155, B 203,675.

What moved:
- **B moved to A's shape on both rules**: the lane's own point is taken out after a fold and the face triangulated again (the triangulation names the chord, and a face that meshes today is untouched), and the chord pass cuts at the offending point's azimuth instead of refining to a fixpoint. B withdrew the up-front lens test and the halving, and met A on the named refusal and on PR 8752's input (unchanged).
- **A moved** on the name (takes *lens* and B's one-line cause), on `FoldedTriangle`'s doc (it does not promise a rebuild; the promise is in `trimmed.rs`), on the test being the fold read and neither formula, and on the corner-brick row (now open; B moved the other way, to unsure).
- **Still crossed**: (i) what the chord pass's test reads: the face's own boundary points on every face (B) or a triangle the lane will write, so walked faces and the planar ring if measured (A, who computes that a half-tube's opposite rims read past each other's chords at any thickness, a tie at a chord's end); (ii) whether a point taken out is ever offered again (B: never; A: open).

Positions moved and did not meet: round 2.

## Round 2 (sent 2026-12-08T02:40Z; B replied 02:41Z, A 02:46Z)

Dispatched: both designers, resumed. Shown: each the other's round 1 reply whole, and the same five questions (`...-round2-questions.md`). Replies: `...-round2-A.md`, `...-round2-B.md`. Tokens in total after the round: A 294,463, B 217,971.

What moved: each moved towards the other and they passed in the middle.
- **The chord pass's test and its faces.** B checked A's half-tube computation against `validate::folded`, withdrew the every-face rule, and took A's round 1 form: the test reads the walk's own triangles, on faces triangulated from their boundary alone (walked; planar if the flat ring refuses). A took B's round 1 form (a boundary point past a chord of its own face, foot strictly inside, no triangulation read), withdrew "never refines away" (with a strict foot the every-face rule ends by aligning rims), and now names the faces by surface: plane, cylinder and cone on any lane, because they unroll flat.
- **A point taken out.** A moved to "never placed again", in the README; B moved to leaving it to the code and out of the README.
- Met: nothing rests on the corner-brick row; the list of agreed points in the round's questions stands (two causes, two homes; removal after a fold; a cut at the offending azimuth, cuts of a round applied together; a named refusal for a fold of boundary points alone; the centre cure only for a fold with no boundary side; PR 8752's clause unchanged).

Measurements delivered to the orchestrator during the round (lane report 02:42Z, landed on main as PR 8759): 7a a flat shoulder ring refuses `Triangulation` on the planar lane at δ 0.0728 and 0.075 (9-gon and 8-gon cross); 7b the N = 5 torus face has 4 columns of 64.83°, outer nodes 15.17° off (trace 6's 25.2° was a slip); 7c three small-rim points lie past large-rim chords on the P1 frustum.

Positions moved and did not meet: round 3, with the measurements shown to both identically (`...-round3-questions.md`).

## Round 3 (sent 2026-12-08T02:48Z; B replied 02:44Z by the stamp on its save, A after it; replies `...-round3-A.md`, `...-round3-B.md`)

Dispatched: both designers, resumed. Shown: each the other's round 2 reply whole, the lane's 7a–7c measurements verbatim, and the same five questions (`...-round3-questions.md`). Tokens in total after the round: A 315,988, B 229,850.

What moved:
- **B moved to A's round 2 statement and signed its text**: the chord pass's rule on the face's own boundary points, on plane, cylinder and cone faces on any lane; "not placed again" in the README. Its reasons: 7a (the same boundary fails on a second lane, so the rule cannot be about the walk), a cone face the chart arm takes, a planar face that is not two coaxial circles, and a chord with two points under it.
- **A held** that statement, added two cases the walk-triangle wording misses (a small rim chorded finer than its large one: the fold is in the walk's next triangle and the wording names no cut; a hole wholly inside an outer chord's lens, where no two chords cross), and rewrote both sentences longer, with the reason and "for good".
- The final states are the same. The texts signed are not (B signed A's round 2 sentences; A has since rewritten them), and on the read across `less_box`'s half-tube coming back not folded B would strike the surface list where A would keep it.

Round 4: confirmation, one text (`...-round4-questions.md`).

## Round 4, confirmation (sent 2026-12-08T02:47Z; both replied by 02:48Z; replies `...-round4-A.md`, `...-round4-B.md`)

Correction to the times above: the send and reply times written for rounds 2 and 3 were not all read from the clock. By the clock: round 2's replies were both in by 02:43Z, round 3 was sent at about 02:43Z, B's reply to it was saved at 02:44Z and A's before 02:47Z.

Dispatched: both designers, resumed. Shown: each the other's round 3 reply whole and the same four questions (`...-round4-questions.md`). Tokens in total after the round: A 328,128, B 238,391.

What moved:
- Both confirm the final state as the round's questions state it.
- **The text**: B signs A's round 3 sentences as written; A merged them (rule first, reason after), so the text B signed is not the latest.
- **The conditional** (if the read across the half-tube is not folded): they crossed again. B moved to keeping the surface list (its reason is the unrolling); A moved to striking it (the list is a special case only that read earns).

Round 5: the merged text put to both, and the conditional asked on its merits (`...-round5-questions.md`).

## Round 5 (sent 2026-12-08T02:49Z; replies `...-round5-A.md`, `...-round5-B.md`)

Dispatched: both designers, resumed. Shown: each the other's round 4 reply whole and the same two questions (`...-round5-questions.md`): sign the merged text, and the conditional on its merits. Tokens in total after the round: A 335,251, B 244,531.

What moved:
- **The conditional is gone.** B held "keep the surface list" (a rule's scope is the faces where its reason holds; no known counter-example is not evidence). A moved back to keeping it (the list is the rule's domain, not a special case; a surprise read would be a reason to claim less on a torus; the spline arm reads no fold, so "every face" is not one rule; no body needs it). Both: the three surfaces are named because they unroll flat, whatever the half-tube read gives.
- **The text.** B signed the merged text as it stood. A signed it with one change of meaning in the second bullet: "so a point there is not one of the face's" becomes "so a triangle from the chord to a point there is wound against the face", since the rule takes out only a point the triangulation joins to its chord.

## Round 6, one clause (B only; reply `...-round6-B.md`, question `...-round6-question-B.md`)

Dispatched: B, resumed, shown A's round 5 reply whole and asked whether it signs the changed clause. A was not dispatched: B's round 5 reply holds nothing A had not already taken (it signs A's merged text and keeps the list, as A does). B signed the change. Tokens in total: A 335,251, B 246,419.

## AGREED after six rounds

The recommendation both sign:
- **The lane's own point.** A point the lane placed that the triangulation joins to a boundary chord it stands past is taken out for good and the face triangulated again; no point is added for such a fold.
- **The chord pass.** On a plane, cylinder or cone face, on any lane: where a boundary point of the face stands past one of that face's chords, by the one fold read, with its foot strictly inside the chord, the chord takes a point at that foot, until none does; every face is read against the same chords and the cuts of a round are applied together. The three surfaces are named because they unroll flat, so such a point is a boundary that crosses itself in its face.
- **What is left** (a triangle of boundary points alone wound against its face) refuses at once under its own variant, the chords the cause and δ the lever; the centre cure is kept only for a fold with no boundary side.
- PR 8752's clause is unchanged.
- Text: the two additions to `crates/mesh/README.md` `[mesh.sizing]` as on the `[ev]` branch.

Left to the code by both: the variant's name; the budget of removal rounds and of the cut pass; whether a correction tries its other free side; how "foot strictly inside" is decided to f64. Named by A as a possible later extension, with no witness body: the sphere beside the three surfaces.

## Reopened by measurement: round 7 (sent 2026-12-08T02:53Z, after `[ev]` PR 8761 had opened; replies `...-round7-A.md`, `...-round7-B.md`)

The lane's trace 7e disagreed with the first addition as signed: on the traced thin torus, taking out only a node joined to a constrained chord leaves four folds (a middle-row node, a rim point and a section-curve point sharing no constraint) and the face does not mesh; taking out the node of any folded triangle with exactly two boundary corners meshes it. PR 8761's body was given a hold note on that addition at once.

Dispatched: both designers, resumed. Shown: the same file (`...-round7-questions.md`: four questions and the lane's 7d, 7e, 7f verbatim); neither was shown the other's reading. Tokens in total after the round: A 363,099, B 254,231.

What moved: both, independently, to the wider rule: the lane's point of a folded triangle whose other two corners are boundary points is taken out for good, a chord being the case where the two are neighbours. A identified the four folds by computation as the lens of a straight side between two boundary points that is not a chord (the rim's second point, the section curve's point at the next row, and the first column's middle node) and withdrew its round 1 arithmetic as incomplete. B could not pin the mechanism and rests the wider rule on the two measured cells. Both: the chord pass and the refusal stand; the pole map and the 12 fold-round faces under the wider rule are owed before building. They differ on what follows if a pole face regresses (B: keep the centre cure at the pole as a named exception; A: the rule comes back to the designers) and each wrote its own sentence.

Round 8 (`...-round8-questions.md`): one text; the pole; and the lane's 7g (a disc with a small hole wholly inside an outer chord's lens meshes with the hole filled and no refusal).

## Round 8 (sent 2026-12-08T02:58Z; replies `...-round8-A.md`, `...-round8-B.md`)

Dispatched: both designers, resumed. Shown: each the other's round 7 reply whole, the lane's 7g (a disc with a small hole wholly inside an outer chord's lens meshes with the hole filled, `Ok`, no refusal) and 7d as the face winds, and the same four questions. Tokens in total after the round: A 376,146, B 263,714.

What moved:
- **The second bullet's text: crossed.** Each signed the other's round 7 sentence (B takes A's "that side's lens", as the sharper account of the four folds; A takes B's, because its own claimed a geometry computed on one cell only).
- **The pole: crossed.** B moved to "the rule comes back to the designers"; A moved to a named exception (the sphere arm keeps the centre cure as a debt beside `MAX_FOLD_ROUNDS`; a cone face regressing comes back).
- **7g: agreed** that the first addition as signed cures it (the hole's points are boundary points past the outer chord, feet inside; one round of cuts puts the hole inside the outer polygon), that its reason sentence changes (nothing crosses there: one loop lies outside another), and that a refusal is owed on main now. They place the refusal differently (B: the planar lane and wherever a ring is classified; A: the chord pass's own test on the three surfaces, detection first, the cut after).
- A named a gap in the lane's run: its hack leaves a fold of boundary points alone to the centre cure, which the answer refuses.

Round 9 (`...-round9-questions.md`): the two texts by letter, on the merits; the reason sentence; where the refusal goes and whether it waits on Ev; the pole parked until the lane's run is in.

## Round 9 (sent 2026-12-08T03:00Z; replies `...-round9-A.md`, `...-round9-B.md`)

Dispatched: both designers, resumed. Shown: each the other's round 8 reply whole and the same five questions, asked for judgement on the merits and not a move to meet. Tokens as the harness reports them after the round: A 107,937 (the count fell from 376,146; the harness gives no reason, and a summarized context is my guess, not a reading), B 270,823.

What moved:
- **The second bullet's text: both name P** (its reasons are each read or measured; Q's lens of a longer side rests on one cell, and A computed Q's middle sentence false of a side straight across a face).
- **The refusal owed now: agreed.** A moved to B's place (where the fill is decided) after finding a defect in its own (below), names `region.rs` as the one home, and offers a form with no point-in-polygon. Both: it cannot refuse a right mesh and does not wait on Ev.
- **How many cuts: both object** that the sentence as signed fixes one cut per offender, and each rewrote it to leave the count to the code.
- **The reason sentence**: B signs (ii); A signs neither and merges them (one loop can cross itself, as on the frustum; "outside another" is true of any two holes).
- **New, from A, against a sentence both signed: the foot.** Read as the perpendicular foot on the straight chord, the test fires across a face (a plain cylinder at an odd chord count; a plate with a hole). A's repair: the foot is the nearest point of the chord's own curve.

Measurement in during the round (lane report 03:06Z, landed as PR 8765): 7h. Taking out only lattice nodes changes no outcome over the pole map and `mesh`'s ci set; taking out any lane point regresses 21 cells; folds of boundary points alone are 70 of the 102 folds on the faces that take rounds today, and the centre cure mends them.

Round 10 (`...-round10-questions.md`): 7h against the two signed rules (whose point is taken out; what a boundary-only fold does), the foot, and a whole rewritten For Ev.

## Round 10 (sent 2026-12-08T03:07Z; replies `...-round10-A.md`, `...-round10-B.md`)

Dispatched: both designers, resumed. Shown: each the other's round 9 reply whole, the lane's 7h, and the same questions. Tokens as the harness reports them after the round: A 131,266, B 283,147.

What moved:
- **Whose point is taken out: agreed, both MOVED on 7h.** A lattice node only; a point the cure or the correction added comes back when taken out, and the two cycle.
- **A fold of boundary points alone: agreed, both withdrew the at-once refusal.** 70 measured folds are of that kind and the centre cure mends them; they keep it, and its refusal when the rounds run out. The new variant keeps one use, the `region.rs` refusal.
- **The pole: agreed nothing is left for this fork** (the lattice-node spelling does not touch the pole cure).
- **The foot: not agreed.** B signs the first addition with the nearest point of the chord's curve. A, who proposed that repair in round 9, computes a body against it (a plate with a dovetail slot, all sides straight: the mouth's corner stands past the slot's bottom side with its nearest point strictly inside) and amends to a lens test: the foot is the nearest point of the chord's own arc, strictly inside it, with the point on the face's side of the arc.
- **The second bullet's text:** the same rule in two wordings.
- **The refusal's two forms:** both say neither is wrong; B names an exemption the side form needs (a side a loop traverses twice), A a point the ring form must pass (a ring touching its outer loop at a shared point) and a case it misses (a hole inside another hole's chords).
- Both ask for a count over the suites of what the first addition's test fires on, before it is built.

Round 11 (`...-round11-questions.md`, sent 03:12Z): the dovetail against the first text and any counter-example to the lens test; one text for each bullet; the count (asked of the lane at 03:13Z as 7i, both tests, no cut built).

## Round 11 (sent 2026-12-08T03:12Z; replies `...-round11-A.md`, `...-round11-B.md`)

Dispatched: both designers, resumed. Shown: each the other's round 10 reply whole and the same four questions. Tokens as the harness reports them after the round: A 156,904, B 295,559.

What moved:
- **The first addition's test: B MOVED to A's lens text, word for word.** B checked the dovetail against the nearest-point text as it would be built (a straight side is one chord, read in `chords.rs`) and found it a counter-example. A stands, and adds that an exemption for straight sides would not save the nearest-point text (a crowned slot bottom). Neither found a counter-example to the lens test. A names one inexactness on cones: the fold read is in space and the crossing in the unrolling, and on one frustum the read fires in a band of heights (0.0228 to 0.0234) where the unrolled chords do not cross (computed).
- **The second bullet's text: B MOVED to A's**, for its reason sentence and its last sentence ("every other fold").
- **The count:** both add bodies and reads to it (the dovetail, plain and crowned; a pinch ring; ties on walked cones; the thin torus as a control; five pieces a turn as well as eight; what main does with each firing face; hand-splits of the flat ring and the filled hole). Sent to the lane as additions to 7i.

**AGREED after eleven rounds.** The two README additions are A's round 10 texts, which both sign. The `[ev]` PR 8761 was updated at 03:17Z: the README (commit `3dc6a4b6471`), the fork-log row's reconciliation and to-Ev cells (`c3447973c17`), and the body, which now carries each designer's final For Ev whole and each first report, labels only. The count (7i) is out; the body says it is being counted and that a count against the expectation brings the text back to the designers.

Orchestrator's errors this fork, for the readout: the `[ev]` PR was opened after round 6 while three measurements were still out, and one of them (7e) overturned its first addition within hours; a hold note went on the body at once. The commit `3dc6a4b6471` names a fork-log change it does not carry (a script failed between the two edits); the next commit says so.

## Round 12 (sent 2026-12-08T04:35Z; replies `...-round12-A.md`, `...-round12-B.md`): reopened by the count

The agreement of round 11 stood for the rule and was reopened for one sentence by the lane's count (7i and its follow-ups, landed as PR 8770 and PR 8772): on the frustum at height 0.0231 main refuses with a strict fold and the lens test read in space fires, while the unrolled chords cross only below 0.0228, so the signed reason sentence ("such a face unrolls flat, so … the chorded boundary crosses itself, or its loops no longer nest") is not true of that face.

Dispatched: both designers, resumed. Shown: the same file (`tesslane-fork11-round12/for-both.md`): five questions and the lane's three reports whole. Tokens as the harness reports them after the round: A 177,378, B 308,189.

What moved:
- **Both AMEND the reason sentence, and both put "read in space" into the text.** They wrote different sentences. B: the crossing argument for the plane; on a cylinder or cone the chords leave the surface; and the list of three surfaces rests on the count, stated as a count. A: a geometric reason (in the unrolling the point is past the chord or only just inside it, and just inside it the only triangle the chord can take is the fold), marked likely, computed to leading order and measured on one frustum.
- **Ties, five pieces a turn, the torus control: both STAND.** Both: at five the lens is deeper and the filled hole more frequent, which bears on PR 8752's order (the `region.rs` refusal before N moves), not on this text. Both: a rule for a torus or sphere would be a different test.
- Both ask that the disc less a tangent rod at a fine δ (meshed with a non-manifold edge where four faces meet) get its own look.

Round 13 (`...-round13-questions.md`, sent 04:38Z): each shown the other's round 12 reply whole; one text for the reason.

## Round 13 (sent 2026-12-08T04:38Z; replies `...-round13-A.md`, `...-round13-B.md`)

Dispatched: both designers, resumed. Shown: each the other's round 12 reply whole and the same four questions. Tokens as the harness reports them after the round: A 199,932, B 315,307.

What moved: **they crossed.**
- B MOVED to A's geometric reason (a count is evidence and belongs in the PR body; a README states why the test is right), with the torus named in place of "a surface that does not unroll" (the sphere is not shown either way).
- A MOVED to B's measured reason and withdrew its own geometric sentence with a computation (on a frustum of radii 0.9 and 1 with 72° chords the fold read fires up to height 0.106 and the unrolled chords cross only below 0.097; at the top of the band the point is inside the unrolled chord by 9% of the lens's depth, so "only just inside" fails as wording; "the only triangle that chord can take" is shown on one face). A rewrote B's count sentence in the README's own idiom for measured reasons (marked a measurement, bounded to what was read, "held by no row", the tables' place named).
- Agreed by both: "read in space" inside the parenthesis; the surfaces left out named by what was counted.

Round 14 (`...-round14-questions.md`, sent 04:41Z): the two texts by letter (G geometric, M measured), the withdrawal's computation put to both, M's idiom put to both, and a declared default of M (it claims less; each clause read or measured).

## Round 14 (sent 2026-12-08T04:41Z; replies `...-round14-A.md`, `...-round14-B.md`)

Dispatched: both designers, resumed. Shown: the same file (`tesslane-fork11-round14/for-A.md`, `for-B.md`: the two texts by letter, the other's round 13 reply whole). Tokens as the harness reports them after the round: A 210,005 (A's final), B 321,900.

What moved: **both on M (the measured reason).**
- B MOVED back to M and signed it as A wrote it in round 13, unchanged.
- A STANDS on M and corrected its own text in two places: the clause "and on each one there whose chords make its mesh refuse or come out wrong" comes out (a claim about every refusal, which the count did not read: it read five bodies the test fires on); the torus clause becomes "counted at five" (ci torus faces were not counted at eight) with "and no other surface was read" added. A also gave a counter-example to G as wording (chord (−1,0)→(1,0), point (0,1), apex (0.9,1.5): a triangle of the chord that is not the fold exists where G says the fold is the only one).

So after round 14 the two signed texts differed by A's two corrections. Round 15 (`...-round15-question-B.md`, B only): the amended M put to B.

## Round 15 (B only; reply `...-round15-B.md`)

Dispatched: B, resumed. Shown: `tesslane-fork11-round15/for-B.md` (A's round 14 reply whole and the amended text). Tokens as the harness reports them after the round: B 325,682 (B's final).

What moved: **B MOVED: signs the amended first addition word for word**, and takes A's round 14 For Ev parts (the "Why only these three surfaces" bullet, the torus line under "Not chosen", the line added to "Confidence").

**AGREED after fifteen rounds.** The second addition is unchanged since round 11. The first addition's rule is unchanged since round 11 except "read in space" inside its parenthesis; its reason is the measured one. `[ev]` PR 8761 updated: README and the fork-log row's reconciliation and to-Ev cells in commit `658fa75112a` (pushed 04:43Z), the body at 04:44Z (the agreed reason, the count's tables, each designer's round 11 For Ev whole followed by the parts each changed in rounds 12 to 15, and the first reports; labels only).

Tokens, final, as the harness reports them: A 210,005 (rounds 1 to 14, no round 6 or 15), B 325,682 (rounds 1 to 15).

Orchestrator's note for the readout: the reason sentence signed at round 11 rested on an argument (the unrolling) that neither designer nor I had checked against a cone face where the chord is short of crossing; a lane's count found it. The text was reopened by measurement three times in all (rounds 7, 10, 12).
