# PR 9669, the rest of an edge (`embed/rest-of-an-edge`)

- **Tier:** dual, letter H (a concurrent pair), logged in `work/embed/log.md` before the draw (commit dc9f0858842, PR 9668).
- **Frozen head:** b1804a8b4eb. Merge base with main: c06d756d19a.
- **Protocol:** `docs/SECOND-REVIEWER-PROTOCOL.md` at 9269d104dfe.
- **Draw byte:** 146 (even, so FO: R1 Fable, R2 Opus).
- **Blind byte:** 115 (odd, so A = R2).
- Drawn 2026-12-20T16:30Z from /dev/urandom.
- **Dispatched 2026-12-20T16:31Z**, brief `briefs/review-rest-of-an-edge.md` @ 6d691923b91 (`embed/w3-briefs`). Both get the same brief, concurrently, on the same frozen head:
  - R1 Fable 5.2 (`claude-fable-5-2`), `session_018u3gVHjcxUzQEpB2hngxwN`, 16:31:08Z;
  - R2 Opus 5.5 (configured `opus`, arm FO), `session_018u3gVGq2rtoyfy27SSy93u`, 16:31:11Z.
- 2026-12-20T17:16Z: after the frozen head, the orchestrator pushed `9327654f551` on the branch: the slotted-pyramid rest row skips half-widths under 1e3·ε (hosted kernel CI at ε 1e-6 failed it at `269709f2a1`: the s = 1e-6 slot is 2ε, no body). The pair reviews `b1804a8b4e` as briefed.
- **R2 delivered 2026-12-20T17:23Z** (`R2-report.md`): APPROVE-WITH-FIXES. 0 MAJOR, 7 MINOR (head soundness rows blind at 1e-12 m: carrier and reach_half mutants survive, demonstrated; Split/NoRest unasserted; head_level's +ε unpinned; near_run row comment false and closed/seam cases unbuilt; stall 'idle' counts a frontier at one low; stall does not stop the pyramid's 4 budget rests; P1 row cites the wiring commit's lines), 4 NOTE. Probe branch `embed/rest-of-an-edge-review-fac2b0` @ 360d3ce4ff.
