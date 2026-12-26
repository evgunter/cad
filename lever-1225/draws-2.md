# Draws, 2026-12-25T23:34:37Z (two bytes, one call each of `od -An -N1 -tu1 /dev/urandom`)

Protocol dd29cf80a52. Fork: measured-distance. Arm byte 6 (below 86: three designers), label byte 63.

| fork | arm byte | designers | label byte | A | B | C |
|---|---|---|---|---|---|---|
| measured-distance | 6 | three | 63, mod 3 = 0 | Fable | Opus | Opus |

Exact versions and tokens are added when the reports arrive.

C, first report: by message, cumulative: {'claude-opus-5-6'} {'input_tokens': 20, 'cache_creation_input_tokens': 206142, 'cache_read_input_tokens': 1119098, 'output_tokens': 33653} 2026-12-25T23:33:35.521Z 2026-12-25T23:41:10.571Z
C, first report: harness 211,238 tokens, 370 s.

B, first report: by message, cumulative: {'claude-opus-5-6'} {'input_tokens': 18, 'cache_creation_input_tokens': 207051, 'cache_read_input_tokens': 1017171, 'output_tokens': 36641} 2026-12-25T23:33:35.521Z 2026-12-25T23:42:45.858Z
B, first report: harness 214,127 tokens, 466 s.

A, first report: by message, cumulative: {'claude-fable-5-2'} {'input_tokens': 48, 'cache_creation_input_tokens': 163466, 'cache_read_input_tokens': 2632454, 'output_tokens': 43193} 2026-12-25T23:33:35.521Z 2026-12-25T23:43:33.719Z

Round 2 sent with all three first reports and `measured-distance/round-2-prompt.md`. All agree on one number or a refusal, and on a gap read over its inner face; they differ on what a distance speaks for, the test, the derivative and crossing axes.
A, first report: harness 171,074 tokens, 514 s.

C, round 2: moved to the mean and to A's bound along the tilt; holds both operands and `miss`. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 32, 'cache_creation_input_tokens': 242731, 'cache_read_input_tokens': 2214773, 'output_tokens': 42794} 2026-12-25T23:33:35.521Z 2026-12-25T23:45:26.188Z
C, round 2: harness 245,811 tokens in all.

B, round 2: moved to C's FIRST position on the test (half the spread, middle of the offsets), the range for a lean, and `miss`; holds both operands. C and B crossed: each took what the other gave up on the derivative. Harness 244,147 in all. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 36, 'cache_creation_input_tokens': 243794, 'cache_read_input_tokens': 2598373, 'output_tokens': 47443} 2026-12-25T23:33:35.521Z 2026-12-25T23:45:32.078Z
A, round 2: gave up the ordered distance, the ball test and the fence on axes; takes the whole spread and `miss`; holds the mean. Harness 190,377 in all. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 56, 'cache_creation_input_tokens': 182630, 'cache_read_input_tokens': 3139568, 'output_tokens': 51194} 2026-12-25T23:33:35.521Z 2026-12-25T23:45:38.299Z
Round 3 sent with the three round 2 reports and `round-3-prompt.md`: the test, and the sensitivity to a lean.
B, round 3: gave up the middle and the range; signs the whole spread and the mean. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 48, 'cache_creation_input_tokens': 260644, 'cache_read_input_tokens': 3588779, 'output_tokens': 53026} 2026-12-25T23:33:35.521Z 2026-12-25T23:47:45.016Z
B, round 3: harness 261,055 in all.
A, round 3: holds the mean and the spread, the latter as today's means under the statement "within ε of every point"; drops the session box; proposes that `rss` be withheld where the unresolved mass passes the budget. Harness 202,126 in all. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 62, 'cache_creation_input_tokens': 197400, 'cache_read_input_tokens': 3512750, 'output_tokens': 56126} 2026-12-25T23:33:35.521Z 2026-12-25T23:47:46.779Z
C, round 3: gives up its own test for the spread; mean and its rate; `rss` withheld where a decision turned. Harness 265,559 in all. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 42, 'cache_creation_input_tokens': 262976, 'cache_read_input_tokens': 3206049, 'output_tokens': 49669} 2026-12-25T23:33:35.521Z 2026-12-25T23:47:53.872Z

**Concluded after round 3.** All three agree: E3 as "one number within ε of every point it speaks for, or a refusal"; the mean, with the whole spread as today's test; `distance` speaks for both operands, `gap` for its inner; `miss` a measure of its own, with no fence on where the lines pass closest. All find a separate defect in `rss`, each with its own rule for it: filed apart.
[ev] PR 11282 opened 2026-12-26T00:19Z.

