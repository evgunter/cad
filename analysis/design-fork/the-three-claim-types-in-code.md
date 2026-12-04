# Design fork: what the three claim types (AllZero, AllNonzero, SomeNonzero) are in code

Row `work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md` (ONEROUND).
Protocol `ddd201f411`. Drawn 2026-12-04T19:41Z by the ONEROUND orchestrator.

- arm byte: 147 (below 86 is three designers): **two designers**
- label byte: 19 (even is Opus A): **Fable is A; Opus is B**

## Agents

Both dispatched concurrently between 19:41Z and 19:42Z on 2026-12-04 as subagents of the orchestrator's session, on one problem statement (`~/.local/share/cad-work/oneround-forks/dsu/designers/problem.md`, copied below when the fork closes) and a facts file trimmed of the scoping's candidate answers.

- A: Fable 5.2 (the Agent tool's `fable` model), agent `a976a84bcf745e4aa`
- B: Opus 5.5 (the Agent tool's `opus` model), agent `a1fb093f48f958337`

## Tokens and time, as the harness reports them

| | A | B |
|---|---|---|
| first report | 175,343 tokens, 552 s, 36 tool uses | 122,766 tokens, 253 s, 22 tool uses |
| round 1 | 211,823 as reported, 257 s, 6 tool uses | 145,080 as reported, 96 s, 8 tool uses |
| round 2 | 242,146 as reported, 191 s, 9 tool uses | 160,567 as reported, 68 s, 5 tool uses |
| round 3 | 257,632 as reported, 94 s, 4 tool uses | 167,826 as reported, 30 s, 2 tool uses |

Round 1 (each shown the other's first report whole, and a disposition of the unclassified sites that landed meanwhile) dispatched 2026-12-04 at 19:54Z. The files are in the directory of this name.

The figures after the first report are what the harness reported for each resumed invocation; they rise monotonically for both and read as cumulative, not per round.

Round 2 (a checkable claim on each of three crossed points, and the wording of the `SomeNonzero` payload) and round 3 (two text points: the half-width sentence, an Open item for section classes) followed; the asks and all replies are in the directory of this name. What moved in each is in the row (`docs/DESIGN-FORK-LOG.md`, row 8239, on `oneround/ev-claim-types`). They agree on the final state. The `[ev]` PR is 8239, opened 2026-12-04 and recorded here at 20:12Z; the orchestrator worded the half-width replacement from A's round-3 text and cut the Open item to its question (each designer's wording carried a reading the other had not weighed).

Method note for the row: in round 3 designer B answered in 30 s with two tool uses, having read `ruled_parallel` and `ruled_section` (by its own account); recorded, not judged.
