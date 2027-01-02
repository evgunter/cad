PR 11573, unit `equations-are-solved-along-a-path-from-a-witness-with-a-proof` (SKETCHING).

- Letter H, tier dual: logged in `work/sketching/log.md` before the draw (2026-12-26, on `sketching/orchestrator`, aebf9c2aa7).
- Protocol: 52f05eaad0.
- Draw, 2026-12-26 12:39Z, at the first review's dispatch: byte 237, arm OF. A concurrent pair.
- Frozen head: 02fedb773c5e2ca824faaa4810460fde4fbfbbb6.
- Exposure: the unit's commits carry a trailer that names the implementer's model (the orchestrator's brief asked for it). Both reviewers read the same tree as one commit without it, in local clones, and are told to leave the PR's commit list alone.
- Blind coding, 2026-12-26: byte 42, A = R1, B = R2. 25 findings, 10 bilateral, 5 of them at different severities; unilateral 7 (A) and 8 (B). One tally candidate, A's: the debug assertion that panics on good input.
- Fair pair: held to be fair. B built through the build slot's express door and A through the main queue; both briefs allowed either.
- As the harness reports them: implementation 206,929 tokens, 145 min; R1 267,815 tokens, 83 min; R2 309,007 tokens, 53 min; blind coder 101,780 tokens, 1.4 min. Both reviewers shared the build slot with two other lanes.
- Versions served: implementer Opus 5.6, R1 Opus 5.6, R2 Fable 5.2, orchestrator Opus 5.6.
- Fix pass, 2026-12-26: head f9e0c430f0e; 288,292 tokens, 230 min (as the harness reports them, builds and waits included). Confirming read dispatched on it: a fresh agent with both reports.
- Confirming read on f9e0c430f0e: APPROVE-WITH-FIXES, three MINORs and a NOTE (`confirming.md`). A second, short fix pass is out.
- Second fix pass in by 2027-01-02. PR 11573 merged on 2027-01-02 as 735a3a38fad. The experiment had concluded by then, so the unit records no row.
