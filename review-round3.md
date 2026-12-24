# Review of PR 10431, third round: the second fix pass

Head read: `d24fe5c12`, against its merged main `387dce551`. CPU seconds; the box ran 1.1 to 1.4
times slower than in round two and varied by about 20%.

**Verdict: clean. Nothing here blocks the merge.** D1 and D2 are fixed.

1. **The verdict.** Every caller of `mean_boundary_displacement` compares it with a length asked
   for, so the least area is the right end in each. Zero or below gives an infinite length: never
   `Met`, the walk goes on inside its budget, and the unmet width is dropped, not printed. An
   enclosure with no positive area is a typed refusal. Main's fault is reproduced: `Met` at
   6.637 ± 13.949 for 0.4728 (`steep.py`, 5,1,200,1/100); the head reads ± 1.7e-6.
   133 STEP files at three tolerances: 399 of 399 identical to main in outcome, stop, volume,
   area, pads and text. No measure that main ends rightly stops short.
2. **The area.** 6.346 ± 0.095 to ± 0.098 at degrees 11, 21, 25, 29, 57 and 100, volume ± 2.8e-6 to
   2.9e-6, `Met` within what was asked. Steep weights still read 2.0e10 ± 2.0e10. A caller can take
   that for good: `met()` hands back the whole enclosure, and Python prints the middle alone.
3. **The price.** Read: (64, 1) 6.1, (16, 16) 12.8, (24, 10) 16.9, (100, 1) 16.9, (13, 3) in 6 by 2
   16.2, (12, 12) in 2 by 1 23.4, (12, 1) in 44 22.8. The worst I found is **(12, 2) in 25 spans,
   25.8**. Refused: (2, 64) 0.04, (17, 17) 0.14, (18, 18) 0.10, (29, 29) 0.61, (102, 1) 1.2, (64, 64)
   12.1. By reading, nothing main reads is refused: volume through 11 and bounds through 18 are
   exempt from the price. Measuring costs more than importing: (100, 1) takes 60 more.
4. **d1.** Level with main, main / head: (5, 5) 1.1 / 0.7, (7, 7) 2.3 / 2.3, (8, 8) 3.5 / 3.7,
   (11, 11) 7.2 / 6.9, (11, 2) 0.74 / 0.62, (8, 8) by 4 by 4 45 / 37. I saw no answer given up on
   these shapes. Edges between two high-degree walls were not tried.
5. **The merge.** `walk.rs` is main's file with the finite-range checks put in and the old degree
   filter taken out, no more. No conflict marker is left in the tree.

## Notes

- **N1. Main got slower, not this PR.** (8, 8) by 4 by 4 spans took 18.5 on round two's main and
  43 to 48 on this one, where my unchanged round-two binary went from 33 to 36–40. Stacks on both
  main and head sit in `contact::factor_margin`, `chart_arm_over`. So the degree limit in
  `Bern::times` no longer saves that cost here, and its comment says that it does.
- **N2.** The price's unit was 0.6 to 1.2 ms on this box, so "about ten seconds" is up to 26.
- **N3.** `TooCostly::check` counts the whole patch's spans, also for a face that covers few.
