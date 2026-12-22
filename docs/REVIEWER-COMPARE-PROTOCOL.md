# Reviewer comparison — protocol

Opened by Ev, in-chat, 2026-12-22. This file holds ONLY the protocol
in force now; it is edited in place when the protocol changes and
carries no history — git does. The dated entries, model releases among
them, live in `docs/REVIEWER-COMPARE-LOG.md`, the rows one file each in
`docs/reviewer-compare-log/rows/`.

**The question: how do the current Opus and the current Fable compare
as REVIEWERS, on QUALITY, TIME and TOKEN COST?** This is process data,
not a design reference: nothing here binds kernel design.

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
  comparison) enters any of them, even where a version matches: the
  population and the other arm differ.

**Changing the protocol** is Ev's call, and is a commit that edits
this file. Every row names the protocol it was recorded under by
COMMIT HASH: the last commit on main that touched this file when the
row is recorded (`git log -1 --format=%h origin/main --
docs/REVIEWER-COMPARE-PROTOCOL.md`, after a fetch).

## Rules

1. **Population.** Every implementation unit the review tiers
   (`memories/orchestration-model.md`) send to a SINGLE or DUAL review
   enters, the easy ones included. Units on the orchestrator's read do
   not, nor do designers, specs, rulings or the orchestrator's own
   work. Which tier a unit gets is decided before the draw, and never
   changed because of an arm.
2. **Spec first, then the draw.** The difficulty letter (H / M / L /
   S, as the dual-review protocol logs it) and the review tier are
   logged where the unit lives BEFORE the draw. The draw is one
   `/dev/urandom` byte at the first review's dispatch: even → **Opus**,
   odd → **Fable**, 1:1. The implementer is not drawn: it runs on the
   model `memories/orchestration-model.md` assigns. The byte says:
   - for a **SINGLE-review unit**, the **reviewer's model**;
   - for a **DUAL-tier unit lettered M or S**, the **first reviewer's
     model**: the unit runs SEQUENTIALLY. One review on a frozen head;
     if it raises any MAJOR, a second review runs after the fix pass,
     on the fix pass's head, by the OTHER model, briefed with the same
     claims to falsify plus the adjudicated findings whose fixes it
     confirms, and reviewing the whole unit, not only the delta. A
     first review that raises no MAJOR is the unit's only review. The
     row records each review's model, verdict and findings, whether
     the second ran, and what it raised that the first did not. Such a
     unit counts through its first review, like a single review;
   - for a **DUAL-tier unit lettered H or L**, the **slot order**: its
     two reviewers are one Opus and one Fable, dispatched CONCURRENTLY
     on the SAME FROZEN HEAD (named in both briefs and the row), and
     the byte says which model is R1. R1/R2 are dispatch-order labels
     and nothing else. The pair runs on the instrument of
     `docs/DUAL-REVIEW-PROTOCOL.md` (paused 2026-11-10), carried over
     unchanged: identical briefs, lane isolation on the read side (its
     rule 3), the fair-pair rule (its rule 4), the verdict ladder, the
     BILATERAL / UNILATERAL coding and tally criteria (its rule 6), and
     blinded coding (its rule 7, A/B re-randomised by a recorded byte).
     The fix pass runs off the adjudicated union of both reviews'
     findings.

   Each byte, its arm and the date are committed at once to a branch
   under `analysis/reviewer-compare/`, never to the unit's branch.
   Changing the ratio is a protocol change.
3. **What an arm covers.** The arm is one reviewer; a re-review by it
   after the fix pass, where the tier calls for one, is the same arm.
   If the reviewer's agent is lost, the re-dispatch is on the SAME arm
   and the row records the loss; a re-dispatch on the other model, or
   a harness fallback to another model, makes that review unfair (rule 8).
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
   - **No report names its model**, and reviewer lane
     commits carry no Co-Authored-By trailer either, so the fix pass
     and the blind coder read findings, not a model. The orchestrator
     dispatches the reviews and so knows the arms: its adjudication is UNBLINDED, and
     the row says so. The question therefore leans on what does not
     pass through that judgement (rule 7).
   - **Every brief is identical across arms and across a pair's two
     slots**: the same claims to
     falsify, the same pointer to
     `docs/prompts/reviewer-style-lane.md`, the same rubric.
