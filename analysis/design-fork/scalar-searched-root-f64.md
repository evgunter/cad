# Design fork: where a searched crossing's root stands at f64 when the root is ill-conditioned

- Raised by PR 9147's review pair (one review's F1 MAJOR against the other's claim 2). The fork is the orchestrator's call to weigh: two readings of ratified text, and work on another program's ground (ONEROUND, open `[ev]` 9001).
- Protocol: `5b24fb5b1`.
- Drawn 2026-12-13T10:19:22Z, two `/dev/urandom` bytes: **56, 54**.
  - First byte 56 (below 86) → three designers.
  - Second byte 54, mod 3 = 0 → Fable is **A**; the two Opus designers are **B** and **C**.
- Brief: `briefs/designer-a-searched-roots-place-at-f64.md` @ `1c830134f` on `scalar/briefs`, the same for all three, the problem only.
- Dispatched as local subagents of the orchestrator, concurrently; served models are read from each agent's result when it reports.

## First reports (recorded before any reconciliation)

- **A**, delivered about 10:24Z (about 3 min after dispatch), `round-1/A.md`. Served model: Fable 5.2 by its definition (a local subagent). 132,894 tokens, 16 tool uses, 175 s.
  - Answer: a crossing too shallow to place is the tangent pose, decided before the search closes. Its band reaches to the run's rounding reach on the lever `L / sine`, with `L` the size of the numbers the residual is formed from. Past that decision the adjacent-float bracket is the root, read as a real number, and readers and the door stay as 9147 has them. The composite should be an instance of 9001's root step, not a second design. Defensible alternative: the f64 search proves its bracket at Interval (DL5.2 literally). Rejected: 9147 as is with DL5.2 re-worded; restoring a band ÷ sine reach.
  - One line of argument: bisecting to a sign change divides by the sine, and `[simple.conditioned]`'s "treated as real numbers" is conditional on the pose being decided first. The measured rows separate exactly at the rounding reach.
  - Confidence: likely. Rejected the framing: yes (the fault is one level down, in a pose never decided, not in what the crossing states). Ratified text: yes, add a sentence to "Float rounding" (a search divides by the slope at its root), and DL5.2's wording at f64.
  - On sequencing: hold 9147 until the pose decision precedes `walk::closed`; put the class question on 9001 rather than a parallel fork; share the plumbing with ONEROUND's parked row.
- **B**, delivered 10:37:36Z (about 16 min after dispatch), `round-1/B.md`. Served model: Opus 5.5 by its definition (a local subagent). 269,410 tokens, 50 tool uses, 957 s.
  - Answer: the rounding-reach pose decides every crossing's root, searched or closed form, generically. Steep: PR 9147 as it stands. Shallow: lean (narrowly) towards placing the root with an honest bracket whose ends are residual signs decided at the band (past Kε), about 2Kε/sin long, as its reach, with nothing charged. The alternative is to refuse as a near-tangency (its window over that bracket). Rejected: a rounding/sin reach (a charge); 9147 plus the P3 wording.
  - One line of argument: the residual is well-conditioned but its zero is not; every measured miss is 0.46–0.89 × u·L/sin, and R separates the two reviews' figures.
  - Confidence: likely (A over B: narrowly). Rejected the framing: yes ("searched" is not the class; closed-form roots carry the same error). Ratified text: yes, "Float rounding" (name a root over its sine as a case of "well-conditioned"), and DL5.2's clarification at f64. The P3 row is replaced.
  - On sequencing: not only sequencing; 9147 lands together with the pose. Build one root step with ONEROUND.
