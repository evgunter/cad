# The two reviews (PR 11877)

- frozen head: c0d6db2a8b976365fb794401e9bb19bd9333e97b, one brief (`probe/briefs/11877/review.md` at a62370efc32d7d302310eef3daaf8a73bc5e9445 on `boxfinish/briefs`)
- R1: `session_013QoYWUmqmqaLRekjAkECqD`, served by claude-opus-5-6 (the harness's `last_served_model` when its report arrived). Dispatched 2026-12-27T11:27:04Z; a MAJOR sent ahead 13:14Z; reported 13:23Z. Tokens: output 102,607; cache read 18,728,397; cache write 366,069; input 125
- R2: `session_013QoYWWY8aLxzkpvyLCXKCP`, served by claude-fable-5-2 (as above). Dispatched 2026-12-27T11:27:06Z; reported 13:33Z. Tokens: output 138,496; cache read 33,590,697; cache write 305,156; input 244
- both say that they saw nothing of the other's lane
- blind coding: byte 202 (even), so A = R1 and B = R2. The attribution-stripped reports are `A.md` and `B.md`; the lines that named a branch or an earlier message are out
- blind coder: a subagent of the orchestrator, asked for as Opus, inherited version claude-opus-5-6 (not read from its result); 102,750 tokens as the harness reports a subagent, 103 s. Result in `coding.md`: 31 rows, 12 bilateral, 5 unilateral to A, 14 unilateral to B, no tally candidate
- adjudication, unblinded: `probe/briefs/11877/findings.md` at 9b3b8432f783e3e6395a66cab1dc3a8b35404ac8 on `boxfinish/briefs`
