# EMBEDCHART square-run-t: measure (MEASUREMENT ONLY, never merges)

Tree: `embedchart/corner-extreme-stop-measure`'s harness + main + `embedchart/square-run-t`.
Switches on one binary: `TMP_SQ_OFF` (main's `t`, the carrier's
direction), `TMP_FS_OFF` (PR 8377's bound: O along within `vc`), so
main = both, part 1 = `TMP_FS_OFF`, parts 1+2 = neither. Ask labels:
`topo::tmp_ask` set by the census rows (pose, op; `read …` for the asks
made after the six runs, when `answers` reads each body). `TMP_STRIP_ALL`
also bridges a strip-side miss (a probe of what the tie bar needs, not
a candidate). Dev, opt-level 1.

| | main | part 1 | parts 1+2 |
|---|---|---|---|
| fat bar (265) | 185 / 80 | 191 / 74 | 191 / 74 |
| tie bar (10) | 7 / 3 | 7 / 3 | 7 / 3 |

Part 1 → parts 1+2: every ask identical on both bars.

**The fat bar's six** (main → part 1, per-ask files `square-run-t-fat-*.v`):
`T ∖ P` at B5′ on the fat torus and on the one-face torus with its vertex
at 0 and at 1, each asked twice, as the op builds it (44, 96, 148) and as
the row reads it (56, 108, 160). `P ∖ T`'s 10-face solid refuses in
every run.

**The tie bar's three**: `T ∪ P`, `P ∪ T`, `T ∖ P`, Departure torus×plane,
`graph_of:unsigned`, in every run. With `TMP_STRIP_ALL` all three embed
(10/0): they need the strip-side misses, which the design excludes. The
far-side bridge recovers 198 stops on the tie bar (`TMPCES`) and moves no
ask.

## Final head (part 2 reverted; threshold and retry in), `58d9cf23`

Switch: `TMP_SQ_OFF` only (main's `t`).

| | main | this head |
|---|---|---|
| fat bar (265) | 185 / 80 | 191 / 74 |
| tie bar (10) | 7 / 3 | 7 / 3 |
| tour walk (release) | 82 / 85 | 82 / 85, every `WALK` line identical |

Fat bar, per ask: the moved asks are 44, 56, 96, 108, 148, 160 (`T ∖ P`
at B5′, three spellings, each asked twice), identical to the part-1
runs before the revert and the retry.
