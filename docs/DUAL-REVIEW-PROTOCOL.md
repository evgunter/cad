# Dual Opus review — protocol

**PAUSED (Ev, in-chat, 2026-11-10), on readout 6 (PR 6797), in
favour of the Opus/Fable model comparison.** No unit dispatches a
review under this protocol, and no new row is recorded, except that a
unit whose reviews were already dispatched finishes here and records
its row. From then on dual-tier units run under
`docs/MODEL-COMPARE-PROTOCOL.md` rule 2: an H or L unit gets a
cross-model pair, which carries this protocol's instrument (the pair,
lane isolation, the fair-pair rule, the adjudication instrument and
blinded coding) over to it, and an M or S unit runs this protocol's
sequential arm with a randomly drawn model reviewing first and the
other model second. Since 2026-12-04, when that comparison concluded
(`docs/doc-ledger/model-compare-experiment-concludes.md`), dual-tier
units ran under a second-reviewer experiment
(`docs/doc-ledger/second-reviewer-experiment-concludes.md`), and from
2026-12-22 under a reviewer comparison
(`docs/doc-ledger/reviewer-compare-experiment-concludes.md`). Since
2026-12-24 they run under `docs/OPUS-FIRST-PROTOCOL.md`, whose
concurrent pairs carry the same instrument. The holdout arm stops with the pause. Resuming is Ev's call; the rules
below stand as they were, so it needs no migration.

Opened by Ev, in-chat, 2026-09-23. This file holds ONLY the protocol
in force now; it is edited in place when the protocol changes and
carries no history — git does. The rows live one file each in
`docs/dual-review-log/rows/`, rendered as `docs/DUAL-REVIEW-LOG.md`.

**The question: what does a SECOND independent review buy?** The
instrument is the one the A/B protocol's v6 dual review stream ran on
(concluded; `docs/doc-ledger/model-ab-experiment-concludes.md`) — the correspondence coding, the
pre-registered adjudication instrument, blinded adjudication, lane
isolation and the fair-pair rule — carried over unchanged except where
a clause existed only to compare models. This is process data, not a
design reference: nothing here binds kernel design.

**Changing the protocol** is Ev's call, and is a commit that edits
this file. Every row names the protocol it was recorded under by
COMMIT HASH: the last commit on main that touched this file when the
row is recorded (`git log -1 --format=%h origin/main --
docs/DUAL-REVIEW-PROTOCOL.md`, after a fetch), so `git show
<hash>:docs/DUAL-REVIEW-PROTOCOL.md` reads the protocol that row ran
under.

## Rules

1. **Population and arms.** Every unit the review tiers
   (`memories/orchestration-model.md`) send to the DUAL tier enters
   `docs/DUAL-REVIEW-LOG.md`. Which unit gets which tier is decided
   there, not here; units that get a single review or the
   orchestrator's read do not enter. A dual-tier unit's ARM follows
   from the difficulty letter logged at spec time (the row's class
   cell), and the row names the arm:
   - **H or L: CONCURRENT.** A pair per rule 2.
   - **M (or S): drawn at dispatch** by a `/dev/urandom` byte,
     recorded in the row. Byte mod 3 = 0: **HOLDOUT**, a concurrent
     pair per rule 2, read separately as the measure of what the
     sequential arm misses. Otherwise: **SEQUENTIAL** — one review
     on a frozen head; if it raises any MAJOR, a second Opus review
     runs after the fix pass on the fix pass's head, briefed with the
     same claims to falsify plus the adjudicated findings whose fixes
     it confirms, and it reviews the whole unit, not only the delta.
     A first review that raises no MAJOR is the unit's only review.
   A sequential unit is not a pair: it enters neither the tally nor
   the pair count, and its row records each review's verdict and
   findings, whether the second review ran, and what it raised that
   the first did not.
