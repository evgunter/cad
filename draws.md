# Design fork: what a span end owns in the band's gap (SPLICE, `a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band`, PR 7876)

Protocol at origin/main: 599d631e5e (docs/DESIGN-FORK-PROTOCOL.md). Dispatched 2026-11-30.

Bytes: 73, 58.
- 73 < 86, so the three-designer arm.
- 58 mod 3 = 1, so Fable is B; Opus are A and C.

| label | model |
|---|---|
| A | Opus 5.5 |
| B | Fable 5.2 |
| C | Opus 5.5 |

## Versions and tokens (harness `get_session`, 2026-11-30 04:55Z, after round 2)

`last_served_model` per session: A claude-opus-5-5 (Opus 5.5), B claude-fable-5-2 (Fable 5.2), C claude-opus-5-5 (Opus 5.5).

| label | session | first report tokens | total: input / output / cache read / cache write |
|---|---|---|---|
| A | session_01VyvYnLXWFwTfGUtRyVaPzZ | missing (the harness reports a session total only) | 63 / 44,168 / 4,338,715 / 120,085 |
| B | session_01VyvYnJrwG3o3Lky6DNT4s3 | missing | 101 / 55,554 / 10,068,114 / 200,220 |
| C | session_01VyvYnMDGgCsheUxqTbZHQy | missing | 71 / 60,046 / 5,555,534 / 155,016 |

`[ev]` PR: 7887. Reconciliation: two rounds, agreed.
