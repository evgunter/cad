# PR 10456 (CANAL, a blend's validity over its growth): the draw

- Protocol 1a8bbd36424. Letter H, tier dual, both logged before the draw in work/canal/log.md (it says which body is built).
- 2026-12-24, byte 254, arm OO. Concurrent pair. R1 is Opus, R2 the drawn one.
- Frozen head f833c8c890ace9c7a3241ea5170009d3cd47a7ab, against main.
- Implementation, as the harness reported it for the last run of the agent: 145267 tokens, 213 tool uses, 20025431 ms wall clock, waits for the shared build slot included.
- Reports in: canal-rev-f is R1, Opus 5.6 (318495 tokens, 53 tool uses, 6115384 ms): 4 MAJOR. canal-rev-g is R2, Opus 5.6 (usage in the row): 4 MAJOR. Waits for the build slot included, longer for R2.
- Blinding byte 13: A is R2, B is R1.
- canal-rev-g: 336065 tokens, 72 tool uses, 12912870 ms.
- Blind coding: coding.md, by a fresh agent on Opus 5.6. Tally: none. One close call decides it: the false stop on an open edge, MAJOR and demonstrated in A, MINOR by inspection in B.
