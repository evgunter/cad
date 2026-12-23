# Design fork: a volume held against a user's bound (SCALAR)

- Row: `work/scalar/a-volume-relation-is-held-against-epsilon-as-a-mean-thickness.md` (on PR 10043's branch at dispatch). Statement: `briefs/designer-a-volume-against-a-bound.md` on `scalar/briefs` @ `7c4076360cc`. Protocol `e4f7f90fbdb`.
- Draws, `/dev/urandom`, 2026-12-23 13:37Z: **218, 208**. 218 is not below 86: **two designers**. 208 is even: **Opus is A, Fable is B**.
- Not under an outage: both models served.

## Dispatch
- 13:37Z: A `session_013mPGJ5E1kBKrScntW4JzmZ`, B `session_013mPGJ37HPFhrsUBq1ZZTv3`. Each a cloud session of its own, read-only.
- Exposure: the row lists two candidate answers. It is not on main, and the statement neither gives them nor names the row.
- 13:46Z: A's first report, `scalar-a-volume-against-a-bound/round-1/A.md`.
- A at its first report: served `claude-opus-5-6`; 25,680 output tokens, 2,566,670 cache read, 184,754 cache write.
- 13:49Z: B's first report, `scalar-a-volume-against-a-bound/round-1/B.md`. Served `claude-fable-5-2`; 33,072 output tokens, 5,248,731 cache read, 119,741 cache write.

## The first reports

| | Answer | One line of argument | Confidence | Framing rejected | Ratified text challenged | Output tokens |
|---|---|---|---|---|---|---|
| A | A volume meets its bound where it is certainly past it by no more than ε·A, fails past K·ε·A, and is undecided only between, on the wrong side. A value on the allowed side is never too close to call, for lengths and clearances too. | ε reaches a derived quantity through the points: moving each by ε moves the volume by ε·A at most. The band is right where such a movement can change the answer, and wrong for a sign. | likely | in part: the clauses disagree in words more than in substance | y: `[intrinsic.epsilon]`, `[tolerance.measure]`, `[tolerance.margins]` (i), and ERROR-DESIGN E10 if the second question is granted | 25,680 |
| B | Keep the band: `(b − V)/A` is the least distance that some point must move for the volume to reach the bound. Zero holds, as a length assertion's does; one relation decision for both. | A shape's own measure over its boundary is an average; a difference of measures over the boundary that sweeps it is a pointwise distance. | likely | in part: the clauses do not conflict in substance, the word "mean" does | y: `[intrinsic.epsilon]`, `[tolerance.measure]` | 33,072 |

Agreement on the final state: on the length held, on Zero, on one decision shared with a length assertion, and on what the clauses should say. They differ on the allowed side of the sliver band: A holds there and changes lengths and clearances with it, B leaves it to the funnel (its report is not explicit). So a second round is run on that.

## Round 2 (13:52Z)

Both, each shown the other's first report and `briefs/fork-volume-bound/round-2.md` on `scalar/briefs`. Asked: the allowed side of the sliver band, the strongest rival, how an enclosure ends, the words, the plan, and what is Ev's.
- 13:52Z: A's second round, `round-2/A.md`. Moved: B's words "up to ε the volume is the bound", the band stop's cause, "mean" goes. Holds: the allowed side holds, for lengths and clearances too. Session totals after it: 35,272 output, 4,641,101 cache read, 225,598 cache write; the round alone 9,592 output. Served `claude-opus-5-6`.
- 13:52Z: B's second round, `round-2/B.md`. Moved to A on the allowed side, on the area's two ends, on reversed ends and on the empty body. Session totals after it: 44,590 output, 6,570,875 cache read, 141,139 cache write; the round alone 11,518 output. Served `claude-fable-5-2`.

**Agreed after round 2**, on the final state, on both questions for Ev and on their order. What is left between them is wording, and one small point in the table: which end of the area's enclosure rules out "within ε" (A: the upper, B: the lower). A's is the certified one, since the true area is at most the upper end. Whether the door's four relations become one bounded claim is the implementer's.

## Round 3 (asked 13:57Z)

The text for Ev checked by both; A runs the worked example, B its own probe.

- 14:00Z: A's third round, `round-3/A.md`. The table as predicted, alike at both scalars. Three changes to the text, all taken: `[intrinsic.epsilon]`'s last sentence was false between ε and K·ε (A's own wording), a bound that is the tolerance itself, and the strict questions said by what reads the answer. The orchestrator found that A's round-2 argument from "one fact, two answers" does not hold in general: a rod 20 nm too long fails its length and meets its volume.
- 14:32Z: B's third round, `round-3/B.md`. The probe: on two crossing cylinders and on two skewed boxes, order and pose move the certified volume by rounding alone. On two boxes with one face 0.5 or 0.9 nm out of line, which the kernel glues, the two orders of a union certify volumes 3.3e-10 and 6.0e-10 m³ apart, with no width (ε·A is 1e-8). So the case against the enclosure alone is a glued step, and not a fitted edge. Four notes on the text, all taken: whose claim the clause binds, that "past" is a distance, what `[intrinsic.epsilon]` holds against ε, and `[intrinsic.no-guess]`'s sentence on the sliver band. Session totals after it: 63,991 output, 12,781,022 cache read, 191,417 cache write; the round alone 19,401 output. Served `claude-fable-5-2`.
- A's session after its third round: 43,941 output, 6,745,844 cache read, 257,448 cache write; the round alone 8,669. Served `claude-opus-5-6`.

**Agreed; three rounds.** The `[ev]` PR carries both questions and waits for PR 10043, which holds the row that it links to.
