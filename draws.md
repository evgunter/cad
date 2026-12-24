# LEVER, line hinge (PR 10486): the draw

- Protocol 1a8bbd36424. Letter H, tier dual (a wrong class stores a wrong edge on every body), both logged before the draw.
- 2026-12-24T08:46:45Z: byte 196, arm OO (R2 a second Opus). R1 is an Opus. Concurrent, on the frozen head f704d6d0c1; the unit's own diff is against lever/line-hinge-base (a899e87c35).
- Review A (R1), session dispatched 08:48:20Z, report 10:46:32Z, 1 h 58 min. Opus 5.6 as served. Tokens: input 1,880, output 88,278, cache write 555,101, cache read 18,338,668. APPROVE-WITH-FIXES: MAJOR 2, MINOR 5, NOTE 3. Blinding and isolation reported kept.
- Blind coder's byte 158: X = review A, Y = review B.
- Review B (R2), session dispatched 08:48:22Z, report 11:00:04Z, 2 h 12 min. Opus 5.6 as served. Tokens: input 6,461, output 85,256, cache write 499,901, cache read 14,666,136. APPROVE-WITH-FIXES: MAJOR 4, MINOR 3, NOTE 2. Blinding and isolation reported kept.
- Implementer's session at 08:45Z, before the fix pass: read off the events at the row.
- Fix list sent 11:05Z: every ranked finding of both TAKEN; the cure of the unfinished doors (A-M1, B-M1, B-M2) goes to the next unit, the stale class (B-M3) to a row; A-n1, A-n2, A-n3 and the meter's part of A-M2 and B-M3 passed to RESTFRONT.
- Blind coding done: bilateral 9; unilateral A 13 (1 MAJOR), B 18 (2 MAJOR); tally candidates A 1 (range 0 to 1), B 2 (range 0 to 2).
- Fix pass: 56c7b091bf, reported 16:06:07Z (list sent 11:05Z). 44 files, +1,379 -526. Implementer's session at 14:51Z: input 78,449, output 539,780, cache write 3,122,627, cache read 128,472,922 (it traced the next unit in the same time, so the phase is not separable).
- Re-review by review B's session, same arm, dispatched 16:09Z on 56c7b091bf.
- Review B's second read, of the fix pass (56c7b091bf): dispatched 16:09Z, told at 16:59Z and 19:03Z to close early, delivered 19:10:51Z. It is an interrupted phase and names no new arm. `reports/PR-10486-review-B-rereview.md`.
- PR 10486 will not merge as it is (PR 10745). Its row rides the smaller PR that is cut from it, naming both PRs, and says that the reviewed code is not all that lands.
- Review B, both reads together (cumulative, one process since a restart unknown): Opus 5.6; input 56,974, output 131,573, cache write 947,634, cache read 22,289,268. Session archived.
