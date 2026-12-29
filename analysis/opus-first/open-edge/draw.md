# Draw: PR 10868 (RESTFRONT, `a-joint-a-hair-off-tangent-refuses-the-body`, steps 1 to 4)

- Protocol: 1a8bbd36424. Letter H, tier dual, both logged before the draw
  (`work/restfront/log.md`).
- Date: 2026-12-25T03:00Z. Byte: 161, so arm **OF**.
- Frozen head: 87fa98712bf3f15d9d7f852efe38cfc0e40aa1f2. The reviewers read its tree as one commit on the merge
  base (06016897caa4fb2d81a2de043984e5ec0fcefda9), since the lane's 28 commits carry a trailer that names a model.
  The leak is recorded here on the exposure: the PR's commit list shows it.

## Phases, as the harness reports them

- Implementation (one lane, resumed several times): 2026-12-24T18:10Z to
  2026-12-25T02:39Z, 31,771,664 ms, 167,311 tokens, 421 tool calls (last
  resume's figures), Opus 5.6.
- R2: dispatched 2026-12-25T03:01Z, 5,177,236 ms, 138,747 tokens, 105 tool
  calls, Fable 5.2 (from its transcript), waits for the build slot included.
- R1: dispatched 2026-12-25T03:01Z, cut off by the account's usage limit
  on 12-25 (its last file is from 06:25Z), resumed 2026-12-26T07:12Z. 12,865,947 ms, 131,971
  tokens, 35 tool calls for the resume alone (the first stretch's figures are
  missing), Opus 5.6. The pair is therefore **not a fair one** (rule 8, and
  the dual-review instrument's 6(e)): recorded in full, not counted.

## Blind coding

- Byte 186, so A is R1 and B is R2. `A.md` and `B.md` are the reports with paths
  that name a lane taken out.
- Coder: a fresh Opus 5.6 agent that read only the two files, 67,667 ms, 81,020 tokens. Result in `coding.md`.

## After the reviews

- Fix pass: 12-26 about 11:00Z to 20:08Z, cut off by the usage limit (figures missing), resumed
  12-28T20:00Z: 8,005,937 ms, 209,083 tokens. Then the gate's cure: 4,601,131 ms, 289,200 tokens.
- Merged 2026-12-29T00:07Z at a314e535e3c. Row: `docs/opus-first-log/rows/PR-10868.md`.
