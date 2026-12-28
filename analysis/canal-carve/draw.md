# PR 10424 (CANAL, the fitted fillet carved into the solid): the draw

- Protocol 1a8bbd36424. Letter H, tier dual, both logged before the draw in work/canal/log.md.
- 2026-12-28, byte 206, arm OO. Concurrent pair. R1 is Opus, R2 the drawn one.
- Frozen head 6e3c013d96a7d74539a607f056827eb179366139, against main at 352cc1b5752.
- Both reviewers run as agents on the orchestrator's machine, with its one build slot between them: the account's session limit refused two cloud sessions, which were archived unstarted.
- Implementation, as the harness reported it for the last run of the agent: 154438 tokens, 232 tool uses, 26484241 ms wall clock, waits for the shared build slot included. Earlier runs are in the orchestrator's notes.