6. **What a row records.** One file,
   `docs/reviewer-compare-log/rows/PR-<n>.md`, named by the unit's PR,
   with:
   - **protocol** hash; **unit** (program, item, PR); **letter**,
     **tier** and its one-line reason, and whether the review is a
     STYLE or a FULL one; the draw's **byte** and **arm**; every
     agent's model and version (rule 4).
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
7. **Measuring a reviewer.** A review's quality is what it caught and
   what it cost. What it caught is read from the findings that are
   DEMONSTRATED, and from later escapes (rule 10): a defect traced to
   the unit that its review did not raise is that review's miss. The
   orchestrator's TAKEN / ARGUED DOWN calls are recorded but, being
   unblinded, are a secondary measure, and a readout says which it
   leans on.

   A concurrent pair is a paired observation, the same code read by
   both models, and the strongest evidence here: a readout reads from
   it what each reviewer raised that the other did not, by severity,
   DEMONSTRATED or not. It is shown apart from the single and first
   reviews, never merged into one count with them. Because a
   reviewer's own severity label is part of what is measured, both
   attribution-stripped reports (`A.md`, `B.md`) and the blind coding
   are committed to the unit's `analysis/reviewer-compare/` branch,
   beside its bytes, when the coding is done.
8. **Fair rows.** A change to one arm's method — a narrowed scope, a
   lifted battery, a permitted substitution, a re-dispatch on the
   other model, an interrupted or truncated phase — is written into
   the row naming the agent and its arm. A review that ran
   under a method the other arm would not have had is recorded in full
   and excluded from the counts, and takes its pair out of the paired
   counts; the test is "would the other arm have
   been permitted the same". Unrecoverable figures are missing data,
   never zeros. A review on Opus because Fable is unavailable is not
   this rule's case: rule 12 governs it.
9. **Record at merge.** The row rides the unit's own PR as its LAST
   commit, after every review is delivered, since it names the arm and
   reviewers read `git log`; a missing field blocks the row. A
   concurrent pair's row also carries the correspondence (the bilateral
   headline, the unilateral findings each way with severity, the tally
   candidates), the blind coder's byte and result, and where the two
   reports are kept (rule 7).
10. **Later escapes.** When a defect is later traced to a unit in this
    log (an issue, a red row, a fix PR), append a line to its row
    naming it, the arms, and whether any review raised it.
11. **Readouts are off-file**, on the standing A/B rule: a directional
    result creates expectancy effects on triage, adjudication and
    dispatch. They live on a branch under `analysis/reviewer-compare/`;
    an orchestrator with a dispatch in flight should not read them,
    nor the model comparison's. A full readout runs when Ev asks for
    one; when ten fair rows per arm have landed since the last
    readout, the orchestrator recording the tenth tells Ev so, with no
    result.
12. **When Fable is unavailable.** While the account's Fable usage
    limit is exhausted, `memories/orchestration-model.md` says which
    single reviews run on Opus and which wait for Ev. For a dual-tier
    unit the orchestrator asks Ev, with the reset time, whether to
    proceed on Opus or pause, and dispatches nothing in a Fable
    reviewer's place until Ev answers. No draws are
    taken during the outage, and **no row is recorded for any unit
    whose review was dispatched, or cut off, during it**: such a row
    would be an Opus row with no Fable row to match it. A draw already
    taken stays on the `analysis/reviewer-compare/` branch, with a
    note there naming each unit that records no row and why. Draws
    resume with the first dispatch after the reset.
