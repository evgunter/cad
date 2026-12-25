# small-sine: figures for the row, as the harness reported them

- Implementation: Opus 5.6 (the session's model; check `get_session` at the row). 130,402 tokens, 167 tool uses, 25,045,925 ms, dispatch to report. That includes waits for the one build slot and a machine that ran out of memory and disk.
- R1 (lane a): Opus. R2 (lane b): Fable. Dispatched together, 2026-12-25, after the draw.
- Units on this branch: small-sine; edge-direction-error to come.
- R1 report in: served by Opus 5.6 (checked in its transcript), 282,280 tokens, 52 tool uses, 4,871,856 ms, dispatch to report.
- R2 report in: served by Fable 5.2 (checked in its transcript), 351,873 tokens, 94 tool uses, 6,823,116 ms, dispatch to report.
- Blind coder: a fresh Opus 5.6 agent, given A.md, B.md and rule 6 alone. Every MAJOR bilateral; tally A 0, B 0.
- Fix pass (the same agent, Opus 5.6, checked in its transcript): 214,994 tokens, 96 tool uses, 18,639,949 ms, 2026-12-25 14:29Z to 19:40Z. That includes waits for the build slot and for hosted probes.
