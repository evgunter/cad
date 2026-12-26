# LEVER, the corner readers in topo, second PR of three (PR 10741): the draw

- Protocol 1a8bbd36424. Letter H, tier dual (which corners are valid is read by the pinch, the census, the cut and the boolean's sectors), both in `work/lever/plan.md` before the draw. Concurrent, on the frozen head 9081f867c5.
- 2026-12-24T17:43:57Z: byte 129, arm OF (R2 a Fable). R1 is an Opus.
- Brief: `briefs/review-PR-10741.md` on lever/briefs, one file for both slots; the prompts differ only in the slot's letter.
- Review A (R1, Opus) dispatched 17:44:49Z, session_013mPGJ3o5HErYrPrdrdkrDu. Review B (R2, Fable) dispatched 17:44:52Z, session_013mPGJ2REcDVVgEvskfjKZa.
- Implementer's session at 17:21Z or before (the harness's last reading): Opus 5.6; input 34,948, output 653,957, cache write 2,487,211, cache read 97,527,381. It includes PR 10121.
- Review B delivered 19:09:02Z, on Fable 5.2 (last_served_model). APPROVE-WITH-FIXES: MAJOR 0, MINOR 4, NOTE 4; rubric 4/3/3. Executed (fuzz oracle, bodies on both heads, 12 mutants). Probes: `lever/corner-side-2-review-b` 3c96e6cc. Turn: 4,996 s wall, API 1,034 s. Tokens: input 153, output 97,220, cache write 257,396, cache read 16,147,327.
- 2026-12-24T21:19:45Z, the implementer's own slow run, before review A is in: five `sweep` slow rows that pass on 60511be65d fail on 9081f867c5 (`SectorCornerUnread { Wall }`): two ellipse rims in one plane that touch, and a ball touching a torus along a circle. A MAJOR that review B (delivered 19:09Z) does not raise. Review A is not told, so the pair stays fair; its finding or missing it is recorded as it falls.
- Review A delivered 21:32:31Z, on Opus 5.6 (last_served_model). APPROVE-WITH-FIXES: MAJOR 3 (all DEMONSTRATED), MINOR 5, NOTE 3; rubric 4/3/3. Executed (oracles, bodies on both heads, planted faults, slow rows). Probes: `lever/corner-side-2-review-a` fef0ffe7. Wall clock 3 h 48 min from dispatch. Tokens to be read when its turn closes.
- Neither review raises the two classes that the implementer's slow run found lost; A's M3 names the cause of one of them (an ellipse has no second wall).
- Blind coder's byte 51: X = review B, Y = review A.
- Blind coding done (`reports/PR-10741-coding.md`): bilateral 6; unilateral A 24 (3 MAJOR), B 13 (0 MAJOR); tally candidates A 3 (range 2 to 3), B 0. The coder is an Opus subagent, blind to the arm and to the unit's repository.
- Fix list sent 21:35Z (`briefs/fixes-PR-10741.md` on lever/briefs): everything TAKEN but B-m3, ARGUED DOWN (a draft's gate runs nothing by design in busy mode). Unblinded. The implementer's two lost classes ride the same pass.
- Review A's tokens at its turn's end (21:32:38Z): input 22,679, output 137,474, cache write 802,179, cache read 18,738,596. Its session stays open for a second read of the fix pass.
- Second read (R1 again, same session, Opus) of the fix pass and the merge dispatched 2026-12-25T22:07:33Z on 31e320a215; brief `briefs/second-read-PR-10741.md`. Not the arm's second reviewer: outside the pair's counts, recorded in the row.

- 2026-12-26T00:33Z: second read of the merged head `31e320a215` by review A's session delivered: CHANGES NEEDED, 2 MAJOR (M4, M5), 3 MINOR, 1 NOTE (`reports/second-read-a.md`).