2. **The pair.** Two Opus reviewers, dispatched CONCURRENTLY on the
   SAME FROZEN HEAD (the commit is named in both briefs and in the
   row). Identical brief and claims to falsify, each also pointed at
   `docs/prompts/reviewer-style-lane.md` by path. R1/R2 are
   dispatch-order labels and nothing else. Neither sees the other's
   report. The fix pass runs off the orchestrator-adjudicated UNION
   of both reviews' findings. Late-trigger fallback: if the second
   review cannot dispatch concurrently, it runs on the same frozen
   head R1 reviewed, retrieved from git history, and its findings
   are adjudicated retroactively.
3. **Lane isolation, READ side (v6 item 5).** Pushing is NEVER
   delayed — preemptible containers lose unpushed work. Instead, until
   its own report is delivered, a reviewer must not fetch, check out,
   or read the other review lane's branches, scratchpads, CI artifacts
   or PR comments. Any accidental glimpse is DISCLOSED in the report
   and the adjudicator flags the pair (item 6(e) applies if the glimpse
   included findings). Re-read the PR thread immediately before
   briefing: a comment summarising one review, posted where the other
   reviewer reads, is a glimpse.
4. **Fair pair (the 2026-08-27 method-relaxation rule).** Any
   orchestrator relaxation of a reviewer's method — scope narrowing, a
   lifted battery requirement, a permitted substitution — is written
   into the row, naming WHICH reviewer received it. **A pair whose two
   reviewers ran under different methods is excluded from the tally
   and from the pair count**, though recorded in full. A CORRECTION
   back to the brief (a nudge out of a background waiter, a battery
   moved to the right lane) is not a relaxation; the test is **"do the
   two reviewers now differ in what they were permitted to do".**
   Under build-mutex contention, reduce the number of simultaneous
   duals rather than narrowing one reviewer's method.
5. **Verdict ladder (v4 item 2), verbatim.** APPROVE ·
   APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT. Weight findings,
   not labels: identical substance often draws different verdicts.
6. **Pre-registered adjudication instrument (v6 item 3, fixed before
   any data here exists).** Every finding of both reviews is coded as
   BILATERAL (both reviewers raised it, at any severity — record
   severity divergence), or UNILATERAL (one raised it, the other never
   mentioned it at any severity). A finding enters the **tally** iff
   ALL of:
   (a) UNILATERAL, and raised as MAJOR;
   (b) DEFECT CLASS code / test-gap / contract-API — doc- or
       claim-only findings are recorded but excluded;
   (c) DEDUP — findings tracing to one underlying defect count ONCE,
       however many ways it is described;
   (d) DEMONSTRATED BY EXECUTION — a red probe, a surviving mutant gone
       red, a compile-fail pin, a red CI row, or a measured wrong
       value; accepted-by-inspection findings are recorded but do not
       count;
   (e) FAIR PAIR — pairs where either review was interrupted or
       truncated (outage, kill, lost session), or which fail item 4,
       are excluded though still recorded; unrecoverable counts are
       missing data, never zeros.
   **A tallied finding is the measurement**: a real, demonstrated,
   blocking defect that one competent review would have let through.
   Unilateral MINORs are recorded both directions — they are the
   plentiful signal on review variance.
7. **Blinded adjudication (v6 item 4).** The correspondence coding
   and the item-6 adjudication run ATTRIBUTION-STRIPPED: the coder
   sees reviewer A/B with the A/B-to-R1/R2 mapping re-randomized per
   pair by a recorded `/dev/urandom` byte. At merge the orchestrator
   records a CORRESPONDENCE PRE-NOTE (bilateral headline, unilateral
   findings each direction, tally candidates); the tally itself is
   what the blinded coding confirms.
