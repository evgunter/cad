# Draw: PR 12084 (RESTFRONT, an edge is read over its shorter face's run)

- Protocol: 1a309b8744c. Letter H, tier dual, both logged before the draw
  (`work/restfront/log.md`, 2026-12-28 22:30Z: every edge of every body
  reads it, and it changes what tier 3 passes).
- Date: 2026-12-29T18:40Z. Byte: 69, so arm **OF**.
- Frozen head: 9262d48e00d433ee136f12da76e9a2d27459d0d1, merge base f398916ed7ecf42f96ccf3dfe59d253de5720c35.

## Phases

- R1 and R2 dispatched together 2026-12-29T18:41Z, identical briefs.
- Implementation (one lane, resumed several times, cut off by usage limits on the way): dispatched
  2026-12-28T22:30Z, report 2026-12-29T19:25Z. The harness gives 77,839,150 ms, 246,627 tokens and 791 tool
  calls. The transcript names the model of each stretch.
- R2: report 2026-12-29T21:37Z, 10,539,912 ms, 243,035 tokens, 141 tool calls, Fable 5.2 (from its transcript), waits for
  the build slot included. It glimpsed a process path of the other lane in `ps`, and no finding.
- R1: report 2026-12-29T23:28Z, 17,210,640 ms, 293,263 tokens, 118 tool calls, Opus 5.6 (from its transcript), waits for
  the build slot included. It glimpsed the other lane's target path in a process list, and no finding.
- Blind coding: byte 7 (even: A is R1; odd: A is R2). A = q, where p is R1 and q is R2. Reports stripped of lane letters: A.md, B.md.
- Blind coding done 2026-12-29T23:55Z by a fresh Opus 5.6 agent: coding.md. Tally: A (R2) 0, B (R1) 1. Bilateral 6; A only 12, B only 13.
- Adjudication (unblinded, the orchestrator): both code MAJORs TAKEN. A's M2 (README text) argued down as a question for
  Ev, taken as a gap in the PR body. Fix pass dispatched 2026-12-29T23:45Z, the implementer's agent resumed.
