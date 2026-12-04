# Model comparison — protocol

Opened by Ev, in-chat, 2026-11-10, the day after the Fable 5.2
release. This file holds ONLY the protocol in force now; it is edited
in place when the protocol changes and carries no history — git does.
The dated entries live in `docs/MODEL-COMPARE-LOG.md`, the rows one
file each in `docs/model-compare-log/rows/`.

**The question: on a dual-tier unit, what does a second reviewer buy
beside a Fable 5.2 reviewer, and does it matter whether the second is
Opus 5.5 or another Fable 5.2?** Every dual-tier unit's first reviewer
is Fable; one draw per unit decides whether the second is Opus or a
second Fable. Comparing the two arms separates the value of a second
model from the value of a second reading.

**Concluded (Ev, in-chat, 2026-12-04, on readout 1).** From 2026-11-10
to 2026-12-04 this experiment compared Opus and Fable as IMPLEMENTERS
and as REVIEWERS, with two independent draws per unit. Both questions
are closed. The models they settled are standing assignments in
`memories/orchestration-model.md`, not rules of this protocol:
implementers and their fix passes run on Opus 5.5, and a single
review runs on Fable 5.2 by default. Rows recorded before this change
answer those questions; rows recorded under this protocol answer the
one above and are not pooled with them for it (a readout may show the
earlier one-Opus-one-Fable pairs beside them, apart).

The experiment succeeds the concluded model A/B
(`docs/doc-ledger/model-ab-experiment-concludes.md`), whose instrument
it reuses where noted, under the protocol/log split. Its rows are not
pooled with that log's: different models, a different population, a
different instrument. This is process data, not a design reference:
nothing here binds kernel design.

**Changing the protocol** is Ev's call, and is a commit that edits
this file. Every row names the protocol it was recorded under by
COMMIT HASH: the last commit on main that touched this file when the
row is recorded (`git log -1 --format=%h origin/main --
docs/MODEL-COMPARE-PROTOCOL.md`, after a fetch).

## Rules

1. **Population.** Every implementation unit the review tiers
   (`memories/orchestration-model.md`) send to a DUAL review enters.
   Single-review units do not, nor do units on the orchestrator's
   read, designers, specs, rulings or the orchestrator's own work,
   which stay as `memories/orchestration-model.md` assigns them. Which
   tier a unit gets is decided there, before the draw, and never
   changed because of an arm.
2. **Spec first, then the draw.** The difficulty letter (H / M / L /
   S, as the dual-review protocol logs it) and the review tier are
   logged where the unit lives BEFORE the draw. The implementer runs
   on Opus 5.5 with no draw. The draw is one `/dev/urandom` byte at
   the first review's dispatch: even → the second reviewer is **Opus**
   (arm **FO**), odd → it is a second **Fable** (arm **FF**), 1:1. The
   first reviewer is always Fable.
   - A **unit lettered H or L** gets a **concurrent pair**: R1 is the
     Fable reviewer and R2 the drawn one, dispatched CONCURRENTLY on
     the SAME FROZEN HEAD (named in both briefs and the row). R1/R2 are
     dispatch-order labels and nothing else. The pair runs on the
     instrument of `docs/DUAL-REVIEW-PROTOCOL.md` (paused 2026-11-10),
     carried over unchanged: identical briefs, lane isolation on the
     read side (its rule 3), the fair-pair rule (its rule 4), the
     verdict ladder, the BILATERAL / UNILATERAL coding and tally
     criteria (its rule 6), and blinded coding (its rule 7, A/B
     re-randomised by a recorded byte). In an FF pair the two Fable
     reviewers are separate agents, and neither sees the other's work
     until both reports are in. The fix pass runs off the adjudicated
     union of both reviews' findings.
   - A **unit lettered M or S** runs **sequentially**: one Fable review
     on a frozen head; if it raises any MAJOR, a second review runs
     after the fix pass, on the fix pass's head, by the drawn arm's
     second reviewer (Opus in FO, a fresh Fable agent in FF), briefed
     with the same claims to falsify plus the adjudicated findings
     whose fixes it confirms, and reviewing the whole unit, not only
     the delta. A first review that raises no MAJOR is the unit's only
     review. The row records each review's model, verdict and
     findings, whether the second ran, and what it raised that the
     first did not.

   Each byte, its arm and the date are committed at once to a branch
   under `analysis/model-compare/`, never to the unit's branch.
   Changing the ratio is a protocol change.
3. **What an arm covers.** The arm is the second reviewer; a re-review
   by that reviewer after the fix pass is the same arm. If a
   reviewer's agent is lost, the re-dispatch is on the SAME model and
   the row records the loss; a re-dispatch on the other model, or a
   harness fallback to another model, makes the row unfair (rule 8).
4. **Model version, always.** Every agent the row names — the
   implementer, the fix pass, each reviewer, the orchestrator —
   carries its model's exact version ("Opus 5.5", "Fable 5.2"), never
   the family name alone, as the harness reports it for that agent
   (a session's `get_session` gives
   `external_metadata.last_served_model`; a subagent's comes from its
   result or its definition). Where it cannot be known, write
   "unknown" with the dispatch date; never infer it. A release is an
   era boundary: a readout reports each model version separately, and
   a row whose agent ran across a release SPANS it.
