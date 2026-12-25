# Draw, PR 10816

- Protocol 1a8bbd36424. Letter M, dual, sequential.
- Byte 86, arm **OO (a second Opus)**, 2026-12-24T22:50Z, at the first review's dispatch.
- Frozen head `ec8845c2e33d99e0eed176047b44665a9e2ce3d3`.

- First review: dispatched 22:51Z on `ec8845c2e33`, reported 23:50Z: APPROVE-WITH-FIXES, 2 MAJOR, 3 MINOR, 4 NOTE. MAJORs, so the drawn second review follows the fix pass.
  - Reviewer session usage (get_session): output 84,797; cache read 19,189,597; cache write 338,450; uncached input 128. Model served: claude-opus-5-6. Wall clock 59 min.
- Fix pass: briefed 23:52Z.
  - Fix pass: 00:11Z (the first message was lost to an idle session) to 01:33Z, head `a3f356fcb40e56fb3f5c6e6bd952e2443802c6ca`.
- Second review: arm OO, a fresh Opus, dispatched 2026-12-25T01:33Z on `a3f356fcb40e56fb3f5c6e6bd952e2443802c6ca`.
  - Second review: 01:34Z to 02:36Z, NOT-MERGEABLE-AS-IS, 1 MAJOR / 4 MINOR / 3 NOTE. Output 88,361; cache read 26,311,485; cache write 381,040; input 152.
  - Second fix pass dispatched 02:37Z; the same reviewer confirms the MAJOR's fix on its head.
  - Second fix pass: 02:36Z to 06:53Z, head `d9d0ebbc4c`. Then main is merged (PR 10851), and the second reviewer confirms on that head.
  - Confirmation by the second reviewer on `d351fb5534d`, 09:10Z to 10:26Z (`confirmation-1.md`): NOT CONFIRMED. The MAJOR is repaired; two new MAJORs in the repairs (`Beside::misses`, `run_in_plane_face`). Output 65,329; cache write 316,800; cache read 12,084,741; input 78.
  - Third fix pass briefed 10:28Z.
  - Third fix pass's code frozen at `741e7e6c069` (pushed 13:44Z); the second reviewer's narrow confirmation of its two MAJORs dispatched 13:50Z, before the lane's own report.
  - Third fix pass 10:28Z to 14:11Z, at `97b93e1ee77`.
  - Narrow confirmation by the second reviewer on `741e7e6c069`, 13:49Z to 15:05Z (`confirmation-2.md`): NOT CONFIRMED on one of the two (`dives_in`, two MAJORs of one cause); the other holds. Output 35,055; cache write 409,046; cache read 8,809,135; input 39.
  - Fourth fix pass briefed 15:07Z.
  - The added question under C, 15:05Z to 15:21Z: no finding. Output 12,246; cache write 20,454; cache read 3,403,057; input 16.
  - Third confirmation, of that one question alone, dispatched 15:37Z on `e3768aff454`, before the lane's own report.
  - Third confirmation, 15:35Z to 16:00Z on `e3768aff454` (`confirmation-3.md`): CONFIRMED, no finding. Output 12,378; cache write 21,983; cache read 3,058,750; input 13.
- Merged 16:21Z as `46556a5b3c1`. **Later escape** (protocol rule 10): the third fix pass's reading refuses the carry of records past an edge that only touches a face. Found by BORDERS in two slow rows of editor-core, 17:10Z. No review raised it: the second reviewer counted such refusals in its last confirmation and set them aside under the brief's "a refusal in band where main says stale is no finding". The mend is PR 11174; the second reviewer looks at it (`after-merge-11174-1.md`, 18:25Z to 19:21Z, output 27,119).
