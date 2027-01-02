A/B byte 184 (even: A = R1): A = R1, B = R2

- R1: branch newverbs/review-crest-qhzvtk-probes, 04:34 to 07:27 UTC (its own
  account), served claude-opus-5-6. R2: newverbs/review-crest-quimyh-probes,
  04:34 to 06:34 UTC, served claude-fable-5-2. Both 2027-01-02.
- Tokens: R1 in 3,575, out 120,474, cache write 546,466, cache read
  21,659,806. R2 in 335, out 183,784, cache write 747,782, cache read
  35,341,938 (two helpers of its own, which read for it, are in the sum).
- Coder: a fresh subagent, given only A.md, B.md and rules 5 and 6.
- Fair pair: identical briefs, a machine each, neither interrupted. Both
  worked at the frozen commit, and nothing was pushed to the unit's branch
  meanwhile. R2's union finding was told to the author after 06:34 UTC, before
  R1 reported; R1 was not told.
