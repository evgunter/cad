# Design-fork draw: rim-near-a-node (EMBEDCORNER)

- **Row:** `a-rim-fifteen-zeros-off-a-node-ties-two-rims-at-higher-order-and-the-union-ends-result-invalid`.
- **Drawn:** 2026-12-04 22:56Z, from `/dev/urandom`.
- **Protocol:** commit `ddd201f411`.
- **Bytes:** 177, 216.
  - First byte, 177 (≥ 86): two designers.
  - Second byte, 216 (even): Opus is A.
- **Deviation, by Ev's instruction:** Ev's instruction at the start of this session was "fable usage is out, so run everything on opus, including using dual opus reviewers or designers if indicated". So both designers are Opus:
  - A is Opus 5.5;
  - B is Opus 5.5 (it would have been Fable under the protocol).
- **For the model comparison:** this row compares Opus with Opus, so it carries no cross-model signal.
- **Brief:** `briefs/design-rim-near-a-node.md` at `0e08c03fd3` on `embedcorner/briefs`.

## First reports (recorded before any reconciliation)

Both designers had the same problem statement, the brief above, dispatched at 22:57Z. Both reported by 23:10Z.

- **A** (session_013QoYWUknXPgY2WoDnVRHuB; report `8482673601` on `embedcorner/design-rim-near-a-node-a`).
  - **Answer:** refuse typed at the finished-body gate, per result.
    - `ResultInvalid` takes its standing from its findings.
    - Tier 3's `HigherOrder` cause is renamed for what it reads ("the shorter edge lies within the zero of the other along its whole length") and refuses `Unbuilt`.
    - The row is re-pinned to answer alike per operation: ∪ (both orders) and B ∖ A refuse; ∩ and A ∖ B build.
    - Does not refuse at construction, since that refuses valid ∩ and A ∖ B results on a decision that is moot for them.
  - **Argument:** the construction never decided the sliver's width, so nothing it certified is contradicted. `ResultInvalid`'s `Aborts` is an unsplit label, which its own doc anticipates splitting by cause.
  - **Confidence:** likely.
  - **Rejected the framing:** yes. The ties are a rim arc and a line (κ_rel = 1), not two circles. The 15-zero and 30000-zero refusals are one sagitta read on either side of ε.
  - **Proposed changing ratified text:** no.
- **B** (session_013QoYWXw3zsnabAJXX11HZ5; report `b02ed9c129` on `embedcorner/design-rim-near-a-node-b`).
  - **Answer (R):** the boolean's reading of a curve's crossings of a surface also reads each run between two crossings, its height off the surface, at the band. It refuses there, before building:
    - in band: refuse with the pose as lever;
    - Zero: `Unbuilt`.
    - All six cells answer alike, and `ResultInvalid` stays a fault the gate caught.
    - Separately, `HigherOrder` gets a cause of its own.
  - **Argument:** `[coincidence.booleans]` says a union's result holds no in-band pair. The construction kept the run off the wall without reading how far, which is a construction gap with the gate as backstop. The gate's answer differs by operation and names keys of a body no caller holds. At 1·√escalate an in-band lune passes the gate.
  - **Confidence:** likely.
  - **Rejected the framing:** yes, the same premise corrections as A.
  - **Proposed changing ratified text:** yes. `[tolerance]`'s "at the reading or at the result's finished-body gate" (agent-written, 674f746ed): a door's structural act refuses at the reading that makes it, and the gate's findings on a door's result stay aborts.
- **Agreement:**
  - On the premise: a circle and a line, one width read on either side of ε, `HigherOrder` mislabelled, and 8191 and 8208 not bearing on it.
  - On an off-question defect: the per-vertex tie over-reads a lune's width by 4, so at `d` = 1e-4 a union with an in-band lune builds.
- **Disagreement:** where the refusal sits. A puts it at the gate, per result, typed. B puts it at the construction's crossing reading, per pose, and keeps the gate's refusal a fault.

## Round 1 (dispatched 23:22Z, both in by 23:24Z)

Each designer was shown the other's first report. Each was asked whether a refusal is owed per pose or per result, whether the other's objections are met, and whether there is a final state both accept.

- **B** (`d39474ee2d`) moved to A's gate answer (G), with the fix for the tie's 4× over-read made part of it. That widens the refusal range to `√(2Kε)`.
  - Per result, not per pose. `[coincidence.booleans]` states the result's obligation, and for ∩ and A ∖ B the run's height decides no act.
  - Both of A's objections to R stand. R would be a second reading of the lune's width: `[one-way.readings]` allows one, and tier 3 must read the width at rest anyway, since an imported body can hold the lune.
  - Keys of a discarded body: minor, because the recourse is on the operands.
