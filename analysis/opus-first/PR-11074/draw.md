PR 11074, units `a-cut-by-a-body-whose-solids-overlap-keeps-what-one-of-them-holds` and `a-cut-by-a-tool-whose-pieces-overlap-is-cut-as-it-stands` (BYPIECE).

- Letter H, tier dual: logged in `work/bypiece/log.md` before the draw (2026-12-25, PR 10975).
- Protocol: 1a8bbd364.
- Draw, 2026-12-25, at the first review's dispatch: byte 137, arm OF. A concurrent pair.
- Frozen head: 3d82b8d6b5373adf46888f51c57e03108ed3b227.

## Reviews and blind coding, 2026-12-25

Blind coding A/B: byte 234: A=R1 B=R2

R1 agent ad1dd187207000397: served {'claude-opus-5-6': 96}. 2026-12-25T10:26:22.591Z to 2026-12-25T12:13:49.136Z. Summed usage: input 194, cache write 640893, cache read 20614095, output 100105
Disk full about 11:40-11:50Z; told to free space and rerun.
Harness: duration 6,116,464 ms (102 min), subagent_tokens 217,459, 134 tool uses.

R2 agent ac3993e364871ef1c: served Fable 5.2 (claude-fable-5-2, all 123 calls). 10:26:22Z to 11:58:05Z; harness duration 5,172,601 ms (86 min), subagent_tokens 350,115, 124 tool uses. Summed usage: input 248, cache write 660,753, cache read 29,572,721, output 98,569.
Disk of the machine full about 11:40-11:50Z; told to free space and rerun; one editor build failed and was rerun; log comparison with base dropped for it.

Verdicts: R1 NOT-MERGEABLE-AS-IS (3 MAJOR, 5 MINOR, 2 NOTE); R2
APPROVE-WITH-FIXES (1 MAJOR, 3 MINOR, 4 NOTE).

Tally candidates by the coder: two, both A's (M2, M3); none of B's.
Fair pair: held to be fair. The full disk hit both, both got the same
instruction to free space and run failed builds again, and neither was
allowed less than the other. Neither compared decision logs with the base.
R2 stopped a build of its own with a pattern kill; R1's work was not hit.
Coder: Opus 5.6 by dispatch (alias opus).
