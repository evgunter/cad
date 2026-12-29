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
