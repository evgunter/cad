# Reviewer comparison — protocol

Opened by Ev, in-chat, 2026-12-22. This file holds ONLY the protocol
in force now; it is edited in place when the protocol changes and
carries no history — git does. The dated entries, model releases among
them, live in `docs/REVIEWER-COMPARE-LOG.md`, the rows one file each in
`docs/reviewer-compare-log/rows/`.

**The question: on a dual-tier unit whose first reviewer is the current
Opus, what does the SECOND reviewer buy, in findings, TIME and TOKEN
COST, and does it matter whether it is the current Fable or another
Opus?** One draw per unit decides the second reviewer: arm **OF** is a
Fable, arm **OO** a second Opus. Comparing the arms separates the value
of a second model from the value of a second reading. This is process
data, not a design reference: nothing here binds kernel design.

**Nothing is pooled across model versions.** Each arm runs on its
family's current version, and a pair of versions (one Opus, one Fable)
is an ERA. A release of either starts a new era: it gets a dated note
in the log, and draws go on.

- Every count, fit, prior and interval uses one era's rows only. A
  readout may show eras beside each other, labelled with their
  versions.
- A review served by a version other than its era's is recorded in full
  and excluded from the counts.
- No row of an earlier experiment (the model A/B, the model
  comparison, the second-reviewer experiment) enters any of them, even
  where a version matches: the population and the other arm differ.
- The rows drawn before this question replaced the last one (Opus
  against Fable as reviewers; the log dates the change) stay in
  `docs/reviewer-compare-log/rows/` and out of the counts. Their fair
  concurrent pairs are one Opus and one Fable on one head, as in OF,
  so a readout may show them beside the arms, labelled, as supporting
  evidence.

**Changing the protocol** is Ev's call, and is a commit that edits
this file. Every row names the protocol its unit was drawn under by
COMMIT HASH: the last commit on main that touched this file when the
draw is taken (`git log -1 --format=%h origin/main --
docs/REVIEWER-COMPARE-PROTOCOL.md`, after a fetch).

## Rules

1. **Population.** Every implementation unit the review tiers
   (`memories/orchestration-model.md`) send to a DUAL review enters.
   Single-review units do not: they take no draw and record no row.
   Nor do units on the orchestrator's read, designers, specs, rulings
   or the orchestrator's own work. Which tier a unit gets is decided
   before the draw, and never changed because of an arm.
2. **Spec first, then the draw.** The difficulty letter (H / M / L /
   S, as the dual-review protocol logs it) and the review tier are
   logged where the unit lives BEFORE the draw. The draw is one
   `/dev/urandom` byte at the first review's dispatch: even → the
   second reviewer is a second **Opus** (arm **OO**), odd → it is a
   **Fable** (arm **OF**), 1:1. The first reviewer is always Opus. The
   implementer is not drawn: it runs on the model
   `memories/orchestration-model.md` assigns.
   - A **unit lettered H or L** gets a **concurrent pair**: R1 is the
     Opus reviewer and R2 the drawn one, dispatched CONCURRENTLY on
     the SAME FROZEN HEAD (named in both briefs and the row). R1/R2 are
     dispatch-order labels and nothing else. The pair runs on the
     instrument of `docs/DUAL-REVIEW-PROTOCOL.md` (paused 2026-11-10),
     carried over unchanged: identical briefs, lane isolation on the
     read side (its rule 3), the fair-pair rule (its rule 4), the
     verdict ladder, the BILATERAL / UNILATERAL coding and tally
     criteria (its rule 6), and blinded coding (its rule 7, A/B
     re-randomised by a recorded byte). In an OO pair the two
     reviewers are separate fresh agents. The fix pass runs off the
     adjudicated union of both reviews' findings.
   - A **unit lettered M or S** runs **sequentially**: one Opus review
     on a frozen head; if it raises any MAJOR, a second review runs
     after the fix pass, on the fix pass's head, by the drawn second
     reviewer (a fresh agent in either arm), briefed with the same
     claims to falsify plus the adjudicated findings whose fixes it
     confirms, and reviewing the whole unit, not only the delta. A
     first review that raises no MAJOR is the unit's only review. The
     row records each review's model, verdict and findings, whether
     the second ran, and what it raised that the first did not.

   Each byte, its arm and the date are committed at once to a branch
   under `analysis/reviewer-compare/`, never to the unit's branch.
   Changing the ratio is a protocol change.
3. **What an arm covers.** The arm is the second reviewer; a re-review
   by it after the fix pass is the same arm. If a reviewer's agent is
   lost, the re-dispatch is on the SAME model and the row records the
   loss; a re-dispatch on the other model, or a harness fallback to
   another model, makes the row unfair (rule 8).
4. **Model version, always.** Every agent the row names — the
   implementer, the fix pass, each reviewer, the orchestrator —
   carries its model's exact version ("Fable 5.2"), never the family
   name alone, as the harness reports it for that agent
   (a session's `get_session` gives
   `external_metadata.last_served_model`; a subagent's comes from its
   result or its definition). Check the reviewer's version when its
   report arrives, not from what was asked for at dispatch: a family
   alias may still resolve to an older version. Where it cannot be
   known, write "unknown" with the dispatch date; never infer it. An
   unknown reviewer is excluded from the counts. A readout reports the
   implementer's versions separately too, and a row with an agent that
   ran across a release SPANS it.