5. **Blinding.**
   - **No report names its model, or its pair's arm**, and reviewer
     lane commits carry no Co-Authored-By trailer, so the fix pass and
     the blind coder read findings, not a model. The PR body, the
     unit's log entry and any protocol warning stay arm-free until the
     row lands; re-read the PR thread immediately before briefing a
     reviewer. A leak is flagged on the EXPOSURE, whether or not a
     reviewer says it noticed.
   - **The orchestrator dispatches the reviews and so knows the arm**:
     its adjudication is UNBLINDED, and the row says so. The question
     therefore leans on what does not pass through that judgement
     (rule 7).
   - **Every brief is identical across arms and across a pair's two
     slots**: the same claims to falsify, the same pointer to
     `docs/prompts/reviewer-style-lane.md`, the same rubric.
6. **What a row records.** One file,
   `docs/model-compare-log/rows/PR-<n>.md`, named by the unit's PR,
   with:
   - **protocol** hash; **unit** (program, item, PR); **letter**,
     **tier** and its one-line reason; the draw's **byte** and **arm**
     (FO or FF); every agent's model and version (rule 4).
   - **Quality of the implementation.** Per review: verdict on the
     dual-review ladder (APPROVE · APPROVE-WITH-FIXES ·
     NOT-MERGEABLE-AS-IS · REJECT); MAJOR / MINOR / NOTE counts; each
     MAJOR in one line, marked DEMONSTRATED (a red probe, a mutant gone
     red, a compile-fail pin, a red CI row, a measured wrong value) or
     BY-INSPECTION; spec deviations, reported vs SILENT (silent ones
     weighted worst); and the rubric — idiom/structure, test quality
     (do the tests pin the real contract?), doc/comment honesty — each
     rated 1–5 with one line of evidence. Then: whether hosted CI was
     green on the implementer's first pushed head, and the fix pass's
     size (findings taken, lines changed).
   - **Quality of the review** (rule 7): each finding's adjudication —
     TAKEN, ARGUED DOWN (with the reason) or DUPLICATE — and whether
     the review executed anything (probes, mutants, the battery) or
     read only.
   - **Time.** Wall-clock as the harness reports it, per phase:
     implementation (dispatch to report), fix pass, each review; and
     dispatch to merge. Waits the agent did not cause (a build-slot
     lock, a CI queue) are noted where known, not subtracted.
   - **Tokens.** As the harness reports them, PER PHASE —
     implementation, fix pass, each review — never one lump sum. A
     missing figure is written missing, never zero or estimated.
   - **Relaxations**, naming the agent and its arm (rule 8), and
     anything else unusual about the unit.
7. **Measuring the second reviewer.** The question is read from the
   concurrent pairs, FO against FF: what R2 raised that R1 did not
   (its UNILATERAL findings, by severity, DEMONSTRATED or not), what
   R1 raised that R2 did not, and what R2 cost in time, tokens and
   dollars. Because a reviewer's own severity label is part of what
   is measured, the pair's two reports are kept for blind re-grading:
   both attribution-stripped reports (`A.md`, `B.md`) and the blind
   coding are committed to the unit's `analysis/model-compare/`
   branch, beside its bytes, when the coding is done. Later escapes
   (rule 10) count against both reviews of a pair that missed them.
   The orchestrator's TAKEN / ARGUED DOWN calls are recorded but,
   being unblinded, are a secondary measure, and a readout says which
   it leans on. Sequential units are recorded and read apart: their
   second review runs on another head, after a fix pass.
8. **Fair rows.** A change to one side's method — a narrowed scope, a
   lifted battery, a permitted substitution, a re-dispatch on the
   other model, an interrupted or truncated phase — is written into
   the row naming the agent and its arm. A half of a row (implementer
   or reviewer) whose agent ran under a method the other arm would not
   have had is recorded in full and excluded from that question's
   counts; the test is "would the other arm have been permitted the
   same". Unrecoverable figures are missing data, never zeros. A
   re-dispatch on Opus because Fable is unavailable is not this
   rule's case: rule 12 governs it.
9. **Record at merge.** The row rides the unit's own PR as its LAST
   commit, after every review is delivered, since it names the arms
   and reviewers read `git log`; a missing field blocks the row. An
   H- or L-lettered unit's row also carries the pair's correspondence
   (the bilateral headline, the unilateral findings each way with
   severity, the tally candidates), the blind coder's byte and
   result, and where the two reports are kept (rule 7).
10. **Later escapes.** When a defect is later traced to a unit in this
    log (an issue, a red row, a fix PR), append a line to its row
    naming it, the arm, and whether any review raised it.
11. **Readouts are off-file**, on the standing A/B rule: a directional
    result creates expectancy effects on triage, adjudication and
    dispatch. They live on a branch under `analysis/model-compare/`;
    an orchestrator with a dispatch in flight should not read them. A
    full readout runs when Ev asks for one; when ten fair concurrent
    pairs per arm have landed since the last readout, the orchestrator
    recording the tenth tells Ev so, with no result.
12. **When Fable is unavailable.** If a Fable reviewer of a unit in
    this experiment cannot run because the account's Fable usage limit
    is exhausted (a dispatch, or an agent mid-phase, refused with the
    limit error), the orchestrator asks Ev whether to proceed on Opus
    or to pause until the limit resets, stating the reset time, and
    dispatches nothing in a Fable agent's place until Ev answers. If
    Ev says proceed, the reviews in flight AND new ones run on Opus
    until the limit resets, and **no row is recorded for any unit with
    a review dispatched during the outage**. No draws are taken during
    the outage. The draws already taken stay on the
    `analysis/model-compare/` branch, with a note there naming each
    unit that records no row and why. Draws resume, and rows are
    recorded again, with the first dispatch after the reset. (Single
    reviews are outside this experiment; what they do in an outage is
    `memories/orchestration-model.md`'s.)
