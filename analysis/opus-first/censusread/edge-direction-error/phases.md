# edge-direction-error: figures for the row, as the harness reported them

- Implementation: served by Opus 5.6 (checked in its transcript), 238,548 tokens, 233 tool uses, 38,201,797 ms, dispatch (2026-12-25T05:31Z) to report. That includes waits for the one build slot, for hosted probe slots, and a machine that ran out of memory and disk. It merged in an unmerged branch of EMBEDGATE's that held half of the unit, written by another session: its model is unknown.
- R2 (lane b): served by Opus 5.6 (checked in its transcript), 334,522 tokens, 74 tool uses, 10,898,664 ms. It shared the machine's build slot with other lanes. It saw the other reviewer's command line once (a test's name) while checking who held the slot, and opened nothing. It cancelled one hosted probe that was still queued.
- R1 (lane a): served by Opus 5.6 (checked in its transcript), 218,228 tokens, 107 tool uses, 18,502,584 ms. It shared the machine's build slot with other lanes; two of its compiles were killed or cancelled. It saw the name of the other lane's worktree in a listing, and opened nothing.
- Both reviews: NOT-MERGEABLE-AS-IS. R1: 2 MAJOR, 4 MINOR, 2 NOTE, 9 style; ratings 3/3/3. R2: 1 MAJOR, 5 MINOR, 2 NOTE, 10 style; ratings 3/3/3.
- The fix pass went to the implementer on the union of both reports, before the blind coding was in.
- Blind coder: a fresh Opus 5.6 agent, given A.md, B.md and rule 6 alone. 39 defects: 11 bilateral, 14 unilateral A (= R2), 14 unilateral B (= R1). Tally: 1, R1's (the three slow rod rows red on the head). Close call: R2 names the same hosted run, as not read.
