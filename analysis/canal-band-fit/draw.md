# PR 10442 (CANAL, the band's fit and certificate): the draw

- Protocol 1a8bbd36424. Letter H, tier dual, both logged before the draw in work/canal/log.md (every later reader trusts the certificate).
- 2026-12-24, byte 96, arm OO. Concurrent pair. R1 is Opus, R2 the drawn one.
- Frozen head 7a58bc61c26fb2764903cad4a501434891aae695, against main.
- Implementation, as the harness reported it for the last run of the agent: 190943 tokens, 152 tool uses, 17750499 ms wall clock, waits for the shared build slot included.
- Both reviewers are hosted as subagents of the volume lane's cloud session, on one machine.
- Reports in: canal-rev-c is R1 (311703 tokens, 53 tool uses, 3709984 ms), canal-rev-d is R2 (279778 tokens, 44 tool uses, 2917950 ms). Both Opus 5.6 as the harness records it. Both MAJOR counts: 2 and 2.
- Blinding byte 225: A is canal-rev-d, B is canal-rev-c.
- Blind coding: coding.md, by a fresh agent on Opus 5.6. Tally: one, from A (canal-rev-d, R2).
