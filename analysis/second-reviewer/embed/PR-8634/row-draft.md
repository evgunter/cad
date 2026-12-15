# PR 8634 — EMBED, `embed/contact-depth`

- **protocol:** `f8f4ecb124`
- **unit:** EMBED, `beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth`, PR 8634 (`embed/contact-depth`, stacked on `embed/no-run-gate`, PR 8537, at `72682e4ba2`).
- **letter / tier:** H / DUAL, a concurrent pair. Logged in `work/embed/log.md` (2026-12-14 04:05Z, merged by PR 9236) before the draw: a new certifying reading beside a tangent contact (the relative curvature's sign and a depth within ε); a wrong sign, a depth dropped or a rate read off the wrong set certifies a body that is not valid, and believing it takes more than reading it.
- **draw:** byte **220** → arm **FO** (2026-12-14T09:45Z, `analysis/second-reviewer/embed-contact-depth`).
- **frozen head of the pair:** `39f4dd1b99ea4a6c57d36434f481dc57ce59fdcf`. **Frozen head of the delta pair:** `1a793f283f88d80f2e527e0cf2729dca69428ff6`.
- **agents** (`get_session` `last_served_model` for each):
  - implementer and both fix passes: Opus 5.5 (`claude-opus-5-5`, one session, which also built part one, PR 8537);
  - R1: Fable 5.2 (`claude-fable-5-2`), first review and delta review in one session;
  - R2: Opus 5.5 (`claude-opus-5-5`), first review and delta review in one session;
  - blind coder: Fable 5.2 (Agent tool, model `fable`, as configured; the harness reports no served model for a subagent);
  - orchestrator: Opus 5.5 (`claude-opus-5-5`).

## Quality of the implementation

| | R1 | R2 |
|---|---|---|
| verdict | NOT-MERGEABLE-AS-IS | APPROVE-WITH-FIXES |
| MAJOR / MINOR / NOTE | 1 / 5 / 5 (+style) | 0 / 10 / 5 (+style) |
| executed | yes: a containment probe against closed forms (41 points, 24 pieces, 6 tilts, 2 poses), the PR's mutants and its own, the kiss's 568 end reads, a spline-chart probe | yes: hosted CI read on the frozen head, the PR's mutants and its own (mA–mD), an end-body probe (24 verdicts), sweep rows |
| delta verdict (on `1a793f283f`) | NOT-MERGEABLE-AS-IS, 1 / 3 / 4 | APPROVE-WITH-FIXES, 0 / 6 / 3 |
| idiom / structure (first / delta) | 3 / 3 | 3 / 4 |
| test quality (first / delta) | 4 / 4 | 3 / 4 |
| doc / comment honesty (first / delta) | 3 / 4 | 3 / 3 |

- **MAJORs, both R1's and both DEMONSTRATED:**
  - first round M1: on a spline chart `jet_on` read the whole rectangle's jet, so the contact's point read and the mean-value anchor were the cell's box. A valid tangent contact refused on wide cells (a red probe at fixture level).
  - delta round D1, introduced by the first fix pass: a spline corner on its chart's own boundary refused at once with an unbounded radius on a valid tangent contact. `corner_depth` presented its point as a degenerate `Presented`, and `hair` widened it both ways out of the knot domain (a red probe).
- **Rubric evidence.**
  - *Idiom:* the first round had three outcome enums for one ladder, a `Cell` out-parameter, the sign spelled five ways and dead production fields. The fix passes left one helper per spelling (`one_sign`, `beside`, `positive`) and removed the held-refusal plumbing.
  - *Tests:* every mutant the PR listed reproduced by name in both rounds. The gaps were the slope's enclosure, spline charts, a sign change along a contact, must-refuse rows pinning non-crossings, and the corner's point read with one survivor (`k3`/`kc`). Each is now a row with a mutant red on it.
  - *Honesty:* the central "at the point, never the box" claim was untrue for one chart kind, and stale first-order and arm prose remained. The delta round found a misquoted count, a finite-radius sentence printed for a tie's wrong-sign bend, and a tie bound framed as unphysical.
- **Spec deviations:** reported by the author: the depth is blind to the rate's sign (as the ruled clause is; filed P3); a zero curve across the rectangle always splits; the cusp reads two points; the pencil reads no depth at the lens node; a seam's deep contact splits; decision 4 read as a sum is not constructible (filed); no must-refuse body on the live path (filed); item 5's held refusal withdrawn. SILENT: the corner's earlier deviation ("a smaller cell narrows L and S") rested on a false reason (R2 M2), and it was withdrawn in the fix pass.
- **Hosted CI on the implementer's first pushed head with jobs** (`39f4dd1b99`, marked ready 09:43Z): `gate ok` red.
  - Inherited from the base: the `StrangerPart` payload rung, near-run's fast-set bars, ten slow-set entries listed twice.
  - The unit's own: a slow-set entry matching no test, and the lens and brick rows over their bars. Moved to the slow set in the first fix pass.
- **Fix passes:**
  - first (off the adjudicated union of both first reviews): 10 commits, +1,329 / −2,354 over 20 files, most of the removal being test-only lever readings and their rows;
  - second (off the union of both delta reviews, letters A–H): 6 commits, +600 / −227 over 13 files.
- **Orchestrator's read of the second fix pass:** D1 is fixed at its cause. `corner_depth`'s point is presented over `hair((x, x), p.x) × hair((y, y), p.y)`, widened into the cell, and `hair` takes the both-ways branch only for a cell narrower than a few ulps. It is pinned by a row with the mutant `a1` red on it. The `kc` survivor has a row (B). `TangentReading` names the reading that failed (C), carried to editor-core, pncad and the façade. The tie's refusal returns at once, with a `debug_assert!` of the invariant (F). The tie-bound body (G) was not attempted; the filing names the candidate. No third review round.

## Quality of the review

- **Adjudication, unblinded** (the orchestrator dispatched both reviews and knew the arm).
  - First round, TAKEN:
    - R1 M1 (the spline point read);
    - the corner's point-first refusal (R1 m3, R2 M2);
    - the hosted gate's own reds (R2 M1);
    - the sign-blind rows with a filing (R2 M5);
    - the tie's point-first refusal held for later arms (R2 M7; withdrawn in the second pass as unreachable, which both delta reviews showed);
    - `opening`'s rate × length guard (R1 m1, R2 M8);
    - the slope-enclosure row and outward rounding (R1 m2, n1, n2; R2 M6);
    - the cusp at one edge point (R1 m4; answered as a stated deviation);
    - the tie's must-refuse trace (R2 M4);
    - filings, docs and both style sections.
  - First round, NOT TAKEN: a sign-aware depth (it revises the ruled clause; filed); R2 N2, N4, N5.
  - Delta round, TAKEN:
    - R1 D1 at its cause, with a class sweep of degenerate `Presented` ranges;
    - the `k3`/`kc` survivor (R1 d1, R2 N-3);
    - the refusal naming which reading failed (R1 e2, R2 N-2);
    - the `CONTACT_PIECES` count and the census sentence (R1 d2, e4; R2 N-1);
    - `one_sign` everywhere (R2 N-4, both style);
    - the held-refusal plumbing (R1 e1);
    - the tie bound restated as physical (R2 N-5);
    - the stale P2 row (R2 N-6);
    - tier 3's runs (R1 d3; doc made true, removal filed P4);
    - the crescent-tip row closed (both had accepted a premise a trace lane refuted).
  - Delta round, NOT TAKEN: the enum fold, N1, the cusp.
  - CLASS (logged in `work/embed/log.md`, 2026-12-14 23:51Z):
    - a degenerate presentation widened out of its chart's domain;
    - a records-free re-read is no oracle for a body with recorded contacts.
- **Blind coding** (`docs/DUAL-REVIEW-PROTOCOL.md` rules 6 and 7), of the first round: A/B byte **36** → A = R1, B = R2.
  - **Tally: A 1 / B 0**: A's M1, the spline chart's point read, UNILATERAL-A, MAJOR, DEMONSTRATED.
  - The two judgement calls that decide it are in the coder's §4.1 and §4.2. Read the other way, either gives 0 / 0.
  - `A.md`, `B.md` and `blind-coding.md` are on `analysis/second-reviewer/embed-contact-depth`, with every round's reports verbatim.
- **Delta round correspondence** (unblinded; not coded):
  - BILATERAL:
    - the `k3`/`kc` survivor;
    - `CONTACT_PIECES` at 1 moves three rows;
    - the finite-radius sentence for a wrong-sign tie;
    - the held refusal unreachable;
    - `one_sign` half-applied;
    - `within_beside` deciding the sign twice;
    - `hair` under `few_ulps`' doc;
    - the three enums.
  - UNILATERAL-R1: **D1 MAJOR, DEMONSTRATED, new in the fix pass**; tier 3's runs with test-only readers; the census sentence; the base count; the degenerate `Presented` as a shape.
  - UNILATERAL-R2: the tie bound's framing; the stale P2 row; the `[−w/2, w/2]` doc; the nextest comment widths.
  - Delta tally candidate: R1's D1.
- **Fair pair: yes**, both rounds.
  - The briefs were identical: first round `briefs/review-contact-depth.md` @ `deb58c6dd5`; delta round `briefs/review-contact-depth-delta.md` @ `a6708079c0`. Each round was dispatched together on one frozen head, and neither reviewer was interrupted or truncated.
  - The first brief's base sha was corrected before dispatch, and both reviewers were sent only the corrected brief.

## Time (wall-clock, as the harness and the unit's log report)

| phase | from | to | wall-clock |
|---|---|---|---|
| implementation (from part one's lane, after its step-3 checkpoint, to the freeze) | 2026-12-06 (step 1 on `embed/contact-depth`) | frozen `39f4dd1b99` 2026-12-14T09:43Z | spans the account's outage |
| first-round R1 | 2026-12-14T09:46Z | 10:47Z | 1 h 1 m |
| first-round R2 | 09:46Z | 11:24Z | 1 h 38 m |
| blind coding | 11:25Z | 11:28Z | 3 m |
| first fix pass | 11:28Z | frozen 22:21Z | 10 h 53 m |
| delta R1 | 22:21Z | 23:06Z | 45 m |
| delta R2 | 22:21Z | 23:47Z | 1 h 26 m |
| second fix pass | 23:50Z | 2026-12-15T02:52Z | 3 h 2 m |

Dispatch to merge: from the unit's first commit on `embed/contact-depth` to the PR's `merged_at`, which follows this commit. Waits the agents did not cause:
- the account's usage outage (2026-12-07 to 2026-12-12);
- part one's stop on 2026-12-13, with the third-distance unit;
- the merge of the base, which waits on the third-distance unit.

## Tokens (as the harness reports them, `get_session` usage)

| phase | input | output | cache read | cache write | cost, USD |
|---|---|---|---|---|---|
| implementation and both fix passes, with part one (PR 8537), one session | 119,747 | 1,185,377 | 829,370,053 | 4,400,863 | 225.34 |
| first-round R1 | 161 | 114,967 | 24,848,938 | 358,660 | missing |
| first-round R2 | 228 | 108,598 | 29,627,242 | 297,693 | missing |
| R1 session total (both rounds) | 1,334 | 157,327 | 48,748,528 | 837,231 | 29.45 |
| R2 session total (both rounds, and a short holding turn after) | 892 | 146,275 | 57,689,803 | 716,280 | 20.20 |
| blind coding | 104,326 subagent tokens, total only | | | | |

- The implementer's session built part one (PR 8537) and this unit, and was read once, after its last report (2026-12-15T02:55Z). So this unit's implementation and two fix passes are **missing separately**, and the figure spans two units.
- Each reviewer's delta phase is its session total less its first-round figure.

## Relaxations and anything unusual

- **No method was relaxed for either reviewer** in either round.
- **The crescent-tip row.** Both delta reviewers accepted a P0 premise, that a records-free re-read convicts a sound body. A trace lane on main refuted it the same evening (`notes/crescent-tip-trace.md` on `embed/w3-briefs` @ `9125494a81`). Neither reviewer was asked to trace the finish's records, so neither report is coded wrong on it.
- **A six-day account outage** fell inside the implementation phase.
- **Stacked on an unmerged base.** The unit merges after PR 8537, which waits on the third-distance unit, so main was never merged into this branch during review. Hosted reds inherited from the base were read as the base's.
- Adjudication throughout was UNBLINDED.
