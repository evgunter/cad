# PR 9856: the edge stratum on any carrier (`embed/rest-head-edge-any-carrier`)

- Tier DUAL, FULL, letter M, logged in the unit's row before the draw (a mistake is a silent wrong verdict, on one function with a short argument). M: sequential. The second review runs only if the first raises a MAJOR.
- Byte drawn 2026-12-23T01:45:34Z: **68** → first reviewer **Opus**.
- Frozen head `75777d058d263371c1b6f1befcf00457d4569cdb` (the lane's reported head 22097c7a85 with main merged in by the orchestrator, no conflict).
- Brief `briefs/review-edge-stratum.md` @ d23d63340db on `embed/w3-briefs`, the same for either arm. Protocol a1a39cc344c.
- Implementer: session_018u3gVJKKk79NRtmaA1dSTJ, Opus 5.6, the same session that did PR 9718's fix pass, so its token count spans both units. Reported 2026-12-23T01:42:28Z.
- **R1** (session_018u3gVJoZcTWrDAur7PtA3X, Opus 5.6, last_served_model claude-opus-5-6): dispatched 2026-12-23T01:45:46Z, reported 02:24:24Z (39 min). APPROVE-WITH-FIXES, 0 MAJOR / 6 MINOR / 3 NOTE. Report: `PR-9856-R1.md`. Tokens (harness `usage`, last turn's epoch): output 49,582; cache read 5,370,861; cache write 217,893; input 51.
- **No MAJOR, so no second review runs.**
- Rubric: idiom 4, tests 3, docs 4. Executed: 5,549 read pieces against sampled distances, 13 mutants, old/new comparison on 6,644 pieces, the scratch merge with the lens test.
- Spec deviations: reported by the author, the inequality's form and EMBEDCORNER's points run once before the closed-form feet. Silent: periodic edges neither tested nor mentioned; the ellipse and spline cost.
- Adjudication (UNBLINDED):

| finding | call | |
|---|---|---|
| m1 closed spline with a corner at its seam: the first foot inside the span, not the nearest | TAKEN | DEMONSTRATED |
| m2 periodic spline seeded in the data's parameter | TAKEN | DEMONSTRATED |
| m3 no row holds the ½ | TAKEN | DEMONSTRATED (mutant green, unsound) |
| m4 no row reads an edge known to a box | TAKEN | DEMONSTRATED (mutant green, unsound) |
| m5 "a poor foot only costs length and a cut" is false | TAKEN | |
| m6 the stated cost is not all of it | TAKEN, with a cull of far edges asked for | DEMONSTRATED |
| n1 s₀ = s₁ on a spline reads None | TAKEN (doc, or the code if one line) | DEMONSTRATED |
| n2 the mutant list names a row unclearly | TAKEN | DEMONSTRATED |
| n3 any constant serves | no change asked; the doc says so already | |
| Style: whole_net/project_seed outside geom, Vec per call, FOOT_STEPS' doc, the 130-column line, the doc's length, poses matched by name | TAKEN | |
| Style: a second foot search beside `foot_within` | put to the fix pass as a question to answer | |
| Style: the lens row at 21.6 s cannot say which pose is slow | ARGUED DOWN: each assertion names its pose; one fixture | |
