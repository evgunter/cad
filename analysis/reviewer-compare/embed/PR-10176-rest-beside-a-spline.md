# PR 10176: `embed/rest-beside-a-spline`

- Tier DUAL, CONCURRENT pair, FULL, letter H, set in the unit's row and log before the draw.
- Frozen head `3db7cf562b72ccc3579b5dccbef58eea6f18d0f8`. It is stacked on PR 9999 at `97333fa7298b30f5006138b1e7b91e1bc576f904` and on PR 10051 at `248b568bda`, each with a review of its own. Its own commits are `git log --first-parent --no-merges -p 97333fa7298b30f5006138b1e7b91e1bc576f904..3db7cf562b72ccc3579b5dccbef58eea6f18d0f8`; read the merge `93f5e335cb` too, for how it joins them (the chart path takes the near ask's place). Brief `briefs/review-rest-beside-a-spline.md` @ 50078eaaf4c on `embed/w3-briefs`. Protocol a1a39cc344c.
- Implementer: session_018u3gVFtesLxKJaaVJch19G (Opus), reported 2026-12-23T18:42:54Z.
- Byte drawn 2026-12-23T18:48:24Z: **223** → first reviewer = **Fable**.
- R1: session_018u3gVGm8hgjttvYq16RymR (Fable), dispatched 2026-12-23T18:48:42Z. R2: session_018u3gVJj8hmUJbtahU4N3Xr (Opus), dispatched 2026-12-23T18:48:45Z.
- Implementer tokens at its turn's end: 7,048 / 229,364 / 782,984 / 100,309,302; dispatched 2026-12-23T10:05:44Z.
- Implementer, its last run in: 2026-12-23T19:25:30Z, tokens 7,054 / 229,526 / 785,182 / 100,903,946. Its scratch tree, for the fix pass: `embed/rest-beside-a-spline-scratch` at `eea943a94a`.
- R1 in: 2026-12-23T20:19:25Z (91 min), served `claude-fable-5-2`. **APPROVE-WITH-FIXES, 0 MAJOR / 5 MINOR / 4 NOTE**, fourteen style items, rubric 3/4/3. Tokens 140 / 69,243 / 224,021 / 15,152,772. Report `PR-10176-R1.md`, pushed only once R2 is in.
- R2 in: 2026-12-23T20:56:41Z (2 h 8 min), served `claude-opus-5-6`. **APPROVE-WITH-FIXES, 0 MAJOR / 4 MINOR / 3 NOTE**, seven style items, rubric 3/4/3. Report `PR-10176-R2.md`.
- Coding byte 169 drawn 2026-12-23T20:57:08Z: A = R2, B = R1.
- R2 tokens 128 / 68,728 / 342,427 / 18,876,871.
- Fix pass: session_018u3gVHg6sQx2Tsv1zJrebj (Opus), dispatched 2026-12-23T20:57:58Z, before the blind coding returned. Brief `briefs/fix-rest-beside-a-spline.md` @ 3f95848e97a. Every finding of either report is TAKEN or put as a question, but A's N1 and N3 in part (the slow set) and B's M4 (the row that did not finish: it is main's, 1,143 s there).
- Blind coding (a fresh Opus agent, 2 minutes, 92,754 tokens in all): 12 bilateral, 9 unilateral to A (R2), 18 to B (R1), none above MINOR. No tally candidate. The two M1s are two defects: A's (R2) alone names the bend's direction and shows readings lost; B's (R1) M1 meets A's N1. Contradictions of fact sent to the fix pass.
- R2 corrected its M1 after the report (2026-12-23T21:01:22Z): against the parent 10 random readings were gained, not 8; the 1 lost stands.
