# Draws, 2026-12-23 (one byte pair per fork, `od -An -N2 -tu1 /dev/urandom`)

| fork | arm byte | designers | label byte | A | B |
|---|---|---|---|---|---|
| corners | 112 | two | 123, odd | Fable | Opus |
| split-wall | 113 | two | 197, odd | Fable | Opus |

Exact versions are added when the reports arrive.

Corners B, first report: 251769 tokens, 330 s (2026-12-23).

Split-wall B, first report: 276895 tokens, 360 s (2026-12-23).

Corners A, first report: 149008 tokens, 411 s (2026-12-23).

Split-wall A, first report: 166741 tokens, 371 s (2026-12-23).

Served versions, read from each designer's transcript: A `claude-fable-5-2` (Fable 5.2), B `claude-opus-5-6` (Opus 5.6), both forks.

Round 2, tokens as the harness reports them for the agent at the end of the round: corners B 268122, split-wall B 299869. Each was shown the other's round-1 report, PR 9727, PR 8972's decision 2 (corners), and that both forks need a one-sided claim.
Corners A 162754, split-wall A 179447.
Round 3: split-wall A 186719, B 307975; agreed.
Round 3: corners A 171382, B 290222; B keeps two facts at a tied vertex, A one.
Later rounds, totals at the end: corners A 186821, B 309258; split-wall A 193538, B 313734. Corners agreed in round 5; split-wall in round 3, text checked after.
