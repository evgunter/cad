# Design fork: a construction scaffold edge and the session box

Unit `oneround/box-certify-ask` (PR 7272; ONEROUND), on its lane's finding of 2026-12-05 02:00Z: with certification asking the session box of every edge, a body wholly inside the box refuses to build when a scaffold vertex is within 2 m of the box's +x face.
Protocol `ddd201f411`. Drawn 2026-12-05T02:02Z by the ONEROUND orchestrator.

- arm byte: 94 (below 86 is three designers): **two designers**
- label byte: 29 (even is Opus A, odd is Fable A): **Fable is A; Opus is B**

## Agents

Both dispatched concurrently as subagents of the orchestrator's session, on one problem statement (`problem.md` in the directory of this name), with no candidate answers: the lane's three options are withheld from both.

- A: Fable 5.2 (the Agent tool's `fable` model)
- B: Opus 5.5 (the Agent tool's `opus` model)

Dispatched 2026-12-05 at 02:08Z; agents `ac59c04eb8db3eade` (A) and `a665a44e8c2914fba` (B). First reports as delivered: `A-first.md`, `B-first.md` in the directory of this name.

## Tokens and time, as the harness reports them

| | A | B |
|---|---|---|
| first report | 198,139 tokens, 575 s, 57 tool uses | 132,526 tokens, 203 s, 31 tool uses |

## First reports (recorded before any reconciliation)

- A: retire the placeholder circle; every edge with no locus is the carrier-less entry (`CurveGeom::NullScaffold`), a joint asking that its two vertices hold one point exactly; the box clause unchanged. One line: one concept, "an edge with no geometry", has two representations and one of them states a region the edge does not occupy. Confidence likely. Rejected the framing (the finding is not about the box). Proposed changing ratified-looking text: the scaffolding convention's doc (retired) and `null.rs`'s F9 representation (widened); the box clause kept.
- B: the same final state: retire the made-up circle, one carrier-less placeholder everywhere a construction makes an edge whose geometry is not known yet, `fuse` deciding "one point" structurally; the box asked when the geometry arrives. One line: nothing invented is placed in the world, so nothing needs an exemption. Confidence likely. Rejected the framing (not about the box). Proposed changing the same two texts, and a rename (the entry says "no carrier yet", not "zero-length"); the box clause kept.

They agree on the final state at the first report: no reconciliation round. Where they differ is inside it and goes to the unit's spec: the blend's lone trim (A: state its real trim circle at the mint, or carrier-less until described; B: carrier-less between its mint and its description), the name (B), the interim for PR 7272 (A: the row pinned to the refusal and the class reported; B silent).

## Round 1 (dispatched 2026-12-05 at 03:33Z)

Not a disagreement: new evidence. The measurement both first reports asked for (`measurement.md`, from `oneround/null-joint-probe` at `0eef3ca8c2`) found that `fuse`'s joined pairs are not always one point bit for bit (192 of 53,232), which the agreed final state assumed. Each designer was resumed with `round1-ask.md`, the measurement and the other's first report.

Round 1 replies (03:36Z): `A-round1.md`, `B-round1.md`. Harness figures for the resumed invocations: A 239,519 tokens as reported, 232 s, 14 tool uses; B 149,370 as reported, 64 s, 2 tool uses (both read as cumulative).

What moved: both withdrew the exact-equality ask and both now decide the coincidence in the band on the two points, with the fan re-certified where a vertex moves; both have the blend state its real circle. They differ on what the joint is: B, one act (a carrier-less joint between the two vertices whose kill moves the dead one, a same-bits join being the case with nothing to move); A, two things (one point key is structure and the only null joint; two keys is a move with its own decision, made by `fuse` first), citing the retirement of bit-identity checks.

## Round 2 (dispatched 03:36Z)

Each resumed with `round2-ask.md` and the other's round-1 reply: is your argument answered; three checkable points; position now, or the difference as one question.

Round 2 replies (03:41Z recorded; the reply files were written at 03:36Z (B) and 03:38Z (A), by their mtimes): `A-round2.md`, `B-round2.md`. Harness figures for the resumed invocations: A 268,871 tokens as reported, 415 s, 28 tool uses; B 161,946 as reported, 37 s, 5 tool uses (read as cumulative for tokens).

What moved: B moved to A's position ("Left between us: nothing"), on the sentence that a read of "do the bits differ" is the retired bit-identity check, which B checked in the tree (`scripts/gates/bit-identity-consumer.sh`; `Body::certify_rebased_run`'s docs). A's position is unchanged and narrower; A adds Ev's ruling on PR 3156 ("no bit-identity door for the re-basing gate", `work/topo/the-re-basing-gate-refuses-m7-8-where-nothing-moves.md`, read by the orchestrator on main) and that `zip::share_points` already is the move as an act of its own, with its re-certification unpaid. A's reply puts one question for Ev that stands only if B held move-at-kill; B does not, so it is not put.

Agreed after round 2 (no third round: one side adopted the other's state in its own words, and the one remaining choice both lean the same way on): the placeholder circle is retired; a null joint sits on one point key, refused typed across two, and its kill moves nothing; two vertices on two point keys are joined by a move decided by its margin whatever their bits (zero joins, apart refuses, in band escalates), with every edge ending at the moved vertex certified again, and `fuse` makes that move first; the move is one door that `fuse` and `zip::share_points` both call (B yes, A leans yes); the full revolve shares the key where it copies; the blend states its real closed trim circle at the mint; the chord sugar's and `step-import`'s self-loops are carrier-less until described; the box clause is unchanged.

## After the rounds (04:32Z)

A second measurement, asked by the orchestrator and not by a designer (`analysis/oneround/null-joint/report-2.md` on `oneround/null-joint-probe` at `870903763`), tested the agreed state against today's builds: no joint that builds today refuses or escalates under it. No designer was shown it and no position changed; the PR body's line on Ev's PR 7140 condition was replaced with the measured result.