8. **Record at merge.** The row is its own file,
   `docs/dual-review-log/rows/PR-<n>.md`, named by the unit's PR
   number, and rides the unit's own PR as its LAST commit, after every
   review is delivered; a missing field is a merge blocker for the row.
   Its front matter carries the fields the foot is computed from
   (`scripts/dual-review-log.py` names them) and no row number. **Row
   numbers are assigned on main in main's merge order** (DR-1, DR-2,
   …): after the merge a workflow numbers the row and re-renders
   `docs/DUAL-REVIEW-LOG.md`, which is generated and never
   hand-edited. No PR assigns a number, and a row already numbered is
   never renumbered.
   **Every agent the row names carries its model's exact version,
   always** — the implementer, the fix pass, each reviewer, the
   blind coder and the orchestrator: "Opus 5.5", "Fable 5.2", never
   the family name alone. Take it from what the harness reports for
   that agent (a session's `get_session` gives
   `external_metadata.last_served_model`; a subagent's from its
   result or its definition), and where it cannot be known write
   "unknown" with the dispatch date rather than inferring it. A model
   release splits every analysis into eras, and only the version in
   the row says which era a row is in.
9. **Readout point.** Two kinds of readout (Ev, 2026-10-11, PR 4645):
   - a **short readout** at EVERY M-tier miss: an FYI to Ev naming
     the miss, with no options;
   - a **full readout** only when Ev requests one.

   An M-tier miss is either
   - a tallied finding in a holdout pair whose other review raised no
     MAJOR at all (taken first, the sequential arm would have shipped
     it), or
   - a later escape (rule 11) traced to a sequential unit that meets
     rule 6(b) and (d) and that no review of the unit raised as MAJOR.

   A readout is not a stop — the arms continue until Ev rules
   otherwise. The orchestrator recording a row that is an M-tier miss
   sends the short readout per `CLAUDE.md` "Asking Ev". The running
   tally, the count of fair pairs that found any MAJOR, the M-tier
   units and the M-tier misses since the last full readout are
   computed from the rows' front matter and rendered at the foot of
   the log's rows table; a full readout, once Ev has ruled on it, is
   recorded in `docs/dual-review-log/readouts.md` by its trigger,
   which closes the counting window.
10. **Readouts are off-file**, on the standing A/B rule: a directional
    result ("the second review rarely finds anything") creates
    expectancy effects on how pairs are adjudicated and triaged. They
    live on a branch under `analysis/dual-review/`; an orchestrator
    with a dual in flight should not read them.
11. **Later escapes.** When a defect is later traced to a unit in this
    log (an issue, a red row, a fix PR), append a line under the unit's
    row naming it, the unit's difficulty letter and arm, and whether
    any review raised it. Escapes that both reviewers of a pair missed
    bound what a second review can buy from above; escapes from a
    sequential unit its single review let through are what the
    sequential arm costs, counted per difficulty letter.
12. **When Fable is unavailable** (Ev, in chat, 2026-12-09). This
    protocol's own reviewers are both Opus, so a Fable outage does not
    touch a pair run under it. Where its instrument runs another
    experiment's pairs (`docs/OPUS-FIRST-PROTOCOL.md`), that
    experiment's outage rule governs them: no draw is taken and no row
    is recorded for a unit with a review dispatched while Fable's usage
    limit is exhausted.

## Seams

- **Not comparable with the A/B log's duals.** Those were cross-model
  (or fable/fable) pairs over a different population; this stream is
  Opus/Opus over the hard units only. The v4 same-model stream
  (fable/fable, closed at sample #16) is the nearest precedent and is
  still a different model.
- **Arms.** Rows recorded before rule 1's arms existed are all
  concurrent pairs, whatever their difficulty letter. The tally and
  the pair count read concurrent pairs only, and a readout reports
  holdout pairs apart from H and L pairs.
- **Opus 5.5 era.** Every pair here post-dates the 2026-09-22 Opus 5.5
  release; any future model change is an instrument seam recorded as a
  dated note here, and a readout spanning it reports the eras
  separately.
- **Fable 5.2 era (2026-11-09).** The reviewers are unaffected (Opus
  5.5 throughout), but from 2026-11-10 a reviewed unit's implementer
  is drawn Opus 5.5 or Fable 5.2 by `docs/MODEL-COMPARE-PROTOCOL.md`,
  where every earlier unit was Opus-implemented. A readout reports
  units by implementer model and version, and keeps Fable-implemented
  units apart from the Opus-implemented record before them. That
  protocol draws the REVIEWER's model only for single-review units;
  a dual's two reviewers stay Opus under this protocol.
