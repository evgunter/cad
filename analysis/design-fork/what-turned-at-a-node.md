# Design fork: what turned at a node, between two runs

Program BOXFINISH; row
`work/boxfinish/two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check.md`.
Protocol `01b2fbcb3f4`. Drawn 2026-12-13T00:49:57Z at the designers'
dispatch.

- First byte: **16** (below 86) → three designers.
- Second byte: **16**; 16 mod 3 = 1 → Fable is **B**; the two Opus
  designers are **A** (first dispatched) and **C** (second dispatched).

Sessions and served models are added below once dispatched.

## Dispatched 2026-12-13T00:50:53Z–00:50:57Z, concurrently

Statement: `probe/briefs/fork-turn/statement.md` on `boxfinish/briefs`
at `4cc231a8ad3` (the problem only; the implementer's three candidate
states were not handed on).

| label | session | configured model |
|---|---|---|
| A | `session_013QoYWXFA9cgZkZcsWMnPJa` | `claude-opus-5-5` |
| B | `session_013QoYWXizTvzuvSifFvfCe3` | `claude-fable-5-2` |
| C | `session_013QoYWXf93E8MJqAScaTcPw` | `claude-opus-5-5` |

Served models (`get_session`'s `last_served_model`) are added when the
first reports are in.
