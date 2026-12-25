# LEVER, what a split reads of a face, second PR (PR 10639): the draw

- Protocol 1a8bbd36424. Letter M, tier dual (which cuts land is read by every split and boolean), both in `work/lever/plan.md` before the draw. Sequential: one Opus review, and the drawn second only after a MAJOR, on the fix pass's head.
- 2026-12-24T13:42:49Z: byte 102, arm OO (a second review, if one runs, is another Opus). R1 is an Opus, on the frozen head 7c556afd5d.
- Implementer's session at the PR: Opus 5.6. Tokens at 13:04Z: input 62,755, output 601,438, cache write 2,810,003, cache read 111,861,819.
- Review 1 dispatched 13:43:12Z (session_013mPGJ4DmLZR8b1km5NHH9p).
- Review 1 reported 14:55:22Z, 1 h 12 min. Opus 5.6 as served. Tokens: input 1,913, output 102,093, cache write 438,642, cache read 21,568,207. APPROVE-WITH-FIXES: MAJOR 1 (DEMONSTRATED), MINOR 4, NOTE 2; rubric 4/4/3. Executed: about 100k cuts, 13 mutants, rows on lever/split-face-review-10639 (the name lever/split-face-review was taken by PR 10108's).
- A MAJOR, so the second review runs on the fix pass's head: arm OO, a fresh Opus.
- Adjudicated 15:00Z (UNBLINDED): 1, 2, 4, 5, 6 TAKEN; 3 ARGUED DOWN as a fault (the run across the narrower face is the rule that the line hinge brings to tier 3; the refusal is kept, said and pinned); 7 to be answered. Style TAKEN but for the argument tuples, left to the lane.
- Fix pass delivered 21:07:43Z (sent 14:57Z), head 4a535d3f308: +962 −207 in 21 files; all findings taken but 3 (kept, pinned) and 7 (answered: not covered).
- Review 2 dispatched 21:08:19Z, session_013mPGJ2QxERotV2YHaitW83, a fresh Opus; brief `briefs/review-2-PR-10639.md` on lever/briefs. The PR body it reads names what the first review found, as the protocol allows for a sequential second.
- Implementer at the fix pass's end (21:08Z), cumulative: input 78,938, output 777,548, cache write 3,637,113, cache read 143,832,209. The fix pass is the difference from the 13:04Z reading.
- Review 2 reported 22:00:48Z, 52 min 29 s after dispatch. Opus 5.6 as served. Tokens: input 1,887, output 104,603, cache write 458,886, cache read 16,290,896. NOT-MERGEABLE-AS-IS: MAJOR 2 (both DEMONSTRATED), MINOR 3, NOTE 4; rubric 4/3/4. Executed: about 75k cuts at three ε against the base, 21 mutants, tier 3′ and a later operation on landed halves; rows on lever/split-face-review-2.
- Adjudicated 22:02Z (UNBLINDED), both MAJORs checked against the code: all TAKEN but NOTE 7 (it refuses, safe). Fix list `briefs/fixes-2-PR-10639.md` on lever/briefs. The reviewer reads the fix of the two MAJORs and MINOR 3.
- 22:10Z: the implementer's merge of lever/main-merge into 4a535d3f308 is done (184783d5748, 17,481 fast tests green at three ε) and goes to lever/split-face ahead of the second fix pass.
- Second fix pass reported 2026-12-25T04:53:10Z, head e2821ec52ab. The second review's session (session_013mPGJ2QxERotV2YHaitW83) was asked at 2026-12-25T04:53:45Z to read the fix of findings 1 to 3 (not a third review; the same agent, the same slot). Its totals before: input 2,432, output 104,820, cache write 460,842, cache read 16,942,480.
