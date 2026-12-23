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
- 13:52Z: A's second round, `round-2/A.md`. Moved: B's words "up to ε the volume is the bound", the band stop's cause, "mean" goes. Holds: the allowed side holds, for lengths and clearances too. Tokens: read when its turn has ended.
