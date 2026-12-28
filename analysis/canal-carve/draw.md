# PR 10424 (CANAL, the fitted fillet carved into the solid): the draw

- Protocol 1a8bbd36424. Letter H, tier dual, both logged before the draw in work/canal/log.md.
- 2026-12-28, byte 206, arm OO. Concurrent pair. R1 is Opus, R2 the drawn one.
- Frozen head 6e3c013d96a7d74539a607f056827eb179366139, against main at 352cc1b5752.
- Both reviewers run as agents on the orchestrator's machine, with its one build slot between them: the account's session limit refused two cloud sessions, which were archived unstarted.
- Implementation, as the harness reported it for the last run of the agent: 154438 tokens, 232 tool uses, 26484241 ms wall clock, waits for the shared build slot included. Earlier runs are in the orchestrator's notes.
- canal-rev-j is R1, Opus 5.6: 172290 tokens, 112 tool uses, 5436998 ms. It saw the name of the other lane's clone in a process list, and nothing of its content.
- canal-rev-k is R2, Opus 5.6: 202666 tokens, 74 tool uses, 8991469 ms. It saw the name of the other lane's test in a slot listing, and nothing of its content.
- Blinding byte 56: A is R1 (canal-rev-j), B is R2 (canal-rev-k). Lines naming lanes and paths were taken out of A.md and B.md before the coder saw them.
- Blind coding (coding.md): 18 defects, 7 bilateral, 5 of A alone, 6 of B alone. Tally A 1, B 0, on A's M1.
- The coder could not tell whether A's M1 and M2 are one defect. By the code at the frozen head they are two: M1 is the order check in `plan`, which compares a strut's copied place with the other row's seam crossing; M2 is `crossing` at the closure, which wants both seams at the rows' ends. This reading is the orchestrator's, which is not blind. The author's fix may still correct it.
- Rule 6 (e): the pair ran concurrently on one head, neither was interrupted, and neither saw the other's work.
