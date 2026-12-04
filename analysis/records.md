# Design fork: the-store-keeps-every-version-and-history-undoes-without-destroying — records

[ev] PR 8166, opened 2026-12-03. Bytes 71 (three designers), 12 (mod 3 = 0): Fable is A, Opus is B and C.
Models as the harness dispatched them: A = Fable (`model: fable`), B = Opus 5.5, C = Opus 5.5 (`model: opus`); the orchestrator is Opus 5.5. Exact Fable version as the harness reports it: to be confirmed at the mapping commit (unknown at dispatch, 2026-12-03).

Tokens (harness `subagent_tokens`, first report / total after five rounds and the final write-out):
- A: 115402 / 181975
- B: 99744 / 153309
- C: 113202 / 158717 (C stopped by TaskStop after its final files, background work left running)

Further designers: none.