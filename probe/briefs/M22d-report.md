M22d — wall-roots (b944273544) + probe tree, repairs kept vs 10306e28cb and 14fcaf8701 reverted. All MEASURED, same session, same binaries per arm.

Premise notes first:
- 2428efa51d is NOT reverted in either arm: it does not revert cleanly (conflict in line_quadric.rs) and by its own comment it is there for the box's sake. Left in; no third arm.
- "312 drives": 281 drives are common to the runs (the rest belong to the tests that fail under the probe environment in every run); the comparison is over those 281.
- The answering arm is A3 (BOXFINISH_M17=1 BOXFINISH_M16_VALUES=1 BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1).

Result: UNCHANGED in every class. Under the affine reading the two repairs buy nothing on these populations.

| population | kept | reverted |
|---|---|---|
| tour drive 1, today (no reading) | 211 cert / 301 refused / 511 splits, leaf 562 s | 211 / 301 / 511, leaf 556 s |
| tour drive 1, A3 | 211 / 301 / 511, leaf 450 s | 211 / 301 / 511, leaf 428 s |
| tilted cut, A3 (halves 0.0125, 0.025, 0.05, 0.1) | 1 / 1 / 1 / 0.9995 certified; parted 0; members 290 equal, 0 differ | identical, leaf widths identical |
| corpus A3, 281 drives, 32,900 leaves | Certified 913, 222.3394; Flip 326, 14.9399; Budget 15,437, 36.5766; sliver 489, 4.3941; leaf 539 s | identical in every count and volume; leaf 527 s |
| corpus member replays | 5,244 equal, 0 differ | 5,244 equal, 0 differ |
| corpus tests | 3,744 pass, 32 fail | 3,744 pass, the same 32 fail |

- Tour decision counters agree except the no-reading arm's numeric count (2,495,468 kept vs 2,499,332 reverted, +3,864 asks, no verdict changed); under A3 they are equal (2,202,598).
- Also unchanged WITHOUT the reading on the tour's first drive (211/301/511 both). Not run without the reading: cut and corpus on the reverted arm, so "the repairs can go" is measured under A3 everywhere and under today's reading on the tour only.
- No loss, so no select atom or iteration to name.
- Leaf times are single runs; the 1–5% differences are inside the same-session pair spread seen before (inferred, no repeat taken).

Next: M26 (patch, build, one observe pass; build about 15 min, pass about 35 min), plain split first, then additions 5 and 3.
