ANSWER-ONLY, result 1: the tilted cut (probe lane). Tree `boxfinish/probe-switch-off` at d9ed5c7ecc, `BOXFINISH_M20_ANSWER_ONLY=1`; `m19_tilted_cut` at half-widths 0.0125 to 0.4, today's run at the same six beside it; member replays (corners and three interior points, f64) of every certified leaf. Measured.

READING ON
| half-width | today | answer-only |
| 0.0125 | flip (no turned decision) 1 leaf, 1.0; 0 splits | CERTIFIED, 1 leaf (the root, width 0.025), 0 splits |
| 0.025 | flip 2 leaves, 1.0; 1 split | CERTIFIED, 1 leaf (the root, width 0.05), 0 splits |
| 0.05 | flip 4, 1.0; 3 splits | certified 2 leaves, 1.0; 1 split |
| 0.1 | flip 8, 1.0; 7 splits | certified 4, 1.0; 3 splits |
| 0.2 | certified 5 (0.1875), flip 13 (0.8125); 17 splits | certified 9, 1.0; 8 splits |
| 0.4 | certified 42 (0.5273), flip 13 (0.4062), budget 9 (0.0664); 63 splits | certified 43 (0.9570), budget 21 (0.0430), no flip; 63 splits |
- So: yes, it certifies at width 0.025 with no split, and at width 0.05 with none. In all: certified volume 1.7148 → 5.9570 of 6; flips 41 leaves → 0; leaves replayed 188 → 156; leaf time 42 → 28 s.
- Member replays under answer-only: 300 of 300 equal (60 certified leaves), none differ. Today's: 235 of 235.
- PARTED (record differs from the witness's with no turned decision): today 41, answer-only 0. No record diff line is written at all under answer-only: no leaf's certifying vector differs from the witness's in any way other than by an undecided node.

READING OFF (the cut only; tour and corpus follow)
| half-width | today | answer-only |
| 0.0125 | certified 4 leaves (width 0.00625), 3 splits | certified 2 (width 0.0125), 1 split |
| 0.025 | certified 8, 7 splits | certified 4, 3 splits |
| 0.05 | certified 16, 15 splits | certified 8, 7 splits |
| 0.1 | certified 32, 31 splits | certified 16, 15 splits |
| 0.2 | certified 53 (0.8281), budget 11 (0.1719) | certified 40, 1.0; 39 splits |
| 0.4 | budget 64, 1.0 | certified 48 (0.75), budget 16 (0.25) |
- Certified volume 4.8281 → 5.75 of 6; leaves replayed 370 → 262; leaf time 62 → 38 s. 86 boxes replayed in both go bisect → certified, none the other way. Members 590 of 590 equal, 510 of them on 102 newly certified boxes. Parted: 0 both.
- A CONSEQUENCE TO KNOW, not a defect of the probe: the dropped frame takes the casts' ESCALATIONS with it as well as their verdicts, including those of an aim that is set aside while a later aim or the fallback answers. That is why the OFF run certifies one width earlier: today those boxes bisect on an escalation a cast left on the node's log. Under answer-only the node is undecided only where no reading answers at all.

NOT MEASURED YET: tour and corpus OFF (running: tour build now, then tour about 5 min, corpus about 17 min).
