# LEVER, corners unit

## PR 10121 (first of three PRs)

- Unit: `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`. Letter **H**, tier **dual** (logged in `work/lever/plan.md` at dispatch): two reviewers concurrently on one frozen head.
- Review: FULL. Protocol: a1a39cc344c. Frozen head: `88a9fb1d67613d2dd741b9fa96b34a6809d3fa2f`, merge base `e600ac2ef83411731b9ff19b6ea74fa3629e93a9`.
- Draw: byte **238**, 2026-12-23T16:22:35Z: R1 = **Opus**, R2 = **Fable**. Identical briefs but for the branch each pushes its probes to.
- Review A (R1): served by Opus 5.6, 16:23:25Z to 17:01:00Z. Tokens: input 58, output 63,541, cache write 231,277, cache read 6,483,179. NOT-MERGEABLE-AS-IS, MAJOR 4, MINOR 4, NOTE 3.
- Review B (R2): served by Fable 5.2, 16:23:28Z to 17:17:29Z. Tokens: input 62, output 70,561, cache write 181,726, cache read 5,890,423. APPROVE-WITH-FIXES, MAJOR 1, MINOR 5, NOTE 4.
- Fix pass: sent about 17:20Z, reported 2026-12-24T00:26:20Z, head `ac2a95da0`, 13 files, +3,054 −498 (production +954 −450). The implementer's session (Opus 5.6) at that report, implementation and fix pass together: input 34,948, output 653,957, cache write 2,487,211, cache read 97,527,381; of that, to its step-1 report: input 1,788, output 42,552, cache write 432,703, cache read 5,957,260. Its split between implementation and fix pass was not read at the time.
- Re-review of the fix pass by review A's session (same arm), sent 2026-12-24T00:27Z.
- Re-review (R1, Opus 5.6): 2026-12-24T00:27Z to 01:00:13Z. Session total then: input 1,836, output 119,333, cache write 660,445, cache read 10,656,665; the re-review is that less the first review's. APPROVE-WITH-FIXES, MAJOR 0, MINOR 4, NOTE 1; the four earlier MAJORs closed. Report: `reports/PR-10121-review-A-2.md`.
- Blind coding of the two first reviews: byte 14: coder's X = review A, Y = review B.
- Blind coding result: bilateral 12; unilateral X 11 (MAJOR 2), Y 18 (MAJOR 0). Tally candidates: X 2 (range 1 to 3), Y 0. `reports/PR-10121-coding.md`.
