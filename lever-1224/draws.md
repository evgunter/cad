# Draws, 2026-12-24T20:47:56Z (one byte pair, `od -An -N2 -tu1 /dev/urandom`)

Protocol dd29cf80a52.

| fork | arm byte | designers | label byte | A | B | C |
|---|---|---|---|---|---|---|
| undecided-faces | 30 | three | 199, mod 3 = 1 | Opus | Fable | Opus |

Exact versions and tokens are added when the reports arrive.

B, first report (2026-12-24, 21:00Z): Fable 5.2 as served; 234,004 tokens as the harness reports, 718 s. By message: input 80, output 62,107, cache write 226,311, cache read 5,483,059.

C, first report (2026-12-24, 21:18Z): Opus 5.6 as served; 366,386 tokens as the harness reports, 1,787 s. By message: input 48, output 51,224, cache write 911,841, cache read 5,257,148.

A, first report (2026-12-24, 21:19Z): Opus 5.6 as served; 300,681 tokens as the harness reports, 1,845 s. By message: input 46, output 37,052, cache write 511,232, cache read 4,499,865.

Round 2, sent after all three first reports were committed: each is shown the others' first reports, by label, and `undecided-faces/round-2-prompt.md`. Agreed so far: in band, the pair stays two and nothing refuses for it. Open: an unheld set, what links a set, when the question is asked, whether one pass is enough.

B, round 2 (2026-12-24): moved on 1 (an unheld set stays whole), 3 (asked once; records compared at rest) and the unit of 2 (sets by Zero links).

A, round 2 (2026-12-24): moved on 2 (a run links pairs not decided two), held on 3 (new argument: the dimple) and on 4.
Harness totals so far: B 258,460 tokens (119,931 ms in round 2).
A: 331,938 tokens after round 2 as the harness reports.

C, round 2 (2026-12-24, 21:36Z): built and ran its rule on a scratch copy; firmer on 2 (not-two links), held on 3 (asked again), changed 4 (the run is closed before it acts, not repeated). Harness figure at the end of round 2: 182,875, lower than round 1's 366,386, so its context was compacted and the figure is not cumulative. By message, cumulative: input 84, output 81,860, cache write 1,166,831, cache read 7,722,864.

Round 3: sent with all three second reports and `undecided-faces/round-3-prompt.md`. Open: what links a set (A and C against B), and whether the question is asked again (A and B against C).

A, round 3 (2026-12-24): moved on the second point to C's answer (asked again, values at rest, the run closed first), on C's closing and its own model; held on not-two links. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 66, 'cache_creation_input_tokens': 841973, 'cache_read_input_tokens': 6795006, 'output_tokens': 58931} 2026-12-24T20:42:59.269Z 2026-12-24T21:37:48.491Z
Harness figure for A after round 3: 349,222.

B, round 3 (2026-12-24): moved on both: links pairs not decided two and closes the run (on C's built cone); asks again of every edge with a face the operation made or changed (on C's half-bars and PR 7948's text). Holds that the check at rest compares records. Harness figure 274,640; by message, cumulative: {'claude-fable-5-2'} {'input_tokens': 100, 'cache_creation_input_tokens': 703036, 'cache_read_input_tokens': 7029196, 'output_tokens': 79396} 2026-12-24T20:42:59.269Z 2026-12-24T21:37:50.894Z

C, round 3 (2026-12-24): moved on the second point to asked once with records at rest, on its own count of untouched merges and the simplification principle; held not-two links, weaker. Harness figure 201,858; by message, cumulative: {'claude-opus-5-6'} {'input_tokens': 92, 'cache_creation_input_tokens': 1184102, 'cache_read_input_tokens': 8278414, 'output_tokens': 91729} 2026-12-24T20:42:59.269Z 2026-12-24T21:38:03.500Z

Round 4: A and C crossed. Open: what the check at rest reads (B and C records, A values), and which pairs a later operation asks about (A all, B those with a changed face, C new neighbours only). Prompt: `undecided-faces/round-4-prompt.md`.

A, round 4 (2026-12-24): moved on 1 to records at rest (the simplification principle); held on 2, in the words of B's rule. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 76, 'cache_creation_input_tokens': 859374, 'cache_read_input_tokens': 8207005, 'output_tokens': 66068} 2026-12-24T20:42:59.269Z 2026-12-24T21:39:46.210Z
Harness figure for A after round 4: 364,937.

B, round 4 (2026-12-24): moved on 2 to asked once (its own rule, run by its words, is asking again); held records at rest. Harness figure 291,620; by message, cumulative: {'claude-fable-5-2'} {'input_tokens': 112, 'cache_creation_input_tokens': 720460, 'cache_read_input_tokens': 8423812, 'output_tokens': 86536} 2026-12-24T20:42:59.269Z 2026-12-24T21:39:53.801Z

C, round 4 (2026-12-24): moved on 2 to a tightened middle: whole closed runs, merged only where every edge inside has a changed face; held records at rest. Harness figure 217,017; by message, cumulative: {'claude-opus-5-6'} {'input_tokens': 102, 'cache_creation_input_tokens': 1202365, 'cache_read_input_tokens': 9099196, 'output_tokens': 99863} 2026-12-24T20:42:59.269Z 2026-12-24T21:39:55.767Z

Round 5: the tightened middle stands in A's report as an acceptable compromise and in C's as the recommendation, independently; B had not seen it. Prompt: `undecided-faces/round-5-prompt.md`.

C, round 5: held the middle rule; could sign both others with records at rest (asked once second). By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 108, 'cache_creation_input_tokens': 1209343, 'cache_read_input_tokens': 9531128, 'output_tokens': 101217} 2026-12-24T20:42:59.269Z 2026-12-24T21:40:51.492Z

B, round 5: moved to the middle rule. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 118, 'cache_creation_input_tokens': 729996, 'cache_read_input_tokens': 9002660, 'output_tokens': 88530} 2026-12-24T20:42:59.269Z 2026-12-24T21:40:59.503Z

A, round 5: moved to the middle rule, with two conditions. All three agree. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 82, 'cache_creation_input_tokens': 885331, 'cache_read_input_tokens': 8617642, 'output_tokens': 68464} 2026-12-24T20:42:59.269Z 2026-12-24T21:41:32.253Z
Harness figures at the last report: A 73,785 after a compaction (364,937 after round 4), B 298,459, C 222,982 after compactions (366,386 after round 1). The harness figure is a context size and not a sum; the by-message figures above are cumulative.

`[ev]` PR 10863 opened, with the agreed recommendation as two questions.
