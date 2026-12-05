# Design-fork draws: a bound from below read at a fixed resolution (EMBED)

Fork: the near run beside a shared cell is a bound from below read at a
fixed number of pieces per curve; a part nearer than a piece's bulge
reads zero and a valid body refuses. Home row:
`work/embed/a-curved-edge-that-is-no-circle-is-read-through-its-pieces-bulge-so-a-strip-narrower-than-it-has-no-near-run.md`
(on `embed/near-run`).

Drawn 2026-12-05T21:21Z, two `/dev/urandom` bytes (`od -An -N2 -tu1 /dev/urandom`): **140, 52**.

- First byte 140: not below 86, so **two designers**.
- Second byte 52: even, so **Opus is A, Fable is B**.

Models as dispatched (Agent tool, model override): A = opus, B = fable.
Exact versions to be confirmed from each agent's result.

## First reports

- **A** delivered 2026-12-05T21:30Z: 165,524 tokens, 29 tool uses, 467 s (as the harness reports). Recommends: an adaptive reading to a stated relative precision (cut the nearest piece pairs until the lower bound is at least half the best sampled distance; each cut a structure decision in C6's sense, not a `Decide`); likely. Rejected part of the framing (the plate's zero is a resolution effect too; adaptivity is not barred from the comparison-free reader). Proposes changing ratified text: one sentence in `[topology.tiers]` stating the reading's factor.
- **B** delivered 2026-12-05T21:36Z (token count: see the task notification, recorded below when it arrives). Recommends: the embedding question measures the run itself, on its own lane, as a bracket [below, above] refined until its lever decision resolves; tier 3 stops keeping runs; likely. Rejected the framing (the resolution is the defect, not a given; the run is tier 3's only in where it is stored; `[tolerance.measure]` already states the rule). Proposes changing ratified text: the `[topology.tiers]` sentence "The run is a fact of the face that tier 3 keeps…", and optionally widening `[tolerance.measure]`.

**Agreement on first reports: NO.** Both make the reading adaptive and remove the count as a verdict's carrier. They differ on who reads and what drives the cuts: A keeps the run a fact of the face kept by tier 3, refined in the reader to a stated factor (one half) by structure decisions; B moves the run to the question, refined against the lever decision, with tier 3 keeping no length. Each names the other's final state among its rejected answers (A's "C", B's first "other answer").

Token counts, first reports (harness): A 165,524 (29 tool uses, 467 s); B 253,804 (40 tool uses, 841 s).

## Round 1 (2026-12-05T21:37Z)

Each designer shown the other's first report in full, asked what moved it, whether its own argument against the other's answer is answered, and to check the other's checkable claims.
- **A, round 1** (2026-12-05T21:39Z): MOVED to B's final state (the question measures the run on its lane as a bracket refined until the lever decision resolves; tier 3 keeps no run). Withdraws the stated factor: "a bracket sized by a guess, however well stated" under `[tolerance.measure]`. Each of its objections to the decision-driven reading it now calls answered; one survives as a build detail (the predicate takes the best rate the cell can certify across its arms). Checked and confirmed B's code claims (tier 3 never reads a run; the far raise is the question's; the question holds both boundaries with keys; the lane is the interval scalar).
- **B, round 1** (2026-12-05T21:41Z; 284,764 tok total as the harness reports the agent, 8 tool uses, 239 s this round): decision UNCHANGED (the question measures the run on its lane as a bracket refined until the margin it enters resolves; tier 3 keeps no run; the one `[topology.tiers]` sentence), reasons and mechanism changed: withdraws its premise that the present reader cannot adapt (`SpanLocate::structure_positive` is admissible, C6), takes A's first-report search and its deletion of the per-kind counts and special readings (closed forms only where measured to be needed), restates the stop rule as "the margin the run enters" (levered product and sagitta) rather than "the sine". Holds against a stated ratio: a second factor on the band, and a window (one to two bands) where the verdict depends on curve kind. A's total as the harness reports the agent: 198,821 tok, 12 tool uses, 97 s this round.
- **After round 1: A and B AGREE on the recommended final state** (A moved; B held). A closing round asks each for its final statement after reading the other's round 1.
- **Closing round dispatched** (2026-12-05T21:42Z): each shown the other's round-1 report in full; asked whether anything changes its position and, if not, for its final standalone `For Ev`.
- **Closing round reports** (2026-12-05T21:43Z): A and B each confirm agreement and give a final standalone statement. A (total 208,577 tok as the harness reports the agent): adopts "every margin the run enters" as the stop rule; leans yes on widening `[tolerance.measure]`. B (total 296,472 tok): three points of precision, none a disagreement (the run enters two decisions; the early refusal is the same decision's in-band arm, not a new decision; the citation of `[tolerance.measure]` needs one sentence added there, or is dropped). **Reconciliation ends: agreed.**
- **Model versions as the harness reports them** (each agent's transcript, every turn, read 2026-12-05T21:49Z): A = Opus 5.5 (`claude-opus-5-5`), B = Fable 5.2 (`claude-fable-5-2`). `[ev]` PR 8367 opened; fork-log row's recommendation half committed there (`6bb7a7cd6c`).
- **Ev decided** (2026-12-05T23:16Z): both as recommended ("1. sounds great! 2. sure, sounds good", PR 8367 comment 7447423398). Row's second commit `b1504b0a48`; PR merged.
