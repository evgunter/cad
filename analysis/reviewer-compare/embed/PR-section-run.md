# The section run through a junction (`embed/section-run-through-junction`)

- Tier DUAL, FULL, letter H, logged in the unit's row before the draw (it admits certificates on two more charts; a mistake there is a silent wrong verdict). H: a concurrent pair on one frozen head.
- Frozen head `d95f16bf8d0cc86eda2cd7b170427166f170979c`.
- Byte drawn 2026-12-22T23:25:05Z: **192** → Opus is R1, Fable is R2.
- Brief, identical for both: `briefs/review-section-run.md` on `embed/w3-briefs`. The dispatcher knows the arms.
- Relaxation: dispatched before the lane's own slow rows had finished (its fast sets, lints and mutants were done). The head holds still either way.
- 23:29Z: main merged into the branch by the orchestrator (`cd63dfa40c8`) so hosted CI could start: GitHub ignores the union merge of the log. The unit's files are unchanged and the reviewed head stays d95f16bf8d.
- PR 9827. Protocol: a1a39cc344c.
- R1: session_018u3gVKWR1ueZE5TezUPiwn (Opus), dispatched 23:25:24Z. R2: session_018u3gVGZcAWFKHLy1w9LRt5 (Fable), dispatched 23:25:26Z.
- Implementer: session_018u3gVGrB52fBojWRJ7UWaf, trace dispatched 20:44:55Z, build ordered about 21:43Z, head pushed 22:51Z.
- Hosted probe (topo and sweep, default ε) on 3af2ad7667, two comment-and-fixture commits before the reviewed head: green, 23:48Z.
- R1 reported 2026-12-23T00:30:38Z (65 min from dispatch): APPROVE-WITH-FIXES, 0 MAJOR / 7 MINOR / 3 NOTE. Tokens: input 116, output 80,101, cache write 317,199, cache read 17,753,235. Report verbatim in `PR-9827-R1.md`. Not read by R2; no finding acted on before R2 reports.
- R2 reported 2026-12-23T01:21:25Z (1 h 56 min from dispatch): APPROVE-WITH-FIXES, 0 MAJOR / 3 MINOR / 6 NOTE. Tokens: input 155, output 106,228, cache write 326,173, cache read 21,459,689. Served by Fable 5.2; R1 by Opus 5.6 (`last_served_model`, both read after the reports). Verbatim in `PR-9827-R2.md`.
- Blind coding: byte drawn 2026-12-23T01:21:59Z: **152** → A is R1, B is R2. Stripped reports: `PR-9827/A.md`, `PR-9827/B.md` (probe branch and commit, wall clock removed; nothing else changed).
- Fix pass dispatched 2026-12-23T01:23:05Z: session_018u3gVJE2zx38jFAU7g1ypk, brief `briefs/fix-section-run.md` @ 802838e5130, off the union of both reviews. Dispatched before the blind coding returned: the coding changes the row and not what is fixed.

## Adjudication (orchestrator, UNBLINDED, 01:25Z)

| finding | R1 | R2 | call |
|---|---|---|---|
| a spindle's apexes unguarded | not raised | MINOR M1, demonstrated at the presentation | TAKEN, item 1 |
| later pieces' advance unpinned | MINOR 1, demonstrated | not raised (M2 is the sphere row's false "red if") | TAKEN, items 4 and 8 |
| `chart_regular` before the growth unpinned | MINOR 2 | MINOR M2 | TAKEN, item 5 |
| `apart`'s copies pinned only directly | MINOR 3 | NOTE N3 | TAKEN, item 6 |
| other edge's other runs pinned by a one-shared row | MINOR 4 | mutant 7's row, unlabelled | TAKEN, item 7 |
| "none can be built" false, near-tangent case | MINOR 5, demonstrated | not built | TAKEN, item 11 |
| `ruled_run` leftovers | MINOR 6 | style Q4 | TAKEN, item 14 |
| the whole solids: row and body disagree | MINOR 7 | NOTE N0 | TAKEN, item 13 |
| an edge through the pole is refused earlier | NOTE 1 | MINOR M2 | TAKEN, item 9 |
| the rod: no recipe, no row | NOTE 2 | MINOR M3 | TAKEN, item 12 |
| `reaches_under_a_turn` refuses 2 of 600 under a turn | NOTE 3 | not raised | no change wanted: completeness, disclosed |
| a read edge continued past its span | not raised | NOTE N1 | TAKEN, item 15 |
| a both-shared corner read alone skips `chart_regular` | not raised | NOTE N2 | TAKEN, item 2 |
| `chart_regular` strict at the pole's latitude | not raised | NOTE N4 | no change wanted: as on main |
| partner probe shows nothing | not raised | NOTE N5 | no action: a statement about the probe |
| style: `runs_on` by convention; `shared_run`'s doc; by-kind "under a turn" | raised | raised | TAKEN, items 3, 15; the last filed |
- Blind coding returned 01:30Z (a fresh subagent, Opus 5.6, shown the two stripped files alone): 11 bilateral, 8 of A's (R1's) and 11 of B's (R2's) unilateral, none above MINOR; **no tally candidate**. Verbatim in `PR-9827/coding.md`.
  - Bilateral headline: both approve with fixes and find no MAJOR; both find the growth, `apart` and other-runs conditions unpinned.
  - Unilateral and demonstrated, of a qualifying class, all MINOR: R1's later pieces' advance; R2's spindle apexes and the sphere row's false "red if".
  - Contradiction of fact: whether the sphere's cusp row goes red with the advance not asked. R1 says yes, R2 no, both by execution. The fix pass settles it.
- Fix pass reported 04d1e854d0 at 2026-12-23T02:51:44Z, then pushed bab1ef8d0f (02:59Z: the census entry, and a doc correction: the per-edge reach types an edge and no presentation rests on it). Tokens to its report: input 106, output 75,115, cache write 339,092, cache read 16,804,809. Row `PR-9827.md` landed with the PR, merged 56ce68e7be.
- The one contradiction of fact, settled by the fix pass (2026-12-23T03:25Z): both reviews are right, of different switches. R2's drops the advance alone, and the sphere row stays green; R1's drops the advance and the far-end check together, and it goes red. Either check alone refuses that fixture, so the row's "red if" was wrong.
