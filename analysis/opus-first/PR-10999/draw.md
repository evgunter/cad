PR 10999, unit `an-ops-made-cells-are-read-once-against-the-other-pieces` (BYPIECE), its first PR.

- Letter H, tier dual: logged on the unit's file before the draw (2026-12-25, PR 10973).
- Protocol: 1a8bbd364.
- Draw, 2026-12-25, at the first review's dispatch: byte 248, arm OO. A concurrent pair.
- Frozen head: f27812262f6db668f59a79966a5bec3609eb8642.

## The pair

| | R1 | R2 |
|---|---|---|
| Model, as the harness reports it | Opus 5.6 (`last_served_model`) | Opus 5.6 (the agent's record, every message) |
| Ran as | a cloud session of its own | an agent on the orchestrator's machine, which nothing else used, since the account's session limit refused its start |
| Brief | identical | identical but for where to work and how to report |
| Time, dispatch to report | 70 min (05:51Z to 07:01Z) | 85 min (5,115,742 ms) |
| Tokens | context at the end 351,208; input 54, output 50,105, cache write 287,373, cache read 6,945,550 | 365,875 (subagent total) |
| Verdict | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |

Neither saw the other's work, by both reports.

## Blind coding

Byte 49, odd: A is R2, B is R1. The coder (Opus 5.6) read only `A.md` and `B.md`. Tally candidates: none. 31 distinct findings, 13 bilateral, 11 only in A, 7 only in B, and no unilateral MAJOR. One coding is open: B's M3 names and tries a cause that A only guesses at, and the coder merged the two.
confirming read: {'claude-opus-5-6': 72}. 2026-12-25T12:18:44.676Z to 2026-12-25T14:49:16.599Z. input 144, cache write 2832707, cache read 14013917, output 82811
Harness: duration 8,951,395 ms (149 min), subagent_tokens 134,349, 100 tool uses.