5. **Blinding.**
   - **The reviewer never learns the implementer's model.**
     Implementer briefs say "NO Co-Authored-By trailer in lane commits
     (blinding overrides the harness convention); if one lands in a
     PUSHED commit, note it in the PR body and CARRY ON — never
     rewrite history"; the implementation report is checked for
     self-naming before it reaches a reviewer; the PR body, the unit's
     log entry and any protocol warning stay arm-free until the row
     lands. Re-read the PR thread immediately before briefing a
     reviewer. A leak is flagged on the EXPOSURE, whether or not a
     reviewer says it noticed.
   - **No report names its model, or its pair's arm**, and reviewer lane
     commits carry no Co-Authored-By trailer either, so the fix pass
     and the blind coder read findings, not a model. The orchestrator
     dispatches the reviews and so knows the arm: its adjudication is UNBLINDED, and
     the row says so. The question therefore leans on what does not
     pass through that judgement (rule 7).
   - **Every brief is identical across arms and across a pair's two
     slots**: the same claims to
     falsify, the same pointer to
     `docs/prompts/reviewer-style-lane.md`, the same rubric.
6. **What a row records.** One file,
   `docs/reviewer-compare-log/rows/PR-<n>.md`, named by the unit's PR,
   with:
   - **protocol** hash; **unit** (program, item, PR); **letter**, **tier**
     and its one-line reason; the draw's **byte** and **arm** (OO or
     OF); every agent's model and version (rule 4).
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
   concurrent pairs, OF against OO: what R2 raised that R1 did not (its
   UNILATERAL findings, by severity, DEMONSTRATED or not), what R1
   raised that R2 did not, and what R2 cost in time and tokens. In an
   OO pair the two reviewers are interchangeable, so a readout may read
   it in both directions. The main measure is demonstrated MAJORs that
   only the second reviewer raised. A later escape (rule 10) counts
   against both reviews of a pair that missed it. The orchestrator's
   TAKEN / ARGUED DOWN calls are recorded but, being unblinded, are a
   secondary measure, and a readout says which it leans on. Sequential
   units are read apart, never merged into the pairs' counts: their
   second review runs on another head, after a fix pass.

   Because a reviewer's own severity label is part of what is measured,
   both attribution-stripped reports (`A.md`, `B.md`) and the blind
   coding are committed to the unit's `analysis/reviewer-compare/`
   branch, beside its bytes, when the coding is done.
8. **Fair rows.** A change to one reviewer's method — a narrowed
   scope, a lifted battery, a permitted substitution, a re-dispatch on
   the other model, an interrupted or truncated phase — is written into
   the row naming the agent and the unit's arm. A row whose reviewer
   ran under a method that its partner, or the other arm's reviewer,
   would not have had is recorded in full and excluded from the counts;
   the test is "would the other have been permitted the same".
   Unrecoverable figures are missing data, never zeros. A review on
   Opus because Fable is unavailable is not this rule's case: rule 12
   governs it.
9. **Record at merge.** The row rides the unit's own PR as its LAST
   commit, after every review is delivered, since it names the arm and
   reviewers read `git log`; a missing field blocks the row. A
   concurrent pair's row also carries the correspondence (the bilateral
   headline, the unilateral findings each way with severity, the tally
   candidates), the blind coder's byte and result, and where the two
   reports are kept (rule 7).
10. **Later escapes.** When a defect is later traced to a unit in this
    log (an issue, a red row, a fix PR), append a line to its row
    naming it, the arm, and whether any review raised it. When it is
    traced to a SINGLE-reviewed unit with no row, reviewed since
    single reviews moved to Opus, add a dated line to
    `docs/REVIEWER-COMPARE-LOG.md` under "Later escapes, single
    reviews": the defect, the unit's PR, and whether its review raised
    it. That is the check on running single reviews on the
    implementer's own model.
11. **Readouts are off-file**, on the standing A/B rule: a directional
    result creates expectancy effects on triage, adjudication and
    dispatch. They live on a branch under `analysis/reviewer-compare/`;
    an orchestrator with a dispatch in flight should not read them,
    nor an earlier experiment's. A full readout runs when Ev asks for
    one.
    **The experiment has a stopping point: 25 fair concurrent pairs in
    each arm.** The orchestrator recording the row that reaches it
    tells Ev so, with no result, and Ev rules on the readout. If the
    arms are still even there, the choice between them is made on cost.
12. **When Fable is unavailable.** While the account's Fable usage
    limit is exhausted, single reviews go on as usual. For a dual-tier
    unit the orchestrator asks Ev, with the reset time, whether to
    proceed with a second Opus or pause, and dispatches nothing in a
    Fable reviewer's place until Ev answers. No draws are taken during
    the outage, in either arm, and **no row is recorded for any unit
    with a review dispatched, or cut off, during it**: such rows would
    all be OO, with no OF row to match them. A draw already taken stays
    on the `analysis/reviewer-compare/` branch, with a note there
    naming each unit that records no row and why. Draws resume with the
    first dispatch after the reset.
