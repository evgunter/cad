A/B byte 18 (even: A = R1): A = R1, B = R2

- R1: branch newverbs/review-coaxial-qkvzhd-probes, 16:26 to 18:30 UTC (its
  own account), served claude-opus-5-6. R2: newverbs/review-coaxial-rrypoa-probes,
  16:27 to 18:44 UTC, served claude-opus-5-6. Both 2026-12-26.
- Tokens: R1 in 1,837, out 94,057, cache write 443,436, cache read
  11,617,444. R2 in 4,813, out 122,858, cache write 568,457, cache read
  21,643,014.
- Coder: a fresh subagent, given only A.md, B.md and rules 5 and 6.
- Fair pair: identical briefs, a machine each, neither interrupted. The
  implementer pushed tests and fixes to the branch meanwhile; both reviewers
  worked at the frozen commit.
- Coder's tokens: {'input_tokens': 8, 'output_tokens': 10370, 'cache_creation_input_tokens': 44940, 'cache_read_input_tokens': 273138}