Round 4 (2026-12-26), on the words and the taxonomy, after Ev's comment on PR 11282; prompt `measured-distance/round-4-prompt.md`.
B, round 4: two forms, `clearance` and `offset(A, from: B)`; `distance`, `gap` and `miss` go. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 54, 'cache_creation_input_tokens': 538910, 'cache_read_input_tokens': 4117592, 'output_tokens': 65434} 2026-12-25T23:33:35.521Z 2026-12-26T01:45:08.765Z
B, round 4: harness 293,841 tokens in all.

C, round 4: three forms, `offset(b, from a)`, `miss(b, a)` with a value, `clearance` with none; `thickness` as sugar; `distance` and `gap` go. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 54, 'cache_creation_input_tokens': 570440, 'cache_read_input_tokens': 4332764, 'output_tokens': 70524} 2026-12-25T23:33:35.521Z 2026-12-26T01:46:22.191Z
C, round 4: harness 310,803 tokens in all.

A, round 4: one set of offsets, two quantifiers (least, one) and part or carrier; keeps `distance` and `gap` as "everywhere", with the modifier `least`; `miss` goes as a word. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 74, 'cache_creation_input_tokens': 427960, 'cache_read_input_tokens': 4348665, 'output_tokens': 77687} 2026-12-25T23:33:35.521Z 2026-12-26T01:47:08.406Z
A, round 4: harness 234,465 tokens in all.

Round 5 sent with the three round 4 reports and `round-5-prompt.md`.

B, round 5: three forms, `offset(b, from a)`, `nearest(b, from a)` signed and a value, `clearance` a verdict; gives up `clearance = 0` for a contact. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 68, 'cache_creation_input_tokens': 565747, 'cache_read_input_tokens': 5572758, 'output_tokens': 74091} 2026-12-25T23:33:35.521Z 2026-12-26T01:48:39.776Z
B, round 5: harness 309,158 tokens in all.

C, round 5: two words, `offset(b, from a)` and `clearance(b, a)`, and the mark `whole`; a clearance with a whole operand has a value and a sign. Harness 324,938 in all. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 62, 'cache_creation_input_tokens': 583177, 'cache_read_input_tokens': 5270359, 'output_tokens': 75652} 2026-12-25T23:33:35.521Z 2026-12-26T01:48:45.788Z

A, round 5: `offset(b, from a)` and `least offset(b, from a)`, both values, and `clearance` a verdict; gives up `distance` and `gap`. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 82, 'cache_creation_input_tokens': 440520, 'cache_read_input_tokens': 5056034, 'output_tokens': 83374} 2026-12-25T23:33:35.521Z 2026-12-26T01:48:58.610Z

**Concluded after round 5.** All three agree on the three forms, on `offset(b, from a)` in one direction, on a signed value for the closest point off a carrier, on `clearance` as it stands, and that `clearance = 0` cannot quiet a contact. Left: the word for the closest-point form (A `least offset`, B `nearest`, C `clearance` with a `whole` operand; A and B name each other's or C's as signable, and B puts `least offset` second). The orchestrator takes `least offset` to Ev, with the others stated.

Round 6, on Ev's own form (min and max of an offset and of a distance).
C, round 6: signs Ev's form over its own, with three repairs. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 70, 'cache_creation_input_tokens': 921590, 'cache_read_input_tokens': 5927214, 'output_tokens': 83364} 2026-12-25T23:33:35.521Z 2026-12-26T02:06:19.573Z
C, round 6: harness 340,573 in all.

B, round 6: signs Ev's form over its own, with `whole`, both rates at a tie, and the bare form alone for flat faces that overlap. By message, cumulative: {'claude-opus-5-6'} {'input_tokens': 76, 'cache_creation_input_tokens': 891473, 'cache_read_input_tokens': 6197948, 'output_tokens': 83220} 2026-12-25T23:33:35.521Z 2026-12-26T02:06:33.043Z
B, round 6: harness 327,989 in all.

A, round 6: signs Ev's form over its own, with `whole`; the struts as a `min offset` of whole axes where B and C write a `min distance`. Harness 262,980 in all. By message, cumulative: {'claude-fable-5-2'} {'input_tokens': 88, 'cache_creation_input_tokens': 695331, 'cache_read_input_tokens': 5304853, 'output_tokens': 91706} 2026-12-25T23:33:35.521Z 2026-12-26T02:06:46.853Z

**Concluded after round 6.** All three sign Ev's form over their own.

Round 7, on Ev's "project object onto axis" (comments 05:30Z and 05:51Z); prompt `measured-distance/round-7-prompt.md`. Harness totals after it: A 267,557, B 333,788, C 344,979.
All three sign the projection over `whole axis`. They part on a bare offset of an endless axis: A and B reject it as written, C reads it over the session box (1 km). The orchestrator takes A's and B's, since a rate by a lean does not exist over an endless line.
