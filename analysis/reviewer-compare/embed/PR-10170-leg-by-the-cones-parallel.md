# PR 10170: `embed/leg-by-the-cones-parallel`

- Tier DUAL by sequence, FULL, letter M, set in the tracker row's PR and log before the draw, for the crest unit's reason. A second review only on a MAJOR.
- Frozen head `a0bff925dabb67b1a4a0f21106e21150e2ddd91a`. It is stacked on PR 10152 (`embed/leg-by-the-crest` at `e50383d0a6e9cb33872830b287c6605623ae4da6`): its own change is `git diff e50383d0a6 $(git merge-tree --write-tree e50383d0a6 a0bff925dabb67b1a4a0f21106e21150e2ddd91a | head -1)`, thirteen files. Brief `briefs/review-leg-by-the-cones-parallel.md` @ f630791ba69 on `embed/w3-briefs`. Protocol a1a39cc344c.
- Implementer: session_018u3gVHNBc5359chyja2kmg (Opus), dispatched 2026-12-23T13:38:05Z, reported 2026-12-23T18:26:20Z; tokens at that turn's end 3,555 / 166,896 / 552,729 / 70,217,562 or a little more.
- Byte drawn 2026-12-23T18:27:14Z: **20** → first reviewer = **Opus**.
- First reviewer: session_018u3gVKa2JZuUsQSziZDXUc, dispatched 2026-12-23T18:27:26Z.
- Implementer, its last run in: 2026-12-23T18:58:51Z, tokens 3,566 / 172,648 / 563,012 / 73,315,755.
- First review: Opus 5.6 (served `claude-opus-5-6`), 2026-12-23T18:27:26Z to 2026-12-23T19:58:57Z (92 min), tokens 149 / 79,892 / 339,952 / 22,675,316. **APPROVE-WITH-FIXES, 0 MAJOR / 4 MINOR / 4 NOTE**, six style items, rubric 4/4/3. No MAJOR, so it is the unit's only review. Report: `PR-10170-R1.md`.

| finding | adjudication (orchestrator, UNBLINDED) |
|---|---|
| M1 "no crossing is read wrong at any value" is false for an edge that stands off past the band (DEMONSTRATED on single paths; no finished body) | TAKEN: the condition stated where the premise is used |
| M2 the README's sentence says that one curve is met with the other's *plane* (BY-INSPECTION) | TAKEN: re-worded in PR 10152, and to hold for this unit |
| M3 every new row is slow | TAKEN: one fast row |
| M4 the doubled share is held by no row (DEMONSTRATED) | TAKEN |
| N1 the share is missing from the window's path (BY-INSPECTION) | TAKEN |
| N2 a debug assertion near an apex, on base too | TAKEN as a check of the tracker |
| N3 the cost line does not reproduce (DEMONSTRATED) | TAKEN: measured again |
| N4 no hosted run on the head | no change: local runs |
| style, six items | TAKEN |

- Fix pass: session_018u3gVF6htLXi7wsJTLsjTH (Opus), dispatched 2026-12-23T20:00:04Z.
- Fix pass reported 2026-12-23T21:46:24Z at `8d0b8621bdfe5a74017cd47ca5b19a19e6781866`; tokens then 724 / 110,824 / 450,445 / 39,005,734. All findings taken. Its slow torus and cone rows are still running.
