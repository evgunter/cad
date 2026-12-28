# The two reviews (PR 11970)

- frozen head: 28a61885dc55974513e37aaba3209d32e07ee32e, one brief (`probe/briefs/11970/review.md` at 8a5c83d07785c3fa9e65317410b79d960cff1051 on `boxfinish/briefs`)
- R1: `session_013QoYWXTZXZcs1kerzybkDe`, served by claude-opus-5-6 (the harness's `last_served_model`). Dispatched 2026-12-28T01:28:33Z; a MAJOR sent ahead; reported 02:11Z. Tokens: output 106,107; cache read 21,211,252; cache write 413,629; input 113
- R2: `session_013QoYWYBTAyPLSDKrD2bcC3`, served by claude-fable-5-2 (as above). Dispatched 2026-12-28T01:28:36Z; reported 03:56:35Z. Tokens: output 167,563; cache read 29,465,265; cache write 557,482; input 224
- both say that they saw nothing of the other's lane
- blind coding: byte 92 (even), so A = R1 and B = R2. The lines that named a branch or an earlier message are out of `A.md` and `B.md`
- blind coder: a subagent of the orchestrator, asked for as Opus, inherited version claude-opus-5-6 (not read from its result); 109,165 tokens as the harness reports a subagent, 118 s. Result in `coding.md`: 35 rows, 12 bilateral, 9 unilateral to A (2 MAJOR, 1 MINOR, 3 NOTE, 3 style), 14 unilateral to B (3 NOTE, 10 style, 1 without a label), two tally candidates, both A's MAJORs
- adjudication, unblinded: `probe/briefs/11970/findings.md` at 344b84baeb52525582bc12978c1eeebc14abfdc5 on `boxfinish/briefs`
