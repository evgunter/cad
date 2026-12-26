# Design fork: what k-lint judges a margin against ε by

Drawn 2026-12-26 from /dev/urandom at dispatch. Protocol: e4f7f90fbdb.

- Bytes: 26, 110
- Arm: three designers
- Labels: Fable is C
- Problem as given: work/instr/k-lint-eps-coupled-criterion-unwritten.md at cbfa524cebd2, and the statement sent to all designers alike.

- First report, tokens: A 196284, B 247332, C 133091.
- Round 2 (2026-12-26): each designer shown all three first reports, by label, with one statement of what differs.
- Round 2: all three agree (floor at zero; no kind, no column). A and C moved to B, B moved from padding the band to flooring.
- Tokens as the harness reported at the end of round 2: A 236830, B 280828, C 153147.
- Round 3 (2026-12-26): shown the round 2 reports, Ev's comment on PR 11431 and three facts to check (allowance holds K-eps and is then held against the band; `proved`; one pad for many doors). All three moved: the scheme counts the undecided zone more than once. Left open: how the one-sided question is decided.
- Round 4: that one difference.
- Round 4: agreed. The lower bound less a named, derived error, asked one-sidedly against the run's band (B's form); A and C moved to it. Tokens after round 4: A 313745, B 365635, C 187018.
