# Draw: a-loft-between-a-rectangle-and-a-circle-refuses

Protocol 97a6ab3606. Dispatched 2026-12-13 (UX program).
Bytes: 6 (three designers), 106.
three designers; Fable 5.2 = B, the other two Opus 5.5.

## Follow-up after Ev's answer (2026-12-14)

Ev answered on PR 9154 at 07:38 UTC, against the circle clause as a
special case. His idea: several explicit ways to state correspondence,
and dropping the implicit pairing. The same arm and labels were
re-dispatched at 08:04 UTC on one brief, which carries Ev's comment
verbatim:
- A: Opus 5.5 (configured `opus`), session_013mPGJ4y9JDh7sWmnXG9yof;
- B: Fable 5.2 (`claude-fable-5-2`), session_013mPGJ3wmfCvk8so4WB2YL7;
- C: Opus 5.5 (configured `opus`), session_013mPGJ22bKs3fXqsWxaDgCC.

The Opus designers' exact served model is to be confirmed from
`last_served_model` when they report.

Served models, confirmed: A and C `claude-opus-5-5` (Opus 5.5) and B
`claude-fable-5-2` (Fable 5.2), as reported by `last_served_model`.

Each session's usage through round 3 (first report plus three rounds),
as the harness reports it:
- A: output 31,451; cache write 103,397; cache read 3,641,818;
  context in use 172,230.
- B: output 29,351; cache write 107,989; cache read 3,036,366;
  context in use 178,335.
- C: output 24,109; cache write 94,135; cache read 3,039,214;
  context in use 162,969.

All three converged in round 3. PR 9154 was revised in place at
c388ca0558 and its body rewritten.
