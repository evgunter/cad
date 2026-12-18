# Design fork: loop-stops (PR 9446) D1/D2: what a projector's iterates establish when it stops

Protocol: docs/DESIGN-FORK-PROTOCOL.md at e4f7f90fbdb. Drawn 2026-12-18T17:19Z by the ONEROUND orchestrator.

- Byte 1: 137 (>= 86) -> two designers.
- Byte 2: 241 (odd) -> Fable is A, Opus is B.
- A: Fable 5.2 (claude-fable-5-2). B: Opus 5.5 (claude-opus-5-5). Sessions are recorded at dispatch.
- Round 1 dispatched 2026-12-18T17:21Z, one statement word for word (letter line aside): A `session_01EdpJs7Y9rcS5KasCGmA1ZQ` (claude-fable-5-2), B `session_01EdpJs5PX8PnYakW7ab5srw` (claude-opus-5-5).
- Round 1, A delivered (message queued 2026-12-18T17:35:57Z; `round-1/A.md`, verbatim). One rule for D1 and D2: a foot is established by the metered Newton step at the returned iterate within the consumer's ε; how the run ended establishes nothing. The projector takes ε, the cosine test goes, `ProjectionStop` gains `Repeat`; separably, a foot should be a local minimum (the Newton denominator's sign read as a pose). Alternative: A′ (tolerance-free projector reporting the step; each consumer bands it). Measured on its own probes; the suite not run. B pending.