- **A** (`f0ebb2cadd`) moved to B's R: the run is read at the construction's crossing reading, a gate finding on a door's result is a fault, and B's `[tolerance]` change is adopted. A withdraws its own change 1 for door results.
  - It still holds per result. R can refuse per result at the reading, since the door knows which cells its operation keeps.
  - It concedes B's four objections to G: in-band pair, discarded keys, the 1·√escalate body passing, and an uncertified structural act.
  - Correction to its round 0: `DeclarationRead::Moot` means that no declaration settles the question. It is not "moot for an operation".
- **What moved:** both positions, in opposite directions. They crossed and did not meet, so a round 2 is owed.
  - Now agreed: refuse per result, the `HigherOrder` split, and the 4× fix.
  - Open: whether the width is read at construction (R) or only at rest (G, with tier 3 fixed). Underneath that: B's `[one-way.readings]` "one reading of one fact" against A's "the door makes the structural act without reading it".
- **Identity:** every designer commit carries a `Co-Authored-By` trailer naming the model (A: `276489ab27`; B: all three). They are not scrubbed, because history is never rewritten. Under this sitting's all-Opus deviation both designers are the same model, so the trailers break no blinding that matters. The branches are never merged.

## Round 2 (dispatched 23:25Z, both in by 23:26Z)

Each designer was shown the other's round 1. Each was asked whether `[one-way.readings]` answers the unread-act argument, which objections to G survive the 4× fix, and whether one function both callers call takes what both want.

- **A** (`3b3e60727`): R, per result, built on one shared reading: the height of a curve span off a carrier at the band.
  - The crossing reading calls it for a run between two crossings. Tier 3 calls it for a lune or lens face, and that call is the 4× fix.
  - `[one-way.readings]` forbids two predicates for one fact, not two consumers.
  - With the 4× fix in, two of the objections to G still stand: the crossing reading stays uncertified (its in-band "two transverse crossings" is an unread act), and the refusal's keys belong to a discarded body.
  - Fallback: if Ev rules that the run's height is a fact of the result, G plus the 4× fix.
- **B** (`24e0e739f`): back at R, per result, as R′. One function reads the width of two curve runs that share both ends, and both the door and tier 3 call it.
  - `[one-way.readings]` does not license an unread act.
  - A's per-result refusal at the reading removes B's moot objection.
  - B re-adopts the `[tolerance]` narrowing for doors.
  - Caveat (unsure): the function must be stated over carriers and spans, since at the act the section may not yet be an edge.
- **What moved:** both converged on R, per result, with one shared span-height reading called by the crossing reading and by tier 3 (which is the 4× fix). Both narrow `[tolerance]`'s gate clause for door results.
- **Provenance both designers got wrong:** the gate clause ("at the reading or at the result's finished-body gate") is not agent-written. It came in with b732274743, `[ev]` PR 5113 (decision 3), which Ev asked for: "it seems like we need a general principle". In that PR's thread the gate's in-band refusal is `Escalated`, typed, and a definite finding there is the defect. So narrowing it changes a principle Ev ratified. Both designers are sent this before their final reports.

## Final round (dispatched 23:27Z, both in by 23:30Z)

Each designer was given the provenance of `[tolerance]`'s gate clause: b732274743, `[ev]` PR 5113 decision 3, the principle Ev asked for. Each was asked whether it changes their recommendation, and for a standalone final `For Ev`.

- **A** (`d0c1764e4`): keep 5113 as written and make the code obey it. A gate finding that is in band, or Zero with no act built, is a typed refusal. A definite finding stays `ResultInvalid`. Also: one span-height reading for a lune or lens face (the 4× fix), the `HigherOrder` split, and the row re-pinned per result. R is the alternative; A leans against it. A withdraws the `[tolerance]` narrowing. Likely.
- **B** (`82a5cca236`): the same. A gate refusal, per result, typed by `ResultInvalid` standing by finding, the `HigherOrder` rename, the 4× fix and the per-operation re-pin. R is the alternative; B leans against it. B withdraws the narrowing. Likely. B also notes that the 15:36Z comment on 5113 was agent-written under Ev's account; the ratification is the PR body and its merge.
- **Outcome: agreed.** Neither designer proposes changing ratified text, and the answer follows a principle Ev ratified. So this fork does not go to Ev (protocol rule 1: only forks put to Ev are rows) and is built as a faithful elaboration. Ev is told, with the alternative R.
