# Design-fork draw: closed-curve-crease (EMBEDCORNER, PR 8191)

- **Drawn:** 2026-12-04 11:05Z, from `/dev/urandom`.
- **Protocol:** commit `0697f55f2f`.
- **Bytes:** 173, 124.
  - First byte, 173 (≥ 86): two designers.
  - Second byte, 124 (even): Opus is A.
- **Deviation, by Ev's instruction:** Ev's instruction at the start of this session was "fable usage is out, so run everything on opus, including using dual opus reviewers or designers if indicated". So both designers are Opus:
  - A is Opus;
  - B is Opus (it would have been Fable under the protocol).
- **For the model comparison:** this row compares Opus with Opus, so it carries no cross-model signal.

## First reports (recorded before any reconciliation)

Both designers had the same problem statement, `briefs/design-closed-curve-crease.md` at `4bfa5971b0`, dispatched at 11:05Z. Both reported by 11:14Z.

- **A** (session_013QoYWVPCXj7aSEDFn6whWN; report `7634aa340c` on `embedcorner/design-closed-curve-crease-a`).
  - **Answer:** one general tie reading. `tied_parted` gains a same-side disjunct: the face whose tied side stands past along the parting also leans further along it. Plus the join presentation: a closed edge through the shared vertex becomes a corner, its end picked by the lift.
  - **Argument:** the exact second-order condition is that the parting lies outside the cone between h_A and −h_B. The opposite-sides premise is one sufficient case of it.
  - **Confidence:** likely.
  - **Rejected the framing:** in part. The question is posed one level too low, and the brief's "no plane" premise is false.
  - **Proposed changing ratified text:** no.
  - **Tokens:** output 44,620; cache read 2.34M; cache write 86.4k (whole session = first report).
- **B** (session_013QoYWVRzhbmVxgkEjcbcrm; report `c02669c747` on `embedcorner/design-closed-curve-crease-b`).
  - **Answer:** read the pair with the carrier arm at second order. One face's carrier (here the wall's cylinder) separates; the other face's point corner departs at first order on its free side and curves off past the band along its tied side, levered at the tie's arm. No presentation change is needed. Lean to retiring `tied_parted` once the census shows nothing reads only through it.
  - **Argument:** it is the same cone criterion. Whenever the parting is outside the cone, some separator is one face's own tangent plane, so that face's exact carrier separates.
  - **Confidence:** likely.
  - **Rejected the framing:** yes. Planes through P do part the faces; only the arm's choice of plane fails.
  - **Proposed changing ratified text:** no.
  - **Tokens:** output 42,305; cache read 2.63M; cache write 104.4k.
- **Agreement:**
  - On the criterion and on the premise error.
  - Not on the mechanism: A generalizes the tie reading and adds the join presentation; B extends the carrier arm and needs no presentation.

## Round 1 (11:21Z–11:32Z)

Each designer was shown the other's first report.
- **A** (`730e668e`) changed to B's carrier arm as the main mechanism. It checked B's lemma and found it sure. It keeps the join presentation as its own row, and leaves `tied_parted`'s fate to a census (kept with the same-side disjunct for non-analytic pairs, or retired).
- **B** (`f2a28a87`) changed to A's tie reading plus the join presentation, for its non-analytic coverage and because the presentation fix is needed anyway. It holds that A's objection to the carrier route was wrong; A conceded that in the same round.

**What moved:** both positions, in opposite directions. They crossed and did not meet, so a round 2 is owed.

## Round 2 (dispatched 11:36Z)

- Each designer was shown the other's Round 1.
- Each was asked: what criterion the choice of primary mechanism turns on; whether a final state exists that both accept; and how the outcomes of a lane measurement would move it.
- In parallel, the 8191 lane measures on the measure branch, behind TMP gates:
  - P1: the cap's corners under the cylinder carrier;
  - P2: census counts of ties by analytic face, by `tied_parted` verdict and by side;
  - P3: the join plus the same-side disjunct on the witnesses.

**Round 2 results (11:33Z):**
- **B** (`50e82b41`). The choice turns on one vertex reading versus two. Both mechanisms are exact, so a wrong certificate costs the same either way.
  - **Accepts:** one reading, chosen by P2.
    - If some tie with no analytic face is read only by `tied_parted`: the tie reading, with the same-side disjunct and the join presentation. The carrier outcome is not built.
    - If none: the carrier outcome, and `tied_parted` is retired.
  - **Refuses:** both readings kept for good.
- **A** (`0a9bcfb4`). The choice turns on the general form, counting presentation gaps as defects. The tie reading's set contains the carrier's, at the price of a guard surface.
  - **Accepts:** B's round-1 position, the tie reading alone.
  - **Conditional:** if P2 finds every relevant tie has an analytic face, the guard surface decides: the carrier is primary and `tied_parted` is retired.
  - **Also accepted:** B's correction that the carrier route is exact wherever a face is analytic.

