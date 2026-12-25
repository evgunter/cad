# Draws, 2026-12-25T20:24:20Z (one byte pair, `od -An -N2 -tu1 /dev/urandom`)

Protocol dd29cf80a52. Fork: shallow-legs. Arm byte 81 (below 86: three designers), label byte 215.

| fork | arm byte | designers | label byte | A | B | C |
|---|---|---|---|---|---|---|
| shallow-legs | 81 | three | 215, mod 3 = 2 | Opus | Opus | Fable |

Exact versions and tokens are added when the reports arrive.

A, first report: harness 223,648 tokens, 444 s. By message: {'claude-opus-5-6'} {'input_tokens': 28, 'cache_creation_input_tokens': 170117, 'cache_read_input_tokens': 1822637, 'output_tokens': 34237} 2026-12-25T20:23:00.368Z 2026-12-25T20:32:20.794Z

B, first report: by message: {'claude-opus-5-6'} {'input_tokens': 30, 'cache_creation_input_tokens': 225158, 'cache_read_input_tokens': 2232275, 'output_tokens': 42788} 2026-12-25T20:23:00.368Z 2026-12-25T20:33:36.900Z
B, first report: harness 278,677 tokens, 520 s.

C, first report: by message: {'claude-fable-5-2'} {'input_tokens': 52, 'cache_creation_input_tokens': 179403, 'cache_read_input_tokens': 3090009, 'output_tokens': 58093} 2026-12-25T20:23:00.368Z 2026-12-25T20:36:29.739Z

Round 2 sent with all three first reports and `shallow-legs/round-2-prompt.md`. Agreed: the written coordinate is kept, and PR 11210's readings of the pose. Open: what `f64` asks of an end that rounding still moves past ε.
C, first report: harness 189,026 tokens, 693 s.

A, round 2: moved to B (double-double for written numbers, the reach for held ones), on its own runs of the crate. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 62, 'cache_creation_input_tokens': 620520, 'cache_read_input_tokens': 5578539, 'output_tokens': 58962} 2026-12-25T20:23:00.368Z 2026-12-25T20:52:29.841Z

B, round 2: moved to A (the enclosure at the headroom, headings held as summed angles); A and B crossed. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 64, 'cache_creation_input_tokens': 798671, 'cache_read_input_tokens': 6635631, 'output_tokens': 61134} 2026-12-25T20:23:00.368Z 2026-12-25T20:55:20.390Z

C, round 2: moved to A (the enclosure at the headroom), with four conditions. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 110, 'cache_creation_input_tokens': 974396, 'cache_read_input_tokens': 8552713, 'output_tokens': 87327} 2026-12-25T20:23:00.368Z 2026-12-25T21:05:55.465Z

Round 3 sent with all three second reports and `shallow-legs/round-3-prompt.md`. A holds B's first answer, B and C hold A's.
A r2 harness 294,866 tokens 915 s; B r2 335,382, 1,086 s; C r2 257,353, 1,721 s.

B, round 3: moved back to double-double, for traces too, with no reach; the enclosure at the headroom as a stage before it; new: the path is carried from the last written point. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 72, 'cache_creation_input_tokens': 1147533, 'cache_read_input_tokens': 7313886, 'output_tokens': 68959} 2026-12-25T20:23:00.368Z 2026-12-25T21:07:34.043Z

C, round 3: held the enclosure at the headroom as the next stage, double-double as a later one; no reach. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 118, 'cache_creation_input_tokens': 992791, 'cache_read_input_tokens': 9324481, 'output_tokens': 94879} 2026-12-25T20:23:00.368Z 2026-12-25T21:07:42.955Z
Harness, round 3: B 351,717 (74 s), C 272,684 (1,828 s in all rounds since the first resume).

A, round 3: moved to the enclosure at the headroom, after re-posing the pen from the last written coordinate; dropped double-double and the reach. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 74, 'cache_creation_input_tokens': 936018, 'cache_read_input_tokens': 6796999, 'output_tokens': 68582} 2026-12-25T20:23:00.368Z 2026-12-25T21:08:53.257Z

Round 4 sent: one text to sign (`shallow-legs/round-4-prompt.md`), A's of round 3.

A, round 4: signs, with a sentence added (a trace leg is asked for what its own path adds; an Interval run of the document accounts for the rest); asks that the class be measured on the crate with stage 2 in place before the PR. Harness 318,516. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 80, 'cache_creation_input_tokens': 944643, 'cache_read_input_tokens': 7431155, 'output_tokens': 70552} 2026-12-25T20:23:00.368Z 2026-12-25T21:09:33.963Z

B, round 4: signs, with one sentence changed; the enclosure stage before double-double. Harness 360,072 (A at its last report 325,957). By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 78, 'cache_creation_input_tokens': 1156307, 'cache_read_input_tokens': 8014607, 'output_tokens': 71516} 2026-12-25T20:23:00.368Z 2026-12-25T21:09:39.039Z

C, round 4: signs, with the poses marked as today's means. All three agree. Harness 281,550. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 128, 'cache_creation_input_tokens': 1005478, 'cache_read_input_tokens': 10143621, 'output_tokens': 97916} 2026-12-25T20:23:00.368Z 2026-12-25T21:09:45.233Z

The `[ev]` PR waits until stages 1 and 2 stand on the crate and the refused class is measured there with every drawing of the three designers, at 1e-9 and at a fine eps.