- **C**, delivered 10:37:55Z (about 16 min after dispatch), `round-1/C.md`. Served model: Opus 5.5 by its definition (a local subagent). 288,293 tokens, 58 tool uses, 975 s.
  - Answer: decide the pose; within R, the PR's bracket. Past R, prove the bracket's ends at `Interval` (widened from the f64 bracket until opposite sides are proved) and store the f64 candidate with that bracket as its reach; a closed form past R likewise. The alternative is to refuse past R. Rejected: the PR plus P3 wording; `Interval` for every crossing with no pose.
  - One line of argument: `[simple.conditioned]` is "pose, then real numbers"; the miss is about 0.3 × lever/R bands; readers already carry a reach, so refusing throws answers away.
  - Confidence: likely. Rejected the framing: partly (the class is every crossing that places a root). Ratified text: yes, one sentence in "Float rounding" (the shallow side proves its enclosure at `Interval` where readers carry a reach), and a DL5.2 clause.
  - On sequencing: the pose is ratified and needs no question; 9147 may merge with the pose added; the shallow interim (main's reach or refuse) is sequencing. Flags PR 9160 (CONIC) computing R off a band against ONEROUND's ruling.
- **Agreement on the final state: partial.**
  - All three hold that the rounding-reach pose decides a crossing's root before its bracket is read as real numbers, by ratified "Float rounding". The steep side is PR 9147's bracket as built.
  - All three hold that PR 9147 must not merge without the pose (not only sequencing), that the plumbing is ONEROUND's ruled hand-down of R from where a `Tol` is held, shared with its parked row, and that the P3 wording row is replaced.
  - They split three ways on the shallow side: A refuses as the tangent pose (B's and C's alternative); B places with a bracket decided at the band; C places with a bracket proved at `Interval` (A's defensible alternative). B and C each propose a new "Float rounding" sentence; A proposes a clarifying one.

## Round 2

- Dispatched 10:39:11–14Z to all three, the same message but for which file is "yours": `briefs/fork-f64-root/round-2.md` @ `fb3e28dfb` on `scalar/briefs`, with the three first reports beside it (labels only). Each agent is resumed with its own context (SendMessage). Asked:
  - what moved, on the shallow side: B's band-decided signs on a long residual chain; C's `Interval` inside an f64 run; and what A's refusal refuses that main answers;
  - one lever `L`, from where the residual's numbers are formed;
  - what 9147 lands with in the meantime, and whether that is sequencing;
  - the plumbing, and CONIC 9160's band-derived R;
  - what is Ev's to rule.
- At 10:40:01–04Z, one identical fact to all three (`briefs/fork-f64-root/round-2-fact.md` @ `21bf9b0a1`). ONEROUND's ruled threading of the run's `Tol` into `curve_face::cross` is half-built on `oneround/conic-distance-walk-wip` (last commit 2026-12-12T01:28Z, topo not building), behind Ev's unanswered `[ev]` 9001. It also lists ONEROUND's other open `[ev]` PRs on "Float rounding" (8299, 9022, 8315) and U5 (9005). Each designer is asked what that does to the interim for 9147 and to whether SCALAR builds the threading.
- **A** replied first, 10:40:54Z, `round-2/A.md`, with the fact folded in. **Moved**: from refusing to placing the shallow root with a bracket whose ends read past the band on opposite sides (B's), with two conditions. First, a chain-count factor: the residual's chain is not short, so the test reads (chain units ÷ 16) × L. Second, a third tier: L itself past R refuses as a kernel limit. Adopted C's lever: control-point hull norm plus the surface datum's norm plus the radii, read from above. On sequencing: 9147 lands with the pose read against the **session box** in place of R (a constant, a lower bound on R for every admitted run, and no threading), with the band bracket on the shallow side. SCALAR does not build the threading; ONEROUND is asked to cut it out of its WIP. Ev's part: one "Float rounding" sentence (pose plus band bracket), optionally "or proved at `Interval`" (shared with 9001), and a DL5.2 clause. It expects agreement except on whether `Interval` may be read there.
- **B**, 10:43:41Z, `round-2/B.md`. **Moved** from its own band-decided bracket to C's `Interval`-proved one. Its reason: the residual's chain is not short (rational de Boor in world coordinates, then a squared form), so a sign past Kε is the model's only by a premise, and the band bracket is 10³–10⁵ times looser. It adds that the residual's slope sign over the bracket is proved at `Interval` too. On L: at 9147's head, the world-origin distance of the span cover plus the surface datum's, read from above; it recommends re-posing the residual into the surface's chart frame, which makes L the cover's far distance from the datum plus the radii (9001's L). On sequencing: land C with the session-box threshold now (R later is sequencing); if 9147 must merge before Ev answers, main's reach on the box-shallow side. SCALAR does not build the threading. Ev's part: the store-with-`Interval` sentence (cross-linked with 9001's step 3), a clarifying "Float rounding" sentence, and a DL5.2 clause. Positions now: A for a band bracket first and `Interval` later if allowed; B and C (round 1) for an `Interval` bracket; nobody for refusing.
- **C**, 10:45:07Z, `round-2/C.md`. **Moved** from an `Interval` bracket now to a band-decided bracket now. Its reason: an `Interval` read inside an f64 run is new there, and it is 9001's question, so it is a later optional tightening decided with 9001. The spline-face precedent is weaker than claimed: there `Interval` is its method, not a cover for f64 rounding. Against B's objection: every band verdict on that residual rests on the same admission premise, so the bracket adds none, and it inherits the ruling of ONEROUND's `what-the-admission-floor-covers` fork. It must close on the residual, never on the torus's form. On L: the span hull's far distance from the world origin, plus the stated origin's norm, plus the radii; s is a lower bound of |F′|/|C′| over the bracket. Interim: the pose against the session box, with the band bracket. Plumbing: do not wait on 9001; cut the threading from ONEROUND's WIP as its own unit. To measure before landing: whether the f64 monotone verdict can be misread past R.
- **After round 2.** All three now place the shallow root (none refuses), take the session box in place of R until the threading lands, and say SCALAR should not wait on 9001 for the pose. Split: A and C put a band-decided bracket first, with `Interval` later with 9001. B puts an `Interval`-proved bracket now, and holds the band bracket unsound on a long chain; A answers that with a chain-count factor, C with "the same premise as every band verdict". Positions moved in round 2, so round 3 runs.

## Round 3

- Dispatched 10:45:54–56Z to all three, the same message but for which file is "yours": `briefs/fork-f64-root/round-3.md` @ `e87b37575`, with the round-2 reports (labels only). Asked:
  - the band bracket's soundness on a long chain: A's chain-count factor against 8299, and C's shared premise;
  - `Interval` now or later: a final-state difference, or sequencing;
  - one interim for 9147 that applies only ratified text;
  - the final sentences for Ev.
- **A**, 10:46:42Z, `round-3/A.md`. **Moved**: withdraws its chain-count factor and takes C's argument. The premise is shared with every band verdict on that residual, so B's objection falls on the steep side equally; it is ONEROUND's `what-the-admission-floor-covers` fork, and its cure is re-posing (residual in the chart frame, a follow-on), not counting. `Interval` now or later is sequencing in the code but a ruling in the text (9001's question), so 9147 should not answer it by landing. Interim: the pose against the session box with the band bracket, held to be ratified text applied (6964's pose, R ≥ box, DL5.2 as 8145 ruled it, `[verdicts]`). It would not use main's lever reach (8145 ruled the lever deleted); if the orchestrator judges placing a new decision, main's reach is an acceptable stopgap. Sentences given for Ev.
- **B**, 10:47:35Z, `round-3/B.md`. **Moved** to A's and C's order: a band bracket now, `Interval` later and only if Ev allows it (9001's question). It concedes C's points: the premise is shared, so its objection falls on the steep side too, and the spline-face door uses `Interval` as its method, not as a switch inside an f64 run. It rejects A's chain-count factor (an estimate of rounding, which `[simple.conditioned]` and 8299 exclude) and A's third tier (the floor fork's, and it would refuse far parts under the box). It withdraws its main-reach fallback (8145 retired it). Interim: box pose plus band bracket, ratified text applied. L: C's definition.
- **C**, 10:54:20Z, `round-3/C.md`. **Holds**, and meets A and B. Its argument: the shallow root's place is ill-posed at `f64` (read on L/s), but a bracket's two ends are not (each is the residual's sign, read on L), so deciding the ends is a re-posing ("Re-posing, never charging"), not a charge. It rests on the premise every reading of the residual shares, which the steep bracket needs more tightly and the ON check equally (the admission-floor question, settled once for every reader). A's factor is a site's own constant charged against R, which "Float rounding" already excludes; PR 9160's `2·(POINT_CHAIN_ULPS+2)·L < SHORT_CHAIN_ULPS·R` has the same shape (to flag to CONIC). `Interval` now or later: sequencing, plus one final-state question that is 9001's. Interim: the band bracket, ratified text applied, with the slope decided of one sign across it (taken from B). Tiers until R is threaded: L/s ≤ box takes 9147's bracket; L ≤ box < L/s the band bracket; L > box keeps main's reach (the floor fork's door; A's refusal there is that door arriving early). If any existing row moves under the box interim, B's fallback (main's reach on the box-shallow side), landing the bracket with the threading. Takes one L helper shared with PR 9160's `span_reach` (L, not 9160's band-derived R). Sentences given for Ev; suggests folding the question into 9001.

## Outcome

- **Agreed by all three** (judged on the final state, not the wording): pose each crossing first on its lever L/s against the rounding reach; steep takes PR 9147's adjacent-float bracket; shallow is placed, not refused, in a bracket whose ends are the residual's signs decided past the band; the session box stands in for R until ONEROUND's threading lands as its own unit; no chain-count factor; `Interval` later, only if Ev allows it with PR 9001. The P3 wording row is replaced, not ratified.
- **Left to the orchestrator (sequencing, not a fork):** the tier where L itself passes the box (A: refuse, round 2; B: the band bracket, no tier; C: keep main's reach). Taken: **the band bracket, no third tier** (B's). Its ends are signs read on L, a strictly weaker premise than main's reach (a place read on L/s), and both rest on the floor question, which this unit does not pre-empt by refusing. Also C's slope clause (the residual's slope decided of one sign across a shallow bracket) and C's condition on moved rows, taken as: a row that moves under the box interim is reported to the orchestrator before it is re-baselined.
- **Left to Ev, on the `[ev]` PR:** the two sentences ("Float rounding" and DL5.2), and whether an `f64` run may read `Interval` to prove a shallow bracket (with PR 9001). The PR opens on SCALAR's own branch, cross-linked to 9001, rather than on ONEROUND's PR.
- Usage, round 3 (harness token count): A 172,359; B 349,636 (cumulative, 98,953 ms for the turn); C 124,021 (503,566 ms for the turn).

**Time correction (2026-12-13, about 10:58Z).** The round-1 B and C, round-2 and round-3 times above were first written as agent-estimated clock times, 4–20 minutes ahead of the real clock. They are now the transcript's timestamps.

**Protocol hash correction (2026-12-13 20:20Z).** The protocol was recorded as `5b24fb5b1` (`git log -1 -- docs/DESIGN-FORK-PROTOCOL.md` in a shallow checkout). That commit is the shallow clone's graft: a render commit that reads as adding every file. The protocol's text there is identical to `01b2fbcb3f`, the hash other rows of that date name, so the row now names `01b2fbcb3f`.

## After the `[ev]` PR: Ev's questions (round 4)

- Ev, on PR 9181 at 2026-12-14T05:35:03Z (comment 7688765736), numbered by the PR body's three decisions. Verbatim:
  - "1. this sounds like a lot of complexity. is there any way to make things better conditioned so we don't have to do some weird conditional interval thing? are the cases that wouldn't work without this actually natural?"
  - "2. i don't think i understand the difference between this and the rejected thing"
  - "3. is this the same thing as 1? i would definitely like to avoid this, but if it's forced then i guess so. the mention of treating a sentence as final is concerning though. there is a lot of text that says some detail rather than the underlying principle, and it keeps getting interpreted as something that can't change, which is bad"
- **Round 4** was dispatched about 05:41Z to all three designers, each resumed with its own context. The brief is `briefs/fork-f64-root/round-4-ev.md` @ `d3115dd9e61`, the same for all three. It quotes Ev and asks five things:
  - whether a re-posing removes the conditional, saying what is intrinsic and what comes from how the residual is formed;
  - which natural cases are shallow, with numbers, under the box and under R, and what a user sees;
  - decision 2 against the rejected wording, on one worked example;
  - whether decision 3 is part of 1, and what never allowing it loses;
  - the proposed sentences rewritten to state principles, with details as current means.
- **A**, round 4, delivered about 05:47Z (`round-4/A.md`; 195,806 tokens, 3 tool uses, 188 s). **Reverses rounds 1–3.**
  - The split guards a promise the tolerance cannot keep even in exact arithmetic: a root within Kε, along the curve, of the exact one.
  - It recommends:
    - 9147's first form (one adjacent-float bracket read as real numbers);
    - the distance formed in the surface's frame (sure);
    - a stored root that claims "which root", not "how near";
    - the trim question re-posed as curve-against-edge within the band, one reader, closed forms included.
  - The stronger promise, if Ev holds it, forces the pose plus the band bracket, and `Interval` is still optional.
  - Shallow cases are rare at the true R; the box stand-in and world-frame `L` make them look common.
  - It asks Ev whether Ev holds the along-the-curve standard (PR 4357, agent-filed).
- **B**, round 4, delivered about 05:52Z (`round-4/B.md`; 126,167 tokens, 11 tool uses, 500 s).
  - **The split stays, but rare.** Change 1 is the residual formed about the surface's datum. With R in place of the box, grazing at the default ε is below sine 2e-8 for a 0.1 m part, wherever the part sits.
  - The grazing case is stated as the tangent pose's band, ratified on PR 6964. It is held in a stretch, its ends shown apart, as a touch is and as main's `Held::Stretch` is.
  - No `Interval` inside `f64`. "Final" is withdrawn.
  - Its worked example: under the rejected wording, a trim edge 30 bands along is read on the wrong side; under B's wording it is a typed refusal.
  - It rewrites the principle sentences for DL5.2 and "Float rounding".
  - **Splits from A:**
    - B keeps the along-the-curve standard and the stretch; A drops it and re-poses the reader as curve against edge.
    - Both agree on the surface-frame residual, on no `Interval`, and on withdrawing "final".
- **C**, round 4, delivered about 05:56Z (`round-4/C.md`).
  - **A test is forced (sure), and `Interval` is not (sure).**
  - Past R the crossing refuses, as the least turn does; the precedent is `past_rounding_reach` in `editor-core` mate. The band stretch is the defensible alternative, and it stays as 9147's interim.
  - The residual is formed locally. There is no new sentence for roots: the least-turn sentence is rewritten as the principle.
  - **After round 4:**
    - All three agree on the local (surface-frame) residual, on no `Interval` inside `f64`, on withdrawing "final", on sentences as principles, and on the remaining cases being unnatural at the true R.
    - They split on what happens past R: A runs no test and re-poses the reader as curve against edge; B holds the band stretch; C refuses.
    - Under that lies the standard itself: a stored root within the headroom of the stored model's exact root, which B and C keep and A questions.
- **Round 5 dispatched** at about 05:55Z (`briefs/fork-f64-root/round-5-cross.md`, `scalar/briefs` `c738e9f44a7`). Each designer reads the other two round-4 reports and answers its peers' examples: A's ε ÷ sine spread across admissible models, and B's and C's trim edge 20 bands out at 1e-12. Each names the ratified source for the along-the-curve standard and puts any remaining split as one question.
- **A**, round 5 (`round-5/A.md`). Still splits, and states the split as one question for Ev: along the curve within the band, or on the curve and the surface with a curve-against-edge reader. If Ev answers "along the curve", A takes C's refusal over B's stretch. A concedes that the no-test state is acceptable only together with its reader, and that 9147's guard stays until that reader lands. A finds no ratified clause for the along-the-curve standard; DL5.2's "candidates" are parameters the check admits. Its strongest point: on a steep-by-R crossing with an edge in the in-band run, admissible models disagree on the side, and no rounding test helps.
- **Orchestrator's check** of A's three items (`round-5/orchestrator-facts.md`). The curve-against-edge machinery exists (`curve_pair::meet`, every carrier pair) but is wired only for in-band runs and joined ends, not for strict crossings; nothing builds the crossing's reader. The steep bracket is independent of ε. `near_end` covers ε of arc, not ε ÷ sine.
- **B**, round 5 (`round-5/B.md`). **Moves to C:** refuse past R in the final state, the stretch kept as 9147's interim only, the local distance, no `Interval`, and C's merged principle sentence. The past-R refusal is typed like the least turn's (`IllConditioned{lever, reach}`). B sources the standard to DL5.2's "lies within the enclosure of the model's root its search proved" (`3606d1cebb7`, PR 8145). It rebuts A: 8145's Answer 1 ratified "In" for the 500-band edge, and its Answer 2 weighed A's reader and did not take it. The edge reader is SPLICE's question and independent of root placement. Remaining split: A against B and C, put as one question.
- **C**, round 5 (`round-5/C.md`). **Moves to B's round-4 state:** the stretch past R, because the band still decides one crossing in it, and C's own round-4 clause "only what the band still tells apart is decided" is the principle. It gives the principle sentences with that clause. It sources the standard to 8145 (Ev ruled the exact-root enclosure as the answer to an `[ev]` question) and "Float rounding" (PR 6964). Its one question for Ev matches A's and B's.
- **After round 5:**
  - All three put the same single question to Ev: does a stored `f64` root still claim to stand within the band's spare room of the stored model's own root, as DL5.2 has said since 8145? B and C say yes; A says no.
  - All three keep 9147's built guard as the interim.
  - B and C swapped on past-R handling (refuse or stretch). Both call it reversible and confined to the rare rows. The orchestrator's sequencing call: the stretch, which is built, stays; refuse-or-keep is settled when R is threaded, with numbers, as a current means. Ev is not asked.
- **To Ev, 06:03Z.** 9181's body was rewritten around the one question ("yes", from two designers, is the diff), the two sentences restated as principles, the fork-log row's reconciliation and question cells updated (`fd226fd3e83`), and Ev answered on the PR (comment 7689308309). The PR is retitled.
- **Ev asks, 06:27Z** (comment 7689764472): what was decision 2, since the rewritten body dropped it; and why is "yes" recommended over "no". **Answered at 06:29Z** (comment 7689805892), and the body was given the same text:
  - the original decision-2 sentence quoted, and the rejected wording beside it;
  - the difference is one condition, and "no" is close to the rejected wording, made sound by changing the claim and re-posing the readers;
  - "yes" recommended because it keeps 8145's claim and outcome, needs nothing new built, and does not answer on the wrong side meanwhile;
  - A's case stated fairly: fewer moving parts in the placing doors, and the ε ÷ sine disagreement on an edge's side, which the "yes" designers would serve with its own reader under either answer;
  - "yes" is the reversible answer.

## Ev's second set of questions (round 6)

- Ev, on PR 9181 at 2026-12-14T17:04:15Z (comment 7707155273), on the 06:29Z answer. Verbatim:
  - "1. was it explicitly contrasted to the current state then, or was the alternative just not considered?"
  - "2. sure, but which state is simpler in the long run? (especially with the "they would build it as its own reader" thing)"
- **The orchestrator's reading of PR 8145**, given to the designers as F1 to check:
  - The reader half of "no" was contrasted. The second answer was Designer A's: keep the ON stretch and re-pose the trim reader as an edge × edge meeting. B's alternatives B and C were contrasted too.
  - Those answers lost because a spline crossing and a straight crossing read differently, because no run is read on a cone or a spline face, and because the thin torus's stretch is a millimetre.
  - Not contrasted: Answer 1's premise that an adjacent-float bracket holds the root at `f64`. The miss of u·L ÷ sine was found on 2026-12-13.
  - F2: SPLICE's `curve_face::stretch` (PR 8039) reads only in-band runs, on carriers with `run_on`. It is not wired for strict crossings.
- **Ev told at 17:13:44Z** (comment 7707437907) that the questions are back with the designers. The comment gives F1 in short and says the 06:29Z point 1 overstated the case.
- **Round 6 dispatched** at about 17:12Z to all three designers, each resumed with its own context. The brief is `briefs/fork-f64-root/round-6-ev.md` @ `42b8a85cdf0` on `scalar/briefs`, the same for all three. It asks six things:
  - F1 confirmed or corrected, and whether 8145's grounds hold against today's "no";
  - the long-run mechanisms of each answer, with the reader counted under both, and whether "yes" is "no" plus the test;
  - whether the reader is needed under "yes";
  - span ends and close roots under "no";
  - what a user sees differently;
  - the recommendation, as ≤12 lines for Ev.
- **A**, round 6 (`round-6/A.md`, about 17:15Z; 243,218 tokens, 2 tool uses, 82 s).
  - **On 8145: not considered.** 8145 weighed the stretch as the crossing, not one determined root with a re-posed trim reader.
  - **"No" is simpler (likely).** With the reader, "yes" is "no" plus a test per door, a second bracket and R threaded down. Under "yes" the reader also needs a tie-break with the root's side.
  - **The trim reader is new wiring:** `curve_pair::meet` ahead of `placed_within_reach`. Span ends and close roots are carried by the walk's structure.
  - **Risks:** the `Interval` lane past R; `meet` near parallel; 9001 and 9203 rest on the same standard.
- **B**, round 6 (`round-6/B.md`, about 17:19Z; 239,278 tokens, 13 tool uses, 306 s). **Moves to "no".**
  - **Correction (a) to F1, verified.** A 12.1-band miss was measured on 2026-12-04 at 11:14Z (`60f462f2638`, on the P1 row), about eight hours after 8145 merged. It was read then as form-evaluation noise.
  - **Corrections (b) and (c).** Alternative C's ground ("one determined place") does not reach today's "no". The reader was on the P1 row from 2026-11-24.
  - **The test decides no side the reader doesn't.** Within one monotone piece, the curve between the stored point and the root stays within u·L of the surface.
  - **The reader under "yes"** would probably never be built.
- **C**, round 6 (`round-6/C.md`, about 17:20Z; 345,748 tokens, 13 tool uses, 363 s). **Moves to "no".**
  - **On 8145: not contrasted.** Alternative C was today's "no" in shape, but it was not set against the cost now known.
  - **"No" meets the pole clause's own condition.** The reader re-posing removes the sine.
  - **"No" is one principle at three sites:**
    - trim (new wiring);
    - span ends (the end run applied on the steep path);
    - close roots (existing for the composite; the roots-apart chord possibly re-posed).
  - **Owed:** "two solved corners agreeing".
  - It believed B still held "yes".
- **After round 6: agreed on "no".**
  - **Agreed by all three:**
    - 8145 did not contrast today's "no";
    - with the reader counted under both, "yes" is "no" plus the test, the tiers and one sentence;
    - on built models both store the same numbers;
    - 9147's guard stays until the trim wiring and the steep-path end run land, measured on the 56-band body.
  - **Owed checks:**
    - the monotone piece vouching the run between a curve × edge meeting and the root;
    - `meet` near parallel;
    - the `Interval` lane past R refusing loudly;
    - the roots-apart chord;
    - two solved corners.
- **Ev answered** at 17:21:00Z (comment 7707654979). The answer corrects the 17:13Z comment's date and says the 06:29Z points 1 and 2 do not survive.
- **ONEROUND told** on its log (PR 9284).
- **Round 7 (closing)** dispatched at about 17:23Z (`briefs/fork-f64-root/round-7-closing.md` @ `cdf980266f5`): the orchestrator's draft "no" text, three edits (two in DL5.2, one in "Float rounding"), for each designer to sign or amend, with the contradictions left elsewhere.
- **Round 7 replies** (`round-7/{A,B,C}.md`). All three amended the draft.
  - **A.** The reach must bound the bracket, not the piece. Feet are not covered. It flagged a new refusal zone between ε ÷ sine and Kε ÷ sine, and that the geom-brep `Stored` paragraph describes the code.
  - **B.** The reading must hold at every scalar, or the `Interval` leaf and the `f64` witness read 8145's example differently. The reading is posed per feature. The body is split at the meeting. Drop "searched" and the residual sentence.
  - **C.** The meeting is the answer and the split. Closed forms are named. The pole clause is stated as a re-posing.
- **Round 8, the second closing round** (`briefs/fork-f64-root/round-8-closing.md` @ `ce36e715903`): one merged text, the majority taken at each split.
  - **A and B** signed, each fixing the same clause in edit 2: "between the stored number and the root".
  - **C** signed edits 2 and 3 and corrected edits 1 and 4 against the code. The check admits within the bracket inside the enclosure. The bracket is "two adjacent floats where the walk proves each end's sign, longer where the band decides an end" (`walk.rs:940`). Edit 4 is scoped to `f64`.
  - **A and B signed C's corrections and C signed the clause** (about 17:29Z). **Agreed.**
- **Body checks.** None of the body items was called wrong. Sharpened:
  - the refusal zone is a bound, (K−1)ε ÷ sine wide for a curve leaving across the edge;
  - the vertex moves up to ε ÷ sine;
  - feet keep main's claim.
- **Dropped.** A's citation of a "PR 7140 count condition": PR 7140's thread holds no such condition. The body says only that the count is taken before the reader lands.
- **To Ev.** The diff `cbbaa53f8c3` states "no" (DL5.2 check, enclosure, reach and readers; "Float rounding" pole clause), with the fork-log row updated. The body was rewritten and the PR retitled. Ev was told at 17:31:25Z (comment 7707967328).
- **Usage** (harness subagent totals, cumulative per designer at the end of round 8): A 254,292; B 271,883; C 99,426. These are as reported per resume, not summed across resumes.

## Ev's answer

- **Ev**, 2026-12-14T17:39:55Z (comment 7708209165), verbatim: "ok, i think this is good, though i am concerned that my questioning made it sound like i preferred the other answer, when i was really just probing because the reasons given for preferring the original one didn't seem solid".
- **Merged** at 17:41Z (`5e15c6baf93`, head `00619e28e22`). The fork-log row's second half was filed with it:
  - none of the first reports matched; A's round-4 reversal is the approved state in outline;
  - usage, deduplicated by message id, first report / total: A 143,734 / 1,654,580; B 287,224 / 1,508,454; C 324,258 / 1,436,608;
  - models: Fable 5.2 = A, Opus 5.5 = B and C, read from the transcripts.
- **The orchestrator's answer to Ev's concern** (17:41:28Z, comment 7708253901):
  - each move rested on the 8145 record and on counting the reader under both;
  - A's round-4 turn came right after Ev's "this sounds like a lot of complexity";
  - the round-6 brief's "if Ev's question changes your answer, say so" invited deference;
  - the cost against "no" (the refusal zone) came out only in the closing rounds.
  - Offered: a line in `docs/prompts/designer.md` (an `[ev]` PR), and a blind designer check.
- **Follow-ons** are filed in PR 9286.
