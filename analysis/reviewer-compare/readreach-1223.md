# READREACH, PR 9980: the reviewers' order

- Unit: `readreach/one-view-of-ends`, PR 9980. Letter H, tier DUAL, both logged before the draw. Concurrent pair on frozen head `ae2d3b0f44aebf7456c73893191d06119e72138c`.
- Protocol: docs/REVIEWER-COMPARE-PROTOCOL.md at a1a39cc344.
- Byte: 249, from /dev/urandom, 2026-12-23. Odd: R1 is Fable, R2 is Opus.
- Fable was available again at 2026-12-23 19:25Z: a probe subagent was served by claude-fable-5-2, before the reset time on record (2026-12-26 15:00Z). So this pair runs as the protocol says, and the unit records a row.
- PR 9973 and PR 9976 (single reviews) were reviewed on Opus during the outage, with no draw. Neither records a row.
- Blind coding, 2026-12-23: byte 80 (even: A is R1, B is R2). Coder: a subagent asked for on Opus, given A.md and B.md alone. Result in `readreach-1223-reports/PR-9980/coding.md`: tally A 1, B 0. The orchestrator's note and the figures are in `prenote.md`, written before the coding. The adjudication argues the tallied finding down as a code defect.