**What moved:** both converged on "one reading, chosen by P2", with the same rule on each branch. The recommendation is agreed, conditional on the lane's P2.

## Measurement and finals (13:32Z–13:34Z)

**The lane's P1–P3** (measure branch `5c49f8e1`):
- **P1:** the carrier readings decide every witness corner.
- **P2:** all 42 ties `tied_parted` certifies have two analytic faces. No tie with no analytic face is read only by `tied_parted`. 4 same-side ties sit in `wedge_end_doors`.
- **P3:** the tie variant turns both witness rows Embedded.

**Finals:**
- **A** (`9ccada3b`) and **B** (`13212650`) both confirm that P2 selects the carrier outcome, with `tied_parted` retired.
- **Held open by both:**
  - the carrier outcome certifies all 42 pairs;
  - the 4 same-side ties keep their verdicts;
  - the near misses.
- **A's caveat:** the carrier arm's end-to-end verdict on the witness rows is not measured.

**To Ev:** PR 8191, retitled `[ev]` at 13:40Z. Its body carries both `For Ev (final)` sections verbatim, labelled A and B. Row 8191 is in `docs/DESIGN-FORK-LOG.md` on the branch (`807a87e9b8`), labels only.

## Ev's decision (2026-12-04 15:36Z, comment on PR 8191)

"sounds good! nice to be able to unify and remove tied_parted as another implementation of a similar thing"

- **Adopted:** the agreed recommendation. Match: both, after reconciliation; neither first report as delivered.
- **The row's second half,** including the label→model mapping (both Opus), is committed on PR 8191 at `2cb4564038`.

## After Ev's decision: round 3 (dispatched 2026-12-04 about 18:20Z)

- **New fact** (lane, PR 8191 @ 1d32611911): the carrier outcome certifies none of `tied_parted`'s pairs. 1750 refusals across 5 census tests. At a plane tangent to a hole the carriers meet along a ruling through the vertex, so the agreed lemma ("some face's carrier separates") fails there.
- Both designers were unarchived and shown the finding (not each other's answers). They were asked to verify it, apply their own census rule, say which answer gives one vertex reading, and say what (ii) owes.
- **Round 3 answers (about 18:20Z; A at 6b6861fdc, B at 24929324f on their report branches).** Both confirm the finding. The lemma fails at h_A = −h_B, where neither tangent plane separates at first order. At second order a carrier separates only if the other face curves off along the ruling, and a cylinder's ruling against a plane has κ 0. The folded case fails the same way. The "42 analytic ties" census tested a proxy property, not the lemma's conclusion.
  - Both apply their own rule ("any tie needing `tied_parted` means the general tie reading") and now recommend **(ii)** with (i) dropped. A: likely. B: the same.
  - They agree on what (ii) owes: a bend-sign guard; a strict lean guard; one first-order-gap helper, with the folded case refusing; near misses; the join's relaxations with moved pairs listed; the 4 same-side `wedge_end_doors` ties located; dual review; (i)'s code removed.
  - Match: both agree, positions moved together from (i) to (ii) on the measurement. Neither saw the other's round-3 answer.
- **Put to Ev** on PR 8191 at 18:22Z: retitled `[ev] …`, with the question at the top of the body and both round-3 sections verbatim, labelled A and B.

## Round 4 (dispatched 19:40Z, after the 8195 four-arm measurement)

- **New fact** (lane, measure branch b16ffe795f). On 8195's four tests, Embedded counts are 77 alone, 112 with (i), 89 with (ii), 112 with both. So (i) certifies 26 that (ii) does not, which falsifies round 3's "(i) certifies nothing (ii) does not". Both designers were shown the table, not each other's answer.
- **A** (a3d9806811, likely):
  - one reading, (ii), with `tied_side` extended to `Zero::Curve` past v and `Zero::Through` at v, the branch chosen by a decided sign;
  - the join folds in, and (i) is not kept;
  - retracts its round-3 claim;
  - counts 123 asks per arm, not 120.
- **B** (4f88d7b70, likely):
  - one reading, (ii), extended to an open arc on a conic carrier under 8195's gate, with the edge one of the tie's;
  - if asks remain, (i) stays only as a named interim second outcome with an issue to remove it.
- **Match:** both agree on one reading, (ii) extended, and on dropping (i). They differ only in how the extension is specified, and the two specifications compose: A adds `Through`. Both are sure that (ii)'s criterion contains (i)'s set, and unsure that the extension closes all 26 until arm (e) runs.
- **Put to Ev** on PR 8191 at 19:50Z, replacing the 18:22Z question. Both round-4 sections are quoted verbatim, labelled A and B. Arm (e) is dispatched to the lane with the union of the two specifications.
